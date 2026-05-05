use ada_runtime_macros::{define_signed_integer, define_subtype};

// 这个测试验证 proc-macro 生成的有符号整数类型及其子类型运算是否正确。
// 包括 neg / abs / + / - / * / / / % / mod / pow，
// 以及子类型范围约束、子类型间转换和算术互运。

define_signed_integer! {
    name = TestInt,
    range = [-100, 100],
    inner_type = "i32",
    crate_path = ada_runtime,
}

define_subtype! {
    name = SmallInt,
    type_path = TestInt,
    type_from = TestInt,
    type_kind = SignedInteger,
    range = [-10, 10],
    crate_path = ada_runtime,
}

define_subtype! {
    name = PositiveSmallInt,
    type_path = TestInt,
    type_from = TestInt,
    type_kind = SignedInteger,
    range = [1, 10],
    crate_path = ada_runtime,
}

#[test]
fn test_define_signed_integer_and_subtype_arithmetic() {
    // 基本运算
    let sum: TestIntBase = TestInt::from(7) + TestInt::from(3);
    assert_eq!(*sum, 10);

    let diff: TestIntBase = TestInt::from(7) - TestInt::from(3);
    assert_eq!(*diff, 4);

    let prod: TestIntBase = TestInt::from(6) * TestInt::from(5);
    assert_eq!(*prod, 30);

    let quot: TestIntBase = TestInt::from(20) / TestInt::from(4);
    assert_eq!(*quot, 5);

    let rem: TestIntBase = TestInt::from(17) % TestInt::from(5);
    assert_eq!(*rem, 2);

    let ada_mod: TestIntBase = TestInt::from(17).ada_mod(TestInt::from(5));
    assert_eq!(*ada_mod, 2);

    let neg: TestIntBase = -TestInt::from(9);
    assert_eq!(*neg, -9);

    let abs: TestIntBase = TestInt::from(-9).abs();
    assert_eq!(*abs, 9);

    let pow: TestIntBase = TestInt::from(2).pow(ada_runtime::standard::Natural::from(5));
    assert_eq!(*pow, 32);

    // 子类型范围约束
    let ok_small = SmallInt::from(5);
    assert_eq!(*ok_small, 5);

    let ok_positive = PositiveSmallInt::from(3);
    assert_eq!(*ok_positive, 3);

    let bad_small = std::panic::catch_unwind(|| SmallInt::from(20));
    assert!(bad_small.is_err(), "SmallInt 不能接受 20");

    let bad_positive = std::panic::catch_unwind(|| PositiveSmallInt::from(0));
    assert!(bad_positive.is_err(), "PositiveSmallInt 不能接受 0");

    // 子类型互转与互运算
    let cast_to_base: TestIntBase = ok_small.cast();
    assert_eq!(*cast_to_base, 5);

    let cast_to_small: SmallInt = ok_positive.cast();
    assert_eq!(*cast_to_small, 3);

    let mixed_sum: TestIntBase = ok_small + ok_positive;
    assert_eq!(*mixed_sum, 8);

    let mixed_diff: TestIntBase = ok_positive - ok_small;
    assert_eq!(*mixed_diff, -2);
}

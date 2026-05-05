use ada_runtime_macros::{define_floating_point, define_subtype};

// 这个测试验证 proc-macro 生成的 FloatingPoint 类型及其子类型运算是否正确。
// 包括 neg / abs / + / - / * / / / pow，
// 以及子类型范围约束、子类型之间的转换和互运算。

define_floating_point! {
    name = TestFloat,
    digits = 6,
    range = [-10.0, 10.0],
    inner_type = "f32",
    crate_path = ada_runtime,
}

define_subtype! {
    name = SmallFloat,
    type_path = TestFloat,
    type_from = TestFloat,
    type_kind = FloatingPoint,
    range = [-5.0, 5.0],
    crate_path = ada_runtime,
}

define_subtype! {
    name = PositiveSmallFloat,
    type_path = TestFloat,
    type_from = TestFloat,
    type_kind = FloatingPoint,
    range = [1.0, 5.0],
    crate_path = ada_runtime,
}

#[test]
fn test_define_floating_point_and_subtype_arithmetic() {
    // 基本浮点运算
    let add: TestFloat = TestFloat::from(1.5) + TestFloat::from(2.5);
    assert_eq!(*add, 4.0_f32);

    let sub: TestFloat = TestFloat::from(5.0) - TestFloat::from(1.5);
    assert_eq!(*sub, 3.5_f32);

    let mul: TestFloat = TestFloat::from(2.0) * TestFloat::from(3.5);
    assert_eq!(*mul, 7.0_f32);

    let div: TestFloat = TestFloat::from(8.0) / TestFloat::from(2.0);
    assert_eq!(*div, 4.0_f32);

    let neg: TestFloat = -TestFloat::from(3.5);
    assert_eq!(*neg, -3.5_f32);

    let abs: TestFloat = TestFloat::from(-3.5).abs();
    assert_eq!(*abs, 3.5_f32);

    let pow: TestFloat = TestFloat::from(2.0).pow(ada_runtime::standard::IntegerBase::from(3));
    assert_eq!(*pow, 8.0_f32);

    // 子类型范围约束
    let good_small = SmallFloat::from(4.0);
    assert_eq!(*good_small, 4.0_f32);

    let bad_small = std::panic::catch_unwind(|| SmallFloat::from(6.0));
    assert!(bad_small.is_err(), "SmallFloat 不能接受 6.0");

    let good_positive = PositiveSmallFloat::from(2.0);
    assert_eq!(*good_positive, 2.0_f32);

    let bad_positive = std::panic::catch_unwind(|| PositiveSmallFloat::from(0.5));
    assert!(bad_positive.is_err(), "PositiveSmallFloat 不能接受 0.5");

    // 子类型转换与互运算
    let small_base: TestFloat = good_small.cast();
    assert_eq!(*small_base, 4.0_f32);

    let positive_small: SmallFloat = good_positive.cast();
    assert_eq!(*positive_small, 2.0_f32);

    let mixed_add: TestFloat = good_small + good_positive;
    assert_eq!(*mixed_add, 6.0_f32);

    let mixed_sub: TestFloat = good_small - good_positive;
    assert_eq!(*mixed_sub, 2.0_f32);

    let mixed_mul: TestFloat = good_small * good_positive;
    assert_eq!(*mixed_mul, 8.0_f32);

    let mixed_div: TestFloat = good_small / good_positive;
    assert_eq!(*mixed_div, 2.0_f32);
}

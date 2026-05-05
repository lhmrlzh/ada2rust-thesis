use ada_runtime_macros::{define_modular, define_subtype};

// 这个测试验证 proc-macro 生成的 Modular 类型及其子类型运算是否正确。
// 包括 neg / abs / + / - / * / / / % / mod / pow，
// 以及子类型范围约束、子类型之间的转换和互运算。

define_modular! {
    name = ModWrap,
    modulus = 1 << 64,
    inner_type = "u64",
    crate_path = ada_runtime,
}

define_subtype! {
    name = ModWrapSmall,
    type_path = ModWrap,
    type_from = ModWrap,
    type_kind = Modular,
    range = [0, 7],
    crate_path = ada_runtime,
}

define_subtype! {
    name = ModWrapPos,
    type_path = ModWrap,
    type_from = ModWrap,
    type_kind = Modular,
    range = [1, 15],
    crate_path = ada_runtime,
}


define_modular! {
    name = ModPow,
    modulus = 1 << 63,
    inner_type = "u64",
    crate_path = ada_runtime,
}

define_subtype! {
    name = ModPowSmall,
    type_path = ModPow,
    type_from = ModPow,
    type_kind = Modular,
    range = [1, 15],
    crate_path = ada_runtime,
}


define_modular! {
    name = ModNormal,
    modulus = 4294967291,
    inner_type = "u32",
    crate_path = ada_runtime,
}

define_subtype! {
    name = ModNormalSmall,
    type_path = ModNormal,
    type_from = ModNormal,
    type_kind = Modular,
    range = [1, 15],
    crate_path = ada_runtime,
}

#[test]
fn test_define_modular_and_subtype_arithmetic() {
    // ModWrap: 2^64 模运算，使用 wraparound 优化
    let add_wrap: ModWrapBase = ModWrap::from(7) + ModWrap::from(9);
    assert_eq!(*add_wrap, 16);

    let sub_wrap: ModWrapBase = ModWrap::from(9) - ModWrap::from(5);
    assert_eq!(*sub_wrap, 4);

    let mul_wrap: ModWrapBase = ModWrap::from(6) * ModWrap::from(5);
    assert_eq!(*mul_wrap, 30);

    let div_wrap: ModWrapBase = ModWrap::from(20) / ModWrap::from(4);
    assert_eq!(*div_wrap, 5);

    let rem_wrap: ModWrapBase = ModWrap::from(17) % ModWrap::from(5);
    assert_eq!(*rem_wrap, 2);

    let ada_mod_wrap: ModWrapBase = ModWrap::from(17).ada_mod(ModWrap::from(5));
    assert_eq!(*ada_mod_wrap, 2);

    let neg_wrap: ModWrapBase = -ModWrap::from(1);
    assert_eq!(*neg_wrap, u64::MAX);

    let abs_wrap: ModWrapBase = ModWrap::from(1).abs();
    assert_eq!(*abs_wrap, 1);

    let pow_wrap: ModWrapBase = ModWrap::from(2).pow(ada_runtime::standard::Natural::from(65));
    assert_eq!(*pow_wrap, 0);

    // ModPow: 2^63 模运算，使用 power-of-two 优化
    let add_pow: ModPowBase = ModPow::from(7) + ModPow::from(9);
    assert_eq!(*add_pow, 16);

    let sub_pow: ModPowBase = ModPow::from(3) - ModPow::from(5);
    assert_eq!(*sub_pow, (1 << 63) - 2);

    let mul_pow: ModPowBase = ModPow::from(6) * ModPow::from(5);
    assert_eq!(*mul_pow, 30);

    let div_pow: ModPowBase = ModPow::from(20) / ModPow::from(4);
    assert_eq!(*div_pow, 5);

    let rem_pow: ModPowBase = ModPow::from(17) % ModPow::from(5);
    assert_eq!(*rem_pow, 2);

    let ada_mod_pow: ModPowBase = ModPow::from(17).ada_mod(ModPow::from(5));
    assert_eq!(*ada_mod_pow, 2);

    let neg_pow: ModPowBase = -ModPow::from(1);
    assert_eq!(*neg_pow, (1 << 63) - 1);

    let abs_pow: ModPowBase = ModPow::from(1).abs();
    assert_eq!(*abs_pow, 1);

    let pow_pow: ModPowBase = ModPow::from(2).pow(ada_runtime::standard::Natural::from(63));
    assert_eq!(*pow_pow, 0);

    // ModNormal: 非 2 的幂且不等于 inner_type 最大值+1，使用正常模运算
    let add_normal: ModNormalBase = ModNormal::from(300) + ModNormal::from(300);
    assert_eq!(*add_normal, 600);

    let sub_normal: ModNormalBase = ModNormal::from(3) - ModNormal::from(5);
    assert_eq!(*sub_normal, 4294967291 - 2);

    let mul_normal: ModNormalBase = ModNormal::from(6) * ModNormal::from(5);
    assert_eq!(*mul_normal, 30);

    let div_normal: ModNormalBase = ModNormal::from(20) / ModNormal::from(4);
    assert_eq!(*div_normal, 5);

    let rem_normal: ModNormalBase = ModNormal::from(17) % ModNormal::from(5);
    assert_eq!(*rem_normal, 2);

    let ada_mod_normal: ModNormalBase = ModNormal::from(17).ada_mod(ModNormal::from(5));
    assert_eq!(*ada_mod_normal, 2);

    let neg_normal: ModNormalBase = -ModNormal::from(1);
    assert_eq!(*neg_normal, 4294967290);

    let abs_normal: ModNormalBase = ModNormal::from(1).abs();
    assert_eq!(*abs_normal, 1);

    let pow_normal: ModNormalBase = ModNormal::from(2).pow(ada_runtime::standard::Natural::from(32));
    assert_eq!(*pow_normal, 5);

    // 子类型范围约束
    let good_wrap_small = ModWrapSmall::from(5);
    assert_eq!(*good_wrap_small, 5);

    let bad_wrap_small = std::panic::catch_unwind(|| ModWrapSmall::from(8));
    assert!(bad_wrap_small.is_err(), "ModWrapSmall 不能接受 8");

    let good_pow_small = ModPowSmall::from(3);
    assert_eq!(*good_pow_small, 3);

    let bad_pow_small = std::panic::catch_unwind(|| ModPowSmall::from(0));
    assert!(bad_pow_small.is_err(), "ModPowSmall 不能接受 0");

    let good_normal_small = ModNormalSmall::from(7);
    assert_eq!(*good_normal_small, 7);

    let bad_normal_small = std::panic::catch_unwind(|| ModNormalSmall::from(16));
    assert!(bad_normal_small.is_err(), "ModNormalSmall 不能接受 16");

    // 子类型互转与互运算
    let wrap_small_base: ModWrapBase = good_wrap_small.cast();
    assert_eq!(*wrap_small_base, 5);

    let wrap_small_again: ModWrapSmall = wrap_small_base.cast();
    assert_eq!(*wrap_small_again, 5);

    let mixed_wrap: ModWrapBase = good_wrap_small + ModWrapPos::from(3);
    assert_eq!(*mixed_wrap, 8);

    let pow_small_base: ModPowBase = good_pow_small.cast();
    assert_eq!(*pow_small_base, 3);

    let pow_small_again: ModPowSmall = pow_small_base.cast();
    assert_eq!(*pow_small_again, 3);

    let mixed_pow: ModPowBase = good_pow_small + ModPowSmall::from(5);
    assert_eq!(*mixed_pow, 8);

    let normal_small_base: ModNormalBase = good_normal_small.cast();
    assert_eq!(*normal_small_base, 7);

    let normal_small_again: ModNormalSmall = normal_small_base.cast();
    assert_eq!(*normal_small_again, 7);

    let mixed_normal: ModNormalBase = good_normal_small + ModNormalSmall::from(5);
    assert_eq!(*mixed_normal, 12);
}

use ada_runtime_macros::{define_enumeration, define_subtype};

// 这个测试验证 proc-macro 生成的枚举及其子类型是否符合预期。
// 主要检查：枚举值数量、repr 大小、子类型继承范围约束，以及无效转换是否会 panic。

define_enumeration! {
    name = Color,
    elems = [Red, Green, Blue],
    representation = u8,
    crate_path = ada_runtime,
}

define_subtype! {
    name = PrimaryColor,
    type_path = Color,
    type_from = Color,
    type_kind = Enumeration,
    range = [Red, Green],
    crate_path = ada_runtime,
}

define_subtype! {
    name = BlueOnly,
    type_path = Color,
    type_from = Color,
    type_kind = Enumeration,
    range = [Blue, Blue],
    crate_path = ada_runtime,
}

#[test]
fn test_define_enumeration_and_subtype_generation() {
    // 验证 repr(u8) 的 size 与枚举总数量
    assert_eq!(std::mem::size_of::<ColorInner>(), 1);
    assert_eq!(std::mem::size_of::<ColorBase>(), 1);
    assert_eq!(std::mem::size_of::<ColorBase>(), std::mem::size_of::<u8>());

    // 验证枚举值个数
    let num_variants = (ColorInner::last() as u8) + 1;
    assert_eq!(num_variants, 3, "Color 应该包含 3 个枚举值");

    // 验证子类型范围约束
    let red = PrimaryColor::from(ColorInner::Red);
    let green = PrimaryColor::from(ColorInner::Green);
    assert_eq!(*red, ColorInner::Red);
    assert_eq!(*green, ColorInner::Green);

    let blue_only = BlueOnly::from(ColorInner::Blue);
    assert_eq!(*blue_only, ColorInner::Blue);

    // PrimaryColor 不能包含 Blue
    let result = std::panic::catch_unwind(|| PrimaryColor::from(ColorInner::Blue));
    assert!(result.is_err(), "PrimaryColor 接受 Blue 应该报 Constraint_Error");
}

use ada_runtime_macros::{define_array, define_subtype};

// 这个测试验证 proc-macro 生成的 Array 类型及其子类型约束与转换。
// 验证：
// 1. Constrained array 的 shape 约束正确。
// 2. 有约束类型可以赋值给无约束类型。
// 3. 同形状的有约束类型之间转换成功。
// 4. 不同形状的有约束类型之间转换失败。

define_array! {
    name = TestArray2D,
    component_type = i32,
    index_types = [i32, i32],
    dim = 2,
    crate_path = ada_runtime,
}

define_subtype! {
    name = TestArray2DConstrained,
    type_path = TestArray2D,
    type_from = TestArray2D,
    type_kind = Array,
    index = ([2u64, 3u64], [1u64, 1u64], [i32, i32]),
    crate_path = ada_runtime,
}

define_subtype! {
    name = TestArray2DConstrainedSame,
    type_path = TestArray2D,
    type_from = TestArray2D,
    type_kind = Array,
    index = ([2u64, 3u64], [1u64, 1u64], [i32, i32]),
    crate_path = ada_runtime,
}

define_subtype! {
    name = TestArray2DDifferent,
    type_path = TestArray2D,
    type_from = TestArray2D,
    type_kind = Array,
    index = ([3u64, 2u64], [1u64, 1u64], [i32, i32]),
    crate_path = ada_runtime,
}

#[test]
fn test_define_array_and_subtype_constraints() {
    use ada_runtime::constraint::IndexConstraint;
    
    let inner1 = vec![vec![1, 2, 3], vec![4, 5, 6]];
    let inner2 = inner1.clone();
    let unconstrained = TestArray2D::from(TestArray2DInner::from(inner1));

    // Constrained array shape should match the runtime index constraint [2, 3] with offset [1, 1]
    assert_eq!(TestArray2DConstrained::shape(), vec![2, 3]);
    assert_eq!(TestArray2DConstrained::first_1(), 1);
    assert_eq!(TestArray2DConstrained::last_1(), 2);
    assert_eq!(TestArray2DConstrained::first_2(), 1);
    assert_eq!(TestArray2DConstrained::last_2(), 3);

    // 有约束类型可以赋值给无约束类型
    let constrained: TestArray2DConstrained = unconstrained.clone().cast();
    let unconstrained_back: TestArray2D = constrained.clone().cast();
    assert_eq!(unconstrained_back[0][0], 1);
    assert_eq!(unconstrained_back[1][2], 6);

    // 同形状的有约束类型之间转换应成功
    let constrained_same: TestArray2DConstrainedSame = constrained.clone().cast();
    assert_eq!(constrained_same[1][1], 5);

    // 不同形状的有约束类型之间转换应失败
    let bad = std::panic::catch_unwind(|| {
        let _bad: TestArray2DDifferent = constrained.cast();
    });
    assert!(bad.is_err(), "shape mismatch 转换应该失败");

    // 直接用不匹配的值构造目标约束类型也应失败
    let bad2 = std::panic::catch_unwind(|| {
        TestArray2DDifferent::from(TestArray2DInner::from(inner2));
    });
    assert!(bad2.is_err(), "不同 shape 值构造应该失败");
}

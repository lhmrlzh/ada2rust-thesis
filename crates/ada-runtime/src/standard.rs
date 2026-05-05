use ada_runtime_macros::{
    define_array, define_enumeration, define_floating_point, define_modular, define_signed_integer, define_subtype,
};

/*
 * Ada 标准库类型映射
 *
 * | Ada 定义                  | ARM 章节 | 实现方式        | 最终代码 |
 * |---------------------------|--------- | --------------- |--------- |
 * | type Boolean              | 3.5.2    | enum (u8)       | bool     |
 * | type Integer              | 3.5.4    | struct (i32)    | Integer  |
 * | subtype Natural           | 3.5.4    | wrapped struct  | Natural  |
 * | subtype Positive          | 3.5.4    | wrapped struct  | Positive |
 * | type Character            | 3.5.2    | char type alias | char     |
 *
 * 实现声明：
 * 考虑到GNAT是Ada领域的事实标准，采用GNAT所定义的数据结构以及范围来实现标准库
 *
 * 标记约定:
 * - *Type: 辅助类型，用于维持 Ada 对应关系，最终代码不使用
 * - Type:  直接用于生成代码的类型
 */

// === 3.5.2 Character, Wide_Character ===
// Ada: type Character is (NUL, SOH, ..., DEL);  -- 128 values
// Ada: type Wide_Character is (0x0000 .. 0xFFFF);
// 注：Rust 使用 char (Unicode scalar value)，已兼容
pub type Character = char;
pub type WideCharacter = char;

// === 3.5.3 Boolean ===
/* AdaRM A.1
 * 类型定义：type Boolean is (False, True);
 * 自动实现如下运算符：
 * function "=" (Left, Right : Boolean'Base) return Boolean;
 * function "/=" (Left, Right : Boolean'Base) return Boolean;
 * function "<" (Left, Right : Boolean'Base) return Boolean;
 * function "<=" (Left, Right : Boolean'Base) return Boolean;
 * function ">"(Left, Right : Boolean'Base) return Boolean;
 * function ">=" (Left, Right : Boolean'Base) return Boolean;
 */
define_enumeration! {
    name = Boolean,
    elems = [False, True],
    representation = u8,
    crate_path = "crate",
}

/// AdaRM A.1
/// function "and" (Left, Right : Boolean'Base) return Boolean;
impl std::ops::BitAnd for BooleanBase {
    type Output = BooleanBase;
    fn bitand(self, rhs: Self) -> Self::Output {
        if (*self as u8) & (*rhs as u8) != 0 {
            Self::from(BooleanInner::True)
        } else {
            Self::from(BooleanInner::False)
        }
    }
}

/// AdaRM A.1
/// function "or" (Left, Right : Boolean'Base) return Boolean;
impl std::ops::BitOr for BooleanBase {
    type Output = BooleanBase;
    fn bitor(self, rhs: Self) -> Self::Output {
        if (*self as u8) | (*rhs as u8) != 0 {
            Self::from(BooleanInner::True)
        } else {
            Self::from(BooleanInner::False)
        }
    }
}

/// AdaRM A.1
/// function "xor" (Left, Right : Boolean'Base) return Boolean;
impl std::ops::BitXor for BooleanBase {
    type Output = BooleanBase;
    fn bitxor(self, rhs: Self) -> Self::Output {
        if (*self as u8) ^ (*rhs as u8) != 0 {
            Self::from(BooleanInner::True)
        } else {
            Self::from(BooleanInner::False)
        }
    }
}

/// AdaRM A.1
/// function "not" (Right : Boolean'Base) return Boolean;
impl std::ops::Not for BooleanBase {
    type Output = BooleanBase;
    fn not(self) -> Self::Output {
        match *self {
            BooleanInner::False => Self::from(BooleanInner::True),
            BooleanInner::True => Self::from(BooleanInner::False),
        }
    }
}

// *root_integer, *universal_integer
pub type UniversalInteger = i64; // 按照 GNAT 标准如此，并且能保证效率，有时不得不用i128版本作为表示，但实际存储到值上仍然是i64(u64)的
pub type UniversalModular = u64; // 非Ada标准，仅用于适配
pub type UniversalBigModular = u128; // 非Ada标准，仅用于适配

// === 3.5.4 Integer, Natural, Positive ===
// 自动实现如下运算符：
/* function "=" (Left, Right : Integer'Base) return Boolean;
 * function "/=" (Left, Right : Integer'Base) return Boolean;
 * function "<" (Left, Right : Integer'Base) return Boolean;
 * function "<=" (Left, Right : Integer'Base) return Boolean;
 * function ">" (Left, Right : Integer'Base) return Boolean;
 * function ">=" (Left, Right : Integer'Base) return Boolean;
 * function "+" (Right : Integer'Base) return Integer'Base;
 * function "-" (Right : Integer'Base) return Integer'Base;
 * function "abs" (Right : Integer'Base) return Integer'Base;
 * function "+" (Left, Right : Integer'Base) return Integer'Base;
 * function "-" (Left, Right : Integer'Base) return Integer'Base;
 * function "*" (Left, Right : Integer'Base) return Integer'Base;
 * function "/" (Left, Right : Integer'Base) return Integer'Base;
 * function "rem" (Left, Right : Integer'Base) return Integer'Base;
 * function "mod" (Left, Right : Integer'Base) return Integer'Base;
 * function "**" (Left : Integer'Base; Right : Natural) return Integer'Base;
 */
define_signed_integer! {
    name = Integer,
    range = [i32::MIN, i32::MAX],
    inner_type = "i32",
    crate_path = "crate",
}

define_subtype! {
    name = Natural,
    type_path = Integer,
    type_from = Integer,
    type_kind = SignedInteger,
    range = [0, i32::MAX],
    crate_path = "crate",
}

define_subtype! {
    name = Positive,
    type_path = Integer,
    type_from = Integer,
    type_kind = SignedInteger,
    range = [1, i32::MAX],
    crate_path = "crate",
}

// === 3.5.7 Float ===
// 自动实现如下运算符：
/* function "=" (Left, Right : Float) return Boolean;
 * function "/=" (Left, Right : Float) return Boolean;
 * function "<"(Left, Right : Float) return Boolean;
 * function "<=" (Left, Right : Float) return Boolean;
 * function ">" (Left, Right : Float) return Boolean;
 * function ">=" (Left, Right : Float) return Boolean;
 * function "+" (Right : Float) return Float;
 * function "-" (Right : Float) return Float;
 * function "abs" (Right : Float) return Float;
 * function "+" (Left, Right : Float) return Float;
 * function "-" (Left, Right : Float) return Float;
 * function "*" (Left, Right : Float) return Float;
 * function "/" (Left, Right : Float) return Float;
 * function "**" (Left : Float; Right : Integer'Base) return Float;
 */
define_floating_point! {
    name = Float,
    digits = 6,
    inner_type = "f32",
    crate_path = "crate",
}

pub type UniversalReal = f64;

// === 3.6.3 String, Wide_String ===
define_array! {
    name = String,
    component_type = crate::standard::Character,
    dim = 1,
    crate_path = "crate",
}

impl From<&str> for String {
    fn from(value: &str) -> Self {
        Self(value.chars().collect())
    }
}

impl std::fmt::Display for String {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for &c in self.iter() {
            write!(f, "{}", c)?;
        }
        Ok(())
    }
}

define_array! {
    name = WideString,
    component_type = crate::standard::WideCharacter,
    dim = 1,
    crate_path = "crate",
}

impl From<&str> for WideString {
    fn from(value: &str) -> Self {
        Self(value.chars().collect())
    }
}

impl std::fmt::Display for WideString {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for &c in self.iter() {
            write!(f, "{}", c)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Scalar;
    use crate::constraint::RangeConstraint;

    /// 测试 Natural 的值域约束
    #[test]
    fn test_natural_range_bounds() {
        // 测试下界
        let min_value = Natural::first();
        assert_eq!(min_value.0, 0, "Natural 的下界应该是 0");

        // 测试上界
        let max_value = Natural::last();
        assert_eq!(max_value.0, i32::MAX, "Natural 的上界应该是 i32::MAX");

        // 测试范围对象
        let range = <Natural as Scalar>::range();
        assert_eq!(range.start().0, 0);
        assert_eq!(range.end().0, i32::MAX);
    }

    /// 测试从有效的 IntegerBase 创建 Natural
    #[test]
    fn test_natural_creation_from_valid_integer_base() {
        // 创建有效的 Natural 值
        let zero = Natural::from(0);
        assert_eq!(*zero, 0);

        let positive = Natural::from(100);
        assert_eq!(*positive, 100);

        let max_natural = Natural::from(i32::MAX);
        assert_eq!(*max_natural, i32::MAX);
    }

    /// 测试从无效的 IntegerBase 创建 Natural 应该panic
    #[test]
    #[should_panic(expected = "Constraint_Error")]
    fn test_natural_creation_from_negative_integer_base() {
        // 尝试创建超出范围的 Natural（负数）
        let _negative = Natural::from(-1);
    }

    /// 测试 Natural 的 Deref 实现
    #[test]
    fn test_natural_deref() {
        let natural = Natural::from(42);

        // 通过 Deref 访问底层 IntegerBase
        let deref_value: &IntegerInner = &*natural;
        assert_eq!(*deref_value, 42);

        // 验证可以访问 IntegerBase 的字段
        let first = IntegerBase::first();
        assert_eq!(first.0, i32::MIN);
    }

    /// 测试 Natural 与 IntegerBase 的类型兼容性
    #[test]
    fn test_natural_integer_base_compatibility() {
        let natural1 = Natural::from(10);
        let natural2 = Natural::from(20);

        // 通过 Deref，Natural 可以访问 IntegerBase 的操作
        let base1: IntegerBase = natural1.cast();
        let base2: IntegerBase = natural2.cast();

        // 验证底层值相等
        assert_eq!(base1, IntegerBase(10));
        assert_eq!(base2, IntegerBase(20));
    }

    /// 测试 Natural 的 PartialOrd 实现
    #[test]
    fn test_natural_ordering() {
        let small = Natural::from(5);
        let large = Natural::from(10);

        assert!(small < large);
        assert!(large > small);
        assert_eq!(small, small);
        assert_ne!(small, large);
    }

    /// 测试 Natural 的克隆和复制语义
    #[test]
    fn test_natural_copy_semantics() {
        let natural1 = Natural::from(42);
        let natural2 = natural1; // Copy trait
        let natural3 = natural1.clone();

        assert_eq!(natural1, natural2);
        assert_eq!(natural2, natural3);
    }

    /// 测试 Natural 的 Debug 输出
    #[test]
    fn test_natural_debug_output() {
        let natural = Natural::from(100);
        let debug_str = format!("{:?}", natural);
        assert!(debug_str.contains("Natural"));
    }

    /// 综合测试：验证 Natural 是 IntegerBase 的有效子类型
    #[test]
    fn test_natural_subtype_semantics() {
        // 1. Natural 的范围是 IntegerBase 范围的子集
        let natural_min = Natural::first();
        let natural_max = Natural::last();
        let base_min = IntegerBase::first();
        let base_max = IntegerBase::last();

        assert!(natural_min >= base_min, "Natural 的最小值应该 >= IntegerBase 的最小值");
        assert!(natural_max <= base_max, "Natural 的最大值应该 <= IntegerBase 的最大值");

        // 2. 在 Natural 范围内的 IntegerBase 值可以成功转换
        for value in &[0, 1, 100, i32::MAX] {
            let base = IntegerBase(*value);
            let natural = base.cast::<Natural>();
            assert_eq!(*natural, *value);
        }

        // 3. Natural 值必须在其定义的范围内
        let natural = Natural::from(50);
        let base: IntegerBase = natural.cast();
        assert!(
            base >= natural_min && base <= natural_max,
            "Natural 值必须在定义的范围内"
        );
    }

    /// 测试边界情况：最大有效值
    #[test]
    fn test_natural_max_boundary() {
        let max_natural = Natural::from(i32::MAX);
        assert_eq!(*max_natural, i32::MAX);

        // 验证这是最大值
        let as_base: IntegerBase = max_natural.cast();
        assert_eq!(as_base, Natural::last());
    }

    /// 测试边界情况：最小有效值
    #[test]
    fn test_natural_min_boundary() {
        let min_natural = Natural::from(0);
        assert_eq!(*min_natural, 0);

        // 验证这是最小值
        let as_base: IntegerBase = min_natural.cast();
        assert_eq!(as_base, Natural::first());
    }

    /// 测试 Natural 中的 RangeConstraint 特性
    #[test]
    fn test_natural_range_constraint_trait() {
        // 通过 RangeConstraint 特性验证
        let range = <Natural as RangeConstraint>::range();
        assert_eq!(*range.start(), 0);
        assert_eq!(*range.end(), i32::MAX);

        // 验证约束检查
        <Natural as RangeConstraint>::validate(&IntegerBase(50));
        // 下面这行应该 panic，所以用 should_panic 测试
    }

    /// 测试验证约束外的值会 panic
    #[test]
    #[should_panic(expected = "Constraint_Error")]
    fn test_natural_constraint_violation() {
        // 尝试验证不在 Natural 范围内的值
        <Natural as RangeConstraint>::validate(&IntegerBase(-1));
    }

    /// 测试在各种场景下创建大量 Natural 值
    #[test]
    fn test_natural_creation_sequence() {
        let values: Vec<Natural> = (0..100).map(|i| Natural::from(i)).collect();

        for (i, natural) in values.iter().enumerate() {
            assert_eq!(**natural, i as i32);
        }
    }

    /// 测试 Integer、Natural、Positive 之间的互操作算术
    #[test]
    fn test_integer_natural_positive_interoperation() {
        let i = Integer::from(20);
        let n = Natural::from(5);
        let p = Positive::from(3);

        let sum: IntegerBase = i + n;
        assert_eq!(sum, IntegerBase(25));

        let mixed: IntegerBase = i + n * p - (i / n) + (-p);
        assert_eq!(mixed, IntegerBase(20 + 5 * 3 - 20 / 5 - 3));

        let natural_plus_positive: IntegerBase = n + p;
        assert_eq!(natural_plus_positive, IntegerBase(8));

        let positive_times_integer: IntegerBase = p * i;
        assert_eq!(positive_times_integer, IntegerBase(3 * 20));
    }
}

use std::ops::RangeInclusive;

use crate::standard;

/// 用于标量（Scalar）类型的约束
/// # Ada Reference
/// - **Source**: Ada Reference Manual 95, Section 3.5 (Scalar Types)
/// - **Feature**: 用于约束某个标量子类型的范围
///
/// # Examples
/// ```
/// struct Integer(i32);
/// impl RangeConstraint for Integer {
///     type Inner = i32;
///     fn range() -> RangeInclusive<Self::Inner> {
///         i32::MIN..=i32::MAX;
///     }
/// ```
pub trait RangeConstraint {
    /// 内部数值类型，需要支持PartialOrd以允许比较
    type Inner: PartialOrd;
    /// 值域，用于约束传入的内部值
    /// Describe this function.
    ///
    /// # Returns
    ///
    /// - `RangeInclusive<Self::Inner>` - 该约束的值域
    ///
    /// # Examples
    ///
    /// ```
    /// struct Integer(i32);
    /// impl RangeConstraint for Integer {
    ///     type Inner = i32;
    ///     fn range() -> RangeInclusive<Self::Inner> {
    ///        i32::MIN..=i32::MAX;
    ///     }
    /// }
    ///
    /// let _ = range();
    /// ```
    fn range() -> RangeInclusive<Self::Inner>;

    /// 验证传入的内部值是否符合约束
    ///
    /// # Arguments
    ///
    /// - `value` (`&Self::Inner`) - 内部类型的值.
    ///
    /// # Examples
    ///
    /// ```
    /// struct Integer(i32);
    /// impl RangeConstraint for Integer {
    ///     type Inner = i32;
    ///     fn range() -> RangeInclusive<Self::Inner> {
    ///        i32::MIN..=i32::MAX;
    ///     }
    /// }
    /// let val = 100_i32;
    /// <Integer as RangeConstraint>::validate(&val);
    /// Integer::validate(&val); // 如果 use RangeConstraint;
    /// ```
    fn validate(value: &Self::Inner) {
        assert!(Self::range().contains(value), "Constraint_Error");
    }
}

pub trait DigitsConstraint {
    /// 返回精度约束
    ///
    /// # Returns
    ///
    /// - `standard::UniversalInteger` - 精度约束值
    ///
    /// # Examples
    ///
    /// ```
    /// struct Float(f32);
    /// impl DigitsConstraint for Float {
    ///     fn digits() -> standard::UniversalInteger {
    ///         6 as standard::UniversalInteger
    ///     }
    /// }
    /// assert_eq!(<Float as DigitsConstraint>::digits() , 6);
    /// assert_eq!(Float::digits() , 6);
    /// ```
    fn digits() -> standard::UniversalInteger;

    /// 验证传入的值类型是否符合约束，考虑精度表示，
    /// 高精度的表示能够容纳低精度的表示（从有效位数
    /// 上讲都是可容纳的，不会丢失精度，但高精度转低
    /// 精度不允许，会丢失实际精度）
    ///
    /// # Arguments
    ///
    /// - `value` (`&T`) - 需要检查的子类型值.
    ///
    /// # Examples
    ///
    /// ```
    /// struct Float(f32);
    /// impl DigitsConstraint for Float {
    ///     fn digits() -> standard::UniversalInteger {
    ///         6 as standard::UniversalInteger
    ///     }
    /// }
    ///
    /// struct FloatConstrained(f32);
    /// impl DigitsConstraint for FloatConstrained {
    ///     fn digits() -> standard::UniversalInteger {
    ///         5 as standard::UniversalInteger
    ///     }
    /// }
    ///
    /// let v_6: Float = 10.0.into();
    /// let v_5: FloatConstrainted = 10.0.into()
    /// <Float as DigitsConstraint>::validate(&v_5);
    /// ```
    fn validate<T: DigitsConstraint>(value: &T) {
        assert!(T::digits() <= Self::digits(), "Constraint_Error");
    }
}

pub trait DeltaConstraint {}

pub trait IndexConstraint {
    fn shape() -> Vec<standard::UniversalModular>;

    /// AdaRM 4.6
    /// - Array Type Conversion
    ///   - If the target subtype is a constrained array subtype, then a check is made that the length of
    ///     each dimension of the value of the operand equals the length of the corresponding
    ///     dimension of the target subtype. The bounds of the result are those of the target subtype.
    ///   - If the target subtype is an unconstrained array subtype, then the bounds of the result are
    ///     obtained by converting each bound of the value of the operand to the corresponding index
    ///     type of the target type. For each nonnull index range, a check is made that the bounds of the
    ///     range belong to the corresponding index subtype.
    ///   - In either array case, the value of each component of the result is that of the matching
    ///     component of the operand value (see 4.5.2).
    fn validate(value_shape: &[standard::UniversalModular]) {
        let expected = Self::shape();
        assert_eq!(value_shape.len(), expected.len(), "dimension mismatch");
        for (&v, &e) in value_shape.iter().zip(expected.iter()) {
            assert_eq!(v, e, "Constraint_Error");
        }
    }
}

pub trait DiscriminantConstraint {
    type Contraint;
}

use crate::standard;
use std::ops::RangeInclusive;

pub trait Scalar {
    type Inner;
    type Base: PartialEq + PartialOrd + Copy + Clone;
    /// AdaRM 3.5: S'First denotes the lower bound of the range of S. The value of this attribute is of the type of S.
    fn first() -> Self::Inner;

    /// AdaRM 3.5: S'Last denotes the upper bound of the range of S. The value of this attribute is of the type of S.
    fn last() -> Self::Inner;

    /// AdaRM 3.5: S'Range is equivalent to the range S'First .. S'Last.
    fn range() -> RangeInclusive<Self::Inner>;

    // AdaRM 3.5: S'Base denotes an unconstrained subtype of the type of S. This unconstrained subtype is called the base subtype of the type.
    // 使用 type Base来代指 S'Base

    /// AdaRM 3.5:
    /// S'Min denotes a function with the following specification:
    ///     function S'Min(Left, Right : S'Base)
    ///         return S'Base
    /// The function returns the lesser of the values of the two parameters.
    /// NOTE: 在实现层上，此处的Base并不支持Ord，其排序是不够安全的，所以在Real类型的实现中我会提供一个新的排序版本
    fn min(left: Self::Base, right: Self::Base) -> Self::Base;

    /// AdaRM 3.5:
    /// S'Max denotes a function with the following specification:
    ///     function S'Max(Left, Right : S'Base)
    ///         return S'Base
    /// The function returns the greater of the values of the two parameters.
    /// NOTE: 在实现层上，此处的Base并不支持Ord，其排序是不够安全的，所以在Real类型的实现中我会提供一个新的排序版本
    fn max(left: Self::Base, right: Self::Base) -> Self::Base;

    /// AdaRM 3.5:
    /// S'Succ denotes a function with the following specification:
    ///     function S'Succ(Arg : S'Base)
    ///         return S'Base
    /// For an enumeration type, the function returns the value whose position number is one more
    /// than that of the value of Arg; Constraint_Error is raised if there is no such value of the type.
    /// For an integer type, the function returns the result of adding one to the value of Arg. For a
    /// fixed point type, the function returns the result of adding small to the value of Arg. For a
    /// floating point type, the function returns the machine number (as defined in 3.5.7)
    /// immediately above the value of Arg; Constraint_Error is raised if there is no such machine
    /// number.
    fn succ(arg: Self::Base) -> Self::Base;

    /// AdaRM 3.5:
    /// S'Pred denotes a function with the following specification:
    ///     function S'Pred(Arg : S'Base)
    ///         return S'Base
    /// For an enumeration type, the function returns the value whose position number is one less
    /// than that of the value of Arg; Constraint_Error is raised if there is no such value of the type.
    /// For an integer type, the function returns the result of subtracting one from the value of Arg.
    /// For a fixed point type, the function returns the result of subtracting small from the value of
    /// Arg. For a floating point type, the function returns the machine number (as defined in 3.5.7)
    /// immediately below the value of Arg; Constraint_Error is raised if there is no such machine
    /// number.
    fn pred(arg: Self::Base) -> Self::Base;

    /// S'Wide_Image denotes a function with the following specification:
    ///     function S'Wide_Image(Arg : S'Base)
    ///         return Wide_String
    /// The function returns an image of the value of Arg, that is, a sequence of characters
    /// representing the value in display form. The lower bound of the result is one.
    /// The image of an integer value is the corresponding decimal literal, without underlines,
    /// leading zeros, exponent, or trailing spaces, but with a single leading character that is either
    /// a minus sign or a space.
    /// The image of an enumeration value is either the corresponding identifier in upper case or
    /// the corresponding character literal (including the two apostrophes); neither leading nor
    /// trailing spaces are included. For a nongraphic character (a value of a character type that
    /// has no enumeration literal associated with it), the result is a corresponding language-defined
    /// or implementation-defined name in upper case (for example, the image of the nongraphic
    /// character identified as nul is ‘‘NUL’’ — the quotes are not part of the image).
    /// The image of a floating point value is a decimal real literal best approximating the value
    /// (rounded away from zero if halfway between) with a single leading character that is either a
    /// minus sign or a space, a single digit (that is nonzero unless the value is zero), a decimal
    /// point, S'Digits–1 (see 3.5.8) digits after the decimal point (but one if S'Digits is one), an
    /// upper case E, the sign of the exponent (either + or –), and two or more digits (with leading
    /// zeros if necessary) representing the exponent. If S'Signed_Zeros is True, then the leading
    /// character is a minus sign for a negatively signed zero.
    /// The image of a fixed point value is a decimal real literal best approximating the value
    /// (rounded away from zero if halfway between) with a single leading character that is either a
    /// minus sign or a space, one or more digits before the decimal point (with no redundant
    /// leading zeros), a decimal point, and S'Aft (see 3.5.10) digits after the decimal point.
    fn wide_image(arg: Self::Base) -> standard::WideString;

    /// S'Image denotes a function with the following specification:
    ///     function S'Image(Arg : S'Base)
    ///         return String
    /// The function returns an image of the value of Arg as a String. The lower bound of the result
    /// is one. The image has the same sequence of graphic characters as that defined for
    /// S'Wide_Image if all the graphic characters are defined in Character; otherwise the sequence
    /// of characters is implementation defined (but no shorter than that of S'Wide_Image for the
    /// same value of Arg).
    fn image(arg: Self::Base) -> standard::String;
}

pub trait Enumeration
where
    Self: Scalar,
{
    /// AdaRM 3.5.5:
    /// S'Pos denotes a function with the following specification:
    ///     function S'Pos(Arg : S'Base)
    ///         return universal_integer
    /// This function returns the position number of the value of Arg, as a value of type
    /// universal_integer.
    fn pos(arg: Self::Base) -> standard::UniversalInteger;

    /// AdaRM 3.5.5
    /// S'Val denotes a function with the following specification:
    ///     function S'Val(Arg : universal_integer)
    ///         return S'Base
    /// This function returns a value of the type of S whose position number equals the value of
    /// Arg. For the evaluation of a call on S'Val, if there is no value in the base range of its type
    /// with the given position number, Constraint_Error is raised.
    fn val(arg: standard::UniversalInteger) -> Self::Base;
}

pub trait SignedInteger
where
    Self: Scalar,
{
    /// AdaRM 3.5.5:
    /// S'Pos denotes a function with the following specification:
    ///     function S'Pos(Arg : S'Base)
    ///         return universal_integer
    /// This function returns the position number of the value of Arg, as a value of type
    /// universal_integer.
    fn pos(arg: Self::Base) -> standard::UniversalInteger;

    /// AdaRM 3.5.5
    /// S'Val denotes a function with the following specification:
    ///     function S'Val(Arg : universal_integer)
    ///         return S'Base
    /// This function returns a value of the type of S whose position number equals the value of
    /// Arg. For the evaluation of a call on S'Val, if there is no value in the base range of its type
    /// with the given position number, Constraint_Error is raised.
    fn val(arg: standard::UniversalInteger) -> Self::Base;
}

pub trait Modular
where
    Self: Scalar,
{
    /// AdaRM 3.5.4: S'Modulus yields the modulus of the type of S, as a value of the type universal_integer.
    fn modulus() -> standard::UniversalBigModular;

    /// AdaRM 3.5.5:
    /// S'Pos denotes a function with the following specification:
    ///     function S'Pos(Arg : S'Base)
    ///         return universal_integer
    /// This function returns the position number of the value of Arg, as a value of type
    /// universal_integer.
    fn pos(arg: Self::Base) -> standard::UniversalModular;

    /// AdaRM 3.5.5
    /// S'Val denotes a function with the following specification:
    ///     function S'Val(Arg : universal_integer)
    ///         return S'Base
    /// This function returns a value of the type of S whose position number equals the value of
    /// Arg. For the evaluation of a call on S'Val, if there is no value in the base range of its type
    /// with the given position number, Constraint_Error is raised.
    fn val(arg: standard::UniversalModular) -> Self::Base;
}

pub trait FloatingPoint
where
    Self: Scalar,
{
    /// AdaRM 3.5.8:
    /// S'Digits denotes the requested decimal precision for the subtype S. The value of this
    /// attribute is of the type universal_integer. The requested decimal precision of the base
    /// subtype of a floating point type T is defined to be the largest value of d for which
    /// ceiling(d * log(10) / log(T'Machine_Radix)) + g <= T'Model_Mantissa
    /// where g is 0 if Machine_Radix is a positive power of 10 and 1 otherwise.
    fn digits() -> standard::UniversalInteger;
}

pub trait Array {
    /// AdaRM 3.6.2
    /// A'First denotes the lower bound of the first index range; its type is the corresponding index type.
    /// A'First(N) denotes the lower bound of the N-th index range; its type is the corresponding index type.
    fn first(n: standard::UniversalInteger) -> standard::UniversalModular;

    /// AdaRM 3.6.2
    /// A'Last denotes the upper bound of the first index range; its type is the corresponding index type.
    /// A'Last(N) denotes the upper bound of the N-th index range; its type is the corresponding index type.
    fn last(n: standard::UniversalInteger) -> standard::UniversalModular;

    /// AdaRM 3.6.2
    /// A'Range is equivalent to the range A'First .. A'Last, except that the prefix A is only evaluated once.
    /// A'Range(N) is equivalent to the range A'First(N) .. A'Last(N), except that the prefix A is only evaluated once.
    fn range(n: standard::UniversalInteger) -> RangeInclusive<standard::UniversalModular>;

    /// AdaRM 3.6.2
    /// A'Length denotes the number of values of the first index range (zero for a null range); its type is universal_integer.
    /// A'Length(N) denotes the number of values of the N-th index range (zero for a null range); its type is universal_integer.
    fn length(n: standard::UniversalInteger) -> standard::UniversalModular;

    /// Extension: 维度的数量（number of dimensions）。
    ///
    /// 非 Ada 标准属性。提供此方法是为了让 `Array` trait 的实现类型可以便捷地查询数组共有多少维，
    /// 而不需要引入外部元数据。对于一维数组返回 1，二维返回 2，以此类推。
    fn ndim() -> standard::UniversalModular;

    /// Extension: 各维度的长度列表，等价于 `[Length(0), Length(1), ..., Length(ndim-1)]`。
    ///
    /// 非 Ada 标准属性。默认实现基于 [`ndim`] 和 [`length`] 组合得出，实现者无需手动覆盖。
    /// 提供此方法是为了让 `Array` trait 更实用：一次调用即可获知数组在各维度上的规模分布，
    /// 便于边界检查、遍历展开、代码生成等场景直接使用。
    fn shape() -> Vec<standard::UniversalModular> {
        (0..Self::ndim())
            .map(|i| Self::length(i as standard::UniversalInteger))
            .collect()
    }
}

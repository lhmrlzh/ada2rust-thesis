use proc_macro2::TokenStream;
use quote::quote;

use crate::codegen::common::{CodeGen, CodeGenError};
use crate::config::{
    ArrayConfig, ConstraintConfig, EnumerationConfig, FloatingPointConfig, ModularConfig, RecordConfig,
    SignedIntegerConfig, SubtypeConfig, TypeKind,
};

/*
 * 4.4 表达式
 * 实现许可：
 * For the evaluation of a primary that is a name denoting an object of an unconstrained numeric subtype, if
 * the value of the object is outside the base range of its type, the implementation may either raise
 * Constraint_Error or return the value of the object.
 * 在本实现中选择直接抛出Constraint_Error
 */

/*
 * Ada Attributes的相关设计
 * 1. S'First：For every scalar subtype S:
 *    S'First denotes the lower bound of the range of S. The value of this attribute is of the type of
 *    S. See 3.5.
 *    考虑到S'Base实际上是无约束的S类型的子类型，其具有最大的值域，用其代表S是可行的，并且不会因为进一步提取出
 *    内部的值而导致类型安全失效（因为TypeInner只是一个别名而已）
 *    接口：fn first() -> Self::Base;
 * 2. S'Last: For every scalar subtype S:
 *    S'Last denotes the upper bound of the range of S. The value of this attribute is of the type of
 *    S. See 3.5.
 *    设计理念同1
 *    接口：fn last() -> Self::Base;
 */

pub struct EnumerationGen;

impl CodeGen for EnumerationGen {
    type Config = EnumerationConfig;
    fn generate(config: &Self::Config) -> Result<TokenStream, CodeGenError> {
        let name = &config.name;
        let name_base = quote::format_ident!("{}Base", name);
        let name_trait = quote::format_ident!("{}Subtype", name);
        let name_inner = quote::format_ident!("{}Inner", name);
        let name_repr = quote::format_ident!("{}Repr", name);
        let representation = &config.representation;
        let crate_path = &config.crate_path;

        // 直接模式匹配提取数据
        let enum_elems = match &config.elems {
            syn::Expr::Array(arr) if !arr.elems.is_empty() => &arr.elems,
            syn::Expr::Array(_) => return Err(CodeGenError::InvalidConfig("Empty enumeration".into())),
            _ => unreachable!(),
        };

        // 检查枚举量大小是否超界
        let repr_str = quote!(#representation).to_string();
        check_enum_elems_len(enum_elems.len(), &repr_str)?;

        let values_with_index: Vec<_> = enum_elems
            .iter()
            .enumerate()
            .map(|(id, expr)| {
                let id_lit_str = format!("{}{}", id, repr_str);
                let id_lit = syn::LitInt::new(&id_lit_str, proc_macro2::Span::call_site());
                quote! { #expr = #id_lit }
            })
            .collect();

        // 计算值域
        let first = &enum_elems[0];
        let last = &enum_elems[enum_elems.len() - 1];

        let trait_decl = quote! {
            type #name_repr = #representation;
            pub trait #name_trait
            where
                Self: std::ops::Deref<Target = #name_inner> + Sized,
            {
                /// transform
                #[inline]
                fn cast<U>(self) -> U
                where
                    U: From<#name_inner>
                {
                    U::from(*self)
                }
            }
        };

        let display_match_arms: Vec<_> = enum_elems
            .iter()
            .map(|elem| quote! { Self::#elem => write!(f, stringify!(#elem)) })
            .collect();

        let inner_impl = quote! {
            #[repr(#representation)]
            #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
            pub enum #name_inner {
                #(#values_with_index),*
            }

            impl #name_inner {
                #[inline]
                pub const fn first() -> Self {
                    Self::#first
                }
                #[inline]
                pub const fn last() -> Self {
                    Self::#last
                }
            }

            impl From<#name_repr> for #name_inner {
                #[inline]
                fn from(value: #name_repr) -> Self {
                    Self::try_from(value).expect("Constraint_Error")
                }
            }

            impl std::fmt::Display for #name_inner {
                fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                    match self { #(#display_match_arms),* }
                }
            }
        };

        // 构建 Image/Wide_Image 的 match 分支
        let image_match_arms: Vec<_> = enum_elems
            .iter()
            .map(|elem| {
                let is_char_lit = matches!(elem, syn::Expr::Lit(lit) if matches!(lit.lit, syn::Lit::Char(_)));
                let image_str = if is_char_lit {
                    let s = quote!(#elem).to_string();
                    s.trim_matches('"').to_string()
                } else {
                    quote!(#elem).to_string().to_uppercase()
                };
                quote! { #name_inner::#elem => #image_str.into() }
            })
            .collect();

        let base_impl = generate_enumeration_basic_subtype(
            &name_base,
            &name_inner,
            &name_base,
            &name_trait,
            &name_repr,
            &crate_path,
            &image_match_arms,
        );

        let first_subytpe_impl = generate_enumeration_subtype(
            &name,
            &name_inner,
            &name_base,
            &name_base,
            &name_trait,
            &ConstraintConfig::Empty,
            &crate_path,
        );

        let result = quote! {
            #trait_decl
            #inner_impl
            #base_impl
            #first_subytpe_impl
        };

        Ok(result)
    }
}

fn check_enum_elems_len(len: usize, repr_str: &str) -> Result<(), CodeGenError> {
    let max_value_for_repr = match repr_str {
        "u8" => 256u64,
        "u16" => 65536u64,
        "u32" => 4294967296u64,
        _ => {
            return Err(CodeGenError::InvalidConfig(format!(
                "Invalid enum representation type: {}",
                repr_str
            )));
        }
    };

    if len as u64 > max_value_for_repr {
        Err(CodeGenError::InvalidConfig(format!(
            "Enumeration has {} elements, but {} can only represent up to {}",
            len, repr_str, max_value_for_repr
        )))
    } else {
        Ok(())
    }
}

fn generate_enumeration_basic_subtype(
    name: &impl quote::ToTokens,
    name_inner: &impl quote::ToTokens,
    name_base: &impl quote::ToTokens,
    name_trait: &impl quote::ToTokens,
    representation: &impl quote::ToTokens,
    crate_path: &syn::Path,
    image_match_arms: &[TokenStream],
) -> TokenStream {
    let image_body = if image_match_arms.is_empty() {
        quote! { String::new() }
    } else {
        quote! { match *arg { #(#image_match_arms),* } }
    };

    quote! {
        #[derive(Debug, Clone, Copy)]
        pub struct #name(#name_inner);

        impl #name {
            #[inline]
            pub fn new(v: #name_inner) -> Self {
                Self(v)
            }
        }

        impl std::ops::Deref for #name {
            type Target = #name_inner;

            #[inline]
            fn deref(&self) -> &Self::Target {
                &self.0
            }
        }

        impl std::fmt::Display for #name {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                std::fmt::Display::fmt(&self.0, f)
            }
        }

        impl From<#name_inner> for #name {
            #[inline]
            fn from(value: #name_inner) -> Self {
                Self::new(value)
            }
        }

        impl<T: #name_trait> PartialEq<T> for #name {
            #[inline]
            fn eq(&self, other: &T) -> bool { self.0 == **other }
        }
        impl PartialEq<#name_inner> for #name {
            #[inline]
            fn eq(&self, other: &#name_inner) -> bool { self.0 == *other }
        }
        impl Eq for #name {}

        impl<T: #name_trait> PartialOrd<T> for #name {
            #[inline]
            fn partial_cmp(&self, other: &T) -> Option<std::cmp::Ordering> { self.0.partial_cmp(&**other) }
        }
        impl PartialOrd<#name_inner> for #name {
            #[inline]
            fn partial_cmp(&self, other: &#name_inner) -> Option<std::cmp::Ordering> { self.0.partial_cmp(other) }
        }
        impl Ord for #name {
            #[inline]
            fn cmp(&self, other: &Self) -> std::cmp::Ordering { self.0.cmp(&other.0) }
        }

        impl #crate_path::Scalar for #name {
            type Inner = #name_inner;
            type Base = #name_base;

            #[inline]
            fn first() -> Self::Inner {
                #name_inner::first()
            }

            #[inline]
            fn last() -> Self::Inner {
                #name_inner::last()
            }

            #[inline]
            fn range() -> std::ops::RangeInclusive<Self::Inner> {
                Self::first()..=Self::last()
            }

            #[inline]
            fn min(left: Self::Base, right: Self::Base) -> Self::Base {
                if left < right { left } else { right }
            }

            #[inline]
            fn max(left: Self::Base, right: Self::Base) -> Self::Base {
                if left > right { left } else { right }
            }

            #[inline]
            fn succ(arg: Self::Base) -> Self::Base {
                let next = (*arg as #representation).checked_add(1).expect("Constrain_Error");
                #name_base(#name_inner::from((*arg as #representation) + 1))
            }

            #[inline]
            fn pred(arg: Self::Base) -> Self::Base {
                let prev = (*arg as #representation).checked_sub(1).expect("Constrain_Error");
                #name_base(#name_inner::from((*arg as #representation) - 1))
            }

            #[inline]
            fn image(arg: Self::Base) -> #crate_path::standard::String {
                #image_body
            }

            #[inline]
            fn wide_image(arg: Self::Base) -> #crate_path::standard::WideString {
                let _img: #crate_path::standard::String = #image_body;
                #crate_path::standard::WideString::from(format!("{}", _img).as_str())
            }
        }

        impl #crate_path::Enumeration for #name {
            #[inline]
            fn pos(arg: Self::Base) -> #crate_path::standard::UniversalInteger {
                *arg as #crate_path::standard::UniversalInteger
            }

            #[inline]
            fn val(arg: #crate_path::standard::UniversalInteger) -> Self::Base {
                let min = <Self as #crate_path::Scalar>::first() as #crate_path::standard::UniversalInteger;
                let max = <Self as #crate_path::Scalar>::last() as #crate_path::standard::UniversalInteger;
                assert!((min..=max).contains(&arg), "Constraint_Error");
                #name_base(#name_inner::from(arg as #representation))
            }
        }

        impl #name_trait for #name {}
    }
}

fn generate_enumeration_subtype(
    name: &impl quote::ToTokens,
    name_inner: &impl quote::ToTokens,
    name_base: &impl quote::ToTokens,
    name_from: &impl quote::ToTokens,
    name_trait: &impl quote::ToTokens,
    constraint: &ConstraintConfig,
    crate_path: &syn::Path,
) -> TokenStream {
    let (first, last) = match constraint {
        ConstraintConfig::Empty => (
            quote! { <#name_from as #crate_path::Scalar>::first() },
            quote! { <#name_from as #crate_path::Scalar>::last() },
        ),
        ConstraintConfig::Derived { .. } => {
            return quote! {
                type #name = #name_from;
            };
        }
        ConstraintConfig::Range(first, last) => (quote! { #name_inner::#first }, quote! { #name_inner::#last }),
        _ => unreachable!("Enumeration Only Support the Constraint: Empty, Derived, Range"),
    };

    quote! {
        #[derive(Debug, Clone, Copy)]
        pub struct #name(#name_inner);

        impl #name {
            #[inline]
            pub fn new(v: #name_inner) -> Self {
                <Self as #crate_path::constraint::RangeConstraint>::validate(&v);
                Self(v)
            }
        }

        impl std::ops::Deref for #name {
            type Target = #name_inner;
            #[inline]
            fn deref(&self) -> &Self::Target {
                &self.0
            }
        }

        impl std::fmt::Display for #name {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                std::fmt::Display::fmt(&self.0, f)
            }
        }

        impl From<#name_inner> for #name {
            #[inline]
            fn from(value: #name_inner) -> Self {
                Self::new(value)
            }
        }

        impl<T: #name_trait> PartialEq<T> for #name {
            #[inline]
            fn eq(&self, other: &T) -> bool { self.0 == **other }
        }
        impl PartialEq<#name_inner> for #name {
            #[inline]
            fn eq(&self, other: &#name_inner) -> bool { self.0 == *other }
        }
        impl Eq for #name {}

        impl<T: #name_trait> PartialOrd<T> for #name {
            #[inline]
            fn partial_cmp(&self, other: &T) -> Option<std::cmp::Ordering> { self.0.partial_cmp(&**other) }
        }
        impl PartialOrd<#name_inner> for #name {
            #[inline]
            fn partial_cmp(&self, other: &#name_inner) -> Option<std::cmp::Ordering> { self.0.partial_cmp(other) }
        }
        impl Ord for #name {
            #[inline]
            fn cmp(&self, other: &Self) -> std::cmp::Ordering { self.0.cmp(&other.0) }
        }

        impl #crate_path::Scalar for #name {
            type Inner = #name_inner;
            type Base = #name_base;
            #[inline]
            fn first() -> Self::Inner {
                #first
            }
            #[inline]
            fn last() -> Self::Inner {
                #last
            }
            #[inline]
            fn range() -> std::ops::RangeInclusive<Self::Inner> {
                Self::first()..=Self::last()
            }
            #[inline]
            fn min(left: Self::Base, right: Self::Base) -> Self::Base {
                <#name_base as #crate_path::Scalar>::min(left, right)
            }
            #[inline]
            fn max(left: Self::Base, right: Self::Base) -> Self::Base {
                <#name_base as #crate_path::Scalar>::max(left, right)
            }
            #[inline]
            fn succ(arg: Self::Base) -> Self::Base {
                <#name_base as #crate_path::Scalar>::succ(arg)
            }
            #[inline]
            fn pred(arg: Self::Base) -> Self::Base {
                <#name_base as #crate_path::Scalar>::pred(arg)
            }
            #[inline]
            fn image(arg: Self::Base) -> #crate_path::standard::String {
                <#name_base as #crate_path::Scalar>::image(arg)
            }
            #[inline]
            fn wide_image(arg: Self::Base) -> #crate_path::standard::WideString {
                <#name_base as #crate_path::Scalar>::wide_image(arg)
            }
        }

        impl #crate_path::Enumeration for #name {
            #[inline]
            fn pos(arg: Self::Base) -> #crate_path::standard::UniversalInteger {
                <#name_base as #crate_path::Enumeration>::pos(arg)
            }
            #[inline]
            fn val(arg: #crate_path::standard::UniversalInteger) -> Self::Base {
                <#name_base as #crate_path::Enumeration>::val(arg)
            }
        }

        impl #name_trait for #name {}

        impl #crate_path::constraint::RangeConstraint for #name {
            type Inner = #name_inner;
            #[inline]
            fn range() -> std::ops::RangeInclusive<Self::Inner> {
                <Self as #crate_path::Scalar>::range()
            }
        }
    }
}
pub struct SignedIntegerGen;

impl CodeGen for SignedIntegerGen {
    type Config = SignedIntegerConfig;
    fn generate(config: &Self::Config) -> Result<TokenStream, CodeGenError> {
        let name = &config.name;
        let inner_type = &config.inner_type;
        let name_base = quote::format_ident!("{}Base", name);
        let name_trait = quote::format_ident!("{}Subtype", name);
        let name_inner = quote::format_ident!("{}Inner", name);
        let range = match &config.range {
            syn::Expr::Array(arr) => ConstraintConfig::Range(arr.elems[0].clone(), arr.elems[1].clone()),
            _ => unreachable!(),
        };
        let crate_path = &config.crate_path;

        let trait_decl = quote! {
            type #name_inner = #inner_type;

            pub trait #name_trait
            where
                Self: std::ops::Deref<Target = #name_inner> + Sized,
            {
                /// transform
                #[inline]
                fn cast<U>(self) -> U
                where
                    U: From<#name_inner>
                {
                    U::from(*self)
                }
            }
        };

        let base_impl =
            generate_signed_integer_basic_subtype(&name_base, &name_inner, &name_base, &name_trait, &crate_path);

        let first_subtype_impl = generate_signed_integer_subtype(
            &name,
            &name_inner,
            &name_base,
            &name_base,
            &name_trait,
            &range,
            &crate_path,
        );

        let result = quote! {
            #trait_decl
            #base_impl
            #first_subtype_impl
        };

        Ok(result)
    }
}

fn generate_signed_integer_basic_subtype(
    name: &impl quote::ToTokens,
    name_inner: &impl quote::ToTokens,
    name_base: &impl quote::ToTokens,
    name_trait: &impl quote::ToTokens,
    crate_path: &syn::Path,
) -> TokenStream {
    let basic_impl = quote! {
        #[derive(Debug, Clone, Copy)]
        pub struct #name(#name_inner);

        impl #name {
            #[inline]
            pub fn new(v: #name_inner) -> Self {
                Self(v)
            }
        }

        impl std::ops::Deref for #name {
            type Target = #name_inner;

            #[inline]
            fn deref(&self) -> &Self::Target {
                &self.0
            }
        }

        impl std::fmt::Display for #name {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                std::fmt::Display::fmt(&self.0, f)
            }
        }

        impl From<#name_inner> for #name {
            #[inline]
            fn from(value: #name_inner) -> Self {
                Self::new(value)
            }
        }

        impl<T: #name_trait> PartialEq<T> for #name {
            #[inline]
            fn eq(&self, other: &T) -> bool { self.0 == **other }
        }
        impl PartialEq<#name_inner> for #name {
            #[inline]
            fn eq(&self, other: &#name_inner) -> bool { self.0 == *other }
        }
        impl Eq for #name {}

        impl<T: #name_trait> PartialOrd<T> for #name {
            #[inline]
            fn partial_cmp(&self, other: &T) -> Option<std::cmp::Ordering> { self.0.partial_cmp(&**other) }
        }
        impl PartialOrd<#name_inner> for #name {
            #[inline]
            fn partial_cmp(&self, other: &#name_inner) -> Option<std::cmp::Ordering> { self.0.partial_cmp(other) }
        }
        impl Ord for #name {
            #[inline]
            fn cmp(&self, other: &Self) -> std::cmp::Ordering { self.0.cmp(&other.0) }
        }

        impl #crate_path::Scalar for #name {
            /// 为了兼顾语义与可用性，使用 `Base` 代表 `Inner`。
            type Inner = #name_base;
            type Base = #name_base;

            #[inline]
            fn first() -> Self::Inner {
                #name_base(#name_inner::MIN)
            }

            #[inline]
            fn last() -> Self::Inner {
                #name_base(#name_inner::MAX)
            }

            #[inline]
            fn range() -> std::ops::RangeInclusive<Self::Inner> {
                Self::first()..=Self::last()
            }

            #[inline]
            fn min(left: Self::Base, right: Self::Base) -> Self::Base {
                if left < right { left } else { right }
            }

            #[inline]
            fn max(left: Self::Base, right: Self::Base) -> Self::Base {
                if left > right { left } else { right }
            }

            #[inline]
            fn succ(arg: Self::Base) -> Self::Base {
                let next = arg.0
                    .checked_add(1)
                    .unwrap_or_else(|| panic!("Constraint_Error"));
                #name_base(next)
            }

            #[inline]
            fn pred(arg: Self::Base) -> Self::Base {
                let prev = arg.0
                    .checked_sub(1)
                    .unwrap_or_else(|| panic!("Constraint_Error"));
                #name_base(prev)
            }

            #[inline]
            fn image(arg: Self::Base) -> #crate_path::standard::String {
                #crate_path::standard::String::from(format!("{}", *arg).as_str())
            }
            #[inline]
            fn wide_image(arg: Self::Base) -> #crate_path::standard::WideString {
                #crate_path::standard::WideString::from(format!("{}", *arg).as_str())
            }
        }

        impl #crate_path::SignedInteger for #name {
            #[inline]
            fn pos(arg: Self::Base) -> #crate_path::standard::UniversalInteger {
                arg.0 as #crate_path::standard::UniversalInteger
            }

            #[inline]
            fn val(arg: #crate_path::standard::UniversalInteger) -> Self::Base {
                if arg < #name_inner::MIN as #crate_path::standard::UniversalInteger
                    || arg > #name_inner::MAX as #crate_path::standard::UniversalInteger
                {
                    panic!("Constraint_Error")
                }
                #name_base(arg as #name_inner)
            }
        }

        impl #name_trait for #name {}
    };

    let ops = quote! {
        /// AdaRM A.1
        /// function "-" (Right : Integer'Base) return Integer'Base;
        impl std::ops::Neg for #name {
            type Output = #name_base;
            #[inline]
            fn neg(self) -> Self::Output {
                #name_base(self.0
                    .checked_neg()
                    .unwrap_or_else(|| panic!("Constraint_Error")))
            }
        }

        /// AdaRM A.1
        /// function "abs" (Right : Integer'Base) return Integer'Base;
        impl #name {
            #[inline]
            pub fn abs(self) -> #name_base {
                match self.0.overflowing_abs() {
                    (result, false) => #name_base(result),
                    (_, true) => panic!("Constraint_Error"),
                }
            }
        }

        /// AdaRM A.1
        /// function "+" (Left, Right : Integer'Base) return Integer'Base;
        impl<T: #name_trait> std::ops::Add<T> for #name {
            type Output = #name_base;
            #[inline]
            fn add(self, rhs: T) -> Self::Output {
                #name_base(self.0
                    .checked_add(*rhs)
                    .unwrap_or_else(|| panic!("Constraint_Error")))
            }
        }

        /// AdaRM A.1
        /// function "+" extension
        impl std::ops::Add<#name_inner> for #name {
            type Output = #name_base;
            #[inline]
            fn add(self, rhs: #name_inner) -> Self::Output {
                #name_base(self.0
                    .checked_add(rhs)
                    .unwrap_or_else(|| panic!("Constraint_Error")))
            }
        }

        /// AdaRM A.1
        /// function "-" (Left, Right : Integer'Base) return Integer'Base;
        impl<T: #name_trait> std::ops::Sub<T> for #name {
            type Output = #name_base;
            #[inline]
            fn sub(self, rhs: T) -> Self::Output {
                #name_base(self.0
                    .checked_sub(*rhs)
                    .unwrap_or_else(|| panic!("Constraint_Error")))
            }
        }

        /// AdaRM A.1
        /// function "-" extension
        impl std::ops::Sub<#name_inner> for #name {
            type Output = #name_base;
            #[inline]
            fn sub(self, rhs: #name_inner) -> Self::Output {
                #name_base(self.0
                    .checked_sub(rhs)
                    .unwrap_or_else(|| panic!("Constraint_Error")))
            }
        }

        /// AdaRM A.1
        /// function "*" (Left, Right : Integer'Base) return Integer'Base;
        impl<T: #name_trait> std::ops::Mul<T> for #name {
            type Output = #name_base;
            #[inline]
            fn mul(self, rhs: T) -> Self::Output {
                #name_base(self.0
                    .checked_mul(*rhs)
                    .unwrap_or_else(|| panic!("Constraint_Error")))
            }
        }

        /// AdaRM A.1
        /// function "*" extension
        impl std::ops::Mul<#name_inner> for #name {
            type Output = #name_base;
            #[inline]
            fn mul(self, rhs: #name_inner) -> Self::Output {
                #name_base(self.0
                    .checked_mul(rhs)
                    .unwrap_or_else(|| panic!("Constraint_Error")))
            }
        }

        /// AdaRM A.1
        /// function "/" (Left, Right : Integer'Base) return Integer'Base;
        impl<T: #name_trait> std::ops::Div<T> for #name {
            type Output = #name_base;
            #[inline]
            fn div(self, rhs: T) -> Self::Output {
                assert_ne!(*rhs, 0, "Constraint_Error");
                #name_base(self.0
                    .checked_div(*rhs)
                    .unwrap_or_else(|| panic!("Constraint_Error")))
            }
        }

        /// AdaRM A.1
        /// function "/" extension
        impl std::ops::Div<#name_inner> for #name {
            type Output = #name_base;
            #[inline]
            fn div(self, rhs: #name_inner) -> Self::Output {
                assert_ne!(rhs, 0, "Constraint_Error");
                #name_base(self.0
                    .checked_div(rhs)
                    .unwrap_or_else(|| panic!("Constraint_Error")))
            }
        }

        /// AdaRM A.1
        /// function "rem" (Left, Right : Integer'Base) return Integer'Base;
        impl<T: #name_trait> std::ops::Rem<T> for #name {
            type Output = #name_base;
            #[inline]
            fn rem(self, rhs: T) -> Self::Output {
                assert_ne!(*rhs, 0, "Constraint_Error");
                #name_base(self.0
                    .checked_rem(*rhs)
                    .unwrap_or_else(|| panic!("Constraint_Error")))
            }
        }

        /// AdaRM A.1
        /// function "rem" extension
        impl std::ops::Rem<#name_inner> for #name {
            type Output = #name_base;
            #[inline]
            fn rem(self, rhs: #name_inner) -> Self::Output {
                assert_ne!(rhs, 0, "Constraint_Error");
                #name_base(self.0
                    .checked_rem(rhs)
                    .unwrap_or_else(|| panic!("Constraint_Error")))
            }
        }

        impl #name {
            /// AdaRM A.1
            /// function "mod" (Left, Right : Integer'Base) return Integer'Base;
            #[inline]
            pub fn ada_mod<T: #name_trait>(self, rhs: T) -> #name_base {
                assert_ne!(*rhs, 0, "Constraint_Error");

                let rem = self.0 % *rhs;
                if rem < 0 {
                    #name_base(rem + *rhs)
                } else {
                    #name_base(rem)
                }
            }

            /// AdaRM A.1
            /// function "**" (Left : Integer'Base; Right : Natural) return Integer'Base;
            #[inline]
            pub fn pow(self, exp: #crate_path::standard::Natural) -> #name_base {
                match self.0.checked_pow(*exp as u32) {
                    Some(result) => #name_base(result),
                    _ => panic!("Constraint_Error"),
                }
            }
        }
    };

    quote! {
        #basic_impl
        #ops
    }
}

fn generate_signed_integer_subtype(
    name: &impl quote::ToTokens,
    name_inner: &impl quote::ToTokens,
    name_base: &impl quote::ToTokens,
    name_from: &impl quote::ToTokens,
    name_trait: &impl quote::ToTokens,
    constraint: &ConstraintConfig,
    crate_path: &syn::Path,
) -> TokenStream {
    let (first, last) = match constraint {
        ConstraintConfig::Empty => (
            quote! { <#name_from as #crate_path::Scalar>::first() },
            quote! { <#name_from as #crate_path::Scalar>::last() },
        ),
        ConstraintConfig::Derived { .. } => {
            return quote! {
                type #name = #name_from;
            };
        }
        ConstraintConfig::Range(first, last) => (quote! { #name_base(#first) }, quote! { #name_base(#last) }),
        _ => unreachable!("Signed Integer Only Support these Constraint: Empty, Derived, Range"),
    };

    let ops = quote! {
        /// AdaRM A.1
        /// function "-" (Right : Integer'Base) return Integer'Base;
        impl std::ops::Neg for #name {
            type Output = #name_base;
            #[inline]
            fn neg(self) -> Self::Output {
                -#name_base(self.0)
            }
        }

        /// AdaRM A.1
        /// function "abs" (Right : Integer'Base) return Integer'Base;
        impl #name {
            #[inline]
            pub fn abs(self) -> #name_base {
                #name_base(self.0).abs()
            }
        }

        /// AdaRM A.1
        /// function "+" (Left, Right : Integer'Base) return Integer'Base;
        impl<T: #name_trait> std::ops::Add<T> for #name {
            type Output = #name_base;
            #[inline]
            fn add(self, rhs: T) -> Self::Output {
                #name_base(self.0) + rhs
            }
        }

        /// AdaRM A.1
        /// function "+" extension
        impl std::ops::Add<#name_inner> for #name {
            type Output = #name_base;
            #[inline]
            fn add(self, rhs: #name_inner) -> Self::Output {
                self + #name_base(rhs)
            }
        }

        /// AdaRM A.1
        /// function "-" (Left, Right : Integer'Base) return Integer'Base;
        impl<T: #name_trait> std::ops::Sub<T> for #name {
            type Output = #name_base;
            #[inline]
            fn sub(self, rhs: T) -> Self::Output {
                #name_base(self.0) - rhs
            }
        }

        /// AdaRM A.1
        /// function "-" extension
        impl std::ops::Sub<#name_inner> for #name {
            type Output = #name_base;
            #[inline]
            fn sub(self, rhs: #name_inner) -> Self::Output {
                self - #name_base(rhs)
            }
        }

        /// AdaRM A.1
        /// function "*" (Left, Right : Integer'Base) return Integer'Base;
        impl<T: #name_trait> std::ops::Mul<T> for #name {
            type Output = #name_base;
            #[inline]
            fn mul(self, rhs: T) -> Self::Output {
                #name_base(self.0) * rhs
            }
        }

        /// AdaRM A.1
        /// function "*" extension
        impl std::ops::Mul<#name_inner> for #name {
            type Output = #name_base;
            #[inline]
            fn mul(self, rhs: #name_inner) -> Self::Output {
                self * #name_base(rhs)
            }
        }

        /// AdaRM A.1
        /// function "/" (Left, Right : Integer'Base) return Integer'Base;
        impl<T: #name_trait> std::ops::Div<T> for #name {
            type Output = #name_base;
            #[inline]
            fn div(self, rhs: T) -> Self::Output {
                #name_base(self.0) / rhs
            }
        }

        /// AdaRM A.1
        /// function "/" extension
        impl std::ops::Div<#name_inner> for #name {
            type Output = #name_base;
            #[inline]
            fn div(self, rhs: #name_inner) -> Self::Output {
                self / #name_base(rhs)
            }
        }

        /// AdaRM A.1
        /// function "rem" (Left, Right : Integer'Base) return Integer'Base;
        impl<T: #name_trait> std::ops::Rem<T> for #name {
            type Output = #name_base;
            #[inline]
            fn rem(self, rhs: T) -> Self::Output {
                #name_base(self.0) % rhs
            }
        }

        /// AdaRM A.1
        /// function "rem" extension
        impl std::ops::Rem<#name_inner> for #name {
            type Output = #name_base;
            #[inline]
            fn rem(self, rhs: #name_inner) -> Self::Output {
                self % #name_base(rhs)
            }
        }

        impl #name {
            /// AdaRM A.1
            /// function "mod" (Left, Right : Integer'Base) return Integer'Base;
            #[inline]
            pub fn ada_mod<T: #name_trait>(self, rhs: T) -> #name_base {
                #name_base(self.0).ada_mod(rhs)
            }

            /// AdaRM A.1
            /// function "**" (Left : Integer'Base; Right : Natural) return Integer'Base;
            #[inline]
            pub fn pow(self, exp: #crate_path::standard::Natural) -> #name_base {
                #name_base(self.0).pow(exp)
            }
        }
    };

    let basic_impl = quote! {
        #[derive(Debug, Clone, Copy)]
        pub struct #name(#name_inner);

        impl #name {
            #[inline]
            pub fn new(v: #name_inner) -> Self {
                <Self as #crate_path::constraint::RangeConstraint>::validate(&v);
                Self(v)
            }
        }

        impl std::ops::Deref for #name {
            type Target = #name_inner;

            #[inline]
            fn deref(&self) -> &Self::Target {
                &self.0
            }
        }

        impl std::fmt::Display for #name {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                std::fmt::Display::fmt(&self.0, f)
            }
        }

        impl From<#name_inner> for #name {
            #[inline]
            fn from(value: #name_inner) -> Self {
                Self::new(value)
            }
        }

        impl<T: #name_trait> PartialEq<T> for #name {
            #[inline]
            fn eq(&self, other: &T) -> bool { self.0 == **other }
        }
        impl PartialEq<#name_inner> for #name {
            #[inline]
            fn eq(&self, other: &#name_inner) -> bool { self.0 == *other }
        }
        impl Eq for #name {}

        impl<T: #name_trait> PartialOrd<T> for #name {
            #[inline]
            fn partial_cmp(&self, other: &T) -> Option<std::cmp::Ordering> { self.0.partial_cmp(&**other) }
        }
        impl PartialOrd<#name_inner> for #name {
            #[inline]
            fn partial_cmp(&self, other: &#name_inner) -> Option<std::cmp::Ordering> { self.0.partial_cmp(other) }
        }
        impl Ord for #name {
            #[inline]
            fn cmp(&self, other: &Self) -> std::cmp::Ordering { self.0.cmp(&other.0) }
        }

        impl #crate_path::Scalar for #name {
            /// 为了兼顾语义与可用性，使用 `Base` 代表 `Inner`。
            type Inner = #name_base;
            type Base = #name_base;

            #[inline]
            fn first() -> Self::Inner {
                #first
            }

            #[inline]
            fn last() -> Self::Inner {
                #last
            }

            #[inline]
            fn range() -> std::ops::RangeInclusive<Self::Inner> {
                Self::first()..=Self::last()
            }

            #[inline]
            fn min(left: Self::Base, right: Self::Base) -> Self::Base {
                <#name_base as #crate_path::Scalar>::min(left, right)
            }

            #[inline]
            fn max(left: Self::Base, right: Self::Base) -> Self::Base {
                <#name_base as #crate_path::Scalar>::max(left, right)
            }

            #[inline]
            fn succ(arg: Self::Base) -> Self::Base {
                <#name_base as #crate_path::Scalar>::succ(arg)
            }

            #[inline]
            fn pred(arg: Self::Base) -> Self::Base {
                <#name_base as #crate_path::Scalar>::pred(arg)
            }
            #[inline]
            fn image(arg: Self::Base) -> #crate_path::standard::String {
                <#name_base as #crate_path::Scalar>::image(arg)
            }

            #[inline]
            fn wide_image(arg: Self::Base) -> #crate_path::standard::WideString {
                <#name_base as #crate_path::Scalar>::wide_image(arg)
            }
        }

        impl #crate_path::SignedInteger for #name {
            #[inline]
            fn pos(arg: Self::Base) -> #crate_path::standard::UniversalInteger {
                <#name_base as #crate_path::SignedInteger>::pos(arg)
            }

            #[inline]
            fn val(arg: #crate_path::standard::UniversalInteger) -> Self::Base {
                <#name_base as #crate_path::SignedInteger>::val(arg)
            }
        }

        impl #name_trait for #name {}

        impl #crate_path::constraint::RangeConstraint for #name {
            type Inner = #name_inner;
            #[inline]
            fn range() -> std::ops::RangeInclusive<Self::Inner> {
                <Self as #crate_path::Scalar>::first().0..=<Self as #crate_path::Scalar>::last().0
            }
        }
    };

    quote! {
        #basic_impl
        #ops
    }
}
pub struct ModularGen;

impl CodeGen for ModularGen {
    type Config = ModularConfig;
    fn generate(config: &Self::Config) -> Result<TokenStream, CodeGenError> {
        let name = &config.name;
        let inner_type = &config.inner_type;
        let name_base = quote::format_ident!("{}Base", name);
        let name_trait = quote::format_ident!("{}Subtype", name);
        let name_inner = quote::format_ident!("{}Inner", name);
        let modulus = &config.modulus;
        let crate_path = &config.crate_path;

        let optimization = analyze_modulus(modulus, inner_type);

        let trait_decl = quote! {
            type #name_inner = #inner_type;

            pub trait #name_trait
            where
                Self: std::ops::Deref<Target = #name_inner> + Sized,
            {
                /// transform
                fn cast<U>(self) -> U
                where
                    U: From<#name_inner>
                {
                    U::from(*self)
                }
            }
        };

        let base_impl = generate_modular_basic_subtype(
            &name_base,
            &name_inner,
            &name_base,
            &name_trait,
            &modulus,
            optimization,
            &crate_path,
        );

        let first_subtype_impl = generate_modular_subtype(
            &name,
            &name_inner,
            &name_base,
            &name_base,
            &name_trait,
            &ConstraintConfig::Empty,
            &crate_path,
        );

        let result = quote! {
            #trait_decl
            #base_impl
            #first_subtype_impl
        };

        Ok(result)
    }
}

fn generate_modular_basic_subtype(
    name: &impl quote::ToTokens,
    name_inner: &impl quote::ToTokens,
    name_base: &impl quote::ToTokens,
    name_trait: &impl quote::ToTokens,
    modulus: &impl quote::ToTokens,
    optimization: ModulusOptimization,
    crate_path: &syn::Path,
) -> TokenStream {
    let basic_impl = match optimization {
        // 此时内部类型恰好能承载值域
        ModulusOptimization::WrapAround => quote! {
            #[derive(Debug, Clone, Copy)]
            pub struct #name (#name_inner);

            impl #name {
                #[inline]
                pub fn new(v: #name_inner) -> Self {
                    Self(v)
                }
            }

            impl std::ops::Deref for #name {
                type Target = #name_inner;

                #[inline]
                fn deref(&self) -> &Self::Target {
                    &self.0
                }
            }

            impl std::fmt::Display for #name {
                fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                    std::fmt::Display::fmt(&self.0, f)
                }
            }

            impl From<#name_inner> for #name {
                #[inline]
                fn from(value: #name_inner) -> Self {
                    Self::new(value)
                }
            }

            impl #crate_path::Scalar for #name {
                /// 此处为了平衡语义与易用性，采用Base来代表Inner
                type Inner = #name_base;
                type Base = #name_base;

                #[inline]
                fn first() -> Self::Inner {
                    #name_base(0)
                }

                #[inline]
                fn last() -> Self::Inner {
                    #name_base(#name_inner::MAX)
                }

                #[inline]
                fn range() -> std::ops::RangeInclusive<Self::Inner> {
                    Self::first()..=Self::last()
                }

                #[inline]
                fn min(left: Self::Base, right: Self::Base) -> Self::Base {
                    if left < right { left } else { right }
                }

                #[inline]
                fn max(left: Self::Base, right: Self::Base) -> Self::Base {
                    if left > right { left } else { right }
                }

                #[inline]
                fn succ(arg: Self::Base) -> Self::Base {
                    #name_base(arg.0.wrapping_add(1))
                }

                #[inline]
                fn pred(arg: Self::Base) -> Self::Base {
                    #name_base(arg.0.wrapping_sub(1))
                }

                #[inline]
                fn image(arg: Self::Base) -> #crate_path::standard::String {
                    #crate_path::standard::String::from(format!("{}", *arg).as_str())
                }
                #[inline]
                fn wide_image(arg: Self::Base) -> #crate_path::standard::WideString {
                    #crate_path::standard::WideString::from(format!("{}", *arg).as_str())
                }
            }

            impl #crate_path::Modular for #name {
                #[inline]
                fn modulus() -> #crate_path::standard::UniversalBigModular {
                    #modulus as #crate_path::standard::UniversalBigModular
                }

                #[inline]
                fn pos(arg: Self::Base) -> #crate_path::standard::UniversalModular {
                    arg.0 as #crate_path::standard::UniversalModular
                }

                #[inline]
                fn val(arg: #crate_path::standard::UniversalModular) -> Self::Base {
                    if arg > #name_inner::MAX as #crate_path::standard::UniversalModular
                    {
                        panic!("Constraint_Error")
                    }
                    Self(arg as #name_inner)
                }
            }

            impl #name_trait for #name {}
        },
        ModulusOptimization::PowerOfTwo => quote! {
            #[derive(Debug, Clone, Copy)]
            pub struct #name (#name_inner);

            impl #name {
                #[inline]
                pub fn new(v: #name_inner) -> Self {
                    assert!(v <= <Self as #crate_path::Scalar>::last().0, "Constraint_Error");
                    Self(v)
                }
            }

            impl std::ops::Deref for #name {
                type Target = #name_inner;

                #[inline]
                fn deref(&self) -> &Self::Target {
                    &self.0
                }
            }

            impl std::fmt::Display for #name {
                fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                    std::fmt::Display::fmt(&self.0, f)
                }
            }

            impl From<#name_inner> for #name {
                #[inline]
                fn from(value: #name_inner) -> Self {
                    Self::new(value)
                }
            }

            impl #crate_path::Scalar for #name {
                /// 此处为了平衡语义与易用性，采用Base来代表Inner
                type Inner = #name_base;
                type Base = #name_base;

                #[inline]
                fn first() -> Self::Inner {
                    #name_base(0)
                }

                #[inline]
                fn last() -> Self::Inner {
                    #name_base((<Self as #crate_path::Modular>::modulus() - 1) as #name_inner)
                }

                #[inline]
                fn range() -> std::ops::RangeInclusive<Self::Inner> {
                    Self::first()..=Self::last()
                }

                #[inline]
                fn min(left: Self::Base, right: Self::Base) -> Self::Base {
                    if left < right { left } else { right }
                }

                #[inline]
                fn max(left: Self::Base, right: Self::Base) -> Self::Base {
                    if left > right { left } else { right }
                }

                #[inline]
                fn succ(arg: Self::Base) -> Self::Base {
                    arg + 1
                }

                #[inline]
                fn pred(arg: Self::Base) -> Self::Base {
                    arg - 1
                }
                #[inline]
                fn image(arg: Self::Base) -> #crate_path::standard::String {
                    <#name_base as #crate_path::Scalar>::image(arg)
                }
                #[inline]
                fn wide_image(arg: Self::Base) -> #crate_path::standard::WideString {
                    <#name_base as #crate_path::Scalar>::wide_image(arg)
                }
            }

            impl #crate_path::Modular for #name {
                #[inline]
                fn modulus() -> #crate_path::standard::UniversalBigModular {
                    #modulus as #crate_path::standard::UniversalBigModular
                }

                #[inline]
                fn pos(arg: Self::Base) -> #crate_path::standard::UniversalModular {
                    arg.0 as #crate_path::standard::UniversalModular
                }

                #[inline]
                fn val(arg: #crate_path::standard::UniversalModular) -> Self::Base {
                    if arg > #name_inner::MAX as #crate_path::standard::UniversalModular
                    {
                        panic!("Constraint_Error")
                    }
                    Self(arg as #name_inner)
                }
            }

            impl #name_trait for #name {}
        },
        ModulusOptimization::Normal => quote! {
            #[derive(Debug, Clone, Copy)]
            pub struct #name (#name_inner);

            impl #name {
                #[inline]
                pub fn new(v: #name_inner) -> Self {
                    assert!(v <= <Self as #crate_path::Scalar>::last().0, "Constraint_Error");
                    Self(v)
                }
            }

            impl std::ops::Deref for #name {
                type Target = #name_inner;

                #[inline]
                fn deref(&self) -> &Self::Target {
                    &self.0
                }
            }

            impl std::fmt::Display for #name {
                fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                    std::fmt::Display::fmt(&self.0, f)
                }
            }

            impl From<#name_inner> for #name {
                #[inline]
                fn from(value: #name_inner) -> Self {
                    Self::new(value)
                }
            }

            impl #crate_path::Scalar for #name {
                /// 此处为了平衡语义与易用性，采用Base来代表Inner
                type Inner = #name_base;
                type Base = #name_base;

                #[inline]
                fn first() -> Self::Inner {
                    #name_base(0)
                }

                #[inline]
                fn last() -> Self::Inner {
                    #name_base((<Self as #crate_path::Modular>::modulus() - 1)as #name_inner)
                }

                #[inline]
                fn range() -> std::ops::RangeInclusive<Self::Inner> {
                    Self::first()..=Self::last()
                }

                #[inline]
                fn min(left: Self::Base, right: Self::Base) -> Self::Base {
                    if left < right { left } else { right }
                }

                #[inline]
                fn max(left: Self::Base, right: Self::Base) -> Self::Base {
                    if left > right { left } else { right }
                }

                #[inline]
                fn succ(arg: Self::Base) -> Self::Base {
                    arg + 1
                }

                #[inline]
                fn pred(arg: Self::Base) -> Self::Base {
                    arg - 1
                }
                #[inline]
                fn image(arg: Self::Base) -> #crate_path::standard::String {
                    <#name_base as #crate_path::Scalar>::image(arg)
                }
                #[inline]
                fn wide_image(arg: Self::Base) -> #crate_path::standard::WideString {
                    <#name_base as #crate_path::Scalar>::wide_image(arg)
                }
            }

            impl #crate_path::Modular for #name {
                #[inline]
                fn modulus() -> #crate_path::standard::UniversalBigModular {
                    #modulus as #crate_path::standard::UniversalBigModular
                }

                #[inline]
                fn pos(arg: Self::Base) -> #crate_path::standard::UniversalModular {
                    arg.0 as #crate_path::standard::UniversalModular
                }

                #[inline]
                fn val(arg: #crate_path::standard::UniversalModular) -> Self::Base {
                    if arg > #name_inner::MAX as #crate_path::standard::UniversalModular
                    {
                        panic!("Constraint_Error")
                    }
                    Self(arg as #name_inner)
                }
            }

            impl #name_trait for #name {}
        },
    };

    let ops = match optimization {
        ModulusOptimization::WrapAround => quote! {
            /// AdaRM A.1
            /// function "-" (Right : Integer'Base) return Integer'Base;
            impl std::ops::Neg for #name {
                type Output = #name_base;
                #[inline]
                fn neg(self) -> Self::Output {
                    #name_base(self.0.wrapping_neg())
                }
            }

            /// AdaRM A.1
            /// function "abs" (Right : Integer'Base) return Integer'Base;
            impl #name {
                #[inline]
                pub fn abs(self) -> #name_base {
                    #name_base(self.0)
                }
            }

            /// AdaRM A.1
            /// function "+" (Left, Right : Integer'Base) return Integer'Base;
            impl<T: #name_trait> std::ops::Add<T> for #name {
                type Output = #name_base;
                #[inline]
                fn add(self, rhs: T) -> Self::Output {
                    #name_base(self.0.wrapping_add(*rhs))
                }
            }

            /// AdaRM A.1
            /// function "+" extension
            impl std::ops::Add<#name_inner> for #name {
                type Output = #name_base;

                #[inline]
                fn add(self, rhs: #name_inner) -> Self::Output {
                    #name_base(self.0.wrapping_add(rhs))
                }
            }

            /// AdaRM A.1
            /// function "-" (Left, Right : Integer'Base) return Integer'Base;
            impl<T: #name_trait> std::ops::Sub<T> for #name {
                type Output = #name_base;

                #[inline]
                fn sub(self, rhs: T) -> Self::Output {
                    #name_base(self.0.wrapping_sub(*rhs))
                }
            }

            /// AdaRM A.1
            /// function "-" extension
            impl std::ops::Sub<#name_inner> for #name {
                type Output = #name_base;

                #[inline]
                fn sub(self, rhs: #name_inner) -> Self::Output {
                    #name_base(self.0.wrapping_sub(rhs))
                }
            }

            /// AdaRM A.1
            /// function "*" (Left, Right : Integer'Base) return Integer'Base;
            impl<T: #name_trait> std::ops::Mul<T> for #name {
                type Output = #name_base;

                #[inline]
                fn mul(self, rhs: T) -> Self::Output {
                    #name_base(self.0.wrapping_mul(*rhs))
                }
            }

            /// AdaRM A.1
            /// function "*" extension
            impl std::ops::Mul<#name_inner> for #name {
                type Output = #name_base;

                #[inline]
                fn mul(self, rhs: #name_inner) -> Self::Output {
                    #name_base(self.0.wrapping_mul(rhs))
                }
            }

            /// AdaRM A.1
            /// function "/" (Left, Right : Integer'Base) return Integer'Base;
            impl<T: #name_trait> std::ops::Div<T> for #name {
                type Output = #name_base;

                #[inline]
                fn div(self, rhs: T) -> Self::Output {
                    assert_ne!(*rhs, 0, "Constraint_Error");
                    #name_base(self.0 / *rhs)
                }
            }

            /// AdaRM A.1
            /// function "/" extension
            impl std::ops::Div<#name_inner> for #name {
                type Output = #name_base;

                #[inline]
                fn div(self, rhs: #name_inner) -> Self::Output {
                    assert_ne!(rhs, 0, "Constraint_Error");
                    #name_base(self.0 / rhs)
                }
            }

            /// AdaRM A.1
            /// function "rem" (Left, Right : Integer'Base) return Integer'Base;
            impl<T: #name_trait> std::ops::Rem<T> for #name {
                type Output = #name_base;

                #[inline]
                fn rem(self, rhs: T) -> Self::Output {
                    assert_ne!(*rhs, 0, "Constraint_Error");
                    #name_base(self.0 % *rhs)
                }
            }

            /// AdaRM A.1
            /// function "rem" extension
            impl std::ops::Rem<#name_inner> for #name {
                type Output = #name_base;

                #[inline]
                fn rem(self, rhs: #name_inner) -> Self::Output {
                    assert_ne!(rhs, 0, "Constraint_Error");
                    #name_base(self.0 % rhs)
                }
            }

            impl #name {
                /// AdaRM A.1
                /// function "mod" (Left, Right : Integer'Base) return Integer'Base;
                #[inline]
                pub fn ada_mod<T: #name_trait>(self, rhs: T) -> #name_base {
                    self % rhs
                }

                /// AdaRM A.1
                /// function "**" (Left : Integer'Base; Right : Natural) return Integer'Base;
                /// 快速幂算法，支持任意大的指数
                #[inline]
                pub fn pow(self, exp: #crate_path::standard::Natural) -> #name_base {
                    let mut result: #crate_path::standard::UniversalModular = 1;
                    let mut base = self.0 as #crate_path::standard::UniversalModular;
                    let mut e = *exp;

                    while e > 0 {
                        if e & 1 == 1 {
                            result = result.wrapping_mul(base);
                        }
                        e >>= 1;
                        base = base.wrapping_mul(base);
                    }
                    #name_base(result as #name_inner)
                }
            }
        },
        ModulusOptimization::PowerOfTwo => quote! {
            /// AdaRM A.1
            /// function "-" (Right : Integer'Base) return Integer'Base;
            impl std::ops::Neg for #name {
                type Output = #name_base;

                #[inline]
                fn neg(self) -> Self::Output {
                    #name_base(self.0.wrapping_neg() & <Self as #crate_path::Scalar>::last().0)
                }
            }

            /// AdaRM A.1
            /// function "abs" (Right : Integer'Base) return Integer'Base;
            impl #name {
                #[inline]
                pub fn abs(self) -> #name_base {
                    #name_base(self.0)
                }
            }

            /// AdaRM A.1
            /// function "+" (Left, Right : Integer'Base) return Integer'Base;
            impl<T: #name_trait> std::ops::Add<T> for #name {
                type Output = #name_base;

                #[inline]
                fn add(self, rhs: T) -> Self::Output {
                    #name_base(self.0.wrapping_add(*rhs) & <Self as #crate_path::Scalar>::last().0)
                }
            }

            /// AdaRM A.1
            /// function "+" extension
            impl std::ops::Add<#name_inner> for #name {
                type Output = #name_base;

                #[inline]
                fn add(self, rhs: #name_inner) -> Self::Output {
                    #name_base(self.0.wrapping_add(rhs) & <Self as #crate_path::Scalar>::last().0)
                }
            }

            /// AdaRM A.1
            /// function "-" (Left, Right : Integer'Base) return Integer'Base;
            impl<T: #name_trait> std::ops::Sub<T> for #name {
                type Output = #name_base;

                #[inline]
                fn sub(self, rhs: T) -> Self::Output {
                    #name_base(self.0.wrapping_sub(*rhs) & <Self as #crate_path::Scalar>::last().0)
                }
            }

            /// AdaRM A.1
            /// function "-" extension
            impl std::ops::Sub<#name_inner> for #name {
                type Output = #name_base;

                #[inline]
                fn sub(self, rhs: #name_inner) -> Self::Output {
                    #name_base(self.0.wrapping_sub(rhs) & <Self as #crate_path::Scalar>::last().0)
                }
            }

            /// AdaRM A.1
            /// function "*" (Left, Right : Integer'Base) return Integer'Base;
            impl<T: #name_trait> std::ops::Mul<T> for #name {
                type Output = #name_base;

                #[inline]
                fn mul(self, rhs: T) -> Self::Output {
                    #name_base(self.0.wrapping_mul(*rhs) & <Self as #crate_path::Scalar>::last().0)
                }
            }

            /// AdaRM A.1
            /// function "*" extension
            impl std::ops::Mul<#name_inner> for #name {
                type Output = #name_base;

                #[inline]
                fn mul(self, rhs: #name_inner) -> Self::Output {
                    #name_base(self.0.wrapping_mul(rhs) & <Self as #crate_path::Scalar>::last().0)
                }
            }

            /// AdaRM A.1
            /// function "/" (Left, Right : Integer'Base) return Integer'Base;
            impl<T: #name_trait> std::ops::Div<T> for #name {
                type Output = #name_base;

                #[inline]
                fn div(self, rhs: T) -> Self::Output {
                    assert_ne!(*rhs, 0, "Constraint_Error");
                    #name_base(self.0 / *rhs)
                }
            }

            /// AdaRM A.1
            /// function "/" extension
            impl std::ops::Div<#name_inner> for #name {
                type Output = #name_base;

                #[inline]
                fn div(self, rhs: #name_inner) -> Self::Output {
                    assert_ne!(rhs, 0, "Constraint_Error");
                    #name_base(self.0 / rhs)
                }
            }

            /// AdaRM A.1
            /// function "rem" (Left, Right : Integer'Base) return Integer'Base;
            impl<T: #name_trait> std::ops::Rem<T> for #name {
                type Output = #name_base;

                #[inline]
                fn rem(self, rhs: T) -> Self::Output {
                    assert_ne!(*rhs, 0, "Constraint_Error");
                    #name_base(self.0 % *rhs)
                }
            }

            /// AdaRM A.1
            /// function "rem" extension
            impl std::ops::Rem<#name_inner> for #name {
                type Output = #name_base;

                #[inline]
                fn rem(self, rhs: #name_inner) -> Self::Output {
                    assert_ne!(rhs, 0, "Constraint_Error");
                    #name_base(self.0 % rhs)
                }
            }

            impl #name {
                /// AdaRM A.1
                /// function "mod" (Left, Right : Integer'Base) return Integer'Base;
                #[inline]
                pub fn ada_mod<T: #name_trait>(self, rhs: T) -> #name_base {
                    self % rhs
                }

                /// AdaRM A.1
                /// function "**" (Left : Integer'Base; Right : Natural) return Integer'Base;
                /// 快速幂算法（2的幂优化），支持任意大的指数
                #[inline]
                pub fn pow(self, exp: #crate_path::standard::Natural) -> #name_base {
                    let mut result: #crate_path::standard::UniversalModular = 1;
                    let mut base = self.0 as #crate_path::standard::UniversalModular;
                    let mut e = *exp;

                    while e > 0 {
                        if e & 1 == 1 {
                            result = result.wrapping_mul(base) & (<Self as #crate_path::Scalar>::last().0 as #crate_path::standard::UniversalModular);
                        }
                        e >>= 1;
                        base = base.wrapping_mul(base) & (<Self as #crate_path::Scalar>::last().0 as #crate_path::standard::UniversalModular);
                    }
                    #name_base(result as #name_inner)
                }
            }
        },
        ModulusOptimization::Normal => quote! {
            /// AdaRM A.1
            /// function "-" (Right : Integer'Base) return Integer'Base;
            impl std::ops::Neg for #name {
                type Output = #name_base;

                #[inline]
                fn neg(self) -> Self::Output {
                    #name_base((<Self as #crate_path::Modular>::modulus() as #crate_path::standard::UniversalModular - self.0 as #crate_path::standard::UniversalModular) as #name_inner)
                }
            }

            /// AdaRM A.1
            /// function "abs" (Right : Integer'Base) return Integer'Base;
            impl #name {
                #[inline]
                pub fn abs(self) -> #name_base {
                    #name_base(self.0)
                }
            }

            /// AdaRM A.1
            /// function "+" (Left, Right : Integer'Base) return Integer'Base;
            impl<T: #name_trait> std::ops::Add<T> for #name {
                type Output = #name_base;

                #[inline]
                fn add(self, rhs: T) -> Self::Output {
                    let value = (self.0 as #crate_path::standard::UniversalModular + *rhs as #crate_path::standard::UniversalModular) % <Self as #crate_path::Modular>::modulus() as #crate_path::standard::UniversalModular;
                    #name_base(value as #name_inner)
                }
            }

            /// AdaRM A.1
            /// function "+" extension
            impl std::ops::Add<#name_inner> for #name {
                type Output = #name_base;

                #[inline]
                fn add(self, rhs: #name_inner) -> Self::Output {
                    let value = (self.0 as #crate_path::standard::UniversalModular + rhs as #crate_path::standard::UniversalModular) % <Self as #crate_path::Modular>::modulus() as #crate_path::standard::UniversalModular;
                    #name_base(value as #name_inner)
                }
            }

            /// AdaRM A.1
            /// function "-" (Left, Right : Integer'Base) return Integer'Base;
            impl<T: #name_trait> std::ops::Sub<T> for #name {
                type Output = #name_base;

                #[inline]
                fn sub(self, rhs: T) -> Self::Output {
                    let value = ((self.0 as #crate_path::standard::UniversalInteger) - (*rhs as #crate_path::standard::UniversalInteger)).rem_euclid(<Self as #crate_path::Modular>::modulus() as #crate_path::standard::UniversalInteger);
                    #name_base(value as #name_inner)
                }
            }

            /// AdaRM A.1
            /// function "-" extension
            impl std::ops::Sub<#name_inner> for #name {
                type Output = #name_base;

                #[inline]
                fn sub(self, rhs: #name_inner) -> Self::Output {
                    let value = ((self.0 as #crate_path::standard::UniversalInteger) - (rhs as #crate_path::standard::UniversalInteger)).rem_euclid(<Self as #crate_path::Modular>::modulus() as #crate_path::standard::UniversalInteger);
                    #name_base(value as #name_inner)
                }
            }

            /// AdaRM A.1
            /// function "*" (Left, Right : Integer'Base) return Integer'Base;
            impl<T: #name_trait> std::ops::Mul<T> for #name {
                type Output = #name_base;

                #[inline]
                fn mul(self, rhs: T) -> Self::Output {
                    let m = (self.0 as #crate_path::standard::UniversalModular) * (*rhs as #crate_path::standard::UniversalModular);
                    let result = m % (<Self as #crate_path::Modular>::modulus() as #crate_path::standard::UniversalModular);
                    #name_base(result as #name_inner)
                }
            }

            /// AdaRM A.1
            /// function "*" extension
            impl std::ops::Mul<#name_inner> for #name {
                type Output = #name_base;

                #[inline]
                fn mul(self, rhs: #name_inner) -> Self::Output {
                    let m = (self.0 as #crate_path::standard::UniversalModular) * (rhs as #crate_path::standard::UniversalModular);
                    let result = m % (<Self as #crate_path::Modular>::modulus() as #crate_path::standard::UniversalModular);
                    #name_base(result as #name_inner)
                }
            }

            /// AdaRM A.1
            /// function "/" (Left, Right : Integer'Base) return Integer'Base;
            impl<T: #name_trait> std::ops::Div<T> for #name {
                type Output = #name_base;

                #[inline]
                fn div(self, rhs: T) -> Self::Output {
                    assert_ne!(*rhs, 0, "Constraint_Error");
                    #name_base(((self.0 as #crate_path::standard::UniversalInteger) / (*rhs as #crate_path::standard::UniversalInteger) % (<Self as #crate_path::Modular>::modulus() as #crate_path::standard::UniversalInteger)) as #name_inner)
                }
            }

            /// AdaRM A.1
            /// function "/" extension
            impl std::ops::Div<#name_inner> for #name {
                type Output = #name_base;

                #[inline]
                fn div(self, rhs: #name_inner) -> Self::Output {
                    assert_ne!(rhs, 0, "Constraint_Error");
                    #name_base(((self.0 as #crate_path::standard::UniversalInteger) / (rhs as #crate_path::standard::UniversalInteger) % (<Self as #crate_path::Modular>::modulus() as #crate_path::standard::UniversalInteger)) as #name_inner)
                }
            }

            /// AdaRM A.1
            /// function "rem" (Left, Right : Integer'Base) return Integer'Base;
            impl<T: #name_trait> std::ops::Rem<T> for #name {
                type Output = #name_base;

                #[inline]
                fn rem(self, rhs: T) -> Self::Output {
                    assert_ne!(*rhs, 0, "Constraint_Error");
                    let result = ((self.0 as #crate_path::standard::UniversalInteger) % (*rhs as #crate_path::standard::UniversalInteger)) % (<Self as #crate_path::Modular>::modulus() as #crate_path::standard::UniversalInteger);
                    #name_base(result as #name_inner)
                }
            }

            /// AdaRM A.1
            /// function "rem" extension
            impl std::ops::Rem<#name_inner> for #name {
                type Output = #name_base;

                #[inline]
                fn rem(self, rhs: #name_inner) -> Self::Output {
                    assert_ne!(rhs, 0, "Constraint_Error");
                    let result = ((self.0 as #crate_path::standard::UniversalInteger) % (rhs as #crate_path::standard::UniversalInteger)) % (<Self as #crate_path::Modular>::modulus() as #crate_path::standard::UniversalInteger);
                    #name_base(result as #name_inner)
                }
            }

            impl #name {
                /// AdaRM A.1
                /// function "mod" (Left, Right : Integer'Base) return Integer'Base;
                #[inline]
                pub fn ada_mod<T: #name_trait>(self, rhs: T) -> #name_base {
                    self % rhs
                }

                /// AdaRM A.1
                /// function "**" (Left : Integer'Base; Right : Natural) return Integer'Base;
                /// 由于非二的幂次模数，故采用快速幂加速计算
                #[inline]
                pub fn pow(self, exp: #crate_path::standard::Natural) -> #name_base {
                    let mut result: #crate_path::standard::UniversalModular = 1;
                    let mut base = self.0 as #crate_path::standard::UniversalModular;
                    let mut e = *exp;

                    while e > 0 {
                        if e & 1 == 1 {
                            result = (result * base) % (<Self as #crate_path::Modular>::modulus() as #crate_path::standard::UniversalModular);
                        }
                        e >>= 1;
                        base = (base * base) % (<Self as #crate_path::Modular>::modulus() as #crate_path::standard::UniversalModular);
                    }
                    #name_base(result as #name_inner)
                }
            }
        },
    };

    let cmp = quote! {
        impl<T: #name_trait> PartialEq<T> for #name {
            #[inline]
            fn eq(&self, other: &T) -> bool { self.0 == **other }
        }
        impl PartialEq<#name_inner> for #name {
            #[inline]
            fn eq(&self, other: &#name_inner) -> bool { self.0 == *other }
        }
        impl Eq for #name {}

        impl<T: #name_trait> PartialOrd<T> for #name {
            #[inline]
            fn partial_cmp(&self, other: &T) -> Option<std::cmp::Ordering> { self.0.partial_cmp(&**other) }
        }
        impl PartialOrd<#name_inner> for #name {
            #[inline]
            fn partial_cmp(&self, other: &#name_inner) -> Option<std::cmp::Ordering> { self.0.partial_cmp(other) }
        }
        impl Ord for #name {
            #[inline]
            fn cmp(&self, other: &Self) -> std::cmp::Ordering { self.0.cmp(&other.0) }
        }
    };

    quote! {
        #basic_impl
        #ops
        #cmp
    }
}

fn generate_modular_subtype(
    name: &impl quote::ToTokens,
    name_inner: &impl quote::ToTokens,
    name_base: &impl quote::ToTokens,
    name_from: &impl quote::ToTokens,
    name_trait: &impl quote::ToTokens,
    constraint: &ConstraintConfig,
    crate_path: &syn::Path,
) -> TokenStream {
    let (first, last) = match constraint {
        ConstraintConfig::Empty => (
            quote! { <#name_from as #crate_path::Scalar>::first() },
            quote! { <#name_from as #crate_path::Scalar>::last() },
        ),
        ConstraintConfig::Derived { .. } => {
            return quote! {
                type #name = #name_from;
            };
        }
        ConstraintConfig::Range(first, last) => (quote! { #name_base(#first) }, quote! { #name_base(#last) }),
        _ => unreachable!("Modular Only Support these Constraints: Empty, Derived, Range"),
    };

    let basic_impl = quote! {
        #[derive(Debug, Clone, Copy)]
        pub struct #name(#name_inner);

        impl #name {
            #[inline]
            pub fn new(v: #name_inner) -> Self {
                <Self as #crate_path::constraint::RangeConstraint>::validate(&v);
                Self(v)
            }
        }

        impl std::ops::Deref for #name {
            type Target = #name_inner;
            fn deref(&self) -> &Self::Target {
                &self.0
            }
        }

        impl std::fmt::Display for #name {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                std::fmt::Display::fmt(&self.0, f)
            }
        }

        impl From<#name_inner> for #name {
            fn from(value: #name_inner) -> Self {
                Self::new(value)
            }
        }

        impl #crate_path::Scalar for #name {
            /// 此处为了平衡语义与易用性，采用Base来代表Inner
            type Inner = #name_base;
            type Base = #name_base;
            #[inline]
            fn first() -> Self::Inner {
                #first
            }
            #[inline]
            fn last() -> Self::Inner {
                #last
            }
            #[inline]
            fn range() -> std::ops::RangeInclusive<Self::Inner> {
                Self::first()..=Self::last()
            }
            #[inline]
            fn min(left: Self::Base, right: Self::Base) -> Self::Base {
                <#name_base as #crate_path::Scalar>::min(left, right)
            }
            #[inline]
            fn max(left: Self::Base, right: Self::Base) -> Self::Base {
                <#name_base as #crate_path::Scalar>::max(left, right)
            }
            #[inline]
            fn succ(arg: Self::Base) -> Self::Base {
                <#name_base as #crate_path::Scalar>::succ(arg)
            }
            #[inline]
            fn pred(arg: Self::Base) -> Self::Base {
                <#name_base as #crate_path::Scalar>::pred(arg)
            }
            #[inline]
            fn image(arg: Self::Base) -> #crate_path::standard::String {
                <#name_base as #crate_path::Scalar>::image(arg)
            }
            #[inline]
            fn wide_image(arg: Self::Base) -> #crate_path::standard::WideString {
                <#name_base as #crate_path::Scalar>::wide_image(arg)
            }
        }

        impl #crate_path::Modular for #name {
            #[inline]
            fn modulus() -> #crate_path::standard::UniversalBigModular {
                <#name_base as #crate_path::Modular>::modulus()
            }
            #[inline]
            fn pos(arg: Self::Base) -> #crate_path::standard::UniversalModular {
                <#name_base as #crate_path::Modular>::pos(arg)
            }
            #[inline]
            fn val(arg: #crate_path::standard::UniversalModular) -> Self::Base {
                <#name_base as #crate_path::Modular>::val(arg)
            }
        }

        impl #name_trait for #name {}

        impl #crate_path::constraint::RangeConstraint for #name {
            type Inner = #name_inner;
            #[inline]
            fn range() -> std::ops::RangeInclusive<Self::Inner> {
                <Self as #crate_path::Scalar>::first().0..=<Self as #crate_path::Scalar>::last().0
            }
        }
    };

    let ops = quote! {
        /// AdaRM A.1
        /// function "-" (Right : Integer'Base) return Integer'Base;
        impl std::ops::Neg for #name {
            type Output = #name_base;
            #[inline]
            fn neg(self) -> Self::Output {
                -#name_base(self.0)
            }
        }

        /// AdaRM A.1
        /// function "abs" (Right : Integer'Base) return Integer'Base;
        impl #name {
            #[inline]
            pub fn abs(self) -> #name_base {
                #name_base(self.0)
            }
        }

        /// AdaRM A.1
        /// function "+" (Left, Right : Integer'Base) return Integer'Base;
        impl<T: #name_trait> std::ops::Add<T> for #name {
            type Output = #name_base;
            #[inline]
            fn add(self, rhs: T) -> Self::Output {
                #name_base(self.0) + rhs
            }
        }

        /// AdaRM A.1
        /// function "+" extension
        impl std::ops::Add<#name_inner> for #name {
            type Output = #name_base;
            #[inline]
            fn add(self, rhs: #name_inner) -> Self::Output {
                self + #name_base::from(rhs)
            }
        }

        /// AdaRM A.1
        /// function "-" (Left, Right : Integer'Base) return Integer'Base;
        impl<T: #name_trait> std::ops::Sub<T> for #name {
            type Output = #name_base;
            #[inline]
            fn sub(self, rhs: T) -> Self::Output {
                #name_base(self.0) - rhs
            }
        }

        /// AdaRM A.1
        /// function "-" extension
        impl std::ops::Sub<#name_inner> for #name {
            type Output = #name_base;
            #[inline]
            fn sub(self, rhs: #name_inner) -> Self::Output {
                self - #name_base::from(rhs)
            }
        }

        /// AdaRM A.1
        /// function "*" (Left, Right : Integer'Base) return Integer'Base;
        impl<T: #name_trait> std::ops::Mul<T> for #name {
            type Output = #name_base;
            #[inline]
            fn mul(self, rhs: T) -> Self::Output {
                #name_base(self.0) * rhs
            }
        }

        /// AdaRM A.1
        /// function "*" extension
        impl std::ops::Mul<#name_inner> for #name {
            type Output = #name_base;
            #[inline]
            fn mul(self, rhs: #name_inner) -> Self::Output {
                self * #name_base::from(rhs)
            }
        }

        /// AdaRM A.1
        /// function "/" (Left, Right : Integer'Base) return Integer'Base;
        impl<T: #name_trait> std::ops::Div<T> for #name {
            type Output = #name_base;
            #[inline]
            fn div(self, rhs: T) -> Self::Output {
                #name_base(self.0) / rhs
            }
        }

        /// AdaRM A.1
        /// function "/" extension
        impl std::ops::Div<#name_inner> for #name {
            type Output = #name_base;
            #[inline]
            fn div(self, rhs: #name_inner) -> Self::Output {
                self / #name_base::from(rhs)
            }
        }

        /// AdaRM A.1
        /// function "rem" (Left, Right : Integer'Base) return Integer'Base;
        impl<T: #name_trait> std::ops::Rem<T> for #name {
            type Output = #name_base;
            #[inline]
            fn rem(self, rhs: T) -> Self::Output {
                #name_base(self.0) % rhs
            }
        }

        /// AdaRM A.1
        /// function "rem" extension
        impl std::ops::Rem<#name_inner> for #name {
            type Output = #name_base;
            #[inline]
            fn rem(self, rhs: #name_inner) -> Self::Output {
                self % #name_base::from(rhs)
            }
        }

        impl #name {
            /// AdaRM A.1
            /// function "mod" (Left, Right : Integer'Base) return Integer'Base;
            #[inline]
            pub fn ada_mod<T: #name_trait>(self, rhs: T) -> #name_base {
                self % rhs
            }
            /// AdaRM A.1
            /// function "**" (Left : Integer'Base; Right : Natural) return Integer'Base;
            #[inline]
            pub fn pow(self, exp: #crate_path::standard::Natural) -> #name_base {
                #name_base(self.0).pow(exp)
            }
        }
    };

    let cmp = quote! {
        impl<T: #name_trait> PartialEq<T> for #name {
            #[inline]
            fn eq(&self, other: &T) -> bool { self.0 == **other }
        }
        impl PartialEq<#name_inner> for #name {
            #[inline]
            fn eq(&self, other: &#name_inner) -> bool { self.0 == *other }
        }
        impl Eq for #name {}

        impl<T: #name_trait> PartialOrd<T> for #name {
            #[inline]
            fn partial_cmp(&self, other: &T) -> Option<std::cmp::Ordering> { self.0.partial_cmp(&**other) }
        }
        impl PartialOrd<#name_inner> for #name {
            #[inline]
            fn partial_cmp(&self, other: &#name_inner) -> Option<std::cmp::Ordering> { self.0.partial_cmp(other) }
        }
        impl Ord for #name {
            #[inline]
            fn cmp(&self, other: &Self) -> std::cmp::Ordering { self.0.cmp(&other.0) }
        }
    };

    quote! {
        #basic_impl
        #ops
        #cmp
    }
}

#[derive(Debug, Clone, Copy)]
enum ModulusOptimization {
    /// 普通模运算
    /// 模值域 [1, 2^32], 且不属于后面两种情况
    Normal,
    /// 2的幂优化：v & (modulus - 1)
    /// 模值域 {2^k}, k in [1, 63]
    PowerOfTwo,
    /// 完全 wrapping：modulus 恰好等于 name_inner 的最大值 + 1
    /// 模值域 {2^64}
    WrapAround,
}

fn analyze_modulus(expr: &syn::Expr, inner_type: &syn::Type) -> ModulusOptimization {
    let modulus = extract_const_int(expr).expect("Invalid_Value, Expected integer");

    if is_wrap_around_fit(inner_type, modulus) {
        ModulusOptimization::WrapAround
    } else if is_power_of_two_expr(modulus) {
        ModulusOptimization::PowerOfTwo
    } else {
        assert!(modulus > 0, "Constraint Error");
        ModulusOptimization::Normal
    }
}

#[inline]
fn is_power_of_two_expr(modulus: u128) -> bool {
    modulus & (modulus - 1) == 0
}

fn extract_const_int(expr: &syn::Expr) -> Option<u128> {
    match expr {
        syn::Expr::Lit(syn::ExprLit {
            lit: syn::Lit::Int(lit_int),
            ..
        }) => {
            if let Ok(val) = lit_int.base10_parse::<u128>() {
                Some(val)
            } else {
                None
            }
        }
        // 对于常见表达式如 1 << 8, 256u32 等也可以识别
        syn::Expr::Binary(bin) if matches!(bin.op, syn::BinOp::Shl(_)) => {
            let lhs = extract_const_int(&bin.left);
            let rhs = extract_const_int(&bin.right);
            match (lhs, rhs) {
                (Some(lhs), Some(rhs)) => Some(lhs << rhs),
                _ => None,
            }
        }
        _ => None,
    }
}

fn is_wrap_around_fit(inner_type: &syn::Type, modulus: u128) -> bool {
    // 检查是否等于类型最大值+1
    match quote!(#inner_type).to_string().as_str() {
        "u8" => modulus == 256,
        "u16" => modulus == 65536,
        "u32" => modulus == 4294967296,
        "u64" => modulus == 18446744073709551616, // [0, 127]
        // ... 其他类型
        _ => false,
    }
}

pub struct FloatingPointGen;

impl CodeGen for FloatingPointGen {
    type Config = FloatingPointConfig;
    fn generate(config: &Self::Config) -> Result<TokenStream, CodeGenError> {
        let name = &config.name;
        let inner_type = &config.inner_type;
        let name_base = quote::format_ident!("{}Base", name);
        let name_trait = quote::format_ident!("{}Subtype", name);
        let name_inner = quote::format_ident!("{}Inner", name);
        let name_type = name.clone();
        let float_precision = match quote!(#inner_type).to_string().as_str() {
            "f32" => syn::parse_str("6").unwrap(),
            "f64" => syn::parse_str("15").unwrap(),
            "f128" => syn::parse_str("18").unwrap(),
            _ => unreachable!("rust没有提供 f32/f64/f128 之外的浮点类型"),
        };
        // 类型约束
        let base_constraint = ConstraintConfig::Digits(float_precision, None);
        let constraint = match &config.range {
            Some(syn::Expr::Array(arr)) => ConstraintConfig::Digits(
                config.digits.clone(),
                Some((arr.elems[0].clone(), arr.elems[1].clone())),
            ),
            None => ConstraintConfig::Digits(config.digits.clone(), None),
            _ => unreachable!("前面已经检查过"),
        };
        let crate_path = &config.crate_path;

        let trait_decl = quote! {
            type #name_inner = #inner_type;

            pub trait #name_trait
            where
                Self: std::ops::Deref<Target = #name_inner> + Sized + #crate_path::constraint::DigitsConstraint,
            {
                /// transform
                fn cast<U>(self) -> U
                where
                    U: From<#name_inner> + #crate_path::constraint::DigitsConstraint
                {
                    <U as #crate_path::constraint::DigitsConstraint>::validate(&self);
                    U::from(*self)
                }
            }
        };

        let base_impl = generate_floating_point_subtype(
            &name_base,
            &name_inner,
            &name_base,
            &name_type,
            &quote! {},
            &name_trait,
            &base_constraint,
            true,
            &crate_path,
        );

        let first_subtype_impl = generate_floating_point_basic_subtype(
            &name,
            &name_inner,
            &name_base,
            &name_type,
            &name_trait,
            &constraint,
            &crate_path,
        );

        let result = quote! {
            #trait_decl
            #base_impl
            #first_subtype_impl
        };

        Ok(result)
    }
}

pub fn generate_floating_point_basic_subtype(
    name: &impl quote::ToTokens,
    name_inner: &impl quote::ToTokens,
    name_base: &impl quote::ToTokens,
    name_type: &impl quote::ToTokens,
    name_trait: &impl quote::ToTokens,
    constraint: &ConstraintConfig,
    crate_path: &syn::Path,
) -> TokenStream {
    let (digits, first, last) = match constraint {
        ConstraintConfig::Digits(digits, None) => (
            quote! { #digits },
            quote! { #name_base(#name_inner::MIN) },
            quote! { #name_base(#name_inner::MAX) },
        ),
        ConstraintConfig::Digits(digits, Some((first, last))) => (
            quote! { #digits },
            quote! { #name_base(#first) },
            quote! { #name_base(#last) },
        ),
        _ => unreachable!("Floating Point Basic Type Only Support one Constraint: Digits"),
    };

    let constraint_impl = match constraint {
        ConstraintConfig::Digits(_, None) => quote! {
            impl #name {
                #[inline]
                pub fn new(v: #name_inner) -> Self {
                    assert!(v.is_finite(), "Constraint_Error");
                    Self(v)
                }
            }
        },
        ConstraintConfig::Digits(_, Some(_)) => quote! {
            impl #name {
                #[inline]
                pub fn new(v: #name_inner) -> Self {
                    assert!(v.is_finite(), "Constraint_Error");
                    <Self as #crate_path::constraint::RangeConstraint>::validate(&v);
                    Self(v)
                }
            }

            impl #crate_path::constraint::RangeConstraint for #name {
                type Inner = #name_inner;

                #[inline]
                fn range() -> std::ops::RangeInclusive<Self::Inner> {
                    <Self as #crate_path::Scalar>::first().0..=<Self as #crate_path::Scalar>::last().0
                }
            }
        },
        _ => unreachable!("Floating Point Basic Type Only Support one Constraint: Digits"),
    };

    let basic_impl = quote! {
        #[derive(Debug, Clone, Copy)]
        pub struct #name(#name_inner);

        #constraint_impl

        impl #name {
            #[inline]
            pub fn from_universal(v: #crate_path::standard::UniversalReal) -> Self {
                assert!(v.is_finite(), "Constraint_Error");
                let min = *<Self as #crate_path::Scalar>::first() as #crate_path::standard::UniversalReal;
                let max = *<Self as #crate_path::Scalar>::last() as #crate_path::standard::UniversalReal;
                assert!(v >= min && v <= max, "Constraint_Error");
                Self(v as #name_inner)
            }
        }

        impl std::ops::Deref for #name {
            type Target = #name_inner;
            #[inline]
            fn deref(&self) -> &Self::Target {
                &self.0
            }
        }

        impl std::fmt::Display for #name {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                std::fmt::Display::fmt(&self.0, f)
            }
        }

        impl From<#name_inner> for #name {
            #[inline]
            fn from(value: #name_inner) -> Self {
                Self::new(value)
            }
        }

        impl #crate_path::Scalar for #name {
            /// 此处为了平衡语义与易用性，采用Base来代表Inner
            /// TBase(f32) 与 TInner(f32)在使用上不会有区别
            type Inner = #name_base;
            type Base = #name_base;

            #[inline]
            fn first() -> Self::Inner {
                #first
            }

            #[inline]
            fn last() -> Self::Inner {
                #last
            }

            #[inline]
            fn range() -> std::ops::RangeInclusive<Self::Inner> {
                Self::first()..=Self::last()
            }

            #[inline]
            fn min(left: Self::Base, right: Self::Base) -> Self::Base {
                #name_base(#name_inner::min(left.0, right.0))
            }

            #[inline]
            fn max(left: Self::Base, right: Self::Base) -> Self::Base {
                #name_base(#name_inner::max(left.0, right.0))
            }

            #[inline]
            fn succ(arg: Self::Base) -> Self::Base {
                let bits = arg.0.to_bits();
                let next = if arg.0 == 0.0 {
                    #name_inner::from_bits(1)
                } else if arg.0.is_sign_positive() {
                    #name_inner::from_bits(bits + 1)
                } else {
                    #name_inner::from_bits(bits - 1)
                };
                if !next.is_finite() || next > #name_inner::MAX {
                    panic!("Constraint_Error")
                }
                #name_base(next)
            }

            #[inline]
            fn pred(arg: Self::Base) -> Self::Base {
                let bits = arg.0.to_bits();
                let prev = if arg.0 == 0.0 {
                    -#name_inner::from_bits(1)
                } else if arg.0.is_sign_negative() {
                    #name_inner::from_bits(bits + 1)
                } else {
                    #name_inner::from_bits(bits - 1)
                };
                if !prev.is_finite() || prev < #name_inner::MIN {
                    panic!("Constraint_Error")
                }
                #name_base(prev)
            }

            #[inline]
            fn image(arg: Self::Base) -> #crate_path::standard::String {
                #crate_path::standard::String::from(format!("{}", *arg).as_str())
            }

            #[inline]
            fn wide_image(arg: Self::Base) -> #crate_path::standard::WideString {
                #crate_path::standard::WideString::from(format!("{}", *arg).as_str())
            }
        }

        impl #crate_path::FloatingPoint for #name {
            #[inline]
            fn digits() -> #crate_path::standard::UniversalInteger {
                #digits as #crate_path::standard::UniversalInteger
            }
        }

        impl #name_trait for #name {}

        impl #crate_path::constraint::DigitsConstraint for #name {
            #[inline]
            fn digits() -> #crate_path::standard::UniversalInteger {
                <Self as #crate_path::FloatingPoint>::digits()
            }
        }
    };

    let ops = quote! {
        /// AdaRM A.1
        /// function "-" (Right : Float) return Float;
        impl std::ops::Neg for #name {
            type Output = #name_type;

            #[inline]
            fn neg(self) -> Self::Output {
                #name_type::new(-self.0)
            }
        }

        /// AdaRM A.1
        /// function "abs" (Right : Float) return Float;
        impl #name {
            #[inline]
            pub fn abs(self) -> #name_type {
                #name_type::new(self.0.abs())
            }
        }

        /// AdaRM A.1
        /// function "+" (Left, Right : Float) return Float;
        impl<T: #name_trait> std::ops::Add<T> for #name {
            type Output = #name_type;

            #[inline]
            fn add(self, rhs: T) -> Self::Output {
                #name_type::new(self.0 + *rhs)
            }
        }

        /// AdaRM A.1
        /// function "+" extension
        impl std::ops::Add<#crate_path::standard::UniversalReal> for #name {
            type Output = #name_type;

            #[inline]
            fn add(self, rhs: #crate_path::standard::UniversalReal) -> Self::Output {
                self + Self::from_universal(rhs)
            }
        }

        /// AdaRM A.1
        /// function "-" (Left, Right : Float) return Float;
        impl<T: #name_trait> std::ops::Sub<T> for #name {
            type Output = #name_type;

            #[inline]
            fn sub(self, rhs: T) -> Self::Output {
                #name_type::new(self.0 - *rhs)
            }
        }

        /// AdaRM A.1
        /// function "-" extension
        impl std::ops::Sub<#crate_path::standard::UniversalReal> for #name {
            type Output = #name_type;

            #[inline]
            fn sub(self, rhs: #crate_path::standard::UniversalReal) -> Self::Output {
                self - Self::from_universal(rhs)
            }
        }

        /// AdaRM A.1
        /// function "*" (Left, Right : Float) return Float;
        impl<T: #name_trait> std::ops::Mul<T> for #name {
            type Output = #name_type;

            #[inline]
            fn mul(self, rhs: T) -> Self::Output {
                #name_type::new(self.0 * *rhs)
            }
        }

        /// AdaRM A.1
        /// function "*" extension
        impl std::ops::Mul<#crate_path::standard::UniversalReal> for #name {
            type Output = #name_type;

            #[inline]
            fn mul(self, rhs: #crate_path::standard::UniversalReal) -> Self::Output {
                self * Self::from_universal(rhs)
            }
        }

        /// AdaRM A.1
        /// function "/" (Left, Right : Float) return Float;
        impl<T: #name_trait> std::ops::Div<T> for #name {
            type Output = #name_type;

            #[inline]
            fn div(self, rhs: T) -> Self::Output {
                assert_ne!(*rhs, 0.0, "Constraint_Error");
                #name_type::new(self.0 / *rhs)
            }
        }

        /// AdaRM A.1
        /// function "/" extension
        impl std::ops::Div<#crate_path::standard::UniversalReal> for #name {
            type Output = #name_type;

            #[inline]
            fn div(self, rhs: #crate_path::standard::UniversalReal) -> Self::Output {
                self / Self::from_universal(rhs)
            }
        }

        impl #name {
            /// AdaRM A.1
            /// function "**" (Left : Float; Right : Integer'Base) return Float;
            #[inline]
            pub fn pow(self, exp: #crate_path::standard::IntegerBase) -> #name_type {
                #name_type::new(self.0.powi(*exp))
            }
        }
    };

    let cmp = quote! {
        impl<T: #name_trait> PartialEq<T> for #name {
            #[inline]
            fn eq(&self, other: &T) -> bool { self.0 == **other }
        }
        impl PartialEq<#name_inner> for #name {
            #[inline]
            fn eq(&self, other: &#name_inner) -> bool { self.0 == *other }
        }

        impl<T: #name_trait> PartialOrd<T> for #name {
            #[inline]
            fn partial_cmp(&self, other: &T) -> Option<std::cmp::Ordering> { self.0.partial_cmp(&**other) }
        }
        impl PartialOrd<#name_inner> for #name {
            #[inline]
            fn partial_cmp(&self, other: &#name_inner) -> Option<std::cmp::Ordering> { self.0.partial_cmp(other) }
        }
    };

    quote! {
        #basic_impl
        #ops
    }
}

pub fn generate_floating_point_subtype(
    name: &impl quote::ToTokens,
    name_inner: &impl quote::ToTokens,
    name_base: &impl quote::ToTokens,
    name_type: &impl quote::ToTokens,
    name_from: &impl quote::ToTokens,
    name_trait: &impl quote::ToTokens,
    constraint: &ConstraintConfig,
    is_base: bool,
    crate_path: &syn::Path,
) -> TokenStream {
    let (digits, first, last) = match constraint {
        ConstraintConfig::Empty => (
            quote! { <#name_base as #crate_path::FloatingPoint>::digits() },
            quote! { #name_base(#name_inner::MIN) },
            quote! { #name_base(#name_inner::MAX) },
        ),
        ConstraintConfig::Derived { .. } => {
            return quote! {
                type #name = #name_from;
            };
        }
        ConstraintConfig::Range(first, last) => (
            quote! { <#name_from as #crate_path::FloatingPoint>::digits() },
            quote! { #name_base(#first) },
            quote! { #name_base(#last) },
        ),
        ConstraintConfig::Digits(digits, None) => {
            if is_base {
                (
                    quote! { #digits },
                    quote! { #name_base(#name_inner::MIN) },
                    quote! { #name_base(#name_inner::MAX) },
                )
            } else {
                (
                    quote! { #digits },
                    quote! { <#name_from as #crate_path::Scalar>::first() },
                    quote! { <#name_from as #crate_path::Scalar>::last() },
                )
            }
        }
        ConstraintConfig::Digits(digits, Some((first, last))) => (
            quote! { #digits },
            quote! { #name_base(#first) },
            quote! { #name_base(#last) },
        ),
        _ => unreachable!("Floating Point Only Support these Constraints: Empty, Derived, Range, Digits"),
    };

    let range_constraint_impl = match constraint {
        ConstraintConfig::Derived { range: true, .. }
        | ConstraintConfig::Range(..)
        | ConstraintConfig::Digits(_, Some(_)) => quote! {
            impl #name {
                #[inline]
                pub fn new(v: #name_inner) -> Self {
                    assert!(v.is_finite(), "Constraint_Error");
                    <Self as #crate_path::constraint::RangeConstraint>::validate(&v);
                    Self(v)
                }
            }
            impl #crate_path::constraint::RangeConstraint for #name {
                type Inner = #name_inner;
                #[inline]
                fn range() -> std::ops::RangeInclusive<Self::Inner> {
                    <Self as #crate_path::Scalar>::first().0..=<Self as #crate_path::Scalar>::last().0
                }
            }
        },
        ConstraintConfig::Empty
        | ConstraintConfig::Derived { range: false, .. }
        | ConstraintConfig::Digits(_, None) => quote! {
            impl #name {
                #[inline]
                pub fn new(v: #name_inner) -> Self {
                    assert!(v.is_finite(), "Constraint_Error");
                    Self(v)
                }
            }
        },
        _ => unreachable!("Floating Point Only Support these Constraints: Empty, Derived, Range, Digits"),
    };

    let basic_impl = quote! {
        #[derive(Debug, Clone, Copy)]
        pub struct #name(#name_inner);

        #range_constraint_impl

        impl #name {
            #[inline]
            pub fn from_universal(v: #crate_path::standard::UniversalReal) -> Self {
                assert!(v.is_finite(), "Constraint_Error");
                let min = *<Self as #crate_path::Scalar>::first() as #crate_path::standard::UniversalReal;
                let max = *<Self as #crate_path::Scalar>::last() as #crate_path::standard::UniversalReal;
                assert!(v >= min && v <= max, "Constraint_Error");
                Self::new(v as #name_inner)
            }
        }

        impl std::ops::Deref for #name {
            type Target = #name_inner;
            #[inline]
            fn deref(&self) -> &Self::Target {
                &self.0
            }
        }

        impl std::fmt::Display for #name {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                std::fmt::Display::fmt(&self.0, f)
            }
        }

        impl From<#name_inner> for #name {
            #[inline]
            fn from(value: #name_inner) -> Self {
                Self::new(value)
            }
        }

        impl #crate_path::Scalar for #name {
            /// 此处为了平衡语义与易用性，采用Base来代表Inner
            /// TBase(f32) 与 TInner(f32)在使用上不会有区别
            type Inner = #name_base;
            type Base = #name_base;

            #[inline]
            fn first() -> Self::Inner {
                #first
            }

            #[inline]
            fn last() -> Self::Inner {
                #last
            }

            #[inline]
            fn range() -> std::ops::RangeInclusive<Self::Inner> {
                Self::first()..=Self::last()
            }

            #[inline]
            fn min(left: Self::Base, right: Self::Base) -> Self::Base {
                <#name_type as #crate_path::Scalar>::min(left, right)
            }

            #[inline]
            fn max(left: Self::Base, right: Self::Base) -> Self::Base {
                <#name_type as #crate_path::Scalar>::max(left, right)
            }

            #[inline]
            fn succ(arg: Self::Base) -> Self::Base {
                <#name_type as #crate_path::Scalar>::succ(arg)
            }

            #[inline]
            fn pred(arg: Self::Base) -> Self::Base {
                <#name_type as #crate_path::Scalar>::pred(arg)
            }

            #[inline]
            fn image(arg: Self::Base) -> #crate_path::standard::String {
                <#name_base as #crate_path::Scalar>::image(arg)
            }

            #[inline]
            fn wide_image(arg: Self::Base) -> #crate_path::standard::WideString {
                <#name_base as #crate_path::Scalar>::wide_image(arg)
            }
        }

        impl #crate_path::FloatingPoint for #name {
            #[inline]
            fn digits() -> #crate_path::standard::UniversalInteger {
                #digits as #crate_path::standard::UniversalInteger
            }
        }

        impl #name_trait for #name {}

        impl #crate_path::constraint::DigitsConstraint for #name {
            #[inline]
            fn digits() -> #crate_path::standard::UniversalInteger {
                <Self as #crate_path::FloatingPoint>::digits()
            }
        }
    };

    let ops = quote! {
        /// AdaRM A.1
        /// function "-" (Right : Float) return Float;
        impl std::ops::Neg for #name {
            type Output = #name_type;

            #[inline]
            fn neg(self) -> Self::Output {
                -#name_type::new(self.0)
            }
        }

        /// AdaRM A.1
        /// function "abs" (Right : Float) return Float;
        impl #name {
            #[inline]
            pub fn abs(self) -> #name_type {
                #name_type::new(self.0).abs()
            }
        }

        /// AdaRM A.1
        /// function "+" (Left, Right : Float) return Float;
        impl<T: #name_trait> std::ops::Add<T> for #name {
            type Output = #name_type;

            #[inline]
            fn add(self, rhs: T) -> Self::Output {
                #name_type::new(self.0) + rhs
            }
        }

        /// AdaRM A.1
        /// function "+" extension
        impl std::ops::Add<#crate_path::standard::UniversalReal> for #name {
            type Output = #name_type;

            #[inline]
            fn add(self, rhs: #crate_path::standard::UniversalReal) -> Self::Output {
                self + #name_type::from_universal(rhs)
            }
        }

        /// AdaRM A.1
        /// function "-" (Left, Right : Float) return Float;
        impl<T: #name_trait> std::ops::Sub<T> for #name {
            type Output = #name_type;

            #[inline]
            fn sub(self, rhs: T) -> Self::Output {
                #name_type::new(self.0) - rhs
            }
        }

        /// AdaRM A.1
        /// function "-" extension
        impl std::ops::Sub<#crate_path::standard::UniversalReal> for #name {
            type Output = #name_type;

            #[inline]
            fn sub(self, rhs: #crate_path::standard::UniversalReal) -> Self::Output {
                self - #name_type::from_universal(rhs)
            }
        }

        /// AdaRM A.1
        /// function "*" (Left, Right : Float) return Float;
        impl<T: #name_trait> std::ops::Mul<T> for #name {
            type Output = #name_type;

            #[inline]
            fn mul(self, rhs: T) -> Self::Output {
                #name_type::new(self.0) * rhs
            }
        }

        /// AdaRM A.1
        /// function "*" extension
        impl std::ops::Mul<#crate_path::standard::UniversalReal> for #name {
            type Output = #name_type;

            #[inline]
            fn mul(self, rhs: #crate_path::standard::UniversalReal) -> Self::Output {
                self * #name_type::from_universal(rhs)
            }
        }

        /// AdaRM A.1
        /// function "/" (Left, Right : Float) return Float;
        impl<T: #name_trait> std::ops::Div<T> for #name {
            type Output = #name_type;

            #[inline]
            fn div(self, rhs: T) -> Self::Output {
                #name_type::new(self.0) / rhs
            }
        }

        /// AdaRM A.1
        /// function "/" extension
        impl std::ops::Div<#crate_path::standard::UniversalReal> for #name {
            type Output = #name_type;

            #[inline]
            fn div(self, rhs: #crate_path::standard::UniversalReal) -> Self::Output {
                self / #name_type::from_universal(rhs)
            }
        }

        impl #name {
            /// AdaRM A.1
            /// function "**" (Left : Float; Right : Integer'Base) return Float;
            #[inline]
            pub fn pow(self, exp: #crate_path::standard::IntegerBase) -> #name_type {
                #name_type::new(self.0).pow(exp)
            }
        }
    };

    let cmp = quote! {
        impl<T: #name_trait> PartialEq<T> for #name {
            #[inline]
            fn eq(&self, other: &T) -> bool { self.0 == **other }
        }
        impl PartialEq<#name_inner> for #name {
            #[inline]
            fn eq(&self, other: &#name_inner) -> bool { self.0 == *other }
        }

        impl<T: #name_trait> PartialOrd<T> for #name {
            #[inline]
            fn partial_cmp(&self, other: &T) -> Option<std::cmp::Ordering> { self.0.partial_cmp(&**other) }
        }
        impl PartialOrd<#name_inner> for #name {
            #[inline]
            fn partial_cmp(&self, other: &#name_inner) -> Option<std::cmp::Ordering> { self.0.partial_cmp(other) }
        }
    };

    quote! {
        #basic_impl
        #ops
        #cmp
    }
}

pub struct ArrayGen;

impl CodeGen for ArrayGen {
    type Config = ArrayConfig;
    fn generate(config: &Self::Config) -> Result<TokenStream, CodeGenError> {
        let name = &config.name;
        let name_trait = quote::format_ident!("{}Subtype", name);
        let name_inner = quote::format_ident!("{}Inner", name);
        let name_component = quote::format_ident!("{}Component", name);
        let name_constraint = quote::format_ident!("{}Constraint", name);
        let crate_path = &config.crate_path;
        let component_type = &config.component_type;
        let dim = config.dim;
        if config.shape.len() != config.offset.len() {
            return Err(CodeGenError::InvalidConfig(format!(
                "Array offset length ({}) must equal shape length ({})",
                config.offset.len(),
                config.shape.len()
            )));
        }

        let constraint = ConstraintConfig::Index {
            shape: config.shape.clone(),
            offset: config.offset.clone(),
            index_types: config.index_types.clone(),
        };

        let mut nested_component_type = quote! { #component_type };
        for _ in 0..dim {
            nested_component_type = quote! { Vec<#nested_component_type> };
        }

        let trait_decl = quote! {
            type #name_component = #component_type;
            pub trait #name_trait
            where
                Self: std::ops::Deref<Target = #name_inner> + Into<#name_inner> + Sized,
            {
                /// transform
                #[inline]
                fn cast<U>(self) -> U
                where
                    U: From<#name_inner>
                {
                    U::from(self.into())
                }
            }
        };

        let dim_lit = proc_macro2::Literal::usize_unsuffixed(dim);
        let mut nested_if = quote! {};
        let mut current_path = quote! { data };
        for idx in (1..dim).rev() {
            let idx_lit = proc_macro2::Literal::usize_unsuffixed(idx);
            let level_ident = quote::format_ident!("level{}", idx);
            let block = quote! {
                if let Some(#level_ident) = #current_path.get(0) {
                    dims[#idx_lit] = #level_ident.len() as #crate_path::standard::UniversalModular;
                    #nested_if
                }
            };
            nested_if = block;
            current_path = quote! { #level_ident };
        }

        let inner_impl = quote! {
            type #name_inner = #nested_component_type;
        };

        let first_subtype_impl =
            generate_array_basic_subtype(&name, &name_inner, &name_trait, &constraint, &crate_path);

        let result = quote! {
            #trait_decl
            #inner_impl
            #first_subtype_impl
        };

        Ok(result)
    }
}

pub fn generate_array_basic_subtype(
    name: &impl quote::ToTokens,
    name_inner: &impl quote::ToTokens,
    name_trait: &impl quote::ToTokens,
    constraint: &ConstraintConfig,
    crate_path: &syn::Path,
) -> TokenStream {
    let (shape, offset, index_types) = match constraint {
        ConstraintConfig::Index {
            shape,
            offset,
            index_types,
        } => (shape, offset, index_types),
        _ => unreachable!("Array Basic Type Only Support one Constraint: Index"),
    };

    let constraint_impl = if shape.is_empty() {
        quote! {
            impl #name {
                #[inline]
                pub fn new(v: #name_inner) -> Self {
                    Self(v)
                }
            }
        }
    } else {
        let first_methods: Vec<_> = index_types
            .iter()
            .enumerate()
            .map(|(idx, ty)| {
                let method_name = quote::format_ident!("first_{}", idx + 1);
                let offset_expr = &offset[idx];
                quote! {
                    #[inline]
                    pub fn #method_name() -> #ty {
                        #crate_path::standard::UniversalModular::from_ne_bytes(#offset_expr.to_ne_bytes()) as #ty
                    }
                }
            })
            .collect();
        let last_methods: Vec<_> = index_types
            .iter()
            .enumerate()
            .map(|(idx, ty)| {
                let method_name = quote::format_ident!("last_{}", idx + 1);
                let shape_expr = &shape[idx];
                let offset_expr = &offset[idx];
                quote! {
                    #[inline]
                    pub fn #method_name() -> #ty {
                        (#crate_path::standard::UniversalModular::from_ne_bytes(#offset_expr.to_ne_bytes())
                            .wrapping_add(#crate_path::standard::UniversalModular::from_ne_bytes(#shape_expr.to_ne_bytes()).wrapping_sub(1))) as #ty
                    }
                }
            })
            .collect();

        let first_arms: Vec<_> = shape
            .iter()
            .zip(offset.iter())
            .enumerate()
            .map(|(idx, (_shape_expr, offset_expr))| {
                let idx_lit = proc_macro2::Literal::usize_unsuffixed(idx);
                quote! { #idx_lit => #crate_path::standard::UniversalModular::from_ne_bytes(#offset_expr.to_ne_bytes()), }
            })
            .collect();
        let last_arms: Vec<_> = shape
            .iter()
            .zip(offset.iter())
            .enumerate()
            .map(|(idx, (shape_expr, offset_expr))| {
                let idx_lit = proc_macro2::Literal::usize_unsuffixed(idx);
                quote! {
                    #idx_lit => #crate_path::standard::UniversalModular::from_ne_bytes(#offset_expr.to_ne_bytes()).
                                wrapping_add((#shape_expr as u64).wrapping_sub(1)),
                }
            })
            .collect();
        let length_arms: Vec<_> = shape
            .iter()
            .enumerate()
            .map(|(idx, shape_expr)| {
                let idx_lit = proc_macro2::Literal::usize_unsuffixed(idx);
                quote! { #idx_lit => #shape_expr as u64, }
            })
            .collect();
        let ndim_literal = proc_macro2::Literal::u64_unsuffixed(shape.len() as u64);

        // 构建从 inner 值计算 shape 的表达式
        let dim = shape.len();
        let shape_from_inner: Vec<TokenStream> = (0..dim)
            .map(|d| {
                let indexes = std::iter::repeat(quote! { [0] }).take(d).collect::<Vec<_>>();
                let access = if d == 0 {
                    quote! { v.len() }
                } else {
                    quote! { v #(#indexes)* .len() }
                };
                quote! { #access as #crate_path::standard::UniversalModular }
            })
            .collect();

        quote! {
            impl #name {
                #[inline]
                pub fn new(v: #name_inner) -> Self {
                    <Self as #crate_path::constraint::IndexConstraint>::validate(
                        &[#(#shape_from_inner),*]
                    );
                    Self(v)
                }

                #(#first_methods)*
                #(#last_methods)*
            }

            impl #crate_path::constraint::IndexConstraint for #name {
                fn shape() -> Vec<#crate_path::standard::UniversalModular> {
                    vec![#(#shape),*]
                }
            }

            impl #crate_path::Array for #name {
                #[inline]
                fn first(n: #crate_path::standard::UniversalInteger) -> #crate_path::standard::UniversalModular {
                    match n {
                        #(#first_arms)*
                        _ => panic!("Constraint_Error"),
                    }
                }

                #[inline]
                fn last(n: #crate_path::standard::UniversalInteger) -> #crate_path::standard::UniversalModular {
                    match n {
                        #(#last_arms)*
                        _ => panic!("Constraint_Error"),
                    }
                }

                #[inline]
                fn range(n: #crate_path::standard::UniversalInteger) -> std::ops::RangeInclusive<#crate_path::standard::UniversalModular> {
                    Self::first(n)..=Self::last(n)
                }

                #[inline]
                fn length(n: #crate_path::standard::UniversalInteger) -> #crate_path::standard::UniversalModular {
                    match n {
                        #(#length_arms)*
                        _ => panic!("Constraint_Error"),
                    }
                }

                #[inline]
                fn ndim() -> #crate_path::standard::UniversalModular {
                    #ndim_literal
                }
            }
        }
    };

    quote! {
        #[derive(Debug, Clone)]
        pub struct #name(#name_inner);

        #constraint_impl

        impl std::ops::Deref for #name {
            type Target = #name_inner;
            #[inline]
            fn deref(&self) -> &Self::Target {
                &self.0
            }
        }

        impl std::ops::DerefMut for #name {
            #[inline]
            fn deref_mut(&mut self) -> &mut Self::Target {
                &mut self.0
            }
        }

        impl From<#name_inner> for #name {
            #[inline]
            fn from(value: #name_inner) -> Self {
                Self::new(value)
            }
        }

        impl From<#name> for #name_inner {
            #[inline]
            fn from(value: #name) -> Self {
                value.0
            }
        }

        impl #name_trait for #name {}
    }
}

pub fn generate_array_subtype(
    name: &impl quote::ToTokens,
    name_inner: &impl quote::ToTokens,
    name_trait: &impl quote::ToTokens,
    name_from: &impl quote::ToTokens,
    constraint: &ConstraintConfig,
    crate_path: &syn::Path,
) -> TokenStream {
    match constraint {
        ConstraintConfig::Derived { .. } => quote! {
            type #name = #name_from;
        },
        ConstraintConfig::Index { .. } => {
            generate_array_basic_subtype(name, name_inner, name_trait, constraint, crate_path)
        }
        _ => unreachable!("Array Basic Type Only Support one Constraint: Derived, Index"),
    }
}

pub struct RecordGen;

impl CodeGen for RecordGen {
    type Config = RecordConfig;
    fn generate(config: &Self::Config) -> Result<TokenStream, CodeGenError> {
        let name = &config.name;
        let name_trait = quote::format_ident!("{}Subtype", name);
        let name_inner = quote::format_ident!("{}Inner", name);
        let name_variant = quote::format_ident!("{}VariantPart", name);
        let name_builder = quote::format_ident!("{}Builder", name);
        let name_constraint = quote::format_ident!("{}Constraint", name);
        let discriminants = &config.discriminants;
        let components = &config.components;
        let component_pool = &config.variant_part.component_pool;
        let variants = &config.variant_part.variants;
        let scrutinees = &config.variant_part.scrutinees;
        let crate_path = &config.crate_path;

        let trait_decl = quote! {
            pub trait #name_trait
            where
                Self: std::ops::Deref<Target = #name_inner> + Into<#name_inner> + Sized,
            {
                /// transform
                fn cast<U>(self) -> U
                where
                    U: From<#name_inner>
                {
                    U::from(self.into())
                }
            }
        };

        // 组件中的判别式
        let (discriminants_decl, discriminants_getters): (Vec<_>, Vec<_>) = discriminants
            .iter()
            .map(|s| {
                let name = &s.name;
                let ty = &s.ty;
                let fn_name = quote::format_ident!("get_{}", name);
                let decl = quote! {#name: #ty};
                let getters = quote! {
                    #[inline]
                    pub fn #fn_name(&self) -> #ty {
                        self.#name
                    }
                };
                (decl, getters)
            })
            .unzip();

        // 组件中的固定组件
        let components_decl = components.iter().map(|s| {
            let name = &s.name;
            let ty = &s.ty;
            quote! {pub #name: #ty}
        });

        let mut field_types = std::collections::HashMap::<String, syn::Type>::new();
        let mut field_case_indices = std::collections::HashMap::<String, Vec<usize>>::new();
        let mut ordered_variant_components: Vec<(syn::Ident, syn::Type)> = Vec::new();
        let mut seen_variant_fields = std::collections::HashSet::<String>::new();
        let max_len = component_pool.iter().map(std::vec::Vec::len).max().unwrap_or(0);

        // 按“索引对齐”顺序收集字段，复杂度 O(n * l)
        for idx in 0..max_len {
            for (case_idx, components) in component_pool.iter().enumerate() {
                if let Some(component) = components.get(idx) {
                    let key = component.name.to_string();
                    let current_ty = component.ty.clone();

                    if let Some(existing_ty) = field_types.get(&key) {
                        if quote!(#existing_ty).to_string() != quote!(#current_ty).to_string() {
                            return Err(CodeGenError::InvalidConfig(format!(
                                "Inconsistent type for variant component '{}': '{}' vs '{}'",
                                key,
                                quote!(#existing_ty),
                                quote!(#current_ty)
                            )));
                        }
                    } else {
                        field_types.insert(key.clone(), current_ty.clone());
                    }

                    let indices = field_case_indices.entry(key.clone()).or_default();
                    if !indices.contains(&case_idx) {
                        indices.push(case_idx);
                    }

                    if seen_variant_fields.insert(key) {
                        ordered_variant_components.push((component.name.clone(), current_ty));
                    }
                }
            }
        }

        let mut builder_field_types = std::collections::HashMap::<String, syn::Type>::new();
        let mut ordered_builder_components: Vec<(syn::Ident, syn::Type)> = Vec::new();
        for c in components {
            let key = c.name.to_string();
            let c_ty = c.ty.clone();
            if let Some(existing_ty) = builder_field_types.get(&key) {
                if quote!(#existing_ty).to_string() != quote!(#c_ty).to_string() {
                    return Err(CodeGenError::InvalidConfig(format!(
                        "Inconsistent type for builder component '{}': '{}' vs '{}'",
                        key,
                        quote!(#existing_ty),
                        quote!(#c_ty)
                    )));
                }
            } else {
                builder_field_types.insert(key.clone(), c_ty.clone());
                ordered_builder_components.push((c.name.clone(), c_ty));
            }
        }
        for (name, ty) in &ordered_variant_components {
            let key = name.to_string();
            if let Some(existing_ty) = builder_field_types.get(&key) {
                if quote!(#existing_ty).to_string() != quote!(#ty).to_string() {
                    return Err(CodeGenError::InvalidConfig(format!(
                        "Inconsistent type for builder component '{}': '{}' vs '{}'",
                        key,
                        quote!(#existing_ty),
                        quote!(#ty)
                    )));
                }
            } else {
                builder_field_types.insert(key.clone(), ty.clone());
                ordered_builder_components.push((name.clone(), ty.clone()));
            }
        }

        // 组件中的可变部分
        let (variant_decl, variant_getters, variant_setters) = {
            let enums = component_pool.iter().enumerate().map(|(i, components)| {
                let enum_name = quote::format_ident!("Case{}", i);
                if components.is_empty() {
                    quote! {#enum_name}
                } else {
                    let components = components.iter().map(|s| {
                        let name = &s.name;
                        let ty = &s.ty;
                        quote! {#name: #ty}
                    });
                    quote! {
                        #enum_name {
                            #(#components,)*
                        }
                    }
                }
            });

            let decl = quote! {
                #[derive(Debug)]
                pub enum #name_variant {
                    #(#enums),*
                }
            };

            let getters = ordered_variant_components.iter().map(|(field_name, ty)| {
                let getter_name = quote::format_ident!("get_{}", field_name);
                let getter_mut_name = quote::format_ident!("get_{}_mut", field_name);
                let key = field_name.to_string();
                let case_indices = field_case_indices.get(&key).cloned().unwrap_or_default();
                let getter_patterns: Vec<_> = case_indices
                    .iter()
                    .map(|i| {
                        let enum_name = quote::format_ident!("Case{}", i);
                        quote! { #name_variant::#enum_name { #field_name, .. } }
                    })
                    .collect();
                let getter_mut_patterns = getter_patterns.clone();

                quote! {
                    #[inline]
                    pub fn #getter_name(&self) -> Option<&#ty> {
                        match &self.variant_part {
                            #(#getter_patterns)|* => Some(#field_name),
                            _ => None,
                        }
                    }

                    #[inline]
                    pub fn #getter_mut_name(&mut self) -> Option<&mut #ty> {
                        match &mut self.variant_part {
                            #(#getter_mut_patterns)|* => Some(#field_name),
                            _ => None,
                        }
                    }
                }
            });

            let setters = ordered_variant_components.iter().map(|(field_name, ty)| {
                let setter_name = quote::format_ident!("set_{}", field_name);
                let key = field_name.to_string();
                let case_indices = field_case_indices.get(&key).cloned().unwrap_or_default();
                let setter_patterns: Vec<_> = case_indices
                    .iter()
                    .map(|i| {
                        let enum_name = quote::format_ident!("Case{}", i);
                        quote! { #name_variant::#enum_name { #field_name, .. } }
                    })
                    .collect();

                quote! {
                    #[inline]
                    pub fn #setter_name(&mut self, value: #ty) -> bool {
                        match &mut self.variant_part {
                            #(#setter_patterns)|* => {
                                *#field_name = value;
                                true
                            }
                            _ => false,
                        }
                    }
                }
            });

            let getters = quote! { #(#getters)* };
            let setters = quote! { #(#setters)* };
            (decl, getters, setters)
        };

        let struct_basic_decl = quote! {
            #[derive(Debug)]
            pub struct #name(#name_inner);

            impl #name {
                #[inline]
                pub fn new(v: #name_inner) -> Self {
                    Self(v)
                }
            }

            impl std::ops::Deref for #name {
                type Target = #name_inner;
                fn deref(&self) -> &Self::Target {
                    &self.0
                }
            }

            impl std::ops::DerefMut for #name {
                fn deref_mut(&mut self) -> &mut Self::Target {
                    &mut self.0
                }
            }

            impl From<#name_inner> for #name {
                #[inline]
                fn from(value: #name_inner) -> Self {
                    Self::new(value)
                }
            }

            impl From<#name> for #name_inner {
                #[inline]
                fn from(value: #name) -> Self {
                    value.0
                }
            }

            impl #name_trait for #name {}
        };

        let struct_decl = match (
            discriminants.is_empty(), // 判别式
            components.is_empty(),    // 组件
            scrutinees.is_empty(),    // 可变部分匹配对象
            variants.is_empty(),      // 匹配模式与相应组件
        ) {
            // NULL RECORD
            (true, true, true, true) => quote! {
                #[derive(Debug)]
                pub struct #name_inner;

                #struct_basic_decl
            },
            // components only
            (_, false, true, true) => quote! {
                #[derive(Debug)]
                pub struct #name_inner {
                    #(#discriminants_decl,)*
                    #(#components_decl,)*
                }

                impl #name_inner {
                    #(#discriminants_getters)*
                }

                #struct_basic_decl
            },
            // variant_part only
            (false, true, false, false) => {
                quote! {
                    #variant_decl

                    #[derive(Debug)]
                    pub struct #name_inner {
                        #(#discriminants_decl,)*
                        variant_part: #name_variant,
                    }

                    impl #name_inner {
                        #(#discriminants_getters)*
                        #variant_getters
                        #variant_setters
                    }

                    #struct_basic_decl
                }
            }
            // componets + variant_part
            (false, false, false, false) => {
                quote! {
                    #variant_decl

                    #[derive(Debug)]
                    pub struct #name_inner {
                        #(#discriminants_decl,)*
                        #(#components_decl,)*
                        variant_part: #name_variant,
                    }

                    impl #name_inner {
                        #(#discriminants_getters)*
                        #variant_getters
                        #variant_setters
                    }

                    #struct_basic_decl
                }
            }
            _ => unreachable!("语法与语义分析中不允许其他情况出现"),
        };

        let builder_discriminant_fields = discriminants.iter().map(|d| {
            let n = &d.name;
            let t = &d.ty;
            quote! { pub #n: Option<#t> }
        });
        let discriminant_setter_names: Vec<_> = discriminants.iter().map(|d| &d.name).collect();
        let discriminant_setter_types: Vec<_> = discriminants.iter().map(|d| &d.ty).collect();
        let discriminant_setter_fields: Vec<_> = discriminants.iter().map(|d| &d.name).collect();
        let builder_component_fields = ordered_builder_components.iter().map(|(n, t)| {
            quote! { pub #n: Option<#t> }
        });
        let constraint_fields = discriminants.iter().map(|d| {
            let n = &d.name;
            let t = &d.ty;
            quote! { pub #n: Option<#t> }
        });

        let builder_default_discriminants = discriminants.iter().map(|d| {
            let n = &d.name;
            quote! { #n: None }
        });
        let builder_default_components = ordered_builder_components.iter().map(|(n, _)| {
            quote! { #n: None }
        });
        let constraint_default_fields = discriminants.iter().map(|d| {
            let n = &d.name;
            quote! { #n: None }
        });

        let build_discriminant_bindings = discriminants.iter().enumerate().map(|(i, d)| {
            let n = &d.name;
            let t = &d.ty;
            let local = quote::format_ident!("__disc_{}", i);
            quote! {
                let #local: #t = match self.#n {
                    Some(v) => match constraint.#n {
                        Some(__constr_v) => {
                            assert!(v == __constr_v, "Constraint_Error");
                            v
                        }
                        None => v,
                    }
                    None => match constraint.#n {
                        Some(v) => v,
                        None => panic!("Constraint_Error"),
                    },
                };
            }
        });
        let build_discriminant_struct_fields = discriminants.iter().enumerate().map(|(i, d)| {
            let n = &d.name;
            let local = quote::format_ident!("__disc_{}", i);
            quote! { #n: #local }
        });

        let scrutinee_locals: Vec<syn::Ident> = if scrutinees.is_empty() {
            Vec::new()
        } else {
            let mut locals = Vec::with_capacity(scrutinees.len());
            for s in scrutinees {
                let pos = discriminants.iter().position(|d| d.name == s.name).ok_or_else(|| {
                    CodeGenError::InvalidConfig(format!("Scrutinee '{}' is not found in discriminants", s.name))
                })?;
                locals.push(quote::format_ident!("__disc_{}", pos));
            }
            locals
        };

        let fixed_component_struct_fields = components.iter().map(|c| {
            let n = &c.name;
            quote! {
                #n: self.#n.unwrap_or_else(|| panic!("Constraint_Error"))
            }
        });

        let expected_variant_idx_arms = variants.iter().map(|v| {
            // pattern == `_` 视为 others
            let pattern = &v.pattern;
            let idx = v.idx;
            if matches!(pattern, syn::Pat::Wild(_)) {
                quote! { _ => #idx, }
            } else {
                quote! { #pattern => #idx, }
            }
        });

        let build_variant_from_idx_arms = component_pool.iter().enumerate().map(|(i, comps)| {
            let enum_name = quote::format_ident!("Case{}", i);
            let forbidden_fields: Vec<_> = ordered_variant_components
                .iter()
                .filter_map(|(name, _)| {
                    if comps.iter().any(|c| c.name == *name) {
                        None
                    } else {
                        Some(name.clone())
                    }
                })
                .collect();
            let extra_field_check = if forbidden_fields.is_empty() {
                quote! {}
            } else {
                let conds = forbidden_fields.iter().map(|name| quote! { self.#name.is_some() });
                quote! {
                    if #(#conds)||* {
                        panic!("Constraint_Error");
                    }
                }
            };
            if comps.is_empty() {
                quote! {
                    #i => {
                        #extra_field_check
                        #name_variant::#enum_name
                    },
                }
            } else {
                let fields = comps.iter().map(|c| {
                    let n = &c.name;
                    quote! { #n: self.#n.unwrap_or_else(|| 0.into()) }
                });
                quote! {
                    #i => {
                        #extra_field_check
                        #name_variant::#enum_name {
                            #(#fields,)*
                        }
                    },
                }
            }
        });

        let has_variant_part = !scrutinees.is_empty() && !variants.is_empty();
        let has_others = variants.iter().any(|v| matches!(&v.pattern, syn::Pat::Wild(_)));
        let expected_variant_fallback_arm = if has_others {
            quote! {}
        } else {
            quote! { _ => panic!("Constraint_Error"), }
        };
        let expected_variant_idx_expr = if scrutinee_locals.len() == 1 {
            let s = &scrutinee_locals[0];
            quote! {
                match #s {
                    #(#expected_variant_idx_arms)*
                    #expected_variant_fallback_arm
                }
            }
        } else {
            quote! {
                match (#(#scrutinee_locals),*) {
                    #(#expected_variant_idx_arms)*
                    #expected_variant_fallback_arm
                }
            }
        };
        let build_body = if has_variant_part {
            quote! {
                #(#build_discriminant_bindings)*

                let __expected_variant_idx: usize = #expected_variant_idx_expr;

                let __variant_part = match __expected_variant_idx {
                    #(#build_variant_from_idx_arms)*
                    _ => panic!("Constraint_Error"),
                };

                #name::new(#name_inner {
                    #(#build_discriminant_struct_fields,)*
                    #(#fixed_component_struct_fields,)*
                    variant_part: __variant_part,
                })
            }
        } else {
            quote! {
                #(#build_discriminant_bindings)*

                #name::new(#name_inner {
                    #(#build_discriminant_struct_fields,)*
                    #(#fixed_component_struct_fields,)*
                })
            }
        };

        let builder_decl = quote! {
            #[derive(Debug)]
            pub struct #name_constraint {
                #(#constraint_fields,)*
            }

            impl Default for #name_constraint {
                fn default() -> Self {
                    Self {
                        #(#constraint_default_fields,)*
                    }
                }
            }

            #[derive(Debug)]
            pub struct #name_builder {
                #(#builder_discriminant_fields,)*
                #(#builder_component_fields,)*
            }

            impl Default for #name_builder {
                fn default() -> Self {
                    Self {
                        #(#builder_default_discriminants,)*
                        #(#builder_default_components,)*
                    }
                }
            }

            impl #name_builder {
                #(
                    #[inline]
                    pub fn #discriminant_setter_names(mut self, value: #discriminant_setter_types) -> Self {
                        self.#discriminant_setter_fields = Some(value);
                        self
                    }
                )*
                #[inline]
                pub fn build(self) -> #name {
                    self.build_constraint(#name_constraint::default())
                }

                #[inline]
                pub fn build_constraint(self, constraint: #name_constraint) -> #name {
                    #build_body
                }
            }
        };

        // 简单记录（无判别式、无可变部分）添加 Default 实现
        let is_simple_record = discriminants.is_empty() && !has_variant_part;
        let default_impl = if is_simple_record {
            let default_fields = components.iter().map(|c| {
                let n = &c.name;
                quote! { #n: 0.into() }
            });
            quote! {
                impl Default for #name {
                    fn default() -> Self {
                        #name::new(#name_inner {
                            #(#default_fields,)*
                        })
                    }
                }
            }
        } else {
            quote! {}
        };

        let result = quote! {
            #trait_decl
            #struct_decl
            #builder_decl
            #default_impl
        };

        Ok(result)
    }
}

pub struct SubtypeGen;

impl CodeGen for SubtypeGen {
    type Config = SubtypeConfig;
    fn generate(config: &Self::Config) -> Result<TokenStream, CodeGenError> {
        let name = &config.name;
        let name_base = append_segment_suffix(&config.type_path, "Base");
        let name_inner = append_segment_suffix(&config.type_path, "Inner");
        let name_type = &config.type_path;
        let name_from = &config.type_from;
        let name_trait = append_segment_suffix(&config.type_path, "Subtype");
        let constraint = &config.constraint;
        let crate_path = &config.crate_path;

        let result = match &config.type_kind {
            TypeKind::Enumeration => generate_enumeration_subtype(
                &name,
                &name_inner,
                &name_base,
                &name_from,
                &name_trait,
                &constraint,
                &crate_path,
            ),
            TypeKind::SignedInteger => generate_signed_integer_subtype(
                &name,
                &name_inner,
                &name_base,
                &name_from,
                &name_trait,
                &constraint,
                &crate_path,
            ),
            TypeKind::Modular => generate_modular_subtype(
                &name,
                &name_inner,
                &name_base,
                &name_from,
                &name_trait,
                &constraint,
                &crate_path,
            ),
            TypeKind::FloatingPoint => generate_floating_point_subtype(
                &name,
                &name_inner,
                &name_base,
                &name_type,
                &name_from,
                &name_trait,
                &constraint,
                false,
                &crate_path,
            ),
            TypeKind::Array => {
                generate_array_subtype(&name, &name_inner, &name_trait, &name_from, &constraint, &crate_path)
            }
            _ => todo!(),
        };

        Ok(result)
    }
}

/// 为路径的最后一个片段拼接后缀
fn append_segment_suffix(path: &syn::Path, suffix: &str) -> syn::Path {
    let mut new_path = path.clone();
    if let Some(last_segment) = new_path.segments.last_mut() {
        let new_ident = quote::format_ident!("{}{}", &last_segment.ident, suffix);
        last_segment.ident = new_ident;
    }
    new_path
}

#[cfg(test)]
mod tests {
    use crate::{
        ArrayConfig, ArrayGen, CodeGen, ModularConfig, ModularGen, SignedIntegerConfig, SignedIntegerGen,
        SubtypeConfig, SubtypeGen,
        codegen::types::{EnumerationGen, FloatingPointGen, RecordGen},
        config::{
            ComponentConfig, ConstraintConfig, DiscriminantConfig, EnumerationConfig, FloatingPointConfig,
            RecordConfig, VariantConfig, VariantPartConfig,
        },
    };
    use darling::FromMeta;
    use darling::ast::NestedMeta;
    use std::process::Command;
    #[test]
    fn test_generate() {
        // let config = EnumerationConfig {
        //     name: syn::parse_str("Hello").unwrap(),
        //     elems: syn::parse_str("[A, B, C, D, E, F, G]").unwrap(),
        //     representation: syn::parse_str("u8").unwrap(),
        //     crate_path: syn::parse_str("crate").unwrap(),
        // };

        // let result = EnumerationGen::generate(&config).unwrap();
        // let result_str = result.to_string();

        // let config = SignedIntegerConfig {
        //     name: syn::parse_str("Hello").unwrap(),
        //     range: syn::parse_str("[1, 100]").unwrap(),
        //     inner_type: syn::parse_str("i32").unwrap(),
        //     crate_path: syn::parse_str("crate").unwrap(),
        // };

        // let result = SignedIntegerGen::generate(&config).unwrap();
        // let result_str = result.to_string();

        // let config = ModularConfig {
        //     name: syn::parse_str("Hello").unwrap(),
        //     modulus: syn::parse_str("114514").unwrap(),
        //     inner_type: syn::parse_str("u32").unwrap(),
        //     crate_path: syn::parse_str("crate").unwrap(),
        // };

        // let result = ModularGen::generate(&config).unwrap();
        // let result_str = result.to_string();

        let config = FloatingPointConfig {
            name: syn::parse_str("Hello").unwrap(),
            digits: syn::parse_str("11").unwrap(),
            inner_type: syn::parse_str("f32").unwrap(),
            // range: Some(syn::parse_str("[0.0, 100.0]").unwrap()),
            range: None,
            crate_path: syn::parse_str("crate").unwrap(),
        };

        let result = FloatingPointGen::generate(&config).unwrap();
        let result_str = result.to_string();

        // let config = RecordConfig {
        //     name: syn::parse_str("Hello").unwrap(),
        //     discriminants: vec![
        //         DiscriminantConfig {
        //             name: syn::parse_str("Kind").unwrap(),
        //             ty: syn::parse_str("u8").unwrap(),
        //             default_value: Some(syn::parse_str("0").unwrap()),
        //         },
        //         DiscriminantConfig {
        //             name: syn::parse_str("Test").unwrap(),
        //             ty: syn::parse_str("u8").unwrap(),
        //             default_value: None,
        //         },
        //     ],
        //     components: vec![ComponentConfig {
        //         name: syn::parse_str("Id").unwrap(),
        //         ty: syn::parse_str("u32").unwrap(),
        //         default_value: None,
        //     }],
        //     variant_part: VariantPartConfig {
        //         scrutinees: vec![
        //             DiscriminantConfig {
        //                 name: syn::parse_str("Kind").unwrap(),
        //                 ty: syn::parse_str("u8").unwrap(),
        //                 default_value: None,
        //             },
        //             DiscriminantConfig {
        //                 name: syn::parse_str("Test").unwrap(),
        //                 ty: syn::parse_str("u8").unwrap(),
        //                 default_value: None,
        //             },
        //         ],
        //         component_pool: vec![
        //             // abc
        //             vec![
        //                 ComponentConfig {
        //                     name: syn::parse_str("a").unwrap(),
        //                     ty: syn::parse_str("i32").unwrap(),
        //                     default_value: None,
        //                 },
        //                 ComponentConfig {
        //                     name: syn::parse_str("b").unwrap(),
        //                     ty: syn::parse_str("i32").unwrap(),
        //                     default_value: None,
        //                 },
        //                 ComponentConfig {
        //                     name: syn::parse_str("c").unwrap(),
        //                     ty: syn::parse_str("i32").unwrap(),
        //                     default_value: None,
        //                 },
        //             ],
        //             // abcd
        //             vec![
        //                 ComponentConfig {
        //                     name: syn::parse_str("a").unwrap(),
        //                     ty: syn::parse_str("i32").unwrap(),
        //                     default_value: None,
        //                 },
        //                 ComponentConfig {
        //                     name: syn::parse_str("b").unwrap(),
        //                     ty: syn::parse_str("i32").unwrap(),
        //                     default_value: None,
        //                 },
        //                 ComponentConfig {
        //                     name: syn::parse_str("c").unwrap(),
        //                     ty: syn::parse_str("i32").unwrap(),
        //                     default_value: None,
        //                 },
        //                 ComponentConfig {
        //                     name: syn::parse_str("d").unwrap(),
        //                     ty: syn::parse_str("i32").unwrap(),
        //                     default_value: None,
        //                 },
        //             ],
        //             // abe
        //             vec![
        //                 ComponentConfig {
        //                     name: syn::parse_str("a").unwrap(),
        //                     ty: syn::parse_str("i32").unwrap(),
        //                     default_value: None,
        //                 },
        //                 ComponentConfig {
        //                     name: syn::parse_str("b").unwrap(),
        //                     ty: syn::parse_str("i32").unwrap(),
        //                     default_value: None,
        //                 },
        //                 ComponentConfig {
        //                     name: syn::parse_str("e").unwrap(),
        //                     ty: syn::parse_str("i32").unwrap(),
        //                     default_value: None,
        //                 },
        //             ],
        //             // fgh
        //             vec![
        //                 ComponentConfig {
        //                     name: syn::parse_str("f").unwrap(),
        //                     ty: syn::parse_str("i32").unwrap(),
        //                     default_value: None,
        //                 },
        //                 ComponentConfig {
        //                     name: syn::parse_str("g").unwrap(),
        //                     ty: syn::parse_str("i32").unwrap(),
        //                     default_value: None,
        //                 },
        //                 ComponentConfig {
        //                     name: syn::parse_str("h").unwrap(),
        //                     ty: syn::parse_str("i32").unwrap(),
        //                     default_value: None,
        //                 },
        //             ],
        //             // fgi
        //             vec![
        //                 ComponentConfig {
        //                     name: syn::parse_str("f").unwrap(),
        //                     ty: syn::parse_str("i32").unwrap(),
        //                     default_value: None,
        //                 },
        //                 ComponentConfig {
        //                     name: syn::parse_str("g").unwrap(),
        //                     ty: syn::parse_str("i32").unwrap(),
        //                     default_value: None,
        //                 },
        //                 ComponentConfig {
        //                     name: syn::parse_str("i").unwrap(),
        //                     ty: syn::parse_str("i32").unwrap(),
        //                     default_value: None,
        //                 },
        //             ],
        //         ],
        //         variants: vec![
        //             VariantConfig {
        //                 pattern: syn::Pat::parse_multi.parse2(quote!((0, 0) | (5, 5))).unwrap(),
        //                 idx: 0,
        //             },
        //             VariantConfig {
        //                 pattern: syn::Pat::parse_multi.parse2(quote!((1, 1))).unwrap(),
        //                 idx: 1,
        //             },
        //             VariantConfig {
        //                 pattern: syn::Pat::parse_multi.parse2(quote!((2, 2))).unwrap(),
        //                 idx: 2,
        //             },
        //             VariantConfig {
        //                 pattern: syn::Pat::parse_multi.parse2(quote!((3, 3))).unwrap(),
        //                 idx: 3,
        //             },
        //             VariantConfig {
        //                 pattern: syn::Pat::parse_multi.parse2(quote!((4, 4))).unwrap(),
        //                 idx: 4,
        //             },
        //             VariantConfig {
        //                 pattern: syn::Pat::parse_multi.parse2(quote!(_)).unwrap(),
        //                 idx: 1,
        //             },
        //         ],
        //     },
        //     crate_path: syn::parse_str("crate").unwrap(),
        // };

        // let result = RecordGen::generate(&config).unwrap();
        // let result_str = result.to_string();

        // let config = SubtypeConfig {
        //     name: syn::parse_str("Hello").unwrap(),
        //     type_path: syn::parse_str("crate::standard::Integer").unwrap(),
        //     type_kind: TypeKind::SignedInteger,
        //     constraint: ConstraintConfig::Range(syn::parse_str("1").unwrap(), syn::parse_str("100").unwrap()),
        //     crate_path: syn::parse_str("crate").unwrap(),
        // };

        // let result = SubtypeGen::generate(&config).unwrap();
        // let result_str = result.to_string();

        // 输出到文件
        let output_path =
            "/home/rat/repositories/NKU-DevHub/Final_Thesis/ada2rust/crates/ada-runtime/tests/generated_code.rs";
        std::fs::write(output_path, &result_str).expect("Failed to write generated code");

        // 使用 rustfmt 格式化
        Command::new("rustfmt")
            .arg(output_path)
            .output()
            .expect("Failed to run rustfmt");

        println!("Generated code written to: {}", output_path);
    }

    #[test]
    fn test_generate_macro() {
        // 使用 proc_macro2::TokenStream 构造输入并通过 darling 解析为 NestedMeta
        // Enumeration
        // let input = r#"
        //     name = Boolean,
        //     elems = [False, True],
        //     representation = u8,
        //     crate_path = "crate",
        // "#;

        // let ts: proc_macro2::TokenStream = input.parse().expect("failed to parse tokenstream2");
        // let nested = darling::ast::NestedMeta::parse_meta_list(ts).expect("failed to parse nested meta list");
        // let cfg = EnumerationConfig::from_list(&nested).expect("failed to build RecordConfig from list");

        // let tokens = EnumerationGen::generate(&cfg).expect("codegen failed");
        // let s = tokens.to_string();

        // SignedInteger
        let input = r#"
            name = Integer,
            range = [i32::MIN, i32::MAX],
            inner_type = "i32",
            crate_path = "crate",
        "#;

        let ts: proc_macro2::TokenStream = input.parse().expect("failed to parse tokenstream2");
        let nested = darling::ast::NestedMeta::parse_meta_list(ts).expect("failed to parse nested meta list");
        let cfg = SignedIntegerConfig::from_list(&nested).expect("failed to build RecordConfig from list");

        let tokens = SignedIntegerGen::generate(&cfg).expect("codegen failed");
        let s = tokens.to_string();

        // Modular
        // let input = r#"
        //     name = ModNormal,
        //     modulus = 4294967291,
        //     inner_type = "u32",
        //     crate_path = crate,
        // "#;

        // let ts: proc_macro2::TokenStream = input.parse().expect("failed to parse tokenstream2");
        // let nested = darling::ast::NestedMeta::parse_meta_list(ts).expect("failed to parse nested meta list");
        // let cfg = ModularConfig::from_list(&nested).expect("failed to build RecordConfig from list");

        // let tokens = ModularGen::generate(&cfg).expect("codegen failed");
        // let s = tokens.to_string();

        // Float
        // let input = r#"
        //     name = TestFloat,
        //     digits = 6,
        //     range = [-10.0, 10.0],
        //     inner_type = "f32",
        //     crate_path = "crate",
        // "#;

        // let ts: proc_macro2::TokenStream = input.parse().expect("failed to parse tokenstream2");
        // let nested = darling::ast::NestedMeta::parse_meta_list(ts).expect("failed to parse nested meta list");
        // let cfg = FloatingPointConfig::from_list(&nested).expect("failed to build RecordConfig from list");

        // let tokens = FloatingPointGen::generate(&cfg).expect("codegen failed");
        // let s = tokens.to_string();

        // Array
        // let input = r#"
        //     name = TestArray2D,
        //     component_type = i32,
        //     index_types = [i32, i32],
        //     dim = 2,
        //     crate_path = "crate",
        // "#;

        // let ts: proc_macro2::TokenStream = input.parse().expect("failed to parse tokenstream2");
        // let nested = darling::ast::NestedMeta::parse_meta_list(ts).expect("failed to parse nested meta list");
        // let cfg = ArrayConfig::from_list(&nested).expect("failed to build RecordConfig from list");

        // let tokens = ArrayGen::generate(&cfg).expect("codegen failed");
        // let s = tokens.to_string();

        // Record
        // let input = r#"
        //     name = Student,
        //     discriminants = [],
        //     components = [[id, u32], [name, std::string::String], [age, u8], [gpa, f32]],
        //     variant_part = [[], [], []],
        //     crate_path = crate,
        // "#;

        // let ts: proc_macro2::TokenStream = input.parse().expect("failed to parse tokenstream2");
        // let nested = darling::ast::NestedMeta::parse_meta_list(ts).expect("failed to parse nested meta list");
        // let cfg = RecordConfig::from_list(&nested).expect("failed to build RecordConfig from list");

        // let tokens = RecordGen::generate(&cfg).expect("codegen failed");
        // let s = tokens.to_string();

        // Subtype
        // let input = r#"
        //     name = TestArray2DConstrained,
        //     type_path = TestArray2D,
        //     type_from = TestArray2D,
        //     type_kind = Array,
        //     index = ([2, 3], [1, 1], [i32, i32]),
        //     crate_path = "crate",
        // "#;

        // let ts: proc_macro2::TokenStream = input.parse().expect("failed to parse tokenstream2");
        // let nested = darling::ast::NestedMeta::parse_meta_list(ts).expect("failed to parse nested meta list");
        // let cfg = SubtypeConfig::from_list(&nested).expect("failed to build RecordConfig from list");

        // let tokens = SubtypeGen::generate(&cfg).expect("codegen failed");
        // let s = tokens.to_string();

        let output_path =
            "/home/rat/repositories/NKU-DevHub/Final_Thesis/ada2rust/crates/ada-runtime/src/generated_code.rs";
        std::fs::write(output_path, &s).expect("Failed to write generated code");

        // 使用 rustfmt 格式化
        Command::new("rustfmt")
            .arg(output_path)
            .output()
            .expect("Failed to run rustfmt");

        println!("Generated code written to: {}", output_path);
    }

    #[test]
    fn test_rust() {
        #[derive(Debug, Clone)]
        struct A(Vec<Vec<i32>>);
        struct B(A);

        impl std::ops::Deref for A {
            type Target = Vec<Vec<i32>>;

            fn deref(&self) -> &Self::Target {
                &self.0
            }
        }

        impl std::ops::Deref for B {
            type Target = A;

            fn deref(&self) -> &Self::Target {
                &self.0
            }
        }

        let a = A(vec![vec![10, 20], vec![30, 40]]);
        let b = B(a.clone());
        assert_eq!(a[0][1], 20);
        assert_eq!(b[0][1], 20);
    }
}

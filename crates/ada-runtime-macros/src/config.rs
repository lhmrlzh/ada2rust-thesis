use darling::FromMeta;
use quote::quote;
use quote::ToTokens;
use syn::parse::Parser;

fn default_crate_path() -> syn::Path {
    syn::parse_str("ada_runtime").unwrap()
}

fn default_representation() -> syn::Ident {
    syn::parse_str("u8").unwrap()
}

#[derive(Debug, FromMeta)]
pub struct EnumerationConfig {
    pub name: syn::Ident, // 名称
    pub elems: syn::Expr, // 值域，只支持 [a, b] 的类型，并且要求a, b的类型与inner_type一致（暂不做检查）
    #[darling(default = "default_representation")]
    pub representation: syn::Ident, // 用于值标注，默认为u8
    #[darling(default = "default_crate_path")]
    pub crate_path: syn::Path, // 决定 trait 的路径前缀
}

impl EnumerationConfig {
    pub fn parse(input: proc_macro::TokenStream) -> darling::Result<Self> {
        let nested = darling::ast::NestedMeta::parse_meta_list(input.into())?;
        let config = Self::from_list(&nested)?;
        Self::validate_elems(&config.elems);
        Ok(config)
    }

    fn validate_elems(elems: &syn::Expr) -> darling::Result<()> {
        match elems {
            syn::Expr::Array(arr) => Ok(()),
            _ => Err(darling::Error::custom("range 必须是两个元素，例如 [-100, 100]").with_span(elems)),
        }
    }
}

#[derive(Debug, FromMeta)]
pub struct SignedIntegerConfig {
    pub name: syn::Ident,      // 名称
    pub range: syn::Expr,      // 值域，只支持 [a, b] 的类型，并且要求a, b的类型与inner_type一致（暂不做检查）
    pub inner_type: syn::Type, // 内部类型（数据类型）
    #[darling(default = "default_crate_path")]
    pub crate_path: syn::Path, // 决定 trait 的路径前缀
}

impl SignedIntegerConfig {
    pub fn parse(input: proc_macro::TokenStream) -> darling::Result<Self> {
        let nested = darling::ast::NestedMeta::parse_meta_list(input.into())?;
        let config = Self::from_list(&nested)?;
        Self::validate_range(&config.range)?;
        Ok(config)
    }

    fn validate_range(range: &syn::Expr) -> darling::Result<()> {
        match range {
            syn::Expr::Array(arr) if arr.elems.len() == 2 => Ok(()),
            _ => Err(darling::Error::custom("range 必须是两个元素，例如 [-100, 100]").with_span(range)),
        }
    }
}

#[derive(Debug, FromMeta)]
pub struct ModularConfig {
    pub name: syn::Ident,      // 名称
    pub modulus: syn::Expr,    // 模数
    pub inner_type: syn::Type, // 内部类型（数据类型）
    #[darling(default = "default_crate_path")]
    pub crate_path: syn::Path, // 决定 trait 的路径前缀
}

impl ModularConfig {
    pub fn parse(input: proc_macro::TokenStream) -> darling::Result<Self> {
        let nested = darling::ast::NestedMeta::parse_meta_list(input.into())?;
        let config = Self::from_list(&nested)?;
        Self::validate_modulus(&config.modulus)?;
        Ok(config)
    }

    fn validate_modulus(modulus: &syn::Expr) -> darling::Result<()> {
        Ok(())
    }
}

#[derive(Debug, FromMeta)]
pub struct FloatingPointConfig {
    pub name: syn::Ident,  // 名称
    pub digits: syn::Expr, // 精度
    #[darling(default)]
    pub range: Option<syn::Expr>, // 值域
    pub inner_type: syn::Type, // 内部类型（数据类型）
    #[darling(default = "default_crate_path")]
    pub crate_path: syn::Path, // 决定 trait 的路径前缀
}

impl FloatingPointConfig {
    pub fn parse(input: proc_macro::TokenStream) -> darling::Result<Self> {
        let nested = darling::ast::NestedMeta::parse_meta_list(input.into())?;
        let config = Self::from_list(&nested)?;
        Self::validate_digits(&config.digits, &config.inner_type)?;
        if let Some(range) = &config.range {
            Self::validate_range(range)?;
        }
        Ok(config)
    }

    fn validate_digits(digits: &syn::Expr, inner_type: &syn::Type) -> darling::Result<()> {
        match digits {
            syn::Expr::Lit(syn::ExprLit {
                lit: syn::Lit::Int(lit_int),
                ..
            }) => {
                if let Ok(val) = lit_int.base10_parse::<i64>() {
                    if val <= 0 {
                        return Err(
                            darling::Error::custom(format!("digits must be positive, got {}", val)).with_span(digits)
                        );
                    }

                    let digits_range = match quote! {#inner_type}.to_string().as_str() {
                        "f32" => 1..=6,
                        "f64" => 7..=15,
                        "f128" => 16..=18,
                        inner_type => unreachable!("unsupported inner type: {}", inner_type),
                    };
                    if digits_range.contains(&val) {
                        Ok(())
                    } else {
                        Err(darling::Error::custom(format!(
                            "digits {} not suitable for {}: expected [{}, {}]",
                            val,
                            quote!(#inner_type),
                            digits_range.start(),
                            digits_range.end()
                        ))
                        .with_span(digits))
                    }
                } else {
                    Err(darling::Error::custom("digits must be an integer literal, e.g. 11").with_span(digits))
                }
            }
            _ => Err(darling::Error::custom("digits must be an integer literal, e.g. 11").with_span(digits)),
        }
    }

    fn validate_range(range: &syn::Expr) -> darling::Result<()> {
        match range {
            syn::Expr::Array(arr) if arr.elems.len() == 2 => Ok(()),
            _ => Err(darling::Error::custom("range 必须是两个元素，例如 [-100, 100]").with_span(range)),
        }
    }
}

#[derive(Debug, FromMeta)]
pub struct OrdinaryFixedPointConfig {
    pub name: syn::Ident, // 名称
    pub delta: syn::Expr, // 精度
    #[darling(default)]
    pub range: Option<syn::Expr>, // 值域
    pub inner_type: syn::Type, // 内部类型（数据类型）
    #[darling(default = "default_crate_path")]
    pub crate_path: syn::Path, // 决定 trait 的路径前缀
}

impl OrdinaryFixedPointConfig {
    pub fn parse(input: proc_macro::TokenStream) -> darling::Result<Self> {
        let nested = darling::ast::NestedMeta::parse_meta_list(input.into())?;
        let config = Self::from_list(&nested)?;
        // Self::validate_digits(&config.digits, &config.inner_type)?;
        // if let Some(range) = &config.range {
        //     Self::validate_range(range)?;
        // }
        Ok(config)
    }

    fn validate_digits(digits: &syn::Expr, inner_type: &syn::Type) -> darling::Result<()> {
        match digits {
            syn::Expr::Lit(syn::ExprLit {
                lit: syn::Lit::Int(lit_int),
                ..
            }) => {
                if let Ok(val) = lit_int.base10_parse::<i64>() {
                    if val <= 0 {
                        return Err(
                            darling::Error::custom(format!("digits must be positive, got {}", val)).with_span(digits)
                        );
                    }

                    let digits_range = match quote! {#inner_type}.to_string().as_str() {
                        "f32" => 1..=6,
                        "f64" => 7..=15,
                        "f128" => 16..=18,
                        inner_type => unreachable!("unsupported inner type: {}", inner_type),
                    };
                    if digits_range.contains(&val) {
                        Ok(())
                    } else {
                        Err(darling::Error::custom(format!(
                            "digits {} not suitable for {}: expected [{}, {}]",
                            val,
                            quote!(#inner_type),
                            digits_range.start(),
                            digits_range.end()
                        ))
                        .with_span(digits))
                    }
                } else {
                    Err(darling::Error::custom("digits must be an integer literal, e.g. 11").with_span(digits))
                }
            }
            _ => Err(darling::Error::custom("digits must be an integer literal, e.g. 11").with_span(digits)),
        }
    }

    fn validate_range(range: &syn::Expr) -> darling::Result<()> {
        match range {
            syn::Expr::Array(arr) if arr.elems.len() == 2 => Ok(()),
            _ => Err(darling::Error::custom("range 必须是两个元素，例如 [-100, 100]").with_span(range)),
        }
    }
}

#[derive(Debug)]
pub struct ArrayConfig {
    pub name: syn::Ident,            // 名称
    pub component_type: syn::Type,   // 内部类型
    pub index_types: Vec<syn::Type>, // 各维的索引类型
    pub dim: usize,                  // 维度数，必须是字面量
    pub shape: Vec<syn::Expr>,       // 形状（若为空则不受约束）
    pub offset: Vec<syn::Expr>,      // 各维的起始索引偏移（若为空则不受约束）
    pub crate_path: syn::Path,       // 决定 trait 的路径前缀
}

impl FromMeta for ArrayConfig {
    fn from_list(items: &[darling::ast::NestedMeta]) -> darling::Result<Self> {
        let mut name = None;
        let mut component_type = None;
        let mut index_types = Vec::new();
        let mut dim = None;
        let mut shape = Vec::new();
        let mut offset = Vec::new();
        let mut crate_path = None;

        for item in items {
            if let darling::ast::NestedMeta::Meta(syn::Meta::NameValue(nv)) = item {
                let ident = nv
                    .path
                    .get_ident()
                    .ok_or_else(|| darling::Error::custom("Expected identifier"))?
                    .to_string();

                match ident.as_str() {
                    "name" => {
                        if let syn::Expr::Path(p) = &nv.value {
                            name = p.path.get_ident().cloned();
                        }
                    }
                    "component_type" => {
                        if let syn::Expr::Path(p) = &nv.value {
                            component_type = Some(syn::Type::Path(syn::TypePath {
                                qself: None,
                                path: p.path.clone(),
                            }));
                        }
                    }
                    "index_types" => {
                        index_types = parse_type_vec(&nv.value, "index_types")?;
                    }
                    "dim" => {
                        dim = Some(parse_dim_literal(&nv.value)?);
                    }
                    "shape" => {
                        shape = parse_expr_vec(&nv.value, "shape")?;
                    }
                    "offset" => {
                        offset = parse_expr_vec(&nv.value, "offset")?;
                    }
                    "crate_path" => match &nv.value {
                        syn::Expr::Lit(syn::ExprLit {
                            lit: syn::Lit::Str(s), ..
                        }) => {
                            crate_path = Some(syn::parse_str(s.value().as_str())?);
                        }
                        syn::Expr::Path(p) => {
                            crate_path = Some(p.path.clone());
                        }
                        _ => {
                            return Err(darling::Error::custom("crate_path must be a string literal or path")
                                .with_span(&nv.value));
                        }
                    },
                    _ => {}
                }
            }
        }

        Ok(ArrayConfig {
            name: name.ok_or_else(|| darling::Error::missing_field("name"))?,
            component_type: component_type.ok_or_else(|| darling::Error::missing_field("component_type"))?,
            index_types,
            dim: dim.ok_or_else(|| darling::Error::missing_field("dim"))?,
            shape,
            offset,
            crate_path: crate_path.unwrap_or_else(default_crate_path),
        })
    }
}

impl ArrayConfig {
    pub fn parse(input: proc_macro::TokenStream) -> darling::Result<Self> {
        let nested = darling::ast::NestedMeta::parse_meta_list(input.into())?;
        let config = Self::from_list(&nested)?;
        Ok(config)
    }
}

fn parse_dim_literal(value: &syn::Expr) -> darling::Result<usize> {
    match value {
        syn::Expr::Lit(syn::ExprLit {
            lit: syn::Lit::Int(lit_int),
            ..
        }) => {
            let dim = lit_int
                .base10_parse::<usize>()
                .map_err(|_| darling::Error::custom("dim must be a usize integer literal").with_span(value))?;
            if dim == 0 {
                Err(darling::Error::custom("dim must be a positive usize literal").with_span(value))
            } else {
                Ok(dim)
            }
        }
        _ => Err(darling::Error::custom("dim must be an integer literal, e.g. dim = 3").with_span(value)),
    }
}

fn parse_expr_vec(value: &syn::Expr, field_name: &str) -> darling::Result<Vec<syn::Expr>> {
    if let syn::Expr::Array(arr) = value {
        Ok(arr.elems.iter().cloned().collect())
    } else {
        Err(darling::Error::custom(format!("{} must be an array, e.g., [1, 2, 3]", field_name)).with_span(value))
    }
}

fn parse_type_vec(value: &syn::Expr, field_name: &str) -> darling::Result<Vec<syn::Type>> {
    if let syn::Expr::Array(arr) = value {
        let mut types = Vec::new();
        for elem in &arr.elems {
            match elem {
                syn::Expr::Path(path) => {
                    types.push(syn::Type::Path(syn::TypePath {
                        qself: None,
                        path: path.path.clone(),
                    }));
                }
                _ => {
                    return Err(darling::Error::custom(format!(
                        "{} must be an array of type paths, e.g. [u32, i32]",
                        field_name
                    ))
                    .with_span(elem));
                }
            }
        }
        Ok(types)
    } else {
        Err(darling::Error::custom(format!("{} must be an array, e.g. [u32, i32]", field_name)).with_span(value))
    }
}

fn parse_usize_literal(value: &syn::Expr) -> darling::Result<usize> {
    match value {
        syn::Expr::Lit(syn::ExprLit {
            lit: syn::Lit::Int(lit_int),
            ..
        }) => lit_int
            .base10_parse::<usize>()
            .map_err(|_| darling::Error::custom("derive index must be a usize literal").with_span(value)),
        _ => Err(darling::Error::custom("derive index must be a usize literal").with_span(value)),
    }
}

fn parse_bool_literal(value: &syn::Expr, field_name: &str) -> darling::Result<bool> {
    match value {
        syn::Expr::Lit(syn::ExprLit {
            lit: syn::Lit::Bool(lit_bool),
            ..
        }) => Ok(lit_bool.value),
        _ => Err(
            darling::Error::custom(format!("{} must be a boolean literal, e.g. true or false", field_name))
                .with_span(value),
        ),
    }
}

#[derive(Debug)]
pub struct RecordConfig {
    pub name: syn::Ident,                       // 名称
    pub discriminants: Vec<DiscriminantConfig>, // 判别式
    pub components: Vec<ComponentConfig>,       // 组件
    pub variant_part: VariantPartConfig,        // 可变部分
    pub crate_path: syn::Path,                  // 决定 trait 的路径前缀
}

impl RecordConfig {
    pub fn parse(input: proc_macro::TokenStream) -> darling::Result<Self> {
        let nested = darling::ast::NestedMeta::parse_meta_list(input.into())?;
        let config = Self::from_list(&nested)?;
        Ok(config)
    }
}

impl FromMeta for RecordConfig {
    fn from_list(items: &[darling::ast::NestedMeta]) -> darling::Result<Self> {
        let mut name = None;
        let mut discriminants: Option<Vec<DiscriminantConfig>> = None;
        let mut components: Option<Vec<ComponentConfig>> = None;
        let mut variant_part: Option<VariantPartConfig> = None;
        let mut crate_path = None;

        for item in items {
            if let darling::ast::NestedMeta::Meta(syn::Meta::NameValue(nv)) = item {
                let ident = nv
                    .path
                    .get_ident()
                    .ok_or_else(|| darling::Error::custom("Expected identifier"))?
                    .to_string();

                match ident.as_str() {
                    "name" => {
                        if let syn::Expr::Path(p) = &nv.value {
                            name = p.path.get_ident().cloned();
                        }
                    }
                    "discriminants" => {
                        discriminants = Some(parse_discriminants_expr(&nv.value, "discriminants")?);
                    }
                    "components" => {
                        components = Some(parse_components_expr(&nv.value, "components")?);
                    }
                    "variant_part" => {
                        variant_part = Some(parse_variant_part_expr(&nv.value)?);
                    }
                    "crate_path" => match &nv.value {
                        syn::Expr::Lit(syn::ExprLit {
                            lit: syn::Lit::Str(s), ..
                        }) => {
                            crate_path = Some(syn::parse_str(s.value().as_str())?);
                        }
                        syn::Expr::Path(p) => {
                            crate_path = Some(p.path.clone());
                        }
                        _ => {
                            return Err(darling::Error::custom("crate_path must be a string literal or path")
                                .with_span(&nv.value));
                        }
                    },
                    _ => {}
                }
            }
        }

        Ok(RecordConfig {
            name: name.ok_or_else(|| darling::Error::missing_field("name"))?,
            discriminants: discriminants.unwrap_or_default(),
            components: components.unwrap_or_default(),
            variant_part: variant_part.unwrap_or(VariantPartConfig {
                scrutinees: Vec::new(),
                component_pool: Vec::new(),
                variants: Vec::new(),
            }),
            crate_path: crate_path.unwrap_or_else(default_crate_path),
        })
    }
}

fn parse_discriminants_expr(value: &syn::Expr, field_name: &str) -> darling::Result<Vec<DiscriminantConfig>> {
    let arr = match value {
        syn::Expr::Array(arr) => arr,
        _ => {
            return Err(darling::Error::custom(format!(
                "{} must be an array, e.g., [[D, Boolean], [K, Integer, 0]]",
                field_name
            ))
            .with_span(value));
        }
    };

    let mut out = Vec::new();
    for (idx, elem) in arr.elems.iter().enumerate() {
        out.push(parse_discriminant_config(elem, &format!("{}[{}]", field_name, idx))?);
    }
    Ok(out)
}

fn parse_components_expr(value: &syn::Expr, field_name: &str) -> darling::Result<Vec<ComponentConfig>> {
    let arr = match value {
        syn::Expr::Array(arr) => arr,
        _ => {
            return Err(darling::Error::custom(format!(
                "{} must be an array, e.g., [[X, Integer], [Y, Float, 0.0]]",
                field_name
            ))
            .with_span(value));
        }
    };

    let mut out = Vec::new();
    for (idx, elem) in arr.elems.iter().enumerate() {
        out.push(parse_component_config(elem, &format!("{}[{}]", field_name, idx))?);
    }
    Ok(out)
}

fn parse_variant_part_expr(value: &syn::Expr) -> darling::Result<VariantPartConfig> {
    let arr = match value {
        syn::Expr::Array(arr) => arr,
        _ => {
            return Err(
                darling::Error::custom("variant_part must be [scrutinees, component_pool, variants]").with_span(value),
            );
        }
    };

    if arr.elems.len() != 3 {
        return Err(darling::Error::custom(
            "variant_part must have 3 elements: [scrutinees, component_pool, variants]",
        )
        .with_span(value));
    }

    let scrutinees = parse_discriminants_expr(&arr.elems[0], "variant_part.scrutinees")?;
    let component_pool = parse_component_pool_expr(&arr.elems[1], "variant_part.component_pool")?;
    let variants = parse_variant_configs_expr(&arr.elems[2], "variant_part.variants")?;

    // 约定：pattern 为 `_` 表示 others（即匹配兜底分支）
    let others_positions: Vec<usize> = variants
        .iter()
        .enumerate()
        .filter_map(|(i, v)| {
            if let syn::Pat::Wild(_) = &v.pattern {
                Some(i)
            } else {
                None
            }
        })
        .collect();
    if others_positions.len() > 1 {
        return Err(darling::Error::custom(
            "variant_part.variants contains multiple others branches (pattern == `_`); only one is allowed",
        )
        .with_span(&arr.elems[2]));
    }
    if let Some(pos) = others_positions.first().copied()
        && pos + 1 != variants.len()
    {
        return Err(darling::Error::custom(format!(
            "variant_part.variants[{}] is others (pattern == `_`) and must be the last variant",
            pos
        ))
        .with_span(&arr.elems[2]));
    }

    for (i, v) in variants.iter().enumerate() {
        if v.idx >= component_pool.len() {
            return Err(darling::Error::custom(format!(
                "variant_part.variants[{}].idx={} out of bounds for component_pool length {}",
                i,
                v.idx,
                component_pool.len()
            ))
            .with_span(&arr.elems[2]));
        }
    }

    Ok(VariantPartConfig {
        scrutinees,
        component_pool,
        variants,
    })
}

fn parse_component_pool_expr(value: &syn::Expr, field_name: &str) -> darling::Result<Vec<Vec<ComponentConfig>>> {
    let arr = match value {
        syn::Expr::Array(arr) => arr,
        _ => {
            return Err(darling::Error::custom(format!(
                "{} must be an array, e.g., [[[A, Integer]], [[B, Float]]]",
                field_name
            ))
            .with_span(value));
        }
    };

    let mut out = Vec::new();
    for (idx, elem) in arr.elems.iter().enumerate() {
        out.push(parse_components_expr(elem, &format!("{}[{}]", field_name, idx))?);
    }
    Ok(out)
}

fn parse_variant_configs_expr(value: &syn::Expr, field_name: &str) -> darling::Result<Vec<VariantConfig>> {
    let arr = match value {
        syn::Expr::Array(arr) => arr,
        _ => {
            return Err(
                darling::Error::custom(format!("{} must be an array, e.g., [[Pat, 0]]", field_name)).with_span(value),
            );
        }
    };

    let mut out = Vec::new();
    for (idx, elem) in arr.elems.iter().enumerate() {
        let entry = match elem {
            syn::Expr::Array(entry) => entry,
            _ => {
                return Err(
                    darling::Error::custom(format!("{}[{}] must be [pattern, idx]", field_name, idx)).with_span(elem),
                );
            }
        };

        if entry.elems.len() != 2 {
            return Err(darling::Error::custom(format!(
                "{}[{}] must have 2 elements: [pattern, idx]",
                field_name, idx
            ))
            .with_span(elem));
        }

        let pattern = {
            let pat_tokens = entry.elems[0].to_token_stream();
            syn::Pat::parse_single.parse2(pat_tokens).map_err(|e| {
                darling::Error::custom(format!(
                    "{}[{}].pattern must be a valid pattern: {}",
                    field_name, idx, e
                ))
                .with_span(&entry.elems[0])
            })?
        };
        let idx_value = match &entry.elems[1] {
            syn::Expr::Lit(syn::ExprLit {
                lit: syn::Lit::Int(lit_int),
                ..
            }) => lit_int.base10_parse::<usize>().map_err(|_| {
                darling::Error::custom(format!("{}[{}].idx must be a usize literal", field_name, idx))
                    .with_span(&entry.elems[1])
            })?,
            _ => {
                return Err(
                    darling::Error::custom(format!("{}[{}].idx must be a usize literal", field_name, idx))
                        .with_span(&entry.elems[1]),
                );
            }
        };
        out.push(VariantConfig {
            pattern,
            idx: idx_value,
        });
    }
    Ok(out)
}

fn parse_discriminant_config(value: &syn::Expr, field_name: &str) -> darling::Result<DiscriminantConfig> {
    let arr = match value {
        syn::Expr::Array(arr) => arr,
        _ => {
            return Err(darling::Error::custom(format!(
                "{} must be [name, type] or [name, type, default_value]",
                field_name
            ))
            .with_span(value));
        }
    };

    if arr.elems.len() < 2 || arr.elems.len() > 3 {
        return Err(darling::Error::custom(format!(
            "{} must be [name, type] or [name, type, default_value]",
            field_name
        ))
        .with_span(value));
    }

    let name = match &arr.elems[0] {
        syn::Expr::Path(path) => path
            .path
            .get_ident()
            .ok_or_else(|| {
                darling::Error::custom(format!("{} name must be an identifier", field_name)).with_span(&arr.elems[0])
            })?
            .clone(),
        _ => {
            return Err(
                darling::Error::custom(format!("{} name must be an identifier", field_name)).with_span(&arr.elems[0]),
            );
        }
    };

    let ty = match &arr.elems[1] {
        syn::Expr::Path(path) => syn::Type::Path(syn::TypePath {
            qself: None,
            path: path.path.clone(),
        }),
        _ => {
            return Err(
                darling::Error::custom(format!("{} type must be a type path", field_name)).with_span(&arr.elems[1]),
            );
        }
    };

    let default_value = if arr.elems.len() == 3 {
        Some(arr.elems[2].clone())
    } else {
        None
    };

    Ok(DiscriminantConfig {
        name,
        ty,
        default_value,
    })
}

fn parse_component_config(value: &syn::Expr, field_name: &str) -> darling::Result<ComponentConfig> {
    let arr = match value {
        syn::Expr::Array(arr) => arr,
        _ => {
            return Err(darling::Error::custom(format!(
                "{} must be [name, type] or [name, type, default_value]",
                field_name
            ))
            .with_span(value));
        }
    };

    if arr.elems.len() < 2 || arr.elems.len() > 3 {
        return Err(darling::Error::custom(format!(
            "{} must be [name, type] or [name, type, default_value]",
            field_name
        ))
        .with_span(value));
    }

    let name = match &arr.elems[0] {
        syn::Expr::Path(path) => path
            .path
            .get_ident()
            .ok_or_else(|| {
                darling::Error::custom(format!("{} name must be an identifier", field_name)).with_span(&arr.elems[0])
            })?
            .clone(),
        _ => {
            return Err(
                darling::Error::custom(format!("{} name must be an identifier", field_name)).with_span(&arr.elems[0]),
            );
        }
    };

    let ty = match &arr.elems[1] {
        syn::Expr::Path(path) => syn::Type::Path(syn::TypePath {
            qself: None,
            path: path.path.clone(),
        }),
        _ => {
            return Err(
                darling::Error::custom(format!("{} type must be a type path", field_name)).with_span(&arr.elems[1]),
            );
        }
    };

    let default_value = if arr.elems.len() == 3 {
        Some(arr.elems[2].clone())
    } else {
        None
    };

    Ok(ComponentConfig {
        name,
        ty,
        default_value,
    })
}

#[derive(Debug)]
pub struct DiscriminantConfig {
    pub name: syn::Ident,                 // 名称
    pub ty: syn::Type,                    // 类型
    pub default_value: Option<syn::Expr>, // 默认值
}

#[derive(Debug)]
pub struct ComponentConfig {
    pub name: syn::Ident,                 // 名称
    pub ty: syn::Type,                    // 类型
    pub default_value: Option<syn::Expr>, // 默认值
}

#[derive(Debug)]
pub struct VariantPartConfig {
    pub scrutinees: Vec<DiscriminantConfig>,       // 判别式
    pub component_pool: Vec<Vec<ComponentConfig>>, // 去重后的组件序列池
    pub variants: Vec<VariantConfig>,              // 每个分支引用池中的组件序列
}

#[derive(Debug)]
pub struct VariantConfig {
    pub pattern: syn::Pat, // 模式
    pub idx: usize,        // 指向 component_pool 的索引
}

#[derive(Debug)]
pub struct SubtypeConfig {
    pub name: syn::Ident,             // 名称
    pub type_path: syn::Path,         // 继承自的类型
    pub type_from: syn::Path,         // 继承自的子类型
    pub type_kind: TypeKind,          // 继承自的类型种类
    pub constraint: ConstraintConfig, // 约束配置
    pub crate_path: syn::Path,        // 决定 trait 的路径前缀
}

impl FromMeta for SubtypeConfig {
    fn from_list(items: &[darling::ast::NestedMeta]) -> darling::Result<Self> {
        let mut name = None;
        let mut type_path = None;
        let mut type_from = None;
        let mut type_kind = None;
        let mut crate_path = None;
        let mut constraint_items = Vec::new();

        for item in items {
            if let darling::ast::NestedMeta::Meta(syn::Meta::NameValue(nv)) = item {
                let ident = nv
                    .path
                    .get_ident()
                    .ok_or_else(|| darling::Error::custom("Expected identifier"))?
                    .to_string();

                match ident.as_str() {
                    "name" => {
                        if let syn::Expr::Path(p) = &nv.value {
                            name = p.path.get_ident().map(|id| id.clone());
                        }
                    }
                    "type_path" => {
                        if let syn::Expr::Path(p) = &nv.value {
                            type_path = Some(p.path.clone());
                        }
                    }
                    "type_from" => {
                        if let syn::Expr::Path(p) = &nv.value {
                            type_from = Some(p.path.clone());
                        }
                    }
                    "type_kind" => {
                        if let syn::Expr::Path(p) = &nv.value {
                            if let Some(kind_str) = p.path.get_ident() {
                                type_kind = Some(parse_type_kind(kind_str.to_string().as_str())?);
                            }
                        }
                    }
                    "range" | "digits" | "delta" | "derive" | "index" => {
                        constraint_items.push(item.clone());
                    }
                    "crate_path" => {
                        if let syn::Expr::Lit(syn::ExprLit {
                            lit: syn::Lit::Str(s), ..
                        }) = &nv.value
                        {
                            crate_path = Some(syn::parse_str(s.value().as_str())?);
                        }
                    }
                    _ => {}
                }
            }
        }

        let name = name.ok_or_else(|| darling::Error::missing_field("name"))?;
        let type_path = type_path.ok_or_else(|| darling::Error::missing_field("type_path"))?;
        let type_from = type_from.ok_or_else(|| darling::Error::missing_field("type_from"))?;
        let type_kind = type_kind.ok_or_else(|| darling::Error::missing_field("type_kind"))?;
        let constraint = ConstraintConfig::from_list(&constraint_items)?;
        // 如果没提供，使用默认值
        let crate_path = crate_path.unwrap_or_else(default_crate_path);

        Ok(SubtypeConfig {
            name,
            type_path,
            type_from,
            type_kind,
            constraint,
            crate_path,
        })
    }
}

impl SubtypeConfig {
    pub fn parse(input: proc_macro::TokenStream) -> darling::Result<Self> {
        let nested = darling::ast::NestedMeta::parse_meta_list(input.into())?;
        let config = Self::from_list(&nested)?;
        Ok(config)
    }
}

/// 从字符串解析 TypeKind
fn parse_type_kind(s: &str) -> darling::Result<TypeKind> {
    match s {
        "Enumeration" => Ok(TypeKind::Enumeration),
        "SignedInteger" => Ok(TypeKind::SignedInteger),
        "Modular" => Ok(TypeKind::Modular),
        "FloatingPoint" => Ok(TypeKind::FloatingPoint),
        "OrdinaryFixedPoint" => Ok(TypeKind::OrdinaryFixedPoint),
        "DecimalFixedPoint" => Ok(TypeKind::DecimalFixedPoint),
        "Array" => Ok(TypeKind::Array),
        "Record" => Ok(TypeKind::Record),
        _ => Err(darling::Error::custom(format!(
            "Unknown type_kind: {}. Expected one of: Enumeration, SignedInteger, Modular, FloatingPoint, OrdinaryFixedPoint, DecimalFixedPoint, Array, Record",
            s
        ))),
    }
}

#[derive(Debug)]
pub enum TypeKind {
    // Scalar
    Enumeration,
    SignedInteger,
    Modular,
    FloatingPoint,
    OrdinaryFixedPoint,
    DecimalFixedPoint,
    // Composite
    Array,
    Record,
}

#[derive(Debug)]
pub enum ConstraintConfig {
    Empty, // 无约束
    // 继承约束
    Derived {
        range: bool,
        digits: bool,
        delta: bool,
        index: bool,
        discriminant: bool,
    },
    Range(syn::Expr, syn::Expr),                       // 范围约束
    Digits(syn::Expr, Option<(syn::Expr, syn::Expr)>), // 十进制精度约束，包括范围
    Delta(syn::Expr, Option<(syn::Expr, syn::Expr)>),  // 定点约束，包括范围
    // 数组约束
    Index {
        shape: Vec<syn::Expr>,
        offset: Vec<syn::Expr>,
        index_types: Vec<syn::Type>,
    },
}

impl FromMeta for ConstraintConfig {
    fn from_list(items: &[darling::ast::NestedMeta]) -> darling::Result<Self> {
        // 没有提供任何约束 => Empty
        if items.is_empty() {
            return Ok(ConstraintConfig::Empty);
        }

        // 找出所有的 key=value 对（取第一个有效项）
        for item in items {
            if let darling::ast::NestedMeta::Meta(syn::Meta::NameValue(nv)) = item {
                let name = nv
                    .path
                    .get_ident()
                    .ok_or_else(|| darling::Error::custom("Expected identifier"))?
                    .to_string();

                return match name.as_str() {
                    "range" => {
                        if let syn::Expr::Array(arr) = &nv.value {
                            if arr.elems.len() == 2 {
                                Ok(ConstraintConfig::Range(arr.elems[0].clone(), arr.elems[1].clone()))
                            } else {
                                Err(darling::Error::custom("range must have 2 elements"))
                            }
                        } else {
                            Err(darling::Error::custom("range must be [min, max]"))
                        }
                    }
                    "digits" => {
                        // 支持两种形式：
                        // 1. digits = 11
                        // 2. digits = (11, [min, max])  -- 带可选范围约束
                        match &nv.value {
                            syn::Expr::Lit(syn::ExprLit {
                                lit: syn::Lit::Int(_), ..
                            }) => Ok(ConstraintConfig::Digits(nv.value.clone(), None)),
                            syn::Expr::Tuple(tuple) => {
                                if tuple.elems.len() == 2 {
                                    let digits_expr = tuple.elems[0].clone();
                                    let range_expr = &tuple.elems[1];
                                    if let syn::Expr::Array(arr) = range_expr {
                                        if arr.elems.len() == 2 {
                                            Ok(ConstraintConfig::Digits(
                                                digits_expr,
                                                Some((arr.elems[0].clone(), arr.elems[1].clone())),
                                            ))
                                        } else {
                                            Err(darling::Error::custom("digits range must have 2 elements"))
                                        }
                                    } else {
                                        Err(darling::Error::custom(
                                            "digits tuple second element must be an array [min, max]",
                                        ))
                                    }
                                } else {
                                    Err(darling::Error::custom(
                                        "digits must be either an integer literal or (value, [min, max])",
                                    ))
                                }
                            }
                            _ => Err(darling::Error::custom(
                                "digits must be an integer literal or (value, [min, max])",
                            )),
                        }
                    }
                    "derive" => match &nv.value {
                        syn::Expr::Array(arr) => {
                            let mut range = false;
                            let mut digits = false;
                            let mut delta = false;
                            let mut index = false;
                            let mut discriminant = false;

                            for elem in &arr.elems {
                                match elem {
                                    syn::Expr::Path(path) => {
                                        let ident = path
                                            .path
                                            .get_ident()
                                            .ok_or_else(|| {
                                                darling::Error::custom("derive list elements must be identifiers")
                                            })?
                                            .to_string();

                                        match ident.as_str() {
                                            "range" => range = true,
                                            "digits" => digits = true,
                                            "delta" => delta = true,
                                            "index" => index = true,
                                            "discriminant" => discriminant = true,
                                            _ => {
                                                return Err(darling::Error::custom(
                                                    format!(
                                                        "unknown derive field: {}. expected one of range, digits, delta, index, discriminant",
                                                        ident
                                                    ),
                                                )
                                                .with_span(elem));
                                            }
                                        }
                                    }
                                    _ => {
                                        return Err(darling::Error::custom(
                                            "derive list elements must be identifiers or assignments, e.g. range or index = 1",
                                        )
                                        .with_span(elem));
                                    }
                                }
                            }

                            Ok(ConstraintConfig::Derived {
                                range,
                                digits,
                                delta,
                                index,
                                discriminant,
                            })
                        }
                        _ => Err(darling::Error::custom(
                            "derive must be an array of identifiers, e.g. derive = [range, digits]",
                        )
                        .with_span(&nv.value)),
                    },
                    "index" => match &nv.value {
                        syn::Expr::Tuple(tuple) if tuple.elems.len() == 3 => {
                            let shape = parse_expr_vec(&tuple.elems[0], "index.shape")?;
                            let offset = parse_expr_vec(&tuple.elems[1], "index.offset")?;
                            let index_types = parse_type_vec(&tuple.elems[2], "index.index_types")?;
                            Ok(ConstraintConfig::Index {
                                shape,
                                offset,
                                index_types,
                            })
                        }
                        _ => Err(darling::Error::custom(
                            "index must be a tuple of three arrays, e.g. index = ([shape1, shape2], [offset1, offset2], [u32, u32])",
                        )
                        .with_span(&nv.value)),
                    },
                    "delta" => {
                        // 支持两种形式：
                        // 1. delta = 0.1
                        // 2. delta = (0.1, [min, max])
                        match &nv.value {
                            syn::Expr::Lit(_) => Ok(ConstraintConfig::Delta(nv.value.clone(), None)),
                            syn::Expr::Tuple(tuple) => {
                                if tuple.elems.len() == 2 {
                                    let delta_expr = tuple.elems[0].clone();
                                    let range_expr = &tuple.elems[1];
                                    if let syn::Expr::Array(arr) = range_expr {
                                        if arr.elems.len() == 2 {
                                            Ok(ConstraintConfig::Delta(
                                                delta_expr,
                                                Some((arr.elems[0].clone(), arr.elems[1].clone())),
                                            ))
                                        } else {
                                            Err(darling::Error::custom("delta range must have 2 elements"))
                                        }
                                    } else {
                                        Err(darling::Error::custom(
                                            "delta tuple second element must be an array [min, max]",
                                        ))
                                    }
                                } else {
                                    Err(darling::Error::custom(
                                        "delta must be either a literal or (value, [min, max])",
                                    ))
                                }
                            }
                            _ => Err(darling::Error::custom("delta must be a literal or (value, [min, max])")),
                        }
                    }
                    _ => Err(darling::Error::unknown_field(&name)),
                };
            }
        }

        Err(darling::Error::custom(
            "Must specify one constraint: range, digits, delta, index, or derive",
        ))
    }
}

#[derive(Debug)]
pub struct DeriveConstraintConfig {
    range: bool,
    digits: bool,
    delta: bool,
    index: bool,
    discriminant: bool,
}

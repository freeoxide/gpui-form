use darling::{Error as DarlingError, FromMeta};
use gpui_form_schema::components::{ComponentKind, CustomRenderHint, NumberInputKind};
use proc_macro2::TokenStream;
use quote::{ToTokens as _, quote};

use crate::implementations::ComponentLayout;

pub trait ComponentOption {}

pub trait ComponentDefinition {
    fn component_kind() -> ComponentKind;

    fn component_name() -> &'static str {
        Self::component_kind().component_name()
    }
}

pub struct FieldInformation<T: ComponentOption> {
    pub options: T,
    pub name: String,
    pub r#type: syn::Type,
}

impl<T: ComponentOption> FieldInformation<T> {
    pub fn new(options: T, name: String, r#type: syn::Type) -> Self {
        Self {
            options,
            name,
            r#type,
        }
    }
}

pub struct GeneratedFieldLayout {
    pub field_structure_tokens: TokenStream,
    pub field_base_declarations_tokens: TokenStream,
    pub wrap_in_option: bool,
}

macro_rules! impl_component_option {
    ($($option:ty),+ $(,)?) => {
        $(impl ComponentOption for $option {})+
    };
}

macro_rules! define_component_definition {
    ($component:ident, $options:ty, $kind:ident) => {
        pub struct $component(pub FieldInformation<$options>);

        impl ComponentDefinition for $component {
            fn component_kind() -> ComponentKind {
                ComponentKind::$kind
            }
        }
    };
}

#[derive(Clone, Debug, Default, Eq, FromMeta, PartialEq)]
pub struct BehaviourSelectOptions {
    #[darling(default)]
    pub partial: bool,
    #[darling(default)]
    pub searchable: bool,
}

#[derive(Clone, Debug, Default)]
pub struct SelectOptions {
    pub behaviour: BehaviourSelectOptions,
    field_default: Option<syn::Expr>,
}

impl FromMeta for SelectOptions {
    fn from_word() -> darling::Result<Self> {
        Ok(Self::default())
    }

    fn from_list(items: &[darling::ast::NestedMeta]) -> darling::Result<Self> {
        let behaviour = BehaviourSelectOptions::from_list(items)?;
        Ok(Self {
            behaviour,
            field_default: None,
        })
    }
}

impl SelectOptions {
    pub fn with_field_default(mut self, default: Option<syn::Expr>) -> Self {
        self.field_default = default;
        self
    }

    pub fn field_default(&self) -> Option<&syn::Expr> {
        self.field_default.as_ref()
    }

    pub fn use_enum_default(&self) -> bool {
        self.field_default.is_none()
    }
}

#[derive(Clone, Debug, Default, FromMeta)]
pub struct InputOptions;

#[derive(Clone, Debug, Default)]
pub struct NumberInputOptions {
    /// Standard numeric type a custom numeric field is validated as (`f64`, `i32`, `u64`).
    pub r#as: Option<syn::Ident>,
}

impl FromMeta for NumberInputOptions {
    fn from_word() -> darling::Result<Self> {
        Ok(Self::default())
    }

    fn from_list(items: &[darling::ast::NestedMeta]) -> darling::Result<Self> {
        let mut r#as = None;
        let expected = "number_input(as = <numeric_ident>) expects a numeric type identifier (e.g. f64, i32, u64)";

        for item in items {
            match item {
                darling::ast::NestedMeta::Meta(syn::Meta::NameValue(nv))
                    if nv.path.is_ident("as") =>
                {
                    if r#as.is_some() {
                        return Err(DarlingError::duplicate_field("as").with_span(&nv.path));
                    }
                    match &nv.value {
                        syn::Expr::Path(expr_path) => match expr_path.path.get_ident() {
                            Some(ident) => r#as = Some(ident.clone()),
                            None => {
                                return Err(DarlingError::custom(expected).with_span(&nv.value));
                            },
                        },
                        other => {
                            return Err(DarlingError::custom(expected).with_span(other));
                        },
                    }
                },
                darling::ast::NestedMeta::Meta(syn::Meta::Path(path)) if path.is_ident("as") => {
                    return Err(DarlingError::custom(expected).with_span(path));
                },
                darling::ast::NestedMeta::Meta(syn::Meta::List(list))
                    if list.path.is_ident("as") =>
                {
                    return Err(DarlingError::custom(expected).with_span(&list.path));
                },
                darling::ast::NestedMeta::Meta(syn::Meta::NameValue(nv)) => {
                    return Err(DarlingError::unknown_field_path(&nv.path).with_span(&nv.path));
                },
                darling::ast::NestedMeta::Meta(syn::Meta::Path(path)) => {
                    return Err(DarlingError::unknown_field_path(path).with_span(path));
                },
                darling::ast::NestedMeta::Meta(syn::Meta::List(list)) => {
                    return Err(DarlingError::unknown_field_path(&list.path).with_span(&list.path));
                },
                darling::ast::NestedMeta::Lit(lit) => {
                    return Err(DarlingError::custom(expected).with_span(lit));
                },
            }
        }

        Ok(Self { r#as })
    }
}

/// Sorted ISO 3166-1 alpha-2 codes supported by `phonenumber::country::Id`
/// (245 codes, extracted from phonenumber 0.3.9 `country.rs`).
pub const VALID_PHONE_REGIONS: &[&str] = &[
    "AC", "AD", "AE", "AF", "AG", "AI", "AL", "AM", "AO", "AR", "AS", "AT", "AU", "AW", "AX", "AZ",
    "BA", "BB", "BD", "BE", "BF", "BG", "BH", "BI", "BJ", "BL", "BM", "BN", "BO", "BQ", "BR", "BS",
    "BT", "BW", "BY", "BZ", "CA", "CC", "CD", "CF", "CG", "CH", "CI", "CK", "CL", "CM", "CN", "CO",
    "CR", "CU", "CV", "CW", "CX", "CY", "CZ", "DE", "DJ", "DK", "DM", "DO", "DZ", "EC", "EE", "EG",
    "EH", "ER", "ES", "ET", "FI", "FJ", "FK", "FM", "FO", "FR", "GA", "GB", "GD", "GE", "GF", "GG",
    "GH", "GI", "GL", "GM", "GN", "GP", "GQ", "GR", "GT", "GU", "GW", "GY", "HK", "HN", "HR", "HT",
    "HU", "ID", "IE", "IL", "IM", "IN", "IO", "IQ", "IR", "IS", "IT", "JE", "JM", "JO", "JP", "KE",
    "KG", "KH", "KI", "KM", "KN", "KP", "KR", "KW", "KY", "KZ", "LA", "LB", "LC", "LI", "LK", "LR",
    "LS", "LT", "LU", "LV", "LY", "MA", "MC", "MD", "ME", "MF", "MG", "MH", "MK", "ML", "MM", "MN",
    "MO", "MP", "MQ", "MR", "MS", "MT", "MU", "MV", "MW", "MX", "MY", "MZ", "NA", "NC", "NE", "NF",
    "NG", "NI", "NL", "NO", "NP", "NR", "NU", "NZ", "OM", "PA", "PE", "PF", "PG", "PH", "PK", "PL",
    "PM", "PR", "PS", "PT", "PW", "PY", "QA", "RE", "RO", "RS", "RU", "RW", "SA", "SB", "SC", "SD",
    "SE", "SG", "SH", "SI", "SJ", "SK", "SL", "SM", "SN", "SO", "SR", "SS", "ST", "SV", "SX", "SY",
    "SZ", "TA", "TC", "TD", "TG", "TH", "TJ", "TK", "TL", "TM", "TN", "TO", "TR", "TT", "TV", "TW",
    "TZ", "UA", "UG", "US", "UY", "UZ", "VA", "VC", "VE", "VG", "VI", "VN", "VU", "WF", "WS", "XK",
    "YE", "YT", "ZA", "ZM", "ZW",
];

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PhoneInputOptions {
    /// Sibling field whose selected country the number must match; any
    /// globally valid number is accepted when absent.
    pub country: Option<syn::Ident>,
    /// ISO region (normalized uppercase) used as the default country for
    /// entity-layer validation; mutually exclusive with `country`.
    pub region: Option<String>,
}

fn parse_phone_country(expr: &syn::Expr) -> darling::Result<syn::Ident> {
    match expr {
        syn::Expr::Path(expr_path) => expr_path.path.get_ident().cloned().ok_or_else(|| {
            DarlingError::custom("phone_input(country = ...) expects a single field identifier")
        }),
        syn::Expr::Lit(syn::ExprLit {
            lit: syn::Lit::Str(value),
            ..
        }) => syn::parse_str(&value.value()).map_err(|_| {
            DarlingError::custom("phone_input(country = ...) expects a field identifier")
                .with_span(value)
        }),
        other => Err(
            DarlingError::custom("phone_input(country = ...) expects a field identifier")
                .with_span(other),
        ),
    }
}

fn parse_phone_region(expr: &syn::Expr) -> darling::Result<String> {
    let raw = match expr {
        syn::Expr::Lit(syn::ExprLit {
            lit: syn::Lit::Str(value),
            ..
        }) => value.value(),
        syn::Expr::Path(expr_path) => match expr_path.path.get_ident() {
            Some(ident) => ident.to_string(),
            None => {
                return Err(DarlingError::custom(
                    "phone_input(region = ...) expects a 2-letter ISO region string",
                ));
            },
        },
        other => {
            return Err(DarlingError::custom(
                "phone_input(region = ...) expects a 2-letter ISO region string",
            )
            .with_span(other));
        },
    };
    if raw.len() != 2 || !raw.bytes().all(|byte| byte.is_ascii_alphabetic()) {
        return Err(DarlingError::custom(format!(
            "invalid phone_input region `{raw}`: expected exactly 2 ASCII alphabetic characters (e.g. \"US\")"
        ))
        .with_span(expr));
    }
    let upper = raw.to_ascii_uppercase();
    if VALID_PHONE_REGIONS.binary_search(&upper.as_str()).is_err() {
        return Err(DarlingError::custom(format!(
            "unknown ISO 3166-1 alpha-2 phone region `{upper}`: phone_input(region = ...) must name a region supported by phonenumber::country::Id (e.g. \"GB\" not \"UK\")"
        ))
        .with_span(expr));
    }
    Ok(upper)
}

fn set_once<T>(
    slot: &mut Option<T>,
    name: &str,
    path: &syn::Path,
    parse: impl FnOnce() -> darling::Result<T>,
) -> darling::Result<()> {
    if slot.is_some() {
        return Err(DarlingError::duplicate_field(name).with_span(path));
    }
    *slot = Some(parse()?);
    Ok(())
}

impl FromMeta for PhoneInputOptions {
    fn from_word() -> darling::Result<Self> {
        Ok(Self::default())
    }

    fn from_list(items: &[darling::ast::NestedMeta]) -> darling::Result<Self> {
        let mut country: Option<syn::Ident> = None;
        let mut region: Option<String> = None;

        for item in items {
            match item {
                darling::ast::NestedMeta::Meta(syn::Meta::NameValue(nv))
                    if nv.path.is_ident("country") =>
                {
                    set_once(&mut country, "country", &nv.path, || {
                        parse_phone_country(&nv.value)
                    })?;
                },
                darling::ast::NestedMeta::Meta(syn::Meta::NameValue(nv))
                    if nv.path.is_ident("region") =>
                {
                    set_once(&mut region, "region", &nv.path, || {
                        parse_phone_region(&nv.value)
                    })?;
                },
                darling::ast::NestedMeta::Meta(syn::Meta::NameValue(nv)) => {
                    return Err(DarlingError::unknown_field_path(&nv.path).with_span(&nv.path));
                },
                darling::ast::NestedMeta::Meta(syn::Meta::Path(path)) => {
                    return Err(DarlingError::unknown_field_path(path).with_span(path));
                },
                darling::ast::NestedMeta::Meta(syn::Meta::List(list)) => {
                    return Err(DarlingError::unknown_field_path(&list.path).with_span(&list.path));
                },
                darling::ast::NestedMeta::Lit(lit) => {
                    return Err(DarlingError::custom(
                        "phone_input(...) expects `country = <field>` or `region = \"<ISO2>\"`",
                    )
                    .with_span(lit));
                },
            }
        }

        if country.is_some() && region.is_some() {
            return Err(DarlingError::custom(
                "phone_input may specify only one of `country` and `region`, not both",
            ));
        }

        Ok(Self { country, region })
    }
}

#[derive(Clone, Debug, FromMeta)]
pub struct CheckboxOptions;

#[derive(Clone, Debug, FromMeta)]
pub struct SwitchOptions;

/// A parsed `date_picker(min = ..., max = ...)` bound.
#[derive(Clone, Debug)]
pub enum DateBound {
    /// An ISO `YYYY-MM-DD` string literal, strictly validated at parse time.
    Iso {
        raw: String,
        year: i16,
        month: i8,
        day: i8,
    },
    /// An arbitrary expression evaluated in the generated constructor.
    /// Boxed so the `Expr` variant is not larger than the `Iso` variant
    /// (`clippy::large_enum_variant`).
    Expr {
        expr: Box<syn::Expr>,
        canonical: String,
    },
}

impl DateBound {
    /// Canonical behaviour-token string: the raw ISO literal, or the
    /// token-string form of an arbitrary expression.
    pub fn canonical(&self) -> String {
        match self {
            Self::Iso { raw, .. } => raw.clone(),
            Self::Expr { canonical, .. } => canonical.clone(),
        }
    }

    fn as_iso(&self) -> Option<(i16, i8, i8)> {
        match self {
            Self::Iso {
                year, month, day, ..
            } => Some((*year, *month, *day)),
            Self::Expr { .. } => None,
        }
    }
}

fn is_leap_year(year: i16) -> bool {
    (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
}

fn days_in_month(year: i16, month: i8) -> i8 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => {
            if is_leap_year(year) {
                29
            } else {
                28
            }
        },
        _ => 0,
    }
}

/// Strictly parse `YYYY-MM-DD` (4-digit year, 2-digit month/day).
fn parse_iso_date(raw: &str) -> Option<(i16, i8, i8)> {
    let bytes = raw.as_bytes();
    if bytes.len() != 10 || bytes[4] != b'-' || bytes[7] != b'-' {
        return None;
    }
    if !bytes
        .iter()
        .enumerate()
        .all(|(index, byte)| index == 4 || index == 7 || byte.is_ascii_digit())
    {
        return None;
    }
    let year: i16 = raw[0..4].parse().ok()?;
    let month: i8 = raw[5..7].parse().ok()?;
    let day: i8 = raw[8..10].parse().ok()?;
    if !(1..=12).contains(&month) {
        return None;
    }
    if day < 1 || day > days_in_month(year, month) {
        return None;
    }
    Some((year, month, day))
}

fn parse_date_bound(expr: &syn::Expr) -> darling::Result<DateBound> {
    if let syn::Expr::Lit(syn::ExprLit {
        lit: syn::Lit::Str(value),
        ..
    }) = expr
    {
        let raw = value.value();
        return match parse_iso_date(&raw) {
            Some((year, month, day)) => Ok(DateBound::Iso {
                raw,
                year,
                month,
                day,
            }),
            None => Err(DarlingError::custom(format!(
                "invalid date_picker bound `{raw}`: expected a valid YYYY-MM-DD date"
            ))
            .with_span(value)),
        };
    }
    let canonical = expr.to_token_stream().to_string();
    Ok(DateBound::Expr {
        expr: Box::new(expr.clone()),
        canonical,
    })
}

#[derive(Clone, Debug, Default)]
pub struct DatePickerOptions {
    pub min: Option<DateBound>,
    pub max: Option<DateBound>,
}

impl FromMeta for DatePickerOptions {
    fn from_word() -> darling::Result<Self> {
        Ok(Self::default())
    }

    fn from_list(items: &[darling::ast::NestedMeta]) -> darling::Result<Self> {
        let mut min: Option<DateBound> = None;
        let mut max: Option<DateBound> = None;
        let mut max_expr: Option<syn::Expr> = None;

        for item in items {
            match item {
                darling::ast::NestedMeta::Meta(syn::Meta::NameValue(nv))
                    if nv.path.is_ident("min") =>
                {
                    if min.is_some() {
                        return Err(DarlingError::duplicate_field("min").with_span(&nv.path));
                    }
                    min = Some(parse_date_bound(&nv.value)?);
                },
                darling::ast::NestedMeta::Meta(syn::Meta::NameValue(nv))
                    if nv.path.is_ident("max") =>
                {
                    if max.is_some() {
                        return Err(DarlingError::duplicate_field("max").with_span(&nv.path));
                    }
                    max_expr = Some(nv.value.clone());
                    max = Some(parse_date_bound(&nv.value)?);
                },
                darling::ast::NestedMeta::Meta(syn::Meta::NameValue(nv)) => {
                    return Err(DarlingError::unknown_field_path(&nv.path).with_span(&nv.path));
                },
                darling::ast::NestedMeta::Meta(syn::Meta::Path(path)) => {
                    return Err(DarlingError::unknown_field_path(path).with_span(path));
                },
                darling::ast::NestedMeta::Meta(syn::Meta::List(list)) => {
                    return Err(DarlingError::unknown_field_path(&list.path).with_span(&list.path));
                },
                darling::ast::NestedMeta::Lit(lit) => {
                    return Err(DarlingError::custom(
                        "date_picker(...) expects `min = ...` or `max = ...`",
                    )
                    .with_span(lit));
                },
            }
        }

        if let (Some(min_bound), Some(max_bound)) = (&min, &max)
            && let (Some(min_date), Some(max_date)) = (min_bound.as_iso(), max_bound.as_iso())
            && min_date > max_date
        {
            let error = DarlingError::custom(format!(
                "date_picker min bound `{}` is after max bound `{}`: min must be on or before max",
                min_bound.canonical(),
                max_bound.canonical()
            ));
            return Err(match &max_expr {
                Some(expr) => error.with_span(expr),
                None => error,
            });
        }

        Ok(Self { min, max })
    }
}

/// Options of `component(textarea(...))`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TextareaOptions {
    pub min_rows: Option<usize>,
    pub max_rows: Option<usize>,
}

impl FromMeta for TextareaOptions {
    fn from_word() -> darling::Result<Self> {
        Ok(Self::default())
    }

    fn from_list(items: &[darling::ast::NestedMeta]) -> darling::Result<Self> {
        let mut min_rows: Option<usize> = None;
        let mut max_rows: Option<usize> = None;
        for item in items {
            match item {
                darling::ast::NestedMeta::Meta(syn::Meta::NameValue(nv))
                    if nv.path.is_ident("min_rows") || nv.path.is_ident("max_rows") =>
                {
                    let is_min = nv.path.is_ident("min_rows");
                    let slot = if is_min { &mut min_rows } else { &mut max_rows };
                    let field_name = if is_min { "min_rows" } else { "max_rows" };
                    if slot.is_some() {
                        return Err(DarlingError::duplicate_field(field_name).with_span(&nv.path));
                    }
                    let value = match &nv.value {
                        syn::Expr::Lit(syn::ExprLit {
                            lit: syn::Lit::Int(int),
                            ..
                        }) => int.base10_parse::<usize>().map_err(|_| {
                            DarlingError::custom(format!(
                                "textarea({field_name} = ...) expects a non-negative integer"
                            ))
                            .with_span(int)
                        })?,
                        other => {
                            return Err(DarlingError::custom(format!(
                                "textarea({field_name} = ...) expects a non-negative integer"
                            ))
                            .with_span(other));
                        },
                    };
                    if value == 0 {
                        return Err(DarlingError::custom(format!(
                            "textarea({field_name} = ...) must be at least 1"
                        )));
                    }
                    *slot = Some(value);
                },
                darling::ast::NestedMeta::Meta(syn::Meta::NameValue(nv)) => {
                    return Err(DarlingError::unknown_field_path(&nv.path).with_span(&nv.path));
                },
                darling::ast::NestedMeta::Meta(syn::Meta::Path(path)) => {
                    return Err(DarlingError::unknown_field_path(path).with_span(path));
                },
                darling::ast::NestedMeta::Meta(syn::Meta::List(list)) => {
                    return Err(DarlingError::unknown_field_path(&list.path).with_span(&list.path));
                },
                darling::ast::NestedMeta::Lit(lit) => {
                    return Err(DarlingError::custom(
                        "textarea(...) expects `min_rows` / `max_rows` integer options",
                    )
                    .with_span(lit));
                },
            }
        }
        if let (Some(min), Some(max)) = (min_rows, max_rows)
            && min > max
        {
            return Err(DarlingError::custom(format!(
                "textarea min_rows ({min}) must be on or before max_rows ({max})"
            )));
        }
        Ok(Self { min_rows, max_rows })
    }
}

/// Options of `component(radio(...))`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RadioOptions {
    pub horizontal: bool,
}

impl FromMeta for RadioOptions {
    fn from_word() -> darling::Result<Self> {
        Ok(Self::default())
    }

    fn from_list(items: &[darling::ast::NestedMeta]) -> darling::Result<Self> {
        let mut horizontal = false;
        let mut seen = false;
        for item in items {
            match item {
                darling::ast::NestedMeta::Meta(syn::Meta::Path(path))
                    if path.is_ident("horizontal") =>
                {
                    if seen {
                        return Err(DarlingError::duplicate_field("horizontal").with_span(path));
                    }
                    seen = true;
                    horizontal = true;
                },
                darling::ast::NestedMeta::Meta(syn::Meta::NameValue(nv))
                    if nv.path.is_ident("horizontal") =>
                {
                    if seen {
                        return Err(DarlingError::duplicate_field("horizontal").with_span(&nv.path));
                    }
                    seen = true;
                    match &nv.value {
                        syn::Expr::Lit(syn::ExprLit {
                            lit: syn::Lit::Bool(value),
                            ..
                        }) => horizontal = value.value,
                        other => {
                            return Err(DarlingError::custom(
                                "radio(horizontal = ...) expects a boolean",
                            )
                            .with_span(other));
                        },
                    }
                },
                darling::ast::NestedMeta::Meta(syn::Meta::NameValue(nv)) => {
                    return Err(DarlingError::unknown_field_path(&nv.path).with_span(&nv.path));
                },
                darling::ast::NestedMeta::Meta(syn::Meta::Path(path)) => {
                    return Err(DarlingError::unknown_field_path(path).with_span(path));
                },
                darling::ast::NestedMeta::Meta(syn::Meta::List(list)) => {
                    return Err(DarlingError::unknown_field_path(&list.path).with_span(&list.path));
                },
                darling::ast::NestedMeta::Lit(lit) => {
                    return Err(
                        DarlingError::custom("radio(...) expects `horizontal`").with_span(lit)
                    );
                },
            }
        }
        Ok(Self { horizontal })
    }
}

/// Parse a slider numeric literal (int/float, optionally negated or
/// parenthesized) into `(value, canonical_digits)`.
fn parse_slider_number(expr: &syn::Expr) -> darling::Result<(f32, String)> {
    match expr {
        syn::Expr::Paren(paren) => parse_slider_number(&paren.expr),
        syn::Expr::Group(group) => parse_slider_number(&group.expr),
        syn::Expr::Unary(syn::ExprUnary {
            op: syn::UnOp::Neg(_),
            expr: inner,
            ..
        }) => {
            let (value, digits) = parse_slider_number(inner)?;
            let canonical = match digits.strip_prefix('-') {
                Some(rest) => rest.to_string(),
                None => format!("-{digits}"),
            };
            Ok((-value, canonical))
        },
        syn::Expr::Lit(syn::ExprLit {
            lit: syn::Lit::Float(float),
            ..
        }) => {
            let value: f32 = float.base10_parse().map_err(|_| {
                DarlingError::custom("slider(...) expects a finite number").with_span(float)
            })?;
            Ok((value, float.base10_digits().to_string()))
        },
        syn::Expr::Lit(syn::ExprLit {
            lit: syn::Lit::Int(int),
            ..
        }) => {
            let value: f32 = int.base10_parse().map_err(|_| {
                DarlingError::custom("slider(...) expects a finite number").with_span(int)
            })?;
            Ok((value, int.base10_digits().to_string()))
        },
        syn::Expr::Lit(syn::ExprLit {
            lit: syn::Lit::Str(value),
            ..
        }) => {
            let raw = value.value();
            let parsed: f32 = raw.trim().parse().map_err(|_| {
                DarlingError::custom(format!("slider(...) expects a finite number, got `{raw}`"))
                    .with_span(value)
            })?;
            Ok((parsed, parsed.to_string()))
        },
        other => Err(
            DarlingError::custom("slider(min|max|step = ...) expects a numeric literal")
                .with_span(other),
        ),
    }
}

/// Options of `component(slider(...))`. Defaults are threaded into the
/// generated constructor like `SelectOptions`/`InfiniteSelectOptions`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SliderOptions {
    pub min: Option<f32>,
    pub max: Option<f32>,
    pub step: Option<f32>,
    pub min_str: Option<String>,
    pub max_str: Option<String>,
    pub step_str: Option<String>,
    pub field_default: Option<syn::Expr>,
}

impl SliderOptions {
    pub fn with_field_default(mut self, default: Option<syn::Expr>) -> Self {
        self.field_default = default;
        self
    }

    pub fn field_default(&self) -> Option<&syn::Expr> {
        self.field_default.as_ref()
    }
}

impl FromMeta for SliderOptions {
    fn from_word() -> darling::Result<Self> {
        Ok(Self::default())
    }

    fn from_list(items: &[darling::ast::NestedMeta]) -> darling::Result<Self> {
        let mut options = Self::default();
        for item in items {
            match item {
                darling::ast::NestedMeta::Meta(syn::Meta::NameValue(nv))
                    if nv.path.is_ident("min")
                        || nv.path.is_ident("max")
                        || nv.path.is_ident("step") =>
                {
                    let field_name = if nv.path.is_ident("min") {
                        "min"
                    } else if nv.path.is_ident("max") {
                        "max"
                    } else {
                        "step"
                    };
                    let (value_slot, str_slot) = match field_name {
                        "min" => (&mut options.min, &mut options.min_str),
                        "max" => (&mut options.max, &mut options.max_str),
                        _ => (&mut options.step, &mut options.step_str),
                    };
                    if value_slot.is_some() {
                        return Err(DarlingError::duplicate_field(field_name).with_span(&nv.path));
                    }
                    let (value, digits) = parse_slider_number(&nv.value)?;
                    if !value.is_finite() {
                        return Err(DarlingError::custom(format!(
                            "slider({field_name} = ...) must be finite"
                        )));
                    }
                    if field_name == "step" && value <= 0.0 {
                        return Err(DarlingError::custom(
                            "slider(step = ...) must be greater than 0.0",
                        ));
                    }
                    *value_slot = Some(value);
                    *str_slot = Some(digits);
                },
                darling::ast::NestedMeta::Meta(syn::Meta::NameValue(nv)) => {
                    return Err(DarlingError::unknown_field_path(&nv.path).with_span(&nv.path));
                },
                darling::ast::NestedMeta::Meta(syn::Meta::Path(path)) => {
                    return Err(DarlingError::unknown_field_path(path).with_span(path));
                },
                darling::ast::NestedMeta::Meta(syn::Meta::List(list)) => {
                    return Err(DarlingError::unknown_field_path(&list.path).with_span(&list.path));
                },
                darling::ast::NestedMeta::Lit(lit) => {
                    return Err(DarlingError::custom(
                        "slider(...) expects `min = ...`, `max = ...` or `step = ...`",
                    )
                    .with_span(lit));
                },
            }
        }
        if let (Some(min), Some(max)) = (options.min, options.max)
            && min > max
        {
            return Err(DarlingError::custom(format!(
                "slider min ({min}) must be on or before max ({max})"
            )));
        }
        Ok(options)
    }
}

#[derive(Clone, Debug, FromMeta)]
pub struct FilePickerOptions;

fn default_custom_wraps_in_option() -> bool {
    true
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CustomOptions {
    /// Path to a type implementing `gpui_form::custom::CustomComponentShape`.
    pub shape: syn::Path,
    /// UI component type path (e.g. `TagsInput`); when set, prototyping
    /// emits `Component::new(&entity)`.
    pub component: Option<syn::Path>,
    /// Store the holder field as `Option<T>`; defaults to `true`.
    pub wraps_in_option: bool,
    /// Wire prototyping through `CustomComponentValueAdapter`.
    pub value_binding: bool,
    /// Human-readable display name for placeholders/docs, when recorded.
    pub display_name: Option<String>,
    /// Whether a clear action may be offered for this component.
    /// `None` when not explicitly set on the field (falls back to the
    /// shape's `CLEARABLE` const); `Some(true/false)` when explicit.
    pub clearable: Option<bool>,
    /// Repeatable `import = "path::To::Type"` suggested imports.
    pub suggested_imports: Vec<String>,
    /// How prototyping should render the component.
    pub render_hint: CustomRenderHint,
    /// App-owned wrapper type path (`wrapper = my::Wrapper`).
    pub wrapper: Option<syn::Path>,
}

fn parse_custom_path(expr: &syn::Expr, key: &str) -> darling::Result<syn::Path> {
    match expr {
        syn::Expr::Path(expr_path) => Ok(expr_path.path.clone()),
        syn::Expr::Lit(syn::ExprLit {
            lit: syn::Lit::Str(value),
            ..
        }) => syn::parse_str::<syn::Path>(&value.value()).map_err(|_| {
            DarlingError::custom(format!("custom({key} = ...) expects a type path"))
                .with_span(value)
        }),
        other => Err(
            DarlingError::custom(format!("custom({key} = ...) expects a type path"))
                .with_span(other),
        ),
    }
}

fn parse_custom_bool(value: &syn::Expr, key: &str) -> darling::Result<bool> {
    match value {
        syn::Expr::Lit(syn::ExprLit {
            lit: syn::Lit::Bool(value),
            ..
        }) => Ok(value.value),
        other => Err(
            DarlingError::custom(format!("custom({key} = ...) expects a boolean")).with_span(other),
        ),
    }
}

fn parse_render_hint(expr: &syn::Expr) -> darling::Result<CustomRenderHint> {
    let raw = match expr {
        syn::Expr::Path(expr_path) => match expr_path.path.get_ident() {
            Some(ident) => ident.to_string(),
            None => {
                return Err(DarlingError::custom(
                    "custom(render_hint = ...) expects `default`, `component_new`, `placeholder` or `wrapper`",
                ));
            },
        },
        syn::Expr::Lit(syn::ExprLit {
            lit: syn::Lit::Str(value),
            ..
        }) => value.value(),
        other => {
            return Err(DarlingError::custom(
                "custom(render_hint = ...) expects `default`, `component_new`, `placeholder` or `wrapper`",
            )
            .with_span(other));
        },
    };
    match raw.as_str() {
        "default" => Ok(CustomRenderHint::Default),
        "component_new" => Ok(CustomRenderHint::ComponentNew),
        "placeholder" => Ok(CustomRenderHint::Placeholder),
        "wrapper" => Ok(CustomRenderHint::Wrapper),
        other => Err(DarlingError::unknown_value(other)),
    }
}

fn parse_display_name(expr: &syn::Expr) -> darling::Result<String> {
    match expr {
        syn::Expr::Lit(syn::ExprLit {
            lit: syn::Lit::Str(value),
            ..
        }) => Ok(value.value()),
        other => Err(
            DarlingError::custom("custom(display_name = ...) expects a string literal")
                .with_span(other),
        ),
    }
}

fn parse_suggested_import(expr: &syn::Expr) -> darling::Result<String> {
    match expr {
        syn::Expr::Lit(syn::ExprLit {
            lit: syn::Lit::Str(value),
            ..
        }) => {
            let raw = value.value();
            syn::parse_str::<syn::Path>(&raw).map_err(|_| {
                DarlingError::custom("custom(import = ...) expects a string literal type path")
                    .with_span(value)
            })?;
            Ok(raw)
        },
        syn::Expr::Path(expr_path) => Ok(canonical_path_str(&expr_path.path)),
        other => Err(DarlingError::custom(
            "custom(import = ...) expects a string literal type path",
        )
        .with_span(other)),
    }
}

fn resolve_render_hint(
    explicit: Option<CustomRenderHint>,
    has_wrapper: bool,
) -> darling::Result<CustomRenderHint> {
    match (explicit, has_wrapper) {
        (None | Some(CustomRenderHint::Wrapper), true) => Ok(CustomRenderHint::Wrapper),
        (Some(_), true) => Err(DarlingError::custom(
            "custom(wrapper = ...) is incompatible with an explicit render_hint other than `wrapper`: omit `render_hint` or set `render_hint = wrapper`",
        )),
        (Some(CustomRenderHint::Wrapper), false) => Err(DarlingError::custom(
            "custom(render_hint = wrapper) requires `wrapper = ...`",
        )),
        (hint, false) => Ok(hint.unwrap_or(CustomRenderHint::Default)),
    }
}

#[derive(Default)]
struct CustomOptionsDraft {
    shape: Option<syn::Path>,
    state: Option<syn::Path>,
    component: Option<syn::Path>,
    wraps_in_option: Option<bool>,
    value_binding: Option<bool>,
    display_name: Option<String>,
    clearable: Option<bool>,
    suggested_imports: Vec<String>,
    render_hint: Option<CustomRenderHint>,
    wrapper: Option<syn::Path>,
}

impl CustomOptionsDraft {
    fn apply(&mut self, item: &darling::ast::NestedMeta) -> darling::Result<()> {
        match item {
            darling::ast::NestedMeta::Meta(syn::Meta::NameValue(nv)) => self.apply_name_value(nv),
            darling::ast::NestedMeta::Meta(syn::Meta::Path(path)) => self.apply_flag(path),
            darling::ast::NestedMeta::Meta(syn::Meta::List(list)) => {
                Err(DarlingError::unknown_field_path(&list.path).with_span(&list.path))
            },
            darling::ast::NestedMeta::Lit(lit) => {
                Err(DarlingError::custom("custom(...) expects named options").with_span(lit))
            },
        }
    }

    fn apply_name_value(&mut self, nv: &syn::MetaNameValue) -> darling::Result<()> {
        let syn::MetaNameValue { path, value, .. } = nv;
        match path.get_ident().map(ToString::to_string).as_deref() {
            Some("shape") => set_once(&mut self.shape, "shape", path, || {
                parse_custom_path(value, "shape")
            }),
            Some("state") => set_once(&mut self.state, "state", path, || {
                parse_custom_path(value, "state")
            }),
            Some("component") => set_once(&mut self.component, "component", path, || {
                parse_custom_path(value, "component")
            }),
            Some("wraps_in_option") => {
                set_once(&mut self.wraps_in_option, "wraps_in_option", path, || {
                    parse_custom_bool(value, "wraps_in_option")
                })
            },
            Some("value_binding") => {
                set_once(&mut self.value_binding, "value_binding", path, || {
                    parse_custom_bool(value, "value_binding")
                })
            },
            Some("display_name") => set_once(&mut self.display_name, "display_name", path, || {
                parse_display_name(value)
            }),
            Some("clearable") => set_once(&mut self.clearable, "clearable", path, || {
                parse_custom_bool(value, "clearable")
            }),
            Some("import" | "imports") => {
                self.suggested_imports.push(parse_suggested_import(value)?);
                Ok(())
            },
            Some("render_hint") => set_once(&mut self.render_hint, "render_hint", path, || {
                parse_render_hint(value)
            }),
            Some("wrapper") => set_once(&mut self.wrapper, "wrapper", path, || {
                parse_custom_path(value, "wrapper")
            }),
            _ => Err(DarlingError::unknown_field_path(path).with_span(path)),
        }
    }

    fn apply_flag(&mut self, path: &syn::Path) -> darling::Result<()> {
        match path.get_ident().map(ToString::to_string).as_deref() {
            Some("wraps_in_option") => {
                set_once(&mut self.wraps_in_option, "wraps_in_option", path, || {
                    Ok(true)
                })
            },
            Some("value_binding") => {
                set_once(&mut self.value_binding, "value_binding", path, || Ok(true))
            },
            Some("clearable") => set_once(&mut self.clearable, "clearable", path, || Ok(true)),
            _ => Err(DarlingError::unknown_field_path(path).with_span(path)),
        }
    }

    fn finish(self) -> darling::Result<CustomOptions> {
        let shape = match (self.shape, self.state) {
            (Some(shape), None) | (None, Some(shape)) => shape,
            (Some(_), Some(_)) => {
                return Err(DarlingError::custom(
                    "custom component may specify only one of `shape` or `state`",
                ));
            },
            (None, None) => {
                return Err(DarlingError::custom(
                    "custom component requires `shape = ...` or `state = ...`",
                ));
            },
        };
        let render_hint = resolve_render_hint(self.render_hint, self.wrapper.is_some())?;

        Ok(CustomOptions {
            shape,
            component: self.component,
            wraps_in_option: self
                .wraps_in_option
                .unwrap_or_else(default_custom_wraps_in_option),
            value_binding: self.value_binding.unwrap_or(false),
            display_name: self.display_name,
            clearable: self.clearable,
            suggested_imports: self.suggested_imports,
            render_hint,
            wrapper: self.wrapper,
        })
    }
}

impl CustomOptions {
    fn parse_list(items: &[darling::ast::NestedMeta]) -> darling::Result<Self> {
        let mut draft = CustomOptionsDraft::default();
        for item in items {
            draft.apply(item)?;
        }
        draft.finish()
    }
}

impl FromMeta for CustomOptions {
    fn from_word() -> darling::Result<Self> {
        Err(DarlingError::custom(
            "custom component requires `shape = ...` or `state = ...`",
        ))
    }

    fn from_list(items: &[darling::ast::NestedMeta]) -> darling::Result<Self> {
        Self::parse_list(items)
    }
}

#[derive(Clone, Debug, Default, Eq, FromMeta, PartialEq)]
pub struct BehaviourInfiniteSelectOptions {
    #[darling(default)]
    pub searchable: bool,
    #[darling(default)]
    pub max_depth: Option<usize>,
}

#[derive(Clone, Debug, Eq, FromMeta, PartialEq)]
pub struct NestedOptions;

/// The item component kind of a `component(list(item = ...))` field.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ListItemSpec {
    Input,
    NumberInput,
    PhoneInput,
    Checkbox,
    Switch,
    Select,
    InfiniteSelect,
    DatePicker,
    FilePicker,
    Textarea,
    Radio,
    Slider,
    Nested,
    Custom,
}

impl ListItemSpec {
    pub const fn kind(self) -> ComponentKind {
        match self {
            Self::Input => ComponentKind::Input,
            Self::NumberInput => ComponentKind::NumberInput,
            Self::PhoneInput => ComponentKind::PhoneInput,
            Self::Checkbox => ComponentKind::Checkbox,
            Self::Switch => ComponentKind::Switch,
            Self::Select => ComponentKind::Select,
            Self::InfiniteSelect => ComponentKind::InfiniteSelect,
            Self::DatePicker => ComponentKind::DatePicker,
            Self::FilePicker => ComponentKind::FilePicker,
            Self::Textarea => ComponentKind::Textarea,
            Self::Radio => ComponentKind::Radio,
            Self::Slider => ComponentKind::Slider,
            Self::Nested => ComponentKind::Nested,
            Self::Custom => ComponentKind::Custom,
        }
    }

    fn from_ident_str(value: &str) -> darling::Result<Self> {
        match value {
            "input" => Ok(Self::Input),
            "number_input" => Ok(Self::NumberInput),
            "phone_input" => Ok(Self::PhoneInput),
            "checkbox" => Ok(Self::Checkbox),
            "switch" => Ok(Self::Switch),
            "select" => Ok(Self::Select),
            "infinite_select" => Ok(Self::InfiniteSelect),
            "date_picker" => Ok(Self::DatePicker),
            "file_picker" => Ok(Self::FilePicker),
            "textarea" => Ok(Self::Textarea),
            "radio" => Ok(Self::Radio),
            "slider" => Ok(Self::Slider),
            "nested" => Ok(Self::Nested),
            "custom" => Err(DarlingError::custom(
                "list(item = custom) requires arguments: specify list(item = custom(shape = ...))",
            )),
            other => Err(DarlingError::unknown_value(other)),
        }
    }
}

impl FromMeta for ListItemSpec {
    fn from_expr(expr: &syn::Expr) -> darling::Result<Self> {
        match expr {
            syn::Expr::Path(expr_path) => match expr_path.path.get_ident() {
                Some(ident) => Self::from_ident_str(&ident.to_string()),
                None => Err(DarlingError::unknown_value(
                    &expr_path.path.to_token_stream().to_string(),
                )),
            },
            syn::Expr::Group(group) => Self::from_expr(&group.expr),
            syn::Expr::Paren(paren) => Self::from_expr(&paren.expr),
            syn::Expr::Call(call) => {
                let is_custom =
                    matches!(&*call.func, syn::Expr::Path(path) if path.path.is_ident("custom"));
                if is_custom {
                    if call.args.is_empty() {
                        Err(DarlingError::custom(
                            "list(item = custom) requires arguments: specify list(item = custom(shape = ...))",
                        ))
                    } else {
                        Ok(Self::Custom)
                    }
                } else {
                    Err(DarlingError::unexpected_expr_type(expr))
                }
            },
            syn::Expr::Lit(expr_lit) => Self::from_value(&expr_lit.lit),
            _ => Err(DarlingError::unexpected_expr_type(expr)),
        }
    }

    fn from_string(value: &str) -> darling::Result<Self> {
        Self::from_ident_str(value)
    }

    fn from_value(value: &syn::Lit) -> darling::Result<Self> {
        if let syn::Lit::Str(v) = value {
            Self::from_string(&v.value())
        } else {
            Err(DarlingError::unexpected_lit_type(value))
        }
    }
}

/// Reject an explicit `wraps_in_option` inside `list(item = custom(...))`:
/// list item storage is always `Vec<T>`. Also reject per-field custom
/// introspection keys (display_name, clearable, import/imports, render_hint,
/// wrapper): only shape/state, component, and value_binding are recorded on
/// list custom items.
fn reject_list_custom_wraps_in_option(items: &[darling::ast::NestedMeta]) -> darling::Result<()> {
    for item in items {
        let key = match item {
            darling::ast::NestedMeta::Meta(syn::Meta::NameValue(nv)) => Some(&nv.path),
            darling::ast::NestedMeta::Meta(syn::Meta::Path(path)) => Some(path),
            darling::ast::NestedMeta::Meta(syn::Meta::List(list)) => Some(&list.path),
            darling::ast::NestedMeta::Lit(_) => None,
        };
        if key.is_some_and(|path| path.is_ident("wraps_in_option")) {
            return Err(DarlingError::custom(
                "list(item = custom(...)) does not accept `wraps_in_option`: list item storage is Vec<T>",
            ));
        }
        if key.is_some_and(|path| {
            path.is_ident("display_name")
                || path.is_ident("clearable")
                || path.is_ident("import")
                || path.is_ident("imports")
                || path.is_ident("render_hint")
                || path.is_ident("wrapper")
        }) {
            return Err(DarlingError::custom(
                "list(item = custom(...)) does not support per-field custom introspection keys (display_name, clearable, import/imports, render_hint, wrapper) yet: only shape/state, component, and value_binding are recorded on list custom items",
            ));
        }
    }
    Ok(())
}

/// Parse `custom(...)` call arguments (syn `Expr::Assign`/`Expr::Path` forms)
/// into [`CustomOptions`].
fn custom_options_from_call(call: &syn::ExprCall) -> darling::Result<CustomOptions> {
    let mut items: Vec<darling::ast::NestedMeta> = Vec::new();
    for arg in &call.args {
        match arg {
            syn::Expr::Assign(assign) => match &*assign.left {
                syn::Expr::Path(expr_path) => {
                    items.push(darling::ast::NestedMeta::Meta(syn::Meta::NameValue(
                        syn::MetaNameValue {
                            path: expr_path.path.clone(),
                            eq_token: assign.eq_token,
                            value: (*assign.right).clone(),
                        },
                    )));
                },
                other => {
                    return Err(DarlingError::custom(
                        "list(item = custom(...)) expects named options like `shape = ...`",
                    )
                    .with_span(other));
                },
            },
            syn::Expr::Path(expr_path) => {
                items.push(darling::ast::NestedMeta::Meta(syn::Meta::Path(
                    expr_path.path.clone(),
                )));
            },
            syn::Expr::Lit(syn::ExprLit { lit, .. }) => {
                items.push(darling::ast::NestedMeta::Lit(lit.clone()));
            },
            other => {
                return Err(DarlingError::custom(
                    "list(item = custom(...)) expects named options like `shape = ...`",
                )
                .with_span(other));
            },
        }
    }
    reject_list_custom_wraps_in_option(&items)?;
    CustomOptions::parse_list(&items)
}

/// Parse `custom(...)` delivered as a nested meta list (`Meta::List` form).
fn custom_options_from_meta_list(list: &syn::MetaList) -> darling::Result<CustomOptions> {
    let items = darling::ast::NestedMeta::parse_meta_list(list.tokens.clone())?;
    reject_list_custom_wraps_in_option(&items)?;
    CustomOptions::parse_list(&items)
}

/// Options of `component(list(item = <kind>))`; `item` is required — a bare
/// `component(list)` is a parse error.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ListOptions {
    pub item: ListItemSpec,
    /// Label override for the generated add button; falls back to the
    /// `{form}.{field}_add` i18n key.
    pub add_label: Option<String>,
    /// Parsed custom options when `item = custom(...)`; `None` otherwise.
    pub custom: Option<CustomOptions>,
}

fn custom_call(expr: &syn::Expr) -> Option<&syn::ExprCall> {
    match expr {
        syn::Expr::Call(call) if matches!(&*call.func, syn::Expr::Path(path) if path.path.is_ident("custom")) => {
            Some(call)
        },
        _ => None,
    }
}

fn custom_list_item_requires_arguments() -> DarlingError {
    DarlingError::custom(
        "list(item = custom) requires arguments: specify list(item = custom(shape = ...))",
    )
}

fn parse_list_item_value(
    value: &syn::Expr,
) -> darling::Result<(ListItemSpec, Option<CustomOptions>)> {
    let (call, rejects_empty_call) = match value {
        syn::Expr::Group(group) => (custom_call(&group.expr), false),
        syn::Expr::Paren(paren) => (custom_call(&paren.expr), true),
        other => (custom_call(other), true),
    };
    let Some(call) = call else {
        return Ok((ListItemSpec::from_expr(value)?, None));
    };
    if rejects_empty_call && call.args.is_empty() {
        return Err(custom_list_item_requires_arguments());
    }
    Ok((ListItemSpec::Custom, Some(custom_options_from_call(call)?)))
}

fn parse_list_item_meta_list(
    list: &syn::MetaList,
) -> darling::Result<(ListItemSpec, Option<CustomOptions>)> {
    let inner = darling::ast::NestedMeta::parse_meta_list(list.tokens.clone())?;
    let [entry] = inner.as_slice() else {
        return Err(DarlingError::custom(
            "list(item(...)) expects exactly one inner item entry (a component kind or custom(...)); duplicate or mixed entries such as item(custom(...), input) are not allowed",
        ));
    };
    match entry {
        darling::ast::NestedMeta::Meta(syn::Meta::List(custom_list))
            if custom_list.path.is_ident("custom") =>
        {
            let custom = custom_options_from_meta_list(custom_list)?;
            Ok((ListItemSpec::Custom, Some(custom)))
        },
        darling::ast::NestedMeta::Meta(syn::Meta::Path(path)) if path.is_ident("custom") => {
            Err(custom_list_item_requires_arguments())
        },
        darling::ast::NestedMeta::Meta(syn::Meta::Path(path)) => {
            let item = ListItemSpec::from_ident_str(&path.to_token_stream().to_string())?;
            Ok((item, None))
        },
        _ => Err(DarlingError::custom(
            "list(item(...)) expects a component kind or custom(...)",
        )),
    }
}

fn parse_add_label(expr: &syn::Expr) -> darling::Result<String> {
    match expr {
        syn::Expr::Lit(syn::ExprLit {
            lit: syn::Lit::Str(value),
            ..
        }) => Ok(value.value()),
        _ => Err(DarlingError::custom(
            "list(add_label = ...) expects a string literal",
        )),
    }
}

#[derive(Default)]
struct ListOptionsDraft {
    item: Option<ListItemSpec>,
    add_label: Option<String>,
    custom: Option<CustomOptions>,
}

impl ListOptionsDraft {
    fn apply(&mut self, entry: &darling::ast::NestedMeta) -> darling::Result<()> {
        match entry {
            darling::ast::NestedMeta::Meta(syn::Meta::NameValue(nv))
                if nv.path.is_ident("item") =>
            {
                self.set_item(&nv.path, || parse_list_item_value(&nv.value))
            },
            darling::ast::NestedMeta::Meta(syn::Meta::NameValue(nv))
                if nv.path.is_ident("add_label") =>
            {
                set_once(&mut self.add_label, "add_label", &nv.path, || {
                    parse_add_label(&nv.value)
                })
            },
            darling::ast::NestedMeta::Meta(syn::Meta::List(list)) if list.path.is_ident("item") => {
                self.set_item(&list.path, || parse_list_item_meta_list(list))
            },
            darling::ast::NestedMeta::Meta(syn::Meta::NameValue(nv)) => {
                Err(DarlingError::unknown_field_path(&nv.path).with_span(&nv.path))
            },
            darling::ast::NestedMeta::Meta(syn::Meta::Path(path)) => {
                Err(DarlingError::unknown_field_path(path).with_span(path))
            },
            darling::ast::NestedMeta::Meta(syn::Meta::List(list)) => {
                Err(DarlingError::unknown_field_path(&list.path).with_span(&list.path))
            },
            darling::ast::NestedMeta::Lit(lit) => Err(DarlingError::custom(
                "list(...) expects `item = ...` or `add_label = ...`",
            )
            .with_span(lit)),
        }
    }

    fn set_item(
        &mut self,
        path: &syn::Path,
        parse: impl FnOnce() -> darling::Result<(ListItemSpec, Option<CustomOptions>)>,
    ) -> darling::Result<()> {
        if self.item.is_some() {
            return Err(DarlingError::duplicate_field("item").with_span(path));
        }
        let (item, custom) = parse()?;
        self.item = Some(item);
        self.custom = custom;
        Ok(())
    }

    fn finish(self) -> darling::Result<ListOptions> {
        let item = self.item.ok_or_else(|| {
            DarlingError::custom("list requires an item component: component(list(item = input))")
        })?;
        if matches!(item, ListItemSpec::Custom) && self.custom.is_none() {
            return Err(custom_list_item_requires_arguments());
        }

        Ok(ListOptions {
            item,
            add_label: self.add_label,
            custom: self.custom,
        })
    }
}

impl FromMeta for ListOptions {
    fn from_word() -> darling::Result<Self> {
        Err(DarlingError::custom(
            "list requires an item component: component(list(item = input))",
        ))
    }

    fn from_list(items: &[darling::ast::NestedMeta]) -> darling::Result<Self> {
        let mut draft = ListOptionsDraft::default();
        for entry in items {
            draft.apply(entry)?;
        }
        draft.finish()
    }
}

#[derive(Clone, Debug, Default)]
pub struct InfiniteSelectOptions {
    pub behaviour: BehaviourInfiniteSelectOptions,
    field_default: Option<syn::Expr>,
}

impl FromMeta for InfiniteSelectOptions {
    fn from_word() -> darling::Result<Self> {
        Ok(Self::default())
    }

    fn from_list(items: &[darling::ast::NestedMeta]) -> darling::Result<Self> {
        let behaviour = BehaviourInfiniteSelectOptions::from_list(items)?;
        Ok(Self {
            behaviour,
            field_default: None,
        })
    }
}

impl InfiniteSelectOptions {
    pub fn with_field_default(mut self, default: Option<syn::Expr>) -> Self {
        self.field_default = default;
        self
    }

    pub fn field_default(&self) -> Option<&syn::Expr> {
        self.field_default.as_ref()
    }

    pub fn use_enum_default(&self) -> bool {
        self.field_default.is_none()
    }
}

impl_component_option!(
    BehaviourSelectOptions,
    SelectOptions,
    InputOptions,
    NumberInputOptions,
    PhoneInputOptions,
    CheckboxOptions,
    SwitchOptions,
    DatePickerOptions,
    TextareaOptions,
    RadioOptions,
    SliderOptions,
    FilePickerOptions,
    CustomOptions,
    BehaviourInfiniteSelectOptions,
    InfiniteSelectOptions,
    NestedOptions,
    ListOptions,
);

#[derive(Clone, Debug, FromMeta)]
#[darling(rename_all = "snake_case")]
pub enum Components {
    Input,
    NumberInput(NumberInputOptions),
    PhoneInput(PhoneInputOptions),
    Checkbox,
    Switch,
    Select(SelectOptions),
    InfiniteSelect(InfiniteSelectOptions),
    Custom(CustomOptions),
    DatePicker(DatePickerOptions),
    FilePicker,
    Textarea(TextareaOptions),
    Radio(RadioOptions),
    Slider(SliderOptions),
    Nested(NestedOptions),
    List(ListOptions),
}

define_component_definition!(InputComponent, InputOptions, Input);
define_component_definition!(NumberInputComponent, NumberInputOptions, NumberInput);
define_component_definition!(PhoneInputComponent, PhoneInputOptions, PhoneInput);
define_component_definition!(CheckboxComponent, CheckboxOptions, Checkbox);
define_component_definition!(SwitchComponent, SwitchOptions, Switch);
define_component_definition!(SelectComponent, SelectOptions, Select);
define_component_definition!(
    InfiniteSelectComponent,
    InfiniteSelectOptions,
    InfiniteSelect
);
define_component_definition!(CustomComponent, CustomOptions, Custom);
define_component_definition!(DatePickerComponent, DatePickerOptions, DatePicker);
define_component_definition!(TextareaComponent, TextareaOptions, Textarea);
define_component_definition!(RadioComponent, RadioOptions, Radio);
define_component_definition!(SliderComponent, SliderOptions, Slider);
define_component_definition!(FilePickerComponent, FilePickerOptions, FilePicker);
define_component_definition!(NestedComponent, NestedOptions, Nested);
define_component_definition!(ListComponent, ListOptions, List);

fn type_last_segment_str(field_type: &syn::Type) -> String {
    match field_type {
        syn::Type::Path(type_path) => type_path
            .path
            .segments
            .last()
            .map(|segment| segment.ident.to_string())
            .unwrap_or_default(),
        _ => field_type.to_token_stream().to_string(),
    }
}

/// Extract the inner item type of `Vec<T>` (unwrapping a single
/// `Option<Vec<T>>` layer first). Returns `None` for non-vec types.
pub fn extract_vec_inner_type(ty: &syn::Type) -> Option<&syn::Type> {
    match ty {
        syn::Type::Paren(paren) => extract_vec_inner_type(&paren.elem),
        syn::Type::Group(group) => extract_vec_inner_type(&group.elem),
        syn::Type::Path(type_path) => {
            let segment = type_path.path.segments.last()?;
            let inner = first_angle_bracketed_type(segment)?;
            if segment.ident == "Vec" {
                Some(inner)
            } else if segment.ident == "Option" {
                extract_vec_inner_type(inner)
            } else {
                None
            }
        },
        _ => None,
    }
}

fn first_angle_bracketed_type(segment: &syn::PathSegment) -> Option<&syn::Type> {
    let syn::PathArguments::AngleBracketed(args) = &segment.arguments else {
        return None;
    };
    args.args.iter().find_map(|arg| match arg {
        syn::GenericArgument::Type(inner) => Some(inner),
        _ => None,
    })
}

pub(crate) fn number_input_kind(
    options: &NumberInputOptions,
    field_type: &syn::Type,
) -> NumberInputKind {
    let type_str = options
        .r#as
        .as_ref()
        .map(|ty| ty.to_string())
        .unwrap_or_else(|| field_type.to_token_stream().to_string());
    NumberInputKind::classify(&type_str)
}

fn number_input_behaviour_tokens(
    options: &NumberInputOptions,
    field_type: &syn::Type,
) -> TokenStream {
    let kind_tokens = match number_input_kind(options, field_type) {
        NumberInputKind::Float => {
            quote! { ::gpui_form::schema::components::NumberInputKind::Float }
        },
        NumberInputKind::SignedInteger => {
            quote! { ::gpui_form::schema::components::NumberInputKind::SignedInteger }
        },
        NumberInputKind::UnsignedInteger => {
            quote! { ::gpui_form::schema::components::NumberInputKind::UnsignedInteger }
        },
        NumberInputKind::Custom => {
            quote! { ::gpui_form::schema::components::NumberInputKind::Custom }
        },
    };
    let validation_type = options.r#as.as_ref().map(|value| value.to_string());
    let validation_type = match validation_type {
        Some(value) => quote! { Some(#value) },
        None => quote! { None },
    };

    quote! {
        ::gpui_form::schema::components::NumberInputBehaviour {
            validation_type: #validation_type,
            kind: #kind_tokens,
        }
    }
}

fn component_kind_token(kind: ComponentKind) -> TokenStream {
    match kind {
        ComponentKind::Input => quote! { ::gpui_form::schema::components::ComponentKind::Input },
        ComponentKind::NumberInput => {
            quote! { ::gpui_form::schema::components::ComponentKind::NumberInput }
        },
        ComponentKind::PhoneInput => {
            quote! { ::gpui_form::schema::components::ComponentKind::PhoneInput }
        },
        ComponentKind::Checkbox => {
            quote! { ::gpui_form::schema::components::ComponentKind::Checkbox }
        },
        ComponentKind::Switch => {
            quote! { ::gpui_form::schema::components::ComponentKind::Switch }
        },
        ComponentKind::Select => {
            quote! { ::gpui_form::schema::components::ComponentKind::Select }
        },
        ComponentKind::InfiniteSelect => {
            quote! { ::gpui_form::schema::components::ComponentKind::InfiniteSelect }
        },
        ComponentKind::Custom => {
            quote! { ::gpui_form::schema::components::ComponentKind::Custom }
        },
        ComponentKind::DatePicker => {
            quote! { ::gpui_form::schema::components::ComponentKind::DatePicker }
        },
        ComponentKind::FilePicker => {
            quote! { ::gpui_form::schema::components::ComponentKind::FilePicker }
        },
        ComponentKind::Textarea => {
            quote! { ::gpui_form::schema::components::ComponentKind::Textarea }
        },
        ComponentKind::Radio => {
            quote! { ::gpui_form::schema::components::ComponentKind::Radio }
        },
        ComponentKind::Slider => {
            quote! { ::gpui_form::schema::components::ComponentKind::Slider }
        },
        ComponentKind::Nested => {
            quote! { ::gpui_form::schema::components::ComponentKind::Nested }
        },
        ComponentKind::List => {
            quote! { ::gpui_form::schema::components::ComponentKind::List }
        },
    }
}

fn custom_render_hint_token(hint: CustomRenderHint) -> TokenStream {
    match hint {
        CustomRenderHint::Default => {
            quote! { ::gpui_form::schema::components::CustomRenderHint::Default }
        },
        CustomRenderHint::ComponentNew => {
            quote! { ::gpui_form::schema::components::CustomRenderHint::ComponentNew }
        },
        CustomRenderHint::Placeholder => {
            quote! { ::gpui_form::schema::components::CustomRenderHint::Placeholder }
        },
        CustomRenderHint::Wrapper => {
            quote! { ::gpui_form::schema::components::CustomRenderHint::Wrapper }
        },
    }
}

/// Canonical path string without spaces around :: (e.g. crate::ui::Widget),
/// preserving a leading :: when present and any segment arguments
/// (e.g. crate::shapes::Foo<Data>). TokenStream::to_string would produce
/// crate :: shapes :: Foo < Data >, which must not leak into generated
/// schema metadata strings. Consistent with the suggested_imports path
/// handling.
fn canonical_path_str(path: &syn::Path) -> String {
    let prefix = if path.leading_colon.is_some() {
        "::"
    } else {
        ""
    };
    let joined = path
        .segments
        .iter()
        .map(|segment| {
            let arguments = canonical_token_stream_str(&segment.arguments.to_token_stream());
            format!("{}{arguments}", segment.ident)
        })
        .collect::<Vec<_>>()
        .join("::");
    format!("{prefix}{joined}")
}

#[derive(PartialEq, Eq)]
enum CanonicalTokenKind {
    Word,
    Group,
    Operator,
}

struct CanonicalToken {
    kind: CanonicalTokenKind,
    text: String,
}

/// Render `tokens` with canonical spacing for path metadata strings, e.g.
/// `crate :: shapes :: Foo < Data , Other >` becomes
/// `crate::shapes::Foo<Data, Other>`. Groups recurse and literals are
/// emitted verbatim, so nested segment arguments survive intact.
fn canonical_token_stream_str(tokens: &TokenStream) -> String {
    let chunks = canonical_tokens(tokens);
    let mut out = String::new();
    for (index, chunk) in chunks.iter().enumerate() {
        let prev = index.checked_sub(1).and_then(|i| chunks.get(i));
        let prev_prev = index.checked_sub(2).and_then(|i| chunks.get(i));
        if let Some(prev) = prev
            && canonical_space_between(prev, prev_prev, chunk)
        {
            out.push(' ');
        }
        out.push_str(&chunk.text);
    }
    out
}

fn canonical_tokens(tokens: &TokenStream) -> Vec<CanonicalToken> {
    use proc_macro2::{Delimiter, Spacing, TokenTree};

    let mut chunks = Vec::new();
    let mut iter = tokens.clone().into_iter().peekable();
    while let Some(tree) = iter.next() {
        match tree {
            TokenTree::Group(group) => {
                let (open, close) = match group.delimiter() {
                    Delimiter::Parenthesis => ("(", ")"),
                    Delimiter::Bracket => ("[", "]"),
                    Delimiter::Brace => ("{", "}"),
                    Delimiter::None => ("", ""),
                };
                let inner = canonical_token_stream_str(&group.stream());
                chunks.push(CanonicalToken {
                    kind: CanonicalTokenKind::Group,
                    text: format!("{open}{inner}{close}"),
                });
            },
            TokenTree::Ident(ident) => chunks.push(CanonicalToken {
                kind: CanonicalTokenKind::Word,
                text: ident.to_string(),
            }),
            TokenTree::Literal(literal) => chunks.push(CanonicalToken {
                kind: CanonicalTokenKind::Word,
                text: literal.to_string(),
            }),
            TokenTree::Punct(first) => {
                // why: proc_macro2 yields operators such as `::` and `->` as separate joint-spaced single-char puncts
                let mut text = String::new();
                let mut punct = first;
                loop {
                    text.push(punct.as_char());
                    if punct.spacing() != Spacing::Joint {
                        break;
                    }
                    if !matches!(iter.peek(), Some(TokenTree::Punct(_))) {
                        break;
                    }
                    let Some(TokenTree::Punct(next)) = iter.next() else {
                        break;
                    };
                    punct = next;
                }
                chunks.push(CanonicalToken {
                    kind: CanonicalTokenKind::Operator,
                    text,
                });
            },
        }
    }
    chunks
}

fn canonical_space_between(
    prev: &CanonicalToken,
    prev_prev: Option<&CanonicalToken>,
    curr: &CanonicalToken,
) -> bool {
    fn is_wordlike(token: &CanonicalToken) -> bool {
        token.kind != CanonicalTokenKind::Operator
    }
    fn is_operator(token: &CanonicalToken, operators: &[&str]) -> bool {
        token.kind == CanonicalTokenKind::Operator && operators.contains(&token.text.as_str())
    }

    if is_operator(curr, &[">", ">>", ",", ";"]) {
        return false;
    }
    if is_operator(prev, &[",", ";", "=", "->", "=>", ":", "+"]) {
        return true;
    }
    if is_operator(curr, &[":", "::", "::<", "<", "?", "!", ".", "..", "..="]) {
        return false;
    }
    if is_operator(prev, &["-", "&", "*", "&&", "||", "==", "!=", "<=", ">="])
        && prev_prev.is_some_and(is_wordlike)
    {
        return true;
    }
    if is_operator(prev, &[">", ">>"]) && curr.kind == CanonicalTokenKind::Word {
        return true;
    }
    if is_wordlike(prev) && curr.kind == CanonicalTokenKind::Word {
        return true;
    }
    is_wordlike(prev)
        && is_operator(
            curr,
            &[
                "=", "->", "=>", "+", "-", "&", "*", "&&", "||", "==", "!=", "<=", ">=",
            ],
        )
}

fn custom_behaviour_tokens(options: &CustomOptions) -> TokenStream {
    let shape = &options.shape;
    let display_name = match options.display_name.as_deref() {
        Some(name) => quote! { Some(#name) },
        None => quote! { <#shape as ::gpui_form::custom::CustomComponentShape>::DISPLAY_NAME },
    };
    let clearable = match options.clearable {
        Some(value) => quote! { #value },
        None => quote! { <#shape as ::gpui_form::custom::CustomComponentShape>::CLEARABLE },
    };
    let suggested_imports = &options.suggested_imports;
    let render_hint = custom_render_hint_token(options.render_hint);
    let wrapper = match options.wrapper.as_ref() {
        Some(path) => {
            let wrapper_str = canonical_path_str(path);
            quote! { Some(#wrapper_str) }
        },
        None => quote! { None },
    };
    quote! {
        ::gpui_form::schema::components::ComponentsBehaviour::Custom(
            ::gpui_form::schema::components::CustomComponentBehaviour {
                display_name: #display_name,
                clearable: #clearable,
                suggested_imports: &[#(#suggested_imports),*],
                render_hint: #render_hint,
                wrapper: #wrapper,
            }
        )
    }
}

fn slider_bound_token(value: Option<f32>, stored: Option<&str>) -> TokenStream {
    let text = stored
        .map(str::to_string)
        .or_else(|| value.map(|number| number.to_string()));
    match text {
        Some(text) => quote! { Some(#text) },
        None => quote! { None },
    }
}

fn date_bound_token(bound: Option<&DateBound>) -> TokenStream {
    match bound {
        Some(bound) => {
            let canonical = bound.canonical();
            quote! { Some(#canonical) }
        },
        None => quote! { None },
    }
}

struct PendingField {
    name: String,
    r#type: syn::Type,
    wrap_in_option: bool,
}

impl PendingField {
    fn layout<O, C>(
        self,
        component: fn(FieldInformation<O>) -> C,
        options: O,
    ) -> GeneratedFieldLayout
    where
        O: ComponentOption,
        C: ComponentLayout,
    {
        let mut field_structure_tokens = TokenStream::new();
        let mut field_base_declarations_tokens = TokenStream::new();
        component(FieldInformation::new(options, self.name, self.r#type)).field_tokens(
            &mut field_structure_tokens,
            &mut field_base_declarations_tokens,
        );

        GeneratedFieldLayout {
            field_structure_tokens,
            field_base_declarations_tokens,
            wrap_in_option: self.wrap_in_option,
        }
    }
}

fn option_tokens<T: quote::ToTokens>(value: Option<T>) -> TokenStream {
    match value {
        Some(value) => quote! { Some(#value) },
        None => quote! { None },
    }
}

fn phone_input_behaviour_tokens(options: &PhoneInputOptions) -> TokenStream {
    let country_field = option_tokens(options.country.as_ref().map(ToString::to_string));
    let region = option_tokens(options.region.as_deref());
    quote! {
        ::gpui_form::schema::components::ComponentsBehaviour::PhoneInput(
            ::gpui_form::schema::components::PhoneInputBehaviour {
                country_field: #country_field,
                region: #region,
            }
        )
    }
}

fn select_behaviour_tokens(options: &SelectOptions) -> TokenStream {
    let searchable = options.behaviour.searchable;
    let partial = options.behaviour.partial;
    quote! {
        ::gpui_form::schema::components::ComponentsBehaviour::Select(
            ::gpui_form::schema::components::SelectBehaviour {
                searchable: #searchable,
                partial: #partial,
            }
        )
    }
}

fn infinite_select_behaviour_tokens(options: &InfiniteSelectOptions) -> TokenStream {
    let searchable = options.behaviour.searchable;
    let max_depth = option_tokens(options.behaviour.max_depth);
    quote! {
        ::gpui_form::schema::components::ComponentsBehaviour::InfiniteSelect(
            ::gpui_form::schema::components::InfiniteSelectBehaviour {
                searchable: #searchable,
                max_depth: #max_depth,
            }
        )
    }
}

fn date_picker_behaviour_tokens(options: &DatePickerOptions) -> TokenStream {
    let min = date_bound_token(options.min.as_ref());
    let max = date_bound_token(options.max.as_ref());
    quote! {
        ::gpui_form::schema::components::ComponentsBehaviour::DatePicker(
            ::gpui_form::schema::components::DatePickerBehaviour {
                min: #min,
                max: #max,
            }
        )
    }
}

fn textarea_behaviour_tokens(options: &TextareaOptions) -> TokenStream {
    let min_rows = option_tokens(options.min_rows);
    let max_rows = option_tokens(options.max_rows);
    quote! {
        ::gpui_form::schema::components::ComponentsBehaviour::Textarea(
            ::gpui_form::schema::components::TextareaBehaviour {
                min_rows: #min_rows,
                max_rows: #max_rows,
            }
        )
    }
}

fn radio_behaviour_tokens(options: &RadioOptions) -> TokenStream {
    let horizontal = options.horizontal;
    quote! {
        ::gpui_form::schema::components::ComponentsBehaviour::Radio(
            ::gpui_form::schema::components::RadioBehaviour {
                horizontal: #horizontal,
            }
        )
    }
}

fn slider_behaviour_tokens(options: &SliderOptions) -> TokenStream {
    let min = slider_bound_token(options.min, options.min_str.as_deref());
    let max = slider_bound_token(options.max, options.max_str.as_deref());
    let step = slider_bound_token(options.step, options.step_str.as_deref());
    quote! {
        ::gpui_form::schema::components::ComponentsBehaviour::Slider(
            ::gpui_form::schema::components::SliderBehaviour {
                min: #min,
                max: #max,
                step: #step,
            }
        )
    }
}

fn nested_behaviour_tokens(field_type: &syn::Type) -> TokenStream {
    let form_struct = type_last_segment_str(field_type);
    quote! {
        ::gpui_form::schema::components::ComponentsBehaviour::Nested(
            ::gpui_form::schema::components::NestedBehaviour {
                form_struct: #form_struct,
            }
        )
    }
}

fn list_item_struct_name(options: &ListOptions, field_type: &syn::Type) -> Option<String> {
    match options.item {
        ListItemSpec::Nested => extract_vec_inner_type(field_type).map(type_last_segment_str),
        ListItemSpec::Custom => options.custom.as_ref().and_then(|custom| {
            custom
                .shape
                .segments
                .last()
                .map(|segment| segment.ident.to_string())
        }),
        _ => None,
    }
}

fn list_behaviour_tokens(options: &ListOptions, field_type: &syn::Type) -> TokenStream {
    let item_kind = component_kind_token(options.item.kind());
    let item_struct = option_tokens(list_item_struct_name(options, field_type));
    let add_label = match options.add_label.as_deref() {
        Some(label) => quote! { ::core::option::Option::Some(#label) },
        None => quote! { ::core::option::Option::None },
    };
    quote! {
        ::gpui_form::schema::components::ComponentsBehaviour::List(
            ::gpui_form::schema::components::ListBehaviour {
                item: #item_kind,
                item_struct: #item_struct,
                add_label: #add_label,
            }
        )
    }
}

impl Components {
    pub const fn kind(&self) -> ComponentKind {
        match self {
            Self::Input => ComponentKind::Input,
            Self::NumberInput(_) => ComponentKind::NumberInput,
            Self::PhoneInput(_) => ComponentKind::PhoneInput,
            Self::Checkbox => ComponentKind::Checkbox,
            Self::Switch => ComponentKind::Switch,
            Self::Select(_) => ComponentKind::Select,
            Self::InfiniteSelect(_) => ComponentKind::InfiniteSelect,
            Self::Custom(_) => ComponentKind::Custom,
            Self::DatePicker(_) => ComponentKind::DatePicker,
            Self::FilePicker => ComponentKind::FilePicker,
            Self::Textarea(_) => ComponentKind::Textarea,
            Self::Radio(_) => ComponentKind::Radio,
            Self::Slider(_) => ComponentKind::Slider,
            Self::Nested(_) => ComponentKind::Nested,
            Self::List(_) => ComponentKind::List,
        }
    }

    pub fn wraps_in_option(&self) -> bool {
        match self {
            Self::Custom(options) => options.wraps_in_option,
            Self::Nested(_) | Self::List(_) => false,
            _ => self.kind().default_wraps_in_option(),
        }
    }

    pub fn generate_field_layout(
        &self,
        field_name: String,
        field_type: syn::Type,
        field_default: Option<syn::Expr>,
    ) -> GeneratedFieldLayout {
        let field = PendingField {
            name: field_name,
            r#type: field_type,
            wrap_in_option: self.wraps_in_option(),
        };

        match self {
            Self::Input => field.layout(InputComponent, InputOptions),
            Self::NumberInput(options) => field.layout(NumberInputComponent, options.clone()),
            Self::PhoneInput(options) => field.layout(PhoneInputComponent, options.clone()),
            Self::Checkbox => field.layout(CheckboxComponent, CheckboxOptions),
            Self::Switch => field.layout(SwitchComponent, SwitchOptions),
            Self::Select(options) => field.layout(
                SelectComponent,
                options.clone().with_field_default(field_default),
            ),
            Self::InfiniteSelect(options) => field.layout(
                InfiniteSelectComponent,
                options.clone().with_field_default(field_default),
            ),
            Self::Custom(options) => field.layout(CustomComponent, options.clone()),
            Self::DatePicker(options) => field.layout(DatePickerComponent, options.clone()),
            Self::Textarea(options) => field.layout(TextareaComponent, options.clone()),
            Self::Radio(options) => field.layout(RadioComponent, options.clone()),
            Self::Slider(options) => field.layout(
                SliderComponent,
                options.clone().with_field_default(field_default),
            ),
            Self::FilePicker => field.layout(FilePickerComponent, FilePickerOptions),
            Self::Nested(options) => field.layout(NestedComponent, options.clone()),
            Self::List(options) => field.layout(ListComponent, options.clone()),
        }
    }

    pub fn behaviour_tokens(&self, field_type: &syn::Type) -> TokenStream {
        match self {
            Self::Input => {
                quote! { ::gpui_form::schema::components::ComponentsBehaviour::Input }
            },
            Self::NumberInput(options) => {
                let behaviour = number_input_behaviour_tokens(options, field_type);

                quote! {
                    ::gpui_form::schema::components::ComponentsBehaviour::NumberInput(
                        #behaviour
                    )
                }
            },
            Self::PhoneInput(options) => phone_input_behaviour_tokens(options),
            Self::Checkbox => {
                quote! { ::gpui_form::schema::components::ComponentsBehaviour::Checkbox }
            },
            Self::Switch => {
                quote! { ::gpui_form::schema::components::ComponentsBehaviour::Switch }
            },
            Self::Select(options) => select_behaviour_tokens(options),
            Self::InfiniteSelect(options) => infinite_select_behaviour_tokens(options),
            Self::Custom(options) => custom_behaviour_tokens(options),
            Self::DatePicker(options) => date_picker_behaviour_tokens(options),
            Self::FilePicker => {
                quote! { ::gpui_form::schema::components::ComponentsBehaviour::FilePicker }
            },
            Self::Textarea(options) => textarea_behaviour_tokens(options),
            Self::Radio(options) => radio_behaviour_tokens(options),
            Self::Slider(options) => slider_behaviour_tokens(options),
            Self::Nested(_) => nested_behaviour_tokens(field_type),
            Self::List(options) => list_behaviour_tokens(options, field_type),
        }
    }

    /// The `CustomOptions` for this component, including a custom list item
    /// (`list(item = custom(...))`).
    fn custom_options(&self) -> Option<&CustomOptions> {
        match self {
            Self::Custom(options) => Some(options),
            Self::List(ListOptions {
                custom: Some(options),
                ..
            }) => Some(options),
            _ => None,
        }
    }

    pub fn custom_component_tokens(&self) -> Option<TokenStream> {
        let options = self.custom_options()?;

        let shape = &options.shape;
        if let Some(component) = options.component.as_ref() {
            let component_str = canonical_path_str(component);
            Some(quote! { .with_custom_component(#component_str) })
        } else {
            Some(quote! {
                .with_custom_component_opt(
                    <#shape as ::gpui_form::custom::CustomComponentShape>::COMPONENT_PATH
                )
            })
        }
    }

    pub fn custom_shape_tokens(&self) -> Option<TokenStream> {
        let options = self.custom_options()?;

        let shape = canonical_path_str(&options.shape);
        Some(quote! { .with_custom_shape(#shape) })
    }

    pub fn custom_value_binding_tokens(&self) -> Option<TokenStream> {
        let options = self.custom_options()?;

        options
            .value_binding
            .then(|| quote! { .with_custom_value_binding(true) })
    }
}

#[cfg(test)]
mod tests {
    use super::{
        Components, CustomOptions, DateBound, DatePickerOptions, ListItemSpec, ListOptions,
        PhoneInputOptions, RadioOptions, SliderOptions, TextareaOptions, canonical_path_str,
        extract_vec_inner_type,
    };
    use darling::FromMeta as _;
    use quote::ToTokens as _;
    use quote::quote;

    fn list_options_from_tokens(tokens: proc_macro2::TokenStream) -> darling::Result<ListOptions> {
        let items = darling::ast::NestedMeta::parse_meta_list(tokens)?;
        ListOptions::from_list(&items)
    }

    fn components_from_tokens(tokens: proc_macro2::TokenStream) -> darling::Result<Components> {
        let items = darling::ast::NestedMeta::parse_meta_list(tokens)?;
        Components::from_list(&items)
    }

    fn options_from_tokens<T>(tokens: proc_macro2::TokenStream) -> darling::Result<T>
    where
        T: darling::FromMeta,
    {
        let items = darling::ast::NestedMeta::parse_meta_list(tokens)?;
        T::from_list(&items)
    }

    fn field_type(source: &str) -> syn::Type {
        syn::parse_str(source).expect("field type parses")
    }

    #[test]
    fn list_options_from_list_parses_bare_ident_and_quoted_items() {
        let options = list_options_from_tokens(quote! { item = input }).expect("bare ident item");
        assert_eq!(options.item, ListItemSpec::Input);
        assert_eq!(options.add_label, None);

        let options =
            list_options_from_tokens(quote! { item = "number_input" }).expect("quoted item");
        assert_eq!(options.item, ListItemSpec::NumberInput);

        let options = list_options_from_tokens(quote! { item = select, add_label = "Add tag" })
            .expect("item plus add_label");
        assert_eq!(options.item, ListItemSpec::Select);
        assert_eq!(options.add_label.as_deref(), Some("Add tag"));
    }

    #[test]
    fn list_requires_an_item_component() {
        let error = ListOptions::from_word().expect_err("bare list must be rejected");
        assert!(
            error
                .to_string()
                .contains("list requires an item component"),
            "unexpected error: {error}"
        );

        let error = list_options_from_tokens(quote! { add_label = "x" })
            .expect_err("missing item must be rejected");
        assert!(
            error
                .to_string()
                .contains("list requires an item component"),
            "unexpected error: {error}"
        );
    }

    #[test]
    fn list_item_nested_is_accepted_and_bare_custom_is_rejected() {
        let nested =
            list_options_from_tokens(quote! { item = nested }).expect("item = nested must parse");
        assert_eq!(nested.item, ListItemSpec::Nested);
        assert_eq!(
            nested.item.kind(),
            gpui_form_schema::components::ComponentKind::Nested
        );

        let custom =
            ListItemSpec::from_string("custom").expect_err("bare item = custom is rejected");
        assert!(
            custom.to_string().contains("custom(shape"),
            "error must tell the user to specify shape: {custom}"
        );

        let bare = list_options_from_tokens(quote! { item = custom })
            .expect_err("bare item = custom in a list is rejected");
        assert!(
            bare.to_string().contains("custom(shape"),
            "unexpected error: {bare}"
        );
    }

    #[test]
    fn list_item_unknown_kind_is_rejected() {
        let error = ListItemSpec::from_string("banana").expect_err("unknown kinds are rejected");
        assert!(
            error.to_string().contains("banana"),
            "the unknown value should appear in the error: {error}"
        );
    }

    #[test]
    fn nested_and_list_never_wrap_in_option_and_are_value_only() {
        let nested = components_from_tokens(quote! { nested }).expect("component(nested) word");
        assert_eq!(
            nested.kind(),
            gpui_form_schema::components::ComponentKind::Nested
        );
        assert!(!nested.wraps_in_option());

        let list = list_options_from_tokens(quote! { item = input }).expect("list options");
        let list = Components::List(list);
        assert_eq!(
            list.kind(),
            gpui_form_schema::components::ComponentKind::List
        );
        assert!(!list.wraps_in_option());
    }

    #[test]
    fn nested_and_list_emit_no_entity_layout() {
        let nested = components_from_tokens(quote! { nested }).expect("component(nested) word");
        let layout =
            nested.generate_field_layout("address".to_string(), syn::parse_quote!(Address), None);
        assert!(layout.field_structure_tokens.is_empty());
        assert!(layout.field_base_declarations_tokens.is_empty());
        assert!(!layout.wrap_in_option);

        let list = Components::List(
            list_options_from_tokens(quote! { item = input }).expect("list options"),
        );
        let layout =
            list.generate_field_layout("tags".to_string(), syn::parse_quote!(Vec<String>), None);
        assert!(layout.field_structure_tokens.is_empty());
        assert!(layout.field_base_declarations_tokens.is_empty());
        assert!(!layout.wrap_in_option);
    }

    #[test]
    fn behaviour_tokens_carry_nested_form_struct_and_list_item_kind() {
        let nested = components_from_tokens(quote! { nested }).expect("component(nested) word");
        let tokens = nested
            .behaviour_tokens(&syn::parse_quote!(some_lib::structs::address::Address))
            .to_string();
        assert!(
            tokens.contains("ComponentsBehaviour :: Nested"),
            "nested behaviour tokens: {tokens}"
        );
        assert!(
            tokens.contains("form_struct : \"Address\""),
            "the nested form struct is the type's last segment: {tokens}"
        );

        let list = Components::List(
            list_options_from_tokens(quote! { item = number_input }).expect("list options"),
        );
        let tokens = list
            .behaviour_tokens(&syn::parse_quote!(Vec<u32>))
            .to_string();
        assert!(
            tokens.contains("ComponentsBehaviour :: List"),
            "list behaviour tokens: {tokens}"
        );
        assert!(
            tokens.contains(
                "item : :: gpui_form :: schema :: components :: ComponentKind :: NumberInput"
            ),
            "the scalar item kind is recorded: {tokens}"
        );
        assert!(
            tokens.contains("item_struct : None"),
            "v1 records no item struct: {tokens}"
        );
    }

    #[test]
    fn recorded_number_kind_and_emitted_validator_share_one_classification() {
        use super::NumberInputOptions;

        let cases: &[(&str, Option<&str>, &str, bool)] = &[
            ("i64", None, "SignedInteger", false),
            ("u32", None, "UnsignedInteger", true),
            ("f64", None, "Float", false),
            ("rust_decimal :: Decimal", None, "Custom", false),
            (
                "rust_decimal :: Decimal",
                Some("u64"),
                "UnsignedInteger",
                true,
            ),
            ("rust_decimal :: Decimal", Some("f64"), "Float", false),
        ];

        for (field_type, as_override, expected_kind, unsigned_validator) in cases {
            let r#type: syn::Type = syn::parse_str(field_type).expect("field type");
            let component = Components::NumberInput(NumberInputOptions {
                r#as: as_override.map(|ident| syn::parse_str(ident).expect("as override")),
            });

            let behaviour = component.behaviour_tokens(&r#type).to_string();
            let kind_marker = format!("NumberInputKind :: {expected_kind}");
            assert!(
                behaviour.contains(&kind_marker),
                "{field_type} (as = {as_override:?}) must record {kind_marker}: {behaviour}"
            );

            let layout = component.generate_field_layout("amount".to_string(), r#type, None);
            let validator = layout.field_base_declarations_tokens.to_string();
            let (expected_validator, unexpected_validator) = if *unsigned_validator {
                ("validate_unsigned_numeric", "validate_signed_numeric")
            } else {
                ("validate_signed_numeric", "validate_unsigned_numeric")
            };
            assert!(
                validator.contains(expected_validator),
                "{field_type} (as = {as_override:?}) must emit {expected_validator}: {validator}"
            );
            assert!(
                !validator.contains(unexpected_validator),
                "{field_type} (as = {as_override:?}) must not emit {unexpected_validator}: {validator}"
            );
        }
    }

    #[test]
    fn extract_vec_inner_type_unwraps_option_vec() {
        let vec_ty = field_type("Vec<String>");
        let inner = extract_vec_inner_type(&vec_ty).expect("Vec<String>");
        assert_eq!(inner, &field_type("String"));
        let option_vec_ty = field_type("Option<Vec<u32>>");
        let inner = extract_vec_inner_type(&option_vec_ty).expect("Option<Vec<u32>>");
        assert_eq!(inner, &field_type("u32"));
        let qualified_ty = field_type("std::vec::Vec<bool>");
        let inner = extract_vec_inner_type(&qualified_ty).expect("qualified Vec");
        assert_eq!(inner, &field_type("bool"));
        assert!(extract_vec_inner_type(&field_type("String")).is_none());
        assert!(extract_vec_inner_type(&field_type("Option<String>")).is_none());
        assert!(extract_vec_inner_type(&field_type("Vec")).is_none());
    }

    #[test]
    fn date_picker_bare_word_and_iso_bounds_parse() {
        let bare = DatePickerOptions::from_word().expect("bare date_picker");
        assert!(bare.min.is_none() && bare.max.is_none());

        let component = components_from_tokens(quote! { date_picker })
            .expect("component(date_picker) word form still works");
        assert_eq!(
            component.kind(),
            gpui_form_schema::components::ComponentKind::DatePicker
        );
        let behaviour = component
            .behaviour_tokens(&field_type("String"))
            .to_string();
        assert!(behaviour.contains("DatePickerBehaviour"), "{behaviour}");
        assert!(behaviour.contains("min : None"), "{behaviour}");

        let options: DatePickerOptions =
            options_from_tokens(quote! { min = "2024-02-29", max = "2024-12-31" })
                .expect("valid ISO bounds (2024 is a leap year)");
        assert!(matches!(
            &options.min,
            Some(DateBound::Iso {
                raw,
                year: 2024,
                month: 2,
                day: 29,
            }) if raw == "2024-02-29"
        ));
        assert_eq!(options.min.as_ref().unwrap().canonical(), "2024-02-29");
        assert_eq!(options.max.as_ref().unwrap().canonical(), "2024-12-31");
    }

    #[test]
    fn date_picker_rejects_malformed_iso_and_min_after_max() {
        for bad in [
            "2023-02-29", // not a leap year
            "2024-13-01",
            "2024-00-10",
            "2024-04-31",
            "2024-01-00",
            "2024/01/01",
            "2024-1-1",
            "not-a-date",
            "2024-01-01x",
        ] {
            let tokens: proc_macro2::TokenStream =
                format!("min = \"{bad}\"").parse().expect("tokens parse");
            let error = options_from_tokens::<DatePickerOptions>(tokens)
                .expect_err("malformed ISO bound is rejected");
            assert!(
                error.to_string().contains("YYYY-MM-DD"),
                "{bad} error must mention YYYY-MM-DD: {error}"
            );
        }

        let tokens: proc_macro2::TokenStream = "min = \"2025-01-01\", max = \"2024-01-01\""
            .parse()
            .unwrap();
        let error = options_from_tokens::<DatePickerOptions>(tokens)
            .expect_err("min after max is rejected");
        assert!(
            error.to_string().contains("min bound"),
            "unexpected error: {error}"
        );
    }

    #[test]
    fn date_picker_expression_bounds_and_unknown_keys() {
        let options: DatePickerOptions =
            options_from_tokens(quote! { min = earliest(), max = crate::bounds::latest_date() })
                .expect("expression bounds parse");
        match &options.min {
            Some(DateBound::Expr { canonical, .. }) => {
                assert!(canonical.contains("earliest"), "{canonical}");
            },
            other => panic!("expected Expr min bound, got {other:?}"),
        }
        match &options.max {
            Some(DateBound::Expr { canonical, .. }) => {
                assert!(canonical.contains("latest_date"), "{canonical}");
            },
            other => panic!("expected Expr max bound, got {other:?}"),
        }

        let tokens: proc_macro2::TokenStream = "bogus = \"2024-01-01\"".parse().unwrap();
        let error = options_from_tokens::<DatePickerOptions>(tokens)
            .expect_err("unknown date_picker keys are rejected");
        assert!(error.to_string().contains("bogus"), "unexpected: {error}");

        let tokens: proc_macro2::TokenStream =
            "min = \"2024-06-01\", max = latest()".parse().unwrap();
        assert!(options_from_tokens::<DatePickerOptions>(tokens).is_ok());
    }

    #[test]
    fn date_picker_layout_emits_civil_date_and_expr_chains() {
        let component = components_from_tokens(
            "date_picker(min = \"2024-01-15\", max = \"2024-12-31\")"
                .parse()
                .unwrap(),
        )
        .expect("date_picker component parses");
        let layout = component.generate_field_layout(
            "birth".to_string(),
            field_type("Option<String>"),
            None,
        );
        let tokens = layout.field_base_declarations_tokens.to_string();
        assert!(tokens.contains("DatePickerState :: new"), "{tokens}");
        assert!(tokens.contains(". min_date"), "ISO min chain: {tokens}");
        assert!(tokens.contains(". max_date"), "ISO max chain: {tokens}");
        assert!(
            tokens.contains("civil_date"),
            "ISO bounds use civil_date: {tokens}"
        );
        assert!(tokens.contains("2024"), "{tokens}");
        assert!(
            layout
                .field_structure_tokens
                .to_string()
                .contains("DatePickerState")
        );

        let behaviour = component
            .behaviour_tokens(&field_type("String"))
            .to_string();
        assert!(behaviour.contains("2024-01-15"), "{behaviour}");
        assert!(behaviour.contains("2024-12-31"), "{behaviour}");

        let component = components_from_tokens("date_picker(min = earliest())".parse().unwrap())
            .expect("expr date_picker parses");
        let layout = component.generate_field_layout(
            "birth".to_string(),
            field_type("Option<String>"),
            None,
        );
        let tokens = layout.field_base_declarations_tokens.to_string();
        assert!(
            tokens.contains(". min_date (earliest"),
            "expr chain: {tokens}"
        );
        assert!(
            !tokens.contains("civil_date"),
            "expr bound must not use civil_date: {tokens}"
        );
    }

    #[test]
    fn phone_input_region_normalizes_validates_and_conflicts() {
        let options: PhoneInputOptions =
            options_from_tokens(quote! { country = country_field }).expect("country ident");
        assert_eq!(
            options.country.as_ref().unwrap().to_string(),
            "country_field"
        );
        assert_eq!(options.region, None);

        let options: PhoneInputOptions =
            options_from_tokens(quote! { region = "fr" }).expect("lowercase region");
        assert_eq!(options.region.as_deref(), Some("FR"));
        assert_eq!(options.country, None);

        for bad in ["USA", "U1", "", "12", "U"] {
            let tokens: proc_macro2::TokenStream = format!("region = \"{bad}\"").parse().unwrap();
            let error = options_from_tokens::<PhoneInputOptions>(tokens)
                .expect_err("invalid region is rejected");
            assert!(
                error.to_string().contains("region"),
                "{bad}: unexpected error {error}"
            );
        }

        let error = options_from_tokens::<PhoneInputOptions>(
            quote! { country = country_field, region = "US" },
        )
        .expect_err("country + region conflict is rejected");
        assert!(
            error.to_string().contains("only one of"),
            "unexpected error: {error}"
        );

        let tokens: proc_macro2::TokenStream = "bogus = 1".parse().unwrap();
        let error = options_from_tokens::<PhoneInputOptions>(tokens)
            .expect_err("unknown phone_input keys are rejected");
        assert!(error.to_string().contains("bogus"), "unexpected: {error}");
    }

    #[test]
    fn phone_input_uses_draft_gate_and_behaviour_records_region_and_country() {
        let component = components_from_tokens("phone_input(region = \"us\")".parse().unwrap())
            .expect("region phone_input parses");
        let layout =
            component.generate_field_layout("phone".to_string(), field_type("String"), None);
        let tokens = layout.field_base_declarations_tokens.to_string();
        assert!(
            tokens.contains("is_valid_phone_input_draft"),
            "region form must use prefix-safe draft gate, not full validation: {tokens}"
        );
        assert!(
            !tokens.contains("validate_phone_number_for_optional_country"),
            "region form must not run full phonenumber validation per keystroke: {tokens}"
        );
        assert!(
            !tokens.contains("parse_phone_country_code"),
            "region parse helper must not drive the edit gate: {tokens}"
        );
        assert!(
            !tokens.contains("validate_optional_phone_number"),
            "region form must not use the country-less validator: {tokens}"
        );

        let behaviour = component
            .behaviour_tokens(&field_type("String"))
            .to_string();
        assert!(behaviour.contains("region : Some (\"US\")"), "{behaviour}");
        assert!(behaviour.contains("country_field : None"), "{behaviour}");

        let component = components_from_tokens(quote! { phone_input(country = country_field) })
            .expect("country phone_input parses");
        let layout =
            component.generate_field_layout("phone".to_string(), field_type("String"), None);
        let tokens = layout.field_base_declarations_tokens.to_string();
        assert!(
            tokens.contains("is_valid_phone_input_draft"),
            "country form must use prefix-safe draft gate: {tokens}"
        );
        assert!(
            !tokens.contains("validate_optional_phone_number"),
            "country form must not run full validation per keystroke: {tokens}"
        );
        assert!(
            !tokens.contains("validate_phone_number_for_optional_country"),
            "country form must not run full validation per keystroke: {tokens}"
        );
        let behaviour = component
            .behaviour_tokens(&field_type("String"))
            .to_string();
        assert!(
            behaviour.contains("country_field : Some (\"country_field\")"),
            "{behaviour}"
        );
        assert!(behaviour.contains("region : None"), "{behaviour}");
    }
    #[test]
    fn custom_options_parse_introspection_fields() {
        let options: CustomOptions = options_from_tokens(quote! {
            shape = crate::TagsShape,
            display_name = "Tags",
            clearable,
            import = "crate::a::A",
            import = "crate::b::B",
            render_hint = placeholder
        })
        .expect("custom introspection options parse");
        assert_eq!(options.display_name.as_deref(), Some("Tags"));
        assert_eq!(options.clearable, Some(true));
        assert_eq!(
            options.suggested_imports,
            vec!["crate::a::A", "crate::b::B"]
        );
        assert_eq!(
            options.render_hint,
            gpui_form_schema::components::CustomRenderHint::Placeholder
        );
        assert!(options.wrapper.is_none());
        assert!(options.wraps_in_option, "wraps_in_option defaults to true");

        let options: CustomOptions =
            options_from_tokens(quote! { shape = crate::TagsShape, render_hint = "component_new" })
                .expect("quoted render_hint parses");
        assert_eq!(
            options.render_hint,
            gpui_form_schema::components::CustomRenderHint::ComponentNew
        );

        let options: CustomOptions = options_from_tokens(
            quote! { shape = crate::TagsShape, component = crate::TagsInput, value_binding, wraps_in_option = false },
        )
        .expect("component/value_binding/wraps parse");
        assert!(options.value_binding);
        assert!(!options.wraps_in_option);
        assert_eq!(
            options
                .component
                .as_ref()
                .unwrap()
                .to_token_stream()
                .to_string(),
            "crate :: TagsInput"
        );
    }

    #[test]
    fn custom_wrapper_and_render_hint_validation() {
        let options: CustomOptions = options_from_tokens(quote! {
            shape = crate::TagsShape, wrapper = crate::Wrap
        })
        .expect("wrapper implies hint");
        assert_eq!(
            options.render_hint,
            gpui_form_schema::components::CustomRenderHint::Wrapper
        );
        assert_eq!(
            options
                .wrapper
                .as_ref()
                .unwrap()
                .to_token_stream()
                .to_string(),
            "crate :: Wrap"
        );

        let options: CustomOptions = options_from_tokens(quote! {
            shape = crate::TagsShape, wrapper = crate::Wrap, render_hint = wrapper
        })
        .expect("explicit wrapper hint");
        assert_eq!(
            options.render_hint,
            gpui_form_schema::components::CustomRenderHint::Wrapper
        );

        let error = options_from_tokens::<CustomOptions>(
            quote! { shape = crate::TagsShape, render_hint = wrapper },
        )
        .expect_err("wrapper hint requires wrapper");
        assert!(
            error.to_string().contains("requires `wrapper = ...`"),
            "unexpected: {error}"
        );

        let error = options_from_tokens::<CustomOptions>(quote! {
            shape = crate::TagsShape, wrapper = crate::Wrap, render_hint = placeholder
        })
        .expect_err("incompatible hint is rejected");
        assert!(
            error.to_string().contains("incompatible"),
            "unexpected: {error}"
        );

        let error = options_from_tokens::<CustomOptions>(
            quote! { shape = crate::TagsShape, render_hint = banana },
        )
        .expect_err("unknown render_hint");
        assert!(error.to_string().contains("banana"), "unexpected: {error}");

        let tokens: proc_macro2::TokenStream = "shape = Foo, bogus = 1".parse().unwrap();
        let error = options_from_tokens::<CustomOptions>(tokens)
            .expect_err("unknown custom keys are rejected");
        assert!(error.to_string().contains("bogus"), "unexpected: {error}");

        let options: CustomOptions = options_from_tokens(quote! {
            shape = crate::TagsShape, render_hint = default
        })
        .expect("default hint parses");
        assert!(options.render_hint.is_default());
    }

    #[test]
    fn custom_behaviour_tokens_carry_introspection() {
        let component = components_from_tokens(
            "custom(shape = crate::TagsShape, display_name = \"Tags\", clearable, import = \"crate::a::A\", wrapper = crate::Wrap)"
                .parse()
                .unwrap(),
        )
        .expect("custom component parses");
        assert_eq!(
            component.kind(),
            gpui_form_schema::components::ComponentKind::Custom
        );
        let behaviour = component
            .behaviour_tokens(&field_type("Vec<String>"))
            .to_string();
        assert!(
            behaviour.contains("CustomComponentBehaviour"),
            "{behaviour}"
        );
        assert!(
            behaviour.contains("display_name : Some (\"Tags\")"),
            "{behaviour}"
        );
        assert!(behaviour.contains("clearable : true"), "{behaviour}");
        assert!(
            behaviour.contains("suggested_imports : & [\"crate::a::A\"]"),
            "{behaviour}"
        );
        assert!(
            behaviour.contains("CustomRenderHint :: Wrapper"),
            "wrapper auto-hint: {behaviour}"
        );
        assert!(
            behaviour.contains("crate::Wrap"),
            "wrapper path recorded: {behaviour}"
        );
    }

    #[test]
    fn textarea_options_parse_and_validate() {
        let bare = TextareaOptions::from_word().expect("bare textarea");
        assert_eq!(bare, TextareaOptions::default());

        let options: TextareaOptions =
            options_from_tokens(quote! { min_rows = 3, max_rows = 8 }).expect("rows parse");
        assert_eq!(options.min_rows, Some(3));
        assert_eq!(options.max_rows, Some(8));

        for tokens in [
            quote! { min_rows = 0 },
            quote! { max_rows = 0 },
            quote! { min_rows = 8, max_rows = 3 },
            quote! { min_rows = -1 },
            quote! { min_rows = 2.5 },
            quote! { rows = 3 },
        ] {
            assert!(
                options_from_tokens::<TextareaOptions>(tokens).is_err(),
                "invalid textarea options must be rejected"
            );
        }
        let tokens: proc_macro2::TokenStream = "bogus = 1".parse().unwrap();
        let error = options_from_tokens::<TextareaOptions>(tokens).expect_err("unknown key");
        assert!(error.to_string().contains("bogus"), "unexpected: {error}");
    }

    #[test]
    fn textarea_layout_auto_grow_mapping_and_no_validate() {
        let component = components_from_tokens(quote! { textarea(min_rows = 2, max_rows = 6) })
            .expect("textarea parses");
        assert_eq!(
            component.kind(),
            gpui_form_schema::components::ComponentKind::Textarea
        );
        assert!(component.wraps_in_option(), "textarea wraps like input");
        let layout = component.generate_field_layout("bio".to_string(), field_type("String"), None);
        let tokens = layout.field_base_declarations_tokens.to_string();
        assert!(tokens.contains("TextareaState :: new"), "{tokens}");
        assert!(tokens.contains("auto_grow"), "both bounds: {tokens}");
        assert!(tokens.contains("2usize"), "{tokens}");
        assert!(tokens.contains("6usize"), "{tokens}");
        assert!(
            !tokens.contains("validate"),
            "TextareaState has no .validate builder in gpui-kit 1.0: {tokens}"
        );
        assert!(
            layout
                .field_structure_tokens
                .to_string()
                .contains("TextareaState")
        );
        let behaviour = component
            .behaviour_tokens(&field_type("String"))
            .to_string();
        assert!(behaviour.contains("TextareaBehaviour"), "{behaviour}");
        assert!(behaviour.contains("min_rows : Some (2"), "{behaviour}");
        assert!(behaviour.contains("max_rows : Some (6"), "{behaviour}");

        let component =
            components_from_tokens(quote! { textarea(min_rows = 3) }).expect("min only");
        let tokens = component
            .generate_field_layout("bio".to_string(), field_type("String"), None)
            .field_base_declarations_tokens
            .to_string();
        assert!(
            tokens.contains("auto_grow (3usize , usize :: MAX)"),
            "only-min mapping: {tokens}"
        );

        let component =
            components_from_tokens(quote! { textarea(max_rows = 4) }).expect("max only");
        let tokens = component
            .generate_field_layout("bio".to_string(), field_type("String"), None)
            .field_base_declarations_tokens
            .to_string();
        assert!(
            tokens.contains("auto_grow (1 , 4usize)"),
            "only-max mapping: {tokens}"
        );

        let component = components_from_tokens(quote! { textarea }).expect("bare textarea");
        let tokens = component
            .generate_field_layout("bio".to_string(), field_type("MyText"), None)
            .field_base_declarations_tokens
            .to_string();
        assert!(!tokens.contains("auto_grow"), "bare textarea: {tokens}");
        assert!(!tokens.contains("validate"), "bare textarea: {tokens}");
        let behaviour = component
            .behaviour_tokens(&field_type("String"))
            .to_string();
        assert!(behaviour.contains("min_rows : None"), "{behaviour}");
    }

    #[test]
    fn radio_options_parse_layout_and_behaviour() {
        let bare = RadioOptions::from_word().expect("bare radio");
        assert!(!bare.horizontal);

        let options: RadioOptions =
            options_from_tokens(quote! { horizontal }).expect("bare horizontal flag");
        assert!(options.horizontal);
        let options: RadioOptions =
            options_from_tokens(quote! { horizontal = true }).expect("horizontal = true");
        assert!(options.horizontal);
        let options: RadioOptions =
            options_from_tokens(quote! { horizontal = false }).expect("horizontal = false");
        assert!(!options.horizontal);

        let tokens: proc_macro2::TokenStream = "bogus = true".parse().unwrap();
        let error = options_from_tokens::<RadioOptions>(tokens).expect_err("unknown key");
        assert!(error.to_string().contains("bogus"), "unexpected: {error}");
        let tokens: proc_macro2::TokenStream = "horizontal = \"yes\"".parse().unwrap();
        assert!(options_from_tokens::<RadioOptions>(tokens).is_err());

        let component = components_from_tokens(quote! { radio(horizontal) }).expect("radio parses");
        assert_eq!(
            component.kind(),
            gpui_form_schema::components::ComponentKind::Radio
        );
        assert!(!component.wraps_in_option());
        let layout =
            component.generate_field_layout("choice".to_string(), field_type("Choice"), None);
        assert!(layout.field_structure_tokens.is_empty());
        assert!(layout.field_base_declarations_tokens.is_empty());
        assert!(!layout.wrap_in_option);
        let behaviour = component
            .behaviour_tokens(&field_type("Choice"))
            .to_string();
        assert!(behaviour.contains("RadioBehaviour"), "{behaviour}");
        assert!(behaviour.contains("horizontal : true"), "{behaviour}");

        let component = components_from_tokens(quote! { radio }).expect("bare radio component");
        let behaviour = component
            .behaviour_tokens(&field_type("Choice"))
            .to_string();
        assert!(behaviour.contains("horizontal : false"), "{behaviour}");
    }

    #[test]
    fn slider_options_parse_numbers_and_validate() {
        let bare = SliderOptions::from_word().expect("bare slider");
        assert_eq!(bare, SliderOptions::default());

        let options: SliderOptions =
            options_from_tokens(quote! { min = 0, max = 100, step = 5 }).expect("int slider");
        assert_eq!(options.min, Some(0.0));
        assert_eq!(options.max, Some(100.0));
        assert_eq!(options.step, Some(5.0));
        assert_eq!(options.min_str.as_deref(), Some("0"));
        assert_eq!(options.max_str.as_deref(), Some("100"));
        assert_eq!(options.step_str.as_deref(), Some("5"));

        let options: SliderOptions =
            options_from_tokens("min = -10.5, max = 10.5, step = 0.5".parse().unwrap())
                .expect("float slider with unary minus");
        assert_eq!(options.min, Some(-10.5));
        assert_eq!(options.min_str.as_deref(), Some("-10.5"));
        assert_eq!(options.max_str.as_deref(), Some("10.5"));
        assert_eq!(options.step, Some(0.5));

        for tokens in [
            quote! { step = 0 },
            quote! { step = -1 },
            quote! { min = 10, max = 5 },
            quote! { min = "banana" },
            quote! { min = some_expr },
        ] {
            assert!(
                options_from_tokens::<SliderOptions>(tokens).is_err(),
                "invalid slider options must be rejected"
            );
        }
        let tokens: proc_macro2::TokenStream = "step = \"inf\"".parse().unwrap();
        assert!(
            options_from_tokens::<SliderOptions>(tokens).is_err(),
            "non-finite step is rejected"
        );
        let tokens: proc_macro2::TokenStream = "bogus = 1".parse().unwrap();
        let error = options_from_tokens::<SliderOptions>(tokens).expect_err("unknown key");
        assert!(error.to_string().contains("bogus"), "unexpected: {error}");
    }

    #[test]
    fn slider_layout_chains_bounds_and_default() {
        let component = components_from_tokens(
            "slider(min = -10.5, max = 10.5, step = 0.5)"
                .parse()
                .unwrap(),
        )
        .expect("slider parses");
        assert_eq!(
            component.kind(),
            gpui_form_schema::components::ComponentKind::Slider
        );
        assert!(!component.wraps_in_option());
        let layout = component.generate_field_layout(
            "volume".to_string(),
            field_type("f32"),
            Some(syn::parse_quote!(3.5)),
        );
        let structure = layout.field_structure_tokens.to_string();
        assert!(structure.contains("SliderState"), "{structure}");
        let tokens = layout.field_base_declarations_tokens.to_string();
        assert!(
            tokens.contains("SliderState :: new ()"),
            "SliderState::new takes no args: {tokens}"
        );
        assert!(
            tokens.contains("_window") && tokens.contains("_cx"),
            "{tokens}"
        );
        assert!(tokens.contains(". min"), "min chain: {tokens}");
        assert!(tokens.contains(". max"), "max chain: {tokens}");
        assert!(tokens.contains(". step"), "step chain: {tokens}");
        assert!(
            tokens.contains(". default_value ((3.5) as f32)"),
            "field default threaded as f32 cast: {tokens}"
        );

        let behaviour = component.behaviour_tokens(&field_type("f32")).to_string();
        assert!(behaviour.contains("SliderBehaviour"), "{behaviour}");
        assert!(behaviour.contains("min : Some (\"-10.5\")"), "{behaviour}");
        assert!(behaviour.contains("max : Some (\"10.5\")"), "{behaviour}");
        assert!(behaviour.contains("step : Some (\"0.5\")"), "{behaviour}");

        let manual = Components::Slider(SliderOptions {
            min: Some(1.5),
            ..SliderOptions::default()
        });
        let behaviour = manual.behaviour_tokens(&field_type("f32")).to_string();
        assert!(behaviour.contains("min : Some (\"1.5\")"), "{behaviour}");

        let component = components_from_tokens(quote! { slider }).expect("bare slider");
        let tokens = component
            .generate_field_layout("volume".to_string(), field_type("f32"), None)
            .field_base_declarations_tokens
            .to_string();
        assert!(!tokens.contains(". min"), "bare slider: {tokens}");
        assert!(!tokens.contains("default_value"), "bare slider: {tokens}");
    }

    #[test]
    fn list_item_nested_behaviour_extracts_item_struct() {
        let list = Components::List(
            list_options_from_tokens(quote! { item = nested }).expect("nested list parses"),
        );
        for ty in [
            "Vec<Contact>",
            "Option<Vec<Contact>>",
            "std::vec::Vec<crate::Contact>",
        ] {
            let tokens = list.behaviour_tokens(&field_type(ty)).to_string();
            assert!(tokens.contains("ComponentKind :: Nested"), "{ty}: {tokens}");
            assert!(
                tokens.contains("item_struct : Some (\"Contact\")"),
                "{ty}: {tokens}"
            );
        }
        let scalar = Components::List(
            list_options_from_tokens(quote! { item = textarea }).expect("textarea list parses"),
        );
        let tokens = scalar
            .behaviour_tokens(&field_type("Vec<String>"))
            .to_string();
        assert!(tokens.contains("ComponentKind :: Textarea"), "{tokens}");
        assert!(tokens.contains("item_struct : None"), "{tokens}");
    }

    #[test]
    fn list_item_new_scalar_kinds_parse() {
        for (tokens, expected, kind_name) in [
            (
                quote! { item = textarea },
                ListItemSpec::Textarea,
                "Textarea",
            ),
            (quote! { item = radio }, ListItemSpec::Radio, "Radio"),
            (quote! { item = slider }, ListItemSpec::Slider, "Slider"),
            (quote! { item = "nested" }, ListItemSpec::Nested, "Nested"),
        ] {
            let options = list_options_from_tokens(tokens).expect("list item parses");
            assert_eq!(options.item, expected);
            let component = Components::List(options);
            let behaviour = component
                .behaviour_tokens(&field_type("Vec<String>"))
                .to_string();
            assert!(
                behaviour.contains(&format!("ComponentKind :: {kind_name}")),
                "{behaviour}"
            );
        }
    }

    #[test]
    fn list_item_custom_call_parses_shape_and_options() {
        let options = list_options_from_tokens(quote! {
            item = custom(shape = crate::TagsShape, component = crate::TagsInput)
        })
        .expect("list(item = custom(...)) parses");
        assert_eq!(options.item, ListItemSpec::Custom);
        let custom = options.custom.as_ref().expect("custom options recorded");
        assert_eq!(
            custom.shape.to_token_stream().to_string(),
            "crate :: TagsShape"
        );
        assert_eq!(custom.display_name, None);
        assert_eq!(custom.clearable, None);
        assert!(custom.suggested_imports.is_empty());

        let component = Components::List(options);
        let behaviour = component
            .behaviour_tokens(&field_type("Vec<String>"))
            .to_string();
        assert!(behaviour.contains("ComponentKind :: Custom"), "{behaviour}");
        assert!(
            behaviour.contains("item_struct : Some (\"TagsShape\")"),
            "shape last segment is the item struct: {behaviour}"
        );

        let shape_tokens = component.custom_shape_tokens().expect("shape tokens");
        assert!(
            shape_tokens.to_string().contains("with_custom_shape"),
            "{shape_tokens}"
        );
        assert!(
            shape_tokens.to_string().contains("crate::TagsShape"),
            "{shape_tokens}"
        );
        let component_tokens = component
            .custom_component_tokens()
            .expect("component tokens");
        assert!(
            component_tokens
                .to_string()
                .contains("with_custom_component"),
            "{component_tokens}"
        );
        assert!(
            component_tokens.to_string().contains("crate::TagsInput"),
            "{component_tokens}"
        );
        assert!(component.custom_value_binding_tokens().is_none());

        let options = list_options_from_tokens(quote! {
            item = custom(shape = TagsShape, value_binding)
        })
        .expect("value_binding list custom parses");
        let component = Components::List(options);
        let binding = component
            .custom_value_binding_tokens()
            .expect("value binding tokens for list custom");
        assert!(
            binding
                .to_string()
                .contains("with_custom_value_binding (true)"),
            "{binding}"
        );
    }

    #[test]
    fn number_input_options_strict_parsing() {
        use super::NumberInputOptions;
        let options: NumberInputOptions =
            options_from_tokens("as = f64".parse().unwrap()).expect("valid as = f64");
        assert_eq!(
            options
                .r#as
                .as_ref()
                .map(|ident| ident.to_string())
                .as_deref(),
            Some("f64")
        );

        let bare = NumberInputOptions::from_word().expect("bare number_input word");
        assert!(bare.r#as.is_none());

        let duplicate: proc_macro2::TokenStream = "as = f64, as = i32".parse().unwrap();
        let error = options_from_tokens::<NumberInputOptions>(duplicate)
            .expect_err("duplicate as must be rejected");
        assert!(error.to_string().contains("as"), "duplicate error: {error}");
        assert!(
            error.explicit_span().is_some(),
            "duplicate error must be spanned: {error}"
        );

        for (source, needle) in [
            ("bogus = 1", "bogus"),
            ("bogus", "bogus"),
            ("bogus(1)", "bogus"),
        ] {
            let tokens: proc_macro2::TokenStream = source.parse().unwrap();
            let error = options_from_tokens::<NumberInputOptions>(tokens)
                .expect_err("unknown number_input keys must be rejected");
            assert!(error.to_string().contains(needle), "{source}: {error}");
            assert!(
                error.explicit_span().is_some(),
                "{source} must be spanned: {error}"
            );
        }

        for source in [
            "as = \"f64\"",
            "as = 123",
            "as = crate::Foo",
            "as = a::b",
            "as",
            "as(f64)",
            "123",
            "\"f64\"",
        ] {
            let tokens: proc_macro2::TokenStream = source.parse().unwrap();
            let error = options_from_tokens::<NumberInputOptions>(tokens)
                .expect_err("malformed as must be rejected");
            assert!(
                error
                    .to_string()
                    .contains("expects a numeric type identifier"),
                "{source}: {error}"
            );
            assert!(
                error.explicit_span().is_some(),
                "{source} must be spanned: {error}"
            );
        }
    }

    #[test]
    fn input_component_emits_no_keystroke_validate() {
        for ty in ["String", "Ipv4Addr", "std::net::Ipv4Addr"] {
            let component = Components::Input;
            let layout = component.generate_field_layout("addr".to_string(), field_type(ty), None);
            let tokens = layout.field_base_declarations_tokens.to_string();
            assert!(tokens.contains("InputState :: new"), "{ty}: {tokens}");
            assert!(
                !tokens.contains(".validate("),
                "{ty} must not emit a keystroke-blocking validate gate: {tokens}"
            );
            assert!(
                !tokens.contains(". validate ("),
                "{ty} must not emit a keystroke-blocking validate gate: {tokens}"
            );
        }
    }

    #[test]
    fn slider_double_negation_canonicalizes() {
        let options: SliderOptions = options_from_tokens("min = --5, max = 10".parse().unwrap())
            .expect("double negation slider parses");
        assert_eq!(options.min, Some(5.0));
        assert_eq!(options.min_str.as_deref(), Some("5"));
        let min_static: &'static str = Box::leak(options.min_str.clone().unwrap().into_boxed_str());
        let max_static: &'static str = Box::leak(options.max_str.unwrap().into_boxed_str());
        let behaviour = gpui_form_schema::components::SliderBehaviour {
            min: Some(min_static),
            max: Some(max_static),
            step: None,
        };
        assert_eq!(behaviour.min_f32(), Some(5.0));
        assert_eq!(behaviour.max_f32(), Some(10.0));

        let options: SliderOptions =
            options_from_tokens("min = -5".parse().unwrap()).expect("single negation parses");
        assert_eq!(options.min_str.as_deref(), Some("-5"));
        let min_static: &'static str = Box::leak(options.min_str.unwrap().into_boxed_str());
        assert_eq!(
            gpui_form_schema::components::SliderBehaviour {
                min: Some(min_static),
                max: None,
                step: None,
            }
            .min_f32(),
            Some(-5.0)
        );

        let options: SliderOptions =
            options_from_tokens("min = ---5".parse().unwrap()).expect("triple negation parses");
        assert_eq!(options.min_str.as_deref(), Some("-5"));
        assert_eq!(options.min, Some(-5.0));
    }

    #[test]
    fn slider_negative_zero_and_parenthesized_negation_canonicalizes() {
        let options: SliderOptions =
            options_from_tokens("min = -0".parse().unwrap()).expect("-0 parses");
        assert_eq!(options.min_str.as_deref(), Some("-0"));
        assert_eq!(options.min, Some(-0.0));
        assert!(options.min.expect("min present").is_sign_negative());
        let min_static: &'static str = Box::leak(options.min_str.unwrap().into_boxed_str());
        let behaviour = gpui_form_schema::components::SliderBehaviour {
            min: Some(min_static),
            max: None,
            step: None,
        };
        assert_eq!(behaviour.min_f32(), Some(-0.0));
        assert!(behaviour.min_f32().expect("min parses").is_sign_negative());

        let options: SliderOptions =
            options_from_tokens("min = -(-5)".parse().unwrap()).expect("-(-5) parses");
        assert_eq!(options.min, Some(5.0));
        assert_eq!(options.min_str.as_deref(), Some("5"));
    }

    #[test]
    fn custom_import_string_must_be_a_valid_path() {
        let options: CustomOptions =
            options_from_tokens(quote! { shape = crate::TagsShape, import = "crate::a::A" })
                .expect("valid string import parses");
        assert_eq!(options.suggested_imports, vec!["crate::a::A"]);

        for bad in ["not a path!!", "", "crate::", "not a path"] {
            let tokens: proc_macro2::TokenStream =
                format!("shape = Foo, import = \"{bad}\"").parse().unwrap();
            let error = options_from_tokens::<CustomOptions>(tokens)
                .expect_err("invalid string import must be rejected");
            assert!(error.to_string().contains("import"), "{bad}: {error}");
            assert!(
                error.explicit_span().is_some(),
                "{bad} must be spanned: {error}"
            );
        }
    }

    #[test]
    fn custom_canonical_path_strings_have_no_spaces_around_colons() {
        let component = components_from_tokens(
            "custom(shape = crate::TagsShape, component = crate::ui::Widget, wrapper = ::crate::Wrap)"
                .parse()
                .unwrap(),
        )
        .expect("custom component parses");
        let shape_tokens = component.custom_shape_tokens().expect("shape tokens");
        let shape_str = shape_tokens.to_string();
        assert!(shape_str.contains("crate::TagsShape"), "{shape_str}");
        assert!(!shape_str.contains("crate ::"), "{shape_str}");

        let component_tokens = component
            .custom_component_tokens()
            .expect("component tokens");
        let component_str = component_tokens.to_string();
        assert!(
            component_str.contains("crate::ui::Widget"),
            "{component_str}"
        );
        assert!(!component_str.contains("crate ::"), "{component_str}");

        let behaviour = component
            .behaviour_tokens(&field_type("Vec<String>"))
            .to_string();
        assert!(behaviour.contains("::crate::Wrap"), "{behaviour}");
        assert!(!behaviour.contains("crate :: Wrap"), "{behaviour}");
    }

    #[test]
    fn canonical_path_str_preserves_plain_and_generic_paths() {
        let plain: syn::Path = syn::parse_str("crate::ui::Widget").expect("plain path parses");
        assert_eq!(canonical_path_str(&plain), "crate::ui::Widget");

        let generic: syn::Path =
            syn::parse_str("crate::shapes::Foo<Data>").expect("generic path parses");
        assert_eq!(canonical_path_str(&generic), "crate::shapes::Foo<Data>");

        let nested: syn::Path = syn::parse_str("crate::shapes::Foo<Bar<Baz>, Data>")
            .expect("nested generic path parses");
        assert_eq!(
            canonical_path_str(&nested),
            "crate::shapes::Foo<Bar<Baz>, Data>"
        );

        let options: CustomOptions =
            options_from_tokens(quote! { shape = "crate::shapes::Foo<Data>" })
                .expect("string-form generic shape parses");
        assert_eq!(
            canonical_path_str(&options.shape),
            "crate::shapes::Foo<Data>"
        );
    }

    #[test]
    fn phone_region_rejects_uk_and_zz() {
        for bad in ["UK", "ZZ", "XX"] {
            let tokens: proc_macro2::TokenStream =
                format!("phone_input(region = \"{bad}\")").parse().unwrap();
            let error = components_from_tokens(tokens).unwrap_err();
            assert!(
                error
                    .to_string()
                    .contains("unknown ISO 3166-1 alpha-2 phone region"),
                "{bad}: {error}"
            );
        }
        assert!(components_from_tokens("phone_input(region = \"GB\")".parse().unwrap()).is_ok());
    }

    #[test]
    fn custom_import_preserves_leading_colon() {
        let options: CustomOptions =
            options_from_tokens(quote! { shape = crate::TagsShape, import = ::foo::Bar })
                .expect("leading colon import parses");
        assert_eq!(options.suggested_imports, vec!["::foo::Bar"]);
    }

    #[test]
    fn custom_behaviour_tokens_fall_back_to_shape_consts() {
        let component = components_from_tokens("custom(shape = crate::TagsShape)".parse().unwrap())
            .expect("custom parses");
        let behaviour = component
            .behaviour_tokens(&field_type("String"))
            .to_string();
        assert!(behaviour.contains("DISPLAY_NAME"), "{behaviour}");
        assert!(behaviour.contains("CLEARABLE"), "{behaviour}");
        let component2 = components_from_tokens(
            "custom(shape = crate::TagsShape, display_name = \"Tags\", clearable = false)"
                .parse()
                .unwrap(),
        )
        .expect("explicit parses");
        let behaviour2 = component2
            .behaviour_tokens(&field_type("String"))
            .to_string();
        assert!(
            behaviour2.contains("display_name : Some (\"Tags\")"),
            "{behaviour2}"
        );
        assert!(behaviour2.contains("clearable : false"), "{behaviour2}");
        assert!(!behaviour2.contains("CLEARABLE"), "{behaviour2}");
    }

    #[test]
    fn list_item_mixed_duplicate_entries_rejected() {
        let tokens: proc_macro2::TokenStream = "item(custom(shape = crate::TagsShape), input)"
            .parse()
            .unwrap();
        let error = list_options_from_tokens(tokens).expect_err("mixed rejected");
        assert!(
            error.to_string().contains("exactly one"),
            "unexpected: {error}"
        );
    }

    #[test]
    fn list_custom_introspection_keys_rejected() {
        for source in [
            "item = custom(shape = TagsShape, display_name = \"Tags\")",
            "item = custom(shape = TagsShape, clearable)",
            "item = custom(shape = TagsShape, import = \"crate::A\")",
            "item = custom(shape = TagsShape, render_hint = placeholder)",
            "item = custom(shape = TagsShape, wrapper = crate::Wrap)",
        ] {
            let tokens: proc_macro2::TokenStream = source.parse().unwrap();
            let error = list_options_from_tokens(tokens).expect_err("introspection rejected");
            assert!(
                error
                    .to_string()
                    .contains("not support per-field custom introspection")
                    || error.to_string().contains("does not support"),
                "{source}: {error}"
            );
        }
    }

    #[test]
    fn list_item_custom_rejections() {
        let error =
            list_options_from_tokens(quote! { item = custom }).expect_err("bare custom rejected");
        assert!(
            error.to_string().contains("custom(shape"),
            "unexpected: {error}"
        );

        let tokens: proc_macro2::TokenStream = "item = custom()".parse().unwrap();
        let error = list_options_from_tokens(tokens).expect_err("empty custom() rejected");
        assert!(
            error.to_string().contains("custom(shape"),
            "unexpected: {error}"
        );

        for source in [
            "item = custom(shape = TagsShape, wraps_in_option = true)",
            "item = custom(shape = TagsShape, wraps_in_option)",
            "item = custom(shape = TagsShape, wraps_in_option = false)",
        ] {
            let tokens: proc_macro2::TokenStream = source.parse().unwrap();
            let error = list_options_from_tokens(tokens)
                .expect_err("wraps_in_option in list custom is rejected");
            assert!(
                error.to_string().contains("wraps_in_option"),
                "{source}: unexpected: {error}"
            );
            assert!(
                error.to_string().contains("Vec<T>"),
                "{source}: unexpected: {error}"
            );
        }

        let tokens: proc_macro2::TokenStream = "item = input, bogus = 1".parse().unwrap();
        let error = list_options_from_tokens(tokens).expect_err("unknown list key");
        assert!(error.to_string().contains("bogus"), "unexpected: {error}");
    }
}

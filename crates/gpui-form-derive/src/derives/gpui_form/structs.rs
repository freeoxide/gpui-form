use darling::{Error as DarlingError, FromField, FromMeta};
use gpui_form_codegen::components::Components;
use koruma_derive_core::ValidationInfo;
use proc_macro2::TokenStream;
use quote::{ToTokens as _, quote};
use syn::{Expr, Ident, Lit, Type, TypePath};

#[derive(Clone, Debug)]
pub struct TypeOverride(pub Type);

impl FromMeta for TypeOverride {
    fn from_expr(expr: &Expr) -> darling::Result<Self> {
        match expr {
            Expr::Path(expr_path) => Ok(TypeOverride(Type::Path(TypePath {
                qself: expr_path.qself.clone(),
                path: expr_path.path.clone(),
            }))),
            Expr::Group(group) => Self::from_expr(&group.expr),
            Expr::Lit(expr_lit) => Self::from_value(&expr_lit.lit),
            _ => Err(DarlingError::unexpected_expr_type(expr)),
        }
    }

    fn from_string(value: &str) -> darling::Result<Self> {
        syn::parse_str::<Type>(value)
            .map(TypeOverride)
            .map_err(|_| DarlingError::unknown_value(value))
    }

    fn from_value(value: &Lit) -> darling::Result<Self> {
        if let Lit::Str(v) = value {
            v.parse::<Type>()
                .map(TypeOverride)
                .map_err(|_| DarlingError::unknown_value(&v.value()).with_span(v))
        } else {
            Err(DarlingError::unexpected_lit_type(value))
        }
    }
}

#[derive(Clone, Debug)]
pub struct DefaultExpr(pub Expr);

impl FromMeta for DefaultExpr {
    fn from_expr(expr: &Expr) -> darling::Result<Self> {
        Ok(DefaultExpr(expr.clone()))
    }

    fn from_string(value: &str) -> darling::Result<Self> {
        syn::parse_str::<Expr>(value)
            .map(DefaultExpr)
            .map_err(|_| DarlingError::unknown_value(value))
    }

    fn from_value(value: &Lit) -> darling::Result<Self> {
        Ok(DefaultExpr(Expr::Lit(syn::ExprLit {
            attrs: Vec::new(),
            lit: value.clone(),
        })))
    }
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum LayoutWidthMeta {
    #[default]
    Full,
    Half,
    Third,
}

impl FromMeta for LayoutWidthMeta {
    fn from_expr(expr: &Expr) -> darling::Result<Self> {
        match expr {
            Expr::Path(expr_path) => match expr_path.path.get_ident() {
                Some(id) if id == "full" => Ok(Self::Full),
                Some(id) if id == "half" => Ok(Self::Half),
                Some(id) if id == "third" => Ok(Self::Third),
                _ => Err(DarlingError::unknown_value(
                    &expr_path.path.to_token_stream().to_string(),
                )),
            },
            Expr::Group(group) => Self::from_expr(&group.expr),
            Expr::Lit(expr_lit) => Self::from_value(&expr_lit.lit),
            _ => Err(DarlingError::unexpected_expr_type(expr)),
        }
    }

    fn from_string(value: &str) -> darling::Result<Self> {
        match value {
            "full" => Ok(Self::Full),
            "half" => Ok(Self::Half),
            "third" => Ok(Self::Third),
            _ => Err(DarlingError::unknown_value(value)),
        }
    }

    fn from_value(value: &Lit) -> darling::Result<Self> {
        if let Lit::Str(v) = value {
            Self::from_string(&v.value())
        } else {
            Err(DarlingError::unexpected_lit_type(value))
        }
    }
}

pub struct FieldOptionality {
    pub field_name: Ident,
    pub original_type: Type,
    pub inner_type: Type,
    pub was_optional: bool,
    pub wrap_in_option: bool,
    pub validation: ValidationInfo,
    pub default_expr: Option<Expr>,
    pub override_type: Option<Type>,
    pub into_expr: Option<Expr>,
    pub from_expr: Option<Expr>,
    pub skip: bool,
    pub composition: FieldComposition,
    pub depends_on: Option<Ident>,
    pub required_if: Option<RequiredIfRule>,
    pub serde: Option<SerdeFieldAttrs>,
    pub phone_country: Option<PhoneCountryRule>,
}

/// Cross-field phone-country rule desugared from
/// `component(phone_input(country = <sibling>))` or the static
/// `component(phone_input(region = "XX"))`; `validator` is the emitted
/// `<Name>FormPhoneCountryValidation` type, one per form.
#[derive(Clone, Debug)]
pub enum PhoneCountryRule {
    Sibling {
        validator: Ident,
        field: Ident,
        /// Whether the sibling's holder storage is `Option<..>` (wrapped
        /// or originally optional), which decides the builder expression.
        sibling_wrapped: bool,
    },
    StaticRegion {
        validator: Ident,
        region: String,
    },
}

impl PhoneCountryRule {
    pub fn validator(&self) -> &Ident {
        match self {
            Self::Sibling { validator, .. } | Self::StaticRegion { validator, .. } => validator,
        }
    }
}

/// One validated `#[gpui_form(serde(...))]` segment: its key plus the
/// verbatim tokens, kept in declaration order so the holder can splice
/// them back and the patch can filter to wire-key segments.
#[derive(Clone, Debug, Default)]
pub struct SerdeFieldAttrs {
    pub segments: Vec<(String, TokenStream)>,
}

impl SerdeFieldAttrs {
    /// `#[serde(...)]` with every segment, for the generated holder field.
    pub fn holder_tokens(&self) -> TokenStream {
        if self.segments.is_empty() {
            return TokenStream::new();
        }
        let segments: Vec<TokenStream> = self
            .segments
            .iter()
            .map(|(_, tokens)| tokens.clone())
            .collect();
        quote! { #[serde(#(#segments),*)] }
    }

    /// Only the wire-key segments (`rename`, `alias`) — everything else is
    /// typed against the holder field type and must never land on the
    /// patch's outer `Option<holder_type>` slot.
    pub fn patch_segments(&self) -> Vec<TokenStream> {
        self.segments
            .iter()
            .filter(|(key, _)| key == "rename" || key == "alias")
            .map(|(_, tokens)| tokens.clone())
            .collect()
    }
}

/// Struct-level `#[gpui_form(serde(...))]` segments for the generated
/// holder (and, mirrored, the patch struct).
#[derive(Clone, Debug, Default)]
pub struct SerdeStructAttrs {
    pub segments: Vec<(String, TokenStream)>,
}

impl SerdeStructAttrs {
    pub fn holder_tokens(&self) -> TokenStream {
        if self.segments.is_empty() {
            return TokenStream::new();
        }
        let segments: Vec<TokenStream> = self
            .segments
            .iter()
            .map(|(_, tokens)| tokens.clone())
            .collect();
        quote! { #[serde(#(#segments),*)] }
    }

    /// Only wire-key identity segments (`rename_all`,
    /// `deny_unknown_fields`) mirror onto the patch struct.
    pub fn patch_tokens(&self) -> TokenStream {
        let segments: Vec<TokenStream> = self
            .segments
            .iter()
            .filter(|(key, _)| key == "rename_all" || key == "deny_unknown_fields")
            .map(|(_, tokens)| tokens.clone())
            .collect();
        if segments.is_empty() {
            TokenStream::new()
        } else {
            quote! { #[serde(#(#segments),*)] }
        }
    }
}

fn serde_rejected_key_error(key: &str) -> DarlingError {
    DarlingError::custom(format!(
        "`{key}` is not supported in `#[gpui_form(serde(...))]`: only the whitelisted holder-scoped keys are accepted, because the attribute applies to the generated value holder only (flatten/transparent/crate-style struct controls would change the holder shape the derive owns)"
    ))
}

fn serde_key_of_path(path: &syn::Path) -> String {
    path.segments
        .last()
        .map(|segment| segment.ident.to_string())
        .unwrap_or_default()
}

fn serde_check_duplicate(key: &str, seen: &mut Vec<String>) -> darling::Result<()> {
    if key != "alias" && seen.iter().any(|existing| existing == key) {
        return Err(DarlingError::duplicate_field(key));
    }
    seen.push(key.to_string());
    Ok(())
}

impl FromMeta for SerdeFieldAttrs {
    fn from_list(items: &[darling::ast::NestedMeta]) -> darling::Result<Self> {
        const VALUE_KEYS: &[&str] = &[
            "rename",
            "alias",
            "default",
            "skip_serializing_if",
            "with",
            "serialize_with",
            "deserialize_with",
            "bound",
        ];
        const WORD_KEYS: &[&str] = &["default", "skip", "skip_serializing", "skip_deserializing"];
        let mut attrs = SerdeFieldAttrs::default();
        let mut seen: Vec<String> = Vec::new();
        for item in items {
            match item {
                darling::ast::NestedMeta::Meta(syn::Meta::NameValue(nv)) => {
                    let key = serde_key_of_path(&nv.path);
                    if key == "getter" {
                        return Err(DarlingError::custom(
                            "`getter` is not supported in `#[gpui_form(serde(...))]`: serde only permits `getter` together with `remote`, which is not supported on the generated value holder",
                        )
                        .with_span(&nv.path));
                    }
                    if !VALUE_KEYS.contains(&key.as_str()) {
                        return Err(serde_rejected_key_error(&key));
                    }
                    serde_check_duplicate(&key, &mut seen)?;
                    let path = &nv.path;
                    let value = &nv.value;
                    attrs.segments.push((key, quote! { #path = #value }));
                },
                darling::ast::NestedMeta::Meta(syn::Meta::Path(path)) => {
                    let key = serde_key_of_path(path);
                    if !WORD_KEYS.contains(&key.as_str()) {
                        return Err(serde_rejected_key_error(&key));
                    }
                    serde_check_duplicate(&key, &mut seen)?;
                    attrs.segments.push((key, quote! { #path }));
                },
                darling::ast::NestedMeta::Meta(syn::Meta::List(list))
                    if list.path.is_ident("rename") || list.path.is_ident("bound") =>
                {
                    let key = serde_key_of_path(&list.path);
                    serde_check_duplicate(&key, &mut seen)?;
                    let inner = darling::ast::NestedMeta::parse_meta_list(list.tokens.clone())?;
                    for inner_item in &inner {
                        match inner_item {
                            darling::ast::NestedMeta::Meta(syn::Meta::NameValue(nv))
                                if nv.path.is_ident("serialize")
                                    || nv.path.is_ident("deserialize") => {},
                            _ => {
                                return Err(DarlingError::custom(format!(
                                    "`{key}(...)` in `#[gpui_form(serde(...))]` only accepts `serialize = \"...\"` and `deserialize = \"...\"`"
                                )));
                            },
                        }
                    }
                    if key == "rename" && inner.is_empty() {
                        return Err(DarlingError::custom(
                            "`rename(...)` in `#[gpui_form(serde(...))]` requires a `serialize` and/or `deserialize` rename",
                        ));
                    }
                    let path = &list.path;
                    let tokens = &list.tokens;
                    attrs.segments.push((key, quote! { #path(#tokens) }));
                },
                darling::ast::NestedMeta::Meta(syn::Meta::List(list)) => {
                    return Err(serde_rejected_key_error(&serde_key_of_path(&list.path)));
                },
                darling::ast::NestedMeta::Lit(lit) => {
                    return Err(DarlingError::custom(
                        "`#[gpui_form(serde(...))]` expects named serde keys",
                    )
                    .with_span(lit));
                },
            }
        }
        Ok(attrs)
    }
}

impl FromMeta for SerdeStructAttrs {
    fn from_list(items: &[darling::ast::NestedMeta]) -> darling::Result<Self> {
        let mut attrs = SerdeStructAttrs::default();
        let mut seen: Vec<String> = Vec::new();
        for item in items {
            match item {
                darling::ast::NestedMeta::Meta(syn::Meta::NameValue(nv))
                    if nv.path.is_ident("rename_all") || nv.path.is_ident("bound") =>
                {
                    let key = serde_key_of_path(&nv.path);
                    serde_check_duplicate(&key, &mut seen)?;
                    let path = &nv.path;
                    let value = &nv.value;
                    attrs.segments.push((key, quote! { #path = #value }));
                },
                darling::ast::NestedMeta::Meta(syn::Meta::Path(path))
                    if path.is_ident("deny_unknown_fields") =>
                {
                    let key = serde_key_of_path(path);
                    serde_check_duplicate(&key, &mut seen)?;
                    attrs.segments.push((key, quote! { #path }));
                },
                darling::ast::NestedMeta::Meta(syn::Meta::List(list))
                    if list.path.is_ident("rename_all") =>
                {
                    serde_check_duplicate("rename_all", &mut seen)?;
                    let inner = darling::ast::NestedMeta::parse_meta_list(list.tokens.clone())?;
                    for inner_item in &inner {
                        match inner_item {
                            darling::ast::NestedMeta::Meta(syn::Meta::NameValue(nv))
                                if nv.path.is_ident("serialize")
                                    || nv.path.is_ident("deserialize") => {},
                            _ => {
                                return Err(DarlingError::custom(
                                    "`rename_all(...)` in `#[gpui_form(serde(...))]` only accepts `serialize = \"...\"` and `deserialize = \"...\"`",
                                ));
                            },
                        }
                    }
                    if inner.is_empty() {
                        return Err(DarlingError::custom(
                            "`rename_all(...)` in `#[gpui_form(serde(...))]` requires a `serialize` and/or `deserialize` rename",
                        ));
                    }
                    let path = &list.path;
                    let tokens = &list.tokens;
                    attrs
                        .segments
                        .push(("rename_all".to_string(), quote! { #path(#tokens) }));
                },
                darling::ast::NestedMeta::Meta(syn::Meta::List(list))
                    if list.path.is_ident("bound") =>
                {
                    serde_check_duplicate("bound", &mut seen)?;
                    let path = &list.path;
                    let tokens = &list.tokens;
                    attrs
                        .segments
                        .push(("bound".to_string(), quote! { #path(#tokens) }));
                },
                darling::ast::NestedMeta::Meta(syn::Meta::NameValue(nv)) => {
                    return Err(serde_rejected_key_error(&serde_key_of_path(&nv.path)));
                },
                darling::ast::NestedMeta::Meta(syn::Meta::Path(path)) => {
                    return Err(serde_rejected_key_error(&serde_key_of_path(path)));
                },
                darling::ast::NestedMeta::Meta(syn::Meta::List(list)) => {
                    return Err(serde_rejected_key_error(&serde_key_of_path(&list.path)));
                },
                darling::ast::NestedMeta::Lit(lit) => {
                    return Err(DarlingError::custom(
                        "struct-level `#[gpui_form(serde(...))]` expects `rename_all`, `deny_unknown_fields` or `bound`",
                    )
                    .with_span(lit));
                },
            }
        }
        Ok(attrs)
    }
}

#[derive(Clone, Debug)]
pub struct RequiredIfRule {
    pub sibling: Ident,
    /// Emitted validator type: `<Name>FormRequiredIfValidation`, one per
    /// form serving all of its `required_if` fields.
    pub validator: Ident,
    pub condition: RequiredIfCondition,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RequiredIfCondition {
    /// Plain `bool` sibling: required when `true`.
    Bool,
    /// `Option<bool>` sibling: required only on `Some(true)` — an explicit
    /// `Some(false)` must not require the value.
    SomeTrue,
    /// Any other `Option<T>` sibling: required when set (`Some(_)`).
    IsSome,
}

#[derive(Clone, Debug)]
pub enum FieldComposition {
    Flat,
    /// `component(nested)`; `holder` is the nested form's resolved
    /// `<Name>FormValueHolder` type.
    Nested {
        holder: Type,
    },
    /// `component(list(item = ...))`; the holder stores `Vec<holder_item>`
    /// (or `Option<Vec<holder_item>>` for originally-optional fields).
    /// For `item = nested`, `holder_item` is the nested form's holder
    /// type and conversions map elementwise; otherwise it equals `item`.
    List {
        /// Source item type (`Vec<item>`'s element), kept for diagnostics
        /// and future item-kind-specific emission.
        #[allow(dead_code)]
        item: Box<Type>,
        holder_item: Type,
        is_nested: bool,
    },
}

impl FieldComposition {
    pub fn is_nested_list(&self) -> bool {
        matches!(
            self,
            Self::List {
                is_nested: true,
                ..
            }
        )
    }

    pub fn is_nested(&self) -> bool {
        matches!(self, Self::Nested { .. })
    }

    pub fn is_list(&self) -> bool {
        matches!(self, Self::List { .. })
    }

    pub fn is_flat(&self) -> bool {
        matches!(self, Self::Flat)
    }
}

impl RequiredIfCondition {
    /// `when(...)` argument for the mirrored koruma attr; evaluated in
    /// koruma's `validate(&self)` on the holder, so `self.<sibling>` is the
    /// sibling's live holder value.
    pub fn when_argument_tokens(self, sibling: &Ident) -> TokenStream {
        match self {
            Self::Bool => quote! { ::core::clone::Clone::clone(&self.#sibling) },
            Self::SomeTrue => {
                quote! { self.#sibling.as_ref().is_some_and(|value| *value) }
            },
            Self::IsSome => quote! { self.#sibling.is_some() },
        }
    }
}

impl FieldOptionality {
    pub fn needs_required_validation(&self) -> bool {
        !self.skip
            && self.wrap_in_option
            && !self.was_optional
            && !self.validation.is_nested
            && matches!(self.composition, FieldComposition::Flat)
            && self.required_if.is_none()
    }
}

#[derive(Clone, Debug, Default, FromMeta)]
pub struct KorumaOptions {
    #[darling(default)]
    pub fluent: bool,
}

#[derive(Clone, Debug)]
pub struct AsyncFnPath(pub syn::Path);

impl FromMeta for AsyncFnPath {
    fn from_expr(expr: &Expr) -> darling::Result<Self> {
        match expr {
            Expr::Path(expr_path) => Ok(AsyncFnPath(expr_path.path.clone())),
            Expr::Group(group) => Self::from_expr(&group.expr),
            Expr::Lit(expr_lit) => Self::from_value(&expr_lit.lit),
            _ => Err(DarlingError::unexpected_expr_type(expr)),
        }
    }

    fn from_string(value: &str) -> darling::Result<Self> {
        syn::parse_str::<syn::Path>(value)
            .map(AsyncFnPath)
            .map_err(|_| DarlingError::unknown_value(value))
    }

    fn from_value(value: &Lit) -> darling::Result<Self> {
        if let Lit::Str(v) = value {
            v.parse::<syn::Path>()
                .map(AsyncFnPath)
                .map_err(|_| DarlingError::unknown_value(&v.value()).with_span(v))
        } else {
            Err(DarlingError::unexpected_lit_type(value))
        }
    }
}

#[derive(Clone, Debug, FromMeta)]
pub struct AsyncValidate {
    pub async_fn: AsyncFnPath,
    #[allow(dead_code)]
    #[darling(default)]
    pub debounce: Option<Expr>,
}

/// A sibling field reference (`depends_on` / `required_if`): a bare or
/// quoted ident, existence-checked at expansion time and closed over as
/// `self.<field>`, so a typo is a compile error.
#[derive(Clone, Debug)]
pub struct SiblingField(pub Ident);

impl FromMeta for SiblingField {
    fn from_expr(expr: &Expr) -> darling::Result<Self> {
        match expr {
            Expr::Path(expr_path) => match expr_path.path.get_ident() {
                Some(ident) => Ok(SiblingField(ident.clone())),
                None => Err(DarlingError::unknown_value(
                    &expr_path.path.to_token_stream().to_string(),
                )),
            },
            Expr::Group(group) => Self::from_expr(&group.expr),
            Expr::Lit(expr_lit) => Self::from_value(&expr_lit.lit),
            _ => Err(DarlingError::unexpected_expr_type(expr)),
        }
    }

    fn from_string(value: &str) -> darling::Result<Self> {
        syn::parse_str::<Ident>(value)
            .map(SiblingField)
            .map_err(|_| DarlingError::unknown_value(value))
    }

    fn from_value(value: &Lit) -> darling::Result<Self> {
        if let Lit::Str(v) = value {
            Self::from_string(&v.value())
        } else {
            Err(DarlingError::unexpected_lit_type(value))
        }
    }
}

#[derive(Clone, Debug)]
pub struct KorumaField(pub KorumaOptions);

impl FromMeta for KorumaField {
    fn from_word() -> darling::Result<Self> {
        Ok(KorumaField(KorumaOptions::default()))
    }

    fn from_list(items: &[darling::ast::NestedMeta]) -> darling::Result<Self> {
        KorumaOptions::from_list(items).map(KorumaField)
    }
}

#[derive(Debug, FromField)]
#[darling(attributes(gpui_form))]
pub struct ComponentField {
    pub ident: Option<Ident>,
    pub ty: Type,
    #[darling(default, rename = "type")]
    pub r#type: Option<TypeOverride>,
    #[darling(default)]
    pub into: Option<Expr>,
    #[darling(default)]
    pub from: Option<Expr>,
    #[darling(default)]
    pub component: Option<Components>,
    #[darling(default)]
    pub default: Option<DefaultExpr>,
    #[darling(default)]
    pub section: Option<String>,
    #[darling(default)]
    pub label: Option<String>,
    #[darling(default)]
    pub description: Option<String>,
    #[darling(default)]
    pub placeholder: Option<String>,
    #[darling(default)]
    pub width: Option<LayoutWidthMeta>,
    #[darling(default)]
    pub validate: Option<AsyncValidate>,
    #[darling(default)]
    pub depends_on: Option<SiblingField>,
    #[darling(default)]
    pub required_if: Option<SiblingField>,
    #[darling(default)]
    pub step: Option<String>,
    #[darling(default)]
    pub disabled: bool,
    #[darling(default)]
    pub collapsible: bool,
    #[darling(default)]
    pub columns: Option<u8>,
    #[darling(default)]
    pub serde: Option<SerdeFieldAttrs>,
    #[darling(default)]
    pub skip: bool,
}

impl ComponentField {
    pub fn skip(&self) -> bool {
        self.skip
    }

    pub fn is_nested(&self) -> bool {
        matches!(self.component, Some(Components::Nested(_)))
    }

    pub fn is_list(&self) -> bool {
        matches!(self.component, Some(Components::List(_)))
    }
}

#[derive(Debug, darling::FromDeriveInput)]
#[darling(attributes(gpui_form), supports(struct_named, struct_unit))]
pub struct ComponentStruct {
    pub ident: Ident,
    pub data: darling::ast::Data<(), ComponentField>,
    #[darling(default)]
    pub empty: bool,
    #[darling(default)]
    pub koruma: Option<KorumaField>,
    #[darling(default)]
    pub submit: bool,
    #[darling(default)]
    pub serde: Option<SerdeStructAttrs>,
}

pub struct ComponentFieldContent {
    pub field_structure_tokens: TokenStream,
    pub field_base_declarations_tokens: TokenStream,
    pub wrap_in_option: (String, bool),
}

#[derive(Default)]
pub struct GpuiFormOptions {
    pub generate_shape: bool,
}

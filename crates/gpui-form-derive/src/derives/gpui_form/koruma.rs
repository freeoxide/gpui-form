use koruma_derive_core::{
    FieldInfo, ParsedDataField, ParsedValidatorUse, ValidatorAttr, ValidatorTargetSelector,
    ValidatorTypeArg,
};
use proc_macro2::{TokenStream, TokenTree};
use quote::quote;

#[derive(Clone, Debug, Default)]
pub struct FieldValidation {
    pub field_validators: Vec<ParsedValidatorUse>,
    pub element_validators: Vec<ParsedValidatorUse>,
    pub is_newtype: bool,
    pub is_nested: bool,
}

impl From<&FieldInfo> for FieldValidation {
    fn from(info: &FieldInfo) -> Self {
        Self {
            field_validators: info.field_validators().to_vec(),
            element_validators: info.element_validators().to_vec(),
            is_newtype: info.is_newtype(),
            is_nested: info.is_nested(),
        }
    }
}

/// Parses a field's `#[koruma(...)]`. koruma rejects `nested` next to
/// validators, but a list of nested forms swaps `nested` for a generated
/// validator that does combine with others, so there it is read separately.
pub fn parse_field_validation(
    field: &syn::Field,
    is_nested_list: bool,
) -> syn::Result<Option<FieldValidation>> {
    let split = is_nested_list
        .then(|| split_nested_marker(field))
        .transpose()?
        .flatten();
    let parsed = koruma_derive_core::parse_field(split.as_ref().unwrap_or(field), 0)?;
    let ParsedDataField::Participating(info) = parsed else {
        return Ok(None);
    };
    let mut validation = FieldValidation::from(&info);
    validation.is_nested |= split.is_some();
    Ok(Some(validation))
}

fn split_nested_marker(field: &syn::Field) -> syn::Result<Option<syn::Field>> {
    let mut stripped = field.clone();
    let mut found = false;
    for attr in &mut stripped.attrs {
        if !attr.path().is_ident("koruma") {
            continue;
        }
        let syn::Meta::List(list) = &mut attr.meta else {
            continue;
        };
        let tokens: Vec<TokenTree> = list.tokens.clone().into_iter().collect();
        let items: Vec<&[TokenTree]> = tokens
            .split(|token| matches!(token, TokenTree::Punct(punct) if punct.as_char() == ','))
            .filter(|item| !item.is_empty())
            .collect();
        let (markers, others): (Vec<&[TokenTree]>, Vec<&[TokenTree]>) =
            items.into_iter().partition(|item| is_nested_marker(item));
        if markers.is_empty() || others.is_empty() {
            continue;
        }
        if let [_, [TokenTree::Ident(repeated)], ..] = markers.as_slice() {
            return Err(syn::Error::new_spanned(repeated, "duplicate `nested`"));
        }
        let others = others
            .into_iter()
            .map(|item| item.iter().cloned().collect::<TokenStream>());
        list.tokens = quote! { #(#others),* };
        found = true;
    }
    Ok(found.then_some(stripped))
}

fn is_nested_marker(item: &[TokenTree]) -> bool {
    matches!(item, [TokenTree::Ident(ident)] if ident == "nested")
}

fn validator_attr_to_tokens(validator: &ValidatorAttr) -> TokenStream {
    let path = validator.path();
    let type_args = match validator.type_arg() {
        ValidatorTypeArg::None => quote! {},
        ValidatorTypeArg::Infer => quote! { ::<_> },
        ValidatorTypeArg::Explicit(ty) => quote! { ::<#ty> },
    };
    let setter_calls = validator.setter_calls().iter().map(|call| {
        let method = call.method();
        let args = call.args();
        quote! { .#method(#(#args),*) }
    });

    quote! { #path #type_args #(#setter_calls)* }
}

/// `wrapped` means the holder stores the value in an `Option` the source field
/// does not have, so `full(...)` would select that added `Option`.
pub fn validator_use_to_tokens(validator: &ParsedValidatorUse, wrapped: bool) -> TokenStream {
    let label = validator.label().map(|label| {
        let label = label.ident();
        quote! { #label = }
    });
    let chain = validator_attr_to_tokens(validator.validator());
    match validator.target() {
        ValidatorTargetSelector::Full { .. } if !wrapped => quote! { #label full(#chain) },
        ValidatorTargetSelector::Unwrapped { .. } => quote! { #label unwrapped(#chain) },
        ValidatorTargetSelector::Full { .. } | ValidatorTargetSelector::Default => {
            quote! { #label #chain }
        },
    }
}

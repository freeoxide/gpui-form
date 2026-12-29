use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use syn::{DeriveInput, Ident};

use crate::derives::gpui_form::structs::{FieldOptionality, SerdeStructAttrs};
use crate::derives::gpui_form::value_holder::koruma_attrs::field_koruma_attrs;
use crate::derives::gpui_form::value_holder::{form_field_type_tokens, has_custom_defaults};

pub(super) fn holder_struct_tokens(
    original_input: &DeriveInput,
    fields: &[FieldOptionality],
    enable_koruma: bool,
    enable_koruma_fluent: bool,
    struct_serde: Option<&SerdeStructAttrs>,
) -> TokenStream {
    let has_skipped_fields = fields.iter().any(|f| f.skip);
    let derives = holder_derives(fields, enable_koruma, enable_koruma_fluent);
    let derive_output = quote! {
        #[allow(clippy::derive_partial_eq_without_eq)]
        #[derive(#(#derives),*)]
    };
    let builder_attr = has_skipped_fields.then(|| quote! { #[builder(crate = ::gpui_form::bon)] });
    let struct_serde_attr: TokenStream = if cfg!(feature = "serde") {
        struct_serde
            .map(SerdeStructAttrs::holder_tokens)
            .unwrap_or_default()
    } else {
        TokenStream::new()
    };

    let original_ident = &original_input.ident;
    let wrapped_ident = format_ident!("{}FormValueHolder", original_ident);
    let where_clause = original_input.generics.where_clause.as_ref();
    let generics = &original_input.generics;
    let field_definitions = fields
        .iter()
        .filter(|f| !f.skip)
        .map(|f| field_definition(original_ident, fields, f, enable_koruma));

    quote! {
        #derive_output
        #builder_attr
        #struct_serde_attr
        pub struct #wrapped_ident #generics #where_clause {
            #(#field_definitions),*
        }
    }
}

fn holder_derives(
    fields: &[FieldOptionality],
    enable_koruma: bool,
    enable_koruma_fluent: bool,
) -> Vec<TokenStream> {
    let mut derives: Vec<TokenStream> = vec![quote! { Clone }, quote! { Debug }];
    if !has_custom_defaults(fields) {
        derives.push(quote! { Default });
    }
    if fields.iter().any(|f| f.skip) {
        derives.push(quote! { ::gpui_form::bon::Builder });
    }
    if enable_koruma {
        derives.push(quote! { ::koruma::Koruma });
        if enable_koruma_fluent {
            derives.push(quote! { ::koruma::KorumaAllDisplay });
        }
    }
    derives.push(quote! { ::core::cmp::PartialEq });
    #[cfg(feature = "serde")]
    {
        derives.push(quote! { ::serde::Serialize });
        derives.push(quote! { ::serde::Deserialize });
    }
    derives
}

fn field_definition(
    original_ident: &Ident,
    fields: &[FieldOptionality],
    field: &FieldOptionality,
    enable_koruma: bool,
) -> TokenStream {
    let field_name = &field.field_name;
    let field_type = form_field_type_tokens(field);
    let attrs = if enable_koruma {
        field_koruma_attrs(original_ident, fields, field)
    } else {
        Vec::new()
    };
    let serde_attr: TokenStream = if cfg!(feature = "serde") {
        field
            .serde
            .as_ref()
            .map(|s| s.holder_tokens())
            .unwrap_or_default()
    } else {
        TokenStream::new()
    };
    quote! {
        #(#attrs)* #serde_attr pub #field_name: #field_type
    }
}

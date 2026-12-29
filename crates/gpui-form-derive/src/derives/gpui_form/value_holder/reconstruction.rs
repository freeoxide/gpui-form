use proc_macro2::TokenStream;
use quote::quote;
use syn::{DeriveInput, Ident};

use crate::derives::gpui_form::structs::FieldOptionality;
use crate::derives::gpui_form::value_holder::{
    generate_from_wrapped_field, generate_present_fields_json_entry, generate_to_wrapped_field,
    try_from_field_tokens,
};

pub(super) fn from_source_impl(
    original_input: &DeriveInput,
    fields: &[FieldOptionality],
    wrapped_ident: &Ident,
) -> TokenStream {
    let original_ident = &original_input.ident;
    let (impl_generics, ty_generics, where_clause) = original_input.generics.split_for_impl();
    let to_wrapped_fields = fields
        .iter()
        .filter(|f| !f.skip)
        .map(generate_to_wrapped_field);

    quote! {
        impl #impl_generics ::core::convert::From<#original_ident #ty_generics>
            for #wrapped_ident #ty_generics #where_clause
        {
            fn from(from: #original_ident #ty_generics) -> Self {
                Self {
                    #(#to_wrapped_fields),*
                }
            }
        }
    }
}

pub(super) fn infallible_and_checked_conversions(
    original_input: &DeriveInput,
    fields: &[FieldOptionality],
    wrapped_ident: &Ident,
    conversion_error_ident: &Ident,
) -> TokenStream {
    let original_ident = &original_input.ident;
    let (impl_generics, ty_generics, where_clause) = original_input.generics.split_for_impl();
    let from_wrapped_fields = fields
        .iter()
        .filter(|f| !f.skip)
        .map(generate_from_wrapped_field);
    let try_from_fields = fields
        .iter()
        .filter(|f| !f.skip)
        .map(|f| try_from_field_tokens(f, quote! { from }, conversion_error_ident));
    let from_where_clause = from_where_clause(original_input, fields);

    quote! {
        impl #impl_generics ::core::convert::From<#wrapped_ident #ty_generics>
            for #original_ident #ty_generics #from_where_clause
        {
            fn from(from: #wrapped_ident #ty_generics) -> Self {
                Self {
                    #(#from_wrapped_fields),*
                }
            }
        }

        impl #impl_generics #wrapped_ident #ty_generics #where_clause {
            pub fn try_from(
                from: #wrapped_ident #ty_generics
            ) -> Result<#original_ident #ty_generics, #conversion_error_ident> {
                Ok(#original_ident {
                    #(#try_from_fields),*
                })
            }
        }
    }
}

fn from_where_clause(
    original_input: &DeriveInput,
    fields: &[FieldOptionality],
) -> Option<syn::WhereClause> {
    let mut from_where_clause = original_input.generics.where_clause.clone();
    let mut new_predicates: Vec<syn::WherePredicate> = Vec::new();
    for f in fields {
        if !f.skip && !f.was_optional && f.wrap_in_option && f.default_expr.is_none() {
            let original_type = &f.original_type;
            new_predicates.push(syn::parse_quote!(#original_type: ::core::default::Default));
        }
    }
    if !new_predicates.is_empty() {
        let wc = from_where_clause.get_or_insert_with(|| syn::parse_quote!(where));
        wc.predicates.extend(new_predicates);
    }
    from_where_clause
}

pub(super) fn skipped_fields_impl(
    original_input: &DeriveInput,
    fields: &[FieldOptionality],
    wrapped_ident: &Ident,
    conversion_error_ident: &Ident,
) -> TokenStream {
    let original_ident = &original_input.ident;
    let (impl_generics, ty_generics, where_clause) = original_input.generics.split_for_impl();
    let present_fields_json_entries = fields
        .iter()
        .filter(|f| !f.skip)
        .map(generate_present_fields_json_entry);
    let skipped_params = fields.iter().filter(|f| f.skip).map(|f| {
        let field_name = &f.field_name;
        let ty = &f.original_type;
        quote! { #field_name: #ty }
    });
    let into_original_fields = fields.iter().map(|f| {
        if f.skip {
            let field_name = &f.field_name;
            quote! { #field_name }
        } else {
            try_from_field_tokens(f, quote! { self }, conversion_error_ident)
        }
    });

    quote! {
        impl #impl_generics #wrapped_ident #ty_generics #where_clause {
            pub fn present_fields_json(&self) -> String {
                let mut entries: Vec<String> = Vec::new();
                #(#present_fields_json_entries)*
                format!("{{{}}}", entries.join(","))
            }

            fn escape_json_string(input: &str) -> String {
                let mut escaped = String::new();
                for ch in input.chars() {
                    match ch {
                        '"' => escaped.push_str("\\\""),
                        '\\' => escaped.push_str("\\\\"),
                        '\n' => escaped.push_str("\\n"),
                        '\r' => escaped.push_str("\\r"),
                        '\t' => escaped.push_str("\\t"),
                        '\u{08}' => escaped.push_str("\\b"),
                        '\u{0C}' => escaped.push_str("\\f"),
                        c if c.is_control() => {
                            use ::core::fmt::Write as _;
                            let _ = write!(&mut escaped, "\\u{:04x}", c as u32);
                        },
                        c => escaped.push(c),
                    }
                }
                escaped
            }

            #[allow(
                clippy::too_many_arguments,
                reason = "form reconstruction takes each skipped source field from its application owner"
            )]
            pub fn into_original(
                self,
                #(#skipped_params),*
            ) -> Result<#original_ident #ty_generics, #conversion_error_ident> {
                Ok(#original_ident {
                    #(#into_original_fields),*
                })
            }
        }
    }
}

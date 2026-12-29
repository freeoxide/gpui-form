use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use syn::{Generics, Ident};

use crate::derives::gpui_form::form_state::FormStateNames;
use crate::derives::gpui_form::form_state::adapter_generics::{
    PatchAdapterKind, bound_strings_reference_params, generic_param_keys, patch_adapter_generics,
    referenced_param_keys,
};
use crate::derives::gpui_form::structs::{FieldOptionality, SerdeFieldAttrs, SerdeStructAttrs};
use crate::derives::gpui_form::value_holder::{
    form_base_type, form_field_type_tokens, should_wrap,
};

#[derive(Clone, Copy)]
struct SerdeFlags {
    skip: bool,
    skip_serializing: bool,
    skip_deserializing: bool,
    custom_serialize: bool,
    custom_deserialize: bool,
}

impl SerdeFlags {
    fn of(attrs: Option<&SerdeFieldAttrs>) -> Self {
        let has_segment = |key: &str| attrs.is_some_and(|attrs| attrs.has(key));
        let skip = has_segment("skip");
        Self {
            skip,
            skip_serializing: skip || has_segment("skip_serializing"),
            skip_deserializing: skip || has_segment("skip_deserializing"),
            custom_serialize: has_segment("serialize_with") || has_segment("with"),
            custom_deserialize: has_segment("deserialize_with") || has_segment("with"),
        }
    }
}

fn serialize_adapter_ident(original_ident: &Ident, field_name: &Ident) -> Ident {
    format_ident!(
        "__gpui_form_patch_serialize_{}_{}",
        original_ident,
        field_name
    )
}

fn deserialize_adapter_ident(original_ident: &Ident, field_name: &Ident) -> Ident {
    format_ident!(
        "__gpui_form_patch_deserialize_{}_{}",
        original_ident,
        field_name
    )
}

pub(super) fn patch_adapter_helpers(
    names: &FormStateNames,
    generics: &Generics,
    fields: &[&FieldOptionality],
    struct_serde: Option<&SerdeStructAttrs>,
) -> TokenStream {
    if !cfg!(feature = "serde") {
        return TokenStream::new();
    }
    let adapters = fields.iter().filter_map(|field| {
        let attrs = field.serde.as_ref()?;
        Some(field_adapters(names, generics, field, attrs, struct_serde))
    });
    let double_option_helper = fields
        .iter()
        .any(|field| needs_double_option_helper(field))
        .then(|| double_option_helper(&names.double_option_helper));

    quote! {
        #double_option_helper
        #(#adapters)*
    }
}

fn needs_double_option_helper(field: &FieldOptionality) -> bool {
    let Some(attrs) = &field.serde else {
        return should_wrap(field);
    };
    !SerdeFlags::of(Some(attrs)).skip_deserializing
        && attrs.lit_str_value("deserialize_with").is_none()
        && attrs.lit_str_value("with").is_none()
        && should_wrap(field)
}

fn double_option_helper(helper_ident: &Ident) -> TokenStream {
    quote! {
        #[doc(hidden)]
        #[allow(dead_code, non_snake_case)]
        fn #helper_ident<'de, D, T>(
            deserializer: D,
        ) -> ::core::result::Result<
            ::core::option::Option<::core::option::Option<T>>,
            D::Error,
        >
        where
            D: ::serde::Deserializer<'de>,
            T: ::serde::Deserialize<'de>,
        {
            ::serde::Deserialize::deserialize(deserializer).map(::core::option::Option::Some)
        }
    }
}

fn field_adapters(
    names: &FormStateNames,
    generics: &Generics,
    field: &FieldOptionality,
    attrs: &SerdeFieldAttrs,
    struct_serde: Option<&SerdeStructAttrs>,
) -> TokenStream {
    let flags = SerdeFlags::of(Some(attrs));
    let holder_type = form_field_type_tokens(field);
    let serializer = adapter_path(attrs, "serialize_with", "serialize")
        .filter(|_| !flags.skip_serializing)
        .map(|path| {
            let ident = serialize_adapter_ident(&names.original, &field.field_name);
            let bounds = direction_bounds(struct_serde, attrs, true);
            serialize_adapter(&ident, generics, &holder_type, &bounds, &path)
        });
    let deserializer = adapter_path(attrs, "deserialize_with", "deserialize")
        .filter(|_| !flags.skip_deserializing)
        .map(|path| {
            let ident = deserialize_adapter_ident(&names.original, &field.field_name);
            let bounds = direction_bounds(struct_serde, attrs, false);
            deserialize_adapter(&ident, generics, &holder_type, &bounds, &path)
        });
    quote! {
        #serializer
        #deserializer
    }
}

fn adapter_path(attrs: &SerdeFieldAttrs, key: &str, function: &str) -> Option<syn::Path> {
    let path = attrs.lit_str_value(key).or_else(|| {
        attrs
            .lit_str_value("with")
            .map(|path| format!("{path}::{function}"))
    })?;
    syn::parse_str::<syn::Path>(&path).ok()
}

fn direction_bounds(
    struct_serde: Option<&SerdeStructAttrs>,
    attrs: &SerdeFieldAttrs,
    serialize: bool,
) -> Vec<String> {
    let mut bound_strings = struct_serde
        .map(|attrs| attrs.bound_strings_for(serialize))
        .unwrap_or_default();
    bound_strings.extend(attrs.bound_strings_for(serialize));
    bound_strings
}

fn serialize_adapter(
    adapter_ident: &Ident,
    generics: &Generics,
    holder_type: &TokenStream,
    bound_strings: &[String],
    ser_path: &syn::Path,
) -> TokenStream {
    let (serializer_ident, adapter_generics, adapter_where) = patch_adapter_generics(
        generics,
        PatchAdapterKind::Serialize,
        holder_type,
        bound_strings,
    );
    quote! {
        #[doc(hidden)]
        #[allow(dead_code, non_snake_case, non_camel_case_types)]
        fn #adapter_ident #adapter_generics(
            value: &::core::option::Option<#holder_type>,
            serializer: #serializer_ident,
        ) -> ::core::result::Result<#serializer_ident::Ok, #serializer_ident::Error>
        #adapter_where
        {
            match value {
                ::core::option::Option::Some(v) => #ser_path(v, serializer),
                ::core::option::Option::None => serializer.serialize_none(),
            }
        }
    }
}

fn deserialize_adapter(
    adapter_ident: &Ident,
    generics: &Generics,
    holder_type: &TokenStream,
    bound_strings: &[String],
    de_path: &syn::Path,
) -> TokenStream {
    let (deserializer_ident, adapter_generics, adapter_where) = patch_adapter_generics(
        generics,
        PatchAdapterKind::Deserialize,
        holder_type,
        bound_strings,
    );
    quote! {
        #[doc(hidden)]
        #[allow(dead_code, non_snake_case, non_camel_case_types)]
        fn #adapter_ident #adapter_generics(
            deserializer: #deserializer_ident,
        ) -> ::core::result::Result<
            ::core::option::Option<#holder_type>,
            #deserializer_ident::Error,
        >
        #adapter_where
        {
            #de_path(deserializer).map(::core::option::Option::Some)
        }
    }
}

pub(super) fn patch_struct_field(
    names: &FormStateNames,
    field: &FieldOptionality,
    struct_serde: Option<&SerdeStructAttrs>,
    generics: &Generics,
) -> TokenStream {
    let field_name = &field.field_name;
    let field_type = form_field_type_tokens(field);
    let serde_attr: TokenStream = if cfg!(feature = "serde") {
        patch_field_serde_attr(names, field, struct_serde, generics)
    } else {
        TokenStream::new()
    };
    quote! {
        #serde_attr pub #field_name: Option<#field_type>
    }
}

fn patch_field_serde_attr(
    names: &FormStateNames,
    field: &FieldOptionality,
    struct_serde: Option<&SerdeStructAttrs>,
    generics: &Generics,
) -> TokenStream {
    let mut segments: Vec<TokenStream> = field
        .serde
        .as_ref()
        .map(|s| s.patch_segments())
        .unwrap_or_default();
    let flags = SerdeFlags::of(field.serde.as_ref());
    push_adapter_segments(&mut segments, names, field, flags);
    push_bound_segments(&mut segments, field, struct_serde, generics, flags);
    if !flags.skip && !flags.skip_serializing {
        segments.push(quote! { skip_serializing_if = "Option::is_none" });
    }
    if !flags.skip {
        segments.push(quote! { default });
    }
    if segments.is_empty() {
        return TokenStream::new();
    }
    quote! { #[serde(#(#segments),*)] }
}

fn push_adapter_segments(
    segments: &mut Vec<TokenStream>,
    names: &FormStateNames,
    field: &FieldOptionality,
    flags: SerdeFlags,
) {
    if flags.custom_serialize && !flags.skip_serializing {
        let adapter_name = serialize_adapter_ident(&names.original, &field.field_name).to_string();
        segments.push(quote! { serialize_with = #adapter_name });
    }
    if flags.custom_deserialize && !flags.skip_deserializing {
        let adapter_name =
            deserialize_adapter_ident(&names.original, &field.field_name).to_string();
        segments.push(quote! { deserialize_with = #adapter_name });
    } else if !flags.skip_deserializing && should_wrap(field) {
        let helper_name = names.double_option_helper.to_string();
        segments.push(quote! { deserialize_with = #helper_name });
    }
}

fn push_bound_segments(
    segments: &mut Vec<TokenStream>,
    field: &FieldOptionality,
    struct_serde: Option<&SerdeStructAttrs>,
    generics: &Generics,
    flags: SerdeFlags,
) {
    let form_param_keys = generic_param_keys(generics);
    let field_bound_refs_params = field.serde.as_ref().is_some_and(|attrs| {
        let mut strings = attrs.bound_strings_for(true);
        strings.extend(attrs.bound_strings_for(false));
        bound_strings_reference_params(&strings, &form_param_keys)
    });
    let mirror_field_bound = field.serde.as_ref().is_some_and(|attrs| attrs.has_bound())
        && (flags.custom_serialize || flags.custom_deserialize || field_bound_refs_params);
    let generated_deserialize_bound =
        generated_deserialize_bound(field, struct_serde, generics, flags);

    if mirror_field_bound && let Some(deserialize_bound) = &generated_deserialize_bound {
        segments.push(merged_bound_segment(field, deserialize_bound));
        return;
    }
    if mirror_field_bound
        && let Some(bound_token) = field.serde.as_ref().and_then(|attrs| attrs.bound_token())
    {
        segments.push(bound_token);
    }
    if let Some(deserialize_bound) = &generated_deserialize_bound {
        let deserialize_bound = deserialize_bound.as_str();
        segments.push(quote! { bound(deserialize = #deserialize_bound) });
    }
}

fn generated_deserialize_bound(
    field: &FieldOptionality,
    struct_serde: Option<&SerdeStructAttrs>,
    generics: &Generics,
    flags: SerdeFlags,
) -> Option<String> {
    let field_has_deserialize_bound = field
        .serde
        .as_ref()
        .is_some_and(|attrs| !attrs.bound_strings_for(false).is_empty());
    let struct_has_deserialize_bound =
        struct_serde.is_some_and(|attrs| !attrs.bound_strings_for(false).is_empty());
    // why: serde infers no bound for `deserialize_with`, and a struct-wide one disables all inference.
    if flags.custom_deserialize
        || field_has_deserialize_bound
        || struct_has_deserialize_bound
        || flags.skip_deserializing
        || !should_wrap(field)
    {
        return None;
    }
    let base_type = form_base_type(field);
    let base_tokens = quote! { #base_type };
    if referenced_param_keys(&base_tokens, &generic_param_keys(generics)).is_empty() {
        return None;
    }
    Some(format!("{}: ::serde::Deserialize<'de>", base_tokens))
}

fn merged_bound_segment(field: &FieldOptionality, deserialize_bound: &str) -> TokenStream {
    let serialize_bound_strings = field
        .serde
        .as_ref()
        .map(|attrs| attrs.bound_strings_for(true))
        .unwrap_or_default();
    if serialize_bound_strings.is_empty() {
        return quote! { bound(deserialize = #deserialize_bound) };
    }
    // why: serde rejects a second `bound` on one field, so both directions share one.
    let serialize_bound = serialize_bound_strings.join(", ");
    quote! { bound(serialize = #serialize_bound, deserialize = #deserialize_bound) }
}

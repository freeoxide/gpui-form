use darling::{FromDeriveInput, FromVariant};
use proc_macro::TokenStream;
use proc_macro_crate::{FoundCrate, crate_name};
use quote::{format_ident, quote};
use std::collections::HashMap;
use syn::{DeriveInput, Ident, Type};

#[derive(FromVariant)]
#[darling(attributes(tuple_enum))]
struct VariantArgs {
    ident: Ident,
    fields: darling::ast::Fields<syn::Field>,
    #[darling(default)]
    skip: bool,
    #[darling(default)]
    key: Option<String>,
}

#[derive(FromDeriveInput)]
#[darling(attributes(tuple_enum), supports(enum_any))]
struct InfiniteSelectArgs {
    ident: Ident,
    data: darling::ast::Data<VariantArgs, ()>,
}

struct VariantInfo {
    ident: Ident,
    key: String,
    inner_type: Option<Type>,
    field_name: Option<Ident>,
    is_unit: bool,
}

impl VariantInfo {
    fn from_args(variant: &VariantArgs) -> syn::Result<Self> {
        let (inner_type, field_name) = tree_field(variant)?;
        let is_unit = inner_type.is_none();
        Ok(Self {
            ident: variant.ident.clone(),
            key: variant
                .key
                .clone()
                .unwrap_or_else(|| variant.ident.to_string()),
            inner_type,
            field_name,
            is_unit,
        })
    }

    fn ignore_pattern(&self) -> proc_macro2::TokenStream {
        let ident = &self.ident;
        if self.is_unit {
            quote! { Self::#ident }
        } else if let Some(field_name) = &self.field_name {
            quote! { Self::#ident { #field_name: _ } }
        } else {
            quote! { Self::#ident(_) }
        }
    }

    fn binding_pattern(&self) -> proc_macro2::TokenStream {
        let ident = &self.ident;
        if self.is_unit {
            quote! { Self::#ident }
        } else if let Some(field_name) = &self.field_name {
            quote! { Self::#ident { #field_name: inner } }
        } else {
            quote! { Self::#ident(inner) }
        }
    }

    fn constructor(&self, value: proc_macro2::TokenStream) -> proc_macro2::TokenStream {
        let ident = &self.ident;
        if self.is_unit {
            quote! { Self::#ident }
        } else if let Some(field_name) = &self.field_name {
            quote! { Self::#ident { #field_name: #value } }
        } else {
            quote! { Self::#ident(#value) }
        }
    }
}

fn runtime_lib_name(pkg: &str) -> Option<&'static str> {
    match pkg {
        "freeoxide-gpui-form" | "gpui-form" => Some("gpui_form"),
        "freeoxide-gpui-form-component" | "gpui-form-component" => Some("gpui_form_component"),
        _ => None,
    }
}

fn crate_tokens(pkg: &str, found_crate: FoundCrate) -> proc_macro2::TokenStream {
    match found_crate {
        FoundCrate::Itself => quote! { crate },
        FoundCrate::Name(found) => {
            let name = match runtime_lib_name(pkg) {
                Some(lib) if found == pkg.replace('-', "_") => lib,
                _ => found.as_str(),
            };
            let ident = format_ident!("{}", name.replace('-', "_"));
            quote! { ::#ident }
        },
    }
}

fn resolve_runtime_crate() -> syn::Result<proc_macro2::TokenStream> {
    let mut resolution_errors = Vec::new();
    for name in [
        "freeoxide-gpui-form",
        "gpui-form",
        "freeoxide-gpui-form-component",
        "gpui-form-component",
    ] {
        match crate_name(name) {
            Ok(found_crate) => return Ok(crate_tokens(name, found_crate)),
            Err(err) => resolution_errors.push(format!("`{name}`: {err}")),
        }
    }

    Err(syn::Error::new(
        proc_macro2::Span::call_site(),
        format!(
            "InfiniteSelect derive could not resolve the runtime crate. Add `freeoxide-gpui-form` (or `gpui-form`) or `freeoxide-gpui-form-component` (or `gpui-form-component`) as a dependency. Resolution errors: {}",
            resolution_errors.join("; "),
        ),
    ))
}

fn tree_field(variant: &VariantArgs) -> syn::Result<(Option<Type>, Option<Ident>)> {
    let fields = variant.fields.fields.as_slice();
    match (&variant.fields.style, fields) {
        (darling::ast::Style::Unit, _) | (_, []) => Ok((None, None)),
        (darling::ast::Style::Tuple, [field]) => Ok((Some(field.ty.clone()), None)),
        (darling::ast::Style::Struct, [field]) => {
            let field_name = field.ident.clone().expect("struct field must have a name");
            Ok((Some(field.ty.clone()), Some(field_name)))
        },
        (darling::ast::Style::Tuple, _) => Err(syn::Error::new_spanned(
            &variant.ident,
            format!(
                "InfiniteSelect only supports single-element tuple variants for tree construction, got {} elements in variant `{}`",
                fields.len(),
                variant.ident
            ),
        )),
        (darling::ast::Style::Struct, _) => Err(syn::Error::new_spanned(
            &variant.ident,
            format!(
                "InfiniteSelect only supports single-field struct variants for tree construction, got {} fields in variant `{}`",
                fields.len(),
                variant.ident
            ),
        )),
    }
}

fn collect_variants(data: &darling::ast::Data<VariantArgs, ()>) -> syn::Result<Vec<VariantInfo>> {
    match data {
        darling::ast::Data::Enum(variants) => variants
            .iter()
            .filter(|variant| !variant.skip)
            .map(VariantInfo::from_args)
            .collect(),
        _ => unreachable!("InfiniteSelect only supports enums"),
    }
}

fn reject_duplicate_keys(variants: &[VariantInfo]) -> syn::Result<()> {
    let mut seen_keys = HashMap::new();
    for variant in variants {
        if let Some(previous_variant) = seen_keys.insert(variant.key.clone(), variant.ident.clone())
        {
            return Err(syn::Error::new_spanned(
                &variant.ident,
                format!(
                    "duplicate infinite-select key {:?} on variants `{}` and `{}`",
                    variant.key, previous_variant, variant.ident
                ),
            ));
        }
    }
    Ok(())
}

fn variant_arms<F>(
    variants: &[VariantInfo],
    leaf_value: proc_macro2::TokenStream,
    mut inner: F,
) -> Vec<proc_macro2::TokenStream>
where
    F: FnMut(&VariantInfo, &Type) -> proc_macro2::TokenStream,
{
    variants
        .iter()
        .map(|variant| match variant.inner_type.as_ref() {
            Some(inner_type) => inner(variant, inner_type),
            None => {
                let pattern = variant.ignore_pattern();
                quote! { #pattern => #leaf_value, }
            },
        })
        .collect()
}

fn identity_methods(variants: &[VariantInfo]) -> proc_macro2::TokenStream {
    let variant_items = variants.iter().map(|variant| {
        let constructor = variant.constructor(quote! { Default::default() });
        quote! { #constructor, }
    });

    let variant_name_arms = variants.iter().map(|variant| {
        let pattern = variant.ignore_pattern();
        let name = variant.ident.to_string();
        quote! { #pattern => #name, }
    });

    let variant_key_arms = variants.iter().map(|variant| {
        let pattern = variant.ignore_pattern();
        let key = &variant.key;
        quote! { #pattern => #key, }
    });

    let variant_label_arms = variants.iter().map(|variant| {
        let pattern = variant.ignore_pattern();
        let label = variant.ident.to_string();
        quote! { #pattern => #label.into(), }
    });

    let has_inner_arms = variant_arms(variants, quote! { false }, |variant, _| {
        let pattern = variant.ignore_pattern();
        quote! { #pattern => true, }
    });

    quote! {
        fn variants() -> Vec<Self> {
            vec![
                #(#variant_items)*
            ]
        }

        fn variant_name(&self) -> &'static str {
            match self {
                #(#variant_name_arms)*
            }
        }

        fn variant_key(&self) -> &'static str {
            match self {
                #(#variant_key_arms)*
            }
        }

        fn variant_label(&self) -> ::gpui::SharedString {
            match self {
                #(#variant_label_arms)*
            }
        }

        fn has_inner(&self) -> bool {
            match self {
                #(#has_inner_arms)*
            }
        }
    }
}

fn child_list_arms(
    variants: &[VariantInfo],
    runtime_crate: &proc_macro2::TokenStream,
    accessor: proc_macro2::TokenStream,
) -> Vec<proc_macro2::TokenStream> {
    variant_arms(variants, quote! { vec![] }, |variant, inner_type| {
        let pattern = variant.ignore_pattern();
        quote! {
            #pattern => {
                <#inner_type as #runtime_crate::infinite_select::InfiniteSelect>::variants()
                    .into_iter()
                    .map(|variant| variant.#accessor())
                    .collect()
            }
        }
    })
}

fn child_list_methods(
    variants: &[VariantInfo],
    runtime_crate: &proc_macro2::TokenStream,
) -> proc_macro2::TokenStream {
    let name_arms = child_list_arms(variants, runtime_crate, quote! { variant_name });
    let key_arms = child_list_arms(variants, runtime_crate, quote! { variant_key });
    let label_arms = child_list_arms(variants, runtime_crate, quote! { variant_label });

    quote! {
        fn child_variant_names(&self) -> Vec<&'static str> {
            match self {
                #(#name_arms)*
            }
        }

        fn child_variant_keys(&self) -> Vec<&'static str> {
            match self {
                #(#key_arms)*
            }
        }

        fn child_variant_labels(&self) -> Vec<::gpui::SharedString> {
            match self {
                #(#label_arms)*
            }
        }
    }
}

fn set_child_by_path_arms(
    variants: &[VariantInfo],
    runtime_crate: &proc_macro2::TokenStream,
    child_lookup: proc_macro2::TokenStream,
    recurse: proc_macro2::TokenStream,
) -> Vec<proc_macro2::TokenStream> {
    variant_arms(variants, quote! { None }, |variant, inner_type| {
        let pattern = variant.ignore_pattern();
        let constructor_child = variant.constructor(quote! { child });
        let constructor_updated = variant.constructor(quote! { updated_child });
        quote! {
            #pattern => {
                if path.is_empty() {
                    return None;
                }
                let children = <#inner_type as #runtime_crate::infinite_select::InfiniteSelect>::variants();
                let child = #child_lookup;
                if path.len() == 1 {
                    Some(#constructor_child)
                } else {
                    let updated_child = child.#recurse(&path[1..])?;
                    Some(#constructor_updated)
                }
            }
        }
    })
}

fn set_child_arms(
    variants: &[VariantInfo],
    runtime_crate: &proc_macro2::TokenStream,
) -> Vec<proc_macro2::TokenStream> {
    variant_arms(variants, quote! { None }, |variant, inner_type| {
        let pattern = variant.ignore_pattern();
        let constructor = variant.constructor(quote! { child.clone() });
        quote! {
            #pattern => {
                let children = <#inner_type as #runtime_crate::infinite_select::InfiniteSelect>::variants();
                children.get(index).map(|child| #constructor)
            }
        }
    })
}

fn set_child_key_arms(
    variants: &[VariantInfo],
    runtime_crate: &proc_macro2::TokenStream,
) -> Vec<proc_macro2::TokenStream> {
    variant_arms(variants, quote! { None }, |variant, inner_type| {
        let pattern = variant.ignore_pattern();
        let constructor = variant.constructor(quote! { child });
        quote! {
            #pattern => {
                let children = <#inner_type as #runtime_crate::infinite_select::InfiniteSelect>::variants();
                children
                    .into_iter()
                    .find(|child| child.variant_key() == key)
                    .map(|child| #constructor)
            }
        }
    })
}

fn set_child_methods(
    variants: &[VariantInfo],
    runtime_crate: &proc_macro2::TokenStream,
) -> proc_macro2::TokenStream {
    let index_arms = set_child_arms(variants, runtime_crate);
    let key_arms = set_child_key_arms(variants, runtime_crate);
    let path_arms = set_child_by_path_arms(
        variants,
        runtime_crate,
        quote! { children.get(path[0])?.clone() },
        quote! { set_child_by_path },
    );
    let key_path_arms = set_child_by_path_arms(
        variants,
        runtime_crate,
        quote! {
            children
                .into_iter()
                .find(|child| child.variant_key() == path[0].as_str())?
        },
        quote! { set_child_by_key_path },
    );

    quote! {
        fn set_child_by_index(&self, index: usize) -> Option<Self> {
            match self {
                #(#index_arms)*
            }
        }

        fn set_child_by_key(&self, key: &str) -> Option<Self> {
            match self {
                #(#key_arms)*
            }
        }

        fn set_child_by_path(&self, path: &[usize]) -> Option<Self> {
            match self {
                #(#path_arms)*
            }
        }

        fn set_child_by_key_path(&self, path: &[String]) -> Option<Self> {
            match self {
                #(#key_path_arms)*
            }
        }
    }
}

fn depth_methods(
    variants: &[VariantInfo],
    runtime_crate: &proc_macro2::TokenStream,
) -> proc_macro2::TokenStream {
    let child_depth_arms = variant_arms(variants, quote! { 0 }, |variant, inner_type| {
        let pattern = variant.ignore_pattern();
        quote! { #pattern => <#inner_type as #runtime_crate::infinite_select::InfiniteSelect>::depth(), }
    });

    let depth_calculation = if variants.iter().all(|variant| variant.is_unit) {
        quote! { 1 }
    } else {
        let depth_checks = variants
            .iter()
            .filter_map(|variant| variant.inner_type.as_ref())
            .map(|inner_type| {
                quote! { <#inner_type as #runtime_crate::infinite_select::InfiniteSelect>::depth() }
            });

        quote! {
            1 + [#(#depth_checks),*].into_iter().max().unwrap_or(0)
        }
    };

    quote! {
        fn child_depth(&self) -> usize {
            match self {
                #(#child_depth_arms)*
            }
        }

        fn depth() -> usize {
            #depth_calculation
        }
    }
}

fn selection_path_arm(
    root_index: usize,
    variant: &VariantInfo,
    runtime_crate: &proc_macro2::TokenStream,
) -> proc_macro2::TokenStream {
    if variant.inner_type.is_none() {
        let pattern = variant.ignore_pattern();
        return quote! {
            #pattern => {
                #runtime_crate::infinite_select::InfiniteSelectPath::with_indices(vec![#root_index])
            }
        };
    }

    let pattern = variant.binding_pattern();
    quote! {
        #pattern => {
            let mut indices = vec![#root_index];
            indices.extend(inner.selection_path().indices().iter().copied());
            #runtime_crate::infinite_select::InfiniteSelectPath::with_indices(indices)
        }
    }
}

fn selection_key_path_arm(
    variant: &VariantInfo,
    runtime_crate: &proc_macro2::TokenStream,
) -> proc_macro2::TokenStream {
    let root_key = &variant.key;
    if variant.inner_type.is_none() {
        let pattern = variant.ignore_pattern();
        return quote! {
            #pattern => {
                #runtime_crate::infinite_select::InfiniteSelectKeyPath::with_keys(vec![#root_key.to_string()])
            }
        };
    }

    let pattern = variant.binding_pattern();
    quote! {
        #pattern => {
            let mut keys = vec![#root_key.to_string()];
            keys.extend(inner.selection_key_path().keys().iter().cloned());
            #runtime_crate::infinite_select::InfiniteSelectKeyPath::with_keys(keys)
        }
    }
}

fn selection_methods(
    variants: &[VariantInfo],
    runtime_crate: &proc_macro2::TokenStream,
) -> proc_macro2::TokenStream {
    let path_arms = variants
        .iter()
        .enumerate()
        .map(|(index, variant)| selection_path_arm(index, variant, runtime_crate));
    let key_path_arms = variants
        .iter()
        .map(|variant| selection_key_path_arm(variant, runtime_crate));

    quote! {
        fn selection_path(&self) -> #runtime_crate::infinite_select::InfiniteSelectPath {
            match self {
                #(#path_arms)*
            }
        }

        fn selection_key_path(&self) -> #runtime_crate::infinite_select::InfiniteSelectKeyPath {
            match self {
                #(#key_path_arms)*
            }
        }
    }
}

fn delegating_arms(
    variants: &[VariantInfo],
    leaf_value: proc_macro2::TokenStream,
    delegated: proc_macro2::TokenStream,
) -> Vec<proc_macro2::TokenStream> {
    variant_arms(variants, leaf_value, |variant, _| {
        let pattern = variant.binding_pattern();
        quote! { #pattern => #delegated, }
    })
}

fn inner_set_child_arms(
    variants: &[VariantInfo],
    setter_call: proc_macro2::TokenStream,
) -> Vec<proc_macro2::TokenStream> {
    variant_arms(variants, quote! { None }, |variant, _| {
        let pattern = variant.binding_pattern();
        let constructor = variant.constructor(quote! { new_inner });
        quote! {
            #pattern => {
                inner.#setter_call.map(|new_inner| #constructor)
            }
        }
    })
}

fn inner_methods(variants: &[VariantInfo]) -> proc_macro2::TokenStream {
    let name_arms = delegating_arms(
        variants,
        quote! { vec![] },
        quote! { inner.child_variant_names() },
    );
    let key_arms = delegating_arms(
        variants,
        quote! { vec![] },
        quote! { inner.child_variant_keys() },
    );
    let label_arms = delegating_arms(
        variants,
        quote! { vec![] },
        quote! { inner.child_variant_labels() },
    );
    let set_index_arms = inner_set_child_arms(variants, quote! { set_child_by_index(index) });
    let set_key_arms = inner_set_child_arms(variants, quote! { set_child_by_key(key) });
    let has_inner_arms = delegating_arms(variants, quote! { false }, quote! { inner.has_inner() });

    quote! {
        fn inner_child_variant_names(&self) -> Vec<&'static str> {
            match self {
                #(#name_arms)*
            }
        }

        fn inner_child_variant_keys(&self) -> Vec<&'static str> {
            match self {
                #(#key_arms)*
            }
        }

        fn inner_child_variant_labels(&self) -> Vec<::gpui::SharedString> {
            match self {
                #(#label_arms)*
            }
        }

        fn inner_set_child_by_index(&self, index: usize) -> Option<Self> {
            match self {
                #(#set_index_arms)*
            }
        }

        fn inner_set_child_by_key(&self, key: &str) -> Option<Self> {
            match self {
                #(#set_key_arms)*
            }
        }

        fn inner_has_inner(&self) -> bool {
            match self {
                #(#has_inner_arms)*
            }
        }
    }
}

fn label_methods(enum_ident: &Ident, variants: &[VariantInfo]) -> proc_macro2::TokenStream {
    let inner_label_arms = delegating_arms(
        variants,
        quote! { None },
        quote! { inner.child_label_at_depth(depth) },
    );
    let inner_description_arms = delegating_arms(
        variants,
        quote! { None },
        quote! { inner.child_description_at_depth(depth) },
    );
    let immediate_label_arms = delegating_arms(
        variants,
        quote! { None },
        quote! { Some(inner.type_label()) },
    );
    let immediate_description_arms = delegating_arms(
        variants,
        quote! { None },
        quote! { Some(inner.type_description()) },
    );

    quote! {
        fn type_label(&self) -> ::gpui::SharedString {
            stringify!(#enum_ident).into()
        }

        fn type_description(&self) -> ::gpui::SharedString {
            stringify!(#enum_ident).into()
        }

        fn inner_child_label_at_depth(&self, depth: usize) -> Option<::gpui::SharedString> {
            match self {
                #(#inner_label_arms)*
            }
        }

        fn inner_child_description_at_depth(&self, depth: usize) -> Option<::gpui::SharedString> {
            match self {
                #(#inner_description_arms)*
            }
        }

        fn child_label_at_depth(&self, depth: usize) -> Option<::gpui::SharedString> {
            if depth == 0 {
                match self {
                    #(#immediate_label_arms)*
                }
            } else {
                self.inner_child_label_at_depth(depth - 1)
            }
        }

        fn child_description_at_depth(&self, depth: usize) -> Option<::gpui::SharedString> {
            if depth == 0 {
                match self {
                    #(#immediate_description_arms)*
                }
            } else {
                self.inner_child_description_at_depth(depth - 1)
            }
        }
    }
}

fn expand(args: &InfiniteSelectArgs) -> syn::Result<proc_macro2::TokenStream> {
    let enum_ident = &args.ident;
    let runtime_crate = resolve_runtime_crate()?;
    let variants = collect_variants(&args.data)?;
    reject_duplicate_keys(&variants)?;

    let identity = identity_methods(&variants);
    let child_lists = child_list_methods(&variants, &runtime_crate);
    let child_setters = set_child_methods(&variants, &runtime_crate);
    let depths = depth_methods(&variants, &runtime_crate);
    let selections = selection_methods(&variants, &runtime_crate);
    let inner = inner_methods(&variants);
    let labels = label_methods(enum_ident, &variants);

    Ok(quote! {
        impl #runtime_crate::infinite_select::InfiniteSelect for #enum_ident {
            #identity
            #child_lists
            #child_setters
            #depths
            #selections
            #inner
            #labels
        }
    })
}

pub fn from(input: TokenStream) -> TokenStream {
    let input = syn::parse_macro_input!(input as DeriveInput);

    let args = match InfiniteSelectArgs::from_derive_input(&input) {
        Ok(args) => args,
        Err(err) => return err.write_errors().into(),
    };

    match expand(&args) {
        Ok(expanded) => expanded.into(),
        Err(err) => err.to_compile_error().into(),
    }
}

#[cfg(test)]
mod tests {
    use super::VariantArgs;
    use darling::FromVariant as _;

    #[test]
    fn variant_args_parse_custom_key() {
        let variant: syn::Variant = syn::parse_quote!(
            #[tuple_enum(key = "docs/reference")]
            Docs
        );

        let args = VariantArgs::from_variant(&variant).expect("variant attrs should parse");

        assert_eq!(args.key.as_deref(), Some("docs/reference"));
    }
}

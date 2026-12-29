use gpui_form_codegen::components::Components;
use proc_macro2::TokenStream;
use quote::{ToTokens as _, format_ident, quote};
use std::collections::HashMap;

use crate::derives::gpui_form::structs::{ComponentField, LayoutWidthMeta};
use crate::derives::gpui_form::utils::{
    canonical_token_string, canonical_type_string, extract_option_inner_type,
};

pub(super) struct FieldVariants<'a> {
    pub(super) wrap_in_option: &'a HashMap<String, bool>,
    pub(super) koruma_validations: &'a HashMap<String, Vec<String>>,
    pub(super) fields_requiring_required: &'a [String],
    pub(super) enable_koruma: bool,
}

impl FieldVariants<'_> {
    pub(super) fn tokens_for(&self, field: &ComponentField) -> Option<TokenStream> {
        if field.skip() {
            return None;
        }
        let component_def = field.component.as_ref()?;
        let field_name_str = field
            .ident
            .as_ref()
            .expect("Field should have an ident if not skipped and has component")
            .to_string();
        let (is_optional, original_inner_type) = extract_option_inner_type(&field.ty);
        let base_type = field
            .r#type
            .as_ref()
            .map(|ty| extract_option_inner_type(&ty.0).1)
            .unwrap_or_else(|| original_inner_type.clone());
        let wraps_in_option = self
            .wrap_in_option
            .get(&field_name_str)
            .copied()
            .unwrap_or(false);

        let field_type_str = canonical_type_string(&base_type);
        let source_value_type_str = canonical_type_string(&original_inner_type);
        let behaviour_tokens = component_def.behaviour_tokens(&base_type);
        let validation_literals = self.validation_literals(&field_name_str);
        let default_expr_tokens = field.default.as_ref().map(|expr| {
            let expr_str = canonical_token_string(expr.0.to_token_stream());
            quote! { .with_default(#expr_str) }
        });
        let custom_tokens = custom_component_setters(component_def);
        let from_expr_tokens = option_expr_string_tokens(&field.from);
        let into_expr_tokens = option_expr_string_tokens(&field.into);
        let layout_tokens = layout_tokens(field);
        let dependency_tokens = dependency_setters(field);

        Some(quote! {
            ::gpui_form::schema::registry::FieldVariant::new(
                #field_name_str,
                #field_type_str,
                #is_optional,
                #behaviour_tokens
            )
            .with_source_value_type(#source_value_type_str)
            .with_wraps_in_option(#wraps_in_option)
            .with_conversions(#from_expr_tokens, #into_expr_tokens)
            .with_validations(&[
                #( #validation_literals ),*
            ])
            #default_expr_tokens
            #custom_tokens
            #layout_tokens
            #dependency_tokens
        })
    }

    fn validation_literals(&self, field_name_str: &String) -> Vec<syn::LitStr> {
        let mut validation_rules = self
            .koruma_validations
            .get(field_name_str)
            .cloned()
            .unwrap_or_default();

        if self.enable_koruma
            && self.fields_requiring_required.contains(field_name_str)
            && !validation_rules.contains(&"RequiredValidation".to_string())
        {
            validation_rules.insert(0, "RequiredValidation".to_string());
        }

        validation_rules
            .iter()
            .map(|v| syn::LitStr::new(v, proc_macro2::Span::call_site()))
            .collect()
    }
}

fn custom_component_setters(component_def: &Components) -> TokenStream {
    let custom_component_tokens = component_def.custom_component_tokens();
    let custom_shape_tokens = component_def.custom_shape_tokens();
    let custom_value_binding_tokens = component_def.custom_value_binding_tokens();
    quote! {
        #custom_component_tokens
        #custom_shape_tokens
        #custom_value_binding_tokens
    }
}

fn dependency_setters(field: &ComponentField) -> TokenStream {
    let async_validator_tokens = field.validate.as_ref().map(|async_validate| {
        let path_str = canonical_token_string(async_validate.async_fn.0.to_token_stream());
        quote! { .with_async_validator(Some(#path_str)) }
    });
    let depends_on_tokens = field.depends_on.as_ref().map(|sibling| {
        let sibling_str = sibling.0.to_string();
        quote! { .with_depends_on(Some(#sibling_str)) }
    });
    let required_if_tokens = field.required_if.as_ref().map(|sibling| {
        let sibling_str = sibling.0.to_string();
        quote! { .with_required_if(Some(#sibling_str)) }
    });
    quote! {
        #async_validator_tokens
        #depends_on_tokens
        #required_if_tokens
    }
}

fn layout_tokens(field: &ComponentField) -> TokenStream {
    let layout_section = field
        .section
        .as_deref()
        .map(|v| quote! { .with_section(Some(#v)) });
    let layout_label = field
        .label
        .as_deref()
        .map(|v| quote! { .with_label(Some(#v)) });
    let layout_description = field
        .description
        .as_deref()
        .map(|v| quote! { .with_description(Some(#v)) });
    let layout_placeholder = field
        .placeholder
        .as_deref()
        .map(|v| quote! { .with_placeholder(Some(#v)) });
    let layout_step = field
        .step
        .as_deref()
        .map(|v| quote! { .with_step(Some(#v)) });
    let layout_disabled = field.disabled.then(|| quote! { .with_disabled(true) });
    let layout_collapsible = field
        .collapsible
        .then(|| quote! { .with_collapsible(true) });
    let layout_columns = field.columns.map(|n| quote! { .with_columns(Some(#n)) });
    let layout_width = layout_width_tokens(field.width);
    quote! {
        .with_layout(
            ::gpui_form::schema::layout::FieldLayout::new()
                #layout_section
                #layout_label
                #layout_description
                #layout_placeholder
                #layout_step
                #layout_disabled
                #layout_collapsible
                #layout_columns
                .with_width(#layout_width)
        )
    }
}

fn layout_width_tokens(width: Option<LayoutWidthMeta>) -> TokenStream {
    match width.unwrap_or_default() {
        LayoutWidthMeta::Full => quote! { ::gpui_form::schema::layout::LayoutWidth::Full },
        LayoutWidthMeta::Half => quote! { ::gpui_form::schema::layout::LayoutWidth::Half },
        LayoutWidthMeta::Third => quote! { ::gpui_form::schema::layout::LayoutWidth::Third },
    }
}

fn option_expr_string_tokens(expr: &Option<syn::Expr>) -> TokenStream {
    let Some(expr) = expr else {
        return quote! { None };
    };
    let expr_str = canonical_token_string(expr.to_token_stream());
    quote! { Some(#expr_str) }
}

pub(super) fn shape_construction(
    struct_name: &syn::Ident,
    field_variants: &[TokenStream],
    enable_koruma: bool,
    has_skipped_fields: bool,
) -> TokenStream {
    quote! {
        ::gpui_form::schema::registry::GpuiFormShape::new(
            stringify!(#struct_name),
            &[
                #(#field_variants),*
            ],
            file!(),
            #enable_koruma
        ).with_skipped_fields(#has_skipped_fields)
    }
}

pub(super) fn shape_submission(struct_name: &syn::Ident, generate_shape: bool) -> TokenStream {
    if !generate_shape {
        return quote! {};
    }
    let schema_ident = format_ident!("{}FormSchema", struct_name);
    quote! {
        ::gpui_form::schema::registry::inventory::submit! {
            #schema_ident::SHAPE
        }
    }
}

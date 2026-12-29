use gpui_form_codegen::components::{Components, ListItemSpec};
use koruma_derive_core::{FieldInfo as KorumaFieldInfo, ValidationInfo};
use quote::{ToTokens as _, format_ident};
use std::collections::HashMap;

use crate::derives::gpui_form::structs::{
    ComponentField, FieldComposition, FieldOptionality, PhoneCountryRule,
};
use crate::derives::gpui_form::utils::{
    extract_option_inner_type, extract_vec_inner_type, nested_form_holder_type,
};
use crate::derives::gpui_form::value_holder::parse_field_default;

pub(super) struct FieldAnalyzer<'a> {
    pub(super) struct_name: &'a syn::Ident,
    pub(super) parsed_koruma_fields: &'a HashMap<String, KorumaFieldInfo>,
    pub(super) wrap_in_option: &'a HashMap<String, bool>,
}

impl FieldAnalyzer<'_> {
    pub(super) fn analyze(
        &self,
        field: &ComponentField,
        errors: &mut Vec<syn::Error>,
    ) -> FieldOptionality {
        let field_name = field.ident.clone().unwrap();
        let field_name_str = field_name.to_string();
        let (was_optional, inner_type) = extract_option_inner_type(&field.ty);
        let wrap_in_option = !field.skip()
            && field.component.is_some()
            && self
                .wrap_in_option
                .get(&field_name_str)
                .copied()
                .unwrap_or(false);
        let validation = self
            .parsed_koruma_fields
            .get(&field_name_str)
            .map(|info| info.validation.clone())
            .unwrap_or_default();
        let default_expr = parse_field_default(field);

        check_field_attributes(field, &field_name, errors);
        let composition =
            field_composition(field, &field_name_str, &inner_type).unwrap_or_else(|error| {
                errors.push(error);
                FieldComposition::Flat
            });
        let phone_country = self.phone_country_rule(field);
        check_nested_validation_conflict(
            field,
            &field_name,
            &validation,
            phone_country.is_some(),
            errors,
        );

        FieldOptionality {
            field_name,
            original_type: field.ty.clone(),
            inner_type,
            was_optional,
            wrap_in_option,
            validation,
            default_expr,
            override_type: field.r#type.as_ref().map(|ty| ty.0.clone()),
            into_expr: field.into.clone(),
            from_expr: field.from.clone(),
            skip: field.skip(),
            composition,
            depends_on: field.depends_on.as_ref().map(|sibling| sibling.0.clone()),
            required_if: None,
            serde: field.serde.clone(),
            phone_country,
        }
    }

    fn phone_country_rule(&self, field: &ComponentField) -> Option<PhoneCountryRule> {
        let Some(Components::PhoneInput(opts)) = &field.component else {
            return None;
        };
        if field.skip() {
            return None;
        }
        let validator = format_ident!("{}FormPhoneCountryValidation", self.struct_name);
        if let Some(sibling) = &opts.country {
            return Some(PhoneCountryRule::Sibling {
                validator,
                field: sibling.clone(),
                sibling_wrapped: false,
            });
        }
        if let Some(region) = &opts.region {
            return Some(PhoneCountryRule::StaticRegion {
                validator,
                region: region.clone(),
            });
        }
        Some(PhoneCountryRule::Global { validator })
    }
}

fn check_field_attributes(
    field: &ComponentField,
    field_name: &syn::Ident,
    errors: &mut Vec<syn::Error>,
) {
    let field_name_str = field_name.to_string();

    if field.component.is_none() && (field.depends_on.is_some() || field.required_if.is_some()) {
        errors.push(syn::Error::new_spanned(
            &field.ty,
            format!(
                "field `{field_name_str}`: `depends_on`/`required_if` require a \
                 `component(...)` attribute on the same field"
            ),
        ));
    }

    if field.columns == Some(0) {
        errors.push(syn::Error::new_spanned(
            field_name,
            format!("field `{field_name_str}`: columns must be at least 1"),
        ));
    }

    if field.serde.is_some() && field.skip() {
        errors.push(syn::Error::new_spanned(
            &field.ty,
            "#[gpui_form(serde(...))] cannot be used on a skip field because skipped fields are not emitted on the generated value holder",
        ));
    } else if field.serde.is_some() && field.component.is_none() {
        errors.push(syn::Error::new_spanned(
            &field.ty,
            format!(
                "field `{field_name_str}`: `serde(...)` requires a \
                 `component(...)` attribute on the same field"
            ),
        ));
    }
}

fn field_composition(
    field: &ComponentField,
    field_name_str: &str,
    inner_type: &syn::Type,
) -> syn::Result<FieldComposition> {
    if field.is_nested() {
        let holder = nested_form_holder_type(inner_type).ok_or_else(|| {
            syn::Error::new_spanned(
                &field.ty,
                format!(
                    "`component(nested)` on field `{field_name_str}` requires a named \
                     struct type; found a non-path type"
                ),
            )
        })?;
        return Ok(FieldComposition::Nested { holder });
    }
    if !field.is_list() {
        return Ok(FieldComposition::Flat);
    }
    let Some(item) = extract_vec_inner_type(inner_type) else {
        return Err(syn::Error::new_spanned(
            &field.ty,
            format!(
                "`component(list(...))` on field `{field_name_str}` requires the \
                 field type to be Vec<T> (or Option<Vec<T>>)"
            ),
        ));
    };
    list_composition(field, field_name_str, item)
}

fn list_composition(
    field: &ComponentField,
    field_name_str: &str,
    item: syn::Type,
) -> syn::Result<FieldComposition> {
    let is_nested_item = matches!(&field.component, Some(Components::List(opts)) if opts.item == ListItemSpec::Nested);
    if !is_nested_item {
        return Ok(FieldComposition::List {
            holder_item: item.clone(),
            item: Box::new(item),
            is_nested: false,
        });
    }
    if !is_plain_named_type(&item) {
        return Err(syn::Error::new_spanned(
            &field.ty,
            format!(
                "`component(list(item = nested))` on field `{field_name_str}` requires a plain named struct item type (e.g. Vec<Contact> or Vec<domain::Contact>); found `{}` — Vec<Option<T>> and generic item types are not supported",
                item.to_token_stream()
            ),
        ));
    }
    let Some(holder_item) = nested_form_holder_type(&item) else {
        return Err(syn::Error::new_spanned(
            &field.ty,
            format!(
                "`component(list(item = nested))` on field `{field_name_str}` requires a named struct item type; found a non-path type"
            ),
        ));
    };
    Ok(FieldComposition::List {
        item: Box::new(item),
        holder_item,
        is_nested: true,
    })
}

fn is_plain_named_type(item: &syn::Type) -> bool {
    let syn::Type::Path(type_path) = item else {
        return false;
    };
    type_path.path.segments.last().is_some_and(|segment| {
        segment.ident != "Option" && matches!(segment.arguments, syn::PathArguments::None)
    })
}

fn check_nested_validation_conflict(
    field: &ComponentField,
    field_name: &syn::Ident,
    validation: &ValidationInfo,
    has_phone_rule: bool,
    errors: &mut Vec<syn::Error>,
) {
    if !validation.is_nested || (field.required_if.is_none() && !has_phone_rule) {
        return;
    }
    let validator_name = if field.required_if.is_some() {
        "required_if"
    } else {
        "phone_input"
    };
    errors.push(syn::Error::new_spanned(
        field_name,
        format!(
            "`#[koruma(nested)]` on field `{field_name}` cannot be combined with `{validator_name}` on the same field because koruma prohibits mixing `#[koruma(nested)]` with field validators"
        ),
    ));
}

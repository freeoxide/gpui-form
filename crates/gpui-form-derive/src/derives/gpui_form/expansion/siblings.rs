use quote::{ToTokens as _, format_ident};
use std::collections::HashMap;

use crate::derives::gpui_form::structs::{
    FieldOptionality, PhoneCountryRule, RequiredIfCondition, RequiredIfRule,
};
use crate::derives::gpui_form::value_holder::{form_base_type, should_wrap};

pub(super) fn resolve_sibling_references(
    struct_name: &syn::Ident,
    fields: &mut [FieldOptionality],
    required_if_targets: &[Option<syn::Ident>],
    errors: &mut Vec<syn::Error>,
) {
    let field_indexes: HashMap<String, usize> = fields
        .iter()
        .enumerate()
        .filter(|(_, field)| !field.skip)
        .map(|(index, field)| (field.field_name.to_string(), index))
        .collect();

    for index in 0..fields.len() {
        if let Some(depends_on) = &fields[index].depends_on
            && let Err(error) = check_depends_on(depends_on, fields, index, &field_indexes)
        {
            errors.push(error);
        }

        let Some(sibling) = required_if_targets[index].clone() else {
            continue;
        };
        match required_if_condition(&sibling, fields, index, &field_indexes) {
            Ok(condition) => {
                fields[index].required_if = Some(RequiredIfRule {
                    sibling,
                    validator: format_ident!("{}FormRequiredIfValidation", struct_name),
                    condition,
                });
            },
            Err(error) => errors.push(error),
        }
    }

    for index in 0..fields.len() {
        if let Err(error) = resolve_phone_country_sibling(fields, index, &field_indexes) {
            errors.push(error);
        }
    }
}

fn check_depends_on(
    depends_on: &syn::Ident,
    fields: &[FieldOptionality],
    index: usize,
    field_indexes: &HashMap<String, usize>,
) -> syn::Result<()> {
    let field_name = fields[index].field_name.to_string();
    let depends_on_str = depends_on.to_string();
    match field_indexes.get(&depends_on_str) {
        Some(&sibling_index) if sibling_index == index => Err(syn::Error::new_spanned(
            depends_on,
            format!(
                "`depends_on = {depends_on_str}` on field `{field_name}` must \
                 name a different field"
            ),
        )),
        None => Err(syn::Error::new_spanned(
            depends_on,
            format!(
                "`depends_on = {depends_on_str}` on field `{field_name}` must \
                 name a non-skipped field of this struct"
            ),
        )),
        Some(_) => Ok(()),
    }
}

fn required_if_condition(
    sibling: &syn::Ident,
    fields: &[FieldOptionality],
    index: usize,
    field_indexes: &HashMap<String, usize>,
) -> syn::Result<RequiredIfCondition> {
    let target = &fields[index];
    let field_name = target.field_name.to_string();
    let sibling_str = sibling.to_string();
    let Some(&sibling_index) = field_indexes.get(&sibling_str) else {
        return Err(syn::Error::new_spanned(
            sibling,
            format!(
                "`required_if = {sibling_str}` on field `{field_name}` must name a \
                 non-skipped field of this struct"
            ),
        ));
    };
    if sibling_index == index {
        return Err(syn::Error::new_spanned(
            sibling,
            format!(
                "`required_if = {sibling_str}` on field `{field_name}` must name a \
                 different field"
            ),
        ));
    }

    let target_option_wrapped = target.was_optional || target.wrap_in_option;
    if !target.composition.is_flat() || !target_option_wrapped {
        return Err(syn::Error::new_spanned(
            sibling,
            format!(
                "`required_if` on field `{field_name}` requires a flat field whose \
                 holder stores `Option<T>` (an `Option<T>` source field, or a \
                 component that wraps in Option)"
            ),
        ));
    }

    controller_condition(sibling, &fields[sibling_index])
}

fn controller_condition(
    sibling: &syn::Ident,
    controller: &FieldOptionality,
) -> syn::Result<RequiredIfCondition> {
    let sibling_str = sibling.to_string();
    if !controller.composition.is_flat() {
        return Err(syn::Error::new_spanned(
            sibling,
            format!(
                "`required_if = {sibling_str}` sibling must be a flat bool or \
                 Option field; composed (nested/list) fields cannot control \
                 conditional requiredness in v1"
            ),
        ));
    }
    let controller_base = form_base_type(controller);
    let controller_is_bool = matches!(&controller_base, syn::Type::Path(type_path)
        if type_path.path.is_ident("bool"));
    match (should_wrap(controller), controller_is_bool) {
        (true, true) => Ok(RequiredIfCondition::SomeTrue),
        (true, false) => Ok(RequiredIfCondition::IsSome),
        (false, true) => Ok(RequiredIfCondition::Bool),
        (false, false) => Err(syn::Error::new_spanned(
            sibling,
            format!(
                "`required_if = {sibling_str}` sibling must hold a bool or Option \
                 value in the holder (found `{}`)",
                controller_base.to_token_stream()
            ),
        )),
    }
}

fn resolve_phone_country_sibling(
    fields: &mut [FieldOptionality],
    index: usize,
    field_indexes: &HashMap<String, usize>,
) -> syn::Result<()> {
    let sibling = match &fields[index].phone_country {
        Some(PhoneCountryRule::Sibling { field, .. }) => field.clone(),
        _ => return Ok(()),
    };
    let field_name = fields[index].field_name.to_string();
    let sibling_str = sibling.to_string();
    let sibling_index = match field_indexes.get(&sibling_str) {
        Some(&sibling_index) if sibling_index == index => {
            return Err(syn::Error::new_spanned(
                &sibling,
                format!(
                    "`phone_input(country = {sibling_str})` on field `{field_name}` must name a different field"
                ),
            ));
        },
        None => {
            return Err(syn::Error::new_spanned(
                &sibling,
                format!(
                    "`phone_input(country = {sibling_str})` on field `{field_name}` must name a non-skipped field of this struct"
                ),
            ));
        },
        Some(&sibling_index) => sibling_index,
    };

    let controller = &fields[sibling_index];
    if !controller.composition.is_flat() {
        return Err(syn::Error::new_spanned(
            &sibling,
            format!(
                "`phone_input(country = {sibling_str})` sibling must be a flat field; composed (nested/list) fields cannot be a phone country sibling"
            ),
        ));
    }
    let wrapped = should_wrap(controller);
    if let Some(PhoneCountryRule::Sibling {
        sibling_wrapped, ..
    }) = &mut fields[index].phone_country
    {
        *sibling_wrapped = wrapped;
    }
    Ok(())
}

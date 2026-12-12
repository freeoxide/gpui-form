use gpui_form_schema::registry::{FieldVariant, GpuiFormShape};
use proc_macro2::TokenStream;
use quote::{format_ident, quote};

use crate::imports::ImportItem;

use super::{
    FieldCodeGenerator, GeneratedSubscription, ResolvedField, dependent_reset_statements,
    generate_entity_creation, generate_entity_field_initializer, generate_entity_focus,
    render_component_entity_field,
};

/// Date-picker prototyping generator. State creation goes through the
/// derive-generated `<Name>FormComponents::<field>` constructor
/// ([`generate_entity_creation`]), which is where `gpui-form-codegen`
/// applies the compile-time `min_date`/`max_date` bounds from
/// `date_picker(min = ..., max = ...)` as
/// `DatePickerState::new(window, cx).min_date(civil_date(..)).max_date(..)`
/// chains — so the scaffold never constructs `DatePickerState::new`
/// directly and never loses the bounds. The initial holder value is synced
/// into the state after subscription via `set_date` (see
/// `generate_post_subscription_initialization`).
pub struct DatePickerCodeGenerator;

const IMPORTS: &[ImportItem] = &[
    ImportItem::path("::gpui_form::runtime::date_picker::DatePicker"),
    ImportItem::path("::gpui_form::runtime::date_picker::DatePickerEvent"),
    ImportItem::path("::gpui_form::runtime::date_picker::DatePickerState"),
];

fn value_assign(field: &ResolvedField<'_>, field_name_ident: &syn::Ident) -> TokenStream {
    if field.optional() {
        quote! {
            self.current_data.#field_name_ident =
                date.and_then(::gpui_form::runtime::date_picker::parse_form_date);
        }
    } else {
        quote! {
            self.current_data.#field_name_ident = date
                .and_then(::gpui_form::runtime::date_picker::parse_form_date)
                .unwrap_or_default();
        }
    }
}

impl FieldCodeGenerator for DatePickerCodeGenerator {
    fn generate_imports(&self, _field: &FieldVariant) -> Vec<ImportItem> {
        IMPORTS.to_vec()
    }

    fn generate_cx_new_call(
        &self,
        field: &ResolvedField<'_>,
        component: &GpuiFormShape,
    ) -> Option<TokenStream> {
        Some(generate_entity_creation(field, component))
    }

    fn generate_field_initializers(
        &self,
        field: &ResolvedField<'_>,
        _component: &GpuiFormShape,
    ) -> Option<TokenStream> {
        Some(generate_entity_field_initializer(field))
    }

    fn generate_post_subscription_initialization(
        &self,
        field: &ResolvedField<'_>,
        _component: &GpuiFormShape,
    ) -> Option<TokenStream> {
        let field_var_name_ident = field.field_ident_with_behaviour();
        let field_name_ident = field.field_ident();

        // Sync the initial/default holder date into the picker state, the
        // same way the other interactive generators seed their widgets in
        // `new()` (and therefore also on the `replace_current_data` path,
        // which rebuilds via `new_with_current_data`). The holder value is
        // rendered with Display and parsed back as a civil date;
        // `set_date` takes `impl Into<Option<JiffDate>>`, so the parsed
        // `Option<_>` infers the date type without naming it. Unparseable
        // values seed `None` (empty picker) rather than failing.
        if field.value_holder_wraps_in_option() {
            Some(quote! {
                if let Some(value) = current_data.#field_name_ident.as_ref() {
                    #field_var_name_ident.update(cx, |state, cx| {
                        state.set_date(value.to_string().parse().ok(), window, cx);
                    });
                }
            })
        } else {
            Some(quote! {
                #field_var_name_ident.update(cx, |state, cx| {
                    state.set_date(
                        current_data.#field_name_ident.to_string().parse().ok(),
                        window,
                        cx,
                    );
                });
            })
        }
    }

    fn generate_render_child(
        &self,
        field: &ResolvedField<'_>,
        component: &GpuiFormShape,
    ) -> TokenStream {
        render_component_entity_field(field, component)
    }

    fn generate_focusable_cycle(
        &self,
        field: &ResolvedField<'_>,
        _component: &GpuiFormShape,
    ) -> Option<TokenStream> {
        Some(generate_entity_focus(field))
    }

    fn generate_subscription(
        &self,
        field: &ResolvedField<'_>,
        component: &GpuiFormShape,
    ) -> Option<GeneratedSubscription> {
        let field_var_name_ident = field.field_ident_with_behaviour();
        let event_handler_fn_name_ident = field.event_handler_ident("date_picker_event");

        let calls = vec![
            quote! { cx.subscribe_in(&#field_var_name_ident, window, Self::#event_handler_fn_name_ident) },
        ];

        let field_name_ident = field.field_ident();

        let value_assign = value_assign(field, field_name_ident);
        let dependent_resets = dependent_reset_statements(field, component, &format_ident!("self"));

        let handler = quote! {
            fn #event_handler_fn_name_ident(
                &mut self,
                _this: &Entity<DatePickerState>,
                event: &DatePickerEvent,
                _: &mut Window,
                _: &mut Context<Self>,
            ) {
                match event {
                    DatePickerEvent::Change(date) => {
                        #value_assign
                        #dependent_resets
                    }
                }
            }
        };

        Some(GeneratedSubscription {
            calls,
            handlers: vec![handler],
        })
    }
}

#[cfg(test)]
mod tests {
    use super::DatePickerCodeGenerator;
    use crate::implementations::{FieldCodeGenerator as _, ResolvedField};
    use gpui_form_schema::{
        components::{ComponentsBehaviour, DatePickerBehaviour},
        registry::{FieldVariant, GpuiFormShape},
    };

    fn compact(input: &str) -> String {
        input.chars().filter(|c| !c.is_whitespace()).collect()
    }

    const BOUNDED: DatePickerBehaviour = DatePickerBehaviour {
        min: Some("2024-01-01"),
        max: Some("2024-12-31"),
    };

    #[test]
    fn date_picker_state_is_created_via_form_components_so_bounds_apply() {
        const FIELDS: [FieldVariant; 1] = [FieldVariant::new(
            "birth_date",
            "chrono::NaiveDate",
            true,
            ComponentsBehaviour::DatePicker(BOUNDED),
        )];
        const SHAPE: GpuiFormShape =
            GpuiFormShape::new("User", &FIELDS, "examples/some-lib/src/demo.rs", false);

        let generator = DatePickerCodeGenerator;
        let field = ResolvedField::new(&FIELDS[0]).expect("field metadata should parse");
        let created = compact(
            &generator
                .generate_cx_new_call(&field, &SHAPE)
                .expect("date picker fields should generate cx.new initialization")
                .to_string(),
        );

        assert!(
            created.contains("letbirth_date_date_picker=cx.new(|cx|UserFormComponents::birth_date_date_picker(window,cx));"),
            "creation must go through the FormComponents constructor that carries the min/max bounds: {created}"
        );
        assert!(
            !created.contains("DatePickerState::new"),
            "the scaffold must not construct DatePickerState directly (bounds would be lost): {created}"
        );
    }

    #[test]
    fn date_picker_post_subscription_init_syncs_optional_holder_date_via_set_date() {
        const FIELDS: [FieldVariant; 1] = [FieldVariant::new(
            "birth_date",
            "chrono::NaiveDate",
            true,
            ComponentsBehaviour::DatePicker(BOUNDED),
        )];
        const SHAPE: GpuiFormShape =
            GpuiFormShape::new("User", &FIELDS, "examples/some-lib/src/demo.rs", false);

        let generator = DatePickerCodeGenerator;
        let field = ResolvedField::new(&FIELDS[0]).expect("field metadata should parse");
        let init = compact(
            &generator
                .generate_post_subscription_initialization(&field, &SHAPE)
                .expect("date picker fields should seed their state from current_data")
                .to_string(),
        );

        assert!(
            init.contains("ifletSome(value)=current_data.birth_date.as_ref()"),
            "optional holder dates seed only when present: {init}"
        );
        assert!(
            init.contains(
                "birth_date_date_picker.update(cx,|state,cx|{state.set_date(value.to_string().parse().ok(),window,cx);});"
            ),
            "the initial date must sync into DatePickerState via set_date: {init}"
        );
    }

    #[test]
    fn date_picker_post_subscription_init_syncs_plain_holder_date_via_set_date() {
        const FIELDS: [FieldVariant; 1] = [FieldVariant::new(
            "due_date",
            "chrono::NaiveDate",
            false,
            ComponentsBehaviour::DatePicker(DatePickerBehaviour {
                min: None,
                max: None,
            }),
        )];
        const SHAPE: GpuiFormShape =
            GpuiFormShape::new("Task", &FIELDS, "examples/some-lib/src/demo.rs", false);

        let generator = DatePickerCodeGenerator;
        let field = ResolvedField::new(&FIELDS[0]).expect("field metadata should parse");
        let init = compact(
            &generator
                .generate_post_subscription_initialization(&field, &SHAPE)
                .expect("date picker fields should seed their state from current_data")
                .to_string(),
        );

        assert!(
            init.contains(
                "due_date_date_picker.update(cx,|state,cx|{state.set_date(current_data.due_date.to_string().parse().ok(),window,cx,);});"
            ),
            "a non-optional holder date must sync into DatePickerState via set_date: {init}"
        );
    }
}

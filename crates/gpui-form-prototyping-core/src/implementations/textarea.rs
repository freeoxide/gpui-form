use gpui_form_schema::registry::{FieldVariant, GpuiFormShape};
use proc_macro2::TokenStream;
use quote::{format_ident, quote};

use crate::imports::ImportItem;

use super::{
    FieldCodeGenerator, GeneratedSubscription, ResolvedField, dependent_reset_statements,
    generate_entity_creation, generate_entity_field_initializer, generate_entity_focus,
    generate_text_value_prefill, render_component_entity_field,
};

pub struct TextareaCodeGenerator;

const IMPORTS: &[ImportItem] = &[
    ImportItem::path("::gpui_kit::component::input::InputEvent"),
    ImportItem::path("::gpui_kit::component::input::Textarea"),
    ImportItem::path("::gpui_kit::component::input::TextareaState"),
];

impl FieldCodeGenerator for TextareaCodeGenerator {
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

    fn generate_post_subscription_initialization(
        &self,
        field: &ResolvedField<'_>,
        _component: &GpuiFormShape,
    ) -> Option<TokenStream> {
        Some(generate_text_value_prefill(field))
    }

    fn generate_field_initializers(
        &self,
        field: &ResolvedField<'_>,
        _component: &GpuiFormShape,
    ) -> Option<TokenStream> {
        Some(generate_entity_field_initializer(field))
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
        let event_handler_fn_name_ident = field.event_handler_ident("textarea_event");

        let calls = vec![
            quote! { cx.subscribe_in(&#field_var_name_ident, window, Self::#event_handler_fn_name_ident) },
        ];

        let field_name_ident = field.field_ident();
        let field_type_path = field.value_type();
        let dependent_resets = dependent_reset_statements(field, component, &format_ident!("self"));

        let update_current_data = if field.value_holder_wraps_in_option() {
            quote! {
                self.current_data.#field_name_ident = if text.is_empty() {
                    None
                } else {
                    text.parse::<#field_type_path>().ok()
                };
                #dependent_resets
            }
        } else {
            quote! {
                if let Ok(value) = text.parse::<#field_type_path>() {
                    self.current_data.#field_name_ident = value;
                }
                #dependent_resets
            }
        };

        let handler = quote! {
            fn #event_handler_fn_name_ident(
                &mut self,
                state: &Entity<TextareaState>,
                event: &InputEvent,
                _window: &mut Window,
                _cx: &mut Context<Self>,
            ) {
                match event {
                    InputEvent::Change => {
                        let text = state.read(_cx).value();
                        #update_current_data
                    }
                    InputEvent::PressEnter { .. } | InputEvent::Focus | InputEvent::Blur => {}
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
    use super::TextareaCodeGenerator;
    use crate::implementations::FieldCodeGenerator as _;
    use gpui_form_schema::{
        components::{ComponentsBehaviour, TextareaBehaviour},
        registry::{FieldVariant, GpuiFormShape},
    };

    fn compact(input: &str) -> String {
        input.chars().filter(|c| !c.is_whitespace()).collect()
    }

    #[test]
    fn textarea_generator_emits_match_based_change_handler() {
        const FIELDS: [FieldVariant; 1] = [FieldVariant::new(
            "bio",
            "String",
            false,
            ComponentsBehaviour::Textarea(TextareaBehaviour {
                min_rows: None,
                max_rows: None,
            }),
        )];
        const SHAPE: GpuiFormShape = GpuiFormShape::new("Demo", &FIELDS, "src/demo.rs", false);

        let generator = TextareaCodeGenerator;
        let field = crate::implementations::ResolvedField::new(&FIELDS[0]).unwrap();
        let generated = generator
            .generate_subscription(&field, &SHAPE)
            .expect("textarea fields should generate subscriptions");
        let compact = compact(&generated.handlers[0].to_string());

        assert!(
            compact.contains("Entity<TextareaState>"),
            "textarea handlers should subscribe to TextareaState: {compact}"
        );
        assert!(
            compact.contains("matchevent{InputEvent::Change=>"),
            "textarea handlers should keep explicit match arms: {compact}"
        );
        assert!(
            compact.contains("InputEvent::PressEnter")
                && compact.contains("InputEvent::Focus")
                && compact.contains("InputEvent::Blur"),
            "textarea handlers should match remaining InputEvent variants explicitly: {compact}"
        );
        assert!(
            !compact.contains("_=>{}"),
            "no unreachable wildcard arm: {compact}"
        );
    }

    #[test]
    fn textarea_generator_renders_textarea_entity_field() {
        const FIELDS: [FieldVariant; 1] = [FieldVariant::new(
            "bio",
            "String",
            true,
            ComponentsBehaviour::Textarea(TextareaBehaviour {
                min_rows: Some(2),
                max_rows: Some(6),
            }),
        )];
        const SHAPE: GpuiFormShape = GpuiFormShape::new("Demo", &FIELDS, "src/demo.rs", false);

        let generator = TextareaCodeGenerator;
        let field = crate::implementations::ResolvedField::new(&FIELDS[0]).unwrap();
        let rendered = compact(&generator.generate_render_child(&field, &SHAPE).to_string());

        assert!(
            rendered.contains("Textarea::new(&self.fields.bio_textarea)"),
            "textarea fields should render Textarea over their entity: {rendered}"
        );
        assert!(
            generator.generate_focusable_cycle(&field, &SHAPE).is_some(),
            "TextareaState is Focusable, so textarea fields join the focus cycle"
        );
    }
}

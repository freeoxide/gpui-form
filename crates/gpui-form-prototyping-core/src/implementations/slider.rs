use gpui_form_schema::registry::{FieldVariant, GpuiFormShape};
use proc_macro2::TokenStream;
use quote::{format_ident, quote};

use crate::imports::ImportItem;

use super::{
    FieldCodeGenerator, GeneratedSubscription, ResolvedField, dependent_reset_statements,
    generate_entity_creation, generate_entity_field_initializer, render_component_entity_field,
};

pub struct SliderCodeGenerator;

const IMPORTS: &[ImportItem] = &[
    ImportItem::path("::gpui_kit::component::slider::Slider"),
    ImportItem::path("::gpui_kit::component::slider::SliderEvent"),
    ImportItem::path("::gpui_kit::component::slider::SliderState"),
];

impl FieldCodeGenerator for SliderCodeGenerator {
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
        let field_var_name_ident = field.field_ident_with_behaviour();
        let field_name_ident = field.field_ident();

        if field.value_holder_wraps_in_option() {
            Some(quote! {
                if let Some(value) = current_data.#field_name_ident.as_ref() {
                    #field_var_name_ident.update(cx, |state, cx| {
                        state.set_value((*value) as f32, window, cx);
                    });
                }
            })
        } else {
            Some(quote! {
                #field_var_name_ident.update(cx, |state, cx| {
                    state.set_value(current_data.#field_name_ident as f32, window, cx);
                });
            })
        }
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
        _field: &ResolvedField<'_>,
        _component: &GpuiFormShape,
    ) -> Option<TokenStream> {
        // `SliderState` is not `Focusable` in gpui-kit 0.13 (the styled
        // widget owns its focus handle), so sliders never join the cycle.
        None
    }

    fn generate_subscription(
        &self,
        field: &ResolvedField<'_>,
        component: &GpuiFormShape,
    ) -> Option<GeneratedSubscription> {
        let field_var_name_ident = field.field_ident_with_behaviour();
        let event_handler_fn_name_ident = field.event_handler_ident("slider_event");

        let calls = vec![
            quote! { cx.subscribe_in(&#field_var_name_ident, window, Self::#event_handler_fn_name_ident) },
        ];

        let field_name_ident = field.field_ident();
        let field_type_path = field.value_type();
        let dependent_resets = dependent_reset_statements(field, component, &format_ident!("self"));

        let assign_value = if field.value_holder_wraps_in_option() {
            quote! { self.current_data.#field_name_ident = Some(value.end() as #field_type_path); }
        } else {
            quote! { self.current_data.#field_name_ident = value.end() as #field_type_path; }
        };

        let handler = quote! {
            fn #event_handler_fn_name_ident(
                &mut self,
                _state: &Entity<SliderState>,
                event: &SliderEvent,
                _window: &mut Window,
                cx: &mut Context<Self>,
            ) {
                match event {
                    SliderEvent::Change(value) => {
                        #assign_value
                        #dependent_resets
                        cx.notify();
                    }
                    SliderEvent::Release(_) => {}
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
    use super::SliderCodeGenerator;
    use crate::implementations::FieldCodeGenerator as _;
    use gpui_form_schema::{
        components::{ComponentsBehaviour, SliderBehaviour},
        registry::{FieldVariant, GpuiFormShape},
    };

    fn compact(input: &str) -> String {
        input.chars().filter(|c| !c.is_whitespace()).collect()
    }

    #[test]
    fn slider_generator_converts_change_value_to_the_field_type() {
        const FIELDS: [FieldVariant; 1] = [FieldVariant::new(
            "volume",
            "u32",
            false,
            ComponentsBehaviour::Slider(SliderBehaviour {
                min: None,
                max: None,
                step: None,
            }),
        )];
        const SHAPE: GpuiFormShape = GpuiFormShape::new("Demo", &FIELDS, "src/demo.rs", false);

        let generator = SliderCodeGenerator;
        let field = crate::implementations::ResolvedField::new(&FIELDS[0]).unwrap();
        let generated = generator
            .generate_subscription(&field, &SHAPE)
            .expect("slider fields should generate subscriptions");
        let compact = compact(&generated.handlers[0].to_string());

        assert!(
            compact.contains("Entity<SliderState>"),
            "slider handlers should subscribe to SliderState: {compact}"
        );
        assert!(
            compact.contains("SliderEvent::Change(value)=>{"),
            "slider handlers should match on Change: {compact}"
        );
        assert!(
            compact.contains("self.current_data.volume=value.end()asu32;"),
            "the f32 slider value should cast to the field type: {compact}"
        );
        assert!(
            compact.contains("cx.notify();"),
            "slider changes should notify the scaffold view: {compact}"
        );
        assert!(
            generator.generate_focusable_cycle(&field, &SHAPE).is_none(),
            "SliderState is not Focusable, so sliders never join the focus cycle"
        );
    }

    #[test]
    fn slider_generator_prefills_and_wraps_optional_values() {
        const FIELDS: [FieldVariant; 1] = [FieldVariant::new(
            "volume",
            "f32",
            true,
            ComponentsBehaviour::Slider(SliderBehaviour {
                min: Some("0"),
                max: Some("100"),
                step: Some("1"),
            }),
        )];
        const SHAPE: GpuiFormShape = GpuiFormShape::new("Demo", &FIELDS, "src/demo.rs", false);

        let generator = SliderCodeGenerator;
        let field = crate::implementations::ResolvedField::new(&FIELDS[0]).unwrap();

        let generated = generator
            .generate_subscription(&field, &SHAPE)
            .expect("slider fields should generate subscriptions");
        let handler_compact = compact(&generated.handlers[0].to_string());
        assert!(
            handler_compact.contains("self.current_data.volume=Some(value.end()asf32);"),
            "optional slider fields should assign Some(value): {handler_compact}"
        );

        let prefill = generator
            .generate_post_subscription_initialization(&field, &SHAPE)
            .expect("slider fields should seed their state from current_data");
        let prefill_compact = compact(&prefill.to_string());
        assert!(
            prefill_compact.contains(
                "volume_slider.update(cx,|state,cx|{state.set_value((*value)asf32,window,cx);});"
            ),
            "the prefill should call SliderState::set_value: {prefill_compact}"
        );

        let rendered = compact(&generator.generate_render_child(&field, &SHAPE).to_string());
        assert!(
            rendered.contains("Slider::new(&self.fields.volume_slider)"),
            "slider fields should render Slider over their entity: {rendered}"
        );
    }
}

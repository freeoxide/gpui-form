use gpui_form_schema::components::{
    ComponentsBehaviour, CustomComponentBehaviour, CustomRenderHint,
};
use gpui_form_schema::registry::{FieldVariant, GpuiFormShape};
use proc_macro2::TokenStream;
use quote::{format_ident, quote};

use crate::imports::ImportItem;

use super::{
    FieldCodeGenerator, GeneratedSubscription, ResolvedField, dependent_reset_statements,
    generate_entity_creation, generate_entity_field_initializer, render_standard_field,
};

/// Custom component support in prototyping: initializes the field's state
/// entity and renders per the behaviour's `render_hint` (component `new`,
/// placeholder, or app-owned wrapper); subscriptions only wire the opt-in
/// value binding.
pub struct CustomCodeGenerator;

fn custom_behaviour(field: &FieldVariant) -> Option<CustomComponentBehaviour> {
    match &field.behaviour {
        ComponentsBehaviour::Custom(behaviour) => Some(*behaviour),
        _ => None,
    }
}

fn short_path_ident(path: &syn::Path) -> TokenStream {
    match path.segments.last() {
        Some(segment) if path.segments.len() > 1 || path.leading_colon.is_some() => {
            let ident = &segment.ident;
            quote! { #ident }
        },
        _ => quote! { #path },
    }
}

fn placeholder_tokens(
    field: &ResolvedField<'_>,
    display_name: Option<&'static str>,
    clearable: bool,
) -> TokenStream {
    let field_in_struct_name_ident = field.field_ident_with_behaviour();
    let field_name = field.field_name();

    match (display_name, clearable) {
        (Some(name), true) => quote! {
            div().child(format!(
                "Custom component `{}` (`{}`) – clearable; wire rendering via self.fields.{}",
                #name,
                #field_name,
                stringify!(#field_in_struct_name_ident)
            ))
        },
        (Some(name), false) => quote! {
            div().child(format!(
                "Custom component `{}` (`{}`) – wire rendering via self.fields.{}",
                #name,
                #field_name,
                stringify!(#field_in_struct_name_ident)
            ))
        },
        (None, true) => quote! {
            div().child(format!(
                "Custom component `{}` – clearable; wire rendering via self.fields.{}",
                #field_name,
                stringify!(#field_in_struct_name_ident)
            ))
        },
        (None, false) => quote! {
            div().child(format!(
                "Custom component `{}` – wire rendering via self.fields.{}",
                #field_name,
                stringify!(#field_in_struct_name_ident)
            ))
        },
    }
}

impl FieldCodeGenerator for CustomCodeGenerator {
    fn generate_imports(&self, field: &FieldVariant) -> Vec<ImportItem> {
        let mut items = Vec::new();
        let behaviour = custom_behaviour(field);
        let is_placeholder = matches!(
            behaviour.map(|b| b.render_hint),
            Some(CustomRenderHint::Placeholder)
        );

        if !is_placeholder
            && let Some(path) = field.custom_component
            && path.contains("::")
        {
            items.push(ImportItem::path(path));
        }

        if let Some(behaviour) = behaviour {
            for import in behaviour.suggested_imports {
                items.push(ImportItem::path(import));
            }
            if !is_placeholder
                && let Some(wrapper) = behaviour.wrapper
                && wrapper.contains("::")
            {
                items.push(ImportItem::path(wrapper));
            }
        }

        items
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

    fn generate_render_child(
        &self,
        field: &ResolvedField<'_>,
        component: &GpuiFormShape,
    ) -> TokenStream {
        let field_in_struct_name_ident = field.field_ident_with_behaviour();
        let behaviour = custom_behaviour(field.raw());
        let display_name = behaviour.and_then(|behaviour| behaviour.display_name);
        let clearable = behaviour.is_some_and(|behaviour| behaviour.clearable);
        let render_hint = behaviour
            .map(|behaviour| behaviour.render_hint)
            .unwrap_or_default();

        let placeholder = placeholder_tokens(field, display_name, clearable);
        let component_new = field.custom_component_path().map(|component_path| {
            let short = short_path_ident(component_path);
            quote! { #short::new(&self.fields.#field_in_struct_name_ident) }
        });

        let child_tokens = match render_hint {
            CustomRenderHint::Placeholder => placeholder,
            CustomRenderHint::Wrapper => match (field.custom_wrapper(), &component_new) {
                (Some(wrapper), Some(component_new)) => {
                    let short = short_path_ident(wrapper);
                    quote! { #short::new(#component_new) }
                },
                (Some(wrapper), None) => {
                    let short = short_path_ident(wrapper);
                    quote! { #short::new(&self.fields.#field_in_struct_name_ident) }
                },
                (None, Some(component_new)) => component_new.clone(),
                (None, None) => placeholder,
            },
            CustomRenderHint::ComponentNew | CustomRenderHint::Default => {
                component_new.unwrap_or(placeholder)
            },
        };

        render_standard_field(field, component, child_tokens)
    }

    fn generate_focusable_cycle(
        &self,
        _field: &ResolvedField<'_>,
        _component: &GpuiFormShape,
    ) -> Option<TokenStream> {
        None
    }

    fn generate_subscription(
        &self,
        field: &ResolvedField<'_>,
        component: &GpuiFormShape,
    ) -> Option<GeneratedSubscription> {
        if !field.custom_value_binding() {
            return None;
        }

        let shape = field.custom_shape_path()?;
        let field_type = field.value_type();
        let field_var_name_ident = field.field_ident_with_behaviour();
        let field_name_ident = field.field_ident();
        let event_handler_fn_name_ident = field.event_handler_ident("custom_event");
        let dependent_resets = dependent_reset_statements(field, component, &format_ident!("self"));

        let calls = vec![
            quote! { cx.subscribe_in(&#field_var_name_ident, window, Self::#event_handler_fn_name_ident) },
        ];

        let set_tokens = if field.value_holder_wraps_in_option() {
            quote! { self.current_data.#field_name_ident = Some(value); }
        } else {
            quote! { self.current_data.#field_name_ident = value; }
        };
        let clear_tokens = if field.value_holder_wraps_in_option() {
            quote! { self.current_data.#field_name_ident = None; }
        } else {
            quote! { self.current_data.#field_name_ident = ::core::default::Default::default(); }
        };

        // The `Clear` arm stays whenever value binding is on; a `clearable`
        // behaviour is surfaced in placeholder rendering (see
        // `placeholder_tokens`) rather than inventing a clear affordance the
        // component contract cannot back. Like every other interactive
        // generator, a change also resets dependents and notifies the view.
        let handler = quote! {
            fn #event_handler_fn_name_ident(
                &mut self,
                state: &Entity<<#shape as ::gpui_form::custom::CustomComponentShape>::State>,
                event: &<#shape as ::gpui_form::custom::CustomComponentValueAdapter<#field_type>>::Event,
                _window: &mut Window,
                cx: &mut Context<Self>,
            ) {
                let change = {
                    let state = state.read(cx);
                    <#shape as ::gpui_form::custom::CustomComponentValueAdapter<#field_type>>::value_change(
                        &state,
                        event,
                    )
                };

                match change {
                    ::gpui_form::custom::CustomComponentValueChange::Set(value) => {
                        #set_tokens
                    }
                    ::gpui_form::custom::CustomComponentValueChange::Clear => {
                        #clear_tokens
                    }
                    ::gpui_form::custom::CustomComponentValueChange::Unchanged => {}
                }
                #dependent_resets
                cx.notify();
            }
        };

        Some(GeneratedSubscription {
            calls,
            handlers: vec![handler],
        })
    }

    fn generate_post_subscription_initialization(
        &self,
        field: &ResolvedField<'_>,
        _component: &GpuiFormShape,
    ) -> Option<TokenStream> {
        if !field.custom_value_binding() {
            return None;
        }

        let shape = field.custom_shape_path()?;
        let field_type = field.value_type();
        let field_var_name_ident = field.field_ident_with_behaviour();
        let field_name_ident = field.field_ident();
        let value_tokens = if field.value_holder_wraps_in_option() {
            quote! { current_data.#field_name_ident.as_ref() }
        } else {
            quote! { Some(&current_data.#field_name_ident) }
        };

        Some(quote! {
            #field_var_name_ident.update(cx, |state, cx| {
                <#shape as ::gpui_form::custom::CustomComponentValueAdapter<#field_type>>::set_state_value(
                    state,
                    #value_tokens,
                    window,
                    cx,
                );
            });
        })
    }
}

#[cfg(test)]
mod tests {
    use super::CustomCodeGenerator;
    use crate::implementations::FieldCodeGenerator as _;
    use gpui_form_schema::{
        components::{ComponentsBehaviour, CustomComponentBehaviour, CustomRenderHint},
        registry::{FieldVariant, GpuiFormShape},
    };

    const CUSTOM_FIELDS: [FieldVariant; 1] = [FieldVariant::new(
        "tags",
        "Vec<String>",
        false,
        ComponentsBehaviour::Custom(CustomComponentBehaviour {
            display_name: None,
            clearable: false,
            suggested_imports: &[],
            render_hint: CustomRenderHint::Default,
            wrapper: None,
        }),
    )];
    const CUSTOM_SHAPE: GpuiFormShape =
        GpuiFormShape::new("Demo", &CUSTOM_FIELDS, "src/demo.rs", false);

    fn compact(input: &str) -> String {
        input.chars().filter(|c| !c.is_whitespace()).collect()
    }

    #[test]
    fn custom_generator_initializes_state_entity() {
        let generator = CustomCodeGenerator;
        let field = crate::implementations::ResolvedField::new(&CUSTOM_FIELDS[0]).unwrap();
        let tokens = generator
            .generate_cx_new_call(&field, &CUSTOM_SHAPE)
            .expect("custom fields should generate cx.new initialization");
        let compact = compact(&tokens.to_string());

        assert!(
            compact
                .contains("lettags_custom=cx.new(|cx|DemoFormComponents::tags_custom(window,cx));"),
            "cx initialization should call generated FormComponents constructor for custom field"
        );
    }

    #[test]
    fn custom_generator_initializes_form_fields_struct() {
        let generator = CustomCodeGenerator;
        let field = crate::implementations::ResolvedField::new(&CUSTOM_FIELDS[0]).unwrap();
        let tokens = generator
            .generate_field_initializers(&field, &CUSTOM_SHAPE)
            .expect("custom fields should be included in FormFields initializer");
        let compact = compact(&tokens.to_string());

        assert!(
            compact.contains("tags_custom,"),
            "field initializer should include custom state entity"
        );
    }

    #[test]
    fn custom_generator_emits_component_call_when_component_known() {
        const FIELDS_WITH_COMPONENT: [FieldVariant; 1] = [FieldVariant::new(
            "tags",
            "Vec<String>",
            false,
            ComponentsBehaviour::Custom(CustomComponentBehaviour {
                display_name: None,
                clearable: false,
                suggested_imports: &[],
                render_hint: CustomRenderHint::Default,
                wrapper: None,
            }),
        )
        .with_custom_component("TagsInput")];
        const SHAPE: GpuiFormShape =
            GpuiFormShape::new("Demo", &FIELDS_WITH_COMPONENT, "src/demo.rs", false);

        let generator = CustomCodeGenerator;
        let field = crate::implementations::ResolvedField::new(&FIELDS_WITH_COMPONENT[0]).unwrap();
        let tokens = generator.generate_render_child(&field, &SHAPE);
        let compact = compact(&tokens.to_string());

        assert!(
            compact.contains("TagsInput::new(&self.fields.tags_custom)"),
            "render should emit Component::new(&entity): got {compact}"
        );
    }

    #[test]
    fn custom_generator_wires_opt_in_value_binding() {
        const FIELDS: [FieldVariant; 1] = [FieldVariant::new(
            "country",
            "CountryCode",
            false,
            ComponentsBehaviour::Custom(CustomComponentBehaviour {
                display_name: None,
                clearable: false,
                suggested_imports: &[],
                render_hint: CustomRenderHint::Default,
                wrapper: None,
            }),
        )
        .with_wraps_in_option(true)
        .with_custom_shape("crate::shapes::CountryShape")
        .with_custom_value_binding(true)];
        const SHAPE: GpuiFormShape = GpuiFormShape::new("Demo", &FIELDS, "src/demo.rs", false);

        let generator = CustomCodeGenerator;
        let field = crate::implementations::ResolvedField::new(&FIELDS[0]).unwrap();
        let generated = generator
            .generate_subscription(&field, &SHAPE)
            .expect("value-bound custom fields should generate subscriptions");
        let compact_handler = compact(&generated.handlers[0].to_string());

        assert!(
            compact_handler.contains(
                "<crate::shapes::CountryShapeas::gpui_form::custom::CustomComponentValueAdapter<CountryCode>>::Event"
            ),
            "custom event handler should use the shape's value adapter event type: {compact_handler}"
        );
        assert!(
            compact_handler.contains("self.current_data.country=Some(value);"),
            "optional custom value binding should assign Some(value): {compact_handler}"
        );
        assert!(
            compact_handler.contains("cx:&mutContext<Self>")
                && compact_handler.contains("state.read(cx)"),
            "the handler context must be a live `cx` (not `_cx`) so it can notify: {compact_handler}"
        );
        assert!(
            compact_handler.contains("cx.notify();"),
            "custom value changes must notify the scaffold view like every other interactive field: {compact_handler}"
        );
        assert!(
            !compact_handler.contains("_cx"),
            "no `_cx` may remain in the emitted handler: {compact_handler}"
        );

        let init = generator
            .generate_post_subscription_initialization(&field, &SHAPE)
            .expect("value-bound custom fields should seed state");
        let compact_init = compact(&init.to_string());
        assert!(
            compact_init
                .contains("set_state_value(state,current_data.country.as_ref(),window,cx,)"),
            "custom value binding should seed state from current_data: {compact_init}"
        );
    }

    #[test]
    fn custom_value_binding_resets_dependents_on_change() {
        const FIELDS: [FieldVariant; 2] = [
            FieldVariant::new(
                "country",
                "CountryCode",
                false,
                ComponentsBehaviour::Custom(CustomComponentBehaviour {
                    display_name: None,
                    clearable: false,
                    suggested_imports: &[],
                    render_hint: CustomRenderHint::Default,
                    wrapper: None,
                }),
            )
            .with_wraps_in_option(false)
            .with_custom_shape("crate::shapes::CountryShape")
            .with_custom_value_binding(true),
            FieldVariant::new(
                "state",
                "CountryCode",
                true,
                ComponentsBehaviour::Custom(CustomComponentBehaviour {
                    display_name: None,
                    clearable: false,
                    suggested_imports: &[],
                    render_hint: CustomRenderHint::Default,
                    wrapper: None,
                }),
            )
            .with_depends_on(Some("country")),
        ];
        const SHAPE: GpuiFormShape = GpuiFormShape::new("Demo", &FIELDS, "src/demo.rs", false);

        let generator = CustomCodeGenerator;
        let field = crate::implementations::ResolvedField::new(&FIELDS[0]).unwrap();
        let generated = generator
            .generate_subscription(&field, &SHAPE)
            .expect("value-bound custom fields should generate subscriptions");
        let compact_handler = compact(&generated.handlers[0].to_string());

        assert!(
            compact_handler.contains("self.current_data.state=::core::option::Option::None;"),
            "a custom change must reset fields that depends_on it: {compact_handler}"
        );
        assert!(
            compact_handler.contains("cx.notify();"),
            "a custom change must notify after resetting dependents: {compact_handler}"
        );
    }

    #[test]
    fn custom_generator_imports_suggested_imports_and_wrapper() {
        const FIELDS: [FieldVariant; 1] = [FieldVariant::new(
            "tags",
            "Vec<String>",
            false,
            ComponentsBehaviour::Custom(CustomComponentBehaviour {
                display_name: Some("Tags"),
                clearable: true,
                suggested_imports: &["crate::widgets::TagsInput", "crate::widgets::Chip"],
                render_hint: CustomRenderHint::Wrapper,
                wrapper: Some("crate::wrap::TagWrap"),
            }),
        )
        .with_custom_component("crate::widgets::TagsInput")];
        const SHAPE: GpuiFormShape = GpuiFormShape::new("Demo", &FIELDS, "src/demo.rs", false);

        let generator = CustomCodeGenerator;
        let imports = generator.generate_imports(&FIELDS[0]);
        let paths: Vec<&str> = imports.iter().map(|item| item.path).collect();

        assert!(
            paths.contains(&"crate::widgets::TagsInput"),
            "suggested imports should be imported: {paths:?}"
        );
        assert!(
            paths.contains(&"crate::widgets::Chip"),
            "every suggested import should be imported: {paths:?}"
        );
        assert!(
            paths.contains(&"crate::wrap::TagWrap"),
            "the wrapper path should be imported when it contains `::`: {paths:?}"
        );

        let field = crate::implementations::ResolvedField::new(&FIELDS[0]).unwrap();
        let rendered = compact(&generator.generate_render_child(&field, &SHAPE).to_string());
        assert!(
            rendered.contains("TagWrap::new(TagsInput::new(&self.fields.tags_custom))")
                && !rendered.contains("crate::wrap::TagWrap::new"),
            "the Wrapper hint should render through the short imported idents so imports are used: {rendered}"
        );
    }

    #[test]
    fn custom_generator_placeholder_hint_names_display_and_field() {
        const FIELDS: [FieldVariant; 1] = [FieldVariant::new(
            "tags",
            "Vec<String>",
            false,
            ComponentsBehaviour::Custom(CustomComponentBehaviour {
                display_name: Some("Tags"),
                clearable: true,
                suggested_imports: &[],
                render_hint: CustomRenderHint::Placeholder,
                wrapper: None,
            }),
        )
        .with_custom_component("crate::widgets::TagsInput")];
        const SHAPE: GpuiFormShape = GpuiFormShape::new("Demo", &FIELDS, "src/demo.rs", false);

        let generator = CustomCodeGenerator;
        let field = crate::implementations::ResolvedField::new(&FIELDS[0]).unwrap();
        let rendered = compact(&generator.generate_render_child(&field, &SHAPE).to_string());

        assert!(
            !rendered.contains("TagsInput::new"),
            "the Placeholder hint should never emit the component call: {rendered}"
        );
        let imports = generator.generate_imports(&FIELDS[0]);
        assert!(
            imports
                .iter()
                .all(|i| i.path != "crate::widgets::TagsInput"),
            "Placeholder must not import the component it never renders: {:?}",
            imports.iter().map(|i| i.path).collect::<Vec<_>>()
        );
        assert!(
            rendered.contains("\"Tags\"") && rendered.contains("\"tags\""),
            "the placeholder should mention display_name and the field name: {rendered}"
        );
        assert!(
            rendered.contains("clearable"),
            "a clearable behaviour should be noted in the placeholder: {rendered}"
        );
    }

    #[test]
    fn custom_generator_wrapper_without_component_wraps_the_entity() {
        const FIELDS: [FieldVariant; 1] = [FieldVariant::new(
            "tags",
            "Vec<String>",
            false,
            ComponentsBehaviour::Custom(CustomComponentBehaviour {
                display_name: None,
                clearable: false,
                suggested_imports: &[],
                render_hint: CustomRenderHint::Wrapper,
                wrapper: Some("crate::wrap::TagWrap"),
            }),
        )];
        const SHAPE: GpuiFormShape = GpuiFormShape::new("Demo", &FIELDS, "src/demo.rs", false);

        let generator = CustomCodeGenerator;
        let field = crate::implementations::ResolvedField::new(&FIELDS[0]).unwrap();
        let rendered = compact(&generator.generate_render_child(&field, &SHAPE).to_string());

        assert!(
            rendered.contains("TagWrap::new(&self.fields.tags_custom)"),
            "without a known component the wrapper should wrap the entity via its short imported ident: {rendered}"
        );
    }
}

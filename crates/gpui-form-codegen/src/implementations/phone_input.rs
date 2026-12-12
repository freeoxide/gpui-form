use crate::components::*;
use proc_macro2::TokenStream;
use quote::quote;

impl super::ComponentLayout for PhoneInputComponent {
    fn field_tokens(
        &self,
        field_structure_tokens: &mut TokenStream,
        field_base_declarations_tokens: &mut TokenStream,
    ) {
        let FieldInformation::<PhoneInputOptions> {
            options: _,
            name,
            r#type: _,
        } = &self.0;

        let field_name_ident = crate::component_field_name!(name);

        let field_structure_definition = quote! {
            pub #field_name_ident: ::gpui::Entity<::gpui_kit::component::input::InputState>,
        };

        // InputState::validate is a per-keystroke edit gate in gpui-base
        // 0.13, so full phonenumber validation must NOT run here: it
        // rejects partial prefixes (e.g. "+", "4") and reverts every
        // keystroke. Use the prefix-safe draft character filter instead;
        // full validation happens at the value layer. region /
        // country_field are still recorded in PhoneInputBehaviour
        // (see Components::behaviour_tokens), they just no longer drive
        // the entity-layer edit gate.
        let validation_logic = quote! {
            .validate(|value, _| ::gpui_form::phone::is_valid_phone_input_draft(value))
        };

        let field_base_declaration = quote! {
            pub fn #field_name_ident(
                window: &mut ::gpui::Window,
                cx: &mut ::gpui::Context<'_, ::gpui_kit::component::input::InputState>
            ) -> ::gpui_kit::component::input::InputState {
                ::gpui_kit::component::input::InputState::new(window, cx)#validation_logic
            }
        };

        field_structure_tokens.extend(field_structure_definition);
        field_base_declarations_tokens.extend(field_base_declaration);
    }
}

use crate::components::*;
use proc_macro2::TokenStream;
use quote::quote;

impl super::ComponentLayout for SliderComponent {
    fn field_tokens(
        &self,
        field_structure_tokens: &mut TokenStream,
        field_base_declarations_tokens: &mut TokenStream,
    ) {
        let FieldInformation::<SliderOptions> {
            options,
            name,
            r#type: _,
        } = &self.0;

        let field_name_ident = crate::component_field_name!(name);

        let field_structure_definition = quote! {
            pub #field_name_ident: ::gpui::Entity<::gpui_kit::component::slider::SliderState>,
        };

        let min_chain = match options.min {
            Some(min) => quote! { .min(#min) },
            None => quote! {},
        };
        let max_chain = match options.max {
            Some(max) => quote! { .max(#max) },
            None => quote! {},
        };
        let step_chain = match options.step {
            Some(step) => quote! { .step(#step) },
            None => quote! {},
        };
        let default_chain = match options.field_default() {
            Some(default_expr) => quote! { .default_value((#default_expr) as f32) },
            None => quote! {},
        };

        // `SliderState::new()` takes no window/cx in gpui-kit 0.13, unlike
        // every other input state, so the generated constructor ignores them.
        let field_base_declaration = quote! {
            pub fn #field_name_ident(
                _window: &mut ::gpui::Window,
                _cx: &mut ::gpui::Context<'_, ::gpui_kit::component::slider::SliderState>,
            ) -> ::gpui_kit::component::slider::SliderState {
                ::gpui_kit::component::slider::SliderState::new() #min_chain #max_chain #step_chain #default_chain
            }
        };

        field_structure_tokens.extend(field_structure_definition);
        field_base_declarations_tokens.extend(field_base_declaration);
    }
}

//! Prototyping generator for `component(list(item = ...))` fields: repeatable
//! rows over the holder's generated `<field>_items()` / `add_<field>` /
//! `remove_<field>` / `move_<field>` operations; non-`Vec<T>` value types
//! error. Row buttons resolve through the same `<form>.<field>_add` /
//! `_remove` / `_move_up` / `_move_down` i18n keys `collect_i18n_keys`
//! inventories, falling back to the action words on a locale miss.

use gpui_form_schema::components::{ComponentKind, ComponentsBehaviour};
use gpui_form_schema::registry::{FieldVariant, GpuiFormShape};
use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use syn::Type;

use crate::error::{PrototypingError, PrototypingResult};
use crate::imports::ImportItem;

use super::{FieldCodeGenerator, ResolvedField};

pub struct ListCodeGenerator;

const IMPORTS: &[ImportItem] = &[
    ImportItem::path("::gpui_kit::component::button::Button"),
    ImportItem::path("::gpui_kit::component::h_flex"),
    ImportItem::path("::gpui_kit::component::v_flex"),
];

impl FieldCodeGenerator for ListCodeGenerator {
    fn generate_imports(&self, _field: &FieldVariant) -> Vec<ImportItem> {
        IMPORTS.to_vec()
    }

    fn generate_cx_new_call(
        &self,
        _field: &ResolvedField<'_>,
        _component: &GpuiFormShape,
    ) -> Option<TokenStream> {
        None
    }

    fn generate_field_initializers(
        &self,
        _field: &ResolvedField<'_>,
        _component: &GpuiFormShape,
    ) -> Option<TokenStream> {
        None
    }

    fn generate_impl_members(
        &self,
        field: &ResolvedField<'_>,
        component: &GpuiFormShape,
    ) -> PrototypingResult<Vec<TokenStream>> {
        let control_ident = format_ident!("{}_list_control", field.field_name());
        let field_name_str = field.field_name();
        let items_fn = format_ident!("{}_items", field_name_str);
        let add_fn = format_ident!("add_{}", field_name_str);
        let remove_fn = format_ident!("remove_{}", field_name_str);
        let move_fn = format_ident!("move_{}", field_name_str);
        let row_button_prefix = format!("{field_name_str}-remove");
        let move_up_button_prefix = format!("{field_name_str}-move-up");
        let move_down_button_prefix = format!("{field_name_str}-move-down");
        let add_button_id = format!("{field_name_str}-add");
        // Validate the value type is a `Vec<T>` (typed error otherwise); the
        // item type itself is never named in the emitted Add call:
        // `add_<field>` is non-generic over the concrete holder item type, so
        // an inferred `Default::default()` picks it up with no import of the
        // (possibly cross-module) item type, for scalar, custom and nested
        // items alike.
        let _item_type = list_item_type(field)?;
        let add_value = quote! { ::core::default::Default::default() };
        let row_content = match custom_item_reference(field) {
            Some(reference) => quote! { format!("Custom item `{}`: {:?}", #reference, item) },
            None => quote! { format!("{:?}", item) },
        };
        let group_label = super::generate_label_tokens(field, component);
        let item_label = super::localized_text_tokens(field, component, "item_label");
        let add_label = match add_label_override(field) {
            Some(label) => quote! { #label.to_string() },
            None => super::localized_text_tokens_with_fallback(field, component, "add", "Add"),
        };
        let remove_label =
            super::localized_text_tokens_with_fallback(field, component, "remove", "Remove");
        let move_up_label =
            super::localized_text_tokens_with_fallback(field, component, "move_up", "Move Up");
        let move_down_label =
            super::localized_text_tokens_with_fallback(field, component, "move_down", "Move Down");

        Ok(vec![quote! {
            /// Repeatable-row control for this list field: one row per current
            /// item (Move Up / Move Down / Remove buttons each) plus an Add
            /// button appending a default item. Generated scaffold; edit freely.
            fn #control_ident(&self, cx: &mut Context<Self>) -> impl IntoElement {
                let mut rows = ::std::vec::Vec::new();
                for (index, item) in self.current_data.#items_fn().iter().enumerate() {
                    let remove_id = format!("{}-{}", #row_button_prefix, index);
                    let move_up_id = format!("{}-{}", #move_up_button_prefix, index);
                    let move_down_id = format!("{}-{}", #move_down_button_prefix, index);
                    rows.push(
                        h_flex()
                            .justify_between()
                            .child(
                                field()
                                    .label(format!("{} {}", #item_label, index + 1))
                                    .child(#row_content),
                            )
                            .child(
                                h_flex()
                                    .child(
                                        Button::new(move_up_id)
                                            .label(#move_up_label)
                                            .on_click(cx.listener(move |this, _, _, cx| {
                                                if index > 0 {
                                                    this.current_data.#move_fn(index, index - 1);
                                                }
                                                cx.notify();
                                            })),
                                    )
                                    .child(
                                        Button::new(move_down_id)
                                            .label(#move_down_label)
                                            .on_click(cx.listener(move |this, _, _, cx| {
                                                if index + 1 < this.current_data.#items_fn().len() {
                                                    this.current_data.#move_fn(index, index + 1);
                                                }
                                                cx.notify();
                                            })),
                                    )
                                    .child(
                                        Button::new(remove_id)
                                            .label(#remove_label)
                                            .on_click(cx.listener(move |this, _, _, cx| {
                                                this.current_data.#remove_fn(index);
                                                cx.notify();
                                            })),
                                    ),
                            ),
                    );
                }
                v_flex()
                    .gap_2()
                    .child(field().label(#group_label))
                    .children(rows)
                    .child(
                        Button::new(#add_button_id)
                            .label(#add_label)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.current_data.#add_fn(#add_value);
                                cx.notify();
                            })),
                    )
            }
        }])
    }

    fn generate_render_child(
        &self,
        field: &ResolvedField<'_>,
        _component: &GpuiFormShape,
    ) -> TokenStream {
        let control_ident = format_ident!("{}_list_control", field.field_name());
        // v_form().child(_) takes impl Into<Field>; the list control returns
        // impl IntoElement (v_flex), so wrap it in a label-less field() (the
        // control renders its own group label).
        quote! {
            .child(
                field()
                    .label_indent(false)
                    .child(self.#control_ident(cx)),
            )
        }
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
        _field: &ResolvedField<'_>,
        _component: &GpuiFormShape,
    ) -> Option<super::GeneratedSubscription> {
        None
    }
}

fn list_item_type(field: &ResolvedField<'_>) -> PrototypingResult<Type> {
    let value_type = field.value_type();
    let Type::Path(type_path) = value_type else {
        return Err(invalid_list_value_type(field));
    };
    let last_segment = type_path.path.segments.last();
    if let Some(segment) = last_segment
        && segment.ident == "Vec"
        && let syn::PathArguments::AngleBracketed(args) = &segment.arguments
        && let Some(syn::GenericArgument::Type(inner)) = args.args.first()
    {
        return Ok(inner.clone());
    }
    Err(invalid_list_value_type(field))
}

fn invalid_list_value_type(field: &ResolvedField<'_>) -> PrototypingError {
    PrototypingError::InvalidListValueType {
        field_name: field.field_name().to_string(),
        value: field.raw().value_type.to_string(),
    }
}

fn add_label_override(field: &ResolvedField<'_>) -> Option<&'static str> {
    match field.behaviour() {
        ComponentsBehaviour::List(behaviour) => behaviour.add_label,
        _ => None,
    }
}

/// The placeholder reference for `list(item = custom(...))` rows: the custom
/// component path when recorded, else the custom shape, else the item
/// struct, else the field name. `None` for non-custom items, whose rows keep
/// the plain debug rendering.
fn custom_item_reference(field: &ResolvedField<'_>) -> Option<String> {
    match field.behaviour() {
        ComponentsBehaviour::List(behaviour) if behaviour.item == ComponentKind::Custom => field
            .custom_component()
            .or(field.raw().custom_shape)
            .or(behaviour.item_struct)
            .map(str::to_string)
            .or_else(|| Some(field.field_name().to_string())),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::ListCodeGenerator;
    use crate::implementations::{FieldCodeGenerator as _, ResolvedField};
    use gpui_form_schema::{
        components::{ComponentKind, ComponentsBehaviour, ListBehaviour},
        registry::{FieldVariant, GpuiFormShape},
    };

    fn compact(input: &str) -> String {
        input.chars().filter(|c| !c.is_whitespace()).collect()
    }

    fn members_for(field: &FieldVariant, shape: &GpuiFormShape) -> String {
        let resolved = ResolvedField::new(field).expect("field metadata should parse");
        let members = ListCodeGenerator
            .generate_impl_members(&resolved, shape)
            .expect("list metadata should generate impl members");
        compact(&members[0].to_string())
    }

    #[test]
    fn nested_list_items_add_a_form_value_holder_default() {
        const FIELDS: [FieldVariant; 1] = [FieldVariant::new(
            "contacts",
            "Vec<Contact>",
            false,
            ComponentsBehaviour::List(ListBehaviour {
                item: ComponentKind::Nested,
                item_struct: Some("Contact"),
                add_label: None,
            }),
        )];
        const SHAPE: GpuiFormShape =
            GpuiFormShape::new("Book", &FIELDS, "examples/some-lib/src/demo.rs", false);

        let compact = members_for(&FIELDS[0], &SHAPE);

        assert!(
            compact.contains("add_contacts(::core::default::Default::default())"),
            "nested list Add should append Default::default() inferred from add_contacts signature (no holder import): {compact}"
        );
        assert!(
            !compact.contains("ContactFormValueHolder"),
            "nested list Add must not name the unimported holder type: {compact}"
        );
        assert!(
            compact.contains("this.current_data.move_contacts(index,index-1)"),
            "nested list rows should still offer Move Up: {compact}"
        );
    }

    #[test]
    fn custom_list_items_render_a_placeholder_referencing_the_component() {
        const FIELDS: [FieldVariant; 1] = [FieldVariant::new(
            "tags",
            "Vec<String>",
            false,
            ComponentsBehaviour::List(ListBehaviour {
                item: ComponentKind::Custom,
                item_struct: Some("Tag"),
                add_label: None,
            }),
        )
        .with_custom_component("crate::TagsInput")];
        const SHAPE: GpuiFormShape =
            GpuiFormShape::new("Post", &FIELDS, "examples/some-lib/src/demo.rs", false);

        let compact = members_for(&FIELDS[0], &SHAPE);

        assert!(
            compact.contains("Customitem") && compact.contains("crate::TagsInput"),
            "custom list rows should reference the custom component: {compact}"
        );
        assert!(
            compact.contains("this.current_data.add_tags(")
                && compact.contains("this.current_data.remove_tags(index);")
                && compact.contains("this.current_data.move_tags(index,index-1)"),
            "custom list rows keep Add/Remove/Move operations: {compact}"
        );
    }

    #[test]
    fn scalar_textarea_radio_and_slider_items_generate_row_controls() {
        const TEXTAREA_FIELDS: [FieldVariant; 1] = [FieldVariant::new(
            "items",
            "Vec<String>",
            false,
            ComponentsBehaviour::List(ListBehaviour {
                item: ComponentKind::Textarea,
                item_struct: None,
                add_label: None,
            }),
        )];
        const RADIO_FIELDS: [FieldVariant; 1] = [FieldVariant::new(
            "items",
            "Vec<Choice>",
            false,
            ComponentsBehaviour::List(ListBehaviour {
                item: ComponentKind::Radio,
                item_struct: None,
                add_label: None,
            }),
        )];
        const SLIDER_FIELDS: [FieldVariant; 1] = [FieldVariant::new(
            "items",
            "Vec<f32>",
            false,
            ComponentsBehaviour::List(ListBehaviour {
                item: ComponentKind::Slider,
                item_struct: None,
                add_label: None,
            }),
        )];

        for fields in [&TEXTAREA_FIELDS, &RADIO_FIELDS, &SLIDER_FIELDS] {
            let shape = GpuiFormShape::new("Demo", fields, "examples/some-lib/src/demo.rs", false);

            let compact = members_for(&fields[0], &shape);

            assert!(
                compact.contains("this.current_data.move_items(index,index-1)")
                    && compact.contains("this.current_data.move_items(index,index+1)"),
                "scalar list rows should offer Move Up/Down: {compact}"
            );
            assert!(
                compact.contains("add_items(::core::default::Default::default())"),
                "scalar list Add should append an inferred default item: {compact}"
            );
        }
    }

    #[test]
    fn list_render_child_wraps_the_control_in_a_field_for_v_form() {
        const FIELDS: [FieldVariant; 1] = [FieldVariant::new(
            "tags",
            "Vec<String>",
            false,
            ComponentsBehaviour::List(ListBehaviour {
                item: ComponentKind::Input,
                item_struct: None,
                add_label: None,
            }),
        )];
        const SHAPE: GpuiFormShape =
            GpuiFormShape::new("Post", &FIELDS, "examples/some-lib/src/demo.rs", false);

        let field = ResolvedField::new(&FIELDS[0]).expect("field metadata should parse");
        let rendered = compact(
            &ListCodeGenerator
                .generate_render_child(&field, &SHAPE)
                .to_string(),
        );

        assert!(
            rendered
                .contains(".child(field().label_indent(false).child(self.tags_list_control(cx)),)"),
            "v_form().child takes impl Into<Field>, so the IntoElement list control must be field-wrapped: {rendered}"
        );
    }
}

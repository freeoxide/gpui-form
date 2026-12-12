pub mod checkbox;
pub mod custom;
pub mod date_picker;
pub mod file_picker;
pub mod infinite_select;
pub mod input;
pub mod list;
pub mod nested;
pub mod number_input;
pub mod phone_input;
pub mod radio;
pub mod select;
pub mod slider;
pub mod switch;
pub mod textarea;

use gpui_form_schema::{
    components::{ComponentKind, ComponentsBehaviour, NestedBehaviour},
    layout::FieldLayout,
    registry::{FieldVariant, GpuiFormShape},
};
use heck::{ToPascalCase as _, ToSnakeCase as _};
use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use syn::{Ident, Path, Type};

use crate::{
    error::{PrototypingError, PrototypingResult},
    imports::ImportItem,
};

static INPUT_GENERATOR: input::InputCodeGenerator = input::InputCodeGenerator;
static NUMBER_INPUT_GENERATOR: number_input::NumberInputCodeGenerator =
    number_input::NumberInputCodeGenerator;
static PHONE_INPUT_GENERATOR: phone_input::PhoneInputCodeGenerator =
    phone_input::PhoneInputCodeGenerator;
static CHECKBOX_GENERATOR: checkbox::CheckboxCodeGenerator = checkbox::CheckboxCodeGenerator;
static SWITCH_GENERATOR: switch::SwitchCodeGenerator = switch::SwitchCodeGenerator;
static SELECT_GENERATOR: select::SelectCodeGenerator = select::SelectCodeGenerator;
static INFINITE_SELECT_GENERATOR: infinite_select::InfiniteSelectCodeGenerator =
    infinite_select::InfiniteSelectCodeGenerator;
static CUSTOM_GENERATOR: custom::CustomCodeGenerator = custom::CustomCodeGenerator;
static DATE_PICKER_GENERATOR: date_picker::DatePickerCodeGenerator =
    date_picker::DatePickerCodeGenerator;
static FILE_PICKER_GENERATOR: file_picker::FilePickerCodeGenerator =
    file_picker::FilePickerCodeGenerator;
static TEXTAREA_GENERATOR: textarea::TextareaCodeGenerator = textarea::TextareaCodeGenerator;
static RADIO_GENERATOR: radio::RadioCodeGenerator = radio::RadioCodeGenerator;
static SLIDER_GENERATOR: slider::SliderCodeGenerator = slider::SliderCodeGenerator;
static NESTED_GENERATOR: nested::NestedCodeGenerator = nested::NestedCodeGenerator;
static LIST_GENERATOR: list::ListCodeGenerator = list::ListCodeGenerator;

pub fn field_generator(behaviour: &ComponentsBehaviour) -> &'static dyn FieldCodeGenerator {
    match behaviour {
        ComponentsBehaviour::Input => &INPUT_GENERATOR,
        ComponentsBehaviour::NumberInput(_) => &NUMBER_INPUT_GENERATOR,
        ComponentsBehaviour::PhoneInput(_) => &PHONE_INPUT_GENERATOR,
        ComponentsBehaviour::Checkbox => &CHECKBOX_GENERATOR,
        ComponentsBehaviour::Switch => &SWITCH_GENERATOR,
        ComponentsBehaviour::Select(_) => &SELECT_GENERATOR,
        ComponentsBehaviour::InfiniteSelect(_) => &INFINITE_SELECT_GENERATOR,
        ComponentsBehaviour::Custom(_) => &CUSTOM_GENERATOR,
        ComponentsBehaviour::DatePicker(_) => &DATE_PICKER_GENERATOR,
        ComponentsBehaviour::FilePicker => &FILE_PICKER_GENERATOR,
        ComponentsBehaviour::Textarea(_) => &TEXTAREA_GENERATOR,
        ComponentsBehaviour::Radio(_) => &RADIO_GENERATOR,
        ComponentsBehaviour::Slider(_) => &SLIDER_GENERATOR,
        ComponentsBehaviour::Nested(_) => &NESTED_GENERATOR,
        ComponentsBehaviour::List(_) => &LIST_GENERATOR,
    }
}

pub struct ResolvedField<'a> {
    field: &'a FieldVariant,
    field_ident: Ident,
    field_ident_pascal: Ident,
    field_ident_with_behaviour: Ident,
    value_type: Type,
    component_ident: Ident,
    custom_shape_path: Option<Path>,
    custom_component_path: Option<Path>,
    custom_wrapper_path: Option<Path>,
    list_item_struct_ident: Option<Ident>,
}

impl<'a> ResolvedField<'a> {
    pub fn new(field: &'a FieldVariant) -> PrototypingResult<Self> {
        let value_type = syn::parse_str::<Type>(field.value_type).map_err(|error| {
            PrototypingError::InvalidType {
                field_name: field.field_name.to_string(),
                value: field.value_type.to_string(),
                error: error.to_string(),
            }
        })?;

        if let ComponentsBehaviour::Nested(NestedBehaviour { form_struct }) = &field.behaviour {
            syn::parse_str::<Ident>(&format!("{form_struct}Form")).map_err(|_| {
                PrototypingError::InvalidIdentifier {
                    kind: "nested form struct",
                    value: form_struct.to_string(),
                }
            })?;
        }

        let list_item_struct_ident = match &field.behaviour {
            ComponentsBehaviour::List(behaviour) if behaviour.item == ComponentKind::Nested => {
                match behaviour.item_struct {
                    Some(item_struct) => {
                        Some(syn::parse_str::<Ident>(item_struct).map_err(|_| {
                            PrototypingError::InvalidIdentifier {
                                kind: "list item struct",
                                value: item_struct.to_string(),
                            }
                        })?)
                    },
                    None => None,
                }
            },
            _ => None,
        };

        let custom_wrapper_path = match &field.behaviour {
            ComponentsBehaviour::Custom(behaviour) => match behaviour.wrapper {
                Some(wrapper) => Some(syn::parse_str::<Path>(wrapper).map_err(|error| {
                    PrototypingError::InvalidPath {
                        kind: "custom wrapper path",
                        value: wrapper.to_string(),
                        error: error.to_string(),
                    }
                })?),
                None => None,
            },
            _ => None,
        };

        let custom_component_path = match field.custom_component {
            Some(component_path) => {
                Some(syn::parse_str::<Path>(component_path).map_err(|error| {
                    PrototypingError::InvalidPath {
                        kind: "custom component path",
                        value: component_path.to_string(),
                        error: error.to_string(),
                    }
                })?)
            },
            None => None,
        };

        let custom_shape_path = match field.custom_shape {
            Some(shape_path) => Some(syn::parse_str::<Path>(shape_path).map_err(|error| {
                PrototypingError::InvalidPath {
                    kind: "custom component shape path",
                    value: shape_path.to_string(),
                    error: error.to_string(),
                }
            })?),
            None => None,
        };

        Ok(Self {
            field,
            field_ident: format_ident!("{}", field.field_name),
            field_ident_pascal: format_ident!("{}", field.field_name_pascal()),
            field_ident_with_behaviour: format_ident!("{}", field.field_name_with_behaviour()),
            value_type,
            component_ident: format_ident!("{}", field.behaviour.component_name().to_pascal_case()),
            custom_shape_path,
            custom_component_path,
            custom_wrapper_path,
            list_item_struct_ident,
        })
    }

    pub fn raw(&self) -> &FieldVariant {
        self.field
    }

    pub fn behaviour(&self) -> &ComponentsBehaviour {
        &self.field.behaviour
    }

    pub fn layout(&self) -> &FieldLayout {
        &self.field.layout
    }

    pub fn field_name(&self) -> &'a str {
        self.field.field_name
    }

    pub fn field_ident(&self) -> &Ident {
        &self.field_ident
    }

    pub fn field_ident_pascal(&self) -> &Ident {
        &self.field_ident_pascal
    }

    pub fn field_ident_with_behaviour(&self) -> &Ident {
        &self.field_ident_with_behaviour
    }

    pub fn value_type(&self) -> &Type {
        &self.value_type
    }

    pub fn component_ident(&self) -> &Ident {
        &self.component_ident
    }

    pub fn optional(&self) -> bool {
        self.field.optional
    }

    pub fn value_holder_wraps_in_option(&self) -> bool {
        self.field.value_holder_wraps_in_option()
    }

    pub fn custom_value_binding(&self) -> bool {
        self.field.custom_value_binding
    }

    pub fn custom_component(&self) -> Option<&'a str> {
        self.field.custom_component
    }

    pub fn custom_shape_path(&self) -> Option<&Path> {
        self.custom_shape_path.as_ref()
    }

    pub fn custom_component_path(&self) -> Option<&Path> {
        self.custom_component_path.as_ref()
    }

    /// The wizard step hint (`step = "..."`) for this field, if any.
    /// Metadata-first: render order stays declaration order regardless.
    pub fn step(&self) -> Option<&'static str> {
        self.field.layout.step
    }

    /// The validated item-struct ident for nested list items
    /// (`list(item = nested(...))` with an `item_struct`), if any.
    pub fn list_item_struct(&self) -> Option<&Ident> {
        self.list_item_struct_ident.as_ref()
    }

    /// The validated wrapper type path for custom components
    /// (`custom(wrapper = ...)`) if any.
    pub fn custom_wrapper(&self) -> Option<&Path> {
        self.custom_wrapper_path.as_ref()
    }

    pub fn kebab_id(&self) -> String {
        self.field.kebab_id()
    }

    pub fn validation_rules(&self) -> &'static [&'static str] {
        self.field.validation_rules()
    }

    pub fn has_validation_rule(&self, rule: &str) -> bool {
        self.validation_rules().contains(&rule)
    }

    pub fn depends_on(&self) -> Option<&'static str> {
        self.field.depends_on()
    }

    /// The controlling sibling for this field's `required_if = <field>` rule,
    /// if any; the rule itself is enforced by the generated koruma validator.
    pub fn required_if(&self) -> Option<&'static str> {
        self.field.required_if()
    }

    /// Whether this field's validation errors are `Option<&Inner>` (an
    /// optional newtype/nested field whose *only* rule is the inner
    /// `NewtypeValidation`/`NestedValidation`): koruma then exposes the
    /// inner errors through the accessor itself. With any additional field
    /// validator (e.g. `required_if`, `EmailValidation`) koruma generates a
    /// wrapper error struct instead, whose errors are read via `.all()`
    /// directly — so extra rules disqualify the optional-inner shape.
    pub fn uses_optional_inner_validation_errors(&self) -> bool {
        self.optional()
            && self.validation_rules().len() == 1
            && (self.has_validation_rule("NewtypeValidation")
                || self.has_validation_rule("NestedValidation"))
    }

    pub fn suffixed_ident(&self, suffix: &str) -> Ident {
        format_ident!("{}_{}", self.field.field_name, suffix)
    }

    pub fn prefixed_ident(&self, prefix: &str) -> Ident {
        format_ident!("{}_{}", prefix, self.field.field_name)
    }

    pub fn event_handler_ident(&self, suffix: &str) -> Ident {
        format_ident!("on_{}_{}", self.field.field_name, suffix)
    }
}

#[derive(Default)]
pub struct GeneratedSubscription {
    pub calls: Vec<TokenStream>,
    pub handlers: Vec<TokenStream>,
}

impl GeneratedSubscription {
    pub fn is_empty(&self) -> bool {
        self.calls.is_empty() && self.handlers.is_empty()
    }
}

pub trait FieldCodeGenerator {
    fn generate_imports(&self, _field: &FieldVariant) -> Vec<ImportItem> {
        vec![]
    }

    fn generate_cx_new_call(
        &self,
        field: &ResolvedField<'_>,
        component: &GpuiFormShape,
    ) -> Option<TokenStream>;

    fn generate_field_initializers(
        &self,
        field: &ResolvedField<'_>,
        component: &GpuiFormShape,
    ) -> Option<TokenStream>;

    fn generate_render_child(
        &self,
        field: &ResolvedField<'_>,
        component: &GpuiFormShape,
    ) -> TokenStream;

    fn generate_focusable_cycle(
        &self,
        field: &ResolvedField<'_>,
        component: &GpuiFormShape,
    ) -> Option<TokenStream>;

    fn generate_subscription(
        &self,
        field: &ResolvedField<'_>,
        component: &GpuiFormShape,
    ) -> Option<GeneratedSubscription>;

    fn generate_post_subscription_initialization(
        &self,
        _field: &ResolvedField<'_>,
        _component: &GpuiFormShape,
    ) -> Option<TokenStream> {
        None
    }

    /// Extra `impl` members the scaffold needs for this field (the list
    /// row/add/remove controls), emitted next to the event handlers. Malformed
    /// metadata returns a [`PrototypingError`] instead of non-compiling tokens.
    fn generate_impl_members(
        &self,
        _field: &ResolvedField<'_>,
        _component: &GpuiFormShape,
    ) -> PrototypingResult<Vec<TokenStream>> {
        Ok(Vec::new())
    }

    /// A struct field on the scaffold itself (not the generated
    /// `<Name>FormFields`): nested fields host the nested form's scaffold as
    /// an `Entity<<Nested>Form>`.
    fn generate_scaffold_struct_field(
        &self,
        _field: &ResolvedField<'_>,
        _component: &GpuiFormShape,
    ) -> Option<TokenStream> {
        None
    }

    /// The `Self { ... }` initializer matching
    /// [`FieldCodeGenerator::generate_scaffold_struct_field`].
    fn generate_scaffold_struct_init(
        &self,
        _field: &ResolvedField<'_>,
        _component: &GpuiFormShape,
    ) -> Option<TokenStream> {
        None
    }
}

pub trait ShapeIdentities {
    fn struct_name(&self) -> &'static str;

    fn struct_name_ident(&self) -> syn::Ident {
        format_ident!("{}", self.struct_name())
    }

    fn struct_form_ident(&self) -> syn::Ident {
        format_ident!("{}Form", self.struct_name())
    }

    fn struct_form_components_ident(&self) -> syn::Ident {
        format_ident!("{}FormComponents", self.struct_name())
    }

    fn struct_form_fields_ident(&self) -> syn::Ident {
        format_ident!("{}FormFields", self.struct_name())
    }

    fn form_id_literal(&self) -> String {
        format!("{}-form", self.struct_name().to_snake_case())
    }
}

impl ShapeIdentities for GpuiFormShape {
    fn struct_name(&self) -> &'static str {
        self.struct_name
    }
}

pub fn generate_entity_creation(
    field: &ResolvedField<'_>,
    component: &GpuiFormShape,
) -> TokenStream {
    let form_components_struct_ident = component.struct_form_components_ident();
    let var_name_ident = field.field_ident_with_behaviour().clone();
    let fn_name_ident = var_name_ident.clone();

    quote! {
        let #var_name_ident =
            cx.new(|cx| #form_components_struct_ident::#fn_name_ident(window, cx));
    }
}

/// The statements a field's change handling appends to reset dependents —
/// every field whose `depends_on` names this one; empty tokens when none.
/// Holder values reset to `None`/`Default`; widget re-sync is app-authored.
pub fn dependent_reset_statements(
    field: &ResolvedField<'_>,
    component: &GpuiFormShape,
    receiver: &syn::Ident,
) -> TokenStream {
    component
        .components
        .iter()
        .filter(|dependent| dependent.depends_on() == Some(field.field_name()))
        .map(|dependent| {
            let dependent_ident = format_ident!("{}", dependent.field_name);
            let reset_value = if dependent.value_holder_wraps_in_option() {
                quote! { ::core::option::Option::None }
            } else {
                quote! { ::core::default::Default::default() }
            };
            quote! {
                #receiver.current_data.#dependent_ident = #reset_value;
            }
        })
        .collect()
}

pub fn generate_entity_field_initializer(field: &ResolvedField<'_>) -> TokenStream {
    let field_var_name_ident = field.field_ident_with_behaviour();
    quote! { #field_var_name_ident, }
}

pub fn generate_entity_focus(field: &ResolvedField<'_>) -> TokenStream {
    let field_var_name_ident = field.field_ident_with_behaviour();
    quote! {
        self.fields.#field_var_name_ident.focus_handle(cx),
    }
}

pub fn generate_text_value_prefill(field: &ResolvedField<'_>) -> TokenStream {
    let field_var_name_ident = field.field_ident_with_behaviour();
    let field_name_ident = field.field_ident();

    if field.value_holder_wraps_in_option() {
        quote! {
            if let Some(value) = current_data.#field_name_ident.as_ref() {
                #field_var_name_ident.update(cx, |state, cx| {
                    state.set_value(value.to_string(), window, cx);
                });
            }
        }
    } else {
        quote! {
            #field_var_name_ident.update(cx, |state, cx| {
                state.set_value(current_data.#field_name_ident.to_string(), window, cx);
            });
        }
    }
}

/// Text-parse call for a change handler: text.parse::<T>() normally,
/// but a leading-:: path (e.g. ::rust_decimal::Decimal in the source
/// crate) names an extern crate the scaffold consumer may not depend on
/// directly. Every caller assigns the result into the holder field (or
/// binds it straight into it), so the type is inferred from the target
/// and the absolute path is never named in generated code.
pub fn text_parse_call(field_type: &Type) -> TokenStream {
    let is_absolute =
        matches!(field_type, Type::Path(p) if p.qself.is_none() && p.path.leading_colon.is_some());
    if is_absolute {
        quote! { text.parse() }
    } else {
        quote! { text.parse::<#field_type>() }
    }
}

pub fn render_standard_field(
    field: &ResolvedField<'_>,
    component: &GpuiFormShape,
    child_tokens: TokenStream,
) -> TokenStream {
    let description_fn_tokens = generate_description_fn_tokens(field, component);
    let label_tokens = generate_label_tokens(field, component);

    quote! {
        .child(
            field()
                .label(#label_tokens)
                #description_fn_tokens
                .child(#child_tokens)
        )
    }
}

pub fn render_component_entity_field(
    field: &ResolvedField<'_>,
    component: &GpuiFormShape,
) -> TokenStream {
    let component_gpui_type = field.component_ident();
    let field_in_struct_name_ident = field.field_ident_with_behaviour();

    render_standard_field(
        field,
        component,
        quote! { #component_gpui_type::new(&self.fields.#field_in_struct_name_ident) },
    )
}

/// Label tokens for one field: an explicit `layout.label` hint verbatim, or a
/// `::rust_i18n::t!` lookup of the `<form>.<field>_label` key with the
/// title-cased field name as the miss fallback.
pub fn generate_label_tokens(
    field: &ResolvedField<'_>,
    component: &GpuiFormShape,
) -> proc_macro2::TokenStream {
    if let Some(label) = field.layout().label {
        quote! { #label }
    } else {
        localized_text_tokens(field, component, "label")
    }
}

pub(crate) fn localized_text_tokens(
    field: &ResolvedField<'_>,
    component: &GpuiFormShape,
    suffix: &str,
) -> proc_macro2::TokenStream {
    use heck::ToTitleCase as _;

    let fallback = field.field_name().to_title_case();
    localized_text_tokens_with_fallback(field, component, suffix, &fallback)
}

pub(crate) fn localized_text_tokens_with_fallback(
    field: &ResolvedField<'_>,
    component: &GpuiFormShape,
    suffix: &str,
    fallback: &str,
) -> proc_macro2::TokenStream {
    let key = format!(
        "{}.{}_{}",
        component.struct_name().to_snake_case(),
        field.field_name(),
        suffix
    );
    quote! {{
        let key: &str = #key;
        let translated = ::rust_i18n::t!(key);
        if &*translated == key {
            #fallback.to_string()
        } else {
            translated.into_owned()
        }
    }}
}

/// The i18n keys one form scaffold resolves, in field order:
/// `<form_snake>.<field>_label` / `<form_snake>.<field>_description` for every
/// field without an explicit `layout` override. List fields additionally
/// contribute `_item_label`, `_add` (unless overridden), `_remove`,
/// `_move_up` and `_move_down` keys.
pub fn collect_i18n_keys(component: &GpuiFormShape) -> Vec<String> {
    use heck::ToSnakeCase as _;

    let form_key = component.struct_name().to_snake_case();
    component
        .components
        .iter()
        .flat_map(|field| match &field.behaviour {
            ComponentsBehaviour::Nested(_) => {
                let mut keys = Vec::with_capacity(1);
                if field.layout.label.is_none() {
                    keys.push(format!("{form_key}.{}_label", field.field_name));
                }
                keys
            },
            ComponentsBehaviour::List(behaviour) => {
                let mut keys = Vec::with_capacity(6);
                if field.layout.label.is_none() {
                    keys.push(format!("{form_key}.{}_label", field.field_name));
                }
                keys.push(format!("{form_key}.{}_item_label", field.field_name));
                if behaviour.add_label.is_none() {
                    keys.push(format!("{form_key}.{}_add", field.field_name));
                }
                keys.push(format!("{form_key}.{}_remove", field.field_name));
                keys.push(format!("{form_key}.{}_move_up", field.field_name));
                keys.push(format!("{form_key}.{}_move_down", field.field_name));
                keys
            },
            _ => {
                let mut keys = Vec::with_capacity(2);
                if field.layout.label.is_none() {
                    keys.push(format!("{form_key}.{}_label", field.field_name));
                }
                if field.layout.description.is_none() {
                    keys.push(format!("{form_key}.{}_description", field.field_name));
                }
                keys
            },
        })
        .collect()
}

pub fn generate_description_fn_tokens(
    field: &ResolvedField<'_>,
    component: &GpuiFormShape,
) -> proc_macro2::TokenStream {
    let field_name_ident = field.field_ident();

    // `.to_string()` unifies the layout literal (`&'static str`) with the
    // localized lookup (`String`) so the `description.clone()` inside the
    // `move` closure is a real clone, not a noop reference copy.
    let description_tokens = if let Some(description) = field.layout().description {
        quote! { #description.to_string() }
    } else {
        localized_text_tokens(field, component, "description")
    };

    let field_has_validations = !field.validation_rules().is_empty() && component.has_koruma();
    let uses_optional_inner_validation_errors = field.uses_optional_inner_validation_errors();
    let error_tokens = if field_has_validations {
        // Render via Debug, not Display: koruma-generated validator enums
        // only implement Display when the source struct also derives
        // `KorumaAllDisplay` (opt-in, e.g. fluent forms), while Debug is
        // always derived. The scaffold is a starting point to localize.
        let conversion_tokens = quote! { format!("{v:?}") };

        if uses_optional_inner_validation_errors {
            quote! {
                validation_errors
                    .as_ref()
                    .and_then(|e| e.#field_name_ident())
                    .map(|inner_error| inner_error.all())
                    .filter(|errs| !errs.is_empty())
                    .map(|errs| {
                        errs.iter()
                            .map(|v| #conversion_tokens)
                            .collect::<Vec<_>>()
                            .join("\n")
                    })
            }
        } else {
            quote! {{
                validation_errors.as_ref().and_then(|e| {
                    let errs = e.#field_name_ident().all();
                    if errs.is_empty() {
                        None
                    } else {
                        Some(
                            errs.iter()
                                .map(|v| #conversion_tokens)
                                .collect::<Vec<_>>()
                            .join("\n"),
                        )
                    }
                })
            }}
        }
    } else {
        quote! {{ None }}
    };
    let error_color_tokens = quote! { cx.theme().danger };

    if !field_has_validations {
        quote! {
            .description_fn({
                let description = #description_tokens;
                move |_, _| {
                    div()
                        .flex()
                        .flex_col()
                        .gap_1()
                        .child(div().child(description.clone()))
                }
            })
        }
    } else {
        quote! {
            .description_fn({
                let description = #description_tokens;
                let error = #error_tokens;
                let error_color = #error_color_tokens;
                move |_, _| {
                    div()
                        .flex()
                        .flex_col()
                        .gap_1()
                        .child(div().child(description.clone()))
                        .when(error.is_some(), |this| {
                            this.child(
                                div()
                                    .text_color(error_color)
                                    .child(error.clone().unwrap_or_default()),
                            )
                        })
                }
            })
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{ResolvedField, generate_description_fn_tokens, generate_label_tokens};
    use gpui_form_schema::{
        components::ComponentsBehaviour,
        layout::{FieldLayout, LayoutWidth},
        registry::{FieldVariant, GpuiFormShape},
    };

    fn compact(input: &str) -> String {
        input.chars().filter(|c| !c.is_whitespace()).collect()
    }

    #[test]
    fn label_uses_layout_label_when_present() {
        const LAYOUT: FieldLayout = FieldLayout::new().with_label(Some("Enable experiments"));
        const FIELDS: [FieldVariant; 1] = [FieldVariant::new(
            "enable_experimental",
            "bool",
            false,
            ComponentsBehaviour::Switch,
        )
        .with_layout(LAYOUT)];
        const SHAPE: GpuiFormShape = GpuiFormShape::new("Demo", &FIELDS, "src/demo.rs", false);

        let field = ResolvedField::new(&FIELDS[0]).expect("field metadata should parse");
        let tokens = generate_label_tokens(&field, &SHAPE).to_string();

        assert!(
            tokens.contains("Enable experiments"),
            "explicit layout.label should be used as the label: {tokens}"
        );
        assert!(
            !tokens.contains("Enable Experimental"),
            "title-cased fallback must not be used when layout.label is set: {tokens}"
        );
    }

    #[test]
    fn label_falls_back_to_field_name_title_case_when_absent() {
        const FIELDS: [FieldVariant; 1] = [FieldVariant::new(
            "enable_experimental",
            "bool",
            false,
            ComponentsBehaviour::Switch,
        )];
        const SHAPE: GpuiFormShape = GpuiFormShape::new("Demo", &FIELDS, "src/demo.rs", false);

        let field = ResolvedField::new(&FIELDS[0]).expect("field metadata should parse");
        let tokens = generate_label_tokens(&field, &SHAPE).to_string();

        assert!(
            tokens.contains("Enable Experimental"),
            "field name should be title-cased as the fallback label: {tokens}"
        );
    }

    #[test]
    fn description_uses_layout_description_when_present() {
        const LAYOUT: FieldLayout =
            FieldLayout::new().with_description(Some("Toggles unreleased features"));
        const FIELDS: [FieldVariant; 1] = [FieldVariant::new(
            "enable_experimental",
            "bool",
            false,
            ComponentsBehaviour::Switch,
        )
        .with_layout(LAYOUT)];
        const SHAPE: GpuiFormShape = GpuiFormShape::new("Demo", &FIELDS, "src/demo.rs", false);

        let field = ResolvedField::new(&FIELDS[0]).expect("field metadata should parse");
        let tokens = generate_description_fn_tokens(&field, &SHAPE).to_string();

        assert!(
            tokens.contains("Toggles unreleased features"),
            "explicit layout.description should be used as the description hint: {tokens}"
        );
        assert!(
            !tokens.contains("Enable Experimental"),
            "title-cased fallback must not be used when layout.description is set: {tokens}"
        );
    }

    #[test]
    fn description_falls_back_to_field_name_title_case_when_absent() {
        const FIELDS: [FieldVariant; 1] = [FieldVariant::new(
            "enable_experimental",
            "bool",
            false,
            ComponentsBehaviour::Switch,
        )];
        const SHAPE: GpuiFormShape = GpuiFormShape::new("Demo", &FIELDS, "src/demo.rs", false);

        let field = ResolvedField::new(&FIELDS[0]).expect("field metadata should parse");
        let tokens = generate_description_fn_tokens(&field, &SHAPE).to_string();

        assert!(
            tokens.contains("Enable Experimental"),
            "field name should be title-cased as the fallback description: {tokens}"
        );
    }

    #[test]
    fn label_emits_rust_i18n_lookup_with_form_namespaced_key() {
        const FIELDS: [FieldVariant; 1] = [FieldVariant::new(
            "enable_experimental",
            "bool",
            false,
            ComponentsBehaviour::Switch,
        )];
        const SHAPE: GpuiFormShape = GpuiFormShape::new("Demo", &FIELDS, "src/demo.rs", false);

        let field = ResolvedField::new(&FIELDS[0]).expect("field metadata should parse");
        let tokens = generate_label_tokens(&field, &SHAPE).to_string();

        assert!(
            tokens.contains(r#"let key : & str = "demo.enable_experimental_label""#),
            "label lookup should target the <form>.<field>_label key: {tokens}"
        );
        assert!(
            tokens.contains(":: rust_i18n :: t ! (key)"),
            "label should resolve through ::rust_i18n::t!: {tokens}"
        );
    }

    #[test]
    fn description_emits_form_namespaced_description_key() {
        const FIELDS: [FieldVariant; 1] = [FieldVariant::new(
            "enable_experimental",
            "bool",
            false,
            ComponentsBehaviour::Switch,
        )];
        const SHAPE: GpuiFormShape = GpuiFormShape::new("Demo", &FIELDS, "src/demo.rs", false);

        let field = ResolvedField::new(&FIELDS[0]).expect("field metadata should parse");
        let tokens = generate_description_fn_tokens(&field, &SHAPE).to_string();

        assert!(
            tokens.contains(r#"let key : & str = "demo.enable_experimental_description""#),
            "description lookup should target the <form>.<field>_description key: {tokens}"
        );
        assert!(
            tokens.contains(":: rust_i18n :: t ! (key)"),
            "description should resolve through ::rust_i18n::t!: {tokens}"
        );
    }

    #[test]
    fn description_renders_validation_errors_via_debug() {
        const VALIDATIONS: &[&str] = &["EmailValidation"];
        const FIELDS: [FieldVariant; 1] =
            [
                FieldVariant::new("email", "String", false, ComponentsBehaviour::Input)
                    .with_validations(VALIDATIONS),
            ];
        const SHAPE: GpuiFormShape = GpuiFormShape::new("Demo", &FIELDS, "src/demo.rs", true);

        let field = ResolvedField::new(&FIELDS[0]).expect("field metadata should parse");
        let compact = compact(&generate_description_fn_tokens(&field, &SHAPE).to_string());

        assert!(
            compact.contains(".map(|v|format!(\"{v:?}\"))"),
            "validation issues should render through Debug (always derived by koruma), not Display (opt-in KorumaAllDisplay): {compact}"
        );
        assert!(
            !compact.contains("localize("),
            "no localize() calls may remain in emitted error rendering: {compact}"
        );
    }

    #[test]
    fn collect_i18n_keys_lists_label_and_description_per_unoverridden_aspect() {
        const LAYOUT: FieldLayout = FieldLayout::new().with_label(Some("Username"));
        const FIELDS: [FieldVariant; 2] = [
            FieldVariant::new("username", "String", false, ComponentsBehaviour::Input)
                .with_layout(LAYOUT),
            FieldVariant::new("age", "u32", false, ComponentsBehaviour::Input),
        ];
        const SHAPE: GpuiFormShape = GpuiFormShape::new("Demo", &FIELDS, "src/demo.rs", false);

        let keys = super::collect_i18n_keys(&SHAPE);

        assert_eq!(
            keys,
            vec![
                "demo.username_description".to_string(),
                "demo.age_label".to_string(),
                "demo.age_description".to_string(),
            ],
            "a layout.label override suppresses only the label key; description keys stay"
        );
    }

    #[test]
    fn resolved_field_layout_accessor_returns_field_layout() {
        const LAYOUT: FieldLayout = FieldLayout::new()
            .with_section(Some("Account"))
            .with_label(Some("Username"))
            .with_width(LayoutWidth::Half);
        const FIELDS: [FieldVariant; 1] =
            [
                FieldVariant::new("username", "String", false, ComponentsBehaviour::Input)
                    .with_layout(LAYOUT),
            ];
        const SHAPE: GpuiFormShape = GpuiFormShape::new("Demo", &FIELDS, "src/demo.rs", false);

        let _ = SHAPE;
        let field = ResolvedField::new(&FIELDS[0]).expect("field metadata should parse");
        let layout = field.layout();

        assert_eq!(layout.section, Some("Account"));
        assert_eq!(layout.label, Some("Username"));
        assert_eq!(layout.width, LayoutWidth::Half);
        assert!(!layout.is_empty());
    }

    #[test]
    fn resolved_field_step_accessor_returns_layout_step() {
        const LAYOUT: FieldLayout = FieldLayout::new().with_step(Some("Account"));
        const FIELDS: [FieldVariant; 1] =
            [
                FieldVariant::new("username", "String", false, ComponentsBehaviour::Input)
                    .with_layout(LAYOUT),
            ];

        let field = ResolvedField::new(&FIELDS[0]).expect("field metadata should parse");

        assert_eq!(field.step(), Some("Account"));
        assert!(field.list_item_struct().is_none());
        assert!(field.custom_wrapper().is_none());
    }

    #[test]
    fn resolved_field_rejects_malformed_list_item_struct_and_custom_wrapper() {
        const BAD_LIST: [FieldVariant; 1] = [FieldVariant::new(
            "contacts",
            "Vec<Contact>",
            false,
            ComponentsBehaviour::List(gpui_form_schema::components::ListBehaviour {
                item: gpui_form_schema::components::ComponentKind::Nested,
                item_struct: Some("My Contact"),
                add_label: None,
            }),
        )];

        let error = match ResolvedField::new(&BAD_LIST[0]) {
            Ok(_) => panic!("malformed list item_struct must return a typed error"),
            Err(error) => error,
        };

        assert_eq!(
            error,
            crate::error::PrototypingError::InvalidIdentifier {
                kind: "list item struct",
                value: "My Contact".to_string(),
            },
            "unexpected error: {error:?}"
        );

        const BAD_WRAPPER: [FieldVariant; 1] = [FieldVariant::new(
            "tags",
            "Vec<String>",
            false,
            ComponentsBehaviour::Custom(gpui_form_schema::components::CustomComponentBehaviour {
                display_name: None,
                clearable: false,
                suggested_imports: &[],
                render_hint: gpui_form_schema::components::CustomRenderHint::Default,
                wrapper: Some("crate::My Wrapper"),
            }),
        )];

        let error = match ResolvedField::new(&BAD_WRAPPER[0]) {
            Ok(_) => panic!("malformed custom wrapper path must return a typed error"),
            Err(error) => error,
        };

        assert!(
            matches!(
                error,
                crate::error::PrototypingError::InvalidPath {
                    kind: "custom wrapper path",
                    ..
                }
            ),
            "unexpected error: {error:?}"
        );
    }

    #[test]
    fn description_uses_direct_all_for_non_optional_newtype_errors() {
        const VALIDATIONS: &[&str] = &["NewtypeValidation"];
        const FIELDS: [FieldVariant; 1] =
            [
                FieldVariant::new("index", "Age", false, ComponentsBehaviour::Input)
                    .with_validations(VALIDATIONS),
            ];
        const SHAPE: GpuiFormShape = GpuiFormShape::new("Demo", &FIELDS, "src/demo.rs", true);

        let field = ResolvedField::new(&FIELDS[0]).expect("field metadata should parse");
        let compact = compact(&generate_description_fn_tokens(&field, &SHAPE).to_string());

        assert!(
            compact.contains("leterrs=e.index().all();"),
            "non-optional newtype errors should keep direct .all() access: {compact}"
        );
        assert!(
            !compact.contains("e.index().and_then(|inner_error|"),
            "non-optional newtype errors should not be treated as optional: {compact}"
        );
    }

    #[test]
    fn description_unwraps_optional_newtype_inner_errors_before_all() {
        const VALIDATIONS: &[&str] = &["NewtypeValidation"];
        const FIELDS: [FieldVariant; 1] =
            [
                FieldVariant::new("age", "Age", true, ComponentsBehaviour::Input)
                    .with_validations(VALIDATIONS),
            ];
        const SHAPE: GpuiFormShape = GpuiFormShape::new("Demo", &FIELDS, "src/demo.rs", true);

        let field = ResolvedField::new(&FIELDS[0]).expect("field metadata should parse");
        let compact = compact(&generate_description_fn_tokens(&field, &SHAPE).to_string());

        assert!(
            compact.contains(
                "validation_errors.as_ref().and_then(|e|e.age()).map(|inner_error|inner_error.all()).filter(|errs|!errs.is_empty()).map(|errs|{"
            ),
            "optional newtype errors should map/filter the inner errors before rendering: {compact}"
        );
    }

    #[test]
    fn description_unwraps_optional_nested_inner_errors_before_all() {
        const VALIDATIONS: &[&str] = &["NestedValidation"];
        const FIELDS: [FieldVariant; 1] =
            [
                FieldVariant::new("address", "Address", true, ComponentsBehaviour::Input)
                    .with_validations(VALIDATIONS),
            ];
        const SHAPE: GpuiFormShape = GpuiFormShape::new("Demo", &FIELDS, "src/demo.rs", true);

        let field = ResolvedField::new(&FIELDS[0]).expect("field metadata should parse");
        let compact = compact(&generate_description_fn_tokens(&field, &SHAPE).to_string());

        assert!(
            compact.contains(
                "validation_errors.as_ref().and_then(|e|e.address()).map(|inner_error|inner_error.all()).filter(|errs|!errs.is_empty()).map(|errs|{"
            ),
            "optional nested errors should map/filter the inner errors before rendering: {compact}"
        );
    }

    #[test]
    fn optional_inner_validation_errors_require_the_inner_rule_to_be_the_only_rule() {
        const ONLY_NEWTYPE: &[&str] = &["NewtypeValidation"];
        const NEWTYPE_WITH_FIELD_RULE: &[&str] = &["NewtypeValidation", "EmailValidation"];
        const ONLY_NESTED: &[&str] = &["NestedValidation"];
        const NESTED_WITH_FIELD_RULE: &[&str] = &["NestedValidation", "LengthValidation"];

        const FIELDS: [FieldVariant; 5] = [
            FieldVariant::new("age", "Age", true, ComponentsBehaviour::Input)
                .with_validations(ONLY_NEWTYPE),
            FieldVariant::new("score", "Score", true, ComponentsBehaviour::Input)
                .with_validations(NEWTYPE_WITH_FIELD_RULE),
            FieldVariant::new("home", "Address", true, ComponentsBehaviour::Input)
                .with_validations(ONLY_NESTED),
            FieldVariant::new("work", "Address", true, ComponentsBehaviour::Input)
                .with_validations(NESTED_WITH_FIELD_RULE),
            FieldVariant::new("level", "Age", false, ComponentsBehaviour::Input)
                .with_validations(ONLY_NEWTYPE),
        ];

        let resolved: Vec<_> = FIELDS
            .iter()
            .map(|field| ResolvedField::new(field).expect("field metadata should parse"))
            .collect();

        assert!(
            resolved[0].uses_optional_inner_validation_errors(),
            "optional + only NewtypeValidation keeps the Option<&Inner> shape"
        );
        assert!(
            !resolved[1].uses_optional_inner_validation_errors(),
            "an extra field validator makes koruma generate a wrapper error struct, not Option<&Inner>"
        );
        assert!(
            resolved[2].uses_optional_inner_validation_errors(),
            "optional + only NestedValidation keeps the Option<&Inner> shape"
        );
        assert!(
            !resolved[3].uses_optional_inner_validation_errors(),
            "an extra field validator on a nested field also yields a wrapper error struct"
        );
        assert!(
            !resolved[4].uses_optional_inner_validation_errors(),
            "non-optional fields never use the optional-inner shape"
        );

        const SHAPE: GpuiFormShape = GpuiFormShape::new("Demo", &FIELDS, "src/demo.rs", true);
        let wrapper_compact =
            compact(&generate_description_fn_tokens(&resolved[1], &SHAPE).to_string());
        assert!(
            wrapper_compact.contains("leterrs=e.score().all();"),
            "wrapper-struct errors are read via direct .all(): {wrapper_compact}"
        );
        assert!(
            !wrapper_compact.contains("e.score().and_then(|inner_error|"),
            "wrapper-struct errors must not be unwrapped as Option<&Inner>: {wrapper_compact}"
        );
    }

    #[test]
    fn collect_i18n_keys_list_fields_use_index_free_item_keys() {
        const FIELDS: [FieldVariant; 1] = [FieldVariant::new(
            "tags",
            "Vec<String>",
            false,
            ComponentsBehaviour::List(gpui_form_schema::components::ListBehaviour {
                item: gpui_form_schema::components::ComponentKind::Input,
                item_struct: None,
                add_label: None,
            }),
        )];
        const SHAPE: GpuiFormShape =
            GpuiFormShape::new("PostEditor", &FIELDS, "src/demo.rs", false);

        let keys = super::collect_i18n_keys(&SHAPE);

        assert_eq!(
            keys,
            vec![
                "post_editor.tags_label".to_string(),
                "post_editor.tags_item_label".to_string(),
                "post_editor.tags_add".to_string(),
                "post_editor.tags_remove".to_string(),
                "post_editor.tags_move_up".to_string(),
                "post_editor.tags_move_down".to_string(),
            ],
            "list keys must be the group/item/add/remove/move set — no per-index keys"
        );
    }

    #[test]
    fn collect_i18n_keys_nested_fields_use_one_group_label_key() {
        const FIELDS: [FieldVariant; 1] = [FieldVariant::new(
            "address",
            "Address",
            false,
            ComponentsBehaviour::Nested(gpui_form_schema::components::NestedBehaviour {
                form_struct: "Address",
            }),
        )];
        const SHAPE: GpuiFormShape =
            GpuiFormShape::new("PostEditor", &FIELDS, "src/demo.rs", false);

        let keys = super::collect_i18n_keys(&SHAPE);

        assert_eq!(
            keys,
            vec!["post_editor.address_label".to_string()],
            "the nested group contributes only its label key; the nested form's own keys live in its own scaffold"
        );
    }

    #[test]
    fn collect_i18n_keys_composed_fields_respect_label_overrides() {
        const LAYOUT: FieldLayout = FieldLayout::new().with_label(Some("Where you live"));
        const FIELDS: [FieldVariant; 1] = [FieldVariant::new(
            "address",
            "Address",
            false,
            ComponentsBehaviour::Nested(gpui_form_schema::components::NestedBehaviour {
                form_struct: "Address",
            }),
        )
        .with_layout(LAYOUT)];
        const SHAPE: GpuiFormShape = GpuiFormShape::new("Demo", &FIELDS, "src/demo.rs", false);

        assert!(
            super::collect_i18n_keys(&SHAPE).is_empty(),
            "a layout.label override suppresses the composed group's label key too"
        );
    }

    #[test]
    fn list_generator_emits_row_scaffolding_over_holder_ops() {
        const FIELDS: [FieldVariant; 1] = [FieldVariant::new(
            "tags",
            "Vec<String>",
            false,
            ComponentsBehaviour::List(gpui_form_schema::components::ListBehaviour {
                item: gpui_form_schema::components::ComponentKind::Input,
                item_struct: None,
                add_label: None,
            }),
        )];
        const SHAPE: GpuiFormShape = GpuiFormShape::new(
            "PostEditor",
            &FIELDS,
            "examples/some-lib/src/demo.rs",
            false,
        );

        let generator = super::list::ListCodeGenerator;
        let field = ResolvedField::new(&FIELDS[0]).expect("field metadata should parse");
        use super::FieldCodeGenerator as _;

        let members = generator
            .generate_impl_members(&field, &SHAPE)
            .expect("Vec<T> list metadata should generate impl members");
        assert_eq!(members.len(), 1, "one list-control helper per field");
        let compact = compact(&members[0].to_string());

        assert!(
            compact.contains("fntags_list_control(&self,cx:&mutContext<Self>)->implIntoElement"),
            "the control helper is a render-path method: {compact}"
        );
        assert!(
            compact.contains("self.current_data.tags_items().iter().enumerate()"),
            "rows iterate the generated items() accessor: {compact}"
        );
        assert!(
            compact.contains("this.current_data.remove_tags(index);"),
            "row Remove buttons call remove_<field>(index): {compact}"
        );
        assert!(
            compact.contains("ifindex>0{this.current_data.move_tags(index,index-1);}"),
            "row Move Up buttons call move_<field>(index, index - 1) guarded by index > 0: {compact}"
        );
        assert!(
            compact.contains(
                "ifindex+1<this.current_data.tags_items().len(){this.current_data.move_tags(index,index+1);}"
            ),
            "row Move Down buttons call move_<field>(index, index + 1) guarded by the list length: {compact}"
        );
        assert!(
            compact.contains("this.current_data.add_tags("),
            "the Add button calls add_<field>(..): {compact}"
        );
        assert!(
            compact.contains("add_tags(::core::default::Default::default())"),
            "Add appends an inferred default item (no item type named): {compact}"
        );
        assert!(
            !compact.contains("<Stringas::core::default::Default>::default()"),
            "scalar Add must not name the item type in a qualified default: {compact}"
        );
        assert!(
            compact.contains("cx.notify();"),
            "mutations notify the scaffold view: {compact}"
        );
        assert!(
            generator.generate_cx_new_call(&field, &SHAPE).is_none(),
            "v1 list rows create no entities"
        );
    }

    #[test]
    fn list_generator_rejects_non_vec_value_types_with_a_typed_error() {
        const FIELDS: [FieldVariant; 1] = [FieldVariant::new(
            "tags",
            "String",
            false,
            ComponentsBehaviour::List(gpui_form_schema::components::ListBehaviour {
                item: gpui_form_schema::components::ComponentKind::Input,
                item_struct: None,
                add_label: None,
            }),
        )];
        const SHAPE: GpuiFormShape = GpuiFormShape::new(
            "PostEditor",
            &FIELDS,
            "examples/some-lib/src/demo.rs",
            false,
        );

        let generator = super::list::ListCodeGenerator;
        let field = ResolvedField::new(&FIELDS[0]).expect("field metadata should parse");
        use super::FieldCodeGenerator as _;

        let error = generator
            .generate_impl_members(&field, &SHAPE)
            .expect_err("non-Vec list metadata must return the typed error, not c_void tokens");

        assert_eq!(
            error,
            crate::error::PrototypingError::InvalidListValueType {
                field_name: "tags".to_string(),
                value: "String".to_string(),
            },
            "the fallback must be the typed error, never emitting <c_void as Default>::default()"
        );
    }

    #[test]
    fn list_generator_extracts_nested_vec_item_types() {
        const FIELDS: [FieldVariant; 1] = [FieldVariant::new(
            "matrix",
            "Vec<Option<String>>",
            false,
            ComponentsBehaviour::List(gpui_form_schema::components::ListBehaviour {
                item: gpui_form_schema::components::ComponentKind::Input,
                item_struct: None,
                add_label: None,
            }),
        )];
        const SHAPE: GpuiFormShape = GpuiFormShape::new(
            "PostEditor",
            &FIELDS,
            "examples/some-lib/src/demo.rs",
            false,
        );

        let generator = super::list::ListCodeGenerator;
        let field = ResolvedField::new(&FIELDS[0]).expect("field metadata should parse");
        use super::FieldCodeGenerator as _;

        let members = generator
            .generate_impl_members(&field, &SHAPE)
            .expect("Vec<Option<String>> is a legal list value type");
        let compact = compact(&members[0].to_string());

        assert!(
            compact.contains("add_matrix(::core::default::Default::default())"),
            "the Add button must append an inferred default of the inner item type, not the Vec: {compact}"
        );
        assert!(
            !compact.contains("Option<String>as::core::default::Default"),
            "the Add button must not name the inner item type in a qualified default: {compact}"
        );
    }

    #[test]
    fn list_generator_emits_the_add_label_override_verbatim() {
        const LBEHAVIOUR: gpui_form_schema::components::ListBehaviour =
            gpui_form_schema::components::ListBehaviour {
                item: gpui_form_schema::components::ComponentKind::Input,
                item_struct: None,
                add_label: Some("Add another tag"),
            };
        const FIELDS: [FieldVariant; 1] = [FieldVariant::new(
            "tags",
            "Vec<String>",
            false,
            ComponentsBehaviour::List(LBEHAVIOUR),
        )];
        const SHAPE: GpuiFormShape = GpuiFormShape::new(
            "PostEditor",
            &FIELDS,
            "examples/some-lib/src/demo.rs",
            false,
        );

        let generator = super::list::ListCodeGenerator;
        let field = ResolvedField::new(&FIELDS[0]).expect("field metadata should parse");
        use super::FieldCodeGenerator as _;

        let members = generator
            .generate_impl_members(&field, &SHAPE)
            .expect("Vec<T> list metadata should generate impl members");
        let compact = compact(&members[0].to_string());

        assert!(
            compact.contains(r#""Addanothertag".to_string()"#),
            "the Add button must carry the override verbatim: {compact}"
        );
        assert!(
            !compact.contains("tags_add"),
            "the localized add lookup must be skipped when the override is set: {compact}"
        );
        assert!(
            compact.contains("post_editor.tags_remove"),
            "the Remove button keeps its localized lookup: {compact}"
        );
    }

    #[test]
    fn list_button_labels_fall_back_to_action_words_on_locale_miss() {
        const FIELDS: [FieldVariant; 1] = [FieldVariant::new(
            "tags",
            "Vec<String>",
            false,
            ComponentsBehaviour::List(gpui_form_schema::components::ListBehaviour {
                item: gpui_form_schema::components::ComponentKind::Input,
                item_struct: None,
                add_label: None,
            }),
        )];
        const SHAPE: GpuiFormShape = GpuiFormShape::new(
            "PostEditor",
            &FIELDS,
            "examples/some-lib/src/demo.rs",
            false,
        );

        let field = ResolvedField::new(&FIELDS[0]).expect("field metadata should parse");

        let add_fallback = super::localized_text_tokens_with_fallback(&field, &SHAPE, "add", "Add");
        let remove_fallback =
            super::localized_text_tokens_with_fallback(&field, &SHAPE, "remove", "Remove");
        let add = compact(&add_fallback.to_string());
        let remove = compact(&remove_fallback.to_string());

        assert!(
            add.contains(r#""Add".to_string()"#) && add.contains("post_editor.tags_add"),
            "the Add button must resolve tags_add and fall back to the action word: {add}"
        );
        assert!(
            !add.contains("Tags"),
            "the Add button must not fall back to the title-cased field name: {add}"
        );
        assert!(
            remove.contains(r#""Remove".to_string()"#)
                && remove.contains("post_editor.tags_remove"),
            "the Remove button must resolve tags_remove and fall back to the action word: {remove}"
        );
        assert!(
            !remove.contains("Tags"),
            "the Remove button must not fall back to the title-cased field name: {remove}"
        );
        let item_label =
            compact(&super::localized_text_tokens(&field, &SHAPE, "item_label").to_string());
        assert!(
            item_label.contains(r#""Tags".to_string()"#),
            "the item label keeps the title-cased field-name fallback: {item_label}"
        );
    }

    #[test]
    fn collect_i18n_keys_list_fields_skip_add_key_when_add_label_overridden() {
        const LBEHAVIOUR: gpui_form_schema::components::ListBehaviour =
            gpui_form_schema::components::ListBehaviour {
                item: gpui_form_schema::components::ComponentKind::Input,
                item_struct: None,
                add_label: Some("Add another tag"),
            };
        const FIELDS: [FieldVariant; 1] = [FieldVariant::new(
            "tags",
            "Vec<String>",
            false,
            ComponentsBehaviour::List(LBEHAVIOUR),
        )];
        const SHAPE: GpuiFormShape =
            GpuiFormShape::new("PostEditor", &FIELDS, "src/demo.rs", false);

        let keys = super::collect_i18n_keys(&SHAPE);

        assert_eq!(
            keys,
            vec![
                "post_editor.tags_label".to_string(),
                "post_editor.tags_item_label".to_string(),
                "post_editor.tags_remove".to_string(),
                "post_editor.tags_move_up".to_string(),
                "post_editor.tags_move_down".to_string(),
            ],
            "an add_label override suppresses only the _add key, like layout.label does"
        );
    }

    #[test]
    fn nested_generator_emits_bordered_group_over_the_nested_scaffold() {
        const FIELDS: [FieldVariant; 1] = [FieldVariant::new(
            "address",
            "Address",
            false,
            ComponentsBehaviour::Nested(gpui_form_schema::components::NestedBehaviour {
                form_struct: "Address",
            }),
        )];
        const SHAPE: GpuiFormShape = GpuiFormShape::new(
            "PostEditor",
            &FIELDS,
            "examples/some-lib/src/demo.rs",
            false,
        );

        let generator = super::nested::NestedCodeGenerator;
        let field = ResolvedField::new(&FIELDS[0]).expect("field metadata should parse");
        use super::FieldCodeGenerator as _;

        let new_call = generator
            .generate_cx_new_call(&field, &SHAPE)
            .expect("nested fields host the nested form's scaffold entity");
        let new_call = compact(&new_call.to_string());
        assert!(
            new_call.contains("letaddress_nested_form=cx.new(|cx|AddressForm::new(window,cx));"),
            "the scaffold creates the nested form's entity: {new_call}"
        );

        let render = compact(&generator.generate_render_child(&field, &SHAPE).to_string());
        assert!(
            render.contains(".border_1()") && render.contains(".rounded_md()"),
            "the group is bordered: {render}"
        );
        assert!(
            render.contains("address_nested_form.clone()"),
            "the group hosts the nested form entity: {render}"
        );

        let scaffold_field = generator
            .generate_scaffold_struct_field(&field, &SHAPE)
            .expect("scaffold-level struct field");
        assert!(
            compact(&scaffold_field.to_string())
                .contains("address_nested_form:Entity<AddressForm>,"),
            "the entity lives on the scaffold struct: {scaffold_field}"
        );

        assert!(
            generator.generate_subscription(&field, &SHAPE).is_none(),
            "nested manages its own subscriptions"
        );

        let imports = generator.generate_imports(&FIELDS[0]);
        assert_eq!(
            imports.len(),
            2,
            "the nested form scaffold and v_flex are imported"
        );
        assert!(imports.iter().any(|i| i.path.contains("v_flex")));
    }
}

use gpui_form_schema::registry::GpuiFormShape;
use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use std::path::Path;

use crate::error::{PrototypingError, PrototypingResult};
use crate::implementations::{
    GeneratedSubscription, ResolvedField, ShapeIdentities as _, collect_i18n_keys, field_generator,
};
use crate::imports::{Alias, ImportItem, ImportSet};

const FRAGMENT_IMPORTS: &[ImportItem] = &[
    ImportItem::path("::gpui::div"),
    ImportItem::aliased("::gpui::prelude::FluentBuilder", Alias::Anonymous),
    ImportItem::aliased("::gpui_kit::component::ActiveTheme", Alias::Anonymous),
    ImportItem::path("::gpui_kit::component::form::field"),
];

const SUBSCRIPTION_IMPORTS: &[ImportItem] = &[ImportItem::path("::gpui::Subscription")];

struct GeneratedField<'a> {
    imports: Vec<ImportItem>,
    cx_new_call: Option<TokenStream>,
    field_initializer: Option<TokenStream>,
    render_child: TokenStream,
    subscription: Option<GeneratedSubscription>,
    post_subscription_initialization: Option<TokenStream>,
    impl_members: Vec<TokenStream>,
    scaffold_struct_field: Option<TokenStream>,
    scaffold_struct_init: Option<TokenStream>,
    _resolved: ResolvedField<'a>,
}

fn parse_ident(kind: &'static str, value: &str) -> PrototypingResult<syn::Ident> {
    syn::parse_str::<syn::Ident>(value).map_err(|_| PrototypingError::InvalidIdentifier {
        kind,
        value: value.to_string(),
    })
}

pub struct FormShapeAdapter<'a> {
    pub shape_data: &'a GpuiFormShape,
}

impl<'a> FormShapeAdapter<'a> {
    pub fn new(shape_data: &'a GpuiFormShape) -> Self {
        Self { shape_data }
    }

    fn validate_shape_data(&self) -> PrototypingResult<()> {
        let data = self.shape_data;

        parse_ident("struct name", data.struct_name)?;
        parse_ident("generated form ident", &format!("{}Form", data.struct_name))?;
        parse_ident(
            "generated form fields ident",
            &format!("{}FormFields", data.struct_name),
        )?;
        parse_ident(
            "generated form value holder ident",
            &format!("{}FormValueHolder", data.struct_name),
        )?;

        source_module_path(data.source_path)?;

        Ok(())
    }

    fn collect_fields(&self) -> PrototypingResult<Vec<GeneratedField<'a>>> {
        self.shape_data
            .components
            .iter()
            .map(|field| {
                parse_ident("field name", field.field_name)?;
                parse_ident("field pascal ident", &field.field_name_pascal())?;
                parse_ident("field component ident", &field.field_name_with_behaviour())?;

                let resolved = ResolvedField::new(field)?;
                let generator = field_generator(resolved.behaviour());
                let imports = generator.generate_imports(field);
                let subscription = if field.subscribable() {
                    generator.generate_subscription(&resolved, self.shape_data)
                } else {
                    None
                };

                Ok(GeneratedField {
                    imports,
                    cx_new_call: generator.generate_cx_new_call(&resolved, self.shape_data),
                    field_initializer: generator
                        .generate_field_initializers(&resolved, self.shape_data),
                    render_child: generator.generate_render_child(&resolved, self.shape_data),
                    subscription,
                    post_subscription_initialization: generator
                        .generate_post_subscription_initialization(&resolved, self.shape_data),
                    impl_members: generator.generate_impl_members(&resolved, self.shape_data)?,
                    scaffold_struct_field: generator
                        .generate_scaffold_struct_field(&resolved, self.shape_data),
                    scaffold_struct_init: generator
                        .generate_scaffold_struct_init(&resolved, self.shape_data),
                    _resolved: resolved,
                })
            })
            .collect()
    }

    /// Collect all imports needed by this form's generated file: the shared
    /// fragment imports plus each field generator's requirements. Render with
    /// [`ImportSet::to_token_stream`].
    pub fn required_imports(&self) -> ImportSet {
        let mut set = ImportSet::default();
        if !self.shape_data.components.is_empty() {
            set.extend_items(FRAGMENT_IMPORTS);
        }
        if self
            .shape_data
            .components
            .iter()
            .any(|field| field.subscribable())
        {
            set.extend_items(SUBSCRIPTION_IMPORTS);
        }
        for field in self.shape_data.components {
            let generator = field_generator(&field.behaviour);
            set.extend(generator.generate_imports(field));
        }
        set
    }

    /// Compute all token-stream fragments and identifiers for this form, with
    /// every conditional fragment pre-evaluated for splicing into a custom
    /// `quote!{}` template. Errors when shape metadata is not valid Rust.
    pub fn parts(&self) -> PrototypingResult<FormParts> {
        self.validate_shape_data()?;
        let data = self.shape_data;
        let generated_fields = self.collect_fields()?;

        let struct_name_ident = parse_ident("struct name", data.struct_name)?;
        let form_value_holder_ident = format_ident!("{}FormValueHolder", struct_name_ident);
        let form_path_ident = format_ident!("{}FormPath", struct_name_ident);
        let form_ident = parse_ident("generated form ident", &format!("{}Form", data.struct_name))?;
        let form_fields_ident = parse_ident(
            "generated form fields ident",
            &format!("{}FormFields", data.struct_name),
        )?;
        let source_module_path = source_module_path(data.source_path)?;
        let has_skipped_fields = data.has_skipped_fields();
        let is_empty = data.components.is_empty();
        let has_koruma = data.has_koruma();

        let subscriptions = SubscriptionFragments::new(&generated_fields);
        let current_data = if is_empty {
            CurrentDataFragments::empty(&form_fields_ident)
        } else {
            CurrentDataFragments::populated(&PopulatedForm {
                fields: &generated_fields,
                form_fields_ident: &form_fields_ident,
                form_value_holder_ident: &form_value_holder_ident,
                form_path_ident: &form_path_ident,
                has_skipped_fields,
            })
        };
        let validation_binding = if has_koruma {
            quote! { let validation_errors = self.current_data.validate().err(); }
        } else {
            quote! {}
        };
        let imports = import_tokens(
            &generated_fields,
            &source_module_path,
            !subscriptions.calls.is_empty(),
        )?;

        Ok(FormParts {
            struct_name_ident,
            form_ident,
            form_fields_ident,
            form_value_holder_ident,
            source_module_path,
            context_str: format!("{}Form", data.struct_name),
            form_id_literal: data.form_id_literal(),
            is_empty,
            has_koruma,
            has_skipped_fields,
            imports,
            i18n_key_items: i18n_key_items(data),
            component_creations: concat_fragments(
                generated_fields.iter().map(|field| &field.cx_new_call),
            ),
            field_initializers: field_initializers(&generated_fields),
            render_children: render_children(&generated_fields),
            event_handlers: subscriptions.handlers,
            subscription_calls: subscriptions.calls,
            post_subscription_init: concat_fragments(
                generated_fields
                    .iter()
                    .map(|field| &field.post_subscription_initialization),
            ),
            validation_binding,
            subscriptions_field: subscriptions.struct_field,
            subscriptions_init: subscriptions.struct_init,
            current_data_field: current_data.struct_field,
            current_data_let: current_data.let_binding,
            current_data_init: current_data.struct_init,
            fields_init: current_data.fields_init,
            debug_child: current_data.debug_child,
            replace_current_data_fn: current_data.replace_fn,
            composed_struct_fields: concat_fragments(
                generated_fields
                    .iter()
                    .map(|field| &field.scaffold_struct_field),
            ),
            composed_struct_inits: concat_fragments(
                generated_fields
                    .iter()
                    .map(|field| &field.scaffold_struct_init),
            ),
            composed_impl_members: generated_fields
                .iter()
                .flat_map(|field| field.impl_members.iter().cloned())
                .collect(),
        })
    }

    /// Returns a [`PrototypingError`] when the shape metadata is malformed.
    pub fn generate_file(&self, layout: &impl FormLayout) -> PrototypingResult<syn::File> {
        let parts = self.parts()?;
        Ok(layout.generate_file(&parts))
    }
}

/// All pre-computed token-stream fragments and identifiers for one form
/// scaffold, obtained via [`FormShapeAdapter::parts`] and consumed by
/// [`FormLayout::generate_file`]. Every field is `pub` for custom splicing.
pub struct FormParts {
    pub struct_name_ident: syn::Ident,
    pub form_ident: syn::Ident,
    pub form_fields_ident: syn::Ident,
    pub form_value_holder_ident: syn::Ident,
    pub source_module_path: syn::Path,
    pub context_str: String,
    pub form_id_literal: String,

    pub is_empty: bool,
    pub has_koruma: bool,
    pub has_skipped_fields: bool,

    pub imports: TokenStream,
    /// Doc-commented `<FORM>_I18N_KEYS` const listing every i18n key this
    /// scaffold resolves; splice at module level so the emitted file doubles as
    /// the locale scaffolding note for en / fr-FR / zh-CN.
    pub i18n_key_items: TokenStream,
    pub component_creations: TokenStream,
    pub field_initializers: TokenStream,
    pub render_children: TokenStream,
    pub event_handlers: TokenStream,
    pub subscription_calls: TokenStream,
    pub post_subscription_init: TokenStream,
    pub validation_binding: TokenStream,

    pub subscriptions_field: TokenStream,
    pub subscriptions_init: TokenStream,
    pub current_data_field: TokenStream,
    pub current_data_let: TokenStream,
    pub current_data_init: TokenStream,
    pub fields_init: TokenStream,
    pub debug_child: TokenStream,
    pub replace_current_data_fn: TokenStream,

    pub composed_struct_fields: TokenStream,
    pub composed_struct_inits: TokenStream,
    pub composed_impl_members: TokenStream,
}

/// Template strategy for [`FormShapeAdapter::generate_file`]: implement to
/// fully control the generated file's shape while reusing [`FormParts`].
pub trait FormLayout {
    fn generate_file(&self, parts: &FormParts) -> syn::File;
}

fn source_module_path(source_path: &str) -> PrototypingResult<syn::Path> {
    source_path_to_use_path(source_path).ok_or_else(|| PrototypingError::InvalidSourcePath {
        source_path: source_path.to_string(),
    })
}

fn concat_fragments<'f>(fragments: impl Iterator<Item = &'f Option<TokenStream>>) -> TokenStream {
    fragments.flatten().cloned().collect()
}

fn field_initializers(fields: &[GeneratedField<'_>]) -> TokenStream {
    concat_fragments(fields.iter().map(|field| &field.field_initializer))
}

fn render_children(fields: &[GeneratedField<'_>]) -> TokenStream {
    let mut items: Vec<TokenStream> = Vec::with_capacity(fields.len());
    let mut prev_section: Option<&'static str> = None;
    for field in fields {
        let current_section = field._resolved.layout().section;
        if current_section.is_some() && current_section != prev_section {
            let heading = current_section.unwrap_or_default();
            items.push(quote! {
                .child(
                    field()
                        .label(#heading)
                )
            });
        }
        prev_section = current_section;
        items.push(field.render_child.clone());
    }
    items.into_iter().collect()
}

struct SubscriptionFragments {
    calls: TokenStream,
    handlers: TokenStream,
    struct_field: TokenStream,
    struct_init: TokenStream,
}

impl SubscriptionFragments {
    fn new(fields: &[GeneratedField<'_>]) -> Self {
        let subscriptions = || {
            fields
                .iter()
                .filter_map(|field| field.subscription.as_ref())
        };
        let call_items: Vec<TokenStream> = subscriptions()
            .flat_map(|subscription| subscription.calls.iter().cloned())
            .collect();
        let handler_items: Vec<TokenStream> = subscriptions()
            .flat_map(|subscription| subscription.handlers.iter().cloned())
            .collect();
        let calls = if call_items.is_empty() {
            TokenStream::new()
        } else {
            quote! {
                let mut _subscriptions = vec![#(#call_items),*];
            }
        };
        let handlers = if handler_items.is_empty() {
            TokenStream::new()
        } else {
            quote! {
                #(#handler_items)*
            }
        };
        let (struct_field, struct_init) = if calls.is_empty() {
            (quote! {}, quote! {})
        } else {
            (
                quote! { _subscriptions: Vec<Subscription>, },
                quote! { _subscriptions, },
            )
        };

        Self {
            calls,
            handlers,
            struct_field,
            struct_init,
        }
    }
}

struct PopulatedForm<'f, 'a> {
    fields: &'f [GeneratedField<'a>],
    form_fields_ident: &'f syn::Ident,
    form_value_holder_ident: &'f syn::Ident,
    form_path_ident: &'f syn::Ident,
    has_skipped_fields: bool,
}

struct CurrentDataFragments {
    struct_field: TokenStream,
    let_binding: TokenStream,
    struct_init: TokenStream,
    fields_init: TokenStream,
    debug_child: TokenStream,
    replace_fn: TokenStream,
}

impl CurrentDataFragments {
    fn empty(form_fields_ident: &syn::Ident) -> Self {
        Self {
            struct_field: quote! {},
            let_binding: quote! {},
            struct_init: quote! {},
            fields_init: quote! { fields: #form_fields_ident, },
            debug_child: quote! {},
            replace_fn: quote! {},
        }
    }

    fn populated(form: &PopulatedForm<'_, '_>) -> Self {
        let PopulatedForm {
            form_fields_ident,
            form_value_holder_ident,
            ..
        } = form;
        let field_initializers = field_initializers(form.fields);

        Self {
            struct_field: quote! { current_data: #form_value_holder_ident, },
            let_binding: quote! { let current_data = #form_value_holder_ident::default(); },
            struct_init: quote! { current_data, },
            fields_init: quote! {
                fields: #form_fields_ident {
                    #field_initializers
                },
            },
            debug_child: debug_child(form),
            replace_fn: quote! {
                pub fn replace_current_data(
                    &mut self,
                    current_data: #form_value_holder_ident,
                    window: &mut Window,
                    cx: &mut Context<Self>,
                ) {
                    *self = Self::new_with_current_data(current_data, window, cx);
                    cx.notify();
                }
            },
        }
    }
}

fn field_path_item(field: &GeneratedField<'_>, form_path_ident: &syn::Ident) -> TokenStream {
    let resolved = &field._resolved;
    let ctor_ident = if resolved.raw().is_nested() || resolved.raw().is_list() {
        format_ident!("{}_root", resolved.field_name())
    } else {
        resolved.field_ident().clone()
    };
    quote! { #form_path_ident::#ctor_ident().to_string() }
}

fn debug_child(form: &PopulatedForm<'_, '_>) -> TokenStream {
    let form_value_holder_ident = form.form_value_holder_ident;
    let field_path_items = form
        .fields
        .iter()
        .map(|field| field_path_item(field, form.form_path_ident));
    let into_original_debug_child = if form.has_skipped_fields {
        quote! {
            .child(format!(
                "into_original: incomplete; present_fields_json: {}",
                self.current_data.present_fields_json()
            ))
        }
    } else {
        quote! {
            .child(format!(
                "into_original: {:?}",
                #form_value_holder_ident::try_from(self.current_data.clone())
            ))
        }
    };

    quote! {
        .child({
            let mut form_state = ::gpui_form::FormState::new(#form_value_holder_ident::default());
            form_state.replace_current(self.current_data.clone());
            format!("form_state.is_dirty: {}", form_state.is_dirty())
        })
        .child(format!(
            "field_paths: {}",
            vec![#(#field_path_items),*].join(", ")
        ))
        .child(format!("value_holder: {:?}", self.current_data))
        #into_original_debug_child
    }
}

fn import_tokens(
    fields: &[GeneratedField<'_>],
    source_module_path: &syn::Path,
    has_subscription_calls: bool,
) -> PrototypingResult<TokenStream> {
    let mut collected_imports = ImportSet::default();
    if !fields.is_empty() {
        collected_imports.extend_items(FRAGMENT_IMPORTS);
    }
    if has_subscription_calls {
        collected_imports.extend_items(SUBSCRIPTION_IMPORTS);
    }
    for field in fields {
        collected_imports.extend(field.imports.clone());
    }
    let collected_imports = collected_imports.to_token_stream()?;
    Ok(quote! {
        use ::#source_module_path::*;
        #collected_imports
    })
}

fn i18n_key_items(component: &GpuiFormShape) -> TokenStream {
    use heck::ToShoutySnakeCase as _;

    let keys = collect_i18n_keys(component);
    if keys.is_empty() {
        return TokenStream::new();
    }

    let const_ident = format_ident!(
        "{}_I18N_KEYS",
        component.struct_name().to_shouty_snake_case()
    );
    let mut doc_attrs = vec![quote! {
        #[doc = r" i18n keys this scaffold resolves via `::rust_i18n::t!`; declare"]
        #[doc = r" them in the consumer crate's `locales/` for en, fr-FR and zh-CN."]
    }];
    for key in &keys {
        let line = format!(" - {key}");
        doc_attrs.push(quote! { #[doc = #line] });
    }

    quote! {
        #(#doc_attrs)*
        #[allow(dead_code)]
        pub const #const_ident: &[&str] = &[#(#keys),*];
    }
}

fn source_path_to_use_path(source_path: &str) -> Option<syn::Path> {
    let path = Path::new(source_path);
    let components: Vec<_> = path.components().collect();

    let src_index = components
        .iter()
        .position(|c| matches!(c, std::path::Component::Normal(s) if s.to_str() == Some("src")))?;

    if src_index == 0 {
        return None;
    }
    let crate_name = match &components[src_index - 1] {
        std::path::Component::Normal(s) => s.to_str()?.replace('-', "_"),
        _ => return None,
    };

    let mut path_segments = vec![crate_name];
    for component in &components[src_index + 1..] {
        if let std::path::Component::Normal(s) = component {
            let segment = s.to_str()?;
            if segment == "mod.rs" {
                continue;
            }
            path_segments.push(
                segment
                    .strip_suffix(".rs")
                    .unwrap_or(segment)
                    .replace('-', "_"),
            );
        }
    }

    syn::parse_str(&path_segments.join("::")).ok()
}

#[cfg(test)]
mod tests {
    use super::FormShapeAdapter;
    use crate::error::PrototypingError;
    use gpui_form_schema::{
        components::ComponentsBehaviour,
        layout::{FieldLayout, LayoutWidth},
        registry::{FieldVariant, GpuiFormShape},
    };

    fn compact(input: &str) -> String {
        input.chars().filter(|c| !c.is_whitespace()).collect()
    }

    #[test]
    fn parts_return_error_for_invalid_source_path() {
        const SHAPE: GpuiFormShape = GpuiFormShape::new("Demo", &[], "demo.rs", false);

        let error = match FormShapeAdapter::new(&SHAPE).parts() {
            Ok(_) => panic!("invalid source paths should return an error"),
            Err(error) => error,
        };

        assert_eq!(
            error,
            PrototypingError::InvalidSourcePath {
                source_path: "demo.rs".to_string(),
            }
        );
    }

    #[test]
    fn parts_return_error_for_invalid_field_type_metadata() {
        const FIELDS: [FieldVariant; 1] = [FieldVariant::new(
            "country",
            "Vec<",
            false,
            ComponentsBehaviour::Select(gpui_form_schema::components::SelectBehaviour {
                partial: false,
                searchable: false,
            }),
        )];
        const SHAPE: GpuiFormShape =
            GpuiFormShape::new("Demo", &FIELDS, "examples/some-lib/src/demo.rs", false);

        let error = match FormShapeAdapter::new(&SHAPE).parts() {
            Ok(_) => panic!("invalid field types should return an error"),
            Err(error) => error,
        };

        assert!(
            matches!(
                error,
                PrototypingError::InvalidType {
                    ref field_name,
                    ref value,
                    ..
                } if field_name == "country" && value == "Vec<"
            ),
            "unexpected error: {error:?}"
        );
    }

    #[test]
    fn parts_return_error_for_malformed_custom_component_paths() {
        const FIELDS: [FieldVariant; 1] = [FieldVariant::new(
            "tags",
            "Vec<String>",
            false,
            ComponentsBehaviour::Custom(gpui_form_schema::components::CustomComponentBehaviour {
                display_name: None,
                clearable: false,
                suggested_imports: &[],
                render_hint: gpui_form_schema::components::CustomRenderHint::Default,
                wrapper: None,
            }),
        )
        .with_custom_component("crate::widgets::My Input")];
        const SHAPE: GpuiFormShape =
            GpuiFormShape::new("Demo", &FIELDS, "examples/some-lib/src/demo.rs", false);

        let error = match FormShapeAdapter::new(&SHAPE).parts() {
            Ok(_) => panic!("malformed custom component paths should return an error"),
            Err(error) => error,
        };

        assert!(
            matches!(
                error,
                PrototypingError::InvalidPath {
                    kind: "custom component path",
                    ..
                }
            ),
            "unexpected error: {error:?}"
        );
    }

    #[test]
    fn parts_return_error_for_malformed_nested_form_struct() {
        const FIELDS: [FieldVariant; 1] = [FieldVariant::new(
            "address",
            "Address",
            false,
            ComponentsBehaviour::Nested(gpui_form_schema::components::NestedBehaviour {
                form_struct: "Address Book",
            }),
        )];
        const SHAPE: GpuiFormShape =
            GpuiFormShape::new("Demo", &FIELDS, "examples/some-lib/src/demo.rs", false);

        let error = match FormShapeAdapter::new(&SHAPE).parts() {
            Ok(_) => panic!("malformed nested form_struct should return an error"),
            Err(error) => error,
        };

        assert_eq!(
            error,
            PrototypingError::InvalidIdentifier {
                kind: "nested form struct",
                value: "Address Book".to_string(),
            },
            "unexpected error: {error:?}"
        );
    }

    #[test]
    fn required_imports_validate_before_tokenization_for_malformed_metadata() {
        const FIELDS: [FieldVariant; 1] = [FieldVariant::new(
            "address",
            "Address",
            false,
            ComponentsBehaviour::Nested(gpui_form_schema::components::NestedBehaviour {
                form_struct: "Address Book",
            }),
        )];
        const SHAPE: GpuiFormShape =
            GpuiFormShape::new("Demo", &FIELDS, "examples/some-lib/src/demo.rs", false);

        let imports = FormShapeAdapter::new(&SHAPE).required_imports();

        let error = match imports.to_token_stream() {
            Ok(_) => panic!("malformed import paths must fail before tokenization"),
            Err(error) => error,
        };
        assert!(
            matches!(error, PrototypingError::InvalidImports { .. }),
            "unexpected error: {error:?}"
        );
    }

    #[test]
    fn required_imports_only_include_subscription_when_needed() {
        const FIELDS: [FieldVariant; 1] = [FieldVariant::new(
            "enabled",
            "bool",
            false,
            ComponentsBehaviour::Checkbox,
        )];
        const SHAPE: GpuiFormShape =
            GpuiFormShape::new("Demo", &FIELDS, "examples/some-lib/src/demo.rs", false);

        let parts = FormShapeAdapter::new(&SHAPE)
            .parts()
            .expect("valid checkbox shapes should generate parts");
        let compact = compact(&parts.imports.to_string());

        assert!(
            !compact.contains("use::gpui::Subscription;"),
            "subscription import should be omitted when no generated subscriptions exist: {compact}"
        );
    }

    const ALL_FAMILY_FIELDS: [FieldVariant; 13] = [
        FieldVariant::new("enabled", "bool", false, ComponentsBehaviour::Checkbox),
        FieldVariant::new("dark_mode", "bool", false, ComponentsBehaviour::Switch),
        FieldVariant::new("username", "String", false, ComponentsBehaviour::Input),
        FieldVariant::new(
            "age",
            "u32",
            false,
            ComponentsBehaviour::NumberInput(gpui_form_schema::components::NumberInputBehaviour {
                validation_type: None,
                kind: gpui_form_schema::components::NumberInputKind::UnsignedInteger,
            }),
        ),
        FieldVariant::new(
            "phone",
            "String",
            false,
            ComponentsBehaviour::PhoneInput(gpui_form_schema::components::PhoneInputBehaviour {
                country_field: None,
                region: None,
            }),
        ),
        FieldVariant::new(
            "country",
            "String",
            false,
            ComponentsBehaviour::Select(gpui_form_schema::components::SelectBehaviour {
                partial: false,
                searchable: true,
            }),
        ),
        FieldVariant::new(
            "category",
            "String",
            false,
            ComponentsBehaviour::InfiniteSelect(
                gpui_form_schema::components::InfiniteSelectBehaviour {
                    searchable: true,
                    max_depth: None,
                },
            ),
        ),
        FieldVariant::new(
            "sub_category",
            "String",
            false,
            ComponentsBehaviour::InfiniteSelect(
                gpui_form_schema::components::InfiniteSelectBehaviour {
                    searchable: false,
                    max_depth: None,
                },
            ),
        ),
        FieldVariant::new(
            "avatar",
            "Option<String>",
            false,
            ComponentsBehaviour::FilePicker,
        ),
        FieldVariant::new(
            "born",
            "Option<String>",
            false,
            ComponentsBehaviour::DatePicker(gpui_form_schema::components::DatePickerBehaviour {
                min: None,
                max: None,
            }),
        ),
        FieldVariant::new(
            "bio",
            "String",
            false,
            ComponentsBehaviour::Textarea(gpui_form_schema::components::TextareaBehaviour {
                min_rows: None,
                max_rows: None,
            }),
        ),
        FieldVariant::new(
            "choice",
            "Choice",
            false,
            ComponentsBehaviour::Radio(gpui_form_schema::components::RadioBehaviour {
                horizontal: false,
            }),
        ),
        FieldVariant::new(
            "volume",
            "f32",
            false,
            ComponentsBehaviour::Slider(gpui_form_schema::components::SliderBehaviour {
                min: None,
                max: None,
                step: None,
            }),
        ),
    ];

    #[test]
    fn imports_emit_hygienic_leading_colon_paths() {
        const SHAPE: GpuiFormShape = GpuiFormShape::new(
            "Demo",
            &ALL_FAMILY_FIELDS,
            "examples/some-lib/src/demo.rs",
            false,
        );

        let parts = FormShapeAdapter::new(&SHAPE)
            .parts()
            .expect("valid all-family shapes should generate parts");
        let compact = compact(&parts.imports.to_string());

        assert!(
            compact.contains("use::some_lib::demo::*;"),
            "source-module glob should be anchored to the extern crate: {compact}"
        );
        assert!(
            compact.contains("use::gpui::{Subscription,div};"),
            "gpui items should be imported via a leading-colon path: {compact}"
        );
        assert!(
            compact.contains("use::gpui::prelude::FluentBuilderas_;"),
            "gpui trait imports should be anchored: {compact}"
        );
        assert!(
            compact.contains("use::gpui_kit::component::ActiveThemeas_;"),
            "kit trait imports should resolve through the component facade: {compact}"
        );
        assert!(
            compact.contains("use::gpui_kit::component::form::field;"),
            "kit form builders should resolve through the component facade: {compact}"
        );
        assert!(
            compact.contains("use::gpui_kit::component::checkbox::Checkbox;"),
            "checkbox imports should resolve through the component facade: {compact}"
        );
        assert!(
            compact.contains("use::gpui_kit::component::switch::Switch;"),
            "switch imports should resolve through the component facade: {compact}"
        );
        assert!(
            compact.contains(
                "use::gpui_kit::component::input::{Input,InputEvent,InputState,NumberInput,NumberInputEvent,StepAction,Textarea,TextareaState};"
            ),
            "input-family imports should resolve through the component facade: {compact}"
        );
        assert!(
            compact.contains(
                "use::gpui_kit::component::select::{SearchableVec,Select,SelectEvent,SelectItem,SelectState};"
            ),
            "select imports (searchable included) should resolve through the component facade: {compact}"
        );
        assert!(
            compact.contains(
                "use::gpui_form::infinite_select::{InfiniteSelectEvent,InfiniteSelectState,SearchableInfiniteSelectState};"
            ),
            "infinite-select imports should be anchored to the extern crate: {compact}"
        );
        assert!(
            compact.contains(
                "use::gpui_form::runtime::date_picker::{DatePicker,DatePickerEvent,DatePickerState};"
            ),
            "date-picker imports should be anchored to the extern crate: {compact}"
        );
        assert!(
            compact.contains(
                "use::gpui_form::runtime::file_picker::{FilePicker,FilePickerEvent,FilePickerState};"
            ),
            "file-picker imports should be anchored to the extern crate: {compact}"
        );
        assert!(
            compact.contains("use::gpui_kit::component::radio::{Radio,RadioGroup};"),
            "radio imports should resolve through the component facade: {compact}"
        );
        assert!(
            compact.contains("use::gpui_kit::component::slider::{Slider,SliderEvent,SliderState};"),
            "slider imports should resolve through the component facade: {compact}"
        );
        assert!(
            compact.contains("use::strum::IntoEnumIteratoras_;"),
            "radio iteration should import the strum trait anonymously: {compact}"
        );
        assert!(
            !compact.contains("usegpui"),
            "every emitted use statement must anchor extern paths with a leading `::`: {compact}"
        );
        assert!(
            !compact.contains("gpui_component"),
            "no legacy gpui_component paths should remain in emitted imports: {compact}"
        );
    }

    #[test]
    fn debug_child_exercises_form_state_and_typed_paths() {
        const FIELDS: [FieldVariant; 2] = [
            FieldVariant::new("username", "String", false, ComponentsBehaviour::Input),
            FieldVariant::new(
                "age",
                "u32",
                false,
                ComponentsBehaviour::NumberInput(
                    gpui_form_schema::components::NumberInputBehaviour {
                        validation_type: None,
                        kind: gpui_form_schema::components::NumberInputKind::UnsignedInteger,
                    },
                ),
            ),
        ];
        const SHAPE: GpuiFormShape =
            GpuiFormShape::new("Demo", &FIELDS, "examples/some-lib/src/demo.rs", false);

        let parts = FormShapeAdapter::new(&SHAPE)
            .parts()
            .expect("valid shapes should generate parts");
        let compact = compact(&parts.debug_child.to_string());

        assert!(
            compact.contains("::gpui_form::FormState::new(DemoFormValueHolder::default())"),
            "debug output should exercise FormState over the generated holder: {compact}"
        );
        assert!(
            compact.contains("form_state.replace_current(self.current_data.clone())"),
            "debug output should compare the current holder against the default baseline: {compact}"
        );
        assert!(
            compact.contains("DemoFormPath::username().to_string()")
                && compact.contains("DemoFormPath::age().to_string()"),
            "debug output should list generated typed field paths: {compact}"
        );
    }

    const fn input_field(name: &'static str, layout: FieldLayout) -> FieldVariant {
        FieldVariant::new(name, "String", false, ComponentsBehaviour::Input).with_layout(layout)
    }

    #[test]
    fn render_children_emits_section_heading_when_section_changes() {
        const LAYOUT_ACCOUNT: FieldLayout = FieldLayout::new().with_section(Some("Account"));
        const LAYOUT_PROFILE: FieldLayout = FieldLayout::new().with_section(Some("Profile"));
        const FIELDS: [FieldVariant; 3] = [
            input_field("username", LAYOUT_ACCOUNT),
            input_field("email", LAYOUT_ACCOUNT),
            input_field("bio", LAYOUT_PROFILE),
        ];
        const SHAPE: GpuiFormShape =
            GpuiFormShape::new("Demo", &FIELDS, "examples/some-lib/src/demo.rs", false);

        let parts = FormShapeAdapter::new(&SHAPE)
            .parts()
            .expect("valid shapes should generate parts");
        let render = parts.render_children.to_string();

        assert!(
            render.matches("Account").count() >= 1,
            "Account section heading should be emitted: {render}"
        );
        assert!(
            render.matches("Profile").count() >= 1,
            "Profile section heading should be emitted: {render}"
        );

        let compact = compact(&render);
        assert!(
            compact.contains("field().label(\"Account\")"),
            "section heading should reuse the field() builder: {compact}"
        );
    }

    #[test]
    fn render_children_emits_heading_when_section_starts_with_nested_field() {
        const LAYOUT_ACCOUNT: FieldLayout = FieldLayout::new().with_section(Some("Account"));
        const FIELDS: [FieldVariant; 2] = [
            FieldVariant::new(
                "address",
                "Address",
                false,
                ComponentsBehaviour::Nested(gpui_form_schema::components::NestedBehaviour {
                    form_struct: "Address",
                }),
            )
            .with_layout(LAYOUT_ACCOUNT),
            input_field("username", LAYOUT_ACCOUNT),
        ];
        const SHAPE: GpuiFormShape =
            GpuiFormShape::new("Demo", &FIELDS, "examples/some-lib/src/demo.rs", false);
        let parts = FormShapeAdapter::new(&SHAPE)
            .parts()
            .expect("valid shapes should generate parts");
        let render = parts.render_children.to_string();
        assert!(
            render.matches("Account").count() >= 1,
            "section heading must be emitted even when section starts with nested field: {render}"
        );
        let compact = compact(&parts.debug_child.to_string());
        assert!(
            compact.contains("DemoFormPath::address_root().to_string()"),
            "nested debug path uses *_root ctor: {compact}"
        );
        assert!(
            !compact.contains("DemoFormPath::address().to_string()"),
            "zero-arg address() is invalid: {compact}"
        );
    }

    #[test]
    fn debug_child_uses_root_ctor_for_nested_and_list_fields() {
        const FIELDS: [FieldVariant; 3] = [
            FieldVariant::new(
                "address",
                "Address",
                false,
                ComponentsBehaviour::Nested(gpui_form_schema::components::NestedBehaviour {
                    form_struct: "Address",
                }),
            ),
            FieldVariant::new(
                "tags",
                "Vec<String>",
                false,
                ComponentsBehaviour::List(gpui_form_schema::components::ListBehaviour {
                    item: gpui_form_schema::components::ComponentKind::Input,
                    item_struct: None,
                    add_label: None,
                }),
            ),
            FieldVariant::new("username", "String", false, ComponentsBehaviour::Input),
        ];
        const SHAPE: GpuiFormShape =
            GpuiFormShape::new("Demo", &FIELDS, "examples/some-lib/src/demo.rs", false);
        let parts = FormShapeAdapter::new(&SHAPE)
            .parts()
            .expect("valid shapes should generate parts");
        let compact = compact(&parts.debug_child.to_string());
        assert!(
            compact.contains("DemoFormPath::address_root().to_string()"),
            "{compact}"
        );
        assert!(
            compact.contains("DemoFormPath::tags_root().to_string()"),
            "{compact}"
        );
        assert!(
            compact.contains("DemoFormPath::username().to_string()"),
            "{compact}"
        );
    }

    #[test]
    fn render_children_does_not_repeat_heading_for_consecutive_same_section() {
        const LAYOUT_ACCOUNT: FieldLayout = FieldLayout::new().with_section(Some("Account"));
        const FIELDS: [FieldVariant; 2] = [
            input_field("username", LAYOUT_ACCOUNT),
            input_field("email", LAYOUT_ACCOUNT),
        ];
        const SHAPE: GpuiFormShape =
            GpuiFormShape::new("Demo", &FIELDS, "examples/some-lib/src/demo.rs", false);

        let parts = FormShapeAdapter::new(&SHAPE)
            .parts()
            .expect("valid shapes should generate parts");
        let render = parts.render_children.to_string();

        assert_eq!(
            render.matches("Account").count(),
            1,
            "consecutive same-section fields should emit exactly one heading: {render}"
        );
    }

    #[test]
    fn render_children_omits_heading_when_no_section_declared() {
        const FIELDS: [FieldVariant; 2] = [
            FieldVariant::new("name", "String", false, ComponentsBehaviour::Input),
            FieldVariant::new("email", "String", false, ComponentsBehaviour::Input),
        ];
        const SHAPE: GpuiFormShape =
            GpuiFormShape::new("Demo", &FIELDS, "examples/some-lib/src/demo.rs", false);

        let parts = FormShapeAdapter::new(&SHAPE)
            .parts()
            .expect("valid shapes should generate parts");
        let compact = compact(&parts.render_children.to_string());

        assert!(
            !compact.contains("field().label(\"\")"),
            "no empty section heading should be emitted when section is absent: {compact}"
        );
    }

    #[test]
    fn render_children_heading_re_appears_after_unsectioned_field_resets_tracker() {
        const LAYOUT_ACCOUNT: FieldLayout = FieldLayout::new().with_section(Some("Account"));
        const FIELDS: [FieldVariant; 3] = [
            input_field("username", LAYOUT_ACCOUNT),
            FieldVariant::new("nickname", "String", false, ComponentsBehaviour::Input),
            input_field("recovery_email", LAYOUT_ACCOUNT),
        ];
        const SHAPE: GpuiFormShape =
            GpuiFormShape::new("Demo", &FIELDS, "examples/some-lib/src/demo.rs", false);

        let parts = FormShapeAdapter::new(&SHAPE)
            .parts()
            .expect("valid shapes should generate parts");
        let render = parts.render_children.to_string();

        assert_eq!(
            render.matches("Account").count(),
            2,
            "section heading should re-appear after an intervening unsectioned field resets the tracker: {render}"
        );
    }

    #[test]
    fn i18n_key_items_document_keys_and_skip_overridden_fields() {
        const LAYOUT: FieldLayout = FieldLayout::new().with_label(Some("Username"));
        const FIELDS: [FieldVariant; 2] = [
            FieldVariant::new("username", "String", false, ComponentsBehaviour::Input)
                .with_layout(LAYOUT),
            FieldVariant::new("age", "u32", false, ComponentsBehaviour::Input),
        ];
        const SHAPE: GpuiFormShape =
            GpuiFormShape::new("Demo", &FIELDS, "examples/some-lib/src/demo.rs", false);

        let parts = FormShapeAdapter::new(&SHAPE)
            .parts()
            .expect("valid shapes should generate parts");
        let tokens = parts.i18n_key_items.to_string();

        assert!(
            tokens.contains("const DEMO_I18N_KEYS"),
            "key const should be named after the form: {tokens}"
        );
        assert!(
            tokens.contains(r#""demo.age_label""#) && tokens.contains(r#""demo.age_description""#),
            "unoverridden fields should contribute label and description keys: {tokens}"
        );
        assert!(
            !tokens.contains("username_label"),
            "a layout.label override must suppress the label key: {tokens}"
        );
        assert!(
            tokens.contains("fr-FR") && tokens.contains("zh-CN"),
            "locale scaffolding note must name all three locales: {tokens}"
        );

        let empty = FormShapeAdapter::new(&GpuiFormShape::new(
            "Empty",
            &[],
            "examples/some-lib/src/empty.rs",
            false,
        ))
        .parts()
        .expect("empty shapes should generate parts");
        assert!(
            empty.i18n_key_items.to_string().is_empty(),
            "forms without fields should emit no key items"
        );
    }

    #[test]
    fn i18n_key_items_parse_alongside_imports_and_carry_doc_notes() {
        const FIELDS: [FieldVariant; 1] = [FieldVariant::new(
            "enable_experimental",
            "bool",
            false,
            ComponentsBehaviour::Switch,
        )];
        const SHAPE: GpuiFormShape =
            GpuiFormShape::new("Demo", &FIELDS, "examples/some-lib/src/demo.rs", false);

        let parts = FormShapeAdapter::new(&SHAPE)
            .parts()
            .expect("valid shapes should generate parts");
        let imports = &parts.imports;
        let i18n_keys = &parts.i18n_key_items;
        let file: syn::File = syn::parse2(quote::quote! {
            #imports
            #i18n_keys
        })
        .expect("imports plus i18n key items must parse as one file");

        let const_item = file.items.iter().find_map(|item| match item {
            syn::Item::Const(const_item) if const_item.ident == "DEMO_I18N_KEYS" => {
                Some(const_item)
            },
            _ => None,
        });
        let const_item = const_item.expect("DEMO_I18N_KEYS must be emitted as a const item");
        let doc_lines: Vec<String> = const_item
            .attrs
            .iter()
            .filter(|attr| attr.path().is_ident("doc"))
            .filter_map(|attr| match &attr.meta {
                syn::Meta::NameValue(nv) => match &nv.value {
                    syn::Expr::Lit(expr_lit) => match &expr_lit.lit {
                        syn::Lit::Str(text) => Some(text.value()),
                        _ => None,
                    },
                    _ => None,
                },
                _ => None,
            })
            .collect();
        assert!(
            doc_lines
                .iter()
                .any(|line| line.contains("demo.enable_experimental_label")),
            "each key must appear as a doc line so it renders as a locale note: {doc_lines:?}"
        );
    }

    #[test]
    fn layout_label_override_appears_in_render_children() {
        const LAYOUT: FieldLayout = FieldLayout::new()
            .with_label(Some("Enable experiments"))
            .with_width(LayoutWidth::Half);
        const FIELDS: [FieldVariant; 1] = [input_field("enable_experimental", LAYOUT)];
        const SHAPE: GpuiFormShape =
            GpuiFormShape::new("Demo", &FIELDS, "examples/some-lib/src/demo.rs", false);

        let parts = FormShapeAdapter::new(&SHAPE)
            .parts()
            .expect("valid shapes should generate parts");
        let render = parts.render_children.to_string();

        assert!(
            render.contains("Enable experiments"),
            "layout.label override should be used as the field's display label: {render}"
        );
        assert!(
            compact(&render).contains("field().label(\"Enableexperiments\")"),
            "the field() label call should use the override verbatim: {render}"
        );
    }

    #[test]
    fn generate_file_splices_parts_through_a_custom_layout() {
        struct SpliceLayout;

        impl crate::FormLayout for SpliceLayout {
            fn generate_file(&self, parts: &crate::FormParts) -> syn::File {
                let crate::FormParts {
                    imports,
                    form_ident,
                    ..
                } = parts;
                syn::parse2(quote::quote! {
                    #imports
                    pub struct #form_ident;
                })
                .expect("layout template must parse")
            }
        }

        const FIELDS: [FieldVariant; 1] = [FieldVariant::new(
            "username",
            "String",
            false,
            ComponentsBehaviour::Input,
        )];
        const SHAPE: GpuiFormShape =
            GpuiFormShape::new("Demo", &FIELDS, "examples/some-lib/src/demo.rs", false);

        let file = FormShapeAdapter::new(&SHAPE)
            .generate_file(&SpliceLayout)
            .expect("valid shapes should generate a file");
        let compact = compact(&quote::quote!(#file).to_string());

        assert!(
            compact.contains("pubstructDemoForm;"),
            "the layout template defines the generated form: {compact}"
        );
        assert!(
            compact.contains("use::some_lib::demo::*;"),
            "the spliced imports carry the source-module glob: {compact}"
        );
    }
}

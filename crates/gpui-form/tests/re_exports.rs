use gpui_form::{
    AsyncFieldValidation, BoxError, FieldPath, FormSchema, SubmitAction, SubmitTracker,
    ValidationCache,
};

#[derive(Clone, Debug, PartialEq, Default)]
struct Holder {
    name: String,
}

struct NoopValidation;

impl AsyncFieldValidation<Holder> for NoopValidation {
    type Error = &'static str;

    async fn validate_field(
        &self,
        _holder: &Holder,
        _field: &FieldPath,
    ) -> Result<(), Self::Error> {
        Ok(())
    }
}

struct NoopAction;

impl SubmitAction<Holder> for NoopAction {
    type Output = ();
    type Error = &'static str;

    async fn submit(&mut self, _holder: &Holder) -> Result<(), Self::Error> {
        Ok(())
    }
}

#[test]
fn m2_headless_types_re_export_through_the_facade() {
    let mut tracker: SubmitTracker<&'static str> = SubmitTracker::new();
    assert!(tracker.begin());
    tracker.finish(Ok(()));
    assert!(tracker.is_submit_successful());
    assert_eq!(tracker.submit_count(), 1);

    let boxed: SubmitTracker<BoxError> = SubmitTracker::default();
    assert!(boxed.can_submit());

    let mut cache: ValidationCache<Holder, bool> = ValidationCache::new();
    cache.store(Holder::default(), true);
    assert_eq!(cache.get(&Holder::default()), Some(&true));
}

#[test]
fn contract_traits_are_implementable_through_facade_imports() {
    fn asserts<V: AsyncFieldValidation<Holder>, A: SubmitAction<Holder>>() {
        let _ = std::mem::size_of::<V>();
        let _ = std::mem::size_of::<A>();
    }
    asserts::<NoopValidation, NoopAction>();

    let holder = Holder::default();
    let path = FieldPath::new(&["name"]);
    let future = NoopValidation.validate_field(&holder, &path);
    drop(future);
    let mut action = NoopAction;
    let future = action.submit(&holder);
    drop(future);
}

#[test]
fn schema_export_document_round_trips_through_the_facade() {
    let json = r#"{
        "form": "Demo",
        "source_path": "src/demo.rs",
        "fields": [
            {
                "name": "email",
                "component": {"component": "input"},
                "value_type": "String",
                "source_value_type": "String",
                "optional": false,
                "wraps_in_option": true
            },
            {
                "name": "tags",
                "component": {"component": "list", "item": "input"},
                "value_type": "Vec<String>",
                "source_value_type": "Vec<String>",
                "optional": false,
                "wraps_in_option": false,
                "depends_on": "email"
            }
        ]
    }"#;

    let schema: FormSchema = serde_json::from_str(json).expect("deserialize through facade");
    assert_eq!(schema.form, "Demo");
    assert!(!schema.koruma_enabled, "absent flags default to false");
    assert_eq!(
        schema.field_names().collect::<Vec<_>>(),
        vec!["email", "tags"]
    );
    let tags = schema.field("tags").expect("tags entry");
    assert!(tags.is_list(), "list component tag deserializes");
    assert_eq!(tags.depends_on.as_deref(), Some("email"));

    let re = serde_json::to_string(&schema).expect("serialize through facade");
    let round: FormSchema = serde_json::from_str(&re).expect("round-trip");
    assert_eq!(round, schema);
}

#[test]
fn text_validators_re_export_through_the_facade() {
    assert!(gpui_form::text::is_valid_slug("my-slug-1"));
    assert!(gpui_form::text::is_valid_slug("abc"));
    assert!(!gpui_form::text::is_valid_slug("My Slug"));
    assert!(!gpui_form::text::is_valid_slug(""));
    assert!(!gpui_form::text::is_valid_slug("-lead"));
    assert!(!gpui_form::text::is_valid_slug("trail-"));
    assert!(!gpui_form::text::is_valid_slug("a--b"));
    assert!(!gpui_form::text::is_valid_slug("under_score"));

    assert!(gpui_form::text::is_valid_uuid(
        "550e8400-e29b-41d4-a716-446655440000"
    ));
    assert!(!gpui_form::text::is_valid_uuid(
        "550e8400e29b41d4a716446655440000"
    ));
    assert!(!gpui_form::text::is_valid_uuid("nope"));
    assert!(!gpui_form::text::is_valid_uuid(""));
}

#[cfg(feature = "koruma")]
#[test]
fn slug_and_uuid_koruma_validators_re_export_through_the_facade() {
    use gpui_form::text::{SlugValidation, UuidValidation};
    use koruma::Validate as _;

    let slug = SlugValidation::<String>::builder()
        .with_value("ignored".to_string())
        .build();
    assert!(slug.validate(&"abc-123".to_string()));
    assert!(!slug.validate(&"ABC".to_string()));
    assert_eq!(slug.to_string(), "Not a valid slug.");

    let uuid = UuidValidation::<String>::builder()
        .with_value("ignored".to_string())
        .build();
    assert!(uuid.validate(&"550e8400-e29b-41d4-a716-446655440000".to_string()));
    assert!(!uuid.validate(&"550e8400".to_string()));
    assert_eq!(uuid.to_string(), "Not a valid UUID.");
}

#[test]
fn new_schema_components_round_trip_through_the_facade() {
    use gpui_form::schema::registry::FormSchemaComponent;
    use gpui_form::schema::{ComponentKind, CustomRenderHint};

    // Exhaustive match through the facade: adding a variant to
    // `FormSchemaComponent` must break this helper, not silently pass.
    fn describe(component: &FormSchemaComponent) -> String {
        match component {
            FormSchemaComponent::Input => "input".to_string(),
            FormSchemaComponent::NumberInput {
                validation_type,
                kind,
            } => format!("number_input(validation_type={validation_type:?}, kind={kind:?})"),
            FormSchemaComponent::PhoneInput {
                country_field,
                region,
            } => format!("phone_input(country_field={country_field:?}, region={region:?})"),
            FormSchemaComponent::Checkbox => "checkbox".to_string(),
            FormSchemaComponent::Switch => "switch".to_string(),
            FormSchemaComponent::Select {
                searchable,
                partial,
            } => format!("select(searchable={searchable}, partial={partial})"),
            FormSchemaComponent::InfiniteSelect {
                searchable,
                max_depth,
            } => format!("infinite_select(searchable={searchable}, max_depth={max_depth:?})"),
            FormSchemaComponent::Custom {
                display_name,
                clearable,
                suggested_imports,
                render_hint,
                wrapper,
            } => format!(
                "custom(display_name={display_name:?}, clearable={clearable}, \
                 suggested_imports={suggested_imports:?}, render_hint={render_hint:?}, \
                 wrapper={wrapper:?})"
            ),
            FormSchemaComponent::DatePicker { min, max } => {
                format!("date_picker(min={min:?}, max={max:?})")
            },
            FormSchemaComponent::FilePicker => "file_picker".to_string(),
            FormSchemaComponent::Textarea { min_rows, max_rows } => {
                format!("textarea(min_rows={min_rows:?}, max_rows={max_rows:?})")
            },
            FormSchemaComponent::Radio { horizontal } => {
                format!("radio(horizontal={horizontal})")
            },
            FormSchemaComponent::Slider { min, max, step } => {
                format!("slider(min={min:?}, max={max:?}, step={step:?})")
            },
            FormSchemaComponent::Nested { form_struct } => {
                format!("nested(form_struct={form_struct:?})")
            },
            FormSchemaComponent::List {
                item,
                item_struct,
                add_label,
            } => {
                format!("list(item={item:?}, item_struct={item_struct:?}, add_label={add_label:?})")
            },
        }
    }

    let cases: Vec<(FormSchemaComponent, ComponentKind, &str)> = vec![
        (
            FormSchemaComponent::DatePicker {
                min: Some("1900-01-01".to_string()),
                max: Some("2024-12-31".to_string()),
            },
            ComponentKind::DatePicker,
            "date_picker(min=Some(\"1900-01-01\"), max=Some(\"2024-12-31\"))",
        ),
        (
            FormSchemaComponent::Custom {
                display_name: Some("Tags".to_string()),
                clearable: true,
                suggested_imports: vec!["crate::TagsInput".to_string()],
                render_hint: CustomRenderHint::Wrapper,
                wrapper: Some("crate::Wrap".to_string()),
            },
            ComponentKind::Custom,
            "custom(display_name=Some(\"Tags\")",
        ),
        (
            FormSchemaComponent::Textarea {
                min_rows: Some(2),
                max_rows: Some(6),
            },
            ComponentKind::Textarea,
            "textarea(min_rows=Some(2), max_rows=Some(6))",
        ),
        (
            FormSchemaComponent::Radio { horizontal: true },
            ComponentKind::Radio,
            "radio(horizontal=true)",
        ),
        (
            FormSchemaComponent::Slider {
                min: Some("0".to_string()),
                max: Some("100".to_string()),
                step: Some("5".to_string()),
            },
            ComponentKind::Slider,
            "slider(min=Some(\"0\"), max=Some(\"100\"), step=Some(\"5\"))",
        ),
        (
            FormSchemaComponent::PhoneInput {
                country_field: Some("country".to_string()),
                region: Some("FR".to_string()),
            },
            ComponentKind::PhoneInput,
            "phone_input(country_field=Some(\"country\"), region=Some(\"FR\"))",
        ),
    ];

    for (component, kind, expected) in cases {
        assert_eq!(component.kind(), kind, "{component:?}");
        let described = describe(&component);
        assert!(
            described.contains(expected) || described == expected,
            "{described} must contain {expected}"
        );
        let json = serde_json::to_string(&component).expect("serialize component");
        let restored: FormSchemaComponent =
            serde_json::from_str(&json).expect("deserialize component");
        assert_eq!(restored, component, "round-trip via {json}");
    }

    // Legacy bare tags still deserialize with defaulted payloads.
    let legacy_date: FormSchemaComponent =
        serde_json::from_str(r#"{"component":"date_picker"}"#).expect("legacy date_picker");
    assert_eq!(
        legacy_date,
        FormSchemaComponent::DatePicker {
            min: None,
            max: None,
        }
    );
    let legacy_custom: FormSchemaComponent =
        serde_json::from_str(r#"{"component":"custom"}"#).expect("legacy custom");
    assert_eq!(
        legacy_custom,
        FormSchemaComponent::Custom {
            display_name: None,
            clearable: false,
            suggested_imports: Vec::new(),
            render_hint: CustomRenderHint::Default,
            wrapper: None,
        }
    );
    let phone_region: FormSchemaComponent =
        serde_json::from_str(r#"{"component":"phone_input","region":"FR"}"#)
            .expect("phone_input region");
    assert_eq!(
        phone_region,
        FormSchemaComponent::PhoneInput {
            country_field: None,
            region: Some("FR".to_string()),
        }
    );
    assert!(
        describe(&phone_region).contains("region=Some(\"FR\")"),
        "{}",
        describe(&phone_region)
    );
    let phone_bare: FormSchemaComponent =
        serde_json::from_str(r#"{"component":"phone_input"}"#).expect("bare phone_input");
    assert_eq!(
        phone_bare,
        FormSchemaComponent::PhoneInput {
            country_field: None,
            region: None,
        }
    );
}

#[test]
fn field_layout_new_hints_re_export_through_the_facade() {
    use gpui_form::schema::FieldLayout;
    use gpui_form::schema::registry::FormSchemaLayout;

    let empty = FieldLayout::new();
    assert!(empty.is_empty());
    assert_eq!(empty.step, None);
    assert!(!empty.disabled);
    assert!(!empty.collapsible);
    assert_eq!(empty.columns, None);
    assert_eq!(empty.width, gpui_form::LayoutWidth::Full);

    let layout = FieldLayout::new()
        .with_step(Some("Account"))
        .with_disabled(true)
        .with_collapsible(true)
        .with_columns(Some(2))
        .with_width(gpui_form::LayoutWidth::Half);
    assert!(!layout.is_empty());
    assert_eq!(layout.step, Some("Account"));
    assert!(layout.disabled);
    assert!(layout.collapsible);
    assert_eq!(layout.columns, Some(2));
    assert_eq!(layout.width, gpui_form::LayoutWidth::Half);

    let exported = FormSchemaLayout::from(&layout);
    assert_eq!(exported.step.as_deref(), Some("Account"));
    assert!(exported.disabled);
    assert!(exported.collapsible);
    assert_eq!(exported.columns, Some(2));
    assert_eq!(exported.width, gpui_form::LayoutWidth::Half);
}

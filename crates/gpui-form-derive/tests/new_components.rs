use gpui_form::schema::components::CustomRenderHint;
use gpui_form::schema::registry::{FormSchema, FormSchemaComponent};
use gpui_form_derive::{GpuiForm, SelectItem};
use strum::EnumIter;

#[derive(
    Clone,
    Copy,
    Debug,
    Default,
    EnumIter,
    Eq,
    PartialEq,
    SelectItem,
    serde::Serialize,
    serde::Deserialize,
)]
pub enum RadioChoice {
    #[default]
    Alpha,
    Beta,
}
impl std::fmt::Display for RadioChoice {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Alpha => "Alpha",
            Self::Beta => "Beta",
        })
    }
}

pub struct BioShape;

impl gpui_form::custom::CustomComponentShape for BioShape {
    type State = String;

    fn new(_window: &mut gpui::Window, _cx: &mut gpui::Context<'_, Self::State>) -> Self::State {
        String::new()
    }
}

#[derive(GpuiForm)]
struct BoundedDates {
    #[gpui_form(component(date_picker(min = "2020-01-01", max = "2030-12-31")))]
    start: Option<String>,

    #[gpui_form(component(date_picker(
        min = ::gpui_form::runtime::date_picker::civil_date(2021, 6, 15),
        max = ::gpui_form::runtime::date_picker::civil_date(2029, 6, 15)
    )))]
    end: Option<String>,
}

#[derive(GpuiForm)]
struct TextForms {
    #[gpui_form(component(textarea))]
    body: String,

    #[gpui_form(component(textarea(min_rows = 2, max_rows = 6)))]
    notes: String,

    #[gpui_form(component(radio))]
    choice: RadioChoice,

    #[gpui_form(component(radio(horizontal)))]
    level: RadioChoice,

    #[gpui_form(component(radio(horizontal = true)))]
    size: RadioChoice,
}

#[derive(GpuiForm)]
struct Sliders {
    #[gpui_form(component(slider(min = 0, max = 100, step = 5)))]
    volume: u32,

    #[gpui_form(component(slider(min = -1.5, max = 2.5, step = 0.5)))]
    score: f32,

    #[gpui_form(component(slider(min = -10, max = 10, step = 1)), default = 0)]
    temperature: i32,

    #[gpui_form(component(slider(min = 0.0, max = 1.0, step = 0.1)), default = 0.5)]
    ratio: f64,
}

#[derive(GpuiForm)]
struct CustomForms {
    #[gpui_form(component(custom(
        shape = BioShape,
        display_name = "Biography",
        clearable,
        import = "my_app::ui::BioInput",
        import = "my_app::ui::BioState",
        render_hint = placeholder
    )))]
    bio: String,

    #[gpui_form(component(custom(shape = BioShape, wrapper = my_app::Wrapper)))]
    wrapped: String,
}

#[derive(GpuiForm)]
struct Wizard {
    #[gpui_form(component(input), step = "Account", columns = 2)]
    name: String,

    #[gpui_form(component(input), step = "Account", disabled)]
    email: String,

    #[gpui_form(component(input), step = "Profile", collapsible)]
    bio: String,
}

#[test]
fn date_picker_bounds_export_to_schema() {
    let schema = BoundedDatesFormSchema::schema();
    let start = schema.field("start").expect("start field");
    assert_eq!(
        start.component,
        FormSchemaComponent::DatePicker {
            min: Some("2020-01-01".to_string()),
            max: Some("2030-12-31".to_string()),
        }
    );
    let end = schema.field("end").expect("end field");
    match &end.component {
        FormSchemaComponent::DatePicker { min, max } => {
            assert!(min.is_some() && max.is_some(), "expr bounds recorded");
        },
        other => panic!("expected DatePicker component, got {other:?}"),
    }
}

#[test]
fn textarea_and_radio_export_to_schema() {
    let schema = TextFormsFormSchema::schema();
    assert_eq!(
        schema.field("body").expect("body").component,
        FormSchemaComponent::Textarea {
            min_rows: None,
            max_rows: None,
        }
    );
    assert_eq!(
        schema.field("notes").expect("notes").component,
        FormSchemaComponent::Textarea {
            min_rows: Some(2),
            max_rows: Some(6),
        }
    );
    assert_eq!(
        schema.field("choice").expect("choice").component,
        FormSchemaComponent::Radio { horizontal: false }
    );
    assert_eq!(
        schema.field("level").expect("level").component,
        FormSchemaComponent::Radio { horizontal: true }
    );
    assert_eq!(
        schema.field("size").expect("size").component,
        FormSchemaComponent::Radio { horizontal: true }
    );
}

#[test]
fn slider_bounds_export_and_defaults_apply() {
    let schema = SlidersFormSchema::schema();
    assert_eq!(
        schema.field("volume").expect("volume").component,
        FormSchemaComponent::Slider {
            min: Some("0".to_string()),
            max: Some("100".to_string()),
            step: Some("5".to_string()),
        }
    );
    assert_eq!(
        schema.field("score").expect("score").component,
        FormSchemaComponent::Slider {
            min: Some("-1.5".to_string()),
            max: Some("2.5".to_string()),
            step: Some("0.5".to_string()),
        }
    );
    let sliders = SlidersFormValueHolder::default();
    assert_eq!(sliders.temperature, 0);
    assert_eq!(sliders.ratio, 0.5);
}

#[test]
fn custom_introspection_exports_to_schema() {
    let schema = CustomFormsFormSchema::schema();
    let bio = schema.field("bio").expect("bio field");
    assert_eq!(bio.custom_shape.as_deref(), Some("BioShape"));
    assert_eq!(
        bio.component,
        FormSchemaComponent::Custom {
            display_name: Some("Biography".to_string()),
            clearable: true,
            suggested_imports: vec![
                "my_app::ui::BioInput".to_string(),
                "my_app::ui::BioState".to_string(),
            ],
            render_hint: CustomRenderHint::Placeholder,
            wrapper: None,
        }
    );
    let wrapped = schema.field("wrapped").expect("wrapped field");
    assert_eq!(
        wrapped.component,
        FormSchemaComponent::Custom {
            display_name: None,
            clearable: false,
            suggested_imports: Vec::new(),
            render_hint: CustomRenderHint::Wrapper,
            wrapper: Some("my_app :: Wrapper".to_string()),
        }
    );
}

#[test]
fn wizard_steps_and_layout_hints_export_and_round_trip() {
    let schema = WizardFormSchema::schema();
    assert_eq!(schema.steps(), vec!["Account", "Profile"]);
    let account: Vec<&str> = schema
        .fields_for_step("Account")
        .iter()
        .map(|field| field.name.as_str())
        .collect();
    assert_eq!(account, vec!["name", "email"]);
    let profile: Vec<&str> = schema
        .fields_for_step("Profile")
        .iter()
        .map(|field| field.name.as_str())
        .collect();
    assert_eq!(profile, vec!["bio"]);
    assert!(schema.fields_for_step("Missing").is_empty());

    let name = schema.field("name").expect("name field");
    assert_eq!(name.layout.step.as_deref(), Some("Account"));
    assert_eq!(name.layout.columns, Some(2));
    assert!(!name.layout.disabled);
    let email = schema.field("email").expect("email field");
    assert!(email.layout.disabled);
    let bio = schema.field("bio").expect("bio field");
    assert!(bio.layout.collapsible);

    let json = serde_json::to_string(&schema).expect("schema serializes");
    let restored: FormSchema = serde_json::from_str(&json).expect("schema round-trips");
    assert_eq!(restored, schema);
    assert_eq!(restored.steps(), vec!["Account", "Profile"]);
}

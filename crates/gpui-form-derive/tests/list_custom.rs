use gpui_form::schema::components::ComponentKind;
use gpui_form::schema::registry::FormSchemaComponent;
use gpui_form_derive::GpuiForm;

pub struct TagShape;

impl gpui_form::custom::CustomComponentShape for TagShape {
    type State = String;

    fn new(_window: &mut gpui::Window, _cx: &mut gpui::Context<'_, Self::State>) -> Self::State {
        String::new()
    }

    const COMPONENT_PATH: Option<&'static str> = Some("TagInput");
}

#[derive(GpuiForm)]
struct Labelled {
    #[gpui_form(component(list(item = custom(
        shape = TagShape,
        component = crate::TagInput,
        display_name = "Tag",
        clearable
    ))))]
    tags: Vec<String>,
}

#[test]
fn custom_list_item_exports_schema_metadata() {
    let schema = LabelledFormSchema::schema();
    let tags = schema.field("tags").expect("tags field");
    assert_eq!(
        tags.component,
        FormSchemaComponent::List {
            item: ComponentKind::Custom,
            item_struct: Some("TagShape".to_string()),
            add_label: None,
        }
    );
    assert_eq!(tags.custom_shape.as_deref(), Some("TagShape"));
    assert_eq!(tags.custom_component.as_deref(), Some("crate :: TagInput"));
}

#[test]
fn custom_list_items_convert_and_mutate_like_scalar_lists() {
    let original = Labelled {
        tags: vec!["rust".to_string(), "gpui".to_string()],
    };
    let mut holder = LabelledFormValueHolder::from(original);
    assert_eq!(holder.tags_items(), &["rust", "gpui"]);

    holder.add_tags("forms".to_string());
    holder.insert_tags(1, "derive".to_string());
    assert_eq!(holder.tags_items(), &["rust", "derive", "gpui", "forms"]);
    holder.move_tags(3, 0);
    assert_eq!(holder.tags_items()[0], "forms");
    holder.swap_tags(0, 3);
    assert_eq!(holder.tags_items()[0], "gpui");
    holder.remove_tags(1);
    assert_eq!(holder.tags_items(), &["gpui", "derive", "forms"]);

    let back: Labelled = holder.into();
    assert_eq!(
        back.tags,
        vec![
            "gpui".to_string(),
            "derive".to_string(),
            "forms".to_string()
        ]
    );
}

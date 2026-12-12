use gpui_form_derive::GpuiForm;

#[derive(GpuiForm)]
struct TagsForm {
    #[gpui_form(component(list(item = input)))]
    tags: Vec<String>,
}

#[derive(GpuiForm)]
#[gpui_form(koruma)]
struct Profile {
    #[gpui_form(component(list(item = input)))]
    tags: Vec<String>,

    #[gpui_form(component(input))]
    name: String,
}

#[derive(GpuiForm)]
#[gpui_form(empty)]
struct Blank {}

#[test]
fn holder_reorder_ops_on_plain_list() {
    let mut holder = TagsFormFormValueHolder {
        tags: vec!["a".to_string(), "b".to_string(), "c".to_string()],
    };
    holder.insert_tags(1, "x".to_string());
    assert_eq!(holder.tags_items(), &["a", "x", "b", "c"]);
    holder.move_tags(0, 2);
    assert_eq!(holder.tags_items(), &["x", "b", "a", "c"]);
    holder.move_tags(1, 1);
    assert_eq!(
        holder.tags_items(),
        &["x", "b", "a", "c"],
        "from == to is a no-op"
    );
    holder.swap_tags(0, 3);
    assert_eq!(holder.tags_items(), &["c", "b", "a", "x"]);
    holder.tags_items_mut()[1] = "bee".to_string();
    assert_eq!(holder.tags_items()[1], "bee");
}

#[test]
fn holder_reorder_ops_on_optional_list_tolerate_absent() {
    let mut optional = OptionalTagsFormFormValueHolder::default();
    assert!(optional.tags.is_none());
    optional.move_tags(0, 1);
    optional.swap_tags(0, 1);
    assert!(optional.tags.is_none(), "move/swap on None are no-ops");
    optional.insert_tags(0, "a".to_string());
    assert_eq!(optional.tags_items(), &["a"]);
    optional.add_tags("b".to_string());
    optional.move_tags(1, 0);
    assert_eq!(optional.tags_items(), &["b", "a"]);
}

#[derive(GpuiForm)]
struct OptionalTagsForm {
    #[gpui_form(component(list(item = input)))]
    tags: Option<Vec<String>>,
}

#[test]
fn facade_list_ops_delegate_and_remap_per_item_touched() {
    let mut state = TagsFormFormState::new(TagsFormFormValueHolder {
        tags: vec!["a".to_string(), "b".to_string(), "c".to_string()],
    });
    state.touch(&TagsFormFormPath::tags(1));
    assert!(state.is_touched(&TagsFormFormPath::tags(1)));

    state.remove_tags(0);
    assert!(state.is_touched(&TagsFormFormPath::tags(0)));
    assert!(!state.is_touched(&TagsFormFormPath::tags(1)));

    state.insert_tags(0, "x".to_string());
    assert!(state.is_touched(&TagsFormFormPath::tags(1)));

    state.move_tags(1, 0);
    assert!(state.is_touched(&TagsFormFormPath::tags(0)));

    state.swap_tags(0, 2);
    assert!(state.is_touched(&TagsFormFormPath::tags(2)));

    assert_eq!(state.current().tags_items(), &["c", "x", "b"]);
    let touched: Vec<String> = state
        .touched_fields()
        .iter()
        .map(ToString::to_string)
        .collect();
    assert_eq!(touched, vec!["tags.2"]);
}

#[test]
fn facade_optional_list_ops_on_none_do_not_remap_touched() {
    let mut state = OptionalTagsFormFormState::new(OptionalTagsFormFormValueHolder::default());
    assert!(state.current().tags.is_none());
    state.touch(&OptionalTagsFormFormPath::tags(1));
    assert!(state.is_touched(&OptionalTagsFormFormPath::tags(1)));
    state.remove_tags(0);
    assert!(
        state.is_touched(&OptionalTagsFormFormPath::tags(1)),
        "remove on None must not remap"
    );
    assert!(!state.is_touched(&OptionalTagsFormFormPath::tags(0)));
    state.move_tags(1, 0);
    assert!(
        state.is_touched(&OptionalTagsFormFormPath::tags(1)),
        "move on None must not remap"
    );
    state.swap_tags(1, 2);
    assert!(
        state.is_touched(&OptionalTagsFormFormPath::tags(1)),
        "swap on None must not remap"
    );
    state.insert_tags(0, "x".to_string());
    assert!(
        state.is_touched(&OptionalTagsFormFormPath::tags(1)),
        "insert on None must not remap"
    );
    assert!(state.current().tags.is_none());
}

#[test]
fn touched_fields_roots_only_match_declaration_order() {
    let mut state = ProfileFormState::new(ProfileFormValueHolder::default());
    state.touch(&ProfileFormPath::name());
    state.touch(&ProfileFormPath::tags_root());
    let touched: Vec<String> = state
        .touched_fields()
        .iter()
        .map(ToString::to_string)
        .collect();
    assert_eq!(touched, vec!["tags", "name"], "roots in declaration order");

    state.touch(&ProfileFormPath::tags(0).join(&ProfileFormPath::name()));
    assert!(state.is_touched(&ProfileFormPath::tags(0).join(&ProfileFormPath::name())));
    state.clear_touched(&ProfileFormPath::tags(0).join(&ProfileFormPath::name()));
    assert!(!state.is_touched(&ProfileFormPath::tags(0).join(&ProfileFormPath::name())));
}

#[test]
fn reset_field_restores_baseline_and_clears_touched() {
    let mut state = ProfileFormState::new(ProfileFormValueHolder {
        tags: vec!["a".to_string(), "b".to_string()],
        name: Some("ada".to_string()),
    });
    state.current_mut().tags = vec!["x".to_string()];
    state.current_mut().name = Some("grace".to_string());
    state.touch(&ProfileFormPath::tags_root());
    state.touch(&ProfileFormPath::tags(0));
    state.touch(&ProfileFormPath::name());

    state.reset_field(&ProfileFormPath::tags(0));
    assert_eq!(state.current().tags_items(), &["a", "b"]);
    assert!(!state.is_touched(&ProfileFormPath::tags_root()));
    assert!(!state.is_touched(&ProfileFormPath::tags(0)));
    assert!(
        state.is_touched(&ProfileFormPath::name()),
        "other fields keep touched state"
    );
    assert_eq!(state.current().name.as_deref(), Some("grace"));

    state.reset_field(&ProfileFormPath::new(&["nope"]));
    assert_eq!(
        state.current().name.as_deref(),
        Some("grace"),
        "unknown path is a no-op"
    );

    let mut blank = BlankFormState::new(BlankFormValueHolder::default());
    blank.reset_field(&BlankFormPath::new(&["anything"]));
}

#[test]
fn validate_field_reruns_whole_form_validation_and_filters_by_path() {
    let mut state = ProfileFormState::new(ProfileFormValueHolder::default());
    let name_error = state
        .validate_field(&ProfileFormPath::name())
        .expect("absent name fails required");
    assert_eq!(name_error.issue_keys(), vec!["validation.required"]);
    assert!(
        state.validation().is_some(),
        "validate_field populates the shared cache"
    );
    assert!(
        state
            .validate_field(&ProfileFormPath::tags_root())
            .is_none()
    );

    state.current_mut().name = Some("ada".to_string());
    assert!(state.validate_field(&ProfileFormPath::name()).is_none());
}

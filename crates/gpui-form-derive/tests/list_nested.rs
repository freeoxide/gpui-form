use gpui_form::core::FormFieldErrors as _;
use gpui_form_derive::GpuiForm;
use koruma_collection::collection::NonEmptyValidation;

#[derive(Clone, Debug, Default, GpuiForm, Eq, PartialEq, koruma::Koruma)]
pub struct Contact {
    #[gpui_form(component(input))]
    #[koruma(NonEmptyValidation::<_>::builder())]
    pub name: String,

    #[gpui_form(component(input))]
    #[koruma(NonEmptyValidation::<_>::builder())]
    pub email: String,
}

fn contact(name: &str, email: &str) -> Contact {
    Contact {
        name: name.to_string(),
        email: email.to_string(),
    }
}

#[derive(GpuiForm)]
struct Team {
    #[gpui_form(component(list(item = nested)))]
    #[koruma(nested)]
    contacts: Vec<Contact>,
}

#[derive(GpuiForm)]
struct OptionalTeam {
    #[gpui_form(component(list(item = nested)))]
    #[koruma(nested)]
    contacts: Option<Vec<Contact>>,
}

#[derive(GpuiForm)]
#[gpui_form(koruma)]
struct CappedTeam {
    #[gpui_form(component(list(item = nested)))]
    #[koruma(nested)]
    #[koruma(koruma_collection::collection::LenValidation::<_>::builder().min(2).max(10))]
    contacts: Vec<Contact>,
}

#[test]
fn holder_stores_nested_holders_and_converts_both_ways() {
    let team = Team {
        contacts: vec![
            contact("ada", "ada@example.com"),
            contact("grace", "grace@example.com"),
        ],
    };
    let holder = TeamFormValueHolder::from(team);
    let first: &ContactFormValueHolder = &holder.contacts[0];
    assert_eq!(first.name.as_deref(), Some("ada"));
    assert_eq!(holder.contacts.len(), 2);

    let back: Team = holder.into();
    assert_eq!(back.contacts.len(), 2);
    assert_eq!(back.contacts[1].email, "grace@example.com");
}

#[test]
fn optional_nested_list_converts_both_ways() {
    let team = OptionalTeam {
        contacts: Some(vec![contact("ada", "ada@example.com")]),
    };
    let holder = OptionalTeamFormValueHolder::from(team);
    assert_eq!(holder.contacts_items().len(), 1);
    assert_eq!(holder.contacts_items()[0].name.as_deref(), Some("ada"));
    let back: OptionalTeam = holder.into();
    assert_eq!(back.contacts.expect("some contacts").len(), 1);

    let empty: OptionalTeam = OptionalTeamFormValueHolder::default().into();
    assert!(empty.contacts.is_none());
}

#[test]
fn nested_list_holder_ops_work_on_both_shapes() {
    let mut holder = TeamFormValueHolder::default();
    holder.add_contacts(ContactFormValueHolder::default());
    holder.insert_contacts(0, ContactFormValueHolder::default());
    assert_eq!(holder.contacts_items().len(), 2);
    holder.move_contacts(0, 1);
    holder.swap_contacts(0, 1);
    holder.remove_contacts(0);
    assert_eq!(holder.contacts_items().len(), 1);

    let mut optional = OptionalTeamFormValueHolder::default();
    assert!(optional.contacts.is_none());
    optional.add_contacts(ContactFormValueHolder::default());
    optional.insert_contacts(0, ContactFormValueHolder::default());
    optional.move_contacts(0, 1);
    optional.swap_contacts(0, 1);
    assert_eq!(optional.contacts_items().len(), 2);
    optional.contacts_items_mut()[0].name = Some("ada".to_string());
    assert_eq!(optional.contacts_items()[0].name.as_deref(), Some("ada"));
}

#[test]
fn nested_koruma_validation_fires_per_item() {
    let holder = TeamFormValueHolder {
        contacts: vec![
            ContactFormValueHolder {
                name: Some("ada".to_string()),
                email: Some("ada@example.com".to_string()),
            },
            ContactFormValueHolder::default(),
            ContactFormValueHolder {
                name: Some("grace".to_string()),
                email: Some("".to_string()),
            },
        ],
    };
    assert!(holder.validate().is_err());
    let errors = holder.validate_fields();
    assert_eq!(errors.is_empty(), holder.validate().is_ok());

    assert!(errors.contacts_item_errors(0).is_none());
    let item1 = errors.contacts_item_errors(1).expect("item 1 fails nested");
    assert!(item1.error_for(&ContactFormPath::name()).is_some());
    let item2 = errors.contacts_item_errors(2).expect("item 2 fails nested");
    assert!(item2.error_for(&ContactFormPath::email()).is_some());
    assert!(errors.contacts_item_errors(99).is_none());

    let failing: Vec<usize> = errors
        .contacts_failing_items()
        .map(|(index, _)| index)
        .collect();
    assert_eq!(failing, vec![1, 2]);

    let root = errors.error_for(&TeamFormPath::contacts_root());
    assert!(
        root.is_none(),
        "no whole-vector validator: root path stays clear"
    );
}

#[test]
fn error_for_routes_item_and_joined_item_paths() {
    let holder = TeamFormValueHolder {
        contacts: vec![
            ContactFormValueHolder {
                name: Some("ada".to_string()),
                email: Some("ada@example.com".to_string()),
            },
            ContactFormValueHolder::default(),
        ],
    };
    let errors = holder.validate_fields();

    assert!(errors.error_for(&TeamFormPath::contacts(0)).is_none());
    let item_error = errors
        .error_for(&TeamFormPath::contacts(1))
        .expect("item 1 path routes to its per-item error");
    assert_eq!(item_error.path().to_string(), "contacts");
    assert_eq!(item_error.issue_keys(), vec!["validation.invalid"]);

    let joined = TeamFormPath::contacts(1).join(&ContactFormPath::email());
    assert_eq!(joined.to_string(), "contacts.1.email");
    let joined_error = errors
        .error_for(&joined)
        .expect("joined item path routes to the per-item error");
    assert_eq!(joined_error.issue_keys(), vec!["validation.invalid"]);

    let failing_paths: Vec<String> = errors
        .failing_fields()
        .map(|(path, _)| path.to_string())
        .collect();
    assert_eq!(failing_paths, vec!["contacts.1"]);
}

#[test]
fn nested_list_schema_metadata_records_only_synthetic_validator() {
    let schema = TeamFormSchema::schema();
    let contacts = schema.field("contacts").expect("contacts field");
    assert!(
        !contacts.validations.iter().any(|v| v == "NestedValidation"),
        "stale NestedValidation must be suppressed: {:?}",
        contacts.validations
    );
    assert!(
        contacts
            .validations
            .iter()
            .any(|v| v == "TeamFormNestedListValidation"),
        "synthetic validator recorded: {:?}",
        contacts.validations
    );
}

#[test]
fn valid_nested_list_passes_and_agrees_with_validate() {
    let holder = TeamFormValueHolder {
        contacts: vec![ContactFormValueHolder {
            name: Some("ada".to_string()),
            email: Some("ada@example.com".to_string()),
        }],
    };
    assert!(holder.validate().is_ok());
    assert!(holder.validate_fields().is_empty());

    let optional_none = OptionalTeamFormValueHolder::default();
    assert!(optional_none.validate().is_ok());
    assert!(optional_none.validate_fields().is_empty());

    let optional_bad = OptionalTeamFormValueHolder {
        contacts: Some(vec![ContactFormValueHolder::default()]),
    };
    assert!(optional_bad.validate().is_err());
    assert_eq!(
        optional_bad.validate_fields().is_empty(),
        optional_bad.validate().is_ok()
    );
    let errors = optional_bad.validate_fields();
    assert!(errors.contacts_item_errors(0).is_some());
}

#[test]
fn whole_vector_len_validator_still_fires_alongside_nested_items() {
    let holder = CappedTeamFormValueHolder {
        contacts: vec![ContactFormValueHolder {
            name: Some("ada".to_string()),
            email: Some("ada@example.com".to_string()),
        }],
    };
    assert!(
        holder.validate().is_err(),
        "one contact violates Len(min=2)"
    );
    let errors = holder.validate_fields();
    assert_eq!(errors.is_empty(), holder.validate().is_ok());

    let root = errors
        .error_for(&CappedTeamFormPath::contacts_root())
        .expect("whole-vector failure routes to the root path");
    assert!(
        root.issue_keys().contains(&"validation.len"),
        "root keys carry the whole-vector failure: {:?}",
        root.issue_keys()
    );
    assert!(
        errors.contacts_item_errors(0).is_none(),
        "the single item is valid"
    );

    let failing_paths: Vec<String> = errors
        .failing_fields()
        .map(|(path, _)| path.to_string())
        .collect();
    assert_eq!(failing_paths, vec!["contacts"]);

    let bad_and_short = CappedTeamFormValueHolder {
        contacts: vec![ContactFormValueHolder::default()],
    };
    let errors = bad_and_short.validate_fields();
    assert_eq!(errors.is_empty(), bad_and_short.validate().is_ok());
    assert!(errors.contacts_item_errors(0).is_some());
    let failing_paths: Vec<String> = errors
        .failing_fields()
        .map(|(path, _)| path.to_string())
        .collect();
    assert_eq!(
        failing_paths,
        vec!["contacts.0", "contacts"],
        "item path plus root path when both nested and whole-vector validation fail"
    );
    let generic: Vec<String> = errors
        .failing_paths()
        .iter()
        .map(ToString::to_string)
        .collect();
    assert_eq!(generic, failing_paths);
}

#[derive(GpuiForm)]
#[gpui_form(koruma)]
pub struct Named {
    #[gpui_form(component(input))]
    pub name: String,
}

impl AsRef<str> for NamedFormValueHolder {
    fn as_ref(&self) -> &str {
        self.name.as_deref().unwrap_or("")
    }
}

impl koruma_collection::collection::HasLen for NamedFormValueHolder {
    fn len(&self) -> usize {
        self.name.as_deref().unwrap_or("").chars().count()
    }
}

#[derive(GpuiForm)]
struct NamedTeam {
    #[gpui_form(component(list(item = nested)))]
    #[koruma(nested)]
    #[koruma(each(koruma_collection::collection::LenValidation::<_>::builder().min(2).max(20)))]
    #[koruma(each(koruma_collection::collection::NonEmptyValidation::<_>::builder()))]
    members: Vec<Named>,
}

fn named(name: &str) -> NamedFormValueHolder {
    NamedFormValueHolder {
        name: Some(name.to_string()),
    }
}

#[test]
fn nested_list_each_only_failure_surfaces_element_error_and_routes() {
    // "x" passes nested validation (present) but fails the each Len validator.
    let holder = NamedTeamFormValueHolder {
        members: vec![named("ada"), named("x")],
    };
    assert!(holder.validate().is_err());
    let errors = holder.validate_fields();
    assert_eq!(errors.is_empty(), holder.validate().is_ok());

    assert!(
        errors.members_element_error(0).is_none(),
        "item 0 passes each validators"
    );
    assert!(
        errors.members_element_error(1).is_some(),
        "item 1 fails each validators"
    );
    assert!(
        errors.error_for(&NamedTeamFormPath::members(1)).is_some(),
        "indexed error_for routes each-only failures"
    );
    assert!(errors.error_for(&NamedTeamFormPath::members(0)).is_none());

    let failing: Vec<String> = errors
        .failing_fields()
        .map(|(path, _)| path.to_string())
        .collect();
    assert!(
        failing.iter().any(|path| path == "members.1"),
        "failing_fields includes the each-only item: {failing:?}"
    );

    let error = errors
        .error_for(&NamedTeamFormPath::members(1))
        .expect("item 1 error");
    assert_eq!(
        error.issue_keys(),
        vec!["validation.len"],
        "only the failing each validator contributes its key"
    );
}

#[test]
fn nested_list_each_failure_deduplicates_items_and_keys_accurately() {
    let holder = NamedTeamFormValueHolder {
        members: vec![named("")],
    };
    let errors = holder.validate_fields();
    assert!(errors.members_element_error(0).is_some());
    let failing: Vec<String> = errors
        .failing_fields()
        .map(|(path, _)| path.to_string())
        .collect();
    assert_eq!(
        failing.iter().filter(|path| *path == "members.0").count(),
        1,
        "an item failing both nested and each is emitted once: {failing:?}"
    );
    let error = errors
        .error_for(&NamedTeamFormPath::members(0))
        .expect("item 0 error");
    assert!(
        error.issue_keys().contains(&"validation.len"),
        "{:?}",
        error.issue_keys()
    );
    assert!(
        error.issue_keys().contains(&"validation.non_empty"),
        "{:?}",
        error.issue_keys()
    );
}

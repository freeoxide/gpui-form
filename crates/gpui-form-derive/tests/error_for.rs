use gpui_form::core::FormFieldErrors;
use gpui_form_derive::GpuiForm;

#[derive(GpuiForm, koruma::Koruma)]
struct SeatsForm {
    #[gpui_form(component(number_input))]
    #[koruma(koruma_collection::numeric::RangeValidation::<_>.min(1).max(12))]
    seats: u32,
}

#[derive(GpuiForm, koruma::Koruma)]
#[gpui_form(koruma)]
struct NameForm {
    #[gpui_form(component(input))]
    name: String,
}

#[derive(
    Clone, Debug, Default, PartialEq, Eq, koruma::Koruma, serde::Serialize, serde::Deserialize,
)]
#[koruma(newtype)]
pub struct RequestCode {
    #[koruma(koruma_collection::collection::LenValidation::<_>.min(2).max(8))]
    pub value: String,
}

impl ::core::str::FromStr for RequestCode {
    type Err = ();
    fn from_str(text: &str) -> Result<Self, Self::Err> {
        Ok(Self {
            value: text.to_string(),
        })
    }
}

#[derive(GpuiForm, koruma::Koruma)]
struct CodeForm {
    #[gpui_form(component(input))]
    #[koruma(newtype)]
    code: RequestCode,
}

#[derive(
    Clone, Debug, Default, PartialEq, Eq, koruma::Koruma, serde::Serialize, serde::Deserialize,
)]
#[koruma(newtype)]
pub struct Ticket {
    #[koruma(koruma_collection::collection::NonEmptyValidation::<_>)]
    pub id: String,
}

impl ::core::str::FromStr for Ticket {
    type Err = ();
    fn from_str(text: &str) -> Result<Self, Self::Err> {
        Ok(Self {
            id: text.to_string(),
        })
    }
}

#[derive(GpuiForm, koruma::Koruma)]
struct TicketForm {
    #[gpui_form(component(input))]
    #[koruma(newtype)]
    ticket: Option<Ticket>,
}

#[test]
fn error_for_surfaces_range_failure_and_none_when_valid() {
    let failing = SeatsFormFormValueHolder { seats: Some(13) };
    let errors = failing.validate_fields();
    assert!(errors.has_errors());
    let field_error = errors
        .error_for(&SeatsFormFormPath::seats())
        .expect("range failure must surface through the typed path");
    assert_eq!(field_error.path().to_string(), "seats");
    assert_eq!(field_error.issue_keys(), vec!["validation.range"]);

    let passing = SeatsFormFormValueHolder { seats: Some(5) };
    let errors = passing.validate_fields();
    assert!(errors.is_empty());
    assert!(errors.error_for(&SeatsFormFormPath::seats()).is_none());
}

#[test]
fn required_failure_reports_required_key() {
    let errors = SeatsFormFormValueHolder::default().validate_fields();
    let field_error = errors
        .error_for(&SeatsFormFormPath::seats())
        .expect("absent default must fail synthetic required");
    assert_eq!(field_error.issue_keys(), vec!["validation.required"]);
}

#[test]
fn validate_fields_agrees_with_raw_koruma_validate() {
    let holder = SeatsFormFormValueHolder { seats: Some(0) };
    assert_eq!(
        holder.validate_fields().is_empty(),
        holder.validate().is_ok()
    );
    let holder = SeatsFormFormValueHolder { seats: Some(2) };
    assert_eq!(
        holder.validate_fields().is_empty(),
        holder.validate().is_ok()
    );
}

#[test]
fn unknown_and_wrong_name_paths_return_none() {
    let errors = SeatsFormFormValueHolder { seats: Some(13) }.validate_fields();
    assert!(errors.has_errors());
    assert!(
        errors
            .error_for(&SeatsFormFormPath::new(&["nope"]))
            .is_none()
    );
    assert!(
        errors
            .error_for(&SeatsFormFormPath::new(&["seats", "deep"]))
            .is_none()
    );
}

#[test]
fn struct_level_koruma_form_gains_the_surface() {
    let errors = NameFormFormValueHolder::default().validate_fields();
    let field_error = errors
        .error_for(&NameFormFormPath::name())
        .expect("empty name must fail synthetic required");
    assert_eq!(field_error.issue_keys(), vec!["validation.required"]);

    let ok = NameFormFormValueHolder {
        name: Some("ada".to_string()),
    }
    .validate_fields();
    assert!(ok.is_empty());
    assert!(ok.error_for(&NameFormFormPath::name()).is_none());
}

#[test]
fn typed_accessors_mirror_koruma_getters() {
    let errors = SeatsFormFormValueHolder { seats: Some(13) }.validate_fields();
    let typed = errors
        .seats()
        .expect("typed accessor mirrors koruma getter");
    assert!(!typed.is_empty());
    assert!(
        typed.range_validation().is_some(),
        "range getter survived re-keying"
    );
}

#[test]
fn failing_fields_and_failing_paths_are_declaration_ordered() {
    let errors = CodeFormFormValueHolder::default().validate_fields();
    let failing = errors.failing_fields().collect::<Vec<_>>();
    assert_eq!(failing.len(), 1);
    assert_eq!(failing[0].0.to_string(), "code");

    fn generic_paths<E: FormFieldErrors>(errors: &E) -> Vec<String> {
        errors
            .failing_paths()
            .iter()
            .map(|path| path.to_string())
            .collect()
    }
    assert_eq!(generic_paths(&errors), vec!["code"]);
}

#[test]
fn newtype_with_validators_reports_required_and_generic_inner_key() {
    let missing = CodeFormFormValueHolder::default().validate_fields();
    let field_error = missing
        .error_for(&CodeFormFormPath::code())
        .expect("absent newtype must fail synthetic required");
    assert_eq!(field_error.issue_keys(), vec!["validation.required"]);

    let holder = CodeFormFormValueHolder {
        code: Some(RequestCode {
            value: "A".to_string(),
        }),
    };
    let failing = holder.validate_fields();
    let field_error = failing
        .error_for(&CodeFormFormPath::code())
        .expect("short code must fail");
    assert_eq!(field_error.issue_keys(), vec!["validation.invalid"]);
}

#[test]
fn bare_newtype_on_optional_field_surfaces_inner_error() {
    let holder = TicketFormFormValueHolder {
        ticket: Some(Ticket { id: String::new() }),
    };
    let errors = holder.validate_fields();
    let field_error = errors
        .error_for(&TicketFormFormPath::ticket())
        .expect("empty ticket id must fail");
    assert_eq!(field_error.issue_keys(), vec!["validation.invalid"]);

    let holder = TicketFormFormValueHolder {
        ticket: Some(Ticket {
            id: "T-1".to_string(),
        }),
    };
    assert!(holder.validate_fields().is_empty());
}

#[test]
fn error_enum_payload_borrows_the_koruma_error() {
    let errors = CodeFormFormValueHolder::default().validate_fields();
    if let Some(CodeFormFormFieldError::Code(wrapper)) = errors.error_for(&CodeFormFormPath::code())
    {
        assert!(wrapper.required_validation().is_some());
    } else {
        panic!("expected the Code variant with the koruma wrapper payload");
    }
}

#[derive(GpuiForm, koruma::Koruma)]
#[gpui_form(koruma)]
struct NewtypeRequiredIfForm {
    #[gpui_form(component(switch))]
    flag: bool,

    #[gpui_form(component(input), required_if = flag)]
    #[koruma(newtype)]
    code: Option<RequestCode>,
}

#[test]
fn newtype_with_required_if_validates_both_layers() {
    let absent = NewtypeRequiredIfFormFormValueHolder {
        flag: true,
        code: None,
    };
    assert!(
        absent.validate().is_err(),
        "required_if fires for absent newtype"
    );
    let errors = absent.validate_fields();
    let error = errors
        .error_for(&NewtypeRequiredIfFormFormPath::code())
        .expect("absent required newtype surfaces an error");
    assert_eq!(error.issue_keys(), vec!["validation.required"]);

    let short = NewtypeRequiredIfFormFormValueHolder {
        flag: true,
        code: Some(RequestCode {
            value: "A".to_string(),
        }),
    };
    assert!(short.validate().is_err(), "inner newtype validation fires");
    let errors = short.validate_fields();
    let error = errors
        .error_for(&NewtypeRequiredIfFormFormPath::code())
        .expect("short newtype surfaces an error");
    assert_eq!(error.issue_keys(), vec!["validation.invalid"]);

    let ok = NewtypeRequiredIfFormFormValueHolder {
        flag: false,
        code: None,
    };
    assert!(ok.validate().is_ok());
}

#[derive(
    Clone, Debug, Default, PartialEq, Eq, koruma::Koruma, serde::Serialize, serde::Deserialize,
)]
#[koruma(newtype)]
pub struct PhoneCode {
    #[koruma(koruma_collection::collection::NonEmptyValidation::<_>)]
    pub value: String,
}

impl AsRef<str> for PhoneCode {
    fn as_ref(&self) -> &str {
        &self.value
    }
}

#[derive(GpuiForm, koruma::Koruma)]
#[gpui_form(koruma)]
struct NewtypePhoneForm {
    #[gpui_form(component(phone_input(region = "US")))]
    #[koruma(newtype)]
    phone: Option<PhoneCode>,
}

#[test]
fn newtype_with_phone_input_validates_both_layers() {
    let valid = NewtypePhoneFormFormValueHolder {
        phone: Some(PhoneCode {
            value: "415 555 2671".to_string(),
        }),
    };
    assert!(valid.validate().is_ok());

    let invalid = NewtypePhoneFormFormValueHolder {
        phone: Some(PhoneCode {
            value: "not-a-phone".to_string(),
        }),
    };
    assert!(invalid.validate().is_err(), "phone layer fires");
    let errors = invalid.validate_fields();
    let error = errors
        .error_for(&NewtypePhoneFormFormPath::phone())
        .expect("phone failure surfaces");
    assert_eq!(error.issue_keys(), vec!["validation.phone_number"]);

    let empty = NewtypePhoneFormFormValueHolder {
        phone: Some(PhoneCode {
            value: String::new(),
        }),
    };
    assert!(empty.validate().is_err(), "inner newtype layer fires");
    let errors = empty.validate_fields();
    let error = errors
        .error_for(&NewtypePhoneFormFormPath::phone())
        .expect("inner failure surfaces");
    assert_eq!(error.issue_keys(), vec!["validation.invalid"]);

    let absent = NewtypePhoneFormFormValueHolder { phone: None };
    assert!(
        absent.validate().is_ok(),
        "optional newtype phone may be absent"
    );
}

#[derive(GpuiForm, koruma::Koruma)]
struct LabeledForm {
    #[gpui_form(component(input))]
    #[koruma(
        at_least = koruma_collection::collection::LenValidation::<_>.min(2).max(100),
        at_most = koruma_collection::collection::LenValidation::<_>.min(0).max(5)
    )]
    code: String,

    #[gpui_form(component(input))]
    #[koruma(full(koruma_collection::general::RequiredValidation::<_>))]
    nickname: Option<String>,
}

fn labeled(code: &str, nickname: Option<&str>) -> LabeledFormFormValueHolder {
    LabeledFormFormValueHolder {
        code: Some(code.to_string()),
        nickname: nickname.map(str::to_string),
    }
}

#[test]
fn labeled_validators_of_the_same_kind_fail_independently() {
    let short = labeled("a", Some("ada")).validate_fields();
    let code = short.code().expect("the short code fails");
    assert!(code.at_least().is_some());
    assert!(code.at_most().is_none());
    assert_eq!(
        short
            .error_for(&LabeledFormFormPath::code())
            .expect("the short code routes")
            .issue_keys(),
        vec!["validation.len"]
    );

    let long = labeled("abcdefg", Some("ada")).validate_fields();
    let code = long.code().expect("the long code fails");
    assert!(code.at_least().is_none());
    assert!(code.at_most().is_some());

    assert!(labeled("abc", Some("ada")).validate_fields().is_empty());
}

#[test]
fn full_target_reaches_the_mirrored_optional_field() {
    let errors = labeled("abc", None).validate_fields();
    assert_eq!(
        errors
            .error_for(&LabeledFormFormPath::nickname())
            .expect("the missing nickname fails")
            .issue_keys(),
        vec!["validation.required"]
    );
}

#[test]
fn error_map_is_cloneable_and_crosses_threads() {
    let errors = labeled("a", None).validate_fields();
    let copy = errors.clone();
    let paths = std::thread::spawn(move || copy.failing_paths().len())
        .join()
        .expect("the thread reads the map");
    assert_eq!(paths, errors.failing_paths().len());
}

#[test]
fn from_koruma_errors_accepts_owned_and_shared_errors() {
    let error = labeled("a", None)
        .validate()
        .expect_err("both fields are invalid");
    let shared = std::sync::Arc::new(error);
    let errors = LabeledFormFormFieldErrors::from_koruma_errors(shared.clone());
    assert_eq!(errors.failing_paths().len(), 2);
    drop(errors);

    let owned = std::sync::Arc::into_inner(shared).expect("the map released its handle");
    assert_eq!(
        LabeledFormFormFieldErrors::from_koruma_errors(owned)
            .failing_paths()
            .len(),
        2
    );
}

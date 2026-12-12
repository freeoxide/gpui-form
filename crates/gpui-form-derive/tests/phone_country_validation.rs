use gpui_form::phone::country::Id;
use gpui_form_derive::{GpuiForm, SelectItem};
use strum::EnumIter;

/// App-owned country enum mapping onto `phonenumber` ids through
/// `gpui_form::phone::PhoneCountry` (no `Debug`/`Clone`-as-`Id` tricks:
/// the derive must delegate through the trait for this type to validate).
#[derive(
    Clone,
    Copy,
    Debug,
    Default,
    EnumIter,
    PartialEq,
    SelectItem,
    serde::Serialize,
    serde::Deserialize,
)]
enum AppCountry {
    #[default]
    UnitedStates,
    France,
}

impl std::fmt::Display for AppCountry {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::UnitedStates => "UnitedStates",
            Self::France => "France",
        })
    }
}

impl gpui_form::phone::PhoneCountry for AppCountry {
    fn phone_country_id(&self) -> Id {
        match self {
            Self::UnitedStates => Id::US,
            Self::France => Id::FR,
        }
    }

    fn phone_country_label(&self) -> String {
        match self {
            Self::UnitedStates => "United States".to_string(),
            Self::France => "France".to_string(),
        }
    }
}

#[derive(GpuiForm)]
#[gpui_form(koruma)]
struct DynamicCountry {
    #[gpui_form(component(input), default = Id::US)]
    country: Id,

    #[gpui_form(component(phone_input(country = country)))]
    phone: String,
}

#[derive(GpuiForm)]
#[gpui_form(koruma)]
struct OptionalCountry {
    #[gpui_form(component(input))]
    country: Option<Id>,

    #[gpui_form(component(phone_input(country = country)))]
    phone: Option<String>,
}

#[derive(GpuiForm)]
#[gpui_form(koruma)]
struct PlainCountry {
    #[gpui_form(default = Id::US)]
    country: Id,

    #[gpui_form(component(phone_input(country = country)))]
    phone: String,
}

#[derive(GpuiForm)]
#[gpui_form(koruma)]
struct StaticRegion {
    #[gpui_form(component(phone_input(region = "US")))]
    phone: String,
}

#[derive(GpuiForm)]
struct NoKorumaPhone {
    #[gpui_form(component(input))]
    country: Option<Id>,

    #[gpui_form(component(phone_input(country = country)))]
    phone: Option<String>,
}

/// Non-optional app-owned country sibling via `component(select)`:
/// select fields use plain holder storage (bare `AppCountry`, like
/// checkbox/switch), so the unwrapped sibling arm validates it.
#[derive(GpuiForm)]
#[gpui_form(koruma)]
struct CustomSelectCountry {
    #[gpui_form(component(select), default = AppCountry::UnitedStates)]
    country: AppCountry,

    #[gpui_form(component(phone_input(country = country)))]
    phone: String,
}

/// Optional app-owned country sibling (`Option<AppCountry>` holder storage).
#[derive(GpuiForm)]
#[gpui_form(koruma)]
struct CustomOptionalCountry {
    #[gpui_form(component(select))]
    country: Option<AppCountry>,

    #[gpui_form(component(phone_input(country = country)))]
    phone: Option<String>,
}

/// Plain (component-less) non-optional app-owned country sibling:
/// holder storage is the bare `AppCountry` (`sibling_wrapped: false`).
#[derive(GpuiForm)]
#[gpui_form(koruma)]
struct CustomPlainCountry {
    #[gpui_form(default = AppCountry::UnitedStates)]
    country: AppCountry,

    #[gpui_form(component(phone_input(country = country)))]
    phone: String,
}

fn dynamic(country: Id, phone: Option<&str>) -> DynamicCountryFormValueHolder {
    DynamicCountryFormValueHolder {
        country: Some(country),
        phone: phone.map(str::to_string),
    }
}

#[derive(GpuiForm)]
struct RequiredIfPhoneNoKoruma {
    #[gpui_form(component(switch))]
    subscribe: bool,
    #[gpui_form(component(phone_input(region = "FR")), required_if = subscribe)]
    phone: Option<String>,
}

#[test]
fn required_if_without_koruma_attr_does_not_enforce_phone_country() {
    // No #[gpui_form(koruma)]: required_if forces koruma for conditional
    // requiredness, but phone-country enforcement must stay off and schema
    // metadata must agree (no PhoneCountryValidation recorded).
    let schema = RequiredIfPhoneNoKorumaFormSchema::schema();
    let phone = schema.field("phone").expect("phone field");
    assert!(
        !phone
            .validations
            .iter()
            .any(|v| v.contains("PhoneCountryValidation")),
        "phone validator must not be recorded without explicit koruma: {:?}",
        phone.validations
    );
    let holder = RequiredIfPhoneNoKorumaFormValueHolder {
        subscribe: true,
        phone: Some("+1 415 550 2222".to_string()),
    };
    assert!(
        holder.validate().is_ok(),
        "wrong-country number must pass when phone enforcement is gated off; errors={:?}",
        holder.validate_fields()
    );
    assert!(holder.validate_fields().is_empty());
    // required_if still works:
    let absent = RequiredIfPhoneNoKorumaFormValueHolder {
        subscribe: true,
        phone: None,
    };
    assert!(absent.validate().is_err());
}

#[test]
fn dynamic_country_validates_against_the_sibling_country() {
    let us_number = dynamic(Id::US, Some("415 555 2671"));
    assert_eq!(
        us_number.validate_fields().is_empty(),
        us_number.validate().is_ok()
    );
    assert!(us_number.validate().is_ok());

    let us_number_as_fr = dynamic(Id::FR, Some("415 555 2671"));
    assert!(us_number_as_fr.validate().is_err());
    let errors = us_number_as_fr.validate_fields();
    assert_eq!(errors.is_empty(), us_number_as_fr.validate().is_ok());
    let error = errors
        .error_for(&DynamicCountryFormPath::phone())
        .expect("US number under FR country must fail");
    assert_eq!(error.issue_keys(), vec!["validation.phone_number"]);

    let fr_number = dynamic(Id::FR, Some("01 42 68 53 00"));
    assert!(fr_number.validate().is_ok());
    let fr_number_as_us = dynamic(Id::US, Some("01 42 68 53 00"));
    assert!(fr_number_as_us.validate().is_err());
}

#[test]
fn dynamic_country_empty_passes_phone_but_required_handles_presence() {
    let absent = dynamic(Id::US, None);
    let errors = absent.validate_fields();
    let error = errors
        .error_for(&DynamicCountryFormPath::phone())
        .expect("absent required phone fails presence");
    assert_eq!(error.issue_keys(), vec!["validation.required"]);
}

#[test]
fn optional_country_sibling_falls_back_to_global_validation() {
    let no_country = OptionalCountryFormValueHolder {
        country: None,
        phone: Some("+1 415 550 2222".to_string()),
    };
    assert!(no_country.validate().is_ok());

    let us = OptionalCountryFormValueHolder {
        country: Some(Id::US),
        phone: Some("415 555 2671".to_string()),
    };
    assert!(us.validate().is_ok());

    let fr_with_us_number = OptionalCountryFormValueHolder {
        country: Some(Id::FR),
        phone: Some("415 555 2671".to_string()),
    };
    assert!(fr_with_us_number.validate().is_err());
    let errors = fr_with_us_number.validate_fields();
    assert_eq!(errors.is_empty(), fr_with_us_number.validate().is_ok());
    let error = errors
        .error_for(&OptionalCountryFormPath::phone())
        .expect("phone must carry the phone_number key");
    assert_eq!(error.issue_keys(), vec!["validation.phone_number"]);

    let absent = OptionalCountryFormValueHolder {
        country: Some(Id::US),
        phone: None,
    };
    assert!(absent.validate().is_ok(), "optional absent phone passes");
}

#[test]
fn plain_non_optional_sibling_country_validates() {
    let valid = PlainCountryFormValueHolder {
        country: Id::US,
        phone: Some("415 555 2671".to_string()),
    };
    assert!(valid.validate().is_ok());
    let invalid = PlainCountryFormValueHolder {
        country: Id::FR,
        phone: Some("415 555 2671".to_string()),
    };
    assert!(invalid.validate().is_err());
    assert_eq!(
        invalid.validate_fields().is_empty(),
        invalid.validate().is_ok()
    );
}

#[test]
fn static_region_validates_against_the_region() {
    let valid = StaticRegionFormValueHolder {
        phone: Some("415 555 2671".to_string()),
    };
    assert!(valid.validate().is_ok());

    let invalid = StaticRegionFormValueHolder {
        phone: Some("01 42 68 53 00".to_string()),
    };
    assert!(invalid.validate().is_err());
    let errors = invalid.validate_fields();
    assert_eq!(errors.is_empty(), invalid.validate().is_ok());
    let error = errors
        .error_for(&StaticRegionFormPath::phone())
        .expect("static-region phone must fail");
    assert_eq!(error.issue_keys(), vec!["validation.phone_number"]);
}

#[test]
fn koruma_less_struct_gains_no_phone_validator() {
    let schema = NoKorumaPhoneFormSchema::schema();
    let phone = schema.field("phone").expect("phone field");
    assert!(
        !phone
            .validations
            .iter()
            .any(|validation| validation.contains("PhoneCountryValidation")),
        "koruma-less structs must not record a phone-country validator: {:?}",
        phone.validations
    );
    let holder = NoKorumaPhoneFormValueHolder {
        country: Some(Id::FR),
        phone: Some("415 555 2671".to_string()),
    };
    assert_eq!(holder.country, Some(Id::FR));
    assert_eq!(holder.phone.as_deref(), Some("415 555 2671"));
}

#[test]
fn phone_country_records_schema_validation_metadata_when_koruma_enabled() {
    let schema = DynamicCountryFormSchema::schema();
    let phone = schema.field("phone").expect("phone field");
    assert!(
        phone
            .validations
            .iter()
            .any(|validation| validation.contains("FormPhoneCountryValidation")),
        "phone validator recorded in schema metadata: {:?}",
        phone.validations
    );
}

#[test]
fn custom_select_country_validates_through_phone_country_trait() {
    let us_number = CustomSelectCountryFormValueHolder {
        country: AppCountry::UnitedStates,
        phone: Some("415 555 2671".to_string()),
    };
    assert!(us_number.validate().is_ok());

    let us_number_as_fr = CustomSelectCountryFormValueHolder {
        country: AppCountry::France,
        phone: Some("415 555 2671".to_string()),
    };
    assert!(us_number_as_fr.validate().is_err());
    let errors = us_number_as_fr.validate_fields();
    assert_eq!(errors.is_empty(), us_number_as_fr.validate().is_ok());
    let error = errors
        .error_for(&CustomSelectCountryFormPath::phone())
        .expect("US number under France must fail");
    assert_eq!(error.issue_keys(), vec!["validation.phone_number"]);

    let fr_number = CustomSelectCountryFormValueHolder {
        country: AppCountry::France,
        phone: Some("01 42 68 53 00".to_string()),
    };
    assert!(fr_number.validate().is_ok());
    let fr_number_as_us = CustomSelectCountryFormValueHolder {
        country: AppCountry::UnitedStates,
        phone: Some("01 42 68 53 00".to_string()),
    };
    assert!(fr_number_as_us.validate().is_err());
}

#[test]
fn custom_optional_country_falls_back_to_global_validation() {
    let no_country = CustomOptionalCountryFormValueHolder {
        country: None,
        phone: Some("+1 415 550 2222".to_string()),
    };
    assert!(no_country.validate().is_ok());

    let us = CustomOptionalCountryFormValueHolder {
        country: Some(AppCountry::UnitedStates),
        phone: Some("415 555 2671".to_string()),
    };
    assert!(us.validate().is_ok());

    let fr_with_us_number = CustomOptionalCountryFormValueHolder {
        country: Some(AppCountry::France),
        phone: Some("415 555 2671".to_string()),
    };
    assert!(fr_with_us_number.validate().is_err());
    let errors = fr_with_us_number.validate_fields();
    assert_eq!(errors.is_empty(), fr_with_us_number.validate().is_ok());
    let error = errors
        .error_for(&CustomOptionalCountryFormPath::phone())
        .expect("phone must carry the phone_number key");
    assert_eq!(error.issue_keys(), vec!["validation.phone_number"]);

    let absent = CustomOptionalCountryFormValueHolder {
        country: Some(AppCountry::UnitedStates),
        phone: None,
    };
    assert!(absent.validate().is_ok(), "optional absent phone passes");
}

#[test]
fn custom_plain_country_validates_through_phone_country_trait() {
    let valid = CustomPlainCountryFormValueHolder {
        country: AppCountry::UnitedStates,
        phone: Some("415 555 2671".to_string()),
    };
    assert!(valid.validate().is_ok());

    let invalid = CustomPlainCountryFormValueHolder {
        country: AppCountry::France,
        phone: Some("415 555 2671".to_string()),
    };
    assert!(invalid.validate().is_err());
    assert_eq!(
        invalid.validate_fields().is_empty(),
        invalid.validate().is_ok()
    );
    let errors = invalid.validate_fields();
    let error = errors
        .error_for(&CustomPlainCountryFormPath::phone())
        .expect("phone must carry the phone_number key");
    assert_eq!(error.issue_keys(), vec!["validation.phone_number"]);
}

#[derive(GpuiForm)]
#[gpui_form(koruma)]
struct BarePhone {
    #[gpui_form(component(phone_input))]
    phone: String,
}

#[derive(GpuiForm)]
#[gpui_form(koruma)]
struct RequiredIfDefaultFlag {
    #[gpui_form(component(input), default = true)]
    flag: bool,

    #[gpui_form(component(input), required_if = flag)]
    name: Option<String>,
}

#[test]
fn required_phone_rejects_blank_present_values() {
    for blank in ["", "   "] {
        let holder = dynamic(Id::US, Some(blank));
        assert!(holder.validate().is_err(), "blank {blank:?} must fail");
        let errors = holder.validate_fields();
        let error = errors
            .error_for(&DynamicCountryFormPath::phone())
            .expect("blank required phone must fail with the phone key");
        assert_eq!(error.issue_keys(), vec!["validation.phone_number"]);

        let static_blank = StaticRegionFormValueHolder {
            phone: Some(blank.to_string()),
        };
        assert!(static_blank.validate().is_err());
        let errors = static_blank.validate_fields();
        let error = errors
            .error_for(&StaticRegionFormPath::phone())
            .expect("blank static-region phone must fail");
        assert_eq!(error.issue_keys(), vec!["validation.phone_number"]);

        let bare_blank = BarePhoneFormValueHolder {
            phone: Some(blank.to_string()),
        };
        assert!(bare_blank.validate().is_err());
        let errors = bare_blank.validate_fields();
        let error = errors
            .error_for(&BarePhoneFormPath::phone())
            .expect("blank bare phone must fail");
        assert_eq!(error.issue_keys(), vec!["validation.phone_number"]);
    }
}

#[test]
fn bare_phone_input_with_koruma_validates_globally() {
    let invalid = BarePhoneFormValueHolder {
        phone: Some("not-a-phone".to_string()),
    };
    assert!(invalid.validate().is_err());
    let errors = invalid.validate_fields();
    let error = errors
        .error_for(&BarePhoneFormPath::phone())
        .expect("bare phone must carry the phone_number key");
    assert_eq!(error.issue_keys(), vec!["validation.phone_number"]);

    let valid = BarePhoneFormValueHolder {
        phone: Some("+1 415 550 2222".to_string()),
    };
    assert!(valid.validate().is_ok());
}

#[test]
fn optional_phone_still_accepts_absent_and_blank() {
    let absent = OptionalCountryFormValueHolder {
        country: Some(Id::US),
        phone: None,
    };
    assert!(absent.validate().is_ok(), "optional absent phone passes");

    let blank = OptionalCountryFormValueHolder {
        country: Some(Id::US),
        phone: Some(String::new()),
    };
    assert!(blank.validate().is_ok(), "optional blank phone passes");
    assert!(blank.validate_fields().is_empty());
}

#[test]
fn dynamic_country_default_sibling_falls_back_when_encoded_as_none() {
    // `country == default (Id::US)` encodes as `None` in the wrapped holder;
    // phone validation must fall back to that default, not to global rules.
    let fr_number_under_default_us = DynamicCountryFormValueHolder::from(DynamicCountry {
        country: Id::US,
        phone: "+33 1 42 68 53 00".to_string(),
    });
    assert!(
        fr_number_under_default_us.country.is_none(),
        "default-equal country encodes as None"
    );
    assert!(fr_number_under_default_us.validate().is_err());
    let errors = fr_number_under_default_us.validate_fields();
    let error = errors
        .error_for(&DynamicCountryFormPath::phone())
        .expect("FR number under the US default must fail");
    assert_eq!(error.issue_keys(), vec!["validation.phone_number"]);

    let us_number_under_default_us = DynamicCountryFormValueHolder::from(DynamicCountry {
        country: Id::US,
        phone: "415 555 2671".to_string(),
    });
    assert!(us_number_under_default_us.validate().is_ok());
}

#[test]
fn required_if_wrapped_defaulted_controller_falls_back_to_default() {
    // `flag == true` (the default) encodes as `None` in the wrapped holder;
    // required_if must still see the controller as true.
    let absent = RequiredIfDefaultFlagFormValueHolder::from(RequiredIfDefaultFlag {
        flag: true,
        name: None,
    });
    assert!(absent.flag.is_none(), "flag at its default encodes as None");
    assert!(
        absent.validate().is_err(),
        "required_if must fire via the default"
    );
    let errors = absent.validate_fields();
    let error = errors
        .error_for(&RequiredIfDefaultFlagFormPath::name())
        .expect("name is required when the defaulted flag is true");
    assert_eq!(error.issue_keys(), vec!["validation.required"]);

    let present = RequiredIfDefaultFlagFormValueHolder::from(RequiredIfDefaultFlag {
        flag: true,
        name: Some("ada".to_string()),
    });
    assert!(present.validate().is_ok());

    let off = RequiredIfDefaultFlagFormValueHolder::from(RequiredIfDefaultFlag {
        flag: false,
        name: None,
    });
    assert!(off.flag.is_some(), "non-default flag stays present");
    assert!(
        off.validate().is_ok(),
        "flag false does not require the name"
    );
}

#[derive(GpuiForm)]
#[gpui_form(koruma)]
struct OptionalDefaultCountryPhone {
    #[gpui_form(component(input), default = Some(Id::US))]
    country: Option<Id>,

    #[gpui_form(component(phone_input(country = country)))]
    phone: Option<String>,
}

#[test]
fn optional_default_country_none_falls_back_to_global_phone_validation() {
    // Originally-optional country: holder None is genuine absence (the
    // source value), not the wrapped default-equal encoding, so phone
    // validation must fall back to global rules instead of the default US.
    let holder = OptionalDefaultCountryPhoneFormValueHolder::from(OptionalDefaultCountryPhone {
        country: None,
        phone: Some("+33 1 42 68 53 00".to_string()),
    });
    assert!(holder.country.is_none());
    assert!(
        holder.validate().is_ok(),
        "absent country uses global validation; errors={:?}",
        holder.validate_fields()
    );

    // A present country still drives phone validation as before.
    let us_with_fr_number =
        OptionalDefaultCountryPhoneFormValueHolder::from(OptionalDefaultCountryPhone {
            country: Some(Id::US),
            phone: Some("+33 1 42 68 53 00".to_string()),
        });
    assert!(us_with_fr_number.validate().is_err());
}

#[derive(GpuiForm)]
#[gpui_form(koruma)]
struct OptionalDefaultCountryRequired {
    #[gpui_form(component(input), default = Some(Id::US))]
    country: Option<Id>,

    #[gpui_form(component(input), required_if = country)]
    name: Option<String>,
}

#[test]
fn optional_default_country_none_does_not_trigger_required_if() {
    let absent =
        OptionalDefaultCountryRequiredFormValueHolder::from(OptionalDefaultCountryRequired {
            country: None,
            name: None,
        });
    assert!(absent.country.is_none());
    assert!(
        absent.validate().is_ok(),
        "genuinely absent country must not require name; errors={:?}",
        absent.validate_fields()
    );

    let present =
        OptionalDefaultCountryRequiredFormValueHolder::from(OptionalDefaultCountryRequired {
            country: Some(Id::US),
            name: None,
        });
    assert!(
        present.validate().is_err(),
        "a set country still requires name"
    );
}

use gpui_form::phone::country::Id;
use gpui_form_derive::GpuiForm;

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

fn dynamic(country: Id, phone: Option<&str>) -> DynamicCountryFormValueHolder {
    DynamicCountryFormValueHolder {
        country: Some(country),
        phone: phone.map(str::to_string),
    }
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

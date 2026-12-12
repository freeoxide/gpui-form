use gpui_form_derive::GpuiForm;
use koruma_collection::format::{EmailValidation, UrlValidation};

#[derive(GpuiForm)]
#[gpui_form(koruma)]
struct SlugForm {
    #[gpui_form(component(input))]
    #[koruma(gpui_form::text::SlugValidation::<_>::builder())]
    slug: String,
}

#[derive(GpuiForm)]
#[gpui_form(koruma)]
struct UuidForm {
    #[gpui_form(component(input))]
    #[koruma(gpui_form::text::UuidValidation::<_>::builder())]
    id: String,
}

#[derive(GpuiForm)]
#[gpui_form(koruma)]
struct EmailForm {
    #[gpui_form(component(input))]
    #[koruma(EmailValidation::<_>::builder())]
    email: String,
}

#[derive(GpuiForm)]
#[gpui_form(koruma)]
struct UrlForm {
    #[gpui_form(component(input))]
    #[koruma(UrlValidation::<_>::builder())]
    url: String,
}

#[test]
fn slug_validation_end_to_end() {
    let valid = SlugFormFormValueHolder {
        slug: Some("my-slug-1".to_string()),
    };
    assert!(valid.validate().is_ok());
    assert_eq!(valid.validate_fields().is_empty(), valid.validate().is_ok());

    let invalid = SlugFormFormValueHolder {
        slug: Some("My Slug!".to_string()),
    };
    assert!(invalid.validate().is_err());
    let errors = invalid.validate_fields();
    assert_eq!(errors.is_empty(), invalid.validate().is_ok());
    let error = errors
        .error_for(&SlugFormFormPath::slug())
        .expect("invalid slug must fail");
    assert_eq!(error.issue_keys(), vec!["validation.slug"]);
}

#[test]
fn uuid_validation_end_to_end() {
    let valid = UuidFormFormValueHolder {
        id: Some("550e8400-e29b-41d4-a716-446655440000".to_string()),
    };
    assert!(valid.validate().is_ok());
    assert_eq!(valid.validate_fields().is_empty(), valid.validate().is_ok());

    let invalid = UuidFormFormValueHolder {
        id: Some("not-a-uuid".to_string()),
    };
    assert!(invalid.validate().is_err());
    let errors = invalid.validate_fields();
    assert_eq!(errors.is_empty(), invalid.validate().is_ok());
    let error = errors
        .error_for(&UuidFormFormPath::id())
        .expect("invalid uuid must fail");
    assert_eq!(error.issue_keys(), vec!["validation.uuid"]);
}

#[test]
fn email_validation_end_to_end() {
    let valid = EmailFormFormValueHolder {
        email: Some("ada@example.com".to_string()),
    };
    assert!(valid.validate().is_ok());
    assert_eq!(valid.validate_fields().is_empty(), valid.validate().is_ok());

    let invalid = EmailFormFormValueHolder {
        email: Some("not-an-email".to_string()),
    };
    assert!(invalid.validate().is_err());
    let errors = invalid.validate_fields();
    assert_eq!(errors.is_empty(), invalid.validate().is_ok());
    let error = errors
        .error_for(&EmailFormFormPath::email())
        .expect("invalid email must fail");
    assert_eq!(error.issue_keys(), vec!["validation.email"]);
}

#[test]
fn url_validation_end_to_end() {
    let valid = UrlFormFormValueHolder {
        url: Some("https://example.com/path".to_string()),
    };
    assert!(valid.validate().is_ok());
    assert_eq!(valid.validate_fields().is_empty(), valid.validate().is_ok());

    let invalid = UrlFormFormValueHolder {
        url: Some("not a url".to_string()),
    };
    assert!(invalid.validate().is_err());
    let errors = invalid.validate_fields();
    assert_eq!(errors.is_empty(), invalid.validate().is_ok());
    let error = errors
        .error_for(&UrlFormFormPath::url())
        .expect("invalid url must fail");
    assert_eq!(error.issue_keys(), vec!["validation.url"]);
}

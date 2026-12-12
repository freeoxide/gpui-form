//! Pure text validators: URL-style slugs and canonical hyphenated UUIDs,
//! plus koruma validator wrappers behind the `koruma` feature.

/// Whether `value` is a valid slug: `[a-z0-9]+(-[a-z0-9]+)*`, i.e.
/// non-empty segments of ASCII lowercase letters or digits separated by
/// single `-`. Rejects empty input, leading/trailing `-`, `--`,
/// uppercase, spaces, underscores, and non-ASCII characters.
pub fn is_valid_slug(value: &str) -> bool {
    !value.is_empty()
        && value.split('-').all(|segment| {
            !segment.is_empty()
                && segment
                    .bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
        })
}

/// Optional slug check: `None` or `Some("")` passes (presence is a
/// separate required check), anything else must be a valid slug.
pub fn validate_optional_slug(value: Option<&str>) -> bool {
    match value {
        None | Some("") => true,
        Some(v) => is_valid_slug(v),
    }
}

/// Required slug check.
pub fn validate_required_slug(value: Option<&str>) -> bool {
    value.is_some_and(is_valid_slug)
}

/// Whether `value` is a canonical hyphenated UUID: 36 bytes in
/// 8-4-4-4-12 form with ASCII hex digits and `-` at byte indices
/// 8, 13, 18, and 23.
pub fn is_valid_uuid(value: &str) -> bool {
    let bytes = value.as_bytes();
    if bytes.len() != 36 {
        return false;
    }
    bytes.iter().enumerate().all(|(idx, &b)| {
        if matches!(idx, 8 | 13 | 18 | 23) {
            b == b'-'
        } else {
            b.is_ascii_hexdigit()
        }
    })
}

/// Optional UUID check: `None` or `Some("")` passes (presence is a
/// separate required check), anything else must be a valid UUID.
pub fn validate_optional_uuid(value: Option<&str>) -> bool {
    match value {
        None | Some("") => true,
        Some(v) => is_valid_uuid(v),
    }
}

/// Required UUID check.
pub fn validate_required_uuid(value: Option<&str>) -> bool {
    value.is_some_and(is_valid_uuid)
}

#[cfg(feature = "koruma")]
use koruma::validator;

/// Slug validation for koruma: write
/// `#[koruma(gpui_form::text::SlugValidation::<_>::builder())]` on a
/// string field. Empty strings are rejected; pair with a required
/// validator or use [`validate_optional_slug`] for optional fields.
#[cfg(feature = "koruma")]
#[validator]
#[derive(Clone, Debug)]
pub struct SlugValidation<T: AsRef<str>> {
    /// The string being validated (stored for error context)
    #[koruma(value)]
    actual: T,
}

#[cfg(feature = "koruma")]
impl<T: AsRef<str>> koruma::Validate<T> for SlugValidation<T> {
    fn validate(&self, value: &T) -> bool {
        is_valid_slug(value.as_ref())
    }
}

#[cfg(feature = "koruma")]
impl<T: AsRef<str>> std::fmt::Display for SlugValidation<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Not a valid slug.")
    }
}

/// UUID validation for koruma: write
/// `#[koruma(gpui_form::text::UuidValidation::<_>::builder())]` on a
/// string field. Empty strings are rejected; pair with a required
/// validator or use [`validate_optional_uuid`] for optional fields.
#[cfg(feature = "koruma")]
#[validator]
#[derive(Clone, Debug)]
pub struct UuidValidation<T: AsRef<str>> {
    /// The string being validated (stored for error context)
    #[koruma(value)]
    actual: T,
}

#[cfg(feature = "koruma")]
impl<T: AsRef<str>> koruma::Validate<T> for UuidValidation<T> {
    fn validate(&self, value: &T) -> bool {
        is_valid_uuid(value.as_ref())
    }
}

#[cfg(feature = "koruma")]
impl<T: AsRef<str>> std::fmt::Display for UuidValidation<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Not a valid UUID.")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slug_accepts_valid_slugs() {
        for value in [
            "a", "abc", "a1", "123", "my-slug", "a-b-c", "x9-y8-z7", "0-0",
        ] {
            assert!(is_valid_slug(value), "{value:?} should be a valid slug");
        }
    }

    #[test]
    fn slug_rejects_invalid_slugs() {
        for value in [
            "",
            "-abc",
            "abc-",
            "a--b",
            "ABC",
            "Abc",
            "a b",
            "a_b",
            "a/b",
            "a.b",
            "caf\u{e9}",
            "\u{4e2d}\u{6587}",
            "-",
            "a-",
        ] {
            assert!(
                !is_valid_slug(value),
                "{value:?} should not be a valid slug"
            );
        }
    }

    #[test]
    fn slug_optional_and_required_helpers() {
        assert!(validate_optional_slug(None));
        assert!(validate_optional_slug(Some("")));
        assert!(validate_optional_slug(Some("my-slug")));
        assert!(!validate_optional_slug(Some("My Slug")));
        assert!(!validate_optional_slug(Some("-x")));

        assert!(!validate_required_slug(None));
        assert!(!validate_required_slug(Some("")));
        assert!(validate_required_slug(Some("my-slug")));
        assert!(!validate_required_slug(Some("my_slug")));
    }

    #[test]
    fn uuid_accepts_valid_uuids() {
        for value in [
            "550e8400-e29b-41d4-a716-446655440000",
            "550E8400-E29B-41D4-A716-446655440000",
            "00000000-0000-0000-0000-000000000000",
            "ffffffff-ffff-ffff-ffff-ffffffffffff",
            "01234567-89ab-cdef-0123-456789abcdef",
        ] {
            assert!(is_valid_uuid(value), "{value:?} should be a valid UUID");
        }
    }

    #[test]
    fn uuid_rejects_invalid_uuids() {
        for value in [
            "",
            "550e8400e29b41d4a716446655440000",
            "550e8400-e29b-41d4-a716-44665544000",
            "550e8400-e29b-41d4-a716-4466554400000",
            "550e8400-e29b-41d4-a716-44665544000g",
            "550e8400xe29b-41d4-a716-446655440000",
            "550e840-e29b-41d4-a716-446655440000",
            "550e8400-e29b-41d4-a716 446655440000",
            "{550e8400-e29b-41d4-a716-446655440000}",
            "550e8400-e29b-41d4-a716-44665544000\u{e9}",
        ] {
            assert!(
                !is_valid_uuid(value),
                "{value:?} should not be a valid UUID"
            );
        }
    }

    #[test]
    fn uuid_optional_and_required_helpers() {
        let valid = "550e8400-e29b-41d4-a716-446655440000";
        assert!(validate_optional_uuid(None));
        assert!(validate_optional_uuid(Some("")));
        assert!(validate_optional_uuid(Some(valid)));
        assert!(!validate_optional_uuid(Some("nope")));

        assert!(!validate_required_uuid(None));
        assert!(!validate_required_uuid(Some("")));
        assert!(validate_required_uuid(Some(valid)));
        assert!(!validate_required_uuid(Some("nope")));
    }

    #[cfg(feature = "koruma")]
    mod koruma_tests {
        use koruma::Validate as _;

        use super::{SlugValidation, UuidValidation};

        #[test]
        fn slug_validation_accepts_and_rejects() {
            let validator = SlugValidation {
                actual: String::new(),
            };
            assert!(validator.validate(&"my-slug-1".to_string()));
            assert!(!validator.validate(&"My Slug".to_string()));
            assert!(!validator.validate(&"".to_string()));
            assert_eq!(validator.to_string(), "Not a valid slug.");
        }

        #[test]
        fn uuid_validation_accepts_and_rejects() {
            let validator = UuidValidation {
                actual: String::new(),
            };
            let valid = "550e8400-e29b-41d4-a716-446655440000".to_string();
            assert!(validator.validate(&valid));
            assert!(!validator.validate(&"nope".to_string()));
            assert!(!validator.validate(&"".to_string()));
            assert_eq!(validator.to_string(), "Not a valid UUID.");
        }

        #[test]
        fn slug_validation_builder_builds_a_working_validator() {
            let validator = SlugValidation::<String>::builder()
                .with_value("ignored".to_string())
                .build();
            assert!(validator.validate(&"abc-123".to_string()));
            assert!(!validator.validate(&"ABC".to_string()));
        }

        #[test]
        fn uuid_validation_builder_builds_a_working_validator() {
            let validator = UuidValidation::<String>::builder()
                .with_value("ignored".to_string())
                .build();
            let valid = "550e8400-e29b-41d4-a716-446655440000".to_string();
            assert!(validator.validate(&valid));
            assert!(!validator.validate(&"550e8400".to_string()));
        }

        #[test]
        fn validators_wire_into_a_koruma_derive_struct() {
            #[derive(koruma::Koruma)]
            struct SlugForm {
                #[koruma(crate::text::SlugValidation::<_>::builder())]
                slug: String,
            }

            #[derive(koruma::Koruma)]
            struct UuidForm {
                #[koruma(crate::text::UuidValidation::<_>::builder())]
                id: String,
            }

            assert!(
                SlugForm {
                    slug: "my-slug".to_string()
                }
                .validate()
                .is_ok()
            );
            assert!(
                SlugForm {
                    slug: "My Slug".to_string()
                }
                .validate()
                .is_err()
            );
            assert!(
                UuidForm {
                    id: "550e8400-e29b-41d4-a716-446655440000".to_string()
                }
                .validate()
                .is_ok()
            );
            assert!(
                UuidForm {
                    id: "nope".to_string()
                }
                .validate()
                .is_err()
            );
        }
    }
}

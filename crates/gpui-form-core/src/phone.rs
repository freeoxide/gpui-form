//! Phone-number validation helpers wrapping the `phonenumber` parser:
//! general validation for any valid global number, and strict validation
//! where the parsed number must match the selected country.

pub use phonenumber::country;

use std::str::FromStr as _;

use phonenumber::Mode;

/// Result of validating a phone number against a selected country.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum PhoneNumberValidation {
    /// Empty input. Treat this separately from invalid input so optional phone
    /// fields can decide whether empty is acceptable.
    Empty,
    /// The number parsed and passed libphonenumber validity checks.
    Valid(ValidatedPhoneNumber),
    /// The number was non-empty but failed parsing, validity, or country match.
    Invalid(PhoneNumberValidationError),
}

impl PhoneNumberValidation {
    pub fn is_valid(&self) -> bool {
        matches!(self, Self::Valid(_))
    }

    pub fn is_empty(&self) -> bool {
        matches!(self, Self::Empty)
    }

    /// Whether the result is acceptable for an *optional* field: either a
    /// valid number or empty input.
    pub fn is_valid_or_empty(&self) -> bool {
        matches!(self, Self::Valid(_) | Self::Empty)
    }

    pub fn validated(&self) -> Option<&ValidatedPhoneNumber> {
        match self {
            Self::Valid(number) => Some(number),
            Self::Empty | Self::Invalid(_) => None,
        }
    }

    pub fn country(&self) -> Option<country::Id> {
        self.validated().and_then(ValidatedPhoneNumber::country)
    }

    pub fn e164(&self) -> Option<&str> {
        match self {
            Self::Valid(number) => Some(number.e164()),
            Self::Empty | Self::Invalid(_) => None,
        }
    }

    /// Human-readable status text suitable for demos, logs, and simple forms.
    pub fn message(&self) -> String {
        match self {
            Self::Empty => "Enter a phone number".to_string(),
            Self::Valid(number) => format!("Valid. E.164: {}", number.e164()),
            Self::Invalid(error) => error.to_string(),
        }
    }
}

/// A phone number that passed parser and validity checks.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ValidatedPhoneNumber {
    e164: String,
    country: Option<country::Id>,
}

impl ValidatedPhoneNumber {
    pub fn e164(&self) -> &str {
        &self.e164
    }

    pub fn country(&self) -> Option<country::Id> {
        self.country
    }
}

/// Maps an application's own country enum onto a libphonenumber
/// [`country::Id`] plus a user-facing label, for helpers such as
/// [`validate_phone_number_for`].
pub trait PhoneCountry {
    fn phone_country_id(&self) -> country::Id;

    fn phone_country_label(&self) -> String;
}

impl PhoneCountry for country::Id {
    fn phone_country_id(&self) -> country::Id {
        *self
    }

    fn phone_country_label(&self) -> String {
        format!("{self:?}")
    }
}

/// Why a non-empty phone number failed validation.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum PhoneNumberValidationError {
    /// A required phone field was left empty.
    Required,
    Invalid {
        default_country: Option<country::Id>,
    },
    Parse {
        default_country: Option<country::Id>,
        message: String,
    },
    WrongCountry {
        selected_country: country::Id,
        selected_label: String,
        parsed_country: Option<country::Id>,
    },
    InvalidForCountry {
        selected_country: country::Id,
        selected_label: String,
    },
    ParseForCountry {
        selected_country: country::Id,
        selected_label: String,
        message: String,
    },
}

impl core::fmt::Display for PhoneNumberValidationError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Required => write!(f, "Phone number is required"),
            Self::Invalid { default_country } => {
                let country = match default_country {
                    Some(id) => format!("{id:?}"),
                    None => "the selected country".to_string(),
                };
                write!(f, "Not a valid phone number for {country}")
            },
            Self::Parse {
                default_country,
                message,
            } => {
                let country = match default_country {
                    Some(id) => format!("{id:?}"),
                    None => "the selected country".to_string(),
                };
                write!(f, "Could not parse phone number for {country}: {message}")
            },
            Self::WrongCountry {
                selected_label,
                parsed_country,
                ..
            } => {
                let parsed = match parsed_country {
                    Some(id) => format!("{id:?}"),
                    None => "the selected country".to_string(),
                };
                write!(
                    f,
                    "Phone number country {parsed} does not match selected country: {selected_label}"
                )
            },
            Self::InvalidForCountry { selected_label, .. } => {
                write!(f, "Not a valid {selected_label} phone number")
            },
            Self::ParseForCountry {
                selected_label,
                message,
                ..
            } => write!(
                f,
                "Could not parse as {selected_label} phone number: {message}"
            ),
        }
    }
}

impl std::error::Error for PhoneNumberValidationError {}

/// Validate a phone number without enforcing a selected-country match.
/// Pass `default_country` to also accept national-format input; `None`
/// still accepts international input with an explicit country code.
pub fn validate_phone_number(
    raw: &str,
    default_country: Option<country::Id>,
) -> PhoneNumberValidation {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return PhoneNumberValidation::Empty;
    }

    match phonenumber::parse(default_country, trimmed) {
        Ok(number) if number.is_valid() => PhoneNumberValidation::Valid(ValidatedPhoneNumber {
            e164: number.format().mode(Mode::E164).to_string(),
            country: number.country().id(),
        }),
        Ok(_) => {
            PhoneNumberValidation::Invalid(PhoneNumberValidationError::Invalid { default_country })
        },
        Err(error) => PhoneNumberValidation::Invalid(PhoneNumberValidationError::Parse {
            default_country,
            message: error.to_string(),
        }),
    }
}

/// Validate a phone number against a selected country id: rejects
/// international input that parses for a different country, unlike
/// `phonenumber::parse(Some(country), raw)` alone.
pub fn validate_phone_number_for_country(
    raw: &str,
    selected_country: country::Id,
) -> PhoneNumberValidation {
    validate_phone_number_for_country_label(raw, selected_country, format!("{selected_country:?}"))
}

/// Validate a phone number against a selected country id, using `selected_label`
/// in user-facing error messages.
pub fn validate_phone_number_for_country_label(
    raw: &str,
    selected_country: country::Id,
    selected_label: impl Into<String>,
) -> PhoneNumberValidation {
    let selected_label = selected_label.into();
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return PhoneNumberValidation::Empty;
    }

    match phonenumber::parse(Some(selected_country), trimmed) {
        Ok(number) if number.country().id() != Some(selected_country) => {
            PhoneNumberValidation::Invalid(PhoneNumberValidationError::WrongCountry {
                selected_country,
                selected_label,
                parsed_country: number.country().id(),
            })
        },
        Ok(number) if number.is_valid() => PhoneNumberValidation::Valid(ValidatedPhoneNumber {
            e164: number.format().mode(Mode::E164).to_string(),
            country: Some(selected_country),
        }),
        Ok(_) => PhoneNumberValidation::Invalid(PhoneNumberValidationError::InvalidForCountry {
            selected_country,
            selected_label,
        }),
        Err(error) => PhoneNumberValidation::Invalid(PhoneNumberValidationError::ParseForCountry {
            selected_country,
            selected_label,
            message: error.to_string(),
        }),
    }
}

/// Validate a phone number using a [`PhoneCountry`] for both the country
/// id and the user-facing label.
pub fn validate_phone_number_for(raw: &str, country: &impl PhoneCountry) -> PhoneNumberValidation {
    validate_phone_number_for_country_label(
        raw,
        country.phone_country_id(),
        country.phone_country_label(),
    )
}

/// Validate an *optional* phone number without country matching: empty
/// input returns [`PhoneNumberValidation::Empty`] and counts as
/// acceptable for [`PhoneNumberValidation::is_valid_or_empty`].
pub fn validate_optional_phone_number(
    raw: &str,
    default_country: Option<country::Id>,
) -> PhoneNumberValidation {
    validate_phone_number(raw, default_country)
}

/// Validate a *required* phone number without country matching.
///
/// Empty input is rejected with [`PhoneNumberValidationError::Required`].
pub fn validate_required_phone_number(
    raw: &str,
    default_country: Option<country::Id>,
) -> PhoneNumberValidation {
    match validate_phone_number(raw, default_country) {
        PhoneNumberValidation::Empty => {
            PhoneNumberValidation::Invalid(PhoneNumberValidationError::Required)
        },
        other => other,
    }
}

/// Validate an *optional* phone number against a selected country: empty
/// input returns [`PhoneNumberValidation::Empty`].
pub fn validate_optional_phone_number_for_country_label(
    raw: &str,
    selected_country: country::Id,
    selected_label: impl Into<String>,
) -> PhoneNumberValidation {
    validate_phone_number_for_country_label(raw, selected_country, selected_label)
}

/// Validate a *required* phone number against a selected country.
///
/// Empty input is rejected with [`PhoneNumberValidationError::Required`].
pub fn validate_required_phone_number_for_country_label(
    raw: &str,
    selected_country: country::Id,
    selected_label: impl Into<String>,
) -> PhoneNumberValidation {
    match validate_phone_number_for_country_label(raw, selected_country, selected_label) {
        PhoneNumberValidation::Empty => {
            PhoneNumberValidation::Invalid(PhoneNumberValidationError::Required)
        },
        other => other,
    }
}

/// Parse a two-letter ISO country code into a [`country::Id`]: input is
/// trimmed and ASCII-uppercased first, so `"us"` and `" FR "` parse.
/// Anything that is not a known two-letter code returns `None`.
pub fn parse_phone_country_code(code: &str) -> Option<country::Id> {
    let trimmed = code.trim();
    if trimmed.len() != 2 || !trimmed.is_ascii() {
        return None;
    }
    let upper = trimmed.to_ascii_uppercase();
    country::Id::from_str(&upper).ok()
}

/// Boolean convenience wrapper for `Option` phone fields: `None` or
/// blank input passes (presence is a required validator's job), a
/// selected country delegates to
/// [`validate_phone_number_for_country_label`], and no country
/// delegates to global [`validate_phone_number`] validation.
pub fn validate_phone_number_for_optional_country<S: AsRef<str>>(
    value: Option<&S>,
    country: Option<country::Id>,
    country_label: &str,
) -> bool {
    let Some(raw) = value else {
        return true;
    };
    if raw.as_ref().trim().is_empty() {
        return true;
    }
    match country {
        Some(id) => {
            validate_phone_number_for_country_label(raw.as_ref(), id, country_label).is_valid()
        },
        None => validate_phone_number(raw.as_ref(), None).is_valid(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_national_number_for_selected_country() {
        let result = validate_phone_number_for_country("415 555 2671", country::US);

        assert!(result.is_valid());
        assert_eq!(result.e164(), Some("+14155552671"));
    }

    #[test]
    fn rejects_international_number_for_wrong_selected_country() {
        let result =
            validate_phone_number_for_country_label("+1 415 550 2222", country::FR, "France");

        assert!(matches!(
            result,
            PhoneNumberValidation::Invalid(PhoneNumberValidationError::WrongCountry {
                selected_country: country::FR,
                parsed_country: Some(country::US),
                ..
            })
        ));
    }

    #[test]
    fn validates_french_number_for_france_not_us() {
        assert!(validate_phone_number_for_country("01 42 68 53 00", country::FR).is_valid());
        assert!(!validate_phone_number_for_country("01 42 68 53 00", country::US).is_valid());
    }

    #[test]
    fn general_validation_accepts_international_number_from_any_country() {
        let result = validate_phone_number("+1 415 550 2222", Some(country::FR));

        assert!(result.is_valid());
        assert_eq!(result.e164(), Some("+14155502222"));
        assert!(matches!(
            result,
            PhoneNumberValidation::Valid(ValidatedPhoneNumber {
                country: Some(country::US),
                ..
            })
        ));
    }

    #[test]
    fn general_validation_uses_default_country_for_national_numbers() {
        assert!(validate_phone_number("01 42 68 53 00", Some(country::FR)).is_valid());
        assert!(!validate_phone_number("01 42 68 53 00", Some(country::US)).is_valid());
    }

    struct DemoCountry(country::Id, &'static str);

    #[test]
    fn phone_country_for_country_id_uses_variant_name_as_label() {
        assert_eq!(country::US.phone_country_id(), country::US);
        assert_eq!(country::US.phone_country_label(), "US");
        assert_eq!(country::FR.phone_country_label(), "FR");
        assert!(validate_phone_number_for("01 42 68 53 00", &country::FR).is_valid());
    }

    #[test]
    fn parse_phone_country_code_accepts_trimmed_any_case_codes() {
        assert_eq!(parse_phone_country_code("US"), Some(country::US));
        assert_eq!(parse_phone_country_code("us"), Some(country::US));
        assert_eq!(parse_phone_country_code(" FR "), Some(country::FR));
        assert_eq!(parse_phone_country_code("\tde\n"), Some(country::DE));
    }

    #[test]
    fn parse_phone_country_code_rejects_invalid_codes() {
        assert_eq!(parse_phone_country_code(""), None);
        assert_eq!(parse_phone_country_code("U"), None);
        assert_eq!(parse_phone_country_code("USA"), None);
        assert_eq!(parse_phone_country_code("XX"), None);
        assert_eq!(parse_phone_country_code("U1"), None);
        assert_eq!(parse_phone_country_code("1U"), None);
        assert_eq!(parse_phone_country_code("\u{e9}U"), None);
    }

    #[test]
    fn validate_for_optional_country_accepts_none_and_empty() {
        assert!(validate_phone_number_for_optional_country::<String>(
            None,
            Some(country::US),
            "US"
        ));
        assert!(validate_phone_number_for_optional_country::<String>(
            None, None, "US"
        ));
        let empty = String::new();
        assert!(validate_phone_number_for_optional_country(
            Some(&empty),
            Some(country::US),
            "US"
        ));
        let blanks = "   ".to_string();
        assert!(validate_phone_number_for_optional_country(
            Some(&blanks),
            Some(country::FR),
            "France"
        ));
    }

    #[test]
    fn validate_for_optional_country_checks_selected_country() {
        let us_valid = "415 555 2671".to_string();
        let fr_valid = "01 42 68 53 00".to_string();
        assert!(validate_phone_number_for_optional_country(
            Some(&us_valid),
            Some(country::US),
            "US"
        ));
        assert!(!validate_phone_number_for_optional_country(
            Some(&us_valid),
            Some(country::FR),
            "France"
        ));
        assert!(validate_phone_number_for_optional_country(
            Some(&fr_valid),
            Some(country::FR),
            "France"
        ));
        assert!(!validate_phone_number_for_optional_country(
            Some(&fr_valid),
            Some(country::US),
            "US"
        ));
        let garbage = "not-a-phone".to_string();
        assert!(!validate_phone_number_for_optional_country(
            Some(&garbage),
            Some(country::US),
            "US"
        ));
    }

    #[test]
    fn validate_for_optional_country_without_country_falls_back_to_global() {
        let intl = "+1 415 550 2222".to_string();
        assert!(validate_phone_number_for_optional_country(
            Some(&intl),
            None,
            "US"
        ));
        let national = "415 555 2671".to_string();
        assert!(!validate_phone_number_for_optional_country(
            Some(&national),
            None,
            "US"
        ));
        let garbage = "abcd".to_string();
        assert!(!validate_phone_number_for_optional_country(
            Some(&garbage),
            None,
            "US"
        ));
    }

    impl PhoneCountry for DemoCountry {
        fn phone_country_id(&self) -> country::Id {
            self.0
        }

        fn phone_country_label(&self) -> String {
            self.1.to_string()
        }
    }

    #[test]
    fn validate_phone_number_for_uses_phone_country_trait() {
        let france = DemoCountry(country::FR, "France");

        assert!(validate_phone_number_for("01 42 68 53 00", &france).is_valid());
        assert!(matches!(
            validate_phone_number_for("+1 415 550 2222", &france),
            PhoneNumberValidation::Invalid(PhoneNumberValidationError::WrongCountry { .. })
        ));
    }

    #[test]
    fn optional_validation_accepts_empty_input() {
        let result = validate_optional_phone_number("", None);

        assert!(result.is_empty());
        assert!(result.is_valid_or_empty());
        assert!(!result.is_valid());
    }

    #[test]
    fn required_validation_rejects_empty_input() {
        let result = validate_required_phone_number("   ", None);

        assert!(matches!(
            result,
            PhoneNumberValidation::Invalid(PhoneNumberValidationError::Required)
        ));
        assert!(!result.is_valid_or_empty());
    }

    #[test]
    fn error_messages_format_country_without_option_wrapper() {
        let none_err = PhoneNumberValidationError::Invalid {
            default_country: None,
        };
        assert_eq!(
            none_err.to_string(),
            "Not a valid phone number for the selected country"
        );
        let some_err = PhoneNumberValidationError::Invalid {
            default_country: Some(country::US),
        };
        assert_eq!(some_err.to_string(), "Not a valid phone number for US");
        let parse_none = PhoneNumberValidationError::Parse {
            default_country: None,
            message: "boom".to_string(),
        };
        assert!(
            parse_none
                .to_string()
                .starts_with("Could not parse phone number for the selected country:")
        );
        let wrong = PhoneNumberValidationError::WrongCountry {
            selected_country: country::FR,
            selected_label: "France".to_string(),
            parsed_country: Some(country::US),
        };
        assert_eq!(
            wrong.to_string(),
            "Phone number country US does not match selected country: France"
        );
        let wrong_none = PhoneNumberValidationError::WrongCountry {
            selected_country: country::FR,
            selected_label: "France".to_string(),
            parsed_country: None,
        };
        assert!(wrong_none.to_string().contains("the selected country"));
        let result = validate_phone_number("not-a-phone", None);
        let msg = result.message();
        assert!(!msg.contains("None") && !msg.contains("Some("), "{msg}");
        let result_us = validate_phone_number("not-a-phone", Some(country::US));
        assert!(
            result_us.message().contains("US") && !result_us.message().contains("Some("),
            "{}",
            result_us.message()
        );
    }

    #[test]
    fn parse_phone_country_code_works_for_valid_codes() {
        assert_eq!(parse_phone_country_code("GB"), Some(country::GB));
        assert_eq!(parse_phone_country_code("FR"), Some(country::FR));
        assert_eq!(parse_phone_country_code("US"), Some(country::US));
        assert_eq!(parse_phone_country_code("UK"), None);
        assert_eq!(parse_phone_country_code("ZZ"), None);
    }

    #[test]
    fn required_country_validation_rejects_empty_but_accepts_valid() {
        assert!(matches!(
            validate_required_phone_number_for_country_label("", country::US, "United States"),
            PhoneNumberValidation::Invalid(PhoneNumberValidationError::Required)
        ));
        let ok =
            validate_required_phone_number_for_country_label("415 555 2671", country::US, "US");
        assert!(ok.is_valid());
        assert_eq!(ok.country(), Some(country::US));
    }
}

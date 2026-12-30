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
            Self::Invalid { default_country } => match default_country {
                Some(id) => write!(f, "Not a valid phone number for {id:?}"),
                None => write!(f, "Not a valid phone number."),
            },
            Self::Parse {
                default_country,
                message,
            } => match default_country {
                Some(id) => {
                    write!(f, "Could not parse phone number for {id:?}: {message}")
                },
                None => write!(f, "Could not parse phone number: {message}"),
            },
            Self::WrongCountry {
                selected_label,
                parsed_country,
                ..
            } => match parsed_country {
                Some(id) => write!(
                    f,
                    "Phone number country {id:?} does not match selected country: {selected_label}"
                ),
                None => write!(
                    f,
                    "Phone number country is unknown and does not match selected country: {selected_label}"
                ),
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
    validate_for_country(raw, selected_country, || {
        selected_country.phone_country_label()
    })
}

/// Validate a phone number against a selected country id, using `selected_label`
/// in user-facing error messages.
pub fn validate_phone_number_for_country_label(
    raw: &str,
    selected_country: country::Id,
    selected_label: impl Into<String>,
) -> PhoneNumberValidation {
    validate_for_country(raw, selected_country, || selected_label.into())
}

fn validate_for_country(
    raw: &str,
    selected_country: country::Id,
    selected_label: impl FnOnce() -> String,
) -> PhoneNumberValidation {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return PhoneNumberValidation::Empty;
    }

    match phonenumber::parse(Some(selected_country), trimmed) {
        Ok(number) if number.is_valid() => {
            classify_parsed_number(&number, selected_country, selected_label)
        },
        Ok(number) => {
            // phonenumber 0.3.9 applies the hint country's national-prefix
            // stripping even to explicit international numbers: parsing
            // '+33 1 42 68 53 00' with a US hint strips the leading '1' of
            // the French national number (the US national prefix), yielding
            // a spuriously invalid number. Retry without the hint and with
            // the parsed country as hint, but only adopt a retry that
            // yields a valid number.
            match valid_retry_parse(trimmed, number.country().id()) {
                Some(number) => classify_parsed_number(&number, selected_country, selected_label),
                None => {
                    PhoneNumberValidation::Invalid(PhoneNumberValidationError::InvalidForCountry {
                        selected_country,
                        selected_label: selected_label(),
                    })
                },
            }
        },
        Err(error) => match valid_retry_parse(trimmed, None) {
            Some(number) => classify_parsed_number(&number, selected_country, selected_label),
            None => PhoneNumberValidation::Invalid(PhoneNumberValidationError::ParseForCountry {
                selected_country,
                selected_label: selected_label(),
                message: error.to_string(),
            }),
        },
    }
}

/// Classify an already-parsed number against the selected country.
///
/// Validity is checked first: a number that is not valid anywhere is
/// 'InvalidForCountry', even for shared calling codes (+1, +44, +61, +7)
/// where the parsed country id is 'None' or names the code's main
/// country. A valid number is accepted when it belongs to the selected
/// country, or when it shares the selected country's calling code and is
/// valid against the selected country's own metadata (e.g. a NANP 800
/// toll-free number under CA, whose parsed country is the main +1 country
/// US). Any other valid number is 'WrongCountry'.
fn classify_parsed_number(
    number: &phonenumber::PhoneNumber,
    selected_country: country::Id,
    selected_label: impl FnOnce() -> String,
) -> PhoneNumberValidation {
    if !number.is_valid() {
        return PhoneNumberValidation::Invalid(PhoneNumberValidationError::InvalidForCountry {
            selected_country,
            selected_label: selected_label(),
        });
    }
    if number.country().id() == Some(selected_country)
        || is_valid_for_country(number, selected_country)
    {
        return PhoneNumberValidation::Valid(ValidatedPhoneNumber {
            e164: number.format().mode(Mode::E164).to_string(),
            country: Some(selected_country),
        });
    }
    PhoneNumberValidation::Invalid(PhoneNumberValidationError::WrongCountry {
        selected_country,
        selected_label: selected_label(),
        parsed_country: number.country().id(),
    })
}

/// Retry parsing 'raw' with no hint and (when known) the previously parsed
/// country as hint, returning the first valid result if any.
fn valid_retry_parse(
    raw: &str,
    extra_hint: Option<country::Id>,
) -> Option<phonenumber::PhoneNumber> {
    let mut hints = vec![None];
    if extra_hint.is_some() {
        hints.push(extra_hint);
    }
    hints
        .into_iter()
        .filter_map(|hint| phonenumber::parse(hint, raw).ok())
        .find(|number| number.is_valid())
}

/// Whether 'number' is valid for 'selected_country''s own metadata: same
/// calling code, general descriptor match, and at least one specific
/// descriptor match. This mirrors libphonenumber's valid-for-region check
/// (its validator's number_type against the selected region's metadata
/// not being Unknown); 'phonenumber' does not expose that check, so it is
/// reimplemented here over the public descriptor API.
fn is_valid_for_country(number: &phonenumber::PhoneNumber, selected_country: country::Id) -> bool {
    let selected_id = format!("{selected_country:?}");
    let Some(metadata) = phonenumber::metadata::DATABASE.by_id(selected_id.as_str()) else {
        return false;
    };
    if metadata.country_code() != number.country().code() {
        return false;
    }
    let national = number.national().to_string();
    let descriptors = metadata.descriptors();
    descriptors.general().is_match(&national)
        && [
            descriptors.fixed_line(),
            descriptors.mobile(),
            descriptors.toll_free(),
            descriptors.premium_rate(),
            descriptors.shared_cost(),
            descriptors.personal_number(),
            descriptors.voip(),
            descriptors.pager(),
            descriptors.uan(),
            descriptors.voicemail(),
        ]
        .iter()
        .any(|descriptor| descriptor.is_some_and(|d| d.is_match(&national)))
}

/// Whether 'raw' is a plausible in-progress phone-number draft while typing.
///
/// This is strictly prefix-closed: when a string is accepted, every prefix
/// of it is accepted too, so character-by-character typing and backspacing
/// in 'InputState::validate(...)' never rejects a prefix of a number that
/// would eventually be entered in full. Empty input is accepted. An
/// optional leading '+' is allowed only before any digit or formatting
/// character (leading whitespace may precede it); digits, whitespace, and
/// the formatting characters '-', '(', ')', '.', and '/' are allowed
/// anywhere. Letters and all other characters are rejected.
pub fn is_valid_phone_input_draft(raw: &str) -> bool {
    let mut seen_plus = false;
    let mut seen_digit_or_formatting = false;
    for ch in raw.chars() {
        match ch {
            '+' => {
                if seen_plus || seen_digit_or_formatting {
                    return false;
                }
                seen_plus = true;
            },
            '0'..='9' | '-' | '(' | ')' | '.' | '/' => {
                seen_digit_or_formatting = true;
            },
            ch if ch.is_whitespace() => {},
            _ => return false,
        }
    }
    true
}

/// Validate a phone number using a [`PhoneCountry`] for both the country
/// id and the user-facing label.
pub fn validate_phone_number_for(raw: &str, country: &impl PhoneCountry) -> PhoneNumberValidation {
    validate_for_country(raw, country.phone_country_id(), || {
        country.phone_country_label()
    })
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
        assert_eq!(none_err.to_string(), "Not a valid phone number.");
        assert!(!none_err.to_string().contains("for the selected country"));
        let some_err = PhoneNumberValidationError::Invalid {
            default_country: Some(country::US),
        };
        assert_eq!(some_err.to_string(), "Not a valid phone number for US");
        let parse_none = PhoneNumberValidationError::Parse {
            default_country: None,
            message: "boom".to_string(),
        };
        assert_eq!(parse_none.to_string(), "Could not parse phone number: boom");
        assert!(!parse_none.to_string().contains("for the selected country"));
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
        assert_eq!(
            wrong_none.to_string(),
            "Phone number country is unknown and does not match selected country: France"
        );
        assert!(
            !wrong_none
                .to_string()
                .contains("the selected country does not match")
        );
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
    fn invalid_numbers_in_multi_region_countries_are_invalid_for_country_not_wrong_country() {
        // These parse successfully but are not valid for any region sharing
        // the calling code, so they must not be misclassified as WrongCountry
        // (previously the country check ran before the validity check).
        for (raw, selected) in [
            ("123 456 7890", country::US),
            ("123 456 7890", country::CA),
            ("123456", country::GB),
            ("+44 12345", country::GB),
            ("123 456 7890", country::AU),
            ("123456", country::AU),
            ("123456", country::RU),
            ("+7 123 456 7890", country::RU),
            ("123 456 7890", country::KZ),
        ] {
            let result = validate_phone_number_for_country(raw, selected);
            assert!(
                matches!(
                    result,
                    PhoneNumberValidation::Invalid(
                        PhoneNumberValidationError::InvalidForCountry {
                            selected_country,
                            ..
                        }
                    ) if selected_country == selected
                ),
                "{raw:?} for {selected:?} gave {result:?}"
            );
        }
    }

    #[test]
    fn shared_nanp_toll_free_number_validates_for_ca_and_us() {
        for selected in [country::CA, country::US] {
            let result = validate_phone_number_for_country("800 723 3456", selected);
            assert!(result.is_valid(), "{selected:?}: {result:?}");
            assert_eq!(result.e164(), Some("+18007233456"));
            assert_eq!(result.country(), Some(selected));
        }
        assert!(validate_phone_number_for_country("+1 800 723 3456", country::CA).is_valid());
    }

    #[test]
    fn us_only_number_does_not_validate_for_ca() {
        // 415 is a US area code: valid for US, but not valid against CA
        // metadata, so it must not be accepted for CA.
        assert!(validate_phone_number_for_country("415 555 2671", country::US).is_valid());
        let result = validate_phone_number_for_country("415 555 2671", country::CA);
        assert!(!result.is_valid(), "{result:?}");
        assert!(matches!(
            result,
            PhoneNumberValidation::Invalid(PhoneNumberValidationError::WrongCountry {
                selected_country: country::CA,
                parsed_country: Some(country::US),
                ..
            })
        ));
    }

    #[test]
    fn foreign_valid_numbers_are_wrong_country() {
        let french = validate_phone_number_for_country("+33 1 42 68 53 00", country::US);
        assert!(
            matches!(
                french,
                PhoneNumberValidation::Invalid(PhoneNumberValidationError::WrongCountry {
                    selected_country: country::US,
                    parsed_country: Some(country::FR),
                    ..
                })
            ),
            "{french:?}"
        );
        let american = validate_phone_number_for_country("+1 415 550 2222", country::FR);
        assert!(
            matches!(
                american,
                PhoneNumberValidation::Invalid(PhoneNumberValidationError::WrongCountry {
                    selected_country: country::FR,
                    parsed_country: Some(country::US),
                    ..
                })
            ),
            "{american:?}"
        );
    }

    #[test]
    fn display_text_never_uses_broken_selected_country_phrasing() {
        let cases = [
            PhoneNumberValidationError::WrongCountry {
                selected_country: country::FR,
                selected_label: "France".to_string(),
                parsed_country: None,
            },
            PhoneNumberValidationError::Invalid {
                default_country: None,
            },
            PhoneNumberValidationError::Parse {
                default_country: None,
                message: "boom".to_string(),
            },
        ];
        for error in cases {
            let text = error.to_string();
            assert!(
                !text.contains("the selected country does not match"),
                "{text}"
            );
            assert!(!text.contains("for the selected country"), "{text}");
        }
    }

    #[test]
    fn phone_input_draft_is_prefix_closed() {
        assert!(is_valid_phone_input_draft(""));
        for full in ["+1 (415) 555-2671", "4155552671", "+", " +1 (415) 555-2671"] {
            assert!(is_valid_phone_input_draft(full), "{full:?}");
            for (index, _) in full.char_indices() {
                assert!(
                    is_valid_phone_input_draft(&full[..index]),
                    "prefix {:?} of {full:?} must be accepted",
                    &full[..index]
                );
            }
        }
    }

    #[test]
    fn phone_input_draft_rejects_letters_and_misplaced_plus() {
        for rejected in ["abc", "++1", "12+3", "12+34", "415@555", "+1+415"] {
            assert!(!is_valid_phone_input_draft(rejected), "{rejected:?}");
        }
        for accepted in ["+", "+1", " +1 (415) 555-2671", "415/555.2671"] {
            assert!(is_valid_phone_input_draft(accepted), "{accepted:?}");
        }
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

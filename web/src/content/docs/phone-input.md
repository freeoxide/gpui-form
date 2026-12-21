---
title: Phone input
lede: "Validate phone numbers from a generated form field, or call the helpers directly without a form."
group: Fields
order: 6
---

A `phone_input` field checks phone numbers with a parser. Use it in a derived form, or call the same checks from your own code.

## Enable the feature

The phone forms and helpers need the `phone` feature of `freeoxide-gpui-form`.

```toml
freeoxide-gpui-form = { version = "0.11", features = ["phone"] }
```

## Generated form field

`component(phone_input)` renders a text input. Pick one of three forms:

| Form                                        | Use it for                                                                             |
| ------------------------------------------- | -------------------------------------------------------------------------------------- |
| `component(phone_input)`                    | Any globally valid number.                                                             |
| `component(phone_input(country = <field>))` | A number for a sibling field's country. On master, the number must match that country. |
| `component(phone_input(region = "US"))`     | A number in national format for one fixed ISO region.                                  |

> [!NOTE] On master, not in 0.11
> `phone_input(region = "US")`, value-layer phone checks for all three forms under koruma, the typing filter for every form, and the blank check on required `phone: String` fields ship in the next release. Track master to use them today.

The derive checks these rules at compile time:

- `country` and `region` cannot be used together.
- `region` takes exactly two ASCII letters. It is normalized to uppercase.
- Codes that are not ISO 3166-1 alpha-2 regions are rejected, such as `"UK"` or `"ZZ"`. Use `"GB"`.

This example uses all three forms:

```rust
use gpui_form::{GpuiForm, SelectItem};

#[derive(Clone, Debug, Default, PartialEq, SelectItem, strum::Display, strum::EnumIter)]
enum Region {
    #[default]
    UnitedStates,
    France,
}

impl gpui_form::phone::PhoneCountry for Region {
    fn phone_country_id(&self) -> gpui_form::phone::country::Id {
        match self {
            Self::UnitedStates => gpui_form::phone::country::US,
            Self::France => gpui_form::phone::country::FR,
        }
    }

    fn phone_country_label(&self) -> String {
        match self {
            Self::UnitedStates => "United States".to_string(),
            Self::France => "France".to_string(),
        }
    }
}

#[derive(Clone, Debug, Default, GpuiForm)]
#[gpui_form(koruma)]
struct Contact {
    #[gpui_form(component(select))]
    region: Region,

    // Global phone: any globally valid number is accepted.
    #[gpui_form(component(phone_input))]
    mobile_number: Option<String>,

    // Country-bound phone: the `country` binding names the sibling field
    // whose selection the number should match.
    #[gpui_form(component(phone_input(country = region)))]
    local_number: Option<String>,

    // Static-region phone: national-format input is parsed against US.
    #[gpui_form(component(phone_input(region = "US")))]
    us_number: Option<String>,
}
```

See [the phone input test](https://github.com/freeoxide/gpui-form/blob/master/examples/some-lib/tests/phone_input_component.rs) for a form that binds a phone field to a country field.

## Stored values

Optional and required phone fields both store `Option<String>` in the generated value holder, the same as `component(input)`. Input that is present but empty is `Some("")`.

The generated input accepts empty input, so a partly typed number is not flagged while the user types.

## Validation

> [!NOTE] On master, not in 0.11
> The typing filter for every form and the koruma value-layer checks ship in the next release. Track master to use them today.

Validation has two layers. The typing filter runs on each keystroke. Full validation runs when the holder is validated.

### Typing filter

The generated input uses `gpui_form::phone::is_valid_phone_input_draft` as its keystroke validator for every form. The filter accepts every prefix of a number: an optional leading `+`, digits, whitespace, and `-`, `(`, `)`, `.`, and `/`. Empty input is accepted. Letters and a misplaced `+` are rejected as they are typed.

Full validity is not checked here. It would reject partial numbers and undo each keystroke. The region and country binding does not drive this filter either. It is kept as schema metadata in `PhoneInputBehaviour::{country_field, region}` and enforced by the value checks.

### Value checks with koruma

Value checks need koruma. Enable it with `#[gpui_form(koruma)]` on the struct or with any `#[koruma(...)]` field attribute. The derive then generates a `<Name>FormPhoneCountryValidation` validator on the holder field. `holder.validate()` and `validate_fields()` reject a number that does not parse for the selected country. The issue key is `validation.phone_number`.

- A bare `phone_input` checks global validity.
- With `country = <field>`, a `None` sibling falls back to global validity.
- Empty input passes on an optional field. Presence is checked by `RequiredValidation` there.
- A required `phone: String` field rejects `Some("")` and `Some("   ")` with the same issue key.
- The country sibling must exist, must not be skipped, must be a flat field (not nested or list), and must be a different field from the phone field. The derive checks these at compile time.
- The sibling's type must implement `gpui_form::phone::PhoneCountry`. `phonenumber::country::Id` already implements it, so an `Option<country::Id>` sibling works directly. For a custom enum, see PhoneCountry below.
- A flat `#[koruma(nested)]` marker cannot be combined with `phone_input` or `required_if` on the same field. The derive rejects the mix.

Without koruma, a phone field gets no value check. The typing filter still runs.

## Helper functions

The helpers live in `gpui_form::phone` and need no form. Use `validate_phone_number` when any valid global number is acceptable. Use `validate_phone_number_for_country_label` when the parsed country must match the selected country.

> [!NOTE] On master, not in 0.11
> `parse_phone_country_code` and `validate_phone_number_for_optional_country` ship in the next release. Track master to use them today.

```rust
use gpui_form::phone::{
    country,
    parse_phone_country_code,
    validate_phone_number,
    validate_phone_number_for_country_label,
    validate_phone_number_for_optional_country,
};

// General mode: any valid global number is accepted.
let general = validate_phone_number("+1 415 550 2222", Some(country::FR));
assert!(general.is_valid());

// Strict mode: the parsed country must match the selected country.
let result = validate_phone_number_for_country_label(
    "+1 415 550 2222",
    country::FR,
    "France",
);

assert!(!result.is_valid());

// Two-letter ISO codes parse leniently (trim + ASCII-uppercase):
assert_eq!(parse_phone_country_code("us"), Some(country::US));
assert_eq!(parse_phone_country_code(" FR "), Some(country::FR));
assert_eq!(parse_phone_country_code("XX"), None);

// Optional-field convenience the generated validator delegates to:
// None/blank passes, a selected country is enforced, no country is global.
let mobile = "415 555 2671".to_string();
assert!(validate_phone_number_for_optional_country(Some(&mobile), Some(country::US), "US"));
assert!(!validate_phone_number_for_optional_country(Some(&mobile), Some(country::FR), "France"));

// Inspect the parsed result separately.
let valid = validate_phone_number("415 555 2671", Some(country::US));
assert_eq!(valid.country(), Some(country::US));
assert_eq!(valid.e164(), Some("+14155552671"));
```

For example, `+1 415 550 2222` is a valid US number. Strict mode rejects it when the selected country is France.

`validate_phone_number` and `validate_phone_number_for_country_label` return a `PhoneNumberValidation`. Call `is_valid()` to check it, `is_valid_or_empty()` for optional fields, `country()` for the parsed `country::Id`, and `e164()` for the E.164 string.

### Empty input

`validate_optional_phone_number` accepts empty input. Pair it with `is_valid_or_empty` for live input. `validate_required_phone_number` rejects empty input with `PhoneNumberValidationError::Required`. Both have `_for_country_label` variants.

### Keystroke gate

> [!NOTE] On master, not in 0.11
> `is_valid_phone_input_draft` ships in the next release. Track master to use it today.

For per-keystroke `InputState::validate(...)` checks in your own inputs, use `gpui_form::phone::is_valid_phone_input_draft`. It accepts every prefix of a valid draft, accepts empty input, and rejects letters.

## PhoneCountry

> [!NOTE] On master, not in 0.11
> The generated `country = <field>` validator ships in the next release. Track master to use it today.

`country::Id` implements `PhoneCountry`. `phone_country_id()` returns the id, and `phone_country_label()` returns the variant name, such as `"US"`. For your own country enum, implement the trait once and validate with `validate_phone_number_for`. The generated `country = <field>` validator uses the same two methods.

```rust
use gpui_form::phone::{country, validate_phone_number_for, PhoneCountry};

enum Region {
    UnitedStates,
    France,
}

impl PhoneCountry for Region {
    fn phone_country_id(&self) -> country::Id {
        match self {
            Self::UnitedStates => country::US,
            Self::France => country::FR,
        }
    }

    fn phone_country_label(&self) -> String {
        match self {
            Self::UnitedStates => "United States".to_string(),
            Self::France => "France".to_string(),
        }
    }
}

let result = validate_phone_number_for("415 555 2671", &Region::UnitedStates);
assert!(result.is_valid());
```

---
title: Validation
lede: Mirror Koruma validators into the generated holder, read typed errors per field, and check slugs and UUIDs with the text validators.
group: "State and validation"
order: 11
---

Koruma validators on your form struct are mirrored into the generated holder. You read typed per-field errors without matching raw Koruma output by hand.

## Enable Koruma validation

Derive `Koruma` next to `GpuiForm` and put `#[koruma(...)]` on each field that needs a rule. Forms that use Koruma need `koruma` as a direct dependency. The validators come from `koruma-collection`. The `koruma(fluent)` option in this sample also needs the `rust-i18n` setup under [Localized messages](#localized-messages). Without that setup, use `#[gpui_form(koruma)]` instead.

```rust title="The form struct"
use gpui_form::GpuiForm;
use koruma::{Koruma, KorumaAllDisplay};
use koruma_collection::{
    collection::NonEmptyValidation,
    numeric::RangeValidation,
};

#[derive(Clone, Debug, GpuiForm, Koruma, KorumaAllDisplay)]
#[gpui_form(koruma(fluent))]
pub struct Signup {
    #[gpui_form(component(input))]
    #[koruma(NonEmptyValidation::<_>)]
    pub username: String,

    #[gpui_form(component(number_input))]
    #[koruma(RangeValidation::<_>.min(18).max(120))]
    pub age: Option<u32>,
}
```

When validation is enabled, the generated holder:

- keeps required-value semantics when it wraps fields in `Option<T>`
- can validate a `type` override from field attributes alone, without `Koruma` on the source struct
- mirrors Koruma attributes with their settings, such as `.min(18).max(120)`
- runs the same validator set as the source struct
- gains `validate_fields()`, which returns a `<Name>FormFieldErrors` map keyed by `<Name>FormPath`

See [Typed field paths](/docs/field-paths/) for the path types.

## Moving from koruma 0.9

> [!NOTE] On master, not in 0.11
> Master uses koruma 0.16. The 0.11 release uses koruma 0.9 and its older attribute syntax.

- Remove `::builder()` from every validator. `RangeValidation::<_>::builder().min(18)` becomes `RangeValidation::<_>.min(18)`.
- Put all rules for a field in one `#[koruma(...)]` attribute, separated by commas.
- Label a validator that appears twice on one field, such as `short = LenValidation::<_>.max(5)`. The label becomes the getter name on the field's error.
- Pass `from_koruma_errors` the error itself or an `Arc` of it. Koruma's error types no longer implement `Clone`.
- Treat `.all()` as an iterator. Koruma used to return a `Vec`.
- Rename matches on Koruma's validator enums from `...KorumaValidator` to `...KorumaValidatorRef`.
- In your own validators, make the struct `pub`, replace `#[koruma(value, skip_capture)]` with `#[koruma(skip_capture)]`, and replace `builder().with_value(value)` with `with_value(value)`.

## Read errors by field

`validate_fields()` returns the error map. `error_for` reads one field by typed path. `issue_keys()` returns the i18n keys of the validators that failed.

```rust title="Read the errors"
use gpui_form::core::FormFieldErrors;

let errors = holder.validate_fields();
if let Some(field_error) = errors.error_for(&SignupFormPath::username()) {
    assert_eq!(field_error.issue_keys(), vec!["validation.required"]);
    assert_eq!(field_error.path().to_string(), "username");
}

let failing: Vec<String> = errors
    .failing_paths()
    .iter()
    .map(|path| path.to_string())
    .collect();
```

- `error_for` returns `None` for valid fields and for unknown paths.
- Each `<Name>FormFieldError` variant borrows the field's Koruma error struct. Koruma's typed API stays reachable through the variant payload, including `.all()`, `.inner()`, and the per-validator getters.
- `issue_keys()` lists the field-level validators the derive can see, such as `validation.required`.
- A failure nested inside a `#[koruma(newtype)]` or `#[koruma(nested)]` inner type reports `validation.invalid`. Read those failures through the typed accessors.
- `failing_paths()` comes from the `FormFieldErrors` trait, so import the trait as shown. It returns failing paths in declaration order.
- Every generated map implements `FormFieldErrors`, with `is_empty()` and `failing_paths()`, so a function bounded on the trait accepts the errors of any form.

## Localized messages

With `koruma(fluent)`, the holder also resolves validation text through `rust-i18n`. Your crate must:

- depend on `rust-i18n`
- call `rust_i18n::i18n!` at its crate root
- define the `validation.*` keys, such as `validation.required` and `validation.email`. The reference strings are in [crates/gpui-form-derive/locales](https://github.com/freeoxide/gpui-form/blob/master/crates/gpui-form-derive/locales).

The derive generates these items:

- a `<FORM>_I18N_KEY_PREFIX` const
- a `<FIELD>_LABEL_KEY` const for each field that is not skipped, set to `"<form>.<field>_label"`
- a `validation_issue_key(kind)` helper that maps a validator name, such as `RequiredValidation`, to its `validation.*` key, or to `validation.invalid` for an unknown name
- a `localized_validation_issue(kind)` helper that looks up that key

## Text validators

> [!NOTE] On master, not in 0.11
> The `gpui_form::text` validators and the `koruma` facade feature ship in the next release. Track master to use them today.

`gpui_form::text` has pure slug and UUID helpers with no extra dependencies. `gpui-form-core` exposes the same `text` module, with its own `koruma` feature for the validators.

- `is_valid_slug(value)` checks `[a-z0-9]+(-[a-z0-9]+)*`. It rejects empty strings, leading or trailing `-`, `--`, uppercase, spaces, underscores, and non-ASCII characters.
- `is_valid_uuid(value)` checks a canonical hyphenated UUID in the 8-4-4-4-12 form. Braces and the `urn:uuid:` prefix are rejected.
- The four `validate_*` helpers take `Option<&str>`.
- `validate_optional_slug` and `validate_optional_uuid` accept `None` and an empty string. `validate_required_slug` and `validate_required_uuid` reject both.

Without Koruma, call these helpers directly. With the `koruma` feature on the facade, the same rules are Koruma validators, `SlugValidation` and `UuidValidation`. Enable the feature in `Cargo.toml`:

```toml title="Cargo.toml"
freeoxide-gpui-form = { git = "https://github.com/freeoxide/gpui-form", features = ["koruma"] }
```

The next sample also uses `EmailValidation` and `UrlValidation` from `koruma-collection`, so your crate needs that too. Use the version that master uses:

```toml title="Cargo.toml"
koruma-collection = { version = "0.16.1", features = ["email", "url"] }
```

```rust title="The form struct"
use gpui_form::GpuiForm;
use koruma_collection::format::{EmailValidation, UrlValidation};

#[derive(Clone, Debug, GpuiForm, koruma::Koruma)]
pub struct Contact {
    #[gpui_form(component(input))]
    #[koruma(gpui_form::text::SlugValidation::<_>)]
    pub handle: String,

    #[gpui_form(component(input))]
    #[koruma(gpui_form::text::UuidValidation::<_>)]
    pub external_id: String,

    #[gpui_form(component(input))]
    #[koruma(EmailValidation::<_>)]
    pub email: String,

    #[gpui_form(component(input))]
    #[koruma(UrlValidation::<_>)]
    pub homepage: Option<String>,
}
```

- The strict validators reject empty strings. On `Option<String>` holder fields, Koruma skips `None`.
- Requiredness stays with the required rule the derive generates. The slug and UUID validators do not check it.
- Slug and UUID failures report the `validation.slug` and `validation.uuid` issue keys. Email and URL failures report `validation.email` and `validation.url`.

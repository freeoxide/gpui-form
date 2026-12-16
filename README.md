[![Build Status](https://github.com/freeoxide/gpui-form/actions/workflows/ci.yml/badge.svg)](https://github.com/freeoxide/gpui-form/actions/workflows/ci.yml)
[![Docs](https://docs.rs/freeoxide-gpui-form/badge.svg)](https://docs.rs/freeoxide-gpui-form/)
[![Crates.io](https://img.shields.io/crates/v/freeoxide-gpui-form.svg)](https://crates.io/crates/freeoxide-gpui-form)

# gpui-form

`gpui-form` is a type-safe form-generation ecosystem for `gpui` and
[`gpui-kit`](https://github.com/longbridge/gpui-kit), centered on
`#[derive(GpuiForm)]`.

It is designed for three things:

1. Compile-time generation of strongly typed form state and helper types.
1. Concise field annotations on normal application structs.
1. Runtime helpers, metadata, and prototyping support around the derive-based
   workflow.

## Repository lineage

This repository ([`freeoxide/gpui-form`](https://github.com/freeoxide/gpui-form))
is the canonical `origin` for this project and follows an independent path:
it is not synced with, merged from, or upstreamed to the original
[`stayhydated/gpui-form`](https://github.com/stayhydated/gpui-form)
repository. The two histories diverged in August 2026 and have been
developed separately since, so there is no merge path to the original
upstream. Take releases, issue reports, and contributions against this
repository, on branch `master`.

## Compatibility

| `freeoxide-gpui-form` | `gpui-kit` | `gpui` |
| :------------------- | :--------- | :-------------------- |
| `0.11` (crates.io)   | `0.8.1`    | `0.3.9` (`gpui-pre`)  |
| `master` (git)       | `0.13.0`   | `0.3.16` (`gpui-pre`) |

The `master` row also tracks workspace `jiff` 1.0 and MSRV Rust 1.95.

## Installation

```toml
[dependencies]
gpui = { package = "gpui-pre", version = "0.3.9" }
gpui-kit = "0.8.1"

freeoxide-gpui-form = "0.11"

# Optional: inventory registration for prototyping/code generation
# freeoxide-gpui-form = { version = "0.11", features = ["inventory"] }

# Optional: form-state persistence + dirty tracking (serde on the holder)
# freeoxide-gpui-form = { version = "0.11", features = ["serde"] }

# Optional: parser-backed phone-number validation helpers
# freeoxide-gpui-form = { version = "0.11", features = ["phone"] }

# Optional: gpui_form::text koruma validators (SlugValidation / UuidValidation)
# freeoxide-gpui-form = { version = "0.11", features = ["koruma"] }

# Optional: your crate's own locale files (required when the crate calls t!)
# rust-i18n = "4"
```

To track `master` instead of a release, pair it with the current stack
(`gpui-kit` 0.13.0 / `gpui-pre` 0.3.16):

```toml
gpui = { package = "gpui-pre", version = "0.3.16" }
gpui-kit = "0.13.0"
freeoxide-gpui-form = { git = "https://github.com/freeoxide/gpui-form" }
# Features work the same way, e.g.:
# freeoxide-gpui-form = { git = "https://github.com/freeoxide/gpui-form", features = ["koruma", "phone", "serde"] }
```

### Feature flags

- `derive` (default) — `GpuiForm`, `SelectItem`, `CustomComponentState`, `InfiniteSelect`.
- `inventory` — register `GpuiFormShape` metadata for prototyping/code generation.
- `koruma` — enables `gpui_form::text::{SlugValidation, UuidValidation}` (see [Text validation](#text-validation-gpui_formtext-email-and-url)).
- `phone` — parser-backed phone helpers at `gpui_form::phone` (see [Phone Number Validation](#phone-number-validation)).
- `serde` — `Serialize`/`Deserialize` on generated holders/patches, plus `#[gpui_form(serde(...))]` passthrough (see [Saving, Restoring, and Dirty Tracking](#saving-restoring-and-dirty-tracking)).

The packages publish to crates.io under the `freeoxide-` names
(`freeoxide-gpui-form` and friends); every lib target keeps its historical
name (`gpui_form`, `gpui_form_core`, ...), so `use gpui_form::...` code
compiles unchanged.

## Quick Start

```rs
use gpui_form::{GpuiForm, SelectItem};
use strum::EnumIter;

#[derive(Clone, Debug, Default, EnumIter, PartialEq, SelectItem)]
pub enum Country {
    #[default]
    UnitedStates,
    France,
    Japan,
}

#[derive(Clone, Debug, Default, GpuiForm)]
pub struct UserProfile {
    #[gpui_form(component(input))]
    pub username: Option<String>,

    #[gpui_form(component(number_input))]
    pub age: Option<u32>,

    #[gpui_form(component(select), default = Country::France)]
    pub country: Country,

    #[gpui_form(component(checkbox))]
    pub subscribe: bool,
}
```

`#[derive(GpuiForm)]` generates the typed form support around that struct:

- `UserProfileFormFields` for GPUI entity state
- `UserProfileFormComponents` constructors for those fields
- `UserProfileFormValueHolder` for typed editing, defaults, validation, and
  conversion back into the original model
- `UserProfileFormPath` typed field paths so validation, dirty tracking,
  focus, analytics, and schema export share ONE typed way to name fields
  (see [Typed Field Paths](#typed-field-paths))

## Component Syntax

These component forms are currently supported:

- `#[gpui_form(component(input))]`
- `#[gpui_form(component(number_input))]`
- `#[gpui_form(component(number_input(as = f64)))]` — `as` takes a bare numeric ident only; quoted (`"f64"`), numeric-literal, and path (`crate::Foo`) forms are rejected
- `#[gpui_form(component(phone_input))]` (requires the `phone` feature)
- `#[gpui_form(component(phone_input(country = <field>)))]` (requires the `phone` feature)
- `#[gpui_form(component(phone_input(region = "US")))]` (requires the `phone` feature)
- `#[gpui_form(component(checkbox))]`
- `#[gpui_form(component(switch))]`
- `#[gpui_form(component(select))]`
- `#[gpui_form(component(select(searchable)))]`
- `#[gpui_form(component(select(partial)))]`
- `#[gpui_form(component(infinite_select))]`
- `#[gpui_form(component(infinite_select(searchable, max_depth = 3)))]`
- `#[gpui_form(component(date_picker))]`
- `#[gpui_form(component(date_picker(min = "2026-01-01", max = "2026-12-31")))]`
- `#[gpui_form(component(date_picker(min = <expr>, max = <expr>)))]`
- `#[gpui_form(component(file_picker))]`
- `#[gpui_form(component(textarea))]`
- `#[gpui_form(component(textarea(min_rows = 2, max_rows = 6)))]`
- `#[gpui_form(component(radio))]` — the field type must be a real enum deriving `EnumIter` + `PartialEq` + `SelectItem` (and `Display`); prototyping calls `<T>::iter()`, so the consumer crate needs a direct `strum` dependency. A `String` radio field does not work.
- `#[gpui_form(component(radio(horizontal)))]`
- `#[gpui_form(component(slider))]` — the field type must be a primitive numeric type (`i32`/`u32`/`f32`/`f64`, ...): generated code casts the `f32` slider value `as <field_type>`, so newtype/decimal field types are not supported for `slider`.
- `#[gpui_form(component(slider(min = 0, max = 100, step = 5)))]`
- `#[gpui_form(component(custom(shape = my::Shape)))]`
- `#[gpui_form(component(custom(state = my::State)))]`
- `#[gpui_form(component(custom(shape = my::Shape, component = my::ui::Widget)))]`
- `#[gpui_form(component(custom(shape = my::Shape, wraps_in_option = false)))]`
- `#[gpui_form(component(custom(shape = my::Shape, value_binding)))]`
- `#[gpui_form(component(nested))]` — compose another `#[derive(GpuiForm)]`
  struct as a nested form (see
  [Nested Forms and Repeated Fields](#nested-forms-and-repeated-fields))
- `#[gpui_form(component(list(item = input)))]` — an editable `Vec<T>` with
  scalar item components (`input`, `number_input`, `select`, `checkbox`,
  `switch`, `phone_input`, `infinite_select`, `date_picker`, `file_picker`,
  `textarea`, `radio`, `slider`), plus optional `add_label = "..."` for the
  generated add control
- `#[gpui_form(component(list(item = nested)))]` — a `Vec<item holder>` of a
  nested `#[derive(GpuiForm)]` struct (see
  [Nested Forms and Repeated Fields](#nested-forms-and-repeated-fields))
- `#[gpui_form(component(list(item = custom(shape = my::Shape))))]` — custom
  component items.

Common field-level helpers:

- `#[gpui_form(default = <expr>)]` seeds the generated value holder and initial
  select-like choices.
- `#[gpui_form(skip)]` excludes a field from generated form widgets while still
  allowing prefill from the original model.
- `#[gpui_form(type = <form_type>, from = <expr>, into = <expr>)]` lets the
  generated form edit a type that differs from the original field type.
- `component(input)` parses non-`String` form-side value types with `FromStr`
  in prototyping output, so value objects can use `type`, `from`, and `into`
  while the source model keeps its storage type.
- Field-level `#[koruma(...)]` attributes are accepted by `GpuiForm` and copied
  onto the generated value holder, including fields that use `type`, `from`,
  and `into` to validate a form-side type.
- `#[gpui_form(section = ..., label = ..., description = ..., placeholder = ..., width = ..., step = ..., disabled, collapsible, columns = N)]`
  attaches non-rendering layout/wizard hints. See
  [Layout and Section Hints](#layout-and-section-hints).
- `#[gpui_form(serde(...))]` passes whitelisted serde attributes through to
  the generated value holder (and mirrors/adapts them onto the patch — see
  [Saving, Restoring, and Dirty Tracking](#saving-restoring-and-dirty-tracking)). Requires
  the `serde` feature. See
  [Saving, Restoring, and Dirty Tracking](#saving-restoring-and-dirty-tracking).
- `#[gpui_form(depends_on = <field>)]` records a sibling-field dependency as
  metadata. See
  [Field Dependencies and Conditional Requiredness](#field-dependencies-and-conditional-requiredness).
- `#[gpui_form(required_if = <field>)]` makes a field conditionally required.
  See
  [Field Dependencies and Conditional Requiredness](#field-dependencies-and-conditional-requiredness).

## Phone Number Validation

Enable the optional `phone` feature when a form needs parser-backed phone
validation. It provides both a first-class `component(phone_input)` derive
field and headless validation helpers that centralize the strict validation
logic so every phone field uses the same rules.

```toml
freeoxide-gpui-form = { version = "0.11", features = ["phone"] }
```

### As a generated form field

`component(phone_input)` renders a text input with two distinct layers:

- **Entity layer (typing):** the generated `PhoneInputComponent` constructor
  wires `InputState::validate(...)` to the prefix-safe draft filter
  `gpui_form::phone::is_valid_phone_input_draft` for *every* form (bare,
  `country = <field>`, and `region = "..."`). Typing and backspacing work
  interactively: every prefix of a number is accepted (an optional leading
  `+`, digits, whitespace, and `-`, `(`, `)`, `.`, `/`), empty input is
  accepted, and letters or a misplaced `+` are rejected per keystroke.
  Full parser-backed validity is deliberately *not* run here — it would
  reject partial prefixes and revert every keystroke. The `region` /
  `country` binding does not drive this gate (the entity cannot read the
  holder sibling); it is recorded as schema metadata
  (`PhoneInputBehaviour::{country_field, region}`) and enforced at the
  value layer below.
- **Value layer (validation):** when koruma is enabled on the struct (see
  below), all three forms enforce the complete number.

Use the bare form for a globally valid number, `phone_input(country =
<field>)` to bind a phone field to a sibling country field, and
`phone_input(region = "US")` for a static ISO region (exactly two ASCII
letters, normalized to uppercase; `country` and `region` together are a
compile error). Unknown region codes (e.g. `"UK"` or `"ZZ"`) are rejected
at derive time against the ISO 3166-1 alpha-2 codes supported by
`phonenumber::country::Id` — use `"GB"`, not `"UK"`.

```rs
use gpui_form::{GpuiForm, SelectItem};

#[derive(Clone, Debug, Default, PartialEq, SelectItem, strum::EnumIter)]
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

An `Option<String>` phone field is stored as `Option<String>` in the generated
value holder (the same storage as `component(input)`); a required
`phone: String` field is held as `Option<String>` too (present-but-empty is
`Some("")`). The generated input accepts empty input so a partially typed
field is not flagged mid-entry at the entity layer.

**Value-layer enforcement (koruma):** when koruma validation is enabled on
the struct (struct-level `#[gpui_form(koruma)]` or any mirrored
`#[koruma(...)]` field), **all three forms** — bare `phone_input`,
`phone_input(country = <field>)`, and `phone_input(region = "...")` —
generate a `<Name>FormPhoneCountryValidation` validator on the holder field,
so `holder.validate()` / `validate_fields()` reject a number parsed for the
wrong country (issue key `validation.phone_number`); the bare form validates
globally. A required `phone: String` field also rejects blank present values
(`Some("")` / `Some("   ")`) with the same key. Without koruma there is no
value-layer phone validator: the binding is recorded as schema metadata
(`PhoneInputBehaviour::{country_field, region}`) only, and the entity layer
keeps just the prefix-safe draft gate. (Corollary: a flat
`#[koruma(nested)]` marker cannot be combined with `phone_input` — or with
`required_if` — on the same field; the derive rejects the mix because koruma
prohibits mixing `nested` with field validators.) The sibling must exist, be
non-skipped, flat (not nested/list), and different from the phone field
(checked at derive time); its type must implement `PhoneCountry` — delegating
through `phone_country_id()` / `phone_country_label()`. `phonenumber::country::Id`
itself implements `PhoneCountry` in `gpui-form-core`, so an
`Option<country::Id>` (or plain `country::Id`) sibling works directly; a custom
country enum implements the trait once (see below). A `None` optional sibling
falls back to global validity, and empty input passes this validator on an
optional field (presence is `RequiredValidation`'s job there; a required
`String` field's present-but-blank `Some("")`/`Some("   ")` is rejected by the
phone validator itself, as noted above). Without any koruma route the same
fields carry no value-layer phone check at all.

### As headless helpers

```rs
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

For per-keystroke `InputState::validate(...)` gating, use
`gpui_form::phone::is_valid_phone_input_draft` instead of the full validators:
it is prefix-safe (every prefix of an accepted draft is accepted), accepts
empty input, and rejects letters — the gate the generated `phone_input`
entity layer uses.

Use `validate_phone_number` when a field should accept any valid global number.
Use `validate_phone_number_for_country_label` when the parsed country must match
the selected country. For example, `+1 415 550 2222` is a valid US number, but
strict mode rejects it when the selected country is France.

### Empty handling and the `PhoneCountry` trait

`validate_optional_phone_number` treats empty input as acceptable (pair it with
`PhoneNumberValidation::is_valid_or_empty` for live input gating), while
`validate_required_phone_number` rejects empty input with
`PhoneNumberValidationError::Required`. Both have `_for_country_label` variants.

`country::Id` implements `PhoneCountry` out of the box (`phone_country_id()`
returns itself; `phone_country_label()` is the variant name, e.g. `"US"`).
Implement the trait on your own country enum to map it to a `country::Id` and
label once, then validate with `validate_phone_number_for` — the same
`phone_country_id()` / `phone_country_label()` pair the generated
`country = <field>` validator delegates through:

```rs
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

`component(infinite_select)` expects the field type to implement
`gpui_form::InfiniteSelect`, usually by deriving it on the enum tree. The enum
tree must also implement `PartialEq` because the backing `gpui-kit`
select compares selected values.
Lower-level users can derive the same runtime contract from
`gpui-form-component` or `gpui-form-component-derive`; the macro resolves
whichever runtime crate is present, including renamed dependencies.

Common struct-level helpers:

- `#[gpui_form(empty)]` marks an intentional empty form.
- `#[gpui_form(koruma)]` enables Koruma-backed validation wiring.
- `#[gpui_form(koruma(fluent))]` enables Koruma validation plus localized
  error rendering through `rust-i18n` (see
  [Localization](#localization-rust-i18n)).

## Layout and Section Hints

Fields can declare non-rendering layout hints that generated and prototyped
forms consume. These are **metadata-only** in v1: they describe intent, they do
not drive any GPUI rendering. Application code and prototyping generators decide
how (or whether) to render each hint.

```rust
#[derive(gpui_form::GpuiForm)]
pub struct AccountSettings {
    #[gpui_form(section = "Account", label = "Username", component(input))]
    pub username: String,

    #[gpui_form(
        label = "Enable experiments",
        description = "Toggles unreleased features",
        component(switch)
    )]
    pub enable_experimental: bool,

    #[gpui_form(placeholder = "you@example.com", width = half, component(input))]
    pub email: String,

    #[gpui_form(step = "Profile", collapsible, component(input))]
    pub display_name: String,

    #[gpui_form(step = "Profile", disabled, columns = 2, component(switch))]
    pub beta_opt_in: bool,
}
```

Supported hints (all optional):

- `section = "<str>"` — groups consecutive fields under a named section.
- `label = "<str>"` — preferred human-readable label. Defaults to the field
  name at consumption time when absent.
- `description = "<str>"` — help text / comment hint shown alongside the field.
- `placeholder = "<str>"` — placeholder text for inputs that support one.
- `width = full | half | third` — relative width hint. Accepts the bare ident
  (`width = half`) or a quoted string (`width = "half"`). This is a **hint, not
  a layout engine**: consumers may ignore it or map it onto their own grid.
- `step = "<str>"` — wizard step name. Fields without a step belong to no
  named step; declaration order is preserved (never reordered).
- `disabled` — render-disabled hint (metadata-only; consumers decide).
- `collapsible` — the containing section/step group may collapse; consumers
  typically read it from the group's first field.
- `columns = N` — grid column-count hint (`N >= 1`; `columns = 0` is a
  compile error).

Wizard steps are queryable on the exported schema (and, in inventory form, as
`GpuiFormShape::step_names()` / `fields_for_step(step)`):

```rs
let schema = AccountSettingsFormSchema::schema();
assert_eq!(schema.steps(), vec!["Profile"]); // first-appearance order
let profile_fields: Vec<&str> = schema
    .fields_for_step("Profile")
    .iter()
    .map(|f| f.name.as_str())
    .collect();
assert_eq!(profile_fields, vec!["display_name", "beta_opt_in"]);
```

Section grouping is **order-preserving**: consecutive fields with the same
`section` form one group, and fields are never reordered across the form. This
is the foundation richer layouts (columns, collapsible sections) can build on
later.

Layout hints are ignored on `#[gpui_form(skip)]` fields — skipped fields emit no
form metadata, so their hints never reach the schema. The generated form code
itself is unchanged; the hints ride along on the field metadata that
prototyping and tooling consume.

At runtime the hints are reachable through `gpui_form::schema::FieldVariant` as
a `gpui_form::schema::FieldLayout` (`with_step` / `with_disabled` /
`with_collapsible` / `with_columns` const builders included), and the width
enum is re-exported as `gpui_form::LayoutWidth` for ergonomic matching.
`FieldLayout::with_columns(0)` is a dumb schema carrier value: the derive
rejects `columns = 0` at compile time, so `0` can only arise from a manually
built schema value, never from `#[gpui_form(...)]`. The
prototyping generator groups fields by `section`, prefers `label` over the
field name, emits `description` where it already produces help text, and its
nested-group generator honours `description` / `disabled` (dimmed) /
`collapsible` (a `Collapsible` wrapper). `steps()` / `fields_for_step()` do
not reorder anything.

## Infinite Select Runtime

`component(infinite_select)` fields are backed by
`gpui_form::infinite_select::InfiniteSelectState`, which owns the root and
child `SelectState`s, exposes render-ready level snapshots, and emits a single
typed change event with the rebuilt nested value, both path forms, the
previous paths, and the changed depth.

```rs
use gpui_form::infinite_select::{InfiniteSelectEvent, InfiniteSelectState};

let location = cx.new(|cx| {
    InfiniteSelectState::new(Country::default(), window, cx)
});

cx.subscribe_in(
    &location,
    window,
    |_, _, event: &InfiniteSelectEvent<Country>, _, _| {
        let _value = event.value();
        let _path = event.path();
        let _key_path = event.key_path();
        let _previous_key_path = event.previous_key_path();
        let _changed_depth = event.changed_depth();
    },
);
```

Rendering code can stay on the runtime helper instead of combining select
handles with separate label lookups:

```rs
for field in location.read(cx).form_fields() {
    let _ = field;
}
```

The derive/runtime pair also exposes typed option labels, stable key paths, and
typed path errors:

- root option titles come from `variant_label()` instead of raw `variant_name()`
- generated runtime labels use variant-name fallbacks, and applications
  localize labels through their own `rust-i18n` locales (see
  [Localization](#localization-rust-i18n))
- `#[tuple_enum(key = "...")]` overrides persisted keys when enum names should
  stay decoupled from storage
- `selection_key_path()` / `build_from_key_path(...)` round-trip nested values
  without depending on enum ordering
- `InfiniteSelectKeyPath` supports `Display`, `FromStr`, and serde string
  round-trips for URLs and persisted config
- `build_from_path(...)`, `build_from_key_path(...)`, `set_path(...)`, and
  `set_key_path(...)` return `InfiniteSelectPathError` with the failing depth
  plus the invalid key/index segment
- `set_selected_index_at_depth(...)` / `set_selected_key_at_depth(...)` support
  incremental programmatic updates

## Validation With Koruma

`gpui-form` can mirror Koruma validation metadata into the generated value
holder so your form state and your domain model stay aligned.

```rs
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
    #[koruma(NonEmptyValidation::<_>::builder())]
    pub username: String,

    #[gpui_form(component(number_input))]
    #[koruma(RangeValidation::<_>::builder().min(18).max(120))]
    pub age: Option<u32>,
}
```

When validation is enabled:

- required-value semantics are preserved when the generated holder wraps fields
  in `Option<T>`
- builder-chain Koruma attrs are mirrored
- generated value-holder validation uses the same validator set as the source
  struct
- the holder gains path-keyed typed error access: `validate_fields()` returns
  a `<Name>FormFieldErrors` map re-keying koruma's typed per-field error
  structs by `<Name>FormPath` (see the next section)

### Typed error access (`error_for`)

Instead of hand-matching koruma output per field, select errors through the
typed path and read the failed validators' i18n keys directly:

```rs
use gpui_form::core::FormFieldErrors;

let errors = holder.validate_fields();
if let Some(field_error) = errors.error_for(&SignupFormPath::username()) {
    assert_eq!(field_error.issue_keys(), vec!["validation.required"]);
    assert_eq!(field_error.path().to_string(), "username");
}

// Declaration-ordered failing paths, generic over any koruma form:
let failing: Vec<String> = errors
    .failing_paths()
    .iter()
    .map(|path| path.to_string())
    .collect();
```

`error_for` returns `None` for valid fields and for unknown paths. Each
`<Name>FormFieldError` variant borrows that field's koruma error struct, so
koruma's own typed surface (`.all()`, `.inner()`, per-validator getters) stays
reachable through the variant payload. `issue_keys()` names the field-level
validators the derive can see; failures nested inside `#[koruma(newtype)]` or
`#[koruma(nested)]` inner types report the generic `"validation.invalid"` key
and remain readable through the typed accessors.

With `koruma(fluent)`, the generated holder also resolves validation text
through `rust-i18n`: it emits a `<FORM>_I18N_KEY_PREFIX` const, a
`<FIELD>_LABEL_KEY = "<form>.<field>_label"` const per non-skipped field, and a
`localized_validation_issue(kind)` helper backed by `validation.<kind>` keys
(`validation.required`, `validation.email`, ...). Your crate must depend on
`rust-i18n`, call `rust_i18n::i18n!` at its crate root, and own those keys —
`crates/gpui-form-derive/locales` is the reference template for the
`validation.*` strings.

### Text validation: `gpui_form::text`, email, and URL

Pure, dependency-free slug/UUID helpers live at `gpui_form::text` (also
`gpui-form-core`'s `text` module):

- `is_valid_slug(value)` — `[a-z0-9]+(-[a-z0-9]+)*` (rejects empty,
  leading/trailing `-`, `--`, uppercase, spaces, underscores, non-ASCII)
- `validate_optional_slug(Option<&str>)` / `validate_required_slug(Option<&str>)`
- `is_valid_uuid(value)` — canonical 8-4-4-4-12 hyphenated hex UUID
- `validate_optional_uuid(Option<&str>)` / `validate_required_uuid(Option<&str>)`

With the facade `koruma` feature (`gpui-form-core/koruma`), the same rules
are koruma validators. The strict validators reject empty strings; on
`Option<String>` holder fields koruma unwraps/skips `None`, and requiredness
stays with the synthetic required rule:

```toml
freeoxide-gpui-form = { version = "0.11", features = ["koruma"] }
# For EmailValidation / UrlValidation below, your crate also needs:
# koruma-collection = { version = "0.9", features = ["email", "url"] }
```

```rs
use gpui_form::GpuiForm;
use koruma_collection::format::{EmailValidation, UrlValidation};

#[derive(Clone, Debug, GpuiForm, koruma::Koruma)]
pub struct Contact {
    #[gpui_form(component(input))]
    #[koruma(gpui_form::text::SlugValidation::<_>::builder())]
    pub handle: String,

    #[gpui_form(component(input))]
    #[koruma(gpui_form::text::UuidValidation::<_>::builder())]
    pub external_id: String,

    // Canonical email/URL validators come from koruma-collection
    // (features: email / url); issue keys are validation.email / validation.url.
    #[gpui_form(component(input))]
    #[koruma(EmailValidation::<_>::builder())]
    pub email: String,

    #[gpui_form(component(input))]
    #[koruma(UrlValidation::<_>::builder())]
    pub homepage: Option<String>,
}
```

Slug/UUID failures map through the generic stem rule to `validation.slug` /
`validation.uuid` issue keys. Headless callers can skip koruma entirely and
use the pure `validate_optional_*` / `validate_required_*` helpers directly.

## Localization (rust-i18n)

Localization is backed by [`rust-i18n`](https://github.com/longbridge/rust-i18n)
major 4 (`4.2.1` in this workspace) — the same backend `gpui-kit` 0.13
components use, so widget text and form text share ONE active locale.

Locale files live under `locales/` in your crate, one YAML file per locale,
named after the locale (`locales/en.yml`, `locales/fr-FR.yml`,
`locales/zh-CN.yml`):

```yaml
# locales/en.yml
signup:
  username_label: "Username"
validation:
  required: "%{field} is required"
```

```rs
rust_i18n::i18n!("locales", fallback = "en");
```

Keys are namespaced per crate (`date_picker.select_date`,
`file_picker.browse`, `signup.username_label`, `validation.required`). `t!` is
crate-local: every crate that calls it needs its own `i18n!` line and locale
files — including apps that use `koruma(fluent)`, `#[select_item(fluent)]`, or
prototyping output. `t!` returns the key itself on a miss, so a miss fallback
compares the translation against the key.

Switch the locale for the whole process through the `gpui-form-i18n` bridge,
re-exported as `gpui_form::i18n`:

```rs
use gpui_form::i18n::{change_locale, init, localize_message, locale};
use unic_langid::LanguageIdentifier;

init(cx);
change_locale(cx, "fr-FR".parse::<LanguageIdentifier>().unwrap()).unwrap();
assert_eq!(locale(cx), "fr-FR");
assert_eq!(localize_message(cx, "file_picker.browse"), "Parcourir");
```

Built-in runtime strings (date-picker placeholder and selected-date label,
file-picker prompts and counts) ship in `gpui-form-component` locales for
`en`, `fr-FR`, and `zh-CN` and follow the same shared locale. Missed keys fall
back to a humanized form of the key ("file_picker.browse" -> "File Picker
Browse").

## Saving, Restoring, and Dirty Tracking

Enable the optional `serde` feature to make generated forms saveable/restorable
and to know whether the user edited them. The feature is additive and opt-in.

```toml
freeoxide-gpui-form = { version = "0.11", features = ["serde"] }
```

With the feature on, `#[derive(GpuiForm)]` adds `Serialize` and `Deserialize`
to the generated `...FormValueHolder`, so the holder round-trips through any
serde format. The holder always derives `PartialEq` (not `Eq`, since field
types like `number_input(as = f64)` are not `Eq`), so `FormState`'s dirty
tracking works on default features too. Separately, the facade re-exports
`gpui_form::FormState` (from `gpui-form-core`) for dirty tracking, reset, and
diffing — pure logic with no GPUI dependency.

```rs
use gpui_form::{FormState, GpuiForm};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, GpuiForm, Serialize, Deserialize, PartialEq)]
pub struct Settings {
    #[gpui_form(component(input))]
    pub username: Option<String>,

    #[gpui_form(component(number_input))]
    pub age: Option<u32>,
}

// Save: serialize the live holder.
let holder = SettingsFormValueHolder::default();
let json = serde_json::to_string(&holder).expect("serialize");

// Restore: deserialize into a fresh FormState.
let restored: SettingsFormValueHolder =
    serde_json::from_str(&json).expect("deserialize");
let mut state = FormState::new(restored);
assert!(!state.is_dirty());

// Edit, then ask whether the user changed anything.
state.current_mut().username = Some("ada".into());
assert!(state.is_dirty());

// Reset to discard edits, or sync after a save to mark clean.
state.reset_to_baseline();
assert!(!state.is_dirty());
```

Scope of this feature:

- `FormState` stores holder **data** only — not component runtime UI state such
  as open menus, scroll positions, or `InfiniteSelectState` snapshots.
- `FormState`'s own dirty/diff stays **boolean-level**: `is_dirty()` and
  `diff_against(&other)` tell you *whether* the holder changed. The
  field-level diff (which fields changed, typed patches, touched tracking)
  lives on the generated `<Name>FormState` facade below.
- A holder carrying `#[gpui_form(skip)]` fields round-trips through serde on its
  own, but cannot fully reconstruct the source struct via `into_original`, since
  skipped values are not on the holder. This mirrors the existing
  `has_skipped_fields` behavior. The generated `into_original` carries
  `#[allow(clippy::too_many_arguments, reason = "form reconstruction takes each
  skipped source field from its application owner")]`, so forms with seven or
  more skipped fields do not warn in your crate.
- Per-field/struct serde passthrough is available through
  `#[gpui_form(serde(...))]` — see the next subsection.
- No undo/redo in this feature.

`FormState` is available unconditionally from `gpui_form::FormState` (or
`gpui-form-core` directly); only the holder serde derives require the `serde`
feature.

### Serde passthrough: `#[gpui_form(serde(...))]`

With the `serde` feature on, you can pass whitelisted serde attributes through
to the **generated value holder only** — the source struct keeps its own serde
derives untouched. Writing `serde(...)` without the `serde` feature is a
compile error naming the feature (never silently dropped). `serde(...)` is
rejected on `#[gpui_form(skip)]` fields and on fields without `component(...)`.

```rs
use gpui_form::GpuiForm;

#[derive(Clone, Debug, Default, GpuiForm, serde::Serialize, serde::Deserialize)]
#[gpui_form(serde(rename_all = "camelCase", deny_unknown_fields))]
pub struct Settings {
    #[gpui_form(component(input), serde(rename = "displayName", alias = "name"))]
    pub display_name: Option<String>,

    #[gpui_form(component(input), serde(rename(serialize = "city", deserialize = "town")))]
    pub city: Option<String>,

    #[gpui_form(component(input), serde(default, skip_serializing_if = "Option::is_none"))]
    pub nickname: Option<String>,
}
```

Field keys (`#[gpui_form(serde(...))]` on a component field):

- `rename = "..."` and split `rename(serialize = "...", deserialize = "...")`
- `alias = "..."` — repeatable
- `default` / `default = "fn_path"`
- `skip`, `skip_serializing`, `skip_deserializing`
- `skip_serializing_if = "path"`
- `with = "module"`, `serialize_with = "path"`, `deserialize_with = "path"`
- `bound = "..."` (and `bound(...)`)

Struct keys (`#[gpui_form(serde(...))]` on the struct): `rename_all = "..."` and
split `rename_all(serialize = "...", deserialize = "...")`,
`deny_unknown_fields`, and `bound` (`bound = "..."` / `bound(...)`). Split
`rename_all` mirrors onto `<Name>FormPatch` exactly like split field `rename`.

Boundaries — read these before reaching for a key:

- **Holder-only scope.** Keys land verbatim on `<Name>FormValueHolder` fields /
  struct. Paths are evaluated against the **holder** field type
  (`Option<T>` when wrapped), not the source type: `default = "fn"` must
  return the holder type, and `skip_serializing_if = "Option::is_none"`
  is only correct on wrapped/optional holder fields. `getter` is not
  accepted either: serde only permits it with `remote`, which is not
  supported here, so it is rejected. `with` / `serialize_with` /
  `deserialize_with` are evaluated against the holder field type on the
  holder, and adapted onto the patch (see below), so they can name
  non-`serde` holder types while keeping the same wire format.
- **Patch mirroring and adaptation.** `<Name>FormPatch` mirrors wire
  identity — field `rename`/`alias`, field `skip`/`skip_serializing`/
  `skip_deserializing`, struct `rename_all`/`deny_unknown_fields`, and
  struct/field `bound` (a field bound mirrors when the field uses a custom
  `with` adapter or its bound mentions a form generic parameter; the derive
  also generates the deserialize bound a generic wrapped field needs). It
  keeps its own tri-state attrs `skip_serializing_if = "Option::is_none"`
  plus `default`, and a generated double-`Option` deserialize helper, so
  `Some(None)` (cleared) survives a JSON round-trip distinctly from absent
  (`None`, unchanged) and a present value. Your `with`/`*_with` functions
  are adapted rather than copied verbatim: generated patch adapters unwrap
  the outer `Option<holder_type>` slot before calling your function (and
  wrap its result on deserialize), so holder and patch share one wire
  format. Only `default` and your own `skip_serializing_if` stay
  holder-only: on the patch they would be tested against the outer
  `Option<holder_type>` slot, not your value (the patch's `default` means
  "absent = unchanged").
- **Rejected keys.** `flatten`, `transparent`, `crate`, field-level
  `rename_all`/`rename_all_fields`-style struct controls, and any other
  non-whitelisted key are compile errors explaining the holder-only boundary:
  they would change the holder shape the derive owns.

### Field-level state: `<Name>FormState`, patches, and touched tracking

Every `#[derive(GpuiForm)]` form also emits a `<Name>FormState` facade that
*composes* the standalone core primitives — `FormState<H>` for baseline/current
values and `TouchedFields` for engagement tracking — behind typed
`<Name>FormPath` accessors. The holder itself stays plain data; all state
lives on the facade.

```rs
use gpui_form::GpuiForm;

#[derive(GpuiForm)]
pub struct Settings {
    #[gpui_form(component(input))]
    pub username: String,

    #[gpui_form(component(number_input))]
    pub age: Option<u32>,
}

let mut state = SettingsFormState::new(SettingsFormValueHolder::default());
assert!(!state.is_dirty());

state.current_mut().username = Some("ada".into());
state.touch(&SettingsFormPath::username());          // from a blur/change handler

// Per-field dirty + changed fields, in declaration order.
assert!(state.is_field_dirty(&SettingsFormPath::username()));
assert_eq!(state.changed_fields(), vec![SettingsFormPath::username()]);

// Touched tracking is independent of value deltas.
assert!(state.is_touched(&SettingsFormPath::username()));
assert_eq!(state.touched_fields(), vec![SettingsFormPath::username()]);

// Typed patch: one Option<holder-field-type> slot per non-skipped field
// (Some(None) = "changed to cleared" for option-backed fields).
let patch = state.patch();
assert_eq!(patch.username, Some(Some("ada".to_string())));
assert!(patch.age.is_none());
patch.apply_to(&mut SettingsFormValueHolder::default()); // replay the diff

// Reset semantics: default reset is a fresh canvas (values + touched clear);
// the keeping-touched variant is an undo-style revert; a save via
// sync_baseline() never un-visits fields.
state.reset_to_baseline();
assert!(!state.is_dirty() && !state.is_any_touched());
```

With the derive crate's `serde` feature on, `<Name>FormPatch` also derives
`Serialize`/`Deserialize` with `skip_serializing_if = "Option::is_none"` per
field (plus mirrored wire keys, `skip*`, `bound`, and adapted `with`/`*_with`
adapters — see the serde-passthrough boundaries above), so the wire format is
the PATCH tri-state and `Some(None)` round-trips through JSON: absent =
unchanged, `null` = cleared, value = set.

The patch is also the "partial holder" workflow: filtering it by the touched
set gives a save-only-touched-fields payload without a separate generated
type (the feature-parity plan's decision D10 — the patch tri-state already
expresses cleared-vs-unchanged).

```rs
// Only send what the user actually touched AND changed.
let touched: std::collections::HashSet<String> = state
    .touched_fields()
    .iter()
    .map(|path| path.to_string())
    .collect();
let mut patch = state.patch();
if !touched.contains("username") {
    patch.username = None; // unchanged: leave the slot out of the payload
}
```

`TouchedFields` (the headless bitset the facade composes) is re-exported as
`gpui_form::TouchedFields` for non-derived holders; touched state is transient
UI-session state and is never serialized. Blur/change wiring stays
app-authored: call `state.touch(&path)` from your component event handlers.

Two per-field helpers round out the facade:

```rs
// Reset ONE field to its baseline value and clear its touched state
// (root index plus any nested/item paths under it). Unknown paths are a no-op.
// `reset_field(&path)` resets the entire root field named by path's first segment.
// (Reset to the declared `default = ...` expression is not retained — see
// docs/remaining-work-plan.md.)
state.reset_field(&SettingsFormPath::username());

// Koruma facades only: re-run whole-form validation (koruma has no per-field
// entry point; cross-field validators need siblings anyway), cache it like
// validate(), and return this field's error.
let err = state.validate_field(&SettingsFormPath::username());
```

## Submit Lifecycle and Live Validation

Koruma-gated `<Name>FormState` facades also compose a validation-outcome
cache for a live `is_valid`, and every form can opt into a headless submit
tracker through `#[gpui_form(submit)]`. No feature flag, no new
dependencies; the holder stays plain data in both cases.

### Live `is_valid` (validation-state cache)

```rs
use gpui_form::GpuiForm;

#[derive(GpuiForm, koruma::Koruma)]
pub struct Signup {
    #[gpui_form(component(input))]
    #[koruma(koruma_collection::collection::NonEmptyValidation::<_>::builder())]
    pub username: String,

    #[gpui_form(component(number_input))]
    #[koruma(koruma_collection::numeric::RangeValidation::<_>::builder().min(18).max(120))]
    pub age: Option<u32>,
}

let mut state = SignupFormState::new(SignupFormValueHolder::default());
assert!(!state.is_valid());          // fresh compute, nothing cached yet

state.validate();                    // re-run koruma, cache the outcome
assert!(state.validation().is_some());

state.current_mut().age = Some(42);  // edits invalidate the cache...
assert!(state.validation().is_none());
assert!(state.is_valid());          // ...but is_valid never lies (recomputes)

let field_error = state.error_for(&SignupFormPath::age()); // validates + caches on miss
```

Freshness is **snapshot-compare**: the cache stores the holder snapshot it
validated and a read is fresh iff `current == snapshot`. That makes it sound
under every mutation route — including the raw `state_mut()` escape hatch —
with zero invalidation discipline. The facade's own mutators
(`current_mut`, `replace_current`, both resets) invalidate up front,
`sync_baseline()` deliberately does not (validity depends only on `current`),
and `invalidate_validation()` is the manual escape. Render paths are safe:
`is_valid()` serves the cached verdict when fresh (one `PartialEq`) and
otherwise recomputes without caching.

The underlying `gpui_form::ValidationCache<H, O>` is a standalone core
primitive (like `FormState` and `TouchedFields`), usable for non-derived
holders with any outcome type. The cached method set emits only when the
holder derives koruma and the source struct is non-generic — the same gate
as the `<Name>FormFieldErrors` map it stores.

### Submit lifecycle (`#[gpui_form(submit)]`)

Add the opt-in attribute to get a per-form tracker alias over the headless
`gpui_form::SubmitTracker`:

```rs
#[derive(GpuiForm, koruma::Koruma)]
#[gpui_form(submit)]
pub struct Signup { /* fields as above */ }

let mut submission: SignupFormSubmission = gpui_form::SubmitTracker::new();

// Begin, gate, drive your save, finish — begin() FIRST, so every
// attempted submit counts (valid or not):
if submission.begin() {
    if !state.is_valid() {
        // A failed-validation attempt still counts; finish it with the
        // typed koruma error so last_error carries the field errors.
        submission.finish(state.current().validate());
    } else {
        let result = my_save(&state.current()).await;   // your code drives the future
        submission.finish(result.map(|_: Saved| ()));
        if submission.is_submit_successful() {
            state.sync_baseline();                       // the save protocol
        }
    }
}
```

- `begin()` is the re-entry guard: it returns `false` while a submit is in
  flight (double-click protection data), and only a successful `begin`
  counts an attempt (`submit_count()`). Call it before any validity gate:
  like react-hook-form's `submitCount`, every attempted submit counts,
  success or failure — pre-gating on `is_valid()` would silently freeze
  the counter on invalid forms.
- `finish(Err(e))` records `last_error()`; `finish(Ok(()))` clears it and
  flips `is_submit_successful()`. **Stale completions are ignored** — a
  `finish` arriving after `reset()` (or with no attempt in flight) changes
  nothing, so a slow submit can never write its outcome into a tracker that
  has moved on (the generation/epoch guard).
- `is_submitted()`, `can_submit()` (`!is_submitting`), `abandon()`,
  `set_error`/`clear_error` (manual server-error injection), `take_last_error()`
  (one-shot banners), and `reset()` round out the surface.
- On koruma forms the alias's error parameter is the form's typed koruma
  error (`<Name>FormValueHolder as koruma::ValidateExt>::Error`), so a
  failed validate-then-submit carries the typed field errors — re-key them
  with `<Name>FormFieldErrors::from_koruma_errors(&error)` and render
  through the same `validation.*` keys. Without koruma (and on generic
  structs) the alias uses `gpui_form::submit::BoxError`.
- Driving the submit is application code ([the derive emits no
  subscriptions](#validation-with-koruma)): wrap `begin()` → your future →
  `finish()` in `cx.spawn` or your own runtime. `SubmitAction<H>` is the
  executor-free hook contract for exactly that shape:

```rs
use gpui_form::SubmitAction;

struct SaveSignup;
impl SubmitAction<SignupFormValueHolder> for SaveSignup {
    type Output = ();
    type Error = <SignupFormValueHolder as koruma::ValidateExt>::Error;

    async fn submit(&mut self, holder: &SignupFormValueHolder)
        -> Result<(), Self::Error>
    {
        match holder.validate() { Ok(()) => save(holder).await, Err(e) => Err(e) }
    }
}
```

### Async validation contract (metadata-only attribute)

Async checks ("is this username taken?") have a headless contract,
`gpui_form::AsyncFieldValidation<H>` — an async fn in a trait, path-keyed by
`gpui_form::FieldPath`, with no executor and no `Send` bound. Implement it
once per form and return `Ok(())` for fields you do not handle:

```rs
use gpui_form::{AsyncFieldValidation, FieldPath};

struct EmailTaken;
impl AsyncFieldValidation<SignupFormValueHolder> for EmailTaken {
    type Error = &'static str;

    async fn validate_field(&self, holder: &SignupFormValueHolder, field: &FieldPath)
        -> Result<(), Self::Error>
    {
        if field.segments() != ["email"] { return Ok(()); }
        match holder.email.as_deref() {
            Some(email) if is_taken(email).await => Err("email taken"),
            _ => Ok(()),
        }
    }
}
```

Debounce, latest-wins cancellation, and merging async outcomes into the sync
error map are owned by the driving layer (GPUI glue or the app), not the
trait. The derive side is an attribute sketch in this milestone:
`#[gpui_form(validate(async_fn = my_check), component(input))]` parses and
records the validator path as field metadata (`FieldVariant::async_validator`)
— nothing executes it yet; wiring is a future phase. The `forms-demo`
example drives the contract by hand today (generation-guarded spawn per
edit).

## Typed Field Paths

Every `#[derive(GpuiForm)]` form also emits a `<Name>FormPath` type — a
strongly-typed newtype around the shared headless primitive
`gpui_form::FieldPath` — so every consumer of a form (validation, dirty
tracking, focus, analytics, schema export) can refer to fields through ONE
typed value instead of ad-hoc strings.

```rs
use gpui_form::{FieldPath, GpuiForm};

#[derive(GpuiForm)]
pub struct Settings {
    #[gpui_form(component(input))]
    pub username: String,

    #[gpui_form(component(number_input))]
    pub age: Option<u32>,

    #[gpui_form(skip)]
    pub internal_id: u32,
}

// One constructor per non-skipped field, named identically to the field.
let username = SettingsFormPath::username();
let age = SettingsFormPath::age();
assert_eq!(username.to_string(), "username");
assert_ne!(username, age);

// `Deref`/`AsRef`/`into_path` all reach the shared primitive, so any code
// that takes a `&FieldPath` (the validation/diff/schema surfaces)
// also accepts the typed newtype. Segments are the typed `PathSegment`
// enum — names plus list-item indices — since milestone M3.
fn records(path: &FieldPath) -> &[gpui_form::PathSegment] {
    path.segments()
}
assert_eq!(
    records(username.as_ref()),
    &[gpui_form::PathSegment::Name("username")]
);

// Declaration-order tables and dense index mapping feed field-level state
// (touched/dirty/errors) and generic iteration:
assert_eq!(SettingsFormPath::FIELD_NAMES, &["username", "age"]);
assert_eq!(SettingsFormPath::FIELD_COUNT, 2);
assert_eq!(SettingsFormPath::all_paths().count(), 2);
assert_eq!(username.field_index(), Some(0));
assert_eq!(SettingsFormPath::path_for_index(0).as_ref(), Some(&username));
```

Scope of this feature:

- Each flat field has one constructor named identically to the field.
  Milestone M3 (backlog #2/#3) added typed composition on top: nested fields
  get `<field>_root()` plus a consuming appender `fn <field>(self)`, list
  fields get `<field>_root()` plus `fn <field>(index: usize)` carrying a
  typed index segment, and every form gets `join` for cross-form composition
  (`SettingsFormPath::address_root().join(&AddressFormPath::city())` names
  `address.city`). Hand-built multi-segment names-only paths via
  `SettingsFormPath::new(&["a", "b"])` keep working.
- `#[gpui_form(skip)]` fields have NO constructor — they are absent from the
  holder too, and from `FIELD_NAMES`/`all_paths()`/`field_index()`.
- `field_index()` maps only single-segment root paths naming a real field
  (flat constructors and nested/list `_root()` constructors); hand-built
  multi-segment paths and list-item paths return `None` from `field_index()`
  (they have no dense index; the facade records per-item/nested touched paths
  separately — see [Nested Forms and Repeated Fields](#nested-forms-and-repeated-fields)).
- `FieldPath` is a headless primitive: no GPUI, no `serde`, no feature flag.
  It is the shared naming foundation for the field-level validation (#6) and
  field-level diff/delta reporting (#9) surfaces shipped on the
  `<Name>FormState` facade and `error_for`, and for the upcoming schema
  export (#14).

`FieldPath` and `PathSegment` are available unconditionally from
`gpui_form::{FieldPath, PathSegment}` (or `gpui-form-core` directly). The
segment representation is the typed `PathSegment` enum
(`Name(&'static str)` / `Index(usize)`) — decision [D8] of the
feature-parity plan — so list-item paths like `tags.2` are one uniform
`FieldPath`; indices are stored typed, never formatted into strings.

## Nested Forms and Repeated Fields

`component(nested)` composes another generated form, and
`component(list(item = ...))` edits a `Vec<T>`. Both store composed values in
the holder — no leaf widget is generated for them (like checkbox/switch), so
rendering the group stays application- or prototyping-authored.

### Nested forms (`component(nested)`)

The nested struct derives `GpuiForm` itself; the outer holder stores the
nested form's own generated value holder and converts through its `From`
impls. `#[koruma(nested)]` on the source field runs the nested form's
validators through the outer `validate()`:

```rust
#[derive(Clone, Debug, Default, GpuiForm, Koruma)]
pub struct Address {
    #[gpui_form(component(input))]
    #[koruma(NonEmptyValidation::<_>::builder())]
    pub city: String,

    #[gpui_form(component(input))]
    pub zip: Option<String>,
}

#[derive(Clone, Debug, Default, GpuiForm, Koruma)]
pub struct Resident {
    #[gpui_form(component(input))]
    #[koruma(NonEmptyValidation::<_>::builder())]
    pub name: String,

    #[gpui_form(component(nested))]
    #[koruma(nested)]
    pub address: Address,
}
```

Typed paths compose across the forms — the outer form names the nested root,
`join` appends the nested form's own field paths:

```rust
let city = ResidentFormPath::address_root().join(&AddressFormPath::city());
assert_eq!(city.to_string(), "address.city");

// Errors route over composed paths, and the generated recursion accessor
// re-keys into the nested form's own error map for the inner validator
// kinds:
let errors = holder.validate_fields();
let Some(city_error) = errors
    .error_for(&city)
    .map(|_| ()) // any `address...` path routes to the nested slot
else { unreachable!() };
let inner = errors.address_errors() // Option<AddressFormFieldErrors>
    .unwrap()
    .error_for(&AddressFormPath::city())
    .unwrap();
```

### Repeated fields (`component(list(item = ...))`)

Scalar lists store the plain item `Vec` (no per-item `Option`) and gain a
typed add/remove/insert/move/swap/items API on both the holder and the
`<Name>FormState` facade. `each(...)` element validators stay
element-scoped so koruma reports failures per item index:

```rust
#[derive(GpuiForm, Koruma)]
struct PostEditor {
    #[gpui_form(component(list(item = input)))]
    #[koruma(each(LenValidation::<_>::builder().min(2).max(32)))]
    tags: Vec<String>,
}

let mut holder = PostEditorFormValueHolder::default();
holder.add_tags("gpui".to_string());
holder.insert_tags(0, "gpui-form".to_string());
holder.move_tags(1, 0);
holder.swap_tags(0, 1);
holder.remove_tags(0);
let items: &[String] = holder.tags_items();
let items_mut: &mut [String] = holder.tags_items_mut(); // holder-only escape hatch
```

Out-of-bounds indices panic like `Vec` (`insert_*` on a `None` optional list
creates it; `move_*`/`swap_*`/`remove_*` on `None` are no-ops). The facade
mirrors `add_*` / `remove_*` / `insert_*` / `move_*` / `swap_*` (not
`*_items_mut`) and is the route that maintains per-item touched state (below).

List-item paths carry a typed index segment — never a formatted string:

```rust
assert_eq!(PostEditorFormPath::tags(2).to_string(), "tags.2");

let errors = holder.validate_fields();
// Some only when item 2 failed its `each(...)` validators:
let item = errors.error_for(&PostEditorFormPath::tags(2));
// Index-addressable element errors:
let element = errors.tags_element_error(2);
```

The M1 field-level state surface keys composed fields by their root paths
(`tags_root()` / `address_root()`): per-field dirty and patch slots track
the composed value as a whole.

#### `list(item = nested)`

With `item = nested`, the holder stores `Vec<ItemHolder>` (e.g.
`Vec<ContactFormValueHolder>`, or `Option<Vec<ContactFormValueHolder>>` for
an `Option<Vec<Contact>>` source) and conversions run **elementwise** through
each item's own `From` impls (module prefixes are preserved:
`sub::Contact` -> `sub::ContactFormValueHolder`):

```rust
#[derive(Clone, Debug, Default, GpuiForm, Koruma)]
pub struct Team {
    #[gpui_form(component(list(item = nested)))]
    #[koruma(nested)]
    pub contacts: Vec<Contact>,
}

let mut holder = TeamFormValueHolder::default();
holder.add_contacts(ContactFormValueHolder::default());
holder.insert_contacts(0, ContactFormValueHolder::default());
holder.move_contacts(1, 0);
holder.swap_contacts(0, 1);
let items: &[ContactFormValueHolder] = holder.contacts_items();

// Per-item nested errors (typed-index error_for routes to the item slot):
let errors = holder.validate_fields();
let item_errors = errors.contacts_item_errors(0); // Option<&ContactFormFieldErrors>
let failing: Vec<(usize, &ContactFormFieldErrors)> =
    errors.contacts_failing_items().collect();
let e = errors.error_for(&TeamFormPath::contacts(0)); // Some only if item 0 failed
```

`#[koruma(nested)]` on a list field does **not** mirror raw onto the `Vec`
(koruma has no `each(nested)`); the derive synthesises a generated
`<Name>FormNestedListValidation` validator over the whole `Vec<ItemHolder>`
(issue key `validation.invalid`, like a single nested field), strips the raw
`#[koruma(nested)]` from the Vec holder field, and populates a dedicated
per-item error slot — hence `<field>_item_errors(index)` /
`<field>_failing_items()` above. Scalar `each(...)` validators on the same
field keep working through `<field>_element_error(index)`.

#### `list(item = custom(shape = ...))`

```rust
#[gpui_form(component(list(item = custom(shape = crate::TagsShape, component = crate::TagsInput))))]
pub tags: Vec<String>,
```

Custom items keep identity `Vec<T>` storage; only shape/component and
`value_binding` (`custom_shape` / `custom_component` /
`custom_value_binding`) are recorded on the list's `FieldVariant`.
Per-field introspection hints (`display_name`, `clearable`,
`import`/`imports`, `render_hint`, `wrapper`) are rejected on list
custom items (see [Custom Components](#custom-components) for the
per-field forms). Bare `item = custom` without a call
is a compile error guiding you to `custom(shape = ...)`, and
`wraps_in_option` inside a list custom is rejected (list storage is the
`Vec` itself).

#### Per-item touched tracking + reorder

`<Name>FormState` records touched item/nested paths (`tags.2`,
`contacts.1.email`) in addition to the root bitset: `touch(&path)` /
`is_touched(&path)` accept typed-index and joined paths, `is_any_touched()`
covers both, and the resets clear both. Routing structural changes **through
the facade** remaps item paths automatically:

```rust
state.touch(&PostEditorFormPath::tags(1));
state.insert_tags(0, "x".to_string()); // item 1's touched path shifts to tags.2
state.move_tags(2, 0);                 // ...and follows the move/swap/remove
state.swap_tags(0, 1);
state.remove_tags(0);                  // the removed item's path is dropped
assert!(state.is_touched(&PostEditorFormPath::tags(0)));
```

Direct holder mutation (`current_mut().remove_tags(..)`) cannot remap touched
paths — prefer the facade list ops when touched state matters. Holder list
ops follow `Vec` semantics and panic on out-of-bounds indices:
`remove_<field>(index)`, `insert_<field>(index, v)` (valid `0..=len`), 
`move_<field>(from, to)` (`Vec::remove(from)` then `Vec::insert(to, ..)`, so
`to == len` after removal panics — move to `len - 1` for the end), and
`swap_<field>(a, b)` all require in-range indices.

### Boundaries

- `Vec<T>` only (no other collections). `Vec<Option<T>>` with
  `list(item = nested)` is rejected at derive time (a plain named struct
  item type is required).
- No per-item `Entity`s are generated for list/nested items — rows are
  app- or prototyping-authored (prototyping emits Debug/custom rows with
  Add/Remove/Move Up/Move Down). Per-item entity management and fallible
  element conversion (`ConversionError.index` population) remain design
  items in [`docs/remaining-work-plan.md`](docs/remaining-work-plan.md).
## Field Dependencies and Conditional Requiredness

Two field-level attributes describe relationships between fields. Both name a
sibling field of the same struct — a bare ident (`depends_on = country`) or the
quoted form (`required_if = "subscribe"`) — and the reference is
existence-checked at derive time, so a typo is a compile-time error rather than
a silently-dead rule. Naming the field itself is rejected the same way: a
field cannot depend on or require itself. There is no expression language: the
controlling sibling is a field, not a condition string.

### `required_if = <field>` (conditional requiredness)

`required_if` desugars to a generated koruma validator on the holder field, so
a violation is a *typed, path-addressable error* — not display-only metadata:

```rs
use gpui_form::GpuiForm;

#[derive(GpuiForm)]
pub struct Newsletter {
    #[gpui_form(component(switch))]
    pub subscribe: bool,

    #[gpui_form(component(input), required_if = subscribe)]
    pub email: Option<String>,
}

let holder = NewsletterFormValueHolder { subscribe: true, email: None };
let errors = holder.validate_fields();
let error = errors.error_for(&NewsletterFormPath::email()).unwrap();
assert_eq!(error.issue_keys(), vec!["validation.required"]);
```

Rules of the desugaring:

- The target field's holder value must be `Option<T>` (an `Option<T>` source
  field, or a component that wraps in `Option`).
- The controlling sibling holds a `bool` (required when `true`), an
  `Option<bool>` (required when `Some(true)` — an explicit off does not
  require), or any other `Option<T>` (required when set).
- A `required_if` field never also gets the synthetic unconditional
  `RequiredValidation`; the conditional rule supersedes it.
- Failures reuse the localized `validation.required` key, so existing locale
  entries render them with no new keys.
- The rule composes with mirrored `#[koruma(...)]` validators on the same
  field; each reports its own issue key.
- The pure predicate is `gpui_form::required_when` (`required_when(requires,
  present)`), re-exported from `gpui_form::core` for headless consumers.

### `depends_on = <field>` (dependency metadata)

`depends_on` records the sibling relationship as schema metadata — the
`FieldVariant` payload is the sibling's field name, the same representation a
`FieldPath` name segment carries — for conditional loading,
reset-on-parent-change, and tooling. The derive emits no event wiring ([D5]):
apps reset dependents from the parent's change handler, and the prototyping
scaffold emits a placeholder reset of the dependent's holder value.

```rs
#[gpui_form(component(select(searchable)))]
pub country: Option<Country>,

#[gpui_form(component(select), depends_on = country)]
pub state: Option<UsState>,

// App-authored reset-on-parent-change (the demo wires exactly this):
// on_country_confirm: self.form.current_mut().state = None;
//                      state_select.update(cx, |s, cx| s.set_selected_index(None, window, cx));
```

Both attributes require a `component(...)` on the same field — the schema
`FieldVariant` that records them exists only for component fields.

## Schema Export

Every `#[derive(GpuiForm)]` form also emits a `<Name>FormSchema` type whose
`schema()` accessor returns an owned, serializable description of the form —
component kinds and behaviour payloads, value and conversion types, validation
rules, layout hints, nested/list composition, and field dependencies. It is a
read-only projection of the same metadata the `inventory` feature registers
for prototyping, so the export can never drift from what the derive builds.

```rs
use gpui_form::FormSchema;
use gpui_form::GpuiForm;

#[derive(GpuiForm)]
pub struct UserProfile {
    #[gpui_form(component(input), section = "Identity")]
    pub username: String,

    #[gpui_form(component(input), required_if = subscribe)]
    pub email: Option<String>,

    #[gpui_form(component(switch))]
    pub subscribe: bool,

    #[gpui_form(component(nested))]
    pub address: Address,

    #[gpui_form(component(list(item = input)))]
    pub tags: Vec<String>,
}

let schema: FormSchema = UserProfileFormSchema::schema();

assert_eq!(schema.form, "UserProfile");
assert_eq!(
    schema.field_names().collect::<Vec<_>>(),
    vec!["username", "email", "subscribe", "address", "tags"]
);

let email = schema.field("email").unwrap();
assert_eq!(email.required_if.as_deref(), Some("subscribe"));

let address = schema.field("address").unwrap();
assert!(address.is_nested()); // composes the `Address` form

let tags = schema.field("tags").unwrap();
assert!(tags.is_list()); // item kind: input
```

The document round-trips through serde out of the box — no feature flag —
which makes it a fit for documentation generation, test fixtures, and
non-GPUI consumers that want to inspect a form's shape without running the
GPUI runtime:

```rs
let json = serde_json::to_string_pretty(&schema).unwrap();
let restored: FormSchema = serde_json::from_str(&json).unwrap();
assert_eq!(restored, schema);
```

Notes:

- Field entries carry the layout hints (`section`/`label`/`description`/
  `placeholder`/`width`/`step`/`disabled`/`collapsible`/`columns`), the
  `depends_on`/`required_if` siblings, mirrored koruma rule names,
  `default`/`from`/`into` expressions, and custom component hints.
  `FormSchema::steps()` / `fields_for_step(step)` project the wizard steps
  (see [Layout and Section Hints](#layout-and-section-hints)).
- Component payloads are spelled like the attribute syntax: a select entry
  records `searchable`/`partial`, a nested entry the nested form struct, a
  list entry its item kind, `item_struct` (nested/custom items), and
  `add_label`; `textarea` records `min_rows`/`max_rows`, `radio` records
  `horizontal`, `slider` records `min`/`max`/`step` as canonical strings,
  `date_picker` records `min`/`max`, `phone_input` records
  `country_field`/`region`, and `custom` records its introspection fields
  (next section).
- Skipped fields are absent from the export; the document flags
  `has_skipped_fields` so tooling can explain why.
- The `inventory` feature is not required: only the inventory *registration*
  is feature-gated; the export always emits. `#[gpui_form(empty)]` forms
  export an empty field list.
- `gpui_form::FormSchema` is the facade re-export; the field/component/layout
  entry types live under `gpui_form::schema::registry`.
- For human-readable output, `gpui-form-prototyping-core` ships
  `schema_markdown(&schema)`, which renders the document as a Markdown
  reference table.

## Custom Components

There are two supported custom-component workflows.

### 1. Derive directly on a state type

```rs
use gpui_form::{CustomComponentState, GpuiForm};

#[derive(Clone, Debug, CustomComponentState)]
#[gpui_form_custom(new = Self::new, component = TagsInput)]
pub struct TagsInputState;

#[derive(Clone, Debug, Default, GpuiForm)]
pub struct PostEditor {
    #[gpui_form(component(custom(state = TagsInputState, wraps_in_option = false)))]
    pub tags: Vec<String>,
}
```

### 2. Declare a reusable shape

```rs
gpui_form::custom_component_shape!(
    pub EmailInputShape,
    state = gpui_kit::component::input::InputState,
    new = gpui_kit::component::input::InputState::new,
    component = gpui_kit::component::input::Input,
);

#[derive(Clone, Debug, Default, gpui_form::GpuiForm)]
pub struct ContactForm {
    #[gpui_form(component(custom(shape = EmailInputShape)))]
    pub email: String,
}
```

Custom components can also opt into generated value synchronization by
implementing `gpui_form::custom::CustomComponentValueAdapter<T>` on the shape
and adding `value_binding` to the custom component options. The adapter remains
application-owned; `gpui-form` only calls its generic seed and event-conversion
hooks.

### Custom component introspection

`component(custom(...))` also records tooling-facing introspection metadata in
`CustomComponentBehaviour` (exported on the schema), so prototyping and docs
can render better placeholders without inventing a heavyweight trait:

```rust
#[gpui_form(component(custom(
    shape = crate::TagsShape,
    component = crate::ui::TagsInput,
    display_name = "Tags",
    clearable,
    import = "crate::ui::TagsInput",
    import = "crate::ui::tags::TagsEvent",
    render_hint = placeholder,
)))]
pub tags: Vec<String>,

#[gpui_form(component(custom(
    shape = crate::TagsShape,
    wrapper = crate::ui::Framed,
)))]
pub framed_tags: Vec<String>,
```

- `display_name = "..."` — human-readable component name for placeholders/docs
  (distinct from the field's `label` layout hint).
- `clearable` (bare) or `clearable = true/false` — a clear action may be
  offered; with `value_binding` prototyping keeps the existing `Clear` arm.
- `import = "..."` — repeatable; extra `use` paths the generated scaffold may
  need (recorded as `suggested_imports`).
- `render_hint = default | component_new | placeholder | wrapper` — how
  prototyping renders: `default` (component-new when a component path is
  known, else placeholder), `component_new`, `placeholder`, or `wrapper`.
  Bare ident or quoted string both parse.
- `wrapper = <path>` — app-owned wrapper type; implies
  `render_hint = wrapper` when no explicit hint is set. `render_hint = wrapper`
  without a `wrapper = ...`, or a wrapper combined with an incompatible
  explicit hint, is a compile error.

Shapes can also declare the first two facts once on the trait itself:
`CustomComponentShape` carries defaulted consts
`const DISPLAY_NAME: Option<&'static str> = None` and
`const CLEARABLE: bool = false` next to `COMPONENT_PATH`. When a field
omits `display_name` / `clearable`, schema/codegen falls back to the
shape's `DISPLAY_NAME` / `CLEARABLE` consts automatically
(`<<Shape> as CustomComponentShape>::DISPLAY_NAME` / `::CLEARABLE` flows
into `CustomComponentBehaviour`); explicit per-field values always win.
Tooling that reads the trait directly sees the same defaults.

Runtime helpers are available from both:

- `gpui_form::runtime`
- legacy compatibility re-exports such as `gpui_form::custom`,
  `gpui_form::date_picker`, `gpui_form::file_picker`,
  `gpui_form::infinite_select`, and
  `gpui_form::numeric`

## File Picker Runtime

For generated native path selection, use `#[gpui_form(component(file_picker))]`
on a `PathBuf` field or combine it with `type`, `from`, and `into` when the
model stores something derived from a path.

For manual native path selection, use `gpui_form::file_picker` or
`gpui_form::runtime::file_picker`. The runtime uses GPUI's
`PathPromptOptions` from the pinned GPUI dependency and renders the control
with `gpui-kit` buttons, icons, sizing, and theme tokens.
Built-in placeholder, prompt, browse-label, dropped-dialog, and selected-count
text resolve through `rust-i18n` and ship for `en`, `fr-FR`, and `zh-CN`; they
follow the shared locale managed through `gpui_form::i18n`. Explicit builder
values such as `placeholder(...)`, `prompt(...)`, and `browse_label(...)` remain
caller-provided text.

```rs
use gpui_form::file_picker::{FilePicker, FilePickerEvent, FilePickerState};

let picker = cx.new(|cx| FilePickerState::new(window, cx));

cx.subscribe_in(&picker, window, |_, _, event: &FilePickerEvent, _, _| {
    if let FilePickerEvent::Change(paths) = event {
        let _paths = paths;
    }
});

FilePicker::new(&picker)
    .placeholder("Choose a file")
    .prompt("Choose a file")
    .cleanable(true);
```

## Date Conversion

`date_picker` fields can edit a different form-side type than the original model
field by combining `type`, `from`, and `into`:

```rs
#[derive(Clone, Debug, gpui_form::GpuiForm)]
pub struct User {
    #[gpui_form(
        type = chrono::NaiveDate,
        from = to_form_date,
        into = to_model_timestamp,
        component(date_picker)
    )]
    pub birth_date: Option<Timestamp>,
}
```

This pattern is useful when the model stores a domain-specific timestamp type
but the UI should edit a calendar date.
The built-in empty placeholder and selected-date label resolve through
`rust-i18n` and follow the shared locale managed through `gpui_form::i18n`;
pass `DatePicker::placeholder(...)` for custom copy. The
selected-date label and calendar popover use ICU4X for localized month names,
weekday headers, day/year labels, and locale-specific week starts. Manual
runtime code can use `DateRangePicker` and `DateRangePickerState` for range
selection; generated `component(date_picker)` fields remain single-date fields.

Both picker states accept optional selectable bounds: days outside
`min_date`/`max_date` render disabled and reject clicks, while the selected
value is unconstrained. Generated `component(date_picker)` fields now wire
those bounds too:

```rust
#[gpui_form(component(date_picker(min = "2026-01-01", max = "2026-12-31")))]
pub start: Option<chrono::NaiveDate>,

#[gpui_form(component(date_picker(min = earliest_allowed(), max = jiff::civil::date(2026, 12, 31))))]
pub end: Option<chrono::NaiveDate>,
```

ISO literals (`"YYYY-MM-DD"`, strictly validated including leap years;
`min > max` with both literals is a compile error) emit
`.min_date(::gpui_form::runtime::date_picker::civil_date(y, m, d))` /
`.max_date(...)`; any other expression is passed through to
`.min_date(<expr>)` / `.max_date(<expr>)`, so it must evaluate to a
`jiff::civil::Date` (the builders also accept `Option<Date>` via `Into`).
The bounds are recorded in the schema as `DatePickerBehaviour { min, max }`
(canonical strings). At runtime the consuming builders keep their 0.11.0
names — `DatePickerState::min_date(..)` / `max_date(..)` (likewise
`DateRangePickerState`) — with `min_date_bound()` / `max_date_bound()`
getters and `set_min_date(date, cx)` / `set_max_date(date, cx)` setters that
update the stored bound, sync it into the calendar popover state (expanding
the year-picker range so bound years are reachable and invalidating a
pending range start that falls outside the new bounds), and notify.

```rs
use gpui_form::date_picker::{DatePickerState, DateRangePickerState};

let picker = cx.new(|cx| {
    DatePickerState::new(window, cx)
        .min_date(jiff::civil::date(2026, 1, 1))
        .max_date(jiff::civil::date(2026, 12, 31))
});

let range = cx.new(|cx| {
    DateRangePickerState::new(window, cx).max_date(jiff::civil::date(2026, 12, 31))
});
```

## Prototyping

Enable the `inventory` feature when you want to generate scaffolding from
registered `GpuiFormShape` metadata:

```rs
use gpui_form::schema::registry::{GpuiFormShape, inventory};
use gpui_form_prototyping_core::FormShapeAdapter;

for shape in inventory::iter::<GpuiFormShape>() {
    let parts = FormShapeAdapter::new(shape)
        .parts()
        .expect("shape metadata should be valid");

    let _imports = parts.imports;
}
```

See [`examples/prototyping`](examples/prototyping) for a complete generator
that reads shape inventory, clears stale generated form modules, and writes
scaffolded GPUI form files. The form titles generated by that example
use the GPUI app context so they follow the active locale.

## Examples

[`examples/README.md`](examples/README.md) is the canonical index for runnable
workspace examples.

- `cargo run -p prototyping`: generate scaffolded GPUI form files from shape
  inventory

# gpui-form-core

UI-neutral helpers for `gpui-form`, with no `gpui` or `gpui-kit` dependency.

This README describes `master`. The Unreleased section of the [changelog](https://github.com/freeoxide/gpui-form/blob/master/CHANGELOG.md) lists what 0.11 does not have.

## What It Provides

- Numeric text-entry checks in `numeric`: [Components](https://gpui-form.freeoxide.com/docs/components/).
- Phone validation in `phone` and the `PhoneCountry` trait: [Phone input](https://gpui-form.freeoxide.com/docs/phone-input/).
- Slug and UUID checks in `text`, and `required_when`: [Validation](https://gpui-form.freeoxide.com/docs/validation/) and [Field dependencies](https://gpui-form.freeoxide.com/docs/dependencies/).
- `FormState` for dirty tracking and reset: [Save and restore](https://gpui-form.freeoxide.com/docs/persistence/).
- `TouchedFields` for touched tracking: [Form state](https://gpui-form.freeoxide.com/docs/form-state/).
- `FieldPath` and `PathSegment` for typed field names: [Typed field paths](https://gpui-form.freeoxide.com/docs/field-paths/).
- `FormFieldErrors`, the trait behind generated error maps: [Validation](https://gpui-form.freeoxide.com/docs/validation/).
- `ValidationCache`, `SubmitTracker`, `SubmitAction`, and `AsyncFieldValidation`: [Submit lifecycle](https://gpui-form.freeoxide.com/docs/submit/).

## Who Should Depend on It

Depend on it directly when you want these helpers without the GPUI runtime. The `gpui-form` facade re-exports them.

## Installation

Until the next release, depend on `master` from git. The crates.io release, 0.11.0, does not resolve in a new project, because it needs koruma 0.9, which is yanked. See [Installation](https://gpui-form.freeoxide.com/docs/installation/#tracking-master).

```toml
[dependencies]
freeoxide-gpui-form-core = { git = "https://github.com/freeoxide/gpui-form" }
```

The library imports as `gpui_form_core`.

## Example

```rust
use gpui_form_core::FormState;

let mut state = FormState::new(String::from("ada"));
assert!(!state.is_dirty());

state.current_mut().push('!');
assert!(state.is_dirty());

state.reset_to_baseline();
assert!(!state.is_dirty());
```

## Feature Flags

- `phone`: parser-backed phone validation.
- `koruma` (`master` only): the `SlugValidation` and `UuidValidation` validators.

## Documentation

- [All documentation](https://gpui-form.freeoxide.com/docs/introduction/)
- [Architecture](https://github.com/freeoxide/gpui-form/blob/master/crates/gpui-form-core/docs/ARCHITECTURE.md)

## Most Users Should Use Instead

- [`gpui-form`](https://github.com/freeoxide/gpui-form/blob/master/crates/gpui-form/README.md) for application development

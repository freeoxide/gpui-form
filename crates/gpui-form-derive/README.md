# gpui-form-derive

The procedural macros behind `gpui-form`.

This README describes `master`. The Unreleased section of the [changelog](https://github.com/freeoxide/gpui-form/blob/master/CHANGELOG.md) lists what 0.11 does not have.

## What It Provides

- `#[derive(GpuiForm)]`: [Component reference](https://gpui-form.freeoxide.com/docs/components/).
- `#[derive(SelectItem)]`: [Localization](https://gpui-form.freeoxide.com/docs/localization/) covers its option titles.
- `#[derive(CustomComponentState)]`: [Custom components](https://gpui-form.freeoxide.com/docs/custom-components/).

`#[derive(InfiniteSelect)]` is in [`gpui-form-component-derive`](https://github.com/freeoxide/gpui-form/blob/master/crates/gpui-form-component-derive/README.md).

## Who Should Depend on It

Almost nobody needs to depend on it directly: the `gpui-form` facade re-exports all three derives. The code from `GpuiForm` and `CustomComponentState` names `gpui_form`, so a crate that uses them needs the facade anyway. `SelectItem` works without it.

## Installation

Until the next release, depend on `master` from git. The crates.io release, 0.11.0, does not resolve in a new project, because it needs koruma 0.9, which is yanked. See [Installation](https://gpui-form.freeoxide.com/docs/installation/#tracking-master).

For `SelectItem` alone:

```toml
[dependencies]
gpui = "0.3.0"
gpui-kit = "1.0.0"
freeoxide-gpui-form-derive = { git = "https://github.com/freeoxide/gpui-form" }
strum = { version = "0.28", features = ["derive"] }
```

## Example

```rust
use gpui_form_derive::SelectItem;
use strum::Display;

#[derive(Clone, Debug, Display, SelectItem)]
pub enum Country {
    UnitedStates,
    France,
}
```

## Feature Flags

- `inventory`: registers `GpuiFormShape` metadata for each form. See [Prototyping](https://gpui-form.freeoxide.com/docs/prototyping/).
- `serde`: `Serialize` and `Deserialize` on generated value holders. See [Save and restore](https://gpui-form.freeoxide.com/docs/persistence/).

## Documentation

- [Component reference](https://gpui-form.freeoxide.com/docs/components/)
- [All documentation](https://gpui-form.freeoxide.com/docs/introduction/)
- [Architecture](https://github.com/freeoxide/gpui-form/blob/master/crates/gpui-form-derive/docs/ARCHITECTURE.md)

## Most Users Should Use Instead

- [`gpui-form`](https://github.com/freeoxide/gpui-form/blob/master/crates/gpui-form/README.md), which has the same derives and feature flags

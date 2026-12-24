---
title: Introduction
lede: "gpui-form turns one annotated Rust struct into typed GPUI form state, field components, and typed field paths."
group: "Getting started"
order: 1
---

gpui-form is a form-generation crate for `gpui` and [gpui-kit](https://github.com/longbridge/gpui-kit). Put `#[derive(GpuiForm)]` on a plain Rust struct, and the derive generates the typed state, components, and paths the form needs.

## What it generates

```rust title="One struct"
#[derive(Clone, Debug, Default, GpuiForm)]
pub struct UserProfile {
    #[gpui_form(component(input))]
    pub username: Option<String>,

    #[gpui_form(component(number_input))]
    pub age: Option<u32>,
}
```

`#[derive(GpuiForm)]` reads this struct and generates these types:

| Type                         | Purpose                                                                                      |
| ---------------------------- | -------------------------------------------------------------------------------------------- |
| `UserProfileFormFields`      | Entity handles for the GPUI component state of each field.                                   |
| `UserProfileFormComponents`  | Constructors that build those component states.                                              |
| `UserProfileFormValueHolder` | Typed editing values and defaults, with validation and conversion back into `UserProfile`.   |
| `UserProfileFormState`       | Wraps the value holder with touched tracking, validation, and reads of the current value.    |
| `UserProfileFormPath`        | Typed field paths shared by validation, dirty tracking, focus, analytics, and schema export. |

## When to use it

Use gpui-form when a GPUI window edits a model struct and you want:

- Field types, defaults, and component constructors that follow the struct, not hand-written widget code.
- One typed path per field for validation, dirty tracking, focus, and schema export, instead of strings.
- A form type that differs from the model type, using the `type`, `from`, and `into` attributes.

## Crates

Most users depend only on the facade crate, `freeoxide-gpui-form`. Its library name is `gpui_form`, so code imports with `use gpui_form::...`. The [Crate map](/docs/crates/) lists the other packages.

## Repository

[freeoxide/gpui-form](https://github.com/freeoxide/gpui-form) is the canonical repository for this project. It is separate from the original [stayhydated/gpui-form](https://github.com/stayhydated/gpui-form), whose history diverged in August 2026. Report issues and send contributions to this repository, on `master`.

## Where to go next

- [Installation](/docs/installation/) covers the crates.io release, tracking `master`, feature flags, and the minimum Rust version.
- [Quick start](/docs/quick-start/) annotates a struct and uses the generated types in a GPUI view.
- [Component reference](/docs/components/) lists every `component(...)` form.
- [Examples](/docs/examples/) points to the runnable demo and the example crates.

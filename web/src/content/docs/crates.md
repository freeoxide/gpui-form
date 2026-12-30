---
title: "Crate map"
lede: "The workspace has nine library crates. Most applications only need freeoxide-gpui-form, the facade that re-exports the derive macros and the core crates."
group: "Tooling"
order: 21
---

`freeoxide-gpui-form` is the facade and default entry point. It re-exports the derive macros and the `core`, `runtime`, and `schema` crates under the `gpui_form` name. Depend on the other crates only to use one layer directly.

Packages on crates.io use the `freeoxide-` prefix. The import name drops it and uses underscores, so `freeoxide-gpui-form-core` is `gpui_form_core` in `use` statements. Each package below links to its README.

## Choosing a crate

- For application forms, use `freeoxide-gpui-form` with the features you need. See [Installation](/docs/installation/).
- For only the metadata types, such as tooling that reads a form's schema, use `freeoxide-gpui-form-schema`.
- For scaffold generation from inventory data, use `freeoxide-gpui-form-prototyping-core` together with the `inventory` feature.
- For the runtime components without the facade, use `freeoxide-gpui-form-component`. Pair it with `freeoxide-gpui-form-component-derive` if you need the `InfiniteSelect` derive.

## The facade

- [freeoxide-gpui-form](https://github.com/freeoxide/gpui-form/blob/master/crates/gpui-form/README.md) is for application developers. It keeps compatibility re-exports such as `custom`, `date_picker`, and `infinite_select`, and it holds the feature flags.

## Proc macros

- [freeoxide-gpui-form-derive](https://github.com/freeoxide/gpui-form/blob/master/crates/gpui-form-derive/README.md) has `#[derive(GpuiForm)]`, `#[derive(SelectItem)]`, and `#[derive(CustomComponentState)]`. The code that `GpuiForm` and `CustomComponentState` generate names `gpui_form`, so use them through the facade.
- [freeoxide-gpui-form-component-derive](https://github.com/freeoxide/gpui-form/blob/master/crates/gpui-form-component-derive/README.md) has `#[derive(InfiniteSelect)]` for cascading enum selects.

## Runtime and state

- [freeoxide-gpui-form-component](https://github.com/freeoxide/gpui-form/blob/master/crates/gpui-form-component/README.md) has the GPUI runtime helpers `infinite_select`, `date_picker`, `file_picker`, `custom`, and `i18n`. Most users reach it as `gpui_form::runtime`.
- [freeoxide-gpui-form-core](https://github.com/freeoxide/gpui-form/blob/master/crates/gpui-form-core/README.md) has UI-neutral helpers: numeric validation, phone validation behind a feature, form state, and touched tracking.
- [freeoxide-gpui-form-i18n](https://github.com/freeoxide/gpui-form/blob/master/crates/gpui-form-i18n/README.md) is the `rust-i18n` bridge: `init`, `change_locale`, `localize_message`, and the shared locale global. Most users reach it as `gpui_form::i18n`. See [Localization](/docs/localization/).

> [!NOTE] On master, not in 0.11
> The `text` module, with slug and UUID helpers, ships in the next release. Track master to use it today.

## Schema and code generation

- [freeoxide-gpui-form-schema](https://github.com/freeoxide/gpui-form/blob/master/crates/gpui-form-schema/README.md) is for tooling authors. It has the schema and inventory metadata: `GpuiFormShape`, `FieldVariant`, `FormSchema`, and the component behaviour types.
- [freeoxide-gpui-form-prototyping-core](https://github.com/freeoxide/gpui-form/blob/master/crates/gpui-form-prototyping-core/README.md) generates GPUI form scaffolding from the `GpuiFormShape` inventory. See [Prototyping](/docs/prototyping/).
- [freeoxide-gpui-form-codegen](https://github.com/freeoxide/gpui-form/blob/master/crates/gpui-form-codegen/README.md) is for maintainers. It holds the parse-time component parsing and token generation that `freeoxide-gpui-form-derive` uses.

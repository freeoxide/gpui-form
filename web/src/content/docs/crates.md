---
title: "Crate map"
lede: "The workspace has nine library crates. Most applications only need freeoxide-gpui-form, the facade that re-exports the derive macros and the core crates."
group: "Tooling"
order: 21
---

`freeoxide-gpui-form` is the facade and default entry point. It re-exports the derive macros and the `core`, `runtime`, and `schema` crates under the `gpui_form` name. Depend on the other crates only to use one layer directly.

Packages on crates.io use the `freeoxide-` prefix. Use the import name from the table in `use` statements.

| Package                                | Import as                    | Who it is for                                      | What it does                                                                                                                                                                             |
| -------------------------------------- | ---------------------------- | -------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `freeoxide-gpui-form`                  | `gpui_form`                  | Application developers.                            | Facade. Re-exports the derive macros, `core`, `runtime`, and `schema`. Keeps compatibility re-exports such as `custom`, `date_picker`, and `infinite_select`. Home of the feature flags. |
| `freeoxide-gpui-form-derive`           | `gpui_form_derive`           | Users who want the proc macros without the facade. | Proc macros: `#[derive(GpuiForm)]`, `#[derive(SelectItem)]`, and `#[derive(CustomComponentState)]`.                                                                                      |
| `freeoxide-gpui-form-component-derive` | `gpui_form_component_derive` | Direct users of this layer.                        | Proc macro `#[derive(InfiniteSelect)]` for cascading enum selects.                                                                                                                       |
| `freeoxide-gpui-form-component`        | `gpui_form_component`        | Most users reach it as `gpui_form::runtime`.       | GPUI runtime helpers: `infinite_select`, `date_picker`, `file_picker`, `custom`, and `i18n`.                                                                                             |
| `freeoxide-gpui-form-core`             | `gpui_form_core`             | Direct users of this layer.                        | UI-neutral helpers: numeric validation, phone validation behind a feature, form state, and touched tracking.                                                                             |
| `freeoxide-gpui-form-schema`           | `gpui_form_schema`           | Tooling authors.                                   | Schema and inventory metadata: `GpuiFormShape`, `FieldVariant`, `FormSchema`, and the component behaviour types.                                                                         |
| `freeoxide-gpui-form-prototyping-core` | `gpui_form_prototyping_core` | Direct users of this layer.                        | Generates GPUI form scaffolding from the `GpuiFormShape` inventory. See [Prototyping](/docs/prototyping/).                                                                               |
| `freeoxide-gpui-form-i18n`             | `gpui_form_i18n`             | Most users reach it as `gpui_form::i18n`.          | `rust-i18n` bridge: `init`, `change_locale`, `localize_message`, and the shared locale global. See [Localization](/docs/localization/).                                                  |
| `freeoxide-gpui-form-codegen`          | `gpui_form_codegen`          | Maintainers only.                                  | Parse-time component parsing and token generation used by `freeoxide-gpui-form-derive`. Not an application entry point.                                                                  |

> [!NOTE] On master, not in 0.11
> The `text` module, with slug and UUID helpers, ships in the next release. Track master to use it today.

## Choosing a crate

- For application forms, use `freeoxide-gpui-form` with the features you need. See [Installation](/docs/installation/).
- For only the metadata types, such as tooling that reads a form's schema, use `freeoxide-gpui-form-schema`.
- For scaffold generation from inventory data, use `freeoxide-gpui-form-prototyping-core` together with the `inventory` feature.
- For the runtime components without the facade, use `freeoxide-gpui-form-component`. Pair it with `freeoxide-gpui-form-component-derive` if you need the `InfiniteSelect` derive.

## Crate READMEs

Each crate has a README on GitHub:

- [freeoxide-gpui-form](https://github.com/freeoxide/gpui-form/blob/master/crates/gpui-form/README.md)
- [freeoxide-gpui-form-derive](https://github.com/freeoxide/gpui-form/blob/master/crates/gpui-form-derive/README.md)
- [freeoxide-gpui-form-component-derive](https://github.com/freeoxide/gpui-form/blob/master/crates/gpui-form-component-derive/README.md)
- [freeoxide-gpui-form-component](https://github.com/freeoxide/gpui-form/blob/master/crates/gpui-form-component/README.md)
- [freeoxide-gpui-form-core](https://github.com/freeoxide/gpui-form/blob/master/crates/gpui-form-core/README.md)
- [freeoxide-gpui-form-schema](https://github.com/freeoxide/gpui-form/blob/master/crates/gpui-form-schema/README.md)
- [freeoxide-gpui-form-prototyping-core](https://github.com/freeoxide/gpui-form/blob/master/crates/gpui-form-prototyping-core/README.md)
- [freeoxide-gpui-form-i18n](https://github.com/freeoxide/gpui-form/blob/master/crates/gpui-form-i18n/README.md)
- [freeoxide-gpui-form-codegen](https://github.com/freeoxide/gpui-form/blob/master/crates/gpui-form-codegen/README.md)

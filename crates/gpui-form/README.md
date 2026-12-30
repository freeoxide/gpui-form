# gpui-form

`gpui-form` is the facade crate of a type-safe form-generation ecosystem for
`gpui` and [`gpui-kit`](https://github.com/longbridge/gpui-kit), centered on
`#[derive(GpuiForm)]`. It re-exports the derive macros plus `core`, `runtime`,
and `schema`, and keeps compatibility re-exports such as `custom`,
`date_picker`, `file_picker`, `infinite_select`, and `numeric`.

The package publishes as `freeoxide-gpui-form`, and the lib target is named
`gpui_form`, so code imports it with `use gpui_form::...`.

## Compatibility

| `freeoxide-gpui-form` | `gpui-kit` | `gpui` |
| :------------------- | :--------- | :-------------------- |
| `0.11` (crates.io)   | `0.8.1`    | `0.3.9` (`gpui-pre`)  |
| `master` (git)       | `1.0.0`    | `0.3.0`             |

## Installation

Until the next release, depend on `master` from git. The crates.io release, 0.11.0, does not resolve in a new project, because it needs koruma 0.9, which is yanked. See [Installation](https://gpui-form.freeoxide.com/docs/installation/#tracking-master).

```toml
[dependencies]
gpui = "0.3.0"
gpui-kit = "1.0.0"
freeoxide-gpui-form = { git = "https://github.com/freeoxide/gpui-form" }
```

## Feature Flags

- `derive` (default): the `GpuiForm`, `SelectItem`, `CustomComponentState`, and `InfiniteSelect` proc macros.
- `inventory`: register `GpuiFormShape` metadata for prototyping and code generation.
- `phone`: parser-backed phone-number validation helpers (`gpui_form::phone`).
- `koruma` (`master` only): `gpui_form::text::{SlugValidation, UuidValidation}` validators.
- `serde`: `Serialize`/`Deserialize` on generated value holders, for persistence.

## Documentation

- [Quick start](https://gpui-form.freeoxide.com/docs/quick-start/)
- [Installation](https://gpui-form.freeoxide.com/docs/installation/)
- [Component reference](https://gpui-form.freeoxide.com/docs/components/)
- [All documentation](https://gpui-form.freeoxide.com/docs/introduction/)
- [Runnable examples](https://github.com/freeoxide/gpui-form/blob/master/examples/README.md)
- Agent-oriented usage guidance: [`use-gpui-form`](https://github.com/freeoxide/gpui-form/blob/master/.agents/skills/use-gpui-form/SKILL.md)

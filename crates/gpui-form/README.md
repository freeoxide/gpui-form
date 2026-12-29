# gpui-form

`gpui-form` is the facade crate of a type-safe form-generation ecosystem for
`gpui` and [`gpui-kit`](https://github.com/longbridge/gpui-kit), centered on
`#[derive(GpuiForm)]`. It re-exports the derive macros plus `core`, `runtime`,
and `schema`, and keeps compatibility re-exports such as `custom`,
`date_picker`, `file_picker`, `infinite_select`, and `numeric`.

The package publishes as `freeoxide-gpui-form`; the lib target keeps its
historical name (`gpui_form`), so `use gpui_form::...` code compiles
unchanged.

## Compatibility

| `freeoxide-gpui-form` | `gpui-kit` | `gpui` |
| :------------------- | :--------- | :-------------------- |
| `0.11` (crates.io)   | `0.8.1`    | `0.3.9` (`gpui-pre`)  |
| `master` (git)       | `1.0.0`    | `0.3.0`             |

## Installation

```toml
[dependencies]
gpui = { package = "gpui-pre", version = "0.3.9" }
gpui-kit = "0.8.1"
# master (git) instead pairs with:
# gpui = "0.3.0"
# gpui-kit = "1.0.0"
freeoxide-gpui-form = "0.11"
```

## Feature Flags

- `derive` (default): the `GpuiForm`, `SelectItem`, `CustomComponentState`, and `InfiniteSelect` proc macros.
- `inventory`: register `GpuiFormShape` metadata for prototyping and code generation.
- `phone`: parser-backed phone-number validation helpers (`gpui_form::phone`).
- `koruma` (`master` only): `gpui_form::text::{SlugValidation, UuidValidation}` validators.
- `serde`: `Serialize`/`Deserialize` on generated value holders, for persistence and dirty tracking.

## Documentation

- [Quick start](https://gpui-form.freeoxide.com/docs/quick-start/)
- [Installation](https://gpui-form.freeoxide.com/docs/installation/)
- [Component reference](https://gpui-form.freeoxide.com/docs/components/)
- [All documentation](https://gpui-form.freeoxide.com/docs/introduction/)
- [Runnable examples](https://github.com/freeoxide/gpui-form/blob/master/examples/README.md)
- Agent-oriented usage guidance: [`use-gpui-form`](https://github.com/freeoxide/gpui-form/blob/master/.agents/skills/use-gpui-form/SKILL.md)

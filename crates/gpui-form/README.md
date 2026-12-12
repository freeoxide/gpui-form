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
| `master` (git)       | `0.13.0`   | `0.3.16` (`gpui-pre`) |

## Installation

```toml
[dependencies]
gpui = { package = "gpui-pre", version = "0.3.9" }
gpui-kit = "0.8.1"
# master (git) instead pairs with:
# gpui = { package = "gpui-pre", version = "0.3.16" }
# gpui-kit = "0.13.0"
freeoxide-gpui-form = "0.11"
```

## Feature Flags

- `derive` (default): the `GpuiForm`, `SelectItem`, and `CustomComponentState` proc macros.
- `inventory`: register `GpuiFormShape` metadata for prototyping and code generation.
- `phone`: parser-backed phone-number validation helpers (`gpui_form::phone`).
- `koruma`: `gpui_form::text::{SlugValidation, UuidValidation}` validators.
- `serde`: `Serialize`/`Deserialize` on generated value holders, for persistence and dirty tracking.

## Documentation

Full documentation — quick start, component syntax, phone and Koruma
validation, localization, form-state persistence, runtime helpers, custom
components, prototyping — lives in the repository
[root `README.md`](../../README.md). Agent-oriented usage guidance is hosted at
[`.agents/skills/use-gpui-form`](../../.agents/skills/use-gpui-form/SKILL.md)
(API map: [`references/api-map.md`](../../.agents/skills/use-gpui-form/references/api-map.md)).
Runnable examples are indexed in [`examples/README.md`](../../examples/README.md).

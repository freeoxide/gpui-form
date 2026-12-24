---
title: "Examples"
lede: "Run the workspace examples with cargo. Each one covers part of the derive surface, the prototyping generator, or the demo app."
group: "Tooling"
order: 20
---

The workspace has three example crates under `examples/`, run from the repository root. None is published.

## Run an example

```bash title="Terminal"
cargo run -p forms-demo
cargo run -p prototyping
cargo test -p some-lib
```

| Crate         | Kind                                   | Command                    |
| ------------- | -------------------------------------- | -------------------------- |
| `some-lib`    | Library with derive examples and tests | `cargo test -p some-lib`   |
| `prototyping` | Generator binary                       | `cargo run -p prototyping` |
| `forms-demo`  | GPUI demo app                          | `cargo run -p forms-demo`  |

## some-lib

Source structs and enums that show the derive surface. It has no binary. Its types are used by the other examples and the tests.

- Basic input, number input, checkbox, switch, and select fields.
- Searchable select, date-picker conversion, and skipped-field workflows.
- A three-level nested `InfiniteSelect` enum hierarchy (country, state or province, city).
- A nested form (`component(nested)` `Address` composed into `PostEditor`) and a repeated scalar field (`component(list(item = input))` tags with `each(...)` element validators).
- Field dependencies. `User.state` uses `depends_on = country`, and `User.email` is required when `subscribe_newsletter` is set, through `required_if`.
- Koruma validation wiring and newtype-backed numeric validation.
- `cfg_attr`-gated derive usage, empty forms, and date conversion.

Source: [examples/some-lib](https://github.com/freeoxide/gpui-form/blob/master/examples/some-lib).

## prototyping

A generator that walks the `GpuiFormShape` inventory and writes scaffolded GPUI form files into `examples/prototyping/output`. Generated form titles use the example's active locale. See [Prototyping](/docs/prototyping/) for the API.

```bash title="Terminal"
cargo run -p prototyping
```

Source: [examples/prototyping](https://github.com/freeoxide/gpui-form/blob/master/examples/prototyping).

## forms-demo

A standalone GPUI app on the current stack. It has one signup form covering the common edge cases, plus standalone runtime components.

- A required text input, and an optional email field whose validators run only when a value is present.
- A number input with range validation.
- Searchable and plain selects over `SelectItem` enums.
- Checkbox and switch fields.
- A newtype-backed field with inner koruma validation (`#[koruma(newtype)]`). Its `Inner` error maps to a localized key.
- A form-bound date picker, and a standalone date picker with `date_picker(min = "1900-01-01")`.
- A `#[gpui_form(skip)]` field that is absent from the holder and from the typed paths.
- A file picker in multiple mode, with pluralized count text.
- Field state through the generated `SignupFormState` facade. Inputs track touched fields, the footer lists changed fields, and `error_for` returns per-field errors.
- A submit lifecycle. The `submit` option on the form enables a `SignupFormSubmission` tracker. The demo calls `begin()`, runs a spawned submit action with simulated latency, then calls `finish()`. Failed submits show localized banners.
- A simulated async availability check on the email field, with a guard against stale completions.
- A nested `Address` form and a tags list with add and remove buttons.
- Field dependencies. Changing `country` resets the `state` select. The email field is required when the newsletter checkbox is set.
- A schema toggle that prints `SignupFormSchema::schema()`.
- Live EN, FR, and 中文 locale switching through the `gpui-form-i18n` bridge.

> [!NOTE] On master, not in 0.11
> The `date_picker(min = ...)` bound used by the demo ships in the next release. Track master to use it today.

```bash title="Terminal"
cargo run -p forms-demo
```

Source: [examples/forms-demo](https://github.com/freeoxide/gpui-form/blob/master/examples/forms-demo).

## Localization

Each example crate has its own `locales/{en,fr-FR,zh-CN}.yml` files and calls `rust_i18n::i18n!("locales", fallback = "en")` at its crate root. Keys stay local to each crate.

The example apps switch locale through the `gpui-form-i18n` helpers `init` and `change_locale`. See [Localization](/docs/localization/).

## Related

- [Prototyping](/docs/prototyping/)
- [Crate map](/docs/crates/)

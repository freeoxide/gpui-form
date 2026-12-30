<p align="center">
  <a href="https://gpui-form.freeoxide.com"><img src="./web/icons/icon-192.png" alt="gpui-form" width="72" height="72" /></a>
</p>

<h1 align="center">gpui-form</h1>

<p align="center">
  <a href="https://github.com/freeoxide/gpui-form/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/freeoxide/gpui-form/ci.yml?branch=master&label=ci" alt="CI status" /></a>
  <a href="https://crates.io/crates/freeoxide-gpui-form"><img src="https://img.shields.io/crates/v/freeoxide-gpui-form?label=crates.io" alt="crates.io version" /></a>
  <a href="https://docs.rs/freeoxide-gpui-form"><img src="https://img.shields.io/docsrs/freeoxide-gpui-form?label=docs.rs" alt="docs.rs build status" /></a>
  <a href="https://gpui-form.freeoxide.com"><img src="https://img.shields.io/badge/website-gpui--form.freeoxide.com-f38230" alt="Website: gpui-form.freeoxide.com" /></a>
  <a href="#license"><img src="https://img.shields.io/badge/license-MIT_or_Apache--2.0-blue" alt="License: MIT or Apache 2.0" /></a>
</p>

<p align="center">
  <a href="https://gpui-form.freeoxide.com"><b>Website</b></a> ·
  <a href="https://gpui-form.freeoxide.com/docs/introduction/"><b>Docs</b></a> ·
  <a href="https://docs.rs/freeoxide-gpui-form"><b>API reference</b></a> ·
  <a href="./CHANGELOG.md"><b>Changelog</b></a>
</p>

A Rust library for desktop apps built with `gpui` and [`gpui-kit`](https://github.com/longbridge/gpui-kit). Put `#[derive(GpuiForm)]` on a struct and it generates typed form state, field components and field paths. You write the view. It is tested on macOS and Linux.

![The forms-demo example: a signup form with a validation error under the email field](docs/images/forms-demo.png)

## Quick start

```toml
[dependencies]
gpui = "0.3.0"
gpui-kit = "1.0.0"
freeoxide-gpui-form = { git = "https://github.com/freeoxide/gpui-form" }
strum = { version = "0.28", features = ["derive"] }
```

> [!WARNING]
> Until the next release, use `master` for a new project, as above. The crates.io release, 0.11.0, does not resolve in one, because it needs koruma 0.9 and every 0.9 release is yanked. [Installation](https://gpui-form.freeoxide.com/docs/installation/) has the setup for existing 0.11 projects.

The packages are published under `freeoxide-` names, and the library keeps the name `gpui_form`.

```rust
use gpui_form::{GpuiForm, SelectItem};
use strum::{Display, EnumIter};

#[derive(Clone, Debug, Default, Display, EnumIter, PartialEq, SelectItem)]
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

The derive generates:

- `UserProfileFormFields` for GPUI entity state
- `UserProfileFormComponents`, the constructors for those fields
- `UserProfileFormValueHolder` for editing, defaults, validation and conversion back into `UserProfile`
- `UserProfileFormState` for touched tracking and per-field changes
- `UserProfileFormPath`, typed field paths

## Compatibility

| `freeoxide-gpui-form` | `gpui-kit` | `gpui`               | `koruma` | Rust    |
| :-------------------- | :--------- | :------------------- | :------- | :------ |
| `0.11` (crates.io)    | `0.8.1`    | `0.3.9` (`gpui-pre`) | `0.9`    | `1.95`  |
| `master` (git)        | `1.0.0`    | `0.3.0`              | `0.16`   | `1.101` |

`master` also moves to `jiff` 1.0.

## Feature flags

| Feature            | Enables                                                             |
| :----------------- | :------------------------------------------------------------------ |
| `derive` (default) | `GpuiForm`, `SelectItem`, `CustomComponentState`, `InfiniteSelect` |
| `inventory`        | `GpuiFormShape` metadata for prototyping                            |
| `koruma`           | Slug and UUID validators (master only)                              |
| `phone`            | Phone number validation helpers                                     |
| `serde`            | `Serialize` and `Deserialize` on generated holders                  |

## Documentation

Some features on these pages are on `master` and not in 0.11. The pages mark them.

- [Introduction](https://gpui-form.freeoxide.com/docs/introduction/): what the derive generates and when to use it
- [Installation](https://gpui-form.freeoxide.com/docs/installation/): crates.io and master setups, feature flags, MSRV
- [Quick start](https://gpui-form.freeoxide.com/docs/quick-start/): a derived struct wired into a GPUI view
- [Component reference](https://gpui-form.freeoxide.com/docs/components/): every `component(...)` form and field helper
- [Layout hints](https://gpui-form.freeoxide.com/docs/layout-hints/): sections, labels, widths and wizard steps
- [Phone input](https://gpui-form.freeoxide.com/docs/phone-input/): phone fields and the validation helpers
- [Infinite select](https://gpui-form.freeoxide.com/docs/infinite-select/): cascading selects, events and key paths
- [Dates and files](https://gpui-form.freeoxide.com/docs/dates-and-files/): date and file pickers, bounds and conversion
- [Custom components](https://gpui-form.freeoxide.com/docs/custom-components/): your own component state and widgets
- [Nested forms and lists](https://gpui-form.freeoxide.com/docs/nested-and-lists/): nested forms and repeated fields
- [Validation](https://gpui-form.freeoxide.com/docs/validation/): Koruma validators, typed errors, slugs and UUIDs
- [Form state](https://gpui-form.freeoxide.com/docs/form-state/): dirty and touched tracking, patches and resets
- [Typed field paths](https://gpui-form.freeoxide.com/docs/field-paths/): typed `<Name>FormPath` names for fields
- [Submit lifecycle](https://gpui-form.freeoxide.com/docs/submit/): submit tracking, live validity and async checks
- [Save and restore](https://gpui-form.freeoxide.com/docs/persistence/): serde save and restore
- [Field dependencies](https://gpui-form.freeoxide.com/docs/dependencies/): `required_if` and `depends_on`
- [Localization](https://gpui-form.freeoxide.com/docs/localization/): `rust-i18n` locale files and switching
- [Schema export](https://gpui-form.freeoxide.com/docs/schema-export/): the serializable `FormSchema`
- [Prototyping](https://gpui-form.freeoxide.com/docs/prototyping/): generating form files from inventory data
- [Examples](https://gpui-form.freeoxide.com/docs/examples/): the example crates and demo app
- [Crate map](https://gpui-form.freeoxide.com/docs/crates/): what each crate is for

## Examples

```sh
cargo run -p forms-demo
cargo run -p prototyping
```

`forms-demo` is a GPUI signup form. `prototyping` writes form files from the inventory. The [Examples](https://gpui-form.freeoxide.com/docs/examples/) page lists what each one covers.

## Relation to stayhydated/gpui-form

[`freeoxide/gpui-form`](https://github.com/freeoxide/gpui-form) follows an independent path from [`stayhydated/gpui-form`](https://github.com/stayhydated/gpui-form). The histories diverged in August 2026, and nothing is synced, merged or upstreamed between them. Take releases from this repository, and send issues and contributions here, on `master`.

## License

MIT ([LICENSE-MIT](LICENSE-MIT)) or Apache-2.0 ([LICENSE-APACHE](LICENSE-APACHE)), at your option.

<details>
<summary><b>Working on this repo</b></summary>

```sh
just check
just test
```

The website is in `web/`. See [CONTRIBUTING.md](CONTRIBUTING.md) before opening a pull request, and [docs/publishing.md](docs/publishing.md) for releases.

</details>

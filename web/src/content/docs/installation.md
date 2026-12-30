---
title: Installation
lede: "Add the gpui-form crates from crates.io, or track the master branch, and choose the feature flags your forms need."
group: "Getting started"
order: 2
---

gpui-form 0.11 is published on crates.io. Pair it with the matching `gpui` and `gpui-kit` versions. To build against master, depend on the git repository instead.

> [!WARNING] 0.11.0 does not resolve in a new project
> The 0.11.0 derive needs koruma 0.9, and every koruma 0.9 release is yanked from crates.io. A `Cargo.lock` that already pins it still builds. Master uses koruma 0.16, which resolves. Until the next release, start new projects with the [master setup](#tracking-master).

## Compatibility

- The `0.11` release from crates.io needs `gpui-kit` 0.8.1 and `gpui-pre` 0.3.9, imported as `gpui`.
- The `master` branch from git needs `gpui-kit` 1.0.0 and `gpui` 0.3.0.

The `master` branch also tracks workspace `jiff` 1.0. The minimum supported Rust version (MSRV) is 1.95 for `0.11` and 1.101 for master, because koruma 0.16.1 needs it.

## Released setup

Add the release versions to `Cargo.toml`:

```toml title="Cargo.toml"
[dependencies]
gpui = { package = "gpui-pre", version = "0.3.9" }
gpui-kit = "0.8.1"

freeoxide-gpui-form = "0.11"
```

The `package = "gpui-pre"` key keeps the dependency name `gpui`, so code imports it as `use gpui::...`.

Inventory registration, saving and restoring, and phone validation are optional [feature flags](#feature-flags).

A crate that calls `t!` for its own locale files also needs `rust-i18n`:

```toml title="Cargo.toml"
rust-i18n = "4"
```

## Tracking master

Use a git dependency to build against master, with the master stack: `gpui` 0.3.0 and `gpui-kit` 1.0.0.

```toml title="Cargo.toml"
gpui = "0.3.0"
gpui-kit = "1.0.0"
freeoxide-gpui-form = { git = "https://github.com/freeoxide/gpui-form" }
```

Forms with `#[koruma(...)]` rules also need the koruma crates that master uses:

```toml title="Cargo.toml"
koruma = "0.16.1"
koruma-collection = "0.16.1"
```

Features work the same way on a git dependency. To enable some, use this line for `freeoxide-gpui-form` instead:

```toml title="Cargo.toml"
freeoxide-gpui-form = { git = "https://github.com/freeoxide/gpui-form", features = ["koruma", "phone", "serde"] }
```

> [!NOTE] On master, not in 0.11
> `gpui` 0.3.0 and `gpui-kit` 1.0.0 are for master only. The 0.11 release targets `gpui-pre` 0.3.9 and `gpui-kit` 0.8.1.

If you switch from the release to master, change `package = "gpui-pre"` to `gpui = "0.3.0"`. Then update your `#[koruma(...)]` attributes, as [Moving from koruma 0.9](/docs/validation/#moving-from-koruma-0-9) shows.

## Feature flags

> [!NOTE] On master, not in 0.11
> The `koruma` feature (`gpui_form::text`), the `#[gpui_form(serde(...))]` passthrough, and value-layer phone checks for `country` and `region` ship in the next release. Track master to use them today.

| Feature            | Enables                                                                                                     |
| ------------------ | ----------------------------------------------------------------------------------------------------------- |
| `derive` (default) | `GpuiForm`, `SelectItem`, `CustomComponentState`, and `InfiniteSelect`.                                     |
| `inventory`        | Registers `GpuiFormShape` metadata for prototyping and code generation.                                     |
| `koruma`           | `SlugValidation` and `UuidValidation` in `gpui_form::text`. See [Validation](/docs/validation/).            |
| `phone`            | Parser-backed phone helpers at `gpui_form::phone`. See [Phone input](/docs/phone-input/).                   |
| `serde`            | `Serialize` and `Deserialize` on generated holders and patches. See [Save and restore](/docs/persistence/). |

Enable a feature with the `features` key:

```toml title="Cargo.toml"
freeoxide-gpui-form = { version = "0.11", features = ["phone"] }
```

## Package and library names

The packages publish to crates.io under the `freeoxide-` prefix, such as `freeoxide-gpui-form`. Each library keeps its original name, so `use gpui_form::...` compiles unchanged. The same applies to `freeoxide-gpui-form-core`, which imports as `gpui_form_core`.

```toml title="Cargo.toml"
[dependencies]
freeoxide-gpui-form = "0.11"
```

```rust title="The import"
use gpui_form::{GpuiForm, SelectItem};
```

## Next steps

Continue with the [Quick start](/docs/quick-start/) to annotate your first form struct.

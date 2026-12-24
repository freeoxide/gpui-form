---
title: Installation
lede: "Add the gpui-form crates from crates.io, or track the master branch, and choose the feature flags your forms need."
group: "Getting started"
order: 2
---

gpui-form 0.11 is published on crates.io. Pair it with the matching `gpui` and `gpui-kit` versions. To build against master, depend on the git repository instead.

> [!WARNING] New projects cannot resolve koruma 0.9
> Both setups below depend on `koruma-derive-core` 0.9. Version 0.9.0 was yanked from crates.io, so Cargo rejects it in a new lockfile. A project whose `Cargo.lock` already pins 0.9.0 still builds. To start a new project on master, copy the repository's [Cargo.lock](https://github.com/freeoxide/gpui-form/blob/master/Cargo.lock) next to your `Cargo.toml` before the first build.

## Compatibility

| `freeoxide-gpui-form` | `gpui-kit` | `gpui`               |
| :-------------------- | :--------- | :------------------- |
| `0.11` (crates.io)    | `0.8.1`    | `0.3.9` (`gpui-pre`) |
| `master` (git)        | `1.0.0`    | `0.3.0`              |

The `master` row also tracks workspace `jiff` 1.0. Both rows need Rust 1.95 as their minimum supported Rust version (MSRV).

## Released setup

Add the release versions to `Cargo.toml`:

```toml title="Cargo.toml"
[dependencies]
gpui = { package = "gpui-pre", version = "0.3.9" }
gpui-kit = "0.8.1"

freeoxide-gpui-form = "0.11"

# Optional: inventory registration for prototyping/code generation
# freeoxide-gpui-form = { version = "0.11", features = ["inventory"] }

# Optional: form-state persistence + dirty tracking (serde on the holder)
# freeoxide-gpui-form = { version = "0.11", features = ["serde"] }

# Optional: parser-backed phone-number validation helpers
# freeoxide-gpui-form = { version = "0.11", features = ["phone"] }

# Optional: your crate's own locale files (required when the crate calls t!)
# rust-i18n = "4"
```

The `package = "gpui-pre"` key keeps the dependency name `gpui`, so code imports it as `use gpui::...`.

## Tracking master

Use a git dependency to build against master, with the master stack: `gpui` 0.3.0 and `gpui-kit` 1.0.0.

```toml title="Cargo.toml"
gpui = "0.3.0"
gpui-kit = "1.0.0"
freeoxide-gpui-form = { git = "https://github.com/freeoxide/gpui-form" }
# Features work the same way, e.g.:
# freeoxide-gpui-form = { git = "https://github.com/freeoxide/gpui-form", features = ["koruma", "phone", "serde"] }
```

> [!NOTE] On master, not in 0.11
> `gpui` 0.3.0 and `gpui-kit` 1.0.0 are for master only. The 0.11 release targets `gpui-pre` 0.3.9 and `gpui-kit` 0.8.1.

If you switch from the release to master, change `package = "gpui-pre"` to `gpui = "0.3.0"`.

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

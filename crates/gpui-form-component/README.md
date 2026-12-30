# gpui-form-component

The GPUI runtime components behind `gpui-form`.

## What It Provides

- `infinite_select`: cascading selects over nested enums. See [Infinite select](https://gpui-form.freeoxide.com/docs/infinite-select/).
- `date_picker` and `file_picker`: localized pickers. See [Dates and files](https://gpui-form.freeoxide.com/docs/dates-and-files/).
- `custom`: the contract for your own component state. See [Custom components](https://gpui-form.freeoxide.com/docs/custom-components/).
- `i18n`: the locale bridge. See [Localization](https://gpui-form.freeoxide.com/docs/localization/).

## Who Should Depend on It

Depend on it directly when you want these components without the facade. The `gpui-form` facade re-exports the crate as `gpui_form::runtime`.

## Installation

Until the next release, depend on `master` from git. The crates.io release, 0.11.0, does not resolve in a new project, because it needs koruma 0.9, which is yanked. See [Installation](https://gpui-form.freeoxide.com/docs/installation/#tracking-master).

```toml
[dependencies]
gpui = "0.3.0"
gpui-kit = "1.0.0"
freeoxide-gpui-form-component = { git = "https://github.com/freeoxide/gpui-form", features = ["derive"] }
```

## Example

```rust
use gpui_form_component::InfiniteSelect;
use gpui_form_component::infinite_select::{build_from_key_path, key_path_from_value};

#[derive(Clone, Debug, Default, InfiniteSelect, PartialEq)]
pub enum Size {
    #[default]
    Small,
    Large,
}

let path = key_path_from_value(&Size::Large);
assert_eq!(build_from_key_path::<Size>(&path).unwrap(), Size::Large);
```

## Feature Flags

- `derive`: `#[derive(InfiniteSelect)]`.

## Documentation

- [All documentation](https://gpui-form.freeoxide.com/docs/introduction/)
- [Architecture](https://github.com/freeoxide/gpui-form/blob/master/crates/gpui-form-component/docs/ARCHITECTURE.md)

## Most Users Should Use Instead

- [`gpui-form`](https://github.com/freeoxide/gpui-form/blob/master/crates/gpui-form/README.md) for application development

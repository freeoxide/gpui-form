# gpui-form-component-derive

`#[derive(InfiniteSelect)]` for the cascading selects of `gpui-form`.

## What It Provides

- `#[derive(InfiniteSelect)]`, with `#[tuple_enum(key = "...")]` for stable keys: [Infinite select](https://gpui-form.freeoxide.com/docs/infinite-select/).

## Who Should Depend on It

Depend on it directly only to use this derive with [`gpui-form-component`](https://github.com/freeoxide/gpui-form/blob/master/crates/gpui-form-component/README.md) and no facade.

## Installation

Until the next release, depend on `master` from git. The crates.io release, 0.11.0, does not resolve in a new project, because it needs koruma 0.9, which is yanked. See [Installation](https://gpui-form.freeoxide.com/docs/installation/#tracking-master).

```toml
[dependencies]
gpui = "0.3.0"
freeoxide-gpui-form-component = { git = "https://github.com/freeoxide/gpui-form" }
freeoxide-gpui-form-component-derive = { git = "https://github.com/freeoxide/gpui-form" }
```

## Example

```rust
use gpui_form_component_derive::InfiniteSelect;

#[derive(Clone, Debug, Default, InfiniteSelect, PartialEq)]
pub enum City {
    #[default]
    Paris,
    Lyon,
}

#[derive(Clone, Debug, InfiniteSelect, PartialEq)]
pub enum Country {
    France(City),
}

impl Default for Country {
    fn default() -> Self {
        Self::France(City::default())
    }
}
```

## Documentation

- [Infinite select](https://gpui-form.freeoxide.com/docs/infinite-select/)
- [Architecture](https://github.com/freeoxide/gpui-form/blob/master/crates/gpui-form-component-derive/docs/ARCHITECTURE.md)

## Most Users Should Use Instead

- [`gpui-form`](https://github.com/freeoxide/gpui-form/blob/master/crates/gpui-form/README.md), which re-exports the derive as `gpui_form::InfiniteSelect`

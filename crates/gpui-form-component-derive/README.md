# gpui-form-component-derive

`#[derive(InfiniteSelect)]` for the cascading selects of `gpui-form`.

## What It Provides

- `#[derive(InfiniteSelect)]`, with `#[tuple_enum(key = "...")]` for stable keys: [Infinite select](https://gpui-form.freeoxide.com/docs/infinite-select/).

## Who Should Depend on It

Depend on it directly only to use this derive with [`gpui-form-component`](https://github.com/freeoxide/gpui-form/blob/master/crates/gpui-form-component/README.md) and no facade.

## Installation

```toml
[dependencies]
gpui = { package = "gpui-pre", version = "0.3.9" }
freeoxide-gpui-form-component = "0.11"
freeoxide-gpui-form-component-derive = "0.11"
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

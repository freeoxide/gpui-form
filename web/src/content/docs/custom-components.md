---
title: Custom components
lede: "Wire your own gpui component into a derived form, either by deriving on a state type or with a shape."
group: Fields
order: 9
---

A custom component is a gpui state type and the component that renders it. The derive needs a shape that names the state and how to build it. There are two ways to provide one.

## Derive on a state type

Derive `CustomComponentState` on the state type. The derive sets `type State = Self`. Its `new` defaults to `Self::new`. Set `new` and `component` with `#[gpui_form_custom(...)]` to change them.

```rust title="The state type"
use gpui_form::{CustomComponentState, GpuiForm};

#[derive(Clone, Debug, CustomComponentState)]
#[gpui_form_custom(new = Self::new, component = TagsInput)]
pub struct TagsInputState;

#[derive(Clone, Debug, Default, GpuiForm)]
pub struct PostEditor {
    #[gpui_form(component(custom(state = TagsInputState, wraps_in_option = false)))]
    pub tags: Vec<String>,
}
```

`wraps_in_option = false` stores the field without an `Option` wrapper.

## Declare a reusable shape

`custom_component_shape!` declares a unit struct that implements `CustomComponentShape`. Its form is `custom_component_shape!(VIS Name, state = T, new = f[, component = P])`. The `new` function is called with the window and the component context.

```rust title="A reusable shape"
gpui_form::custom_component_shape!(
    pub EmailInputShape,
    state = gpui_kit::component::input::InputState,
    new = gpui_kit::component::input::InputState::new,
    component = gpui_kit::component::input::Input,
);

#[derive(Clone, Debug, Default, gpui_form::GpuiForm)]
pub struct ContactForm {
    #[gpui_form(component(custom(shape = EmailInputShape)))]
    pub email: String,
}
```

## Value binding

Add `value_binding` to the `component(custom(...))` options to sync the component with the form value. You write the adapter, and gpui-form calls it through generic hooks.

```rust title="On the field"
#[gpui_form(component(custom(shape = my::Shape, value_binding)))]
```

The shape implements `CustomComponentValueAdapter<T>`, which needs one associated type and two methods:

- `type Event` names the event the component state emits.
- `set_state_value(state, value, window, cx)` seeds the state from the form value on every change or rebuild. To ignore the value, leave the body empty.
- `value_change(state, event)` returns a `CustomComponentValueChange<T>`: `Set(T)`, `Clear`, or `Unchanged`.

## Introspection

> [!NOTE] On master, not in 0.11
> The `display_name`, `clearable`, `import`, `render_hint`, and `wrapper` options, and the `DISPLAY_NAME` and `CLEARABLE` shape constants, ship in the next release. Track master to use them today.

These options record metadata in `CustomComponentBehaviour` on the schema. Prototyping and schema export read them.

```rust title="On the field"
#[gpui_form(component(custom(
    shape = crate::TagsShape,
    component = crate::ui::TagsInput,
    display_name = "Tags",
    clearable,
    import = "crate::ui::TagsInput",
    import = "crate::ui::tags::TagsEvent",
    render_hint = placeholder,
)))]
pub tags: Vec<String>,

#[gpui_form(component(custom(
    shape = crate::TagsShape,
    wrapper = crate::ui::Framed,
)))]
pub framed_tags: Vec<String>,
```

- `display_name = "..."` is the human-readable name used in placeholders and docs. It is separate from the `label` layout hint.
- `clearable` offers a clear action. Write it bare, or as `clearable = true` or `clearable = false`. With `value_binding`, prototyping keeps the `Clear` arm.
- `import = "..."` can repeat. Each value is an extra `use` path that generated code may need. It is recorded as suggested imports.
- `render_hint` sets how prototyping renders the field. Use `default`, `component_new`, `placeholder`, or `wrapper`. `default` uses `component_new` when a component path is known, and `placeholder` otherwise. A bare identifier or a quoted string both parse.
- `wrapper = <path>` names an app-owned wrapper type. It implies `render_hint = wrapper` when no hint is set. `render_hint = wrapper` without a `wrapper`, or a wrapper with an incompatible hint, is a compile error.

A shape can set the display name and clearable flag once. `CustomComponentShape` has the defaulted constants `DISPLAY_NAME: Option<&'static str>` (default `None`) and `CLEARABLE: bool` (default `false`). A field that omits `display_name` or `clearable` uses the shape's value. An explicit value on the field wins.

## Runtime helpers

Runtime helpers are available from two paths:

- `gpui_form::runtime`
- The compatibility re-exports `gpui_form::custom`, `gpui_form::date_picker`, `gpui_form::file_picker`, `gpui_form::infinite_select`, and `gpui_form::numeric`.

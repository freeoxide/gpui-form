---
title: Quick start
lede: "Annotate a struct, build its generated fields in a GPUI view, and read typed values back from the form state."
group: "Getting started"
order: 3
---

Annotate a struct, create its component entities with the generated constructors, and read the values from the form state.

## Prerequisites

Install gpui-form first, as described in [Installation](/docs/installation/). The enum below derives `Display` and `EnumIter` from `strum`, so add `strum` to your crate too:

```toml title="Cargo.toml"
[dependencies]
strum = { version = "0.28", features = ["derive"] }
```

## Annotate the struct

```rust title="The form struct"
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

The attributes map to these components:

- `component(input)` is a text input. It works on `String` and on `Option<String>`.
- `component(number_input)` is a numeric input, such as `Option<u32>`.
- `component(select)` is a select. The field type is an enum that derives `EnumIter`, `PartialEq`, and `SelectItem`. `SelectItem` uses `Display` for each option title, or a locale key when the enum has `#[select_item(fluent)]`.
- `component(checkbox)` is a checkbox for `bool`.
- `default = Country::France` sets the initial value in the generated value holder.

See [Component reference](/docs/components/) for every component form.

## Build the fields in a view

The derive generates `UserProfileFormFields`, which holds the component entities, and `UserProfileFormComponents`, the constructors that build them. Import both from the module that defines `UserProfile`.

> [!NOTE] On master, not in 0.11
> The view sample follows [forms-demo](https://github.com/freeoxide/gpui-form/blob/master/examples/forms-demo/src/main.rs), which builds on master with `gpui` 0.3.0 and `gpui-kit` 1.0.0. Check the import paths against the stack you use.

Constructors take `window` and `cx`, so wrap each one in `cx.new`:

```rust title="The view"
use gpui::{
    AppContext as _, Context, Entity, IntoElement, ParentElement as _, Render, Subscription,
    Window, div,
};
use gpui_kit::component::{
    checkbox::Checkbox,
    input::{Input, InputEvent, InputState, NumberInput},
    select::Select,
};

struct ProfileView {
    form: UserProfileFormState,
    fields: UserProfileFormFields,
    _subscriptions: Vec<Subscription>,
}

impl ProfileView {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let form = UserProfileFormState::new(UserProfileFormValueHolder::default());
        let username_input = cx.new(|cx| UserProfileFormComponents::username_input(window, cx));
        let age_number_input = cx.new(|cx| UserProfileFormComponents::age_number_input(window, cx));
        let country_select = cx.new(|cx| UserProfileFormComponents::country_select(window, cx));

        let subscriptions = vec![cx.subscribe_in(&username_input, window, Self::on_username_change)];

        Self {
            form,
            fields: UserProfileFormFields {
                username_input,
                age_number_input,
                country_select,
            },
            _subscriptions: subscriptions,
        }
    }
}

impl Render for ProfileView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .child(Input::new(&self.fields.username_input))
            .child(NumberInput::new(&self.fields.age_number_input))
            .child(Select::new(&self.fields.country_select))
            .child(
                Checkbox::new("subscribe-checkbox")
                    .checked(self.form.current().subscribe)
                    .on_click(cx.listener(|this, checked: &bool, _, cx| {
                        this.form.current_mut().subscribe = *checked;
                        this.form.touch(&UserProfileFormPath::subscribe());
                        cx.notify();
                    })),
            )
    }
}
```

Text inputs write their value into the holder on `InputEvent::Change`. Checkboxes have no generated constructor, so the view reads and writes `subscribe` directly.

## Read values

Read the holder with `current()`, change it with `current_mut()`, and mark the changed field with `touch`. The username handler is the pattern for every text field:

```rust title="Handle a change"
impl ProfileView {
    fn on_username_change(
        &mut self,
        state: &Entity<InputState>,
        event: &InputEvent,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let InputEvent::Change = event {
            let text = state.read(cx).value();
            self.form.current_mut().username = if text.is_empty() {
                None
            } else {
                Some(text.to_string())
            };
            self.form.touch(&UserProfileFormPath::username());
            cx.notify();
        }
    }

    fn profile(&self) -> UserProfile {
        UserProfile::from(self.form.current().clone())
    }
}
```

`profile` converts the holder back into `UserProfile`. The age and country handlers follow the same pattern, with `InputEvent` for the number input and `SelectEvent` for the select.

This form has no rules yet. Add `#[koruma(...)]` attributes to get `validate`, `is_valid`, and per-field errors. See [Validation](/docs/validation/).

## Name fields with paths

Each field has a path constructor like `UserProfileFormPath::username()`, so you pass typed paths to `touch` and `is_field_dirty` instead of strings:

```rust title="Field paths"
let username = UserProfileFormPath::username();
assert_eq!(username.to_string(), "username");
assert_ne!(username, UserProfileFormPath::age());
assert_eq!(UserProfileFormPath::FIELD_COUNT, 4);
```

Fields marked `#[gpui_form(skip)]` have no constructor. See [Typed field paths](/docs/field-paths/) for nested and list paths.

## Next steps

- [Component reference](/docs/components/) lists every component form and its options.
- [Form state](/docs/form-state/) covers touched tracking, dirty checks, and patches.
- [Examples](/docs/examples/) points to the runnable `forms-demo` app.
- The [gpui-form-derive README](https://github.com/freeoxide/gpui-form/blob/master/crates/gpui-form-derive/README.md) lists every field attribute.

---
title: Nested forms and lists
lede: Compose one generated form inside another with component(nested), and edit a Vec of items with component(list(item = ...)).
group: Fields
order: 10
---

`component(nested)` composes another generated form, and `component(list(item = ...))` edits a `Vec<T>`. Both store their values in the holder. Neither gets a generated widget, the same as `checkbox` and `switch`, so your app or the prototyping scaffold draws the group.

## Nested forms

The nested struct derives `GpuiForm` itself. The outer holder stores the nested form's own generated value holder and converts through its `From` impls. Add `#[koruma(nested)]` to the source field to run the nested form's validators from the outer `validate()`.

```rust title="A form inside a form"
use gpui_form::GpuiForm;
use koruma::Koruma;
use koruma_collection::collection::NonEmptyValidation;

#[derive(Clone, Debug, Default, GpuiForm, Koruma)]
pub struct Address {
    #[gpui_form(component(input))]
    #[koruma(NonEmptyValidation::<_>::builder())]
    pub city: String,

    #[gpui_form(component(input))]
    pub zip: Option<String>,
}

#[derive(Clone, Debug, Default, GpuiForm, Koruma)]
pub struct Resident {
    #[gpui_form(component(input))]
    #[koruma(NonEmptyValidation::<_>::builder())]
    pub name: String,

    #[gpui_form(component(nested))]
    #[koruma(nested)]
    pub address: Address,
}
```

Typed paths compose across the forms. The outer form names the nested root, and `join` appends the nested form's own field paths.

Errors route through composed paths too. In the sample below, `holder` is a `ResidentFormValueHolder`, the data the form edits, and its city is empty.

```rust title="Composed paths"
let city = ResidentFormPath::address_root().join(&AddressFormPath::city());
assert_eq!(city.to_string(), "address.city");

let errors = holder.validate_fields();
assert!(errors.error_for(&city).is_some());

let address_errors = errors.address_errors().expect("the address has errors");
assert!(address_errors.error_for(&AddressFormPath::city()).is_some());
```

On the outer map, any path under `address` routes to the nested form, so `errors.error_for(&city)` is `Some` when any part of the address fails. To read the city's own error, go through `address_errors()`, which returns the nested form's error map, keyed by its own paths.

## Repeated fields

> [!NOTE] On master, not in 0.11
> `list(item = nested)`, `list(item = custom(...))`, the `insert_*`, `move_*`, and `swap_*` methods, `*_items_mut`, and per-item touched tracking ship in the next release. Track master to use them today.

Scalar lists store the plain item `Vec`, with no per-item `Option`. The holder and the `<Name>FormState` facade both get typed add, remove, insert, move, swap, and items methods. `each(...)` validators stay on the element, so koruma reports failures per item index.

```rust title="A form with lists"
use gpui_form::GpuiForm;
use koruma::Koruma;
use koruma_collection::collection::LenValidation;

#[derive(GpuiForm, Koruma)]
struct PostEditor {
    #[gpui_form(component(list(item = input)))]
    #[koruma(each(LenValidation::<_>::builder().min(2).max(32)))]
    tags: Vec<String>,
}

let mut holder = PostEditorFormValueHolder::default();
holder.add_tags("gpui".to_string());
holder.insert_tags(0, "gpui-form".to_string());
holder.move_tags(1, 0);
holder.swap_tags(0, 1);
holder.remove_tags(0);
let items: &[String] = holder.tags_items();
let items_mut: &mut [String] = holder.tags_items_mut();
```

`insert_*` on a `None` optional list creates the list. `move_*`, `swap_*`, and `remove_*` on a `None` list do nothing. The facade mirrors `add_*`, `remove_*`, `insert_*`, `move_*`, and `swap_*`. `*_items_mut` returns a mutable slice and exists on the holder only.

### Typed item paths

List-item paths carry a typed index segment, never a formatted string.

```rust title="Item paths"
assert_eq!(PostEditorFormPath::tags(2).to_string(), "tags.2");

let errors = holder.validate_fields();
let item = errors.error_for(&PostEditorFormPath::tags(2));
let element = errors.tags_element_error(2);
```

`error_for` on an item path is `Some` only when that item failed its `each(...)` validators. `tags_element_error(index)` reads the element error by index.

Form state keys composed fields by their root paths, `tags_root()` and `address_root()`. Dirty tracking and patches treat a composed field as one value.

### list(item = nested)

> [!NOTE] On master, not in 0.11
> `list(item = nested)` and its per-item error accessors ship in the next release. Track master to use them today.

With `item = nested`, the holder stores `Vec<ItemHolder>`. For an `Option<Vec<Contact>>` source, it stores `Option<Vec<ContactFormValueHolder>>`. Conversions run elementwise through each item's own `From` impls. Module prefixes are kept, so `sub::Contact` converts to `sub::ContactFormValueHolder`.

```rust title="A list of nested forms"
#[derive(Clone, Debug, Default, GpuiForm)]
pub struct Team {
    #[gpui_form(component(list(item = nested)))]
    #[koruma(nested)]
    pub contacts: Vec<Contact>,
}

let mut holder = TeamFormValueHolder::default();
holder.add_contacts(ContactFormValueHolder::default());
holder.insert_contacts(0, ContactFormValueHolder::default());
holder.move_contacts(1, 0);
holder.swap_contacts(0, 1);
let items: &[ContactFormValueHolder] = holder.contacts_items();

let errors = holder.validate_fields();
let item_errors = errors.contacts_item_errors(0);
let failing: Vec<(usize, &ContactFormFieldErrors)> =
    errors.contacts_failing_items().collect();
let e = errors.error_for(&TeamFormPath::contacts(0));
```

Koruma has no `each(nested)`, so `#[koruma(nested)]` on a list field validates the whole `Vec<ItemHolder>` through a generated `<Name>FormNestedListValidation`. Its issue key is `validation.invalid`, the same as for a single nested field. Per-item errors go into a separate slot, read through `<field>_item_errors(index)` and `<field>_failing_items()`. In the sample, `contacts_item_errors(0)` returns `Option<&ContactFormFieldErrors>`, and `error_for` on the typed item path is `Some` only if item 0 failed. Scalar `each(...)` validators on the same field still work through `<field>_element_error(index)`.

### list(item = custom(...))

> [!NOTE] On master, not in 0.11
> `list(item = custom(...))` ships in the next release. Track master to use them today.

```rust title="On the field"
#[gpui_form(component(list(item = custom(shape = crate::TagsShape, component = crate::TagsInput))))]
pub tags: Vec<String>,
```

Custom items keep `Vec<T>` storage. The list's `FieldVariant` records only the shape, the component, and the value binding, as `custom_shape`, `custom_component`, and `custom_value_binding`.

The per-field introspection hints (`display_name`, `clearable`, `import` and `imports`, `render_hint`, and `wrapper`) are rejected on list custom items. For those hints, see [Custom components](/docs/custom-components/). A bare `item = custom` with no call is a compile error. `wraps_in_option` inside a list custom is rejected, because the list storage is the `Vec` itself.

### Per-item touched tracking

> [!NOTE] On master, not in 0.11
> Per-item touched tracking and the reorder methods ship in the next release. Track master to use them today.

`<Name>FormState` records touched item and nested paths, such as `tags.2` or `contacts.1.email`, next to the root-field flags. `touch` and `is_touched` accept typed index and joined paths. `is_any_touched()` covers both kinds. The resets clear both. Structural changes made through the facade remap item paths automatically.

```rust title="Item touched state"
state.touch(&PostEditorFormPath::tags(1));
state.insert_tags(0, "x".to_string());
state.move_tags(2, 0);
state.swap_tags(0, 1);
state.remove_tags(0);
assert!(state.is_touched(&PostEditorFormPath::tags(0)));
```

With at least two tags in the list, the touched path in the sample follows its item. `tags.1` becomes `tags.2` after the insert, `tags.0` after the move, `tags.1` after the swap, and `tags.0` again after the first item is removed. Removing a touched item drops its path.

Direct holder mutation, such as `current_mut().remove_tags(..)`, cannot remap touched paths. Use the facade list methods when touched state matters.

Holder list methods follow `Vec` semantics and panic on out-of-bounds indices:

- `remove_<field>(index)` needs an index in range.
- `insert_<field>(index, value)` needs an index in `0..=len`.
- `move_<field>(from, to)` panics unless both `from` and `to` are below the length. It removes the item at `from` and inserts it at `to`, so pass `len - 1` as `to` to move the item to the end. It does nothing when `from == to`.
- `swap_<field>(a, b)` needs both indices in range.

## Boundaries

> [!NOTE] On master, not in 0.11
> The `list(item = nested)` and `list(item = custom(...))` rules below ship in the next release. Track master to use them today.

- Only `Vec<T>` is supported. `Vec<Option<T>>` with `list(item = nested)` is rejected at derive time. The item type must be a named struct.
- Per-item `Entity` values are not supported for list or nested items. The app or the prototyping scaffold writes the rows. The scaffold emits list rows with Add, Remove, Move Up, and Move Down buttons.
- A nested field's type must derive `GpuiForm`. Otherwise your crate fails to compile, because the generated holder type does not exist.
- `#[koruma(nested)]` and the `<field>_errors()` accessor need the nested form to be a Koruma form without generics.
- Fallible element conversion is not supported. The `index` field of `<Name>FormValueHolderConversionError` is always `None`.

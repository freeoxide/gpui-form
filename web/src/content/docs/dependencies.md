---
title: Field dependencies
lede: Make a field required only when a sibling field is set with required_if, and record a sibling link for reset logic with depends_on.
group: State and validation
order: 16
---

Two field attributes describe how fields relate. Both name a sibling field in the same struct. The sibling is checked at derive time, so a typo is a compile error and not a rule that never fires.

## Attribute rules

- Name the sibling with a bare ident, such as `depends_on = country`, or with a quoted string, such as `required_if = "subscribe"`.
- A field cannot name itself. The derive rejects a self-reference the same way it rejects an unknown name.
- There is no expression language. The controlling sibling is a field, not a condition string.
- Both attributes need a `component(...)` on the same field. The schema entry that records them exists only for component fields.

## Conditional requiredness with required_if

`required_if` adds a generated koruma validator to the holder field. The rule is enforced. A failure is a typed error that you read by field path.

```rust title="The form struct"
use gpui_form::GpuiForm;

#[derive(GpuiForm)]
pub struct Newsletter {
    #[gpui_form(component(switch))]
    pub subscribe: bool,

    #[gpui_form(component(input), required_if = subscribe)]
    pub email: Option<String>,
}

let holder = NewsletterFormValueHolder { subscribe: true, email: None };
let errors = holder.validate_fields();
let error = errors.error_for(&NewsletterFormPath::email()).unwrap();
assert_eq!(error.issue_keys(), vec!["validation.required"]);
```

- The target field's holder value must be `Option<T>`. Use an `Option<T>` source field, or a component that wraps its value in `Option`.
- The controlling sibling can be:
  - a `bool`, which makes the field required when it is `true`
  - an `Option<bool>`, which makes the field required when it is `Some(true)`. An explicit `false` does not require it.
  - any other `Option<T>`, which makes the field required when it is set
- A `required_if` field does not also get the unconditional `RequiredValidation`. The conditional rule replaces it.
- A failure uses the existing `validation.required` key, so no new locale entries are needed.
- The rule works alongside `#[koruma(...)]` validators on the same field. Each one reports its own issue key.

> [!NOTE] On master, not in 0.11
> The `required_if` and `#[koruma(nested)]` rejection ships in the next release. Track master to use it today.

- A field with `required_if` cannot also carry `#[koruma(nested)]`. The derive rejects the combination.
- `gpui_form::required_when(requires, present)` is the pure function behind the rule. `gpui_form::core` exposes it for code that does not use the GPUI runtime.

## Dependency metadata with depends_on

`depends_on` records the sibling link as schema metadata. The schema's `FieldVariant` stores the sibling's field name. Use it for conditional loading, reset on parent change, and tooling. See [Schema export](/docs/schema-export/) for the output.

The derive emits no event wiring. The app resets the dependent field in the parent's change handler. The prototyping scaffold emits a placeholder reset of the dependent's holder value.

```rust title="The form struct"
#[derive(GpuiForm)]
pub struct Location {
    #[gpui_form(component(select(searchable)))]
    pub country: Option<Country>,

    #[gpui_form(component(select), depends_on = country)]
    pub state: Option<UsState>,
}
```

In the parent's change handler, clear both the holder value and the widget's selection:

```rust title="Reset the state field"
self.form.current_mut().state = None;
state_select.update(cx, |s, cx| s.set_selected_index(None, window, cx));
```

The [forms demo](https://github.com/freeoxide/gpui-form/blob/master/examples/forms-demo/src/main.rs) uses this pattern in `on_country_confirm`.

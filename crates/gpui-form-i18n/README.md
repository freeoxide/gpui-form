# gpui-form-i18n

GPUI global-state i18n bridge for the `gpui-form` workspace, backed by
[`rust-i18n`](https://crates.io/crates/rust-i18n).

Most application users should depend on [`gpui-form`](https://github.com/freeoxide/gpui-form/tree/master/crates/gpui-form) instead
and consume i18n through `gpui_form` re-exports; this crate is the shared
locale plumbing underneath it.

## Who this crate is for

- Form crates and examples that need **one locale** shared across generated
  form components.
- Callers that want one stable set of `init` / `change_locale` /
  `localize_message` / `localize_label` helper names shared across crates.

## What it does

- Installs an `I18n` gpui `Global` that is a thin wrapper over the shared
  `rust-i18n` locale (the single source of truth; the global holds no locale
  state, so a direct `rust_i18n::set_locale` is visible through every
  `I18n` read).
- `init`, `init_with_language`, `replace_with_language`, and `change_locale`
  switch the shared `rust-i18n` locale — the one locale that both this
  bridge and every component-side `t!()` call reads.
- `localize_message` / `localize_label` resolve keys embedded from
  `locales/*.yml` via `rust_i18n::i18n!("locales", fallback = "en")`; a
  missing translation falls back to `humanize_key`.
- `locale` files currently cover the runtime component strings
  (`date_picker.*`, `file_picker.*`) for `en`, `fr-FR`, and `zh-CN`.

## Usage

```rust
use gpui_form_i18n::{change_locale, init, localize_message};

fn setup(cx: &mut gpui::App) {
    init(cx);
    change_locale(cx, unic_langid::langid!("fr-FR")).unwrap();
    assert_eq!(
        localize_message(cx, "file_picker.browse"),
        "Parcourir"
    );
}
```

Keys follow `namespace.snake_case` naming; a missing translation humanizes
instead of leaking the raw key:

```rust
use gpui_form_i18n::I18n;

let i18n = I18n::new_with_language(unic_langid::langid!("zh-CN"));
assert_eq!(i18n.localize_message("date_picker.select_date"), "选择日期");
assert_eq!(i18n.localize_message("unknown_key"), "Unknown Key");
```

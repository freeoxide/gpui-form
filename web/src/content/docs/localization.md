---
title: Localization
lede: "Set up rust-i18n locale files for your crate, switch the locale for every form and built-in widget at once, and read translated text."
group: Tooling
order: 17
---

Form text and widget text share one locale. The backend is `rust-i18n` 4, the same one that `gpui-kit` 1.0 components use.

## Locale files

Put one YAML file per locale in the `locales/` folder of your crate. Name each file after its locale, for example `locales/en.yml`, `locales/fr-FR.yml`, or `locales/zh-CN.yml`.

```yaml title="locales/en.yml"
signup:
  username_label: "Username"
validation:
  required: "%{field} is required"
```

Keys are namespaced per crate, for example `date_picker.select_date`, `file_picker.browse`, `signup.username_label`, and `validation.required`.

## Setup

Add these dependencies for the macro and language tags:

```toml title="Cargo.toml"
[dependencies]
rust-i18n = "4"
unic-langid = "0.9"
```

Call the macro once at the crate root:

```rust title="Crate root"
rust_i18n::i18n!("locales", fallback = "en");
```

`t!` is crate-local. Every crate that calls `t!` needs its own `i18n!` line and its own locale files. This includes apps that use `koruma(fluent)`, `#[select_item(fluent)]`, or prototyping output.

`t!` returns a `Cow<str>`, and returns the key itself when a translation is missing. If you need a fallback, check whether the result equals the key.

## Select option titles

`#[derive(SelectItem)]` titles each option with `Display`. With `#[select_item(fluent)]`, the enum needs no `Display`. The title comes from the `<enum>.<variant>` key in snake case, such as `preferred_language.english` for `PreferredLanguage::English`, and falls back to the variant name.

## Switch the locale

The locale is process-wide. Switch it through the `gpui_form::i18n` bridge:

```rust title="Switch to French"
use gpui_form::i18n::{change_locale, init, localize_message, locale};
use unic_langid::LanguageIdentifier;

init(cx);
change_locale(cx, "fr-FR".parse::<LanguageIdentifier>().unwrap()).unwrap();
assert_eq!(locale(cx), "fr-FR");
assert_eq!(localize_message(cx, "file_picker.browse"), "Parcourir");
```

- Call `init(cx)` once before you call `change_locale`. It installs the GPUI global that the bridge reads.
- `change_locale` returns `Result<(), LocalizationError>`.
- Calling `rust_i18n::set_locale` directly changes the same locale that `locale(cx)` reports.
- `locale(cx)` returns the current locale. `localize_message(cx, key)` returns the text for a key.

## Built-in strings

Date picker and file picker text comes from the `gpui-form-component` locale files for `en`, `fr-FR`, and `zh-CN`. They follow the same locale as your own keys.

A key with no translation shows a humanized form of the key. For example, `signup.nickname_label` becomes "Signup Nickname".

## Use the bridge crate directly

Applications normally use `gpui_form::i18n`. Form and extension crates that need only these helpers can depend on `freeoxide-gpui-form-i18n` directly. See its [README](https://github.com/freeoxide/gpui-form/blob/master/crates/gpui-form-i18n/README.md) for the full API.

```rust title="With the bridge crate"
use gpui_form_i18n::{change_locale, init, localize_message};

fn setup(cx: &mut gpui::App) {
    init(cx);
    change_locale(cx, "fr-FR".parse::<unic_langid::LanguageIdentifier>().unwrap()).unwrap();
    assert_eq!(
        localize_message(cx, "file_picker.browse"),
        "Parcourir"
    );
}
```

# Examples

The runnable `gpui-form` workspace examples. Run them from the repository root. What each one covers is on the [Examples](https://gpui-form.freeoxide.com/docs/examples/) page.

| Crate                        | What it is                                                        | Run it with                |
| :--------------------------- | :---------------------------------------------------------------- | :------------------------- |
| [`some-lib`](some-lib)       | Structs and enums that use the derives, with tests                | `cargo test -p some-lib`   |
| [`prototyping`](prototyping) | A generator that writes form files to `prototyping/output`        | `cargo run -p prototyping` |
| [`forms-demo`](forms-demo)   | A GPUI signup form, with standalone date and file pickers         | `cargo run -p forms-demo`  |

Each crate has its own `locales/{en,fr-FR,zh-CN}.yml` files.

CI builds `forms-demo` in release on macOS and uploads the binary as the `forms-demo-macos` artifact on every run except the nightly one.

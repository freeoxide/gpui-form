# Official gpui 0.3.0 and gpui-kit 1.0.0

2026-12-16

gpui-form now builds on official `gpui` 0.3.0 from crates.io and `gpui-kit` 1.0.0.
`gpui-pre` is out of every workspace manifest.

## What changed

Two pins in the root `Cargo.toml`, plus the lockfile they pull in.
`gpui-pre` 0.3.16 became `gpui` 0.3.0, the official release from December 9.
`gpui-kit` 0.13.0 became 1.0.0, released December 14.

I expected the rename to cost a round of component fixes.
The 0.10 to 0.13 train needed one: `forms-demo` had to detach the kit `open_window` task.
This jump needed none.

## What broke

Nothing in the workspace. Four gates ran green on the new stack:

- `cargo check --workspace --all-targets`
- `cargo test --workspace --all-features`: 689 passed, 0 failed
- `cargo clippy --workspace --all-features --all-targets -- -D warnings`
- `cargo build -p forms-demo`

Zero deprecation warnings came from the new gpui.
The clippy output holds only the manifest notes that were already there.

## Legacy sweep

I grepped tracked manifests, Rust, and workflows for `gpui-pre`.
No hits remain outside three places: the 0.11.0 pairing rows, which still name gpui-pre 0.3.9 on purpose; old changelog entries, which describe releases that shipped; and `gpui-pre-macros` 0.3.16 inside `gpui-kit` 1.0.0's own dependency list.
That last one stays until gpui-kit drops it. Our manifests are clean; the lock is not pre-free.

Doc references to gpui-kit 0.13 moved to 1.0 where I verified the claim against the 1.0.0 sources: `TextareaState` still has no `validate` builder, `SliderState` is still not `Focusable`, and gpui-component 1.0.0 still uses rust-i18n 4.
One claim did not survive verification either way: whether `TextareaState` counts as focusable.
The 0.13 notes say yes. The 1.0.0 sources show no `Focusable` impl for it, and the decision log in `docs/remaining-work-plan.md` already marked that check as partial.
It needs a recheck before anyone claims focus coverage on the new stack.

## Where it falls down

Two costs land outside this repo.
Users tracking `master` from git have to rename their dependency: `package = "gpui-pre"` becomes `gpui = "0.3.0"`.
Users on crates.io 0.11.0 see no change at all, because that release pairs with gpui-pre 0.3.9 and gpui-kit 0.8.1 until a new release is cut.

Merge PR #22 and master builds on the official stack.
Crates.io still needs its own release after that.
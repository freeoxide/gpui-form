# Publishing the workspace crates

How the nine `freeoxide-gpui-form*` crates land on crates.io, through the
**Publish crates** workflow (`.github/workflows/publish.yml`). The example
crates (`some-lib`, `forms-demo`, `prototyping`) set `publish = false` and
are never uploaded.

## When a publish runs

Only a manual run publishes: Actions → **Publish crates** → Run workflow, on
`master`, with `dry_run` unchecked. The `plan` job has a read-only token and no
registry secret. It compares every crate with the live registry and its release
tag. When a crate version or a tag is missing, the `verify` job runs the lints and
tests, still without secrets, and then the `publish` job uploads and tags. If
nothing is missing, the run ends after the plan.

A run interrupted mid-set resumes where it stopped when you start it again. Dry
runs work from any ref.

Pushes to `master` that change a `Cargo.toml`, `Cargo.lock`, `CHANGELOG.md`,
`scripts/`, or the workflow itself run the `plan` job only. It shows what a
release would upload and catches a broken release set early.

Prerequisites, checked by the workflow before anything uploads:

1. `version` in the root `Cargo.toml` `[workspace.package]` is the version
   being released. All nine crates inherit it, so one number releases at
   a time (the lockstep gate fails the run if they ever disagree).
2. Every intra-set dependency requirement is exactly `^<version>`. The
   `[workspace.dependencies]` table sets this, so only a hand-edited
   manifest could break it. The gate fails the run up front rather than
   mid-publish.
3. The root `CHANGELOG.md` has a `## [<version>]` heading. This workspace
   keeps ONE changelog for all crates, so every new/update crate is gated
   on the same heading; move the entry out of `[Unreleased]` before the
   release merge. A crate still under `[Unreleased]` fails the preflight
   naming the crate, before anything uploads.

The `publish` job runs in the `crates-io` environment and reads
`CARGO_REGISTRY_TOKEN` from there. Limit that environment to `master`.

While 0.11.0 does not resolve, the install instructions point at git
`master`. The workflow does not check them. Before the next release, point
them back at the crates.io version in `README.md`, the crate `README.md`
files (crates.io shows them), `web/src/site.ts`, `web/src/lib/examples.ts`,
`web/src/pages/index.astro`, the docs and blog pages in `web/src/content`,
and `.agents/skills/use-gpui-form`.

## How dry-run works

`dry_run` is a checkbox **defaulting to true**. In a dry run every crate
whose version is not on crates.io yet is verified with
`cargo publish --dry-run` (packaging and a verification build, no upload) and
recorded as `would-publish-new` /
`would-publish-update`. The one downgraded failure is
`dry-run-order-blocked`: an intra-set dependency that is not yet on
crates.io at the required version ("no matching package named
`freeoxide-gpui-form-*`" or "failed to select a version"). That is the
expected state before a new version is uploaded, because a crate cannot
resolve its intra-set deps until those are on crates.io. It is a warning, not
a failure. Any other dry-run failure fails the run.

A dry run is the right first manual dispatch for a new release shape: it
exercises the gates, the registry preflight, and the packaging of every new
crate version without the registry token. Leave `dry_run` checked for that pass.

## The release set

`PUBLISH_SET` in the workflow env, dependency-first (cargo publish
resolves every intra-set dependency against the live registry):

1. `freeoxide-gpui-form-schema` (no intra-set deps)
2. `freeoxide-gpui-form-core` (no intra-set deps)
3. `freeoxide-gpui-form-i18n` (no intra-set deps)
4. `freeoxide-gpui-form-component-derive` (no intra-set deps)
5. `freeoxide-gpui-form-codegen` (schema)
6. `freeoxide-gpui-form-component` (component-derive, i18n)
7. `freeoxide-gpui-form-derive` (codegen)
8. `freeoxide-gpui-form` (component, core, derive, schema)
9. `freeoxide-gpui-form-prototyping-core` (schema)

`scripts/check-release-set.py` re-derives this from `cargo metadata` on every
run and fails on any membership, order, or version-lockstep mistake.

One nuance the gate encodes: intra-set **dev**-dependencies that are
path-only (no `version`, e.g. the facade dev-dep used by the component
crate's tests) are dropped from the packaged manifest by cargo and never
resolve against the registry. They neither constrain the order nor need
`^version`. A dev-dependency that *does* carry a version would resolve
against crates.io at publish time; the component↔facade dev cycle is
exactly why those dev-deps are path-only in this workspace. Keep them
that way.

## What a real run does

After fmt, clippy and the tests pass over the whole workspace, per crate and
in order:

- **Preflight** against the sparse index (cross-checked with the
  crates.io API): already at this version → **skip**; older only →
  **update**; absent → **new**; a *newer* registry version → refuse and
  abort before the first upload (lockstep regression). New/update crates
  must pass the changelog-heading gate. If the API does not answer, the run
  stops before the first upload.
- **Publish**: package and build (`cargo publish --dry-run`, without the
  registry token), upload with `--no-verify`, then wait until the sparse
  index resolves the new version before the next crate starts.
- **Failures**: auth (401/403/credential, or a missing token) aborts the
  whole run pointing at `CARGO_REGISTRY_TOKEN`; HTTP 429 sleeps past the server's
  "try again after" timestamp (plus margin) and retries the same crate,
  up to five attempts; transient errors (5xx, network, timeouts) get
  up to three attempts with backoff. A crate that still fails stops the run, so no
  later crate is attempted.
- **Tags**: every crate that reached the registry this run (published or
  skipped) gets a `<crate>-v<version>` tag created and pushed, unless it
  already exists.
- **Summary**: per-crate dispositions, anything not attempted, and the
  run result. The job fails if anything has a `failed:*` disposition or was
  never attempted.

Re-running after any failure resumes where the run stopped: the plan
is rebuilt from the live registry, already-published crates skip, and the
concurrency group (`publish-crates`) runs real publishes one at a time. Dry
runs have their own group, so they never hold up a publish.

## Rolling back a bad version

No unpublish exists; the rollback is a manual yank on purpose:

```console
$ cargo yank freeoxide-gpui-form@<version>
```

A yanked version keeps working for existing lockfiles but cannot be newly
resolved, and the number can never be re-uploaded. The fix is always a version
bump, a changelog entry, and a new publish run.

## Verifying locally

- `bash scripts/test-publish-state.sh`: unit tests of the version
  classification, no network needed.
- `bash scripts/test-publish-crates.sh`: the plan, upload, tag and summary
  steps against stand-ins for `curl`, `git` and `cargo`.
- `cargo package -p freeoxide-gpui-form-schema --list --allow-dirty`:
  what ships in a leaf crate's tarball (crates with intra-set deps cannot
  package until those are published).
- `cargo publish --dry-run -p freeoxide-gpui-form-schema --allow-dirty`:
  full packaging verification for a leaf crate, no upload.

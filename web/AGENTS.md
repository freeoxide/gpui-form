# AGENTS.md

Guide for the gpui-form website in `web/`. The root [AGENTS.md](../AGENTS.md) covers the Rust workspace and still applies.

## Rules

- Use Bun 1.5 for every script and package. The `cf` CLI is the one tool that runs on Node (22.23+, 24.22+, or 26.12+).
- Framework: astro. Run `bunx hmziq-brand find "<need>" --compact` before writing UI, and compose the piece it names.
- Run `bunx hmziq-brand families --compact` before adding a component. Never wrap a kit component only to preset its props.
- Never edit `node_modules/@hmziqrs`. Fix kit gaps in the brand repository.
- Every claim and code sample must match the crates. Mark anything under `[Unreleased]` in the root `CHANGELOG.md` as master only.
- Docs pages live in `src/content/docs` and are the canonical user documentation for the crates.
- The home page reads its Rust from the repository at build time: `src/lib/demo.ts` from `examples/forms-demo`, `src/lib/compiler-errors.ts` from the derive's compile tests. The build fails when an anchor line is gone.
- `src/lib/signup.ts` repeats the forms-demo validation rules in TypeScript. Update it and its tests when the demo's rules change.
- `src/lib/examples.ts` holds the install and quick start snippets for `llms.txt`.
- The changelog page and the feed read the root `CHANGELOG.md`. There is no second copy.
- Import across folders with `#src/*`, `#brand/*`, `#root/*`, and `$repo/*` for files outside `web/`. Never use `../`.
- `typecheck` reports only this site's files, because the kit's own `.astro` files do not pass the strict options.
- Comments are single-line `// why:` notes for constraints the code cannot show. Lint and brand suppressions are not allowed.

## Skills

- `.agents/skills/brand-ui`: composing and checking UI.
- `.agents/skills/brand-migrate`: stack, config, and deploy conventions.

`.claude/skills` is a symlink to `.agents/skills`. Load the `code-comments` skill before editing code and `antislop-copy` before editing copy, when installed.

## Checks

Run from `web/` before handoff:

```bash
bun run lint
bun run fmt:check
bun run typecheck
bun run i18n:check
bun run test
bun run build
bun run brand:check
bun run doctor
```

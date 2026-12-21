# AGENTS.md

Guide for the gpui-form website in `web/`. The root [AGENTS.md](../AGENTS.md) covers the Rust workspace and still applies.

## Rules

- Use Bun 1.5 for every script and package. The `cf` CLI is the one tool that runs on Node, 22.23 or newer.
- Framework: astro. Run `bunx hmziq-brand find "<need>" --compact` before writing UI, and compose the piece it names.
- Run `bunx hmziq-brand families --compact` before adding a component. Never wrap a kit component only to preset its props.
- Never edit `node_modules/@hmziqrs`. Fix kit gaps in the brand repository.
- Every claim and code sample must match the crates. Mark anything under `[Unreleased]` in the root `CHANGELOG.md` as master only.
- Docs pages live in `src/content/docs`. Update the matching page when a README section it covers changes.
- `src/lib/examples.ts` holds the generated signatures shown on the home page. Re-check them against a real macro expansion when the derive output changes.
- The changelog page and the feed read the root `CHANGELOG.md`. There is no second copy.
- Comments are single-line `// why:` notes for constraints the code cannot show. Lint and brand suppressions are not allowed.

## Skills

- `.agents/skills/brand-ui`: composing and checking UI.
- `.agents/skills/brand-migrate`: stack, config, and deploy conventions.

`.claude/skills` holds the same copies.

## Checks

Run from `web/` before handoff:

```bash
bun run lint
bun run fmt:check
bun run check-types
bun run i18n:check
bun run test
bun run build
bun run brand:check
bun run doctor
```

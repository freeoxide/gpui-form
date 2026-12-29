# gpui-form website

Source for [gpui-form.freeoxide.com](https://gpui-form.freeoxide.com): the landing page, the docs, and the changelog. It builds to static files with Astro and is served by a Cloudflare Worker that only holds assets.

If you are looking for the crate, start with the [root README](../README.md).

## Develop

```bash
bun install
bun run dev
```

Docs pages are Markdown files in `src/content/docs`. The changelog page and `/feed.xml` read the root `CHANGELOG.md`.

## Deploy

```bash
bun run deploy:dry
bun run deploy:preview
bun run deploy
```

The `cf` CLI needs Node 22.23+, 24.22+, or 26.12+. Real deploys read `CLOUDFLARE_API_TOKEN` and `CLOUDFLARE_ACCOUNT_ID` from the environment. The Worker name and domain are in `cloudflare.config.ts`.

The `deploy-web` workflow checks and deploys pushes to `master` that touch the site, the changelog, or the example code the site shows. It uses the `prod` GitHub environment and needs the `CLOUDFLARE_API_TOKEN` and `CLOUDFLARE_ACCOUNT_ID` secrets. For a preview deploy, run it by hand from `master` with the `preview` target.

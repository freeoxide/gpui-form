import { rssFeed } from "@hmziqrs/brand-core/feed";
import type { APIRoute } from "astro";
import { changelogDescription, releaseItems } from "#src/lib/release.ts";
import site from "#src/site.ts";

export const GET: APIRoute = () =>
  new Response(
    rssFeed(
      {
        title: `${site.name} releases`,
        link: `${site.url}/changelog/`,
        description: changelogDescription,
        language: site.lang,
        selfUrl: `${site.url}/feed.xml`,
      },
      releaseItems,
    ),
    { headers: { "content-type": "application/rss+xml; charset=utf-8" } },
  );

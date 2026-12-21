import { pageMarkdown, twinEntries, type TwinEntry } from "@hmziqrs/brand-core/twins";
import type { APIRoute, GetStaticPaths } from "astro";
import { siteEntries } from "../lib/index-entries.ts";
import site from "../site.ts";

export const getStaticPaths = (async () => {
  const entries = (await siteEntries()).filter((entry) => entry.body);
  return twinEntries(entries).map((twin) => ({
    params: { slug: twin.md.replace(/^\/+|\.md$/g, "") },
    props: { twin },
  }));
}) satisfies GetStaticPaths;

export const GET: APIRoute<{ twin: TwinEntry }> = ({ props: { twin } }) =>
  new Response(pageMarkdown({ site, entry: twin.entry, locale: twin.locale }), {
    headers: { "content-type": "text/markdown; charset=utf-8" },
  });

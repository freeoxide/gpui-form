import type { SiteEntry } from "@hmziqrs/brand-core/site-index";
import type { APIRoute, GetStaticPaths } from "astro";
import { siteEntries } from "../../lib/index-entries.ts";
import { ogCard } from "../../lib/og.ts";

export const getStaticPaths = (async () => {
  const entries = await siteEntries();
  return entries.flatMap((entry) => (entry.slug ? [{ params: { slug: entry.slug }, props: { entry } }] : []));
}) satisfies GetStaticPaths;

export const GET: APIRoute<{ entry: SiteEntry }> = ({ props: { entry } }) =>
  ogCard(entry.title, entry.description, entry.path);

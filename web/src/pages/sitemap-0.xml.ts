import { localizedSitemap } from "@hmziqrs/brand-core/i18n/routing";
import type { APIRoute } from "astro";
import { locale } from "../lib/docs.ts";
import { siteEntries } from "../lib/index-entries.ts";
import site from "../site.ts";

export const GET: APIRoute = async () => {
  const entries = await siteEntries();
  const xml = localizedSitemap(
    entries.map(({ path, locales }) => ({ path, locales })),
    [locale],
    { url: site.url, baseLocale: locale, basePath: site.basePath },
  );
  return new Response(xml, { headers: { "content-type": "application/xml; charset=utf-8" } });
};

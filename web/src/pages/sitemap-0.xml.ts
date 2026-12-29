import { localizedSitemap } from "@hmziqrs/brand-core/i18n/routing";
import type { APIRoute } from "astro";
import { locale } from "#src/lib/docs.ts";
import { siteEntries } from "#src/lib/index-entries.ts";
import site from "#src/site.ts";

export const GET: APIRoute = async () => {
  const entries = await siteEntries();
  const xml = localizedSitemap(
    entries.map(({ path, locales, body }) => ({ path, locales, mdTwin: Boolean(body) })),
    [locale],
    { url: site.url, baseLocale: locale, basePath: site.basePath, trailingSlash: site.trailingSlash },
  );
  return new Response(xml, { headers: { "content-type": "application/xml; charset=utf-8" } });
};

import { sitemapIndex } from "@hmziqrs/brand-core/i18n/routing";
import type { APIRoute } from "astro";
import site from "#src/site.ts";

export const GET: APIRoute = () =>
  new Response(sitemapIndex(site), { headers: { "content-type": "application/xml; charset=utf-8" } });

import { robotsText } from "@hmziqrs/brand-core/i18n/routing";
import type { APIRoute } from "astro";
import site from "#src/site.ts";

export const GET: APIRoute = () => {
  const body = `${robotsText({ sitemapUrl: `${site.url}/sitemap-index.xml`, ai: "allow" }).trimEnd()}\n# llms.txt: ${site.url}/llms.txt\n# llms-full.txt: ${site.url}/llms-full.txt\n`;
  return new Response(body, {
    headers: { "content-type": "text/plain; charset=utf-8" },
  });
};

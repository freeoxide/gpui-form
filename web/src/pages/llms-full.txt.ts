import { llmsFullText } from "@hmziqrs/brand-core/llms";
import type { APIRoute } from "astro";
import { locale } from "../lib/docs.ts";
import { siteEntries } from "../lib/index-entries.ts";
import site from "../site.ts";

export const GET: APIRoute = async () => {
  const entries = (await siteEntries()).filter((entry) => entry.body);
  return new Response(llmsFullText({ name: site.name, url: site.url }, entries, { locale }), {
    headers: { "content-type": "text/plain; charset=utf-8" },
  });
};

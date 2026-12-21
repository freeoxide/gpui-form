import { robotsText } from "@hmziqrs/brand-core/i18n/routing";
import type { APIRoute } from "astro";
import site from "../site.ts";

export const GET: APIRoute = () => new Response(robotsText({ sitemapUrl: `${site.url}/sitemap-index.xml` }));

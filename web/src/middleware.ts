import { defineMiddleware } from "astro:middleware";
import { withTrailingSlashes } from "./lib/links.ts";

const pageOgPaths = new Set(["/blog", "/contact", "/privacy", "/changelog", "/terms"]);

const ogPathFor = (pathname: string): string | undefined => {
  const normalized = pathname.replace(/\/$/, "");
  if (normalized === "/docs") return "/og/docs/introduction.png";
  if (/^\/docs\/[\w-]+(?:\/[\w-]+)*$/.test(normalized)) return `/og${normalized}.png`;
  if (/^\/blog\/[\w-]+(?:\/[\w-]+)*$/.test(normalized)) return `/og${normalized}.png`;
  if (pageOgPaths.has(normalized)) return `/og${normalized}.png`;
  return undefined;
};

const addHeadingAnchorLabels = (html: string): string =>
  html.replace(
    /<a\b([^>]*\bclass="[^"]*\bheading-anchor\b[^"]*"[^>]*)>([\s\S]*?)<\/a>/g,
    (match, attrs: string, inner: string) => {
      if (/\baria-label=/.test(attrs)) return match;
      const body = inner.replace(/<span class="sr-only"><\/span>/, "");
      return `<a${attrs} aria-label="Link to this section">${body}</a>`;
    },
  );

// why: the kit omits trailing slashes, hardcodes the root og card, emits empty anchor labels, and adds a canonical link on 404.
export const onRequest = defineMiddleware(async ({ url }, next) => {
  const response = await next();
  if (!response.headers.get("content-type")?.includes("text/html")) return response;
  let html = addHeadingAnchorLabels(withTrailingSlashes(await response.text()));
  if (/^\/404(?:\.html|\/)?$/.test(url.pathname)) {
    html = html.replace(/<link rel="canonical"[^>]*>\s*/g, "");
  }
  const og = ogPathFor(url.pathname);
  if (og) {
    html = html.replaceAll('/og.png"', `${og}"`);
  }
  return new Response(html, response);
});

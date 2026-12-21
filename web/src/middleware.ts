import { defineMiddleware } from "astro:middleware";
import { withTrailingSlashes } from "./lib/links.ts";

const docsOgPath = (pathname: string): string => {
  const normalized = pathname.replace(/\/$/, "");
  return normalized === "/docs" ? "/og/docs/introduction.png" : `/og${normalized}.png`;
};

// why: the kit's docs layout omits trailing slashes and hardcodes the root og card.
export const onRequest = defineMiddleware(async ({ url }, next) => {
  const response = await next();
  if (!response.headers.get("content-type")?.includes("text/html")) return response;
  const html = withTrailingSlashes(await response.text());
  if (!/^\/docs\/(?:[\w-]+\/)*$/.test(url.pathname)) return new Response(html, response);
  return new Response(html.replaceAll('/og.png"', `${docsOgPath(url.pathname)}"`), response);
});

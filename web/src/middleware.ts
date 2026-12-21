import { defineMiddleware } from "astro:middleware";
import { withTrailingSlashes } from "./lib/links.ts";

// why: the kit's docs links omit the trailing slash, and the host answers those with a redirect.
export const onRequest = defineMiddleware(async (_context, next) => {
  const response = await next();
  if (!response.headers.get("content-type")?.includes("text/html")) return response;
  return new Response(withTrailingSlashes(await response.text()), response);
});

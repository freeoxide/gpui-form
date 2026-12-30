const REVALIDATED_PAGES = "  Cache-Control: public, max-age=0, must-revalidate\n";

function requireMatch(source: string, pattern: RegExp, what: string): string {
  const found = source.match(pattern)?.[1];
  if (found === undefined) throw new Error(`The build has no ${what} to preload`);
  return found;
}

export function withPreloads(headers: string, homeHtml: string, assets: readonly string[]): string {
  if (!headers.includes(REVALIDATED_PAGES)) throw new Error("_headers has no page rule to add preloads to");
  const css = requireMatch(homeHtml, /<link rel="stylesheet" href="([^"]+)"/, "stylesheet");
  const font = requireMatch(assets.join("\n"), /^(onest-latin-wght-normal\.[^.\n]+\.woff2)$/m, "Latin font");
  return headers.replace(
    REVALIDATED_PAGES,
    (rule) =>
      `${rule}  Link: <${css}>; rel=preload; as=style\n  Link: </_astro/${font}>; rel=preload; as=font; type=font/woff2; crossorigin\n`,
  );
}

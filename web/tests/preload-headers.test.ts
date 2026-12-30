import { expect, test } from "bun:test";
import { withPreloads } from "#src/lib/preload-headers.ts";

const headers = await Bun.file(new URL("../public/_headers", import.meta.url)).text();
const home = '<link rel="stylesheet" href="/_astro/pages.abc.css"><link rel="stylesheet" href="/_astro/extra.def.css">';
const assets = ["onest-latin-ext-wght-normal.x1.woff2", "onest-latin-wght-normal.y2.woff2", "pages.abc.css"];

test("preloads the shared stylesheet and the Latin font on pages only", () => {
  const result = withPreloads(headers, home, assets);
  const added = result.split("\n").filter((line) => line.startsWith("  Link: "));
  expect(added).toEqual([
    "  Link: </_astro/pages.abc.css>; rel=preload; as=style",
    "  Link: </_astro/onest-latin-wght-normal.y2.woff2>; rel=preload; as=font; type=font/woff2; crossorigin",
  ]);
  expect(result.split("\n\n")[0]).toContain(added.join("\n"));
  expect(result.replace(`${added.join("\n")}\n`, "")).toBe(headers);
});

test("fails the build when there is nothing to preload", () => {
  expect(() => withPreloads(headers, "", assets)).toThrow("no stylesheet");
  expect(() => withPreloads(headers, home, [])).toThrow("no Latin font");
  expect(() => withPreloads("", home, assets)).toThrow("no page rule");
});

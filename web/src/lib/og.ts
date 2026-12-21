import { color, readTheme, svgPaint } from "@hmziqrs/brand-core/color";
import paletteCss from "@hmziqrs/brand-core/palette.css?raw";
import type { Ctx } from "@hmziqrs/brand-core/social/parts";
import { settings, sizes } from "@hmziqrs/brand-core/social/settings";
import { signedCard, signedSite } from "@hmziqrs/brand-core/social/signed";
import systemCss from "@hmziqrs/brand-core/system.css?raw";
import { Resvg } from "@resvg/resvg-js";
import { createRequire } from "node:module";
import site from "../site.ts";

const require = createRequire(import.meta.url);

const ctx: Ctx = {
  Resvg,
  fontFiles: settings.fonts.map((file) => require.resolve(`@hmziqrs/brand-core/assets/fonts/${file}`)),
  color,
  svgPaint,
};
const theme = readTheme(`${paletteCss}\n${systemCss}`).dark;
const signer = signedSite({ url: site.url, name: site.name, maker: site.maker }, "Gf");

export function ogCard(title: string, lede?: string, path?: string): Response {
  const png = signedCard(ctx, theme, { ...sizes.og, site: signer, title, lede, path, rings: title, accent: !path });
  return new Response(new Uint8Array(png), { headers: { "content-type": "image/png" } });
}

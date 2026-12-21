import { hmziq } from "@hmziqrs/brand-core/presets/hmziq";
import { defineSite } from "@hmziqrs/brand-core/site";

export const repository = "https://github.com/freeoxide/gpui-form";

export default defineSite({
  preset: hmziq,
  id: "gpui-form",
  url: "https://gpui-form.freeoxide.com",
  trailingSlash: "always",
  lang: "en",
  name: "gpui-form",
  wordmark: "gpui-form",
  maker: "by freeoxide",
  tagline: "Typed forms for GPUI, derived from your Rust structs.",
  description:
    "Derive typed form state, component constructors, validation, and field paths for GPUI from ordinary Rust structs.",
  credit: false,
  signature: false,
  copyright: { holder: "freeoxide", href: "https://freeoxide.com" },
  firebase: false,
  github: repository,
  author: { name: "hmziqrs", symbol: "Hq", href: "https://github.com/hmziqrs" },
  nav: [
    { label: "Docs", href: "/docs/" },
    { label: "Blog", href: "/blog/" },
    { label: "Components", href: "/docs/components/" },
    { label: "Changelog", href: "/changelog/" },
  ],
  cta: { label: "Get started", href: "/docs/installation/" },
  footer: {
    variant: "calm",
    columns: [
      {
        title: "Documentation",
        links: [
          { label: "Introduction", href: "/docs/introduction/" },
          { label: "Installation", href: "/docs/installation/" },
          { label: "Quick start", href: "/docs/quick-start/" },
          { label: "Examples", href: "/docs/examples/" },
        ],
      },
      {
        title: "Community",
        links: [
          { label: "Blog", href: "/blog/" },
          { label: "Changelog", href: "/changelog/" },
          { label: "crates.io", href: "https://crates.io/crates/freeoxide-gpui-form", external: true },
          { label: "docs.rs", href: "https://docs.rs/freeoxide-gpui-form/", external: true },
          { label: "GitHub", href: repository, external: true },
        ],
      },
      {
        title: "Legal",
        links: [
          { label: "Privacy", href: "/privacy/" },
          { label: "Terms", href: "/terms/" },
          { label: "Contact", href: "/contact/" },
        ],
      },
    ],
  },
  socials: [
    { platform: "github", href: repository },
    { platform: "x", href: "https://x.com/hmziqrs" },
  ],
  feeds: { rss: "/feed.xml", title: "gpui-form releases" },
  sitemap: "/sitemap-index.xml",
  software: { applicationCategory: "DeveloperApplication", operatingSystem: "macOS, Linux" },
  og: { image: { src: "/og.png", width: 1200, height: 630, alt: "gpui-form: typed forms for GPUI" } },
  icons: { dir: "./icons" },
});

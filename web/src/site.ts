import { hmziq } from "@hmziqrs/brand-core/presets/hmziq";
import { defineSite } from "@hmziqrs/brand-core/site";

export const repository = "https://github.com/freeoxide/gpui-form";
export const installCommand = `cargo add --git ${repository} freeoxide-gpui-form`;

export default defineSite({
  preset: hmziq,
  id: "gpui-form",
  url: "https://gpui-form.freeoxide.com",
  trailingSlash: "always",
  lang: "en",
  name: "gpui-form",
  wordmark: "gpui-form",
  tagline: "Typed forms for GPUI, derived from your Rust structs.",
  description:
    "Derive typed form state, component constructors, validation, and field paths for GPUI from ordinary Rust structs.",
  copyright: { holder: "freeoxide", href: "https://freeoxide.com" },
  firebase: false,
  github: repository,
  author: {
    name: "hmziqrs",
    symbol: "Hq",
    href: "https://hmziq.rs",
    socials: [
      { platform: "github", href: "https://github.com/hmziqrs" },
      { platform: "x", href: "https://x.com/hmziqrs", handle: "hmziqrs" },
    ],
  },
  nav: [
    { label: "Docs", href: "/docs/" },
    { label: "Blog", href: "/blog/" },
    { label: "Changelog", href: "/changelog/" },
  ],
  cta: { label: "Get started", href: "/docs/installation/" },
  footer: {
    command: installCommand,
    columns: [
      {
        title: "Documentation",
        links: [
          { label: "Installation", href: "/docs/installation/" },
          { label: "Quick start", href: "/docs/quick-start/" },
          { label: "Components", href: "/docs/components/" },
          { label: "Validation", href: "/docs/validation/" },
          { label: "Examples", href: "/docs/examples/" },
          { label: "Changelog", href: "/changelog/" },
          { label: "Blog", href: "/blog/" },
        ],
      },
      {
        title: "Community",
        links: [
          { label: "GitHub", href: repository },
          { label: "Issues", href: `${repository}/issues` },
          { label: "crates.io", href: "https://crates.io/crates/freeoxide-gpui-form" },
          { label: "docs.rs", href: "https://docs.rs/freeoxide-gpui-form/" },
          { label: "hmziq.rs", href: "https://hmziq.rs" },
        ],
      },
      {
        title: "Legal",
        links: [
          { label: "Privacy", href: "/privacy/" },
          { label: "Terms", href: "/terms/" },
          { label: "Contact", href: "/contact/" },
          { label: "MIT license", href: `${repository}/blob/master/LICENSE-MIT` },
          { label: "Apache 2.0 license", href: `${repository}/blob/master/LICENSE-APACHE` },
        ],
      },
    ],
  },
  socials: [
    { platform: "github", href: repository },
    { platform: "x", href: "https://x.com/hmziqrs", handle: "hmziqrs" },
  ],
  feeds: { rss: "/feed.xml", title: "gpui-form releases" },
  sitemap: "/sitemap-index.xml",
  software: { applicationCategory: "DeveloperApplication", operatingSystem: "macOS, Linux" },
  og: { image: { src: "/og.png", width: 1200, height: 630, alt: "gpui-form: typed forms for GPUI" } },
  icons: { dir: "./icons" },
});

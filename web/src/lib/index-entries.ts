import type { SiteEntry } from "@hmziqrs/brand-core/site-index";
import site, { repository } from "#src/site.ts";
import { locale, publishedDocs } from "#src/lib/docs.ts";
import { installNote, installSnippet, quickStart } from "#src/lib/examples.ts";
import { publishedPosts } from "#src/lib/posts.ts";
import { changelog, changelogDescription } from "#src/lib/release.ts";

const homeBody = [
  site.description ?? "",
  "## Install",
  installNote,
  `\`\`\`toml\n${installSnippet}\n\`\`\``,
  "## Quick start",
  `\`\`\`rust\n${quickStart}\n\`\`\``,
  `Source: ${repository}`,
].join("\n\n");

const pages: readonly Pick<SiteEntry, "slug" | "title" | "description" | "path" | "body">[] = [
  { slug: "", title: site.name, description: site.description, path: "/", body: homeBody },
  {
    slug: "blog",
    title: "Blog",
    description: "Architecture notes and release guides for gpui-form.",
    path: "/blog/",
    body: "",
  },
  {
    slug: "changelog",
    title: "Changelog",
    description: changelogDescription,
    path: "/changelog/",
    body: changelog.replace(/^# .*\n/, ""),
  },
  { slug: "contact", title: "Contact", description: "Where to report bugs and ask.", path: "/contact/", body: "" },
  { slug: "privacy", title: "Privacy", description: "What this site processes.", path: "/privacy/", body: "" },
  { slug: "terms", title: "Terms", description: "Terms for the site and software.", path: "/terms/", body: "" },
];

export async function siteEntries(): Promise<SiteEntry[]> {
  const [docs, posts] = await Promise.all([publishedDocs(), publishedPosts()]);
  return [
    ...pages.map((page) => ({ ...page, kind: "page", locales: [locale] })),
    ...posts.map(({ id, data, body }) => ({
      slug: `blog/${id}`,
      kind: "post",
      title: data.title,
      description: data.description,
      path: `/blog/${id}/`,
      locales: [locale],
      body: body ?? "",
      date: data.date,
      tags: data.tags,
      section: data.category,
    })),
    ...docs.map(({ id, data, body }) => ({
      slug: `docs/${id}`,
      kind: "docs",
      title: data.title,
      description: data.lede,
      path: `/docs/${id}/`,
      locales: [locale],
      body: body ?? "",
      section: data.group,
      order: data.order,
    })),
  ];
}

import { getCollection, type CollectionEntry } from "astro:content";
import {
  docsForLocale,
  docsSearchItems,
  docsSiteFromEntries,
  type DocsSearchItem,
  type DocsSiteData,
} from "@hmziqrs/brand-core/docs-reference";
import site, { repository } from "#src/site.ts";

export const locale = "en";

export const docsPath = (id: string): string => `/docs/${id}/`;

export async function publishedDocs(): Promise<CollectionEntry<"docs">[]> {
  const entries = await getCollection("docs", ({ data }) => !data.draft);
  return entries.toSorted((a, b) => a.data.order - b.data.order);
}

async function build(): Promise<DocsSiteData> {
  const entries = await publishedDocs();
  return docsSiteFromEntries(
    entries.map(({ id, data }) => ({
      id,
      locale,
      slugPath: id,
      filePath: `${id}.md`,
      data: { title: data.title, lede: data.lede, section: data.group, order: data.order, draft: data.draft },
    })),
    {
      product: site.name,
      base: site.url,
      github: repository,
      branch: "master",
      contentDir: "web/src/content/docs",
      locales: [locale],
      trailingSlash: site.trailingSlash,
    },
  );
}

let cached: Promise<DocsSiteData> | undefined;

export function docsSite(): Promise<DocsSiteData> {
  cached ??= build();
  return cached;
}

export async function searchItems(): Promise<DocsSearchItem[]> {
  const { order, pages } = docsForLocale(await docsSite(), locale);
  const ordered = order.flatMap((slug) => pages[slug] ?? []);
  return docsSearchItems(ordered, locale, ({ slug }) => docsPath(slug));
}

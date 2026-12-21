import { docsSiteFromEntries, type DocsSiteData } from "@hmziqrs/brand-core/docs-reference";
import { getCollection, type CollectionEntry } from "astro:content";
import site, { repository } from "../site.ts";

export const locale = "en";

export async function publishedDocs(): Promise<CollectionEntry<"docs">[]> {
  const entries = await getCollection("docs", ({ data }) => !data.draft);
  return entries.toSorted((a, b) => a.data.order - b.data.order);
}

export async function docsSite(): Promise<DocsSiteData> {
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
    },
  );
}

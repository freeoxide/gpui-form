import { parseMarkdown } from "@hmziqrs/brand-core/markdown/extract";
import { artFor } from "@hmziqrs/brand-core/motion/line-art";
import type { PostItem } from "@hmziqrs/brand-core/vocabulary";
import { getCollection, type CollectionEntry } from "astro:content";

export async function publishedPosts(): Promise<CollectionEntry<"blog">[]> {
  const all = await getCollection("blog", ({ data }) => !data.draft);
  return all.toSorted((a, b) => new Date(b.data.date).valueOf() - new Date(a.data.date).valueOf());
}

export async function toPostItem(entry: CollectionEntry<"blog">): Promise<PostItem> {
  const { id, data, body } = entry;
  const { minutes } = await parseMarkdown(body ?? "");
  return {
    title: data.title,
    summary: data.description,
    date: new Date(data.date).toISOString(),
    topic: data.category,
    tags: data.tags,
    href: `/blog/${id}/`,
    minutes,
    art: artFor(id),
  };
}

export async function postItems(): Promise<PostItem[]> {
  return Promise.all((await publishedPosts()).map(toPostItem));
}

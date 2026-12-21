import { createDocsSchema } from "@hmziqrs/brand-core/content-schemas";
import { defineCollection } from "astro:content";
import { glob } from "astro/loaders";

const docs = defineCollection({
  loader: glob({ pattern: "**/*.md", base: "./src/content/docs" }),
  schema: createDocsSchema(),
});

export const collections = { docs };

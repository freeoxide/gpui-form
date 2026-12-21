import { llmsSectionsFromIndex, llmsText } from "@hmziqrs/brand-core/llms";
import type { APIRoute } from "astro";
import { locale } from "../lib/docs.ts";
import { installSnippet } from "../lib/examples.ts";
import { siteEntries } from "../lib/index-entries.ts";
import site from "../site.ts";

export const GET: APIRoute = async () => {
  const sections = llmsSectionsFromIndex(await siteEntries(), { locale });
  return new Response(
    llmsText({
      name: site.name,
      description: site.description,
      url: site.url,
      sections: [{ title: "Install", note: `\`\`\`toml\n${installSnippet}\n\`\`\`` }, ...sections],
    }),
    { headers: { "content-type": "text/plain; charset=utf-8" } },
  );
};

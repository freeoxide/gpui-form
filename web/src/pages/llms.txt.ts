import { llmsSectionsFromIndex, llmsText } from "@hmziqrs/brand-core/llms";
import type { APIRoute } from "astro";
import { locale } from "#src/lib/docs.ts";
import { installSnippet } from "#src/lib/examples.ts";
import { siteEntries } from "#src/lib/index-entries.ts";
import site from "#src/site.ts";

export const GET: APIRoute = async () => {
  const sections = llmsSectionsFromIndex(await siteEntries(), { locale });
  return new Response(
    llmsText({
      name: site.name,
      description: site.description,
      url: site.url,
      trailingSlash: site.trailingSlash,
      sections: [{ title: "Install", note: `\`\`\`toml\n${installSnippet}\n\`\`\`` }, ...sections],
    }),
    { headers: { "content-type": "text/plain; charset=utf-8" } },
  );
};

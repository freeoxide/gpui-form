import { llmsSectionsFromIndex, llmsText } from "@hmziqrs/brand-core/llms";
import type { APIRoute } from "astro";
import { locale } from "#src/lib/docs.ts";
import { installNote, installSnippet } from "#src/lib/examples.ts";
import { siteEntries } from "#src/lib/index-entries.ts";
import site from "#src/site.ts";

const twinsNote =
  "The home page has Markdown at /index.md and plain text at /index.txt. Each docs page, each blog post and the changelog have both at the same address, with .md or .txt instead of the trailing slash.";

export const GET: APIRoute = async () => {
  const sections = llmsSectionsFromIndex(await siteEntries(), { locale, twinsNote });
  return new Response(
    llmsText({
      name: site.name,
      description: site.description,
      url: site.url,
      trailingSlash: site.trailingSlash,
      sections: [{ title: "Install", note: `${installNote}\n\n\`\`\`toml\n${installSnippet}\n\`\`\`` }, ...sections],
    }),
    { headers: { "content-type": "text/plain; charset=utf-8" } },
  );
};

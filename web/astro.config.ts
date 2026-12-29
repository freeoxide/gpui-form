import brand from "@hmziqrs/brand-astro/integration";
import { defineConfig } from "astro/config";
import site from "./src/site.ts";

export default defineConfig({
  site: site.url,
  output: "static",
  trailingSlash: "always",
  prefetch: { defaultStrategy: "hover" },
  devToolbar: { enabled: false },
  integrations: [
    brand({
      site: "./src/site.ts",
      check: "error",
      search: true,
      fonts: { sans: true, mono: true, arabic: false },
    }),
  ],
  vite: {
    build: {
      assetsInlineLimit: (filePath) => (filePath.endsWith(".woff2") || filePath.endsWith(".woff") ? false : undefined),
    },
  },
});

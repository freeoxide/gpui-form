import { defineConfig } from "cf/config";

export default defineConfig({
  worker: {
    name: "gpui-form",
    compatibilityDate: "2026-11-01",
    domains: ["gpui-form.freeoxide.com"],
    workersDev: false,
    previewUrls: true,
    assets: {
      htmlHandling: "force-trailing-slash",
      notFoundHandling: "404-page",
    },
  },
});

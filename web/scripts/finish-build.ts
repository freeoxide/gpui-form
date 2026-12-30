import { readdir, rm } from "node:fs/promises";
import { join } from "node:path";
import { withPreloads } from "#src/lib/preload-headers.ts";

const dist = join(import.meta.dir, "..", "dist");
const headers = Bun.file(join(dist, "_headers"));
const home = await Bun.file(join(dist, "index.html")).text();
await Bun.write(headers, withPreloads(await headers.text(), home, await readdir(join(dist, "_astro"))));

const unusedSearchUi = /^pagefind-(?:ui|component-ui|modular-ui|highlight)\./;
const searchFiles = await readdir(join(dist, "pagefind"));
await Promise.all(
  searchFiles.filter((name) => unusedSearchUi.test(name)).map((name) => rm(join(dist, "pagefind", name))),
);

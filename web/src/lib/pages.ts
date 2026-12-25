import { standardContactPage, standardLegalDocs, standardNotFoundPage } from "@hmziqrs/brand-core/pages";
import type { StandardPagesInput } from "@hmziqrs/brand-core/pages";
import { twinPath } from "@hmziqrs/brand-core/site-index";
import { pagesMessages } from "#brand/pages.ts";
import { privacy_contact } from "$paraglide/messages/privacy_contact.js";
import { terms_contact } from "$paraglide/messages/terms_contact.js";
import site, { repository } from "#src/site.ts";

const input: StandardPagesInput = {
  siteName: site.name,
  siteUrl: site.url,
  updated: "2026-12-21",
  githubUrl: repository,
  trailingSlash: site.trailingSlash,
};

// why: the kit's contact lines embed an email address and this project takes contact through GitHub issues.
const messages: typeof pagesMessages = {
  ...pagesMessages,
  privacyContactBody: privacy_contact,
  termsContactBody: terms_contact,
};

export const legalDocs = standardLegalDocs(input, messages);
export const contactPage = standardContactPage(input, pagesMessages);
export const notFoundPage = standardNotFoundPage(input, pagesMessages, {
  pages: [
    { title: "Installation", dek: "Add the crates and pick features", meta: "", href: "/docs/installation/" },
    { title: "Quick start", dek: "Derive a first form", meta: "", href: "/docs/quick-start/" },
    { title: "Component reference", dek: "Every component attribute", meta: "", href: "/docs/components/" },
    { title: "Changelog", dek: "What each release changed", meta: "", href: "/changelog/" },
  ],
});
export const headTitle = (page: string): string => (page.includes(site.name) ? page : `${page} · ${site.name}`);
export const twinsFor = (path: string) => ({ md: twinPath(path, ".md"), txt: twinPath(path, ".txt") });

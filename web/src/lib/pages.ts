import { standardContactPage, standardLegalDocs, standardNotFoundPage } from "@hmziqrs/brand-core/pages";
import type { StandardPagesInput } from "@hmziqrs/brand-core/pages";
import { pagesMessages } from "#brand/pages.ts";
import { privacy_contact } from "$paraglide/messages/privacy_contact.js";
import { terms_contact } from "$paraglide/messages/terms_contact.js";
import site, { repository } from "../site.ts";

const input: StandardPagesInput = {
  siteName: site.name,
  siteUrl: site.url,
  updated: "2026-12-21",
  githubUrl: repository,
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
    { title: "Quick start", dek: "Derive a first form", meta: "", href: "/docs/quick-start/" },
    { title: "Component reference", dek: "Every component attribute", meta: "", href: "/docs/components/" },
    { title: "Changelog", dek: "What each release changed", meta: "", href: "/changelog/" },
  ],
});
export const headTitle = (page: string) => `${page} · ${site.name}`;

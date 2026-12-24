import { changelogSummary, parseChangelog, releaseSummary } from "@hmziqrs/brand-core/changelog";
import type { FeedItem } from "@hmziqrs/brand-core/feed";
import markdown from "../../../CHANGELOG.md?raw";
import { brandkit_kit_changelog_latest_release } from "$paraglide/messages/brandkit_kit_changelog_latest_release.js";
import site from "#src/site.ts";

// why: the parser titles a release with the first wrapped line of its intro, which cuts sentences in half.
export const releases = parseChangelog(markdown).map((release) => ({ ...release, title: undefined }));

export const changelog = markdown;

export const changelogDescription =
  "Release notes for every gpui-form version, newest first, with what was added, changed, and removed.";
const { latest } = changelogSummary(markdown);
if (!latest) throw new Error("CHANGELOG.md has no released version.");

export const latestVersion = latest.v;
export const footer = {
  status: { label: `${brandkit_kit_changelog_latest_release()} v${latestVersion}`, href: "/changelog/" },
};

export const releaseItems: FeedItem[] = releases.map((release) => ({
  title: `${site.name} ${release.v}`,
  link: `${site.url}/changelog/#v${release.v}`,
  description: releaseSummary(release),
  date: release.date,
}));

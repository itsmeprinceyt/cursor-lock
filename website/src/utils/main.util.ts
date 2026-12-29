/**
 * Central place for every outbound link and shared site detail.
 * Update a URL or version here and it changes everywhere on the website.
 */

export const LINKS = {
  /** Public website URL — used for canonical/social metadata and the footer link. */
  website: "https://cursor-lock.vercel.app",

  /** GitHub repository — used by “View source”, the open-source pill, and “Read the source”. */
  githubRepo: "https://github.com/itsmeprinceyt/cursor-lock",

  /** GitHub releases page. */
  githubReleases: "https://github.com/itsmeprinceyt/cursor-lock/releases",

  /** Direct download for the latest Windows build. */
  downloadWindows:
    "https://github.com/itsmeprinceyt/cursor-lock/releases/download/latest/Cursor.Lock.exe",

  /** Author links. */
  authorWebsite: "https://www.itsmeprince.com",
  authorGithub: "https://github.com/itsmeprinceyt",
} as const;

/** Public site URL — always the hosted production site. */
export const SITE_URL = LINKS.website;

export const SITE = {
  name: "Cursor Lock",
  version: "v2.0",
  downloadSize: "12.9 MB",
  authorName: "itsmeprinceyt",
  authorHandle: "@itsmeprinceyt",
} as const;

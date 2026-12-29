import {
  ArrowDownIcon,
  ArrowUpRightIcon,
  CursorIcon,
  GitHubIcon,
  LogoMark,
  WindowsIcon,
} from "@/app/(components)/icons";
import { LockDemo } from "@/app/(components)/lock-demo";
import { LINKS, SITE } from "@/utils/main.util";

const highlights = [
  {
    title: "Any display",
    text: "3, 5, or more monitors",
  },
  {
    title: "Edge-safe",
    text: "5–50 px safety border",
  },
  {
    title: "Rust-fast",
    text: "Rebuilt in Rust for speed",
  },
] as const;

export default function Home() {
  return (
    <main className="hero" id="top">
      <div className="backdrop" aria-hidden="true">
        <span className="backdrop-grid" />
        <span className="backdrop-glow backdrop-glow-amber" />
        <span className="backdrop-glow backdrop-glow-ember" />
        <CursorIcon className="backdrop-cursor" />
      </div>

      <header className="site-header">
        <a className="brand" href="#top" aria-label="Cursor Lock, back to top">
          <LogoMark className="brand-mark" />
          <span className="brand-name">Cursor Lock</span>
          <span className="brand-version">{SITE.version}</span>
        </a>

        <nav className="site-nav" aria-label="Primary">
          <a
            className="nav-source"
            href={LINKS.githubRepo}
            target="_blank"
            rel="noopener noreferrer"
            aria-label="View source on GitHub"
          >
            <GitHubIcon />
            <span>View source</span>
            <ArrowUpRightIcon className="nav-arrow" />
          </a>
          <a className="nav-download" href={LINKS.downloadWindows}>
            <WindowsIcon />
            <span>Download</span>
          </a>
        </nav>
      </header>

      <section className="hero-inner" aria-labelledby="hero-title">
        <div className="hero-copy">
          <a
            className="oss-pill"
            href={LINKS.githubRepo}
            target="_blank"
            rel="noopener noreferrer"
          >
            <span className="oss-pulse" aria-hidden="true" />
            <span>Open source on GitHub</span>
            <ArrowUpRightIcon />
          </a>

          <h1 id="hero-title" className="hero-title">
            <span>One pointer.</span>
            <span className="hero-title-accent">Any monitor.</span>
          </h1>

          <p className="hero-lede">
            Cursor Lock keeps your mouse on the display where your game is
            running — whether you have <strong>three monitors or five.</strong>{" "}
            Pick a program, press start, and your cursor stays exactly where it
            belongs.
          </p>

          <div className="hero-actions">
            <a className="button button-primary" href={LINKS.downloadWindows}>
              <WindowsIcon className="button-icon" />
              <span className="button-copy">
                <strong>Download for Windows</strong>
                <small>{SITE.downloadSize} · Free</small>
              </span>
              <ArrowDownIcon className="button-end" />
            </a>

            <a
              className="button button-secondary"
              href={LINKS.githubRepo}
              target="_blank"
              rel="noopener noreferrer"
            >
              <GitHubIcon className="button-icon" />
              <span className="button-copy">
                <strong>Read the source</strong>
                <small>Browse the repository</small>
              </span>
              <ArrowUpRightIcon className="button-end" />
            </a>
          </div>

          <ul className="highlights" aria-label="Cursor Lock highlights">
            {highlights.map((item, index) => (
              <li className="highlight" key={item.title}>
                <span className="highlight-number" aria-hidden="true">
                  0{index + 1}
                </span>
                <div className="highlight-copy">
                  <strong>{item.title}</strong>
                  <span>{item.text}</span>
                </div>
              </li>
            ))}
          </ul>
        </div>

        <div className="hero-visual">
          <span className="visual-aura" aria-hidden="true" />
          <span className="visual-ring visual-ring-one" aria-hidden="true" />
          <span className="visual-ring visual-ring-two" aria-hidden="true" />

          <div className="visual-pill" aria-hidden="true">
            <span className="visual-pill-dot" />
            Built for Windows 10 &amp; 11
          </div>

          <LockDemo />
        </div>
      </section>

      <footer className="hero-footer">
        <span className="footer-credit">
          © 2026 <a href={LINKS.website}>Cursor Lock</a> · by{" "}
          <a
            href={LINKS.authorWebsite}
            target="_blank"
            rel="noopener noreferrer"
          >
            {SITE.authorHandle}
          </a>
        </span>
        <span className="footer-note">
          No sign-up. No account. Just a pointer that stays put.
        </span>
      </footer>
    </main>
  );
}

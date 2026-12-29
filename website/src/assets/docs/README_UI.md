# Cursor Lock — UI Style Guide

A self-contained description of the website's visual language so a new project can reproduce the same look. Pair this file with `src/app/globals.css` for the exact implementation.

---

## 1. Design Intent

**Mood:** dark warm-stone "editorial tech" — a near-black stone canvas with a single warm amber accent, crisp off-white type, thin hairline borders, mono technical micro-labels, and soft amber glows. Think premium native desktop tool + restrained marketing page. Calm, spacious, precise.

**Core rules**

- One accent hue only: **amber**. Everything else is warm-neutral stone / off-white / muted taupe. Never introduce blue, purple, or cool grays.
- Dark theme only (`color-scheme: dark`); the page never switches to light.
- Surfaces are layered warm blacks (`#0c0a09` → `#221e1b`), separated by hairline borders, not heavy fills.
- Borders and dividers are translucent off-white (`rgba(250, 248, 244, 0.08)` / `0.14`), never solid gray.
- Micro-labels are uppercase Geist Mono, tiny (8.5–10px), wide letter-spacing, muted.
- Headlines mix a tight geometric sans (Geist) with an elegant italic serif accent (Instrument Serif) filled with an amber gradient.
- Depth comes from amber radial glows, soft black drop shadows, and subtle inset highlights — not flat boxes.
- Motion is slow, soft, and sparse: gentle hover lifts, a pulse ring, a breathing status dot, monitors fading up, a cursor drifting inside the safe frame. Always respect `prefers-reduced-motion`.
- Rounded "app window" radii (10–24px) with pill shapes (999px) for badges and chips.

---

## 2. Stack & Fonts

- **Framework:** Next.js 16 (App Router, `src/app`), React 19, TypeScript.
- **Fonts (via CSS variables on `<html>`):**
  - `--font-geist-sans` → **Geist Sans** — body, headings, buttons. Fallback `"Segoe UI", sans-serif`.
  - `--font-geist-mono` → **Geist Mono** — micro-labels, numbers, metadata, pill text. Fallback `monospace`.
  - `--font-instrument-serif` → **Instrument Serif** (400, italic) — the gradient hero accent line. Fallback `Georgia, serif`.
- **Body:** `margin: 0; background: var(--bg); color: var(--text);` antialiased, `text-rendering: optimizeLegibility`.
- Links inherit color, no underline; buttons/inputs inherit font.

---

## 3. Color Palette

### CSS tokens (`:root`)

| Token | Value | Use |
| --- | --- | --- |
| `--bg` | `#0c0a09` | Page background, scrollbar track |
| `--bg-soft` | `#12100e` | Slightly lifted background |
| `--surface` | `#171412` | Card surface |
| `--surface-2` | `#1c1917` | Raised surface |
| `--surface-3` | `#221e1b` | Highest surface |
| `--line` | `rgba(250, 248, 244, 0.08)` | Hairline borders / dividers |
| `--line-strong` | `rgba(250, 248, 244, 0.14)` | Emphasized borders (nav download, secondary button, window rule) |
| `--text` | `#faf8f4` | Primary off-white text |
| `--text-soft` | `#c8c1b8` | Secondary text, nav link, footer credit link |
| `--muted` | `#8f887f` | Muted labels, captions |
| `--muted-2` | `#6f6962` | Faintest text (footer note, scale ends) |
| `--amber` | `#f1c58c` | Primary accent — badges, dots, slider, highlights, focus |
| `--amber-bright` | `#ffd9aa` | Brighter accent (range value, app icon) |
| `--amber-deep` | `#d99d63` | Deeper accent (highlight numbers, gradient end) |
| `--green` | `#7ee2a0` | Status / live / "hard lock active" only |
| `--range-fill` | `33.33%` | Slider filled-track percentage (set inline) |

### Additional literal colors used in components

- **Hero lede:** `#b2aba2`; **lede `<strong>`:** `#f5f0e8`, weight 550.
- **Hero accent gradient:** `linear-gradient(105deg, #ffe2bb 4%, #f1c58c 50%, #dc9f64 100%)` clipped to text.
- **Primary button:** bg `#f4eee4`, text `#17120d`, hover bg `#fffaf1`; inner top highlight `rgba(255,255,255,0.8)`; amber-tinted shadow `rgba(244, 222, 190, 0.5)`.
- **Selected segmented button:** bg `#f0e9df`, text `#17120e`.
- **Text selection:** bg `var(--amber)`, text `#17110b`.
- **App window bg:** `#110f0d` with top sheen `rgba(255,255,255,0.035)`; border `rgba(250,248,244,0.13)`; radius 24px.
- **Map panel bg:** `#0e0c0b`; **deck card bg:** `#161311` with top sheen.
- **Window controls:** chips `rgba(250,248,244,0.045)` with icon color `#8a837a` / `#a39b91`.
- **Monitor screen:** bg `#12100e`, border `#342f2a` (2px), target border `#8d7154` + amber glow.
- **Monitor stand gradient:** `#26221f → #3e3832 → #26221f`; base `#3d3731`.
- **Idle mini-window:** `rgba(250,248,244,0.035)` bg, lines `rgba(250,248,244,0.14)` (first line amber 36%).
- **Game art gradient:** `#6f4530 0% → #4a2b20 30% → #211715 64% → #0e0c0b 100%`; back ridge `#3b2822`, front ridge `#151110`, sun `#ffe6b9` core → `rgba(255,205,138,0.72)` → transparent.
- **Safe frame:** dashed `rgba(255, 203, 145, 0.85)`, fill `rgba(255, 183, 106, 0.045)`.
- **Cursor marker:** fill `#fff4df`, stroke `#24150c`; ping ring `rgba(255, 203, 145, 0.65)`.
- **Scrollbar:** thumb `#3f3832`, hover `#8f7258`, active `var(--amber)`; Firefox `#6a5847 var(--bg)`.

### Canonical translucent fills

- Card/pill tint: `rgba(250, 248, 244, 0.035)` – `0.065`
- Hover tint: `rgba(250, 248, 244, 0.06)` – `0.10`
- Amber border hover: `rgba(241, 197, 140, 0.30)`
- Amber badge: border `rgba(241, 197, 140, 0.17)`, bg `rgba(241, 197, 140, 0.08)`
- Amber glow: `rgba(241, 168, 92, 0.19)` (outer) / `rgba(180, 105, 55, 0.075)` (mid)
- Green status glow: `rgba(126, 226, 160, 0.10)` ring, `0.7–0.75` dot shadow.

---

## 4. Typography

| Element | Font | Size | Weight | Case / spacing | Notes |
| --- | --- | --- | --- | --- | --- |
| Hero H1 line 1 | Geist Sans | `clamp(3.55rem, 6.25vw, 6.55rem)` | 600 | `-0.058em`, line-height 0.94 | Off-white `--text`, `text-wrap: balance` |
| Hero H1 accent | Instrument Serif italic | `1.085em` of H1, `clamp(3.35rem, 16.4vw, 5.2rem)` on ≤640 | 400 | `-0.028em`, line-height 0.9 | Amber gradient clipped text, `white-space: nowrap`, margin-left `-0.04em` |
| Hero lede | Geist Sans | `clamp(1rem, 1.2vw, 1.125rem)` | 400 | `-0.005em`, line-height 1.66 | `#b2aba2`, max-width 590px, `text-wrap: pretty` |
| Brand name | Geist Sans | 15px (14px ≤640) | 600 | `-0.015em` | — |
| Version badge | Geist Mono | 9px | 500 | `0.05em` | Amber pill, hidden ≤640 |
| Nav links | Geist Sans | 13.5px / 13px | 500 / 600 | — | — |
| Pill / buttons | Geist Sans | 12px pill, 14–14.5px buttons | 500 / 600 | — | — |
| Button sublabel | Geist Mono | 9.5px | 400 | `0.015em`, opacity 0.62 | — |
| Highlights | Geist Sans | 12.5px strong / 11.5px span (11.5/10.5 ≤640) | 600 / 400 | — | — |
| Highlight number | Geist Mono | 9.5px | 400 | `0.05em` | `--amber-deep`, hidden 460–1180 except ≤460 |
| Micro-label | Geist Mono | 9px (8.5px deck) | 500 | `0.13em` uppercase, line-height 1.3 | `--muted` |
| Window preview | Geist Mono | 9px | 400 | `0.1em` uppercase | `--muted`, hidden ≤640 |
| Stage meta | Geist Mono | 8.5px (7.5 ≤640) | 400/500 | `0.06em` uppercase | — |
| Monitor label | Geist Mono | 8px (7px ≤640) | 400/600 | `0.09em` uppercase | `--muted-2`; target = `--amber` |
| Display chip | Geist Mono | 7.5px (6.5px ≤640) | 500/700 | `0.04em` | Target chip = amber bg, dark text |
| Footer | Geist Mono | 9.5px (8.5px ≤640) | 400 | `0.025em`, line-height 1.5 | `--muted` |

---

## 5. Layout & Spacing

- **Page shell (`.hero`):** `min-height: 100svh`, flex column, `padding: 0 clamp(22px, 4.25vw, 72px)`, `overflow: hidden`, `isolation: isolate`, relative. Content is centered via inner `max-width: 1360px`.
- **Header:** flex space-between, `min-height: 84px` (76 ≤980, 68 ≤640, 72 on short desktop), max-width 1360, gap 24.
- **Hero grid (`.hero-inner`):** 2 columns `minmax(0, 1.03fr) minmax(0, 0.97fr)`, align center, gap `clamp(34px, 5vw, 86px)`, `margin: auto` to center vertically, padding `clamp(28px, 3.8vh, 52px) 0 clamp(24px, 3.8vh, 50px)`. Collapses to 1 column ≤980.
- **Copy column:** flex column, align start, `max-width: 680px`.
- **Hero visual:** `max-width: 620px` (660 ≤980), `justify-self: end` (center ≤980).
- **Footer:** flex space-between, `min-height: 58px`, max-width 1360, top hairline, padding 14 0 16.

### Radius scale

`999px` pills · `24px` app window (20 ≤640) · `17px` map panel (14 ≤640) · `16px` buttons + deck cards (14 ≤640) · `12px` nav download · `11px` segmented control · `10px` nav source / brand / app icon (9 ≤640) · `8px` segmented buttons · `7px` window controls + monitor screens (6 ≤640) · `4px` display chips, idle window, safe frame.

### Spacing rhythm

- Vertical gaps in copy use `clamp()` tied to `vh` (e.g. pill margin-bottom `clamp(22px, 3vh, 34px)`, lede margin-top `clamp(22px, 3vh, 30px)`, actions `clamp(26px, 3.5vh, 36px)`, highlights `clamp(30px, 4.2vh, 44px)`) so the hero fits one viewport.
- Header/footer hairlines and highlight dividers: 1px `var(--line)`.
- Buttons: `min-height: 64px`, padding `10px 16px 10px 18px`, gap 12, icon 20px, end icon 16px.
- App window internals: body padding 14 (11 short desktop, 10 ≤640), gap 12 (10 mobile); map head padding 15 16 12; map stage padding 12 18 14; deck card padding 14 15 13.

---

## 6. Backdrop & Atmosphere

Layers inside `.backdrop` (`position:absolute; inset:0; z-index:-1; pointer-events:none`):

1. **Grid (`.backdrop-grid`)** — 76px × 76px square grid, lines `rgba(250,248,244,0.045)`, opacity 0.55, radial mask `ellipse 72% 76% at 69% 47%` fading to transparent at 73% (on ≤980: `ellipse 90% 62% at 62% 48%` → 80%).
2. **Amber glow (`.backdrop-glow-amber`)** — 900×900 circle top-right (`top:-330px; right:-180px`), radial gradient `rgba(241,168,92,0.19) → rgba(180,105,55,0.075) 38% → transparent 68%`, blur 24px. Repositioned ≤980 to `top:18%; right:-36%`.
3. **Ember glow (`.backdrop-glow-ember`)** — 640×640 bottom-left, `rgba(170,112,78,0.11)` → transparent 68%.
4. **Cursor watermark (`.backdrop-cursor`)** — giant cursor SVG at `top:47%; right:-4.5vw`, width `clamp(320px, 38vw, 640px)`, color `rgba(241,197,140,0.04)`, rotated -7°, soft drop shadow. On ≤980: `top:64%; right:-16vw; width:68vw`.

The hero-visual adds its own **aura** (radial amber glow blurred 18px) and **two thin amber rings** (122% and 82% circles, borders 0.10 / 0.065 alpha) behind the app window.

---

## 7. Components

### 7.1 Header

- **Brand:** logo mark 34px (31 ≤640, amber rounded-square cursor SVG with dark glyph) + "Cursor Lock" + version pill `v2.0` (mono 9px amber on amber-tint, border amber 17%, hidden ≤640). Gap 11 (9 ≤640).
- **Nav source link:** GitHub icon 17px + "View source" + diagonal arrow 13px. Padding `10px 12px`, radius 10, text `--text-soft` 13.5px/500. Hover: bg `rgba(250,248,244,0.04)`, text `--text`, arrow turns amber and shifts `(2px,-2px)`. Hidden text + arrow ≤640 (icon only, padding 10).
- **Nav download:** Windows icon 14px + "Download". Padding `10px 16px`, radius 12, border `--line-strong`, bg `rgba(250,248,244,0.06)`, 13px/600, `backdrop-filter: blur(10px)`. Hover: amber border 32%, bg 0.10, `translateY(-1px)`.

### 7.2 Open-source pill

`.oss-pill`: inline-flex, gap 9, padding `7px 12px 7px 11px`, radius 999, border `--line`, vertical gradient `rgba(250,248,244,0.06) → 0.025`, `--text-soft` 12px/500. Contains **pulse dot** (7px green `--green`, 3px green halo, animated `:after` ring `pulse-ring 2.6s ease-out infinite` from scale 0.55/opacity 0.8 → scale 1.85/opacity 0), text, diagonal arrow 12px `--muted`. Hover: amber border 30%, bg 0.055, text `--text`, lift -1px, arrow amber + `(1px,-1px)`.

### 7.3 Hero CTA buttons

Base `.button`: inline-flex, gap 12, min-height 64, padding `10px 16px 10px 18px`, radius 16, overflow hidden, isolation isolate, transition transform `0.22s cubic-bezier(0.2,0.8,0.2,1)` + colors. Layout: icon · copy stack (strong + mono small) · end arrow pushed by `margin-left: 10px`.

- **Primary:** bg `#f4eee4`, dark text `#17120d`, warm shadow `0 16px 40px -18px rgba(244,222,190,0.5)` + inset top highlight. A `::before` white gradient sheen sits at `translateX(-120%)` and sweeps to `+120%` over 0.7s on hover. Hover: bg `#fffaf1`, stronger glow, lift -2px, end arrow `translateY(2px)` opacity 1.
- **Secondary:** transparent tint `rgba(250,248,244,0.035)`, border `--line-strong`, blur 10px, light text. Hover: amber border 30%, bg 0.065, lift -2px, end arrow amber + `(2px,-2px)`.

### 7.4 Highlights strip

3-column grid (`repeat(3, minmax(0,1fr))`), top border `--line`, padding-top 20. Each item: mono index number (`01`/`02`/`03`, `--amber-deep`) + stacked strong title (12.5px/600 `--text`) and description (11.5px `--muted`). Items separated by 1px left borders, 18px horizontal padding (0 on first/last). Number hidden 461–1180px. ≤460: single column with top borders instead of left, number restored, title and text inline baseline.

### 7.5 App window (interactive preview)

A faux Windows app window that acts as the hero visual.

- **Shell:** bg `#110f0d` + top white sheen, border `rgba(250,248,244,0.13)`, radius 24, layered black shadows (`0 50px 90px -34px` + `0 22px 48px -24px`) and inset top highlight; `::after` adds inset amber-tinted 1px ring at 4%.
- **Title bar:** height 48 (44 mobile/short), padding 0 14 0 16, bottom hairline, bg `rgba(250,248,244,0.022)`. Left: logo 21px + "Cursor Lock" 12.5px/600 + 1px vertical rule + mono uppercase "Interactive preview". Right: three 21px rounded-7 control chips (min/max/close drawn with CSS, muted `#8a837a`).
- **Top-right floating badge (`.visual-pill`):** absolute `top:-15px; right:22px`, pill with amber border 22%, bg `rgba(19,16,14,0.92)`, blur 14px, mono 9.5px uppercase 0.06em tracking, `#d7cfc4`, amber 5px glowing dot. Text: "Built for Windows 10 & 11".
- **Display map panel:** bg `#0e0c0b`, border `--line`, radius 17.
  - **Head:** micro-label "Display map" + title "5 displays detected" (15px/550) on left; **segmented control** on right — pill container radius 11 with 2–3px inset, buttons radius 8, mono 10px; selected = solid `#f0e9df` with dark text and soft shadow, unselected transparent muted, hover text light. On ≤640 the word "displays" is hidden, leaving just numbers.
  - **Stage:** dotted radial background (14px grid, 0.11 alpha dots, masked fade top), amber radial glow at 50% 68%, top hairline. **Stage meta row:** left green status dot + "Hard lock active" (green mono 8.5px), right "Cursor clipped to Display 03" (muted; hidden ≤640).
  - **Monitor row:** CSS grid with columns `1fr 1.55fr 1fr` (3) or `0.8fr 0.8fr 1.45fr 0.8fr 0.8fr` (5), align end, gap `clamp(8px, 2.2%, 16px)`, margin-top 18. Monitors animate in with `monitor-in 0.42s` staggered 0.04s each.
  - **Monitor:** 16:10 screen with 2px `#342f2a` border radius 7, faint top radial sheen; bezel-top-left **display chip** (mono 7.5px, dark translucent). Target monitor: border `#8d7154`, amber outer glow `0 0 30px -2px rgba(241,168,92,0.3)`, chip flips to solid amber with dark bold text, label "Target" in amber. Perforated CSS stand (gradient trapezoid clip-path + base bar) and tiny uppercase label. Short centered stand + label beneath.
  - **Idle screens:** faint mini window (inset 24% 15% 19% 15%, translucent, 3 skeleton lines, first amber-tinted), offset ±5% alternately.
  - **Target screen art:** layered sunset scene — gradient sky, glowing sun top-right, two jagged ridgelines (clip-path polygons), two tiny HUD bars — evoking a game screenshot without any image asset.
  - **Safe frame:** inset dashed amber rectangle (inset computed from slider: 4%–20%), rounded 4, faint amber fill and inner glow, animates inset 0.22s.
  - **Cursor marker:** 15px cursor SVG with dark outline and drop shadow, drifting along a Lissajous path inside the safe frame via requestAnimationFrame (x: `inset + (0.5 + 0.41·sin(0.92t))·span`, y: `inset + (0.5 + 0.41·sin(1.31t + 1.15))·span`). Surrounded by a CSS `::before` ping ring (`cursor-ping 2.4s`, scale 0.25 → 1.25). Static at 55%/43% when reduced motion.
- **Control deck:** 2-column grid (1.02fr / 0.98fr, gap 12; single column ≤460), cards with bg `#161311` + top sheen, border `--line`, radius 16, padding 14 15 13.
  - **Target card:** head row (micro-label "Currently locked to" + green "Hard lock" dot label), then 34px amber-tinted app-icon tile (radius 10, gradient amber 20%→5%, amber-bright icon) + process name "GenshinImpact.exe" (13px/600) + "Display 03 of 05" (10.5px muted).
  - **Safety border card:** head row (mono label + mono amber-bright value "20 px"), **range slider** 22px tall, 4px track (amber fill up to `--range-fill`, rest `#302b26`), 17px thumb with 4px amber border and `#fff7ea` center, focus ring amber; hover thumb scales 1.08. Below: tiny mono scale "5 px" / "50 px".
- **Animations:** `status-breathe` 2.2s opacity 1→0.45→1; `monitor-in` fade + 8px rise; `cursor-ping`; `pulse-ring`.

### 7.6 Footer

Flex row between credit and note, top hairline `rgba(250,248,244,0.065)`, mono 9.5px `--muted`. Credit: "© 2026 Cursor Lock · by @itsmeprinceyt" with link in `--text-soft` → amber on hover. Note: right-aligned, `--muted-2`, "No sign-up. No account. Just a pointer that stays put." On ≤980 the note hides and the footer wraps with gap 6/24 and padding 18 0 22 (54px mobile).

---

## 8. Motion & Interaction

- Standard easing: `ease` for color/bg transitions (0.2s), `cubic-bezier(0.2, 0.8, 0.2, 1)` for lifts/entrances (0.22–0.42s).
- Hover affordances: 1–2px upward lift, border warms toward amber, arrow icons brighten amber and nudge toward their direction.
- **Reduced motion (`prefers-reduced-motion: reduce`):** smooth scroll off; all animations `0.01ms`, iteration 1; transitions `0.01ms`; cursor pinned in place; the demo skips its RAF loop.
- **Focus visible:** global `outline: 2px solid var(--amber); outline-offset: 4px` (slider uses custom thumb ring).
- **Selection:** amber background with `#17110b` text.

---

## 9. Page Scrollbar

Custom classy Windows-style scrollbar matching the theme:

- Width/height 13px; track = `--bg` with a 1px inset white hairline on the top edge.
- Thumb: 3px `--bg` border, pill radius, `#3f3832`, 1px inset highlight; hover `#8f7258` with amber-tinted ring; active solid `--amber`.
- Scrollbar arrows hidden (`display:none`), corner = `--bg`.
- Firefox / non-WebKit fallback via `@supports not selector(::-webkit-scrollbar)`: `scrollbar-width: thin; scrollbar-color: #6a5847 var(--bg)`.

---

## 10. Responsive Behavior

| Breakpoint | Key changes |
| --- | --- |
| **≤1180px** | Hero gap 42; title shrinks to `clamp(3.5rem, 6.2vw, 5.4rem)`; highlight numbers hidden; item padding 12. |
| **≤980px** | Single-column hero (copy then visual, centered, gap clamp 52–76, padding 44 0 64); title `clamp(4rem, 11vw, 6.8rem)`; header 76px; backdrop grid mask widens; watermark moves lower/right; footer note hides. |
| **≤640px** | Shell padding 18; header 68px; logo 31px; version badge hidden; nav-source collapses to GitHub icon only; buttons stack full-width (min-height 62, end arrow pushed right via auto margin); title `clamp(3.35rem, 16.4vw, 5.2rem)`; lede 15.5px; highlights padding 10, numbers hidden; app window radius 20; title bar 44px and preview label/rule hidden; body padding 10; segmented labels drop the word "displays"; stage right meta hidden; monitors shrink (chips 6.5px, labels 7px, cursor 13px); deck gap 9, lock pill hidden, app icon 30px; footer 8.5px. |
| **≤460px** | Title `clamp(3.15rem, 16vw, 4.4rem)`; highlights become a single vertical list with top borders and inline title+text; control deck becomes one column; lock pill visible again; visual pill moves to right 10px. |
| **≤760px tall & ≥981px wide** | Compressed desktop: header 72, tighter paddings/margins, title `clamp(3.4rem, 5.7vw, 5.7rem)`, smaller window bar 44 / body 11 / cards 11 14, footer 48. |

Mobile-first caution: never allow horizontal overflow (`.hero` has `overflow: hidden`; check `scrollWidth === clientWidth` from 320px up). Common fixes used: `min-width: 0` on grid/flex children, ellipsis on process/title text, nowrap only on short labels and the serif accent, clamp-based fluid type.

---

## 11. Accessibility Patterns

- Semantic `header`, `nav` (labeled "Primary"), `section aria-labelledby`, `ul` highlights, `footer`, `main`.
- Decorative art is `aria-hidden` / `pointer-events: none`; the monitor row is a `role="img"` with descriptive label.
- Segmented control uses native `<button aria-pressed>` in a labeled `role="group"`.
- The slider uses native `<input type="range">` with `aria-valuetext="20 pixels"`, a `<label>`, and an `<output>`; value display in a live region for display count.
- Icon-only mobile nav link keeps `aria-label`.
- Color contrast: body copy uses `--text-soft`/`#b2aba2` on near-black; avoid `--muted-2` for essential text.

---

## 12. Copy-Paste Starter

```css
:root {
  --bg: #0c0a09;
  --bg-soft: #12100e;
  --surface: #171412;
  --surface-2: #1c1917;
  --surface-3: #221e1b;
  --line: rgba(250, 248, 244, 0.08);
  --line-strong: rgba(250, 248, 244, 0.14);
  --text: #faf8f4;
  --text-soft: #c8c1b8;
  --muted: #8f887f;
  --muted-2: #6f6962;
  --amber: #f1c58c;
  --amber-bright: #ffd9aa;
  --amber-deep: #d99d63;
  --green: #7ee2a0;
}

html {
  background: var(--bg);
  color-scheme: dark;
}

body {
  margin: 0;
  background: var(--bg);
  color: var(--text);
  font-family: var(--font-geist-sans), "Segoe UI", sans-serif;
  -webkit-font-smoothing: antialiased;
  text-rendering: optimizeLegibility;
}

::selection { background: var(--amber); color: #17110b; }
:focus-visible { outline: 2px solid var(--amber); outline-offset: 4px; }

/* Ambience recipe: 76px grid + two blurred amber radial glows + giant low-opacity cursor silhouette. */
/* Surfaces: #110f0d / #0e0c0b / #161311 cards with 1px rgba(250,248,244,.08) borders and 16–24px radii. */
/* Accent text: linear-gradient(105deg, #ffe2bb, #f1c58c 50%, #dc9f64) + background-clip: text. */
/* Primary action: #f4eee4 surface, #17120d text, radius 16, lift -2px + sweeping white sheen on hover. */
```

---

## 13. Do / Don't

**Do**

- Keep amber as the only accent; use green strictly for "active/live" status.
- Use Geist Mono uppercase micro-labels generously for technical texture.
- Separate surfaces with 1px translucent borders + subtle vertical sheen gradients.
- Use fluid `clamp()` type and spacing so layouts fit the viewport.
- Keep shadows dark and deep, with warm amber glow reserved for focal elements.

**Don't**

- Don't add solid opaque gray cards, pure black `#000` backgrounds, or `#fff` text.
- Don't use blue/purple links or default browser focus rings.
- Don't stack multiple accent colors or gradients beyond the single amber family.
- Don't use large radius (`999px`) on primary buttons; they are 16px rounded rectangles with pill sub-elements only.
- Don't animate aggressively — motion is subtle drift, fade-up, and slow pulse.

---

*Reference implementation: `src/app/globals.css`, `src/app/page.tsx`, `src/app/(components)/lock-demo.tsx`, `src/app/(components)/icons.tsx`, `src/app/layout.tsx`.*

"use client";

import {
  useEffect,
  useRef,
  useState,
  type CSSProperties,
} from "react";
import { CursorIcon, LogoMark } from "@/app/(components)/icons";

type DisplayCount = 3 | 5;

const DISPLAY_COUNTS: readonly DisplayCount[] = [3, 5];
const RANGE_MIN = 5;
const RANGE_MAX = 50;
const DEFAULT_BORDER = 20;
const TARGET_PROCESS = "GenshinImpact.exe";

/** Maps the real 5–50 px slider to an inset that reads clearly on a mini display. */
function getInsetPercent(borderPx: number) {
  return 4 + ((borderPx - RANGE_MIN) / (RANGE_MAX - RANGE_MIN)) * 16;
}

function getDisplayNumber(count: DisplayCount) {
  return count === 3 ? 2 : 3;
}

function getColumns(count: DisplayCount) {
  return count === 3
    ? "1fr 1.55fr 1fr"
    : "0.8fr 0.8fr 1.45fr 0.8fr 0.8fr";
}

export function LockDemo() {
  const [displayCount, setDisplayCount] = useState<DisplayCount>(5);
  const [border, setBorder] = useState(DEFAULT_BORDER);
  const cursorRef = useRef<HTMLDivElement>(null);

  const selectedIndex = displayCount === 3 ? 1 : 2;
  const displayNumber = getDisplayNumber(displayCount);
  const inset = getInsetPercent(border);
  const rangeProgress =
    ((border - RANGE_MIN) / (RANGE_MAX - RANGE_MIN)) * 100;

  useEffect(() => {
    const cursor = cursorRef.current;
    if (!cursor) return;

    const reduceMotion = window.matchMedia(
      "(prefers-reduced-motion: reduce)",
    ).matches;

    if (reduceMotion) {
      cursor.style.left = "55%";
      cursor.style.top = "43%";
      return;
    }

    let frame = 0;
    const startedAt = performance.now();
    const insetNow = getInsetPercent(border);
    const span = 100 - insetNow * 2;

    const tick = (now: number) => {
      const t = (now - startedAt) / 1000;
      const x = insetNow + (0.5 + 0.41 * Math.sin(t * 0.92)) * span;
      const y = insetNow + (0.5 + 0.41 * Math.sin(t * 1.31 + 1.15)) * span;

      cursor.style.left = `${x.toFixed(2)}%`;
      cursor.style.top = `${y.toFixed(2)}%`;
      frame = requestAnimationFrame(tick);
    };

    frame = requestAnimationFrame(tick);
    return () => cancelAnimationFrame(frame);
  }, [border, displayCount]);

  return (
    <div className="demo-shell">
      <div className="app-window">
        <div className="window-bar" aria-hidden="true">
          <div className="window-identity">
            <LogoMark className="window-logo" />
            <span className="window-name">Cursor Lock</span>
            <span className="window-rule" />
            <span className="window-preview">Interactive preview</span>
          </div>
          <div className="window-controls">
            <i className="win-min" />
            <i className="win-max" />
            <i className="win-close" />
          </div>
        </div>

        <div className="app-body">
          <section className="map-panel" aria-label="Display lock preview">
            <div className="map-head">
              <div>
                <p className="micro-label">Display map</p>
                <p className="map-title" aria-live="polite">
                  {displayCount} displays detected
                </p>
              </div>

              <div
                className="segmented"
                role="group"
                aria-label="Choose how many displays to preview"
              >
                {DISPLAY_COUNTS.map((count) => (
                  <button
                    key={count}
                    type="button"
                    className={displayCount === count ? "is-selected" : ""}
                    aria-pressed={displayCount === count}
                    aria-label={`${count} displays`}
                    onClick={() => setDisplayCount(count)}
                  >
                    {count}
                    <span> displays</span>
                  </button>
                ))}
              </div>
            </div>

            <div className="map-stage">
              <div className="stage-meta" aria-hidden="true">
                <span className="stage-state">
                  <i />
                  Hard lock active
                </span>
                <span>Cursor clipped to Display 0{displayNumber}</span>
              </div>

              <div
                className="monitor-row"
                key={displayCount}
                style={{ gridTemplateColumns: getColumns(displayCount) }}
                role="img"
                aria-label={`${displayCount} monitors side by side. The cursor is locked to display 0${displayNumber}.`}
              >
                {Array.from({ length: displayCount }, (_, index) => {
                  const isTarget = index === selectedIndex;
                  const number = String(index + 1).padStart(2, "0");

                  return (
                    <div
                      key={number}
                      className={`monitor${isTarget ? " is-target" : ""}`}
                      aria-hidden="true"
                    >
                      <div className="monitor-screen">
                        <span className="display-chip">{number}</span>

                        {isTarget ? (
                          <>
                            <div className="demo-art">
                              <span className="demo-sun" />
                              <span className="demo-ridge demo-ridge-back" />
                              <span className="demo-ridge demo-ridge-front" />
                              <span className="demo-hud demo-hud-left" />
                              <span className="demo-hud demo-hud-right" />
                            </div>
                            <span
                              className="safe-frame"
                              style={{ inset: `${inset}%` }}
                            />
                            <div ref={cursorRef} className="cursor-marker">
                              <CursorIcon />
                            </div>
                          </>
                        ) : (
                          <div className="idle-window">
                            <i />
                            <i />
                            <i />
                          </div>
                        )}
                      </div>

                      <span className="monitor-stand" />
                      <span className="monitor-label">
                        {isTarget ? "Target" : `Display ${number}`}
                      </span>
                    </div>
                  );
                })}
              </div>
            </div>
          </section>

          <div className="control-deck">
            <div className="deck-card target-card">
              <div className="deck-head">
                <span className="micro-label">Currently locked to</span>
                <span className="lock-pill">
                  <i />
                  Hard lock
                </span>
              </div>
              <div className="target-app">
                <span className="app-icon" aria-hidden="true">
                  <CursorIcon />
                </span>
                <div className="target-copy">
                  <strong>{TARGET_PROCESS}</strong>
                  <span>
                    Display 0{displayNumber} of 0{displayCount}
                  </span>
                </div>
              </div>
            </div>

            <div className="deck-card border-card">
              <div className="deck-head">
                <label className="micro-label" htmlFor="safety-border">
                  Safety border
                </label>
                <output className="range-value" htmlFor="safety-border">
                  {border}
                  <span> px</span>
                </output>
              </div>
              <input
                id="safety-border"
                className="range"
                type="range"
                min={RANGE_MIN}
                max={RANGE_MAX}
                step={1}
                value={border}
                aria-valuetext={`${border} pixels`}
                onChange={(event) => setBorder(Number(event.target.value))}
                style={
                  { "--range-fill": `${rangeProgress}%` } as CSSProperties
                }
              />
              <div className="range-scale" aria-hidden="true">
                <span>5 px</span>
                <span>50 px</span>
              </div>
            </div>
          </div>
        </div>
      </div>
    </div>
  );
}

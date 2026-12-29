# Cursor Lock v3.0.0

Cursor Lock is now written in Rust. It keeps the mouse cursor inside the
monitor of the game you are playing, so the cursor cannot slide onto another
screen.

This version does the same job as before, with low memory use, fast start-up,
and one standalone `.exe` file.

## Highlights

- **New Rust core.** No Python, pywin32 or psutil needed. Just one file:
  `cursor_lock.exe` (about 5 MB).
- **New global hotkey: Caps Lock + L.** While a game is focused, turn Caps Lock
  on and press L. The game is selected and the cursor is locked to its monitor.
  Press L again to unlock. This works while Cursor Lock is in the background, so
  you do not need to leave the game.
- **Low memory.** About 67 MB of memory while idle (tested on Windows 11).
- **Multi-monitor fix kept.** The monitor of the game is picked by the largest
  overlap with the game window. The largest window of the game process is used,
  so small helper windows cannot move the lock to the wrong screen.

## Features

- List of running programs with a visible window, grouped by name and sorted by
  memory. The list refreshes every 10 seconds, and only while it is visible.
- Select a program and click **START**, or double-click it.
- The cursor is locked only while the selected program is the foreground window.
  Press the Windows key or Alt+Tab and the cursor is free at once. Go back to the
  game and the lock is active again.
- Safety Border slider (5-50 px, default 20 px). It keeps the cursor away from
  the monitor edges.
- The cursor is pulled back inside the lock area if it ever ends up outside.
- Closing the app always releases the cursor.
- Same dark stone theme, frameless rounded window, and the same layout as v2.

## How to use

1. Start `cursor_lock.exe`.
2. Pick a program from the list and click **START** (or double-click it).
   Or, while a game is focused, turn **Caps Lock** on and press **L**.
3. Play. The cursor stays inside the game's monitor while the game is focused.
4. Click **STOP**, or press **L** again with Caps Lock on, to release the cursor.
   Click **EXIT** or the **X** to close the app.

## Notes

- Caps Lock is a toggle key. While Caps Lock is on, every L press toggles the
  lock. Turn Caps Lock off while you type text if you do not want that.
- The hotkey does not block the keys. The game also sees Caps Lock and L.
- Windows 10 or 11, 64-bit.

## Download

- `cursor_lock.exe` - standalone, no installer and no other files needed.

## Changes since v2.1.0

- Rewritten from Python to Rust.
- New Caps Lock + L global hotkey to lock or unlock the focused game.
- Lower memory use and a single small executable.
- Website created for the project showcase.

## Roadmap

- UI refresh is in progress.

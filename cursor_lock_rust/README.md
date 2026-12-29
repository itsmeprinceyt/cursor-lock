# Cursor Lock (Rust)

A fast, low-memory Rust version of the original Python [Cursor Lock](../cursor_lock_python).
It keeps the mouse cursor inside the monitor of the game you choose, so the
cursor cannot slide onto another monitor while you play.

Everything from the Python version is the same: the dark stone theme, the
frameless rounded window, the program list, the lock panel, the safety border
slider, the status dot and the START / STOP / EXIT buttons.

One new feature: a global hotkey.

- **Caps Lock + L**: turn Caps Lock on, then press **L** while a game is
  focused. The game becomes the selected program, the lock is enabled, and the
  cursor is locked to that game.
- Press **L** again (Caps Lock still on): the lock is released and the program
  list comes back.

Caps Lock is a toggle key, so "Caps Lock + L" means "Caps Lock on, then L".
While Caps Lock is on, every L press toggles Cursor Lock. Turn Caps Lock off
while you type text if you do not want that.

The hotkey works while Cursor Lock is in the background. You do not need to
alt-tab out of the game.

## Features

- List of running programs that have a visible window, grouped by name and
  sorted by memory. Refreshes every 10 seconds, and only while it is visible.
- Select a program and press **START**, or double-click it.
- The cursor is only locked while the selected program is the foreground window.
  Press the Windows key or Alt+Tab and the cursor is free at once. Go back to
  the game and the lock is active again.
- **Safety Border** slider (5–50 px, default 20 px): keeps the cursor that far
  away from the monitor edges.
- Multi-monitor safe: the monitor of the game is found by the largest overlap
  with the game window, and the largest window of the game process is used.
- The cursor is pulled back inside the lock area if it ever ends up outside.
- Closing the app always releases the cursor.

## Requirements

- Windows 10 or 11 (64-bit)
- Rust (stable) with the MSVC linker (Visual Studio Build Tools, C++ workload)

## Install Rust (if you do not have it yet)

1. Open <https://rustup.rs> and download `rustup-init.exe` (64-bit).
2. Run `rustup-init.exe`.
3. If the installer says no Visual Studio (MSVC) linker was found, let it
   install the Visual Studio Build Tools with the C++ workload. Rust needs
   this linker to build `.exe` files.
4. When it finishes, close the terminal and open a new one.
5. Check the install:

   ```powershell
   rustc --version
   cargo --version
   ```

This PC already has Rust 1.101.0 and the MSVC build tools, so you can build
right away.

## Build

```powershell
cd cursor_lock_rust
cargo build --release
```

The first build downloads the crates and takes a few minutes. The result is a
single file:

```text
target\release\cursor_lock.exe
```

You can rename it to `Cursor Lock.exe` and copy it anywhere you like. It is a
standalone file.

You can also build and start it in one step:

```powershell
cargo run --release
```

## How to use

1. Start `cursor_lock.exe`.
2. Pick a program from the list and click **START** (or double-click it).
   Or, while a game is focused, turn **Caps Lock** on and press **L**.
3. Play. The cursor stays inside the game's monitor while the game is focused.
4. Click **STOP**, or press **L** again with Caps Lock on, to release the cursor.
   Click **EXIT** or the **X** to close the app.

## Project layout

| File | Purpose |
| --- | --- |
| `src/main.rs` | App entry point and window options |
| `src/app.rs` | UI drawing and input handling (egui) |
| `src/engine.rs` | Background lock engine and Caps Lock + L hotkey polling |
| `src/processes.rs` | Program list scanner (grouped, sorted by memory) |
| `src/native.rs` | Win32 wrappers (cursor clip, monitors, windows, processes) |
| `src/bus.rs` | Event queue between the background threads and the UI |
| `src/theme.rs` | Colors, fonts and layout constants |

## Notes

- The UI uses `eframe`/`egui` with the OpenGL (`glow`) renderer. It repaints
  only on input or status changes, so idle CPU and memory stay low.
- No Python, pywin32 or psutil is needed. All Windows calls use the `windows`
  crate directly.
- The release build uses link-time optimization, one codegen unit and
  `panic = "abort"` for a small, fast binary.
- The hotkey is polled with `GetAsyncKeyState`, so it works without a keyboard
  hook and without administrator rights.

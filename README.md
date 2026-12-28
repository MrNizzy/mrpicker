# mrpicker

`mrpicker` is a PowerToys-style screen color picker packaged as a community
add-on for [rustyfiles](https://github.com/gelenmedya/rustyfiles). It lives in
the tray behind a global hotkey (`Ctrl+Alt+C` by default), opens a dimmed
full-screen overlay with a magnifier loupe that follows the cursor without
stealing focus, copies the sampled pixel as HEX, RGB or HSL, and keeps the last
20 colours. It also manages named colour palettes: every pick is auto-saved to
the target palette, the overlay shows a palette bar that docks opposite the
pointer, and a Quick Palette panel (`Ctrl+Alt+P` by default) copies palette
swatches in a row.

The add-on uses a lean native Windows stack (Win32 + GDI/layered windows, no
UI framework runtime), so the resident process stays small and idle when no
overlay is open.

## Screenshots

![mrpicker picker overlay with magnifier loupe](docs/overlay.png)

*The pick overlay dims the screen and shows a magnifier loupe with the centre
pixel highlighted, the live colour value and a copy/cancel hint.*

![mrpicker settings window](docs/settings.png)

*Settings: hotkey recorder, default format with live samples, opt-in Start with
Windows, language, and the 20-colour history (click a tile to copy it).*

The screenshots are being refreshed for 0.2.0; the current images show the
0.1.0 pick overlay and General settings layout. They use a synthetic colour
backdrop and isolated settings; no desktop or personal data is shown.

## Features

- Global activation hotkey `Ctrl+Alt+C`, configurable from the settings window
  with a chord recorder that validates a new chord before saving it. If the
  hotkey is taken, a tray notification warns the user and Settings lets them
  record another chord.
- Full-virtual-desktop dimmed overlay (50% dim) plus a rounded 15×15
  magnifier loupe card that follows the cursor, highlights the centre pixel,
  shows the live colour value and swatch, and clamps inside the virtual screen
  across multiple monitors and mixed DPI.
- Non-activating overlay: the app you came from keeps focus, so `Ctrl+V` pastes
  the copied colour immediately. Left click picks the pixel; `Esc`, right click
  or pressing the hotkey again cancels.
- Clipboard formats: HEX `#rrggbb` (default, lowercase), RGB
  `rgb(r, g, b)` and HSL `hsl(h, s%, l%)`. Clipboard writes are
  `CF_UNICODETEXT` and retry briefly if another process holds the clipboard.
- Palette bar in the overlay: shows the target palette’s first 16 swatches plus
  a `+N` overflow chip when the palette has more colours, a `Saving to: <palette>`
  header with the hovered colour’s hex, hover/pressed rings on >=24×24 px
  targets, and a `←/→ or wheel: switch palette` hint. Left/Right arrows or the
  mouse wheel switch the target palette (persisted immediately).
- Bar docking opposite the pointer: the bar is docked at the bottom of the
  work area of the monitor under the cursor by default, jumps to the top after
  the pointer dwells ~270 ms in the bottom 15% band, and returns to the bottom
  after it dwells in the top 15% band. It never flips while the pointer is over
  the bar, the loupe clamp reserves the active bar band so they never overlap,
  and hover/pressed state resets on a flip.
- Quick copy from the overlay: clicking a palette swatch copies it, and digits
  `1`–`9`/`0` (top row or numpad) copy palette swatches #1–#10 in the default
  format. Copies confirm for ~1.2 s and close the overlay.
- Automatic palette saving: every successful screen pick is copied, added to
  the 20-colour history, and added to the target palette (normalized lowercase
  `#rrggbb`, deduplicated) and persisted atomically. The confirmation states
  the outcome without any save key (the old `S` key is gone): for example
  `Copied #rrggbb · Saved to Default`, `Copied #rrggbb · Already in Default`,
  `Copied #rrggbb · Default is full`, or `Copied #rrggbb · Could not save
  palette`. The 64-colour cap never evicts existing colours; a failed palette
  save still keeps the copied value and history entry.
- Palettes v2 model: a fresh store seeds an empty `Default` palette as the
  target first, followed by editable example palettes `Material`, `Tailwind`
  and `Web`. There is one selected palette concept—the target palette (stored
  as `active` in `mrpicker-palettes.json`); selecting a palette in Settings
  makes it the target immediately, and the overlay bar and Quick Palette panel
  show the same palette. A store always keeps at least one palette (deleting
  the last one is refused), deleting the target selects the next remaining
  palette, names are 1–32 characters, up to 20 palettes, and each palette holds
  up to 64 colours.
- Quick Palette panel on a configurable global hotkey (`Ctrl+Alt+P` by default;
  empty `palette_hotkey` disables it). The compact, non-activating topmost panel
  opens from the hotkey or the tray’s **Quick palette** item, uses the same
  top/bottom docking rule, shows an 8×8 swatch grid of the target palette with
  selection/hover rings, hovered hex, toast and hints, and stays open for
  multiple copies. Keyboard: digits `1`–`9`/`0` copy swatches #1–#10; arrows
  move the selection (Up/Down ±8, Left/Right ±1 with row wrap);
  Enter/Space copy the selected swatch; Tab/Shift+Tab or the mouse wheel cycle
  palettes; `Esc`, the hotkey again or clicking outside closes it. Each copy is
  formatted in the default format and recorded in history. Empty palettes show
  `This palette has no colours yet` and still allow palette switching.
- Tray icon with left-click pick and a menu for Pick color, History, Settings,
  Quick palette and Quit. If either hotkey cannot be registered, a tray
  notification warns the user (the pick hotkey stays usable when only the
  Quick Palette hotkey conflicts) and Settings lets them change or disable it.
- Settings window (native Win32, custom-drawn with anti-aliased shapes): logo
  header, General and Palettes tabs, hotkey recorder, Quick palette hotkey
  recorder with a **Disable** action (validates conflicts and re-registers
  live), default format rows with live samples and swatch, opt-in Start with
  Windows toggle, language segmented control (System / English / Español),
  20-colour history tiles with Clear and click-to-copy, and About. It follows
  the rustyfiles look (theme, accent and font/text scale) and language, and is
  keyboard-navigable (Tab/Shift+Tab, Enter/Space, arrow keys, Esc, Ctrl+Tab to
  switch tabs).
- Settings › Palettes: palette chips with a **Target** badge and full names,
  `+ New`, `Rename`, `Delete`, and click-to-select (selection = target; there is
  no separate Set active button). Deleting a palette is guarded by a two-step
  `Confirm delete?` action with cancel/disarm; Clear history uses the same
  two-step confirmation and danger styling. The colour editor is a paged 8×4
  grid (32 colours per page) with page controls that reset when the palette
  changes; clicking a tile selects it, and Enter or double-click copies its
  formatted value (`Copied #rrggbb`). HEX add/edit/remove/reorder controls,
  target/auto-save hints, capacity errors and localized EN/ES statuses are
  included.
- Accessibility polish: interactive control boundaries meet >=3:1 contrast,
  every interactive control has a visible focus ring and >=24×24 px target,
  destructive confirmations ignore key auto-repeat and disarm safely, and
  empty states/hints are actionable (for example the history empty state names
  the current pick hotkey).
- History keeps the last 20 unique colours, newest first, with no timestamps;
  it is persisted and can be cleared from Settings. Copying a palette swatch in
  the overlay or Quick Palette panel also records it in history.
- Follows the rustyfiles add-on contract: `--theme`/`--lang` in both
  `--flag value` and `--flag=value` forms, rustyfiles look/settings reading,
  English fallback for missing strings, own data outside the add-on folder.
- Single instance with version-aware handover, add-on/standalone/launcher
  layout detection, a stable launcher copy for autostart in add-on layouts, and
  `--uninstall` cleanup of its own Run value.
- No administrator rights, no self-update, no silent autostart. Screen values
  are 8-bit sRGB as other apps see them; protected/DRM content may capture
  black, and exclusive full-screen games cannot show the overlay.

## Requirements

- Windows 10/11, x64 or arm64. Release zips are built for both architectures.
- To build locally: Rust stable with the GNU target (`x86_64-pc-windows-gnu`).
  No gcc, clang or MSVC is required locally: `.cargo/config.toml` selects the
  `rust-lld` linker shipped with the toolchain. GitHub Actions builds the MSVC
  targets instead.

If `cargo` is not on `PATH`, put the toolchain bin directory first before
building or testing:

```bash
export PATH="$HOME/.rustup/toolchains/stable-x86_64-pc-windows-gnu/bin:$PATH"
```

## Install

### From rustyfiles Add-ons

`mrpicker` is listed as a community add-on (`by: "community"`, experimental)
in `gelenmedya/rustyfiles` (`addons.json`, PR
[#6847](https://github.com/gelenmedya/rustyfiles/pull/6847), merged for
0.1.0). Open rustyfiles settings, go to Add-ons, select `mrpicker` and install
it. rustyfiles downloads the zip for the machine architecture and runs
`mrpicker --uninstall` when removing the add-on.

Release `v0.2.0` is prepared in this repository. The add-on entry is updated in
place in `gelenmedya/rustyfiles` `addons.json` by a follow-up PR with the same
`id`, new `version` `0.2.0`, updated `files` URLs/SHA-256/sizes on the `v0.2.0`
tag and the refreshed icon URL; see `store/listing.md` for the update PR text.

### Standalone zip

Download `mrpicker-<version>-x64.zip` (or `-arm64.zip`) from the GitHub
release, extract it, and run `mrpicker.exe`. The zip contains `mrpicker.exe`
and `LICENSE.txt` at its root; there is no installer. Plain start runs resident
(tray + hotkey) and opens Settings. Use the Settings tray menu item to enable
autostart if you want it.

### Local development manifest

Build the binary, then point rustyfiles at the generated local manifest:

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File tools/package_addon.ps1 -Arch x64
$env:RUSTYFILES_ADDONS_MANIFEST = (Resolve-Path .\tools\dev-addons.json).Path
$env:RUSTYFILES_CONFIG_DIR = "$PWD\.tmp-rustyfiles"
$env:MRPICKER_CONFIG_DIR = "$PWD\.tmp-mrpicker"
$env:MRPICKER_MULTI_INSTANCE = "1"
```

- `RUSTYFILES_ADDONS_MANIFEST=<file>` points rustyfiles at a local manifest
  (`{"addons":[...]}`) instead of the remote catalog.
- `RUSTYFILES_CONFIG_DIR=<dir>` isolates rustyfiles' `settings.toml` and
  `look.json` for testing; mrpicker also stores its history state
  (`mrpicker-state.json`) and palettes (`mrpicker-palettes.json`) next to those
  settings when this variable is set.
- `MRPICKER_CONFIG_DIR=<dir>` overrides mrpicker's own data directory
  (default `%APPDATA%\mrpicker`).
- `MRPICKER_MULTI_INSTANCE=1` allows multiple mrpicker instances during local
  development instead of enforcing the single-instance handover.
- `RUSTYFILES_LOOK=<absolute path>` points directly at a rustyfiles
  `look.json` (version 1).

## Usage

1. Press `Ctrl+Alt+C` (or left-click the tray icon, or choose **Pick color** in
   the tray menu).
2. Move the cursor over the pixel you want. The screen is dimmed and the
   magnifier loupe shows the pixel grid, colour swatch and formatted value; the
   original app keeps focus. The palette bar at the bottom (or top, when the
   pointer dwells near the bottom edge) shows the target palette’s swatches,
   `Saving to: <palette>` and the hovered hex.
3. Left-click to copy the colour: it is added to history and auto-saved to the
   target palette; the overlay confirms for ~1.2 s (`Copied #rrggbb · Saved to
   Default`, `· Already in Default`, `· Default is full` or `· Could not save
   palette`) and closes. `Esc`, right-click or pressing the hotkey again
   cancels without copying.
4. While the overlay is open you can also switch the target palette with
   Left/Right or the mouse wheel, click a palette swatch, or press `1`–`9`/`0`
   to copy palette swatches #1–#10.
5. Press `Ctrl+Alt+P` (or choose **Quick palette** in the tray menu) to open
   the Quick Palette panel and copy several palette colours in a row: digits
   `1`–`9`/`0`, arrows + Enter/Space, Tab/wheel to switch palette, `Esc` to
   close.
6. Right-click the tray icon for **Pick color**, **History**, **Settings**,
   **Quick palette** and **Quit**.

Open **Settings** from the tray menu or the add-ons page. In **General** you can
record a new pick hotkey, record or disable the Quick Palette hotkey, choose the
default format (HEX/RGB/HSL), toggle autostart, override the language, view and
clear the 20-colour history, and see the version/about line. In **Palettes** you
can create, rename, delete or select the target palette (selection = target,
last palette cannot be deleted), and add, edit, remove or reorder colours by HEX
in a paged 8×4 grid; Enter or double-click a colour tile copies it. The settings
window uses the resolved rustyfiles theme (light/dark/black or Windows system
mode), accent and font/text scale when available.

## Command line

The parser accepts both `--flag value` and `--flag=value` forms. Unknown
arguments and a leading executable path are ignored. When several command
flags are present, the strongest wins in this order:
`--uninstall` > `--quit` > `--pick` > `--settings` > `--resident` > Open.

- `--pick` — open the picker overlay. If an instance is already running, the
  command is forwarded to it; otherwise this process opens the overlay and
  exits after the pick or cancel.
- `--settings` — open the settings window. Forwards to a running instance or
  starts resident with the settings window open.
- `--resident` — run resident with tray + global hotkey. This is the mode
  autostart uses. If an instance is already running, the newer version takes
  over and the older one quits; an older launch leaves a newer instance alone.
- `--quit` — ask the running instance to exit.
- `--uninstall` — in add-on/launcher layout, remove the `mrpicker` Run value
  only when it points inside its own add-on root, signal the running instance
  to quit and wait up to 3 s for it to exit. Standalone copies are left
  untouched; settings, history and palettes are not deleted.
- `--theme <system|light|dark|black>` — fallback look theme when rustyfiles
  settings/look are unavailable. `system` (or an empty value) follows Windows.
- `--lang <code>` — fallback language code; only English and Spanish strings
  are embedded, with English fallback for missing/unknown languages.

A bare start is **Open**: it opens the settings window (with a running
instance, it brings that instance's settings forward; a newer version asks an
older instance to quit and takes over; an older launch never evicts a newer
one), or starts resident with the settings window open when none is running.
`--resident` (used by autostart) is the windowless tray+hotkey mode.

Layout detection uses the executable path and `installed.json`:

- **Standalone** — `mrpicker.exe` extracted anywhere without a valid
  `installed.json`.
- **Addon** — `mrpicker.exe` beside a valid `installed.json` with `version`
  and `exe`; the folder is the add-on root.
- **Launcher** — `mrpicker-start.exe` beside `installed.json`; it delegates to
  the installed executable named there. In add-on layouts the running binary
  refreshes the stable launcher copy `<root>\mrpicker-start.exe`, and the Run
  value points at that launcher with `--resident`. In standalone mode the Run
  value points directly at `mrpicker.exe --resident`.

## Configuration and data

| What | Default path | Override |
| --- | --- | --- |
| Own settings | `%APPDATA%\mrpicker\settings.toml` | `MRPICKER_CONFIG_DIR` (directory) |
| History state | `%LOCALAPPDATA%\mrpicker\mrpicker-state.json` | `mrpicker-state.json` next to rustyfiles settings when `RUSTYFILES_CONFIG_DIR` is set |
| Palette state | `%LOCALAPPDATA%\mrpicker\mrpicker-palettes.json` | `mrpicker-palettes.json` next to rustyfiles settings when `RUSTYFILES_CONFIG_DIR` is set |
| rustyfiles look/language | `%APPDATA%\rustyfiles\settings.toml`, optional `look.json` in the theme/install layout | `RUSTYFILES_CONFIG_DIR` (settings file), `RUSTYFILES_LOOK` (absolute `look.json`) |
| Autostart registration | `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` value `mrpicker` | user settings toggle only |
| Local add-on manifest (rustyfiles) | remote catalog | `RUSTYFILES_ADDONS_MANIFEST` |

Palette state lives in the same directory as the history state file: next to
rustyfiles' settings when `RUSTYFILES_CONFIG_DIR` is set, otherwise
`%LOCALAPPDATA%\mrpicker\mrpicker-palettes.json`.

`settings.toml` keys:

- `default_format` — `"hex"` (default), `"rgb"` or `"hsl"`.
- `hotkey` — chord text, default `"Ctrl+Alt+C"` (normalized on read).
- `palette_hotkey` — Quick Palette chord text, default `"Ctrl+Alt+P"`
  (normalized on read); an empty string `""` disables the Quick Palette hotkey
  and its tray action does nothing until re-enabled. Invalid values fall back
  to the default.
- `language` — optional override code (`"en"`, `"es"`, or unset/system to
  follow rustyfiles/Windows).
- `autostart` — bool, default `false`; only written when the user toggles
  autostart in Settings.
- `show_name` — bool persisted for forward compatibility; this version has no
  colour-name UI.

Unknown keys are ignored on read. Missing files or bad values fall back to
defaults per key without panicking; corrupt TOML is left untouched until a
later explicit save. Saves are atomic (temp file + rename in the same folder).

History state is JSON shaped as `{"history":["#rrggbb", ...]}`, newest first,
deduplicated, capped at 20 entries, atomic save. Invalid entries are skipped
and a missing/corrupt state file starts empty.

Palette state is JSON with schema `"version":2`:

```json
{
  "version": 2,
  "palettes": [
    { "id": "p1", "name": "Default", "colors": [] },
    { "id": "p2", "name": "Material", "colors": ["#f44336", "..."] }
  ],
  "active": "p1"
}
```

- Colours are normalized to lowercase `#rrggbb`; duplicates within a palette
  are skipped; a palette holds at most 64 colours (`MAX_COLORS`), a store at
  most 20 palettes, and names are trimmed to 1–32 characters. `active` is the
  target palette id.
- Fresh state seeds `Default` (empty, first and active), then editable examples
  `Material`, `Tailwind` and `Web`.
- Migration: files without `version` are treated as version 1 and gain an
  empty `Default` palette *before* the existing palettes when none is named
  `Default` (unless the 20-palette limit is already reached); the previous
  target/active palette is preserved unless it was missing/invalid. Zero-palette
  files are repaired to a fresh `Default`; missing or corrupt files read as the
  seeded defaults without overwriting the file.
- Writes are atomic (temp file + rename in the same folder). Deleting the last
  palette is refused (at least one palette always remains); deleting the active
  palette selects the next remaining palette.

### Look and language resolution

- Theme: rustyfiles `settings.toml` → `look.json` (`theme` / `theme_setting`)
  → `--theme` → Windows system default.
- Accent/font/text scale: rustyfiles `settings.toml` / `look.json`, including
  the active theme folder's `theme.toml` accent when `theme_folder` is set.
- Language: own settings override → rustyfiles `settings.toml` / `look.json`
  language → `--lang` → Windows display language → English. Embedded UI
  strings are English and Spanish; missing strings fall back to English.
- The settings window updates its palette from these values when opened.

## Build, test and lint

From the repository root:

```bash
export PATH="$HOME/.rustup/toolchains/stable-x86_64-pc-windows-gnu/bin:$PATH"
cargo build --locked
cargo test --locked
cargo clippy --all-targets --locked -- -D warnings
cargo build --release --locked
```

The debug binary is `target/debug/mrpicker.exe`; the release binary is
`target/release/mrpicker.exe` (or `target/<target>/release/mrpicker.exe` when
building for an explicit target). Release builds use `opt-level = 3`,
`lto = "thin"` and `strip = true` as planned in `DESIGN.md`, keeping the release
executable small.

## Packaging and release

### Icon assets and credits

The app icon is the colourful fmicon `color-swatch` SVG stored in
`assets/mrpicker.svg`. `tools/make_icon.ps1` rasterises it with a headless
Chromium browser (Microsoft Edge or Brave) to regenerate:

- `assets/mrpicker.png` — 256×256 RGBA store/release icon, transparent
  background;
- `assets/mrpicker.ico` — 16/32/48/256 multi-size icon;
- `assets/mrpicker-16.bgra` / `assets/mrpicker-32.bgra` — top-down BGRA
  buffers loaded at runtime by `src/appicon.rs` for the tray, window and
  settings header icons (no `windres`/resource compiler is required by the
  local GNU build).

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File tools/make_icon.ps1
```

Credits and licence:

- mrpicker source code: MIT (`LICENSE`).
- Icon artwork: adapted from "7000 Free UI Icons" by Cristian Muñoz, shared
  via [fmicon](https://github.com/Kakahaja07/fmicon) by Prashant Sharma
  (Kakahaja07), file `packages/svg/icons/color/color-swatch.svg`; licensed
  under Creative Commons Attribution 4.0 International (CC BY 4.0).
- Changes made: rasterised and resized into PNG/ICO/BGRA app icon files; the
  SVG source is kept unchanged. Full attribution is in
  [`THIRD-PARTY-NOTICES.md`](THIRD-PARTY-NOTICES.md) and
  [`assets/ICON-LICENSE.md`](assets/ICON-LICENSE.md); a copy stays beside the
  icon files.

The store entry points `icon` at `mrpicker.png` uploaded on the release tag.
The `.exe` file icon in Explorer is not embedded (no resource compiler in the
local GNU build).

### Packaging script

`tools/package_addon.ps1` (PowerShell 5.1 compatible) builds and stages one
architecture:

```powershell
# Local GNU build (default toolchain)
powershell -NoProfile -ExecutionPolicy Bypass -File tools/package_addon.ps1 -Arch x64
powershell -NoProfile -ExecutionPolicy Bypass -File tools/package_addon.ps1 -Arch arm64

# GitHub Actions MSVC targets
pwsh -NoProfile -File tools/package_addon.ps1 -Arch x64 -Toolchain msvc -Repo MrNizzy/mrpicker
pwsh -NoProfile -File tools/package_addon.ps1 -Arch arm64 -Toolchain msvc -Repo MrNizzy/mrpicker
```

Parameters and outputs:

- `-Arch x64|arm64` selects the architecture. `-Toolchain gnu|msvc` selects
  the target table: GNU (`x86_64-pc-windows-gnu`, `aarch64-pc-windows-gnullvm`)
  by default; MSVC (`x86_64-pc-windows-msvc`, `aarch64-pc-windows-msvc`) for
  release CI. `-Target <triple>` overrides the target explicitly.
- `-Version X.Y.Z` overrides the version read from `Cargo.toml`; a version that
  is not `X.Y.Z` fails.
- `-Repo owner/name` selects the GitHub repository used for the release URLs
  (`https://github.com/<owner>/<name>/releases/download/v<version>/...`) and
  the `source` field. The tag in URLs is always `v<version>`.
- `-BaseUrl <url>` overrides the download URL prefix (for example a local HTTP
  server); `-SkipBuild` reuses an existing release binary.
- Outputs: `dist\mrpicker-<version>-<arch>.zip` containing `mrpicker.exe` and
  `LICENSE.txt` at the zip root; `dist\mrpicker.png` (copied from
  `assets\mrpicker.png`); `dist\addons-entry.json` with the manifest entry and
  per-arch `files{x64,arm64:{url,sha256,size}}` (merging the other arch from an
  existing entry file when present); and `tools\dev-addons.json` as
  `{"addons":[...]}` for local development. The entry `summary`, `description`
  and `usage` are the English store text kept in sync with `store/listing.md`.

### CI and release workflow

- `.github/workflows/ci.yml` runs `cargo test --locked` and
  `cargo clippy --all-targets --locked -- -D warnings` on every push and pull
  request.
- `.github/workflows/release.yml` runs on tags `v*.*.*` and on manual
  `workflow_dispatch` with an existing tag input. On `windows-latest` it
  installs Rust stable with the MSVC x64/arm64 targets, verifies the tag equals
  the `Cargo.toml` version, runs tests and clippy, packages both architectures
  with `-Toolchain msvc -Repo ${{ github.repository }}`, verifies the zips
  against the generated SHA-256/size entry, and creates/updates the GitHub
  release with `mrpicker-<version>-x64.zip`, `mrpicker-<version>-arm64.zip`,
  `mrpicker.png` and `addons-entry.json`.

### Publishing steps (manual, not automated locally)

1. Push `main` (version `0.2.0`) and tag `v0.2.0` matching `Cargo.toml` (or
   run the Release workflow manually with `tag: v0.2.0`); the workflow
   publishes the release assets. Scan both release zips on VirusTotal and fill
   the links in `store/listing.md`.
2. Update the existing `mrpicker` entry in place in
   `gelenmedya/rustyfiles` `addons.json` with the new `dist\addons-entry.json`
   object (same `id`, version `0.2.0`, new per-arch URLs/SHA-256/sizes and icon
   URL) and open the update PR using the template in `store/listing.md`.
3. Refresh the screenshots in `docs/` for the 0.2.0 pick overlay (palette bar)
   and Settings Palettes tab.

## Community listing status

- Track: community add-on, id `mrpicker`, executable `mrpicker.exe`, MIT
  license (icon artwork CC BY 4.0), `by: "community"`, `author: "MrNizzy"`,
  `source: "https://github.com/MrNizzy/mrpicker"`, `experimental: true`,
  `uninstall: "--uninstall"`.
- Final English `summary`/`description`/`usage`, behaviour notes, the PR text
  for `gelenmedya/rustyfiles` and the community-rules checklist live in
  `store/listing.md`; `tools/package_addon.ps1` writes the same text into
  `dist\addons-entry.json` and `tools\dev-addons.json`.
- Status: listed at `0.1.0`. Public repo https://github.com/MrNizzy/mrpicker,
  release `v0.1.0` built by GitHub Actions (`mrpicker-0.1.0-x64.zip` and
  `-arm64.zip`), and PR
  [#6847](https://github.com/gelenmedya/rustyfiles/pull/6847) merged into
  `addons.json` on 2026-12-27. Release `v0.2.0` is prepared locally (version
  bump, docs, store listing update text, packaging); tag, CI release, VT scans
  and the upstream update PR are pending.

## License

MIT — see `LICENSE`. The icon artwork is CC BY 4.0; see
`THIRD-PARTY-NOTICES.md` and `assets/ICON-LICENSE.md`.

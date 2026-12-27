# mrpicker

`mrpicker` is a PowerToys-style screen color picker packaged as a community
add-on for [rustyfiles](https://github.com/gelenmedya/rustyfiles). It lives in
the tray behind a global hotkey (`Ctrl+Alt+C` by default), opens a dimmed
full-screen overlay with a magnifier loupe that follows the cursor without
stealing focus, copies the sampled pixel as HEX, RGB or HSL, and keeps the last
20 colours.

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

The screenshots use a synthetic colour backdrop and isolated settings; no
desktop or personal data is shown.

## Features

- Global activation hotkey `Ctrl+Alt+C`, configurable from the settings window
  with a chord recorder that validates a new chord before saving it.
- Full-virtual-desktop dimmed overlay (50% dim) plus a rounded 15×15
  magnifier loupe card that follows the cursor, highlights the centre pixel,
  shows the live colour value and swatch, and clamps inside the virtual screen
  across multiple monitors and mixed DPI.
- Non-activating overlay: the app you came from keeps focus, so `Ctrl+V` pastes
  the copied colour immediately. Left click copies; `Esc`, right click or
  pressing the hotkey again cancels.
- Clipboard formats: HEX `#rrggbb` (default, lowercase), RGB
  `rgb(r, g, b)` and HSL `hsl(h, s%, l%)`.
- Clipboard writes use `CF_UNICODETEXT` and retry briefly if another process
  holds the clipboard. After a left click the overlay confirms `Copied` or
  `Copy failed` for ~600 ms and closes.
- Tray icon with left-click pick and a menu for Pick color, History, Settings
  and Quit.
  If the hotkey cannot be registered, a tray notification warns the user and
  Settings lets them record another chord.
- Settings window (native Win32, custom-drawn with anti-aliased shapes): logo
  header, hotkey recorder, default format rows with live samples and swatch,
  autostart toggle, language segmented control (System / English / Español),
  20-colour history tiles with Clear and click-to-copy, and About. It follows
  the rustyfiles look (theme, accent and font/text scale) and language, and is
  keyboard-navigable (Tab/Shift+Tab, Enter/Space, arrow keys, Esc).
- History keeps the last 20 unique colours, newest first, with no timestamps;
  it is persisted and can be cleared from Settings.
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
[#6847](https://github.com/gelenmedya/rustyfiles/pull/6847), merged). Open
rustyfiles settings, go to Add-ons, select `mrpicker` and install it.
rustyfiles downloads the zip for the machine architecture and runs
`mrpicker --uninstall` when removing the add-on. The release is
[v0.1.0](https://github.com/MrNizzy/mrpicker/releases/tag/v0.1.0).

### Standalone zip

Download `mrpicker-<version>-x64.zip` (or `-arm64.zip`) from the GitHub
release, extract it, and run `mrpicker.exe`. The zip contains `mrpicker.exe`
and `LICENSE.txt` at its root; there is no installer. Plain start runs resident
(tray + hotkey). Use the Settings tray menu item to enable autostart if you
want it.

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
  `look.json` for testing; mrpicker also stores its state file
  (`mrpicker-state.json`) next to those settings when this variable is set.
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
   original app keeps focus.
3. Left-click to copy the colour and add it to history. `Esc`, right-click or
   pressing the hotkey again cancels without copying.
4. Right-click the tray icon for **Pick color**, **Settings** and **Quit**.

Open **Settings** from the tray menu to record a new hotkey, choose the default
format (HEX/RGB/HSL), toggle autostart, override the language, view the
20-colour history and clear it, or see the version/about line. The settings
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
  untouched; settings and history are not deleted.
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
| rustyfiles look/language | `%APPDATA%\rustyfiles\settings.toml`, optional `look.json` in the theme/install layout | `RUSTYFILES_CONFIG_DIR` (settings file), `RUSTYFILES_LOOK` (absolute `look.json`) |
| Autostart registration | `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` value `mrpicker` | user settings toggle only |
| Local add-on manifest (rustyfiles) | remote catalog | `RUSTYFILES_ADDONS_MANIFEST` |

`settings.toml` keys:

- `default_format` — `"hex"` (default), `"rgb"` or `"hsl"`.
- `hotkey` — chord text, default `"Ctrl+Alt+C"` (normalized on read).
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

### Icon assets

`tools/make_icon.ps1` regenerates `assets/mrpicker.png` (256×256 store/release
icon) and `assets/mrpicker.ico` (16/32/48/256 multi-size) with Windows
`System.Drawing`:

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File tools/make_icon.ps1
```

The store entry points `icon` at `mrpicker.png` uploaded on the release tag.
The tray icon uses the standard system application icon because no resource
compiler (`windres`/MSVC `rc`) is required by the local GNU build.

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
  `{"addons":[...]}` for local development.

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

1. Create the GitHub repository `MrNizzy/mrpicker` (public), add the remote
   and push `main`/`feat/mrpicker` as appropriate.
2. Push a tag `v0.1.0` matching `Cargo.toml` (or run the Release workflow
   manually with `tag: v0.1.0`); the workflow publishes the release assets.
3. Append the generated `dist\addons-entry.json` entry to
   `gelenmedya/rustyfiles` `addons.json` and open a PR using the template in
   `store/listing.md`.

## Community listing status

- Track: community add-on, id `mrpicker`, executable `mrpicker.exe`, MIT
  license, `by: "community"`, `author: "MrNizzy"`,
  `source: "https://github.com/MrNizzy/mrpicker"`, `experimental: true`,
  `uninstall: "--uninstall"`.
- Final English `summary`/`description`/`usage`, behaviour notes, the PR text
  for `gelenmedya/rustyfiles` and the community-rules checklist live in
  `store/listing.md`; `tools/package_addon.ps1` writes the same text into
  `dist\addons-entry.json` and `tools\dev-addons.json`.
- Status: listed. Public repo https://github.com/MrNizzy/mrpicker, release
  `v0.1.0` built by GitHub Actions (`mrpicker-0.1.0-x64.zip` and
  `-arm64.zip`), and PR
  [#6847](https://github.com/gelenmedya/rustyfiles/pull/6847) merged into
  `addons.json` on 2026-12-27.

## License

MIT — see `LICENSE`.

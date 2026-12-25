# mrpicker — Color Picker add-on for rustyfiles (design)

Status: proposal, no code yet.
Upstream contract: `gelenmedya/rustyfiles` → `docs/addons.md` (add-on store and manifest rules).

## 1. Goal

A screen color picker in the spirit of PowerToys Color Picker, shipped as a rustyfiles add-on:
a global hotkey opens a magnifier overlay over the screen; a click samples the pixel under the
cursor and copies its value to the clipboard in the chosen color format. Stays resident in the
tray, remembers history, follows the user's language and the rustyfiles look.

Proposed identity (open): id `mrpicker`, executable `mrpicker.exe`, license MIT,
source in its own public repo.

## 2. Non-goals

- Not an in-process plugin: no hooks into rustyfiles' file list, context menu or preview pane
  (third-party add-ons get none; only built-in ids have hard-coded hooks).
- macOS/Linux (the add-on store selects only Windows `x64`/`arm64` assets).
- Editing colors of document palettes, OCR of color names from images, eyedropper inside apps.
- Automatic silent start: autostart is always an explicit user toggle.

## 3. Contract with rustyfiles

| Aspect | Commit |
| --- | --- |
| Launch args | `--theme <system\|light\|dark\|black> --lang <code>` — unknown args ignored |
| Environment | `RUSTYFILES_LOOK` = absolute path to `look.json` (version 1: `theme`, `theme_setting`, `language`, `accent`, `font`, `text_percent`, `material`, `glass`, `colors`) |
| Fallback | Without `RUSTYFILES_LOOK`, look for `look.json` two folders above the exe; without it use system values |
| Data | Own settings under `%APPDATA%\mrpicker\` (never inside the add-on folder: updates/remove wipe it) |
| Uninstall | Entry `"uninstall": "--uninstall"`; process exits ≤ 2 min, after removing its own autostart value and app data |
| Package | One zip per arch, `mrpicker.exe` at zip root, deps beside it; releases from CI on tag `vX.Y.Z` |
| Manifest | Entry appended to upstream `addons.json`: `files{x64,arm64:{url,sha256,size}}`, `icon`, `summary`/`description`/`usage` (English), `by: "community"`, `author`, `experimental: true` |
| Local test | `RUSTYFILES_ADDONS_MANIFEST=<file>`, `RUSTYFILES_CONFIG_DIR=<dir>`, `RUSTYFILES_MULTI_INSTANCE=1` |

## 4. Architecture

Single Rust binary, Win32 via the `windows` crate, no runtime beyond the system. Optional
`rf-glass` (git dep, per `docs/addons.md`) only if the settings window wants the same material.

```
main (message loop)
 ├─ cli          parse --theme/--lang/--pick/--uninstall; ignore unknown
 ├─ instance     named mutex; second launch signals the first (WM_COPYDATA/event)
 ├─ hotkey       RegisterHotKey from config; conflict → tray notice + fallback
 ├─ overlay      full-virtual-screen topmost layered window (WS_EX_NOACTIVATE|TOOLWINDOW)
 ├─ capture      GDI BitBlt of the virtual desktop into a DIB, DPI-aware (PerMonitorV2)
 ├─ picker       coordinate mapping, pixel sample, 1x1..NxN zoom grid rendering
 ├─ color        RGB↔HEX↔HSL↔HSV conversions; format templates
 ├─ clipboard    OpenClipboard with retry, CF_UNICODETEXT
 ├─ history      bounded ring (default 20), persisted JSON in %APPDATA%\mrpicker
 ├─ tray         Shell_NotifyIcon: Pick, History, Settings, Quit
 ├─ config       config.json (hotkey, format, show_name, autostart, mouse actions)
 ├─ look         look.json reader for theme/accent/font; re-read on open
 ├─ i18n         embedded en + es (follow --lang, English fallback)
 └─ uninstall    --uninstall: remove HKCU Run value, delete %APPDATA%\mrpicker
```

### Pick flow (non-activating overlay)

1. `WM_HOTKEY` (or tray "Pick", or `--pick`) → hide tray menu, snapshot the virtual desktop once
   (`BitBlt` from `GetDC(NULL)` over `SM_XVIRTUALSCREEN/Y/CX/CY`, negative origins allowed).
2. Create/show the overlay covering all monitors, `WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE`
   (painted via layered window; no focus change, so the target app keeps its caret).
3. Install temporary `WH_MOUSE_LL` + `WH_KEYBOARD_LL` hooks:
   - mouse move → move magnifier (follows cursor, clamps to monitor), repaint;
   - left down → sample pixel from the snapshot, copy to clipboard, push history, close;
   - right down → close (configurable);
   - `Esc` → close. Hotkey pressed again while overlay open → close.
4. Hooks removed; overlay hidden. The original app still has focus, so `Ctrl+V` pastes directly.
5. Toast/feedback is drawn inside the overlay for ~600 ms (or a tray balloon) — never a separate
   window that steals focus.

Why non-activating: a normal focused full-screen window would deactivate the app the user came
from and break the pick-then-paste flow; input therefore comes from low-level hooks, not window
messages. Trade-off: hooks must be installed only while the overlay is visible.

### Overlay rendering

- Magnifier: zoomed cells (default 11–15 px grid, zoom factor from monitor DPI), crosshair on the
  center pixel, hex/rgb label, current color rectangle next to the panel.
- Two layers: dimmed snapshot + magnifier panel; prefer `UpdateLayeredWindow` (per-pixel alpha,
  cheap repaints of the panel region only).
- Colors of the panel follow `look.json` (`theme`, `accent`, `colors`) with system dark/light
  fallback; text scaled by `text_percent` within sane bounds; font from `look.json` if present.

## 5. Color model and formats

- Internal value: `(r, g, b)` u8; alpha ignored (screen pixels).
- Built-in formats with copy templates:
  - HEX `#rrggbb` (default, lowercase per PowerToys-style; configurable case),
  - RGB `rgb(r, g, b)`,
  - HSL `hsl(h, s%, l%)`,
  - optional HSV/HSB, CSS `#rrggbbaa` (ff), C#/Java ARGB for later phase.
- Custom formats (phase F4): template string with variables `{r} {g} {b} {hex} {h} {s} {l} {v}`,
  per-format enable/disable/reorder — same model as PowerToys, stored in config.
- Color name (F4, optional): nearest name from an embedded CSS/X11 name table, computed in sRGB
  distance (ΔE-style optional), displayed when `show_name` is on; offline only.
- Clipboard write retries briefly if another process holds it; on failure the overlay keeps its
  text label so the user can read the value.

## 6. Settings and lifecycle

- `config.json` under `%APPDATA%\mrpicker\`:
  `{hotkey: {mods:[], vk:""}, default_format:"hex", formats:[...], show_name:false,
    autostart:false, mouse:{right:"cancel", wheel:"change_zoom"}, language:null, zoom:12}`.
- Settings window (F3): hotkey recorder (validates via temporary `RegisterHotKey`), format list,
  autostart checkbox, language override, "about". Opened from tray; follows look/theme.
- Autostart: toggling writes/removes `HKCU\Software\Microsoft\Windows\CurrentVersion\Run\mrpicker`
  = `"<exe path>" --resident`. Only the user toggle writes it; `--uninstall` always removes it.
- Single instance: second launch (from Settings › Add-ons › Open, or a desktop shortcut) forwards
  `--pick` to the running instance, or starts resident if none (a launch with no args starts
  resident with tray + hotkey).
- Idle footprint: no timers, no polling; tray + message loop only.

## 7. Failure modes and mitigations

| Risk | Mitigation |
| --- | --- |
| Hotkey already taken (`RegisterHotKey` fails) | Tray notice + settings opens on hotkey editor; suggest fallback (e.g. `Ctrl+Alt+C`) |
| Multi-monitor / mixed DPI | PerMonitorV2 manifest; virtual screen rect; map physical↔logical consistently from one source |
| HDR / wide gamut | GDI snapshot is 8-bit sRGB-composited; document limitation ("values as other apps see them") |
| Protected/DRM content | Snapshot may be black; accept and say so in the store description |
| Exclusive fullscreen games | Overlay cannot show; acceptable, no workaround |
| Hook leak/crash | Hooks installed only during pick; `--uninstall` and process exit remove them; no driver, no UAC |
| Focus/typing in target app | `WS_EX_NOACTIVATE` overlay + low-level hooks keep focus in target (see §4) |
| Update wipes data | Settings/history live in `%APPDATA%`, outside `<addons root>\mrpicker\` |

## 8. Delivery plan

Each phase is a reviewable slice with tests/checks; no phase starts before the previous one is
verified manually against the local manifest.

- **F0 — Foundations**: repo (Cargo, MIT, README), CI (build x64/arm64, tests, release on
  `vX.Y.Z`), `--theme/--lang` parsing, `RUSTYFILES_LOOK` reader, single instance, local
  `addons.json` manifest for a dev loop with the env vars above. Done when the add-on installs,
  launches and is removed from a real rustyfiles build.
- **F1 — Capture + overlay**: hotkey registration, virtual-desktop snapshot, non-activating
  overlay with magnifier and crosshair, click samples, Esc/right-click cancels. Checked on
  single and dual monitor, 100% and 150% scaling.
- **F2 — Clipboard + formats**: conversions, clipboard copy, in-overlay confirmation, config file
  with default format. Unit tests for conversions and format templates.
- **F3 — Residency + settings**: tray menu, autostart toggle, settings window, `--pick`,
  `--uninstall` cleanup. End-to-end: pick → paste into another app without losing focus.
- **F4 — Parity**: history palette persisted, custom formats (add/edit/remove/reorder), color name,
  activation behavior (copy only / copy and keep open), mouse actions, HSV format.
- **F5 — Store listing**: icon + screenshots, English summary/description/usage, zip SHA-256/size
  in `files`, tests `cargo test` before PR, PR to upstream `addons.json` (`experimental: true`).

## 9. Reference add-ons: official (hypersnip, hypertask) vs community (notchi)

Being "official" does not change packaging: still a separate exe, zip per arch, SHA-256, MIT,
release from CI, entry in `addons.json`. What it adds is **code in rustyfiles written for that
id** (a community add-on gets none of it) and conventions shared with the official siblings.

### Hooks rustyfiles gives an official id (hypersnip evidence)

- Settings card controls owned by rustyfiles: a switch that makes Win+Shift+S, the control
  centre's Snip button and `rustyfiles --snip` call hypersnip instead of the built-in snipper,
  with fallback if hypersnip fails (`addons_page.rs:1326-1334`); a tools switch that reads and
  writes hypersnip's own `settings.toml` (`addons.rs:932-975`, `addons_page.rs:1191-1206`).
- Update path knows hypersnip may keep a resident process and restarts it after update
  (`addons_page.rs:607-615`).
- Extra CLI verbs the app calls: `--snip`, `--delay`, `--settings`, `--resident`,
  `--copy <address>`, `--open hypersnip:snip/<id>`, `--toast-activated` (`src/args.rs`).
- HyperIsland / notification actions invoke those verbs; a toast activator COM CLSID in HKCU
  routes notification clicks back to the exe (`src/win/activator.rs`, README).
- Store entry `by` omitted/`rustyfiles` gives the rustyfiles badge; `experimental` is independent
  of community status (hypersnip is both official and experimental).

### Second official sample: HyperTask (hypertask)

- Same stack and shape as hypersnip: GPUI (`gpui-kit` + `rf-gpui` fork pinned), `rf-glass` pinned
  to the same rustyfiles rev, Inal Sans fonts, rustyfiles locale JSON format, `.rc` icon,
  edition 2024, MIT. Also pulls a rustyfiles crate from git (`rf-startup`, for startup apps).
- Own files split: config in `%APPDATA%\hypertask\rules.toml` (or `$HYPERTASK_CONFIG_DIR`), UI
  state in `%LOCALAPPDATA%\HyperTask\state.json` (or `hypertask-state.json` next to rustyfiles'
  settings when `RUSTYFILES_CONFIG_DIR` is set).
- CLI: `--lang`/`--theme` (both forms, unknown ignored), `--uninstall` (rustyfiles removing it:
  undo what it put outside its folder, then exit), `--after <pid>` for its own admin restart, and
  private helper verbs `--replace-task-manager` / `--restore-task-manager` /
  `--open-task-manager` that run the elevated job and exit. It must also ignore an exe path passed
  first by Windows IFEO as Task Manager replacement.
- Single instance the "official" way: named pipe `\\.\pipe\rustyfiles-hypertask-<user SID>`
  (same user + SYSTEM only, medium integrity label so an unelevated start reaches an elevated
  instance); second start brings the running window forward and exits. If the pipe fails, a
  window still opens.
- Read-only look modules are duplicated across official repos
  (`src/look/{rf_settings,watch,theme_folder,accent,palette,resolve,kit}.rs`), reading rustyfiles'
  `settings.toml` + theme folder and following changes within ~2 s; `--theme` colours only the
  first frame and stands in when settings are missing. Without `--lang`, Windows' display
  language is used and missing strings fall back to English.
- Rustyfiles-side hooks for this id: `IN_START` makes the installer create Start-menu (and
  optional desktop) shortcuts for it (`addons.rs:207`); the add-on card gets its own switches
  `dock_hypertask` (Dock/Start Task Manager opens HyperTask) and `hypertask_key`
  (Ctrl+Shift+Esc while rustyfiles runs, no registry change) (`addons_page.rs:1357-1380`);
  install/remove runs the elevated Task Manager replacement helper (`addons_page.rs:803`); its
  store summary/description/usage are localized in rustyfiles' own locale files
  (`addons_page.rs:439-462`), not only read from the English manifest text.
- No elevation of its own unless the user opts in: the Task Manager replacement asks through
  UAC only from that explicit toggle; the default is a normal-rights window.

### Community sample: Notchi (notchi)

- Listed in upstream `addons.json` with `by: "community"`, `author: "NiAlCa"`, per-arch
  `files{url,sha256,size}`, `uninstall: "--uninstall"`, an icon hosted on its own release, and
  English `summary`/`description`/`usage` shown as-is (no localized copy in rustyfiles).
- No upstream code, no id-specific hooks: it lives entirely on the generic contract
  (`--theme`/`--lang`, `RUSTYFILES_LOOK`/settings reading, `--uninstall`) plus its own CLI
  verbs (`--settings`, `--quit`, bare start = open). Unknown args are ignored.
- Own stack, not GPUI: Win32 + Direct2D/DirectComposition/DirectWrite and its own HLSL glass
  shader, `windows` crate pinned; app + core workspace; ~1–2 MB exe. No `rf-glass`, `rf-gpui`
  or `gpui-kit` dependency. README English + `README.es.md`; code comments in Spanish.
- Look: reads rustyfiles' `settings.toml` (`RUSTYFILES_CONFIG_DIR` or `%APPDATA%\rustyfiles`)
  for theme/language/accent/backdrop/theme folder/glass values, parses only top-level keys,
  falls back to the launch args, and derives the accent from the active theme, rustyfiles'
  accent or Windows' `AccentPalette`. One of its style presets follows rustyfiles.
- Packaging automation: `tools/package_addon.ps1` builds per target, produces
  `notchi-<version>-<arch>.zip` with `notchi.exe` at the root + `LICENSE.txt`, extracts the
  256 px icon from the `.ico`, and writes `addons-entry.json` (URL, SHA-256, size) ready to
  append to upstream `addons.json`.
- Update handover done by the add-on itself (no rustyfiles special-case): a stable launcher
  copy `<root>\notchi-start.exe` is what the Run key points at; it reads `installed.json` and
  delegates to the installed version folder. A plain Open from a newer version asks the old
  running instance to quit; commands carry the sender's packed version
  (`X.Y.Z` → 10 bits each) so an older instance never evicts a newer one.
- Layout detection: `Standalone` vs `Addon{root, version}` vs `Launcher{root, target}` from
  the exe path + `installed.json`, so one binary works installed by rustyfiles or unpacked
  anywhere; `--uninstall` in addon mode removes only a Run value pointing inside its own root,
  signals the running instance to quit and waits ≤ 3 s; standalone `--uninstall` does nothing.
- Autostart discipline: in add-on mode it never enables itself on first run; it asks the user
  ("Start with Windows?") and writes the Run value only on Yes. Settings stay in
  `%APPDATA%\Notchi` after removal. No admin rights, no self-update, one declared network use.

### Conventions shared by both tracks (official and community)

- `--theme` and `--lang` parsed in both `--flag value` and `--flag=value` forms, unknown args
  ignored; `--lang` missing falls back to Windows' display language; `--uninstall` accepted as
  the manifest's uninstall arg; data under `%APPDATA%\<id>` (or `<ID>_CONFIG_DIR`).
- (Official siblings only) look shared as duplicated `look` modules with GPUI/rf-glass parity,
  `IN_START` shortcuts, settings-card switches, localized store copy, update-path handling.

### Conventions shared with official siblings

- Look: reads rustyfiles' `%APPDATA%\rustyfiles\settings.toml` (or `RUSTYFILES_CONFIG_DIR`) for
  theme, accent, backdrop, theme folder, animations, font, text_percent and glass parameters,
  plus the theme folder, and watches for changes while running; `--theme` is only the fallback
  (`src/look/rf_settings.rs`, `look/watch.rs`).
- Own config is TOML at `%APPDATA%\<id>\settings.toml`, with `<ID>_CONFIG_DIR` and
  `<ID>_MULTI_INSTANCE=1` test overrides (instead of JSON for our config).
- Lifecycle convention: plain start opens the settings window and exits on close; the process
  stays only to hold the hotkey; `--resident` is what autostart runs (HKCU Run, opt-in, quotes
  the exe); no tray icon required.
- UI/toolkit parity: GPUI via `gpui-kit` + rustyfiles' fork `rf-gpui`, `rf-glass` pinned to the
  same rustyfiles rev, Inal Sans fonts, rustyfiles' locale format, `.rc` icon embedding.
- Notifications: a toast activator CLSID per app (if notifications are used at all).

### What this changes in our design if mrpicker is official

1. Config: `settings.toml` (TOML, semantic) at `%APPDATA%\mrpicker\`, plus the env overrides;
   rustyfiles can then show/edit our main switches on the add-on card.
2. Look: read rustyfiles' `settings.toml` and theme folder directly and watch changes, not only
   `look.json` on open; theme the settings window like rustyfiles.
3. Lifecycle: adopt the official no-tray convention (settings window as entry point, resident
   only for the hotkey / `--resident`) or justify a tray as a deliberate exception.
4. New integration surface only available upstream: a `rustyfiles --pick` command (and/or a
   Settings button) that calls `mrpicker --pick`; update path handling for a resident
   instance; optionally a mrpicker toast activator. These need upstream changes in
   `gelenmedya/rustyfiles`, so they are a separate PR and a coordinated release.
5. Overlap to settle: hypersnip already includes a colour picker tool inside its annotation bar;
   an official mrpicker should either be the shared picker those flows call or clearly stay
   a standalone capture add-on.
6. Unchanged: separate exe, no in-process hooks, package/manifest rules, `--theme/--lang`,
   `uninstall` cleanup, autostart opt-in, user rights, and phases F0–F5 (F3 gains settings
   integration; F4/F5 unchanged).
7. Both official samples (hypersnip, hypertask) confirm what an official mrpicker would look
   like in practice: GPUI settings window with the duplicated `look` modules reading rustyfiles'
   `settings.toml`; config TOML in `%APPDATA%\mrpicker`, UI state JSON in
   `%LOCALAPPDATA%\mrpicker` (with the `RUSTYFILES_CONFIG_DIR` special case); a named-pipe
   single instance (user SID, medium integrity); `--uninstall`; locale files in rustyfiles'
   format with English fallback. New upstream hooks worth asking for: `IN_START` shortcut
   creation, a "Pick colour" command in Dock/Start or a rustyfiles switch that owns the global
   hotkey (works while rustyfiles runs, no resident process needed), localized card copy, and
   update-path handling for a resident instance. No UAC helper verbs are needed (no HKLM state).
8. The community sample (notchi) shows the leaner track: same generic contract, no upstream
   code, own Win32/Direct2D stack (fine for our overlay-first add-on and smaller exe), own
   packaging script that emits the `addons.json` entry with hashes/sizes/icon. If mrpicker
   stays community: skip GPUI/rf-glass, adopt the stable launcher for autostart, the
   version-aware Open handover for updates, layout detection from `installed.json`, the
   quit-on-`--uninstall` handshake (remove only Run values inside its own root), the
   settings.toml+theme-folder look reader with arg fallback, and the script that generates
   the manifest entry for the PR (`by: "community"`, `author`, English copy, icon on release).
   Only the `addons.json` PR touches upstream; there are no card switches, shortcuts or
   localized store text.

## 10. Performance and footprint: which stack wins

Comparison evidence from the reference add-ons:

| Reference | Stack | Measured footprint |
| --- | --- | --- |
| HyperTask | GPUI + rf-gpui + rf-glass | 58 MB private memory and 0.15 % CPU on the Processes tab; its budget is 120 MB / 1 % CPU; an idle window only meets budget when nothing moves; flowing charts cost 2–10 % CPU (the README attributes it to GPUI's cost of drawing a window) |
| Notchi | Win32 + Direct2D/DirectComposition, no UI framework | ~2 MB program, 0 % CPU idle, ~10 MB memory with the notch closed; glass styles cost ~75 MB and some CPU |
| HyperSnip | GPUI + rf-gpui + rf-glass | no footprint published; same framework cost profile |

For a tool that sits idle waiting for a hotkey and shows an overlay for a second or two, the community stack
(Win32 message loop + Direct2D/DirectComposition / layered windows) is the better alternative on speed and minimum
resources. GPUI's look parity is only worth its baseline cost if the settings window must match rustyfiles pixel
for pixel (the official track); the pick overlay is custom either way.

### Decisions to keep the footprint minimal

1. **Idle = one hidden message-only window + `RegisterHotKey`.** No visible window, no GPUI runtime, no
   rendering, no timers or polling while resident. Target: 0 % CPU and ≤ 10 MB RSS at rest, exe ≤ 5 MB.
2. **Lazy subsystems**: DirectComposition/Direct2D and the settings window initialise only when the overlay
   or settings actually open; the resident process starts none of them.
3. **Capture once, on a worker thread**: one `BitBlt` of the virtual desktop into a reused DIB on hotkey;
   target hotkey→first overlay frame ≤ 100 ms on 1080p and ≤ 200 ms on a 4K multi-monitor setup.
4. **Never repaint the full screen per mouse move**: split the overlay into a static dim layer (drawn once)
   and a small loupe surface that follows the cursor, updated only in its own small region (DirectComposition
   visual transform or layered window of loupe size), capped at 60 fps; no per-move allocations.
5. **Deferred work off the input path**: history persistence and clipboard retries after the pick, never
   before it; `Esc`/click closes without waiting on disk.
6. **Release profile**: `opt-level = 3`, `lto = "thin"`, `strip = true`, no `self_update`-style crates;
   the `windows` crate with only the features used (as Notchi does).
7. If the official track is chosen, keep the settings window in GPUI only if parity is required, and never
   load GPUI in the resident path that owns the hotkey: a separate lighter resident (Win32) can spawn or
   embed the GPUI settings window, keeping the idle cost at the community budget.

## 11. Decisions (resolved)

1. Name/id/exe: `mrpicker` (`mrpicker.exe`), config in `%APPDATA%\mrpicker\`.
2. Default hotkey: `Ctrl+Alt+C`, configurable; conflict notice + fallback in settings.
3. History: 20 colors, no timestamps, clearable in settings.
4. Overlay: full dim + magnifier panel (non-activating, target keeps focus).
5. Settings window: plain Win32 + Direct2D, no GPUI, no rf-glass.
6. Track: community add-on (no upstream code; only PR to `addons.json`).

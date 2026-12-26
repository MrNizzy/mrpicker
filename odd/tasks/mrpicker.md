# mrpicker — PowerToys-style Color Picker add-on for rustyfiles

Community add-on, id `mrpicker`, exe `mrpicker.exe`, Windows x64/arm64, lean Win32 + Direct2D/DirectComposition
stack (no GPUI). Design: `DESIGN.md`. Upstream contract: `gelenmedya/rustyfiles` → `docs/addons.md`.

## Specs

S1 Identity and track: store id `mrpicker`, executable `mrpicker.exe`, community listing (`by: "community"`);
no code upstream in rustyfiles, only the PR that appends the entry to `addons.json`. User's choice verbatim:
"mrpicker"; "Vamos con esa decisión entonces" (approved the lean native stack and community track from
DESIGN.md §10).

S2 Hotkey: default global activation hotkey `Ctrl+Alt+C`, configurable from settings. If `RegisterHotKey`
fails (taken), notify through the tray and open the hotkey editor, suggesting a fallback. User's choice
verbatim: "Ctrl+Alt+C".

S3 Overlay: full-screen dimmed snapshot + small magnifier panel following the cursor, non-activating (the
target app keeps focus), showing the live color value. Left click copies; `Esc` or right click cancels. User's
choice verbatim: "Pantalla atenuada + panel lupa".

S4 History: the last 20 colors, no timestamps, persisted, clearable from settings. User's choice verbatim:
"20 colores, sin fechas".

S5 Clipboard formats: HEX `#rrggbb` (default), RGB `rgb(r, g, b)`, HSL `hsl(h, s%, l%)`; default format
selectable in settings. Clipboard write retries briefly if another process holds it; on failure the overlay
keeps showing the value.

S6 rustyfiles add-on contract: parse `--theme <system|light|dark|black>` and `--lang <code>` in both
`--flag value` and `--flag=value` forms; unknown args ignored. Read rustyfiles' look from `RUSTYFILES_LOOK`
(`look.json`) and/or `%APPDATA%\rustyfiles\settings.toml` (+ theme folder; `RUSTYFILES_CONFIG_DIR` honoured)
with fallback to launch args; language from `--lang`, else Windows display language, missing strings fall
back to English. Own data under `%APPDATA%\mrpicker\` (or `MRPICKER_CONFIG_DIR`; state under
`%LOCALAPPDATA%\mrpicker\` with the `RUSTYFILES_CONFIG_DIR` special case). Support `--pick`, `--settings`,
`--resident`, `--quit`, `--uninstall`. Zip per arch with `mrpicker.exe` at the root; releases from CI on tag
`vX.Y.Z`; `addons.json` entry has per-arch `files{url,sha256,size}`, `uninstall: "--uninstall"`, icon,
English `summary`/`description`/`usage`, `by: "community"`, `author`, `source`.

S7 Performance and footprint: idle resident = hidden message-only window + `RegisterHotKey`, no rendering, no
timers, no polling. Targets: 0 % CPU at rest, ≤ 10 MB RSS, exe ≤ 5 MB; hotkey→first overlay frame ≤ 100 ms
on 1080p and ≤ 200 ms on 4K multi-monitor; never repaint the full screen per mouse move (static dim layer +
small loupe surface updated only in its region, ≤ 60 fps); D2D/DComposition and the settings window
initialise lazily; release profile `opt-level=3`, `lto="thin"`, `strip=true`.

S8 Lifecycle: single instance; a second launch signals the running instance (Open/Pick/Settings/Quit/
Uninstall, with sender version so a newer Open makes an older instance quit). Layout detection from the exe
path + `installed.json`: `Standalone`, `Addon{root, version}`, `Launcher{root, target}`. Autostart is always
an explicit user toggle: in add-on mode never enabled without asking; Run value points at the stable launcher
copy `<root>\mrpicker-start.exe` which delegates to the installed version. `--uninstall` removes only a Run
value pointing inside its own add-on root, signals the running instance to quit (≤ 3 s), and leaves
standalone copies untouched. Plain no-arg start runs resident (tray + hotkey) or opens settings per
DESIGN.md §6; `--settings` opens settings; `--quit` exits.

S9 Settings and tray: tray menu (Pick color, History, Settings, Quit); settings window (Win32/D2D, follows
rustyfiles look) with hotkey recorder, default format, autostart toggle, history list/clear, language
override, about. No UAC, no self-update, no silent start.

S10 Tests: deterministic unit tests for every pure rule above (arg parsing, look/settings parsing, layout
detection, version packing, color conversions/formatting, history ring persistence, Run-value path checks,
uninstall target checks); `cargo test` and `cargo clippy` green before each work-unit commit.

## Tasks

| ID | Task | Specs | Route | Commit |
| --- | --- | --- | --- | --- |
| T1 | F0 scaffold: gitignore, Cargo.toml, build config for Windows GNU self-contained linker, src skeleton, args parser + tests, look/settings reader + tests, layout detection + tests, local dev manifest + `addons-entry.json` generator script, CI workflow, LICENSE, README | S1, S6, S8, S10 | gentle-ai-worker | 3d00017 |
| T2 | F1 hotkey, tray, virtual-desktop capture worker, non-activating dim overlay + loupe, click/Esc cancel | S2, S3, S7 | gentle-ai-worker | bf6ba20 |
| T3 | F2 color conversions/formats, clipboard copy + retry, in-overlay confirmation, config defaults | S5, S10 | gentle-ai-worker | 84ff6d9 |
| T4 | F3 resident lifecycle, stable launcher, autostart toggle, settings window, `--pick`/`--settings`/`--quit`, update handover, `--uninstall` cleanup | S6, S8, S9 | gentle-ai-worker (T4a/T4b) | b2c2853, 62d3361 |
| T5 | F4 history (20, no timestamps), history UI, clear, optional custom formats/color name per DESIGN.md | S4, S9 | gentle-ai-worker | da431a8 |
| T6 | F5 store listing: icon/screenshots, English store copy, release zip workflow, addons entry with sha256/size, full test pass, PR to `addons.json` | S1, S6, S10 | gentle-ai-worker (PR pending user) | 7757846 |
| T7a | App logo pipeline: keep user SVG in assets/mrpicker.svg, render matching PNG/ICO/BGRA assets, runtime logo for tray/window/settings, refresh store icon | S11 | gentle-ai-worker | 36d0112 |
| T7b | Picker overlay polish: larger modern loupe panel, cleaner grid, centre highlight, formatted value, hint and Copied state, balanced dim | S11, S3, S7 | gentle-ai-worker | 3501717 |
| T7c | Settings window polish: spacious layout, logo header, custom-drawn controls, segmented format/language, toggle, history tiles, focus/hover states | S11, S9, S10 | gentle-ai-worker | 9d5bb96 |
| T7d | Anti-aliased custom-drawn shapes in the settings window + glyph-only transparent logo (regenerate assets, drop header tile) | S12, S11, S10 | gentle-ai-worker | bce6b51 |

## Log

L1 (user): "¿Cómo se pueden crear complementos para esta app? https://github.com/gelenmedya/rustyfiles mira que tiene este apartado [Image #1]"

L2 (user): "¿Podemos hacer uno tipo Color Picker de PowerToys? [Image #1]"

L3 (decision): "Solo plan de arquitectura" — design document before code.

L4 (user): "Este es un complemento oficial de Rusty, ¿qué cambia según nuestra arquitectura? https://github.com/gelenmedya/hypersnip"

L5 (user): "Una comparación más con este otro oficial: https://github.com/gelenmedya/hypertask"

L6 (user): "y una extra para ver otro: https://github.com/NiAlCa/notchi este es comunitario y no oficial"

L7 (user): "Referente a la velocidad y el consumo minimo de recursos cual es la alternativa mejor?"

L8 (user): "Vamos con esa decisión entonces" — approved the community track and the lean
Win32 + Direct2D/DirectComposition stack (no GPUI) with the performance decisions in DESIGN.md §10.

L9 (answers to the open decisions): name "mrpicker"; hotkey "Ctrl+Alt+C"; overlay "Pantalla atenuada +
panel lupa"; history "20 colores, sin fechas".

L10 (evidence): commits 3d00017 (T1, 43 tests), bf6ba20 (T2, 65), 84ff6d9 (T3, 90), b2c2853 (T4a, 101),
62d3361 (T4b, 114), da431a8 (T5, 127), 7757846 (T6). Visual smoke: pick overlay (dim + loupe + live
#rrggbb) and settings window (history grid with swatches/HEX, Clear, latest-colour format samples,
hotkey Ctrl+Alt+C, autostart opt-in, language System/English/Español). Final checks: cargo test --locked
127 passed/0 failed; cargo clippy --all-targets --locked -- -D warnings clean; cargo build --release
--locked ok; tools/package_addon.ps1 -Arch x64 ok (zip 508100 bytes, sha256
69e80ee8d93e21cd8b147cffd49c0c2d67f21f0afbba4472a209906b58c41176, exe 1074688 bytes).
Pending external steps (user): create remote repo, push, tag v0.1.0, open PR to addons.json. Arm64 build only
on CI; tray icon uses the system default; optional parity items (custom formats, colour names) not implemented.

L11 (user bug report + fix): "Le di click pero no abrió nada, solo salio un log en la consola, continua".
Reproduced: a bare start ran resident with tray only (no visible window) and the release binary was a console-subsystem exe.
Fixed: release builds use `windows_subsystem = "windows"`; a bare start / add-ons Open opens the settings window (first launch and takeover) and a second Open brings the running instance's settings forward; README/listing updated. Verified visually (settings window opens on bare start) and tests 127 pass.

S11 UI polish and app logo: user request verbatim: "mejoremos la interfaz y agreguemos este icono como logo de la app:" with the SVG
`<svg xmlns="http://www.w3.org/2000/svg" width="1em" height="1em" viewBox="0 0 24 24"><path d="M0 0h24v24H0z" fill="none" /><path fill="none" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="m14 13l-5 5l-5 2l2-5l5-5M9 8l7 7m-2-2l1 1l4-4a3.536 3.536 0 0 0-5-5l-4 4l1 1" /></svg>`.
Use this glyph as the app logo (store icon, tray/window icon, settings header) and improve the settings window and picker overlay
presentation while keeping every existing behaviour and the S7 performance budgets.

L12 (user): "[Image #1] [Image #2] mejoremos la interfaz y agreguemos este icono como logo de la app:" followed by the SVG above.

L13 (evidence): UI polish delivered: 36d0112 (T7a logo), 3501717 (T7b overlay), settings redesign (T7c). Visual smokes: logo PNG (white pipette SVG on dark tile with accent border) used in tray/window; overlay card 260×336 with 15×15 grid, accent centre ring, swatch + bold formatted value, hint, 50% dim; settings window 560×700 custom-drawn cards (logo header, hotkey pill, format rows + live swatch, autostart toggle, language segments, history tiles + Clear, about footer). Checks: 154 tests pass, clippy clean, release exe 1,103,360 bytes, zip/entry refreshed.

S12 UI edge quality and logo-only glyph: user request verbatim: "Los bordes de las opciones se ven aserruchadas como si no tuviera buena definición, y el icono de la app tiene un borde azul, deja solo el icono".
Custom-drawn shapes in the settings window must be anti-aliased (no jagged rounded corners/circles), and the app logo must be the pipette glyph alone on a
transparent background (no rounded tile, no blue border).

L14 (user): "[Image #1] Los bordes de las opciones se ven aserruchadas como si no tuviera buena definición, y el icono de la app tiene un borde azul, deja solo el icono".

L15 (evidence): T7d commit above: software AA raster (src/raster.rs) for all custom-drawn shapes in the settings window, glyph-only transparent accent-blue logo in assets (PNG/ICO/BGRA) and header tile removed. Visual smokes: 3x zoom of format cards shows smooth anti-aliased rounded corners/circles with crisp ClearType text; header/window title show the blue pipette alone. Checks: 161 tests pass, clippy clean, release exe 1,104,384 bytes, zip/entry refreshed.

L16 (user): "Deja el icono en blanco". Logo glyph stroke switched from accent blue to white (transparent background unchanged); PNG/ICO/BGRA regenerated, appicon test updated, zip/entry refreshed.

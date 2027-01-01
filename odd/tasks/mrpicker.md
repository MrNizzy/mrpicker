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

S19 Material 3 Expressive redesign (chosen): user request L44 + reply verbatim "La expressive". Implement the chosen artboard `design/mrpicker-material3/02-expressive-canvas.html` in mrpicker's real custom-drawn Rust/Win32 stack (no new dependencies, no HTML copied verbatim, no deploy until user tests): expressive rounded tonal surfaces, larger typography, pill buttons/chips, expressive Settings and ColorPicker, overlay palette and Harmony. Preserve existing config/state/palette/theme/language/DPI/perf behaviour and S7 budgets.

S20 Harmony reference selection (fixes user report "no se puede hacer selección de un color en em modo de menú de armonía"): selecting any derived Harmony token with a click, arrow/digit navigation sets that colour as the new reference base; the reference preview and all derived tokens regenerate around it and the reference is marked visibly (ring + check + badge). Clicking the reference itself is a no-op. Enter/Space copies the reference colour (formatted) and keeps Harmony open with toast/history; action buttons Copy reference, Add reference (adds only reference to target palette) and Add all (adds all harmony tokens) are clickable; `A` adds all; `H`/`Esc` back. Harmony scheme chips are clickable for all 10 schemes; Tab/Shift+Tab and mouse wheel cycle schemes. Clicks on the card background/outside are consumed (no screen sample/close). Keyboard hint updated.

S21 Expressive visual scope: Harmony card follows the Expressive Canvas artboard adapted to fit desktop work areas (orbit base swatch with check, orbiting derived tokens with labels+hex, reference details capsule, expressive scheme chips, pill actions/hint/snackbar); overlay palette panel uses rounded expressive cards/swatch tiles with selected check and clickable hint/actions preserved; Settings keeps 560x700 client and all existing focus order/behaviour with expressive header, filled pill tabs, tonal cards, pill format buttons, expressive switch/history; ColorPicker keeps OKLCH/HSV field/hue/HEX/readouts/Cancel/Add-Apply, keyboard+drag, validation, AA contrast and client clamping, restyled expressive. Light/dark/black themes and accent override stay working with WCAG AA contrast; all new strings localized EN/ES with English fallback.

S23 Harmony screen-click sampling: while Harmony mode is open, clicking the screen outside the Harmony card and the loupe samples the pixel under the cursor (same colour the loupe/picker shows), promotes it to the new reference base and regenerates all derived harmony tokens, staying in Harmony without closing or exiting with H; it does not copy to clipboard, add history or auto-save. Clicks inside the card background or the loupe remain consumed no-ops; token/chip/action clicks and all existing keys are unchanged.

S24 Alt-revealed menus (replaces the earlier hide-everything peek): pressing Ctrl+Alt+C (or --pick) always opens only the picker overlay (dim snapshot + loupe; no palette/Harmony card visible). Holding a fresh Alt press after overlay activation shows the menus card on top of the still-visible picker (palette panel in Picker mode, Harmony card in Harmony mode); releasing Alt hides only the menu card and leaves the picker overlay visible. The Alt release from the initial Ctrl+Alt+C hotkey and auto-repeat are ignored; an Alt physically held at activation is not treated as a fresh press. Dim/loupe are never hidden by Alt. While menus are hidden, mouse moves still update cursor/loupe/colour, panel hover is skipped, and clicks bypass hidden panel/loupe hit tests to sample the screen directly (Picker: normal sample/copy/save/confirmation/close; Harmony: sampled colour becomes new reference and stays in Harmony). While menus are visible (Alt held) normal card interactions (swatches/tokens/chips/actions/outside-click rules) apply, and overlay keyboard shortcuts work even while Alt is physically held (menu-only shortcuts are ignored while menus are hidden; Esc/right-click/global cancel still close). Localized hints advertise Alt menus. When menus are hidden the loupe does not reserve the hidden card band: it follows the cursor freely and repositions immediately on show/hide; it only avoids the card while Alt menus are visible. While menus are hidden the loupe hint shows the active mode and how to reveal menus (`Picker · Hold Alt: menus` / `Harmony · Hold Alt: menus`, localized ES), switching back to the normal copy/Esc hint while menus are visible. User clarifications L51/L53.

S25 Advisory corrections from T13g/T13h review (user request L55): (R2-001) single authority for menu visibility — keyboard hook and runtime/loupe/panels all read/write one source of truth instead of separate atomic + PeekState field; (R2-002) rename PeekState/PeekTransition/peek classifiers and fields to menu-reveal terminology reflecting Alt-held menus; (R2-003) remove the discarded Alt parameter from map_overlay_key_for_mode_with_menus or encode allow-Alt explicitly; (R3-001) eliminate initial hotkey Alt missed-release race so the first fresh Alt press always reveals menus while initial hotkey Alt repeats/release remain ignored. Preserve all T13g/T13h behaviour and update tests.

S26 Onboarding tour (user request L55): an in-app tour for new users explaining how mrpicker works and what it can do, repeatable at any time. Modal tour inside the 560x700 Settings window with 4-6 illustrated steps covering: picker overlay (Ctrl+Alt+C, dim + loupe, picker-only default), Alt-revealed menus + palette (hold Alt, tiles, Tab/wheel, arrows, Enter/digits/click, screen click sampling), Harmony (Alt held + H, orbit reference selection, screen click updates reference, schemes, Copy reference / Add reference / Add all), Settings + ColorPicker (hotkey, formats, history, autostart, language, palettes CRUD/target, OKLCH/HSV picker). Step indicator/progress, Back/Next/Skip/Finish, keyboard Left/Right/Enter/Esc, visible focus, AA contrast, EN/ES strings with English fallback, custom-drawn illustrations using existing raster/ui kit (no new deps). Auto-show once for a new user on first Settings open (persist config `tour_seen` backward-compatible; finish/skip marks seen), and make it repeatable from a visible Settings control (e.g. 'Show tour') and a tray menu item; preserving all existing Settings/Palettes controls, focus order and tests.

S27 Follow-up advisory fixes from T14 review (user request L57): (R2-001) use ONE tour focus-order contract (`TOUR_FOCUS_ORDER`) in tour Tab/Shift+Tab handling and tests; (R2-002) make production tour progress/last-step paths call `TourState::is_last`/`progress` instead of duplicating rules; (R2-003) unify first-run/existing-window tour opening through one helper/decision (e.g. `tour_auto_show` + `tour.is_none()`); (R2-004) fix contradictory test counts in design doc; (R3-001) starting a tour must not silently discard an active ColorPicker edit or in-progress palette rename — preserve input by deferring/queuing the tour until the transient edit closes (or explicitly refuse while preserving state); (R3-002) after Enter/Space closes/finishes the tour, ignore auto-repeat keydowns of that key until keyup so the underlying Settings control is not reactivated; (R3-003) closing the Settings window natively while the tour is open persists tour_seen (treat as seen/skip) so first-run auto-tour does not reappear forever; (R3-004) make blend_round_rect clipping test exercise visible opacity and out-of-bounds/negative-origin clipping. Preserve all existing behaviour and tests.

S22 Verification: deterministic tests updated/added for reference selection (click/arrow/digit set base and regenerate; Enter copies reference; Add reference only base; Add all; scheme chips; consume/no-close), expressive layout rects/targets >=24px and in-card bounds, and preserved existing behaviours touched by shared code; cargo test --locked, clippy --all-targets --locked -- -D warnings, cargo build --release --locked; parent visual smoke of overlay palette, Harmony selection, Settings and ColorPicker; local only, no deployment (L32).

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
| T8a | Colorful fmicon logo: assets from color-swatch SVG, reproducible rasterisation, runtime icons, attribution notices | S13, S10 | gentle-ai-worker | 09e6d2a |
| T8b | Palettes model + persistence: named palettes, colours, active id, defaults, atomic JSON, tests | S14, S10 | gentle-ai-worker | af76996 |
| T8c | Settings Palettes management UI: tabs, CRUD palettes, HEX add/edit/remove/reorder colours | S14, S9, S10 | gentle-ai-worker | 7a5068b |
| T8d | Overlay palette strip, Left/Right/wheel switching, swatch click copy, S save on pick | S14, S3, S7, S10 | gentle-ai-worker | ef302d6 |
| T8e | Release 0.2.0: docs/screenshots, tag, VT scans, upstream addons.json update PR | S13, S14, S1, S6 | deferred | pending |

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

S13 Colorful app logo and attribution: user request verbatim: "me gustaría cambiar el icono de la app por este:" followed by the fmicon
`color-swatch-glass` SVG and "por lo que tocaría darle atribución a: https://github.com/Kakahaja07/fmicon#licence ¿no es así?"; then chose the
colorful variant `fmicon-color:color-swatch` (packages/svg/icons/color/color-swatch.svg from Kakahaja07/fmicon). Use it as the app logo in
store PNG/ICO, tray, window and settings header (transparent background), and keep the attribution required by CC BY 4.0: the icon artwork is
adapted from "7000 Free UI Icons" by Cristian Muñoz (CC BY 4.0), shared via fmicon by Prashant Sharma; keep a notice file with the icon files
(assets/ICON-LICENSE.md or equivalent) and THIRD-PARTY-NOTICES.md + README credit, stating the changes (rasterized/resized for the app icon).

S14 Colour palettes: create, edit, rename, delete and switch between named colour palettes ("para que se pueda intercambiar entre paletas
dependiendo del uso"). User's chosen design: manage palettes in Settings (list, + New, rename, delete, edit colours, set active); the overlay
shows a strip of the active palette's swatches; change palette with Left/Right arrow keys or the mouse wheel while the overlay is open; click
a palette swatch copies its colour; after a pick the confirmation offers `S` to save the picked colour to the active palette; Settings also
adds/edits/removes/reorders colours manually by HEX; fresh state seeds 2-3 editable/deletable example palettes (Material, Tailwind, Web).
Limits/rules: colours normalized `#rrggbb` lowercase with validation; dedupe within a palette; up to 16 colours per palette and 20 palettes;
names trimmed 1-32 chars; deleting the active palette makes another remaining one active (or none when empty); palette state lives in its own
JSON file in the same directory as the history state file (`mrpicker-palettes.json`), written atomically, tolerant to missing/corrupt files;
all existing behaviour and S7 budgets stay intact.

L17 (user): "Vale, entiendo, me gustaría cambiar el icono de la app por este: <SVG fmicon color-swatch-glass> [Image #1] por lo que tocaría darle atribución a: https://github.com/Kakahaja07/fmicon#licence ¿no es así?, ¿te parece bien esa versión o la colorida también? y otra feature que me gustaría agregarle a mrpicker, es que se puedan crear paletas de colores, editarlos y borrarlos, para que se pueda intercambiar entre paletas dependiendo del uso"

L18 (answers): icon = "Colorida (fmicon-color:color-swatch)"; palettes UX = "Ajustes + tira en el overlay" (Ajustes › Paletas: lista, + Nueva, renombrar, editar colores, borrar, marcar activa; Overlay: tira de swatches de la paleta activa; cambiar paleta con ←/→ o rueda; click copia); adding colours = "Tras capturar + manual" (Pick → confirmación: Copied · [S] Save to palette (opcional); Ajustes: campo HEX para agregar/editar; quitar y reordenar); initial palettes = "Incluir 2–3 paletas de ejemplo" (Material, Tailwind, Web, editables/borrables).

L19 (evidence): T8a (colorful fmicon logo) and T8b (palettes model/persistence): icon SVG matches fmicon color-swatch verbatim, transparent PNG/ICO/BGRA rendered via headless Edge script, attribution in THIRD-PARTY-NOTICES.md + assets/ICON-LICENSE.md; palettes module with Material/Tailwind/Web seeded defaults, CRUD/reorder/cycle, atomic mrpicker-palettes.json in the state directory. Checks: cargo test --locked 185 passed, clippy clean, release build ok.

L20 (evidence): T8c Settings Palettes tab: General/Palettes tabs, palette chips with active marker, +New/Rename/Delete/Set active, colour grid, HEX add/edit/remove/reorder, localized statuses. Visual smoke confirmed layout and defaults Material/Tailwind/Web; 194 tests pass, clippy clean.

S15 UX review and interface improvements: user request verbatim: "usa las skills de ux y mejora la interfaz de la app".
Apply the ux-design-review skill (Nielsen heuristics, WCAG 2.2 AA baseline, ethics gate, desktop platform notes) to mrpicker's settings window, palettes tab and picker overlay. Fixes to implement: interactive control boundary contrast >= 3:1 vs adjacent background (while decorative card borders stay subtle), visible focus rings and >=24x24 px targets for every interactive control, two-step confirmation for destructive actions (Delete palette, Clear history) with cancel/disarm and danger styling, clearer microcopy and hints (history click-to-copy, palettes editor hint, actionable empty states using the current hotkey), palette bar hover/pressed feedback showing the hovered colour's hex, clearer active-vs-selected palette labelling, and updated EN/ES strings with tests. Keep all behaviour, existing tests and S7 performance budgets intact.

L21 (user): "usa las skills de ux y mejora la interfaz de la app"
| T9 | UX polish pass: contrast/borders, focus/targets, destructive confirm, microcopy/empty states, palette bar hover+hex, active/selected clarity, EN/ES tests | S15, S9, S11, S10 | gentle-ai-worker | 27b63e0 |
| T10a | Palettes v2 model: Default palette, versioned migration, cap 64, target invariant, delete-last guard + tests | S16, S10 | gentle-ai-worker | fd308f6 |
| T10b | Pick flow: auto-save picks to target palette, confirmation text, remove S, history/palette save error handling | S16, S14, S10 | gentle-ai-worker | 2ae8f65 |
| T10c | Overlay bar: default bottom / jump top on bottom-band dwell with sticky guard, loupe avoidance, Saving to label, +N overflow, digits 1-9/0 quick copy | S16, S3, S7, S10 | gentle-ai-worker | d67e6cc |
| T10d | Quick Palette panel: Ctrl+Alt+P hotkey/config/tray, 8x8 grid, arrows/Enter/digits/wheel/Tab, stay-open multi-copy + history, tests | S16, S9, S10 | gentle-ai-worker | 854ac7e |
| T10e | Settings: palette selection = target (remove Set active), copy on Enter/double-click, paged 8x4 grid, hints, i18n/tests | S16, S9, S15, S10 | gentle-ai-worker | 3c3612c |
| T10f | Release 0.2.0: docs/screenshots, tag, VT scans, upstream addons.json update PR | S16, S1, S6 | deferred | pending |

L22 (evidence): T9 UX polish committed; fixed palette chip truncation found in visual smoke (wider chips, compact Active pill, full names). Verified visually: General (brighter control borders, history helper, Clear), Palettes (Active pill, active title, armed "Confirm delete?" danger state), overlay palette bar; 222 tests pass, clippy clean, release exe 1,257,472 bytes.

S16 Palettes v2 (design first): user request verbatim: "Aún no me convence del todo el orden de guardado de paletas, debería poderse seleccionar una paleta y de manera natural al seleccionar un nuevo color que se agregue a la paleta, el sistema por defecto cree una paleta (defecto) y todos los colores queden ahí en caso de que el usuario no quiera cambiar la paleta, me gusta que se pueda cambiar la paleta donde quedará el color con las flechas, pero ese menú se mueva arriba o abajo dependiendo de la posición del mouse para poder ver lo que hay detrás, y crear un mejor sistema para poder copiar rápidamente los colores de una paleta. Analizalo en profundidad, crea el diseño y revisemoslo antes de codificar". Design doc: docs/design/palettes-v2.md (review before coding; no source changes yet).

L23 (user): "Aún no me convence del todo el orden de guardado de paletas, debería poderse seleccionar una paleta y de manera natural al seleccionar un nuevo color que se agregue a la paleta, el sistema por defecto cree una paleta (defecto) y todos los colores queden ahí en caso de que el usuario no quiera cambiar la paleta, me gusta que se pueda cambiar la paleta donde quedará el color con las flechas, pero ese menú se mueva arriba o abajo dependiendo de la posición del mouse para poder ver lo que hay detrás, y crear un mejor sistema para poder copiar rápidamente los colores de una paleta. Analizalo en profundidad, crea el diseño y revisemoslo antes de codificar"

L24 (evidence): T10a Palettes v2 model: defaults Default (empty, target) + Material/Tailwind/Web; version 2 JSON with v1 one-way migration; MAX_COLORS 64; LastPalette guard + localized error; settings grid temporarily capped to 16 visible slots until T10e paging. Checks: cargo test --locked 229 passed, clippy clean, release build ok.

L25 (evidence): T10b auto-save: every screen pick adds to target palette with outcomes added/duplicate/full/save-failed/no-palette, localized confirmations (EN/ES) including clipboard-failure combos, S key/hint removed, single 1200 ms confirmation window; history and swatch-copy behaviour preserved; 230 tests pass, clippy clean.

L26 (evidence): T10b review approved (lineage review-864bd6cfb323f019 after one provider repetition failure retry); auto-save outcomes and EN/ES confirmations verified; 230 tests green, clippy clean.

L27 (evidence): T10c overlay bar docking (bottom default, 15% band dwell ~270 ms, sticky over bar, monitor rcWork under cursor, loupe reservation), Saving-to target label + hovered hex, +N overflow chip for >16 colours, digits 1-9/0 quick copy via swatch copy path, pressed state cleared; 238 tests pass, clippy clean.

L28 (evidence): T10c review approved after one bounded correction (restored baseline palette switch hint wording, commit 336117f); docking dwell/sticky state machine, work-area bar placement, loupe reservation, +N overflow and digits quick copy covered; 238 tests green, clippy clean.

L29 (evidence): T10d Quick Palette panel: configurable palette_hotkey (default Ctrl+Alt+P, empty disabled), second hotkey registration + tray conflict warning, tray Quick palette item, non-activating layered 8x8 panel with top/bottom docking, digits/arrows/Enter/Tab/wheel/Esc input, stay-open multi-copy with clipboard+history, EN/ES strings, overlay docking timer cleanup and shared helpers. 262 tests pass, clippy clean.

L30 (evidence): T10d review approved after one bounded correction (modifier-aware Quick Palette keyboard hook so modified keys/hotkey/Alt+Tab/Win+arrow pass through, commit 880038c); 262 tests green, clippy clean.

L31 (evidence): T10e settings UI: palette selection = target (Set active removed, Target pill/title/helper), Enter/double-click colour copy with hint, paged 8x4 colour grid (32/page, page controls/reset/add-jump/navigation), Quick Palette hotkey recorder with validate/conflict/disable/live re-register, layout height 790; advisory fixes (history Up preserves column, destructive confirm ignores auto-repeat, disarmed timer not rearmed). Visual smoke verified General and Palettes tabs; 269 tests pass, clippy clean, release 1,344,512 bytes.

L32 (user): "No hagas despliegue hasta yo probarlo"

S17 Single-hotkey unified overlay (replaces separate Quick Palette hotkey/panel): user request verbatim: "¿Por qué no hacer que todo sea en un solo comando?, para evitar saturar de atajos de teclado, por defecto siempre Ctrl + Alt + C como hasta ahora, y que se pueda mover los colores con las flechas y copiar con un enter, hacer ese panel de selección de la paleta un poco más grande y corregir el bug de que al pasar el mouse cerca se mueva a otra posición, intercambiar la paleta con tab está bien". Decisions: only Ctrl+Alt+C global hotkey (palette_hotkey removed, Quick Palette panel/hotkey/tray entry/config/recorder removed); one larger stationary palette panel inside the pick overlay (no auto top/bottom move, fixing the mouse-near jump bug), 8x4 grid (32 swatches/page, ~28px tiles, auto page switch while navigating up to 64 colours); Tab/Shift+Tab switches target palette; arrows move colour selection; Enter/Space copies selected swatch; digits 1-9/0 copy first 10; click swatch copies; palette copies keep overlay open with Copied toast (repeat copies), screen pixel click still picks/auto-saves/closes; panel fixed bottom-center of monitor under cursor work area, loupe avoids it.

L33 (user): "¿Por qué no hacer que todo sea en un solo comando?, para evitar saturar de atajos de teclado, por defecto siempre Ctrl + Alt + C como hasta ahora, y que se pueda mover los colores con las flechas y copiar con un enter, hacer ese panel de selección de la paleta un poco más grande y corregir el bug de que al pasar el mouse cerca se mueva a otra posición, intercambiar la paleta con tab está bien"

| T11a | Unified Ctrl+Alt+C overlay: remove Quick Palette second hotkey/panel/config/tray/settings row; larger stationary 8x4 palette panel; Tab palette switch; arrows select; Enter/Space/digits/click copy (stay open); loupe fixed-bottom avoidance; tests | S17, S16, S3, S10 | gentle-ai-worker | 2695460 |
| T11b | Update README/store listing/design docs for single-hotkey unified overlay and refresh screenshots (local only until user tests) | S17, S16, S10 | deferred | 7de4661 |

L34 (evidence): T11a unified single-hotkey overlay: removed palette_hotkey/Quick Palette panel/tray/config/settings row; overlay palette panel now fixed bottom-centre of work area (no auto move), larger 8x4 grid (28px tiles, pages), Tab/Shift+Tab palette, arrows select, Enter/Space/digits/click copy staying open with toast+history, pixel click auto-save/closes; settings compact 700px single hotkey. Visual smoke: panel, arrows+Enter Copied #a855f7 stay-open, Tab -> Material; 242 tests pass, clippy clean, release 1,293,824 bytes.

L35 (evidence): T11b docs/screenshots for unified single-hotkey 0.2.0: README/store listing/manifest text updated (no Ctrl+Alt+P/Quick Palette), docs/palettes.png added, manifest regenerated (x64 zip 604,775 bytes sha256 b11eac8e…6c6331); 242 tests pass. Local commit 7de4661; NOT deployed (L32 limit).

S18 Colour theory harmony menu + UI component kit + Tabler icons: user request verbatim: "Investiguemos papers sobre la teoría del color, quiero que en el overlay con alguna tecla como el tab o las flechas (distinta) se pueda abrir otro menú para rueda crómatica y otras variantes que permitan generar una paleta adecuada al color a elegir del usuario, es decir, sale el picker y ya luego aparece la rueda cromatica con el color seleccionado en el centro y los colores acordes a el alrededor de ese color seleccionado, primero averiguemos todo sobre la teoría del color y otros patrones distintos a la rueda crómatica para adaptarlos y otra cosa que me gustaría es que la UI tenga mejor diseño, usemos iconos como estos: https://icon-sets.iconify.design/tabler/ hagamos componentes para botones, switch, un menú para seleccionar un color como un picker web en esta opción [Image #1], etc. No codifiquemos aún, primero investiguemos, proponemos el diseño y si todo está bien, procedemos". Design doc: docs/design/harmony-and-ui-kit.md (draft for review; no source changes yet).

L36 (user): same request verbatim as S18 (research + design first; no coding until approved).
| T12a | Colour engine: OKLCH/OKLab<->sRGB, gamut mapping, WCAG contrast, hue templates + mono/tonal/neutral/contrast helpers + tests | S18, S10 | deferred | abeb31c |
| T12b | Overlay Harmony mode key H toggle, stationary panel, schemes, token navigation/copy/apply to target palette, i18n/tests | S18, S17, S10 | deferred | 2f0f79f |
| T12c | UI component kit (buttons/switch/segmented/chip/tile/textfield/popover/slider/toast) + Tabler icons pipeline/licence + settings integration | S18, S15, S10 | deferred | d81a575 |
| T12d | ColorPicker popover in Settings Palettes (2D field + hue rail + inputs + preview) integrated with add/edit colour | S18, S9, S15, S10 | deferred | 91c30e7 |
| T12e | Docs/screenshots, version/local release prep, review, manual test; deploy only after user OK | S18, S10 | deferred | 2767af8 |
| T13a | Expressive Canvas: Harmony selection-as-reference + expressive Harmony and palette overlay (overlay.rs, i18n.rs, raster.rs) + tests | S19, S20, S21, S22 | gentle-ai-worker | fc65830 |
| T13b | Expressive Canvas: Settings window and ColorPicker restyled (settings_window.rs, color_picker.rs, ui.rs, look.rs) + tests | S19, S21, S22 | gentle-ai-worker | 57208c4 |
| T13d | Parent visual verification, docs/screenshots/manifest/local zip for expressive 0.2.0 | S19, S21, S22, S10 | deferred | 11004bd |
| T13e | Harmony screen click samples pixel as new reference base and regenerates tokens staying in Harmony + tests | S23, S20, S22 | inline | 404db6e |
| T13f | Hold Alt peek: hide dim/loupe/card while held, restore on release, direct screen-click sampling while hidden + tests/i18n (superseded by T13g) | S24, S22 | gentle-ai-worker | 22c5e0c + fix 59c8832 |
| T13g | Alt reveals menus over always-visible picker: menus hidden by default, hold Alt shows card, release hides card; hidden-menu clicks sample directly; Alt-held keyboard works; tests/i18n/docs | S24, S22 | gentle-ai-worker | 823e6d8 |
| T13h | Picker loupe follows cursor freely while menus hidden/repositions on show-hide; mode + Alt hint feedback in loupe; tests/visual/docs | S24, S22 | inline | 9595632 |
| T14a | Review advisory corrections R2-001/R2-002/R2-003/R3-001 in overlay.rs + tests | S25, S24, S22 | inline | 3392523 |
| T14b | New-user onboarding tour modal (settings/config/tray/main/i18n/ui/look/raster): steps, illustrations, keyboard, repeatable Settings/tray, auto-once persistence, EN/ES, tests | S26, S22 | gentle-ai-worker | 3392523 |
| T14c | Parent verification, visual smoke, docs/screenshots/manifest/local zip + feature evidence | S25, S26, S22 | deferred | 3392523 |
| T14d | Apply T14 review advisories R2-001..004 and R3-001..004 + tests/docs | S27, S26, S22 | gentle-ai-worker | 347e5c9 |

L37 (answers): harmony key = "H"; picker = "Ambos con toggle OKLCH / HSV"; patterns = "Rueda + tonal + neutro + contraste (recomendado)" (10 schemes, CVD later); apply = "A agrega al target (recomendado)". Design doc updated (docs/design/harmony-and-ui-kit.md); no code yet, awaiting go-ahead.

L38 (user): "Ok, continua" — approved the harmony menu + UI kit design; implement T12a–T12e locally (no deploy until user tests).

L39 (evidence): T12a colour engine: OKLab/OKLCH conversions, chroma-reduction gamut mapping, WCAG luminance/contrast helpers, 10 harmony schemes (complementary, analogous, split, triadic, tetradic, square, monochromatic, tonal-ramp, neutral-accent, contrast-pairs) with roles/offsets/ratios; 18 new tests (260 total), clippy clean.

L40 (evidence): T12b overlay Harmony mode with key H: 10 schemes (radial ring for hue schemes, rows/grids for mono/tonal/neutral/contrast with ratio badges), base resolution from live loupe/palette/confirmation, Tab/wheel scheme cycle, arrows token selection, Enter/Space/digits/click copy stay-open toast+history, A appends tokens to target (dedupe/cap/no-evict/save rollback, status `Added N colours to <palette> · M skipped`), H/Esc back; EN/ES strings; 272 tests pass, clippy clean, release 1,372,160 bytes. Visual smoke verified Complementary -> Split complementary, Copied toast and Add 2/skip 1.

L41 (evidence): T12c icons + UI kit: 22 Tabler outline SVGs (MIT notice) + 66 alpha masks (16/20/24, render_icons.ps1 -Check), src/icons.rs tinted renderer, src/ui.rs Button/IconButton/Switch/SegmentedControl/Chip/SwatchTile/TextField/status kit; Settings General/Palettes refactored preserving layout/behaviour/tests; 285 tests pass, clippy clean, release 1,391,616 bytes; visual smoke verified icons/buttons/switch/pager/tiles.

L42 (evidence): T12d ColorPicker popover in Settings › Palettes: trigger beside HEX opens opaque layered popover with OKLCH | HSV toggle, 2D field (L×C gamut mapped / S×V), hue rail, Current/New previews, HEX input + validation, RGB/HSL/OKLCH readouts, Cancel + Add colour/Apply, keyboard + drag; client-clamped layout fixed after parent visual smoke; 306 tests pass, clippy clean, release 1,437,696 bytes.

L43 (evidence): T12e docs/manifest updated for Harmony H, Tabler/UI kit, ColorPicker OKLCH/HSV; package rebuilt with current binary (zip refreshed); 306 tests pass, clippy clean; local only, no deploy (L32).

L44 (user request, verbatim): "La UI aún no me convence del todo y no se puede hacer selección de un color en em modo de menú de armonía, ¿qué te parece si mejoramos la UI basándonos en la UX de Material: https://m3.material.io/" — Clarified: selecting a harmony colour must set it as the reference colour for generating the harmony complements; first produce a visual mockup before touching Rust. Design directions written to `design/mrpicker-material3/` (design.json + 01-tonal-dock.html, 02-expressive-canvas.html, 03-compact-utility.html); all three implement interactive click-to-reference-base; awaiting user choice.

L45 (user): "La expressive" — chosen artboard `design/mrpicker-material3/02-expressive-canvas.html` (M3 Expressive Canvas); others remain alternatives. Handoff via gentle_design implement; implemented locally in T13a/T13b, no deploy until user tests (L32).

L46 (evidence): T13a/T13b Expressive Canvas implemented locally: Harmony click/arrow/digit selection promotes derived token to reference base and regenerates orbit; Enter/Space copies reference; clickable scheme chips + Copy/Add reference/Add all actions; expressive orbit card + palette panel; warm plum/amber overlay palette aligned with Settings; Expressive Settings + ColorPicker (560x700, OKLCH/HSV, clamping); 312 tests pass, clippy clean; visual smoke verified palette, Harmony click/keyboard/chip/copy toast, Settings General/Palettes, ColorPicker; no deploy (L32).

L47 (evidence): T13d refreshed docs/screenshots/manifest for Expressive 0.2.0 (README, store listing, package summary/description/usage, dev manifest, design docs; new docs/overlay.png, harmony.png, palettes.png, settings.png, picker.png with synthetic backdrop). Full package rebuilt with current binary: dist/mrpicker-0.2.0-x64.zip 683,697 bytes sha256 003bf3c18c986e3f16132356d541620e33f2a8a09fbf87f04c713519a21a5b7e; 312 tests pass, clippy clean. Local only, no deploy (L32); pending user test.

L48 (user feedback): "Cuando estoy en esta vista lo ideal sería que si vuelvo a dar clic en la pantalla el color de referencia de la armonía se actualice por el que me marca el picker [Image #1] y tengo que volver a salirme de ese menú con H para volverle a dar, el clic no hace nada" — implemented in T13e per S23.

L51 (user clarification): "No sirve, era que siempre esté el picker cuando se da ctrl +alt + c, y al dar alt, aparecieran los menús, no que quites todo al dar alt" — S24 rewritten: picker-only default, holding Alt reveals palette/Harmony menus over the picker, release hides menus only (picker remains); implemented in T13g.

L49 (evidence): T13e Harmony screen-click sampling: clicks outside the Harmony card/loupe sample the screen pixel as new reference base and regenerate tokens while staying in Harmony; card/loupe clicks consumed; no copy/history/auto-save on that click. classify_harmony_click updated with inside_loupe + SampleReference; README/design updated; 312 tests pass, clippy clean; visual smoke on two-colour synthetic test confirmed reference switched to sampled colour and Harmony stayed open.

L50 (evidence): T13f hold-Alt peek: fresh Alt keydown hides dim/loupe/panel (clean screen), keyup restores exact overlay state and repaints; hotkey Alt release + auto-repeat ignored; hidden moves skip UI, hidden clicks sample directly (Picker sample/save/close; Harmony reference promote stay-open); EN/ES hints include Alt: peek; 315 tests pass, clippy clean; synthetic two-colour visual smoke verified hidden clean screen, restored overlay, and hidden-click Harmony reference #e11d48. Package rebuilt: zip 684,649 bytes sha256 8f796616f59de810a7563989fb6dc46cbff4875e93ecfc45cda5481abe91e2a0. Local only (L32).

L51 (evidence): T13f RDD review approved after one bounded correction (fix 59c8832, live screen sampling while peek hidden via sample_screen_pixel; validated: changing visible screen red->green during Alt peek sampled #22c55e not the frozen red; picker/Harmony both use live capture when hidden, frozen frame when visible); 315 tests, clippy clean; zip rebuilt (final local package below). Advisory findings R2-001..R2-004, R3-002, R3-003 informational/deferred.

L52 (evidence): T13g Alt-revealed menus: overlay defaults to picker-only (dim+loupe, panel hidden); fresh Alt held reveals palette/Harmony card over picker, release hides only card; initial hotkey Alt/repeat/alt-held-at-activation ignored; hidden menus move updates loupe but skips panel hover; hidden clicks sample frozen visible frame directly (Picker normal; Harmony reference stay-open); Alt-held keyboard works while menus visible, menu keys gated while hidden; hints EN/ES now Alt: menus; 317 tests pass, clippy clean; synthetic visual smoke verified default picker-only, Alt palette, release restore picker, Alt+H Harmony, hidden click updates reference to #e11d48, Alt re-show updated Harmony. Zip 684,939 bytes sha256 6459dff60e78b8b1e5018b1bbc9b0e62d7b7ffac884dd38172250269a6c75e90. Local only (L32).

L57 (user request): "has esos ajustes" — apply the eight T14 review advisory fixes per S27 (T14d).

L55 (user request): "Haz esas correcciones sugeridas y ¿es posible crear un Tour por la app para usuario nuevo con posibilidad de repetirlo? para explicar como funciona y que puede hacer" — corrections T14a per S25; tour T14b per S26.

L53 (user feedback): "Dos cosas a mejorar, el picker sin importar que esté o no los menús abiertos respeta el espacio de los menús y no debería ser así cuando no se ven los menús, es decir, si abro el menú de harmony permanece lejos del mouse y estaría bueno algún feedback al usuario para saber en que modo está cuando los menús no se ven con Alt, porque actualmente no se conoce bien que menú está activo ni como ver los menús, no hay feedback" — implemented in T13h per S24.

L54 (evidence): T13h loupe freedom + mode feedback: redraw reserves card band only when Alt menus visible; hide_menus repositions loupe immediately without reservation; startup clamp has no reservation; loupe hint while menus hidden shows bold localized mode + Alt instruction (Picker/Harmony · Hold Alt: menus; ES Selector/Armonía · Alt: menús) in text color, reverting to normal copy/Esc hint while menus visible. 317 tests pass, clippy clean; visual smoke verified loupe near cursor default, jumps above card while Alt open, returns on release, Harmony hidden hint; zip 685,015 bytes sha256 90ef243af4e535604bdcdb2b325d897f438ddfa660164afeabe59e9a2590a755. Local only (L32).

L56 (evidence): T14a advisory corrections (R2-001 single menu visibility authority via menus_visible/set_menus_visible; R2-002 MenuRevealState/Transition, menu_reveal field, classify_hidden_menu_* and event renames; R2-003 map_overlay_key_for_mode_with_menus drops discarded Alt parameter; R3-001 initial Alt sampled after hook install). T14b onboarding tour: 5-step modal in 560x700 Settings with AA illustrations, EN/ES copy, progress dots, Back/Next/Finish, Skip/Close, Left/Right/Enter/Esc, blocked background; Config.tour_seen default false auto-shows once on first Settings open (not --pick) and persists on Finish/Skip/Esc; repeatable via General Show tour and tray Show tour. 326 tests pass, clippy clean; visual smoke: auto tour EN steps 1-5, ES step 3 pills fit, tour_seen persisted true, Show tour reopens step 1, overlay default picker-only and Alt reveal/release still work after corrections. Final local package zip 703,545 bytes sha256 7fcafc88f1d80d32c4d4831b7f79ec27443c2ce5207b9d764dabe63891ed93b9; no deploy (L32).

L58 (evidence): T14d applied all eight T14 advisories (R2-001 TOUR_FOCUS_ORDER authority; R2-002 TourState last/progress used in production; R2-003 unified tour_should_open; R2-004 docs 332 tests; R3-001 deferred tour during ColorPicker/rename preserving edits; R3-002 Enter/Space post-tour repeat suppression until keyup/focus loss; R3-003 native WM_CLOSE with open tour persists tour_seen; R3-004 visible-opacity clip tests). 332 tests pass, clippy clean; smoke verified native close with tour open sets tour_seen=true and reopen shows General. Final zip 0.2.0 x64 rebuilt (see L59 deploy evidence). L32 deploy limit lifted by user L57 "Hagamos el despliegue de esta versión".

L59 (user): "Hagamos el despliegue de esta versión" — deploy approved; local no-deploy limit L32 lifted.
L60 (user): "En la PR de versión agrega mi Discord: mrnizzy para que el manteiner sepa que ya me uní al servidor" — include Discord mrnizzy note in upstream addons.json update PR.

L61 (deploy evidence): user L59 approved deployment; L32 lifted. Pushed main e5004df and tag v0.2.0; Release CI run 53189144490 succeeded x64+arm64+verification+publish: https://github.com/MrNizzy/mrpicker/releases/tag/v0.2.0. Assets: x64 mrpicker-0.2.0-x64.zip 633,609 B sha256 6faa65be006bc3e022200ec67a3ba3bb8afda2330be64b278ab7bb6931e7831e; arm64 mrpicker-0.2.0-arm64.zip 597,306 B sha256 433a120ebb1cb1421e2bedf69a73bfe94bd5802571f6c7fc4a874fa21c60f9fd; icon; addons-entry.json. VirusTotal links supplied by user: x64 https://www.virustotal.com/gui/file/6faa65be006bc3e022200ec67a3ba3bb8afda2330be64b278ab7bb6931e7831e ; arm64 https://www.virustotal.com/gui/file/433a120ebb1cb1421e2bedf69a73bfe94bd5802571f6c7fc4a874fa21c60f9fd. Upstream PR #8957 opened against gelenmedya/rustyfiles (branch MrNizzy:mrpicker-0.2.0, addons.json only, existing locales preserved, Discord mrnizzy note included): https://github.com/gelenmedya/rustyfiles/pull/8957. Local `cargo test -p rf-app --lib addons_page` could not run because GNU toolchain lacks binutils as.exe for getrandom/dlltool; upstream PR CI running (check-linux, check-linux-app, deny passed at record time; Windows build/test pending).

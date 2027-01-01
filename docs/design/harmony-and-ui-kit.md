# Colour harmony menu, colour-theory engine and UI component kit — design and implementation

Status: T12a–T12d implemented locally in mrpicker 0.2.0; T12e documentation and
manifest updated locally. T13a/T13b implement the Material 3 Expressive Canvas
chosen artboard `design/mrpicker-material3/02-expressive-canvas.html`, and T13d
refreshes docs/manifest locally: 332 tests pass, clippy is clean, and the
screenshots `docs/overlay.png`, `docs/settings.png`, `docs/palettes.png`,
`docs/harmony.png` and `docs/picker.png` are refreshed. Pending user test and
deploy: 0.2.0 is not published yet (L32, local only).
Inputs: user request L36; research handoff on colour theory, harmony papers, UI patterns and Tabler Icons.

## 1. Research summary (what we build on)

### 1.1 Colour foundations
- **Itten (1961/1973)**: seven contrasts (hue, light–dark, cold–warm, complementary, simultaneous,
  saturation, extension) — a design checklist, not a device colour space. [Wikipedia](https://en.wikipedia.org/wiki/Johannes_Itten)
- **Munsell / NCS / PCCS**: perceptual ordering systems (hue/value/chroma; blackness/chromaticness;
  24 hues × 12 tones). Useful models for **tone rows**; conversions need tables/profiles.
- **HSL/HSV**: cheap polar RGB but hue spacing and perceived lightness are uneven; not suitable for
  algorithmic harmony. **CIELAB/LCH** better but hue non-uniformity/chroma issues remain.
  **OKLab/OKLCH** (Ottosson, 2020; CSS Color 4) is simple and more perceptually uniform, good for
  rotating hue and varying L/C. **CAM16/HCT** (Material) is the alternative if Material tonal parity is
  wanted. [OKLab](https://bottosson.github.io/posts/oklab/) · [CSS Color 4](https://www.w3.org/TR/css-color-4/)
- **Gamut**: OKLCH is unbounded; generated colours can fall outside sRGB. Map by **chroma reduction**
  (CSS Color 4 style) rather than naive RGB clipping (which shifts hue/chroma). Re-check contrast after
  mapping.

### 1.2 Harmony algorithms / papers
- **Moon & Spencer (1944)**, *Geometric Formulation of Classical Color Harmony* — historical quantitative
  baseline (Munsell-based). [DOI](https://doi.org/10.1364/JOSA.34.000046)
- **Matsuda (1995)**, *Color Design* — 80 hue+tone schemes, reduced by Cohen-Or to eight hue templates
  (`i, V, L, I, T, Y, X, N`=greyscale).
- **Cohen-Or et al. (2006)**, *Color Harmonization* (ACM TOG) — rotating hue templates/sectors fitted to
  hue histograms; hue-only, leaves neutrals/darks mostly unchanged, does not alter L/C.
  [PDF](https://igl.ethz.ch/projects/color-harmonization/harmonization.pdf)
- **Ou & Luo (2006)**, *A colour harmony model for two-colour combinations* — quantitative pair model
  (1,431 pairs, CIELAB, 10-point harmony scale); pair-only, viewing-condition specific.
  [DOI](https://doi.org/10.1002/col.208)
- **O'Donovan et al. (2011)**, *Color compatibility from large datasets* (SIGGRAPH) — learned preference
  model over five-colour themes; shows hue templates are not universally preferred; crowd data, five
  colours. [DOI](https://doi.org/10.1145/1964921.1964958)
- **Chang et al. (2015)**, *Palette-based photo recoloring* — palette extraction/recolouring, useful for
  future previews, not generation. [DOI](https://doi.org/10.1145/2766978)

### 1.3 Schemes and patterns beyond the hue wheel
- **Hue templates (OKLCH offsets):** complementary 180°; analogous ±30°; split-complementary
  150°/210°; triadic +120/+240°; tetradic +60/+180/+240°; square +90/+180/+270°; monochromatic
  (same hue, vary L/C).
- **Tonal ramps (non-wheel):** Material/HCT-style tones (e.g. 10/20/…/95/99 at fixed hue/chroma) and
  Munsell/PCCS-inspired value/chroma rows — best for lightness/contrast work.
- **Neutral + accent:** low-chroma neutral strip plus one or two accent slots derived from the base.
- **Contrast pairs:** light/dark alternatives computed for WCAG 2.2 AA (4.5:1 text, 3:1 UI/large),
  showing ratio badges; dragging has a keyboard/button alternative (WCAG 2.5.7).
- **CVD-safe guidance:** Okabe–Ito eight-colour palette / ColorBrewer colourblind-safe filter as an
  optional check (hue separation / duotone preview), never colour-only meaning.
- **Critique:** classic wheel is familiar but model-dependent (RYB/RGB/HSL complements differ); OKLCH
  polar plane is perceptually consistent but has an irregular gamut edge and undefined hue near neutral;
  tone rows are better for lightness/contrast. Offer both a radial view (hue) and tone rows (L/C).

### 1.4 UI patterns & accessibility
- Standard web picker = 2D saturation/value (or L/C) square + hue slider + HEX/RGB/HSL/OKLCH inputs,
  preview old/new, apply/cancel (Adobe Color, Coolors). Rule-based presets deterministic; learned
  suggestions optional. [Adobe Color](https://color.adobe.com/create/color-wheel) · [Coolors](https://coolors.co/)
- WCAG 2.2 AA: target size 24×24 px (2.5.8), dragging alternative (2.5.7), visible focus (2.4.7),
  focus not obscured (2.4.11), text 4.5:1 (1.4.3), non-text 3:1 (1.4.11), not colour alone.
  APCA is not a WCAG 2.2 requirement; do not claim conformance from APCA. [WCAG 2.2](https://www.w3.org/TR/WCAG22/)
- **Tabler Icons**: MIT (© 2020–2026 Paweł Kuna); vendor selected raw SVGs, include MIT notice in
  `THIRD-PARTY-NOTICES.md`. Verified names: `palette`, `color-picker`, `color-swatch`, `copy`,
  `copy-check`, `plus`, `edit`/`pencil`, `trash`, `check`, `x`, `arrow-left/right`, `chevron-left/right/up/down`,
  `toggle-left/right`, `sun`, `moon`, `history`, `clock`, `settings`, `lock`, `contrast`, `droplet`.
  [Iconify Tabler](https://icon-sets.iconify.design/tabler/)

## 2. Product design: Harmony menu inside the single overlay

Single hotkey remains **`Ctrl+Alt+C`**. The overlay palette panel (T11a) is unchanged for normal picking.
A distinct key opens a **Harmony menu** (another panel/state of the same overlay, no second global hotkey).

### 2.1 Entry and base colour (implemented)
- Key: **`H`** (Harmony) toggles the Harmony panel while the `Ctrl+Alt+C` overlay is open. `H` or `Esc`
  returns to the picker panel; the pick hotkey, `Esc` in the picker or right-click closes the overlay.
  `H` pressed during the screen-pick confirmation opens Harmony for the confirmation colour and ends the
  confirmation countdown.
- **Initial reference/base colour priority** (`resolve_harmony_base`):
  1. the active screen-pick confirmation colour;
  2. a palette swatch hovered by the pointer;
  3. the selected palette swatch while the pointer is over the palette panel;
  4. the last copied/selected palette swatch (cleared when the pointer leaves the panel);
  5. the live colour under the loupe (same value as the loupe header).
- `H` never changes the target palette or copies anything; it only changes the overlay view.

### 2.2 Harmony panel (implemented; T13 Expressive Canvas selection-as-reference)
A stationary larger Material 3 Expressive card replaces the bottom palette panel while Harmony mode is
active, fixed bottom centre of the work area of the monitor under the cursor; the loupe clamp reserves
its band. The top scheme strip is a row of 10 clickable expressive scheme chips (accent marks the current
scheme; `Tab`/`Shift+Tab`, the mouse wheel or clicking a chip change it), and the header shows the
localized scheme name with position (`<scheme> · n/10`) plus the target palette context. The hint reads
`Tab scheme · arrows reference · Enter copy · A add all · H/Esc back`.

Design history: T12b originally selected a token and copied it on click/arrow/digits; T13a implements
S20, so clicking, arrow-navigating to or digit-selecting any **derived** token makes it the new reference
base and regenerates the harmony instead. The original copy semantics survive on `Enter`/`Space` (copies
the reference) and the explicit Copy reference pill.
- **Centre**: the reference colour as a larger rounded swatch at the orbit centre for hue schemes, marked
  visibly with ring, check and `Reference` badge. Derived tokens sit on the orbit by hue offset with a
  subtle ring arc and connector spokes. Each token is a rounded swatch with a localized role label and
  lowercase hex. For non-ring schemes the reference/Base token is the first token in the row/grid.
  Clicking or arrow/digit-selecting any derived token promotes it to the new reference base (the
  reference preview and all derived tokens regenerate around it); clicking the reference itself is a
  no-op.
- **Schemes** (10, localized EN/ES): `Complementary`, `Analogous`, `Split complementary`, `Triadic`,
  `Tetradic`, `Square`, `Monochromatic`, `Tonal ramp`, `Neutral + accent`, `Contrast pairs`.
  `Tab`/`Shift+Tab` cycles schemes with wrap-around inside Harmony mode, the mouse wheel also cycles
  schemes, and all 10 scheme chips are clickable. Palette `Tab` switching remains only in the normal
  palette panel.
- **Views**:
  - Hue schemes (Complementary, Analogous, Split complementary, Triadic, Tetradic, Square): radial ring
    around the centred base with connector spokes.
  - Monochromatic and Tonal ramp: a centred row of tokens. Monochromatic adds lighter/darker/muted/pale
    variants; Tonal ramp uses fixed lightness stops 95/80/60/40/20/10 at the base hue/chroma.
  - Neutral + accent: 4-column neutral rows (lightness 96/82/62/35 at low chroma) plus accent (base) and
    accent complement.
  - Contrast pairs: a 3-column grid (Base plus On-base light/dark and Base on light/dark candidates)
    with WCAG contrast-ratio badges (`x.x:1`, plus `AA` >=4.5 or `AAA` >=7.0) against the base.
- **Details line**: hovered/selected token role + hex + contrast badge when present; `Copied <formatted
  value>` toast on copy; append statuses report added/skipped, all present, full/skipped or save failure.
- **Keys/actions inside Harmony**:
  - `H` or `Esc`: return to the picker panel.
  - Hold `Alt` (S24): the overlay opens picker-only (dim snapshot + loupe; no menu card). A fresh Alt keydown after activation reveals the menu card over the still-visible picker (palette panel in Picker mode, Harmony card in Harmony mode); releasing Alt hides only the menu card while the picker stays visible. The Alt release from the initial `Ctrl+Alt+C` hotkey and auto-repeat are ignored; an Alt held at activation is not a fresh press. While menus are hidden, pointer moves still update the loupe/colour but skip hidden panel hover, and clicks sample the frozen visible frame directly (Picker: normal sample/save/close; Harmony: promote sampled colour to reference and stay open). While menus are visible, card clicks, hover and keyboard shortcuts work even with Alt held; menu-only keys are ignored while menus are hidden; `Esc`/right-click/global hotkey still close. The loupe reserves the card band only while the Alt menus are visible; with menus hidden it follows the cursor freely and repositions immediately on show/hide. While menus are hidden the loupe hint shows the active mode and how to open the menus (`Picker · Hold Alt: menus` / `Harmony · Hold Alt: menus`, localized ES); while visible it shows the normal copy/Esc hint.
  - `Tab`/`Shift+Tab`, mouse wheel and the 10 clickable scheme chips: cycle/select the 10 schemes.
  - Arrow keys: move among tokens — ring order with wrap for hue schemes; left/right wrap and up/down
    across rows for row/grid schemes (clamped to the last row length). Selecting any derived token via
    arrows makes it the new reference base and regenerates the harmony; selecting the reference is a
    no-op.
  - `1`–`9`/`0`: select token #1–#10; a derived token becomes the new reference and regenerates the
    harmony (the reference itself is a no-op).
  - Clicking a derived token makes it the new reference base and regenerates the harmony; clicking the
    reference itself is a no-op. Hover shows the token details. Clicking the screen outside the card
    and loupe samples that pixel as the new reference (matching the loupe value), regenerates the
    harmony and keeps Harmony open without copying or auto-saving; clicks inside the loupe are consumed.
  - `Enter`/`Space`: copy the reference colour in the default format, keep the panel open with a toast
    and record it in history.
  - Clickable action pills: **Copy reference** (copies the reference), **Add reference** (adds only the
    reference to the target palette) and **Add all to <palette>** (adds all harmony tokens). Each reports
    added/already/full/save-error status with localized EN/ES strings.
  - `A`: adds all harmony tokens (reference + derived, lowercase normalized `#rrggbb`) to the target
    palette through `PaletteStore::add_color`: dedupe within the batch and against the palette, 64-colour
    cap with no eviction, persist atomically once only when at least one colour is added, and roll back
    memory if persistence fails. It never switches palette and keeps the panel open with a localized
    status toast.
- **Performance (S7)**: tokens are computed once per reference base/scheme and cached until the
  reference or scheme changes; the Harmony surface exists only while mode is active and repaints on state
  key changes (reference, scheme, selection, hover, toast, target name) or position changes, not on
  unrelated mouse moves.

### 2.3 Colour engine (implemented, deterministic pure Rust)
- `src/color_engine.rs`: sRGB ↔ linear RGB ↔ OKLab ↔ OKLCH conversions (Ottosson / CSS Color 4); WCAG
  relative luminance and contrast helpers (AA 4.5 text / 3.0 large-UI, AAA 7.0); chroma-reduction gamut
  mapping at fixed L/h; lowercase `#rrggbb` formatting reused from `color::Rgb`.
- Harmony generators (`harmony_tokens(base, scheme)`):
  - hue templates with angles and gamut mapping: complementary 180°, analogous ±30°, split
    150°/210°, triadic 120°/240°, tetradic 60°/180°/240°, square 90°/180°/270°;
  - monochromatic lighter/darker/muted/pale variants;
  - tonal ramp at Material-inspired lightness stops 95/80/60/40/20/10;
  - neutral + accent (four low-chroma neutral stops 96/82/62/35 plus accent base and accent complement);
  - contrast pairs (iterative lightness search for WCAG AA/AAA candidates in lighter/darker directions,
    reporting ratio badges).
- Every token carries `hex`, `rgb`, `role`, optional `hue_offset_deg`, optional `contrast_ratio`, `is_base`
  and `in_gamut` (whether gamut mapping reduced chroma). `src/color_picker.rs` adds HSV conversions and
  the picker field/hue math. Unit tests cover conversions/round trips, gamut mapping, template angles,
  tonal stops, contrast ratios and determinism.
- CVD-safe hint/score is deferred and not implemented in this pass.
- Scope limits: generated colours are sRGB 8-bit (same capture model as the picker); no ICC/Display P3/HDR
  yet; classical templates are guidance, not universal truth (O'Donovan/Cohen-Or limits apply).

## 3. UI component kit + Tabler icons

### 3.1 Icons (implemented)
- 22 Tabler outline SVGs (24×24, unchanged) are vendored in `assets/icons/tabler/` with the MIT licence
  text; attribution is in `THIRD-PARTY-NOTICES.md` (© 2020–2026 Paweł Kuna, MIT).
- Implemented icon set: `color-picker`, `color-swatch`, `palette`, `copy`, `copy-check`, `plus`, `edit`,
  `trash`, `check`, `x`, `chevron-left`, `chevron-right`, `arrow-left`, `arrow-right`, `arrow-up`,
  `arrow-down`, `history`, `settings`, `contrast`, `droplet`, `sun`, `moon`.
- `tools/render_icons.ps1` (with `-Check`) rasterises the SVGs with headless Chromium to raw 8-bit alpha
  masks at 16/20/24 px under `assets/icons/masks/` (66 files); `src/icons.rs` embeds them and
  `ui::paint_icon` tints them at runtime to the theme colour through the AA raster canvas. No new
  runtime dependency was added.
- Fractional DPI masks (1.25×/1.5×) and the GDI+ fallback were not needed in this pass and are not
  implemented.

### 3.2 Component kit (implemented, native token-driven AA via `raster.rs`)
Implemented in `src/ui.rs` with tokens (spacing 4/8/12/16, radii 6/10/14, target size >=24×24, 2 px focus
ring with contrast halo, semantic `UiTheme` colours from the look palette) and reusable components:
- **Buttons**: variants primary / secondary / ghost / danger / icon-only; sm/md heights; optional leading
  and trailing Tabler icon layout; default/hover/pressed/focus/disabled/armed states; used across Settings.
- **Switch**: pill track + knob with focus/hover/disabled states (Start with Windows).
- **Segmented controls / Tabs**: General/Palettes tabs, language and format selectors.
- **Chips / badges**: palette chips with Target badge, page indicators and status labels.
- **Swatch tiles**: history and palette colour tiles with selected/hover/pressed/focus rings and swatch
  labels.
- **Text fields**: HEX/name inputs with focus, hover, disabled, invalid and caret layout.
- **Status / toast lines**: semantic error/success colours and toast pill style.
- Not implemented as shared kit components in this pass: generic Popover/Menu/Tooltip wrappers and free
  sliders (the ColorPicker owns its popover layout and field/hue interaction).
- **ColorPicker** (implemented in `src/color_picker.rs` + `src/settings_window.rs`): triggered by the
  colour preview/icon button beside the HEX field in Settings › Palettes, it opens a popover mounted
  inside the settings window (380×458, clamped to the client with a 12 px margin) with:
  - an `OKLCH | HSV` toggle: OKLCH shows an L×C field (gamut-mapped, C up to 0.37) plus a hue rail; HSV
    shows an S×V square plus a hue slider;
  - Current/New preview swatches; a HEX input with live validation (`Invalid HEX — use #rrggbb.`);
    RGB/HSL/OKLCH readouts;
  - Add colour (new) or Apply (editing) and Cancel/Close; applies through the existing palette
    add/update path; Esc/click-outside/Cancel closes;
  - keyboard: Tab/Shift+Tab between close/mode/field/hue/hex/buttons, arrows nudge, Shift+arrows bigger
    steps, PageUp/PageDown page steps, Enter applies, Esc cancels, mode toggle; pointer drag on field/hue
    is the single-pointer alternative; targets >=24 px.
- T13 (Material 3 Expressive Canvas) restyles the whole component surface: expressive rounded tonal
  surfaces, larger typography and pill buttons/chips/actions across overlay, Harmony, Settings and
  ColorPicker, based on the chosen artboard `design/mrpicker-material3/02-expressive-canvas.html`
  (implemented natively, not copied verbatim). The overlay palette panel uses rounded expressive 48 px
  swatch tiles with a selected check while staying 8×4 paged; Settings remains 560×700 with filled pill
  tabs and tonal cards; the ColorPicker is an expressive dialog keeping OKLCH/HSV, validation, keyboard
  and pointer drag, and client clamping. Light/dark/black themes, accent override and EN/ES fallback stay
  working with WCAG AA contrast.
- Settings uses the kit where practical while preserving existing layout, targets and tests; the window
  remains the restored 560×700 client size. Overlay palette and Harmony panels keep their dedicated
  stationary surface painters with the same look palette/tokens.
- DPI-aware fractional scaling (the known 768p risk) remains a follow-up, not part of this pass.

## 4. Alternatives considered (rejected/simplified)
- HSL-based wheel generation — perceptually uneven, rejected in favour of OKLCH.
- Hue templates only — misses tonal/contrast/neutral needs; included as subset plus non-wheel patterns.
- Cohen-Or histogram harmonisation — designed to snap existing images to templates; overkill; we generate
  deterministic variants from the base colour.
- Data-driven learned palettes (O'Donovan et al.) — useful ranking/next step, requires dataset/model;
  not in initial deterministic core.
- Separate global hotkey for harmony — rejected (user wants one command, avoid shortcut saturation).

## 5. Delivery status
- **T12a** — implemented locally in 0.2.0 (`abeb31c`): colour engine OKLCH/OKLab ↔ sRGB, gamut mapping,
  WCAG contrast, harmony templates + tonal / neutral+accent / contrast helpers, pure tests.
- **T12b** — implemented locally in 0.2.0 (`2f0f79f`): overlay Harmony mode (`H` toggle, stationary larger
  panel, scheme cycling Tab/wheel, token arrows, Enter/Space/digits/click copy stay-open, `A` append to
  target palette, history, EN/ES hints, deterministic tests; pixel pick/panel unchanged outside `H`).
- **T12c** — implemented locally in 0.2.0 (`d81a575`): UI component kit + 22 Tabler icons pipeline and
  MIT licensing + Settings controls refactored to the kit.
- **T12d** — implemented locally in 0.2.0 (`91c30e7`): ColorPicker popover in Settings › Palettes
  (OKLCH and HSV modes) with keyboard/pointer accessibility and integration into add/edit colour.
- **T12e** — documentation and manifest updated locally; version stays `0.2.0` (local, unpublished);
  screenshots later refreshed by T13d (`docs/overlay.png`, `docs/settings.png`, `docs/palettes.png`,
  `docs/harmony.png`, `docs/picker.png`).
- **T13a** — implemented locally (`fc65830`): Material 3 Expressive Canvas overlay palette (rounded 48 px
  tiles with selected check, 8×4 paged preserved) and Harmony orbit with click-to-reference selection
  (click/arrow/digit on derived token sets the reference base and regenerates, reference marked
  ring+check+badge, Enter/Space copies reference, clickable Copy reference / Add reference / Add all to
  <palette> pills, clickable 10 scheme chips, A adds all, H/Esc back, EN/ES hints).
- **T13b** — implemented locally (`57208c4`): expressive Settings (560×700, filled pill tabs, tonal cards)
  and expressive ColorPicker dialog (OKLCH/HSV, validation, keyboard/pointer drag, clamping) with existing
  behaviour preserved.
- **T13d** — parent visual verification plus docs/screenshots/manifest refresh for the expressive 0.2.0
  build; 332 tests pass, clippy clean; local only pending user test and deploy (L32).
(Existing unfinished deploy of 0.2.0 and RDD escalation of T10e remain tracked separately.)

## 6. Resolved decisions (from user review)
1. Harmony key: **`H`** (Harmony) toggles the Harmony panel inside the `Ctrl+Alt+C` overlay; `H`/`Esc`
   return to the picker.
2. Picker control: **both OKLCH and HSV with a toggle** in the popover (`OKLCH | HSV`): OKLCH uses L/C
   field + hue rail; HSV uses S/V square + hue slider; both share HEX/RGB/HSL/OKLCH inputs, old/new preview
   and Add/Apply + Cancel.
3. Pattern scope first pass: hue templates (complementary, analogous, split, triad, tetrad, square),
   monochromatic, **tonal ramp**, **neutral + accent**, **contrast pairs** (10 schemes total; radial view for
   hue, rows/grid for tonal/neutral, WCAG ratio badges for contrast). CVD-safe helper deferred.
4. Apply action: **`A` appends generated tokens to the target palette** (base + derived, deduped, cap 64,
   no evict) and keeps the panel open; no new-palette shortcut in the first pass.

Status: T12a–T12d plus T13 Expressive Canvas implemented locally in 0.2.0; T12e/T13d docs/manifest and
screenshots refreshed locally (326 tests, clippy clean). 0.2.0 remains unpublished; pending user test and
deploy (L32, local only).

## 7. Onboarding tour (T14b)

- Settings hosts a 5-step modal onboarding tour (560x700) with custom AA illustrations, EN/ES copy, progress dots, Back/Next/Finish, Skip/Close, Left/Right/Enter/Esc keyboard support and blocked background interaction. Steps cover picker-only overlay, Alt-revealed menus/palette, Harmony reference selection, Settings/ColorPicker, and finish/repeat.
- `Config.tour_seen` (default false, backward-compatible) auto-shows the tour once on first Settings open and persists on Finish/Skip/Esc; `--pick` never auto-opens it.
- Repeatable via General › Show tour and tray › Show tour. T14a also applied the T13g/T13h review advisories (single menu visibility authority, MenuReveal naming, explicit key-mapping contract, post-hook initial Alt sample). 326 tests, clippy clean.

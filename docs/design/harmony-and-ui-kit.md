# Colour harmony menu, colour-theory engine and UI component kit — design proposal

Status: draft for review before coding (0.2 attempt, no source changes yet).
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
- **Hue templates (OKLCH offsets):** complementary 180°; analogous ±30°/±60°; split-complementary
  ±150°; triadic +120/240°; tetradic +90/180/270°; square; monochromatic (same hue, vary L/C).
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

### 2.1 Entry and base colour
- Key: **`H`** (Harmony) toggles the Harmony panel while the overlay is open (recommended; alternative:
  `W` for wheel). `Esc`/`H` returns to the picker; the picker hotkey again closes everything.
- **Base colour**:
  - if a palette swatch is selected in the palette panel → that swatch;
  - else the live colour under the loupe (the colour currently shown in the loupe header);
  - after a screen pick confirmation, `H` opens harmony for the picked colour before closing.
- `H` never changes the target palette or copies anything; it only changes the overlay view.

### 2.2 Harmony panel (design)
A single larger card replacing the bottom palette panel area (fixed, same stationary rules; loupe
clamped above it; no auto-move bug):
- **Centre**: selected base colour as a large swatch/disk (HEX/format label below).
- **Around**: derived tokens placed on a ring by hue angle offset (e.g. 0° base, 180° complement) with
  subtle connector arcs/lines; each token is a rounded swatch with role label/offset and hex on hover.
- **Scheme selector** (top strip/chips): `Complementary`, `Analogous`, `Split`, `Triad`, `Tetrad`,
  `Square`, `Monochrome`, `Tonal ramp`, `Neutral + accent`, `Contrast pairs` — localized EN/ES.
  `Tab`/`Shift+Tab` cycles schemes inside Harmony mode (palette `Tab` switching remains only in the normal
  palette panel; entering Harmony switches `Tab` meaning, hint says so).
- **View variants by pattern**:
  - Hue schemes (Complementary/Analogous/Split/Triad/Tetrad/Square): radial ring around centre.
  - Monochrome: vertical/swatch ramp of L/C variants around the base.
  - Tonal ramp: tone row/grid (e.g. 10/20/…/90/99 at fixed hue; neutral row) selectable per token.
  - Neutral + accent: neutral strip + accent chip variant.
  - Contrast pairs: base on light/dark candidates with WCAG ratio badges (e.g. 7.2:1 AA).
- **Details line**: selected token hex + role + contrast ratio if available; `Copied #hex` toast on copy;
  `Added N colours to <palette>` on apply.
- **Actions/keys inside Harmony**:
  - `H` / `Esc`: back to picker panel / close.
  - `Tab`/`Shift+Tab`: cycle harmony pattern/scheme; wheel also cycles.
  - `←`/`→`: move selection among derived tokens (ring order / row); `↑`/`↓`: move across tone rows or
    contrast direction where applicable.
  - `Enter`/`Space`: copy selected token (formatted default format), keep panel open with toast + history.
  - `1–9/0`: copy derived token #1–#10.
  - `A`: append all generated tokens (base + derived, deduped, normalized) to the **target palette**
    (same 64 cap; cap/full message; no evict) and keep panel open with status; does not switch palette.
  - Click token copies (same as Enter); hover shows hex/role and previews.
- **Performance (S7)**: harmony panel renders only while open; tokens computed once per base/scheme
  (OKLCH math for ≤8 tokens, negligible) and cached until selection/scheme changes; no full-screen
  repaint; panel/loupe move only when layout changes.

### 2.3 Colour engine (deterministic, pure Rust module)
- `color_engine`: sRGB ↔ linear RGB ↔ OKLab ↔ OKLCH conversions; relative luminance and WCAG contrast;
  chroma-reduction gamut mapping to sRGB; hex/normalized formatting reuse.
- Harmony generators (pure functions from base OKLCH to token list):
  - hue offsets per template (angles, wrap 360°), lightness/chroma kept with gamut mapping;
  - monochromatic L/C ladder;
  - tonal ramp(s) with fixed hue/chroma and defined L stops (e.g. 10..99, Material-inspired);
  - neutral+accent (low-chroma neutrals from base hue + accent base/complement);
  - contrast pairs: iterate L until WCAG >= 4.5 / >= 7 where feasible, report ratio badges;
  - optional CVD-safe hint/score (hue separation / Okabe–Ito-inspired check) — phase 2.
- Every token carries: `hex`, `role`/`offset`, optional `contrast_ratio` vs base/background, `in_gamut`
  before mapping (performance info). Tests: known OKLab/OKLCH values, round trips, gamut mapping
  (out-of-gamut colours stay in gamut without hue shifts), template angles, tonal stops, contrast ratios,
  determinism.
- Scope limits: generated colours are sRGB 8-bit (same capture model as today); no ICC/Display P3/HDR
  yet; classical templates are guidance, not universal truth (cite O'Donovan/Cohen-Or limits in docs).

## 3. UI component kit + Tabler icons

### 3.1 Icons
- Vendor a small Tabler subset (raw SVG paths, 24×24, 2 px stroke, MIT) in `assets/icons/tabler/`
  + notice in `THIRD-PARTY-NOTICES.md` (© 2020–2026 Paweł Kuna, MIT).
- Rendering in the native custom-drawn UI:
  - Prefer a tiny SVG-path/raster helper rendered by the existing AA raster/headless-Edge asset pipeline:
    generate alpha-mask PNGs/BGRA at 16/20/24 px (and 1.25×/1.5× for DPI) at build/asset time; tint at
    runtime to theme text/accent/muted/error, cache by (icon,size,tint).
  - Fallback: GDI+ path drawing if a vector renderer is simpler; no new runtime dependency required.
- Initial icon set mapped to components: `color-picker` (pick), `palette` (palettes/target),
  `copy`/`copy-check`, `plus`, `edit`, `trash`, `check`, `x`, `chevron-left/right` (paging),
  `arrow-left/right/up/down`, `toggle-left/right`/`switch`, `sun`/`moon`, `history`, `settings`,
  `contrast`, `droplet`, `lock`.

### 3.2 Component kit (native, token-driven, AA via `raster.rs`)
Tokens: spacing 4/8/12/16, radii 6/10/14, type scale (11/12/13/15/18), semantic colours from look palette
(bg/card/text/muted/border >=3:1 interactive/accent/accent_soft/danger/success), focus ring 2 px accent
(+ contrast halo), motion 120–160 ms, all targets >=24×24 px.
Components (states: default/hover/pressed/focus/disabled/selected; keyboard model documented):
- **Button**: variants primary / secondary / ghost / danger / icon-only; sizes sm/md; optional leading
  Tabler icon; loading/disabled; used across Settings/Overlay/Palette panel.
- **IconButton**: square icon-only with tooltip + accessible label.
- **Switch**: pill track + knob, on/off, focus ring, keyboard Space/Enter; replaces the manual toggle.
- **SegmentedControl / Tabs**: General/Palettes tabs, language/format selectors, scheme selector.
- **Chip/Badge**: target pill, page indicator, role/offset labels, contrast ratio badges.
- **SwatchTile**: colour swatch + hex label; selected/hover/pressed/focus; copy affordance.
- **TextField**: HEX/name inputs, prefix swatch/icon, error inline, focus ring, clear button.
- **Popover/Menu**: anchored overlay card with title, close icon, shadow/border, click-outside/Esc.
- **Slider**: hue rail/L/C sliders for picker (keyboard arrows, Home/End, value label, drag alternative).
- **Tooltip/Toast/StatusLine**.
- **ColorPicker** (web-like picker opened from the `#rrggbb` + Add colour area in Settings › Palettes):
  popover anchored to swatch/hex field containing:
  - 2D colour field (recommended OKLCH L/C plane, with gamut boundary) + hue rail; or classical HSV S/V
    square + hue slider if chosen (user decision);
  - live old/new swatch compare; HEX field (+ RGB/HSL/OKLCH readouts/inputs);
  - Add/Apply + Cancel buttons (plus current-palette swatches quick-pick optional);
  - keyboard: Tab between field/hue/inputs/buttons, arrows adjust, Enter applies, Esc cancels; pointer
    drag has single-pointer/keyboard alternative; accessible names; all targets >=24 px.
- Settings rewrite uses these components instead of ad-hoc painting where practical, preserving existing
  layout/targets/tests; overlay palette/harmony panels reuse Button/Tabs/Chip/SwatchTile/Toast.
- Window height/DPI: keep compact 560×700 shell; component kit enables a slightly smaller layout and
  DPI-aware scaling follow-up (current known 768p risk noted; not solved in this feature unless trivial).

## 4. Alternatives considered (rejected/simplified)
- HSL-based wheel generation — perceptually uneven, rejected in favour of OKLCH.
- Hue templates only — misses tonal/contrast/neutral needs; included as subset plus non-wheel patterns.
- Cohen-Or histogram harmonisation — designed to snap existing images to templates; overkill; we generate
  deterministic variants from the base colour.
- Data-driven learned palettes (O'Donovan et al.) — useful ranking/next step, requires dataset/model;
  not in initial deterministic core.
- Separate global hotkey for harmony — rejected (user wants one command, avoid shortcut saturation).

## 5. Delivery plan (after approval)
- **T12a** colour engine: OKLCH/OKLab ↔ sRGB, gamut mapping, WCAG contrast, harmony templates + tonal /
  neutral+accent / contrast helpers, pure tests with citations.
- **T12b** overlay Harmony mode (`H` toggle, stationary larger panel, scheme cycling Tab/wheel, token
  arrows, Enter/Space/digits copy stay-open, `A` append to target palette, history, EN/ES hints,
  deterministic tests; pixel pick/panel unchanged outside H).
- **T12c** UI component kit + Tabler icons pipeline/licensing + refactor existing buttons/switch/
  segments/swatches in Settings to the kit (visual parity tests/screens).
- **T12d** ColorPicker popover in Settings › Palettes replacing bare hex+Add flow (OKLCH or HSV per
  decision) with keyboard/accessibility + integration into add/edit colour.
- **T12e** docs/screenshots, version bump (next local release, e.g. 0.2.x/0.3.0), review, manual test;
  deploy only after user approval.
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

Status: design reviewed and decisions closed; implementation (T12a–T12e) awaits the user's go-ahead.
No source code changed yet.

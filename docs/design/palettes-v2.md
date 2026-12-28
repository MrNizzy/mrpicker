# Palettes v2 — design proposal (implemented in 0.2.0)

Status: implemented in mrpicker 0.2.0 (T10a–T10e implementation; revision v2.1
single-hotkey unified overlay implemented; T10f release prep; T13 Material 3
Expressive Canvas refresh implemented locally from the chosen artboard
`design/mrpicker-material3/02-expressive-canvas.html` with 312 tests and clean
clippy). Sections 1–9 are kept as originally reviewed; §10 and §11 record the
final behaviour. Local only pending user test and deploy (L32, not published).
Scope: mrpicker 0.2.x palettes model, pick flow, unified overlay palette panel,
quick copy, settings Palettes tab.

## 1. What is wrong today (analysis)

Current state (v0.2 dev, commits up to 617c10a):

1. **Three competing ideas of "current palette"**:
   - Settings has a *selected/editing* palette plus a separate *active* palette (`Set active` button).
   - The overlay has an *active* palette bar, switchable with Left/Right/wheel.
   - A picked colour is **not** saved to any palette unless the user presses `S` during the 1.4 s
     confirmation window. This is hidden knowledge, easy to miss, and feels backwards: the user picked a
     colour but the palette did not receive it.
2. **No default catch-all**: fresh state seeds Material/Tailwind/Web; there is no `Default` palette, and
   deleting all palettes leaves the store empty. A user who never wants to manage palettes still has to deal
   with the example palettes and the `S` key.
3. **Palette bar covers content**: it is always docked at the bottom centre of the screen. When the user is
   working on the bottom part of the screen, the bar sits over what they want to see (the loupe avoids the
   bar, but the eye still loses the covered strip).
4. **Copying palette colours is slow**:
   - In the pick overlay you must open the full-screen dim + magnifier, click a 24 px swatch, and the overlay
     closes; there is no keyboard shortcut and no way to copy several colours in a row.
   - The palette panel only exists inside the pick overlay.
   - Settings › Palettes tiles select a colour for editing; there is no copy action on them.
5. **Hard cap of 16 colours** per palette was arbitrary; once every pick is saved automatically to the target
   palette, a "Default" palette fills quickly. Overflow behaviour is only a generic error.

## 2. Product model (proposed)

### 2.1 One concept: the target palette

- There is **one** selected palette: the **target palette** (still stored as `active` in
  `mrpicker-palettes.json`).
- Selecting a palette in Settings makes it the target immediately. The separate `Set active` button
  disappears. The overlay bar shows the same palette; Left/Right/wheel in the overlay switches the target
  and the change is persisted, so Settings reflects it.
- Visible labels use words, not colour alone:
  - Settings: chip badge **Target** (localized EN/ES), editor title `Colours — Default (target)`.
  - Overlay bar header: `Saving to: Default` (EN) / `Guardando en: Predeterminada` (ES), plus hover hex.
- Settings keeps a separate *selected colour tile* inside the editor (for edit/remove/reorder); that is
  orthogonal to palette selection and stays.

### 2.2 Default palette and automatic save

- **Default palette**: on fresh state the store seeds `Default` as the first palette and target, then the
  three editable examples (`Material`, `Tailwind`, `Web`) after it. (If the user prefers, examples can be
  dropped — see open decisions.)
- **Invariant**: a store always has at least one palette. Deleting the last palette is disabled (the user
  can clear its colours instead); deleting the target picks the next remaining palette as target.
- **Every successful pixel pick is saved automatically** to the target palette:
  1. copy colour to clipboard (formatted with the default format) — unchanged;
  2. append to history (last 20 unique, unchanged);
  3. add to the target palette (deduplicated, normalized `#rrggbb`), atomically persisted.
  - The `S` save key and its hint are removed. The pick confirmation becomes, e.g.
    `Copied #ff6a1a · Saved to Default`, `Copied · Already in Default`, or
    `Copied · Default is full` (palette cap, see §2.4), staying within a short ~1.2 s window.
  - Save errors are surfaced (`Copied · Could not save palette`) and logged; the copied value and history
    are still kept.
  - Copying an existing palette swatch (bar, quick panel, settings) also records it in history but does not
    change the palette (already present).
- **Target persistence**: the target choice persists across runs. If the file is corrupt/missing the seeded
  defaults apply (existing tolerant behaviour).

### 2.3 Migration from the current store

- Existing `mrpicker-palettes.json` files keep all palettes and colours.
- If no palette named `Default` exists, migration adds an empty `Default` palette. The previous target is
  preserved **unless** it was missing/invalid; only fresh installs select `Default`.
- If the previous store has zero palettes, migration creates the seeded defaults (Default first).
- No history migration; history remains its own list.

### 2.4 Capacity and overflow

- Proposed per-palette cap: **64 colours** (fits an 8×8 grid in the quick palette panel; 8 columns × 4 rows
  per page in Settings; overlay bar shows the first 16 + a `+N` overflow chip).
- Adding a colour that already exists in the target palette is a no-op with a clear status; reaching the cap
  keeps existing colours untouched (never evicts) and reports "full".
- Names stay 1–32 chars; max 20 palettes unchanged. Default palette is a normal palette: rename/delete its
  colours freely (it is still the target unless switched).

## 3. Overlay palette bar: docking opposite the pointer

- The bar remains a small stationary, non-activating layered window, separate from the loupe card.
- **Docking rule (chosen: default bottom, jump up near the bottom)**: the bar is docked at the centre of the
  **bottom** edge of the work area of the monitor under the cursor by default. It jumps to the **top** edge
  when the pointer stays in the bottom ≈15 % of that work area (`y >= 85 %`), so the user can see behind the
  bar while working near the bottom; it returns to the bottom when the pointer stays in the top ≈15 %
  (`y <= 15 %`). The middle 70 % never moves the bar.
- **Dwell + sticky guard (so swatches stay clickable)**: a side change is applied only after the pointer
  remains in the target band for ~250–300 ms, and never while the pointer is over the bar's own rect
  (enlarged by a few px): approaching the bar to click a swatch keeps it in place, while lingering near the
  screen edge moves it away. No flip in the middle band (hysteresis).
  - Moving the small bar window is cheap; it repaints/positions only itself. No full-screen redraw.
- **Loupe avoidance**: the loupe clamp reserves the active bar band (top or bottom) so the two never overlap;
  flipping recalculates the clamp. Hover/pressed state resets on flip.
- **Bar content**: target palette name (`Saving to: Default`), hovered colour hex
  (`Palette: Default · #4caf50`), first 16 swatches (8×2) + `+N` overflow chip when larger, switch hint
  `←/→ or wheel: switch palette`, hover/pressed swatch rings, >=24×24 px targets.
- Clicking a swatch copies its colour (formatted), shows the Copied confirmation and closes the overlay (the
  existing single-pick behaviour). Multiple copies in a row use the quick palette panel (§4).

## 4. Quick palette: fast palette colour copying

### 4.1 Dedicated Quick Palette panel (recommended)

- New optional global hotkey, default **`Ctrl+Alt+P`** (configurable in Settings with the same chord
  recorder/conflict validation as the pick hotkey; can be disabled). Tray menu gains **Quick palette**.
- Opens a compact, non-activating topmost panel on the monitor under the cursor, docked top/bottom opposite
  the pointer with the same rule as the bar. No full-screen dim/magnifier: the user wants the colours, not a
  screen sample.
- Contents: target palette name + swatch grid (8 columns; up to 8 rows = 64), selection ring, hovered hex,
  toast line (`Copied #rrggbb`), and a short hint line.
- Keyboard (works because the panel owns temporary low-level hooks/its own window keys):
  - **digits `1`–`9`, `0`** copy swatches #1–#10 of the target palette immediately (formatted default
    format);
  - arrows move the selection in the grid (Up/Down ±8, Left/Right ±1 with row wrap), Enter/Space copy the
    selected swatch;
  - `Tab` / `Shift+Tab` or the mouse wheel cycles palettes (same as the overlay bar);
  - `Esc`, the hotkey again, or clicking outside closes the panel.
- Copying **keeps the panel open** so several colours can be copied in a row; each copy updates the toast
  and adds the colour to history. Clicking a swatch copies it immediately; hover/pressed rings and hex.
- Empty/absent palette: readable empty state (`This palette has no colours yet`) and palette switching still
  works; no digits act.

### 4.2 Inside the pick overlay

- The bar stays the target selector and quick reference; digits `1`–`9`, `0` copy swatches #1–#10 directly
  from the pick overlay as well (closing the overlay, like a swatch click).
- A picked pixel is auto-saved to the target palette (§2.2), with confirmation text stating the palette.

### 4.3 Settings › Palettes

- Clicking a palette selects it as target (no `Set active` button).
- Colour editor: **Enter** or double-click on the selected tile copies its formatted value (`Copied #hex`
  status); a `Copy` focusable action is available via the keyboard (and a visible hint
  `Enter: copy colour`). History tiles already copy on click.
- Paging for palettes larger than 32 colours: `‹ Page 1/2 ›` controls (or grid 8×4 with page buttons); page
  resets when selecting another palette.
- Hints updated: target label, auto-save explanation (`New picks are saved to the target palette`), and
  capacity note when full.

## 5. Data and internal changes (sketch)

- `PaletteStore`:
  - defaults: `Default` (empty, first, active), then Material/Tailwind/Web;
  - `MAX_COLORS` 64;
  - `delete`: refuse deleting the last palette (`LastPalette` error); other behaviour unchanged;
  - migration on parse: ensure `Default` exists (add if absent), keep previous active unless invalid;
  - helpers for target label and full state.
- Pick flow (overlay/main): after a successful pick, main records history **and** adds the colour to the
  active/target palette; save errors surfaced; remove the `S` key path; update confirmation texts and
  durations (~1.2 s).
- Overlay bar: dock side state machine with hysteresis; monitor-under-cursor work area; top/bottom bar rect;
  loupe clamp avoiding the active bar rect; digits 1–9/0 mapping; first-16 + `+N` layout.
- Quick panel: new module/window reusing the palette bar rendering/raster helpers, selection state machine,
  key handling, history recording; config `palette_hotkey` + `--` CLI/config parsing + hotkey registration
  + tray item + Settings recorder row.
- Settings: palette selection = target; remove `Set active`; editor copy action + page state; labels/copy;
  new hotkey recorder row in General.
- Tests: pure model/migration tests, dock-side hysteresis + geometry tests, digit/selection key map tests,
  quick-panel state tests, settings focus/target-size/confirm tests, i18n EN/ES fallback tests.
- Existing tests keep passing; i18n strings updated. S7 performance budgets unchanged (no full-screen
  repaints; only small windows; atomic save after pick).

## 6. Alternatives considered (rejected)

- **Modal "which palette?" prompt per pick**: adds friction to every pick; contradicts "natural".
- **Keep `S` only**: current state; hidden and slow.
- **Fixed bottom bar only**: current state; hides bottom content (user request).
- **Copy palette colours only via tray submenu**: too many clicks for a quick copy.
- **Infinite palette with free scrolling**: heavy UI for marginal benefit; 64/paged covers real use.

## 7. Risks and mitigations

- Auto-save fills the target palette: raise cap to 64, `+N` indicator, clear full/duplicate confirmations;
  never evict silently.
- Accidentally deleting last palette: Delete disabled/refused for the last palette.
- Second global hotkey conflicts: same chord validation + conflict warning as the pick hotkey; user can
  change or disable it.
- More state: migration is one-way additive (keep existing palettes; add Default only when missing).
- Quick panel + overlay hooks: hooks exist only while each surface is open; remove on close.
- Performance: bar docking and hover repaint only the small bar/panel surfaces.

## 8. Delivery plan (after approval)

- **T10a** data model: Default palette, target invariant, cap 64, migration, delete-last guard, tests.
- **T10b** pick flow: auto-save to target, confirmation texts, remove `S`, history integration, tests.
- **T10c** overlay bar: top/bottom opposite-pointer docking + hysteresis, loupe avoidance, target label,
  overflow `+N`, digits 1–9/0 quick copy, tests + visual smoke.
- **T10d** quick palette panel: hotkey/config/tray/registration, panel UI + keyboard/mouse + history, tests.
- **T10e** settings: selection = target (remove Set active), copy on Enter/double-click, paging, hints,
  tests + visual smoke.
- **T10f** docs/screenshots, version 0.2.0, tag/release, VT scans, upstream addons.json update PR
  (absorbs old T8e).

## 9. Resolved decisions (from the design review)

1. Fresh defaults: palette literally named **`Default`** (editable) as first target, followed by the
   editable examples **Material**, **Tailwind**, **Web**. Name stays literal `Default` in every language.
2. Palette capacity: **64 colours** per palette; overlay bar shows the first 16 + `+N` overflow chip; Settings
   editor is paged 8×4 (32 per page); Quick Palette panel uses an 8×8 grid (up to 64).
3. Quick copy: dedicated **Quick Palette panel** on configurable hotkey **`Ctrl+Alt+P`** (stays open for
   multiple copies), **digits 1–9/0** also copy swatches in the pick overlay, and **Enter/double-click** copies
   the selected colour in Settings › Palettes.
4. Bar docking: **default bottom**, jumps to **top** only when the pointer dwells in the bottom ≈15 % band
   (and returns to bottom when dwelling in the top ≈15 % band), with the dwell + sticky-over-bar guard so
   swatches remain clickable.
5. Target model: one selected palette = target; auto-save every pick to it; `S` removed; last palette cannot
   be deleted (at least one palette always exists).

## 10. Revision v2.1 — single hotkey unified overlay (user request L33)

Status: implemented in 0.2.0; supersedes the separate Quick Palette panel/hotkey and the top/bottom
docking rule in §3–§4. Historical note: the 8×8 Quick Palette panel and `Ctrl+Alt+P` described in §4
were removed in this revision and are not part of 0.2.0; `Ctrl+Alt+C` is the only global hotkey.

- Remove the second global hotkey/config (`palette_hotkey`), the separate Quick Palette panel, its tray
  item and Settings recorder row. Only `Ctrl+Alt+C` opens the overlay; Settings General returns to one
  hotkey recorder (window can return toward its 700 px height).
- The overlay palette panel is the single colour-selection UI: larger stationary card, fixed bottom-centre
  of the work area of the monitor under the cursor (no automatic top/bottom flip, no dwell timers — this
  fixes the bug where the bar/panel moved when the mouse passed near it). Loupe clamp reserves that bottom
  band.
- Grid: 8 columns × 4 rows (32 swatches per page) with ~28 px swatch tiles, up to 64 colours; navigation
  across page boundaries auto-switches page; header shows target palette (`Saving to: ...`) and hovered/
  selected hex.
- Keys: Tab / Shift+Tab switch target palette (persisted); arrow keys move the selected swatch; Enter or
  Space copies the selected swatch; digits 1–9/0 copy swatches #1–#10; mouse click a swatch copies it;
  Esc/right-click/hotkey again closes. Palette copies keep the overlay open with a `Copied #hex` toast so
  several colours can be copied in a row; a screen-pixel left-click still samples, auto-saves to the target
  palette, copies and closes as before.

## 11. Revision v2.2 — Material 3 Expressive Canvas refresh (T13, S19–S21)

Status: implemented locally in 0.2.0 (`fc65830` T13a, `57208c4` T13b), based on the chosen artboard
`design/mrpicker-material3/02-expressive-canvas.html`; 312 tests pass, clippy clean; local only pending
user test and deploy (L32). No palette model, state-file or key-binding behaviour changed.

- Overlay palette panel: Material 3 Expressive rounded card with expressive **48 px** swatch tiles
  (previously ~28 px) and a selected check mark, still the 8×4 paged grid (32 swatches/page, 64 colours
  over two pages), fixed bottom-centre, loupe avoidance and all copy/switch/navigation controls preserved.
- Harmony: expressive orbit card with click-to-reference selection (clicking or arrow/digit-selecting any
  derived token makes it the new reference base and regenerates the harmony; Enter/Space copies the
  reference; clickable Copy reference / Add reference / Add all to <palette> action pills and clickable
  10 scheme chips; A adds all; H/Esc back).
- Settings: expressive 560×700 window with filled pill tabs, tonal cards and pill controls; the Palettes
  tab keeps target selection, paged 8×4 colour editor, HEX add/edit/remove/reorder and Enter/double-click
  copy. ColorPicker: expressive dialog keeping OKLCH/HSV, previews, HEX validation, readouts, Add/Apply
  and Cancel, keyboard/pointer drag and client clamping.
- Light/dark/black themes, accent override and EN/ES strings stay working with WCAG AA contrast. Design
  screenshots `docs/overlay.png`, `docs/settings.png`, `docs/palettes.png`, `docs/harmony.png` and
  `docs/picker.png` are refreshed by T13d.

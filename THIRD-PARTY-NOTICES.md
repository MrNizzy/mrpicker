# Third-party notices

## Icon artwork

The mrpicker app icon (`assets/mrpicker.svg` and the rasterised
`assets/mrpicker.png`, `assets/mrpicker.ico`, `assets/mrpicker-16.bgra`,
`assets/mrpicker-32.bgra`, and `dist/mrpicker.png` when packaged) is adapted
from the "7000 Free UI Icons" Figma Community file by Cristian Muñoz:

- Original artwork: https://www.figma.com/community/file/1311159026125960259/7000-free-ui-icons
- Shared via fmicon by Prashant Sharma (Kakahaja07): https://github.com/Kakahaja07/fmicon
- File used: `packages/svg/icons/color/color-swatch.svg` (fmicon `color` set, colorful variant)
- Licence: Creative Commons Attribution 4.0 International (CC BY 4.0): https://creativecommons.org/licenses/by/4.0/

Changes made: the SVG artwork was copied unchanged to `assets/mrpicker.svg`
and rasterised and resized into PNG, ICO and BGRA app icon files for mrpicker
with headless Chromium (`tools/make_icon.ps1`).

You may use, copy, redistribute and adapt the icons, including for commercial
purposes, as long as you give appropriate credit to Cristian Muñoz and indicate
if changes were made. Keeping this notice with redistributed copies of the icon
files satisfies the credit requirement; a copy is kept beside the icon files in
`assets/ICON-LICENSE.md`.

## Tabler Icons (UI icon subset)

The outline UI icons vendored under `assets/icons/tabler/` and their
rasterised alpha masks under `assets/icons/masks/` are from Tabler Icons:

- Source: https://github.com/tabler/tabler-icons
- Website: https://tabler.io/icons
- Files used (24×24 outline SVGs, kept unchanged): `palette`, `color-picker`,
  `color-swatch`, `copy`, `copy-check`, `plus`, `edit`, `trash`, `check`, `x`,
  `chevron-left`, `chevron-right`, `arrow-left`, `arrow-right`, `arrow-up`,
  `arrow-down`, `history`, `settings`, `contrast`, `droplet`, `sun`, `moon`
- Copyright (c) 2020–2026 Paweł Kuna
- Licence: MIT (https://opensource.org/licenses/MIT); the full licence text is
  kept beside the vendor files in `assets/icons/tabler/LICENSE`.

Changes made: the alpha channel of each vendored SVG is rasterised at 16, 20
and 24 px into raw 8-bit alpha masks with headless Chromium
(`tools/render_icons.ps1`); at runtime the masks are tinted to the active
theme colour.

The mrpicker source code is licensed under the MIT licence (`LICENSE`); the
icon artwork is licensed under CC BY 4.0 as described above, and the vendored
Tabler UI icons are licensed under the MIT licence as described above.

# mrpicker

`mrpicker` is a PowerToys-style screen color picker packaged as a community
add-on for [rustyfiles](https://github.com/gelenmedya/rustyfiles). It lives in
the tray, opens a full-screen magnifier overlay from a global hotkey, copies the
pixel under the cursor in the selected color format, and keeps a short color
history.

This repository currently contains the F0 foundations: command-line parsing,
rustyfiles look/settings reading, path resolution, add-on layout detection,
packaging tooling and CI. The overlay, hotkey, clipboard and settings window are
implemented in later phases (see `DESIGN.md`).

## Requirements

- Windows 10/11 (x64 by default, arm64 supported by the packaging script).
- Rust stable with the GNU target used by this machine
  (`x86_64-pc-windows-gnu`). No gcc, clang or MSVC is required: `.cargo/config.toml`
  selects the `rust-lld` linker shipped with the toolchain.

`cargo` is not on `PATH` by default on this machine. Put the toolchain bin
directory first before building or testing:

```bash
export PATH="$HOME/.rustup/toolchains/stable-x86_64-pc-windows-gnu/bin:$PATH"
```

## Build, test and lint

From the repository root:

```bash
export PATH="$HOME/.rustup/toolchains/stable-x86_64-pc-windows-gnu/bin:$PATH"
cargo build
cargo test
cargo clippy --all-targets -- -D warnings
```

The binary is produced as `target/debug/mrpicker.exe` (or
`target/release/mrpicker.exe` for release builds). Release builds use
`opt-level = 3`, thin LTO and symbol stripping as planned in `DESIGN.md`.

## Command line

The parser accepts both `--flag value` and `--flag=value` forms; unknown
arguments and a leading executable path are ignored.

- `--theme <system|light|dark|black>` — fallback look theme when rustyfiles
  settings are unavailable. `system` (or an empty value) follows Windows.
- `--lang <code>` — fallback language; otherwise the Windows display language
  is used and missing strings fall back to English.
- `--pick` — open the picker overlay.
- `--settings` — open the settings window.
- `--resident` — run resident (tray + hotkey).
- `--quit` — ask the running instance to exit.
- `--uninstall` — remove the add-on's own Run value (only when it points inside
  its own add-on root), ask the running instance to quit and clean up.
- No command flag means `Open`.

Look resolution prefers rustyfiles' settings file
(`settings.toml` under `RUSTYFILES_CONFIG_DIR` or `%APPDATA%\rustyfiles`),
then `look.json` (version 1, from `RUSTYFILES_LOOK` or two folders above the
executable), including the active theme folder's `theme.toml` accent, and falls
back to the launch arguments and finally system defaults.

## Packaging

The PowerShell 5.1-compatible packaging script builds one architecture, stages
`mrpicker.exe` and `LICENSE.txt` at the zip root, writes
`dist/mrpicker-<version>-<arch>.zip`, and emits the manifest artifacts:

```powershell
powershell -ExecutionPolicy Bypass -File tools/package_addon.ps1 -Arch x64
powershell -ExecutionPolicy Bypass -File tools/package_addon.ps1 -Arch arm64
```

- The version comes from `Cargo.toml` (or `-Version X.Y.Z`) and must be `X.Y.Z`.
- `-Repo <owner>/<repo>` sets the GitHub release repository used in the URL
  (`https://github.com/<owner>/<repo>/releases/download/v<version>/mrpicker-<version>-<arch>.zip`).
- `dist/addons-entry.json` is the entry fragment to append to upstream
  `addons.json`, with lowercase SHA-256 and byte size.
- `tools/dev-addons.json` is refreshed as a local manifest shaped like the
  upstream catalog (`{"addons":[ ... ]}`) for local development.
- Use `-SkipBuild` to reuse an existing release binary and `-BaseUrl <url>` to
  override the download URL prefix (for example a local HTTP server).

## Local development manifest

Set these environment variables before launching rustyfiles:

```powershell
$env:RUSTYFILES_ADDONS_MANIFEST = (Resolve-Path .\tools\dev-addons.json).Path
$env:RUSTYFILES_CONFIG_DIR = "$PWD\.tmp-rustyfiles"
$env:MRPICKER_CONFIG_DIR = "$PWD\.tmp-mrpicker"
$env:MRPICKER_MULTI_INSTANCE = "1"
```

- `RUSTYFILES_ADDONS_MANIFEST=<file>` points rustyfiles at the local manifest
  instead of the remote add-on catalog.
- `RUSTYFILES_CONFIG_DIR=<dir>` isolates rustyfiles' `settings.toml` and
  `look.json` for testing; mrpicker also stores `mrpicker-state.json` next to
  those settings when this variable is set.
- `MRPICKER_CONFIG_DIR=<dir>` overrides mrpicker's own data directory
  (default `%APPDATA%\mrpicker`).
- `MRPICKER_MULTI_INSTANCE=1` allows multiple mrpicker instances during local
  development instead of enforcing the single-instance handover.

## License

MIT — see `LICENSE`.

[CmdletBinding()]
param(
    [ValidateSet('x64', 'arm64')]
    [string]$Arch = 'x64',
    [ValidateSet('gnu', 'msvc')]
    [string]$Toolchain = 'gnu',
    [string]$Version = '',
    [string]$Repo = 'MrNizzy/mrpicker',
    [string]$Target = '',
    [string]$BaseUrl = '',
    [switch]$SkipBuild
)

$ErrorActionPreference = 'Stop'

$root = Split-Path -Parent $PSScriptRoot
Push-Location -LiteralPath $root
try {
    if ([string]::IsNullOrWhiteSpace($Version)) {
        $cargoToml = Get-Content -LiteralPath (Join-Path $root 'Cargo.toml') -Raw
        if ($cargoToml -match '(?m)^version\s*=\s*"([^"]+)"') {
            $Version = $Matches[1]
        } else {
            throw 'Could not read package version from Cargo.toml.'
        }
    }
    if ($Version -notmatch '^\d+\.\d+\.\d+$') {
        throw "Version must be X.Y.Z (got '$Version')."
    }

    $Repo = $Repo.Trim().TrimEnd('/')
    if ([string]::IsNullOrWhiteSpace($Repo)) {
        throw 'Repo must be in owner/name form.'
    }

    # Local builds default to the GNU toolchain available without MSVC; GitHub
    # Actions release jobs pass -Toolchain msvc (x64 and arm64 targets).
    $targets = @{
        gnu = @{
            x64   = 'x86_64-pc-windows-gnu'
            arm64 = 'aarch64-pc-windows-gnullvm'
        }
        msvc = @{
            x64   = 'x86_64-pc-windows-msvc'
            arm64 = 'aarch64-pc-windows-msvc'
        }
    }
    if ([string]::IsNullOrWhiteSpace($Target)) {
        $Target = $targets[$Toolchain][$Arch]
    }

    if (-not $SkipBuild) {
        $cargo = Get-Command cargo -ErrorAction SilentlyContinue
        if ($null -ne $cargo) {
            $cargoPath = $cargo.Source
        } else {
            $fallback = Join-Path $env:USERPROFILE '.rustup\toolchains\stable-x86_64-pc-windows-gnu\bin\cargo.exe'
            if (Test-Path -LiteralPath $fallback) {
                $cargoPath = $fallback
            } else {
                throw 'cargo was not found. Put the Rust toolchain bin directory on PATH.'
            }
        }
        & $cargoPath build --release --target $Target
        if ($LASTEXITCODE -ne 0) {
            throw "cargo build failed with exit code $LASTEXITCODE."
        }
    }

    $exePath = Join-Path $root "target\$Target\release\mrpicker.exe"
    if (-not (Test-Path -LiteralPath $exePath)) {
        throw "Built executable not found: $exePath"
    }

    $distDir = Join-Path $root 'dist'
    New-Item -ItemType Directory -Force -Path $distDir | Out-Null

    $iconSource = Join-Path $root 'assets\mrpicker.png'
    if (-not (Test-Path -LiteralPath $iconSource)) {
        throw "Icon asset not found: $iconSource (run tools/make_icon.ps1)."
    }
    $iconPath = Join-Path $distDir 'mrpicker.png'
    Copy-Item -LiteralPath $iconSource -Destination $iconPath -Force

    $strip = [Guid]::NewGuid().ToString('N')
    $stage = Join-Path ([System.IO.Path]::GetTempPath()) "mrpicker-stage-$strip"
    New-Item -ItemType Directory -Force -Path $stage | Out-Null
    $zipName = "mrpicker-$Version-$Arch.zip"
    $zipPath = Join-Path $distDir $zipName
    try {
        Copy-Item -LiteralPath $exePath -Destination (Join-Path $stage 'mrpicker.exe') -Force
        Copy-Item -LiteralPath (Join-Path $root 'LICENSE') -Destination (Join-Path $stage 'LICENSE.txt') -Force
        if (Test-Path -LiteralPath $zipPath) {
            Remove-Item -LiteralPath $zipPath -Force
        }
        if (-not ('System.IO.Compression.ZipFile' -as [type])) {
            Add-Type -AssemblyName System.IO.Compression.FileSystem
        }
        [System.IO.Compression.ZipFile]::CreateFromDirectory($stage, $zipPath)
    } finally {
        if (Test-Path -LiteralPath $stage) {
            Remove-Item -LiteralPath $stage -Recurse -Force -ErrorAction SilentlyContinue
        }
    }

    $sha256 = (Get-FileHash -LiteralPath $zipPath -Algorithm SHA256).Hash.ToLowerInvariant()
    $size = (Get-Item -LiteralPath $zipPath).Length
    if ([string]::IsNullOrWhiteSpace($BaseUrl)) {
        $BaseUrl = "https://github.com/$Repo/releases/download/v$Version"
    }
    $BaseUrl = $BaseUrl.TrimEnd('/')
    $url = "$BaseUrl/$zipName"
    $iconUrl = "$BaseUrl/mrpicker.png"
    $sourceUrl = "https://github.com/$Repo"

    $entryPath = Join-Path $distDir 'addons-entry.json'
    $files = [ordered]@{}
    if (Test-Path -LiteralPath $entryPath) {
        try {
            $existing = Get-Content -LiteralPath $entryPath -Raw | ConvertFrom-Json
            if ($null -ne $existing.files) {
                foreach ($property in $existing.files.PSObject.Properties) {
                    $files[$property.Name] = $property.Value
                }
            }
        } catch {
            # Leave stale entry behind only if it was unreadable; rebuild below.
        }
    }
    $files[$Arch] = [ordered]@{
        url    = $url
        sha256 = $sha256
        size   = $size
    }

    $entry = [ordered]@{
        id           = 'mrpicker'
        name         = 'mrpicker'
        version      = $Version
        license      = 'MIT'
        by           = 'community'
        author       = 'MrNizzy'
        source       = $sourceUrl
        icon         = $iconUrl
        experimental = $true
        uninstall    = '--uninstall'
        summary      = 'PowerToys-style screen color picker for rustyfiles with a Material 3 Expressive UI, colour palettes, Harmony orbit with click-to-reference selection and an OKLCH/HSV colour picker.'
        description  = 'Pick any pixel on screen with a global hotkey (Ctrl+Alt+C by default) and copy its value as HEX, RGB or HSL. A dimmed full-screen overlay with a magnifier loupe follows the cursor without stealing focus; every pick is auto-saved to the target palette. The overlay opens picker-only with menus hidden; holding Alt reveals the Material 3 Expressive menus over the picker: the palette panel uses 48 px swatch tiles with a selected check, and with H the Harmony orbit surrounds a central reference swatch with 10 schemes: clicking or arrow/digit-selecting any derived token makes it the new reference and regenerates the harmony, Enter/Space copies the reference, and clickable Copy reference / Add reference / Add all to palette pills plus 10 clickable scheme chips drive the rest; releasing Alt hides the menus while the picker remains. The expressive Settings window (560x700) and ColorPicker dialog (OKLCH/HSV) follow the rustyfiles look and language, with a 20-colour history and Tabler outline icons. An in-app onboarding tour (repeatable from Settings or the tray) explains the picker, Alt menus, palette, Harmony and ColorPicker.'
        usage        = 'Press Ctrl+Alt+C (or left-click the tray icon, or choose Pick color in the tray menu) to open the picker overlay (dimmed snapshot + magnifier loupe) with the menus hidden. Left-click the screen while menus are hidden to copy the sampled colour, save it to the target palette and close. Hold Alt to reveal the Material 3 Expressive menus over the picker: the fixed palette panel (48 px swatch tiles with selected check, 8x4 paged up to 64 colours). With Alt held, left-click a swatch or use the panel: Tab/Shift+Tab or the wheel switches palettes, arrows select a swatch, Enter/Space copies it, digits 1-9/0 copy swatches 1-10, and clicking a swatch copies it; palette copies keep the overlay open for multiple copies. With Alt held, H opens the Material 3 Expressive Harmony orbit (reference swatch centred, 10 schemes): clicking a derived token or selecting it with arrows/digits 1-9/0 makes it the new reference and regenerates the orbit (clicking the reference itself is a no-op), Enter/Space copies the reference, and the clickable pills Copy reference, Add reference and Add all to <palette> or A add colours; Tab/Shift+Tab, the wheel or the 10 clickable scheme chips cycle schemes; H or Esc returns to the picker. Release Alt to hide the menus and keep the picker (with menus hidden the loupe follows the cursor freely and its hint shows the active mode and Alt: menus); while menus are hidden, screen clicks sample directly (in Harmony they update the reference and stay open). Press Esc or right-click to close. Open Settings > Palettes to create, edit, rename, delete or select the target palette, use the expressive ColorPicker dialog beside HEX (OKLCH | HSV, previews, HEX validation, RGB/HSL/OKLCH readouts, Add colour/Apply, Cancel), and change the hotkey, default format, history, autostart and language in the expressive 560x700 Settings window. On first Settings open the 5-step onboarding tour appears automatically; repeat it any time from Show tour in General or the tray Show tour item. CLI: --pick, --settings, --resident, --quit, --uninstall, --theme <system|light|dark|black>, --lang <code>.'
        files        = $files
    }

    # ConvertTo-Json on Windows PowerShell escapes <, >, & and ' as \uXXXX; keep
    # the manifest copy readable and byte-for-byte consistent with listing.md.
    $entryJson = ($entry | ConvertTo-Json -Depth 10).Replace('\u003c', '<').Replace('\u003e', '>').Replace('\u0026', '&').Replace('\u0027', "'")
    $utf8NoBom = New-Object System.Text.UTF8Encoding($false)
    [System.IO.File]::WriteAllText($entryPath, $entryJson, $utf8NoBom)

    $devPath = Join-Path $root 'tools\dev-addons.json'
    # rustyfiles reads the add-on list as an object with an "addons" array.
    $devJson = (ConvertTo-Json -InputObject ([ordered]@{ addons = @($entry) }) -Depth 10).Replace('\u003c', '<').Replace('\u003e', '>').Replace('\u0026', '&').Replace('\u0027', "'")
    [System.IO.File]::WriteAllText($devPath, $devJson, $utf8NoBom)

    Write-Host "Target: $Target"
    Write-Host "Package: $zipPath"
    Write-Host "SHA-256: $sha256"
    Write-Host "Size: $size"
    Write-Host "Icon: $iconPath"
    Write-Host "Entry: $entryPath"
    Write-Host "Dev manifest: $devPath"
} finally {
    Pop-Location
}

[CmdletBinding()]
param(
    [ValidateSet('x64', 'arm64')]
    [string]$Arch = 'x64',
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

    $targets = @{
        x64   = 'x86_64-pc-windows-gnu'
        arm64 = 'aarch64-pc-windows-gnullvm'
    }
    if ([string]::IsNullOrWhiteSpace($Target)) {
        $Target = $targets[$Arch]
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
        Add-Type -AssemblyName System.IO.Compression.FileSystem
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
        source       = 'https://github.com/MrNizzy/mrpicker'
        icon         = "https://github.com/MrNizzy/mrpicker/releases/download/v$Version/mrpicker.png"
        experimental = $true
        uninstall    = '--uninstall'
        summary      = 'PowerToys-style screen color picker for rustyfiles.'
        description  = 'Pick any pixel on screen with a global hotkey and copy its value as HEX, RGB or HSL. The overlay shows a magnifier, never steals focus from the app you came from, and the resident app follows the rustyfiles look and language.'
        usage        = 'Press Ctrl+Alt+C (or choose Pick color in the tray menu) to open the magnifier overlay, then left-click to copy the color. Press Esc or right-click to cancel. Open Settings from the tray to change the hotkey, default format, history and language.'
        files        = $files
    }

    $entryJson = $entry | ConvertTo-Json -Depth 10
    $utf8NoBom = New-Object System.Text.UTF8Encoding($false)
    [System.IO.File]::WriteAllText($entryPath, $entryJson, $utf8NoBom)

    $devPath = Join-Path $root 'tools\dev-addons.json'
    # rustyfiles reads the add-on list as an object with an "addons" array.
    $devJson = ConvertTo-Json -InputObject ([ordered]@{ addons = @($entry) }) -Depth 10
    [System.IO.File]::WriteAllText($devPath, $devJson, $utf8NoBom)

    Write-Host "Target: $Target"
    Write-Host "Package: $zipPath"
    Write-Host "SHA-256: $sha256"
    Write-Host "Size: $size"
    Write-Host "Entry: $entryPath"
    Write-Host "Dev manifest: $devPath"
} finally {
    Pop-Location
}

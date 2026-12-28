# Rasterises the vendored Tabler outline SVG subset to 8-bit alpha masks:
#   assets/icons/tabler/<name>.svg  ->  assets/icons/masks/<name>-<size>.alpha
# for each icon and size in 16, 20, 24 px.
#
# Alpha mask format (documented for src/icons.rs):
#   - raw bytes, no header, row-major top-down
#   - exactly size * size bytes, one byte per pixel: alpha coverage 0..255
#   - RGB colour is discarded because runtime draws the mask tinted with the
#     active theme colour (src/icons.rs + raster::Canvas)
#
# The icons are rendered together in one transparent HTML page (one grid row
# per icon, one column per size) with headless Microsoft Edge / Chromium and
# screenshotted once. Each cell is placed at an exact integer pixel origin with
# transparent background, so the screenshot alpha channel is the mask.
#
# Requirements:
#   - Windows PowerShell 5.1+ (System.Drawing)
#   - Microsoft Edge or Brave installed (pass -Browser <path> to override, or
#     set MRPICKER_BROWSER; an explicit -Browser or MRPICKER_BROWSER path must
#     exist or the script fails instead of falling back to another browser)
#   - assets/icons/tabler/*.svg present (MIT, see THIRD-PARTY-NOTICES.md)
#
# Usage:
#   powershell -NoProfile -ExecutionPolicy Bypass -File tools/render_icons.ps1
#   powershell -NoProfile -ExecutionPolicy Bypass -File tools/render_icons.ps1 -Check
#
# -Check renders to a temporary directory and compares each generated mask
# with the committed assets/icons/masks/*.alpha files without writing them.

[CmdletBinding()]
param(
    [string]$OutDir = '',
    [string]$Browser = '',
    [switch]$Check
)

$ErrorActionPreference = 'Stop'

Add-Type -AssemblyName System.Drawing

$root = Split-Path -Parent $PSScriptRoot
$committedDir = Join-Path $root 'assets\icons\masks'
if ([string]::IsNullOrWhiteSpace($OutDir)) {
    if ($Check) {
        $OutDir = Join-Path ([System.IO.Path]::GetTempPath()) ("mrpicker-icons-check-" + [Guid]::NewGuid().ToString('N'))
    } else {
        $OutDir = $committedDir
    }
}
if (-not $Check) {
    New-Item -ItemType Directory -Force -Path $OutDir | Out-Null
}

$iconDir = Join-Path $root 'assets\icons\tabler'
if (-not (Test-Path -LiteralPath $iconDir)) {
    throw "Tabler icon source directory not found: $iconDir"
}
$names = @(
    'arrow-down', 'arrow-left', 'arrow-right', 'arrow-up',
    'check', 'chevron-left', 'chevron-right', 'color-picker',
    'color-swatch', 'contrast', 'copy', 'copy-check', 'droplet',
    'edit', 'history', 'moon', 'palette', 'plus', 'settings',
    'sun', 'trash', 'x'
)
$sizes = @(16, 20, 24)
$cell = 24
$gridWidth = $cell * $sizes.Count
$gridHeight = $cell * $names.Count

function Resolve-Browser {
    param([string]$Explicit)

    if (-not [string]::IsNullOrWhiteSpace($Explicit)) {
        if (-not (Test-Path -LiteralPath $Explicit -PathType Leaf)) {
            throw "Browser override not found: $Explicit"
        }
        return (Resolve-Path -LiteralPath $Explicit).Path
    }
    if (-not [string]::IsNullOrWhiteSpace($env:MRPICKER_BROWSER)) {
        if (-not (Test-Path -LiteralPath $env:MRPICKER_BROWSER -PathType Leaf)) {
            throw "MRPICKER_BROWSER not found: $($env:MRPICKER_BROWSER)"
        }
        return (Resolve-Path -LiteralPath $env:MRPICKER_BROWSER).Path
    }
    $candidates = New-Object System.Collections.Generic.List[string]
    $roots = @($env:ProgramFiles, ${env:ProgramFiles(x86)}, $env:LocalAppData) | Where-Object { $_ }
    $relativePaths = @(
        'Microsoft\Edge\Application\msedge.exe',
        'BraveSoftware\Brave-Browser\Application\brave.exe',
        'Google\Chrome\Application\chrome.exe'
    )
    foreach ($relative in $relativePaths) {
        foreach ($base in $roots) {
            $candidates.Add((Join-Path $base $relative))
        }
    }
    foreach ($candidate in $candidates) {
        if (Test-Path -LiteralPath $candidate) {
            return (Resolve-Path -LiteralPath $candidate).Path
        }
    }
    foreach ($name in @('msedge.exe', 'brave.exe', 'chrome.exe')) {
        $command = Get-Command $name -ErrorAction SilentlyContinue
        if ($null -ne $command) {
            return $command.Source
        }
    }
    throw 'No Chromium browser found (Edge or Brave required). Pass -Browser <path> or set MRPICKER_BROWSER.'
}

# Inline each SVG with its viewBox preserved; the source attributes are
# overridden by the cell CSS so every cell renders at its exact pixel size.
$cells = New-Object System.Text.StringBuilder
for ($row = 0; $row -lt $names.Count; $row++) {
    $name = $names[$row]
    $svgPath = Join-Path $iconDir "$name.svg"
    if (-not (Test-Path -LiteralPath $svgPath)) {
        throw "Missing vendored Tabler icon: $svgPath"
    }
    $svg = Get-Content -LiteralPath $svgPath -Raw
    if ($svg -notmatch 'viewBox="0 0 24 24"') {
        throw "Unexpected viewBox in $svgPath"
    }
    if ($svg -notmatch 'stroke-width="2"') {
        throw "Unexpected stroke width in $svgPath"
    }
    for ($col = 0; $col -lt $sizes.Count; $col++) {
        $size = $sizes[$col]
        $left = $col * $cell
        $top = $row * $cell
        [void]$cells.AppendLine("<div class=`"cell`" style=`"left:${left}px;top:${top}px;width:${size}px;height:${size}px`">$svg</div>")
    }
}

$html = @"
<!doctype html>
<html><head><meta charset="utf-8"><style>
html,body{margin:0;padding:0;width:${gridWidth}px;height:${gridHeight}px;overflow:hidden;background:transparent;color:#fff}
.cell{position:absolute;overflow:hidden}
.cell svg{display:block;width:100%;height:100%}
</style></head><body>
$($cells.ToString())
</body></html>
"@

$browserPath = Resolve-Browser -Explicit $Browser
$workDir = Join-Path ([System.IO.Path]::GetTempPath()) ("mrpicker-icons-" + [Guid]::NewGuid().ToString('N'))
New-Item -ItemType Directory -Force -Path $workDir | Out-Null
$htmlPath = Join-Path $workDir 'icons.html'
$pngPath = Join-Path $workDir 'icons.png'
$profileDir = Join-Path $workDir 'profile'
New-Item -ItemType Directory -Force -Path $profileDir | Out-Null
$utf8NoBom = New-Object System.Text.UTF8Encoding($false)
[System.IO.File]::WriteAllText($htmlPath, $html, $utf8NoBom)

$mismatches = 0
$written = 0
try {
    $htmlUri = ([System.Uri]::new($htmlPath)).AbsoluteUri
    $arguments = @(
        '--headless=new',
        '--disable-gpu',
        '--hide-scrollbars',
        '--force-device-scale-factor=1',
        '--default-background-color=00000000',
        '--no-sandbox',
        '--no-first-run',
        '--disable-extensions',
        '--disable-background-networking',
        "--window-size=$gridWidth,$gridHeight",
        "--user-data-dir=`"$profileDir`"",
        "--screenshot=`"$pngPath`"",
        "`"$htmlUri`""
    )
    $process = Start-Process -FilePath $browserPath -ArgumentList $arguments -PassThru -WindowStyle Hidden
    if (-not $process.WaitForExit(120000)) {
        throw 'Browser render timed out.'
    }
    if ($process.ExitCode -ne 0) {
        throw "Browser render failed (exit $($process.ExitCode))."
    }
    if (-not (Test-Path -LiteralPath $pngPath)) {
        throw "Browser render did not produce $pngPath."
    }

    $bmp = New-Object System.Drawing.Bitmap($pngPath)
    try {
        if ($bmp.Width -ne $gridWidth -or $bmp.Height -ne $gridHeight) {
            throw "Rendered sheet is $($bmp.Width)x$($bmp.Height), expected ${gridWidth}x${gridHeight}."
        }
        for ($row = 0; $row -lt $names.Count; $row++) {
            $name = $names[$row]
            for ($col = 0; $col -lt $sizes.Count; $col++) {
                $size = $sizes[$col]
                $mask = New-Object byte[] ($size * $size)
                $opaque = 0
                for ($y = 0; $y -lt $size; $y++) {
                    for ($x = 0; $x -lt $size; $x++) {
                        $alpha = $bmp.GetPixel($col * $cell + $x, $row * $cell + $y).A
                        $mask[$y * $size + $x] = $alpha
                        if ($alpha -ge 16) { $opaque++ }
                    }
                }
                $corners = @(
                    $mask[0],
                    $mask[$size - 1],
                    $mask[($size - 1) * $size],
                    $mask[$size * $size - 1]
                )
                if ($corners | Where-Object { $_ -ne 0 }) {
                    throw "Icon $name at ${size}px has non-transparent corners: $($corners -join ',')."
                }
                if ($opaque -lt 12) {
                    throw "Icon $name at ${size}px is empty or nearly empty ($opaque pixels)."
                }
                $outPath = Join-Path $OutDir "$name-$size.alpha"
                if ($Check) {
                    $comparePath = Join-Path $committedDir "$name-$size.alpha"
                    if (-not (Test-Path -LiteralPath $comparePath)) {
                        Write-Host "MISSING $name-$size.alpha"
                        $mismatches++
                    } else {
                        $existing = [System.IO.File]::ReadAllBytes($comparePath)
                        if ($existing.Length -ne $mask.Length) {
                            Write-Host "SIZE MISMATCH $name-$size.alpha ($($existing.Length) != $($mask.Length))"
                            $mismatches++
                        } else {
                            $diff = 0
                            for ($i = 0; $i -lt $mask.Length; $i++) {
                                if ($existing[$i] -ne $mask[$i]) { $diff++ }
                            }
                            if ($diff -gt 0) {
                                Write-Host "CONTENT MISMATCH $name-$size.alpha ($diff bytes)"
                                $mismatches++
                            }
                        }
                    }
                } else {
                    [System.IO.File]::WriteAllBytes($outPath, $mask)
                    $written++
                }
            }
        }
    } finally {
        $bmp.Dispose()
    }
    if ($Check -and $mismatches -ne 0) {
        throw "$mismatches mask files differ from the deterministic render; run tools/render_icons.ps1 and review."
    }
    if ($Check) {
        Write-Host "Verified $($names.Count * $sizes.Count) icon masks match assets/icons/masks."
    } else {
        Write-Host "Wrote $written icon masks to $OutDir."
    }
} finally {
    if (Test-Path -LiteralPath $workDir) {
        Remove-Item -LiteralPath $workDir -Recurse -Force -ErrorAction SilentlyContinue
    }
    if ($Check -and -not [string]::IsNullOrWhiteSpace($OutDir) -and (Test-Path -LiteralPath $OutDir)) {
        Remove-Item -LiteralPath $OutDir -Recurse -Force -ErrorAction SilentlyContinue
    }
}

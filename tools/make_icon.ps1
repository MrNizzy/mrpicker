# Generates the mrpicker logo assets from assets/mrpicker.svg:
#   assets/mrpicker.png       (256x256 RGBA, transparent background, store/release icon)
#   assets/mrpicker.ico       (multi-size 16/32/48/256, 32bpp BMP frames, transparent)
#   assets/mrpicker-32.bgra   (32x32 top-down 32bpp BGRA, straight alpha)
#   assets/mrpicker-16.bgra   (16x16 top-down 32bpp BGRA, straight alpha)
#
# The artwork is the colourful fmicon "color-swatch" icon adapted from
# "7000 Free UI Icons" by Cristian Munoz (CC BY 4.0; see
# THIRD-PARTY-NOTICES.md and assets/ICON-LICENSE.md). It is rasterised at each
# exact pixel size with a headless Chromium browser (Microsoft Edge or Brave)
# so the SVG gradients, clip paths, highlights and transparent background are
# rendered faithfully. The rendered PNG pixels feed the ICO frames and the raw
# BGRA buffers used by the runtime HICON builder in src/appicon.rs.
#
# Requirements:
#   - Windows PowerShell 5.1+ (System.Drawing)
#   - Microsoft Edge or Brave installed (pass -Browser <path> to override, or
#     set MRPICKER_BROWSER; an explicit -Browser or MRPICKER_BROWSER path must
#     exist or the script fails instead of falling back to another browser);
#     the current user profile is not touched because each render uses a
#     throwaway --user-data-dir under the system temp dir
#   - assets/mrpicker.svg present (source artwork, kept unchanged)
#
# Usage:
#   powershell -NoProfile -ExecutionPolicy Bypass -File tools/make_icon.ps1

[CmdletBinding()]
param(
    [string]$OutDir = '',
    [string]$Browser = ''
)

$ErrorActionPreference = 'Stop'

Add-Type -AssemblyName System.Drawing

$root = Split-Path -Parent $PSScriptRoot
if ([string]::IsNullOrWhiteSpace($OutDir)) {
    $OutDir = Join-Path $root 'assets'
}
New-Item -ItemType Directory -Force -Path $OutDir | Out-Null

$svgPath = Join-Path $root 'assets\mrpicker.svg'
if (-not (Test-Path -LiteralPath $svgPath)) {
    throw "Source artwork not found: $svgPath"
}
$svgText = Get-Content -LiteralPath $svgPath -Raw

function Resolve-Browser {
    param([string]$Explicit)

    # An explicit override must be honoured, never silently skipped.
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
    # Prefer Microsoft Edge over Brave/Chrome when several are installed.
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

# Renders the source SVG at exactly $Size x $Size px to $PngPath with a
# transparent background and returns the rendered bitmap's top-down straight
# alpha BGRA pixels.
function Invoke-SvgRender {
    param(
        [string]$BrowserPath,
        [string]$Svg,
        [int]$Size,
        [string]$WorkDir
    )

    $htmlPath = Join-Path $WorkDir "icon-$Size.html"
    $pngPath = Join-Path $WorkDir "icon-$Size.png"
    $profileDir = Join-Path $WorkDir "profile-$Size"
    New-Item -ItemType Directory -Force -Path $profileDir | Out-Null

    $html = @"
<!doctype html>
<html><head><meta charset="utf-8"><style>
html,body{margin:0;padding:0;width:${Size}px;height:${Size}px;overflow:hidden;background:transparent}
svg{display:block;width:${Size}px;height:${Size}px}
</style></head><body>
$Svg
</body></html>
"@
    $utf8NoBom = New-Object System.Text.UTF8Encoding($false)
    [System.IO.File]::WriteAllText($htmlPath, $html, $utf8NoBom)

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
        "--window-size=$Size,$Size",
        "--user-data-dir=`"$profileDir`"",
        "--screenshot=`"$pngPath`"",
        "`"$htmlUri`""
    )
    $process = Start-Process -FilePath $BrowserPath -ArgumentList $arguments -PassThru -WindowStyle Hidden
    if (-not $process.WaitForExit(60000)) {
        throw "Browser render timed out for ${Size}px."
    }
    if ($process.ExitCode -ne 0) {
        throw "Browser render failed for ${Size}px (exit $($process.ExitCode))."
    }
    if (-not (Test-Path -LiteralPath $pngPath)) {
        throw "Browser render did not produce $pngPath for ${Size}px."
    }

    $bmp = New-Object System.Drawing.Bitmap($pngPath)
    try {
        if ($bmp.Width -ne $Size -or $bmp.Height -ne $Size) {
            throw "Rendered image for ${Size}px is $($bmp.Width)x$($bmp.Height)."
        }
        $bgra = Get-BgraBytes -Bitmap $bmp
    } finally {
        $bmp.Dispose()
    }

    # Sanity checks: transparent background, visible coloured artwork.
    $total = $Size * $Size
    $transparent = 0
    $visible = 0
    $warm = 0
    for ($i = 0; $i -lt $total; $i++) {
        $b = $bgra[$i * 4]
        $g = $bgra[$i * 4 + 1]
        $r = $bgra[$i * 4 + 2]
        $a = $bgra[$i * 4 + 3]
        if ($a -eq 0) { $transparent++ }
        if ($a -ge 128) {
            $visible++
            if (($r -gt ($b + 30)) -and ($r -gt 120)) { $warm++ }
        }
    }
    if ($bgra[3] -ne 0) {
        throw "Corner pixel must be transparent for ${Size}px (alpha=$($bgra[3]))."
    }
    if ($transparent * 10 -le $total) {
        throw "Expected transparent background for ${Size}px ($transparent/$total transparent)."
    }
    if ($visible * 5 -lt $total) {
        throw "Expected visible artwork for ${Size}px ($visible/$total visible)."
    }
    if ($warm -eq 0) {
        throw "Expected warm coloured artwork for ${Size}px (no orange pixels)."
    }

    return [pscustomobject]@{
        PngPath = $pngPath
        Bgra    = $bgra
    }
}

# Returns top-down 32-bit BGRA pixels (straight alpha) from an ARGB bitmap.
function Get-BgraBytes {
    param([System.Drawing.Bitmap]$Bitmap)
    $width = $Bitmap.Width
    $height = $Bitmap.Height
    $rect = New-Object System.Drawing.Rectangle(0, 0, $width, $height)
    $data = $Bitmap.LockBits(
        $rect,
        [System.Drawing.Imaging.ImageLockMode]::ReadOnly,
        [System.Drawing.Imaging.PixelFormat]::Format32bppArgb
    )
    try {
        $stride = $data.Stride
        $rowBytes = $width * 4
        $bytes = New-Object byte[] ($rowBytes * $height)
        $row = New-Object byte[] $rowBytes
        for ($y = 0; $y -lt $height; $y++) {
            $rowPtr = [IntPtr]::Add($data.Scan0, $y * $stride)
            [System.Runtime.InteropServices.Marshal]::Copy($rowPtr, $row, 0, $rowBytes)
            [System.Buffer]::BlockCopy($row, 0, $bytes, $y * $rowBytes, $rowBytes)
        }
        return ,$bytes
    } finally {
        $Bitmap.UnlockBits($data)
    }
}

# Top-down 1-bit AND mask rows: 1 marks pixels below 50% alpha transparent.
function Get-MaskBytes {
    param([byte[]]$Bgra, [int]$Size)
    $rowBytes = [int]([Math]::Floor(($Size + 31) / 32) * 4)
    $mask = New-Object byte[] ($rowBytes * $Size)
    for ($y = 0; $y -lt $Size; $y++) {
        for ($x = 0; $x -lt $Size; $x++) {
            $alpha = $Bgra[(($y * $Size) + $x) * 4 + 3]
            if ($alpha -lt 128) {
                $index = ($y * $rowBytes) + [int][Math]::Floor($x / 8)
                $mask[$index] = $mask[$index] -bor (0x80 -shr ($x % 8))
            }
        }
    }
    return ,$mask
}

# Builds a 32bpp ICO frame: BITMAPINFOHEADER + bottom-up XOR BGRA + AND mask.
function Get-BmpIconFrame {
    param([byte[]]$Bgra, [int]$Size)
    $mask = Get-MaskBytes -Bgra $Bgra -Size $Size
    $xorRowBytes = $Size * 4
    $maskRowBytes = [int]([Math]::Floor(($Size + 31) / 32) * 4)
    $xorBytes = $xorRowBytes * $Size
    $maskBytes = $maskRowBytes * $Size
    $ms = New-Object System.IO.MemoryStream
    $bw = New-Object System.IO.BinaryWriter($ms)
    try {
        $bw.Write([uint32]40)
        $bw.Write([int32]$Size)
        $bw.Write([int32]($Size * 2))
        $bw.Write([uint16]1)
        $bw.Write([uint16]32)
        $bw.Write([uint32]0)
        $bw.Write([uint32]($xorBytes + $maskBytes))
        $bw.Write([int32]0)
        $bw.Write([int32]0)
        $bw.Write([uint32]0)
        $bw.Write([uint32]0)
        for ($y = $Size - 1; $y -ge 0; $y--) {
            $bw.Write($Bgra, $y * $xorRowBytes, $xorRowBytes)
        }
        for ($y = $Size - 1; $y -ge 0; $y--) {
            $bw.Write($mask, $y * $maskRowBytes, $maskRowBytes)
        }
        $bw.Flush()
        return ,$ms.ToArray()
    } finally {
        $bw.Dispose()
        $ms.Dispose()
    }
}

$pngPath = Join-Path $OutDir 'mrpicker.png'
$icoPath = Join-Path $OutDir 'mrpicker.ico'
$bgra32Path = Join-Path $OutDir 'mrpicker-32.bgra'
$bgra16Path = Join-Path $OutDir 'mrpicker-16.bgra'

$browserPath = Resolve-Browser -Explicit $Browser
$workDir = Join-Path ([System.IO.Path]::GetTempPath()) ("mrpicker-icon-" + [Guid]::NewGuid().ToString('N'))
New-Item -ItemType Directory -Force -Path $workDir | Out-Null
$frames = @()
$bgraBySize = @{}
try {
    $sizes = @(16, 32, 48, 256)
    foreach ($size in $sizes) {
        $render = Invoke-SvgRender -BrowserPath $browserPath -Svg $svgText -Size $size -WorkDir $workDir
        $bgra = [byte[]]$render.Bgra
        $bgraBySize[$size] = $bgra
        if ($size -eq 256) {
            Copy-Item -LiteralPath $render.PngPath -Destination $pngPath -Force
        }
        $frames += , @($size, [byte[]](Get-BmpIconFrame -Bgra $bgra -Size $size))
    }
} finally {
    if (Test-Path -LiteralPath $workDir) {
        Remove-Item -LiteralPath $workDir -Recurse -Force -ErrorAction SilentlyContinue
    }
}

# Multi-size ICO: all frames stored as 32bpp BMP DIBs (widest Windows support).
$stream = [System.IO.File]::Create($icoPath)
$writer = New-Object System.IO.BinaryWriter($stream)
try {
    $writer.Write([uint16]0)
    $writer.Write([uint16]1)
    $writer.Write([uint16]$frames.Count)
    $offset = 6 + 16 * $frames.Count
    foreach ($frame in $frames) {
        $size = [int]$frame[0]
        $bytes = [byte[]]$frame[1]
        $dimension = if ($size -ge 256) { 0 } else { $size }
        $writer.Write([byte]$dimension)
        $writer.Write([byte]$dimension)
        $writer.Write([byte]0)
        $writer.Write([byte]0)
        $writer.Write([uint16]1)
        $writer.Write([uint16]32)
        $writer.Write([uint32]$bytes.Length)
        $writer.Write([uint32]$offset)
        $offset += $bytes.Length
    }
    foreach ($frame in $frames) {
        $bytes = [byte[]]$frame[1]
        $writer.Write($bytes)
    }
} finally {
    $writer.Dispose()
    $stream.Dispose()
}

$bgra32 = [byte[]]$bgraBySize[32]
$bgra16 = [byte[]]$bgraBySize[16]
if ($bgra32.Length -ne (32 * 32 * 4)) {
    throw "Unexpected 32px BGRA size: $($bgra32.Length)"
}
if ($bgra16.Length -ne (16 * 16 * 4)) {
    throw "Unexpected 16px BGRA size: $($bgra16.Length)"
}
[System.IO.File]::WriteAllBytes($bgra32Path, $bgra32)
[System.IO.File]::WriteAllBytes($bgra16Path, $bgra16)

Write-Verbose "Browser: $browserPath"
Write-Host "PNG:  $pngPath"
Write-Host "ICO:  $icoPath"
Write-Host "BGRA: $bgra32Path ($($bgra32.Length) bytes)"
Write-Host "BGRA: $bgra16Path ($($bgra16.Length) bytes)"

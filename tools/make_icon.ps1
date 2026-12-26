# Generates the mrpicker logo assets with Windows System.Drawing:
#   assets/mrpicker.png       (256x256 RGBA, store/release icon)
#   assets/mrpicker.ico       (multi-size 16/32/48/256, 32bpp BMP frames)
#   assets/mrpicker-32.bgra   (32x32 top-down 32bpp BGRA, straight alpha)
#   assets/mrpicker-16.bgra   (16x16 top-down 32bpp BGRA, straight alpha)
#
# The glyph is the user-provided 24-unit SVG (assets/mrpicker.svg, stroke-width
# 2, round caps/joins) drawn geometrically on a dark rounded tile with accent
# outline. The raw BGRA files feed the runtime HICON builder in src/appicon.rs.
#
# Usage:
#   powershell -NoProfile -ExecutionPolicy Bypass -File tools/make_icon.ps1

[CmdletBinding()]
param(
    [string]$OutDir = ''
)

$ErrorActionPreference = 'Stop'

Add-Type -AssemblyName System.Drawing

$root = Split-Path -Parent $PSScriptRoot
if ([string]::IsNullOrWhiteSpace($OutDir)) {
    $OutDir = Join-Path $root 'assets'
}
New-Item -ItemType Directory -Force -Path $OutDir | Out-Null

function New-RoundedRectPath {
    param(
        [single]$X,
        [single]$Y,
        [single]$Width,
        [single]$Height,
        [single]$Radius
    )
    $path = New-Object System.Drawing.Drawing2D.GraphicsPath
    $diameter = $Radius * 2
    $path.AddArc($X, $Y, $diameter, $diameter, 180, 90)
    $path.AddArc($X + $Width - $diameter, $Y, $diameter, $diameter, 270, 90)
    $path.AddArc($X + $Width - $diameter, $Y + $Height - $diameter, $diameter, $diameter, 0, 90)
    $path.AddArc($X, $Y + $Height - $diameter, $diameter, $diameter, 90, 90)
    $path.CloseFigure()
    return $path
}

function New-IconBitmap {
    param([int]$Size)

    $bmp = New-Object System.Drawing.Bitmap($Size, $Size, [System.Drawing.Imaging.PixelFormat]::Format32bppArgb)
    $bmp.SetResolution(96, 96)
    $g = [System.Drawing.Graphics]::FromImage($bmp)
    try {
        $g.SmoothingMode = [System.Drawing.Drawing2D.SmoothingMode]::AntiAlias
        $g.PixelOffsetMode = [System.Drawing.Drawing2D.PixelOffsetMode]::HighQuality
        $g.InterpolationMode = [System.Drawing.Drawing2D.InterpolationMode]::HighQualityBicubic
        $g.Clear([System.Drawing.Color]::Transparent)

        # Draw in the SVG's 24-unit viewBox coordinate space.
        $scale = [single]($Size / 24.0)
        $g.ScaleTransform($scale, $scale)

        # Dark rounded square tile with the accent-blue outline.
        $bgPath = New-RoundedRectPath 1.5 1.5 21 21 4.8
        $bgBrush = New-Object System.Drawing.SolidBrush([System.Drawing.ColorTranslator]::FromHtml('#1C222C'))
        $accentPen = New-Object System.Drawing.Pen([System.Drawing.ColorTranslator]::FromHtml('#4C8DFF'), [single]0.66)
        $accentPen.LineJoin = [System.Drawing.Drawing2D.LineJoin]::Round
        try {
            $g.FillPath($bgBrush, $bgPath)
            $g.DrawPath($accentPen, $bgPath)
        } finally {
            $accentPen.Dispose()
            $bgBrush.Dispose()
            $bgPath.Dispose()
        }

        # Glyph: stroke-width 2, round caps and joins, in 24-unit coordinates.
        # Path 1: m14 13 l-5 5 l-5 2 l2-5 l5-5
        # Path 2: M9 8 l7 7
        # Path 3: m-2-2 l1 1 l4-4 a3.536 3.536 0 0 0 -5 -5 l-4 4 l1 1
        $glyphColor = [System.Drawing.ColorTranslator]::FromHtml('#F5F7FB')
        $glyphPen = New-Object System.Drawing.Pen($glyphColor, [single]2)
        $glyphPen.StartCap = [System.Drawing.Drawing2D.LineCap]::Round
        $glyphPen.EndCap = [System.Drawing.Drawing2D.LineCap]::Round
        $glyphPen.LineJoin = [System.Drawing.Drawing2D.LineJoin]::Round

        $tipPath = New-Object System.Drawing.Drawing2D.GraphicsPath
        $handlePath = New-Object System.Drawing.Drawing2D.GraphicsPath
        try {
            $tipPath.AddLines([System.Drawing.PointF[]]@(
                    (New-Object System.Drawing.PointF([single]14, [single]13)),
                    (New-Object System.Drawing.PointF([single]9, [single]18)),
                    (New-Object System.Drawing.PointF([single]4, [single]20)),
                    (New-Object System.Drawing.PointF([single]6, [single]15)),
                    (New-Object System.Drawing.PointF([single]11, [single]10))
                ))

            # Path 3 starts at (14,13): line to (15,14), line to (19,10),
            # semicircular bulb cap (r = 3.536) to (14,5), then (10,9), (11,10).
            $radius = [single]3.536
            $centerX = [single]16.5
            $centerY = [single]7.5
            $handlePath.StartFigure()
            $handlePath.AddLine([single]14, [single]13, [single]15, [single]14)
            $handlePath.AddLine([single]15, [single]14, [single]19, [single]10)
            $handlePath.AddArc(
                [single]($centerX - $radius),
                [single]($centerY - $radius),
                [single]($radius * 2),
                [single]($radius * 2),
                [single]45,
                [single]-180
            )
            $handlePath.AddLine([single]14, [single]5, [single]10, [single]9)
            $handlePath.AddLine([single]10, [single]9, [single]11, [single]10)

            $g.DrawPath($glyphPen, $tipPath)
            $g.DrawLine($glyphPen, [single]9, [single]8, [single]16, [single]15)
            $g.DrawPath($glyphPen, $handlePath)
        } finally {
            $handlePath.Dispose()
            $tipPath.Dispose()
            $glyphPen.Dispose()
        }
    } finally {
        $g.Dispose()
    }
    return $bmp
}

function Save-Png {
    param([System.Drawing.Bitmap]$Bitmap, [string]$Path)
    $Bitmap.Save($Path, [System.Drawing.Imaging.ImageFormat]::Png)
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

$sizes = @(16, 32, 48, 256)
$frames = @()
$bgraBySize = @{}
foreach ($size in $sizes) {
    $bmp = New-IconBitmap -Size $size
    try {
        $bgra = Get-BgraBytes -Bitmap $bmp
        $bgraBySize[$size] = $bgra
        if ($size -eq 256) {
            Save-Png -Bitmap $bmp -Path $pngPath
        }
        $frames += , @($size, [byte[]](Get-BmpIconFrame -Bgra $bgra -Size $size))
    } finally {
        $bmp.Dispose()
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

Write-Host "PNG:  $pngPath"
Write-Host "ICO:  $icoPath"
Write-Host "BGRA: $bgra32Path ($($bgra32.Length) bytes)"
Write-Host "BGRA: $bgra16Path ($($bgra16.Length) bytes)"

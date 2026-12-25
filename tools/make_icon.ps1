# Generates the mrpicker icon assets with Windows System.Drawing:
#   assets/mrpicker.png  (256x256, store/release icon)
#   assets/mrpicker.ico  (multi-size 16/32/48/256)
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
        $g.ScaleTransform([single]($Size / 256.0), [single]($Size / 256.0))

        # Dark rounded square with an accent outline.
        $bgPath = New-RoundedRectPath 18 18 220 220 54
        $bgBrush = New-Object System.Drawing.SolidBrush([System.Drawing.ColorTranslator]::FromHtml('#1C222C'))
        $accentPen = New-Object System.Drawing.Pen([System.Drawing.ColorTranslator]::FromHtml('#4C8DFF'), 7)
        $accentPen.LineJoin = [System.Drawing.Drawing2D.LineJoin]::Round
        try {
            $g.FillPath($bgBrush, $bgPath)
            $g.DrawPath($accentPen, $bgPath)
        } finally {
            $accentPen.Dispose()
            $bgBrush.Dispose()
            $bgPath.Dispose()
        }

        # Colour swatch wheel (upper-left).
        $wheelCx = 92.0
        $wheelCy = 96.0
        $wheelRadius = 52.0
        $wheelRect = New-Object System.Drawing.Rectangle(
            [int]($wheelCx - $wheelRadius),
            [int]($wheelCy - $wheelRadius),
            [int]($wheelRadius * 2),
            [int]($wheelRadius * 2)
        )
        $hues = @('#FF4D4D', '#FF9F43', '#FFE14D', '#4CD964', '#2ED3C6', '#3B82F6', '#8B5CF6', '#EC4899')
        for ($i = 0; $i -lt $hues.Count; $i++) {
            $brush = New-Object System.Drawing.SolidBrush([System.Drawing.ColorTranslator]::FromHtml($hues[$i]))
            try {
                $g.FillPie($brush, $wheelRect, [single](-90 + $i * 45), [single]45)
            } finally {
                $brush.Dispose()
            }
        }
        $ringPen = New-Object System.Drawing.Pen([System.Drawing.ColorTranslator]::FromHtml('#0F1319'), 6)
        $ringPen.LineJoin = [System.Drawing.Drawing2D.LineJoin]::Round
        try {
            $g.DrawEllipse($ringPen, $wheelRect)
        } finally {
            $ringPen.Dispose()
        }
        $holeBrush = New-Object System.Drawing.SolidBrush([System.Drawing.ColorTranslator]::FromHtml('#1C222C'))
        try {
            $g.FillEllipse($holeBrush, [single]($wheelCx - 20), [single]($wheelCy - 20), [single]40, [single]40)
        } finally {
            $holeBrush.Dispose()
        }
        $dotBrush = New-Object System.Drawing.SolidBrush([System.Drawing.ColorTranslator]::FromHtml('#4C8DFF'))
        try {
            $g.FillEllipse($dotBrush, [single]($wheelCx - 9), [single]($wheelCy - 9), [single]18, [single]18)
        } finally {
            $dotBrush.Dispose()
        }

        # Eyedropper diagonal from lower-left tip to upper-right bulb.
        $outlinePen = New-Object System.Drawing.Pen([System.Drawing.ColorTranslator]::FromHtml('#0F1319'), 5)
        $outlinePen.LineJoin = [System.Drawing.Drawing2D.LineJoin]::Round
        $bodyBrush = New-Object System.Drawing.SolidBrush([System.Drawing.ColorTranslator]::FromHtml('#F5F7FB'))
        $collarBrush = New-Object System.Drawing.SolidBrush([System.Drawing.ColorTranslator]::FromHtml('#C9D3E0'))
        $tipBrush = New-Object System.Drawing.SolidBrush([System.Drawing.ColorTranslator]::FromHtml('#4C8DFF'))
        $barrelPath = New-RoundedRectPath -50 -11 70 22 6
        $collarPath = New-RoundedRectPath 18 -17 14 34 4
        $bulb = New-Object System.Drawing.RectangleF([single]28, [single]-20, [single]48, [single]40)
        $tip = New-Object System.Drawing.Drawing2D.GraphicsPath
        $tip.AddPolygon([System.Drawing.PointF[]]@(
                (New-Object System.Drawing.PointF([single]-86, [single]0)),
                (New-Object System.Drawing.PointF([single]-48, [single]-11)),
                (New-Object System.Drawing.PointF([single]-48, [single]11))
            ))
        try {
            $state = $g.Save()
            try {
                $g.TranslateTransform([single]132, [single]126)
                $g.RotateTransform([single]-45)

                $g.FillPath($bodyBrush, $barrelPath)
                $g.DrawPath($outlinePen, $barrelPath)
                $g.FillEllipse($bodyBrush, $bulb)
                $g.DrawEllipse($outlinePen, $bulb)
                $g.FillPath($collarBrush, $collarPath)
                $g.DrawPath($outlinePen, $collarPath)
                $g.FillPath($tipBrush, $tip)
                $g.DrawPath($outlinePen, $tip)
            } finally {
                $g.Restore($state)
            }
        } finally {
            $tip.Dispose()
            $collarPath.Dispose()
            $barrelPath.Dispose()
            $tipBrush.Dispose()
            $collarBrush.Dispose()
            $bodyBrush.Dispose()
            $outlinePen.Dispose()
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

$pngPath = Join-Path $OutDir 'mrpicker.png'
$icoPath = Join-Path $OutDir 'mrpicker.ico'

$sizes = @(16, 32, 48, 256)
$frames = @()
foreach ($size in $sizes) {
    $bmp = New-IconBitmap -Size $size
    try {
        if ($size -eq 256) {
            Save-Png -Bitmap $bmp -Path $pngPath
        }
        $ms = New-Object System.IO.MemoryStream
        try {
            $bmp.Save($ms, [System.Drawing.Imaging.ImageFormat]::Png)
            $frames += , @($size, $ms.ToArray())
        } finally {
            $ms.Dispose()
        }
    } finally {
        $bmp.Dispose()
    }
}

# Multi-size ICO with PNG-compressed frames (supported by Windows Vista+).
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

Write-Host "PNG: $pngPath"
Write-Host "ICO: $icoPath"

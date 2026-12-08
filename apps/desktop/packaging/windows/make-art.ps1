# Makes the installer's artwork from apps/desktop/icon.png, so no derived image is committed:
#
#   nport.ico                     one PNG per size, for the installer, the shortcuts and Apps & features
#   wizard.bmp, wizard-2x.bmp     the tall panel on the first and last pages (164×314 at 100%)
#   header.bmp, header-2x.bmp     the corner of every other page (55×55 at 100%)
#
# The panel is the DMG's palette (background.swift): NPort's near-black easing into a grey-green.
#
#   make-art.ps1 <icon.png> <out-dir>
param([string]$Png, [string]$Out)
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Drawing
New-Item -ItemType Directory -Force $Out | Out-Null
$source = [System.Drawing.Image]::FromFile((Resolve-Path $Png))

function New-Canvas([int]$w, [int]$h) {
    $bitmap = New-Object System.Drawing.Bitmap $w, $h, ([System.Drawing.Imaging.PixelFormat]::Format24bppRgb)
    $g = [System.Drawing.Graphics]::FromImage($bitmap)
    $g.InterpolationMode = [System.Drawing.Drawing2D.InterpolationMode]::HighQualityBicubic
    $g.PixelOffsetMode = [System.Drawing.Drawing2D.PixelOffsetMode]::HighQuality
    $g.SmoothingMode = [System.Drawing.Drawing2D.SmoothingMode]::AntiAlias
    return $bitmap, $g
}

# The icon, as a PNG per size.
$sizes = 16, 24, 32, 48, 64, 128, 256
$images = foreach ($size in $sizes) {
    $bitmap = New-Object System.Drawing.Bitmap $size, $size
    $g = [System.Drawing.Graphics]::FromImage($bitmap)
    $g.InterpolationMode = [System.Drawing.Drawing2D.InterpolationMode]::HighQualityBicubic
    $g.PixelOffsetMode = [System.Drawing.Drawing2D.PixelOffsetMode]::HighQuality
    $g.DrawImage($source, 0, 0, $size, $size)
    $g.Dispose()
    $stream = New-Object System.IO.MemoryStream
    $bitmap.Save($stream, [System.Drawing.Imaging.ImageFormat]::Png)
    $bitmap.Dispose()
    , $stream.ToArray()
}
$ico = New-Object System.IO.BinaryWriter ([System.IO.File]::Create((Join-Path $Out 'nport.ico')))
$ico.Write([UInt16]0); $ico.Write([UInt16]1); $ico.Write([UInt16]$sizes.Count)
$offset = 6 + 16 * $sizes.Count
for ($i = 0; $i -lt $sizes.Count; $i++) {
    $dim = if ($sizes[$i] -ge 256) { 0 } else { $sizes[$i] }  # 0 means 256 in an ICONDIRENTRY
    $ico.Write([byte]$dim); $ico.Write([byte]$dim); $ico.Write([byte]0); $ico.Write([byte]0)
    $ico.Write([UInt16]1); $ico.Write([UInt16]32)
    $ico.Write([UInt32]$images[$i].Length); $ico.Write([UInt32]$offset)
    $offset += $images[$i].Length
}
foreach ($image in $images) { $ico.Write($image) }
$ico.Close()

# The tall panel: the gradient, a soft green glow, the icon, the name.
foreach ($scale in 1, 2) {
    $w = 164 * $scale; $h = 314 * $scale
    $bitmap, $g = New-Canvas $w $h
    $blend = New-Object System.Drawing.Drawing2D.ColorBlend 4
    $blend.Colors = @(
        [System.Drawing.ColorTranslator]::FromHtml('#14181a'),
        [System.Drawing.ColorTranslator]::FromHtml('#4a5750'),
        [System.Drawing.ColorTranslator]::FromHtml('#6b7a70'),
        [System.Drawing.ColorTranslator]::FromHtml('#5e6c63'))
    $blend.Positions = @(0.0, 0.35, 0.7, 1.0)
    $rect = New-Object System.Drawing.Rectangle 0, 0, $w, $h
    $brush = New-Object System.Drawing.Drawing2D.LinearGradientBrush $rect, ([System.Drawing.Color]::Black), ([System.Drawing.Color]::Black), 90.0
    $brush.InterpolationColors = $blend
    $g.FillRectangle($brush, $rect)

    $icon = 96 * $scale
    $cx = $w / 2; $cy = $h * 0.42
    $glowPath = New-Object System.Drawing.Drawing2D.GraphicsPath
    $glowPath.AddEllipse($cx - $icon, $cy - $icon, 2 * $icon, 2 * $icon)
    $glow = New-Object System.Drawing.Drawing2D.PathGradientBrush $glowPath
    $glow.CenterColor = [System.Drawing.Color]::FromArgb(80, 0x30, 0xd1, 0x58)
    $glow.SurroundColors = @([System.Drawing.Color]::FromArgb(0, 0x30, 0xd1, 0x58))
    $g.FillPath($glow, $glowPath)
    $g.DrawImage($source, [int]($cx - $icon / 2), [int]($cy - $icon / 2), $icon, $icon)

    $font = New-Object System.Drawing.Font 'Segoe UI Semibold', (15 * $scale), ([System.Drawing.FontStyle]::Regular), ([System.Drawing.GraphicsUnit]::Pixel)
    $format = New-Object System.Drawing.StringFormat
    $format.Alignment = [System.Drawing.StringAlignment]::Center
    $g.TextRenderingHint = [System.Drawing.Text.TextRenderingHint]::AntiAliasGridFit
    $g.DrawString('NPort', $font, [System.Drawing.Brushes]::White, [single]$cx, [single]($cy + $icon / 2 + 14 * $scale), $format)
    $g.Dispose()
    $name = if ($scale -eq 1) { 'wizard.bmp' } else { 'wizard-2x.bmp' }
    $bitmap.Save((Join-Path $Out $name), [System.Drawing.Imaging.ImageFormat]::Bmp)
    $bitmap.Dispose()
}

# The corner of the other pages: the icon on the page's white.
foreach ($scale in 1, 2) {
    $side = 55 * $scale
    $bitmap, $g = New-Canvas $side $side
    $g.Clear([System.Drawing.Color]::White)
    $inset = 3 * $scale
    $g.DrawImage($source, $inset, $inset, $side - 2 * $inset, $side - 2 * $inset)
    $g.Dispose()
    $name = if ($scale -eq 1) { 'header.bmp' } else { 'header-2x.bmp' }
    $bitmap.Save((Join-Path $Out $name), [System.Drawing.Imaging.ImageFormat]::Bmp)
    $bitmap.Dispose()
}
$source.Dispose()
Get-ChildItem $Out | ForEach-Object { "$($_.Name) $($_.Length) bytes" }

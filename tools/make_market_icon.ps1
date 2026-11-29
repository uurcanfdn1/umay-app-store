# Convert the selected flat Umay Market artwork into Windows icon assets.
# Keep the original source image untouched so the transformation can be rerun.
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Drawing

$root = (Resolve-Path (Join-Path $PSScriptRoot '..')).Path
$sourcePath = Join-Path $root 'assets\umay-market-generated-icon.png'
$pngPath = Join-Path $root 'assets\umay-market-icon.png'
$icoPath = Join-Path $root 'assets\umay-market.ico'

# Remove the solid black area outside the rounded-square icon. The boundary is
# feathered slightly when resized for crisp small Windows taskbar icons.
$source = [System.Drawing.Bitmap]::new($sourcePath)
try {
    $clean = [System.Drawing.Bitmap]::new($source.Width, $source.Height, [System.Drawing.Imaging.PixelFormat]::Format32bppArgb)
    try {
        # Pixel transformation is compiled C# for efficient processing.
        Add-Type -ReferencedAssemblies @('System.Drawing') -TypeDefinition @'
using System;
using System.Drawing;
public static class MarketIconMask {
    public static void RemoveBackground(Bitmap original, Bitmap destination) {
        for (int y = 0; y < original.Height; y++) {
            for (int x = 0; x < original.Width; x++) {
                Color c = original.GetPixel(x, y);
                // The drawing uses black only as the background; dark teal
                // attachment holes have green/blue values well above 30.
                int brightness = Math.Max(c.R, Math.Max(c.G, c.B));
                if (brightness <= 12) {
                    destination.SetPixel(x, y, Color.Transparent);
                } else if (brightness < 125) {
                    int alpha = Math.Min(255, (brightness - 12) * 255 / 113);
                    if (alpha < 5) {
                        destination.SetPixel(x, y, Color.Transparent);
                    } else {
                        int red = Math.Min(255, c.R * 255 / alpha);
                        int green = Math.Min(255, c.G * 255 / alpha);
                        int blue = Math.Min(255, c.B * 255 / alpha);
                        destination.SetPixel(x, y, Color.FromArgb(alpha, red, green, blue));
                    }
                } else {
                    destination.SetPixel(x, y, Color.FromArgb(255, c.R, c.G, c.B));
                }
            }
        }
    }
}
'@
        [MarketIconMask]::RemoveBackground($source, $clean)
        $sizes = @(16, 24, 32, 48, 64, 256)
        $frames = @()
        foreach ($size in $sizes) {
            $bitmap = [System.Drawing.Bitmap]::new($size, $size, [System.Drawing.Imaging.PixelFormat]::Format32bppArgb)
            try {
                $graphics = [System.Drawing.Graphics]::FromImage($bitmap)
                try {
                    $graphics.Clear([System.Drawing.Color]::Transparent)
                    $graphics.CompositingMode = [System.Drawing.Drawing2D.CompositingMode]::SourceOver
                    $graphics.CompositingQuality = [System.Drawing.Drawing2D.CompositingQuality]::HighQuality
                    $graphics.InterpolationMode = [System.Drawing.Drawing2D.InterpolationMode]::HighQualityBicubic
                    $graphics.SmoothingMode = [System.Drawing.Drawing2D.SmoothingMode]::HighQuality
                    $graphics.DrawImage($clean, 0, 0, $size, $size)
                } finally { $graphics.Dispose() }
                if ($size -eq 256) {
                    $bitmap.Save($pngPath, [System.Drawing.Imaging.ImageFormat]::Png)
                }
                $stream = [System.IO.MemoryStream]::new()
                try {
                    $bitmap.Save($stream, [System.Drawing.Imaging.ImageFormat]::Png)
                    $frames += , $stream.ToArray()
                } finally { $stream.Dispose() }
            } finally { $bitmap.Dispose() }
        }
        $output = [System.IO.File]::Create($icoPath)
        try {
            $writer = [System.IO.BinaryWriter]::new($output)
            $writer.Write([uint16]0)
            $writer.Write([uint16]1)
            $writer.Write([uint16]$sizes.Length)
            $offset = 6 + 16 * $sizes.Length
            for ($i = 0; $i -lt $sizes.Length; $i++) {
                $writer.Write([byte]($sizes[$i] % 256))
                $writer.Write([byte]($sizes[$i] % 256))
                $writer.Write([byte]0)
                $writer.Write([byte]0)
                $writer.Write([uint16]1)
                $writer.Write([uint16]32)
                $writer.Write([uint32]$frames[$i].Length)
                $writer.Write([uint32]$offset)
                $offset += $frames[$i].Length
            }
            foreach ($frame in $frames) { $writer.Write([byte[]]$frame) }
        } finally { $output.Dispose() }
        Write-Output "Created $pngPath and $icoPath"
    } finally { $clean.Dispose() }
} finally { $source.Dispose() }

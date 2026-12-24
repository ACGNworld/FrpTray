# This Source Code Form is subject to the terms of the Mozilla Public
# License, v. 2.0. If a copy of the MPL was not distributed with this
# file, You can obtain one at https://mozilla.org/MPL/2.0/.

$ErrorActionPreference='Stop'
Add-Type -AssemblyName System.Drawing
$sizes=16,20,24,32,40,48,64,128,256
$stream=[IO.MemoryStream]::new()
$w=[IO.BinaryWriter]::new($stream)
$w.Write([uint16]0)
$w.Write([uint16]1)
$w.Write([uint16]$sizes.Count)
$offset=6+16*$sizes.Count
$navy=[Drawing.SolidBrush]::new([Drawing.ColorTranslator]::FromHtml('#10213D'))
$cyan=[Drawing.SolidBrush]::new([Drawing.ColorTranslator]::FromHtml('#36F0E2'))
$orange=[Drawing.SolidBrush]::new([Drawing.ColorTranslator]::FromHtml('#FFAA38'))
foreach($size in $sizes){
    $bmp=[Drawing.Bitmap]::new($size,$size)
    $g=[Drawing.Graphics]::FromImage($bmp)
    $g.SmoothingMode='AntiAlias'
    $g.PixelOffsetMode='Half'
    $g.ScaleTransform($size/16,$size/16)
    $path=[Drawing.Drawing2D.GraphicsPath]::new()
    $path.AddArc(0,0,8,8,180,90)
    $path.AddArc(8,0,8,8,270,90)
    $path.AddArc(8,8,8,8,0,90)
    $path.AddArc(0,8,8,8,90,90)
    $path.CloseFigure()
    $g.FillPath($navy,$path)
    $pen=[Drawing.Pen]::new($cyan,$(if($size -le 20){2.0}else{1.75}))
    $pen.LineJoin='Round'
    $g.DrawLines($pen,[Drawing.Point[]]@([Drawing.Point]::new(4,11),[Drawing.Point]::new(8,11),[Drawing.Point]::new(8,5),[Drawing.Point]::new(12,5)))
    $g.FillEllipse($cyan,1.5,8.5,5.0,5.0)
    $g.FillEllipse($navy,3,10,2,2)
    $g.FillEllipse($orange,9.5,2.5,5.0,5.0)
    $png=[IO.MemoryStream]::new()
    $bmp.Save($png,[Drawing.Imaging.ImageFormat]::Png)
    if($size -eq 128){[IO.File]::WriteAllBytes("$PSScriptRoot/tray-icon.png",$png.ToArray())}
    $w.Write([byte]($size%256)); $w.Write([byte]($size%256))
    $w.Write([uint16]0); $w.Write([uint16]1); $w.Write([uint16]32)
    $w.Write([uint32]$png.Length); $w.Write([uint32]$offset)
    $next=$stream.Position
    $stream.Position=$offset
    $w.Write($png.ToArray())
    $offset+=$png.Length
    $stream.Position=$next
    $png.Dispose(); $pen.Dispose(); $path.Dispose(); $g.Dispose(); $bmp.Dispose()
}
[IO.File]::WriteAllBytes("$PSScriptRoot/FrpTray.ico",$stream.ToArray())
$w.Dispose(); $navy.Dispose(); $orange.Dispose(); $cyan.Dispose()

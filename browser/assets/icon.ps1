# Exporta el símbolo de Truel en los tamaños que usa el shell de Windows.
Add-Type -AssemblyName System.Drawing
$sizes=16,24,32,48,64,128,256
$f=[IO.BinaryWriter]::new([IO.File]::Create("$PSScriptRoot\truel.ico"))
$f.Write([uint16]0)
$f.Write([uint16]1)
$f.Write([uint16]$sizes.Count)
$start=6+16*$sizes.Count
$images=@()
foreach($s in $sizes) {
    $bmp=[Drawing.Bitmap]::new($s,$s)
    $g=[Drawing.Graphics]::FromImage($bmp)
    $g.SmoothingMode='AntiAlias'
    $g.ScaleTransform($s/40,$s/40)
    $path=[Drawing.Drawing2D.GraphicsPath]::new()
    $path.AddArc(0,0,19,19,180,90)
    $path.AddArc(21,0,19,19,270,90)
    $path.AddArc(21,21,19,19,0,90)
    $path.AddArc(0,21,19,19,90,90)
    $path.CloseFigure()
    $g.FillPath([Drawing.SolidBrush]::new([Drawing.Color]::FromArgb(17,52,43)),$path)
    $pen=[Drawing.Pen]::new([Drawing.Color]::FromArgb(194,239,204),3.4)
    $pen.StartCap='Round'
    $pen.EndCap='Round'
    $g.DrawLine($pen,20,34,20,6)
    foreach($i in 0..2){$dx=7+3*$i; $y=6+6*$i
        $g.DrawLine($pen,20,$y,(20-$dx),($y+$dx))
        $g.DrawLine($pen,20,$y,(20+$dx),($y+$dx))}
    $m=[IO.MemoryStream]::new()
    $bmp.Save($m,[Drawing.Imaging.ImageFormat]::Png)
    $f.Write([byte]($s%256))
    $f.Write([byte]($s%256))
    $f.Write([uint16]0)
    $f.Write([uint16]1)
    $f.Write([uint16]32)
    $f.Write([int]$m.Length)
    $f.Write([int]$start)
    $start+=$m.Length
    $images+=,$m.ToArray()
    $g.Dispose()
    $bmp.Dispose()
    $m.Dispose()
}
foreach($bytes in $images){$f.Write([byte[]]$bytes)}
$f.Close()

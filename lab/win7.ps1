# Diffs the caption on screen against the Windows 7 reference. Run `cargo run -p lab -- --win7` first.
# Prints the mean difference (0-255) over the caption buttons and over the title; writes ref\win7_buttons.png and
# ref\win7_title.png: the reference on top, ours below, zoomed.
Add-Type -AssemblyName System.Drawing
$ref = [System.Drawing.Bitmap]::FromFile("$PSScriptRoot\ref\win7.png")
function Compare-Region($name, $x, $y, $w, $h, $zoom) {
    $r = New-Object System.Drawing.Rectangle $x, $y, $w, $h
    $shot = New-Object System.Drawing.Bitmap $w, $h
    [System.Drawing.Graphics]::FromImage($shot).CopyFromScreen($x, $y, 0, 0, $r.Size)
    $want = $ref.Clone($r, $ref.PixelFormat)
    $sum = 0
    for ($j = 0; $j -lt $h; $j++) { for ($i = 0; $i -lt $w; $i++) {
        $a = $want.GetPixel($i, $j); $b = $shot.GetPixel($i, $j)
        $sum += [math]::Abs($a.R - $b.R) + [math]::Abs($a.G - $b.G) + [math]::Abs($a.B - $b.B) } }
    "{0,-8} mean |diff| {1:N1}" -f $name, ($sum / ($w * $h * 3))
    $out = New-Object System.Drawing.Bitmap ($w * $zoom), ($h * $zoom * 2)
    $g = [System.Drawing.Graphics]::FromImage($out); $g.InterpolationMode = 'NearestNeighbor'; $g.PixelOffsetMode = 'Half'
    $g.DrawImage($want, 0, 0, $w * $zoom, $h * $zoom); $g.DrawImage($shot, 0, $h * $zoom, $w * $zoom, $h * $zoom)
    $out.Save("$PSScriptRoot\ref\win7_$name.png"); $shot.Save("$PSScriptRoot\ref\win7_${name}_ours.png")
}
Compare-Region "buttons" 795 391 130 26 6   # the group with its outer light line
Compare-Region "title" 138 392 152 33 4     # "Untitled - Notepad" and its glow

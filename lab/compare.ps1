# Diffs the glass on screen against Figma's render. Run `cargo run -p lab -- --compare` first.
# Writes ref\compare.png: Figma's glass on top, ours below, at 3x; prints the mean difference per channel (0-255).
Add-Type -AssemblyName System.Drawing
$ref = [System.Drawing.Bitmap]::FromFile("$PSScriptRoot\ref\figma.png")
$r = New-Object System.Drawing.Rectangle 350, 440, 401, 154   # the glass (370, 460, 361 x 114) and a 20 px margin
$shot = New-Object System.Drawing.Bitmap $r.Width, $r.Height
[System.Drawing.Graphics]::FromImage($shot).CopyFromScreen($r.X, $r.Y, 0, 0, $r.Size)
$fig = $ref.Clone($r, $ref.PixelFormat)
$sum = @(0, 0, 0); $n = 0
for ($y = 20; $y -lt 134; $y++) { for ($x = 20; $x -lt 381; $x++) {
    $a = $fig.GetPixel($x, $y); $b = $shot.GetPixel($x, $y)
    $sum[0] += [math]::Abs($a.R - $b.R); $sum[1] += [math]::Abs($a.G - $b.G); $sum[2] += [math]::Abs($a.B - $b.B); $n++ } }
"mean |diff| inside the glass  R {0:N1}  G {1:N1}  B {2:N1}" -f ($sum[0] / $n), ($sum[1] / $n), ($sum[2] / $n)
$out = New-Object System.Drawing.Bitmap ($r.Width * 3), ($r.Height * 6)
$g = [System.Drawing.Graphics]::FromImage($out); $g.InterpolationMode = 'NearestNeighbor'; $g.PixelOffsetMode = 'Half'
$g.DrawImage($fig, 0, 0, $r.Width * 3, $r.Height * 3); $g.DrawImage($shot, 0, $r.Height * 3, $r.Width * 3, $r.Height * 3)
$out.Save("$PSScriptRoot\ref\compare.png")

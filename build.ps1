$ErrorActionPreference = 'Stop'
Set-Location $PSScriptRoot
$priorFlags=$env:CARGO_ENCODED_RUSTFLAGS
try {
$paths=@($PSScriptRoot,$env:CARGO_HOME,$env:USERPROFILE) | Where-Object { $_ }
$flags=@($paths | ForEach-Object {"--remap-path-prefix=$_=/build"})
if($priorFlags){$flags=@($priorFlags)+$flags}
$env:CARGO_ENCODED_RUSTFLAGS=$flags -join [char]31
cargo build --release --locked --example LepestokOverlay
if ($LASTEXITCODE) {throw 'Overlay build failed'}
cargo build --release --locked
if ($LASTEXITCODE) {throw 'Cargo build failed'}
} finally { $env:CARGO_ENCODED_RUSTFLAGS=$priorFlags }
Add-Type -AssemblyName System.Drawing
Add-Type -TypeDefinition @"
using System;
using System.Runtime.InteropServices;
public class ResIcon {
 [DllImport("kernel32.dll",CharSet=CharSet.Unicode,SetLastError=true)] public static extern IntPtr BeginUpdateResource(string path,bool clear);
 [DllImport("kernel32.dll",CharSet=CharSet.Unicode,SetLastError=true)] public static extern bool UpdateResource(IntPtr file,IntPtr type,IntPtr name,ushort lang,byte[] buf,uint len);
 [DllImport("kernel32.dll",CharSet=CharSet.Unicode,SetLastError=true)] public static extern bool EndUpdateResource(IntPtr file,bool discard);
}
"@
$bmp=[Drawing.Bitmap]::new(64,64)
$g=[Drawing.Graphics]::FromImage($bmp)
$g.SmoothingMode='AntiAlias'
$g.FillRectangle([Drawing.Brushes]::MidnightBlue,3,3,58,58)
$g.FillPolygon([Drawing.Brushes]::Khaki,[Drawing.Point[]]@([Drawing.Point]::new(9,9),[Drawing.Point]::new(55,9),[Drawing.Point]::new(55,39),[Drawing.Point]::new(39,55),[Drawing.Point]::new(9,55)))
$g.FillPolygon([Drawing.Brushes]::Orange,[Drawing.Point[]]@([Drawing.Point]::new(39,39),[Drawing.Point]::new(55,39),[Drawing.Point]::new(39,55)))
$g.FillRectangle([Drawing.Brushes]::MidnightBlue,17,20,30,4)
$g.FillRectangle([Drawing.Brushes]::MidnightBlue,17,30,21,4)
$g.Dispose()
$mem=[IO.MemoryStream]::new()
$bmp.Save($mem,[Drawing.Imaging.ImageFormat]::Png)
$bmp.Dispose()
$png=$mem.ToArray()
[IO.File]::WriteAllBytes("$PSScriptRoot\target\Logo.png",$png)
& .\target\release\pack.exe
if ($LASTEXITCODE) {throw 'MSIX build failed'}
[byte[]]$head=@(0,0,1,0,1,0,64,64,0,0,1,0,32,0)+[BitConverter]::GetBytes([int]$png.Length)
[byte[]]$group=$head+@(1,0)
[IO.File]::WriteAllBytes("$PSScriptRoot\app.ico",[byte[]]($head+@(22,0,0,0)+$png))
Copy-Item target/release/Lepestok.exe target/Lepestok.exe -Force
Copy-Item target/release/LepestokMenu.dll target/LepestokMenu.dll -Force
foreach ($binary in 'Lepestok.exe','LepestokMenu.dll'){
$file=[ResIcon]::BeginUpdateResource("$PSScriptRoot\target\$binary",$false)
if($binary -eq 'Lepestok.exe'){
 $manifest=[Text.Encoding]::UTF8.GetBytes('<assembly xmlns="urn:schemas-microsoft-com:asm.v1" manifestVersion="1.0"><compatibility xmlns="urn:schemas-microsoft-com:compatibility.v1"><application><supportedOS Id="{8e0f7a12-bfb3-4fe8-b9a5-48fd50a15a9a}"/><supportedOS Id="{4a2f28e3-53b9-4441-ba9c-d69d4a4a6e38}"/></application></compatibility></assembly>')
 if (![ResIcon]::UpdateResource($file,24,1,0,$manifest,$manifest.Length)){throw 'Manifest error'}
}
if (![ResIcon]::UpdateResource($file,3,1,0,$png,$png.Length) -or ![ResIcon]::UpdateResource($file,14,1,0,$group,$group.Length) -or ![ResIcon]::EndUpdateResource($file,$false)) {throw 'Icon error'}
}
Copy-Item target/release/examples/LepestokOverlay.dll target/LepestokOverlay.dll -Force
$badge=[Drawing.Bitmap]::new(64,64)
$paint=[Drawing.Graphics]::FromImage($badge)
$paint.SmoothingMode='AntiAlias'
$edge=[Drawing.SolidBrush]::new([Drawing.Color]::FromArgb(45,50,50))
$paper=[Drawing.SolidBrush]::new([Drawing.Color]::FromArgb(255,236,153))
$paint.FillPolygon($edge,[Drawing.Point[]]@([Drawing.Point]::new(0,32),[Drawing.Point]::new(32,32),[Drawing.Point]::new(32,55),[Drawing.Point]::new(23,64),[Drawing.Point]::new(0,64)))
$paint.FillPolygon($paper,[Drawing.Point[]]@([Drawing.Point]::new(2,34),[Drawing.Point]::new(30,34),[Drawing.Point]::new(30,54),[Drawing.Point]::new(22,62),[Drawing.Point]::new(2,62)))
$paint.FillRectangle($edge,6,40,20,3)
$paint.FillRectangle($edge,6,47,14,3)
$paint.FillPolygon($edge,[Drawing.Point[]]@([Drawing.Point]::new(22,54),[Drawing.Point]::new(31,54),[Drawing.Point]::new(22,63)))
$paint.Dispose();$edge.Dispose();$paper.Dispose()
$mem=[IO.MemoryStream]::new()
$badge.Save($mem,[Drawing.Imaging.ImageFormat]::Png)
$badge.Dispose()
$png=$mem.ToArray()
[byte[]]$group=@(0,0,1,0,1,0,64,64,0,0,1,0,32,0)+[BitConverter]::GetBytes([int]$png.Length)+@(1,0)
$file=[ResIcon]::BeginUpdateResource("$PSScriptRoot\target\LepestokOverlay.dll",$false)
if (![ResIcon]::UpdateResource($file,3,1,0,$png,$png.Length) -or ![ResIcon]::UpdateResource($file,14,1,0,$group,$group.Length) -or ![ResIcon]::EndUpdateResource($file,$false)) {throw 'Overlay icon error'}
& "$env:WINDIR\Microsoft.NET\Framework64\v4.0.30319\csc.exe" /nologo /codepage:65001 /target:winexe /platform:x64 /win32icon:app.ico /resource:target/Lepestok.exe,app /resource:target/LepestokMenu.dll,menu /resource:target/Menu.msix,package /resource:target/LepestokOverlay.dll,overlay /out:Lepestok-Setup-2.1.3.exe /reference:System.Web.Extensions.dll Setup.cs Tour.cs Overlay.cs Theme.cs Updates.cs
if ($LASTEXITCODE) {throw 'Setup build failed'}



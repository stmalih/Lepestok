$ErrorActionPreference='Stop'
$file = Get-Item $args[0]
$stream = [IO.File]::OpenRead($file.FullName)
try {
    $pe = [System.Reflection.PortableExecutable.PEReader]::new($stream)
    $meta = [System.Reflection.Metadata.PEReaderExtensions]::GetMetadataReader($pe)
    $section = $pe.GetSectionData($pe.PEHeaders.CorHeader.ResourcesDirectory.RelativeVirtualAddress)
    $files = @{app='Lepestok.exe';menu='LepestokMenu.dll';overlay='LepestokOverlay.dll';package='Menu.msix'}
    foreach ($handle in $meta.ManifestResources) {
        $res=$meta.GetManifestResource($handle)
        $name=$meta.GetString($res.Name)
        if ($files.ContainsKey($name)) {
            $reader=$section.GetReader()
            $reader.Offset=$res.Offset
            $len=$reader.ReadInt32()
            $bytes=$reader.ReadBytes($len)
            $hash=[Convert]::ToHexString([Security.Cryptography.SHA256]::HashData($bytes))
            if ($hash -ne (Get-FileHash ("target/"+$files[$name])).Hash) {throw "Mismatch: $name"}
            $files.Remove($name)
            Write-Output "$name OK"
        }
    }
    if ($files.Count -ne 0) {throw "Missing resource"}
} finally { $stream.Dispose() }

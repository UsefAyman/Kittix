param([Parameter(Mandatory)][string]$Destination)
$ErrorActionPreference='Stop'
$notice = [Text.StringBuilder]::new()
[void]$notice.AppendLine("Kittix | Windows dependency notices`nVLC, FFmpeg and FFprobe are separate installations and are not redistributed here.`nhttps://www.videolan.org/legal.html`nhttps://ffmpeg.org/legal.html`n`nRust standard library credits are in COPYRIGHT-library.html. The following license texts cover Cargo dependencies, including build tools.")
$packages = foreach($file in 'Cargo.toml','installer/Cargo.toml'){
    $metadata = cargo metadata --locked --offline --format-version 1 --filter-platform x86_64-pc-windows-msvc --manifest-path $file | ConvertFrom-Json
    if($LASTEXITCODE){throw "Metadata failed for $file"}
    $metadata.packages | Where-Object source
}
foreach($pkg in ($packages | Sort-Object id -Unique)){
    [void]$notice.AppendLine("`n--- $($pkg.name) $($pkg.version) | $($pkg.license) ---")
    $files = Get-ChildItem -LiteralPath (Split-Path $pkg.manifest_path) -File -Recurse | Where-Object Name -Match '^(LICENSE|COPYING|NOTICE|COPYRIGHT|UNLICENSE)'
    if(!$files){throw "Review missing notices for $($pkg.name)"}
    foreach($f in $files){[void]$notice.AppendLine($f.Name);[void]$notice.AppendLine([IO.File]::ReadAllText($f.FullName))}
}
$docs=Join-Path (rustc --print sysroot) 'share/doc/rust'
foreach($license in 'MIT','Apache-2.0') { [void]$notice.AppendLine([IO.File]::ReadAllText("$docs/licenses/$license.txt")) }
[IO.File]::WriteAllText("$Destination/THIRD-PARTY.txt",$notice.ToString())
Copy-Item -LiteralPath "$docs/COPYRIGHT-library.html" -Destination $Destination

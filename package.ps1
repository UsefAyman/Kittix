param(
    [string]$Vlc = 'C:\Program Files\VideoLAN\VLC',
    [string]$Ffmpeg = ((Get-Item (Get-Command ffmpeg.exe).Source).Target | Select-Object -First 1)
)
$ErrorActionPreference='Stop'
if(!$Ffmpeg){$Ffmpeg=(Get-Command ffmpeg.exe).Source}
Set-Location -LiteralPath $PSScriptRoot
cargo build --release --locked --offline
if($LASTEXITCODE){throw 'Player build failed'}
$version=(Get-Content Cargo.toml | Select-String '^version = "([^"]+)"').Matches[0].Groups[1].Value
$base=Join-Path $PSScriptRoot 'target\distribution'
$stage=Join-Path $base ([Guid]::NewGuid().ToString())
$release=Join-Path $PSScriptRoot 'release'
New-Item -ItemType Directory -Force -Path $stage,"$stage\vlc",$release | Out-Null
foreach($name in 'libvlc.dll','libvlccore.dll','COPYING.txt','AUTHORS.txt','THANKS.txt','plugins','locale'){
    Copy-Item -LiteralPath (Join-Path $Vlc $name) -Destination "$stage\vlc" -Recurse
}
# ZIP timestamp rounding invalidates the machine-specific VLC cache.
$cache=Join-Path $stage 'vlc\plugins\plugins.dat'
if(Test-Path -LiteralPath $cache){Remove-Item -LiteralPath $cache}
Copy-Item -LiteralPath $Ffmpeg -Destination "$stage\ffmpeg.exe"
Copy-Item -LiteralPath (Join-Path (Split-Path $Ffmpeg) 'ffprobe.exe') -Destination "$stage\ffprobe.exe"
$folder=Split-Path (Split-Path $Ffmpeg)
Copy-Item "$folder\LICENSE" "$stage\FFmpeg-LICENSE.txt"
Copy-Item "$folder\README.txt" "$stage\FFmpeg-README.txt"
Copy-Item target\release\kittix.exe "$stage\Kittix.exe"
$ico=(Get-ChildItem target\release\build -Filter Video.ico -Recurse | Sort-Object LastWriteTime -Descending | Select-Object -First 1).DirectoryName
foreach($name in 'Kittix.ico','Audio.ico','Video.ico'){ Copy-Item -LiteralPath (Join-Path $ico $name) -Destination $stage }
Copy-Item README.md,GUIDE.md,menu.png,settings.png,welcome.png,setup.png,SHOTS.md,preview.png,shelf.png,editor.png,themes.png,more-themes.png,collection.png,kittix-clips.png,RELEASE.md -Destination $stage
$manifest="$stage.txt"
$items=Get-ChildItem -LiteralPath $stage -File -Recurse|ForEach-Object {$_.FullName.Substring($stage.Length+1)}
[IO.File]::WriteAllLines($manifest,[string[]]$items)
$env:KITTIX_MANIFEST=$manifest
try{
    cargo build --manifest-path installer/Cargo.toml --release --locked --offline
    if($LASTEXITCODE){throw 'Setup build failed'}
}finally{Remove-Item Env:KITTIX_MANIFEST}

Add-Type -AssemblyName System.IO.Compression.FileSystem
$archive=Join-Path $release "Kittix-$version-portable.zip"
$setup=Join-Path $release "Kittix-$version-Setup.exe"
$zip="$stage.zip"
[IO.Compression.ZipFile]::CreateFromDirectory($stage,$zip,[IO.Compression.CompressionLevel]::Fastest,$false)
$destination=[IO.File]::Create("$stage.exe")
try{
    foreach($component in @("$PSScriptRoot\installer\target\release\kittix-setup.exe",$zip)){
        $stream=[IO.File]::OpenRead($component)
        try{$stream.CopyTo($destination)}finally{$stream.Dispose()}
    }
}finally{$destination.Dispose()}
$verify="$stage-check"
$process=Start-Process -FilePath "$stage.exe" -ArgumentList "--extract-only `"$verify`"" -WindowStyle Hidden -PassThru -Wait
if($process.ExitCode){throw 'Setup extraction failed'}
if((Get-FileHash -LiteralPath installer\target\release\kittix-setup.exe).Hash -ne (Get-FileHash -LiteralPath "$verify\Uninstall.exe").Hash){throw 'Uninstaller mismatch'}
foreach($file in $items){
    if((Get-FileHash -LiteralPath "$stage\$file").Hash -ne (Get-FileHash -LiteralPath "$verify\$file").Hash){throw "Mismatch in $file"}
}
Copy-Item -LiteralPath $zip -Destination $archive -Force
Copy-Item -LiteralPath "$stage.exe" -Destination $setup -Force
Get-FileHash -LiteralPath $archive,$setup | ForEach-Object {"$($_.Hash)  $(Split-Path $_.Path -Leaf)"} | Set-Content "$release\SHA256SUMS.txt" -Encoding ascii
Write-Output "Validated folder $verify"
Get-ChildItem $release | Select-Object Name,Length

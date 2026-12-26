$ErrorActionPreference='Stop'

Set-Location -LiteralPath $PSScriptRoot
cargo build --release --locked --offline
if($LASTEXITCODE){throw 'Player build failed'}
$version=(Get-Content Cargo.toml | Select-String '^version = "([^"]+)"').Matches[0].Groups[1].Value
$base=Join-Path $PSScriptRoot 'target\distribution'
$stage=Join-Path $base ([Guid]::NewGuid().ToString())
$release=Join-Path $PSScriptRoot 'release'
New-Item -ItemType Directory -Force -Path $stage,$release | Out-Null
& "$PSScriptRoot/notices.ps1" -Destination $stage
Copy-Item target\release\kittix.exe "$stage\Kittix.exe"
$ico=(Get-ChildItem target\release\build -Filter Video.ico -Recurse | Sort-Object LastWriteTime -Descending | Select-Object -First 1).DirectoryName
foreach($name in 'Kittix.ico','Audio.ico','Video.ico'){ Copy-Item -LiteralPath (Join-Path $ico $name) -Destination $stage }
Copy-Item components/manifest.json "$stage/components.json"
if(Test-Path installer/components.png){
    New-Item -ItemType Directory -Force -Path "$stage\installer" | Out-Null
    Copy-Item installer/components.png,installer/welcome.png "$stage\installer"
}
Copy-Item README.md,GUIDE.md,updates.png,news.png,addons.png,menu.png,settings.png,welcome.png,setup.png,SHOTS.md,preview.png,shelf.png,editor.png,themes.png,more-themes.png,collection.png,kittix-clips.png,RELEASE.md -Destination $stage
$unexpected=Get-ChildItem $stage -File -Recurse | Where-Object { $_.Extension -in '.dll','.exe' -and $_.FullName -ne "$stage\Kittix.exe" }
if($unexpected){throw 'Unexpected runtime in lean package'}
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
[IO.Compression.ZipFile]::CreateFromDirectory($stage,$zip,[IO.Compression.CompressionLevel]::Optimal,$false)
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

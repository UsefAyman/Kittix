@echo off
setlocal EnableExtensions DisableDelayedExpansion
cd /d "%~dp0" || exit /b 1
set "GH_HOST=github.com"
set "GH_PROMPT_DISABLED=1"
set "REPO=usefayman/Kittix"
set "URL=https://github.com/%REPO%.git"
set "TAG=v0.7.5"
set "SETUP=release\Kittix-0.7.5-Setup.exe"
set "ZIP=release\Kittix-0.7.5-portable.zip"
set "SUMS=release\SHA256SUMS.txt"
if /i not "%~1"=="--publish" if /i not "%~1"=="--check" (
 echo Use publish.cmd --check or publish.cmd --publish
 exit /b 1
)
powershell.exe -NoProfile -Command "$ErrorActionPreference='Stop'; $urls=@(git remote get-url --push --all origin); if($urls.Count -ne 1 -or $urls[0] -cne $env:URL -or (git remote get-url origin) -cne $env:URL){throw 'Unexpected GitHub remote'}; if((git rev-parse HEAD) -ne (git rev-list -1 $env:TAG)){throw 'Release tag mismatch'}; if((git branch --show-current) -ne 'main' -or (git status --porcelain)){throw 'Expected a clean main branch'}; $s=Get-Content -LiteralPath $env:SUMS; if($s.Count -ne 2){throw 'Unexpected checksums'}; foreach($path in $env:SETUP,$env:ZIP){$file=Get-Item -LiteralPath $path; if($s -notcontains ((Get-FileHash -LiteralPath $path).Hash+'  '+$file.Name)){throw 'Checksum mismatch'}}" || exit /b 1
echo Verified local release and %URL%.
if /i "%~1"=="--check" exit /b 0
set "LOGIN="
for /f "delims=" %%A in ('gh api user --jq .login') do set "LOGIN=%%A"
if /i not "%LOGIN%"=="usefayman" (
 echo Cannot verify usefayman. Check GitHub connectivity and gh auth status.
 exit /b 1
)
gh repo view %REPO% --json nameWithOwner || gh repo create %REPO% --public --description "Pixel-art media player and clip editor for Windows" || exit /b 1
gh repo view %REPO% --json visibility --jq .visibility | findstr /x PUBLIC >nul || exit /b 1
git -c credential.helper= -c "credential.helper=!gh auth git-credential" push -u origin main || exit /b 1
git -c credential.helper= -c "credential.helper=!gh auth git-credential" push origin refs/tags/%TAG% || exit /b 1
gh release create %TAG% --draft "%SETUP%" "%ZIP%" "%SUMS%" --repo %REPO% --verify-tag --title "Kittix 0.7.5 for Windows x64" --notes "Kittix for Windows. Choose Setup for per-user installation or extract the entire portable ZIP. Playback requires VLC 3. Media Tools are optional. All themes are included. These binaries are unsigned. Check SHA256SUMS.txt before running." || exit /b 1
gh release view %TAG% --repo %REPO% --json url,assets --jq "{url:.url,files:[.assets[].name]}" || exit /b 1
endlocal

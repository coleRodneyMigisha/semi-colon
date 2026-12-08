# Build semi-colon for Windows x86_64: an installer and a portable zip.
#   packaging/windows.ps1 <outdir> [version]        (the installer needs Inno Setup 6)
# Needs Visual Studio's C++ tools, CMake, git, Python and rustup. Not code-signed.
param([Parameter(Mandatory)][string]$Out, [string]$Version)
$ErrorActionPreference = "Stop"
$repo = (Resolve-Path "$PSScriptRoot/..").Path
$src = if ($env:SEMI_COLON_SRC) { $env:SEMI_COLON_SRC } else { "$repo/build/zed-src" }
$null = New-Item -ItemType Directory -Force $Out
$Out = (Resolve-Path $Out).Path
if (-not $Version) { $Version = (Get-Content "$repo/build/brand/VERSION").Trim() }

function Check { if ($LASTEXITCODE -ne 0) { throw "the last command failed ($LASTEXITCODE)" } }

if (-not (Test-Path $src)) {
    git -c core.autocrlf=false clone --depth 1 --branch v1.31.0 https://github.com/zed-industries/zed.git $src; Check
    git -C $src config core.autocrlf false; Check
}
$env:PYTHONUTF8 = "1"
python "$repo/build/brand/apply.py" $src; Check

Set-Location $src
$env:ZED_RELEASE_CHANNEL = (Get-Content crates/zed/RELEASE_CHANNEL).Trim()
$env:RELEASE_CHANNEL = $env:ZED_RELEASE_CHANNEL
$env:ZED_BUNDLE = "true"
$env:ZED_UPDATE_EXPLANATION = "Download the new version from github.com/coleRodneyMigisha/semi-colon/releases"
$env:CARGO_PROFILE_RELEASE_DEBUG = "0"
$env:CARGO_PROFILE_RELEASE_LTO = "off"
$env:CARGO_PROFILE_RELEASE_CODEGEN_UNITS = "16"
$env:CARGO_NET_GIT_FETCH_WITH_CLI = "true"
$env:CARGO_NET_RETRY = "10"
$target = if ($env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR } else { "$src/target" }

& ./script/generate-licenses.ps1
cargo build --release --package zed --bin semi-colon; Check
cargo build --release --package cli; Check

$work = Join-Path ([IO.Path]::GetTempPath()) "semi-colon-package"
Remove-Item -Recurse -Force $work -ErrorAction SilentlyContinue
$app = "$work/semi-colon"
$null = New-Item -ItemType Directory -Force "$app/x64", "$app/bin"
Copy-Item "$target/release/semi-colon.exe" $app
# the command line helper: the editor will not start without it
Copy-Item "$target/release/cli.exe" "$app/bin/semi-colon.exe"
Copy-Item "$repo/LICENSE" "$app/LICENSE.txt"
Copy-Item assets/licenses.md "$app/third-party-licenses.md" -ErrorAction SilentlyContinue

# the newer Windows terminal library, as Zed ships it
$conpty = "https://github.com/microsoft/terminal/releases/download/v1.25.1912.0/Microsoft.Windows.Console.ConPTY.1.25.260710002-preview.nupkg"
Invoke-WebRequest -Uri $conpty -OutFile "$work/conpty.zip"
Expand-Archive "$work/conpty.zip" "$work/conpty"
Copy-Item "$work/conpty/runtimes/win-x64/native/conpty.dll" $app
Copy-Item "$work/conpty/build/native/runtimes/x64/OpenConsole.exe" "$app/x64/"

$zip = "$Out/semi-colon-windows-x86_64.zip"
Compress-Archive -Path $app -DestinationPath $zip -Force
$hash = (Get-FileHash $zip -Algorithm SHA256).Hash.ToLower()
"$hash  semi-colon-windows-x86_64.zip" | Set-Content "$zip.sha256" -Encoding ascii

$iscc = "${env:ProgramFiles(x86)}/Inno Setup 6/ISCC.exe"
if (-not (Test-Path $iscc)) { choco install innosetup -y --no-progress; Check }
& $iscc "/DAppDir=$app" "/DOut=$Out" "/DVersion=$Version" "$repo/packaging/windows.iss"; Check
$setup = "$Out/semi-colon-windows-x86_64-setup.exe"
$hash = (Get-FileHash $setup -Algorithm SHA256).Hash.ToLower()
"$hash  semi-colon-windows-x86_64-setup.exe" | Set-Content "$setup.sha256" -Encoding ascii
Write-Host "built $zip and $setup"

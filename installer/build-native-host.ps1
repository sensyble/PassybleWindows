# Builds pass-native-host and passyble-mcp (the connector for AI tools) into where Tauri's
# `bundle.externalBin` expects them (Core/desktop-app/src-tauri/binaries/<name>-<target-triple>.exe).
# The installer places them next to Pass.exe, the only place the app's agent accepts them from.
#
# Also the command-line tool (passyble-cli), staged as Core/desktop-app/src-tauri/cli/passyble.exe:
# a bundle resource (tauri.bundle.conf.json) installed as <install>\bin\passyble.exe, the folder the
# installer puts on PATH and the only place the agent accepts `cli.*` requests from.
#
# Run from Core/desktop-app (tauri.bundle.conf.json runs it as beforeBuildCommand).
$ErrorActionPreference = "Stop"

$triple = $env:TAURI_ENV_TARGET_TRIPLE
if (-not $triple) {
    $triple = (rustc -vV | Select-String "^host: ").ToString().Split(" ")[1].Trim()
}

# The folder that holds the sibling repositories; the native host is in Core.
$root = Resolve-Path (Join-Path $PSScriptRoot "..\..")
$core = Join-Path $root "Core"
# Own subfolder of the target dir: the host (Core workspace) and the app (desktop-app workspace) both
# compile pass-core, and sharing one folder fails with "multiple different versions of crate serde_core".
$baseTarget = if ($env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR } else { Join-Path $core "target" }
$targetDir = Join-Path $baseTarget "core-workspace"
cargo build --release --locked -p pass-native-host -p passyble-mcp -p passyble-cli --target $triple --manifest-path (Join-Path $core "Cargo.toml") --target-dir $targetDir
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

$out = Join-Path $root "Core\desktop-app\src-tauri\binaries"
New-Item -ItemType Directory -Force -Path $out | Out-Null
foreach ($name in @("pass-native-host", "passyble-mcp")) {
    Copy-Item -Force (Join-Path $targetDir "$triple\release\$name.exe") (Join-Path $out "$name-$triple.exe")
    Write-Host "$name -> $out\$name-$triple.exe"
}

$cli = Join-Path $root "Core\desktop-app\src-tauri\cli"
New-Item -ItemType Directory -Force -Path $cli | Out-Null
Copy-Item -Force (Join-Path $targetDir "$triple\release\passyble.exe") (Join-Path $cli "passyble.exe")
Write-Host "passyble -> $cli\passyble.exe"

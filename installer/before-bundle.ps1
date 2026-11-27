# beforeBuildCommand of Core/desktop-app/src-tauri/tauri.bundle.conf.json (installer builds), run
# from Core/desktop-app:
# 1. the native host sidecar (build-native-host.ps1),
# 2. the passkey provider package files, staged into src-tauri/package (packaging/build-sparse-package.ps1),
# 3. the browser extension, staged into src-tauri/extension and src-tauri/extension-firefox.zip
#    (Core/desktop-app/scripts/stage-extension.mjs).
$ErrorActionPreference = "Stop"
& (Join-Path $PSScriptRoot "build-native-host.ps1")
if (-not $?) { exit 1 }
& (Join-Path $PSScriptRoot "packaging\build-sparse-package.ps1")
if (-not $?) { exit 1 }
& node (Join-Path $PSScriptRoot "..\..\Core\desktop-app\scripts\stage-extension.mjs")
if ($LASTEXITCODE -ne 0) { exit 1 }

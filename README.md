# Passyble for Windows

The Windows desktop app is the shared Tauri app in [`Core/desktop-app`](https://github.com/sensyble/PassybleCore/tree/main/desktop-app) (UI,
vault, sync, tray, auto-type logic, passkey provider), built for Windows. This folder holds only what
is Windows-specific. How to build, test and use the app: [Core/desktop-app/README.md](https://github.com/sensyble/PassybleCore/blob/main/desktop-app/README.md).

## Repository

Passyble for Windows: the Win32 and WinRT system code (`platform/`, crate pass-windows), the installer configuration and scripts (`installer/`), and the release steps. The desktop app itself is in PassybleCore.

This is one of the Passyble repositories (Core, Windows, macOS, Linux, iOS, Android, Extension, Firefox, Safari, Server, Website, and the private Accounts and Admin). They are cloned side by side into one folder, each under its own name, so the relative paths between them (`../Core/core`, `../../Extension`, ...) work.

Clone next to this one:

* [PassybleCore](https://github.com/sensyble/PassybleCore): the desktop app (Core/desktop-app/src-tauri, its own Cargo workspace), the native host and the installer build
* [PassybleMacOS](https://github.com/sensyble/PassybleMacOS) and [PassybleLinux](https://github.com/sensyble/PassybleLinux): path dependencies of the desktop app in Core (Cargo loads them on every target)
* [PassybleExtension](https://github.com/sensyble/PassybleExtension): staged into the installer (installer/before-bundle.ps1)

```sh
# One folder for all Passyble repositories, for example C:\src\Passyble
mkdir Passyble && cd Passyble
git clone https://github.com/sensyble/PassybleWindows.git Windows
git clone https://github.com/sensyble/PassybleCore.git Core
git clone https://github.com/sensyble/PassybleMacOS.git macOS
git clone https://github.com/sensyble/PassybleLinux.git Linux
git clone https://github.com/sensyble/PassybleExtension.git Extension
```

Test (from this repository's root):

```sh
cargo test                                   # pass-windows
# The installers (Pass.exe, NSIS setup, MSI) are built from the sibling Core repository:
cd ../Core/desktop-app/src-tauri && npx --yes @tauri-apps/cli@2.13.0 build --config tauri.bundle.conf.json
```

Releases: [docs/RELEASING.md](docs/RELEASING.md).

On Windows, run cargo at idle priority through `scripts\cargo-low.cmd` (for example `scripts\cargo-low.cmd test`); see CONTRIBUTING.md.


```
Windows/
  platform/      crate pass-windows: the Win32 and WinRT system code
  installer/     NSIS and MSI configuration and the installer build scripts
```

## platform/ (crate `pass-windows`)

Plain Rust API over Win32 and WinRT, window handles as `isize`. The app depends on it for
`cfg(windows)` only; its `src/platform/win32.rs` maps the app's platform API onto it, and the
other platforms get `stub.rs` (and macOS its own adapter onto `pass-macos`, in the macOS
repository). On other platforms the crate builds empty.

| module | what |
| --- | --- |
| `window` | foreground window, focus, show without activation, hide, the foreground lock (`force_foreground`), windows of a class (the Hello dialog) |
| `input` | `SendInput` auto-type: Unicode text, Tab, Enter, waiting for the hotkey's modifiers |
| `session` | session lock and suspend notifications (auto-lock) |
| `dialog` | a system message while Passyble has no window of its own |
| `dpapi` | CryptProtectData / CryptUnprotectData, user scope |
| `hello` | Windows Hello: availability, presence check, KeyCredentialManager keys (create, open, sign, public key, delete), the window-aware APIs of build 26100 |
| `process` | the process list (ToolHelp snapshot) |
| `clipboard` | copying secrets with the clipboard history, cloud clipboard and monitor exclusion formats |

Tests: `cmd //c "scripts\cargo-low.cmd test -p pass-windows"` (no dialogs, nothing stored: DPAPI
round trip with a throwaway value, the process list, invalid window handles).

Still in the app, because they need the app itself or are not split yet:

* Running a Windows Hello prompt (`run_prompt` in `platform/win32.rs`): keeping the dialog in front
  and cancelling it go through `hello/focus.rs`, state the app's UI shares (prompt window, unlock
  view), plus the app's log and timing marks. `pass-windows` has the operations it starts.
* Localized error texts for Windows Hello failures (`errors.hello_failed`, `errors.tpm_locked`).
* The Windows passkey provider (`src/passkey_provider/win.rs`, COM server and webauthn.dll FFI;
  `package.rs`, package registration), the registry code (native messaging host registration in
  `native_messaging.rs`, "Start with Windows" in `autostart.rs`, the `otpauth:` handler in
  `otpauth_handler.rs`, browser lookup in `setup_guide.rs`), Windows' display languages
  (`i18n.rs`), the command line wipe (`otpauth.rs`) and the log folder opener (`applog.rs`).
* Credential Manager: the app stores secrets with the cross-platform `keyring` crate (Windows
  Credential Manager here, the Keychain on macOS), so there is no Windows-only code to move.
* The tray: Tauri's tray icon API, the same on every platform.

## installer/

The bundle settings stay in `Core/desktop-app/src-tauri/tauri.conf.json` (`bundle.windows`), which
points here, and `tauri.bundle.conf.json` (installer builds) runs `before-bundle.ps1` from here.

| file | what |
| --- | --- |
| `installer-hooks.nsh` | NSIS install / uninstall hooks: install folder, move from SenPass / Pass, closing the running app, native host and AI connector, `otpauth:` handler, clean-up |
| `nsis-lang/` | the NSIS setup's texts: `Passyble.nsh` (the hooks' texts), `German.nsh`, `Hindi.nsh`, `Indonesian.nsh` |
| `passkey-cleanup.wxs` | MSI fragment: closes the running app, native host and AI connector, and removes the passkey provider on uninstall |
| `install-notice.txt` | the first page of the NSIS setup and the MSI (`bundle.licenseFile` in Core's `tauri.bundle.conf.json`): what Passyble sends over the network, what the setup changes, uninstalling, the licence. Keep it in step with the privacy policy |
| `before-bundle.ps1` | `beforeBuildCommand` of installer builds: the native host sidecar, the passkey provider package, the bundled extension |
| `build-native-host.ps1` | builds `pass-native-host` into `Core/desktop-app/src-tauri/binaries/` |
| `packaging/` | the passkey provider's sparse package: `AppxManifest.xml`, `build-sparse-package.ps1` (stages `<install>\package\`, signs `Passyble.msix`) |

Releases and signing: [docs/RELEASING.md](docs/RELEASING.md).

CI: `.github/workflows/build.yml` builds the unsigned installers from public sources on every pull request and push to `main`; `release.yml` also has them signed through SignPath. `ci/platform-stubs/` stands in for the macOS and Linux platform crates, which are not public yet.

## Licence

Copyright (C) 2026 Sensyble LLC

This program is free software: you can redistribute it and/or modify it under the terms of the GNU Affero General
Public License as published by the Free Software Foundation, either version 3 of the License, or (at your option)
any later version. This program is distributed in the hope that it will be useful, but WITHOUT ANY WARRANTY;
without even the implied warranty of MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See [LICENSE](LICENSE)
for the full text.

Third-party parts keep their own licences: [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md). Outside pull
requests are not accepted yet; issues are welcome ([CONTRIBUTING.md](CONTRIBUTING.md)). The Passyble and
Sensyble names and logos are trademarks of Sensyble LLC ([TRADEMARKS.md](TRADEMARKS.md)).

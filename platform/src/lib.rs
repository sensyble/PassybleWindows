//! `pass-windows`: the Windows system code of the Passyble desktop app (Windows/README.md).
//!
//! Plain Rust API over Win32 and WinRT, with window handles as `isize` (an `HWND` is not `Send`):
//!
//! * [`window`]: the foreground window, focusing and showing windows, the foreground lock
//! * [`input`]: `SendInput` auto-type (Unicode text, Tab, Enter)
//! * [`session`]: session lock and suspend notifications (auto-lock)
//! * [`dpapi`]: CryptProtectData / CryptUnprotectData for the current user
//! * [`hello`]: Windows Hello (UserConsentVerifier, KeyCredentialManager keys)
//! * [`process`]: the process list (ToolHelp snapshot), parents, service state
//! * [`clipboard`]: copying secrets so clipboard history and clipboard managers skip them
//! * [`notify`]: Windows notifications under the app's name
//! * [`dialog`]: a system message while Passyble has no window of its own
//! * [`user_path`]: adding and removing the command-line tool's folder in the user's PATH
//!
//! The app (`Core/desktop-app/src-tauri/src/platform/win32.rs`) maps this onto its platform API.
//! On other platforms the crate is empty.

#[cfg(windows)]
pub mod clipboard;
#[cfg(windows)]
pub mod dialog;
#[cfg(windows)]
pub mod dpapi;
#[cfg(windows)]
pub mod hello;
#[cfg(windows)]
pub mod input;
#[cfg(windows)]
pub mod notify;
#[cfg(windows)]
pub mod process;
#[cfg(windows)]
pub mod session;
#[cfg(windows)]
pub mod user_path;
#[cfg(windows)]
pub mod window;

#[cfg(windows)]
pub(crate) fn hwnd(raw: isize) -> windows::Win32::Foundation::HWND {
    windows::Win32::Foundation::HWND(raw as *mut std::ffi::c_void)
}

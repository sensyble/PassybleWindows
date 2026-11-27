//! Windows Hello: the presence check (UserConsentVerifier) and KeyCredentialManager keys.
//!
//! These are the operations only. Keeping the dialog in front of the right window while one runs,
//! and cancelling it, is the app's job (`platform/win32.rs`).

use windows::core::HSTRING;
use windows::Security::Credentials::UI::{
    UserConsentVerificationResult, UserConsentVerifier, UserConsentVerifierAvailability,
};
use windows::Security::Credentials::{
    KeyCredential, KeyCredentialCreationOption, KeyCredentialManager, KeyCredentialOperationResult,
    KeyCredentialRetrievalResult, KeyCredentialStatus,
};
use windows::Security::Cryptography::CryptographicBuffer;
use windows::Storage::Streams::IBuffer;
use windows::Win32::System::WinRT::IUserConsentVerifierInterop;
use windows_future::IAsyncOperation;

use crate::hwnd;

pub use window_api::WindowId;

/// Why a Windows Hello key operation didn't produce a result.
#[derive(Debug)]
pub enum KeyError {
    /// The user cancelled the Windows Hello prompt (or chose "use password").
    Cancelled,
    /// The key doesn't exist (any more): Windows Hello was reset or the key was deleted.
    NotFound,
    /// The TPM is locked out (too many wrong PINs).
    DeviceLocked,
    /// Another `KeyCredentialStatus`.
    Status(i32),
    /// A WinRT call failed.
    Os(windows::core::Error),
}

impl From<windows::core::Error> for KeyError {
    fn from(e: windows::core::Error) -> Self {
        Self::Os(e)
    }
}

fn status_result(status: KeyCredentialStatus) -> Result<(), KeyError> {
    match status {
        KeyCredentialStatus::Success => Ok(()),
        KeyCredentialStatus::UserCanceled | KeyCredentialStatus::UserPrefersPassword => {
            Err(KeyError::Cancelled)
        }
        KeyCredentialStatus::NotFound => Err(KeyError::NotFound),
        KeyCredentialStatus::SecurityDeviceLocked => Err(KeyError::DeviceLocked),
        other => Err(KeyError::Status(other.0)),
    }
}

/// Whether Windows Hello (face, fingerprint or PIN) is set up. Blocks briefly; don't call on the
/// UI thread.
pub fn available() -> bool {
    UserConsentVerifier::CheckAvailabilityAsync()
        .and_then(|op| op.join())
        .map(|a| a == UserConsentVerifierAvailability::Available)
        .unwrap_or(false)
}

/// Starts the Windows Hello presence check, owned by window `owner` (modal to it) when given.
pub fn start_verify(
    owner: Option<isize>,
    message: &str,
) -> windows::core::Result<IAsyncOperation<UserConsentVerificationResult>> {
    let message = HSTRING::from(message);
    match owner {
        Some(raw) => {
            let interop =
                windows::core::factory::<UserConsentVerifier, IUserConsentVerifierInterop>()?;
            unsafe { interop.RequestVerificationForWindowAsync(hwnd(raw), &message) }
        }
        None => UserConsentVerifier::RequestVerificationAsync(&message),
    }
}

/// Whether a finished presence check verified the user.
pub fn verified(result: UserConsentVerificationResult) -> bool {
    result == UserConsentVerificationResult::Verified
}

/// Whether Windows Hello keys can be created on this PC (Hello set up, TPM or software NGC).
pub fn key_supported() -> bool {
    KeyCredentialManager::IsSupportedAsync()
        .and_then(|op| op.join())
        .unwrap_or(false)
}

/// Opens the Windows Hello key `name` (no prompt).
pub fn open_key(name: &str) -> Result<KeyCredential, KeyError> {
    let result = KeyCredentialManager::OpenAsync(&HSTRING::from(name))?.join()?;
    status_result(result.Status()?)?;
    Ok(result.Credential()?)
}

/// Starts creating (replacing) the Windows Hello key `name`; Windows shows the Hello prompt, owned
/// by `window` where this Windows supports that.
pub fn start_create(
    window: Option<WindowId>,
    name: &str,
) -> windows::core::Result<IAsyncOperation<KeyCredentialRetrievalResult>> {
    let name = HSTRING::from(name);
    let option = KeyCredentialCreationOption::ReplaceExisting;
    match window.and_then(|w| window_api::request_create(w, &name, option)) {
        Some(op) => op,
        None => KeyCredentialManager::RequestCreateAsync(&name, option),
    }
}

/// Whether a finished [`start_create`] made the key.
pub fn created(result: &KeyCredentialRetrievalResult) -> Result<(), KeyError> {
    status_result(result.Status()?)
}

/// The bytes to sign, as a WinRT buffer for [`start_sign`].
pub fn buffer(data: &[u8]) -> windows::core::Result<IBuffer> {
    CryptographicBuffer::CreateFromByteArray(data)
}

/// Starts signing `data` with `credential` (RSA 2048, RSASSA-PKCS1-v1_5 / SHA-256); Windows shows
/// the Hello prompt first, owned by `window` where this Windows supports that.
pub fn start_sign(
    credential: &KeyCredential,
    window: Option<WindowId>,
    data: &IBuffer,
) -> windows::core::Result<IAsyncOperation<KeyCredentialOperationResult>> {
    match window.and_then(|w| window_api::request_sign(credential, w, data)) {
        Some(op) => op,
        None => credential.RequestSignAsync(data),
    }
}

/// The signature of a finished [`start_sign`].
pub fn signature(result: &KeyCredentialOperationResult) -> Result<Vec<u8>, KeyError> {
    status_result(result.Status()?)?;
    let signed = result.Result()?;
    let mut bytes = windows::core::Array::<u8>::new();
    CryptographicBuffer::CopyToByteArray(&signed, &mut bytes)?;
    Ok(bytes.to_vec())
}

/// The public key of the Windows Hello key `name` as a PKCS#1 `RSAPublicKey` (DER), without a
/// prompt. `None` if the key can't be opened or read.
pub fn key_public(name: &str) -> Option<Vec<u8>> {
    use windows::Security::Cryptography::Core::CryptographicPublicKeyBlobType;
    let credential = open_key(name).ok()?;
    let buffer = credential
        .RetrievePublicKeyWithBlobType(CryptographicPublicKeyBlobType::Pkcs1RsaPublicKey)
        .ok()?;
    let mut bytes = windows::core::Array::<u8>::new();
    CryptographicBuffer::CopyToByteArray(&buffer, &mut bytes).ok()?;
    Some(bytes.to_vec()).filter(|b| !b.is_empty())
}

/// Deletes the Windows Hello key `name` (no prompt). Missing keys are fine.
pub fn key_delete(name: &str) {
    let _ = KeyCredentialManager::DeleteAsync(&HSTRING::from(name)).and_then(|op| op.join());
}

/// The `Windows.UI.WindowId` of window `raw`, for the window-aware Hello APIs.
pub fn window_id(raw: isize) -> Option<WindowId> {
    window_api::window_id(hwnd(raw))
}

/// The window-aware Windows Hello APIs of UniversalApiContract 19 (Windows 11 24H2, build 26100):
/// `KeyCredentialManager.RequestCreateForWindowAsync` and `KeyCredential.RequestSignForWindowAsync`.
/// The `windows` crate 0.62 predates them, so they are declared here. They make the Hello dialog an
/// owned, modal window of the given window, without a taskbar button of its own.
mod window_api {
    #![allow(non_snake_case, non_camel_case_types)]

    use std::ffi::c_void;
    use std::sync::OnceLock;

    use windows::core::{s, w, Interface, HRESULT, HSTRING};
    use windows::Security::Credentials::{
        KeyCredential, KeyCredentialCreationOption, KeyCredentialManager,
        KeyCredentialOperationResult, KeyCredentialRetrievalResult,
    };
    use windows::Storage::Streams::IBuffer;
    use windows::Win32::Foundation::{E_POINTER, HWND};
    use windows::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW};
    use windows_core::{IInspectable_Vtbl, RuntimeType};
    use windows_future::IAsyncOperation;

    /// `Windows.UI.WindowId`.
    #[repr(C)]
    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
    pub struct WindowId {
        pub value: u64,
    }

    windows_core::imp::define_interface!(
        IKeyCredentialManagerCreateWithWindowStatics,
        IKeyCredentialManagerCreateWithWindowStatics_Vtbl,
        0x30b1b9c9_61ef_43e8_88ac_cc433b38d1a6
    );
    windows_core::imp::interface_hierarchy!(
        IKeyCredentialManagerCreateWithWindowStatics,
        windows_core::IUnknown,
        windows_core::IInspectable
    );
    #[repr(C)]
    pub struct IKeyCredentialManagerCreateWithWindowStatics_Vtbl {
        pub base__: IInspectable_Vtbl,
        pub RequestCreateForWindowAsync: unsafe extern "system" fn(
            *mut c_void,
            WindowId,
            *mut c_void,
            KeyCredentialCreationOption,
            *mut *mut c_void,
        ) -> HRESULT,
    }

    windows_core::imp::define_interface!(
        IKeyCredentialWithWindow,
        IKeyCredentialWithWindow_Vtbl,
        0x050deb3b_b19c_4635_9df6_5650d66c62b1
    );
    windows_core::imp::interface_hierarchy!(
        IKeyCredentialWithWindow,
        windows_core::IUnknown,
        windows_core::IInspectable
    );
    #[repr(C)]
    pub struct IKeyCredentialWithWindow_Vtbl {
        pub base__: IInspectable_Vtbl,
        pub RequestSignForWindowAsync: unsafe extern "system" fn(
            *mut c_void,
            WindowId,
            *mut c_void,
            *mut *mut c_void,
        ) -> HRESULT,
    }

    /// # Safety
    /// `out` must be null or an owned `IAsyncOperation<T>` pointer returned by the call.
    unsafe fn operation<T: RuntimeType + 'static>(
        hr: HRESULT,
        out: *mut c_void,
    ) -> windows::core::Result<IAsyncOperation<T>> {
        hr.ok()?;
        if out.is_null() {
            return Err(E_POINTER.into());
        }
        Ok(unsafe { IAsyncOperation::from_raw(out) })
    }

    type GetWindowIdFromWindow = unsafe extern "system" fn(HWND, *mut WindowId) -> HRESULT;

    /// `GetWindowIdFromWindow` (windows.ui.interop.h; exported by Windows.UI.dll, not in the
    /// import libraries), looked up once.
    pub fn window_id(window: HWND) -> Option<WindowId> {
        static FUNCTION: OnceLock<Option<GetWindowIdFromWindow>> = OnceLock::new();
        let function = (*FUNCTION.get_or_init(|| unsafe {
            let module = LoadLibraryW(w!("Windows.UI.dll")).ok()?;
            let address = GetProcAddress(module, s!("GetWindowIdFromWindow"))?;
            Some(std::mem::transmute::<
                unsafe extern "system" fn() -> isize,
                GetWindowIdFromWindow,
            >(address))
        }))?;
        let mut id = WindowId::default();
        unsafe { function(window, &mut id) }.ok().ok()?;
        (id.value != 0).then_some(id)
    }

    /// `None` when this Windows doesn't have the window-aware API.
    pub fn request_create(
        window: WindowId,
        name: &HSTRING,
        option: KeyCredentialCreationOption,
    ) -> Option<windows::core::Result<IAsyncOperation<KeyCredentialRetrievalResult>>> {
        let statics = windows::core::factory::<
            KeyCredentialManager,
            IKeyCredentialManagerCreateWithWindowStatics,
        >()
        .ok()?;
        let mut out = std::ptr::null_mut();
        Some(unsafe {
            let hr = (Interface::vtable(&statics).RequestCreateForWindowAsync)(
                Interface::as_raw(&statics),
                window,
                std::mem::transmute_copy(name),
                option,
                &mut out,
            );
            operation(hr, out)
        })
    }

    /// `None` when this Windows doesn't have the window-aware API.
    pub fn request_sign(
        credential: &KeyCredential,
        window: WindowId,
        data: &IBuffer,
    ) -> Option<windows::core::Result<IAsyncOperation<KeyCredentialOperationResult>>> {
        let with_window = credential.cast::<IKeyCredentialWithWindow>().ok()?;
        let mut out = std::ptr::null_mut();
        Some(unsafe {
            let hr = (Interface::vtable(&with_window).RequestSignForWindowAsync)(
                Interface::as_raw(&with_window),
                window,
                data.as_raw(),
                &mut out,
            );
            operation(hr, out)
        })
    }
}

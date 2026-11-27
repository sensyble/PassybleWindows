//! DPAPI (CryptProtectData, user scope): the outer layer of the Windows Hello blob and of other
//! files only this Windows user may open.

use std::ffi::c_void;

use windows::core::w;
use windows::Win32::Foundation::{LocalFree, HLOCAL};
use windows::Win32::Security::Cryptography::{
    CryptProtectData, CryptUnprotectData, CRYPTPROTECT_UI_FORBIDDEN, CRYPT_INTEGER_BLOB,
};

/// App-specific entropy: another program running as the same user must at least know this
/// constant to call CryptUnprotectData on our blob. It is not a secret (it's in the binary).
const DPAPI_ENTROPY: &[u8] = b"com.sensyble.pass/hello/v1";

fn blob(data: &[u8]) -> CRYPT_INTEGER_BLOB {
    CRYPT_INTEGER_BLOB {
        cbData: data.len() as u32,
        pbData: data.as_ptr() as *mut u8,
    }
}

unsafe fn take_blob(out: CRYPT_INTEGER_BLOB) -> Vec<u8> {
    if out.pbData.is_null() {
        return Vec::new();
    }
    unsafe {
        let bytes = std::slice::from_raw_parts(out.pbData, out.cbData as usize).to_vec();
        std::ptr::write_bytes(out.pbData, 0, out.cbData as usize);
        let _ = LocalFree(Some(HLOCAL(out.pbData as *mut c_void)));
        bytes
    }
}

/// Encrypts with the current user's DPAPI master key (CryptProtectData, user scope).
pub fn protect(data: &[u8]) -> Result<Vec<u8>, String> {
    let input = blob(data);
    let entropy = blob(DPAPI_ENTROPY);
    let mut out = CRYPT_INTEGER_BLOB::default();
    unsafe {
        CryptProtectData(
            &input,
            w!("Pass vault key"),
            Some(&entropy),
            None,
            None,
            CRYPTPROTECT_UI_FORBIDDEN,
            &mut out,
        )
        .map_err(|e| format!("CryptProtectData failed: {e}"))?;
        Ok(take_blob(out))
    }
}

/// Decrypts what [`protect`] encrypted, for the same Windows user.
pub fn unprotect(data: &[u8]) -> Result<Vec<u8>, String> {
    let input = blob(data);
    let entropy = blob(DPAPI_ENTROPY);
    let mut out = CRYPT_INTEGER_BLOB::default();
    unsafe {
        CryptUnprotectData(
            &input,
            None,
            Some(&entropy),
            None,
            None,
            CRYPTPROTECT_UI_FORBIDDEN,
            &mut out,
        )
        .map_err(|e| format!("CryptUnprotectData failed: {e}"))?;
        Ok(take_blob(out))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// No prompt (CRYPTPROTECT_UI_FORBIDDEN) and nothing stored: a throwaway value only.
    #[test]
    fn round_trip_and_tamper() {
        let sealed = protect(b"throwaway test value").unwrap();
        assert_ne!(&sealed[..], b"throwaway test value");
        assert_eq!(unprotect(&sealed).unwrap(), b"throwaway test value");
        let mut broken = sealed.clone();
        let last = broken.len() - 1;
        broken[last] ^= 1;
        assert!(unprotect(&broken).is_err());
        assert!(unprotect(b"not a DPAPI blob").is_err());
    }
}

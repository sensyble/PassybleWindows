//! The user's PATH (`HKCU\Environment`, value `Path`): adding and removing one folder, for the
//! `passyble` command-line tool's `<install>\bin` (the installer runs `Pass.exe --cli-path add`
//! and `--cli-path remove`).
//!
//! Done here rather than in NSIS, whose strings stop at 1024 or 8192 characters and have cut many
//! users' PATH short. The value is read whole with its type kept (`REG_EXPAND_SZ` stays expandable,
//! so `%USERPROFILE%\...` entries keep working), only the one entry is added or removed, every
//! other entry stays exactly as it was, and nothing is written when nothing changes or the value
//! can't be read. Running programs hear of the change through `WM_SETTINGCHANGE`; terminals opened
//! afterwards see it.

use std::path::Path;

/// One PATH entry as compared: `%VAR%` expanded by `expand`, quotes and trailing slashes gone,
/// `/` as `\`, case ignored.
fn entry_key(entry: &str, expand: &dyn Fn(&str) -> String) -> String {
    let expanded = expand(entry.trim());
    let mut key = expanded.trim().trim_matches('"').replace('/', "\\");
    while key.ends_with('\\') && key.len() > 3 {
        key.pop();
    }
    key.to_lowercase()
}

/// `value` with `dir` added at the end, or `None` when an entry already names it.
pub fn path_with(value: &str, dir: &str, expand: &dyn Fn(&str) -> String) -> Option<String> {
    let wanted = entry_key(dir, expand);
    if wanted.is_empty()
        || value
            .split(';')
            .any(|entry| entry_key(entry, expand) == wanted)
    {
        return None;
    }
    let trimmed = value.trim_end_matches(';');
    Some(if trimmed.is_empty() {
        dir.to_string()
    } else {
        format!("{trimmed};{dir}")
    })
}

/// `value` without the entries naming `dir`, or `None` when there are none. Every other entry,
/// empty ones included, stays as it was.
pub fn path_without(value: &str, dir: &str, expand: &dyn Fn(&str) -> String) -> Option<String> {
    let wanted = entry_key(dir, expand);
    if wanted.is_empty() {
        return None;
    }
    let entries: Vec<&str> = value.split(';').collect();
    let kept: Vec<&str> = entries
        .iter()
        .copied()
        .filter(|entry| entry_key(entry, expand) != wanted)
        .collect();
    (kept.len() != entries.len()).then(|| kept.join(";"))
}

/// `%NAME%` replaced by the variable's value from this process's environment (an unknown one stays
/// as written), as Windows expands `REG_EXPAND_SZ`.
pub fn expand_env(text: &str) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some(start) = rest.find('%') {
        out.push_str(&rest[..start]);
        let after = &rest[start + 1..];
        match after.find('%') {
            Some(end) if end > 0 => {
                let name = &after[..end];
                match std::env::var(name) {
                    Ok(value) => out.push_str(&value),
                    Err(_) => {
                        out.push('%');
                        out.push_str(name);
                        out.push('%');
                    }
                }
                rest = &after[end + 1..];
            }
            _ => {
                out.push('%');
                rest = after;
            }
        }
    }
    out.push_str(rest);
    out
}

/// Adds `dir` to the user's PATH. `Ok(true)` when it was added, `Ok(false)` when it was there.
pub fn add(dir: &Path) -> Result<bool, String> {
    update(dir, path_with)
}

/// Removes `dir` from the user's PATH. `Ok(true)` when it was there.
pub fn remove(dir: &Path) -> Result<bool, String> {
    update(dir, path_without)
}

/// Whether the user's or the system's PATH names `dir` (`false` when neither can be read).
pub fn contains(dir: &Path) -> bool {
    let dir = dir.to_string_lossy();
    [sys::Scope::User, sys::Scope::System].into_iter().any(|scope| {
        sys::read(scope)
            .ok()
            .flatten()
            .is_some_and(|(value, _)| path_with(&value, &dir, &expand_env).is_none())
    })
}

type Edit = fn(&str, &str, &dyn Fn(&str) -> String) -> Option<String>;

fn update(dir: &Path, edit: Edit) -> Result<bool, String> {
    let dir = dir.to_string_lossy().trim_start_matches(r"\\?\").to_string();
    let (value, expandable) = sys::read(sys::Scope::User)?.unwrap_or((String::new(), true));
    let Some(new) = edit(&value, &dir, &expand_env) else {
        return Ok(false);
    };
    sys::write(&new, expandable)?;
    sys::broadcast();
    Ok(true)
}

mod sys {
    use windows::core::w;
    use windows::Win32::Foundation::{ERROR_FILE_NOT_FOUND, ERROR_SUCCESS, LPARAM, WPARAM};
    use windows::Win32::System::Registry::{
        RegCloseKey, RegOpenKeyExW, RegQueryValueExW, RegSetValueExW, HKEY, HKEY_CURRENT_USER,
        HKEY_LOCAL_MACHINE, KEY_QUERY_VALUE, KEY_SET_VALUE, REG_EXPAND_SZ, REG_SAM_FLAGS, REG_SZ,
        REG_VALUE_TYPE,
    };
    use windows::Win32::UI::WindowsAndMessaging::{
        SendMessageTimeoutW, HWND_BROADCAST, SMTO_ABORTIFHUNG, WM_SETTINGCHANGE,
    };

    #[derive(Clone, Copy)]
    pub enum Scope {
        User,
        System,
    }

    struct Key(HKEY);

    impl Drop for Key {
        fn drop(&mut self) {
            // SAFETY: a key this module opened, closed once.
            unsafe {
                let _ = RegCloseKey(self.0);
            }
        }
    }

    fn open(scope: Scope, access: REG_SAM_FLAGS) -> Result<Key, String> {
        let (root, sub) = match scope {
            Scope::User => (HKEY_CURRENT_USER, w!("Environment")),
            Scope::System => (
                HKEY_LOCAL_MACHINE,
                w!(r"SYSTEM\CurrentControlSet\Control\Session Manager\Environment"),
            ),
        };
        let mut key = HKEY::default();
        // SAFETY: `sub` is a NUL-terminated constant; `key` receives the handle.
        let status = unsafe { RegOpenKeyExW(root, sub, None, access, &mut key) };
        if status != ERROR_SUCCESS {
            return Err(format!("can't open the environment key ({})", status.0));
        }
        Ok(Key(key))
    }

    /// The `Path` value and whether it is `REG_EXPAND_SZ`; `None` when there is none.
    pub fn read(scope: Scope) -> Result<Option<(String, bool)>, String> {
        let key = open(scope, KEY_QUERY_VALUE)?;
        // The value may grow between the two calls: try again with the new size.
        for _ in 0..4 {
            let mut kind = REG_VALUE_TYPE::default();
            let mut size = 0u32;
            // SAFETY: a size query (no data buffer) on an open key.
            let status = unsafe {
                RegQueryValueExW(key.0, w!("Path"), None, Some(&mut kind), None, Some(&mut size))
            };
            if status == ERROR_FILE_NOT_FOUND {
                return Ok(None);
            }
            if status != ERROR_SUCCESS {
                return Err(format!("can't read PATH ({})", status.0));
            }
            if kind != REG_SZ && kind != REG_EXPAND_SZ {
                return Err("PATH is not text".into());
            }
            let mut buf = vec![0u16; (size as usize).div_ceil(2) + 1];
            let mut got = (buf.len() * 2) as u32;
            // SAFETY: `buf` has `got` writable bytes.
            let status = unsafe {
                RegQueryValueExW(
                    key.0,
                    w!("Path"),
                    None,
                    Some(&mut kind),
                    Some(buf.as_mut_ptr().cast::<u8>()),
                    Some(&mut got),
                )
            };
            if status == windows::Win32::Foundation::ERROR_MORE_DATA {
                continue;
            }
            if status != ERROR_SUCCESS {
                return Err(format!("can't read PATH ({})", status.0));
            }
            let len = (got as usize / 2).min(buf.len());
            let text = &buf[..len];
            let end = text.iter().position(|&c| c == 0).unwrap_or(text.len());
            return Ok(Some((
                String::from_utf16(&text[..end]).map_err(|_| "PATH is not valid text".to_string())?,
                kind == REG_EXPAND_SZ,
            )));
        }
        Err("PATH kept changing while it was read".into())
    }

    pub fn write(value: &str, expandable: bool) -> Result<(), String> {
        let key = open(Scope::User, KEY_SET_VALUE)?;
        let wide: Vec<u16> = value.encode_utf16().chain(Some(0)).collect();
        // SAFETY: `wide` is NUL-terminated; the slice covers it whole.
        let bytes = unsafe { std::slice::from_raw_parts(wide.as_ptr().cast::<u8>(), wide.len() * 2) };
        let kind = if expandable { REG_EXPAND_SZ } else { REG_SZ };
        // SAFETY: an open key and a valid byte slice.
        let status = unsafe { RegSetValueExW(key.0, w!("Path"), None, kind, Some(bytes)) };
        if status != ERROR_SUCCESS {
            return Err(format!("can't write PATH ({})", status.0));
        }
        Ok(())
    }

    /// Tells running programs (Explorer, so new terminals) that the environment changed.
    pub fn broadcast() {
        let what = w!("Environment");
        // SAFETY: a broadcast with a NUL-terminated string that outlives the call; hung windows are
        // skipped after the timeout.
        unsafe {
            let _ = SendMessageTimeoutW(
                HWND_BROADCAST,
                WM_SETTINGCHANGE,
                WPARAM(0),
                LPARAM(what.as_ptr() as isize),
                SMTO_ABORTIFHUNG,
                5000,
                None,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn expand(text: &str) -> String {
        text.replace("%LOCALAPPDATA%", r"C:\Users\Ann\AppData\Local")
    }

    const BIN: &str = r"C:\Users\Ann\AppData\Local\Programs\Passyble\bin";

    #[test]
    fn adds_once_at_the_end() {
        assert_eq!(path_with("", BIN, &expand).as_deref(), Some(BIN));
        assert_eq!(
            path_with(r"C:\tools;%LOCALAPPDATA%\Microsoft\WindowsApps", BIN, &expand).unwrap(),
            format!(r"C:\tools;%LOCALAPPDATA%\Microsoft\WindowsApps;{BIN}")
        );
        // A trailing separator isn't doubled.
        assert_eq!(path_with(r"C:\tools;", BIN, &expand).unwrap(), format!(r"C:\tools;{BIN}"));
        // Already there, in any spelling.
        for there in [
            BIN.to_string(),
            format!(r"C:\tools;{}\", BIN.to_uppercase()),
            r"%LOCALAPPDATA%\Programs\Passyble\bin".to_string(),
            format!("\"{BIN}\";C:\\x"),
            BIN.replace('\\', "/"),
        ] {
            assert_eq!(path_with(&there, BIN, &expand), None, "{there}");
        }
    }

    #[test]
    fn removes_only_that_entry() {
        let value = format!(r"C:\tools;;%LOCALAPPDATA%\Programs\Passyble\bin;C:\other;{BIN}\");
        assert_eq!(
            path_without(&value, BIN, &expand).unwrap(),
            r"C:\tools;;C:\other"
        );
        assert_eq!(path_without(r"C:\tools;C:\other", BIN, &expand), None);
        assert_eq!(path_without(BIN, BIN, &expand).unwrap(), "");
        // A longer folder that starts the same stays.
        let similar = format!(r"{BIN}2;{BIN}\more");
        assert_eq!(path_without(&similar, BIN, &expand), None);
        assert_eq!(path_with(&similar, BIN, &expand).unwrap(), format!("{similar};{BIN}"));
        assert_eq!(path_without("x", "", &expand), None);
    }

    #[test]
    fn long_values_are_kept_whole() {
        let long: String = (0..1000).map(|n| format!(r"C:\folder{n};")).collect();
        let added = path_with(&long, BIN, &expand).unwrap();
        assert!(added.len() > 8192);
        assert!(added.starts_with(&long));
        assert_eq!(path_without(&added, BIN, &expand).unwrap(), long.trim_end_matches(';'));
    }

    #[test]
    fn expands_known_variables_only() {
        std::env::set_var("PASSYBLE_TEST_DIR", r"C:\x");
        assert_eq!(expand_env(r"%PASSYBLE_TEST_DIR%\bin"), r"C:\x\bin");
        assert_eq!(expand_env("%NOT_SET_ANYWHERE_42%;50%"), "%NOT_SET_ANYWHERE_42%;50%");
        assert_eq!(expand_env("%%"), "%%");
    }
}

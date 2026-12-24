//! A plain system message, for when Passyble has no window of its own yet (or no longer).

use windows::core::HSTRING;
use windows::Win32::UI::WindowsAndMessaging::{
    MessageBoxW, IDRETRY, IDYES, MB_ICONERROR, MB_OK, MB_RETRYCANCEL, MB_SETFOREGROUND, MB_YESNO,
    MESSAGEBOX_STYLE,
};

fn show(title: &str, text: &str, buttons: MESSAGEBOX_STYLE) -> bool {
    let style = buttons | MB_ICONERROR | MB_SETFOREGROUND;
    let answer = unsafe { MessageBoxW(None, &HSTRING::from(text), &HSTRING::from(title), style) };
    answer == IDRETRY || answer == IDYES
}

/// Shows an error with one button and waits for it.
pub fn tell(title: &str, text: &str) {
    show(title, text, MB_OK);
}

/// Shows an error with Windows' own Retry and Cancel buttons. `true`: Retry.
pub fn retry(title: &str, text: &str) -> bool {
    show(title, text, MB_RETRYCANCEL)
}

/// Asks with Windows' own Yes and No buttons. `true`: Yes.
pub fn ask(title: &str, text: &str) -> bool {
    show(title, text, MB_YESNO)
}

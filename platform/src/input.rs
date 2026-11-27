//! `SendInput` auto-type: Unicode text, Tab and Enter, only into the window it was meant for.

use std::thread;
use std::time::{Duration, Instant};

use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, INPUT_MOUSE, KEYBDINPUT,
    KEYBD_EVENT_FLAGS, KEYEVENTF_KEYUP, KEYEVENTF_UNICODE, VIRTUAL_KEY, VK_CONTROL, VK_LWIN,
    VK_MENU, VK_RETURN, VK_RWIN, VK_SHIFT, VK_TAB,
};

use crate::window::is_foreground;

/// Keys auto-type sends besides plain text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    Tab,
    Enter,
}

fn key_down(vk: VIRTUAL_KEY, scan: u16, flags: KEYBD_EVENT_FLAGS) -> INPUT {
    INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: vk,
                wScan: scan,
                dwFlags: flags,
                time: 0,
                dwExtraInfo: 0,
            },
        },
    }
}

/// `false` if Windows didn't take every event, e.g. UIPI blocking input to an elevated window.
fn send(inputs: &[INPUT]) -> bool {
    let sent = unsafe { SendInput(inputs, std::mem::size_of::<INPUT>() as i32) };
    sent as usize == inputs.len()
}

/// The hotkey is still physically held when its handler runs. Typing while Ctrl+Alt are down
/// would turn every character into a shortcut (Ctrl+Alt is AltGr), so wait for release.
pub fn wait_modifiers_released() {
    let deadline = Instant::now() + Duration::from_secs(3);
    let held = || unsafe {
        [VK_CONTROL, VK_MENU, VK_SHIFT, VK_LWIN, VK_RWIN]
            .iter()
            .any(|vk| (GetAsyncKeyState(vk.0 as i32) as u16) & 0x8000 != 0)
    };
    while held() && Instant::now() < deadline {
        thread::sleep(Duration::from_millis(20));
    }
    thread::sleep(Duration::from_millis(40));
}

/// Types text with `KEYEVENTF_UNICODE` packets: independent of the keyboard layout and able to
/// produce any character. Newlines and tabs are sent as real keys. Stops (`false`) as soon as
/// window `target` is no longer the foreground window, so the rest never lands in another window,
/// or when Windows refuses the input.
pub fn type_text(target: isize, text: &str) -> bool {
    for ch in text.chars() {
        if !is_foreground(target) {
            return false;
        }
        match ch {
            '\r' => continue,
            '\n' if !press(target, Key::Enter) => return false,
            '\t' if !press(target, Key::Tab) => return false,
            '\n' | '\t' => {}
            _ => {
                let mut units = [0u16; 2];
                let units = ch.encode_utf16(&mut units);
                let mut inputs = Vec::with_capacity(4);
                for unit in units.iter() {
                    inputs.push(key_down(VIRTUAL_KEY(0), *unit, KEYEVENTF_UNICODE));
                }
                for unit in units.iter() {
                    inputs.push(key_down(
                        VIRTUAL_KEY(0),
                        *unit,
                        KEYEVENTF_UNICODE | KEYEVENTF_KEYUP,
                    ));
                }
                if !send(&inputs) {
                    return false;
                }
                // Some apps (RDP clients, terminals, games) drop input that arrives too fast.
                thread::sleep(Duration::from_millis(4));
            }
        }
    }
    true
}

/// Presses `key` if window `target` is (still) the foreground window; `false` if not or if refused.
pub fn press(target: isize, key: Key) -> bool {
    if !is_foreground(target) {
        return false;
    }
    let vk = match key {
        Key::Tab => VK_TAB,
        Key::Enter => VK_RETURN,
    };
    let sent = send(&[
        key_down(vk, 0, KEYBD_EVENT_FLAGS(0)),
        key_down(vk, 0, KEYEVENTF_KEYUP),
    ]);
    thread::sleep(Duration::from_millis(30));
    sent
}

/// An empty mouse event: counts as input from this process, which lets it take the foreground
/// without a key press another app could react to.
pub(crate) fn nudge() {
    let input = INPUT {
        r#type: INPUT_MOUSE,
        ..Default::default()
    };
    send(&[input]);
}

/// Last resort for the foreground lock: an ALT tap makes this process the last to send input.
pub(crate) fn alt_tap() {
    send(&[
        key_down(VK_MENU, 0, KEYBD_EVENT_FLAGS(0)),
        key_down(VK_MENU, 0, KEYEVENTF_KEYUP),
    ]);
}

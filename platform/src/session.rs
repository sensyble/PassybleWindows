//! Session lock and suspend notifications, for auto-lock.

use std::sync::OnceLock;
use std::thread;

use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::RemoteDesktop::{
    WTSRegisterSessionNotification, NOTIFY_FOR_THIS_SESSION,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DispatchMessageW, GetMessageW, RegisterClassW,
    TranslateMessage, MSG, PBT_APMSUSPEND, WINDOW_EX_STYLE, WINDOW_STYLE, WM_POWERBROADCAST,
    WM_WTSSESSION_CHANGE, WNDCLASSW, WTS_SESSION_LOCK,
};

static ON_LOCK: OnceLock<Box<dyn Fn() + Send + Sync>> = OnceLock::new();

unsafe extern "system" fn session_wndproc(
    window: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    let lock = (msg == WM_WTSSESSION_CHANGE && wparam.0 as u32 == WTS_SESSION_LOCK)
        || (msg == WM_POWERBROADCAST && wparam.0 as u32 == PBT_APMSUSPEND);
    if lock {
        if let Some(on_lock) = ON_LOCK.get() {
            on_lock();
        }
    }
    unsafe { DefWindowProcW(window, msg, wparam, lparam) }
}

/// Calls `on_lock` when the Windows session locks or the machine suspends, from a hidden window on
/// its own thread. Only the first call registers a callback.
pub fn watch_lock(on_lock: Box<dyn Fn() + Send + Sync>) {
    if ON_LOCK.set(on_lock).is_err() {
        return;
    }
    let _ = thread::Builder::new()
        .name("pass-session-watch".into())
        .spawn(|| unsafe {
            let Ok(module) = GetModuleHandleW(PCWSTR::null()) else {
                return;
            };
            let class = w!("PassSessionWatcher");
            let wc = WNDCLASSW {
                lpfnWndProc: Some(session_wndproc),
                hInstance: module.into(),
                lpszClassName: class,
                ..Default::default()
            };
            if RegisterClassW(&wc) == 0 {
                return;
            }
            // A hidden top-level window (not message-only: those don't get WTS notifications).
            let Ok(window) = CreateWindowExW(
                WINDOW_EX_STYLE(0),
                class,
                w!("Pass session watcher"),
                WINDOW_STYLE(0),
                0,
                0,
                0,
                0,
                None,
                None,
                Some(module.into()),
                None,
            ) else {
                return;
            };
            let _ = WTSRegisterSessionNotification(window, NOTIFY_FOR_THIS_SESSION);
            let mut msg = MSG::default();
            // GetMessageW returns -1 on error: `as_bool()` would treat that as a message and spin.
            while GetMessageW(&mut msg, None, 0, 0).0 > 0 {
                let _ = TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        });
}

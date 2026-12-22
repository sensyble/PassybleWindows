//! Session lock and suspend notifications, for auto-lock.

use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::OnceLock;
use std::thread;

use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::RemoteDesktop::{
    WTSRegisterSessionNotification, NOTIFY_FOR_THIS_SESSION,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DispatchMessageW, GetMessageW, KillTimer, RegisterClassW,
    SetTimer, TranslateMessage, MSG, PBT_APMRESUMEAUTOMATIC, PBT_APMRESUMESUSPEND,
    PBT_APMSUSPEND, WINDOW_EX_STYLE, WINDOW_STYLE,
    WM_POWERBROADCAST, WM_TIMER, WM_WTSSESSION_CHANGE, WNDCLASSW,
    WTS_CONSOLE_CONNECT, WTS_CONSOLE_DISCONNECT, WTS_REMOTE_CONNECT, WTS_REMOTE_DISCONNECT,
    WTS_SESSION_LOCK, WTS_SESSION_UNLOCK,
};

static ON_LOCK: OnceLock<Box<dyn Fn() + Send + Sync>> = OnceLock::new();
type OnAway = Box<dyn Fn(Away, bool) + Send + Sync>;
static ON_AWAY: OnceLock<OnAway> = OnceLock::new();
static LOG: OnceLock<fn(&str)> = OnceLock::new();

/// What keeps the person away from the desktop.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Away {
    /// The lock screen.
    Locked,
    /// Another account is switched to, or the remote desktop connection ended.
    Disconnected,
    Asleep,
}

/// Calls `on_change` when the person leaves the desktop (`true`) and when they come back, before a lock's own
/// callback. It must not wait. Before [`watch_lock`], whose watcher reports it; only the first call counts.
pub fn watch_away(on_change: OnAway) {
    let _ = ON_AWAY.set(on_change);
}

/// The timer that retries a failed session notification registration.
const REGISTER_TIMER: usize = 1;
/// Time between registration attempts.
const REGISTER_RETRY_MS: u32 = 2_000;
/// Registration attempts before giving up: about a minute, enough for Terminal Services to start.
const REGISTER_ATTEMPTS: u32 = 30;

static REGISTER_FAILURES: AtomicU32 = AtomicU32::new(0);
/// Whether session lock notifications are registered.
static REGISTERED: AtomicBool = AtomicBool::new(false);

/// Sends this module's problem reports to `log` (the app's log file) instead of stderr. Only the
/// first call counts. Messages are fixed texts and Windows error messages, one line each.
pub fn set_log(log: fn(&str)) {
    let _ = LOG.set(log);
}

fn log(message: &str) {
    match LOG.get() {
        Some(log) => log(message),
        None => eprintln!("{message}"),
    }
}

/// Whether to try registering again after `failures` failed attempts.
fn retry_register(failures: u32) -> bool {
    failures < REGISTER_ATTEMPTS
}

/// Registers `window` for session lock notifications. Reports the first failure and the last one,
/// when no more retries follow. Returns whether registration is done (succeeded or gave up).
unsafe fn register(window: HWND) -> bool {
    match unsafe { WTSRegisterSessionNotification(window, NOTIFY_FOR_THIS_SESSION) } {
        Ok(()) => {
            REGISTERED.store(true, Ordering::SeqCst);
            let failures = REGISTER_FAILURES.load(Ordering::SeqCst);
            if failures > 0 {
                log(&format!(
                    "session lock watcher: registered after {} attempts",
                    failures + 1
                ));
            }
            true
        }
        Err(e) => {
            let failures = REGISTER_FAILURES.fetch_add(1, Ordering::SeqCst) + 1;
            if retry_register(failures) {
                if failures == 1 {
                    log(&format!(
                        "session lock watcher: registration failed, retrying: {}",
                        e.message()
                    ));
                }
                false
            } else {
                log(&format!(
                    "session lock watcher: registration failed {failures} times, gave up \
                     (locking Windows won't lock vaults, suspend still does): {}",
                    e.message()
                ));
                true
            }
        }
    }
}

/// What a message says about the person: what takes them away, and whether it begins (`true`) or ends.
fn away(msg: u32, event: u32) -> Option<(Away, bool)> {
    match (msg, event) {
        (WM_WTSSESSION_CHANGE, WTS_SESSION_LOCK) => Some((Away::Locked, true)),
        (WM_WTSSESSION_CHANGE, WTS_SESSION_UNLOCK) => Some((Away::Locked, false)),
        (WM_WTSSESSION_CHANGE, WTS_CONSOLE_DISCONNECT | WTS_REMOTE_DISCONNECT) => {
            Some((Away::Disconnected, true))
        }
        (WM_WTSSESSION_CHANGE, WTS_CONSOLE_CONNECT | WTS_REMOTE_CONNECT) => {
            Some((Away::Disconnected, false))
        }
        (WM_POWERBROADCAST, PBT_APMSUSPEND) => Some((Away::Asleep, true)),
        (WM_POWERBROADCAST, PBT_APMRESUMEAUTOMATIC | PBT_APMRESUMESUSPEND) => {
            Some((Away::Asleep, false))
        }
        _ => None,
    }
}

unsafe extern "system" fn session_wndproc(
    window: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if msg == WM_TIMER && wparam.0 == REGISTER_TIMER {
        if unsafe { register(window) } {
            let _ = unsafe { KillTimer(Some(window), REGISTER_TIMER) };
        }
        return LRESULT(0);
    }
    if let Some((what, gone)) = away(msg, wparam.0 as u32) {
        if let Some(on_away) = ON_AWAY.get() {
            on_away(what, gone);
        }
        // However they leave, also without locking the session first (switch user, a remote desktop that ends).
        if let Some(on_lock) = ON_LOCK.get().filter(|_| gone) {
            on_lock();
        }
    }
    unsafe { DefWindowProcW(window, msg, wparam, lparam) }
}

/// Reports that the watcher could not start: neither a session lock nor a suspend locks vaults.
fn setup_failed(what: &str) {
    log(&format!(
        "session lock watcher not started ({what}): locking Windows or suspending won't lock vaults"
    ));
}

/// Calls `on_lock` when the Windows session locks or the machine suspends, from a hidden window on
/// its own thread. Only the first call registers a callback. Failures go to the log (see
/// [`set_log`]); a failed session notification registration is retried for about a minute, as
/// Terminal Services may not be ready yet early at logon.
pub fn watch_lock(on_lock: Box<dyn Fn() + Send + Sync>) {
    if ON_LOCK.set(on_lock).is_err() {
        return;
    }
    let spawned = thread::Builder::new()
        .name("pass-session-watch".into())
        .spawn(|| unsafe {
            let module = match GetModuleHandleW(PCWSTR::null()) {
                Ok(module) => module,
                Err(e) => return setup_failed(&format!("GetModuleHandleW: {}", e.message())),
            };
            let class = w!("PassSessionWatcher");
            let wc = WNDCLASSW {
                lpfnWndProc: Some(session_wndproc),
                hInstance: module.into(),
                lpszClassName: class,
                ..Default::default()
            };
            if RegisterClassW(&wc) == 0 {
                let e = windows::core::Error::from_thread();
                return setup_failed(&format!("RegisterClassW: {}", e.message()));
            }
            // A hidden top-level window (not message-only: those don't get WTS notifications).
            let window = match CreateWindowExW(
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
            ) {
                Ok(window) => window,
                Err(e) => return setup_failed(&format!("CreateWindowExW: {}", e.message())),
            };
            if !register(window)
                && SetTimer(Some(window), REGISTER_TIMER, REGISTER_RETRY_MS, None) == 0
            {
                log("session lock watcher: no retry timer, locking Windows won't lock vaults");
            }
            let mut msg = MSG::default();
            // GetMessageW returns -1 on error: `as_bool()` would treat that as a message and spin.
            loop {
                let got = GetMessageW(&mut msg, None, 0, 0).0;
                if got <= 0 {
                    if got < 0 {
                        let e = windows::core::Error::from_thread();
                        log(&format!(
                            "session lock watcher stopped: GetMessageW: {}",
                            e.message()
                        ));
                    }
                    break;
                }
                let _ = TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        });
    if let Err(e) = spawned {
        setup_failed(&format!("thread: {e}"));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;
    use std::time::{Duration, Instant};

    static LOGGED: Mutex<Vec<String>> = Mutex::new(Vec::new());

    fn capture(message: &str) {
        LOGGED.lock().unwrap().push(message.to_string());
    }

    #[test]
    fn registration_is_retried_for_about_a_minute() {
        assert!(retry_register(1));
        assert!(retry_register(REGISTER_ATTEMPTS - 1));
        assert!(!retry_register(REGISTER_ATTEMPTS));
        let total_ms = u64::from(REGISTER_ATTEMPTS) * u64::from(REGISTER_RETRY_MS);
        assert!((30_000..=120_000).contains(&total_ms));
    }

    #[test]
    fn leaving_the_desktop_and_coming_back() {
        for (event, what) in [
            (WTS_SESSION_LOCK, (Away::Locked, true)),
            (WTS_SESSION_UNLOCK, (Away::Locked, false)),
            (WTS_CONSOLE_DISCONNECT, (Away::Disconnected, true)),
            (WTS_REMOTE_DISCONNECT, (Away::Disconnected, true)),
            (WTS_CONSOLE_CONNECT, (Away::Disconnected, false)),
            (WTS_REMOTE_CONNECT, (Away::Disconnected, false)),
        ] {
            assert_eq!(away(WM_WTSSESSION_CHANGE, event), Some(what), "{event}");
        }
        assert_eq!(away(WM_POWERBROADCAST, PBT_APMSUSPEND), Some((Away::Asleep, true)));
        for event in [PBT_APMRESUMEAUTOMATIC, PBT_APMRESUMESUSPEND] {
            assert_eq!(away(WM_POWERBROADCAST, event), Some((Away::Asleep, false)));
        }
        assert_eq!(away(WM_TIMER, WTS_SESSION_LOCK), None);
        assert_eq!(away(WM_POWERBROADCAST, 0x8013), None, "a power setting changed");
    }

    /// The watcher either registers or says why not: it never fails silently.
    #[test]
    fn the_watcher_registers_or_reports() {
        set_log(capture);
        watch_lock(Box::new(|| {}));
        let deadline = Instant::now() + Duration::from_secs(10);
        loop {
            let registered = REGISTERED.load(Ordering::SeqCst);
            let reported = !LOGGED.lock().unwrap().is_empty();
            if registered || reported {
                break;
            }
            assert!(Instant::now() < deadline, "no registration and no report");
            thread::sleep(Duration::from_millis(20));
        }
        if !REGISTERED.load(Ordering::SeqCst) {
            assert!(LOGGED.lock().unwrap()[0].starts_with("session lock watcher"));
        }
        // Only the first call starts a watcher.
        watch_lock(Box::new(|| {}));
    }
}

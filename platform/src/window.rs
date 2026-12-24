//! Top-level windows: the foreground window, focusing, showing and hiding without activation,
//! and the foreground lock.

use std::thread;
use std::time::Duration;

use windows::core::{HSTRING, PWSTR};
use windows::Win32::Foundation::{CloseHandle, HWND, LPARAM, WAIT_OBJECT_0, WPARAM};
use windows::Win32::System::Threading::{
    AttachThreadInput, GetCurrentThreadId, OpenProcess, QueryFullProcessImageNameW,
    TerminateProcess, WaitForSingleObject, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION,
    PROCESS_SYNCHRONIZE, PROCESS_TERMINATE,
};
use windows::Win32::UI::Input::KeyboardAndMouse::SetFocus;
use windows::Win32::UI::WindowsAndMessaging::{
    BringWindowToTop, EnumWindows, FindWindowW, GetAncestor, GetClassNameW, GetForegroundWindow, GetWindow,
    GetWindowTextLengthW, GetWindowTextW, GetWindowThreadProcessId, IsHungAppWindow, IsIconic,
    IsWindow, IsWindowVisible, SendMessageTimeoutW, SetForegroundWindow, SetWindowPos, ShowWindow,
    GA_ROOTOWNER, GW_OWNER, HWND_TOPMOST, SMTO_NORMAL, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE,
    SW_HIDE, SW_RESTORE, SW_SHOWNOACTIVATE, WM_NULL,
};

use crate::{hwnd, input};

/// A window of another application, as captured for auto-type.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Foreground {
    pub hwnd: isize,
    pub title: String,
    /// Executable file name, e.g. `putty.exe`.
    pub exe: String,
}

/// The window the user is working in, unless it belongs to this process.
pub fn foreground() -> Option<Foreground> {
    unsafe {
        let handle = GetForegroundWindow();
        if handle.is_invalid() {
            return None;
        }
        let mut pid = 0u32;
        GetWindowThreadProcessId(handle, Some(&mut pid));
        if pid == 0 || pid == std::process::id() {
            return None;
        }
        Some(Foreground {
            hwnd: handle.0 as isize,
            title: window_title(handle),
            exe: process_exe_name(pid).unwrap_or_default(),
        })
    }
}

/// The foreground window, whoever owns it.
pub fn foreground_handle() -> Option<isize> {
    let handle = unsafe { GetForegroundWindow() };
    (!handle.is_invalid()).then_some(handle.0 as isize)
}

fn window_title(handle: HWND) -> String {
    unsafe {
        let len = GetWindowTextLengthW(handle).max(0) as usize;
        let mut buf = vec![0u16; len + 1];
        let copied = GetWindowTextW(handle, &mut buf).max(0) as usize;
        String::from_utf16_lossy(&buf[..copied.min(buf.len())])
    }
}

/// Whether the window `raw` still exists and belongs to an executable named `exe` (HWNDs are reused
/// after a window closes) and, with `title`, still shows that title.
pub fn unchanged(raw: isize, exe: &str, title: Option<&str>) -> bool {
    unsafe {
        let handle = hwnd(raw);
        if !IsWindow(Some(handle)).as_bool() {
            return false;
        }
        let mut pid = 0u32;
        GetWindowThreadProcessId(handle, Some(&mut pid));
        if pid == 0 || process_exe_name(pid).unwrap_or_default() != exe {
            return false;
        }
        title.is_none_or(|t| window_title(handle) == t)
    }
}

/// Whether `raw` is the foreground window.
pub fn is_foreground(raw: isize) -> bool {
    unsafe { GetForegroundWindow() == hwnd(raw) }
}

/// Whether `raw` is a window (that still exists).
pub fn is_window(raw: isize) -> bool {
    unsafe { IsWindow(Some(hwnd(raw))) }.as_bool()
}

/// The executable file name of process `pid`.
pub fn process_exe_name(pid: u32) -> Option<String> {
    process_exe(pid)?
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
}

/// The full path of a process' executable file.
fn process_exe(pid: u32) -> Option<std::path::PathBuf> {
    unsafe {
        let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
        let mut buf = vec![0u16; 1024];
        let mut size = buf.len() as u32;
        let result = QueryFullProcessImageNameW(
            process,
            PROCESS_NAME_WIN32,
            PWSTR(buf.as_mut_ptr()),
            &mut size,
        );
        let _ = CloseHandle(process);
        result.ok()?;
        Some(String::from_utf16_lossy(&buf[..size as usize]).into())
    }
}

/// Brings `raw` back to the foreground and confirms it really is there, so a secret is never typed
/// into some other window. The caller must be allowed to move the foreground (it just received a
/// hotkey or owns the current foreground window).
pub fn focus(raw: isize) -> bool {
    unsafe {
        let handle = hwnd(raw);
        if !IsWindow(Some(handle)).as_bool() {
            return false;
        }
        if IsIconic(handle).as_bool() {
            let _ = ShowWindow(handle, SW_RESTORE);
        }
        for _ in 0..20 {
            if GetForegroundWindow() == handle {
                // Give the target a moment to restore its own keyboard focus.
                thread::sleep(Duration::from_millis(60));
                return GetForegroundWindow() == handle;
            }
            let _ = SetForegroundWindow(handle);
            thread::sleep(Duration::from_millis(50));
        }
        false
    }
}

/// The foreground window's root owner (or the foreground window itself) and its process ID, if it
/// is visible and isn't a window of this process.
pub fn foreground_root() -> Option<(isize, u32)> {
    let root = unsafe {
        let foreground = GetForegroundWindow();
        if foreground.is_invalid() {
            return None;
        }
        let root = GetAncestor(foreground, GA_ROOTOWNER);
        if root.is_invalid() {
            foreground
        } else {
            root
        }
    };
    if !unsafe { IsWindowVisible(root) }.as_bool() || own_window(root.0 as isize) {
        return None;
    }
    let mut pid = 0u32;
    unsafe { GetWindowThreadProcessId(root, Some(&mut pid)) };
    Some((root.0 as isize, pid))
}

/// Shows a window without taking keyboard focus from the app the user types in, topmost.
pub fn show_without_activation(raw: isize) {
    unsafe {
        let handle = hwnd(raw);
        let _ = ShowWindow(handle, SW_SHOWNOACTIVATE);
        let _ = SetWindowPos(
            handle,
            Some(HWND_TOPMOST),
            0,
            0,
            0,
            0,
            SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
        );
    }
}

/// Hides a window (`ShowWindow(SW_HIDE)`).
pub fn hide(raw: isize) {
    unsafe {
        let _ = ShowWindow(hwnd(raw), SW_HIDE);
    }
}

/// Whether `raw` is a window of this process: the owner of a Hello prompt may also be a window of
/// another app (the passkey provider gets one from Windows), which Passyble doesn't move.
pub fn own_window(raw: isize) -> bool {
    let handle = hwnd(raw);
    let mut pid = 0u32;
    unsafe {
        if !IsWindow(Some(handle)).as_bool() {
            return false;
        }
        GetWindowThreadProcessId(handle, Some(&mut pid));
    }
    pid == std::process::id()
}

/// Moves `target` (one of our windows or Windows' Hello dialog) to the foreground, also from a
/// background process that the foreground lock would refuse. Tries `SetForegroundWindow`, then
/// attached input threads, then an empty input event, and with `hard` an ALT tap. `true` once
/// `target` is the foreground window. It joins input with another thread for a moment and sleeps,
/// so never call it from a thread that runs windows (use a thread of its own).
pub fn force_foreground(target: isize, hard: bool) -> bool {
    let target = hwnd(target);
    unsafe {
        if !IsWindow(Some(target)).as_bool() {
            return false;
        }
        if GetForegroundWindow() == target {
            return true;
        }
        if IsIconic(target).as_bool() {
            let _ = ShowWindow(target, SW_RESTORE);
        }
        let in_front = || {
            thread::sleep(Duration::from_millis(20));
            GetForegroundWindow() == target
        };
        let _ = SetForegroundWindow(target);
        if in_front() {
            return true;
        }
        // Joining input with a thread that has stopped answering can stop this thread too, for good
        // (a frozen Passyble on 2026-12-21 fits that), so a hung foreground window is never joined.
        let me = GetCurrentThreadId();
        let foreground = GetForegroundWindow();
        let foreground_thread = GetWindowThreadProcessId(foreground, None);
        let attached = foreground_thread != 0
            && foreground_thread != me
            && !IsHungAppWindow(foreground).as_bool()
            && AttachThreadInput(me, foreground_thread, true).as_bool();
        let _ = BringWindowToTop(target);
        let _ = SetForegroundWindow(target);
        if GetWindowThreadProcessId(target, None) == me {
            let _ = SetFocus(Some(target));
        }
        if attached {
            let _ = AttachThreadInput(me, foreground_thread, false);
        }
        if in_front() {
            return true;
        }
        input::nudge();
        let _ = SetForegroundWindow(target);
        if in_front() {
            return true;
        }
        if hard {
            input::alt_tap();
            let _ = SetForegroundWindow(target);
            return in_front();
        }
        false
    }
}

/// A top-level window of a given class (see [`of_class`]).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ClassWindow {
    pub hwnd: isize,
    pub class: String,
    /// Executable file name of its process.
    pub exe: String,
    /// Its owner window, 0 for none.
    pub owner: isize,
    pub visible: bool,
}

/// The top-level windows whose class is `class` (for example Windows Hello's dialog).
pub fn of_class(class: &str) -> Vec<ClassWindow> {
    unsafe extern "system" fn collect(handle: HWND, out: LPARAM) -> windows_core::BOOL {
        let out = unsafe { &mut *(out.0 as *mut Vec<HWND>) };
        out.push(handle);
        true.into()
    }
    let mut all: Vec<HWND> = Vec::new();
    unsafe {
        let _ = EnumWindows(Some(collect), LPARAM(&mut all as *mut Vec<HWND> as isize));
    }
    all.into_iter()
        .filter_map(|handle| {
            let mut name = [0u16; 64];
            let len = unsafe { GetClassNameW(handle, &mut name) }.max(0) as usize;
            let name = String::from_utf16_lossy(&name[..len.min(name.len())]);
            if name != class {
                return None;
            }
            let mut pid = 0u32;
            unsafe { GetWindowThreadProcessId(handle, Some(&mut pid)) };
            Some(ClassWindow {
                hwnd: handle.0 as isize,
                class: name,
                exe: process_exe_name(pid).unwrap_or_default(),
                owner: unsafe { GetWindow(handle, GW_OWNER) }
                    .map(|o| o.0 as isize)
                    .unwrap_or(0),
                visible: unsafe { IsWindowVisible(handle) }.as_bool(),
            })
        })
        .collect()
}

/// Whether the thread of the top-level window with this class and title still answers messages, waiting up to
/// `wait` for it. `None`: there is no such window.
pub fn answers(class: &str, title: &str, wait: Duration) -> Option<bool> {
    let window = unsafe { FindWindowW(&HSTRING::from(class), &HSTRING::from(title)) }.ok()?;
    let millis = u32::try_from(wait.as_millis()).unwrap_or(u32::MAX);
    let sent = unsafe {
        SendMessageTimeoutW(window, WM_NULL, WPARAM(0), LPARAM(0), SMTO_NORMAL, millis, None)
    };
    // It may also have closed meanwhile.
    let gone = !unsafe { IsWindow(Some(window)) }.as_bool();
    if gone {
        return None;
    }
    Some(sent.0 != 0)
}

/// Ends the process of the top-level window with this class and title and waits up to `wait` for its end. Only another
/// process that runs this same executable file: any program can make a window with that name. `true`: it is gone.
pub fn end_owner(class: &str, title: &str, wait: Duration) -> bool {
    let Ok(window) = (unsafe { FindWindowW(&HSTRING::from(class), &HSTRING::from(title)) }) else {
        return true;
    };
    let mut pid = 0u32;
    unsafe { GetWindowThreadProcessId(window, Some(&mut pid)) };
    if pid == 0 || pid == std::process::id() || !same_file(process_exe(pid), process_exe(std::process::id())) {
        return false;
    }
    let millis = u32::try_from(wait.as_millis()).unwrap_or(u32::MAX);
    unsafe {
        let Ok(process) = OpenProcess(PROCESS_TERMINATE | PROCESS_SYNCHRONIZE, false, pid) else {
            return false;
        };
        let ended = TerminateProcess(process, 1).is_ok()
            && WaitForSingleObject(process, millis) == WAIT_OBJECT_0;
        let _ = CloseHandle(process);
        ended
    }
}

fn same_file(a: Option<std::path::PathBuf>, b: Option<std::path::PathBuf>) -> bool {
    match (a, b) {
        (Some(a), Some(b)) => a.to_string_lossy().to_lowercase() == b.to_string_lossy().to_lowercase(),
        _ => false,
    }
}

/// The owner window of `raw`, if it has one.
pub fn owner(raw: isize) -> Option<isize> {
    unsafe { GetWindow(hwnd(raw), GW_OWNER) }
        .ok()
        .map(|o| o.0 as isize)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_window_is_never_ours_or_unchanged() {
        assert!(!is_window(0));
        assert!(!own_window(0));
        assert!(!unchanged(0, "", None));
        assert!(!force_foreground(0, false));
    }

    /// A hidden window of the class "Static" on its own thread, which handles messages only when `pumps`.
    fn window_on_a_thread(title: &'static str, pumps: bool) -> std::sync::mpsc::Sender<()> {
        use windows::Win32::UI::WindowsAndMessaging::{
            CreateWindowExW, DispatchMessageW, PeekMessageW, MSG, PM_REMOVE, WINDOW_EX_STYLE,
            WINDOW_STYLE,
        };
        let (ready_tx, ready) = std::sync::mpsc::channel();
        let (stop, stopped) = std::sync::mpsc::channel::<()>();
        thread::spawn(move || unsafe {
            CreateWindowExW(
                WINDOW_EX_STYLE(0),
                &HSTRING::from("Static"),
                &HSTRING::from(title),
                WINDOW_STYLE(0),
                0,
                0,
                0,
                0,
                None,
                None,
                None,
                None,
            )
            .unwrap();
            ready_tx.send(()).unwrap();
            let gone = std::sync::mpsc::TryRecvError::Disconnected;
            while stopped.try_recv() != Err(gone) {
                let mut msg = MSG::default();
                while pumps && PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE).as_bool() {
                    DispatchMessageW(&msg);
                }
                thread::sleep(Duration::from_millis(5));
            }
        });
        ready.recv().unwrap();
        stop
    }

    #[test]
    fn a_window_whose_thread_hangs_does_not_answer() {
        let _pumping = window_on_a_thread("pass-test-answers", true);
        let _stuck = window_on_a_thread("pass-test-hangs", false);
        let wait = Duration::from_millis(500);
        assert_eq!(answers("Static", "pass-test-none", wait), None);
        assert_eq!(answers("Static", "pass-test-answers", Duration::from_secs(20)), Some(true));
        assert_eq!(answers("Static", "pass-test-hangs", wait), Some(false));
    }

    #[test]
    fn only_another_process_of_the_same_program_is_ended() {
        let wait = Duration::from_millis(500);
        assert!(end_owner("Static", "pass-test-end-none", wait), "nothing to end");
        // This process' own window: still here afterwards.
        let _own = window_on_a_thread("pass-test-end-own", false);
        assert!(!end_owner("Static", "pass-test-end-own", wait));

        let path = |p: &str| Some(std::path::PathBuf::from(p));
        assert!(same_file(path(r"C:\Apps\Pass.exe"), path(r"c:\apps\PASS.EXE")));
        assert!(!same_file(path(r"C:\Apps\Pass.exe"), path(r"C:\Other\Pass.exe")));
        assert!(!same_file(None, None), "a file nobody can name is never the same");
    }

    const FROZEN_COPY: &str = "pass-test-frozen-copy";

    /// Not a check of its own: [`a_frozen_copy_of_this_program_is_ended`] starts it as the copy that hangs.
    #[test]
    #[ignore = "started by a_frozen_copy_of_this_program_is_ended"]
    fn frozen_copy() {
        let _stuck = window_on_a_thread(FROZEN_COPY, false);
        thread::sleep(Duration::from_secs(60));
    }

    #[test]
    fn a_frozen_copy_of_this_program_is_ended() {
        let mut copy = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "window::tests::frozen_copy", "--ignored"])
            .stdout(std::process::Stdio::null())
            .spawn()
            .unwrap();
        let answer = (0..200).find_map(|_| {
            thread::sleep(Duration::from_millis(50));
            answers("Static", FROZEN_COPY, Duration::from_millis(300))
        });
        let ended = end_owner("Static", FROZEN_COPY, Duration::from_secs(10));
        let exited = copy.try_wait().unwrap().is_some();
        let _ = copy.kill();
        let _ = copy.wait();
        assert_eq!(answer, Some(false), "the copy hangs");
        assert!(ended && exited);
        assert_eq!(answers("Static", FROZEN_COPY, Duration::from_millis(300)), None);
    }

    #[test]
    fn this_process_has_an_exe_name() {
        let name = process_exe_name(std::process::id()).unwrap();
        assert!(name.to_ascii_lowercase().ends_with(".exe"), "{name}");
    }
}

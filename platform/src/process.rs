//! The process list (ToolHelp snapshot), a process's parent and whether a Windows service runs.

use windows::core::PCWSTR;
use windows::Win32::Foundation::CloseHandle;
use windows::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W, TH32CS_SNAPPROCESS,
};

/// Every process as `(pid, parent pid, exe name)`.
pub fn all() -> Vec<(u32, u32, String)> {
    let mut out = Vec::new();
    // SAFETY: a snapshot handle we close below; the entry is sized as the API requires.
    unsafe {
        let Ok(snap) = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) else {
            return out;
        };
        let mut entry = PROCESSENTRY32W {
            dwSize: std::mem::size_of::<PROCESSENTRY32W>() as u32,
            ..Default::default()
        };
        let mut ok = Process32FirstW(snap, &mut entry).is_ok();
        while ok {
            let len = entry
                .szExeFile
                .iter()
                .position(|&c| c == 0)
                .unwrap_or(entry.szExeFile.len());
            out.push((
                entry.th32ProcessID,
                entry.th32ParentProcessID,
                String::from_utf16_lossy(&entry.szExeFile[..len]),
            ));
            ok = Process32NextW(snap, &mut entry).is_ok();
        }
        let _ = CloseHandle(snap);
    }
    out
}

/// The parent of process `pid` as `(pid, exe name)`, if it still runs (`ssh.exe` started by
/// `git.exe`, for the SSH agent's approval prompt). A parent id that was reused by a newer
/// process can't be told apart; the name is for display only.
pub fn parent(pid: u32) -> Option<(u32, String)> {
    let list = all();
    let (_, parent, _) = list.iter().find(|(p, _, _)| *p == pid)?;
    list.iter()
        .find(|(p, _, _)| *p == *parent && *parent != 0 && *parent != pid)
        .map(|(p, _, name)| (*p, name.clone()))
}

/// Whether the Windows service `name` runs (`ssh-agent` is the "OpenSSH Authentication Agent",
/// which holds the `openssh-ssh-agent` pipe while it runs). `None` if it isn't installed or its
/// state can't be read. Only reads; never starts or stops anything.
pub fn service_running(name: &str) -> Option<bool> {
    use windows::Win32::System::Services::{
        CloseServiceHandle, OpenSCManagerW, OpenServiceW, QueryServiceStatus, SC_MANAGER_CONNECT,
        SERVICE_QUERY_STATUS, SERVICE_RUNNING, SERVICE_STATUS,
    };
    let wide: Vec<u16> = name.encode_utf16().chain(Some(0)).collect();
    // SAFETY: NUL-terminated name; both handles are closed before returning; the status is
    // written into a local of the right type.
    unsafe {
        let manager = OpenSCManagerW(PCWSTR::null(), PCWSTR::null(), SC_MANAGER_CONNECT).ok()?;
        let service = OpenServiceW(manager, PCWSTR(wide.as_ptr()), SERVICE_QUERY_STATUS);
        let result = service.ok().and_then(|service| {
            let mut status = SERVICE_STATUS::default();
            let ok = QueryServiceStatus(service, &mut status).is_ok();
            let _ = CloseServiceHandle(service);
            ok.then_some(status.dwCurrentState == SERVICE_RUNNING)
        });
        let _ = CloseServiceHandle(manager);
        result
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_list_has_this_process() {
        let me = std::process::id();
        assert!(super::all().iter().any(|(pid, _, _)| *pid == me));
    }

    #[test]
    fn this_process_has_a_parent() {
        let (pid, name) = super::parent(std::process::id()).expect("a parent");
        assert_ne!(pid, std::process::id());
        assert!(!name.is_empty());
        assert_eq!(super::parent(0), None);
    }

    #[test]
    fn service_state_is_read_only_and_missing_services_are_none() {
        assert_eq!(super::service_running("passyble-no-such-service-b2"), None);
        // The OpenSSH agent service may or may not be installed; reading it never fails hard.
        let _ = super::service_running("ssh-agent");
    }
}

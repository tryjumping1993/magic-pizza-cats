use std::ffi::{OsStr, OsString};
use std::fs;
use std::os::windows::ffi::{OsStrExt, OsStringExt};
use std::path::{Path, PathBuf};
use std::process::Command;

const CF_UNICODETEXT: u32 = 13;
const GMEM_MOVEABLE: u32 = 0x0002;

#[link(name = "user32")]
unsafe extern "system" {
    fn OpenClipboard(hwnd_new_owner: *mut core::ffi::c_void) -> i32;
    fn CloseClipboard() -> i32;
    fn EmptyClipboard() -> i32;
    fn SetClipboardData(format: u32, mem: *mut core::ffi::c_void) -> *mut core::ffi::c_void;
    fn GetClipboardData(format: u32) -> *mut core::ffi::c_void;
}

#[link(name = "kernel32")]
unsafe extern "system" {
    fn GlobalAlloc(flags: u32, bytes: usize) -> *mut core::ffi::c_void;
    fn GlobalFree(mem: *mut core::ffi::c_void) -> *mut core::ffi::c_void;
    fn GlobalLock(mem: *mut core::ffi::c_void) -> *mut core::ffi::c_void;
    fn GlobalUnlock(mem: *mut core::ffi::c_void) -> i32;
}

fn old_exe_path(current_exe: &Path) -> PathBuf {
    let mut name = current_exe.as_os_str().to_os_string();
    name.push(".old.exe");
    PathBuf::from(name)
}

/// Removes any `<current_exe>.old.exe` (and legacy `<stem>.old.exe`) left over from a previous
/// Windows self-update.
pub fn cleanup_old_exe() {
    let Ok(current_exe) = std::env::current_exe() else {
        return;
    };

    let candidates = [
        old_exe_path(&current_exe),
        current_exe.with_extension("old.exe"),
    ];
    for candidate in candidates {
        if candidate != current_exe && candidate.is_file() {
            if let Err(err) = fs::remove_file(&candidate) {
                log::warn!("Failed to remove old executable {}: {err}", candidate.display());
            }
        }
    }
}

/// Replaces the currently running Windows executable with `downloaded_exe`, launches the updated
/// executable, and exits the current process cleanly.
///
/// If copying or spawning fails, rolls back the rename so the current executable remains intact.
pub fn install_windows_update(downloaded_exe: &Path) -> Result<(), String> {
    if !downloaded_exe.is_file() {
        return Err(format!(
            "Downloaded update binary does not exist: {}",
            downloaded_exe.display()
        ));
    }

    let current_exe = std::env::current_exe()
        .map_err(|err| format!("Could not resolve current executable path: {err}"))?;
    let old_exe = old_exe_path(&current_exe);

    if old_exe.exists() {
        let _ = fs::remove_file(&old_exe);
    }

    // Windows permits renaming a running executable, freeing the path for the new binary.
    fs::rename(&current_exe, &old_exe)
        .map_err(|err| format!("Failed to move running executable aside: {err}"))?;

    if let Err(copy_err) = fs::copy(downloaded_exe, &current_exe) {
        if let Err(rollback_err) = fs::rename(&old_exe, &current_exe) {
            log::error!(
                "Failed to roll back executable rename after copy error ({copy_err}): {rollback_err}"
            );
        }
        return Err(format!("Failed to install updated executable: {copy_err}"));
    }

    if let Err(spawn_err) = Command::new(&current_exe).spawn() {
        let _ = fs::remove_file(&current_exe);
        if let Err(rollback_err) = fs::rename(&old_exe, &current_exe) {
            log::error!(
                "Failed to roll back executable rename after spawn error ({spawn_err}): {rollback_err}"
            );
        }
        return Err(format!("Failed to launch updated executable: {spawn_err}"));
    }

    let _ = fs::remove_file(downloaded_exe);
    std::process::exit(0);
}

/// Copies UTF-8 text to the Windows clipboard via Win32 `CF_UNICODETEXT`.
pub fn copy_to_clipboard(text: &str) -> bool {
    let wide: Vec<u16> = OsStr::new(text).encode_wide().chain(Some(0)).collect();
    let byte_len = wide.len() * std::mem::size_of::<u16>();

    unsafe {
        if OpenClipboard(std::ptr::null_mut()) == 0 {
            return false;
        }
        if EmptyClipboard() == 0 {
            CloseClipboard();
            return false;
        }

        let hmem = GlobalAlloc(GMEM_MOVEABLE, byte_len);
        if hmem.is_null() {
            CloseClipboard();
            return false;
        }

        let ptr = GlobalLock(hmem) as *mut u16;
        if ptr.is_null() {
            GlobalFree(hmem);
            CloseClipboard();
            return false;
        }

        std::ptr::copy_nonoverlapping(wide.as_ptr(), ptr, wide.len());
        GlobalUnlock(hmem);

        let ok = !SetClipboardData(CF_UNICODETEXT, hmem).is_null();
        if !ok {
            GlobalFree(hmem);
        }
        CloseClipboard();
        ok
    }
}

/// Reads UTF-8 text from the Windows clipboard via Win32 `CF_UNICODETEXT`.
pub fn paste_from_clipboard() -> Option<String> {
    unsafe {
        if OpenClipboard(std::ptr::null_mut()) == 0 {
            return None;
        }

        let handle = GetClipboardData(CF_UNICODETEXT);
        if handle.is_null() {
            CloseClipboard();
            return None;
        }

        let ptr = GlobalLock(handle) as *const u16;
        if ptr.is_null() {
            CloseClipboard();
            return None;
        }

        let mut len = 0usize;
        while *ptr.add(len) != 0 {
            len += 1;
        }
        let slice = std::slice::from_raw_parts(ptr, len);
        let result = OsString::from_wide(slice).to_string_lossy().into_owned();

        GlobalUnlock(handle);
        CloseClipboard();
        Some(result)
    }
}

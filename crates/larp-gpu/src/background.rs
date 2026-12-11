//! `LARP_D3D12_BACKGROUND` (since 1.3 RC4 the background work is off by
//! default; `=1` leaves the runtime's background work as it is): the D3D12
//! runtime's background processing (the driver
//! compiling shaders again on its "D3D Background Thread"s, for minutes after
//! pipelines were made or loaded, 30 to 150 ms of processor a frame in a
//! traced heavy scene) is switched off for the run with
//! `ID3D12Device6::SetBackgroundProcessingMode`. When Windows refuses that
//! call (common when Windows Developer Mode is off), a lightweight watcher
//! lowers any `D3D Background Thread`s in this process to `THREAD_PRIORITY_LOWEST`
//! so they yield immediately to render, recording, and submit threads.
//! From dsvk/bandaid (GPL-3.0-or-later), after Darner's `DARNER_D3D12_BACKGROUND`.

use std::collections::HashSet;
use std::time::Duration;

use windows::Win32::Graphics::Direct3D12::{
    D3D12_BACKGROUND_PROCESSING_MODE_DISABLE_BACKGROUND_WORK, D3D12_MEASUREMENTS_ACTION_KEEP_ALL, ID3D12Device,
    ID3D12Device6,
};
use windows::core::Interface;
use windows_sys::Win32::Foundation::{CloseHandle, INVALID_HANDLE_VALUE, LocalFree};
use windows_sys::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, TH32CS_SNAPTHREAD, THREADENTRY32, Thread32First, Thread32Next,
};
use windows_sys::Win32::System::Threading::{
    GetCurrentProcessId, GetThreadDescription, OpenThread, SetThreadPriority, THREAD_PRIORITY_LOWEST,
    THREAD_QUERY_LIMITED_INFORMATION, THREAD_SET_INFORMATION,
};

/// Called once the host device is made.
pub(crate) fn at_device(device: &ID3D12Device) {
    if larp_core::switch::on("LARP_D3D12_BACKGROUND") {
        tracing::info!("the runtime's background shader work is left as it is (LARP_D3D12_BACKGROUND=1)");
        return;
    }
    let Ok(device6) = device.cast::<ID3D12Device6>() else {
        tracing::warn!("LARP_D3D12_BACKGROUND: the device has no ID3D12Device6; lowering D3D background thread priority instead");
        spawn_priority_fallback();
        return;
    };
    // SAFETY: a plain device setting; no event or out value.
    let set = unsafe {
        device6.SetBackgroundProcessingMode(
            D3D12_BACKGROUND_PROCESSING_MODE_DISABLE_BACKGROUND_WORK,
            D3D12_MEASUREMENTS_ACTION_KEEP_ALL,
            None,
            None,
        )
    };
    tracing::info!(
        ok = set.is_ok(),
        "the runtime's background shader work is switched off, off by default (LARP_D3D12_BACKGROUND=1 turns it back on)"
    );
    if set.is_err() {
        spawn_priority_fallback();
    }
}

/// Lowers any `D3D Background Thread`s spawned by the runtime/driver to
/// `THREAD_PRIORITY_LOWEST` when `SetBackgroundProcessingMode` is refused
/// (e.g. Windows Developer Mode is off). Scans briefly during the startup
/// and early-world window, then exits.
fn spawn_priority_fallback() {
    let _ = std::thread::Builder::new().name("larp-d3d-bg-prio".into()).spawn(|| {
        let mut lowered = HashSet::<u32>::new();
        let mut logged_total = 0usize;
        // Scan every 2 s for 3 minutes to catch threads spawned as shaders load.
        for _ in 0..90 {
            let newly = lower_d3d_background_threads(&mut lowered);
            if newly > 0 {
                logged_total += newly;
                tracing::info!(
                    threads = logged_total,
                    "D3D background threads lowered to lowest priority (SetBackgroundProcessingMode unavailable)"
                );
            }
            std::thread::sleep(Duration::from_secs(2));
        }
    });
}

fn lower_d3d_background_threads(lowered: &mut HashSet<u32>) -> usize {
    // SAFETY: standard ToolHelp thread enumeration of the current process.
    let snapshot = unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPTHREAD, 0) };
    if snapshot == INVALID_HANDLE_VALUE {
        return 0;
    }
    let pid = unsafe { GetCurrentProcessId() };
    let mut entry: THREADENTRY32 = unsafe { std::mem::zeroed() };
    entry.dwSize = std::mem::size_of::<THREADENTRY32>() as u32;
    let mut count = 0usize;

    let mut more = unsafe { Thread32First(snapshot, &mut entry) } != 0;
    while more {
        if entry.th32OwnerProcessID == pid && !lowered.contains(&entry.th32ThreadID) {
            let handle = unsafe {
                OpenThread(THREAD_QUERY_LIMITED_INFORMATION | THREAD_SET_INFORMATION, 0, entry.th32ThreadID)
            };
            if !handle.is_null() {
                if is_d3d_background_thread(handle)
                    && unsafe { SetThreadPriority(handle, THREAD_PRIORITY_LOWEST) } != 0
                {
                    lowered.insert(entry.th32ThreadID);
                    count += 1;
                }
                unsafe { CloseHandle(handle) };
            }
        }
        more = unsafe { Thread32Next(snapshot, &mut entry) } != 0;
    }
    unsafe { CloseHandle(snapshot) };
    count
}

fn is_d3d_background_thread(handle: windows_sys::Win32::Foundation::HANDLE) -> bool {
    let mut text: windows_sys::core::PWSTR = std::ptr::null_mut();
    // SAFETY: valid thread handle; returned buffer is freed with LocalFree below.
    if unsafe { GetThreadDescription(handle, &mut text) } < 0 || text.is_null() {
        return false;
    }
    unsafe {
        let mut len = 0usize;
        while *text.add(len) != 0 {
            len += 1;
        }
        let slice = std::slice::from_raw_parts(text, len);
        let name = String::from_utf16_lossy(slice);
        let hit = name.starts_with("D3D Background Thread");
        LocalFree(text.cast());
        hit
    }
}

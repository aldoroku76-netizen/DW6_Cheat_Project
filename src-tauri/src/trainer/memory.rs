use std::collections::HashMap;
use std::ffi::c_void;
use std::mem::size_of;

use windows::Win32::Foundation::{CloseHandle, HANDLE, STILL_ACTIVE};
use windows::Win32::Security::{
    GetTokenInformation, TokenElevation, TOKEN_ELEVATION, TOKEN_QUERY,
};
use windows::Win32::System::Diagnostics::Debug::{
    FlushInstructionCache, ReadProcessMemory, WriteProcessMemory,
};
use windows::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, Module32FirstW, Module32NextW, Process32FirstW, Process32NextW,
    MODULEENTRY32W, PROCESSENTRY32W, TH32CS_SNAPMODULE, TH32CS_SNAPMODULE32, TH32CS_SNAPPROCESS,
};
use windows::Win32::System::Memory::{
    VirtualAllocEx, VirtualFreeEx, VirtualProtectEx, MEM_COMMIT, MEM_RELEASE, MEM_RESERVE,
    PAGE_EXECUTE_READWRITE, PAGE_PROTECTION_FLAGS,
};
use windows::Win32::System::Threading::{
    GetCurrentProcess, GetExitCodeProcess, OpenProcess, OpenProcessToken, PROCESS_QUERY_INFORMATION,
    PROCESS_VM_OPERATION, PROCESS_VM_READ, PROCESS_VM_WRITE,
};

use super::cheats::{build_cave_and_hook, find_spec, scan_aob_bytes};

pub const TARGET_PROCESS_NAME: &str = "DW6_WIN.exe";

#[derive(Debug, Clone)]
pub struct InjectionRecord {
    pub target_addr: usize,
    pub cave_addr: usize,
    pub orig_bytes: Vec<u8>,
}

struct OwnedHandle(HANDLE);

impl Drop for OwnedHandle {
    fn drop(&mut self) {
        if !self.0.is_invalid() {
            unsafe {
                let _ = CloseHandle(self.0);
            }
        }
    }
}

pub struct MemoryEngine {
    process_handle: Option<OwnedHandle>,
    pub pid: Option<u32>,
    pub base_address: Option<usize>,
    pub module_size: usize,
    pub injections: HashMap<String, InjectionRecord>,
}

impl Drop for MemoryEngine {
    fn drop(&mut self) {
        self.cleanup_all();
    }
}

impl MemoryEngine {
    pub fn new() -> Self {
        Self {
            process_handle: None,
            pid: None,
            base_address: None,
            module_size: 0,
            injections: HashMap::new(),
        }
    }

    pub fn is_connected(&self) -> bool {
        self.process_handle.is_some() && self.pid.is_some()
    }

    /// Cheap zero-memory-scan check verifying the attached process handle is still alive.
    pub fn verify_alive(&mut self) -> bool {
        let Some(handle) = &self.process_handle else {
            return false;
        };

        let mut exit_code: u32 = 0;
        let ok = unsafe { GetExitCodeProcess(handle.0, &mut exit_code) }.is_ok();
        if ok && exit_code == STILL_ACTIVE.0 as u32 {
            return true;
        }

        // Game process exited; discard stale handles and injection map without touching dead memory.
        self.process_handle = None;
        self.pid = None;
        self.base_address = None;
        self.module_size = 0;
        self.injections.clear();
        false
    }

    pub fn try_attach(&mut self) -> Result<bool, String> {
        if self.verify_alive() {
            return Ok(true);
        }

        let Some(pid) = find_process_id_by_name(TARGET_PROCESS_NAME) else {
            return Ok(false);
        };

        let (base, mod_size) = find_module_bounds(pid, TARGET_PROCESS_NAME)
            .ok_or_else(|| format!("Found {TARGET_PROCESS_NAME} (PID {pid}), waiting for module init"))?;

        let access = PROCESS_VM_OPERATION
            | PROCESS_VM_READ
            | PROCESS_VM_WRITE
            | PROCESS_QUERY_INFORMATION;
        let raw_handle = unsafe { OpenProcess(access, false, pid) }.map_err(|err| {
            format!("Access denied opening {TARGET_PROCESS_NAME} (run as Administrator): {err}")
        })?;

        self.process_handle = Some(OwnedHandle(raw_handle));
        self.pid = Some(pid);
        self.base_address = Some(base);
        self.module_size = mod_size;
        Ok(true)
    }

    pub fn toggle_cheat(&mut self, key: &str) -> Result<(bool, String), String> {
        let spec = find_spec(key).ok_or_else(|| format!("Unknown cheat key: {key}"))?;

        if !self.is_connected() {
            match self.try_attach() {
                Ok(true) => {}
                Ok(false) => {
                    return Err(format!(
                        "{TARGET_PROCESS_NAME} is not running. Start Dynasty Warriors 6 first."
                    ));
                }
                Err(err) => return Err(err),
            }
        } else if !self.verify_alive() {
            return Err(format!(
                "{TARGET_PROCESS_NAME} closed. Waiting for game restart."
            ));
        }

        if self.injections.contains_key(key) {
            self.disable_cheat(key)?;
            return Ok((false, format!("{}: OFF", spec.name)));
        }

        let handle = self
            .process_handle
            .as_ref()
            .map(|h| h.0)
            .ok_or_else(|| "Missing process handle".to_string())?;
        let base = self
            .base_address
            .ok_or_else(|| "Missing module base address".to_string())?;
        let mod_size = self.module_size;

        if mod_size == 0 || mod_size > 256 * 1024 * 1024 {
            return Err(format!("Unexpected module size ({mod_size} bytes)"));
        }

        // Read the module once on demand (no continuous background scanning)
        let mut module_bytes = vec![0u8; mod_size];
        let mut total_read = 0usize;
        const CHUNK: usize = 64 * 1024;
        while total_read < mod_size {
            let to_read = (mod_size - total_read).min(CHUNK);
            let mut bytes_read = 0usize;
            let ok = unsafe {
                ReadProcessMemory(
                    handle,
                    (base + total_read) as *const c_void,
                    module_bytes[total_read..total_read + to_read].as_mut_ptr() as *mut c_void,
                    to_read,
                    Some(&mut bytes_read),
                )
            };
            if ok.is_err() && bytes_read == 0 {
                // Zero unreadable guard pages cleanly so AOB scan continues across readable sections.
                module_bytes[total_read..total_read + to_read].fill(0);
            }
            total_read += to_read;
        }

        let rel_offset = scan_aob_bytes(&module_bytes, spec.pattern).ok_or_else(|| {
            format!(
                "AOB pattern for {} was not found in {}",
                spec.name, TARGET_PROCESS_NAME
            )
        })?;
        let target_addr = base + rel_offset;

        let mut orig_bytes = vec![0u8; spec.hook_size];
        let mut orig_read = 0usize;
        unsafe {
            ReadProcessMemory(
                handle,
                target_addr as *const c_void,
                orig_bytes.as_mut_ptr() as *mut c_void,
                spec.hook_size,
                Some(&mut orig_read),
            )
        }
        .map_err(|e| format!("Failed to read target bytes at 0x{target_addr:X}: {e}"))?;
        if orig_read != spec.hook_size {
            return Err("Incomplete read of target instruction bytes".to_string());
        }

        // Allocate code cave near the 32-bit target address space (128 bytes)
        let cave_ptr = unsafe {
            VirtualAllocEx(
                handle,
                None,
                128,
                MEM_COMMIT | MEM_RESERVE,
                PAGE_EXECUTE_READWRITE,
            )
        };
        if cave_ptr.is_null() {
            return Err("VirtualAllocEx failed to allocate code cave".to_string());
        }
        let cave_addr = cave_ptr as usize;

        let (cave_code, hook_patch) =
            match build_cave_and_hook(target_addr, cave_addr, spec.hook_size, spec.payload) {
                Ok(built) => built,
                Err(err) => {
                    unsafe {
                        let _ = VirtualFreeEx(handle, cave_ptr, 0, MEM_RELEASE);
                    }
                    return Err(err);
                }
            };

        if let Err(err) = write_protected_bytes(handle, cave_addr, &cave_code) {
            unsafe {
                let _ = VirtualFreeEx(handle, cave_ptr, 0, MEM_RELEASE);
            }
            return Err(format!("Failed writing code cave: {err}"));
        }

        if let Err(err) = write_protected_bytes(handle, target_addr, &hook_patch) {
            unsafe {
                let _ = VirtualFreeEx(handle, cave_ptr, 0, MEM_RELEASE);
            }
            return Err(format!("Failed patching hook at 0x{target_addr:X}: {err}"));
        }

        self.injections.insert(
            key.to_string(),
            InjectionRecord {
                target_addr,
                cave_addr,
                orig_bytes,
            },
        );

        Ok((true, format!("{}: ON (0x{target_addr:08X})", spec.name)))
    }

    pub fn disable_cheat(&mut self, key: &str) -> Result<(), String> {
        let Some(record) = self.injections.remove(key) else {
            return Ok(());
        };
        let Some(handle) = self.process_handle.as_ref().map(|h| h.0) else {
            return Ok(());
        };

        write_protected_bytes(handle, record.target_addr, &record.orig_bytes)
            .map_err(|e| format!("Failed restoring bytes at 0x{:X}: {e}", record.target_addr))?;

        unsafe {
            let _ = VirtualFreeEx(handle, record.cave_addr as *mut c_void, 0, MEM_RELEASE);
        }
        Ok(())
    }

    pub fn disable_all(&mut self) -> usize {
        let keys: Vec<String> = self.injections.keys().cloned().collect();
        let mut disabled = 0usize;
        for key in keys {
            if self.disable_cheat(&key).is_ok() {
                disabled += 1;
            }
        }
        disabled
    }

    pub fn cleanup_all(&mut self) {
        if self.verify_alive() {
            let _ = self.disable_all();
        } else {
            self.injections.clear();
        }
    }
}

fn write_protected_bytes(handle: HANDLE, address: usize, data: &[u8]) -> Result<(), String> {
    let mut old_protect = PAGE_PROTECTION_FLAGS(0);
    unsafe {
        VirtualProtectEx(
            handle,
            address as *const c_void,
            data.len(),
            PAGE_EXECUTE_READWRITE,
            &mut old_protect,
        )
    }
    .map_err(|e| format!("VirtualProtectEx failed: {e}"))?;

    let mut written = 0usize;
    let write_res = unsafe {
        WriteProcessMemory(
            handle,
            address as *const c_void,
            data.as_ptr() as *const c_void,
            data.len(),
            Some(&mut written),
        )
    };

    let mut unused = PAGE_PROTECTION_FLAGS(0);
    unsafe {
        let _ = VirtualProtectEx(
            handle,
            address as *const c_void,
            data.len(),
            old_protect,
            &mut unused,
        );
        let _ = FlushInstructionCache(handle, Some(address as *const c_void), data.len());
    }

    write_res.map_err(|e| format!("WriteProcessMemory failed: {e}"))?;
    if written != data.len() {
        return Err(format!("Short write: {written}/{} bytes", data.len()));
    }
    Ok(())
}

pub fn is_process_elevated() -> bool {
    let mut token = HANDLE::default();
    let ok = unsafe { OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token) }.is_ok();
    if !ok {
        return false;
    }
    let _owned = OwnedHandle(token);

    let mut elevation = TOKEN_ELEVATION::default();
    let mut ret_len = 0u32;
    let ok_info = unsafe {
        GetTokenInformation(
            token,
            TokenElevation,
            Some(&mut elevation as *mut _ as *mut c_void),
            size_of::<TOKEN_ELEVATION>() as u32,
            &mut ret_len,
        )
    }
    .is_ok();

    ok_info && elevation.TokenIsElevated != 0
}

fn utf16_cstr_to_string(buf: &[u16]) -> String {
    let len = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    String::from_utf16_lossy(&buf[..len])
}

fn find_process_id_by_name(target_name: &str) -> Option<u32> {
    let snapshot = unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) }.ok()?;
    let _owned = OwnedHandle(snapshot);

    let mut entry = PROCESSENTRY32W {
        dwSize: size_of::<PROCESSENTRY32W>() as u32,
        ..Default::default()
    };

    if unsafe { Process32FirstW(snapshot, &mut entry) }.is_err() {
        return None;
    }

    loop {
        let exe = utf16_cstr_to_string(&entry.szExeFile);
        if exe.eq_ignore_ascii_case(target_name) {
            return Some(entry.th32ProcessID);
        }
        if unsafe { Process32NextW(snapshot, &mut entry) }.is_err() {
            break;
        }
    }

    None
}

fn find_module_bounds(pid: u32, module_name: &str) -> Option<(usize, usize)> {
    // Include TH32CS_SNAPMODULE32 so 64-bit trainer inspects 32-bit WoW64 DW6_WIN.exe cleanly.
    let snapshot =
        unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPMODULE | TH32CS_SNAPMODULE32, pid) }.ok()?;
    let _owned = OwnedHandle(snapshot);

    let mut entry = MODULEENTRY32W {
        dwSize: size_of::<MODULEENTRY32W>() as u32,
        ..Default::default()
    };

    if unsafe { Module32FirstW(snapshot, &mut entry) }.is_err() {
        return None;
    }

    loop {
        let name = utf16_cstr_to_string(&entry.szModule);
        if name.eq_ignore_ascii_case(module_name) {
            return Some((entry.modBaseAddr as usize, entry.modBaseSize as usize));
        }
        if unsafe { Module32NextW(snapshot, &mut entry) }.is_err() {
            break;
        }
    }

    None
}

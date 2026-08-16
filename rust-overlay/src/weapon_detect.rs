use crate::state::WeaponClass;

#[cfg(windows)]
use winapi::{
    shared::minwindef::{DWORD, FALSE},
    um::{
        handleapi::CloseHandle,
        memoryapi::ReadProcessMemory,
        processthreadsapi::OpenProcess,
        tlhelp32::{
            CreateToolhelp32Snapshot, Module32First, Module32Next, MODULEENTRY32,
            TH32CS_SNAPMODULE, TH32CS_SNAPMODULE32,
        },
        winnt::PROCESS_VM_READ,
        winuser::{FindWindowA, GetWindowThreadProcessId},
    },
};

#[cfg(windows)]
use std::ffi::CString;

/// Finds the Rust game window and returns its PID.
#[cfg(windows)]
pub fn find_rust_pid() -> Option<DWORD> {
    unsafe {
        let class = CString::new("UnityWndClass").ok()?;
        let hwnd = FindWindowA(class.as_ptr(), std::ptr::null());
        if hwnd.is_null() {
            // Try generic fallback
            let title = CString::new("Rust").ok()?;
            let hwnd2 = FindWindowA(std::ptr::null(), title.as_ptr());
            if hwnd2.is_null() {
                return None;
            }
            let mut pid: DWORD = 0;
            GetWindowThreadProcessId(hwnd2, &mut pid);
            return if pid == 0 { None } else { Some(pid) };
        }
        let mut pid: DWORD = 0;
        GetWindowThreadProcessId(hwnd, &mut pid);
        if pid == 0 { None } else { Some(pid) }
    }
}

#[cfg(not(windows))]
pub fn find_rust_pid() -> Option<u32> {
    None
}

/// Reads a null-terminated ASCII string from process memory.
#[cfg(windows)]
unsafe fn read_string(handle: winapi::um::winnt::HANDLE, addr: usize, max_len: usize) -> Option<String> {
    let mut buf = vec![0u8; max_len];
    let mut bytes_read: usize = 0;
    let ok = ReadProcessMemory(
        handle,
        addr as *const _,
        buf.as_mut_ptr() as *mut _,
        max_len,
        &mut bytes_read,
    );
    if ok == FALSE || bytes_read == 0 {
        return None;
    }
    let end = buf.iter().position(|&b| b == 0).unwrap_or(bytes_read);
    String::from_utf8(buf[..end].to_vec()).ok()
}

/// Reads 8 bytes from process memory as a usize pointer.
#[cfg(windows)]
unsafe fn read_ptr(handle: winapi::um::winnt::HANDLE, addr: usize) -> Option<usize> {
    let mut val: usize = 0;
    let mut bytes_read: usize = 0;
    let ok = ReadProcessMemory(
        handle,
        addr as *const _,
        &mut val as *mut usize as *mut _,
        std::mem::size_of::<usize>(),
        &mut bytes_read,
    );
    if ok == FALSE || bytes_read < std::mem::size_of::<usize>() {
        None
    } else {
        Some(val)
    }
}

/// Gets the base address of GameAssembly.dll in the target process.
#[cfg(windows)]
pub fn get_module_base(pid: DWORD, module_name: &str) -> Option<usize> {
    unsafe {
        let snap = CreateToolhelp32Snapshot(TH32CS_SNAPMODULE | TH32CS_SNAPMODULE32, pid);
        if snap == winapi::um::handleapi::INVALID_HANDLE_VALUE {
            return None;
        }

        let mut entry: MODULEENTRY32 = std::mem::zeroed();
        entry.dwSize = std::mem::size_of::<MODULEENTRY32>() as DWORD;

        let target = module_name.to_lowercase();
        let mut result = None;

        if Module32First(snap, &mut entry) != FALSE {
            loop {
                let name = std::ffi::CStr::from_ptr(entry.szModule.as_ptr())
                    .to_string_lossy()
                    .to_lowercase();
                if name.contains(&target) {
                    result = Some(entry.modBaseAddr as usize);
                    break;
                }
                if Module32Next(snap, &mut entry) == FALSE {
                    break;
                }
            }
        }

        CloseHandle(snap);
        result
    }
}

/// Attempts to read the held item name via pointer chain in GameAssembly.dll.
/// Offsets are approximate for Rust build ~2024 — update as needed after patches.
///
/// Chain: GameAssembly.dll + 0x039B4E80
///        -> +0x30  (LocalPlayer singleton)
///        -> +0x570 (held entity)
///        -> +0x48  (item definition)
///        -> +0x60  (short name string)
#[cfg(windows)]
pub fn read_held_item_name(pid: DWORD) -> Option<String> {
    unsafe {
        let handle = OpenProcess(PROCESS_VM_READ, FALSE, pid);
        if handle.is_null() {
            return None;
        }

        let base = get_module_base(pid, "GameAssembly.dll")?;

        // Static pointer to LocalPlayer
        let p0 = read_ptr(handle, base + 0x039B_4E80)?;
        let p1 = read_ptr(handle, p0 + 0x30)?;   // LocalPlayer*
        let p2 = read_ptr(handle, p1 + 0x570)?;  // HeldEntity*
        let p3 = read_ptr(handle, p2 + 0x48)?;   // ItemDefinition*
        let p4 = read_ptr(handle, p3 + 0x60)?;   // String object

        // Unity il2cpp string: length at +0x10, chars at +0x14 (UTF-16LE)
        let str_ptr = read_ptr(handle, p4 + 0x14)?;
        let mut utf16_buf = vec![0u16; 64];
        let mut bytes_read: usize = 0;
        ReadProcessMemory(
            handle,
            str_ptr as *const _,
            utf16_buf.as_mut_ptr() as *mut _,
            128,
            &mut bytes_read,
        );

        CloseHandle(handle);

        let end = utf16_buf.iter().position(|&c| c == 0).unwrap_or(32);
        String::from_utf16(&utf16_buf[..end]).ok()
    }
}

#[cfg(not(windows))]
pub fn read_held_item_name(_pid: u32) -> Option<String> {
    None
}

/// Classifies a raw item shortname string into a WeaponClass.
pub fn classify_weapon(raw: &str) -> WeaponClass {
    let s = raw.to_lowercase();
    match s.as_str() {
        "rifle.ak" | "weapon.mod.ak" => WeaponClass::Ak47,
        "rifle.lr300" => WeaponClass::Lr300,
        "smg.mp5" => WeaponClass::Mp5,
        "lmg.m249" => WeaponClass::M249,
        "rifle.semiauto" => WeaponClass::Sar,
        "pistol.semiauto" => WeaponClass::SemiPistol,
        "" => WeaponClass::None,
        other => WeaponClass::Unknown(other.to_string()),
    }
}

/// Full scan: find pid, read item name, classify.
pub fn scan_weapon() -> WeaponClass {
    #[cfg(windows)]
    {
        if let Some(pid) = find_rust_pid() {
            if let Some(name) = read_held_item_name(pid) {
                return classify_weapon(&name);
            }
        }
    }
    WeaponClass::None
}

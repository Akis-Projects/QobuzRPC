use std::env;
use std::ffi::c_void;

use windows::Win32::System::Registry::{
    HKEY_CURRENT_USER, REG_SZ, RRF_RT_REG_SZ, RegDeleteKeyValueW, RegGetValueW, RegSetKeyValueW,
};
use windows::core::{PCWSTR, w};

const KEY: PCWSTR = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Run");
const NAME: PCWSTR = w!("qobuz-rpc");

pub const HIDDEN_FLAG: &str = "--hidden";

pub fn enabled() -> bool {
    unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            KEY,
            NAME,
            RRF_RT_REG_SZ,
            None,
            None,
            None,
        )
    }
    .is_ok()
}

pub fn set(on: bool) {
    if !on {
        let _ = unsafe { RegDeleteKeyValueW(HKEY_CURRENT_USER, KEY, NAME) };
        return;
    }
    let Ok(exe) = env::current_exe() else { return };
    let command: Vec<u16> = format!("\"{}\" {HIDDEN_FLAG}", exe.display())
        .encode_utf16()
        .chain([0])
        .collect();
    let _ = unsafe {
        RegSetKeyValueW(
            HKEY_CURRENT_USER,
            KEY,
            NAME,
            REG_SZ.0,
            Some(command.as_ptr().cast::<c_void>()),
            (command.len() * 2) as u32,
        )
    };
}

pub fn refresh() {
    if enabled() {
        set(true);
    }
}

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use windows::{Win32::UI::{Shell::ShellExecuteW, WindowsAndMessaging::SW_SHOWNORMAL}, core::w};

fn main() {
    unsafe {
        ShellExecuteW(None, None, w!(r"C:\WINDOWS\System32\cmd.exe"), None, None, SW_SHOWNORMAL);
    }
}

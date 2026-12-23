//! Start razem z Windows: wpis w rejestrze użytkownika wskazujący na ten plik.
use windows::{
    Win32::{
        Foundation::APPMODEL_ERROR_NO_PACKAGE,
        Storage::Packaging::Appx::GetCurrentPackageFullName,
        System::Registry::*,
    },
    core::{HSTRING, PCWSTR, w},
};

const KLUCZ: PCWSTR = w!(r"Software\Microsoft\Windows\CurrentVersion\Run");
const NAZWA: PCWSTR = w!("Zwierzak");

/// Program uruchomiony z wnętrza innej aplikacji ze Sklepu widzi tylko jej prywatną kopię rejestru.
pub fn mozliwy() -> bool {
    let mut n = 0;
    unsafe { GetCurrentPackageFullName(&mut n, None) == APPMODEL_ERROR_NO_PACKAGE }
}
/// Wpis wskazuje na inny plik, gdy program został przeniesiony; wtedy Windows niczego nie uruchomi.
pub fn wlaczony() -> bool {
    let mut b = [0u16; 1024];
    let mut n = size_of_val(&b) as u32;
    let jest = unsafe { RegGetValueW(HKEY_CURRENT_USER, KLUCZ, NAZWA, RRF_RT_REG_SZ, None, Some(b.as_mut_ptr() as *mut _), Some(&mut n)) }.is_ok();
    jest && String::from_utf16_lossy(&b).trim_end_matches('\0').eq_ignore_ascii_case(&wpis())
}
fn wpis() -> String {
    format!("\"{}\" --zwierzak", std::env::current_exe().unwrap_or_default().display())
}
pub fn ustaw(wlacz: bool) -> windows::core::Result<()> {
    if !wlacz {
        return unsafe { RegDeleteKeyValueW(HKEY_CURRENT_USER, KLUCZ, NAZWA).ok() };
    }
    let wpis = HSTRING::from(wpis());
    let bajty = (wpis.len() as u32 + 1) * 2;
    unsafe { RegSetKeyValueW(HKEY_CURRENT_USER, KLUCZ, NAZWA, REG_SZ.0, Some(wpis.as_ptr() as *const _), bajty).ok() }
}

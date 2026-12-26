//! Start razem z Windows: wpis w rejestrze użytkownika wskazujący na ten plik.
use windows::{
    Win32::{
        Foundation::APPMODEL_ERROR_NO_PACKAGE,
        Storage::{FileSystem::GetDriveTypeW, Packaging::Appx::GetCurrentPackageFullName},
        System::Registry::*,
    },
    core::{HSTRING, PCWSTR, w},
};

const KLUCZ: PCWSTR = w!(r"Software\Microsoft\Windows\CurrentVersion\Run");
const NAZWA: PCWSTR = w!("PulPet");

/// Program uruchomiony z wnętrza innej aplikacji ze Sklepu widzi tylko jej prywatną kopię rejestru.
pub fn mozliwy() -> bool {
    let mut n = 0;
    unsafe { GetCurrentPackageFullName(&mut n, None) == APPMODEL_ERROR_NO_PACKAGE }
}
/// Wpis wskazuje na inny plik, gdy program został przeniesiony; wtedy Windows niczego nie uruchomi.
pub fn wlaczony() -> bool {
    odczytaj().is_some_and(|w| w.eq_ignore_ascii_case(&wpis()))
}
/// Program, który startuje razem z Windows, choćby inny niż ten.
pub fn program() -> Option<std::path::PathBuf> {
    Some(odczytaj()?.strip_prefix('"')?.split('"').next()?.into())
}
/// Czy jest sens proponować start z Windows: nie z pendrive'a i nie zamiast innej kopii, która już startuje.
pub fn warto() -> bool {
    let dysk = std::env::current_exe().ok().and_then(|p| p.ancestors().last().map(|d| HSTRING::from(d.as_os_str())));
    let wymienny = dysk.is_some_and(|d| unsafe { GetDriveTypeW(&d) } == 2);
    mozliwy() && !wymienny && !crate::ustawienia::przenosny() && !program().is_some_and(|p| p.exists())
}
fn odczytaj() -> Option<String> {
    let mut b = [0u16; 1024];
    let mut n = size_of_val(&b) as u32;
    let jest = unsafe { RegGetValueW(HKEY_CURRENT_USER, KLUCZ, NAZWA, RRF_RT_REG_SZ, None, Some(b.as_mut_ptr() as *mut _), Some(&mut n)) }.is_ok();
    jest.then(|| String::from_utf16_lossy(&b).trim_end_matches('\0').to_owned())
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

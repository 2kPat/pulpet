//! Program do prób na ekranie: `udawany.exe "tytuł" MB zamyka|chowa|pyta`, a jako `udawana_gra.exe` czarne okno na cały ekran.
//! Próbna kopia zwierzaka (ZWIERZAK_PROBA) widzi i zamyka tylko jego, nigdy prawdziwe programy.
use windows::{
    Win32::{Foundation::*, Graphics::Gdi::*, Media::Audio::*, System::LibraryLoader::GetModuleHandleW, UI::WindowsAndMessaging::*},
    core::{HSTRING, PCWSTR, w},
};
static CISZA: std::sync::OnceLock<Vec<u8>> = std::sync::OnceLock::new();
/// Sekunda ciszy jako plik WAV: 8000 próbek po 16 bitów.
fn cisza() -> Vec<u8> {
    let mut w = b"RIFF".to_vec();
    w.extend(16036u32.to_le_bytes());
    w.extend(b"WAVEfmt ");
    for l in [16u32, 1 | 1 << 16, 8000, 16000, 2 | 16 << 16] {
        w.extend(l.to_le_bytes());
    }
    w.extend(b"data");
    w.extend(16000u32.to_le_bytes());
    w.resize(44 + 16000, 0);
    w
}
static TRYB: std::sync::OnceLock<String> = std::sync::OnceLock::new();
unsafe extern "system" fn procedura(h: HWND, m: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    unsafe {
        match (m, TRYB.get().map_or("", |t| t)) {
            (WM_CLOSE, "chowa") => { let _ = ShowWindow(h, SW_HIDE); }
            // Jak edytor z pytaniem o zapis: krzyżyk go nie zamyka.
            (WM_CLOSE, "pyta") => { let _ = SetWindowTextW(h, w!("Zapisać zmiany?")); }
            // Cicha „rozmowa”: używa dźwięku, ale nic nie słychać.
            (WM_APP, _) => { let _ = PlaySoundW(PCWSTR(CISZA.get_or_init(cisza).as_ptr() as *const u16), None, SND_MEMORY | SND_ASYNC | SND_LOOP); }
            (WM_DESTROY, _) => PostQuitMessage(0),
            _ => return DefWindowProcW(h, m, wp, lp),
        }
        LRESULT(0)
    }
}
fn main() -> windows::core::Result<()> {
    let a: Vec<String> = std::env::args().collect();
    let gra = a[0].contains("udawana_gra");
    TRYB.set(a.get(3).cloned().unwrap_or_default()).unwrap();
    // Losowe bajty, żeby Windows nie ścisnął pamięci.
    let mut pamiec = vec![0u8; a.get(2).and_then(|m| m.parse::<usize>().ok()).unwrap_or(1) << 20];
    fastrand::fill(&mut pamiec);
    unsafe {
        let modul = GetModuleHandleW(None)?.into();
        RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(procedura), hInstance: modul, lpszClassName: w!("Udawany"), hbrBackground: CreateSolidBrush(COLORREF(if gra { 0x4A3324 } else { 0xD8C8B0 })), ..Default::default() });
        let (styl, sz, wy) = if gra { (WS_POPUP, GetSystemMetrics(SM_CXSCREEN), GetSystemMetrics(SM_CYSCREEN)) } else { (WS_OVERLAPPEDWINDOW, 420, 200) };
        let h = CreateWindowExW(Default::default(), w!("Udawany"), &HSTRING::from(a.get(1).map_or("Udawany program", |s| s)), styl | WS_VISIBLE, if gra { 0 } else { 60 }, if gra { 0 } else { 60 }, sz, wy, None, None, Some(modul), None)?;
        if gra {
            // Windows nie zawsze daje pierwszeństwo oknu, którego nikt nie kliknął; przywrócone z paska dostaje je częściej.
            if !SetForegroundWindow(h).as_bool() || GetForegroundWindow() != h {
                let _ = ShowWindow(h, SW_MINIMIZE);
                let _ = ShowWindow(h, SW_RESTORE);
                let _ = SetForegroundWindow(h);
            }
        }
        let mut m = MSG::default();
        while GetMessageW(&mut m, None, 0, 0).as_bool() {
            DispatchMessageW(&m);
        }
    }
    std::hint::black_box(&pamiec);
    Ok(())
}

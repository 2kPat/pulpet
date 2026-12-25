//! Zapisuje układ pulpitu do pliku (`zapisz plik`) albo odkłada według niego ikony (`oddaj plik`). Nie wypisuje nazw.
use windows::{Win32::{System::{Com::*, Variant::VARIANT}, UI::Shell::{*, Common::ITEMIDLIST}}, core::Interface};
fn main() -> windows::core::Result<()> {
    let (co, plik) = (std::env::args().nth(1).unwrap(), std::env::args().nth(2).unwrap());
    let mut uklad: Vec<(Vec<u8>, i32, i32)> = vec![];
    unsafe {
        let _ = windows::Win32::UI::HiDpi::SetProcessDpiAwarenessContext(windows::Win32::UI::HiDpi::DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let okna: IShellWindows = CoCreateInstance(&ShellWindows, None, CLSCTX_LOCAL_SERVER)?;
        let mut h = 0;
        let p = okna.FindWindowSW(&VARIANT::from(0i32), &VARIANT::default(), SWC_DESKTOP, &mut h, SWFO_NEEDDISPATCH)?;
        let b: IShellBrowser = p.cast::<IServiceProvider>()?.QueryService(&SID_STopLevelBrowser)?;
        let w: IFolderView = b.QueryActiveShellView()?.cast()?;
        for i in 0..w.ItemCount(SVGIO_ALLVIEW)? {
            let id = w.Item(i)?;
            let b = std::slice::from_raw_parts(id as *const ITEMIDLIST as *const u8, ILGetSize(Some(id)) as usize);
            let m = w.GetItemPosition(id)?;
            uklad.push((b.to_vec(), m.x, m.y));
        }
    }
    if co == "zapisz" {
        std::fs::write(&plik, serde_json::to_string(&uklad).unwrap()).unwrap();
        println!("zapisane: {}", uklad.len());
    } else {
        let stary: Vec<(Vec<u8>, i32, i32)> = serde_json::from_str(&std::fs::read_to_string(&plik).unwrap()).unwrap();
        println!("inne niż w pliku: {}", stary.iter().filter(|s| !uklad.contains(s)).count());
        if co == "oddaj" {
            println!("(wróciło, nie wróciło) = {:?}", zwierzak::pulpit::Pulpit::nowy(vec![], stary, vec![], 0).ikony_na_miejsce(true));
        }
    }
    Ok(())
}

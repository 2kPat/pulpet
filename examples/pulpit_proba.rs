//! Próba ręczna: czy zwierzak widzi okna i ikony oraz czy ikona wraca dokładnie na swoje miejsce.
use zwierzak::{pulpit::Pulpit, silnik::Swiat};
fn main() {
    unsafe {
        let _ = windows::Win32::UI::HiDpi::SetProcessDpiAwarenessContext(windows::Win32::UI::HiDpi::DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        let _ = windows::Win32::System::Com::CoInitializeEx(None, windows::Win32::System::Com::COINIT_APARTMENTTHREADED);
    }
    let mut p = Pulpit::default();
    for o in p.okna() {
        println!("okno {:?} powiększone={} aktywne={}", o.r, o.powiekszone, o.aktywne);
    }
    let i = p.ikony();
    println!("widocznych ikon: {}", i.len());
    let Some(i) = i.last().cloned() else { return };
    println!("ikona przed: {:?}", i.srodek);
    p.ustaw_ikone(i.id, (i.srodek.0 + 160.0, i.srodek.1));
    std::thread::sleep(std::time::Duration::from_millis(400));
    println!("ruszonych: {}", p.ruszone.len());
    println!("odłożonych: {}", p.ikony_na_miejsce());
    std::thread::sleep(std::time::Duration::from_millis(400));
    let po = p.ikony();
    println!("wróciła: {}", po.iter().any(|q| q.srodek == i.srodek));
}

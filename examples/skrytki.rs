//! Próba ręczna: ile ikon pulpitu widzi zwierzak i jak długo trwa odczyt. Niczego nie rusza i nie wypisuje nazw.
use std::time::{Duration, Instant};
use zwierzak::{pulpit::Pulpit, silnik::Swiat};
fn main() {
    let _ = unsafe { windows::Win32::UI::HiDpi::SetProcessDpiAwarenessContext(windows::Win32::UI::HiDpi::DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) };
    let mut p = Pulpit::default();
    for z_obrazkami in [true, false, false] {
        let t = Instant::now();
        let v = loop {
            match p.skrytki(z_obrazkami) {
                Some(v) => break v,
                None => std::thread::sleep(Duration::from_millis(1)),
            }
        };
        println!("{} ikon w {} ms, bok {:?}", v.len(), t.elapsed().as_millis(), v.first().map(|s| s.r.x1 - s.r.x0));
        for s in v.iter().filter(|s| !s.maska.is_empty()) {
            let pelne = s.maska.iter().filter(|a| **a > 128).count() as f32 / s.maska.len() as f32;
            println!("  ({}, {}) pełna w {:.0}%, widać: {:?}", s.r.x0, s.r.y0, pelne * 100.0, p.widac_pulpit(((s.r.x0 + s.r.x1) / 2.0, (s.r.y0 + s.r.y1) / 2.0)));
        }
    }
    println!("ekrany {:?}", zwierzak::okna::ekrany());
}

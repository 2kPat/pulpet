//! Ile trwa jedna klatka: `cargo run --release --example szybkosc`.
use std::time::Instant;
use zwierzak::{silnik::*, ustawienia::Ustawienia};
fn main() {
    if std::env::args().nth(1).as_deref() == Some("okna") {
        return okna();
    }
    for g in zwierzak::gatunki::gotowe() {
        let mut z = Silnik::nowy(Ustawienia { gatunek: g.id.into(), ..Default::default() }, Default::default(), 1.0, (500.0, 500.0), (900.0, 500.0));
        z.zima = true;
        let mierz = |f: &dyn Fn()| { let t = Instant::now(); for _ in 0..60 { f() } t.elapsed().as_secs_f32() / 60.0 * 1000.0 };
        println!("{:10} zwierzak {:.2} ms, domek {:.2} ms", g.id, mierz(&|| { z.klatka(); }), mierz(&|| { z.klatka_domku(); }));
    }
}
#[allow(dead_code)]
pub fn okna() {
    use windows::Win32::{Foundation::*, UI::WindowsAndMessaging::*};
    use windows::core::w;
    unsafe extern "system" fn proc(h: HWND, m: u32, a: WPARAM, b: LPARAM) -> LRESULT {
        unsafe { DefWindowProcW(h, m, a, b) }
    }
    unsafe {
        RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(proc), lpszClassName: w!("PomiarOkien"), ..Default::default() });
        let mut o = zwierzak::okna::Okienko::nowe(w!("PomiarOkien"), w!("x")).unwrap();
        let pm = tiny_skia::Pixmap::new(240, 220).unwrap();
        let t = Instant::now();
        for i in 0..300 { o.pokaz(&pm, 300.0 + i as f32, 300.0, 1.0); }
        println!("UpdateLayeredWindow 240x220: {:.3} ms", t.elapsed().as_secs_f32() * 1000.0 / 300.0);
        let mut m = tiny_skia::Pixmap::new(14, 14).unwrap();
        m.fill(tiny_skia::Color::from_rgba8(1, 1, 1, 1));
        let mut p: Vec<_> = (0..28).map(|_| { let mut o = zwierzak::okna::Okienko::nowe(w!("PomiarOkien"), w!("x")).unwrap(); o.pokaz(&m, 0.0, 0.0, 1.0); o }).collect();
        for (nazwa, f) in [("bez dodatków", SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE | SWP_NOREDRAW | SWP_NOSENDCHANGING), ("z NOOWNERZORDER i NOCOPYBITS", SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE | SWP_NOREDRAW | SWP_NOSENDCHANGING | SWP_NOOWNERZORDER | SWP_NOCOPYBITS | SWP_DEFERERASE)] {
            let t = Instant::now();
            for i in 0..100 { for o in &p { let _ = SetWindowPos(o.h, None, i, i, 0, 0, f); } }
            println!("SetWindowPos {nazwa}: {:.4} ms za sztukę", t.elapsed().as_secs_f32() * 1000.0 / 2800.0);
        }
        let t = Instant::now();
        for i in 0..100 { for o in &mut p { o.pokaz(&m, i as f32, i as f32, 1.0); } }
        println!("UpdateLayeredWindow płatka: {:.4} ms za sztukę", t.elapsed().as_secs_f32() * 1000.0 / 2800.0);
        let mut pulpit = zwierzak::pulpit::Pulpit::default();
        let t = Instant::now();
        for _ in 0..20 { zwierzak::silnik::Swiat::okna(&mut pulpit); }
        println!("lista okien: {:.3} ms", t.elapsed().as_secs_f32() * 1000.0 / 20.0);
        let t = Instant::now();
        for _ in 0..20 { let _ = windows::Win32::UI::Shell::SHQueryUserNotificationState(); }
        println!("pełny ekran?: {:.3} ms", t.elapsed().as_secs_f32() * 1000.0 / 20.0);
    }
}

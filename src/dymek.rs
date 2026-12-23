//! Dymek z tekstem w stylu naklejki.
use crate::plotno::*;
use fontdue::{
    Font, FontSettings,
    layout::{CoordinateSystem, Layout, LayoutSettings, TextStyle},
};
use std::sync::LazyLock;
use tiny_skia::{Pixmap, PremultipliedColorU8, Transform};

static CZCIONKA: LazyLock<Font> = LazyLock::new(|| {
    Font::from_bytes(include_bytes!("../dane/czcionki/Rubik-Regular.ttf") as &[u8], FontSettings::default()).unwrap()
});

/// Miejsce na ogonek dymka pod spodem (w punktach).
const OGONEK: f32 = 13.0;

/// `ogonek_x` = położenie czubka w ułamku szerokości.
pub fn rysuj(tekst: &str, dpi: f32, ogonek_x: f32) -> Pixmap {
    let (rozmiar, margines) = (15.5 * dpi, 15.0 * dpi);
    let mut uklad = Layout::new(CoordinateSystem::PositiveYDown);
    uklad.reset(&LayoutSettings { max_width: Some(285.0 * dpi), line_height: 1.12, ..Default::default() });
    uklad.append(&[&*CZCIONKA], &TextStyle::new(tekst, rozmiar, 0));
    let szer = uklad.glyphs().iter().map(|g| g.x + g.width as f32).fold(0.0, f32::max).ceil();
    let (w, h) = (szer + margines * 2.0 + 8.0, uklad.height() + margines * 1.5 + OGONEK * dpi + 8.0);
    let mut pm = Pixmap::new(w as u32, h as u32).unwrap();
    let (x0, y0, x1, y1) = (4.0, 3.0, w - 4.0, h - OGONEK * dpi - 5.0);
    let r = (17.0 * dpi).min((y1 - y0) / 2.0);
    let mut p = Plotno::nowe(&mut pm, Transform::identity());
    let lewy = x0 + r + 10.0 * dpi;
    let cx = (w * ogonek_x).clamp(lewy, (x1 - r - 10.0 * dpi).max(lewy));
    let ksztalt = {
        let mut b = tiny_skia::PathBuilder::new();
        let k = r * 0.45;
        b.move_to(x0 + r, y0);
        b.line_to(x1 - r, y0);
        b.cubic_to(x1 - k, y0, x1, y0 + k, x1, y0 + r);
        b.line_to(x1, y1 - r);
        b.cubic_to(x1, y1 - k, x1 - k, y1, x1 - r, y1);
        b.line_to(cx + 9.0 * dpi, y1);
        b.quad_to(cx + 3.0 * dpi, y1 + 4.0 * dpi, cx, y1 + OGONEK * dpi);
        b.quad_to(cx - 3.0 * dpi, y1 + 4.0 * dpi, cx - 9.0 * dpi, y1);
        b.line_to(x0 + r, y1);
        b.cubic_to(x0 + k, y1, x0, y1 - k, x0, y1 - r);
        b.line_to(x0, y0 + r);
        b.cubic_to(x0, y0 + k, x0 + k, y0, x0 + r, y0);
        b.close();
        b.finish().unwrap()
    };
    for i in 1..4 {
        p.grupa(|p| {
            p.przesun(0.0, 1.0);
            p.obrysuj(&ksztalt, i as f32 * 1.8, alfa(0x14261D, 0.07));
        });
    }
    p.wypelnij(&ksztalt, 0xFFFFFF);
    p.obrysuj(&ksztalt, 1.2, alfa(0x14261D, 0.25));

    let (ox, oy) = (x0 + margines, y0 + margines * 0.7);
    for g in uklad.glyphs() {
        let (m, pokrycie) = CZCIONKA.rasterize_config(g.key);
        for (i, &a) in pokrycie.iter().enumerate() {
            let (x, y) = ((ox + g.x) as usize + i % m.width, (oy + g.y) as usize + i / m.width);
            if a > 0 && x < w as usize && y < h as usize {
                let px = &mut pm.pixels_mut()[y * w as usize + x];
                let f = |t: u8, z: u8| ((t as u32 * a as u32 + z as u32 * (255 - a as u32)) / 255) as u8;
                *px = PremultipliedColorU8::from_rgba(f(0x14, px.red()), f(0x26, px.green()), f(0x1D, px.blue()), px.alpha().max(a)).unwrap();
            }
        }
    }
    pm
}

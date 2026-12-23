//! Dymek z tekstem w stylu naklejki.
use crate::{plotno::*, silnik::Prostokat};
use fontdue::{
    Font, FontSettings,
    layout::{CoordinateSystem, HorizontalAlign, Layout, LayoutSettings, TextStyle},
};
use std::sync::LazyLock;
use tiny_skia::{Pixmap, PremultipliedColorU8, Transform};

static CZCIONKA: LazyLock<Font> = LazyLock::new(|| {
    Font::from_bytes(include_bytes!("../dane/czcionki/Rubik-Regular.ttf") as &[u8], FontSettings::default()).unwrap()
});

/// Miejsce na ogonek dymka pod spodem (w punktach).
const OGONEK: f32 = 13.0;
/// Ten sam kolor co nutki nad głową.
const FIOLET: u32 = 0x6B3FA0;

/// Czy ten znak umiemy napisać. Pismo od prawej do lewej wymaga składania, którego tu nie ma.
pub fn zna(c: char) -> bool {
    !('\u{590}'..='\u{8FF}').contains(&c) && CZCIONKA.lookup_glyph_index(c) != 0
}
/// Najszerszy wiersz w punktach.
const SZEROKO: f32 = 285.0;

/// Słowa piosenki: dymek ma stałą szerokość, żeby nie szarpał przy każdej linijce.
pub fn rysuj_slowa(tekst: &str, dpi: f32, ogonek_x: f32, spiew: Option<usize>) -> Pixmap {
    maluj(tekst, dpi, ogonek_x, spiew, true)
}
/// `ogonek_x` = położenie czubka w ułamku szerokości. `spiew` = przyśpiewka: tyle pierwszych słów już wybrzmiało.
pub fn rysuj(tekst: &str, dpi: f32, ogonek_x: f32, spiew: Option<usize>) -> Pixmap {
    maluj(tekst, dpi, ogonek_x, spiew, false)
}
/// Lewy bok i dół dymka `w`×`h` nad głową mówiącego. Gdy tuż obok wyżej sięga głowa drugiego zwierzaka,
/// dymek odsuwa się od niej w bok, a przy krawędzi ekranu `e` staje ponad nią.
pub fn miejsce((w, h): P, glowa: P, obok: Option<P>, e: &Prostokat, dpi: f32) -> P {
    let na_ekranie = |x: f32| x.clamp(e.x0 + 4.0, (e.x1 - w - 4.0).max(e.x0 + 4.0));
    let zaslania = |x: f32| obok.filter(|o| (x - 15.0 * dpi..x + w + 15.0 * dpi).contains(&o.0) && (glowa.1 - h - 60.0 * dpi..glowa.1 - 8.0 * dpi).contains(&o.1));
    let x = na_ekranie(glowa.0 - w / 2.0);
    let Some(o) = zaslania(x) else { return (x, glowa.1) };
    // Bliżej rogu ogonek już się nie mieści.
    let x = na_ekranie(if o.0 < glowa.0 { glowa.0 - 32.0 * dpi } else { glowa.0 + 32.0 * dpi - w });
    (x, zaslania(x).map_or(glowa.1, |o| o.1))
}
fn maluj(tekst: &str, dpi: f32, ogonek_x: f32, spiew: Option<usize>, staly: bool) -> Pixmap {
    let (rozmiar, margines) = (15.5 * dpi, 15.0 * dpi);
    let nuta = if spiew.is_some() { 20.0 * dpi } else { 0.0 };
    // Koniec wybrzmiałej części w bajtach.
    let koniec = spiew.map_or(0, |n| tekst.split_whitespace().take(n).last().map_or(0, |s| s.as_ptr() as usize - tekst.as_ptr() as usize + s.len()));
    let mut uklad = Layout::new(CoordinateSystem::PositiveYDown);
    uklad.reset(&LayoutSettings { max_width: Some(SZEROKO * dpi), horizontal_align: if staly { HorizontalAlign::Center } else { HorizontalAlign::Left }, line_height: 1.12, ..Default::default() });
    uklad.append(&[&*CZCIONKA], &TextStyle::new(tekst, rozmiar, 0));
    let szer = uklad.glyphs().iter().map(|g| g.x + g.width as f32).fold(if staly { SZEROKO * dpi + 2.0 } else { 0.0 }, f32::max).ceil();
    let (w, h) = (szer + nuta + margines * 2.0 + 8.0, uklad.height() + margines * 1.5 + OGONEK * dpi + 8.0);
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

    if nuta > 0.0 {
        let (x, y) = (x0 + margines + 4.0 * dpi, (y0 + y1) / 2.0);
        p.elipsa(x, y + 5.0 * dpi, 4.2 * dpi, 3.3 * dpi, FIOLET);
        p.linia(&[(x + 3.2 * dpi, y + 5.0 * dpi), (x + 3.2 * dpi, y - 7.0 * dpi)], 2.0 * dpi, FIOLET);
        p.linia(&[(x + 3.2 * dpi, y - 6.5 * dpi), (x + 8.5 * dpi, y - 3.0 * dpi)], 2.8 * dpi, FIOLET);
    }
    let (ox, oy) = (x0 + margines + nuta, y0 + margines * 0.7);
    for g in uklad.glyphs() {
        let (m, pokrycie) = CZCIONKA.rasterize_config(g.key);
        // Słowa, które dopiero przyjdą, są bledsze.
        let kol = if spiew.is_none() { [0x14, 0x26, 0x1D] } else if g.byte_offset < koniec { [0x6B, 0x3F, 0xA0] } else { [0x9A, 0x9F, 0xA8] };
        for (i, &a) in pokrycie.iter().enumerate() {
            let (x, y) = ((ox + g.x) as usize + i % m.width, (oy + g.y) as usize + i / m.width);
            if a > 0 && x < w as usize && y < h as usize {
                let px = &mut pm.pixels_mut()[y * w as usize + x];
                let f = |t: u8, z: u8| ((t as u32 * a as u32 + z as u32 * (255 - a as u32)) / 255) as u8;
                *px = PremultipliedColorU8::from_rgba(f(kol[0], px.red()), f(kol[1], px.green()), f(kol[2], px.blue()), px.alpha().max(a)).unwrap();
            }
        }
    }
    pm
}

#[cfg(test)]
mod testy {
    use super::*;
    #[test]
    fn dymek_nie_zaslania_wyzszego_sasiada() {
        let e = Prostokat { x0: 0.0, y0: 0.0, x1: 1920.0, y1: 1032.0 };
        let gdzie = |x: f32, obok: Option<P>| miejsce((300.0, 70.0), (x, 900.0), obok, &e, 1.0);
        assert_eq!(gdzie(800.0, None), (650.0, 900.0));
        // Niższy i daleki nie przeszkadzają, wyższy odsuwa dymek na drugą stronę.
        assert_eq!(gdzie(800.0, Some((715.0, 930.0))), (650.0, 900.0));
        assert_eq!(gdzie(800.0, Some((500.0, 850.0))), (650.0, 900.0));
        assert_eq!(gdzie(800.0, Some((715.0, 850.0))), (768.0, 900.0));
        assert_eq!(gdzie(800.0, Some((885.0, 850.0))), (532.0, 900.0));
        // Przy krawędzi nie ma dokąd uciec, więc dymek staje nad obiema głowami.
        assert_eq!(gdzie(1850.0, Some((1765.0, 850.0))), (1616.0, 850.0));
    }
}

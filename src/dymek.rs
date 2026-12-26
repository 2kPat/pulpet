//! Dymek z tekstem w stylu naklejki.
use crate::{plotno::*, silnik::Prostokat};
use fontdue::{
    Font, FontSettings,
    layout::{CoordinateSystem, HorizontalAlign, Layout, LayoutSettings, TextStyle},
};
use std::sync::LazyLock;
use tiny_skia::{Pixmap, PremultipliedColorU8, Transform};

pub(crate) static CZCIONKA: LazyLock<Font> = LazyLock::new(|| {
    Font::from_bytes(include_bytes!("../dane/czcionki/Rubik-Regular.ttf") as &[u8], FontSettings::default()).unwrap()
});
pub(crate) static GRUBA: LazyLock<Font> = LazyLock::new(|| Font::from_bytes(include_bytes!("../dane/czcionki/Rubik-Bold.ttf") as &[u8], FontSettings::default()).unwrap());
const TUSZ: u32 = 0x14261D;
#[path = "lista.rs"]
pub mod lista;

/// Miejsce na ogonek dymka pod spodem (w punktach).
pub(crate) const OGONEK: f32 = 13.0;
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
    let mut pm = pusty(w, h, dpi, ogonek_x);
    let (x0, y0, y1) = (4.0, 3.0, h - OGONEK * dpi - 5.0);
    let mut p = Plotno::nowe(&mut pm, Transform::identity());
    if nuta > 0.0 {
        let (x, y) = (x0 + margines + 4.0 * dpi, (y0 + y1) / 2.0);
        p.elipsa(x, y + 5.0 * dpi, 4.2 * dpi, 3.3 * dpi, FIOLET);
        p.linia(&[(x + 3.2 * dpi, y + 5.0 * dpi), (x + 3.2 * dpi, y - 7.0 * dpi)], 2.0 * dpi, FIOLET);
        p.linia(&[(x + 3.2 * dpi, y - 6.5 * dpi), (x + 8.5 * dpi, y - 3.0 * dpi)], 2.8 * dpi, FIOLET);
    }
    let (ox, oy) = (x0 + margines + nuta, y0 + margines * 0.7);
    // Słowa, które dopiero przyjdą, są bledsze.
    wpisz(&mut pm, &CZCIONKA, &uklad, (ox, oy), |bajt| if spiew.is_none() { TUSZ } else if bajt < koniec { FIOLET } else { 0x9A9FA8 });
    pm
}
/// Biała naklejka z ogonkiem, jeszcze bez treści.
pub(crate) fn pusty(w: f32, h: f32, dpi: f32, ogonek_x: f32) -> Pixmap {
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
            p.obrysuj(&ksztalt, i as f32 * 1.8, alfa(TUSZ, 0.07));
        });
    }
    p.wypelnij(&ksztalt, 0xFFFFFF);
    p.obrysuj(&ksztalt, 1.2, alfa(TUSZ, 0.25));
    pm
}

/// Literowane słowo, np. „P-I-E-S”: pierwsze `ile` liter już padło, reszta ledwo majaczy.
pub fn rysuj_litery(tekst: &str, dpi: f32, ogonek_x: f32, ile: usize) -> Pixmap {
    let d = |v: f32| v * dpi;
    let t = uloz(&GRUBA, tekst, d(20.0), d(SZEROKO));
    let mut pm = pusty(t.w + d(34.0) + 8.0, t.h + d(20.0) + OGONEK * dpi + 8.0, dpi, ogonek_x);
    let koniec = tekst.char_indices().nth((2 * ile).saturating_sub(1)).map_or(tekst.len(), |c| c.0);
    wpisz(&mut pm, &GRUBA, &t.uklad, (4.0 + d(17.0), 3.0 + d(10.0)), |bajt| if bajt < koniec { TUSZ } else { 0xDDE3E8 });
    pm
}
/// Napisy na przyciskach pod pytaniem: lewy i prawy.
pub type Napisy = [&'static str; 2];
pub const TAK_NIE: Napisy = ["Tak", "Nie"];
pub const PEWNOSC: Napisy = ["Zostaw", "Zamknij"];
/// Środek pierwszego przycisku pod pytaniem, odstęp do drugiego oraz pół szerokości i wysokości; wszystko w pikselach dymka `w`×`h`.
fn guziki((w, h): P, dpi: f32, napisy: Napisy) -> (P, f32, P) {
    // Dłuższe napisy, np. „Włącz śnieg”, potrzebują szerszych przycisków.
    let szer = if napisy.iter().any(|n| n.chars().count() > 8) { 57.0 } else { 44.0 };
    let (pol, odstep) = ((szer * dpi, 17.0 * dpi), (2.0 * szer + 8.0) * dpi);
    ((w / 2.0 - odstep / 2.0, h - OGONEK * dpi - 5.0 - 13.0 * dpi - pol.1), odstep, pol)
}
/// Na który przycisk trafia punkt dymka: `true` to lewy, czyli „Tak”.
pub fn guzik(wymiary: P, dpi: f32, (x, y): P, napisy: Napisy) -> Option<bool> {
    let ((gx, gy), odstep, pol) = guziki(wymiary, dpi, napisy);
    // Kilka punktów zapasu wokół, żeby łatwo było trafić.
    let trafia = |cx: f32| (x - cx).abs() < pol.0 + 3.0 * dpi && (y - gy).abs() < pol.1 + 6.0 * dpi;
    [(gx, true), (gx + odstep, false)].into_iter().find(|g| trafia(g.0)).map(|g| g.1)
}
/// Pytanie z przyciskami; `nad` = ten, nad którym stoi kursor (`true` = lewy).
pub fn rysuj_pytanie(tekst: &str, dpi: f32, ogonek_x: f32, nad: Option<bool>, napisy: Napisy) -> Pixmap {
    let d = |v: f32| v * dpi;
    let t = uloz(&CZCIONKA, tekst, d(15.5), d(SZEROKO));
    let wymiary = (t.w.max(d(if guziki((0.0, 0.0), 1.0, napisy).1 > 100.0 { 236.0 } else { 190.0 })) + d(30.0) + 8.0, t.h + d(10.0 + 12.0 + 34.0 + 13.0) + OGONEK * dpi + 8.0);
    let mut pm = pusty(wymiary.0, wymiary.1, dpi, ogonek_x);
    wpisz(&mut pm, &CZCIONKA, &t.uklad, (4.0 + d(15.0), 3.0 + d(10.0)), |_| TUSZ);
    let ((gx, gy), odstep, (pw, ph)) = guziki((pm.width() as f32, pm.height() as f32), dpi, napisy);
    // Żółty jest tylko lewy, jak główny przycisk w oknie aplikacji. Przy pewności to ten bezpieczny.
    let [lewy, prawy] = napisy.map(crate::jezyk::t);
    for (cx, tak, napis, tlo, brzeg) in [(gx, true, lewy, 0xFFCB3D, 0xD9971A), (gx + odstep, false, prawy, 0xEDF4FA, 0xA6C1D6)] {
        let tlo = if nad == Some(tak) { jasniej(tlo, 0.35) } else { tlo };
        let mut p = Plotno::nowe(&mut pm, Transform::identity());
        p.wypelnij(&prostokat(cx, gy + d(2.0), pw, ph, d(12.0)), brzeg);
        p.wypelnij(&prostokat(cx, gy, pw, ph, d(12.0)), tlo);
        p.obrysuj(&prostokat(cx, gy, pw, ph, d(12.0)), d(if nad == Some(tak) { 2.0 } else { 1.0 }), brzeg);
        let n = uloz(&GRUBA, napis, d(15.5), d(100.0));
        wpisz(&mut pm, &GRUBA, &n.uklad, (cx - n.w / 2.0, gy - n.h / 2.0), |_| TUSZ);
    }
    pm
}

/// Jeden przedmiot w dymku.
pub struct Przedmiot {
    pub ikona: Option<Pixmap>,
    /// Szare słowo przed nazwą, np. „potem”.
    pub przed: String,
    pub nazwa: String,
    /// Co daje; tylko przy dużym.
    pub opis: String,
    pub cena: String,
}
/// Dymek z przedmiotami: ikonka, nazwa i cena, żeby dało się je znaleźć w sklepie bez znajomości gry.
#[derive(Default)]
pub struct Karta {
    /// Zdanie nad przedmiotami; może być puste.
    pub tekst: String,
    pub duzy: Option<Przedmiot>,
    pub wiersze: Vec<Przedmiot>,
    /// Szary dopisek na dole; może być pusty.
    pub stopka: String,
    /// Wybór zamiast przedmiotów: drogi obok siebie albo całe listy jedna pod drugą.
    pub drogi: Vec<Droga>,
    pub listy: Vec<Lista>,
    /// Nazwy kart do wyboru i ich litery.
    pub oceny: Vec<(String, Option<char>)>,
    /// Droga, lista albo karta w złotej ramce.
    pub wybrana: usize,
}
/// Jedna droga zakupów: co teraz i dokąd to prowadzi.
pub struct Droga {
    pub tytul: String,
    /// To samo zwykłymi słowami, dla kogoś, kto nie zna nazw stylów.
    pub opis: String,
    pub teraz: Przedmiot,
    pub potem: Vec<Pixmap>,
}
/// Cała lista zakupów po kolei.
pub struct Lista {
    pub tytul: String,
    pub opis: String,
    pub ikony: Vec<Pixmap>,
}
const ZLOTO: u32 = 0xE3A92B;
fn rysuj_drogi(Karta { tekst, drogi, wybrana, .. }: &Karta, dpi: f32, ogonek_x: f32) -> Pixmap {
    let d = |v: f32| v * dpi;
    let (szer, przerwa, srodek) = (d(DROGA), d(PRZERWA), HorizontalAlign::Center);
    let pole = szer - d(12.0);
    let napisy: Vec<_> = drogi
        .iter()
        .map(|k| (uloz_w(&GRUBA, &k.tytul, d(14.0), pole, srodek), uloz_w(&CZCIONKA, &k.opis, d(11.5), pole, srodek), uloz_cale(&CZCIONKA, &k.teraz.nazwa, d(13.0), pole, srodek), uloz(&CZCIONKA, &k.teraz.cena, d(13.5), pole)))
        .collect();
    let naj = |f: fn(&(Napis, Napis, Napis, Napis)) -> f32| napisy.iter().map(f).fold(0.0, f32::max);
    let (h_tytulu, h_opisu, h_nazwy, h_ceny) = (naj(|n| n.0.h), naj(|n| n.1.h), naj(|n| n.2.h), naj(|n| n.3.h));
    let calosc = szer * drogi.len() as f32 + przerwa * (drogi.len() as f32 - 1.0);
    let zdanie = uloz(&CZCIONKA, tekst, d(14.0), calosc);
    let pod_zdaniem = if zdanie.h > 0.0 { d(8.0) } else { 0.0 };
    let h_karty = d(8.0) + h_tytulu + h_opisu + d(7.0) + d(48.0) + d(6.0) + h_nazwy + d(3.0) + h_ceny + d(8.0) + d(24.0) + d(8.0);
    let (x0, y0) = (4.0 + d(9.0), 3.0 + d(9.0));
    let mut pm = pusty(x0 + calosc + d(9.0) + 4.0, y0 + zdanie.h + pod_zdaniem + h_karty + d(9.0) + OGONEK * dpi + 5.0, dpi, ogonek_x);
    wpisz(&mut pm, &CZCIONKA, &zdanie.uklad, (x0 + d(4.0), y0), |_| TUSZ);
    for (i, (k, (tytul, opis, nazwa, cena))) in drogi.iter().zip(&napisy).enumerate() {
        let (x, mut y) = (x0 + i as f32 * (szer + przerwa), y0 + zdanie.h + pod_zdaniem);
        let (cx, lewy) = (x + szer / 2.0, x + d(6.0));
        kafel(&mut pm, prostokat(cx, y + h_karty / 2.0, szer / 2.0, h_karty / 2.0, d(10.0)), i == *wybrana, dpi);
        y += d(8.0);
        wpisz(&mut pm, tytul.czcionka, &tytul.uklad, (lewy, y), |_| TUSZ);
        y += h_tytulu;
        wpisz(&mut pm, opis.czcionka, &opis.uklad, (lewy, y), |_| BLADY);
        y += h_opisu + d(7.0);
        ikonka(&mut pm, k.teraz.ikona.as_ref(), (cx - d(24.0), y), d(48.0), dpi * 1.5);
        y += d(48.0) + d(6.0);
        wpisz(&mut pm, nazwa.czcionka, &nazwa.uklad, (lewy, y), |_| TUSZ);
        y += h_nazwy + d(3.0);
        let prawy = cx + (d(16.0) + cena.w) / 2.0;
        zaplac(&mut pm, cena, prawy, y + h_ceny / 2.0, dpi);
        y += h_ceny + d(8.0);
        // Strzałka i to, co z tego będzie, bez nazw: szczegóły są w sklepie gry.
        let rzad = d(12.0) + k.potem.len() as f32 * d(27.0);
        let mut ix = cx - rzad / 2.0;
        if !k.potem.is_empty() {
            let (sx, sy) = (ix + d(3.0), y + d(12.0));
            Plotno::nowe(&mut pm, Transform::identity()).linia(&[(sx - d(2.5), sy - d(4.5)), (sx + d(2.5), sy), (sx - d(2.5), sy + d(4.5))], d(1.8), BLADY);
        }
        ix += d(12.0);
        for ikona in &k.potem {
            ikonka(&mut pm, Some(ikona), (ix, y), d(24.0), dpi);
            ix += d(27.0);
        }
    }
    pm
}
fn rysuj_oceny(Karta { tekst, oceny, wybrana, .. }: &Karta, dpi: f32, ogonek_x: f32) -> Pixmap {
    let d = |v: f32| v * dpi;
    let (szer, przerwa, h_litery) = (d(112.0), d(7.0), d(50.0));
    let nazwy: Vec<_> = oceny.iter().enumerate().map(|(i, k)| uloz_cale(if i == *wybrana { &GRUBA } else { &CZCIONKA }, &k.0, d(13.0), szer - d(6.0), HorizontalAlign::Center)).collect();
    let h_karty = d(7.0) + h_litery + d(3.0) + nazwy.iter().map(|n| n.h).fold(0.0, f32::max) + d(9.0);
    let calosc = szer * oceny.len() as f32 + przerwa * (oceny.len() as f32 - 1.0);
    let zdanie = uloz(&GRUBA, tekst, d(17.0), calosc);
    let (x0, y0) = (4.0 + d(9.0), 3.0 + d(9.0));
    let gora = y0 + zdanie.h + d(7.0);
    let mut pm = pusty(x0 + calosc + d(9.0) + 4.0, gora + h_karty + d(9.0) + OGONEK * dpi + 5.0, dpi, ogonek_x);
    wpisz(&mut pm, &GRUBA, &zdanie.uklad, (x0 + d(4.0), y0), |_| TUSZ);
    for (i, ((_, ocena), nazwa)) in oceny.iter().zip(&nazwy).enumerate() {
        let x = x0 + i as f32 * (szer + przerwa);
        let cx = x + szer / 2.0;
        kafel(&mut pm, prostokat(cx, gora + h_karty / 2.0, szer / 2.0, h_karty / 2.0, d(10.0)), i == *wybrana, dpi);
        // Ta sama litera, co na karcie w grze, więc od razu widać, że to o niej mowa.
        if let Some(l) = ocena.map(|l| litera(l, h_litery / 2.9, 1.0, 0xB08D57)) {
            pm.draw_pixmap((cx - l.width() as f32 / 2.0) as i32, (gora + d(7.0)) as i32, l.as_ref(), &Default::default(), Transform::identity(), None);
        }
        wpisz(&mut pm, nazwa.czcionka, &nazwa.uklad, (x + d(3.0), gora + d(10.0) + h_litery), |_| TUSZ);
    }
    pm
}
/// Tło jednego z wyborów; wskazany ma złotą ramkę.
fn kafel(pm: &mut Pixmap, ksztalt: tiny_skia::Path, wskazany: bool, dpi: f32) {
    let mut p = Plotno::nowe(pm, Transform::identity());
    p.wypelnij(&ksztalt, if wskazany { 0xFFF7E3 } else { 0xF3F5F4 });
    p.obrysuj(&ksztalt, if wskazany { 1.8 } else { 1.0 } * dpi, if wskazany { alfa(ZLOTO, 1.0) } else { alfa(TUSZ, 0.12) });
}
/// Listy ułożone jedna pod drugą: napisy, miejsce ikonek, szerokość paska, zdanie, dopisek, góra pierwszej listy i wysokość jednej.
type UkladList = (Vec<(Napis, Napis)>, f32, f32, Napis, Napis, f32, f32);
fn uloz_listy(Karta { tekst, listy, stopka, .. }: &Karta, dpi: f32) -> UkladList {
    let d = |v: f32| v * dpi;
    let napisy: Vec<_> = listy.iter().map(|l| (uloz(&GRUBA, &l.tytul, d(14.5), d(150.0)), uloz(&CZCIONKA, &l.opis, d(12.0), d(150.0)))).collect();
    let od = napisy.iter().map(|n| n.0.w.max(n.1.w)).fold(0.0, f32::max) + d(14.0);
    let ile = listy.iter().map(|l| l.ikony.len()).max().unwrap_or(0) as f32;
    let pasek = od + ile * d(38.0) - d(6.0);
    let (zdanie, stopka) = (uloz(&CZCIONKA, tekst, d(15.0), pasek), uloz(&CZCIONKA, stopka, d(12.5), pasek));
    let wiersz = napisy.iter().map(|n| n.0.h + n.1.h + d(6.0)).fold(d(46.0), f32::max);
    let gora = 3.0 + d(12.0) + zdanie.h + d(8.0);
    (napisy, od, pasek, zdanie, stopka, gora, wiersz)
}
/// Która droga albo lista leży pod punktem dymka.
pub fn ktora(k: &Karta, dpi: f32, (x, y): P) -> Option<usize> {
    let (ile, nr) = if k.drogi.is_empty() {
        let (.., gora, wiersz) = uloz_listy(k, dpi);
        (k.listy.len(), (y - gora) / wiersz)
    } else {
        (k.drogi.len(), (x - 4.0 - 9.0 * dpi) / ((DROGA + PRZERWA) * dpi))
    };
    (nr >= 0.0 && nr < ile as f32).then_some(nr as usize)
}
/// Szerokość karty z drogą i odstęp między nimi.
const DROGA: f32 = 126.0;
const PRZERWA: f32 = 7.0;
fn rysuj_listy(k: &Karta, dpi: f32, ogonek_x: f32) -> Pixmap {
    let d = |v: f32| v * dpi;
    let Karta { listy, wybrana, .. } = k;
    let (napisy, od, pasek, zdanie, stopka, mut y, wiersz) = uloz_listy(k, dpi);
    let (x0, y0) = (4.0 + d(15.0), 3.0 + d(12.0));
    let wys = zdanie.h + d(8.0) + wiersz * listy.len() as f32 + if stopka.h > 0.0 { stopka.h + d(5.0) } else { 0.0 };
    let mut pm = pusty(x0 + pasek + d(15.0) + 4.0, y0 + wys + d(9.0) + OGONEK * dpi + 5.0, dpi, ogonek_x);
    wpisz(&mut pm, &CZCIONKA, &zdanie.uklad, (x0, y0), |_| TUSZ);
    for (i, (l, (tytul, opis))) in listy.iter().zip(&napisy).enumerate() {
        if i == *wybrana {
            let tlo = prostokat(x0 + pasek / 2.0, y + wiersz / 2.0, pasek / 2.0 + d(8.0), wiersz / 2.0, d(10.0));
            let mut p = Plotno::nowe(&mut pm, Transform::identity());
            p.wypelnij(&tlo, 0xFFF7E3);
            p.obrysuj(&tlo, d(1.8), ZLOTO);
        }
        let gora = y + (wiersz - tytul.h - opis.h) / 2.0;
        wpisz(&mut pm, tytul.czcionka, &tytul.uklad, (x0, gora), |_| TUSZ);
        wpisz(&mut pm, opis.czcionka, &opis.uklad, (x0, gora + tytul.h), |_| BLADY);
        for (k, ikona) in l.ikony.iter().enumerate() {
            ikonka(&mut pm, Some(ikona), (x0 + od + k as f32 * d(38.0), y + (wiersz - d(32.0)) / 2.0), d(32.0), dpi);
        }
        y += wiersz;
    }
    wpisz(&mut pm, &CZCIONKA, &stopka.uklad, (x0, y + d(5.0)), |_| BLADY);
    pm
}
/// Moneta i kwota kończąca się na `x1`, wyśrodkowana na wysokości `cy`.
fn zaplac(pm: &mut Pixmap, c: &Napis, x1: f32, cy: f32, dpi: f32) {
    if c.w > 0.0 {
        let x = x1 - c.w - 10.5 * dpi;
        Plotno::nowe(pm, Transform::identity()).elipsa(x, cy, 5.6 * dpi, 5.6 * dpi, 0xB87D12);
        Plotno::nowe(pm, Transform::identity()).elipsa(x, cy, 4.2 * dpi, 4.2 * dpi, ZLOTO);
        wpisz(pm, c.czcionka, &c.uklad, (x1 - c.w, cy - c.h / 2.0), |_| TUSZ);
    }
}
const BLADY: u32 = 0x4D5B54;
pub(crate) struct Napis {
    pub uklad: Layout,
    pub czcionka: &'static Font,
    pub w: f32,
    pub h: f32,
}
pub(crate) fn uloz(czcionka: &'static Font, tekst: &str, rozmiar: f32, max: f32) -> Napis {
    uloz_w(czcionka, tekst, rozmiar, max, HorizontalAlign::Left)
}
/// Długie słowo zmniejsza całą nazwę, zamiast łamać się w połowie.
fn uloz_cale(czcionka: &'static Font, tekst: &str, rozmiar: f32, max: f32, jak: HorizontalAlign) -> Napis {
    let slowo = tekst.split_whitespace().map(|s| uloz(czcionka, s, rozmiar, f32::MAX).w).fold(1.0, f32::max);
    uloz_w(czcionka, tekst, rozmiar * (0.98 * max / slowo).min(1.0), max, jak)
}
fn uloz_w(czcionka: &'static Font, tekst: &str, rozmiar: f32, max: f32, horizontal_align: HorizontalAlign) -> Napis {
    let mut uklad = Layout::new(CoordinateSystem::PositiveYDown);
    uklad.reset(&LayoutSettings { max_width: Some(max), line_height: 1.1, horizontal_align, ..Default::default() });
    if !tekst.is_empty() {
        uklad.append(&[czcionka], &TextStyle::new(tekst, rozmiar, 0));
    }
    let w = uklad.glyphs().iter().map(|g| g.x + g.width as f32).fold(0.0, f32::max).ceil();
    Napis { h: if tekst.is_empty() { 0.0 } else { uklad.height() }, uklad, czcionka, w }
}
pub fn rysuj_karte(k: &Karta, dpi: f32, ogonek_x: f32) -> Pixmap {
    if !k.drogi.is_empty() {
        return rysuj_drogi(k, dpi, ogonek_x);
    }
    if !k.listy.is_empty() {
        return rysuj_listy(k, dpi, ogonek_x);
    }
    if !k.oceny.is_empty() {
        return rysuj_oceny(k, dpi, ogonek_x);
    }
    let d = |v: f32| v * dpi;
    // Cena razem z monetą.
    let moneta = |c: &Napis| if c.w > 0.0 { d(16.0) + c.w } else { 0.0 };
    let odstep = |c: f32| if c > 0.0 { d(16.0) + c } else { 0.0 };
    let duzy = k.duzy.as_ref().map(|p| (p, uloz(&GRUBA, &p.nazwa, d(17.0), d(260.0)), uloz(&CZCIONKA, &p.opis, d(13.0), d(260.0)), uloz(&CZCIONKA, &p.cena, d(15.5), d(200.0))));
    let wiersze: Vec<_> = k
        .wiersze
        .iter()
        .map(|p| {
            let przed = uloz(&CZCIONKA, &p.przed, d(13.5), d(100.0));
            let od = d(35.0) + if przed.w > 0.0 { przed.w + d(5.0) } else { 0.0 };
            (p, od, przed, uloz(&CZCIONKA, &p.nazwa, d(13.5), d(230.0)), uloz(&CZCIONKA, &p.cena, d(13.5), d(200.0)))
        })
        .collect();
    let szer_duzego = duzy.as_ref().map_or(0.0, |(_, n, o, c)| d(59.0) + n.w.max(o.w) + odstep(moneta(c)));
    let szer = wiersze.iter().map(|(_, od, _, n, c)| od + n.w + odstep(moneta(c))).fold(szer_duzego, f32::max);
    let tekst = uloz(&CZCIONKA, &k.tekst, d(15.0), szer.max(d(SZEROKO)));
    let stopka = uloz(&CZCIONKA, &k.stopka, d(13.0), szer.max(d(SZEROKO)));
    let szer = szer.max(tekst.w).max(stopka.w).ceil();
    let wys_duzego = duzy.as_ref().map_or(0.0, |(_, n, o, _)| (n.h + o.h).max(d(50.0)));
    let wys_wiersza = |n: &Napis| n.h.max(d(28.0)) + d(5.0);
    // Odstęp pod zdaniem i kreska przed wierszami.
    let pod_tekstem = if tekst.h > 0.0 && (duzy.is_some() || !wiersze.is_empty()) { d(10.0) } else { 0.0 };
    let kreska = if duzy.is_some() && !wiersze.is_empty() { d(17.0) } else { 0.0 };
    let wys = tekst.h + pod_tekstem + wys_duzego + kreska + wiersze.iter().map(|w| wys_wiersza(&w.3)).sum::<f32>() + if stopka.h > 0.0 { d(6.0) + stopka.h } else { 0.0 };
    let (x0, mut y) = (4.0 + d(15.0), 3.0 + d(12.0));
    let x1 = x0 + szer;
    let mut pm = pusty(x1 + d(15.0) + 4.0, y + wys + d(11.0) + OGONEK * dpi + 5.0, dpi, ogonek_x);
    let napisz = |pm: &mut Pixmap, n: &Napis, x: f32, y: f32, kolor: u32| wpisz(pm, n.czcionka, &n.uklad, (x, y), |_| kolor);
    napisz(&mut pm, &tekst, x0, y, TUSZ);
    y += tekst.h + pod_tekstem;
    if let Some((p, nazwa, opis, cena)) = &duzy {
        let srodek = y + wys_duzego / 2.0;
        ikonka(&mut pm, p.ikona.as_ref(), (x0 + d(1.0), srodek - d(24.0)), d(48.0), dpi * 1.5);
        let gora = srodek - (nazwa.h + opis.h) / 2.0;
        napisz(&mut pm, nazwa, x0 + d(60.0), gora, TUSZ);
        napisz(&mut pm, opis, x0 + d(60.0), gora + nazwa.h, BLADY);
        zaplac(&mut pm, cena, x1, srodek, dpi);
        y += wys_duzego;
    }
    if kreska > 0.0 {
        Plotno::nowe(&mut pm, Transform::identity()).linia(&[(x0, y + d(10.0)), (x1, y + d(10.0))], dpi, alfa(TUSZ, 0.14));
        y += kreska;
    }
    for (p, od, przed, nazwa, cena) in &wiersze {
        let h = wys_wiersza(nazwa);
        let srodek = y + h / 2.0;
        ikonka(&mut pm, p.ikona.as_ref(), (x0 + d(1.0), srodek - d(13.0)), d(26.0), dpi);
        // Szare słowo stoi w linii z pierwszym wierszem nazwy.
        napisz(&mut pm, przed, x0 + d(36.0), srodek - nazwa.h / 2.0, 0x6A766F);
        napisz(&mut pm, nazwa, x0 + od + d(1.0), srodek - nazwa.h / 2.0, TUSZ);
        zaplac(&mut pm, cena, x1, srodek, dpi);
        y += h;
    }
    napisz(&mut pm, &stopka, x0, y + d(6.0), BLADY);
    pm
}
/// Obrazek przedmiotu w ciemnej ramce; bez obrazka zostaje puste miejsce, żeby nazwy stały równo.
fn ikonka(pm: &mut Pixmap, ikona: Option<&Pixmap>, (x, y): P, bok: f32, ramka: f32) {
    let Some(ikona) = ikona else { return };
    let ksztalt = prostokat(x + bok / 2.0, y + bok / 2.0, bok / 2.0, bok / 2.0, bok * 0.13);
    let t = Transform::from_scale(bok / ikona.width() as f32, bok / ikona.height() as f32).post_translate(x, y);
    let farba = tiny_skia::Paint { shader: tiny_skia::Pattern::new(ikona.as_ref(), tiny_skia::SpreadMode::Pad, tiny_skia::FilterQuality::Bicubic, 1.0, t), anti_alias: true, ..Default::default() };
    pm.fill_path(&ksztalt, &farba, tiny_skia::FillRule::Winding, Transform::identity(), None);
    Plotno::nowe(pm, Transform::identity()).obrysuj(&ksztalt, ramka, TUSZ);
}
/// Jeden wiersz tekstu wyśrodkowany w punkcie.
pub fn napis(pm: &mut Pixmap, tekst: &str, rozmiar: f32, (cx, cy): P, kolor: u32) {
    let mut uklad = Layout::new(CoordinateSystem::PositiveYDown);
    uklad.append(&[&*CZCIONKA], &TextStyle::new(tekst, rozmiar, 0));
    let szer = uklad.glyphs().iter().map(|g| g.x + g.width as f32).fold(0.0, f32::max);
    wpisz(pm, &CZCIONKA, &uklad, (cx - szer / 2.0, cy - uklad.height() / 2.0), |_| kolor);
}
/// `kolor` dostaje położenie litery w bajtach tekstu.
pub(crate) fn wpisz(pm: &mut Pixmap, czcionka: &Font, uklad: &Layout, (ox, oy): P, kolor: impl Fn(usize) -> u32) {
    let (w, h) = (pm.width() as i32, pm.height() as i32);
    for g in uklad.glyphs() {
        let (m, pokrycie) = czcionka.rasterize_config(g.key);
        let kol = kolor(g.byte_offset).to_be_bytes();
        for (i, &a) in pokrycie.iter().enumerate() {
            let (x, y) = ((ox + g.x).floor() as i32 + (i % m.width) as i32, (oy + g.y).floor() as i32 + (i / m.width) as i32);
            if a > 0 && (0..w).contains(&x) && (0..h).contains(&y) {
                let px = &mut pm.pixels_mut()[(y * w + x) as usize];
                let f = |t: u8, z: u8| ((t as u32 * a as u32 + z as u32 * (255 - a as u32)) / 255) as u8;
                *px = PremultipliedColorU8::from_rgba(f(kol[1], px.red()), f(kol[2], px.green()), f(kol[3], px.blue()), f(255, px.alpha())).unwrap();
            }
        }
    }
}

/// Ocena na karcie w grze, w jej stylu: ciemna, kanciasta płytka w metalowej ramce koloru `ramka` i ozdobna litera.
/// `r` to połowa wysokości płytki, `k` = jaka część już wyskoczyła.
pub fn litera(litera: char, r: f32, k: f32, ramka: u32) -> Pixmap {
    // Szeryfowe pismo jak na kartach jest w każdym Windowsie; bez niego zostaje własne.
    static OZDOBNA: LazyLock<Font> = LazyLock::new(|| {
        let folder = std::env::var("WINDIR").unwrap_or("C:\\Windows".into());
        let z_windowsa = ["constanb.ttf", "georgiab.ttf"].iter().find_map(|n| Font::from_bytes(std::fs::read(format!("{folder}\\Fonts\\{n}")).ok()?, FontSettings::default()).ok());
        z_windowsa.unwrap_or_else(|| Font::from_bytes(include_bytes!("../dane/czcionki/Rubik-Bold.ttf") as &[u8], FontSettings::default()).unwrap())
    });
    // Góra i dół litery oraz jej poświata.
    let (jasny, ciemny, blask) = match litera {
        'S' => (0xFFF3B8, 0xF0982A, 0xFF9D1E),
        'A' => (0xD6FFE2, 0x3CC98A, 0x1FD18A),
        'B' => (0xD8EEFF, 0x4F9BEF, 0x2B8CFF),
        _ => (0xEDEAF2, 0x9A94A6, 0x8E879C),
    };
    let (w, h) = ((r * 4.2).ceil(), (r * 2.9).ceil());
    let (cx, cy) = (w / 2.0, h / 2.0);
    let mut pm = Pixmap::new(w as u32, h as u32).unwrap();
    let mut p = Plotno::nowe(&mut pm, Transform::identity());
    let r = r * k.max(0.01);
    // Wydłużony sześciokąt ze ściętymi bokami, jak narożniki karty; `o` = o ile w głąb.
    let plytka = |o: f32| {
        let (x, y, u) = (1.62 * r - o * 1.3, r - o, 0.78 * r - o * 0.55);
        let mut b = tiny_skia::PathBuilder::new();
        for (i, (px, py)) in [(-u, -y), (u, -y), (x, 0.0), (u, y), (-u, y), (-x, 0.0)].into_iter().enumerate() {
            if i == 0 { b.move_to(cx + px, cy + py) } else { b.line_to(cx + px, cy + py) }
        }
        b.close();
        b.finish().unwrap()
    };
    for i in 1..5 {
        p.obrysuj(&plytka(0.0), i as f32 * 0.11 * r, alfa(0x02060A, 0.2));
    }
    p.wypelnij(&plytka(0.0), pion(cy - r, jasniej(ramka, 0.62), cy + r, ciemniej(ramka, 0.34)));
    p.obrysuj(&plytka(0.02 * r), 0.045 * r, alfa(jasniej(ramka, 0.85), 0.8));
    p.wypelnij(&plytka(0.17 * r), pion(cy - r, 0x02090C, cy + r, 0x0C2A30));
    p.obrysuj(&plytka(0.25 * r), 0.05 * r, alfa(ramka, 0.75));
    // Romby na ostrych końcach płytki.
    for s in [-1.0, 1.0] {
        let (x, d) = (cx + s * 1.5 * r, 0.21 * r);
        let mut b = tiny_skia::PathBuilder::new();
        b.move_to(x, cy - d);
        b.line_to(x + d, cy);
        b.line_to(x, cy + d);
        b.line_to(x - d, cy);
        b.close();
        let romb = b.finish().unwrap();
        p.wypelnij(&romb, pion(cy - d, jasny, cy + d, ciemny));
        p.obrysuj(&romb, 0.06 * r, 0x02090C);
    }
    p.wypelnij(&plytka(0.28 * r), Farba::Promien { s: (cx, cy), r: 1.15 * r, c0: kolor(blask, 0.36), c1: kolor(blask, 0.0) });
    let (m, pokrycie) = OZDOBNA.rasterize(litera, r * 1.72);
    let kolor = |a: u32, b: u32, t: f32| (0..3).fold(0, |s, i| s | (lerp((a >> (8 * i) & 255) as f32, (b >> (8 * i) & 255) as f32, t) as u32) << (8 * i));
    for (dy, cien) in [(0.07 * r, true), (0.0, false)] {
        let mut obraz = Pixmap::new(m.width.max(1) as u32, m.height.max(1) as u32).unwrap();
        for (i, (px, &a)) in obraz.pixels_mut().iter_mut().zip(&pokrycie).enumerate() {
            let t = (i / m.width.max(1)) as f32 / m.height.max(1) as f32;
            let kol = if cien { 0x000305 } else { kolor(jasny, ciemny, t) };
            let f = |i: u32| ((kol >> i & 255) * a as u32 / 255) as u8;
            *px = PremultipliedColorU8::from_rgba(f(16), f(8), f(0), a).unwrap();
        }
        let gdzie = Transform::from_translate(cx - m.width as f32 / 2.0, cy - m.height as f32 / 2.0 + dy);
        pm.draw_pixmap(0, 0, obraz.as_ref(), &tiny_skia::PixmapPaint { quality: tiny_skia::FilterQuality::Bilinear, ..Default::default() }, gdzie, None);
    }
    pm
}

#[cfg(test)]
mod testy {
    use super::*;
    #[test]
    fn dlugie_slowa_sie_nie_lamia() {
        for tekst in ["Błogosławieństwo Piewcy Wiatrów", "Błogosławieństwo Mikaela", "Doświadczony Snajper", "Unstable Transmutation", "Kapelusz"] {
            for (font, dpi) in [(&*GRUBA, 1.0), (&*CZCIONKA, 1.25), (&*GRUBA, 1.5), (&*GRUBA, 2.0)] {
                let n = uloz_cale(font, tekst, 13.0 * dpi, 106.0 * dpi, HorizontalAlign::Center);
                let g = n.uklad.glyphs();
                assert!(g.windows(2).all(|g| g[0].parent.is_whitespace() || g[1].parent.is_whitespace() || g[1].x > g[0].x), "{tekst}");
                assert_eq!(tekst == "Kapelusz", n.h < 20.0 * dpi, "{tekst}");
            }
        }
    }
    #[test]
    fn przyciski_sa_tam_gdzie_je_narysowano() {
        for (dpi, napisy) in [(1.0, TAK_NIE), (1.5, PEWNOSC), (2.0, TAK_NIE), (1.0, crate::silnik::WLACZ_SNIEG), (1.5, crate::silnik::WLACZ_SNIEG)] {
            for tekst in ["Hej?", "Oj, przepraszam, poniosło mnie i ikonki pojechały na wycieczkę. Odłożyć je na miejsce?"] {
                let pm = rysuj_pytanie(tekst, dpi, 0.5, None, napisy);
                let (w, h) = (pm.width() as f32, pm.height() as f32);
                let ((x, y), odstep, pol) = guziki((w, h), dpi, napisy);
                assert_eq!([x, x + odstep, w / 2.0].map(|x| guzik((w, h), dpi, (x, y), napisy)), [Some(true), Some(false), None]);
                let kolor = |x: f32| pm.pixel((x - pol.0 * 0.92) as u32, y as u32).unwrap();
                assert!(kolor(x).blue() < 100 && kolor(x + odstep).blue() > 230, "{dpi} {tekst}");
                for en in ["pl", "en"] {
                    crate::jezyk::ustaw(en);
                    for n in napisy {
                        assert!(uloz(&GRUBA, crate::jezyk::t(n), 15.5 * dpi, 300.0 * dpi).w < pol.0 * 2.0 - 8.0 * dpi, "{n} nie mieści się w przycisku");
                    }
                }
                crate::jezyk::ustaw("pl");
            }
        }
    }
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

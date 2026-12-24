//! Dymek z listą: co zwierzak właśnie sprawdza i co z tego wyszło. Część `dymek.rs`.
use super::*;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Znak {
    Czeka,
    Teraz,
    Dobrze,
    Uwaga,
}
#[derive(Clone, PartialEq, Debug)]
pub struct Wiersz {
    pub znak: Znak,
    pub nazwa: String,
    /// Przy prawej krawędzi; pusta, dopóki nie sprawdzone.
    pub wartosc: String,
}

pub fn rysuj_liste(tekst: &str, wiersze: &[Wiersz], dpi: f32, ogonek_x: f32) -> Pixmap {
    let d = |v: f32| v * dpi;
    let t = uloz(&CZCIONKA, tekst, d(15.5), d(SZEROKO));
    let w: Vec<_> = wiersze.iter().map(|w| (w.znak, uloz(&CZCIONKA, &w.nazwa, d(14.0), d(190.0)), uloz(&GRUBA, &w.wartosc, d(14.0), d(190.0)))).collect();
    // Stała szerokość, żeby dymek nie skakał, gdy przybywa wyników.
    let szer = w.iter().map(|(_, n, v)| d(24.0 + 18.0) + n.w + v.w).fold(t.w.max(d(230.0)), f32::max);
    let wys = |n: &Napis, v: &Napis| n.h.max(v.h) + d(6.0);
    let razem = t.h + d(8.0) + w.iter().map(|(_, n, v)| wys(n, v)).sum::<f32>();
    let (x0, x1, mut y) = (4.0 + d(15.0), 4.0 + d(15.0) + szer, 3.0 + d(11.0));
    let mut pm = pusty(x1 + d(15.0) + 4.0, y + razem + d(8.0) + OGONEK * dpi + 5.0, dpi, ogonek_x);
    wpisz(&mut pm, &CZCIONKA, &t.uklad, (x0, y), |_| TUSZ);
    y += t.h + d(8.0);
    for (znak, n, v) in &w {
        let cy = y + n.h / 2.0;
        let mut p = Plotno::nowe(&mut pm, Transform::identity());
        let x = x0 + d(7.0);
        match znak {
            Znak::Czeka => p.elipsa(x, cy, d(3.0), d(3.0), 0xD3DBE1),
            Znak::Teraz => p.elipsa(x, cy, d(5.0), d(5.0), 0xFFCB3D),
            Znak::Dobrze => p.linia(&[(x - d(5.0), cy + d(0.5)), (x - d(1.5), cy + d(4.0)), (x + d(5.5), cy - d(4.5))], d(2.6), 0x2F9E6B),
            Znak::Uwaga => {
                p.linia(&[(x, cy - d(6.0)), (x, cy + d(1.0))], d(3.0), 0xD9771A);
                p.elipsa(x, cy + d(5.5), d(1.8), d(1.8), 0xD9771A);
            }
        }
        let kolor = if *znak == Znak::Czeka { 0x9A9FA8 } else { TUSZ };
        wpisz(&mut pm, &CZCIONKA, &n.uklad, (x0 + d(24.0), y), |_| kolor);
        wpisz(&mut pm, &GRUBA, &v.uklad, (x1 - v.w, y), |_| if *znak == Znak::Uwaga { 0xB55A0C } else { TUSZ });
        y += wys(n, v);
    }
    pm
}

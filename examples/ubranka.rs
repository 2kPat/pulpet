//! Przymierzalnia: `ubranka rzeczy plik.png [gatunek…]` – każda rzecz w każdym kolorze na każdym gatunku;
//! `ubranka pozy plik.png gatunek…` – gotowe stroje w siadzie, śnie, słupku i biegu;
//! `ubranka ruch plik.png gatunek…` – sztuczka i odruch w największym stroju;
//! `ubranka stopy plik.png gatunek…` – buty we wszystkich pozach, `B=0..2` wybiera kalosze, łyżwy albo rolki;
//! `ubranka wszystkie plik.png` – każdy gatunek stoi i jedzie (`B` jak wyżej);
//! `ubranka jazda plik.png gatunek…` – odpychanie, sunięcie, hamowanie, piruet i jaskółka.
use tiny_skia::*;
use zwierzak::{gatunki, plotno::*, szkielet::*, ubranka::*};
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let kto = |domyslne: &[&str]| -> Vec<&'static dyn Postac> {
        let id: Vec<&str> = if a.len() > 2 { a[2..].iter().map(String::as_str).collect() } else { domyslne.to_vec() };
        id.iter().map(|i| gatunki::znajdz(i).unwrap().postac).collect()
    };
    let b = Poza { czas: 0.4, patrz: (0.3, 0.0), ..Default::default() };
    let zestaw = |l: &[(usize, usize, usize)]| {
        let mut s = Stroj::default();
        l.iter().for_each(|&(m, r, k)| s.zaloz(m, r, k));
        s
    };
    let (mut kol, mut o) = (1, vec![]);
    if a[0] == "rzeczy" {
        for k in kto(&["pies"]) {
            for (m, (_, rzeczy)) in MIEJSCA.iter().enumerate().take(5) {
                for (r, u) in rzeczy.iter().enumerate().filter(|(r, _)| *r > 0 || m == SZYJA || m == PLECY) {
                    let kolory = if a.len() > 3 { 0..1 } else { 0..u.kolory.len() };
                    o.extend(kolory.map(|c| (k, Poza { stroj: zestaw(&[(m, r, c)]), ..b })));
                }
            }
        }
        kol = if a.len() > 3 { o.len() / (a.len() - 2) } else { 8 };
    } else if a[0] == "ruch" {
        kol = 9;
        for k in kto(&["pies"]) {
            for (i, s) in [Stroj::NAJWIEKSZY, zestaw(&[(GLOWA, 7, 0), (TULOW, 3, 0), (PLECY, 2, 0)])].into_iter().enumerate() {
                o.extend((0..9).map(|n| {
                    let f = (n as f32 + 0.5) / 9.0;
                    let mut z = Poza { stroj: s, czas: f * 3.0, patrz: (0.0, 0.0), ..b };
                    if i == 0 { z.trik = f } else { k.ruch_odruchu(f, &mut z); z.odruch = f }
                    (k, z)
                }));
            }
        }
    } else if a[0] == "stopy" {
        let but: usize = std::env::var("B").map_or(1, |b| b.parse().unwrap());
        let wszystkie: Vec<&str> = gatunki::gotowe().map(|g| g.id).collect();
        kol = 8;
        for (i, k) in kto(&wszystkie).into_iter().enumerate() {
            let b = Poza { stroj: zestaw(&[(STOPY, but, i % MIEJSCA[STOPY].1[but].kolory.len())]), ..b };
            o.extend([b, Poza { krok: 0.2, ruch: 1.0, ..b }, Poza { siad: 1.0, ..b }, Poza { sen: 1.0, ..b }, Poza { tyl: 1.0, ..b }, Poza { wisi: 1.0, ..b }, Poza { slupek: 1.0, lapki: (0.3, 0.3), ..b }, Poza { krok: 0.7, ruch: 1.6, chod: 2.0, ..b }].map(|z| (k, z)));
        }
    } else if a[0] == "wszystkie" {
        let but: usize = std::env::var("B").map_or(1, |b| b.parse().unwrap());
        kol = 14;
        for (i, g) in gatunki::gotowe().enumerate() {
            let b = Poza { stroj: zestaw(&[(STOPY, but, i % 4)]), ..b };
            o.push((g.postac, b));
            o.push((g.postac, Poza { slupek: 1.0, lapki: (0.5, 0.2), krok: 0.27, jazda: Jazda { ile: 1.0, odpych: 1.0, ..Default::default() }, ..b }));
        }
    } else if a[0] == "jazda" {
        let but: usize = std::env::var("B").map_or(1, |b| b.parse().unwrap());
        kol = 9;
        for k in kto(&["pies"]) {
            let jedzie = Jazda { ile: 1.0, odpych: 1.0, ..Default::default() };
            let sunie = Jazda { odpych: 0.0, ..jedzie };
            let b = Poza { stroj: zestaw(&[(STOPY, but, 0)]), slupek: 1.0, lapki: (0.35, 0.35), jazda: jedzie, ..b };
            for faza in [0.0, 0.15, 0.3, 0.45, 0.65, 0.8] {
                let f = (faza * std::f32::consts::TAU).sin() * 0.2;
                o.push((k, Poza { lapki: (0.35 + f, 0.35 - f), krok: faza, ..b }));
            }
            o.push((k, Poza { lapki: (0.6, 0.6), jazda: Jazda { hamuje: 1.0, ..sunie }, ..b }));
            o.push((k, Poza { lapki: (1.0, 1.0), jazda: Jazda { piruet: 1.0, ..sunie }, ..b }));
            o.push((k, Poza { lapki: (0.8, 0.8), jazda: Jazda { jaskolka: 1.0, ..sunie }, ..b }));
        }
    } else {
        for k in kto(&["pies", "krolik", "slon", "zolw", "sowa", "krowka"]) {
            let stroje = [
                zestaw(&[(GLOWA, 1, 0), (SZYJA, 0, 0), (TULOW, 1, 1), (PLECY, 0, 1)]),
                zestaw(&[(GLOWA, 7, 0), (PLECY, 2, 0), (STOPY, 0, 0)]),
                zestaw(&[(GLOWA, 3, 0), (OCZY, 1, 0), (SZYJA, 1, 1), (PLECY, 1, 1)]),
                zestaw(&[(GLOWA, 4, 0), (OCZY, 2, 0), (TULOW, 3, 0), (PLECY, 1, 0)]),
                zestaw(&[(GLOWA, 5, 0), (OCZY, 3, 0), (SZYJA, 2, 0), (PLECY, 2, 2)]),
                Stroj::NAJWIEKSZY,
            ];
            let pozy = [Poza { siad: 1.0, ..b }, Poza { krok: 0.2, ruch: 1.6, ..b }, Poza { slupek: 1.0, lapki: (0.8, 0.8), ..b }, Poza { sen: 1.0, ..b }, Poza { siad: 1.0, radosc: 1.0, ..b }, Poza { krok: 0.7, ruch: 1.0, ..b }];
            kol = 9;
            o.extend(stroje.iter().zip(pozy).map(|(s, z)| (k, Poza { stroj: *s, ..z })));
            for (s, z) in [(0, 3), (4, 1), (1, 3)] {
                o.push((k, Poza { stroj: stroje[s], ..pozy[z] }));
            }
        }
    }
    let s: f32 = std::env::var("S").map_or(0.7, |s| s.parse().unwrap());
    let bok = (240.0 * s).round() as u32;
    let mut ark = Pixmap::new(bok * kol as u32, bok * o.len().div_ceil(kol) as u32).unwrap();
    for (i, (k, z)) in o.iter().enumerate() {
        let (x, y) = ((i % kol) as u32 * bok, (i / kol) as u32 * bok);
        let mut tlo = Paint::default();
        tlo.set_color(kolor([0xDCE9DD, 0x2B3A4A, 0xF7F7F7, 0x4F7FB5][(i % kol + i / kol) % 4], 1.0));
        ark.fill_rect(Rect::from_xywh(x as f32, y as f32, bok as f32, bok as f32).unwrap(), &tlo, Transform::identity(), None);
        ark.draw_pixmap(x as i32, y as i32, obraz(s, |p| {
            // Pochylenie wokół łap dokłada silnik.
            let kat = pochylenie(z);
            Uklad { obrot: kat, dx: (ZIEMIA - 145.0) * kat.to_radians().sin(), lot: (ZIEMIA - 145.0) * (kat.to_radians().cos() - 1.0), ..Default::default() }.zastosuj(p);
            rysuj(p, *k, z)
        }).as_ref(), &PixmapPaint::default(), Transform::identity(), None);
    }
    ark.save_png(&a[1]).unwrap();
}

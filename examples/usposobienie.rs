//! Miny i chód usposobień:
//!   usposobienie miny <id> wynik.png [odmiana] – wszystkie typy w kilku pozach
//!   usposobienie wszystkie wynik.png – każda odmiana ze swoim usposobieniem
//!   usposobienie rasy wynik.png <typ> <id/odmiana>… – wybrane zwierzaki z tym samym typem
//!   usposobienie film <typ:id/odmiana>… – surowe klatki RGBA na wyjście, 30/s, 300×300 na zwierzaka: idzie, stoi, jest głaskany
use std::io::Write;
use tiny_skia::*;
use zwierzak::{gatunki, plotno::*, szkielet::*, usposobienie::Typ};

fn postac(n: &str) -> &'static dyn Postac {
    let (id, o) = n.split_once('/').unwrap_or((n, ""));
    let g = gatunki::znajdz(id).unwrap();
    g.odmiany.iter().find(|x| x.0 == o).map_or(g.postac, |x| x.1)
}
fn arkusz(plik: &str, kol: usize, o: Vec<Pixmap>) {
    let b = o[0].width();
    let mut a = Pixmap::new(b * kol as u32, b * o.len().div_ceil(kol) as u32).unwrap();
    a.fill(kolor(0xE6EFE4, 1.0));
    for (i, o) in o.iter().enumerate() {
        a.draw_pixmap(((i % kol) as u32 * b) as i32, ((i / kol) as u32 * b) as i32, o.as_ref(), &PixmapPaint::default(), Transform::identity(), None);
    }
    a.save_png(plik).unwrap();
}
fn typ(n: &str) -> Typ {
    Typ::WSZYSTKIE.into_iter().find(|t| t.id() == n).unwrap_or_default()
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let b = Poza { czas: 0.4, patrz: (0.3, 0.0), ..Default::default() };
    match a[1].as_str() {
        "miny" => {
            let k = postac(&format!("{}/{}", a[2], a.get(4).map_or("", |s| s)));
            let mut o = vec![];
            for z in [b, Poza { siad: 1.0, ..b }, Poza { siad: 1.0, radosc: 1.0, ..b }, Poza { ruch: 1.0, chod: 1.0, krok: 0.1, stroj: Stroj::PELNY, ..b }] {
                for t in [Typ::Zwykly].into_iter().chain(Typ::WSZYSTKIE) {
                    o.push(obraz(0.8, |p| rysuj(p, k, &Poza { typ: t, ..z })));
                }
            }
            arkusz(&a[3], 9, o);
        }
        "wszystkie" => {
            // Każda odmiana ze swoją miną, po kolei jak w programie.
            let o = gatunki::gotowe().flat_map(|g| g.odmiany.iter().map(move |o| (g.id, o)));
            arkusz(&a[2], 15, o.map(|(g, o)| obraz(0.8, |p| rysuj(p, o.1, &Poza { typ: zwierzak::charakter::charakter(g, o.0).typ, ..b }))).collect());
        }
        "rasy" => arkusz(&a[2], 10, a[4..].iter().map(|n| obraz(0.8, |p| rysuj(p, postac(n), &Poza { typ: typ(&a[3]), ..b }))).collect()),
        _ => {
            let (n, mut wy) = (a.len() - 2, std::io::stdout().lock());
            let doj = |a: f32, b: f32, t: f32| ((t - a) / (b - a)).clamp(0.0, 1.0);
            let mut faza = vec![0.0; n];
            for i in 0..240 {
                let t = i as f32 / 30.0;
                let mut k = Pixmap::new(300 * n as u32, 300).unwrap();
                k.fill(kolor(0xE6EFE4, 1.0));
                for (j, co) in a[2..].iter().enumerate() {
                    let (typ, kto) = co.split_once(':').map(|(t, k)| (typ(t), postac(k))).unwrap();
                    faza[j] = (faza[j] + typ.chod().tempo * 1.55 / 30.0_f32).fract();
                    let ruch = 1.0 - doj(3.0, 3.3, t) + doj(7.7, 8.0, t);
                    let radosc = if (5.6..7.6).contains(&t) { 1.0 } else { 0.0 };
                    let siad = doj(5.2, 5.5, t) - doj(7.5, 7.8, t);
                    let mrug = if (4.3..4.42).contains(&t) { 1.0 } else { 0.0 };
                    let z = Poza { czas: t, krok: faza[j], ruch, chod: ruch.min(1.0), siad, radosc, mrug, typ, patrz: (0.3, 0.0), ..Default::default() };
                    let u = Uklad { obrot: pochylenie(&z), ..Default::default() };
                    let o = obraz(1.2, |p| {
                        p.elipsa(110.0, 208.0, 58.0, 6.0, alfa(0x24402C, 0.16));
                        u.zastosuj(p);
                        rysuj(p, kto, &z);
                    });
                    k.draw_pixmap(300 * j as i32 + 6, 6, o.as_ref(), &PixmapPaint::default(), Transform::identity(), None);
                }
                wy.write_all(k.data()).unwrap();
            }
        }
    }
}

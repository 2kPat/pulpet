//! Arkusz do oglądania rysunków:
//!   podglad <id> wynik.png      – jeden gatunek we wszystkich pozach, ubrankach i klatkach sztuczki
//!   podglad wszystkie wynik.png – wszystkie gatunki obok siebie (goły i ubrany)
//!   podglad rzeczy wynik.png    – jedzenie i zabawki (duże razem z pieskiem w środku)
use tiny_skia::{Paint, Pixmap, PixmapPaint, Rect, Transform};
use zwierzak::{gatunki, plotno::*, rzeczy::*, szkielet::*};

const S: f32 = 1.25;
const TLA: [u32; 4] = [0xDCE9DD, 0x2B3A4A, 0xF7F7F7, 0x4F7FB5];

fn arkusz(plik: &str, kol: usize, obrazy: Vec<Pixmap>) {
    let bok = obrazy[0].width();
    let mut ark = Pixmap::new(bok * kol as u32, bok * obrazy.len().div_ceil(kol) as u32).unwrap();
    for (i, o) in obrazy.iter().enumerate() {
        let (x, y) = ((i % kol) as u32 * bok, (i / kol) as u32 * bok);
        let mut paint = Paint::default();
        paint.set_color(kolor(TLA[(i % kol + i / kol) % 4], 1.0));
        ark.fill_rect(Rect::from_xywh(x as f32, y as f32, bok as f32, bok as f32).unwrap(), &paint, Transform::identity(), None);
        ark.draw_pixmap(x as i32, y as i32, o.as_ref(), &PixmapPaint::default(), Transform::identity(), None);
    }
    ark.save_png(plik).unwrap();
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let (co, plik) = (a[1].as_str(), a[2].as_str());
    let b = Poza { czas: 0.4, patrz: (0.3, 0.0), ..Default::default() };
    let (s, n) = (Stroj::PELNY, Stroj::default());
    match co {
        "wszystkie" => {
            let o = gatunki::WSZYSTKIE.iter().flat_map(|g| [n, s].map(|stroj| obraz(0.9, |p| rysuj(p, g.postac, &Poza { stroj, ..b }))));
            arkusz(plik, 8, o.collect());
        }
        "rzeczy" => {
            let pies = gatunki::znajdz("pies").unwrap().postac;
            let o = RZECZY.iter().map(|&r| {
                obraz(1.0, |p| {
                    if r.duza() {
                        duza_tyl(p, r, 0.4);
                        rysuj(p, pies, &Poza { siad: 1.0, ..b });
                        duza_przod(p, r, 0.4);
                    } else {
                        p.przesun(120.0, 120.0);
                        p.skaluj(3.6, 3.6, 0.0, 0.0);
                        mala(p, r, 0.4);
                    }
                })
            });
            arkusz(plik, 8, o.collect());
        }
        id => {
            let k = gatunki::znajdz(id).expect("nieznany gatunek").postac;
            let mut pozy = vec![
                b,
                Poza { krok: 0.2, ruch: 1.0, ..b },
                Poza { krok: 0.7, ruch: 1.5, radosc: 1.0, ..b },
                Poza { siad: 1.0, patrz: (-0.6, -0.8), ..b },
                Poza { sen: 1.0, ..b },
                Poza { siad: 1.0, radosc: 1.0, ..b },
                Poza { stroj: s, ..b },
                Poza { stroj: s, krok: 0.2, ruch: 1.2, ..b },
                Poza { stroj: s, siad: 1.0, radosc: 1.0, ..b },
                Poza { stroj: s, sen: 1.0, ..b },
                Poza { stroj: Stroj { okulary: true, buty: true, ..n }, ..b },
                Poza { stroj: Stroj { kurtka: true, rekawiczki: true, ..n }, wisi: 1.0, pysk: 0.8, ..b },
            ];
            pozy.extend([0.05, 0.2, 0.35, 0.5, 0.65, 0.8, 0.95].map(|trik| Poza { trik, czas: trik * 3.0, ..b }));
            pozy.push(Poza { trik: 0.5, stroj: s, ..b });
            pozy.push(Poza { smutek: 1.0, siad: 1.0, patrz: (0.0, 0.6), ..b });
            pozy.push(Poza { zlosc: 1.0, ..b });
            let mut o: Vec<_> = pozy.iter().map(|z| obraz(S, |p| rysuj(p, k, z))).collect();
            // Domek: pusty, ze śpiącym i z siedzącym lokatorem.
            for l in [None, Some(Poza { sen: 1.0, ..b }), Some(Poza { siad: 1.0, ..b })] {
                o.push(obraz(S, |p| rysuj_domek(p, k, 0.4, l.as_ref())));
            }
            arkusz(plik, 5, o);
        }
    }
}

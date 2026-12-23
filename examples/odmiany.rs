//! odmiany <id> wynik.png – wszystkie odmiany gatunku: wiersz na odmianę.
use tiny_skia::*;
use zwierzak::{gatunki, plotno::*, szkielet::*};
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let g = gatunki::znajdz(&a[1]).unwrap();
    let b = Poza { czas: 0.4, patrz: (0.3, 0.0), ..Default::default() };
    let s = Stroj::PELNY;
    let duze = [b, Poza { siad: 1.0, radosc: 1.0, ..b }, Poza { stroj: s, ..b }, Poza { sen: 1.0, ..b }, Poza { zlosc: 1.0, krok: 0.2, ruch: 1.0, ..b }, Poza { smutek: 1.0, siad: 1.0, ..b }, Poza { trik: 0.4, ..b }];
    let bok = 216;
    let mut ark = Pixmap::new(bok * 8, bok * g.odmiany.len() as u32).unwrap();
    for (w, (_, k)) in g.odmiany.iter().enumerate() {
        for i in 0..8 {
            let (x, y) = (i as u32 * bok, w as u32 * bok);
            let mut paint = Paint::default();
            paint.set_color(kolor([0xDCE9DD, 0x2B3A4A, 0xF7F7F7, 0x4F7FB5][(i + w) % 4], 1.0));
            ark.fill_rect(Rect::from_xywh(x as f32, y as f32, bok as f32, bok as f32).unwrap(), &paint, Transform::identity(), None);
            if i < 7 {
                let o = obraz(0.9, |p| rysuj(p, *k, &duze[i]));
                ark.draw_pixmap(x as i32, y as i32, o.as_ref(), &PixmapPaint::default(), Transform::identity(), None);
            } else {
                // Rozmiar z ekranu (płótno 90 px) i domek.
                for (j, z) in [b, Poza { siad: 1.0, ..b }].iter().enumerate() {
                    let o = obraz(0.375, |p| rysuj(p, *k, z));
                    ark.draw_pixmap(x as i32 + 10 + 100 * j as i32, y as i32 + 5, o.as_ref(), &PixmapPaint::default(), Transform::identity(), None);
                }
                let o = obraz(0.48, |p| rysuj_domek(p, *k, 0.4, Some(&duze[3])));
                ark.draw_pixmap(x as i32 + 50, y as i32 + 98, o.as_ref(), &PixmapPaint::default(), Transform::identity(), None);
            }
        }
    }
    ark.save_png(&a[2]).unwrap();
}

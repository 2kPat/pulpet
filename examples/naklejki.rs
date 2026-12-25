//! Obrazki do README: `naklejki folder` zapisuje rodzinne zdjęcie wszystkich zwierzaków i przegląd ubranek.
use tiny_skia::{FilterQuality, Pixmap, PixmapPaint, Transform};
use zwierzak::{gatunki::{WSZYSTKIE, znajdz}, pamiatka::obrazek, plotno::kolor, szkielet::{Postac, Stroj}, ubranka::MIEJSCA};

fn arkusz(plik: String, kol: usize, bok: f32, kto: Vec<(&'static dyn Postac, Stroj)>) {
    let mut ark = Pixmap::new((bok * kol as f32) as u32, (bok * kto.len().div_ceil(kol) as f32) as u32).unwrap();
    ark.fill(kolor(0xD6E7F3, 1.0));
    let ostatni = kto.len() / kol * kol;
    for (i, (k, stroj)) in kto.iter().enumerate() {
        let n = obrazek(*k, *stroj);
        // Wspólna skala i wspólna linia ziemi, a niepełny rząd stoi na środku.
        let s = bok / 740.0;
        let wciecie = if i >= ostatni { (kol - kto.len() % kol) as f32 * bok / 2.0 } else { 0.0 };
        let x = wciecie + ((i % kol) as f32 + 0.5) * bok - n.width() as f32 * s / 2.0;
        let y = ((i / kol) as f32 + 0.95) * bok - n.height() as f32 * s;
        ark.draw_pixmap(0, 0, n.as_ref(), &PixmapPaint { quality: FilterQuality::Bicubic, ..Default::default() }, Transform::from_row(s, 0.0, 0.0, s, x, y), None);
    }
    ark.save_png(plik).unwrap();
}

fn main() {
    let folder = std::env::args().nth(1).expect("podaj folder");
    arkusz(format!("{folder}/zwierzaki.png"), 10, 160.0, WSZYSTKIE.iter().map(|g| (g.odmiany[0].1, Stroj::default())).collect());
    fastrand::seed(11);
    let ubrani = ["pies", "kot", "pandka", "krowka", "sowa", "jednorozec", "zyrafa", "pingwin", "tygrys", "krolik", "slon", "zaba", "koala", "smok", "lis", "alpaka"];
    arkusz(format!("{folder}/ubranka.png"), 8, 200.0, ubrani.iter().filter_map(|id| znajdz(id)).map(|g| (g.odmiany[0].1, Stroj::losowy(10))).collect());
    println!("zwierzaków {}, odmian {}, ubranek {}", WSZYSTKIE.len(), WSZYSTKIE.iter().map(|g| g.odmiany.len()).sum::<usize>(), MIEJSCA.iter().map(|m| m.1.len()).sum::<usize>());
}

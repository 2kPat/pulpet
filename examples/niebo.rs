//! Start z nieba bez ruszania pulpitu: `niebo <folder> <id> [tło 0xRRGGBB]` zapisuje klatki PNG co 1/30 s (ekran 1920×1080, prawy dolny róg, pół rozmiaru).
use tiny_skia::{Pixmap, PixmapPaint, Transform};
use zwierzak::{dymek, plotno::*, silnik::*, szkielet::OS, ustawienia::Ustawienia};

struct Pusty;
impl Swiat for Pusty {
    fn okna(&mut self) -> Vec<Okno> { vec![] }
    fn ustaw_okno(&mut self, _: isize, _: f32, _: f32) {}
    fn minimalizuj(&mut self, _: isize) {}
    fn ikony(&mut self) -> Vec<Ikona> { vec![] }
    fn ustaw_ikone(&mut self, _: usize, _: P) {}
    fn ustaw_kursor(&mut self, _: P) {}
}
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let (gniew, znamy) = (a.get(3).map_or(0.0, |g| g.parse().unwrap()), a.len() > 3);
    let ust = Ustawienia { gatunek: a[2].clone(), ..Default::default() };
    let e = Prostokat { x0: 0.0, y0: 0.0, x1: 1920.0, y1: 1080.0 };
    let mut z = Silnik::nowy(ust, Default::default(), 1.0, (900.0, 900.0), (1750.0, 1034.0));
    z.zima = true;
    z.spadnij(0.1, znamy, gniew);
    let (x0, sk) = (1160.0, 0.5);
    for n in 0..200 {
        for _ in 0..2 {
            z.krok(&Wejscie { dt: 1.0 / 60.0, kursor: (700.0, 700.0), lewy: false, bezczynny: 1.0, ekrany: vec![e] }, &mut Pusty);
        }
        let mut pm = Pixmap::new(380, 540).unwrap();
        pm.fill(kolor(0x9CC4DE, 1.0));
        let mut wstaw = |o: &Pixmap, x: f32, y: f32| {
            let f = PixmapPaint { quality: tiny_skia::FilterQuality::Bilinear, ..Default::default() };
            pm.draw_pixmap(0, 0, o.as_ref(), &f, Transform::from_scale(sk, sk).pre_translate(x - x0, y), None);
        };
        let s = z.s;
        let d = z.klatka_domku();
        wstaw(&d, z.domek.0 - (OS + z.lewy_domku()) * s * 1.6, z.domek.1 - ZIEMIA * s * 1.6);
        wstaw(&z.klatka(), z.x - (OS + MARG[0]) * s, z.y - (ZIEMIA + MARG[1]) * s);
        if let Some(t) = z.dymek.as_ref().map(|d| d.tekst.clone()) {
            let b = dymek::rysuj(&t, 1.0, 0.5, None);
            let g = (z.x + 10.0 * s, z.y - (z.czubek() + 5.0) * s);
            let (x, dol) = dymek::miejsce((b.width() as f32, b.height() as f32), g, None, &z.miejsce_dymka(), 1.0);
            wstaw(&b, x, (dol - b.height() as f32).max(2.0));
        }
        pm.save_png(format!("{}/{n:03}.png", a[1])).unwrap();
    }
}

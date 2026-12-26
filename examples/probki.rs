//! Podgląd bez ruszania pulpitu: `probki <plik.png>` rysuje pytanie, literowanie i smutną piosenkę kilku zwierzaków.
use tiny_skia::{Pixmap, PixmapPaint, Transform};
use zwierzak::{dymek, media::*, plotno::*, silnik::*, szkielet::OS, ustawienia::Ustawienia};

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
    let plik = std::env::args().nth(1).unwrap();
    let e = Prostokat { x0: 0.0, y0: 0.0, x1: 1920.0, y1: 1080.0 };
    let mut pm = Pixmap::new(1680, 1300).unwrap();
    pm.fill(kolor(0x9CC4DE, 1.0));
    let mut wstaw = |o: &Pixmap, x: f32, y: f32| pm.draw_pixmap(0, 0, o.as_ref(), &PixmapPaint::default(), Transform::from_translate(x.round(), y.round()), None);
    for (kol, id) in ["pies", "kot", "pandka", "slon", "zolw", "papuga"].into_iter().enumerate() {
        let ust = || Ustawienia { gatunek: id.into(), ..Default::default() };
        let mut z = Silnik::nowy(ust(), Default::default(), 1.0, (900.0, 900.0), (1750.0, 1034.0));
        z.seans.gra = Some(Gra { co: Co::Muzyka, tytul: "Smutny kubek".into(), wykonawca: String::new(), okno: 0 });
        let mut z2 = Silnik::nowy(ust(), Default::default(), 1.0, (900.0, 900.0), (1750.0, 1034.0));
        z2.przeczytaj(["pizza", "wakacje", "śnieg", "projekt", "rodzina", "chmura"][kol].into(), (1200.0, 700.0));
        let mut faza = 0.0f32;
        for n in 0..=36 * 60 {
            faza = (faza + 1.4 / 60.0).fract();
            z.seans.rytm = Some(Rytm { tempo: 1.4, faza });
            for z in [&mut z, &mut z2] {
                z.krok(&Wejscie { dt: 1.0 / 60.0, kursor: (700.0, 200.0), lewy: false, bezczynny: 1.0, ekrany: vec![e] }, &mut Pusty);
            }
            let mut rysuj = |z: &Silnik, rzad: f32| {
                let (x, y) = (140.0 + 280.0 * kol as f32, 250.0 + 260.0 * rzad);
                wstaw(&z.klatka(), x - (OS + MARG[0]) * z.s, y - (ZIEMIA + MARG[1]) * z.s);
                if let Some(d) = &z.dymek {
                    let b = match d.litery {
                        Some(n) => dymek::rysuj_litery(&d.tekst, 1.0, 0.5, n),
                        None => dymek::rysuj(&d.tekst, 1.0, 0.5, z.wybrzmialo()),
                    };
                    wstaw(&b, x - b.width() as f32 / 2.0, (y - z.czubek() * z.s - b.height() as f32 - 6.0).max(y - 250.0));
                }
            };
            match n {
                270 => rysuj(&z2, 0.0),
                1500 => rysuj(&z, 2.0),
                1800 => rysuj(&z, 3.0),
                2160 => rysuj(&z, 4.0),
                _ => {}
            }
            if n == 330 {
                rysuj(&z2, 1.0);
            }
        }
    }
    for (i, (t, nad, napisy)) in [("Oj, przepraszam! Poniosło mnie i poprzestawiały się ikonki. Odłożyć je na miejsce?", None, dymek::TAK_NIE), ("Zima za oknem, a na pulpicie sucho jak latem. Sypniemy trochę śniegu?", Some(true), zwierzak::silnik::WLACZ_SNIEG)].into_iter().enumerate() {
        wstaw(&dymek::rysuj_pytanie(t, 1.0, 0.5, nad, napisy), 20.0 + 400.0 * i as f32, 1190.0);
    }
    pm.save_png(plik).unwrap();
}

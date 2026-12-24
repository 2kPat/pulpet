//! Jazda na łyżwach i rolkach prosto z silnika: `jazda plik.png <gatunek> <1 łyżwy, 2 rolki> [co_ms] [droga] [ziarno]` to 24 klatki od lewej do prawej;
//! `jazda - [klatek] [ziarno]` wypisuje na wyjście surowe klatki RGBA 800×480 (30 na sekundę): pies w łyżwach i kot na rolkach.
use std::io::Write;
use tiny_skia::{Pixmap, PixmapPaint, Transform};
use zwierzak::{plotno::*, silnik::*, szkielet::{OS, Stroj}, ubranka::STOPY, ustawienia::Ustawienia};

struct Pusty;
impl Swiat for Pusty {
    fn okna(&mut self) -> Vec<Okno> {
        vec![]
    }
    fn ustaw_okno(&mut self, _: isize, _: f32, _: f32) {}
    fn minimalizuj(&mut self, _: isize) {}
    fn ikony(&mut self) -> Vec<Ikona> {
        vec![]
    }
    fn ustaw_ikone(&mut self, _: usize, _: P) {}
    fn ustaw_kursor(&mut self, _: P) {}
}
/// Zwierzak ruszający z `x` do `cel`: idzie do domku, którego już tam nie ma, więc na miejscu staje.
fn rusza(id: &str, rozmiar: u32, but: u8, kolor: u8, x: f32, cel: f32, ziarno: u64) -> Silnik {
    fastrand::seed(ziarno);
    let mut stroj = Stroj { buty: true, ..Default::default() };
    stroj.jakie[STOPY] = (but, kolor);
    let ust = Ustawienia { gatunek: id.into(), rozmiar, stroj, ..Default::default() };
    let mut z = Silnik::nowy(ust, Default::default(), 1.0, (x, 700.0), (cel, 696.0));
    krok(&mut z);
    z.do_domku();
    z.zwin_domek(true);
    z
}
fn krok(z: &mut Silnik) {
    z.krok(&Wejscie { dt: 1.0 / 60.0, kursor: (100.0, 100.0), lewy: false, bezczynny: 1.0, ekrany: vec![Prostokat { x0: 0.0, y0: 0.0, x1: 3000.0, y1: 1032.0 }] }, &mut Pusty);
}
/// Rysuje zwierzaka na scenie, której lewy górny róg leży w punkcie `rog` ekranu.
fn na_scene(scena: &mut Pixmap, z: &Silnik, rog: P) {
    let (x, y) = (z.x - (OS + MARG[0]) * z.s - rog.0, z.y - (ZIEMIA + MARG[1]) * z.s - rog.1);
    scena.draw_pixmap(x.round() as i32, y.round() as i32, z.klatka().as_ref(), &PixmapPaint::default(), Transform::identity(), None);
}
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let l = |n: usize, d: f32| a.get(n).map_or(d, |x| x.parse().unwrap());
    if a[0] == "-" {
        let mut pary = [rusza("pies", 200, 1, 3, 100.0, 670.0, 0), rusza("kot", 200, 2, 1, 700.0, 130.0, l(2, 1.0) as u64)];
        let mut wyj = std::io::stdout().lock();
        let mut figury = (0.0f32, 0.0f32, 0.0f32);
        for n in 0..l(1, 150.0) as u32 {
            let mut scena = Pixmap::new(800, 480).unwrap();
            scena.fill(kolor(0xDCEBF5, 1.0));
            let mut p = Plotno::nowe(&mut scena, Transform::identity());
            p.linia(&[(-20.0, 360.0), (820.0, 360.0)], 240.0, 0xF6E7D2);
            for (i, z) in pary.iter_mut().enumerate() {
                if n >= 12 {
                    krok(z);
                    krok(z);
                }
                na_scene(&mut scena, z, (0.0, 700.0 - [212.0, 452.0][i]));
            }
            wyj.write_all(scena.data()).unwrap();
            let (a, b) = (&pary[0].poza, &pary[1].poza);
            figury = (figury.0.max(a.jazda.piruet), figury.1.max(a.jazda.jaskolka), figury.2.max(b.lapki.0));
        }
        eprintln!("piruet {:.1}, jaskółka {:.1}, łapki kota {:.2} (0,7 = podskok, 0,75 = slalom)", figury.0, figury.1, figury.2);
        return;
    }
    let (szer, wys, co) = (220u32, 200u32, l(3, 150.0) / 1000.0);
    let mut z = rusza(&a[1], 150, l(2, 1.0) as u8, 0, 300.0, 300.0 + l(4, 700.0), l(5, 1.0) as u64);
    let mut ark = Pixmap::new(szer * 6, wys * 4).unwrap();
    let mut t = 0.0;
    for n in 0..24u32 {
        while t < co * n as f32 {
            t += 1.0 / 60.0;
            krok(&mut z);
        }
        let mut k = Pixmap::new(szer, wys).unwrap();
        k.fill(kolor(if n % 2 == 0 { 0xD6E7F3 } else { 0x2B3A4A }, 1.0));
        // Podziałka co 50 pikseli ekranu pokazuje, ile przejechał.
        let rog = (z.x - 110.0, z.y - 165.0);
        let mut p = Plotno::nowe(&mut k, Transform::identity());
        for i in 0..6 {
            let x = i as f32 * 50.0 - rog.0.rem_euclid(50.0);
            p.linia(&[(x, 172.0), (x, 180.0)], 2.0, 0x8794A3);
        }
        na_scene(&mut k, &z, rog);
        ark.draw_pixmap((n % 6 * szer) as i32, (n / 6 * wys) as i32, k.as_ref(), &PixmapPaint::default(), Transform::identity(), None);
        let j = &z.poza.jazda;
        println!("{n:2} {:5.2}s x={:6.1} jedzie {:.2} odpych {:.2} hamuje {:.2} piruet {:.2} jaskolka {:.2}", t, z.x, j.ile, j.odpych, j.hamuje, j.piruet, j.jaskolka);
    }
    ark.save_png(&a[0]).unwrap();
}

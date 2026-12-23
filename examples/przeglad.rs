//! Arkusze do oceny ruchu i ubranek, prosto z silnika, bez ruszania pulpitu.
//!   przeglad ubranka plik.png <id> [poza]        – 27 ubranek (rzędy po 9, kolejno jak w `MIEJSCA`); poza: stoi siad sen slupek bieg wisi zly
//!   przeglad ruch plik.png <id> <akcja> [ms albo -] [od_s] [strój 0/1] – 24 klatki co `ms` (domyślnie 60; sztuczka i odruch: cała długość), od lewej do prawej;
//!     kratka na ziemi co 40 px stoi w miejscu, więc widać, czy łapki się ślizgają. Na wyjściu położenie w każdej klatce.
//!     akcje: idzie biegnie siada spi sztuczka inna odruch glaskany upuszczony je pije zabawka0 zabawka1 kursor balwan kula odsniez smutny zly
use tiny_skia::{Paint, Pixmap, PixmapPaint, Rect, Transform};
use zwierzak::{gatunki, plotno::*, silnik::*, szkielet::*, ubranka::*, ustawienia::Ustawienia};

struct Atrapa {
    kursor: P,
}
impl Swiat for Atrapa {
    fn okna(&mut self) -> Vec<Okno> {
        vec![]
    }
    fn ustaw_okno(&mut self, _: isize, _: f32, _: f32) {}
    fn minimalizuj(&mut self, _: isize) {}
    fn ikony(&mut self) -> Vec<Ikona> {
        vec![]
    }
    fn ustaw_ikone(&mut self, _: usize, _: P) {}
    fn ustaw_kursor(&mut self, p: P) {
        self.kursor = p;
    }
}

fn ubrania(plik: &str, id: &str, poza: &str) {
    let g = gatunki::znajdz(id).unwrap();
    let b = Poza { czas: 0.4, patrz: (0.3, 0.0), ..Default::default() };
    let b = match poza {
        "siad" => Poza { siad: 1.0, ..b },
        "sen" => Poza { sen: 1.0, ..b },
        "slupek" => Poza { slupek: 1.0, lapki: (0.8, 0.8), ..b },
        "bieg" => Poza { krok: 0.2, ruch: 1.6, ..b },
        "wisi" => Poza { wisi: 1.0, ..b },
        "zly" => Poza { zlosc: 1.0, ..b },
        _ => b,
    };
    let bok = 192u32;
    let mut ark = Pixmap::new(bok * 9, bok * 3).unwrap();
    ark.fill(kolor(0xD6E7F3, 1.0));
    let rzeczy = MIEJSCA.iter().enumerate().flat_map(|(m, (_, r))| (0..r.len()).map(move |i| (m, i)));
    for (n, (m, i)) in rzeczy.enumerate() {
        let mut stroj = Stroj::default();
        stroj.zaloz(m, i, 0);
        let pm = obraz(bok as f32 / 240.0, |p| rysuj(p, g.postac, &Poza { stroj, ..b }));
        ark.draw_pixmap((n as u32 % 9 * bok) as i32, (n as u32 / 9 * bok) as i32, pm.as_ref(), &PixmapPaint::default(), Transform::identity(), None);
    }
    ark.save_png(plik).unwrap();
}

fn ruch(plik: &str, id: &str, akcja: &str, ms: Option<f32>, od: f32, ubrany: bool) {
    fastrand::seed(3);
    let (szer, wys, ziemia) = (280u32, 290u32, 250.0);
    let e = Prostokat { x0: 0.0, y0: 0.0, x1: 2400.0, y1: 900.0 };
    let stroj = if ubrany { Stroj::PELNY } else { Stroj::default() };
    let ust = Ustawienia { gatunek: id.into(), stroj, snieg: true, ciekawostki: false, zarty: false, lapie_kursor: akcja == "kursor", ..Default::default() };
    let mut z = Silnik::nowy(ust, Default::default(), 1.5, (700.0, 700.0), (2200.0, 880.0));
    z.zima = true;
    let g = gatunki::znajdz(id).unwrap();
    // Bez podanego czasu sztuczka i odruch mieszczą się na arkuszu w całości.
    let ms = ms.unwrap_or(match akcja {
        "sztuczka" => g.postac.sztuczka().1 * 1000.0 / 22.0,
        "odruch" => g.postac.odruch().1 * 1000.0 / 22.0,
        _ => 60.0,
    });
    let mut sw = Atrapa { kursor: (2300.0, 60.0) };
    let mut krok = |z: &mut Silnik, sw: &mut Atrapa, sek: f32| {
        for _ in 0..(sek * 60.0).round() as u32 {
            let we = Wejscie { dt: 1.0 / 60.0, kursor: sw.kursor, lewy: z.trzymany(), bezczynny: 1.0, ekrany: vec![e] };
            z.krok(&we, sw);
        }
    };
    krok(&mut z, &mut sw, 0.5);
    let mut glaszcz = false;
    match akcja {
        "idzie" => z.do_domku(),
        "biegnie" => {
            sw.kursor = (1700.0, 640.0);
            krok(&mut z, &mut sw, 0.02);
            z.zawolaj();
        }
        "siada" | "smutny" | "zly" => (),
        "spi" => z.spij(),
        "sztuczka" => z.popis(),
        "inna" => z.inna_sztuczka(),
        "odruch" => z.odruch(),
        "glaskany" => glaszcz = true,
        "upuszczony" => {
            sw.kursor = (z.x, z.y - 60.0);
            krok(&mut z, &mut sw, 0.02);
            z.chwyc();
            for n in 0..20 {
                sw.kursor = (700.0 + n as f32 * 6.0, 640.0 - n as f32 * 12.0);
                krok(&mut z, &mut sw, 0.034);
            }
            z.pusc();
        }
        "je" => z.daj(g.jedzenie[0], None),
        "pije" => z.daj(g.picie, None),
        "zabawka0" | "zabawka1" => {
            let (r, zab) = g.zabawki[(akcja == "zabawka1") as usize % g.zabawki.len()];
            z.daj(r, Some(zab));
        }
        "kursor" => sw.kursor = (900.0, 660.0),
        "balwan" => z.ulep_balwana(),
        "kula" => { z.tocz_kule(); }
        "odsniez" => { z.odsniez(false); }
        _ => panic!("nieznana akcja {akcja}"),
    }
    let pr = |z: &mut Silnik, sw: &mut Atrapa, sek: f32, krok: &mut dyn FnMut(&mut Silnik, &mut Atrapa, f32)| {
        if glaszcz {
            z.glaszcze(14.0);
        }
        krok(z, sw, sek);
    };
    for _ in 0..(od / 0.05) as u32 {
        pr(&mut z, &mut sw, 0.05, &mut krok);
    }
    let mut ark = Pixmap::new(szer * 6, wys * 4).unwrap();
    ark.fill(kolor(0xD6E7F3, 1.0));
    let mut stare = (z.x, z.y);
    for n in 0..24u32 {
        let (lewa, gora) = ((n % 6 * szer) as f32, (n / 6 * wys) as f32);
        let mut kl = Pixmap::new(szer, wys).unwrap();
        let mut farba = Paint::default();
        farba.set_color(kolor(0x9FB9CC, 1.0));
        let x0 = z.x - szer as f32 / 2.0;
        for i in 0..9 {
            let x = (x0 / 40.0).ceil() * 40.0 - x0 + i as f32 * 40.0;
            kl.fill_rect(Rect::from_xywh(x, ziemia, 1.5, 14.0).unwrap(), &farba, Transform::identity(), None);
        }
        kl.fill_rect(Rect::from_xywh(0.0, ziemia, szer as f32, 1.0).unwrap(), &farba, Transform::identity(), None);
        if let Some(r) = z.rzecz.as_ref().filter(|_| !z.w_rzeczy()) {
            let k = r.klatka(z.s);
            kl.draw_pixmap((r.x - x0 - r.polowa() * z.s) as i32, (r.y - z.y + ziemia - r.z - r.polowa() * z.s) as i32, k.as_ref(), &PixmapPaint::default(), Transform::identity(), None);
        }
        let k = z.klatka();
        kl.draw_pixmap((szer as f32 / 2.0 - (OS + MARG[0]) * z.s) as i32, (ziemia - (ZIEMIA + MARG[1]) * z.s) as i32, k.as_ref(), &PixmapPaint::default(), Transform::identity(), None);
        ark.draw_pixmap(lewa as i32, gora as i32, kl.as_ref(), &PixmapPaint::default(), Transform::identity(), None);
        println!("{n:2}  t={:.2}s  x={:.1} y={:.1}  dx={:.1} dy={:.1}", od + n as f32 * ms / 1000.0, z.x, z.y, z.x - stare.0, z.y - stare.1);
        stare = (z.x, z.y);
        pr(&mut z, &mut sw, ms / 1000.0, &mut krok);
    }
    ark.save_png(plik).unwrap();
}

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let l = |n: usize, d: f32| a.get(n).map_or(d, |x| x.parse().unwrap());
    match a[0].as_str() {
        "ubranka" => ubrania(&a[1], &a[2], a.get(3).map_or("stoi", |s| s)),
        "ruch" => ruch(&a[1], &a[2], &a[3], a.get(4).filter(|x| *x != "-").map(|x| x.parse().unwrap()), l(5, 0.0), l(6, 0.0) > 0.0),
        _ => panic!("ubranka albo ruch"),
    }
}

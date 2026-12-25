//! Arkusze do oceny ruchu i ubranek, prosto z silnika, bez ruszania pulpitu.
//!   przeglad ubranka plik.png <id> [poza]        – 34 ubranka (rzędy po 9, kolejno jak w `MIEJSCA`); poza: stoi siad sen slupek bieg wisi zly
//!   przeglad tyl plik.png <id>                    – od tyłu z popcornem i w słuchawkach
//!   przeglad odmiany plik.png <id>                – każda odmiana z przodu, od tyłu i przy kubełku
//!   przeglad taniec plik.png <id>                 – własny taniec, klatka co 1/3 uderzenia
//!   przeglad ruch plik.png <id> <akcja> [ms albo -] [od_s] [strój 0/1] – 24 klatki co `ms` (domyślnie 60; sztuczka i odruch: cała długość), od lewej do prawej;
//!     kratka na ziemi co 40 px stoi w miejscu, więc widać, czy łapki się ślizgają. Na wyjściu położenie w każdej klatce.
//!     akcje: idzie biegnie siada spi sztuczka inna odruch glaskany upuszczony je pije zabawka0 zabawka1 kursor balwan kula odsniez smutny zly film muzyka (120/min)
//!     uczucia: machany duma zawroty ostrozny zaskoczenie ciekawosc poslizg wstyd tesknota tylem przytula rozespanie dosc jeszcze
use tiny_skia::{Paint, Pixmap, PixmapPaint, Rect, Transform};
use zwierzak::{gatunki, plotno::*, silnik::*, szkielet::*, tyl::{kubelek_przod, kubelek_wnetrze}, ubranka::*, ustawienia::Ustawienia};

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
        "tyl" => Poza { tyl: 1.0, ..b },
        "sluchawki" => Poza { sluchawki: 1.0, ..b },
        _ => b,
    };
    let bok = 192u32;
    let mut ark = Pixmap::new(bok * 9, bok * 4).unwrap();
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

/// Tył i słuchawki: spokojnie, sięga, przy pyszczku, chrupie, ubrany | słuchawki spadają, z przodu na stojąco i siedząco, z tyłu, w stroju, w czapce.
fn tyl(plik: &str, id: &str) {
    let g = gatunki::znajdz(id).unwrap();
    let b = Poza { czas: 0.4, siad: 1.0, tyl: 1.0, ..Default::default() };
    let s = Poza { czas: 0.4, sluchawki: 1.0, patrz: (0.3, 0.0), ..Default::default() };
    let w = |r: &[(usize, usize)]| {
        let mut s = Stroj::default();
        r.iter().for_each(|(m, i)| s.zaloz(*m, *i, 0));
        s
    };
    let pozy = [
        b, Poza { siega: (0.55, 0.0), ..b }, Poza { siega: (1.0, 0.0), pysk: 0.6, ..b }, Poza { siega: (1.0, 1.0), pysk: 1.0, ..b }, Poza { stroj: Stroj::PELNY, ..b }, Poza { stroj: Stroj::PELNY, siega: (1.0, 0.3), ..b },
        Poza { sluchawki: 0.5, ..s }, s, Poza { siad: 1.0, glowa: (5.0, 3.0, 8.0), radosc: 1.0, ..s }, Poza { sluchawki: 1.0, ..b }, Poza { stroj: Stroj::PELNY, siad: 1.0, ..s }, Poza { stroj: w(&[(GLOWA, 0), (SZYJA, 1)]), sluchawki: 1.0, ..b },
    ];
    let bok = 270u32;
    let mut ark = Pixmap::new(bok * 6, bok * 2).unwrap();
    ark.fill(kolor(0xD6E7F3, 1.0));
    for (n, z) in pozy.iter().enumerate() {
        let pm = obraz(bok as f32 / 240.0, |p| {
            z_kubelkiem(p, g.postac, z, z.tyl > 0.5 && n < 6);
        });
        ark.draw_pixmap((n as u32 % 6 * bok) as i32, (n as u32 / 6 * bok) as i32, pm.as_ref(), &PixmapPaint::default(), Transform::identity(), None);
    }
    ark.save_png(plik).unwrap();
}

/// Każda odmiana: z przodu, od tyłu i jak sięga.
fn odmiany(plik: &str, id: &str) {
    let o = gatunki::znajdz(id).unwrap().odmiany;
    let bok = 210u32;
    let mut ark = Pixmap::new(bok * o.len().max(1) as u32, bok * 3).unwrap();
    ark.fill(kolor(0xD6E7F3, 1.0));
    for (n, (nazwa, k)) in o.iter().enumerate() {
        println!("{n} {nazwa}");
        let b = Poza { czas: 0.4, siad: 1.0, ..Default::default() };
        for (i, z) in [b, Poza { tyl: 1.0, ..b }, Poza { tyl: 1.0, siega: (0.9, 0.0), pysk: 0.5, ..b }].iter().enumerate() {
            let pm = obraz(bok as f32 / 240.0, |p| {
                z_kubelkiem(p, *k, z, z.tyl > 0.5);
            });
            ark.draw_pixmap((n as u32 * bok) as i32, (i as u32 * bok) as i32, pm.as_ref(), &PixmapPaint::default(), Transform::identity(), None);
        }
    }
    ark.save_png(plik).unwrap();
}
/// Własny taniec: 24 klatki co 1/3 uderzenia, czyli osiem uderzeń.
fn taniec(plik: &str, id: &str) {
    let g = gatunki::znajdz(id).unwrap();
    let (w, h) = (230u32, 220u32);
    let mut ark = Pixmap::new(w * 6, h * 4).unwrap();
    ark.fill(kolor(0xD6E7F3, 1.0));
    for n in 0..24u32 {
        let b = n as f32 / 3.0;
        let mut z = Poza { czas: 0.4 + b / 2.0, sluchawki: 1.0, ..Default::default() };
        let u = g.postac.ruch_tanca(b, &mut z).expect("brak własnego tańca");
        let pm = obraz_z(0.75, [30.0, 40.0, 30.0, 10.0], |p| {
            u.zastosuj(p);
            rysuj(p, g.postac, &z);
        });
        ark.draw_pixmap((n % 6 * w) as i32, (n / 6 * h) as i32, pm.as_ref(), &PixmapPaint::default(), Transform::identity(), None);
    }
    ark.save_png(plik).unwrap();
}

/// Wszystkie gatunki siedzące tyłem i oglądające się na nas: goły, w stroju i w okularach z szalikiem.
fn do_nas(plik: &str) {
    let bok = 150u32;
    let g: Vec<_> = gatunki::gotowe().collect();
    let mut ark = Pixmap::new(bok * 15, bok * g.len().div_ceil(5) as u32).unwrap();
    ark.fill(kolor(0xD6E7F3, 1.0));
    let mut szalik = Stroj::default();
    szalik.zaloz(SZYJA, 0, 0);
    szalik.zaloz(GLOWA, 3, 0);
    for (n, g) in g.iter().enumerate() {
        let b = Poza { czas: 0.4, siad: 1.0, tyl: 1.0, obejrzy: 1.0, ..Default::default() };
        for (i, z) in [b, Poza { stroj: Stroj::PELNY, radosc: 1.0, ..b }, Poza { stroj: szalik, smutek: 1.0, ..b }].iter().enumerate() {
            let pm = obraz(bok as f32 / 240.0, |p| rysuj(p, g.postac, z));
            ark.draw_pixmap((n as u32 % 5 * 3 + i as u32) as i32 * bok as i32, (n as u32 / 5 * bok) as i32, pm.as_ref(), &PixmapPaint::default(), Transform::identity(), None);
        }
    }
    ark.save_png(plik).unwrap();
}
/// Zwierzak między wnętrzem kubełka a jego przednią ścianką, jak w silniku.
fn z_kubelkiem(p: &mut Plotno, k: &dyn Postac, z: &Poza, jest: bool) {
    let z = &if k.je_popcorn() == zwierzak::tyl::Je::Pysk { Poza { schyla: z.schyla.max(z.siega.0 * (1.0 - z.siega.1)), siega: (0.0, 0.0), ..*z } } else { *z };
    if jest {
        kubelek_wnetrze(p, 1.0);
    }
    rysuj(p, k, z);
    if jest {
        kubelek_przod(p);
    }
}

/// Wszystkie gatunki na jednym arkuszu: sięga łapką, niesie ziarno, schyla się pyszczkiem.
fn wszystkie(plik: &str) {
    let bok = 150u32;
    let g: Vec<_> = gatunki::gotowe().collect();
    let mut ark = Pixmap::new(bok * 12, bok * g.len().div_ceil(4) as u32).unwrap();
    ark.fill(kolor(0xD6E7F3, 1.0));
    for (n, g) in g.iter().enumerate() {
        let b = Poza { czas: 0.4, siad: 1.0, ..Default::default() };
        let b = Poza { tyl: 1.0, ..b };
        for (i, z) in [Poza { siega: (1.0, 0.0), ..b }, Poza { siega: (1.0, 0.5), ..b }, Poza { schyla: 0.95, ..b }].iter().enumerate() {
            let pm = obraz(bok as f32 / 240.0, |p| {
                z_kubelkiem(p, g.postac, z, true);
            });
            ark.draw_pixmap((n as u32 % 4 * 3 + i as u32) as i32 * bok as i32, (n as u32 / 4 * bok) as i32, pm.as_ref(), &PixmapPaint::default(), Transform::identity(), None);
        }
        print!("{} ", g.id);
    }
    ark.save_png(plik).unwrap();
}

fn ruch(plik: &str, id: &str, akcja: &str, ms: Option<f32>, od: f32, ubrany: bool) {
    fastrand::seed(3);
    let (szer, wys, ziemia) = (280u32, 290u32, 250.0);
    let e = Prostokat { x0: 0.0, y0: 0.0, x1: 2400.0, y1: 900.0 };
    let stroj = if ubrany { Stroj::PELNY } else { Stroj::default() };
    let ust = Ustawienia { gatunek: id.into(), stroj, snieg: true, ciekawostki: false, zarty: false, lapie_kursor: akcja.starts_with("kursor"), ..Default::default() };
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
    let mut takt = 0.0f32;
    let zlapal = std::cell::Cell::new(false);
    let mut krok = |z: &mut Silnik, sw: &mut Atrapa, sek: f32| {
        for _ in 0..(sek * 60.0).round() as u32 {
            // Udawana piosenka: 120 uderzeń na minutę.
            takt += 1.0 / 30.0;
            z.seans.rytm = (akcja == "muzyka").then_some(zwierzak::media::Rytm { tempo: 2.0, faza: takt % 1.0 });
            if zlapal.get() && akcja == "kursor_zly" {
                sw.kursor.0 += if takt % 0.66 < 0.33 { 24.0 } else { -24.0 };
            }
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
        "siada" | "smutny" => (),
        "zly" => z.zdenerwuj(),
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
        "je" | "pije" => {
            z.daj(if akcja == "je" { g.jedzenie[0] } else { g.picie }, None);
            sw.kursor = (z.x + 170.0, z.y - 40.0);
            krok(&mut z, &mut sw, 0.1);
            z.rzuc();
        }
        "zabawka0" | "zabawka1" => {
            let (r, zab) = g.zabawki[(akcja == "zabawka1") as usize % g.zabawki.len()];
            z.daj(r, Some(zab));
            sw.kursor = (z.x + 170.0, z.y - 40.0);
            krok(&mut z, &mut sw, 0.1);
            z.rzuc();
        }
        // Czeka, aż złapie; `kursor_zly` dodatkowo szarpie się z ręką właściciela.
        "kursor" | "kursor_zly" => {
            for n in 0..200 {
                if akcja == "kursor_zly" && n % 20 == 0 {
                    z.zdenerwuj();
                }
                let p = (z.x + if n % 2 == 0 { 150.0 } else { 154.0 }, z.y - 60.0);
                sw.kursor = p;
                for _ in 0..5 {
                    krok(&mut z, &mut sw, 0.5);
                }
                if sw.kursor != p {
                    zlapal.set(true);
                    break;
                }
            }
        }
        "balwan" => z.ulep_balwana(),
        "kula" => { z.tocz_kule(); }
        // `Trzepietrue`, `Trzepiefalse`, `Zerkatrue`: zaczyna podgląd od tego gestu.
        "film" | "Trzepietrue" | "Trzepiefalse" | "Zerkatrue" => z.razem(zwierzak::media::Co::Film),
        "muzyka" => z.razem(zwierzak::media::Co::Muzyka),
        "odsniez" => { z.odsniez(false); }
        // Mocno machany w ręce i puszczony: tak samo zrobiłby to człowiek.
        "machany" => {
            z.chwyc();
            for n in 0..75 {
                sw.kursor = (700.0 + 170.0 * (n as f32 * 0.45).sin(), 560.0);
                krok(&mut z, &mut sw, 0.034);
            }
            z.pusc();
        }
        _ => {
            sw.kursor = (z.x + 82.0 * z.s, z.y - 92.0 * z.s);
            krok(&mut z, &mut sw, 0.02);
            assert!(z.pokaz_uczucie(akcja), "nieznana akcja {akcja}");
        }
    }
    let pr = |z: &mut Silnik, sw: &mut Atrapa, sek: f32, krok: &mut dyn FnMut(&mut Silnik, &mut Atrapa, f32)| {
        if glaszcz {
            z.glaszcze(14.0);
        }
        krok(z, sw, sek);
    };
    if akcja.ends_with("true") || akcja.ends_with("false") {
        while z.gest_seansu() != akcja {
            krok(&mut z, &mut sw, 0.05);
        }
    }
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
        "tyl" => tyl(&a[1], &a[2]),
        "dymek" => {
            // Napisy do piosenki w trzech chwilach: nic, połowa, całość.
            let mut ark = Pixmap::new(1300, 160).unwrap();
            ark.fill(kolor(0xD6E7F3, 1.0));
            for (i, ile) in [0, a[2].split_whitespace().count() / 2, 99].into_iter().enumerate() {
                let pm = zwierzak::dymek::rysuj(&a[2], 1.25, 0.5, Some(ile));
                ark.draw_pixmap(i as i32 * 430 + 10, 10, pm.as_ref(), &PixmapPaint::default(), Transform::identity(), None);
            }
            ark.save_png(&a[1]).unwrap();
        }
        "wszystkie" => wszystkie(&a[1]),
        "do_nas" => do_nas(&a[1]),
        "odmiany" => odmiany(&a[1], &a[2]),
        "taniec" => taniec(&a[1], &a[2]),
        "ruch" => ruch(&a[1], &a[2], &a[3], a.get(4).filter(|x| *x != "-").map(|x| x.parse().unwrap()), l(5, 0.0), l(6, 0.0) > 0.0),
        _ => panic!("ubranka albo ruch"),
    }
}

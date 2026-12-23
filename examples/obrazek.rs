//! Cała scena z obrazkiem zza krawędzi ekranu, prosto z silnika, bez ruszania pulpitu.
//!   obrazek plik.png <id zwierzaka> [nr obrazka z listy, -1 = losowy] [strona -1/1] [mnożnik ekranu] [strój 0/1]
//!   obrazek przedrostek <id> <nr> <strona> <mnożnik> <strój> film   – każda klatka do osobnego pliku, 12 na sekundę
//! 20 klatek: podchodzi, zagląda, grzebie, ciągnie, pokazuje, a w ostatnim rzędzie kopie. Ciemny pas to już za ekranem.
use tiny_skia::{Paint, Pixmap, PixmapPaint, Rect, Transform};
use zwierzak::{dymek, obrazki, plotno::*, silnik::*, szkielet::*, ustawienia::Ustawienia};

struct Atrapa;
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
    fn ustaw_kursor(&mut self, _: P) {}
}

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let l = |n: usize, d: f32| a.get(n).map_or(d, |x| x.parse().unwrap());
    let (nr, n, dpi) = (l(2, -1.0), l(3, 1.0), l(4, 1.0));
    fastrand::seed(3);
    let e = Prostokat { x0: 0.0, y0: 0.0, x1: 1920.0, y1: 1032.0 };
    // Drugi monitor zasłania niechcianą krawędź.
    let sasiad = Prostokat { x0: e.x0 - n * 1920.0, x1: e.x1 - n * 1920.0, ..e };
    let brzeg = if n > 0.0 { e.x1 } else { e.x0 };
    let stroj = if l(5, 0.0) > 0.0 { Stroj::PELNY } else { Stroj::default() };
    let ust = Ustawienia { gatunek: a[1].clone(), stroj, ciekawostki: false, zarty: false, domek: false, ..Default::default() };
    let mut worki = zwierzak::teksty::Worki::new();
    if nr >= 0.0 {
        worki.insert(format!("obrazki{}", obrazki::LISTA.len()), vec![nr as u16]);
    }
    let mut z = Silnik::nowy(ust, worki, dpi, (brzeg - n * 330.0 * dpi, 700.0), (960.0, 1000.0));
    let krok = |z: &mut Silnik, sek: f32| {
        for _ in 0..(sek * 60.0).round() as u32 {
            z.krok(&Wejscie { dt: 1.0 / 60.0, kursor: (960.0, 300.0), lewy: false, bezczynny: 1.0, ekrany: vec![e, sasiad] }, &mut Atrapa);
        }
    };
    krok(&mut z, 0.1);
    let start = std::time::Instant::now();
    assert!(z.wyciagnij_obrazek());
    println!("rozpakowanie: {:?}", start.elapsed());
    for _ in 0..1500 {
        if (brzeg - z.x).abs() < 116.0 * z.s {
            break;
        }
        krok(&mut z, 0.017);
    }
    let (film, czubek) = (a.len() > 6, z.czubek());
    let (szer, wys, zaekranem) = ((if film { 800.0 } else { 560.0 } * dpi) as u32, (if film { 370.0 } else { 330.0 } * dpi) as u32, 26.0);
    let mut ark = Pixmap::new(szer * 5, wys * 4).unwrap();
    let mut czasy = vec![0.0, 0.4, 0.9, 1.5, 2.6, 3.5, 3.75, 4.1, 4.5, 5.3, 6.12, 6.3, 6.45, 6.8, 9.5, 12.0, 12.36, 12.46, 12.56, 12.75];
    if film {
        czasy = (0..168).map(|i| i as f32 / 12.0).collect();
    }
    let mut teraz = 0.0;
    for (i, t) in czasy.into_iter().enumerate() {
        if i == if film { 150 } else { 16 } {
            z.klik_obrazka();
        }
        krok(&mut z, t - teraz);
        teraz = t;
        let mut kl = Pixmap::new(szer, wys).unwrap();
        kl.fill(kolor(0xD6E7F3, 1.0));
        let x0 = if n > 0.0 { brzeg + zaekranem - szer as f32 } else { brzeg - zaekranem };
        let y0 = 700.0 - wys as f32 + 18.0;
        let mut poloz = |pm: &Pixmap, x: f32, y: f32, krycie: f32| {
            let farba = PixmapPaint { opacity: krycie, ..Default::default() };
            kl.draw_pixmap((x - x0).round() as i32, (y - y0).round() as i32, pm.as_ref(), &farba, Transform::identity(), None);
        };
        if let Some((pm, (x, y))) = z.klatka_obrazka() {
            assert!(x >= e.x0 && x + pm.width() as f32 <= e.x1, "wystaje za ekran");
            poloz(&pm, x, y, 1.0);
        }
        poloz(&z.klatka(), z.x - (OS + MARG[0]) * z.s, z.y - (ZIEMIA + MARG[1]) * z.s, 1.0);
        if let Some(d) = &z.dymek {
            // Jak `krok_dymka` w okna.rs.
            let (g, m) = ((z.x + 10.0 * z.s, z.y - (czubek + 5.0) * z.s), z.miejsce_dymka());
            let w = dymek::rysuj(&d.tekst, dpi, 0.5, None).width() as f32;
            let x = (g.0 - w / 2.0).clamp(m.x0 + 4.0, m.x1 - w - 4.0);
            let pm = dymek::rysuj(&d.tekst, dpi, (g.0 - x) / w, None);
            poloz(&pm, x, g.1 - pm.height() as f32, (d.zostalo / 0.2).clamp(0.0, 1.0));
        }
        let mut farba = Paint::default();
        farba.set_color(kolor(0x2B3440, 1.0));
        let x = if n > 0.0 { szer as f32 - zaekranem } else { 0.0 };
        kl.fill_rect(Rect::from_xywh(x, 0.0, zaekranem, wys as f32).unwrap(), &farba, Transform::identity(), None);
        farba.set_color(kolor(0x9FB9CC, 1.0));
        kl.fill_rect(Rect::from_xywh(0.0, wys as f32 - 1.0, szer as f32, 1.0).unwrap(), &farba, Transform::identity(), None);
        if film {
            kl.save_png(format!("{}{i:03}.png", a[0])).unwrap();
            continue;
        }
        ark.draw_pixmap(((i as u32 % 5) * szer) as i32, ((i as u32 / 5) * wys) as i32, kl.as_ref(), &PixmapPaint::default(), Transform::identity(), None);
    }
    if !film {
        ark.save_png(&a[0]).unwrap();
    }
}

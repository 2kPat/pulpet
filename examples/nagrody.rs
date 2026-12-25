//! nagrody plik.png [id ...] – pięć nagród za przyjaźń na różnych zwierzakach i w różnych pozach
//! nagrody uciecia           – czy na którymś gatunku wystają poza płótno bardziej niż kapelusz maga
use tiny_skia::{Pixmap, PixmapPaint, Transform};
use zwierzak::{gatunki, plotno::*, szkielet::*, ubranka::*};

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    if a[0] == "uciecia" {
        return uciecia();
    }
    let ids: Vec<&str> = if a.len() > 1 { a[1..].iter().map(|s| s.as_str()).collect() } else { vec!["pies", "krolik", "papuga", "slon", "alpaka", "zaba"] };
    let rzeczy: Vec<_> = MIEJSCA.iter().enumerate().flat_map(|(m, (_, r))| r.iter().enumerate().filter(|x| x.1.od > 0).map(move |(i, _)| (m, i))).collect();
    let b = Poza { czas: 0.4, patrz: (0.3, 0.0), ..Default::default() };
    let pozy = [b, Poza { sen: 1.0, ..b }, Poza { siad: 1.0, tyl: 1.0, ..b }];
    let bok = 150u32;
    let mut ark = Pixmap::new(bok * (rzeczy.len() * pozy.len()) as u32, bok * ids.len() as u32).unwrap();
    ark.fill(kolor(0xD6E7F3, 1.0));
    for (y, id) in ids.iter().enumerate() {
        let g = gatunki::znajdz(id).unwrap();
        for (n, (z, (m, i))) in pozy.iter().flat_map(|z| rzeczy.iter().map(move |r| (z, *r))).enumerate() {
            let mut stroj = Stroj::default();
            stroj.zaloz(m, i, 0);
            let pm = obraz(bok as f32 / 240.0, |p| rysuj(p, g.postac, &Poza { stroj, ..*z }));
            ark.draw_pixmap((n as u32 * bok) as i32, (y as u32 * bok) as i32, pm.as_ref(), &PixmapPaint::default(), Transform::identity(), None);
        }
    }
    ark.save_png(&a[0]).unwrap();
}

fn uciecia() {
    let na_brzegu = |k: &dyn Postac, m, i| {
        let mut stroj = Stroj::default();
        stroj.zaloz(m, i, 0);
        (0..12).map(|n| {
            let t = n as f32 / 12.0;
            let b = Poza { czas: t * 7.0, stroj, ..Default::default() };
            [b, Poza { krok: t, ruch: 1.6, radosc: 1.0, ..b }, Poza { siad: 1.0, radosc: t, ..b }, Poza { siad: 1.0, tyl: 1.0, ..b }, Poza { sen: 1.0, ..b }, Poza { slupek: 1.0, ..b }].iter().map(|z| {
                let pm = obraz(0.5, |p| rysuj(p, k, z));
                let (w, px) = (pm.width() as usize, pm.pixels());
                (0..w).flat_map(|j| [j, (w - 1) * w + j, j * w, j * w + w - 1]).filter(|q| px[*q].alpha() > 90).count()
            }).max().unwrap()
        }).max().unwrap()
    };
    std::thread::scope(|s| {
        for czesc in gatunki::WSZYSTKIE.chunks(8) {
            s.spawn(move || {
                for g in czesc {
                    let k = g.odmiany[0].1;
                    let wzor = na_brzegu(k, GLOWA, 4);
                    for (m, (_, r)) in MIEJSCA.iter().enumerate() {
                        for (i, r) in r.iter().enumerate().filter(|x| x.1.od > 0) {
                            let ile = na_brzegu(k, m, i);
                            if ile > wzor.max(2) {
                                println!("{} {}: {ile} (kapelusz {wzor})", g.id, r.nazwa);
                            }
                        }
                    }
                }
            });
        }
    });
    println!("sprawdzone");
}

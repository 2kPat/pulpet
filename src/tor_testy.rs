//! Udawane rysowanie: setki krzywych torów i setki zwykłych rysunków przechodzą tę samą drogę co kreski z ołówka.
use super::super::testy::{Atrapa, EKRANY};
use super::*;
use crate::rysunek::{self, Kreska};

fn drzyj(p: &[P], ile: f32) -> Vec<P> {
    // Ręka pływa powoli, a nie skacze co piksel.
    let (f, g) = (los(0.0, 6.0), los(0.0, 6.0));
    let g2 = gesto(p);
    let d: Vec<P> = g2.iter().enumerate().map(|(i, p)| (p.0 + ile * (i as f32 * 0.09 + f).sin(), p.1 + ile * (i as f32 * 0.07 + g).sin())).collect();
    d.into_iter().step_by(2).collect()
}
/// Jedna przeszkoda stojąca na `y` albo wisząca; zwraca kreski i szerokość.
fn przeszkoda(rodzaj: u8, x: f32, y: f32, s: f32) -> (Vec<Vec<P>>, f32) {
    let h = los(50.0, 150.0) * s;
    let w = los(60.0, 140.0) * s;
    match rodzaj {
        // Pionowa kreska.
        0 => (vec![vec![(x, y), (x + los(-8.0, 8.0) * s, y - h)]], 0.0),
        // Płotek: odwrócone U.
        1 => { let w = w * 0.5; (vec![vec![(x, y), (x, y - h), (x + w, y - h), (x + w, y)]], w) }
        // Trójkąt.
        2 => (vec![vec![(x, y), (x + w / 2.0, y - h), (x + w, y), (x, y)]], w),
        // Górka łukiem.
        3 => (vec![(0..=20).map(|i| { let k = i as f32 / 20.0; (x + w * k, y - h * (k * PI).sin()) }).collect()], w),
        // Pudełko.
        4 => (vec![vec![(x, y), (x, y - h), (x + w, y - h), (x + w, y), (x, y)]], w),
        // Półka wisząca na różnej wysokości.
        5 => { let q = y - los(60.0, 260.0) * s; (vec![vec![(x, q), (x + w, q + los(-6.0, 6.0) * s)]], w) }
        // Krzyżyk.
        6 => { let w = 60.0 * s; (vec![vec![(x, y), (x + w, y - w)], vec![(x + w, y), (x, y - w)]], w) }
        // Płotek z dwóch nóg i poprzeczki, trzema kreskami.
        _ => { let w = w * 0.6; (vec![vec![(x, y), (x, y - h)], vec![(x + w, y), (x + w, y - h)], vec![(x - 6.0, y - h * 0.8), (x + w + 6.0, y - h * 0.8)]], w) }
    }
}
/// Losowy tor na ekranie testowym.
fn tor(rodzaj: u8, s: f32) -> Vec<Vec<P>> {
    let n = 3 + fastrand::usize(..5);
    let y = los(560.0, 960.0);
    let mut x = los(60.0, 260.0);
    let mut v = vec![];
    match rodzaj {
        // Wieża z półek.
        8 => {
            let mut y = los(820.0, 940.0);
            let sr = los(500.0, 1300.0);
            for i in 0..n.min(5) {
                let (w, dx) = (los(90.0, 160.0) * s, los(40.0, 150.0) * s);
                let x = sr + if i % 2 == 0 { -dx } else { dx };
                v.push(vec![(x - w / 2.0, y), (x + w / 2.0, y + los(-5.0, 5.0))]);
                y -= los(100.0, 170.0) * s;
            }
        }
        // Pasmo gór jedną kreską.
        9 => {
            let mut k = vec![(x, y)];
            for _ in 0..n {
                let w = los(70.0, 130.0) * s;
                k.extend([(x + w * 0.5, y - los(60.0, 150.0) * s), (x + w, y - los(0.0, 12.0) * s)]);
                x += w;
            }
            v.push(k);
        }
        _ => {
            let od = x;
            for _ in 0..n {
                let r = if rodzaj == 10 || rodzaj == 11 { fastrand::u8(..8) } else { rodzaj };
                let (k, w) = przeszkoda(r, x, y + if rodzaj == 11 { 0.0 } else { los(-14.0, 14.0) * s }, s);
                v.extend(k);
                x += w + los(75.0, 230.0) * s;
                if x > 1700.0 { break; }
            }
            if rodzaj == 11 {
                v.insert(0, vec![(od - 60.0 * s, y), (x, y + los(-6.0, 6.0) * s)]);
            }
        }
    }
    v.into_iter().map(|k| drzyj(&k, 1.6 * s)).collect()
}
fn krok(z: &mut Silnik, b: &mut Atrapa, kursor: P, lewy: bool) {
    z.krok(&Wejscie { dt: 1.0 / 60.0, kursor, lewy, bezczynny: 0.0, ekrany: EKRANY.to_vec() }, b);
}
fn przez(z: &mut Silnik, b: &mut Atrapa, sekund: f32) {
    (0..(sekund * 60.0) as u32).for_each(|_| krok(z, b, (100.0, 100.0), false));
}
fn silnik(g: &str, rozmiar: u32, graw: bool) -> (Silnik, Atrapa) {
    let ziarno = fastrand::get_seed();
    let u = Ustawienia { gatunek: g.into(), rozmiar, grawitacja: graw, domek: false, ..Default::default() };
    let mut z = Silnik::nowy(u, Worki::new(), 1.0, (los(150.0, 1700.0), 1000.0), (1700.0, 1020.0));
    z.zacznij(Stan::Siedzi, 5.0);
    let mut b = Atrapa::default();
    przez(&mut z, &mut b, 0.6);
    fastrand::seed(ziarno ^ 0x5bd1);
    (z, b)
}
fn narysuj(z: &mut Silnik, kreski: &[Vec<P>]) -> Vec<Option<&'static str>> {
    let k: Vec<Kreska> = kreski.iter().map(|p| Kreska { p: p.clone(), kolor: 0 }).collect();
    // Wczytanie wzorców trwa, więc raz na wszystkie próby.
    static WZORCE: std::sync::LazyLock<rysunek::Wzorce> = std::sync::LazyLock::new(|| rysunek::Wzorce::wczytaj(&rysunek::WBUDOWANE));
    let v = rysunek::podziel(&WZORCE, &k, 1.0);
    let co = v.iter().map(|r| r.1.map(|c| RZECZY[c].0)).collect();
    for (k, co) in v {
        z.dodaj_dorysowany(k, co, &[]);
    }
    z.kreski_zmienione();
    co
}
const RODZAJE: [&str; 12] = ["kreski", "płotki", "trójkąty", "górki", "pudełka", "półki", "krzyżyki", "bramki", "wieża", "góry", "mieszany", "z ziemią"];

/// Domyślnie szybka próbka; `ILE=60` z optymalizacją to pełna seria.
fn ile(domyslnie: u64) -> u64 {
    std::env::var("ILE").map_or(domyslnie, |v| v.parse().unwrap())
}
#[test]
fn rozpoznaje_narysowane_tory() {
    let ile = ile(6);
    let mut raport = vec![];
    let (mut dobrze, mut razem) = (0, 0);
    for r in 0..RODZAJE.len() as u8 {
        let (mut ok, mut zle) = (0, std::collections::BTreeMap::<String, u32>::new());
        for n in 0..ile {
            fastrand::seed(n * 97 + r as u64);
            let (mut z, _) = silnik("pies", [110, 150, 200][n as usize % 3], n % 2 == 0);
            let k = tor(r, z.s);
            if z.w_pulapce() { continue; }
            let co = narysuj(&mut z, &k);
            if z.tor.is_some() { ok += 1 } else { *zle.entry(format!("{co:?}").replace("Some", "")).or_default() += 1; if std::env::var("OPIS").is_ok() { println!("{} {n} s={:.2} {co:?} {:?} {:?}", RODZAJE[r as usize], z.s, z.stan, k.iter().map(|k| { let p = Przeszkoda::nowa(k.clone(), true, 0); (p.a.0 as i32, p.a.1 as i32, p.b.0 as i32, p.b.1 as i32) }).collect::<Vec<_>>()); } }
        }
        dobrze += ok;
        razem += ile;
        raport.push(format!("{}: {ok}/{ile} {:?}", RODZAJE[r as usize], zle.iter().take(5).collect::<Vec<_>>()));
    }
    println!("{}\nrazem {dobrze}/{razem}", raport.join("\n"));
    assert!(dobrze * 100 >= razem * 95);
}
/// Zwykłe rysunki, bazgroły, litery i deszcz to nie tory.
#[test]
fn zwykle_rysunki_to_nie_tor() {
    let probki: Vec<(usize, Vec<Vec<P>>)> = rysunek::WBUDOWANE.lines().filter_map(rysunek::wczytaj_wiersz).collect();
    let ile = ile(12);
    let mut falszywe = std::collections::BTreeMap::<&str, (u32, u32, String)>::new();
    for n in 0..9 * ile {
        fastrand::seed(n * 31 + 7);
        let (mut z, _) = silnik("pies", 150, n % 2 == 0);
        let s = z.s;
        let wstaw = |k: &[Vec<P>], x: f32, y: f32, w: f32| -> Vec<Vec<P>> {
            let (a, b) = k.iter().flatten().fold(((f32::MAX, f32::MAX), (f32::MIN, f32::MIN)), |(a, b), p| ((a.0.min(p.0), a.1.min(p.1)), (b.0.max(p.0), b.1.max(p.1))));
            let m = w / (b.0 - a.0).max(b.1 - a.1).max(0.01);
            k.iter().map(|k| drzyj(&k.iter().map(|p| (x + (p.0 - a.0) * m, y - (b.1 - p.1) * m)).collect::<Vec<_>>(), 1.5)).collect()
        };
        let kol = |ile: usize, w: f32| -> Vec<Vec<P>> { let mut x = los(80.0, 200.0); let y = los(500.0, 900.0); (0..ile).flat_map(|_| { let p = &probki[fastrand::usize(..probki.len())]; let v = wstaw(&p.1, x, y, w); x += w + los(50.0, 120.0); v }).collect() };
        let (co, k): (&str, Vec<Vec<P>>) = match n % 9 {
            0 => ("jeden rysunek", kol(1, 260.0)),
            1 => ("dwa rysunki", kol(2, 200.0)),
            2 => ("cztery rysunki", kol(4, 170.0)),
            // Domek jest bryłą na długiej kresce.
            3 => { let (x, y, w) = (los(200.0, 900.0), 900.0, 320.0 * s / 0.625); ("dom na ziemi", vec![vec![(x - 80.0, y), (x + w + 80.0, y)], vec![(x, y), (x, y - w * 0.7), (x + w, y - w * 0.7), (x + w, y)], vec![(x - 10.0, y - w * 0.7), (x + w / 2.0, y - w * 1.1), (x + w + 10.0, y - w * 0.7)], vec![(x + 90.0, y), (x + 90.0, y - 110.0), (x + 150.0, y - 110.0), (x + 150.0, y)]]) }
            4 => ("bazgroły", vec![(0..60).map(|_| (los(500.0, 900.0), los(500.0, 800.0))).collect()]),
            5 => { let (x, y, h) = (los(200.0, 800.0), los(400.0, 800.0), los(50.0, 90.0)); ("litery", (0..5).flat_map(|i| { let x = x + i as f32 * h * 0.75; match fastrand::u8(..5) { 0 => vec![vec![(x, y), (x, y - h)]], 1 => vec![vec![(x, y - h), (x, y), (x + h * 0.5, y)]], 2 => vec![vec![(x, y), (x + h * 0.25, y - h), (x + h * 0.5, y)], vec![(x + h * 0.1, y - h * 0.4), (x + h * 0.4, y - h * 0.4)]], 3 => vec![vec![(x, y), (x, y - h), (x + h * 0.5, y), (x + h * 0.5, y - h)]], _ => vec![vec![(x, y - h), (x + h * 0.5, y - h)], vec![(x + h * 0.25, y - h), (x + h * 0.25, y)]] } }).collect()) }
            6 => ("deszcz", (0..14).map(|_| { let p = (los(300.0, 1200.0), los(300.0, 900.0)); vec![p, (p.0 - 8.0, p.1 + 40.0)] }).collect()),
            7 => { let (x, y, r) = (los(500.0, 1100.0), 650.0, 150.0); let o = |x: f32, y: f32, r: f32| (0..=24).map(|i| (x + r * (i as f32 * TAU / 24.0).cos(), y + r * (i as f32 * TAU / 24.0).sin())).collect::<Vec<P>>(); ("twarz", vec![o(x, y, r), o(x - 55.0, y - 40.0, 14.0), o(x + 55.0, y - 40.0, 14.0), vec![(x - 60.0, y + 50.0), (x, y + 80.0), (x + 60.0, y + 50.0)]]) }
            _ => { let (x, y, h) = (los(300.0, 900.0), los(500.0, 800.0), 160.0); ("kratka", (0..3).flat_map(|i| { let d = i as f32 * 55.0; [vec![(x + d, y - h), (x + d, y)], vec![(x, y - h + d), (x + h, y - h + d)]] }).collect()) }
        };
        if z.w_pulapce() { continue; }
        let r = narysuj(&mut z, &k);
        let f = falszywe.entry(co).or_default();
        f.1 += 1;
        if let Some(t) = &z.tor { f.0 += 1; f.2 = format!("{n}: {r:?} {}", t.droga.len()); }
    }
    println!("{falszywe:#?}");
    let zle: u32 = falszywe.values().map(|f| f.0).sum();
    assert!(zle as u64 * 100 <= 9 * ile * 3, "{zle}");
}
/// Cały tor od startu do mety: bez przeskoków obrazu, bez utknięć, bez wchodzenia w kreski na lądowisku.
#[test]
fn pokonuje_tory_do_mety() {
    let (od, ile) = (std::env::var("OD").map_or(0, |v| v.parse().unwrap()), ile(48));
    let g: Vec<&str> = crate::gatunki::gotowe().map(|g| g.id).collect();
    let (mut bylo, mut bledy, mut czas) = (0, vec![], 0.0f32);
    for n in od..od + ile {
        fastrand::seed(n * 131 + 3);
        let r = (n % 12) as u8;
        let graw = n / 12 % 2 == 0;
        let (mut z, mut b) = silnik(g[n as usize % g.len()], [90, 150, 220][n as usize / 24 % 3], graw);
        let k = tor(r, z.s);
        narysuj(&mut z, &k);
        let Some(t) = &z.tor else { continue };
        let (droga, wys) = (t.droga.clone(), t.droga.iter().map(|p| p.na.1).fold(f32::MAX, f32::min));
        bylo += 1;
        let kto = format!("{n} {} {} graw={graw} s={:.2}", z.g.id, RODZAJE[r as usize], z.s);
        let (mut meta, mut skoki, mut kolizje, mut najwyzej, mut start) = (false, 0, 0, f32::MAX, false);
        for i in 0..60 * 70 {
            let p = (z.x, z.y);
            let etap = z.tor.as_ref().map(|t| t.etap);
            let byl = z.stan == Stan::Tor;
            krok(&mut z, &mut b, (30.0, 30.0), false);
            start |= z.stan == Stan::Tor;
            if byl && odl(p, (z.x, z.y)) > 60.0 * (z.s / 0.625).max(1.0) { bledy.push(format!("{kto}: przeskok {:.0}", odl(p, (z.x, z.y)))); break; }
            if byl { najwyzej = najwyzej.min(z.y); }
            if byl && z.tor.as_ref().map(|t| t.etap) != etap {
                skoki += 1;
                // Stoi na ziemi: brzuch nie może tkwić w kresce.
                let s = z.s;
                let na_kresce = z.malowanie.rysunki.iter().any(|r| r.szczyt(z.x - 30.0 * s - r.x, z.x + 30.0 * s - r.x).is_some_and(|q| (q.1 + r.y - z.y).abs() < 14.0 * s));
                let w_kresce = z.malowanie.rysunki.iter().any(|r| r.zamiata((z.x, z.y), (1.0, 0.0), 0.0, 14.0 * s, (24.0 * s, 100.0 * s)).is_some());
                kolizje += (!na_kresce && w_kresce) as u32;
                if !na_kresce && w_kresce && std::env::var("OPIS").is_ok() { println!("{kto}: etap {etap:?} {:?} {:?}", (z.x, z.y), droga); }
            }
            if start && z.stan == Stan::Trik(Trik::Podskoki) { meta = true; czas = czas.max(i as f32 / 60.0); break; }
            if start && !matches!(z.stan, Stan::Tor) { bledy.push(format!("{kto}: przerwał {:?}", z.stan)); break; }
        }
        if !start { bledy.push(format!("{kto}: nie dotarł na start {:?} {:?}", z.stan, (z.x, z.y))); }
        else if !meta && bledy.last().is_none_or(|b| !b.starts_with(&kto)) { bledy.push(format!("{kto}: bez mety, etap {skoki} z {}", droga.len())); }
        if meta && najwyzej > wys + 1.0 { bledy.push(format!("{kto}: nie był na górze")); }
        if kolizje > 0 { bledy.push(format!("{kto}: {kolizje} razy stał w kresce")); }
        if z.x < EKRANY[0].x0.min(-1920.0) || z.y > 1081.0 { bledy.push(format!("{kto}: poza ekranem {:?}", (z.x, z.y))); }
    }
    println!("torów {bylo}/{ile}, najdłużej {czas:.0} s, błędów {}\n{}", bledy.len(), bledy.iter().take(40).cloned().collect::<Vec<_>>().join("\n"));
    assert!(bledy.is_empty());
}
#[test]
fn zmazany_albo_przesuniety_przerywa() {
    for co in 0..3 {
        fastrand::seed(5);
        let (mut z, mut b) = silnik("pies", 150, co == 1);
        let k = tor(1, z.s);
        narysuj(&mut z, &k);
        for _ in 0..60 * 30 {
            krok(&mut z, &mut b, (30.0, 30.0), false);
            if z.tor.as_ref().is_some_and(|t| t.etap >= 2) { break; }
        }
        assert!(z.stan == Stan::Tor);
        let id = z.malowanie.rysunki[0].id;
        match co {
            0 => z.malowanie.zmaz(None),
            1 => z.przesun_rysunek(id, (400.0, 400.0)),
            _ => z.chwyc(),
        }
        krok(&mut z, &mut b, (30.0, 30.0), co == 2);
        assert!(z.tor.is_none() && z.stan != Stan::Tor, "{co}: {:?}", z.stan);
        przez(&mut z, &mut b, 6.0);
        assert!(z.y <= 1080.0);
    }
}
/// Klatki do obejrzenia: `KLATKI=<folder> TOR=<rodzaj> GATUNEK=<g> ZIARNO=<n> cargo test klatki_toru -- --ignored`.
#[test]
#[ignore]
fn klatki_toru() {
    use crate::plotno::kolor;
    use tiny_skia::{Pixmap, PixmapPaint, Transform};
    let v = |n: &str, d: &str| std::env::var(n).unwrap_or(d.into());
    let gdzie = v("KLATKI", "");
    fastrand::seed(v("ZIARNO", "1").parse().unwrap());
    let (mut z, mut b) = silnik(&v("GATUNEK", "pies"), 150, v("GRAWITACJA", "0") == "1");
    z.x = 80.0;
    z.ust.gadanie_min = 5;
    let k = tor(v("TOR", "10").parse().unwrap(), z.s);
    println!("{:?} {:?}", narysuj(&mut z, &k), z.tor);
    let mut po = 0;
    for n in 0..1400 {
        for _ in 0..2 {
            krok(&mut z, &mut b, (30.0, 30.0), false);
        }
        po += (z.stan == Stan::Trik(Trik::Podskoki)) as u32;
        if po > 40 { break; }
        let mut pm = Pixmap::new(960, 540).unwrap();
        pm.fill(kolor(0x9CC4DE, 1.0));
        let t = Transform::from_scale(0.5, 0.5);
        for r in &z.malowanie.rysunki {
            let (o, p) = r.klatka(5.0);
            pm.draw_pixmap(0, 0, o.as_ref(), &PixmapPaint::default(), t.pre_translate(p.0, p.1), None);
        }
        pm.draw_pixmap(0, 0, z.klatka().as_ref(), &PixmapPaint::default(), t.pre_translate(z.x - (OS + MARG[0]) * z.s, z.y - (ZIEMIA + MARG[1]) * z.s), None);
        if let Some(d) = &z.dymek {
            let o = crate::dymek::rysuj(&d.tekst, 1.3, 0.5, None);
            pm.draw_pixmap(0, 0, o.as_ref(), &PixmapPaint::default(), t.pre_translate((z.x - o.width() as f32 / 2.0).max(5.0), z.y - 175.0 * z.s - o.height() as f32), None);
        }
        pm.save_png(format!("{gdzie}/{n:04}.png")).unwrap();
    }
}
fn plotki(x: f32, ile: usize, y: f32) -> Vec<Vec<P>> {
    (0..ile).map(|i| { let x = x + i as f32 * 200.0; vec![(x, y), (x, y - 80.0), (x + 40.0, y - 80.0), (x + 40.0, y)] }).collect()
}
/// Serduszko dorysowane na końcu, głaskanie i pytanie tylko odkładają tor, a stare rysunki wyżej w niczym nie przeszkadzają.
#[test]
fn przerwany_tor_wraca() {
    let probki: Vec<(usize, Vec<Vec<P>>)> = rysunek::WBUDOWANE.lines().filter_map(rysunek::wczytaj_wiersz).collect();
    let serce = &probki.iter().find(|p| RZECZY[p.0].0 == "serce").unwrap().1;
    let serca = |x: f32, y: f32| -> Vec<Vec<P>> {
        let (a, m) = { let p = Przeszkoda::nowa(serce.concat(), true, 0); (p.a, 110.0 / p.w().max(p.h())) };
        serce.iter().map(|k| k.iter().map(|p| (x + (p.0 - a.0) * m, y + (p.1 - a.1) * m)).collect()).collect()
    };
    for co in ["serce", "głask", "pytanie", "stare"] {
        fastrand::seed(7);
        let (mut z, mut b) = silnik("pies", 150, false);
        z.ust.gadanie_min = 0;
        if co == "stare" {
            narysuj(&mut z, &(0..4).flat_map(|i| serca(300.0 + i as f32 * 250.0, 200.0)).collect::<Vec<_>>());
        }
        let mut k = plotki(400.0, 4, 900.0);
        if co == "serce" { k.extend(serca(1600.0, 500.0)); }
        narysuj(&mut z, &k);
        let mut czekaj = |z: &mut Silnik| (0..60 * 180).any(|_| { krok(z, &mut b, (30.0, 30.0), false); z.stan == Stan::Tor && z.tor.as_ref().is_some_and(|t| t.etap >= 1) });
        assert!(czekaj(&mut z), "{co}: nie zaczął");
        match co {
            "głask" => z.poglaszcz(),
            "pytanie" => _ = z.zapytaj("Tak?".into()),
            _ => continue,
        }
        assert!(z.tor.is_none() && czekaj(&mut z), "{co}: nie wrócił");
    }
}
/// Przy dwóch zwierzakach cały tor bierze jeden, także gdy połowę narysowano wcześniej.
#[test]
fn dwa_zwierzaki_nie_dziela_toru() {
    let (mut a, _) = silnik("pies", 150, false);
    let (mut d, _) = silnik("kot", 150, false);
    (a.x, d.x) = (300.0, 1500.0);
    narysuj(&mut a, &plotki(400.0, 1, 900.0));
    narysuj(&mut d, &plotki(1200.0, 1, 900.0));
    let gotowe: Vec<_> = plotki(600.0, 3, 900.0).into_iter().map(|p| (vec![Kreska { p, kolor: 0 }], None)).collect();
    let (nowe, drugi) = a.podziel_tor(&mut d, &gotowe, &[]).unwrap();
    assert_eq!(nowe.len(), 3);
    let (z, inny) = if drugi { (&mut d, &a) } else { (&mut a, &d) };
    for (k, co) in gotowe { z.dodaj_dorysowany(k, co, &[]); }
    assert!(z.uklad_toru().unwrap().przeszkody.len() == 5 && inny.malowanie.rysunki.is_empty());
}

//! Próby toru z kontroli (`--include-ignored`, najlepiej z optymalizacją): tory rysowane tak, jak rysują ludzie i dzieci, oraz zdarzenia w trakcie toru.
use super::super::testy::{Atrapa, EKRANY};
use super::*;
use crate::rysunek::{self, Kreska};

static WZORCE: std::sync::LazyLock<rysunek::Wzorce> = std::sync::LazyLock::new(|| rysunek::Wzorce::wczytaj(&rysunek::WBUDOWANE));

fn env(n: &str, d: u64) -> u64 {
    std::env::var(n).map_or(d, |v| v.parse().unwrap())
}
/// Ręka człowieka: pochylenie, pływanie, zaokrąglone rogi, ogonek na końcu, punkty co 3-6 px jak z myszy.
fn reka(k: &[P], zle: f32) -> Vec<P> {
    let g = gesto(k);
    let (a, b) = g.iter().fold(((f32::MAX, f32::MAX), (f32::MIN, f32::MIN)), |(a, b), p| ((a.0.min(p.0), a.1.min(p.1)), (b.0.max(p.0), b.1.max(p.1))));
    let (sx, sy) = ((a.0 + b.0) / 2.0, b.1);
    let kat = los(-7.0, 7.0) * zle;
    let (sn, cs) = kat.to_radians().sin_cos();
    let (f1, f2, w1, w2) = (los(0.0, 6.0), los(0.0, 6.0), los(0.03, 0.12), los(0.03, 0.12));
    let am = los(1.0, 3.2) * zle;
    let mut v: Vec<P> = g.iter().enumerate().map(|(i, p)| {
        let q = (p.0 - sx, p.1 - sy);
        let r = (q.0 * cs - q.1 * sn + sx, q.0 * sn + q.1 * cs + sy);
        (r.0 + am * (i as f32 * w1 + f1).sin(), r.1 + am * (i as f32 * w2 + f2).sin())
    }).collect();
    // Wygładzone rogi.
    for _ in 0..2 {
        let u = v.clone();
        for i in 1..v.len().saturating_sub(1) {
            v[i] = ((u[i - 1].0 + u[i].0 + u[i + 1].0) / 3.0, (u[i - 1].1 + u[i].1 + u[i + 1].1) / 3.0);
        }
    }
    // Ogonek: ręka jeszcze kawałek jedzie.
    if fastrand::f32() < 0.3 * zle && v.len() > 4 {
        let (p, q) = (v[v.len() - 3], v[v.len() - 1]);
        let l = odl(p, q).max(0.1);
        let d = los(4.0, 14.0);
        v.push((q.0 + (q.0 - p.0) / l * d, q.1 + (q.1 - p.1) / l * d + 3.0));
    }
    // Niedomknięte: brakuje kawałka na końcu.
    if fastrand::f32() < 0.35 * zle && v.len() > 20 {
        let n = v.len() - fastrand::usize(..4);
        v.truncate(n);
    }
    v
}
fn elipsa(x: f32, y: f32, a: f32, b: f32) -> Vec<P> {
    let od = los(0.0, TAU);
    // Rzadko kto kończy dokładnie tam, gdzie zaczął.
    let ile = los(0.93, 1.1) * TAU;
    (0..=40).map(|i| { let k = od + ile * i as f32 / 40.0; (x + a * k.cos(), y + b * k.sin()) }).collect()
}
const KSZTALTY: [&str; 18] = ["patyk", "płotek z poprzeczkami", "trójkąt", "pagórek", "podium schodki", "kaktus", "obręcz na kiju", "trampolina", "drabinka", "kałuża", "kamień", "skrzynia", "pachołek", "krzyżak X", "kłoda", "drzewko", "murek z cegieł", "płotek U"];
fn ksztalt(r: usize, x: f32, y: f32, h: f32) -> (Vec<Vec<P>>, f32) {
    let w = h * los(0.7, 1.2);
    let l = |v: &[P]| v.iter().map(|p| (x + p.0, y - p.1)).collect::<Vec<P>>();
    match r {
        0 => (vec![l(&[(0.0, 0.0), (los(-12.0, 12.0), h)])], 5.0),
        1 => { let w = w * 0.7; (vec![l(&[(0.0, 0.0), (0.0, h)]), l(&[(w, 0.0), (w, h)]), l(&[(-8.0, h * 0.8), (w + 8.0, h * 0.8)]), l(&[(-8.0, h * 0.45), (w + 8.0, h * 0.45)])], w) }
        2 => (vec![l(&[(0.0, 0.0), (w / 2.0, h), (w, 0.0), (4.0, -2.0)])], w),
        3 => (vec![(0..=20).map(|i| { let k = i as f32 / 20.0; (x + 1.5 * w * k, y - 0.7 * h * (k * PI).sin()) }).collect()], 1.5 * w),
        4 => { let (a, b) = (h / 3.0, w / 2.5); (vec![l(&[(0.0, 0.0), (0.0, a), (b, a), (b, 2.0 * a), (2.0 * b, 2.0 * a), (2.0 * b, 3.0 * a), (3.0 * b, 3.0 * a), (3.0 * b, 0.0)])], 3.0 * b) }
        5 => (vec![l(&[(0.0, 0.0), (0.0, h)]), l(&[(0.0, h * 0.4), (-h * 0.25, h * 0.4), (-h * 0.25, h * 0.7)]), l(&[(0.0, h * 0.3), (h * 0.25, h * 0.3), (h * 0.25, h * 0.6)])], h * 0.25),
        6 => { let q = h * 0.35; (vec![elipsa(x + q, y - h + q, q, q), l(&[(q, 0.0), (q, h - 2.0 * q)])], 2.0 * q) }
        7 => { let (w, h) = (w * 1.3, h * 0.35); (vec![l(&[(0.0, h), (w, h)]), l(&[(6.0, 0.0), (6.0, h)]), l(&[(w - 6.0, 0.0), (w - 6.0, h)])], w) }
        8 => { let w = h * 0.4; let mut v = vec![l(&[(0.0, 0.0), (0.0, h)]), l(&[(w, 0.0), (w, h)])]; for i in 1..5 { v.push(l(&[(0.0, h * i as f32 / 5.0), (w, h * i as f32 / 5.0)])); } (v, w) }
        9 => (vec![elipsa(x + w * 0.6, y, w * 0.6, h * 0.12)], w * 1.2),
        10 => (vec![elipsa(x + w * 0.5, y - h * 0.3, w * 0.5, h * 0.3)], w),
        11 => (vec![l(&[(0.0, 0.0), (0.0, h * 0.8), (w, h * 0.8), (w, 0.0), (0.0, 0.0)]), l(&[(0.0, 0.0), (w, h * 0.8)])], w),
        12 => (vec![l(&[(w * 0.15, 0.0), (w * 0.4, h), (w * 0.65, 0.0)]), l(&[(0.0, 0.0), (w * 0.8, 0.0)]), l(&[(w * 0.28, h * 0.5), (w * 0.52, h * 0.5)])], w * 0.8),
        13 => (vec![l(&[(0.0, 0.0), (w * 0.7, h * 0.8)]), l(&[(w * 0.7, 0.0), (0.0, h * 0.8)])], w * 0.7),
        14 => { let b = h * 0.22; (vec![elipsa(x, y - b, b * 0.6, b), l(&[(0.0, 2.0 * b), (w, 2.0 * b)]), l(&[(0.0, 0.0), (w, 0.0)]), elipsa(x + w, y - b, b * 0.6, b)], w) }
        15 => (vec![l(&[(0.0, 0.0), (0.0, h * 0.5)]), l(&[(h * 0.12, 0.0), (h * 0.12, h * 0.5)]), elipsa(x + h * 0.06, y - h * 0.72, h * 0.28, h * 0.28)], h * 0.35),
        16 => { let h = h * 0.7; let mut v = vec![l(&[(0.0, 0.0), (0.0, h), (w, h), (w, 0.0), (0.0, 0.0)])]; for i in 1..3 { v.push(l(&[(0.0, h * i as f32 / 3.0), (w, h * i as f32 / 3.0)])); } v.push(l(&[(w * 0.5, h), (w * 0.5, h * 0.67)])); v.push(l(&[(w * 0.3, 0.0), (w * 0.3, h * 0.33)])); (v, w) }
        _ => { let w = w * 0.6; (vec![l(&[(0.0, 0.0), (0.0, h), (w, h), (w, 0.0)])], w) }
    }
}
/// `r`: kształt albo 99 = mieszany. `ziemia`: 0 bez, 1 pod spodem, 2 na pasku zadań.
fn tor_ludzki(r: usize, zle: f32, ziemia: u8) -> Vec<Vec<P>> {
    let n = 3 + fastrand::usize(..4);
    let y0 = match ziemia { 2 => 1026.0, _ => los(480.0, 960.0) };
    let baza = los(55.0, 150.0);
    let nachyl = if ziemia == 2 { 0.0 } else { los(-0.05, 0.05) };
    let od = los(60.0, 300.0);
    let (mut x, mut v) = (od, vec![]);
    let odstep = los(80.0, 220.0);
    let mut czesci = vec![];
    for _ in 0..n {
        let q = if r == 99 { fastrand::usize(..KSZTALTY.len()) } else { r };
        let y = y0 + (x - od) * nachyl + if ziemia == 2 { los(-6.0, 4.0) } else { los(-13.0, 13.0) * zle };
        let (k, w) = ksztalt(q, x, y, baza * los(0.75, 1.3));
        czesci.push(k.into_iter().map(|k| reka(&k, zle)).collect::<Vec<_>>());
        x += w + odstep * los(0.7, 1.35);
        if x > 1750.0 { break; }
    }
    // Płachta kończy się na pasku zadań, więc kreska nie może się tam zacząć.
    for k in czesci.iter_mut().flatten() { k[0].1 = k[0].1.min(1031.0); }
    // Rysowany od prawej do lewej.
    if fastrand::bool() { czesci.reverse(); }
    for c in czesci { v.extend(c); }
    if ziemia == 1 {
        let k = reka(&[(od - 70.0, y0), (x, y0 + (x - od) * nachyl)], 0.7);
        if fastrand::bool() { v.insert(0, k) } else { v.push(k) }
    }
    v
}
fn silnik(g: &str, rozmiar: u32, graw: bool, x: f32) -> (Silnik, Atrapa) {
    let ziarno = fastrand::get_seed();
    let u = Ustawienia { gatunek: g.into(), rozmiar, grawitacja: graw, domek: false, ..Default::default() };
    let mut z = Silnik::nowy(u, Worki::new(), 1.0, (x, 1000.0), (1700.0, 1020.0));
    z.zacznij(Stan::Siedzi, 5.0);
    let mut b = Atrapa::default();
    for _ in 0..36 { krok(&mut z, &mut b, (100.0, 100.0), false); }
    fastrand::seed(ziarno ^ 0x77);
    (z, b)
}
fn krok(z: &mut Silnik, b: &mut Atrapa, kursor: P, lewy: bool) {
    z.krok(&Wejscie { dt: 1.0 / 60.0, kursor, lewy, bezczynny: 0.0, ekrany: EKRANY.to_vec() }, b);
}
fn kreski(k: &[Vec<P>]) -> Vec<Kreska> {
    k.iter().map(|p| Kreska { p: p.clone(), kolor: 0 }).collect()
}
/// Ta sama droga co w `przybornik::oddaj_kreski`, bez czytania pisma.
fn oddaj(z: &mut Silnik, nowe: &[Vec<P>]) -> Vec<Option<&'static str>> {
    let v = kreski(nowe);
    let stare = z.zabierz_ruszone(&v, 26.0);
    let mut razem = v;
    razem.extend(stare.iter().flat_map(|r| r.na_ekranie()));
    let mut gotowe = rysunek::podziel(&WZORCE, &razem, 1.0);
    rysunek::oddaj_resztki(&mut gotowe, &razem, &stare.iter().flat_map(|r| r.na_ekranie()).collect::<Vec<_>>());
    let co = gotowe.iter().map(|r| r.1.map(|c| RZECZY[c].0)).collect();
    for (k, c) in gotowe { z.dodaj_dorysowany(k, c, &stare); }
    z.kreski_zmienione();
    co
}
fn opis(v: &[Option<&str>]) -> String {
    let mut m = std::collections::BTreeMap::<&str, u32>::new();
    for c in v { *m.entry(c.unwrap_or("?")).or_default() += 1; }
    m.iter().map(|(k, n)| format!("{k}×{n}")).collect::<Vec<_>>().join(" ")
}

/// Czeka, aż zacznie tor, także po obejrzeniu innych rysunków.
fn doczekaj(z: &mut Silnik, b: &mut Atrapa) -> bool {
    z.ust.gadanie_min = 0;
    for _ in 0..60 * 60 {
        if z.tor.is_some() { return true; }
        if z.malowanie.kolejka_pusta() && !matches!(z.stan, Stan::Idzie { po: Po::Rysunek(_), .. }) { return false; }
        krok(z, b, (30.0, 30.0), false);
    }
    false
}
/// Jak często rozpoznaje tory z różnych kształtów.
#[test]
#[ignore]
fn ra_ludzkie_tory() {
    let ile = env("ILE", 40);
    for ziemia in 0..3u8 {
        println!("--- ziemia {}", ["bez", "narysowana", "pasek zadań"][ziemia as usize]);
        for r in (0..KSZTALTY.len()).chain([99]) {
            let (mut ok, mut wszystkich, mut mniej, mut pul) = (0, 0, 0, 0);
            let mut zle = std::collections::BTreeMap::<String, u32>::new();
            for n in 0..ile {
                fastrand::seed(n * 7919 + r as u64 * 31 + ziemia as u64);
                let (mut z, mut b) = silnik("pies", [110, 150, 200][n as usize % 3], n % 2 == 0, los(100.0, 1800.0));
                let k = tor_ludzki(r, 1.0, ziemia);
                let co = oddaj(&mut z, &k);
                if z.w_pulapce() { pul += 1; continue; }
                doczekaj(&mut z, &mut b);
                if let Some(t) = &z.tor {
                    ok += 1;
                    wszystkich += z.malowanie.rysunki.len();
                    mniej += z.malowanie.rysunki.len() - t.ids.iter().collect::<std::collections::BTreeSet<_>>().len().min(z.malowanie.rysunki.len());
                } else { *zle.entry(opis(&co)).or_default() += 1; if std::env::var("OPIS").is_ok() { println!("   {n} x={:.0} {:?} t={:.1} w_domku={} uklad={} {:?}", z.x, z.stan, z.t, z.w_domku(), z.uklad_toru().is_some(), z.malowanie.rysunki.iter().map(|r| ((r.x - r.pol.0) as i32, (r.x + r.pol.0) as i32, (r.y - r.pol.1) as i32, (r.y + r.pol.1) as i32)).collect::<Vec<_>>()); } }
            }
            let mut zl: Vec<_> = zle.into_iter().collect();
            zl.sort_by_key(|a| std::cmp::Reverse(a.1));
            println!("{:24} {ok}/{} pominięte rysunki {mniej}/{wszystkich}  nie: {:?}", KSZTALTY.get(r).unwrap_or(&"mieszany"), ile - pul, zl.iter().take(4).collect::<Vec<_>>());
        }
    }
}
/// Ten sam tor rysowany po jednej przeszkodzie, z przerwami: ile razy go w końcu zaczyna i kończy.
#[test]
#[ignore]
fn ra_po_jednym() {
    let ile = env("ILE", 30);
    for r in [0, 1, 2, 3, 4, 11, 17, 99] {
        let (mut tor, mut meta, mut pul, mut ile_razy) = (0, 0, 0, 0);
        for n in 0..ile {
            fastrand::seed(n * 101 + r as u64);
            let (mut z, mut b) = silnik("pies", 150, n % 2 == 0, los(100.0, 1800.0));
            z.ust.gadanie_min = 0;
            let mut k: Vec<Vec<Vec<P>>> = vec![];
            // Podział na przeszkody: kreski blisko siebie w poziomie razem.
            for q in tor_ludzki(r, 1.0, 0) {
                let blisko = |a: &Vec<Vec<P>>| a.iter().flatten().any(|p| q.iter().any(|w| odl(*p, *w) < 26.0));
                match k.iter_mut().find(|a| blisko(a)) { Some(a) => a.push(q), None => k.push(vec![q]) }
            }
            for c in &k {
                z.malowanie.kartka = true;
                for _ in 0..90 { krok(&mut z, &mut b, (30.0, 30.0), false); }
                z.malowanie.kartka = false;
                oddaj(&mut z, c);
                for _ in 0..(los(0.5, 5.0) * 60.0) as u32 { krok(&mut z, &mut b, (30.0, 30.0), false); }
            }
            if z.w_pulapce() { pul += 1; continue; }
            let (mut byl, mut m, mut startow, mut przed) = (z.tor.is_some(), false, 0, false);
            for _ in 0..60 * env("SEK", 60) {
                krok(&mut z, &mut b, (30.0, 30.0), false);
                let t = z.stan == Stan::Tor;
                byl |= t;
                startow += (t && !przed) as u32;
                m |= przed && z.stan == Stan::Trik(Trik::Podskoki);
                przed = t;
            }
            if !byl && env("OPIS", 0) > 0 { println!("  {n}: uklad {} ogladane {:?} {:?}", z.uklad_toru().is_some(), z.malowanie.rysunki.iter().map(|r| r.ogladany).collect::<Vec<_>>(), z.malowanie.rysunki.iter().map(|r| r.co.map(|c| RZECZY[c].0)).collect::<Vec<_>>()); }
            tor += byl as u32;
            meta += m as u32;
            ile_razy += startow;
        }
        println!("{:24} zaczyna {tor} meta {meta} z {} (pułapek {pul}), startów w minutę {:.1}", KSZTALTY.get(r).unwrap_or(&"mieszany"), ile - pul, ile_razy as f32 / ile as f32);
    }
}
/// Zwykłe rysunki i napisy: kiedy bierze je za tor.
#[test]
#[ignore]
fn ra_falszywe() {
    let probki: Vec<(usize, Vec<Vec<P>>)> = rysunek::WBUDOWANE.lines().filter_map(rysunek::wczytaj_wiersz).collect();
    let ile = env("ILE", 40);
    let wstaw = |k: &[Vec<P>], x: f32, y: f32, w: f32| -> Vec<Vec<P>> {
        let (a, b) = k.iter().flatten().fold(((f32::MAX, f32::MAX), (f32::MIN, f32::MIN)), |(a, b), p| ((a.0.min(p.0), a.1.min(p.1)), (b.0.max(p.0), b.1.max(p.1))));
        let m = w / (b.0 - a.0).max(b.1 - a.1).max(0.01);
        k.iter().map(|k| reka(&k.iter().map(|p| (x + (p.0 - a.0) * m, y - (b.1 - p.1) * m)).collect::<Vec<_>>(), 0.6)).collect()
    };
    let raport = |nazwa: &str, f: &dyn Fn() -> Vec<Vec<P>>| {
        let (mut t, mut wsz) = (0, 0);
        let mut co_ = std::collections::BTreeMap::<String, u32>::new();
        for n in 0..ile {
            fastrand::seed(n * 13 + 5);
            let (mut z, _) = silnik("pies", 150, n % 2 == 0, los(100.0, 1800.0));
            let k = f();
            let co = oddaj(&mut z, &k);
            if z.w_pulapce() { continue; }
            wsz += 1;
            if z.tor.is_some() { t += 1; *co_.entry(opis(&co)).or_default() += 1; }
        }
        let mut v: Vec<_> = co_.into_iter().collect();
        v.sort_by_key(|a| std::cmp::Reverse(a.1));
        println!("{}{nazwa:28} {t}/{wsz} {:?}", if t * 10 > wsz { "!! " } else { "   " }, v.iter().take(3).collect::<Vec<_>>());
    };
    // Trzy razy ta sama rzecz w rzędzie.
    for (i, (nazwa, ..)) in RZECZY.iter().enumerate() {
        let moje: Vec<_> = probki.iter().filter(|p| p.0 == i).collect();
        raport(&format!("4× {nazwa}"), &|| { let (mut x, y, w) = (los(100.0, 300.0), los(500.0, 950.0), los(110.0, 180.0)); (0..4).flat_map(|_| { let v = wstaw(&moje[fastrand::usize(..moje.len())].1, x, y, w); x += w + los(60.0, 140.0); v }).collect() });
    }
    let slowo = |t: &str, h: f32| -> Vec<Vec<P>> {
        let (mut x, y) = (los(150.0, 500.0), los(450.0, 900.0));
        let mut v = vec![];
        for c in t.chars() {
            let w = h * 0.6;
            let l = |q: &[P]| q.iter().map(|p| (x + p.0 * w, y - p.1 * h)).collect::<Vec<P>>();
            let k: Vec<Vec<P>> = match c {
                'A' => vec![l(&[(0.0, 0.0), (0.5, 1.0), (1.0, 0.0)]), l(&[(0.2, 0.4), (0.8, 0.4)])],
                'L' => vec![l(&[(0.0, 1.0), (0.0, 0.0), (1.0, 0.0)])],
                'M' => vec![l(&[(0.0, 0.0), (0.0, 1.0), (0.5, 0.4), (1.0, 1.0), (1.0, 0.0)])],
                'O' => vec![elipsa(x + w / 2.0, y - h / 2.0, w / 2.0, h / 2.0)],
                'T' => vec![l(&[(0.0, 1.0), (1.0, 1.0)]), l(&[(0.5, 1.0), (0.5, 0.0)])],
                'K' => vec![l(&[(0.0, 1.0), (0.0, 0.0)]), l(&[(1.0, 1.0), (0.0, 0.5), (1.0, 0.0)])],
                'D' => vec![l(&[(0.0, 0.0), (0.0, 1.0), (0.7, 0.8), (1.0, 0.5), (0.7, 0.2), (0.0, 0.0)])],
                'I' | '1' => vec![l(&[(0.0, 0.0), (0.0, 1.0)])],
                'N' => vec![l(&[(0.0, 0.0), (0.0, 1.0), (1.0, 0.0), (1.0, 1.0)])],
                'V' => vec![l(&[(0.0, 1.0), (0.5, 0.0), (1.0, 1.0)])],
                'X' => vec![l(&[(0.0, 1.0), (1.0, 0.0)]), l(&[(0.0, 0.0), (1.0, 1.0)])],
                '7' => vec![l(&[(0.0, 1.0), (1.0, 1.0), (0.3, 0.0)])],
                '2' => vec![l(&[(0.0, 0.8), (0.5, 1.0), (1.0, 0.7), (0.0, 0.0), (1.0, 0.0)])],
                '4' => vec![l(&[(0.7, 0.0), (0.7, 1.0), (0.0, 0.3), (1.0, 0.3)])],
                _ => vec![],
            };
            v.extend(k.iter().map(|k| reka(k, 0.7)));
            x += w + h * los(0.35, 0.6);
        }
        v
    };
    for t in ["KOT", "ALA", "MAMA", "TATA", "LOL", "DOM", "OLA", "2741", "INA", "TIK TAK", "VIVAT"] {
        for h in [70.0, 130.0, 200.0] { raport(&format!("napis {t} {h}"), &|| slowo(t, h)); }
    }
    let l = |q: &[P]| reka(q, 0.8);
    raport("kółko i krzyżyk", &|| { let (x, y, d) = (los(200.0, 1200.0), los(400.0, 600.0), 90.0); let mut v = vec![l(&[(x + d, y), (x + d, y + 3.0 * d)]), l(&[(x + 2.0 * d, y), (x + 2.0 * d, y + 3.0 * d)]), l(&[(x, y + d), (x + 3.0 * d, y + d)]), l(&[(x, y + 2.0 * d), (x + 3.0 * d, y + 2.0 * d)])]; for i in 0..3 { v.push(elipsa(x + d * (i as f32 + 0.5), y + d * 0.5, 25.0, 25.0)); } v });
    raport("wykres słupkowy", &|| { let (x, y) = (los(200.0, 900.0), los(600.0, 900.0)); let mut v = vec![l(&[(x, y - 260.0), (x, y), (x + 480.0, y)])]; for i in 0..4 { let (a, h) = (x + 40.0 + i as f32 * 110.0, los(60.0, 220.0)); v.push(l(&[(a, y), (a, y - h), (a + 60.0, y - h), (a + 60.0, y)])); } v });
    raport("lista kresek", &|| { let (x, y) = (los(200.0, 900.0), los(400.0, 600.0)); (0..4).map(|i| l(&[(x, y + i as f32 * 60.0), (x + los(250.0, 400.0), y + i as f32 * 60.0)])).collect() });
    raport("lista kresek co 100", &|| { let (x, y) = (los(200.0, 900.0), los(400.0, 600.0)); (0..4).map(|i| l(&[(x, y + i as f32 * 100.0), (x + los(250.0, 400.0), y + i as f32 * 100.0)])).collect() });
    raport("trzy podkreślenia", &|| { let y = los(300.0, 900.0); (0..3).map(|i| { let x = 200.0 + i as f32 * 450.0; l(&[(x, y + los(-40.0, 40.0)), (x + los(150.0, 260.0), y + los(-30.0, 30.0))]) }).collect() });
    raport("trzy kółka", &|| { let (x, y) = (los(200.0, 900.0), los(400.0, 900.0)); (0..3).map(|i| elipsa(x + i as f32 * 190.0, y + los(-15.0, 15.0), 55.0, 55.0)).collect() });
    raport("słońce dom drzewo", &|| { let (x, y) = (los(200.0, 700.0), los(700.0, 900.0)); let p = |n: &str| { let i = RZECZY.iter().position(|r| r.0 == n).unwrap(); let m: Vec<_> = probki.iter().filter(|p| p.0 == i).collect(); m[fastrand::usize(..m.len())].1.clone() }; [wstaw(&p("domek"), x, y, 260.0), wstaw(&p("drzewo"), x + 380.0, y, 220.0), wstaw(&p("slonce"), x + 700.0, y - 300.0, 150.0), vec![l(&[(x - 80.0, y + 6.0), (x + 800.0, y + 6.0)])]].concat() });
    raport("dom drzewo kwiatek ludzik", &|| { let (x, y) = (los(100.0, 300.0), los(700.0, 900.0)); let p = |n: &str| { let i = RZECZY.iter().position(|r| r.0 == n).unwrap(); let m: Vec<_> = probki.iter().filter(|p| p.0 == i).collect(); m[fastrand::usize(..m.len())].1.clone() }; [wstaw(&p("domek"), x, y, 260.0), wstaw(&p("drzewo"), x + 380.0, y, 220.0), wstaw(&p("kwiatek"), x + 700.0, y, 120.0), wstaw(&p("ludzik"), x + 900.0, y, 160.0)].concat() });
    raport("fala", &|| { let (x, y) = (los(100.0, 600.0), los(400.0, 900.0)); vec![l(&(0..=60).map(|i| (x + i as f32 * 10.0, y + 45.0 * (i as f32 * 0.35).sin())).collect::<Vec<_>>())] });
    raport("błyskawice bazgrol", &|| { let (x, y) = (los(100.0, 600.0), los(400.0, 900.0)); vec![l(&(0..14).map(|i| (x + (i % 2) as f32 * 260.0 + los(-20.0, 20.0), y + i as f32 * 14.0)).collect::<Vec<_>>())] });
    raport("schody jedną kreską", &|| { let (x, y) = (los(200.0, 700.0), los(700.0, 900.0)); vec![l(&(0..12).map(|i| (x + ((i + 1) / 2) as f32 * 70.0, y - (i / 2) as f32 * 55.0)).collect::<Vec<_>>())] });
    raport("góry z zębem (korona)", &|| { let (x, y) = (los(200.0, 900.0), los(500.0, 900.0)); vec![l(&[(x, y), (x, y - 160.0), (x + 60.0, y - 80.0), (x + 120.0, y - 170.0), (x + 180.0, y - 80.0), (x + 240.0, y - 160.0), (x + 240.0, y), (x, y)])] });
    raport("strzałki 3", &|| { let (x, y) = (los(200.0, 700.0), los(500.0, 900.0)); (0..3).flat_map(|i| { let x = x + i as f32 * 260.0; [l(&[(x, y), (x + 150.0, y)]), l(&[(x + 115.0, y - 30.0), (x + 150.0, y), (x + 115.0, y + 30.0)])] }).collect() });
}
/// Cały tor z ludzkich kształtów do mety; różne gatunki, rozmiary 60-400, dwa kierunki, z grawitacją i bez.
#[test]
#[ignore]
fn ra_do_mety() {
    let (od, ile) = (env("OD", 0), env("ILE", 120));
    let g: Vec<&str> = std::env::var("G").ok().map(|g| vec![&*Box::leak(g.into_boxed_str())]).unwrap_or_else(|| crate::gatunki::gotowe().map(|g| g.id).collect());
    let (mut bylo, mut bledy, mut czasy) = (0, vec![], vec![]);
    for n in od..od + ile {
        fastrand::seed(n * 733 + 1);
        let r = [99, 99, 0, 1, 2, 3, 4, 5, 7, 11, 13, 17][n as usize % 12];
        let ziemia = (n / 12 % 3) as u8;
        let graw = n % 2 == 0;
        let rozmiar = [60, 110, 150, 200, 280, 400][n as usize / 7 % 6];
        let (mut z, mut b) = silnik(g[n as usize % g.len()], rozmiar, graw, los(100.0, 1800.0));
        z.ust.gadanie_min = 0;
        oddaj(&mut z, &tor_ludzki(r, 1.0, ziemia));
        let Some(t) = &z.tor else { continue };
        let droga = t.droga.clone();
        bylo += 1;
        let kto = format!("{n} {} {} ziemia={ziemia} graw={graw} rozmiar={rozmiar}", z.g.id, KSZTALTY.get(r).unwrap_or(&"mieszany"));
        let (mut start, mut meta, mut stoi, mut wmiejscu, mut wyzej) = (false, false, 0, 0, 0);
        let mut zle = vec![];
        for i in 0..60 * 80 {
            let (p, byl) = ((z.x, z.y), z.stan);
            krok(&mut z, &mut b, (30.0, 30.0), false);
            start |= z.stan == Stan::Tor;
            if byl == Stan::Tor && z.stan == Stan::Tor {
                let d = odl(p, (z.x, z.y));
                if d > 45.0 * (z.s / 0.625).max(1.0) { bledy.push(format!("{kto}: przeskok {d:.0} na etapie {:?}", z.tor.as_ref().map(|t| t.etap))); break; }
                wmiejscu = if d < 0.05 { wmiejscu + 1 } else { 0 };
                stoi = stoi.max(wmiejscu);
                NAD.fetch_max(((150.0 * z.s - z.y).max(0.0) / (150.0 * z.s) * 1000.0) as u32, std::sync::atomic::Ordering::Relaxed);
                if z.y - 150.0 * z.s < 0.0 || z.y > 1034.0 || z.x < 20.0 * z.s || z.x > 1920.0 - 20.0 * z.s { zle.push((z.x as i32, z.y as i32, (150.0 * z.s) as i32, z.tor.as_ref().map(|t| t.etap))); }
                wyzej += (z.y - 150.0 * z.s < 0.0 || z.y > 1034.0 || z.x < 20.0 * z.s || z.x > 1920.0 - 20.0 * z.s) as u32;
            }
            if start && z.stan == Stan::Trik(Trik::Podskoki) { meta = true; czasy.push(i as f32 / 60.0); break; }
            if start && z.stan != Stan::Tor { bledy.push(format!("{kto}: przerwał {:?}", z.stan)); break; }
        }
        if !start { bledy.push(format!("{kto}: nie dotarł na start {:?} {:?}", z.stan, (z.x, z.y))); }
        else if !meta { bledy.push(format!("{kto}: bez mety {:?}", droga)); }
        if stoi > 30 { bledy.push(format!("{kto}: stał {stoi} klatek")); }
        if wyzej > 5 { bledy.push(format!("{kto}: poza ekranem {wyzej} klatek {:?} {:?} droga {:?}", zle[0], zle[zle.len() / 2], droga.iter().map(|d| (d.na.0 as i32, d.na.1 as i32, d.luk.map(|l| l as i32))).collect::<Vec<_>>())); }
    }
    println!("największe wystawanie ponad ekran: {} promili wysokości", NAD.load(std::sync::atomic::Ordering::Relaxed));
    czasy.sort_by(f32::total_cmp);
    println!("torów {bylo}/{ile}, mediana {:.0} s, najdłużej {:.0} s, błędów {}\n{}", czasy.get(czasy.len() / 2).unwrap_or(&0.0), czasy.last().unwrap_or(&0.0), bledy.len(), bledy.iter().take(25).cloned().collect::<Vec<_>>().join("\n"));
}
/// Coś się dzieje w połowie toru: czy kończy, czy wraca, czy nie utknął i nie wyleciał.
#[test]
#[ignore]
fn ra_zdarzenia() {
    let ile = env("ILE", 30);
    let nazwy = ["nic", "chwyt i puszczenie", "głaskanie", "inny gatunek", "rozmiar 110", "rozmiar 280", "pytanie", "przypomnienie", "dorysował przeszkodę", "zmazał jedną", "przesunął jedną", "znika drugi monitor", "polecenie śpij", "wołanie", "ukryty", "rysunek obok (serce)", "17. rysunek", "kursor śmiga", "jedzenie", "śnieżka", "film", "grawitacja wł/wył", "menu", "zwierzak zły"];
    for (nr, nazwa) in nazwy.iter().enumerate() {
        if std::env::var("CO").is_ok_and(|c| c.parse() != Ok(nr)) { continue; }
        for w_drodze in [false, true] {
        let (mut prob, mut meta, mut wrocil, mut bledy) = (0, 0, 0, vec![]);
        for n in 0..ile {
            fastrand::seed(n * 59 + 11);
            let (mut z, mut b) = silnik(["pies", "papuga", "slon", "kot"][n as usize % 4], 150, n % 2 == 0, los(100.0, 1800.0));
            z.ust.gadanie_min = 0;
            if nr == 16 {
                for i in 0..12 { oddaj(&mut z, &[elipsa(80.0 + i as f32 * 150.0, 260.0, 40.0, 40.0)]); }
                for r in &mut z.malowanie.rysunki { r.ogladany = true; }
                z.malowanie.kolejka_czysc();
                z.zacznij(Stan::Siedzi, 1.0);
            }
            oddaj(&mut z, &tor_ludzki([17, 2, 1, 0][n as usize % 4], 0.7, 0));
            if z.tor.is_none() { continue; }
            let kto = format!("{n} {}", z.g.id);
            let mut ok = false;
            for _ in 0..60 * 40 {
                krok(&mut z, &mut b, (30.0, 30.0), false);
                if w_drodze && z.t > 0.3 || z.tor.as_ref().is_some_and(|t| t.etap >= 2 && t.t > 0.25) { ok = true; break; }
                if z.tor.is_none() { break; }
            }
            if !ok { bledy.push(format!("{kto}: nie zaczął {:?}", z.stan)); continue; }
            prob += 1;
            let mut ekrany = EKRANY.to_vec();
            let id = *z.tor.as_ref().unwrap().ids.last().unwrap();
            match nr {
                1 => { z.chwyc(); for i in 0..40 { krok(&mut z, &mut b, (700.0 + i as f32, 400.0), true); } z.pusc(); }
                2 => z.poglaszcz(),
                3 => { let u = Ustawienia { gatunek: "zaba".into(), ..z.ust.clone() }; z.przeladuj(u, 1.0); }
                4 => { let u = Ustawienia { rozmiar: 110, ..z.ust.clone() }; z.przeladuj(u, 1.0); }
                5 => { let u = Ustawienia { rozmiar: 280, ..z.ust.clone() }; z.przeladuj(u, 1.0); }
                6 => { z.zapytaj("Tak?".into()); }
                7 => z.przypomnij("Leki".into()),
                8 => { let r = z.malowanie.rysunki.last().unwrap(); let (x, y) = (r.x, r.y + r.pol.1); let d = if x > 1500.0 { -1.0 } else { 1.0 }; oddaj(&mut z, &[vec![(x + d * 190.0, y), (x + d * 190.0, y - 100.0)]]); }
                9 => { z.malowanie.zmaz(Some(id)); }
                10 => { z.przesun_rysunek(id, (900.0, 300.0)); }
                11 => { ekrany = vec![EKRANY[1]]; z.krok(&Wejscie { dt: 1.0 / 60.0, kursor: (-900.0, 500.0), lewy: false, bezczynny: 0.0, ekrany: ekrany.clone() }, &mut b); z.wroc_na_ekran(); }
                12 => z.spij(),
                13 => z.zawolaj(),
                14 => { let u = Ustawienia { ukryty: true, ..z.ust.clone() }; z.przeladuj(u, 1.0); }
                15 => { oddaj(&mut z, &[elipsa(300.0, 250.0, 50.0, 50.0)]); }
                18 => z.daj(Rzecz::Kosc, None),
                19 => z.sniezka(),
                21 => z.ust.grawitacja = !z.ust.grawitacja,
                22 => z.poczekaj(),
                23 => z.zdenerwuj(),
                _ => {}
            }
            let (mut m, mut przerwany, mut w, mut przed, mut poza, mut trwa, mut st) = (false, false, false, z.stan, 0, 0, z.stan);
            for i in 0..60 * 150 {
                let p = (z.x, z.y);
                let kursor = if nr == 17 { (z.x + if i / 4 % 2 == 0 { 300.0 } else { -300.0 }, z.y - 40.0) } else if ekrany.len() == 1 { (-1800.0, 100.0) } else { (30.0, 30.0) };
                z.krok(&Wejscie { dt: 1.0 / 60.0, kursor, lewy: false, bezczynny: 0.0, ekrany: ekrany.clone() }, &mut b);
                if i % 120 == 0 && ekrany.len() == 1 { z.wroc_na_ekran(); }
                let d = odl(p, (z.x, z.y));
                if (przed == Stan::Tor || z.stan == Stan::Tor) && z.stan != Stan::Trzymany && d > 60.0 { bledy.push(format!("{kto}: przeskok {d:.0} {przed:?}->{:?} klatka {i}", z.stan)); }
                if przed == Stan::Tor && z.stan == Stan::Trik(Trik::Podskoki) { if przerwany { w = true } else { m = true } break; }
                if !matches!(z.stan, Stan::Tor | Stan::Idzie { po: Po::Tor, .. }) { przerwany = true; }
                if !ekrany.iter().any(|e| z.x > e.x0 - 30.0 && z.x < e.x1 + 30.0 && z.y > e.y0 && z.y < e.y1 + 30.0) { poza += 1; }
                trwa = if z.stan == st { trwa + 1 } else { 0 };
                st = z.stan;
                if trwa == 60 * 100 { bledy.push(format!("{kto}: utknął w {:?}", z.stan)); }
                przed = z.stan;
            }
            if poza > 30 { bledy.push(format!("{kto}: poza ekranem {poza} klatek, stan {:?}", z.stan)); }
            meta += m as u32;
            wrocil += w as u32;
        }
        println!("{nazwa:22} {} prób {prob}: skończył od razu {meta}, przerwał i wrócił w 150 s {wrocil}, nie skończył {}  błędów {} {:?}", if w_drodze { "w drodze" } else { "na torze" }, prob - meta - wrocil, bledy.len(), bledy.iter().take(3).collect::<Vec<_>>());
        }
    }
}
/// Dwa zwierzaki: każdy rysunek dostaje ten, kto stoi bliżej, jak w `przybornik::oddaj_kreski`.
#[test]
#[ignore]
fn ra_dwa_zwierzaki() {
    let ile = env("ILE", 200);
    for (opis_, odstep) in [("razem obok siebie", 150.0), ("średnio", 600.0), ("na dwóch końcach", 1300.0)] {
        let (mut jeden, mut tor, mut oba) = (0, 0, 0);
        for n in 0..ile {
            fastrand::seed(n * 17 + 3);
            let x = los(100.0, 1800.0 - odstep);
            let k = tor_ludzki([17, 2, 0, 1][n as usize % 4], 0.7, 0);
            let (mut sam, _) = silnik("pies", 150, false, x);
            oddaj(&mut sam, &k);
            if sam.tor.is_none() { continue; }
            jeden += 1;
            let (mut a, _) = silnik("pies", 150, false, x);
            let (mut d, _) = silnik("kot", 150, false, x + odstep);
            let (pa, pd) = ((a.x, a.y), (d.x, d.y));
            let gotowe = rysunek::podziel(&WZORCE, &kreski(&k), 1.0);
            let caly = a.podziel_tor(&mut d, &gotowe, &[]);
            for (i, (kr, co)) in gotowe.into_iter().enumerate() {
                if let Some((_, drugi)) = caly.as_ref().filter(|c| c.0.contains(&i)) { (if *drugi { &mut d } else { &mut a }).dodaj_dorysowany(kr, co, &[]); continue; }
                let (p, q) = rysunek::ramka(&kr);
                let s = ((p.0 + q.0) / 2.0, q.1);
                (if odl(s, pa) <= odl(s, pd) { &mut a } else { &mut d }).dodaj_dorysowany(kr, co, &[]);
            }
            d.przeszkody.obce.clone_from(&a.malowanie.rysunki);
            a.przeszkody.obce.clone_from(&d.malowanie.rysunki);
            a.kreski_zmienione();
            d.kreski_zmienione();
            tor += (a.tor.is_some() || d.tor.is_some()) as u32;
            oba += (a.tor.is_some() && d.tor.is_some()) as u32;
        }
        println!("{opis_}: jeden zwierzak rozpoznaje {jeden}, dwa {tor} (oba naraz {oba})");
    }
}
/// Godzina na pulpicie z torem: ile razy biega, ile czasu mu to zajmuje, ile mówi; także w trybie ciszy.
#[test]
#[ignore]
fn ra_godzina() {
    for (nazwa, cisza, inne) in [("zwykle", false, false), ("cisza", true, false), ("tor i domek", false, true)] {
        let (mut razy, mut czas, mut dymkow) = (0, 0.0, 0);
        for n in 0..4 {
            fastrand::seed(n + 40);
            let (mut z, mut b) = silnik("pies", 150, n % 2 == 0, 400.0);
            z.ust.cisza = cisza;
            z.ust.gadanie_min = 0;
            oddaj(&mut z, &tor_ludzki(17, 0.7, 0));
            if z.tor.is_none() { println!("brak toru {n}"); continue; }
            if inne { oddaj(&mut z, &[vec![(1500.0, 300.0), (1600.0, 200.0), (1700.0, 300.0), (1700.0, 420.0), (1500.0, 420.0), (1500.0, 300.0)]]); }
            let (mut byl, mut nr) = (false, z.nr_dymka);
            for _ in 0..60 * 30 * 60 {
                z.krok(&Wejscie { dt: 1.0 / 30.0, kursor: (30.0, 30.0), lewy: false, bezczynny: 0.0, ekrany: EKRANY.to_vec() }, &mut b);
                let t = z.stan == Stan::Tor;
                razy += (t && !byl) as u32;
                let idzie = t || matches!(z.stan, Stan::Idzie { po: Po::Tor, .. });
                czas += idzie as u32 as f32 / 30.0;
                if idzie && z.nr_dymka != nr { dymkow += 1; }
                nr = z.nr_dymka;
                byl = t;
            }
        }
        println!("{nazwa}: torów na godzinę {:.1}, czasu {:.0}%, dymków w drodze {:.1}/h", razy as f32 / 4.0, czas / 4.0 / 36.0, dymkow as f32 / 4.0);
    }
}
#[test]
#[ignore]
fn ra_wydajnosc() {
    fastrand::seed(1);
    let (mut z, _) = silnik("pies", 150, false, 400.0);
    let mut nr = 0;
    let bazgrol = |n: usize| (0..n).map(|i| (300.0 + 500.0 * (i as f32 * 0.37).sin(), 600.0 + 250.0 * (i as f32 * 0.53).cos())).collect::<Vec<P>>();
    for (nazwa, k) in [("16 płotków", (0..16).map(|i| vec![vec![(60.0 + i as f32 * 110.0, 900.0), (60.0 + i as f32 * 110.0, 800.0)]]).collect::<Vec<_>>()), ("8 bazgrołów po 800 odcinków", (0..8).map(|_| vec![bazgrol(800)]).collect()), ("8 kratek po 40 kresek 600 px", (0..8).map(|j| (0..40).map(|i| vec![(100.0 + j as f32 * 30.0, 300.0 + i as f32 * 16.0), (700.0 + j as f32 * 30.0, 300.0 + i as f32 * 16.0)]).collect()).collect())] {
        z.malowanie.rysunki.clear();
        for k in k {
            nr += 1;
            z.malowanie.rysunki.push(rysunek::Rysunek { ogladany: true, ..rysunek::Rysunek::nowy(nr, kreski(&k), None) });
        }
        let t = std::time::Instant::now();
        let u = z.uklad_toru().is_some();
        let jeden = t.elapsed();
        let ids: Vec<u32> = z.malowanie.rysunki.iter().map(|r| r.id).collect();
        let t = std::time::Instant::now();
        let v = ids.iter().filter(|i| z.uklad_toru().is_some_and(|u| u.przeszkody.iter().any(|e| e.id == **i))).count();
        println!("{nazwa}: uklad_toru {:?} (tor {u}), jak w wroc_do_rysunku {:?} ({v})", jeden, t.elapsed());
    }
}
/// Ta sama trasa przez okno Windows: czy pismo nie zabiera przeszkód.
#[test]
#[ignore]
fn ra_pismo() {
    crate::pismo::rozgrzej();
    std::thread::sleep(std::time::Duration::from_millis(1500));
    let ile = env("ILE", 12);
    for r in (0..KSZTALTY.len()).chain([99]) {
        let (mut zabral, mut stracony, mut torow, mut co) = (0, 0, 0, vec![]);
        for n in 0..ile {
            fastrand::seed(n * 7919 + r as u64 * 31);
            let (mut z, _) = silnik("pies", 150, false, los(100.0, 1800.0));
            let k = tor_ludzki(r, 1.0, 0);
            oddaj(&mut z, &k);
            let byl = z.tor.is_some();
            torow += byl as u32;
            let mut kr = kreski(&k);
            let slowa = crate::pismo::wyjmij_slowa(&mut kr, 1.0);
            if slowa.is_empty() { continue; }
            zabral += 1;
            co.push(slowa.iter().map(|s| s.1.clone()).collect::<Vec<_>>().join("|"));
            fastrand::seed(n * 7919 + r as u64 * 31);
            let (mut z, _) = silnik("pies", 150, false, los(100.0, 1800.0));
            for (k, t) in slowa { z.dodaj_napis(k, t); }
            for (k, c) in rysunek::podziel(&WZORCE, &kr, 1.0) { z.dodaj_dorysowany(k, c, &[]); }
            stracony += (byl && z.tor.is_none()) as u32;
        }
        println!("{:24} torów {torow}/{ile}, wziął za napis {zabral}, tor stracony {stracony} {co:?}", KSZTALTY.get(r).unwrap_or(&"mieszany"));
    }
}

/// Napisy drogą z programu: najpierw pismo, a dopiero reszta do rysunków.
#[test]
#[ignore]
fn ra_napisy_przez_pismo() {
    crate::pismo::rozgrzej();
    std::thread::sleep(std::time::Duration::from_millis(1500));
    let l = |x: f32, y: f32, w: f32, h: f32, q: &[P]| reka(&q.iter().map(|p| (x + p.0 * w, y - p.1 * h)).collect::<Vec<P>>(), 0.6);
    for t in ["KOT", "ALA", "MAMA", "DOM", "OLA", "2741", "LOL", "INA", "ALINA", "KOTLINA"] {
        for h in [70.0, 130.0, 200.0] {
            let (mut tor, mut czyta) = (0, vec![]);
            for n in 0..env("ILE", 8) {
                fastrand::seed(n * 77 + h as u64);
                let (mut z, _) = silnik("pies", 150, false, los(100.0, 1800.0));
                let (mut x, y, mut v) = (los(150.0, 400.0), los(450.0, 900.0), vec![]);
                for c in t.chars() {
                    let w = h * 0.6;
                    let k: Vec<Vec<P>> = match c {
                        'A' => vec![l(x, y, w, h, &[(0.0, 0.0), (0.5, 1.0), (1.0, 0.0)]), l(x, y, w, h, &[(0.2, 0.4), (0.8, 0.4)])],
                        'L' => vec![l(x, y, w, h, &[(0.0, 1.0), (0.0, 0.0), (0.8, 0.0)])],
                        'M' => vec![l(x, y, w, h, &[(0.0, 0.0), (0.0, 1.0), (0.5, 0.4), (1.0, 1.0), (1.0, 0.0)])],
                        'O' => vec![elipsa(x + w / 2.0, y - h / 2.0, w / 2.0, h / 2.0)],
                        'T' => vec![l(x, y, w, h, &[(0.0, 1.0), (1.0, 1.0)]), l(x, y, w, h, &[(0.5, 1.0), (0.5, 0.0)])],
                        'K' => vec![l(x, y, w, h, &[(0.0, 1.0), (0.0, 0.0)]), l(x, y, w, h, &[(0.9, 1.0), (0.0, 0.5), (0.9, 0.0)])],
                        'D' => vec![l(x, y, w, h, &[(0.0, 0.0), (0.0, 1.0), (0.7, 0.8), (1.0, 0.5), (0.7, 0.2), (0.0, 0.0)])],
                        'I' => vec![l(x, y, w, h, &[(0.0, 1.0), (0.0, 0.0)])],
                        'N' => vec![l(x, y, w, h, &[(0.0, 0.0), (0.0, 1.0), (1.0, 0.0), (1.0, 1.0)])],
                        '7' => vec![l(x, y, w, h, &[(0.0, 1.0), (1.0, 1.0), (0.3, 0.0)])],
                        '2' => vec![l(x, y, w, h, &[(0.0, 0.8), (0.5, 1.0), (1.0, 0.7), (0.0, 0.0), (1.0, 0.0)])],
                        '4' => vec![l(x, y, w, h, &[(0.6, 1.0), (0.0, 0.3), (1.0, 0.3)]), l(x, y, w, h, &[(0.7, 0.6), (0.7, 0.0)])],
                        _ => vec![l(x, y, w, h, &[(0.0, 1.0), (0.0, 0.0)])],
                    };
                    v.extend(k);
                    x += if c == 'I' { h * 0.35 } else { w + h * 0.25 };
                }
                let mut kr = kreski(&v);
                for (k, t) in crate::pismo::wyjmij_slowa(&mut kr, 1.0) { czyta.push(t.clone()); z.dodaj_napis(k, t); }
                for (k, c) in rysunek::podziel(&WZORCE, &kr, 1.0) { z.dodaj_dorysowany(k, c, &[]); }
                tor += z.tor.is_some() as u32;
            }
            println!("{t} {h}: tor {tor}, przeczytał {czyta:?}");
        }
    }
}

fn stare_serca(z: &mut Silnik, ile: usize, y: f32) {
    let l = rysunek::WBUDOWANE.lines().filter_map(rysunek::wczytaj_wiersz).find(|p| RZECZY[p.0].0 == "serce").unwrap();
    for i in 0..ile {
        let x = 60.0 + (i % 14) as f32 * 130.0;
        let k: Vec<Vec<P>> = l.1.iter().map(|k| k.iter().map(|p| (x + p.0 * 0.35, y + p.1 * 0.35)).collect()).collect();
        z.dodaj_rysunki(vec![(kreski(&k), Some(l.0))]);
    }
    for r in &mut z.malowanie.rysunki { r.ogladany = true; }
    z.malowanie.kolejka_czysc();
    z.zacznij(Stan::Siedzi, 1.0);
}
/// Pulpit z wieloma starymi rysunkami: nowy tor wypycha najstarsze, a ich znikanie zmienia wersję kresek.
#[test]
#[ignore]
fn ra_limit_rysunkow() {
    for starych in [0, 8, 11, 12, 13, 14, 15] {
        let (mut zaczal, mut meta, mut prob) = (0, 0, 0);
        for n in 0..env("ILE", 20) {
            fastrand::seed(n * 5 + 2);
            let (mut z, mut b) = silnik("pies", 150, n % 2 == 0, los(100.0, 1800.0));
            z.ust.gadanie_min = 0;
            stare_serca(&mut z, starych, 20.0);
            // Pięć płotków, każdy to jeden rysunek.
            let k: Vec<Vec<P>> = (0..5).map(|i| { let x = 400.0 + i as f32 * 200.0; vec![(x, 900.0), (x, 820.0), (x + 40.0, 820.0), (x + 40.0, 900.0)] }).collect();
            oddaj(&mut z, &k);
            prob += 1;
            let (mut t, mut m, mut przed) = (false, false, z.stan);
            for _ in 0..60 * 60 {
                krok(&mut z, &mut b, (30.0, 30.0), false);
                t |= z.stan == Stan::Tor;
                m |= przed == Stan::Tor && z.stan == Stan::Trik(Trik::Podskoki);
                przed = z.stan;
            }
            zaczal += t as u32;
            meta += m as u32;
        }
        println!("starych {starych} + 5 nowych: zaczął {zaczal}, meta {meta} z {prob}");
    }
}
/// Słoneczko dorysowane w trakcie, głaskanie i złapanie: czy kiedykolwiek (20 minut) wróci na tor.
#[test]
#[ignore]
fn ra_powrot_po_przerwie() {
    for co in ["nic", "głask", "chwyt", "słońce", "zmazana ostatnia", "pytanie"] {
        let mut wrocil = 0;
        for n in 0..8 {
            fastrand::seed(n * 5 + 2);
            let (mut z, mut b) = silnik("pies", 150, false, los(100.0, 1800.0));
            z.ust.gadanie_min = 0;
            let k: Vec<Vec<P>> = (0..6).map(|i| { let x = 300.0 + i as f32 * 200.0; vec![(x, 900.0), (x, 820.0), (x + 40.0, 820.0), (x + 40.0, 900.0)] }).collect();
            oddaj(&mut z, &k);
            while !z.tor.as_ref().is_some_and(|t| t.etap >= 2) { krok(&mut z, &mut b, (30.0, 30.0), false); }
            match co {
                "głask" => z.poglaszcz(),
                "chwyt" => { z.chwyc(); for _ in 0..20 { let k = (z.x + 1.0, z.y - 40.0); krok(&mut z, &mut b, k, true); } z.pusc(); }
                "słońce" => { oddaj(&mut z, &[elipsa(1600.0, 200.0, 50.0, 50.0)]); }
                "zmazana ostatnia" => { let id = z.malowanie.rysunki.last().unwrap().id; z.malowanie.zmaz(Some(id)); }
                "pytanie" => { z.zapytaj("Tak?".into()); }
                _ => { while z.tor.is_some() { krok(&mut z, &mut b, (30.0, 30.0), false); } }
            }
            let (mut w, mut poza) = (false, false);
            for _ in 0..60 * 60 * 20 {
                krok(&mut z, &mut b, (30.0, 30.0), false);
                poza |= z.stan != Stan::Tor;
                if poza && z.stan == Stan::Tor { w = true; break; }
            }
            wrocil += w as u32;
        }
        println!("{co}: wrócił na tor w 20 min {wrocil}/8");
    }
}
/// Pismo sprawdzane po jednym kształcie, bo inne testy Windows Ink gryzą się ze sobą.
#[test]
#[ignore]
fn ra_pismo_ksztalt() {
    crate::pismo::rozgrzej();
    std::thread::sleep(std::time::Duration::from_millis(1500));
    let r = env("R", 0) as usize;
    let (mut zabral, mut stracony, mut torow, mut co) = (0, 0, 0, vec![]);
    let ile = env("ILE", 12);
    for n in 0..ile {
        fastrand::seed(n * 7919 + r as u64 * 31);
        let (mut z, _) = silnik("pies", 150, false, los(100.0, 1800.0));
        let k = tor_ludzki(r, 1.0, 0);
        oddaj(&mut z, &k);
        let byl = z.tor.is_some();
        torow += byl as u32;
        let mut kr = kreski(&k);
        let slowa = crate::pismo::wyjmij_slowa(&mut kr, 1.0);
        if slowa.is_empty() { continue; }
        zabral += 1;
        co.push(slowa.iter().map(|s| s.1.clone()).collect::<Vec<_>>().join("|"));
        let (mut z, _) = silnik("pies", 150, false, 900.0);
        for (k, t) in slowa { z.dodaj_napis(k, t); }
        for (k, c) in rysunek::podziel(&WZORCE, &kr, 1.0) { z.dodaj_dorysowany(k, c, &[]); }
        stracony += (byl && z.tor.is_none()) as u32;
    }
    println!("WYNIK {:24} torów {torow}/{ile}, wziął za napis {zabral}, tor stracony {stracony} {co:?}", KSZTALTY.get(r).unwrap_or(&"mieszany"));
}
/// Dwa zwierzaki: ile przeszkód zostaje w torze.
#[test]
#[ignore]
fn ra_dwa_ile_przeszkod() {
    let (mut sam_, mut dwa, mut mniej, mut brak, mut prob) = (0, 0, 0, 0, 0);
    for n in 0..200 {
        fastrand::seed(n * 17 + 3);
        let (x, k) = (los(100.0, 900.0), tor_ludzki([17, 2, 0, 1][n as usize % 4], 0.7, 0));
        let (mut sam, _) = silnik("pies", 150, false, x);
        oddaj(&mut sam, &k);
        let Some(u) = sam.uklad_toru() else { continue };
        prob += 1;
        sam_ += u.przeszkody.len();
        let (mut a, _) = silnik("pies", 150, false, x);
        let (mut d, _) = silnik("kot", 150, false, x + 700.0);
        let (pa, pd) = ((a.x, a.y), (d.x, d.y));
        let gotowe = rysunek::podziel(&WZORCE, &kreski(&k), 1.0);
        let caly = a.podziel_tor(&mut d, &gotowe, &[]);
        for (i, (kr, co)) in gotowe.into_iter().enumerate() {
            if let Some((_, drugi)) = caly.as_ref().filter(|c| c.0.contains(&i)) { (if *drugi { &mut d } else { &mut a }).dodaj_dorysowany(kr, co, &[]); continue; }
            let (p, q) = rysunek::ramka(&kr);
            let s = ((p.0 + q.0) / 2.0, q.1);
            (if odl(s, pa) <= odl(s, pd) { &mut a } else { &mut d }).dodaj_dorysowany(kr, co, &[]);
        }
        let ile = |z: &Silnik| z.tor.as_ref().map_or(0, |_| z.uklad_toru().map_or(0, |u| u.przeszkody.len()));
        let i = ile(&a).max(ile(&d));
        dwa += i;
        brak += (i == 0) as u32;
        mniej += (i > 0 && i < u.przeszkody.len()) as u32;
    }
    println!("prób {prob}: przeszkód średnio sam {:.1}, przy dwóch {:.1}; tor ucięty {mniej}, brak toru {brak}", sam_ as f32 / prob as f32, dwa as f32 / prob as f32);
}

/// Kilka zwykłych rysunków daleko nad torem: czy przeszkadzają go rozpoznać.
#[test]
#[ignore]
fn ra_inne_rysunki_na_ekranie() {
    for plotkow in [3, 4, 5, 6] {
        let mut v = vec![];
        for starych in 0..7 {
            fastrand::seed(starych as u64);
            let (mut z, _) = silnik("pies", 150, false, 200.0);
            stare_serca(&mut z, starych, 200.0);
            let k: Vec<Vec<P>> = (0..plotkow).map(|i| { let x = 400.0 + i as f32 * 200.0; vec![(x, 900.0), (x, 820.0), (x + 40.0, 820.0), (x + 40.0, 900.0)] }).collect();
            oddaj(&mut z, &k);
            v.push((starych, z.tor.is_some()));
        }
        println!("{plotkow} płotków, (serduszek wysoko nad nimi, rozpoznany): {v:?}");
    }
}
/// Zwierzak idzie na start przez środek toru, a kreski ma po drodze.
#[test]
#[ignore]
fn ra_stoi_w_srodku() {
    let (mut prob, mut meta, mut nie, mut opis) = (0, 0, 0, vec![]);
    for n in 0..env("ILE", 80) {
        fastrand::seed(n * 23 + 9);
        let (r, graw) = ([0, 1, 2, 17][n as usize % 4], n % 8 < 4);
        let s = [90, 150, 220][n as usize % 3];
        let y = if graw { 1026.0 } else { los(500.0, 980.0) };
        let ile = 5 + n as usize % 5;
        let odst = los(90.0, 170.0);
        let mut k = vec![];
        for i in 0..ile { k.extend(ksztalt(r, 90.0 + i as f32 * odst, y + los(-8.0, 5.0), los(70.0, 150.0)).0.iter().map(|k| reka(k, 0.7))); }
        let (mut z, mut b) = silnik(["pies", "slon", "papuga", "mysz"][n as usize / 4 % 4], s, graw, 90.0 + ile as f32 * odst * los(0.3, 0.7));
        z.ust.gadanie_min = 0;
        if !graw { z.y = y; }
        oddaj(&mut z, &k);
        if z.tor.is_none() { continue; }
        prob += 1;
        let (mut przed, mut ok) = (z.stan, false);
        for _ in 0..60 * 70 {
            krok(&mut z, &mut b, (30.0, 30.0), false);
            if przed == Stan::Tor && z.stan == Stan::Trik(Trik::Podskoki) { ok = true; break; }
            if z.tor.is_none() && z.stan != Stan::Tor { break; }
            przed = z.stan;
        }
        if ok { meta += 1 } else { nie += 1; opis.push(format!("{n} {} r={r} graw={graw} s={s}: {przed:?} -> {:?} t={:.1}", z.g.id, z.stan, z.t)); }
    }
    println!("stoi w środku: prób {prob}, meta {meta}, nie {nie} {:#?}", opis.iter().take(8).collect::<Vec<_>>());
}
/// Tor przy krawędzi i za nią, i tor obok dołu; na dwóch monitorach.
#[test]
#[ignore]
fn ra_krawedzie() {
    for (nazwa, x0, y0) in [("lewy brzeg drugiego monitora", -1960.0, 900.0), ("prawy brzeg", 1250.0, 900.0), ("przez styk monitorów", -420.0, 900.0), ("pod górną krawędzią", 500.0, 190.0), ("za dołem", 500.0, 1060.0)] {
        for graw in [false, true] {
            let mut w = std::collections::BTreeMap::<String, u32>::new();
            for n in 0..20 {
                fastrand::seed(n * 3 + 1);
                let (mut z, mut b) = silnik(["pies", "slon", "papuga"][n as usize % 3], [110, 150, 220][n as usize % 3], graw, los(-1500.0, 1700.0));
                z.ust.gadanie_min = 0;
                let mut k = vec![];
                for i in 0..5 { k.extend(ksztalt([17, 2, 0][n as usize % 3], x0 + i as f32 * 170.0, y0, 90.0).0.iter().map(|k| reka(k, 0.6))); }
                oddaj(&mut z, &k);
                if !doczekaj(&mut z, &mut b) { if n < 3 { println!("  {nazwa} {n} s={:.2} ({:.0},{:.0}) {:?} uklad={} {:?}", z.s, z.x, z.y, z.stan, z.uklad_toru().is_some(), z.malowanie.rysunki.iter().map(|r| (r.co.map(|c| RZECZY[c].0), (r.x - r.pol.0) as i32, (r.x + r.pol.0) as i32, (r.y - r.pol.1) as i32, (r.y + r.pol.1) as i32)).collect::<Vec<_>>()); } *w.entry("nie tor".into()).or_default() += 1; continue; }
                let (mut przed, mut wynik, mut poza) = (z.stan, String::from("0"), 0); let mut gdzie = vec![];
                for _ in 0..60 * 70 {
                    let p = (z.x, z.y);
                    krok(&mut z, &mut b, (30.0, 30.0), false);
                    if przed == Stan::Tor && z.stan == Stan::Tor && odl(p, (z.x, z.y)) > 45.0 * (z.s / 0.625).max(1.0) { wynik = "PRZESKOK".into(); break; }
                    if !EKRANY.iter().any(|e| e.zawiera((z.x, z.y - 4.0))) { poza += 1; if poza % 12 == 1 { gdzie.push((z.x as i32, z.y as i32)); } }
                    if przed == Stan::Tor && z.stan == Stan::Trik(Trik::Podskoki) { wynik = "meta".into(); break; }
                    if z.tor.is_none() && z.stan != Stan::Tor { wynik = format!("przerwał {:?}", std::mem::discriminant(&z.stan)); break; }
                    przed = z.stan;
                }
                if poza > 10 && std::env::var("OPIS").is_ok() { println!("  poza {nazwa} {n} {} s={:.2} {:?}", z.g.id, z.s, gdzie); }
                if poza > 10 { wynik += " POZA"; }
                *w.entry(wynik).or_default() += 1;
            }
            println!("{nazwa} graw={graw}: {w:?}");
        }
    }
}
#[test]
#[ignore]
fn ra_styk() {
    for (nazwa, x0) in [("prawy brzeg", 1250.0), ("przez styk", -420.0)] {
        for n in 0..3u64 {
            fastrand::seed(n * 3 + 1);
            let (mut z, mut b) = silnik("pies", 150, false, 900.0);
            z.ust.gadanie_min = 0;
            let mut k = vec![];
            for i in 0..5 { k.extend(ksztalt(2, x0 + i as f32 * 170.0, 900.0, 90.0).0.iter().map(|k| reka(k, 0.6))); }
            oddaj(&mut z, &k);
            let mut przed = String::new();
            for i in 0..60 * 400 {
                let s: String = format!("{:?}", z.stan).chars().take(60).collect();
                let klucz: String = s.chars().filter(|c| c.is_alphabetic()).collect();
                if klucz != przed { print!(" {}s:{s} |", i / 60); przed = klucz; }
                if z.stan == Stan::Tor { break; }
                krok(&mut z, &mut b, (30.0, 30.0), false);
            }
            println!("\n== {nazwa} {n} ogladane {:?}", z.malowanie.rysunki.iter().map(|r| r.ogladany).collect::<Vec<_>>());
        }
    }
}
/// Tor narysowany obok i nad więzieniem oraz ze zwierzakiem w więzieniu.
#[test]
#[ignore]
fn ra_wiezienie() {
    for (nazwa, wx) in [("zamknięty, tor obok", 0.0), ("więzienie puste obok toru", 500.0)] {
        let (mut tor, mut zle, mut meta) = (0, 0, 0);
        for n in 0..30u64 {
            fastrand::seed(n + 40);
            let (mut z, mut b) = silnik("pies", 150, n % 2 == 0, 300.0);
            z.ust.gadanie_min = 0;
            let (cx, dol) = (z.x + wx, z.y + 12.0);
            oddaj(&mut z, &[reka(&[(cx - 90.0, dol - 190.0), (cx + 90.0, dol - 190.0), (cx + 90.0, dol), (cx - 90.0, dol), (cx - 90.0, dol - 190.0)], 0.5)]);
            for _ in 0..60 * 3 { krok(&mut z, &mut b, (30.0, 30.0), false); }
            let zamkniety = z.w_pulapce();
            let mut k = vec![];
            for i in 0..5 { k.extend(ksztalt(2, 1000.0 + i as f32 * 170.0, dol - 10.0, 90.0).0.iter().map(|k| reka(k, 0.6))); }
            oddaj(&mut z, &k);
            let mut przed = z.stan;
            for _ in 0..60 * 90 {
                krok(&mut z, &mut b, (30.0, 30.0), false);
                if przed != Stan::Tor && z.stan == Stan::Tor { tor += 1; zle += (zamkniety && z.w_pulapce()) as u32; }
                if przed == Stan::Tor && z.stan == Stan::Trik(Trik::Podskoki) { meta += 1; break; }
                przed = z.stan;
            }
        }
        println!("{nazwa}: torów {tor}, meta {meta}, zaczęte w zamknięciu {zle} z 30");
    }
}
/// Tor i jedna zwykła rzecz narysowane za jednym wyjęciem ołówka; liczy się, gdzie w kolejności jest ta rzecz.
#[test]
#[ignore]
fn ra_tor_i_cos() {
    let l = rysunek::WBUDOWANE.lines().filter_map(rysunek::wczytaj_wiersz).find(|p| RZECZY[p.0].0 == "serce").unwrap();
    for (nazwa, gdzie, sx) in [("serce narysowane pierwsze", 0, 1700.0), ("w środku", 3, 1700.0), ("serce ostatnie (po prawej)", 5, 1700.0), ("serce ostatnie (po lewej)", 5, 60.0)] {
        let (mut zaraz, mut kiedys, mut meta) = (0, 0, 0);
        for n in 0..20u64 {
            fastrand::seed(n * 3 + 1);
            let (mut z, mut b) = silnik("pies", 150, n % 2 == 0, los(200.0, 1700.0));
            z.ust.gadanie_min = 0;
            let mut k = vec![];
            for i in 0..5 {
                if i == gdzie { k.extend(l.1.iter().map(|k| k.iter().map(|p| (sx + p.0, 380.0 + p.1)).collect::<Vec<_>>())); }
                k.extend(ksztalt(2, 400.0 + i as f32 * 170.0, 900.0, 90.0).0.iter().map(|k| reka(k, 0.6)));
            }
            if gdzie == 5 { k.extend(l.1.iter().map(|k| k.iter().map(|p| (sx + p.0, 380.0 + p.1)).collect::<Vec<_>>())); }
            oddaj(&mut z, &k);
            zaraz += z.tor.is_some() as u32;
            let (mut t, mut przed) = (false, z.stan);
            for _ in 0..60 * 60 * 5 {
                krok(&mut z, &mut b, (30.0, 30.0), false);
                t |= z.stan == Stan::Tor;
                if przed == Stan::Tor && z.stan == Stan::Trik(Trik::Podskoki) { meta += 1; break; }
                przed = z.stan;
            }
            kiedys += t as u32;
        }
        println!("{nazwa}: na tor od razu {zaraz}/20, w ciągu 5 minut {kiedys}/20, meta {meta}/20");
    }
}
/// Dwa rzędy przeszkód jeden nad drugim oraz rząd w dolnej części i półki wyżej.
#[test]
#[ignore]
fn ra_dwa_poziomy() {
    for (nazwa, dy, gora) in [("dwa rzędy co 260", 260.0, 2), ("dwa rzędy co 420", 420.0, 2), ("3 trójkąty i 3 półki 150 wyżej", 150.0, 99)] {
        let (mut tor, mut meta, mut ile, mut prob) = (0, 0, 0, 0);
        for n in 0..40u64 {
            fastrand::seed(n * 3 + 1);
            let (mut z, mut b) = silnik("pies", 150, n % 2 == 0, los(200.0, 1700.0));
            z.ust.gadanie_min = 0;
            let mut k = vec![];
            let n1 = if gora == 99 { 3 } else { 4 };
            for i in 0..n1 { k.extend(ksztalt(2, 300.0 + i as f32 * 180.0, 900.0, 90.0).0.iter().map(|k| reka(k, 0.6))); }
            for i in 0..n1 {
                let x = if gora == 99 { 840.0 } else { 300.0 } + i as f32 * 180.0;
                if gora == 99 { k.push(reka(&[(x, 900.0 - dy), (x + 90.0, 900.0 - dy)], 0.6)); } else { k.extend(ksztalt(2, x, 900.0 - dy, 90.0).0.iter().map(|k| reka(k, 0.6))); }
            }
            oddaj(&mut z, &k);
            prob += 1;
            ile += z.uklad_toru().map_or(0, |u| u.przeszkody.len());
            let (mut t, mut przed) = (false, z.stan);
            for _ in 0..60 * 90 {
                krok(&mut z, &mut b, (30.0, 30.0), false);
                t |= z.stan == Stan::Tor;
                if przed == Stan::Tor && z.stan == Stan::Trik(Trik::Podskoki) { meta += 1; break; }
                przed = z.stan;
            }
            tor += t as u32;
        }
        println!("{nazwa}: zaczął {tor}/{prob}, meta {meta}, przeszkód w torze średnio {:.1} z {}", ile as f32 / prob as f32, if gora == 99 { 6 } else { 8 });
    }
}

// ---------- druga runda ----------
fn wzor(n: &str, k: usize) -> Vec<Vec<P>> {
    let v: Vec<_> = rysunek::WBUDOWANE.lines().filter_map(rysunek::wczytaj_wiersz).filter(|p| RZECZY[p.0].0 == n).collect();
    v[k % v.len()].1.clone()
}
fn postaw(k: &[Vec<P>], x: f32, dol: f32, h: f32) -> (Vec<Vec<P>>, f32) {
    let v = kreski(k);
    let (a, b) = rysunek::ramka(&v);
    let f = h / (b.1 - a.1).max(1.0);
    (k.iter().map(|k| reka(&k.iter().map(|p| (x + (p.0 - a.0) * f, dol + (p.1 - b.1) * f)).collect::<Vec<P>>(), 0.6)).collect(), (b.0 - a.0) * f)
}
/// Zwykłe obrazki dzieci: kilka różnych rzeczy stojących na jednej linii bez narysowanej ziemi.
#[test]
#[ignore]
fn rb_scenki() {
    let sceny: [&[&str]; 16] = [&["drzewo", "kotek", "prezent"], &["drzewo", "domek", "drzewo", "kotek"], &["domek", "drzewo", "kotek", "ludzik"], &["ludzik", "pilka", "drzewo"], &["pilka", "lody", "balon"], &["kotek", "pilka", "prezent"], &["balon", "tort", "prezent", "balon"], &["prezent", "prezent", "choinka", "prezent"], &["choinka", "prezent", "balwan"], &["balon", "balon", "balon"], &["drzewo", "drzewo", "drzewo"], &["lody", "balon", "parasol"], &["chmura", "chmura", "slonce"], &["parasol", "pilka", "krzeslo"], &["kotek", "ludzik", "ludzik", "kotek"], &["krzeslo", "lozko", "domek"]];
    for sc in sceny {
        let (mut tor, mut co) = (0, std::collections::BTreeMap::<String, u32>::new());
        for n in 0..40u64 {
            fastrand::seed(n * 7 + 5);
            let (mut z, _) = silnik("pies", 150, false, los(100.0, 1800.0));
            let (mut x, dol, h, mut k) = (los(100.0, 300.0), los(500.0, 950.0), los(90.0, 170.0), vec![]);
            for r in sc.iter() {
                let (q, w) = postaw(&wzor(r, n as usize), x, dol + los(-12.0, 12.0), h * los(0.75, 1.25));
                k.extend(q);
                x += w + los(50.0, 130.0);
            }
            let v = oddaj(&mut z, &k);
            if z.uklad_toru().is_some() { tor += 1; *co.entry(opis(&v)).or_default() += 1; }
        }
        let mut c: Vec<_> = co.into_iter().collect();
        c.sort_by_key(|c| std::cmp::Reverse(c.1));
        c.truncate(3);
        println!("{} {:40} {tor}/40 {c:?}", if tor > 4 { "!!" } else { "  " }, sc.join("+"));
    }
}
fn uzgodnij(a: &mut Silnik, d: &mut Silnik) {
    d.przeszkody.obce.clone_from(&a.malowanie.rysunki);
    a.przeszkody.obce.clone_from(&d.malowanie.rysunki);
    d.przeszkody.obce.iter_mut().chain(&mut a.przeszkody.obce).for_each(|r| r.swoj = false);
    a.kreski_zmienione();
    d.kreski_zmienione();
}
/// To samo co `przybornik::oddaj_kreski` przy dwóch zwierzakach.
fn oddaj2(a: &mut Silnik, d: &mut Silnik, nowe: &[Vec<P>]) -> Option<bool> {
    let v = kreski(nowe);
    let mut stare = a.zabierz_ruszone(&v, 26.0);
    let ile_p = stare.len();
    stare.extend(d.zabierz_ruszone(&v, 26.0));
    let mut razem = v;
    razem.extend(stare.iter().flat_map(|r| r.na_ekranie()));
    let mut gotowe = rysunek::podziel(&WZORCE, &razem, 1.0);
    rysunek::oddaj_resztki(&mut gotowe, &razem, &stare.iter().flat_map(|r| r.na_ekranie()).collect::<Vec<_>>());
    let w = a.rozdaj_rysunki(Some(d), gotowe, &stare, ile_p);
    uzgodnij(a, d);
    w
}
fn oba(a: &mut Silnik, d: &mut Silnik, b: &mut Atrapa, c: &mut Atrapa) {
    krok(a, b, (30.0, 30.0), false);
    krok(d, c, (30.0, 30.0), false);
    if a.malowanie.wersja.wrapping_add(d.malowanie.wersja) != a.przeszkody.obce.len() as u32 + 1_000_000 { }
}
fn plotki(x: f32, ile: usize, y: f32) -> Vec<Vec<P>> {
    (0..ile).flat_map(|i| ksztalt(2, x + i as f32 * 170.0, y, 90.0).0.iter().map(|k| reka(k, 0.6)).collect::<Vec<_>>()).collect()
}
/// Jeden zamknięty, a tor rysowany obok jego więzienia: czy drugi, wolny, na niego pójdzie.
#[test]
#[ignore]
fn rb_dwa_wiezienie() {
    for (nazwa, odst) in [("tor zaczyna się tuż przy więzieniu", 150.0), ("tor dalej", 420.0)] {
        let (mut prob, mut tor, mut czyj) = (0, 0, [0, 0]);
        for n in 0..30u64 {
            fastrand::seed(n + 40);
            let (mut a, mut b) = silnik("pies", 150, n % 2 == 0, 300.0);
            let (mut d, mut c) = silnik("kot", 150, n % 2 == 0, 1700.0);
            (a.ust.gadanie_min, d.ust.gadanie_min) = (0, 0);
            let (cx, dol) = (a.x, a.y + 12.0);
            oddaj2(&mut a, &mut d, &[reka(&[(cx - 90.0, dol - 190.0), (cx + 90.0, dol - 190.0), (cx + 90.0, dol), (cx - 90.0, dol), (cx - 90.0, dol - 190.0)], 0.5)]);
            for _ in 0..60 * 3 { oba(&mut a, &mut d, &mut b, &mut c); }
            if !a.w_pulapce() { continue; }
            prob += 1;
            if let Some(w) = oddaj2(&mut a, &mut d, &plotki(cx + 90.0 + odst, 4, dol - 10.0)) { czyj[w as usize] += 1; }
            let mut t = false;
            for _ in 0..60 * 60 { oba(&mut a, &mut d, &mut b, &mut c); t |= a.stan == Stan::Tor || d.stan == Stan::Tor; }
            tor += t as u32;
        }
        println!("{nazwa}: prób {prob}, tor dostał zamknięty {} / wolny {}, ktoś pobiegł {tor}", czyj[0], czyj[1]);
    }
}
/// Jeden mieszka w pudełku, z którego oddawanie rysunków może zrobić cudze.
#[test]
#[ignore]
fn rb_dwa_domek() {
    for co in ["pudelko", "domek", "lozko"] {
        let (mut prob, mut zabrany, mut wiezien, mut tor) = (0, 0, 0, 0);
        for n in 0..40u64 {
            fastrand::seed(n + 40);
            let (mut a, mut b) = silnik("pies", 150, false, 300.0);
            let (mut d, mut c) = silnik("kot", 150, false, 1000.0);
            (a.ust.gadanie_min, d.ust.gadanie_min) = (0, 0);
            let k = postaw(&wzor(co, n as usize), 260.0, 900.0, 190.0).0;
            let kr = kreski(&k);
            a.dodaj_rysunki(vec![(kr, RZECZY.iter().position(|r| r.0 == co))]);
            uzgodnij(&mut a, &mut d);
            // Drugi ma swój płotek.
            d.dodaj_rysunki(vec![(kreski(&plotki(850.0, 1, 900.0)), None)]);
            uzgodnij(&mut a, &mut d);
            let mut wsz = false;
            for _ in 0..60 * 20 { oba(&mut a, &mut d, &mut b, &mut c); if a.malowanie.rysunki.first().is_some_and(|r| r.swoj) && a.stan == Stan::Rysunek && odl((a.x, a.y), (a.malowanie.rysunki[0].x, a.y)) < 40.0 { wsz = true; break; } }
            if !wsz { continue; }
            for _ in 0..60 { oba(&mut a, &mut d, &mut b, &mut c); }
            prob += 1;
            let r0 = a.malowanie.rysunki[0].clone();
            let opis0 = format!("swoj {} stan {:?} a.x {:.0} ramka {:.0}..{:.0}", r0.swoj, a.stan, a.x, r0.x - r0.pol.0, r0.x + r0.pol.0);
            oddaj2(&mut a, &mut d, &plotki(510.0, 2, 900.0));
            if std::env::var("OPIS").is_ok() && a.w_pulapce() { println!("  {n} {opis0} -> a {} d {} rys a {} d {}", a.w_pulapce(), d.w_pulapce(), a.malowanie.rysunki.len(), d.malowanie.rysunki.len()); }
            zabrany += a.malowanie.rysunki.is_empty() as u32;
            let mut w = a.w_pulapce();
            let mut t = false;
            for _ in 0..60 * 60 { oba(&mut a, &mut d, &mut b, &mut c); w |= a.w_pulapce() || d.w_pulapce(); t |= a.stan == Stan::Tor || d.stan == Stan::Tor; }
            wiezien += w as u32;
            tor += t as u32;
        }
        println!("{co}: w środku {prob}/40, dom oddany drugiemu {zabrany}, ktoś został więźniem {wiezien}, tor {tor}");
    }
}
/// Zwierzaki różnej wielkości: czy ten, co dostał tor, sam go rozpoznaje.
#[test]
#[ignore]
fn rb_dwa_rozmiary() {
    for (ra, rd) in [(150, 150), (400, 60), (60, 400), (300, 100), (100, 300)] {
        let (mut sama, mut samd, mut dany, mut nie, mut prob) = (0, 0, 0, 0, 0);
        for n in 0..100u64 {
            fastrand::seed(n * 17 + 3);
            let k = tor_ludzki([17, 2, 0, 1][n as usize % 4], 0.7, 0);
            let x = los(100.0, 1800.0);
            let (mut a, _) = silnik("pies", ra, false, x);
            let (mut d, _) = silnik("kot", rd, false, 1900.0 - x);
            let gotowe: Vec<_> = rysunek::podziel(&WZORCE, &kreski(&k), 1.0).into_iter().map(|(k, c)| Rysunek::nowy(0, k, c)).collect();
            prob += 1;
            sama += !a.tor_z(&gotowe).is_empty() as u32;
            samd += !d.tor_z(&gotowe).is_empty() as u32;
            if let Some(w) = oddaj2(&mut a, &mut d, &k) { dany += 1; nie += (if w { &d } else { &a }).tor.is_none() as u32; }
        }
        println!("rozmiary {ra}/{rd}: prób {prob}, pierwszy sam {sama}, drugi sam {samd}; oddany w całości {dany}, a ten nie umie {nie}");
    }
}
/// Fale i góry rysowane różnie.
#[test]
#[ignore]
fn rb_fale_gory() {
    for (nazwa, typ) in [("fala łagodna", 0), ("fala wysoka", 1), ("góry ostre", 2), ("góry z zaokrąglonymi szczytami", 3), ("góry strome jak zęby", 4), ("pagórki (łuki w dół ostre)", 5), ("łuki odwrócone (girlanda)", 6)] {
        let mut tor = 0;
        for n in 0..60u64 {
            fastrand::seed(n * 11 + 2);
            let (mut z, _) = silnik("pies", 150, false, 900.0);
            let (ile, w, h) = (3 + n as usize % 4, los(110.0, 220.0), if typ == 0 { los(45.0, 70.0) } else { los(90.0, 160.0) });
            let w = if typ == 4 { los(60.0, 100.0) } else { w };
            let k: Vec<P> = (0..=ile * 24).map(|i| {
                let f = i as f32 / 24.0;
                let q = f.fract();
                let tri = 1.0 - (2.0 * q - 1.0).abs();
                let y = match typ {
                    0 | 1 => 0.5 - 0.5 * (f * std::f32::consts::TAU).cos(),
                    2 | 4 => tri,
                    3 => tri.min(0.86) + if tri > 0.86 { (tri - 0.86) * 0.3 } else { 0.0 },
                    5 => (1.0 - (2.0 * q - 1.0).powi(2)).max(0.0).sqrt(),
                    _ => 1.0 - (1.0 - (2.0 * q - 1.0).powi(2)).max(0.0).sqrt(),
                };
                (200.0 + f * w, 800.0 - y * h)
            }).collect();
            oddaj(&mut z, &[reka(&k, 0.7)]);
            tor += z.tor.is_some() as u32;
        }
        println!("{nazwa}: {tor}/60");
    }
}
/// Przerywany w kółko: ile razy ponawia i czy się nie zapętla; tor, z którego zostały dwie przeszkody.
#[test]
#[ignore]
fn rb_w_kolko() {
    for co in ["głask", "chwyt do więzienia", "gumka"] {
        let mut v = vec![];
        for n in 0..6u64 {
            fastrand::seed(n * 5 + 2);
            let (mut z, mut b) = silnik("pies", 150, false, 200.0);
            z.ust.gadanie_min = 0;
            oddaj(&mut z, &plotki(500.0, 5, 900.0));
            if co == "chwyt do więzienia" {
                let k = reka(&[(1500.0, 400.0), (1700.0, 400.0), (1700.0, 610.0), (1500.0, 610.0), (1500.0, 400.0)], 0.5);
                z.malowanie.rysunki.push(Rysunek::nowy(99, kreski(&[k]), None));
            }
            let (mut startow, mut byl, mut dymkow, mut nr) = (0, false, 0, z.nr_dymka);
            for i in 0..60 * 600 {
                krok(&mut z, &mut b, (30.0, 30.0), false);
                let t = z.tor.is_some();
                startow += (t && !byl) as u32;
                byl = t;
                dymkow += (z.nr_dymka != nr) as u32;
                nr = z.nr_dymka;
                if z.tor.as_ref().is_some_and(|t| t.etap >= 1) {
                    match co {
                        "głask" => z.poglaszcz(),
                        "gumka" => if let Some(id) = z.malowanie.rysunki.iter().find(|r| !r.znika).map(|r| r.id) { z.malowanie.zmaz(Some(id)); },
                        _ => { z.chwyc(); for _ in 0..30 { krok(&mut z, &mut b, (1600.0, 560.0), true); } z.pusc(); }
                    }
                }
                let _ = i;
            }
            v.push((startow, dymkow, z.w_pulapce()));
        }
        println!("{co}: (startów w 10 min, dymków, w pułapce) {v:?}");
    }
}
/// Litery z różnym odstępem: czy pismo dalej czyta.
#[test]
#[ignore]
fn rb_pismo_odstepy() {
    crate::pismo::rozgrzej();
    std::thread::sleep(std::time::Duration::from_millis(1500));
    for odst in [0.25, 0.45, 0.7, 0.95] {
        for t in ["KOT", "TATA", "OLA", "DOM"] {
            let (mut tor, mut czyta) = (0, vec![]);
            for n in 0..6u64 {
                fastrand::seed(n * 77 + 5);
                let h = 110.0;
                let (mut z, _) = silnik("pies", 150, false, 900.0);
                let (mut x, y, mut v) = (300.0, 700.0, vec![]);
                for c in t.chars() {
                    let w = h * 0.6;
                    let l = |q: &[P]| reka(&q.iter().map(|p| (x + p.0 * w, y - p.1 * h)).collect::<Vec<P>>(), 0.6);
                    v.extend(match c {
                        'A' => vec![l(&[(0.0, 0.0), (0.5, 1.0), (1.0, 0.0)]), l(&[(0.2, 0.4), (0.8, 0.4)])],
                        'L' => vec![l(&[(0.0, 1.0), (0.0, 0.0), (0.8, 0.0)])],
                        'M' => vec![l(&[(0.0, 0.0), (0.0, 1.0), (0.5, 0.4), (1.0, 1.0), (1.0, 0.0)])],
                        'O' => vec![elipsa(x + w / 2.0, y - h / 2.0, w / 2.0, h / 2.0)],
                        'T' => vec![l(&[(0.0, 1.0), (1.0, 1.0)]), l(&[(0.5, 1.0), (0.5, 0.0)])],
                        'K' => vec![l(&[(0.0, 1.0), (0.0, 0.0)]), l(&[(0.9, 1.0), (0.0, 0.5), (0.9, 0.0)])],
                        _ => vec![l(&[(0.0, 0.0), (0.0, 1.0), (0.7, 0.8), (1.0, 0.5), (0.7, 0.2), (0.0, 0.0)])],
                    });
                    x += w + h * odst;
                }
                let mut kr = kreski(&v);
                for (k, t) in crate::pismo::wyjmij_slowa(&mut kr, 1.0) { czyta.push(t.clone()); z.dodaj_napis(k, t); }
                for (k, c) in rysunek::podziel(&WZORCE, &kr, 1.0) { z.dodaj_dorysowany(k, c, &[]); }
                tor += z.tor.is_some() as u32;
            }
            println!("WYNIK odstęp {odst} {t}: tor {tor}/6, przeczytał {czyta:?}");
        }
    }
}
static NAD: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
/// Pułapka narysowana wokół zwierzaka, gdy biegnie po torze.
#[test]
#[ignore]
fn rb_klatka_w_biegu() {
    let (mut w, mut skok, mut meta, mut kiedys) = (0, 0, 0, 0);
    for n in 0..20u64 {
        fastrand::seed(n * 5 + 2);
        let (mut z, mut b) = silnik("pies", 150, n % 2 == 0, 200.0);
        z.ust.gadanie_min = 0;
        oddaj(&mut z, &plotki(400.0, 5, 900.0));
        while !z.tor.as_ref().is_some_and(|t| t.etap >= 2) { krok(&mut z, &mut b, (30.0, 30.0), false); }
        let (x, y) = (z.x, z.y);
        oddaj(&mut z, &[reka(&[(x - 130.0, y - 180.0), (x + 130.0, y - 180.0), (x + 130.0, y + 40.0), (x - 130.0, y + 40.0), (x - 130.0, y - 180.0)], 0.5)]);
        w += z.w_pulapce() as u32;
        let (mut m, mut k) = (false, false);
        for _ in 0..60 * 60 { let p = (z.x, z.y); krok(&mut z, &mut b, (30.0, 30.0), false); skok += (odl(p, (z.x, z.y)) > 60.0) as u32; m |= z.stan == Stan::Trik(Trik::Podskoki); k |= z.w_pulapce(); }
        meta += m as u32; kiedys += k as u32;
    }
    println!("klatka w biegu: od razu uwięziony {w}/20, w ciągu minuty {kiedys}, meta {meta}, przeskoków {skok}");
}

/// Dwa zwierzaki i tor rysowany po jednej przeszkodzie, z przerwami, w których ktoś zdąży podejść do pierwszej.
#[test]
#[ignore]
fn rc_dwa_po_jednym() {
    for (nazwa, xd) in [("drugi po drugiej stronie toru", 1500.0), ("drugi w połowie", 800.0), ("drugi daleko", 1850.0)] {
        for przerwa in [2.0, 8.0, 15.0] {
            let (mut tor, mut meta, mut rozdzielony, mut w0, mut razem) = (0, 0, 0, 0, 0);
            for n in 0..40u64 {
                fastrand::seed(n * 13 + 7);
                let (mut a, mut b) = silnik("pies", 150, n % 2 == 0, 300.0);
                let (mut d, mut c) = silnik("kot", 150, n % 2 == 0, xd);
                (a.ust.gadanie_min, d.ust.gadanie_min) = (0, 0); let mut wczesniej = false;
                for i in 0..5 {
                    if std::env::var("SAM").is_ok() { oddaj(&mut a, &plotki(450.0 + i as f32 * 170.0, 1, 1000.0)); } else { oddaj2(&mut a, &mut d, &plotki(450.0 + i as f32 * 170.0, 1, 1000.0)); }
                    for _ in 0..(przerwa * 60.0 * los(0.7, 1.3)) as u32 { oba(&mut a, &mut d, &mut b, &mut c); wczesniej |= a.stan == Stan::Tor || d.stan == Stan::Tor; }
                }
                let ma = |z: &Silnik| z.malowanie.rysunki.len();
                rozdzielony += (ma(&a) > 0 && ma(&d) > 0) as u32;
                let (mut t, mut m, mut pa, mut pd) = (false, false, a.stan, d.stan);
                for _ in 0..60 * 120 {
                    oba(&mut a, &mut d, &mut b, &mut c);
                    t |= a.stan == Stan::Tor || d.stan == Stan::Tor;
                    m |= pa == Stan::Tor && a.stan == Stan::Trik(Trik::Podskoki) || pd == Stan::Tor && d.stan == Stan::Trik(Trik::Podskoki);
                    (pa, pd) = (a.stan, d.stan);
                }
                tor += t as u32; w0 += wczesniej as u32; razem += (t || wczesniej) as u32; meta += m as u32;
            }
            println!("{nazwa}, co {przerwa} s: tor w ogóle {razem}/40, już w trakcie rysowania {w0}, po całości: tor {tor}/40, meta {meta}, przeszkody rozdzielone między oba {rozdzielony}");
        }
    }
}
/// Tor narysowany, gdy zwierzak siedzi zmniejszony w domku: czy zmiana skali po wyjściu nie przerywa toru.
#[test]
#[ignore]
fn rc_z_domku() {
    for (co, h) in [("domek", 110.0), ("domek", 190.0), ("pudelko", 110.0), ("auto", 110.0)] {
        for graw in [false, true] {
            let (mut prob, mut wejsc, mut meta, mut zmniejszony, mut kwestii) = (0, 0, 0, 0, 0);
            for n in 0..30u64 {
                fastrand::seed(n + 40);
                let (mut z, mut b) = silnik("pies", 150, graw, 700.0);
                z.ust.gadanie_min = 0;
                z.dodaj_rysunki(vec![(kreski(&postaw(&wzor(co, n as usize), 400.0, 1000.0, h).0), RZECZY.iter().position(|r| r.0 == co))]);
                for _ in 0..60 * 12 { krok(&mut z, &mut b, (30.0, 30.0), false); }
                zmniejszony += (z.malowanie.skala() < 0.97) as u32;
                oddaj(&mut z, &plotki(800.0, 5, 1000.0));
                prob += 1;
                let (mut przed, mut nr) = (z.stan, z.nr_dymka);
                for _ in 0..60 * 60 {
                    krok(&mut z, &mut b, (30.0, 30.0), false);
                    wejsc += (z.stan == Stan::Tor && przed != Stan::Tor) as u32;
                    if matches!(z.stan, Stan::Idzie { po: Po::Tor, .. }) && z.nr_dymka != nr { kwestii += 1; }
                    nr = z.nr_dymka;
                    if przed == Stan::Tor && z.stan == Stan::Trik(Trik::Podskoki) { meta += 1; break; }
                    przed = z.stan;
                }
            }
            println!("{co} {h} graw={graw}: prób {prob}, zmniejszony przy rysowaniu {zmniejszony}, wejść na tor {wejsc}, zapowiedzi {kwestii}, meta {meta}");
        }
    }
}

/// Dwa zwierzaki: ktoś dorysowuje resztę toru, gdy pierwszy już obejrzał początek. Dla porównania to samo z jednym zwierzakiem.
#[test]
#[ignore]
fn rc_dorysowany_tor() {
    for (ile0, ile1) in [(1, 2), (2, 1), (1, 3), (2, 2), (2, 3)] {
        for dwa in [false, true] {
            let (mut tor, mut dlugi, mut obejrzany) = (0, 0, 0);
            for n in 0..40u64 {
                fastrand::seed(n * 31 + 3);
                let (mut a, mut b) = silnik("pies", 150, false, 300.0);
                let (mut d, mut c) = silnik("kot", 150, false, 1250.0);
                (a.ust.gadanie_min, d.ust.gadanie_min) = (0, 0);
                let rys = |a: &mut Silnik, d: &mut Silnik, x: f32, ile: usize| if dwa { oddaj2(a, d, &plotki(x, ile, 1000.0)); } else { oddaj(a, &plotki(x, ile, 1000.0)); };
                rys(&mut a, &mut d, 450.0, ile0);
                for _ in 0..60 * 12 { krok(&mut a, &mut b, (30.0, 30.0), false); if dwa { krok(&mut d, &mut c, (30.0, 30.0), false); } }
                obejrzany += a.malowanie.rysunki.iter().any(|r| r.swoj) as u32;
                let co = |z: &Silnik| z.malowanie.rysunki.iter().map(|r| (r.x as i32, r.co.map(|c| RZECZY[c].0), r.swoj, z.malowanie.bawi_sie(r.id))).collect::<Vec<_>>(); let opis = format!("a {:?} {:?} d {:?} {:?}", a.stan, co(&a), d.stan, co(&d)); rys(&mut a, &mut d, 450.0 + ile0 as f32 * 170.0, ile1);
                let mut m = 0;
                for _ in 0..60 * 90 {
                    krok(&mut a, &mut b, (30.0, 30.0), false); if dwa { krok(&mut d, &mut c, (30.0, 30.0), false); }
                    for z in [&a, &d] { if z.stan == Stan::Tor { m = m.max(z.tor.as_ref().map_or(0, |t| t.ids.len())); } }
                }
                if std::env::var("OPIS").is_ok() && dwa && m < ile0 + ile1 { println!("   n={n} m={m} przed: {opis} | po: a {:?} d {:?}", a.malowanie.rysunki.iter().map(|r| r.x as i32).collect::<Vec<_>>(), d.malowanie.rysunki.iter().map(|r| r.x as i32).collect::<Vec<_>>()); } tor += (m > 0) as u32; dlugi += (m == ile0 + ile1) as u32;
            }
            println!("{ile0}+{ile1} zwierzaki {}: początek obejrzany {obejrzany}/40, pobiegł {tor}, po wszystkich przeszkodach {dlugi}", 1 + dwa as u32);
        }
    }
}
/// Lokator w swoim domku, a drugi stoi bliżej dołu domku: dorysowanie kreski do domku razem z torem i bez.
#[test]
#[ignore]
fn rc_lokator() {
    for (co, h) in [("pudelko", 190.0), ("pudelko", 420.0), ("domek", 420.0), ("lozko", 300.0)] {
        for z_torem in [false, true] {
            let (mut prob, mut oddany, mut wiezien) = (0, 0, 0);
            for n in 0..40u64 {
                fastrand::seed(n + 90);
                let (mut a, mut b) = silnik("pies", 150, false, 500.0);
                let (mut d, mut c) = silnik("kot", 150, false, 1500.0);
                (a.ust.gadanie_min, d.ust.gadanie_min) = (0, 0);
                a.dodaj_rysunki(vec![(kreski(&postaw(&wzor(co, n as usize), 460.0, 900.0, h).0), RZECZY.iter().position(|r| r.0 == co))]);
                let mut wsz = false;
                for _ in 0..60 * 20 { oba(&mut a, &mut d, &mut b, &mut c); if a.malowanie.rysunki.first().is_some_and(|r| r.swoj) && a.stan == Stan::Rysunek { wsz = true; break; } }
                if !wsz { continue; }
                for _ in 0..90 { oba(&mut a, &mut d, &mut b, &mut c); }
                let Some(r) = a.malowanie.rysunki.first().cloned() else { continue };
                prob += 1;
                (d.x, d.y) = (r.x + los(-20.0, 20.0), r.y + r.pol.1);
                let mut nowe = vec![vec![(r.x + r.pol.0 - 6.0, r.y), (r.x + r.pol.0 + 25.0, r.y + 5.0)]];
                if z_torem { nowe.extend(plotki(r.x + r.pol.0 + 160.0, 4, 900.0)); }
                oddaj2(&mut a, &mut d, &nowe);
                oddany += d.malowanie.rysunki.iter().any(|q| (q.x - r.x).abs() < r.pol.0 && q.pol.0 > 0.6 * r.pol.0) as u32;
                let mut w = false;
                for _ in 0..60 * 20 { oba(&mut a, &mut d, &mut b, &mut c); w |= a.w_pulapce() || d.w_pulapce(); }
                wiezien += w as u32;
            }
            println!("{co} {h} tor={z_torem}: prób {prob}, dom u drugiego {oddany}, ktoś więźniem {wiezien}");
        }
    }
}
/// Limit 16: zwierzak ma już `ile` starych rysunków i przejmuje tor.
#[test]
#[ignore]
fn rc_limit() {
    for ile in [8, 12, 14, 16] {
        let (mut stare_znikly, mut tor_znikl, mut meta) = (0, 0, 0);
        for n in 0..20u64 {
            fastrand::seed(n + 5);
            let (mut a, mut b) = silnik("pies", 150, false, 300.0);
            let (mut d, mut c) = silnik("kot", 150, false, 1800.0);
            (a.ust.gadanie_min, d.ust.gadanie_min) = (0, 0);
            for i in 0..ile { a.dodaj_rysunki(vec![(kreski(&postaw(&wzor("serce", i), 120.0 + i as f32 * 105.0, 300.0, 60.0).0), None)]); }
            d.dodaj_rysunki(vec![(kreski(&plotki(960.0, 1, 1000.0)), None), (kreski(&plotki(1130.0, 1, 1000.0)), None)]);
            uzgodnij(&mut a, &mut d);
            oddaj2(&mut a, &mut d, &plotki(450.0, 3, 1000.0));
            for z in [&a, &d] { for r in z.malowanie.rysunki.iter().filter(|r| r.znika) { if r.y < 500.0 { stare_znikly += 1 } else { tor_znikl += 1 } } }
            let (mut pa, mut pd, mut m) = (a.stan, d.stan, false);
            for _ in 0..60 * 60 { oba(&mut a, &mut d, &mut b, &mut c); m |= pa == Stan::Tor && a.stan == Stan::Trik(Trik::Podskoki) || pd == Stan::Tor && d.stan == Stan::Trik(Trik::Podskoki); (pa, pd) = (a.stan, d.stan); }
            meta += m as u32;
        }
        println!("{ile} starych + tor 5: zniknęło starych średnio {:.1}, przeszkód toru {:.1}, meta {meta}/20", stare_znikly as f32 / 20.0, tor_znikl as f32 / 20.0);
    }
}

/// Lokator w środku, dorysowana jedna kreska przy ścianie; `gdzie` stoi drugi. Liczony tylko sam lokator.
#[test]
#[ignore]
fn rc_lokator2() {
    for (co, h) in [("pudelko", 190.0), ("domek", 300.0), ("lozko", 190.0), ("auto", 190.0)] {
        for gdzie in ["jeden zwierzak", "daleko", "obok ściany", "na dole pośrodku", "pod spodem 40"] {
            let (mut prob, mut oddany, mut wiezien, mut przedtem) = (0, 0, 0, 0);
            for n in 0..40u64 {
                fastrand::seed(n + 90);
                let (mut a, mut b) = silnik("pies", 150, false, 500.0);
                let (mut d, mut c) = silnik("kot", 150, false, 1700.0);
                (a.ust.gadanie_min, d.ust.gadanie_min) = (0, 0);
                a.dodaj_rysunki(vec![(kreski(&postaw(&wzor(co, n as usize), 460.0, 900.0, h).0), RZECZY.iter().position(|r| r.0 == co))]);
                let mut wsz = false;
                for _ in 0..60 * 20 { oba(&mut a, &mut d, &mut b, &mut c); if a.malowanie.rysunki.first().is_some_and(|r| r.swoj) && a.stan == Stan::Rysunek { wsz = true; break; } }
                if !wsz { continue; }
                for _ in 0..90 { oba(&mut a, &mut d, &mut b, &mut c); }
                let Some(r) = a.malowanie.rysunki.first().cloned() else { continue };
                prob += 1;
                przedtem += a.w_pulapce() as u32;
                match gdzie {
                    "obok ściany" => (d.x, d.y) = (r.x + r.pol.0 + 45.0, r.y + r.pol.1),
                    "na dole pośrodku" => (d.x, d.y) = (r.x, r.y + r.pol.1),
                    "pod spodem 40" => (d.x, d.y) = (r.x, r.y + r.pol.1 + 40.0),
                    _ => {}
                }
                let nowe = vec![vec![(r.x + r.pol.0 - 6.0, r.y), (r.x + r.pol.0 + 25.0, r.y + 5.0)]];
                if gdzie == "jeden zwierzak" { oddaj(&mut a, &nowe); } else { oddaj2(&mut a, &mut d, &nowe); }
                oddany += d.malowanie.rysunki.iter().any(|q| (q.x - r.x).abs() < r.pol.0 && q.pol.0 > 0.6 * r.pol.0) as u32;
                let mut w = a.w_pulapce();
                for _ in 0..60 * 20 { oba(&mut a, &mut d, &mut b, &mut c); w |= a.w_pulapce(); }
                wiezien += w as u32;
            }
            println!("{co} drugi {gdzie}: prób {prob}, więzień przedtem {przedtem}, dom u drugiego {oddany}, lokator więźniem {wiezien}");
        }
    }
}
/// To samo co rc_limit, ale jeden zwierzak rysowany od razu: czy kolejka starych rysunków odkłada tor.
#[test]
#[ignore]
fn rc_limit_sam() {
    for ile in [0, 8, 12, 14, 16] {
        let (mut meta, mut kiedy, mut znikly) = (0, vec![], 0);
        for n in 0..20u64 {
            fastrand::seed(n + 5);
            let (mut a, mut b) = silnik("pies", 150, false, 300.0);
            a.ust.gadanie_min = 0;
            for i in 0..ile { a.dodaj_rysunki(vec![(kreski(&postaw(&wzor("serce", i), 120.0 + i as f32 * 105.0, 300.0, 60.0).0), None)]); }
            oddaj(&mut a, &plotki(450.0, 5, 1000.0));
            znikly += a.malowanie.rysunki.iter().filter(|r| r.znika).count();
            for i in 0..60 * 240 { let pa = a.stan; krok(&mut a, &mut b, (30.0, 30.0), false); if pa == Stan::Tor && a.stan == Stan::Trik(Trik::Podskoki) { meta += 1; kiedy.push(i / 60); break; } }
        }
        println!("{ile} starych, jeden zwierzak: zniknęło {:.1}, meta w 240 s {meta}/20, po sekundach {kiedy:?}", znikly as f32 / 20.0);
    }
}

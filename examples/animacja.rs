//! Zapętlone animacje stylu jako surowe klatki RGBA na stdout (do ffmpeg).
//! `animacja ruch` – chodzenie i pozy, `animacja sztuczki` – głaskanie, podnoszenie, salto, ciągnięcie okna.
use std::{f32::consts::TAU, io::Write};
use tiny_skia::{PathBuilder, Pixmap, PixmapPaint, Rect, Transform};
use zwierzak::{gatunki::pies::Zwierzak as Pies, plotno::*, szkielet::*};

const W: u32 = 960;
const H: u32 = 500;
const FPS: f32 = 25.0;
const PETLA: f32 = 9.0;

/// Ułożenie całego zwierzaka na kadrze; dodaje je silnik, nie rysunek.
#[derive(Clone, Copy)]
struct Uklad {
    x: f32,
    y: f32,
    skala: f32,
    obrot: f32,
    zgniot: f32,
    lot: f32,
}

fn wklej(kadr: &mut Pixmap, z: &Poza, u: Uklad) {
    let t = Transform::from_translate(u.x, u.y).pre_scale(u.skala, u.skala);
    let c = 1.0 / (1.0 + u.lot / 60.0);
    Plotno::nowe(kadr, t).elipsa(110.0, 211.0, 62.0 * c, 7.0 * c, alfa(0x14261D, 0.14 * c));
    let mut pm = Pixmap::new(W, H).unwrap();
    let mut p = Plotno::nowe(&mut pm, t);
    p.przesun(0.0, -u.lot);
    p.skaluj(1.0 + u.zgniot, 1.0 - u.zgniot, 110.0, ZIEMIA);
    p.obroc(u.obrot, 110.0, 140.0);
    rysuj(&mut p, &Pies, z);
    kadr.draw_pixmap(0, 0, naklejka(&pm, 2.6 * u.skala).as_ref(), &PixmapPaint::default(), Transform::identity(), None);
}

fn prostokat(x: f32, y: f32, w: f32, h: f32) -> tiny_skia::Path {
    PathBuilder::from_rect(Rect::from_xywh(x, y, w, h).unwrap())
}

fn kursor(p: &mut Plotno, x: f32, y: f32) {
    let mut b = PathBuilder::new();
    b.move_to(x, y);
    for (dx, dy) in [(0., 30.), (7., 23.5), (12., 34.), (17., 32.), (12., 21.5), (21., 21.)] {
        b.line_to(x + dx, y + dy);
    }
    b.close();
    let s = b.finish().unwrap();
    p.obrysuj(&s, 4.0, CIEMNY);
    p.wypelnij(&s, 0xFFFFFF);
}

fn okno(p: &mut Plotno, x: f32, y: f32) {
    p.wypelnij(&prostokat(x + 5.0, y + 7.0, 320.0, 210.0), alfa(0x14261D, 0.16));
    p.wypelnij(&prostokat(x, y, 320.0, 210.0), 0xFFFFFF);
    p.wypelnij(&prostokat(x, y, 320.0, 30.0), 0x14261D);
    p.linia(&[(x + 252.0, y + 17.0), (x + 262.0, y + 17.0)], 2.0, 0xFFFFFF);
    p.obrysuj(&prostokat(x + 276.0, y + 10.0, 9.0, 9.0), 2.0, 0xFFFFFF);
    p.linia(&[(x + 299.0, y + 10.0), (x + 308.0, y + 19.0)], 2.0, 0xFFFFFF);
    p.linia(&[(x + 308.0, y + 10.0), (x + 299.0, y + 19.0)], 2.0, 0xFFFFFF);
    for (i, w) in [220.0, 270.0, 180.0, 245.0].iter().enumerate() {
        p.linia(&[(x + 26.0, y + 62.0 + i as f32 * 34.0), (x + 26.0 + w, y + 62.0 + i as f32 * 34.0)], 9.0, 0xDCE9DD);
    }
}

/// Płynne dojście do celu, niezależne od liczby klatek.
fn dojdz(a: &mut f32, cel: f32, tempo: f32) {
    *a += (cel - *a) * (1.0 - (-tempo / FPS).exp());
}

fn ruch(kadr: &mut Pixmap, z: &mut Poza, t: f32) {
    let (ruch, siad, radosc, sen, patrz) = match t {
        t if t < 2.8 => (1.0, 0.0, 0.0, 0.0, (0.4, 0.0)),
        t if t < 3.8 => (0.0, 1.0, 0.0, 0.0, (-0.9, -0.7)),
        t if t < 4.6 => (0.0, 1.0, 0.0, 0.0, (0.9, -0.5)),
        t if t < 6.2 => (0.0, 1.0, 1.0, 0.0, (0.0, 0.0)),
        _ => (0.0, 0.0, 0.0, 1.0, (0.0, 0.0)),
    };
    dojdz(&mut z.ruch, ruch, 10.0);
    dojdz(&mut z.siad, siad, 9.0);
    dojdz(&mut z.radosc, radosc, 14.0);
    dojdz(&mut z.sen, sen, 6.0);
    dojdz(&mut z.patrz.0, patrz.0, 10.0);
    dojdz(&mut z.patrz.1, patrz.1, 10.0);
    z.krok = (t * 1.55).fract();
    let u = Uklad { x: 60.0, y: -20.0, skala: 1.6, obrot: 0.0, zgniot: 0.0, lot: 0.0 };
    wklej(kadr, z, u);
    wklej(kadr, &Poza { stroj: Stroj::PELNY, ..*z }, Uklad { x: 500.0, ..u });
    // Prawdziwa wielkość na ekranie: przechodzi przez cały kadr.
    let maly = Poza { ruch: 1.0, siad: 0.0, sen: 0.0, radosc: 0.0, ..*z };
    wklej(kadr, &maly, Uklad { x: lerp(-150.0, W as f32 + 10.0, t / PETLA), y: 360.0, skala: 0.6, ..u });
}

fn sztuczki(kadr: &mut Pixmap, z: &mut Poza, t: f32) {
    let mut u = Uklad { x: 260.0, y: 95.0, skala: 1.55, obrot: 0.0, zgniot: 0.0, lot: 0.0 };
    let (mut siad, mut radosc, mut wisi, mut pysk, mut idzie) = (0.0, 0.0, 0.0, 0.0, 0.0);
    let gladko = |a: f32, b: f32| {
        let x = ((t - a) / (b - a)).clamp(0.0, 1.0);
        x * x * (3.0 - 2.0 * x)
    };
    let mut wskaznik = (820.0, 60.0);
    let mut okno_x = None;
    if t < 2.4 {
        // Głaskanie po głowie.
        (siad, radosc) = (1.0, 1.0);
        wskaznik = (462.0 + (t * 9.0).sin() * 42.0, 166.0 - (t * 9.0).cos().abs() * 8.0);
    } else if t < 4.6 {
        // Podniesienie za kark i odłożenie z miękkim lądowaniem.
        u.lot = 62.0 * gladko(2.5, 3.0) * (1.0 - gladko(4.05, 4.25));
        wisi = if t < 4.2 { 1.0 } else { 0.0 };
        pysk = wisi;
        u.obrot = ((t - 2.5) * 7.0).sin() * 9.0 * gladko(2.5, 2.9) * (1.0 - gladko(3.8, 4.2));
        u.zgniot = if t > 4.2 { 0.16 * (-(t - 4.2) * 9.0).exp() * ((t - 4.2) * 22.0).cos() } else { 0.0 };
        wskaznik = (456.0, 178.0 - u.lot * u.skala);
    } else if t < 6.4 {
        // Salto: przykucnięcie, lot, lądowanie.
        let s = t - 4.7;
        let lot = (s - 0.35) / 0.75;
        u.zgniot = if s < 0.35 { 0.15 * gladko(4.7, 4.95) } else { 0.0 };
        if (0.0..1.0).contains(&lot) {
            u.lot = 46.0 * 4.0 * lot * (1.0 - lot);
            u.obrot = -360.0 * lot * lot * (3.0 - 2.0 * lot);
            u.zgniot = -0.08 * (1.0 - (lot * 2.0 - 1.0).abs());
        } else if lot >= 1.0 {
            u.zgniot = 0.18 * (-(s - 1.1) * 8.0).exp() * ((s - 1.1) * 20.0).cos();
            radosc = 1.0;
        }
    } else {
        // Ciągnie okno na sznurku, idąc tyłem.
        let c = gladko(6.9, 8.6);
        u.x = lerp(200.0, 30.0, c);
        u.obrot = -7.0 * gladko(6.7, 7.0) * (1.0 - gladko(8.6, 8.8));
        idzie = if (6.9..8.6).contains(&t) { 1.0 } else { 0.0 };
        okno_x = Some(lerp(300.0, 0.0, gladko(6.4, 6.7)) + u.x + 390.0);
        pysk = 0.35;
    }
    dojdz(&mut z.siad, siad, 11.0);
    dojdz(&mut z.radosc, radosc, 18.0);
    dojdz(&mut z.wisi, wisi, 16.0);
    dojdz(&mut z.pysk, pysk, 14.0);
    dojdz(&mut z.ruch, idzie, 12.0);
    z.krok = (1.0 - t * 1.9).rem_euclid(1.0);
    let id = Transform::identity();
    if let Some(x) = okno_x {
        okno(&mut Plotno::nowe(kadr, id), x, 190.0);
    }
    wklej(kadr, z, u);
    let p = &mut Plotno::nowe(kadr, id);
    if let Some(x) = okno_x {
        // Pyszczek po obrocie całej sylwetki; sznurek zwisa, dopóki piesek nie zacznie ciągnąć.
        let k = u.obrot.to_radians();
        let (dx, dy) = (32.0 * u.skala, (131.0 - 140.0) * u.skala);
        let m = (u.x + 110.0 * u.skala + dx * k.cos() - dy * k.sin(), u.y + 140.0 * u.skala + dx * k.sin() + dy * k.cos());
        let zwis = lerp(34.0, 3.0, gladko(6.7, 7.0));
        let srodek = ((m.0 + x) / 2.0, (m.1 + 262.0) / 2.0 + zwis);
        let sznur = [m, srodek, (x + 5.0, 262.0)];
        p.linia(&sznur, 9.0, 0xFFFFFF);
        p.linia(&sznur, 5.0, 0xF25353);
        p.elipsa(m.0 - 3.0, m.1, 7.0, 6.0, 0xC92B3E);
        p.elipsa(x + 5.0, 262.0, 7.0, 7.0, 0xC92B3E);
    }
    if t < 2.9 {
        for i in 0..5 {
            let w = t - 0.35 * i as f32 - 0.3;
            if (0.0..1.2).contains(&w) {
                let kol = [0xF25353, 0xFF8E97][i % 2];
                serce(p, 366.0 + i as f32 * 48.0 + (w * 5.0).sin() * 7.0, 178.0 - w * 70.0, 15.0 * (w * 7.0).min(1.0) * (1.2 - w).min(0.3) / 0.3, kol);
            }
        }
    }
    kursor(p, wskaznik.0, wskaznik.1);
}

fn main() {
    let scena = match std::env::args().nth(1).as_deref() {
        Some("sztuczki") => sztuczki,
        _ => ruch,
    };
    let mut z = Poza::default();
    let mut out = std::io::stdout().lock();
    let n = (PETLA * FPS) as usize;
    // Pierwszy obieg tylko rozpędza ruch, drugi trafia do pliku, dzięki temu pętla się skleja.
    for i in 0..n * 2 {
        let t = (i % n) as f32 / FPS;
        z.mrug = [1.3f32, 3.75, 4.4, 6.6].iter().map(|m| (1.0 - (t - m).abs() / 0.1).max(0.0)).fold(0.0, f32::max);
        z.czas = t * TAU * 3.0 / PETLA;
        let mut kadr = Pixmap::new(W, H).unwrap();
        kadr.fill(kolor(0xDCE9DD, 1.0));
        scena(&mut kadr, &mut z, t);
        if i >= n {
            out.write_all(kadr.data()).unwrap();
        }
    }
}

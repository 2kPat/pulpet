//! Zima: śnieżka, bałwan, zaspa pod domkiem, czapa śniegu na dachu i płatki.
use crate::{plotno::*, szkielet::*};
use std::f32::consts::{PI, TAU};
use tiny_skia::{Pixmap, PremultipliedColorU8, Transform};

const BIEL: u32 = 0xFFFFFF;
const CIEN: u32 = 0xD3E4F2;

fn kula(p: &mut Plotno, x: f32, y: f32, r: f32) {
    p.elipsa(x, y, r, r * 0.95, pion(y - r, BIEL, y + r, CIEN));
    p.elipsa(x - r * 0.35, y - r * 0.4, r * 0.28, r * 0.2, alfa(BIEL, 0.9));
}

/// Mała rzecz: śnieżka; `rozprysk` 0..1 to rozbicie na cząstki.
pub fn sniezka(p: &mut Plotno, rozprysk: f32) {
    if rozprysk <= 0.0 {
        kula(p, 0.0, 6.0, 15.0);
        p.linia(&[(-6., 12.), (2., 15.), (8., 11.)], 2.0, alfa(0x9DBBD3, 0.6));
        return;
    }
    let r = 1.0 - rozprysk;
    p.elipsa(0.0, 4.0, 15.0 * r, 13.0 * r, BIEL);
    for i in 0..9 {
        let k = i as f32 / 9.0 * TAU + 0.3;
        let d = 5.0 + 22.0 * rozprysk.sqrt();
        p.elipsa(k.cos() * d, 4.0 + k.sin() * d * 0.8, 6.0 * r, 5.5 * r, if i % 2 == 0 { BIEL } else { CIEN });
    }
}

/// Bałwan przy domku; (0,0) = środek podstawy. `ile` 0..1 to postęp lepienia.
pub fn balwan(p: &mut Plotno, czas: f32, ile: f32) {
    let etap = |a: f32, b: f32| {
        let x = ((ile - a) / (b - a)).clamp(0.0, 1.0);
        x * x * (3.0 - 2.0 * x)
    };
    let (dol, srodek, glowa, stroj) = (etap(0.0, 0.35), etap(0.35, 0.65), etap(0.65, 0.88), etap(0.88, 1.0));
    if dol <= 0.02 {
        // Po rozwalonym bałwanie zostaje kopczyk, z którego powstanie następny.
        return kopczyk(p, 0.0, 30.0);
    }
    p.obroc((czas * 1.3).sin() * 1.2 * stroj, 0.0, 0.0);
    kula(p, 0.0, -28.0 * dol, 32.0 * dol);
    if srodek > 0.02 {
        brzuszek(p, czas, -66.0, 24.0 * srodek, stroj);
    }
    if glowa > 0.02 {
        kula(p, 0.0, -98.0, 20.0 * glowa);
        buzia(p, -98.0, 20.0, stroj);
    }
}
/// Środki kul ustawionych jedna na drugiej.
fn srodki(r: &[f32]) -> Vec<f32> {
    let mut y = -r[0] * 0.88;
    let mut q = vec![y];
    for w in r.windows(2) {
        y -= (w[0] + w[1]) * 0.7;
        q.push(y);
    }
    q
}
pub fn wysokosc(r: &[f32]) -> f32 {
    r[r.len() - 1] - srodki(r)[r.len() - 1]
}
/// Bałwan użytkownika z kul o dowolnych promieniach; `klap` spłaszcza świeżo położoną kulę.
pub fn stos(p: &mut Plotno, czas: f32, r: &[f32], stroj: f32, klap: f32) {
    p.elipsa(0.0, -1.0, r[0] * 0.95, r[0] * 0.13, alfa(0x14261D, 0.16));
    p.obroc((czas * 1.3).sin() * 1.2 * stroj, 0.0, 0.0);
    for (i, (&r1, y)) in r.iter().zip(srodki(r)).enumerate() {
        p.grupa(|p| {
            if i + 1 == r.len() {
                p.skaluj(1.0 + 0.16 * klap, 1.0 - 0.2 * klap, 0.0, y + r1);
            }
            if i == 1 {
                brzuszek(p, czas, y, r1, stroj);
            } else {
                kula(p, 0.0, y, r1);
            }
            if i == 2 {
                buzia(p, y, r1, stroj);
            }
        });
    }
}
fn brzuszek(p: &mut Plotno, czas: f32, y: f32, r: f32, stroj: f32) {
    p.grupa(|p| {
        p.przesun(0.0, y);
        let k = r / 24.0;
        p.skaluj(k, k, 0.0, 0.0);
        if stroj > 0.0 {
            // Patyki machają powoli na przywitanie.
            let m = (czas * 2.2).sin() * 4.0;
            for (s, m) in [(-1.0, 0.0), (1.0, m)] {
                p.linia(&[(s * 18.0, -4.0), (s * 40.0, -18.0 - m)], 3.6, 0x7A4B2E);
                p.linia(&[(s * 33.0, -14.0 - m * 0.7), (s * 38.0, -28.0 - m)], 2.8, 0x7A4B2E);
            }
        }
        kula(p, 0.0, 0.0, 24.0);
        for y in [-7.0, 5.0] {
            p.elipsa(4.0, y, 2.8 * stroj, 2.8 * stroj, CIEMNY);
        }
    });
}
/// Szalik, oczy, marchewka i cylinder na głowie o promieniu `r` ze środkiem na wysokości `y`.
fn buzia(p: &mut Plotno, y: f32, r: f32, stroj: f32) {
    if stroj <= 0.0 {
        return;
    }
    p.grupa(|p| {
        p.przesun(0.0, y);
        p.skaluj(r / 20.0, r / 20.0, 0.0, 0.0);
        p.linia(&[(-15., 15.), (0., 19.), (15., 15.)], 8.0, 0x2FB389);
        p.linia(&[(9., 17.), (13., 34.)], 7.0, 0x259A74);
        for x in [-5.0, 11.0] {
            p.elipsa(x, -3.0, 3.4, 4.2, CIEMNY);
            p.elipsa(x + 1.0, -4.6, 1.2, 1.4, BIEL);
            p.elipsa(x + (x - 3.0) * 0.55, 4.0, 3.6, 2.4, alfa(0xF4756B, 0.45));
        }
        p.plama(&[(2., 0.), (18., 3.5), (2., 5.5)], 0xF28C2E);
        p.linia(&[(-1., 9.), (4., 10.5), (9., 9.)], 1.8, CIEMNY);
        p.obroc(-9.0, 0.0, -16.0);
        p.skaluj(stroj, stroj, 0.0, -14.0);
        cylinder(p);
    });
}
fn cylinder(p: &mut Plotno) {
    p.wypelnij(&wielokat(&[(-12., -16.), (-13., -38.), (13., -38.), (12., -16.)]), pion(-38.0, 0x4A3040, -16.0, CIEMNY));
    p.linia(&[(-12., -19.), (12., -19.)], 5.0, 0xF25353);
    p.linia(&[(-20., -15.), (20., -15.)], 5.0, CIEMNY);
}
/// Kupka śniegu leżąca na ziemi, środek podstawy w (x, 0).
pub fn kopczyk(p: &mut Plotno, x: f32, r: f32) {
    let q: Vec<P> = [(-1.0, 0.0), (-0.72, -0.34), (-0.28, -0.6), (0.2, -0.52), (0.66, -0.3), (1.0, 0.0), (0.5, 0.1), (-0.5, 0.1)].iter().map(|(a, b)| (x + a * r, b * r)).collect();
    p.wypelnij(&plama(&q), pion(-0.6 * r, BIEL, 0.1 * r, CIEN));
}
/// Rozpad bałwana z kul o podanych promieniach; `t` 0..1, `bok` = jak daleko w bok może polecieć śnieg.
pub fn rozpad(p: &mut Plotno, r: &[f32], t: f32, ubrany: bool, bok: f32) {
    let s = t * 0.9;
    let y = srodki(r);
    kopczyk(p, 0.0, r[0] * (0.4 + 0.55 * (t * 2.5).min(1.0)));
    for (j, (&r1, &y1)) in r.iter().zip(&y).enumerate() {
        for i in 0..9 {
            let k = i as f32 * 2.4 + j as f32 * 1.3;
            let (vx, vy) = (k.cos() * (40.0 + r1 * 2.2), -70.0 - 45.0 * (i % 3) as f32 - 25.0 * j as f32);
            let g = r1 * (0.46 - 0.1 * (i % 3) as f32) * (1.0 - 0.75 * t * t);
            let y = (y1 + k.sin() * r1 * 0.6 + vy * s + 330.0 * s * s).min(-g * 0.5);
            kula(p, bok * ((k.cos() * r1 * 0.55 + vx * s) / bok).tanh(), y, g);
        }
    }
    if ubrany {
        let (r1, y1) = (r[r.len() - 1], y[y.len() - 1]);
        let k = r1 / 20.0;
        let znika = (1.0 - (t - 0.7).max(0.0) / 0.3).max(0.0);
        p.grupa(|p| {
            p.przesun(26.0 * k * t, (y1 - 150.0 * s + 330.0 * s * s).min(-10.0 * k));
            p.obroc(t * 300.0, 0.0, -26.0);
            p.skaluj(k * znika, k * znika, 0.0, -26.0);
            cylinder(p);
        });
        p.grupa(|p| {
            p.przesun(-30.0 * k * t, (y1 - 90.0 * s + 330.0 * s * s).min(-3.0));
            p.obroc(-t * 420.0, 0.0, 0.0);
            p.skaluj(k * znika, k * znika, 0.0, 0.0);
            p.plama(&[(-8., -3.), (10., 0.), (-8., 3.)], 0xF28C2E);
        });
    }
}

/// Wał śniegu przed domkiem, od `x0` do `x1`.
pub fn zaspa(p: &mut Plotno, x0: f32, x1: f32) {
    let n = 14;
    let gora: Vec<P> = (0..=n)
        .map(|i| {
            let k = i as f32 / n as f32;
            let brzeg = (k * PI).sin().max(0.0).sqrt();
            (lerp(x0, x1, k), 214.0 - brzeg * (7.0 + 3.0 * (i as f32 * 1.9).sin()))
        })
        .collect();
    let mut q = gora.clone();
    q.extend((0..=n).rev().map(|i| (lerp(x0, x1, i as f32 / n as f32), 219.0)));
    p.wypelnij(&plama(&q), pion(202.0, BIEL, 219.0, CIEN));
}

/// Dla każdej kolumny pierwszy nieprzezroczysty wiersz; -1 = pusto.
pub fn szczyty(pm: &Pixmap) -> Vec<i32> {
    let (w, q) = (pm.width() as usize, pm.pixels());
    (0..w).map(|x| (0..pm.height() as usize).find(|y| q[y * w + x].alpha() > 140).map_or(-1, |y| y as i32)).collect()
}
/// Kładzie śnieg na górnej krawędzi rysunku. `puste` = szczyty domku bez lokatora:
/// tam, gdzie zwierzak wystaje ponad dach, śnieg się nie pojawia.
pub fn czapa(pm: &mut Pixmap, s: f32, puste: &[i32]) {
    let teraz = szczyty(pm);
    let (w, h) = (pm.width() as i32, pm.height() as i32);
    let okno = (4.0 * s).max(2.0) as i32;
    for x in 0..w {
        let y = teraz[x as usize];
        if y < 0 || (y - puste[x as usize]).abs() > 3 {
            continue;
        }
        let sasiad = |d: i32| teraz.get((x + d).clamp(0, w - 1) as usize).copied().filter(|v| *v >= 0).unwrap_or(h);
        let stromo = (sasiad(-okno) - sasiad(okno)).abs() as f32 / (2.0 * okno as f32);
        let brzeg = (sasiad(-okno).max(sasiad(okno)) - y) as f32 / okno as f32;
        let f = x as f32 / s;
        let grubosc = (8.5 + 2.2 * (f * 0.33).sin() + 1.6 * (f * 0.71 + 1.0).sin()) * s / (1.0 + (stromo - 1.2).max(0.0) + (brzeg - 2.0).max(0.0) * 0.6);
        for i in 0..=(grubosc.ceil() as i32) {
            if y + i >= h {
                break;
            }
            let kryje = (grubosc - i as f32).clamp(0.0, 1.0);
            let c = if grubosc - (i as f32) < 2.4 * s { [0xDB, 0xE9, 0xF5] } else { [255; 3] };
            let q = &mut pm.pixels_mut()[((y + i) * w + x) as usize];
            let a = q.alpha();
            let mix = |t: u8, z: u8| (t as f32 * kryje * a as f32 / 255.0 + z as f32 * (1.0 - kryje)) as u8;
            if let Some(n) = PremultipliedColorU8::from_rgba(mix(c[0], q.red()).min(a), mix(c[1], q.green()).min(a), mix(c[2], q.blue()).min(a), a) {
                *q = n;
            }
        }
    }
}

/// Płatek śniegu na ekran: sześć ramion, a najmniejsze to miękkie kropki.
pub fn platek(bok: u32, obrot: f32) -> Pixmap {
    let mut pm = Pixmap::new(bok, bok).unwrap();
    let s = bok as f32 / 20.0;
    let mut p = Plotno::nowe(&mut pm, Transform::from_scale(s, s));
    p.przesun(10.0, 10.0);
    p.obroc(obrot, 0.0, 0.0);
    // Delikatny cień trzyma płatek widocznym na białych stronach.
    if bok < 11 {
        p.elipsa(0.0, 0.0, 8.5, 8.5, alfa(0x5B8DB8, 0.35));
        p.elipsa(0.0, 0.0, 6.8, 6.8, alfa(BIEL, 0.95));
        return pm;
    }
    for (grubosc, kolor) in [(4.2, alfa(0x5B8DB8, 0.4)), (2.2, BIEL.into())] {
        for i in 0..6 {
            let k = i as f32 * PI / 3.0;
            let (c, s) = (k.cos(), k.sin());
            p.linia(&[(0.0, 0.0), (c * 7.6, s * 7.6)], grubosc, kolor);
            for d in [-0.5f32, 0.5] {
                p.linia(&[(c * 4.4, s * 4.4), (c * 4.4 + (k + d).cos() * 3.0, s * 4.4 + (k + d).sin() * 3.0)], grubosc * 0.75, kolor);
            }
        }
    }
    pm
}

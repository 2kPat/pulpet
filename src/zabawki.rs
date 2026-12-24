//! Rysunki zabawek. Małe: środek w (0,0), promień do 26, spód na y=22.
//! Duże: płótno zwierzaka 240×240, podłoga y=210, część za nim i przed nim.
use crate::{plotno::*, rzeczy::Rzecz, szkielet::{serce, CIEMNY}};
use std::f32::consts::{PI, TAU};

pub fn mala(p: &mut Plotno, r: Rzecz, czas: f32) {
    match r {
        Rzecz::Pilka => pilka(p),
        Rzecz::DuzaPilka => duza_pilka(p),
        Rzecz::Klebek => klebek(p),
        Rzecz::Laser => laser(p, czas),
        Rzecz::Wiklina => wiklina(p),
        Rzecz::Skarpetka => p.grupa(|p| {
            p.skaluj(0.9, 0.9, 0.0, 22.0);
            skarpetka(p);
        }),
        Rzecz::Rolka => rolka(p),
        Rzecz::Szyszka => szyszka(p),
        Rzecz::Myszka => myszka(p, czas),
        Rzecz::Blyskotka => blyskotka(p, czas),
        Rzecz::Opona => opona(p),
        Rzecz::Balonik => balonik(p, czas),
        Rzecz::GumowaKaczka => kaczuszka(p),
        r if r.duza() => p.grupa(|p| {
            p.skaluj(0.25, 0.25, 0.0, 0.0);
            p.przesun(-120.0, -122.0);
            duza_tyl(p, r, czas);
            duza_przod(p, r, czas);
        }),
        _ => kamyk(p),
    }
}
pub fn duza_tyl(p: &mut Plotno, r: Rzecz, czas: f32) {
    match r {
        Rzecz::Kolowrotek => kolowrotek_tyl(p, czas),
        Rzecz::Kaluza => kaluza_tyl(p, czas),
        Rzecz::Lilia => lilia_tyl(p, czas),
        Rzecz::Konar => konar_tyl(p, czas),
        Rzecz::GoraceZrodlo => zrodlo_tyl(p, czas),
        Rzecz::Dzwonek => dzwonek_tyl(p, czas),
        Rzecz::Babelki => babelki_tyl(p, czas),
        Rzecz::Tunel => tunel_tyl(p),
        Rzecz::Szczotka => szczotka_tyl(p, czas),
        Rzecz::Karton => karton_tyl(p),
        Rzecz::Hustawka => hustawka_tyl(p, czas),
        _ => {}
    }
}
pub fn duza_przod(p: &mut Plotno, r: Rzecz, czas: f32) {
    match r {
        Rzecz::Kolowrotek => kolowrotek_przod(p, czas),
        Rzecz::Kaluza => kaluza_przod(p, czas),
        Rzecz::Lilia => lilia_przod(p, czas),
        Rzecz::Konar => konar_przod(p, czas),
        Rzecz::GoraceZrodlo => zrodlo_przod(p, czas),
        Rzecz::Dzwonek => dzwonek_przod(p),
        Rzecz::Babelki => babelki_przod(p, czas),
        Rzecz::Tunel => tunel_przod(p),
        Rzecz::Szczotka => szczotka_przod(p, czas),
        Rzecz::Karton => karton_przod(p),
        Rzecz::Hustawka => hustawka_przod(p),
        _ => {}
    }
}

// ---------- Pomocnicze ----------
/// Punkt na elipsie; kąt w radianach, rośnie zgodnie z ruchem wskazówek zegara.
pub(crate) fn na_elipsie(s: P, rx: f32, ry: f32, kat: f32) -> P {
    (s.0 + rx * kat.cos(), s.1 + ry * kat.sin())
}
/// Łuk elipsy jako punkty do `linia` albo `plama`.
pub(crate) fn luk(s: P, rx: f32, ry: f32, od: f32, do_: f32) -> Vec<P> {
    (0..=16).map(|i| na_elipsie(s, rx, ry, lerp(od, do_, i as f32 / 16.0))).collect()
}
/// Miękki odblask na kulistych rzeczach.
fn odblask(p: &mut Plotno, x: f32, y: f32, rx: f32, ry: f32, a: f32) {
    p.grupa(|p| {
        p.obroc(-38.0, x, y);
        p.elipsa(x, y, rx, ry, alfa(0xFFFFFF, a));
    });
}
/// Czteroramienna iskierka.
pub(crate) fn iskierka(p: &mut Plotno, x: f32, y: f32, r: f32, k: u32) {
    let w = r * 0.24;
    p.wypelnij(&wielokat(&[(x, y - r), (x + w, y - w), (x + r, y), (x + w, y + w), (x, y + r), (x - w, y + w), (x - r, y), (x - w, y - w)]), k);
}
/// Listek od nasady (0,0) w prawo, z nerwem.
fn listek(p: &mut Plotno, (x, y): P, dl: f32, kat: f32, k: u32) {
    p.grupa(|p| {
        p.przesun(x, y);
        p.obroc(kat, 0.0, 0.0);
        p.plama(&[(0., 0.), (dl * 0.3, -dl * 0.24), (dl * 0.7, -dl * 0.2), (dl, 0.), (dl * 0.7, dl * 0.2), (dl * 0.3, dl * 0.24)], pion(-dl * 0.25, jasniej(k, 0.18), dl * 0.25, ciemniej(k, 0.1)));
        p.linia(&[(dl * 0.08, 0.), (dl * 0.8, 0.)], (dl * 0.06).max(1.0), alfa(ciemniej(k, 0.4), 0.45));
    });
}

// ---------- Małe ----------
fn pilka(p: &mut Plotno) {
    let kula = elipsa(0.0, 0.0, 22.0, 22.0).unwrap();
    p.wypelnij(&kula, promien((-7.0, -9.0), 34.0, 0xE9F76B, 0xB3D233));
    p.przytnij(&kula, |p| {
        for (x, y) in [(-25.0, 9.0), (25.0, -9.0)] {
            p.obrysuj(&elipsa(x, y + 0.9, 19.0, 19.0).unwrap(), 3.8, alfa(0x7E9A1E, 0.35));
            p.obrysuj(&elipsa(x, y, 19.0, 19.0).unwrap(), 3.4, 0xFFFDF0);
        }
        odblask(p, -7.0, -14.0, 5.5, 2.8, 0.5);
    });
}

fn duza_pilka(p: &mut Plotno) {
    // Południki kuli z biegunem lekko w stronę patrzącego; to, co z tyłu, ląduje na krawędzi.
    const R: f32 = 22.0;
    let punkt = |dl: f32, sz: f32| {
        let (x, y, z) = (sz.sin() * dl.cos(), sz.sin() * dl.sin(), sz.cos());
        let (y, z) = (y * 0.9 - z * 0.44, y * 0.44 + z * 0.9);
        let (x, y) = (x * 0.94 - y * 0.34, x * 0.34 + y * 0.94);
        let d = if z < 0.0 { 1.3 / x.hypot(y).max(0.05) } else { 1.0 };
        (x * R * d, y * R * d)
    };
    let kula = elipsa(0.0, 0.0, R, R).unwrap();
    p.wypelnij(&kula, 0xFFF9EC);
    p.przytnij(&kula, |p| {
        for (i, k) in [0xF4626A, 0x4FA9E8, 0xFFCB45].into_iter().enumerate() {
            let (a, b) = (i as f32 * TAU / 3.0 + 1.1, i as f32 * TAU / 3.0 + 1.1 + TAU / 6.0);
            let sz = |j: usize| j as f32 * 0.16;
            let mut w: Vec<P> = (0..16).map(|j| punkt(a, sz(j))).collect();
            w.extend((1..6).map(|j| punkt(lerp(a, b, j as f32 / 6.0), sz(15))));
            w.extend((0..16).rev().map(|j| punkt(b, sz(j))));
            p.wypelnij(&wielokat(&w), k);
        }
        let b = punkt(0.0, 0.0);
        p.elipsa(b.0, b.1, 4.2, 3.6, 0xFFF9EC);
        // Cień od dołu i odblask robią z koła kulę.
        p.z_otworem(&elipsa(0.0, 0.0, 30.0, 30.0).unwrap(), &elipsa(-4.0, -5.0, 23.0, 23.0).unwrap(), alfa(0x5A2E3C, 0.14));
        odblask(p, -11.0, -11.0, 5.5, 3.0, 0.75);
    });
}

fn klebek(p: &mut Plotno) {
    const K: u32 = 0xF08CA8;
    p.linia(&[(2., 18.), (9., 20.8), (16., 19.), (21., 13.), (24., 8.), (23., 3.)], 2.8, ciemniej(K, 0.12));
    let kula = elipsa(-1.0, -0.5, 20.5, 20.5).unwrap();
    p.wypelnij(&kula, promien((-8.0, -9.0), 32.0, jasniej(K, 0.2), ciemniej(K, 0.12)));
    p.przytnij(&kula, |p| {
        // Trzy zwoje nici w różnych kierunkach, każdy przykrywa poprzedni.
        for (kat, y0, n) in [(62.0, -20.0, 6), (-58.0, -21.0, 5), (8.0, -4.0, 6)] {
            p.grupa(|p| {
                p.obroc(kat, 0.0, 0.0);
                let y = |i: f32| y0 + i * 5.0;
                let nic = |y: f32| [(-24.0, y + 7.0), (0.0, y), (24.0, y + 7.0)];
                let h = y(n as f32 - 1.0);
                p.plama(&[(-25., y0 + 5.), (0., y0 - 3.), (25., y0 + 5.), (25., h + 9.), (0., h + 2.5), (-25., h + 9.)], pion(y0, jasniej(K, 0.16), h, K));
                for i in 0..n {
                    p.linia(&nic(y(i as f32)), 1.5, alfa(ciemniej(K, 0.5), 0.5));
                    p.linia(&nic(y(i as f32) - 1.8), 1.1, alfa(jasniej(K, 0.7), 0.6));
                }
            });
        }
        p.z_otworem(&elipsa(0.0, 0.0, 30.0, 30.0).unwrap(), &elipsa(-5.0, -6.0, 22.0, 22.0).unwrap(), alfa(ciemniej(K, 0.7), 0.18));
    });
}

fn laser(p: &mut Plotno, czas: f32) {
    let r = 9.4 + (czas * 9.0).sin() * 0.6;
    for r in [r, r * 0.8] {
        p.elipsa(0.0, 0.0, r, r, Farba::Promien { s: (0.0, 0.0), r, c0: kolor(0xFF1F33, 1.0), c1: kolor(0xFF4455, 0.0) });
    }
    p.elipsa(0.0, 0.0, 4.4, 4.4, promien((0.0, 0.0), 4.6, 0xFFB9B4, 0xFF1F33));
}

fn wiklina(p: &mut Plotno) {
    const K: u32 = 0xE0AE6C;
    let kula = elipsa(0.0, 0.0, 22.0, 22.0).unwrap();
    p.wypelnij(&kula, promien((-4.0, -5.0), 26.0, 0xA8703F, 0x7A4A2E));
    p.przytnij(&kula, |p| {
        for (kat, ry) in [(15.0, 7.0), (75.0, 7.5), (135.0, 7.0), (45.0, 15.5), (105.0, 15.0), (165.0, 15.5)] {
            p.grupa(|p| {
                p.obroc(kat, 0.0, 0.0);
                let o = elipsa(0.0, 0.0, 21.0, ry).unwrap();
                p.obrysuj(&o, 5.0, alfa(0x5E3522, 0.6));
                p.obrysuj(&o, 3.6, K);
                p.obrysuj(&o, 1.0, jasniej(K, 0.45));
            });
        }
    });
    p.obrysuj(&elipsa(0.0, 0.0, 20.2, 20.2).unwrap(), 3.8, ciemniej(K, 0.08));
    p.obrysuj(&elipsa(0.0, 0.0, 20.6, 20.6).unwrap(), 1.0, jasniej(K, 0.4));
}

fn skarpetka(p: &mut Plotno) {
    const TLO: u32 = 0xFFF3DF;
    const PAS: u32 = 0xF2727B;
    const PIETA: u32 = 0x4DB6A6;
    let s = plama(&[(-15., -19.), (-6., -20.5), (3., -19.), (3.5, -8.), (5., 0.), (13., 5.), (22., 9.), (24.5, 15.5), (20., 21.), (8., 22.), (-6., 21.5), (-14., 18.), (-16.5, 10.), (-15.5, -4.)]);
    p.wypelnij(&s, TLO);
    p.przytnij(&s, |p| {
        for (a, b) in [((-20., -9.5), (8., -9.5)), ((-20., -1.5), (9., -1.5)), ((-20., 9.), (9., 2.)), ((13.5, 1.), (5., 26.)), ((19., 2.), (11.5, 27.))] {
            p.linia(&[a, b], 4.2, PAS);
        }
        p.elipsa(-15.0, 18.0, 10.5, 9.0, PIETA);
        p.elipsa(26.0, 15.0, 8.0, 11.0, PIETA);
        p.linia(&[(-12., 23.), (6., 24.), (22., 22.)], 5.0, alfa(0x5A2E3C, 0.14));
        p.linia(&[(-13.5, -14.), (-14.5, 4.)], 2.4, alfa(0xFFFFFF, 0.5));
    });
    // Ściągacz.
    p.linia(&[(-14., -19.5), (3., -19.5)], 9.0, PIETA);
    for x in [-13.0, -8.0, -3.0, 2.0] {
        p.linia(&[(x, -22.0), (x, -17.0)], 1.5, alfa(ciemniej(PIETA, 0.5), 0.5));
    }
}

fn rolka(p: &mut Plotno) {
    const K: u32 = 0xD9A46E;
    let mut w = luk((-11.0, 0.0), 8.6, 18.5, PI * 0.5, PI * 1.5);
    w.extend(luk((12.0, 0.0), 8.6, 18.5, -PI * 0.5, PI * 0.5));
    let bok = wielokat(&w);
    p.wypelnij(&bok, pion(-19.0, jasniej(K, 0.28), 19.0, ciemniej(K, 0.16)));
    p.przytnij(&bok, |p| {
        // Spiralne szwy tektury.
        for x in [-24.0, -9.0, 6.0] {
            p.linia(&[(x, 22.0), (x + 4.0, 6.0), (x + 13.0, -8.0), (x + 24.0, -21.0)], 2.0, alfa(ciemniej(K, 0.45), 0.4));
        }
        p.linia(&[(-15., -12.5), (4., -12.5)], 3.0, alfa(0xFFFFFF, 0.35));
        // Resztka papieru.
        p.plama(&[(-22., 2.), (-16., 0.), (-12., 4.), (-9., 1.), (-6., 8.), (-7., 20.), (-22., 22.)], 0xFFF9EE);
    });
    p.elipsa(12.0, 0.0, 8.6, 18.5, jasniej(K, 0.42));
    p.elipsa(12.4, 0.0, 6.2, 14.8, pion(-15.0, 0x6E4430, 15.0, 0xA06A45));
}

fn szyszka(p: &mut Plotno) {
    const K: u32 = 0xA5673F;
    // Kępka igieł zamiast liści, żeby nie wyglądała jak owoc.
    for i in 0..9 {
        let q = na_elipsie((0.0, -13.0), 20.0, 11.0, -PI * (0.02 + i as f32 * 0.12));
        p.linia(&[(0., -13.), q], 1.9, [0x4E9E5C, 0x6CBF6A][i % 2]);
    }
    p.linia(&[(0., -14.), (1., -23.)], 4.4, 0x7C4B32);
    // Rzędy od czubka w górę: wyższe łuski nachodzą na niższe i odstają na boki.
    for (y, pol, n, s) in [(17.0, 0.0, 1, 0.8), (12.5, 5.0, 2, 0.9), (7.0, 9.5, 3, 1.0), (1.0, 12.0, 4, 1.05), (-5.0, 10.5, 3, 1.1), (-10.0, 6.5, 2, 1.05), (-13.0, 0.0, 1, 1.0)] {
        for i in 0..n {
            let x = if n == 1 { 0.0 } else { lerp(-pol, pol, i as f32 / (n - 1) as f32) };
            p.grupa(|p| {
                p.przesun(x, y);
                p.obroc(-x * 3.4, 0.0, -4.0);
                p.skaluj(s, s, 0.0, 0.0);
                let luska = [(0., -8.), (6.4, -4.), (5.2, 1.5), (0., 5.6), (-5.2, 1.5), (-6.4, -4.)];
                p.plama(&luska, ciemniej(K, 0.45));
                p.plama(&luska.map(|(x, y)| (x * 0.92, y - 1.3)), jasniej(K, 0.42));
                p.plama(&luska.map(|(x, y)| (x * 0.84, y * 0.95 - 3.2)), pion(-10.0, ciemniej(K, 0.22), 2.0, K));
            });
        }
    }
}

fn myszka(p: &mut Plotno, czas: f32) {
    const K: u32 = 0x9FB4CE;
    let maj = (czas * 9.0).sin() * 2.0;
    p.linia(&[(-15., 13.), (-21., 11. + maj * 0.5), (-22., 4. + maj), (-25., 0. + maj)], 3.0, 0xF59CAB);
    // Kluczyk kręci się wokół pionowej osi, więc skrzydełka zwężają się i rosną.
    p.linia(&[(-8., -5.), (-8., -13.)], 3.4, 0xD9971F);
    p.grupa(|p| {
        let s = (czas * 5.0).cos();
        p.skaluj(s.signum() * s.abs().max(0.25), 1.0, -8.0, -17.0);
        for x in [-13.2, -2.8] {
            p.elipsa(x, -17.5, 5.6, 5.6, 0xFFC93C);
            p.elipsa(x, -17.5, 2.2, 2.2, 0xB97A12);
        }
        p.elipsa(-8.0, -16.0, 2.6, 3.2, 0xFFC93C);
    });
    p.elipsa(11.0, -4.0, 7.5, 8.0, ciemniej(K, 0.2));
    p.plama(&[(-18., 14.), (-17., 2.), (-6., -7.), (8., -5.), (18., 4.), (24., 12.), (20., 17.), (4., 18.), (-13., 18.)], pion(-7.0, jasniej(K, 0.25), 18.0, ciemniej(K, 0.1)));
    p.linia(&[(-12., 0.), (-5., -3.5)], 2.6, alfa(0xFFFFFF, 0.55));
    p.elipsa(3.5, -4.5, 7.8, 8.4, ciemniej(K, 0.06));
    p.elipsa(4.0, -3.8, 5.0, 5.6, 0xF9B4BE);
    p.elipsa(14.5, 6.5, 2.7, 3.3, CIEMNY);
    p.elipsa(13.7, 5.3, 1.1, 1.2, 0xFFFFFF);
    p.elipsa(9.5, 12.2, 3.0, 2.0, alfa(0xFF7F86, 0.5));
    p.elipsa(24.0, 11.5, 2.5, 2.3, 0xF2727B);
    for x in [-9.0, 9.5] {
        p.elipsa(x, 17.4, 4.8, 4.8, 0x6B5A8E);
        p.elipsa(x, 17.4, 2.0, 2.0, 0xFFC93C);
    }
}

fn blyskotka(p: &mut Plotno, czas: f32) {
    const K: u32 = 0x63C7EE;
    p.grupa(|p| {
        p.przesun(0.0, 1.0);
        let klejnot = wielokat(&[(-12., -14.), (12., -14.), (20., -4.), (0., 19.), (-20., -4.)]);
        p.obrysuj(&klejnot, 4.0, ciemniej(K, 0.12));
        p.wypelnij(&klejnot, K);
        for (t, k) in [
            ([(-12., -14.), (-20., -4.), (-9., -4.)], miks(K, 0xFFFFFF, 0.35)),
            ([(-12., -14.), (0., -14.), (-9., -4.)], miks(K, 0xFFFFFF, 0.75)),
            ([(0., -14.), (9., -4.), (-9., -4.)], miks(K, 0xFFFFFF, 0.5)),
            ([(0., -14.), (12., -14.), (9., -4.)], miks(K, 0xFFFFFF, 0.15)),
            ([(-20., -4.), (-9., -4.), (0., 19.)], ciemniej(K, 0.08)),
            ([(-9., -4.), (9., -4.), (0., 19.)], miks(K, 0xFFFFFF, 0.2)),
            ([(9., -4.), (20., -4.), (0., 19.)], miks(K, 0x4A6FD0, 0.55)),
            ([(12., -14.), (20., -4.), (9., -4.)], miks(K, 0x4A6FD0, 0.3)),
        ] {
            p.wypelnij(&wielokat(&t), k);
        }
    });
    for (x, y, r, f) in [(14.0, -14.0, 8.5, 0.0), (-16.0, 9.0, 6.0, 2.1), (-15.0, -15.0, 4.5, 4.2)] {
        let s = 0.55 + 0.45 * (czas * 3.2 + f).sin();
        iskierka(p, x, y, r * s + 1.0, 0xFFE27A);
        iskierka(p, x, y, r * s * 0.6, 0xFFFFFF);
    }
}

fn kamyk(p: &mut Plotno) {
    const K: u32 = 0xA3AFC0;
    let s = plama(&[(-21., 4.), (-19., -9.), (-7., -18.5), (9., -18.), (20., -8.), (22.5, 5.), (15., 17.), (0., 21.), (-14., 17.)]);
    p.wypelnij(&s, promien((-8.0, -10.0), 36.0, jasniej(K, 0.4), ciemniej(K, 0.14)));
    p.przytnij(&s, |p| {
        p.linia(&[(-26., 9.), (-8., 5.), (8., 9.), (28., 2.)], 5.0, jasniej(K, 0.6));
        p.linia(&[(-26., 15.), (-8., 11.5), (8., 15.), (28., 8.5)], 1.8, alfa(jasniej(K, 0.7), 0.7));
        for (x, y, r) in [(6., -9., 1.8), (12., -5., 1.2), (3., -4., 1.0), (-3., 15.5, 1.5), (13., 12.5, 1.3)] {
            p.elipsa(x, y, r, r * 0.85, alfa(ciemniej(K, 0.5), 0.4));
        }
        odblask(p, -9.0, -10.5, 5.5, 2.8, 0.65);
    });
}

const GUMA: u32 = 0x5A4F5E;

fn opona(p: &mut Plotno) {
    // Klocki bieżnika i „napisy” na boku: po nich widać, że opona się toczy.
    for i in 0..22 {
        let a = i as f32 * TAU / 22.0;
        p.linia(&[na_elipsie((0.0, 0.0), 18.0, 18.0, a), na_elipsie((0.0, 0.0), 19.9, 19.9, a)], 4.2, ciemniej(GUMA, 0.35));
    }
    p.z_otworem(&elipsa(0.0, 0.0, 20.6, 20.6).unwrap(), &elipsa(0.0, 0.0, 9.6, 9.6).unwrap(), GUMA);
    p.obrysuj(&elipsa(0.0, 0.0, 16.0, 16.0).unwrap(), 5.0, jasniej(GUMA, 0.14));
    p.obrysuj(&elipsa(0.0, 0.0, 10.2, 10.2).unwrap(), 2.8, ciemniej(GUMA, 0.4));
    p.obrysuj(&elipsa(0.0, 0.0, 12.6, 12.6).unwrap(), 1.8, 0xFFF3DF);
    for i in 0..8 {
        let a = (i / 4) as f32 * PI + (i % 4) as f32 * 0.32 - 2.05;
        p.linia(&luk((0.0, 0.0), 17.0, 17.0, a, a + 0.12), 2.4, 0xFFC93C);
    }
}

fn balonik(p: &mut Plotno, czas: f32) {
    const K: u32 = 0xF4626A;
    let maj = (czas * 3.0).sin();
    p.linia(&[(-1., 13.), (1., 18.), (6., 20.), (10., 16. + maj), (15., 16. + maj), (18., 19.5 + maj)], 2.4, 0xD9971F);
    p.plama(&[(-1., 9.), (4.5, 16.), (-1., 15.), (-6.5, 16.)], ciemniej(K, 0.24));
    let gumka = plama(&[(-1., -24.5), (10., -21.5), (16.5, -11.), (14.5, 0.), (7., 9.), (-1., 12.), (-9., 9.), (-16.5, 0.), (-18.5, -11.), (-12., -21.5)]);
    p.wypelnij(&gumka, promien((-7.0, -14.0), 32.0, jasniej(K, 0.26), ciemniej(K, 0.1)));
    serce(p, 1.0, -4.0, 7.6, 0xFFF9EC);
    odblask(p, -10.0, -14.5, 5.4, 2.8, 0.8);
}

fn kaczuszka(p: &mut Plotno) {
    const K: u32 = 0xFFD23F;
    p.plama(&[(-24.5, -3.), (-17., 3.5), (-6., 3.), (6., 1.), (18., 4.), (22., 11.5), (17.5, 19.5), (5., 22.), (-9., 22.), (-19.5, 17.5), (-24., 8.)], pion(-3.0, jasniej(K, 0.2), 22.0, 0xF6AE2D));
    p.plama(&[(-15., 9.), (-6., 6.5), (4., 9.), (1., 15.), (-7., 17.), (-14., 14.5)], 0xF6B32F);
    p.plama(&[(-15., 7.5), (-6., 5.), (4., 7.5), (1., 13.5), (-7., 15.5), (-14., 13.)], jasniej(K, 0.12));
    p.linia(&[(5., -21.), (3., -23.5)], 3.0, K);
    p.elipsa(7.0, -9.0, 13.6, 13.0, promien((3.0, -14.0), 24.0, jasniej(K, 0.3), 0xF9BE36));
    p.plama(&[(16., -9.), (21., -9.5), (25.5, -6.), (22., -2.), (16., -1.5), (13.5, -5.)], 0xF5862E);
    p.linia(&[(15.5, -5.), (20., -4.6), (24., -5.8)], 1.6, ciemniej(0xF5862E, 0.4));
    p.elipsa(10.5, -12.5, 2.9, 3.6, CIEMNY);
    p.elipsa(9.6, -13.9, 1.2, 1.3, 0xFFFFFF);
    p.elipsa(5.5, -4.5, 3.4, 2.2, alfa(0xFF7F86, 0.55));
    odblask(p, 0.5, -15.5, 3.4, 1.8, 0.75);
}

// ---------- Kołowrotek ----------
const KOLO_T: P = (117.0, 107.0);
const KOLO_P: P = (116.0, 114.0);
const OBRECZ: u32 = 0x45B5A5;

fn kolowrotek_tyl(p: &mut Plotno, czas: f32) {
    // Nogi stojaka wychodzą spod osi i wystają u dołu.
    for x in [30.0, 210.0] {
        p.linia(&[KOLO_T, (x, 219.0)], 11.0, 0xF2A65A);
    }
    p.elipsa(KOLO_P.0, KOLO_P.1, 103.0, 103.0, 0xA9DDD2);
    p.elipsa(KOLO_T.0, KOLO_T.1, 90.0, 90.0, promien((100.0, 76.0), 130.0, 0xEDF4FF, 0xCFE0F5));
    // Dół ucieka w lewo, bo zwierzak biegnie w prawo.
    let obrot = czas * 2.6;
    for i in 0..6 {
        let a = obrot + i as f32 * TAU / 6.0;
        p.linia(&[na_elipsie(KOLO_T, 14.0, 14.0, a), na_elipsie(KOLO_T, 86.0, 86.0, a)], 7.0, 0xB4CCEA);
    }
    p.elipsa(KOLO_T.0, KOLO_T.1, 17.0, 17.0, 0xF2A65A);
    p.elipsa(KOLO_T.0, KOLO_T.1, 8.0, 8.0, 0xFFE0A8);
    p.obrysuj(&elipsa(KOLO_T.0, KOLO_T.1, 90.0, 90.0).unwrap(), 5.0, ciemniej(OBRECZ, 0.12));
    // Szczebelki między tylną a przednią obręczą.
    for i in 0..30 {
        let a = obrot + i as f32 * TAU / 30.0;
        p.linia(&[na_elipsie(KOLO_T, 90.0, 90.0, a), na_elipsie(KOLO_P, 103.0, 103.0, a)], 4.5, 0xFFC93C);
    }
}
fn kolowrotek_przod(p: &mut Plotno, czas: f32) {
    let o = elipsa(KOLO_P.0, KOLO_P.1, 103.0, 103.0).unwrap();
    p.obrysuj(&o, 9.0, OBRECZ);
    p.obrysuj(&elipsa(KOLO_P.0 - 0.5, KOLO_P.1 - 0.8, 104.0, 104.0).unwrap(), 2.4, alfa(0xFFFFFF, 0.4));
    for i in 0..10 {
        let q = na_elipsie(KOLO_P, 103.0, 103.0, czas * 2.6 + i as f32 * TAU / 10.0);
        p.elipsa(q.0, q.1, 2.4, 2.4, 0xFFF6E0);
    }
    p.linia(&[(26., 222.), (214., 222.)], 10.0, 0xF2A65A);
    p.linia(&[(28., 220.), (212., 220.)], 2.4, alfa(0xFFFFFF, 0.45));
}

// ---------- Woda ----------
const WODA: u32 = 0x74C6F2;

/// Falująca linia od x0 do x1 na wysokości y.
fn fala(x0: f32, x1: f32, y: f32, wys: f32, faza: f32) -> Vec<P> {
    let n = ((x1 - x0) / 9.0) as usize;
    (0..=n).map(|i| {
        let t = i as f32 / n as f32;
        (lerp(x0, x1, t), y + (t * (x1 - x0) / 36.0 * TAU + faza).sin() * wys)
    }).collect()
}
/// Kropla wody czubkiem do góry.
fn kropla(p: &mut Plotno, x: f32, y: f32, r: f32, k: u32) {
    p.plama(&[(x, y - r * 1.5), (x + r * 0.8, y - r * 0.1), (x + r * 0.7, y + r * 0.7), (x, y + r), (x - r * 0.7, y + r * 0.7), (x - r * 0.8, y - r * 0.1)], k);
    p.elipsa(x - r * 0.3, y + r * 0.2, r * 0.22, r * 0.3, alfa(0xFFFFFF, 0.8));
}
/// Kręgi rozchodzące się po wodzie; gasną na brzegu.
fn kregi(p: &mut Plotno, s: P, rx: f32, ry: f32, czas: f32) {
    for i in 0..3 {
        let t = (czas * 0.35 + i as f32 / 3.0).fract();
        let k = 0.35 + 0.65 * t;
        p.obrysuj(&elipsa(s.0, s.1, rx * k, ry * k).unwrap(), 2.6, alfa(0xFFFFFF, 0.65 * (t * PI).sin()));
    }
}

fn kaluza_ksztalt() -> tiny_skia::Path {
    plama(&[(8., 209.), (22., 198.), (52., 195.), (84., 189.), (124., 191.), (160., 188.), (196., 195.), (222., 199.), (233., 210.), (218., 221.), (186., 224.), (150., 231.), (112., 229.), (74., 232.), (44., 225.), (18., 220.)])
}
fn kaluza_tyl(p: &mut Plotno, czas: f32) {
    let k = kaluza_ksztalt();
    p.wypelnij(&k, pion(188.0, jasniej(WODA, 0.25), 230.0, ciemniej(WODA, 0.06)));
    p.przytnij(&k, |p| kregi(p, (114.0, 210.0), 112.0, 21.0, czas));
}
fn kaluza_przod(p: &mut Plotno, czas: f32) {
    let k = kaluza_ksztalt();
    p.przytnij(&k, |p| {
        // Woda zakrywa stopy; góra tej warstwy faluje.
        let mut w = fala(-5.0, 245.0, 205.0, 1.6, czas * 3.0);
        let grzbiet = w.clone();
        w.extend([(245., 240.), (-5., 240.)]);
        p.wypelnij(&wielokat(&w), alfa(WODA, 0.82));
        p.linia(&grzbiet[4..grzbiet.len() - 4], 2.4, alfa(0xFFFFFF, 0.7));
        for (x0, x1, y) in [(38., 74., 217.), (150., 200., 216.), (92., 130., 223.)] {
            p.linia(&fala(x0, x1, y, 1.2, czas * 2.2 + x0), 2.4, alfa(0xFFFFFF, 0.55));
        }
    });
    // Rozbryzgi: wyskakują łukiem na boki i wpadają z powrotem.
    for (x, dx, h, r, f) in [(46., -24., 46., 6.0, 0.0), (58., -12., 60., 4.5, 0.45), (184., 26., 44., 6.0, 0.25), (176., 34., 28., 4.5, 0.7)] {
        let t = (czas * 0.9 + f).fract();
        kropla(p, x + dx * t, 206.0 - h * 4.0 * t * (1.0 - t), r * (t * PI).sin().max(0.0).powf(0.4), 0x5DB6EA);
    }
}

// ---------- Liść lilii ----------
fn lilia_tyl(p: &mut Plotno, czas: f32) {
    let k = elipsa(120.0, 212.0, 114.0, 20.0).unwrap();
    p.wypelnij(&k, pion(192.0, jasniej(WODA, 0.2), 232.0, ciemniej(WODA, 0.08)));
    p.przytnij(&k, |p| kregi(p, (110.0, 212.0), 124.0, 23.0, czas));
    // Liść to elipsa z wyciętym klinem; brzeg ma jaśniejszy rant i cień na wodzie.
    let lisc = |dy: f32, s: f32| {
        let mut w = luk((108.0, 210.0 + dy), 88.0 * s, 14.5 * s, 2.42, 2.06 + TAU);
        w.push((100.0, 208.0 + dy));
        wielokat(&w)
    };
    p.wypelnij(&lisc(3.5, 1.02), alfa(0x2C6F9E, 0.4));
    p.wypelnij(&lisc(1.6, 1.0), 0x3E9A54);
    p.wypelnij(&lisc(-0.8, 0.985), pion(195.0, 0x8AD46C, 224.0, 0x5CB85C));
    for a in [0.5, 1.4, 3.0, 3.5, 4.2, 5.2, 5.9] {
        p.linia(&[(101., 207.5), na_elipsie((108.0, 209.0), 76.0, 12.0, a)], 2.0, alfa(0x3E9A54, 0.55));
    }
    // Pąk z tyłu po lewej.
    let maj = (czas * 1.6).sin() * 3.0;
    p.grupa(|p| {
        p.obroc(maj, 24.0, 206.0);
        p.linia(&[(26., 207.), (22., 190.), (26., 174.)], 4.0, 0x4FA85A);
        platek(p, (26.0, 178.0), 24.0, -112.0, 0xF08CB4);
        platek(p, (26.0, 178.0), 24.0, -68.0, 0xF08CB4);
        platek(p, (26.0, 179.0), 26.0, -90.0, 0xF9B4CF);
    });
}
/// Płatek od nasady w kierunku `kat`.
fn platek(p: &mut Plotno, (x, y): P, dl: f32, kat: f32, k: u32) {
    p.grupa(|p| {
        p.przesun(x, y);
        p.obroc(kat + 90.0, 0.0, 0.0);
        p.plama(&[(0., 1.), (dl * 0.28, -dl * 0.4), (dl * 0.16, -dl * 0.82), (0., -dl), (-dl * 0.16, -dl * 0.82), (-dl * 0.28, -dl * 0.4)], pion(-dl, jasniej(k, 0.1), 0.0, jasniej(k, 0.6)));
    });
}
fn lilia_przod(p: &mut Plotno, czas: f32) {
    let k = elipsa(120.0, 212.0, 114.0, 20.0).unwrap();
    p.przytnij(&k, |p| {
        for (x0, x1, y) in [(60., 108., 228.5), (132., 176., 227.5), (18., 36., 218.)] {
            p.linia(&fala(x0, x1, y, 1.1, czas * 2.2 + x0), 2.4, alfa(0xFFFFFF, 0.65));
        }
    });
    // Kwiat na brzegu liścia, z prawej, poniżej buzi.
    p.grupa(|p| {
        p.przesun(200.0, 212.0 + (czas * 1.8).sin() * 0.8);
        p.obroc((czas * 1.3).sin() * 2.5, 0.0, 0.0);
        const R: u32 = 0xF284AE;
        for (kat, dl) in [(-150., 26.), (-30., 26.), (-122., 32.), (-58., 32.), (-90., 35.)] {
            platek(p, (0.0, 0.0), dl, kat, ciemniej(R, 0.06));
        }
        p.elipsa(0.0, -17.0, 8.0, 7.0, 0xFFC93C);
        for (kat, dl) in [(-168., 27.), (-12., 27.), (-137., 24.), (-43., 24.), (-106., 20.), (-74., 20.)] {
            platek(p, (0.0, 2.0), dl, kat, jasniej(R, 0.2));
        }
    });
}

// ---------- Konar ----------
const KORA: u32 = 0xA9714B;

fn konar_tyl(p: &mut Plotno, czas: f32) {
    let maj = |f: f32| (czas * 1.5 + f).sin() * 4.0;
    // Boczna gałąź wspina się za zwierzakiem po lewej i zagina nad nim.
    p.linia(&[(40., 212.), (24., 170.), (22., 120.), (32., 74.), (56., 40.)], 17.0, ciemniej(KORA, 0.16));
    p.linia(&[(18., 160.), (17., 120.), (26., 76.)], 3.0, alfa(jasniej(KORA, 0.4), 0.45));
    p.linia(&[(50., 47.), (80., 30.), (112., 26.)], 9.0, ciemniej(KORA, 0.16));
    for (x, y, dl, kat, f) in [(110., 26., 34., 24., 0.), (92., 27., 28., 80., 1.), (86., 27., 27., -24., 2.), (62., 36., 27., -112., 3.), (34., 72., 26., -164., 4.), (30., 84., 34., 12., 5.), (24., 132., 26., 40., 0.6)] {
        listek(p, (x, y), dl, kat + maj(f), if f as i32 % 2 == 0 { 0x6CBF6A } else { 0x57A862 });
    }
    // Główny konar, na nim siedzi zwierzak.
    let k = plama(&[(6., 214.), (12., 203.), (44., 200.), (90., 203.), (140., 201.), (190., 203.), (222., 200.), (230., 213.), (222., 227.), (180., 228.), (130., 231.), (80., 229.), (36., 231.), (12., 226.)]);
    p.wypelnij(&k, pion(199.0, jasniej(KORA, 0.16), 231.0, ciemniej(KORA, 0.2)));
    p.przytnij(&k, |p| {
        for (x0, x1, y) in [(20., 70., 212.), (54., 120., 222.), (150., 206., 219.), (100., 136., 212.), (168., 204., 209.)] {
            p.linia(&[(x0, y), (lerp(x0, x1, 0.5), y + 1.5), (x1, y - 0.5)], 2.4, alfa(ciemniej(KORA, 0.6), 0.4));
        }
        p.linia(&[(16., 204.5), (70., 204.), (130., 205.), (214., 204.5)], 2.6, alfa(jasniej(KORA, 0.6), 0.5));
    });
    // Ucięty koniec ze słojami.
    p.elipsa(222.0, 213.5, 9.5, 14.0, 0xF3D3A0);
    p.obrysuj(&elipsa(222.0, 213.5, 5.6, 8.8).unwrap(), 1.8, 0xD9A66C);
    p.elipsa(222.0, 213.5, 1.8, 3.0, 0xD9A66C);
}
fn konar_przod(p: &mut Plotno, czas: f32) {
    let maj = |f: f32| (czas * 1.5 + f).sin() * 4.0;
    listek(p, (36.0, 216.0), 34.0, -150.0 + maj(0.0), 0x57A862);
    listek(p, (36.0, 216.0), 32.0, -20.0 + maj(1.0), 0x6CBF6A);
    listek(p, (188.0, 218.0), 28.0, -38.0 + maj(2.0), 0x6CBF6A);
    // Mały kwiatek na korze.
    for i in 0..5 {
        let q = na_elipsie((36.0, 216.0), 6.0, 6.0, i as f32 * TAU / 5.0 - 0.3);
        p.elipsa(q.0, q.1, 4.6, 4.6, 0xFFF4E2);
    }
    p.elipsa(36.0, 216.0, 3.6, 3.6, 0xFFC93C);
}

// ---------- Gorące źródło ----------
const TERMA: u32 = 0x86D8D2;

fn kamien(p: &mut Plotno, x: f32, y: f32, rx: f32, ry: f32, k: u32) {
    let s = plama(&[(x - rx, y + ry * 0.2), (x - rx * 0.75, y - ry * 0.7), (x, y - ry), (x + rx * 0.8, y - ry * 0.65), (x + rx, y + ry * 0.25), (x + rx * 0.6, y + ry * 0.9), (x - rx * 0.6, y + ry * 0.92)]);
    p.wypelnij(&s, pion(y - ry, jasniej(k, 0.22), y + ry, ciemniej(k, 0.2)));
    p.linia(&[(x - rx * 0.5, y - ry * 0.5), (x - rx * 0.05, y - ry * 0.68)], ry * 0.2, alfa(0xFFFFFF, 0.4));
}
/// Obłoczek pary: rośnie nad wodą, unosi się i znika.
fn para(p: &mut Plotno, x: f32, y: f32, wys: f32, s: f32, t: f32) {
    let r = s * (t * PI).sin().max(0.0).powf(0.7);
    if r < 0.8 {
        return;
    }
    let (x, y) = (x + (t * 7.0).sin() * 5.0, y - wys * t);
    let k = miks(0xDDF2F4, 0xF6FCFC, t);
    for (dx, dy, m) in [(-0.95, 0.25, 0.7), (0.95, 0.3, 0.65), (0.1, -0.2, 1.0)] {
        p.elipsa(x + dx * r, y + dy * r, r * m, r * m, k);
    }
}
fn zrodlo_tyl(p: &mut Plotno, czas: f32) {
    for (x, y, h, s, f) in [(40., 160., 110., 15., 0.0), (74., 150., 116., 12., 0.55), (206., 160., 120., 14., 0.3), (178., 140., 110., 11., 0.8)] {
        para(p, x, y, h, s, (czas * 0.22 + f).fract());
    }
    for (i, x) in [34.0, 62.0, 92.0, 124.0, 154.0, 184.0, 208.0].into_iter().enumerate() {
        let y = 172.0 + ((x - 120.0) / 88.0_f32).powi(2) * 12.0;
        kamien(p, x, y, 19.0, 12.0, [0xA9A3AE, 0xBDB2B0, 0x9A98A8][i % 3]);
    }
    let lustro = elipsa(120.0, 192.0, 98.0, 21.0).unwrap();
    p.wypelnij(&lustro, pion(171.0, jasniej(TERMA, 0.35), 205.0, TERMA));
    p.przytnij(&lustro, |p| kregi(p, (112.0, 192.0), 100.0, 22.0, czas * 0.7));
}
fn zrodlo_przod(p: &mut Plotno, czas: f32) {
    // Przednia połowa lustra wody zakrywa zwierzaka do pasa.
    let mut w = fala(22.0, 218.0, 189.0, 1.5, czas * 2.0);
    let grzbiet = w.clone();
    w.extend(luk((120.0, 192.0), 98.0, 24.0, 0.0, PI));
    p.wypelnij(&wielokat(&w), Farba::Pion { y0: 188.0, c0: kolor(jasniej(TERMA, 0.15), 0.8), y1: 214.0, c1: kolor(ciemniej(TERMA, 0.08), 0.96) });
    p.linia(&grzbiet[1..grzbiet.len() - 1], 2.4, alfa(0xFFFFFF, 0.7));
    // Pływające yuzu.
    for (x, y, r, f) in [(52.0, 193.0, 11.0, 0.0), (186.0, 196.0, 9.0, 2.0)] {
        let y = y + (czas * 2.0 + f).sin() * 1.5;
        p.elipsa(x, y, r, r * 0.94, promien((x - r * 0.3, y - r * 0.4), r * 1.6, 0xFFDF6B, 0xF5A93A));
        listek(p, (x, y - r * 0.8), r * 0.9, -28.0, 0x6CBF6A);
        p.linia(&fala(x - r - 5.0, x + r + 5.0, y + r * 0.55, 0.8, czas * 2.0 + f), 2.4, alfa(0xFFFFFF, 0.75));
    }
    for (i, (x, y, rx, ry)) in [(24., 204., 19., 15.), (216., 204., 19., 15.), (54., 215., 23., 15.), (186., 215., 23., 15.), (98., 220., 25., 14.), (143., 220., 24., 14.)].into_iter().enumerate() {
        kamien(p, x, y, rx, ry, [0xA9A3AE, 0x9A98A8, 0xBDB2B0, 0xA9A3AE, 0x9A98A8, 0xBDB2B0][i]);
    }
}

// ---------- Dzwonek ----------
fn dzwonek_tyl(p: &mut Plotno, czas: f32) {
    const DREWNO: u32 = 0xE3A66A;
    p.linia(&[(24., 214.), (22., 120.), (28., 56.), (60., 20.), (120., 11.), (180., 20.), (212., 56.), (218., 120.), (216., 214.)], 13.0, pion(10.0, jasniej(DREWNO, 0.15), 214.0, ciemniej(DREWNO, 0.12)));
    p.linia(&[(19., 120.), (25., 57.), (58., 17.), (118., 8.5)], 3.0, alfa(0xFFFFFF, 0.45));
    for (a, b) in [((17.5, 150.), (28.5, 154.)), ((17.5, 159.), (28.5, 163.)), ((211.5, 154.), (222.5, 150.)), ((211.5, 163.), (222.5, 159.))] {
        p.linia(&[a, b], 5.0, 0xF2727B);
    }
    // Kołysze się na wstążce; serce dzwonka spóźnia się za kloszem.
    let kat = (czas * 3.0).sin() * 13.0;
    p.grupa(|p| {
        p.obroc(kat, 62.0, 20.0);
        p.linia(&[(62., 20.), (62., 48.)], 4.0, 0xF2727B);
        p.grupa(|p| {
            p.obroc((czas * 3.0 - 0.9).sin() * 14.0, 62.0, 56.0);
            p.linia(&[(62., 70.), (62., 92.)], 3.4, 0xB97A12);
            p.elipsa(62.0, 94.0, 6.5, 6.5, 0xD9971F);
        });
        p.plama(&[(62., 44.), (74., 49.), (80., 64.), (83., 78.), (90., 88.), (62., 92.), (34., 88.), (41., 78.), (44., 64.), (50., 49.)], pion(44.0, 0xFFDC6B, 92.0, 0xF3AE2B));
        p.linia(&[(37., 87.), (62., 90.5), (87., 87.)], 6.0, 0xFFC93C);
        p.linia(&[(38., 85.5), (62., 88.5), (86., 85.5)], 1.8, alfa(0xFFFFFF, 0.6));
        p.linia(&[(52., 55.), (49., 66.), (47., 75.)], 4.4, alfa(0xFFFFFF, 0.65));
        for s in [-1.0, 1.0] {
            p.plama(&[(62., 45.), (62. + s * 9., 38.), (62. + s * 16., 41.), (62. + s * 15., 50.), (62. + s * 8., 50.)], 0xF2727B);
        }
        p.elipsa(62.0, 45.0, 4.2, 4.2, 0xD9525A);
    });
    p.linia(&[(24., 216.), (216., 216.)], 13.0, ciemniej(DREWNO, 0.14));
}
fn dzwonek_przod(p: &mut Plotno) {
    // Stopki przykrywają łączenie słupków z podstawą.
    for x in [24.0, 216.0] {
        p.elipsa(x, 216.0, 16.0, 9.5, 0xF2727B);
        p.elipsa(x - 4.0, 212.5, 6.0, 2.2, alfa(0xFFFFFF, 0.5));
    }
}

// ---------- Bąbelki ----------
fn babelek(p: &mut Plotno, x: f32, y: f32, r: f32) {
    if r < 1.0 {
        return;
    }
    let f = |c, a| kolor(c, a);
    p.elipsa(x, y, r, r, Farba::Promien { s: (x - r * 0.2, y - r * 0.25), r: r * 1.25, c0: f(0xF2FBFF, 0.35), c1: f(0x7FCBF3, 0.8) });
    p.linia(&luk((x, y), r * 0.72, r * 0.72, 0.2, 1.5), r * 0.17, alfa(0xF9B4CF, 0.8));
    p.obrysuj(&elipsa(x, y, r - 0.8, r - 0.8).unwrap(), 1.8, alfa(0x5DB6EA, 0.85));
    odblask(p, x - r * 0.36, y - r * 0.42, r * 0.26, r * 0.15, 0.95);
}
/// Bąbelek płynie w górę zygzakiem, rośnie od zera i na górze pęka.
fn plynie(p: &mut Plotno, x: f32, y: f32, h: f32, r: f32, t: f32) {
    let skala = (t * 6.0).min(1.0) * ((1.0 - t) * 14.0).min(1.0);
    babelek(p, x + (t * 9.0 + x).sin() * 5.0, y - h * t, r * skala);
}
/// Kopczyk piany z wielu baniek.
fn piana(p: &mut Plotno, banki: &[(f32, f32, f32)], czas: f32) {
    for &(x, y, r) in banki {
        let r = r + (czas * 2.0 + x).sin() * 0.7;
        p.elipsa(x, y, r, r, promien((x - r * 0.3, y - r * 0.4), r * 1.5, 0xFFFFFF, 0xC4E6F8));
    }
    for &(x, y, r) in banki {
        p.linia(&luk((x, y), r * 0.6, r * 0.6, 3.5, 4.5), 2.2, 0xFFFFFF);
    }
}
fn babelki_tyl(p: &mut Plotno, czas: f32) {
    for (x, y, h, r, v, f) in [(34., 190., 160., 15., 0.20, 0.35), (72., 170., 140., 10., 0.27, 0.8), (112., 60., 40., 9., 0.3, 0.2), (150., 70., 52., 7., 0.33, 0.6), (206., 190., 160., 14., 0.22, 0.6), (196., 170., 150., 8., 0.3, 0.05), (52., 180., 130., 7., 0.31, 0.1)] {
        plynie(p, x, y, h, r, (czas * v + f).fract());
    }
    piana(p, &[(30., 206., 15.), (56., 200., 17.), (84., 198., 16.), (112., 199., 16.), (140., 198., 17.), (170., 199., 17.), (198., 204., 16.), (214., 211., 12.)], czas);
}
fn babelki_przod(p: &mut Plotno, czas: f32) {
    piana(p, &[(20., 217., 12.), (42., 215., 15.), (68., 218., 14.), (94., 220., 13.), (120., 219., 14.), (146., 220., 13.), (172., 217., 15.), (198., 216., 14.), (218., 219., 11.)], czas);
    babelek(p, 48.0, 206.0 + (czas * 1.4).sin(), 9.0);
    babelek(p, 190.0, 205.0 + (czas * 1.4 + 2.0).sin(), 10.0);
    babelek(p, 206.0, 196.0 + (czas * 1.4 + 1.0).sin(), 6.0);
    plynie(p, 24.0, 200.0, 130.0, 8.0, (czas * 0.26 + 0.5).fract());
    plynie(p, 216.0, 200.0, 140.0, 9.0, (czas * 0.24 + 0.15).fract());
}

// ---------- Tunel ----------
const WLOT: P = (122.0, 126.0);

fn tunel_tyl(p: &mut Plotno) {
    // Materiałowa rura cofa się w lewo i w górę: te same koła, coraz dalej.
    for i in (0..5).rev() {
        let d = i as f32 * 5.0;
        p.elipsa(WLOT.0 - d, WLOT.1 - d * 0.85, 98.0, 98.0, if i % 2 == 0 { 0xF2727B } else { 0xFFE3B8 });
    }
    let srodek = elipsa(WLOT.0, WLOT.1, 92.0, 92.0).unwrap();
    p.wypelnij(&srodek, pion(34.0, 0x8A5876, 218.0, 0xA0647C));
    p.przytnij(&srodek, |p| {
        for (i, k) in [0x7C4D6C, 0x654060, 0x543352].into_iter().enumerate() {
            let d = 9.0 + i as f32 * 9.0;
            p.elipsa(WLOT.0 - d * 0.7, WLOT.1 - d * 0.6, 92.0 - d, 92.0 - d, k);
        }
        p.elipsa(120.0, 216.0, 82.0, 17.0, 0xE88B86);
        p.elipsa(116.0, 214.0, 62.0, 10.0, 0xF7A79C);
    });
    p.obrysuj(&elipsa(WLOT.0, WLOT.1, 94.0, 94.0).unwrap(), 11.0, LAMOWKA);
    szwy(p, 0..24);
    p.linia(&luk(WLOT, 96.0, 96.0, 3.3, 5.6), 3.0, alfa(0xFFFFFF, 0.5));
}
const LAMOWKA: u32 = 0x4DB6A6;
/// Szwy na lamówce; ile z 24 dookoła, licząc od prawej w dół.
fn szwy(p: &mut Plotno, ile: std::ops::Range<i32>) {
    for i in ile {
        let a = i as f32 * PI / 12.0;
        p.linia(&[na_elipsie(WLOT, 91.5, 91.5, a), na_elipsie(WLOT, 91.5, 91.5, a + 0.09)], 1.8, alfa(0xF6FFF9, 0.75));
    }
}
fn tunel_przod(p: &mut Plotno) {
    // Góra lamówki jest za zwierzakiem, żeby czapka i długie uszy wystawały przed nią.
    p.linia(&luk(WLOT, 94.0, 94.0, 0.1, PI - 0.1), 11.0, LAMOWKA);
    szwy(p, 1..11);
}

// ---------- Obrotowa szczotka ----------
const SZCZOTKA_X: f32 = 46.0;

const WLOSIE: [u32; 6] = [0xF4756B, 0xFFC93C, 0x4DB6A6, 0xF4756B, 0xFFC93C, 0x4DB6A6];
/// Kąt, pod którym na wysokości `y` zaczyna się spiralny pas numer 0.
fn skret(y: f32, czas: f32) -> f32 {
    (czas * 2.4).rem_euclid(TAU) + (y - 40.0) * 0.022
}
/// Kolce włosia na lewym (-1) albo prawym (1) boku wałka.
fn kolce(p: &mut Plotno, czas: f32, bok: f32, (y0, y1): P, dl: f32) {
    let ile = ((y1 - y0) / 5.4) as i32;
    for i in 0..=ile {
        let y = y0 + i as f32 * 5.4;
        let pas = ((bok * PI / 2.0 - skret(y, czas)) / (TAU / 6.0)).floor() as i32;
        let x = SZCZOTKA_X + bok * 26.0;
        let d = dl * (i as f32 / ile as f32 * PI).sin().max(0.0).powf(0.35) + (czas * 15.0 + i as f32 * 1.9).sin() * 1.6;
        p.wypelnij(&wielokat(&[(x - bok * 3.0, y - 5.0), (x + bok * d, y + 2.5), (x - bok * 3.0, y + 5.0)]), ciemniej(WLOSIE[pas.rem_euclid(6) as usize], 0.14));
    }
}
fn szczotka_tyl(p: &mut Plotno, czas: f32) {
    const STAL: u32 = 0xA9B8C9;
    // Słup po prawej i wysięgnik nad głową; wałek wisi po lewej i masuje grzbiet.
    p.linia(&[(196., 217.), (229., 217.)], 9.0, ciemniej(STAL, 0.3));
    p.linia(&[(223., 214.), (223., 26.)], 11.0, STAL);
    p.linia(&[(223., 26.), (219., 16.), (209., 12.)], 11.0, STAL);
    p.linia(&[(209., 12.), (SZCZOTKA_X, 12.)], 11.0, STAL);
    p.linia(&[(221., 208.), (221., 34.)], 2.6, alfa(0xFFFFFF, 0.5));
    p.linia(&[(200., 10.5), (SZCZOTKA_X + 20.0, 10.5)], 2.6, alfa(0xFFFFFF, 0.5));
    p.linia(&[(SZCZOTKA_X, 20.0), (SZCZOTKA_X, 206.0)], 9.0, ciemniej(STAL, 0.25));
    p.linia(&[(SZCZOTKA_X - 8.0, 21.0), (SZCZOTKA_X + 8.0, 21.0)], 26.0, 0x5B8FD0);
    p.linia(&[(SZCZOTKA_X - 9.0, 14.5), (SZCZOTKA_X + 7.0, 14.5)], 3.0, alfa(0xFFFFFF, 0.5));
    p.elipsa(SZCZOTKA_X, 25.0, 4.0, 4.0, 0xFFE28A);
    for bok in [-1.0, 1.0] {
        kolce(p, czas, bok, (42.0, 192.0), 11.5);
    }
    let walek = plama(&[(18., 48.), (24., 38.), (SZCZOTKA_X, 35.), (68., 38.), (74., 48.), (74., 118.), (74., 188.), (68., 197.), (SZCZOTKA_X, 200.), (24., 197.), (18., 188.), (18., 118.)]);
    p.wypelnij(&walek, WLOSIE[0]);
    p.przytnij(&walek, |p| {
        // Spiralne pasy owijają wałek, więc przy obrocie wędrują w bok jak na szyldzie fryzjera.
        for (j, k) in WLOSIE.into_iter().enumerate() {
            for m in -1..=0 {
                let x = |y: f32, j: usize| SZCZOTKA_X + (skret(y, czas) + j as f32 * TAU / 6.0 + m as f32 * TAU).clamp(-PI / 2.0, PI / 2.0).sin() * 29.0;
                let y = |i: usize| 30.0 + i as f32 * 9.0;
                let w: Vec<P> = (0..20).map(|i| (x(y(i), j), y(i))).chain((0..20).rev().map(|i| (x(y(i), j + 1), y(i)))).collect();
                p.wypelnij(&wielokat(&w), k);
            }
        }
        // Pojedyncze włosy.
        for i in 0..17 {
            for j in 0..9 {
                let a = (czas * 2.4 + j as f32 * TAU / 9.0 + i as f32 * 0.9 + PI).rem_euclid(TAU) - PI;
                if a.abs() < 1.5 {
                    let (x, y, d) = (SZCZOTKA_X + a.sin() * 27.0, 42.0 + i as f32 * 9.2, a.sin() * 7.0);
                    p.linia(&[(x, y - 3.0), (x + d * 0.5, y), (x + d, y + 5.0)], 1.9, alfa(if (i + j) % 2 == 0 { 0xFFF6E4 } else { 0x5A2E3C }, 0.38));
                }
            }
        }
        // Cień po bokach robi z pasów walec.
        for (x, g) in [(16.0, 12.0), (76.0, 12.0)] {
            p.linia(&[(x, 36.0), (x, 200.0)], g, alfa(0x5A2E3C, 0.16));
        }
    });
    p.elipsa(SZCZOTKA_X, 205.0, 9.0, 6.0, 0x5B8FD0);
}
fn szczotka_przod(p: &mut Plotno, czas: f32) {
    // Włosie z prawego boku wałka zachodzi na grzbiet.
    kolce(p, czas, 1.0, (148.0, 188.0), 14.0);
    for (i, (x, y)) in [(88., 142.), (30., 34.), (204., 60.)].into_iter().enumerate() {
        let t = (czas * 0.7 + i as f32 * 0.37).fract();
        iskierka(p, x, y - t * 8.0, 9.0 * (t * PI).sin(), 0xFFE28A);
    }
}

// ---------- Karton ----------
const TEKTURA: u32 = 0xD9A46E;

/// Płat tektury o zaokrąglonych rogach.
fn plat(p: &mut Plotno, rogi: &[P], farba: Farba) {
    let s = wielokat(rogi);
    p.obrysuj(&s, 6.0, farba);
    p.wypelnij(&s, farba);
}
fn karton_tyl(p: &mut Plotno) {
    // Klapy z tyłu i po bokach są odgięte na zewnątrz, w środku pudła jest cień.
    plat(p, &[(50., 152.), (190., 152.), (200., 126.), (40., 126.)], pion(124.0, jasniej(TEKTURA, 0.36), 152.0, TEKTURA));
    plat(p, &[(42., 153.), (198., 153.), (208., 176.), (204., 215.), (36., 215.), (32., 176.)], pion(152.0, 0x9A6444, 190.0, 0x6E4430));
    for s in [-1.0, 1.0] {
        let x = |d: f32| 120.0 + s * d;
        plat(p, &[(x(80.), 152.), (x(90.), 175.), (x(112.), 164.), (x(101.), 142.)], pion(142.0, jasniej(TEKTURA, 0.42), 175.0, jasniej(TEKTURA, 0.08)));
    }
}
fn karton_przod(p: &mut Plotno) {
    plat(p, &[(31., 176.), (209., 176.), (204., 228.), (36., 228.)], pion(174.0, TEKTURA, 230.0, ciemniej(TEKTURA, 0.18)));
    // Taśma, a na niej cień przedniej klapy zwisającej z brzegu.
    p.wypelnij(&wielokat(&[(108., 176.), (132., 176.), (132., 231.), (108., 231.)]), alfa(0xFFF3DF, 0.55));
    plat(p, &[(38., 179.), (202., 179.), (202., 199.), (38., 199.)], alfa(ciemniej(TEKTURA, 0.6), 0.25));
    plat(p, &[(31., 176.), (209., 176.), (213., 195.), (27., 195.)], pion(173.0, jasniej(TEKTURA, 0.2), 198.0, jasniej(TEKTURA, 0.4)));
    // Nadruk: serce i strzałki „tą stroną do góry”.
    let tusz = ciemniej(0xF2727B, 0.12);
    serce(p, 66.0, 214.0, 8.0, tusz);
    for x in [168.0, 184.0] {
        p.linia(&[(x, 221.), (x, 208.)], 3.2, tusz);
        p.linia(&[(x - 4.5, 211.5), (x, 207.)], 3.2, tusz);
        p.linia(&[(x + 4.5, 211.5), (x, 207.)], 3.2, tusz);
    }
}

// ---------- Huśtawka z opony ----------
const HAK: P = (118.0, 20.0);

fn hustawka_tyl(p: &mut Plotno, czas: f32) {
    const DREWNO: u32 = 0xE3A66A;
    let (x, y) = HAK;
    for s in [-1.0, 1.0] {
        p.linia(&[(x + s * 84.0, y), (x + s * 66.0, 216.0)], 9.0, ciemniej(DREWNO, 0.3));
        p.linia(&[(x + s * 84.0, y), (x + s * 102.0, 229.0)], 12.0, pion(y, jasniej(DREWNO, 0.12), 229.0, ciemniej(DREWNO, 0.14)));
    }
    p.linia(&[(x - 94.0, y - 4.0), (x + 94.0, y - 4.0)], 13.0, DREWNO);
    p.linia(&[(x - 93.0, y - 6.5), (x + 93.0, y - 6.5)], 2.8, alfa(0xFFFFFF, 0.45));
    // Obrót zostaje na płótnie celowo: zwierzak i przednia część bujają się razem z oponą.
    p.obroc((czas * 1.9).sin() * 3.0, x, y);
    p.przesun(0.0, -5.0);
    let hak = (x, y + 5.0);
    for (dx, dy) in [(0.0, 186.0), (-72.0, 199.0), (72.0, 199.0)] {
        p.linia(&[hak, (x + dx, dy)], 5.0, 0xE9CF9C);
        for i in 1..18 {
            let q = lerp_p(hak, (x + dx, dy), i as f32 / 18.0);
            p.linia(&[(q.0 - 1.6, q.1 + 1.6), (q.0 + 1.6, q.1 - 1.6)], 1.6, alfa(0x8A5A3A, 0.55));
        }
    }
    p.obrysuj(&elipsa(hak.0, hak.1, 6.0, 6.0).unwrap(), 4.0, 0x8C9BB0);
    // Leżąca opona: pękaty bok z bieżnikiem, wierzch i dziura.
    let s = (x, 199.0);
    let mut bok = luk(s, 80.0, 15.0, PI, TAU);
    bok.extend(luk((s.0, s.1 + 13.0), 80.0, 15.0, 0.0, PI));
    let bok = wielokat(&bok);
    p.obrysuj(&bok, 6.0, ciemniej(GUMA, 0.4));
    p.wypelnij(&bok, ciemniej(GUMA, 0.4));
    for i in 0..=20 {
        let q = na_elipsie(s, 81.0, 15.5, i as f32 * PI / 20.0);
        p.linia(&[(q.0, q.1 + 6.0), (q.0, q.1 + 12.5)], 4.6, jasniej(GUMA, 0.06));
    }
    p.elipsa(s.0, s.1, 82.0, 17.0, pion(182.0, jasniej(GUMA, 0.12), 216.0, jasniej(GUMA, 0.28)));
    p.elipsa(s.0, s.1 + 0.5, 54.0, 9.4, ciemniej(GUMA, 0.55));
    p.obrysuj(&elipsa(s.0, s.1 + 0.5, 56.0, 10.4).unwrap(), 2.2, 0xFFF3DF);
}
fn hustawka_przod(p: &mut Plotno) {
    // Pętle lin owinięte wokół opony.
    for s in [-1.0, 1.0] {
        p.linia(&[(HAK.0 + s * 71.0, 197.0), (HAK.0 + s * 73.0, 218.0)], 6.0, 0xE9CF9C);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{rzeczy::RZECZY, szkielet::obraz};

    /// Duże mieszczą się na płótnie, małe w kole, bo toczą się i obracają.
    #[test]
    fn nic_nie_wystaje() {
        for &r in RZECZY.iter().filter(|&&r| r as u8 >= Rzecz::Pilka as u8) {
            for i in 0..12 {
                let czas = i as f32 * 0.37;
                let pm = if r.duza() {
                    obraz(0.5, |p| {
                        duza_tyl(p, r, czas);
                        duza_przod(p, r, czas);
                    })
                } else {
                    let mut pm = tiny_skia::Pixmap::new(64, 64).unwrap();
                    mala(&mut Plotno::nowe(&mut pm, tiny_skia::Transform::from_translate(32.0, 32.0)), r, czas);
                    pm
                };
                let w = pm.width() as usize;
                for (j, q) in pm.pixels().iter().enumerate().filter(|(_, q)| q.alpha() > 90) {
                    let (x, y) = (j % w, j / w);
                    let zle = if r.duza() { x == 0 || y == 0 || x == w - 1 || y == w - 1 } else { (x as f32 - 31.5).hypot(y as f32 - 31.5) > 29.0 };
                    assert!(!zle, "{r:?} wystaje w ({x}, {y}), alfa {}", q.alpha());
                }
            }
        }
    }
}

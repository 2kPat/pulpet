//! Zwierzak widziany od tyłu, gdy ogląda z nami film: siedzi przodem do ekranu, a plecami do nas.
//! Wspólny rysunek jak w `szkielet`; gatunek dokłada wzór na plecach i z tyłu głowy (`tyl_*` w `Postac`).
use crate::{plotno::*, szkielet::*, ubranka};

/// Środek głowy, gdy siedzi prosto.
const GLOWA: P = (110.0, 94.0);
/// Brzeg kubełka z popcornem: tu sięga łapka albo pyszczek. Kubełek stoi kawałek dalej, żeby było widać całą rękę.
pub const BRZEG: P = (180.0, 158.0);
/// Oś kubełka.
pub const KUBEK_X: f32 = BRZEG.0 + 12.0;
/// Plecy siedzącego: punkty od karku zgodnie z ruchem wskazówek zegara.
pub const PLECY: [P; 10] = [(110., 118.), (132., 125.), (145., 148.), (154., 178.), (148., 204.), (110., 210.), (72., 204.), (66., 178.), (75., 148.), (88., 125.)];
/// Ptak jest smuklejszy i siedzi wyżej.
const PLECY_PTAKA: [P; 10] = [(110., 122.), (130., 130.), (145., 150.), (153., 180.), (142., 204.), (110., 209.), (78., 204.), (67., 180.), (75., 150.), (90., 130.)];

/// Czym zwierzak bierze popcorn.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Je {
    /// Najczęściej łapką, a czasem prosto pyszczkiem.
    Rozne,
    /// Kopytka: tylko schyla się i chrupie prosto z kubełka.
    Pysk,
    /// Bierze łapką i niesie do pyszczka.
    Lapka,
    /// Trąbą.
    Traba,
    /// Długim językiem.
    Jezyk,
}

pub fn srodek_glowy(z: &Poza) -> P {
    lerp_p(GLOWA, (149.0, 116.0), z.schyla)
}
/// Gdzie jest łapka z popcornem: spoczywa na kolanach, sięga do kubełka albo jest przy pyszczku.
pub fn dlon(z: &Poza) -> P {
    let (x, y) = lerp_p(lerp_p((134., 172.), (KUBEK_X - 4.0, BRZEG.1), z.siega.0), (146., 118.), z.siega.1);
    // Nad brzeg i do pyszczka idzie łukiem, a nie po linii prostej.
    let luk = |t: f32| (t.clamp(0.0, 1.0) * std::f32::consts::PI).sin();
    lerp_p((x + 9.0 * luk(z.siega.1), y - 20.0 * luk(z.siega.0) * (1.0 - z.siega.1) - 10.0 * luk(z.siega.1)), z.chwyt.1, z.chwyt.0)
}
/// Czy łapka jest wyciągnięta, a nie na kolanach.
pub fn wyciagnieta(z: &Poza) -> bool {
    z.siega.0.max(z.siega.1).max(z.chwyt.0) > 0.02
}
/// Zjedzone ziarno nie wraca na łapce.
pub fn z_ziarnem(z: &Poza) -> bool {
    z.niesie || z.siega.1 > 0.03 && z.siega.0 > 0.5
}

pub fn rysuj(p: &mut Plotno, k: &dyn Postac, z: &Poza) {
    // Od tyłu nie widać min, a stroje i uszy liczą się jak przy zwykłym siadzie.
    let z = &Poza { siad: 1.0, sen: 0.0, slupek: 0.0, ruch: 0.0, wisi: 0.0, leci: 0.0, zakrywa: 0.0, odruch: 0.0, trik: 0.0, jazda: Default::default(), ..*z };
    let oddech = (z.czas * 2.4).sin();
    let f = k.futro();
    let ogon = |p: &mut Plotno| p.grupa(|p| {
        p.przesun(84.0, 199.0);
        p.obroc(z.merda, 0.0, 0.0);
        k.ogon(p, z);
    });
    let na_plecach = z.stroj.ma(ubranka::PLECY).is_some();
    p.grupa(|p| k.tyl_za_cialem(p, z));
    lapki(p, k, z);
    p.grupa(|p| {
        p.skaluj(1.0, 1.0 + oddech * 0.012, 110.0, 208.0);
        // Schylając się do kubełka, pochyla cały grzbiet.
        p.obroc(8.0 * z.schyla, 110.0, 205.0);
        let ksztalt = plama(if k.ptak() { &PLECY_PTAKA } else { &PLECY });
        p.wypelnij(&ksztalt, pion(124.0, jasniej(f, 0.05), 210.0, ciemniej(f, 0.16)));
        p.przytnij(&ksztalt, |p| {
            k.tyl_tulowia(p, z);
            if k.ptak() {
                for s in [-1.0, 1.0] {
                    p.grupa(|p| {
                        przy_skrzydle(p, z, s);
                        p.obrysuj(&plama(&SKRZYDLO), 6.0, alfa(ciemniej(f, 0.8), 0.2));
                    });
                }
            }
            // Uda po bokach i cień głowy na karku.
            if !k.ptak() {
                for (x, s) in [(76.0, 1.0), (144.0, -1.0)] {
                    p.linia(&[(x + s * 13.0, 168.0), (x + s * 19.0, 184.0), (x + s * 12.0, 202.0)], 3.0, alfa(ciemniej(f, 0.7), 0.22));
                }
            }
            ubranko(p, z);
            p.elipsa(110.0, 130.0, 44.0, 11.0, alfa(ciemniej(f, 0.8), 0.15));
        });
        p.grupa(|p| k.tyl_grzbiet(p, z));
        // Plecak i peleryna leżą na ogonie.
        if na_plecach {
            ogon(p);
        }
        // Peleryna i plecak leżą na skrzydłach; to, które sięga po popcorn, wystaje spod nich.
        if k.ptak() {
            for s in [-1.0, 1.0] {
                skrzydlo(p, k, z, s);
            }
        }
        ubranka::z_tylu(p, z);
        if dluga_szyja(k, z) {
            p.grupa(|p| {
                p.przesun(GLOWA.0, GLOWA.1);
                na_szyi(p, k, z);
            });
        }
    });
    stopy(p, k, z);
    if !na_plecach {
        ogon(p);
    }
    p.grupa(|p| {
        let (x, y) = srodek_glowy(z);
        p.przesun(x + z.glowa.0, y + z.glowa.1 + oddech * 0.7);
        p.obroc(z.glowa.2 + z.patrz.0 * 5.0 + 27.0 * z.schyla, 0.0, 40.0);
        if z.obejrzy > 0.0 {
            // Obrót przez ramię: w połowie drogi głowa jest trochę węższa i mruga.
            let bokiem = (z.obejrzy * std::f32::consts::PI).sin();
            p.skaluj(1.0 - 0.2 * bokiem, 1.0, 0.0, 0.0);
            if z.obejrzy > 0.5 {
                return glowa_do_nas(p, k, z, bokiem);
            }
        }
        if z.stroj.w_helmie() {
            // Hełm idzie za głową na długiej szyi, a `glowa` przesuwa się tam sama.
            let u = k.tyl_uklad_glowy(z);
            p.przesun(u.dx, -u.lot);
            p.obroc(u.obrot, 0.0, 0.0);
            ubranka::pod_szyba(p, |p| {
                p.obroc(-u.obrot, 0.0, 0.0);
                p.przesun(-u.dx, u.lot);
                glowa(p, k, z);
            });
        } else {
            glowa(p, k, z);
            p.przesun(0.0, -k.wyzej_czapka());
        }
        ubranka::na_glowie(p, k, z);
    });
    k.tyl_na_wierzchu(p, z);
}

/// Żyrafa i diplodok: szalik i kołnierz zostają na barkach, u nasady szyi, zamiast jechać za głową.
fn dluga_szyja(k: &dyn Postac, z: &Poza) -> bool {
    k.tyl_uklad_glowy(&Poza { siega: (0.0, 0.0), schyla: 0.0, ..*z }).lot > 18.0
}
fn na_szyi(p: &mut Plotno, k: &dyn Postac, z: &Poza) {
    p.skaluj(k.szer_kolnierza(z), 1.0, 0.0, 0.0);
    ubranka::szyja_z_tylu(p, z);
    if z.stroj.kurtka {
        kolnierz(p, z.stroj);
    }
}

/// Zwykła głowa z buzią na plecach widzianych od tyłu.
fn glowa_do_nas(p: &mut Plotno, k: &dyn Postac, z: &Poza, bokiem: f32) {
    if !dluga_szyja(k, z) {
        p.grupa(|p| na_szyi(p, k, z));
    }
    let u = k.tyl_uklad_glowy(z);
    p.przesun(u.dx, -u.lot);
    p.obroc(u.obrot, 0.0, 0.0);
    p.skaluj(u.sx, u.sy, 0.0, 0.0);
    // Szalik jest już na karku.
    // Buzia wyjeżdża zza policzka na środek, jak przy prawdziwym obrocie.
    let z = &Poza { tyl: 0.0, mrug: z.mrug.max(bokiem), patrz: (z.patrz.0 + 3.5 * bokiem, z.patrz.1), stroj: Stroj { szyja: false, ..z.stroj }, ..*z };
    if z.stroj.w_helmie() {
        ubranka::pod_szyba(p, |p| crate::szkielet::glowa(p, k, z));
    } else {
        crate::szkielet::glowa(p, k, z);
        p.przesun(0.0, -k.wyzej_czapka());
    }
    ubranka::na_glowie(p, k, z);
}

fn glowa(p: &mut Plotno, k: &dyn Postac, z: &Poza) {
    let f = k.futro();
    let u = k.tyl_uklad_glowy(z);
    let na_miejsce = |p: &mut Plotno| {
        p.przesun(u.dx, -u.lot);
        p.obroc(u.obrot, 0.0, 0.0);
        p.skaluj(u.sx, u.sy, 0.0, 0.0);
    };
    p.grupa(|p| {
        na_miejsce(p);
        k.uszy_tyl(p, z);
    });
    if k.je_popcorn() == Je::Traba && !z.stroj.w_helmie() {
        p.grupa(|p| {
            // Z układu głowy z powrotem na płótno: kubełek stoi w miejscu.
            p.obroc(-z.glowa.2 - z.patrz.0 * 5.0, 0.0, 40.0);
            p.przesun(-GLOWA.0 - z.glowa.0, -GLOWA.1 - z.glowa.1);
            traba(p, k, z);
        });
    }
    if !dluga_szyja(k, z) {
        p.grupa(|p| na_szyi(p, k, z));
    }
    na_miejsce(p);
    // Pełne policzki wystają zza głowy, gdy chrupie.
    for x in [-44.0, 44.0] {
        p.elipsa(x, 20.0, 9.0 + 5.0 * z.pysk, 11.0 + 3.0 * z.pysk, ciemniej(f, 0.06));
    }
    let ksztalt = plama(&[(0., -46.), (34., -36.), (52., -5.), (47., 26.), (24., 43.), (0., 46.), (-24., 43.), (-47., 26.), (-52., -5.), (-34., -36.)]);
    p.wypelnij(&ksztalt, promien((-14.0, -26.0), 92.0, jasniej(f, 0.2), ciemniej(f, 0.12)));
    p.przytnij(&ksztalt, |p| k.tyl_glowy(p, z));
    k.uszy_przod(p, z);
    p.grupa(|p| k.tyl_uszu(p, z));
}

fn lapki(p: &mut Plotno, k: &dyn Postac, z: &Poza) {
    let (rekaw, but) = (z.stroj.rekaw(), z.stroj.rekawiczki.then_some(But::Rekawiczka));
    match k.je_popcorn() {
        // W hełmie trąba wychodzi zza szyby, bez niego rysuje ją `glowa` nad uchem.
        Je::Traba if z.stroj.w_helmie() => traba(p, k, z),
        Je::Jezyk if wyciagnieta(z) => {
            // Wysuwa się zza głowy, przykleja ziarno i wciąga je do pyszczka.
            let (s, u, g) = (z.siega.0 * (1.0 - z.siega.1), k.tyl_uklad_glowy(z), srodek_glowy(z));
            let a = (g.0 + z.glowa.0 + u.dx + 14.0, g.1 + z.glowa.1 - u.lot + 20.0 * u.sy);
            let (b, s) = (lerp_p(lerp_p(a, (BRZEG.0 + 8.0, BRZEG.1 - 5.0), s), z.chwyt.1, z.chwyt.0), s.max(z.chwyt.0));
            let os = [a, (lerp(a.0, b.0, 0.55) + 12.0 * s, lerp(a.1, b.1, 0.3)), (b.0 + 2.0 * s, lerp(a.1, b.1, 0.75)), b];
            p.linia(&os, 11.0, 0xE0687C);
            p.linia(&os, 8.0, 0xFF8E97);
            p.elipsa(b.0, b.1, 6.8, 7.5, 0xFF8E97);
            if z.siega.1 > 0.03 || z.niesie {
                ziarno(p, b.0, b.1 + 2.0, 6.0, 0.4);
            }
        }
        // Ptak bierze skrzydłem, które rysuje `skrzydlo`.
        _ if k.ptak() => {}
        Je::Lapka | Je::Rozne if wyciagnieta(z) => {
            let d = dlon(z);
            // Trzymając kubek w górze, zgina łokieć w dół, a przy ziemi w górę.
            let zgiety = ((136.0 + d.0) / 2.0 + 8.0, (142.0 + d.1) / 2.0 + lerp(12.0, -14.0, ((d.1 - 100.0) / 100.0).clamp(0.0, 1.0)));
            let lokiec = lerp_p(lerp_p((148., 160.), (163., 137.), z.siega.0), zgiety, z.chwyt.0);
            // Zarys i paluszki odcinają jasną łapkę od popcornu i obwódki.
            let (c, r) = (ciemniej(k.lapki(), 0.05), rekaw.unwrap_or(ciemniej(k.lapki(), 0.05)));
            p.linia(&[(136., 142.), lokiec, d], 23.5, ciemniej(r, 0.24));
            p.elipsa(d.0, d.1, 12.8, 11.8, ciemniej(c, 0.24));
            p.linia(&[(136., 142.), lokiec, d], 20.0, r);
            p.elipsa(d.0, d.1, 11.0, 10.0, c);
            for x in [-3.5, 3.5] {
                p.linia(&[(d.0 + x, d.1 + 3.5), (d.0 + x * 1.2, d.1 + 8.0)], 1.8, alfa(ciemniej(k.lapki(), 0.7), 0.45));
            }
            if z_ziarnem(z) {
                ziarno(p, d.0 + 7.0, d.1 - 9.0, 6.5, 2.0);
                ziarno(p, d.0 - 1.0, d.1 - 11.0, 8.0, 0.4);
            }
            if but.is_some() {
                // Mankiet od strony łokcia.
                p.grupa(|p| {
                    p.przesun(d.0, d.1);
                    p.obroc((lokiec.0 - d.0).atan2(d.1 - lokiec.1).to_degrees(), 0.0, 0.0);
                    rekawiczka(p, (0.0, 0.0), false);
                });
            }
        }
        _ => {}
    }
}

/// Trąba łukiem sięga zza policzka do kubełka i z ziarnem na końcu zwija się z powrotem za głowę; układ płótna.
fn traba(p: &mut Plotno, k: &dyn Postac, z: &Poza) {
    let s = z.siega.0 * (1.0 - z.siega.1);
    let q = [(130., 116.), lerp_p((136., 112.), (174., 58.), s), lerp_p((138., 118.), (236., 84.), s), lerp_p((130., 113.), (BRZEG.0 + 11.0, BRZEG.1 - 8.0), s)];
    let (w, c) = z.chwyt;
    let q = [q[0], lerp_p(q[1], (172.0, 62.0), w), lerp_p(q[2], (c.0 + 32.0, c.1 - 58.0), w), lerp_p(q[3], c, w)];
    let os = |t: f32| lerp_p(lerp_p(lerp_p(q[0], q[1], t), lerp_p(q[1], q[2], t), t), lerp_p(lerp_p(q[1], q[2], t), lerp_p(q[2], q[3], t), t), t);
    let r = |t: f32| lerp(12.5, 7.5, t);
    if z.siega.1 > 0.03 || z.niesie {
        ziarno(p, q[3].0, q[3].1 + 11.0, 6.0, 0.4);
    }
    for (brzeg, c) in [(2.6, ciemniej(k.futro(), 0.36)), (0.0, jasniej(k.futro(), 0.16))] {
        for i in 0..=40 {
            let t = i as f32 / 40.0;
            let (x, y) = os(t);
            p.elipsa(x, y, r(t) + brzeg, r(t) + brzeg, c);
        }
    }
    for t in [0.3, 0.42, 0.54, 0.66, 0.78, 0.9] {
        let (a, r, (nx, ny)) = (os(t), r(t) * 0.75, kierunek(os(t - 0.02), os(t + 0.02)));
        // Na mocnym zagięciu prążki by się krzyżowały.
        let (q, w) = (kierunek(os(t - 0.12), os(t - 0.06)), kierunek(os(t + 0.06), os((t + 0.12).min(1.0))));
        if q.0 * w.0 + q.1 * w.1 < 0.3 {
            continue;
        }
        p.linia(&[(a.0 - ny * r, a.1 + nx * r), (a.0 + nx * 1.8, a.1 + ny * 1.8), (a.0 + ny * r, a.1 - nx * r)], 2.0, alfa(ciemniej(k.futro(), 0.5), 0.5));
    }
}

fn stopy(p: &mut Plotno, k: &dyn Postac, z: &Poza) {
    for (x, s) in [(70.0, -1.0), (150.0, 1.0)] {
        p.grupa(|p| {
            p.przesun(x, 205.0);
            p.skaluj(s, 1.0, 0.0, 0.0);
            if let Some(but) = z.but(TYL_B) {
                p.skaluj(0.9, 0.8, 0.0, 7.0);
                but.rysuj(p, (-4.0, wymach(z, TYL_B).1), false);
            } else if let Some(c) = k.tyl_kopytko() {
                p.elipsa(0.0, 0.5, 15.0, 8.0, c);
                p.linia(&[(-8.0, -3.0), (0.0, -5.0), (8.0, -3.0)], 7.0, k.lapki());
            } else {
                p.elipsa(0.0, 0.0, 15.0, 8.0, ciemniej(k.lapki(), 0.05));
                for d in [5.0, 10.0] {
                    p.linia(&[(d, 1.0), (d + 0.5, 5.0)], 1.8, alfa(ciemniej(k.lapki(), 0.7), 0.45));
                }
            }
        });
    }
}

/// Zarys złożonego skrzydła; (0,0) = bark, na zewnątrz w prawo.
const SKRZYDLO: [P; 7] = [(-6., -7.), (8., -5.), (15., 15.), (14., 38.), (4., 60.), (-10., 56.), (-13., 16.)];

/// Układ skrzydła po stronie `s`; tu dzieje się cały jego ruch.
fn przy_skrzydle(p: &mut Plotno, z: &Poza, s: f32) {
    // Prawym bierze popcorn i niesie go do dzioba, za głowę; pochylony nad kubełkiem rozkłada oba dla równowagi.
    let (a, b) = if s > 0.0 { z.siega } else { (0.0, 0.0) };
    p.przesun(110.0 + s * 33.0, 140.0);
    p.skaluj(s, 1.0, 0.0, 0.0);
    let kat = lerp(lerp(-4.0, -62.0, a), -188.0, b) - 14.0 * z.radosc - 12.0 * z.schyla;
    // Trzyma kubek końcem skrzydła.
    let (w, (dx, dy)) = if s > 0.0 { (z.chwyt.0, (z.chwyt.1.0 - 143.0, z.chwyt.1.1 - 140.0)) } else { (0.0, (0.0, 1.0)) };
    p.obroc(lerp(kat, -dx.atan2(dy).to_degrees(), w), 0.0, 0.0);
    p.skaluj(1.0, lerp(lerp(lerp(1.0, 0.86, a), 0.68, b), (dx.hypot(dy) / 58.0).clamp(0.6, 1.25), w), 0.0, 0.0);
}

/// Złożone skrzydło po jednej stronie grzbietu: lotki, pokrywy i bark w tych samych kolorach co z przodu.
fn skrzydlo(p: &mut Plotno, k: &dyn Postac, z: &Poza, s: f32) {
    p.grupa(|p| {
        przy_skrzydle(p, z, s);
        let (c, wierzch) = (k.skrzydla(), ciemniej(k.futro(), 0.07));
        if c == k.futro() {
            p.plama(&SKRZYDLO, pion(-6.0, jasniej(c, 0.14), 58.0, jasniej(c, 0.02)));
        } else {
            let lotki = [((5., 8.), (9., 42.)), ((4., 10.), (6., 50.)), ((0., 12.), (0., 56.)), ((-5., 12.), (-7., 55.))];
            for (i, (a, b)) in lotki.into_iter().enumerate() {
                p.linia(&[a, b], 11.5, ciemniej(c, 0.15 - i as f32 * 0.045));
            }
            for (a, b) in lotki {
                p.linia(&[a, lerp_p(a, b, 0.62)], 11.0, k.pokrywy().map_or(miks(c, wierzch, 0.5), |q| miks(c, q, 0.85)));
            }
            p.plama(&[(-6., -7.), (8., -5.), (15., 12.), (12., 21.), (6., 19.), (3., 26.), (-3., 23.), (-8., 28.), (-12., 16.)], pion(-6.0, jasniej(wierzch, 0.1), 28.0, wierzch));
        }
        if let Some(r) = z.stroj.rekaw() {
            // Długi jak z przodu: do rękawiczki, a bez niej wystaje sam koniec skrzydła.
            p.plama(&[(-7., -8.), (9., -6.), (16.5, 14.), (15., 42.), (0., 46.), (-14., 42.), (-14., 14.)], r);
            p.linia(&[(-11., 41.), (0., 44.), (12., 41.)], 5.0, jasniej(r, 0.45));
        }
        if z.stroj.rekawiczki {
            rekawiczka(p, (-2.0, 54.0), false);
        }
        if s > 0.0 && (z.niesie || z.siega.1 > 0.03 && z.siega.0 > 0.0) {
            ziarno(p, 0.0, 61.0, 9.0, 0.4);
        }
    });
}

/// Zachodzące na siebie piórka na plecach i karku ptaka: `ile` rzędów od `y` w dół wokół osi `x`; przycina je kształt, na którym leżą.
pub fn piorka(p: &mut Plotno, (x, y): P, ile: usize, farba: impl Into<Farba> + Copy) {
    for i in 0..ile {
        for j in -3..=3 {
            let (x, y) = (x + j as f32 * 15.0 + (i % 2) as f32 * 7.5, y + i as f32 * 12.0);
            p.linia(&[(x - 5.5, y), (x, y + 5.0), (x + 5.5, y)], 2.8, farba);
        }
    }
}

/// Kuperek ptaka od tyłu: trzy piórka na środku zadu. Woła go `ogon`, którego oś leży z boku ciała.
pub fn kuperek(p: &mut Plotno, z: &Poza, d: f32, barwa: u32, loczek: Option<u32>) {
    p.obroc(-z.merda, 0.0, 0.0);
    p.przesun(26.0, 4.0);
    p.obroc(z.merda, 0.0, 0.0);
    // Ciasny wachlarzyk: rozstawione piórka wyglądałyby jak palce albo płatki kwiatu.
    for (s, d) in [(-1.0, 0.86 * d), (1.0, 0.86 * d), (0.0, d)] {
        p.grupa(|p| {
            p.przesun(s * 5.0, 0.0);
            p.obroc(s * 19.0, 0.0, 0.0);
            let pioro = plama(&[(-6., 0.), (-7.5, -d * 0.5), (0., -d), (7.5, -d * 0.5), (6., 0.)]);
            p.obrysuj(&pioro, 3.0, alfa(ciemniej(barwa, 0.5), 0.3));
            p.wypelnij(&pioro, pion(-d, jasniej(barwa, 0.08), 0.0, ciemniej(barwa, 0.12)));
        });
    }
    if let Some(k) = loczek {
        p.linia(&[(0., -16.), (-7., -28.), (-3., -40.), (7., -38.), (6., -29.)], 5.0, k);
    }
}

fn kolnierz(p: &mut Plotno, s: Stroj) {
    let c = if s.jakie[ubranka::TULOW].0 == 0 { 0xFFF8EA } else { jasniej(s.rekaw().unwrap_or(KURTKA), 0.25) };
    p.linia(&[(-33., 38.), (-16., 46.), (0., 48.), (16., 46.), (33., 38.)], 17.0, ciemniej(c, 0.1));
    p.linia(&[(-33., 36.), (-16., 44.), (0., 46.), (16., 44.), (33., 36.)], 14.0, c);
}

/// Góra i dół stroju, przycięte do pleców.
fn ubranko(p: &mut Plotno, z: &Poza) {
    const PAS: f32 = 176.0;
    if z.stroj.spodenki {
        p.plama(&[(40., PAS), (110., PAS + 4.0), (180., PAS), (184., 225.), (110., 228.), (36., 225.)], pion(PAS, jasniej(SPODENKI, 0.1), 208.0, ciemniej(SPODENKI, 0.1)));
        for (x, d) in [(76., 12.), (92., 21.), (108., 13.), (126., 21.), (142., 12.)] {
            p.elipsa(x, PAS + d, 3.2, 3.2, alfa(0xFFFFFF, 0.85));
        }
        p.linia(&[(52., PAS - 1.0), (110., PAS + 4.0), (168., PAS - 1.0)], 7.0, jasniej(SPODENKI, 0.45));
    }
    if !z.stroj.kurtka {
        return;
    }
    if z.stroj.jakie[ubranka::TULOW].0 == 0 {
        p.plama(&[(40., 105.), (110., 102.), (180., 105.), (172., PAS - 2.0), (110., PAS + 3.0), (48., PAS - 2.0)], pion(124.0, jasniej(KURTKA, 0.12), PAS, ciemniej(KURTKA, 0.12)));
        for y in [146.0, 161.0] {
            p.linia(&[(60., y), (110., y + 3.0), (160., y)], 2.2, alfa(ciemniej(KURTKA, 0.5), 0.45));
        }
        p.linia(&[(52., PAS - 3.0), (110., PAS + 2.0), (168., PAS - 3.0)], 7.0, 0xFFF3DC);
    } else {
        ubranka::na_tulowiu(p, z, ((52.0, PAS), (168.0, PAS)));
    }
}

const Y0: f32 = 160.0;
const Y1: f32 = 209.0;
/// Wnętrze kubełka z popcornem; `pelny` 0..1. Układ płótna, stoi na prawo od zwierzaka.
/// Ściankę rysuje `kubelek_przod`, a pomiędzy wpada ziarno i zanurza się łapka.
pub fn kubelek_wnetrze(p: &mut Plotno, pelny: f32) {
    let x = KUBEK_X;
    p.elipsa(x, Y0, 21.0, 6.0, 0xB23A48);
    if pelny > 0.02 {
        // Im mniej zostało, tym głębiej leży.
        let gora = Y0 + 8.0 - 12.0 * pelny;
        for (i, (dx, dy)) in [(-13., 0.), (13., 0.), (-5., -3.), (6., -3.), (0., -8.), (-10., -6.), (10., -6.), (0., 1.)].into_iter().enumerate() {
            if i as f32 <= pelny * 8.0 {
                ziarno(p, x + dx, gora + dy * pelny, 6.5, i as f32 * 1.3);
            }
        }
    }
}
/// Przednia ścianka w paski.
pub fn kubelek_przod(p: &mut Plotno) {
    let x = KUBEK_X;
    let kubek = wielokat(&[(x - 22.0, Y0), (x - 11.0, Y0 + 4.0), (x, Y0 + 5.5), (x + 11.0, Y0 + 4.0), (x + 22.0, Y0), (x + 16.0, Y1 - 2.0), (x, Y1), (x - 16.0, Y1 - 2.0)]);
    p.wypelnij(&kubek, 0xFFF6E8);
    p.przytnij(&kubek, |p| {
        for i in [-2.0, 0.0, 2.0f32] {
            let (g, d) = (4.4, 3.3);
            p.wypelnij(&wielokat(&[(x + (i - 0.5) * 2.0 * g, Y0 - 2.0), (x + (i + 0.5) * 2.0 * g, Y0 - 2.0), (x + (i + 0.5) * 2.0 * d, Y1 + 2.0), (x + (i - 0.5) * 2.0 * d, Y1 + 2.0)]), 0xE4495C);
        }
        p.linia(&[(x + 14.0, Y0), (x + 11.0, Y1)], 9.0, alfa(0x5A1E2A, 0.12));
    });
    p.linia(&[(x - 22.0, Y0), (x - 11.0, Y0 + 4.0), (x, Y0 + 5.5), (x + 11.0, Y0 + 4.0), (x + 22.0, Y0)], 3.0, 0xFFFFFF);
}
/// Jedno ziarno prażonej kukurydzy.
pub fn ziarno(p: &mut Plotno, x: f32, y: f32, r: f32, obrot: f32) {
    p.grupa(|p| {
        p.przesun(x, y);
        p.obroc(obrot.to_degrees(), 0.0, 0.0);
        for (dx, dy) in [(-0.42, 0.1), (0.4, 0.18), (0.02, -0.42)] {
            p.elipsa(dx * r, dy * r, r * 0.62, r * 0.58, promien((dx * r - r * 0.2, dy * r - r * 0.25), r, 0xFFFFFF, 0xFFE3A0));
        }
        p.elipsa(0.0, r * 0.12, r * 0.24, r * 0.2, 0xE9A93A);
    });
}

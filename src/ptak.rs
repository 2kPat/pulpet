//! Tułów ptaków: pionowy, na dwóch nóżkach, ze skrzydłami. Głowa i ubranka jak u reszty.
use crate::{plotno::*, szkielet::*, ubranka};
use std::f32::consts::TAU;

const STOI: [P; 9] =
    [(63., 182.), (71., 158.), (90., 142.), (118., 138.), (140., 150.), (150., 177.), (140., 198.), (106., 205.), (75., 201.)];
const SIEDZI: [P; 9] =
    [(56., 191.), (67., 167.), (90., 152.), (118., 148.), (145., 159.), (158., 187.), (147., 206.), (106., 210.), (67., 207.)];
const SPI: [P; 9] =
    [(56., 192.), (66., 171.), (90., 158.), (120., 156.), (146., 168.), (157., 191.), (145., 207.), (106., 209.), (69., 208.)];

/// Faza machania w locie: cztery machnięcia na sekundę.
fn machniecie(z: &Poza) -> f32 {
    z.czas * 4.0 * TAU
}
/// Tułów unosi się chwilę po tym, jak skrzydła pójdą w dół.
fn unoszenie(z: &Poza) -> f32 {
    (machniecie(z) - 0.7).cos() * 4.0 * z.leci
}

/// Tułów unosi się nad nogą, na której ptak akurat stoi.
pub fn podskok(z: &Poza) -> f32 {
    (z.krok * TAU).cos().abs() * 3.0 * crate::usposobienie::podskok(z) * z.ruch + na_plozach(z)
}

pub fn glowa_w(z: &Poza) -> P {
    let g = lerp_p(lerp_p((122., 102.), (122., 112.), z.siad), (124., 148.), z.sen);
    (g.0 + 10.0 * z.leci, g.1 - 2.0 * z.leci + unoszenie(z))
}

/// Do sztuczek: gładkie przejście 0→1, gdy t idzie od a do b.
pub fn od(t: f32, a: f32, b: f32) -> f32 {
    let x = ((t - a) / (b - a)).clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}
/// Do sztuczek: górka 0→1→0 na odcinku a..b.
pub fn gorka(t: f32, a: f32, b: f32) -> f32 {
    (((t - a) / (b - a)).clamp(0.0, 1.0) * std::f32::consts::PI).sin()
}

/// Kąty uniesienia skrzydeł: bliższe i dalsze (0 = zwisa, 90 = poziomo w bok).
pub fn skrzydla(z: &Poza) -> [f32; 2] {
    let trzepot = (z.czas * 20.0).sin() * 0.5 + 0.5;
    let kat = (z.krok * TAU).sin() * 8.0 * z.ruch + 48.0 * trzepot * z.radosc.max(z.wisi) + 14.0 * z.radosc.max(z.zlosc) + 5.0;
    let kat = kat.max(0.0) * (1.0 - z.sen);
    // W locie od 35° poniżej poziomu do 60° powyżej; dalsze niżej, bo wyżej schowałoby się za głową.
    let lot = 12.5 + 47.5 * machniecie(z).cos();
    // Ptak nie staje słupka, więc `slupek` oddaje skrzydła `lapkom`: 0 = przy ciele, 1 = wysoko.
    let kat = |lapka: f32, lot: f32| lerp(lerp(kat, 5.0 + 115.0 * lapka, z.slupek), 90.0 + lot, z.leci);
    [kat(z.lapki.0, lot), kat(z.lapki.1, lot * 0.8)]
}

pub fn cialo(p: &mut Plotno, k: &dyn Postac, z: &Poza) {
    // Podniesione w tańcu skrzydła trochę się rozkładają.
    cialo_rozpostarte(p, k, z, skrzydla(z), z.leci.max(0.5 * z.slupek * z.lapki.0.max(z.lapki.1)));
}

/// Jak `cialo`, ale sztuczka sama ustawia skrzydła.
pub fn cialo_ze_skrzydlami(p: &mut Plotno, k: &dyn Postac, z: &Poza, katy: [f32; 2]) {
    cialo_rozpostarte(p, k, z, katy, z.leci);
}

/// Jak wyżej, a `l` 0..1 rozkłada lotki bez lotu (np. sowa strosząca się ze strachu).
pub fn cialo_rozpostarte(p: &mut Plotno, k: &dyn Postac, z: &Poza, [blizsze, dalsze]: [f32; 2], l: f32) {
    // W powietrzu nie ma kroków ani siadu.
    let z = &Poza { ruch: z.ruch * (1.0 - z.leci), siad: z.siad * (1.0 - z.leci), ..*z };
    let oddech = rytm(z.czas, 2.4, 1.3, z.sen, 0.0);
    let podskok = podskok(z);
    let tulow = miedzy(&miedzy(&STOI, &SIEDZI, z.siad), &SPI, z.sen);
    // Kołysanie na boki przy chodzeniu, jak u pingwina: zawsze nad nogę, która stoi.
    p.obroc((z.krok * TAU).cos() * 4.5 * z.ruch, 108.0, 206.0);

    // Lot: tułów wychyla się do tyłu za głową, a ogon przedłuża jego linię.
    let pochyl = |p: &mut Plotno, znak: f32| {
        p.przesun(0.0, unoszenie(z) * znak.max(0.0));
        p.obroc(30.0 * z.leci * znak, 118.0, 150.0);
        p.przesun(0.0, unoszenie(z) * znak.min(0.0));
    };
    let na_oczach = z.zakrywa > 0.3;
    if !na_oczach {
        skrzydlo(p, k, z, dalsze, true, l);
    }
    // Ptak stoi pionowo, więc plecak, skrzydełka i peleryna leżą na nim jak w słupku, tylko za tułowiem.
    p.grupa(|p| {
        pochyl(p, 1.0);
        p.przesun(-12.0 - 4.0 * z.siad.max(z.sen), 9.0 + 7.0 * z.siad.max(z.sen) - podskok);
        match z.stroj.jakie[ubranka::PLECY].0 {
            ubranka::PELERYNA | ubranka::GWIEZDNA => p.skaluj(1.4, 1.05, 126.0, 130.0),
            // Plecak wisi pionowo, a nie leży na boku, i wystaje zza skrzydła.
            0 => {
                p.przesun(-15.0, 13.0);
                p.obroc(58.0, 82.0, 154.0);
            }
            _ => (),
        }
        ubranka::na_plecach(p, k, &Poza { slupek: 1.0, ..*z });
    });
    p.grupa(|p| {
        pochyl(p, 1.0);
        p.przesun(lerp(70.0, 64.0, z.siad.max(z.sen)), lerp(188.0, 194.0, z.siad.max(z.sen)) - podskok);
        p.obroc(-34.0 * z.leci + z.merda, 0.0, 0.0);
        k.ogon(p, z);
    });
    let nogi = [(122.0, TYL_D, true), (90.0, TYL_B, false)].map(|(x, nr, dalsza)| {
        let (dx, dy) = wymach(z, nr);
        let rozkrok = if dalsza { 9.0 } else { -7.0 } * z.siad;
        let b = (x + dx + rozkrok, 204.0 + dy);
        ((x, 196.0 - podskok), lerp_p(b, (x + if dalsza { -10.0 } else { -2.0 }, 204.0), z.leci), dalsza)
    });
    p.grupa(|p| {
        pochyl(p, 1.0);
        for (a, b, dalsza) in nogi {
            noga(p, k, a, b, dalsza, z);
        }
    });
    p.grupa(|p| {
        pochyl(p, 1.0);
        p.przesun(0.0, -podskok);
        p.skaluj(1.0, 1.0 + oddech * 0.012 + 0.05 * z.wisi, 108.0, 206.0);
        let ksztalt = plama(&tulow);
        p.wypelnij(&ksztalt, pion(138.0, k.futro(), 208.0, ciemniej(k.futro(), 0.16)));
        p.przytnij(&ksztalt, |p| {
            k.wzor_tulowia(p, z);
            let g = glowa_w(z);
            ubranko(p, z);
            p.grupa(|p| {
                pochyl(p, -1.0);
                p.elipsa(g.0, g.1 + 44.0, 44.0, 12.0, alfa(ciemniej(k.futro(), 0.8), 0.14));
            });
            // Cień skrzydła tylko na tułowiu, żeby nie brudził białej obwódki.
            // `przytnij` nie cofa przesunięć, a `na_tulowiu` ma dostać układ tułowia.
            p.grupa(|p| {
                p.przesun(0.0, podskok);
                przy_skrzydle(p, z, blizsze, false, l);
                p.obrysuj(&ksztalt_skrzydla(0.0), 5.0, alfa(ciemniej(k.futro(), 0.8), 0.22 * (1.0 - l)));
            });
        });
        k.na_tulowiu(p, z);
    });
    p.grupa(|p| {
        pochyl(p, 1.0);
        for (_, b, dalsza) in nogi {
            stopa(p, k, b, dalsza, z);
        }
    });
    if !na_oczach {
        skrzydlo(p, k, z, blizsze, false, l);
    }
    let g = glowa_w(z);
    ubranka::zapiecie(p, z, (g.0 + 2.0, g.1 + 37.0 - podskok), 1.0);
    glowa_na_miejscu(p, k, z);
    if na_oczach {
        na_oku(p, k, z, true);
        na_oku(p, k, z, false);
    }
}
/// Skrzydło uniesione tak, że jego koniec zakrywa oko.
fn na_oku(p: &mut Plotno, k: &dyn Postac, z: &Poza, dalsze: bool) {
    const KAT: f32 = 192.0;
    let (g, o) = (glowa_w(z), k.oczy()[dalsze as usize]);
    let (s, c) = KAT.to_radians().sin_cos();
    // Koniec skrzydła (-7, 27) po obrocie wokół nasady; dalsze jest odbite.
    let (x, y) = (-7.0 * c - 27.0 * s, -7.0 * s + 27.0 * c);
    let koniec = if dalsze { (139.0 - x, 158.0 + y) } else { (81.0 + x, 160.0 + y) };
    p.grupa(|p| {
        p.przesun(g.0 + o.0 - koniec.0, g.1 + o.1 - koniec.1 + 30.0 * (1.0 - z.zakrywa));
        skrzydlo(p, k, z, KAT, dalsze, z.leci);
    });
}

/// Nastroszone piórka wystające dookoła elipsy o środku `s` i promieniach `r`; rysować pod nią.
pub fn nastroszenie(p: &mut Plotno, s: P, r: P, dl: f32, ile: usize, kolor: u32) {
    if dl < 0.5 {
        return;
    }
    for i in 0..ile {
        let (y, x) = (i as f32 / ile as f32 * TAU).sin_cos();
        let d = dl * (0.8 + 0.3 * (i as f32 * 2.3).sin());
        // `u` wzdłuż pióra od brzegu elipsy, `v` w poprzek.
        let q = |u: f32, v: f32| (s.0 + x * (r.0 + u) - y * v, s.1 + y * (r.1 + u) + x * v);
        p.plama(&[q(-14.0, -7.5), q(d * 0.35, -6.0), q(d, 0.0), q(d * 0.35, 6.0), q(-14.0, 7.5)], ciemniej(kolor, 0.1 * (i % 2) as f32));
    }
}

/// Bluza u góry, spodenki u dołu, przycięte do tułowia.
fn ubranko(p: &mut Plotno, z: &Poza) {
    let y = lerp(lerp(180.0, 184.0, z.siad), 190.0, z.sen);
    if z.stroj.spodenki {
        p.plama(&[(40., y), (108., y + 4.0), (170., y), (175., 225.), (108., 228.), (40., 225.)], pion(y, jasniej(SPODENKI, 0.1), 208.0, ciemniej(SPODENKI, 0.1)));
        for (x, d) in [(76., 12.), (92., 20.), (108., 12.), (124., 20.), (138., 11.)] {
            p.elipsa(x, y + d, 3.2, 3.2, alfa(0xFFFFFF, 0.85));
        }
        p.linia(&[(52., y - 1.0), (108., y + 4.0), (164., y - 1.0)], 7.0, jasniej(SPODENKI, 0.45));
    }
    if z.stroj.kurtka {
        ubranka::na_tulowiu(p, z, ((52.0, y), (164.0, y)));
    }
    if z.stroj.kurtka && z.stroj.jakie[ubranka::TULOW].0 == 0 {
        p.plama(&[(40., 120.), (108., 116.), (175., 120.), (170., y - 2.0), (108., y + 3.0), (40., y - 2.0)], pion(140.0, jasniej(KURTKA, 0.12), y, ciemniej(KURTKA, 0.12)));
        p.linia(&[(52., y - 3.0), (108., y + 2.0), (164., y - 3.0)], 7.0, 0xFFF3DC);
        for i in 0..3 {
            p.elipsa(120.0, y - 9.0 - i as f32 * 10.0, 3.0, 3.0, 0xFFD24D);
        }
    }
}

fn cien(c: u32, dalsza: bool) -> u32 {
    if dalsza { ciemniej(c, 0.18) } else { c }
}

fn noga(p: &mut Plotno, k: &dyn Postac, a: P, b: P, dalsza: bool, z: &Poza) {
    p.linia(&[a, b], 9.0, cien(k.lapki(), dalsza));
    if z.stroj.spodenki {
        p.linia(&[a, lerp_p(a, b, 0.4)], 22.0, cien(SPODENKI, dalsza));
    }
}

/// Stopy leżą przed brzuszkiem: w siadzie i we śnie wystają spod niego.
fn stopa(p: &mut Plotno, k: &dyn Postac, b: P, dalsza: bool, z: &Poza) {
    if let Some(but) = z.but(if dalsza { TYL_D } else { TYL_B }) {
        return p.grupa(|p| {
            p.obroc(56.0 * z.leci, b.0, b.1);
            p.skaluj(0.92, 0.88, b.0, b.1 + 7.0);
            but.rysuj(p, b, dalsza);
        });
    }
    let c = cien(k.lapki(), dalsza);
    p.grupa(|p| {
        // W siadzie palce zadzierają się na zewnątrz.
        p.obroc(if dalsza { -16.0 } else { 14.0 } * z.siad, b.0 + 4.0, b.1 + 2.0);
        p.obroc(96.0 * z.leci, b.0, b.1);
        for d in [-7.0, 5.0, 16.0] {
            p.linia(&[(b.0 + 2.0, b.1 - 1.0), (b.0 + d, b.1 + 2.0)], 9.0, c);
        }
        for d in [-1.0, 10.0] {
            p.linia(&[(b.0 + d, b.1 + 1.5), (b.0 + d, b.1 + 5.0)], 1.6, alfa(ciemniej(c, 0.7), 0.35));
        }
    });
}

fn przy_skrzydle(p: &mut Plotno, z: &Poza, kat: f32, dalsze: bool, l: f32) {
    let podskok = podskok(z);
    let (x, y) = if dalsze { lerp_p((139., 158.), (137., 149.), l) } else { lerp_p((81., 160.), (87., 155.), l) };
    p.przesun(x, y + 7.0 * z.siad.max(z.sen) - podskok + unoszenie(z));
    p.skaluj(if dalsze { -1.0 } else { 1.0 }, 1.0, 0.0, 0.0);
    p.obroc(kat, 0.0, 0.0);
}

/// Zarys skrzydła złożonego (l = 0) albo jego ramienia, gdy jest rozłożone (l = 1).
fn ksztalt_skrzydla(l: f32) -> tiny_skia::Path {
    plama(&miedzy(
        &[(6., -9.), (11., 6.), (6., 25.), (-6., 41.), (-15., 37.), (-16., 13.), (-8., -7.)],
        &[(6., -10.), (15., 8.), (19., 28.), (8., 51.), (-8., 50.), (-13., 24.), (-10., -7.)],
        l,
    ))
}

/// Lotki od najkrótszej przy tułowiu do najdłuższej na końcu: (nasada, czubek).
const LOTKI_ZLOZONE: [(P, P); 6] =
    [((5., 6.), (8., 19.)), ((5., 6.), (8., 21.)), ((3., 10.), (4., 29.)), ((3., 10.), (4., 31.)), ((-3., 12.), (-3., 38.)), ((-9., 12.), (-11., 37.))];
const LOTKI_ROZLOZONE: [(P, P); 6] =
    [((4., 4.), (25., 13.)), ((3., 12.), (31., 29.)), ((1., 20.), (32., 46.)), ((-1., 27.), (27., 62.)), ((-3., 33.), (17., 75.)), ((-5., 37.), (4., 82.))];
const POKRYWY_ZLOZONE: [P; 10] =
    [(5., -9.), (11., 2.), (10., 11.), (4., 14.), (2., 20.), (-5., 20.), (-8., 26.), (-15., 24.), (-17., 12.), (-9., -6.)];
const POKRYWY_ROZLOZONE: [P; 10] =
    [(5., -10.), (14., 2.), (15., 13.), (18., 20.), (15., 31.), (13., 41.), (5., 50.), (-8., 50.), (-13., 26.), (-10., -6.)];

/// Skrzydło w kolorze futra to gładka płetwa pingwina; w innym kolorze dostaje lotki.
fn skrzydlo(p: &mut Plotno, k: &dyn Postac, z: &Poza, kat: f32, dalsze: bool, l: f32) {
    p.grupa(|p| {
        przy_skrzydle(p, z, kat, dalsze, l);
        let kolor = cien(k.skrzydla(), dalsze);
        if k.skrzydla() == k.futro() {
            p.wypelnij(&ksztalt_skrzydla(0.0), pion(-8.0, jasniej(kolor, 0.10), 40.0, kolor));
        } else {
            // Końce lotek zostają w tyle za ramieniem i uginają się przy każdym machnięciu.
            let (s, c) = (machniecie(z).sin() * 0.26 * z.leci).sin_cos();
            let lotki: [(P, P); 6] = std::array::from_fn(|i| {
                let ((a0, b0), (a1, b1)) = (LOTKI_ZLOZONE[i], LOTKI_ROZLOZONE[i]);
                let (a, b) = (lerp_p(a0, a1, l), lerp_p(b0, b1, l));
                let (x, y) = (b.0, b.1 - 30.0);
                (a, (x * c - y * s, 30.0 + x * s + y * c))
            });
            for (i, (a, b)) in lotki.into_iter().enumerate() {
                p.linia(&[a, b], lerp(10.5, 15.0, l), ciemniej(kolor, 0.15 - i as f32 * 0.03));
            }
            let wierzch = cien(ciemniej(k.futro(), 0.07), dalsze);
            let pas = k.pokrywy().map(|c| cien(c, dalsze));
            // Drugi, krótszy rząd piór widać dopiero po rozłożeniu.
            for (a, b) in lotki {
                p.linia(&[a, lerp_p(a, b, lerp(0.2, 0.6, l))], lerp(6.0, 14.0, l), pas.map_or(miks(kolor, wierzch, 0.5), |c| miks(kolor, c, 0.85)));
            }
            let pokrywy = miedzy(&POKRYWY_ZLOZONE, &POKRYWY_ROZLOZONE, l);
            p.plama(&pokrywy, pas.unwrap_or(wierzch));
            if pas.is_some() {
                // Bark w kolorze futra zostawia odsłonięty dolny brzeg pasa.
                p.plama(&pokrywy.map(|(x, y)| (x * 1.04, lerp(-8.0, y, 0.62))), wierzch);
            }
        }
        if let Some(rekaw) = z.stroj.rekaw() {
            p.przytnij(&ksztalt_skrzydla(l), |p| {
                let y = lerp(20.0, 36.0, l);
                p.plama(&[(-30., -20.), (30., -20.), (30., y), (0., y + 5.0), (-30., y)], cien(rekaw, dalsze));
                p.linia(&[(-22., y), (0., y + 5.0), (22., y + 1.0)], 5.0, cien(jasniej(rekaw, 0.45), dalsze));
            });
        }
        if z.stroj.rekawiczki {
            let (x, y) = lerp_p((-9., 36.), (-1., 53.), l);
            rekawiczka(p, (x, y), dalsze);
        }
    });
}

/// Kolorowa tęczówka: obwódka pod okiem ze szkieletu, wołana z `wzor_glowy`. Znika, gdy oko jest zamknięte.
pub fn teczowka(p: &mut Plotno, oczy: [P; 2], z: &Poza, kolor: u32) {
    if z.radosc > 0.5 || z.sen > 0.5 || z.mrug > 0.7 {
        return;
    }
    // Wzór głowy przesuwa się za wzrokiem o połowę mniej niż oczy.
    let (dx, dy) = (z.patrz.0 * 2.0, z.patrz.1 * 1.5);
    for (x, y) in oczy {
        p.elipsa(x + dx, y + dy, 14.0, 16.5 * (1.0 - z.mrug * 0.8), kolor);
    }
}

/// Krótki dziób pod oczami: `w` = pół szerokości, `h` = wysokość górnej części. Otwiera się i krzywi z nastrojem.
pub fn dziob(p: &mut Plotno, w: f32, h: f32, kolor: u32, z: &Poza) {
    let (x, y) = (8.0, 19.0);
    let o = z.pysk.max(z.radosc * 0.75);
    let zal = z.smutek.max(z.zlosc) * (1.0 - o);
    let kat = y + 1.0 + 4.0 * zal;
    if o > 0.02 {
        let d = y + h * 0.5 + 12.0 * o;
        let dol = plama(&[(x - w * 0.8, y), (x + w * 0.8, y), (x + w * 0.62, d - 3.0), (x, d + 1.5), (x - w * 0.62, d - 3.0)]);
        p.wypelnij(&dol, ciemniej(kolor, 0.22));
        p.przytnij(&dol, |p| {
            p.elipsa(x, y + 1.0, w * 0.72, d - y - 2.5, 0x8C3044);
            p.elipsa(x, d - 1.0, w * 0.42, 4.5, 0xFF8E97);
        });
    } else {
        let d = y + h * 0.75;
        p.plama(&[(x - w * 0.7, kat), (x, y - 3.0), (x + w * 0.7, kat), (x + w * 0.4, d), (x, d + h * 0.2), (x - w * 0.4, d)], ciemniej(kolor, 0.25));
    }
    let brzeg = y + h * 0.62 - 3.0 * zal;
    p.plama(
        &[(x - w, kat), (x - w * 0.62, y - h * 0.42), (x, y - h * 0.72), (x + w * 0.62, y - h * 0.42), (x + w, kat), (x + w * 0.5, brzeg - 1.0), (x, brzeg), (x - w * 0.5, brzeg - 1.0)],
        pion(y - h * 0.7, jasniej(kolor, 0.18), y + h * 0.6, kolor),
    );
}

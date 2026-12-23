use super::{panda::gladko, pandka::{druga_czesc, kosmyki}};
use crate::{plotno::*, ptak::gorka, szkielet::*};
use std::f32::consts::TAU;

/// Kontur i wnętrze lewego ucha; (0,0) = nasada.
type Ucho = ([P; 8], [P; 6]);
const SPICZASTE: Ucho = (
    [(-13., 16.), (-19., -10.), (-17., -42.), (-11., -57.), (-2., -46.), (17., -18.), (24., 4.), (4., 16.)],
    [(-8., 6.), (-12., -12.), (-10., -31.), (-4., -28.), (9., -10.), (13., 4.)],
);
const OKRAGLE: Ucho = (
    [(-13., 16.), (-19., -6.), (-18., -25.), (-11., -35.), (-1., -31.), (15., -14.), (22., 4.), (4., 16.)],
    [(-8., 6.), (-12., -5.), (-11., -19.), (-6., -23.), (6., -11.), (11., 4.)],
);

#[derive(PartialEq)]
enum Wzor {
    Gladki,
    Srebro,
    Krzyz,
}

pub struct Zwierzak {
    futro: u32,
    /// Policzki i brzuch.
    krem: u32,
    lapki: u32,
    kita: u32,
    koniec_kity: u32,
    uszy: &'static Ucho,
    ucho: u32,
    srodek_ucha: u32,
    czubki_uszu: Option<u32>,
    smuga: u32,
    wzor: Wzor,
}

const KITA_STOI: [P; 9] = [(8., 8.), (-16., 12.), (-42., -4.), (-54., -34.), (-46., -66.), (-28., -84.), (-20., -58.), (-8., -34.), (6., -14.)];

/// Jak bardzo kita zasłania pyszczek w odruchu.
fn zaslona(k: f32) -> f32 {
    (gladko(k, 0.1, 0.2) * 1.06 - gladko(k, 0.2, 0.28) * 0.06) * (1.0 - gladko(k, 0.76, 0.88))
}

const RUDY: Zwierzak = Zwierzak {
    futro: 0xF08A42,
    krem: 0xFFF6E8,
    lapki: 0x5A3B40,
    kita: 0xF08A42,
    koniec_kity: 0xFFF6E8,
    uszy: &SPICZASTE,
    ucho: 0xE27A35,
    srodek_ucha: 0xFFDCC4,
    czubki_uszu: Some(0x5A3B40),
    smuga: 0xFFC98A,
    wzor: Wzor::Gladki,
};
const POLARNY: Zwierzak = Zwierzak {
    futro: 0xEAF1F9,
    krem: 0xFFFFFF,
    lapki: 0xD5E0EC,
    kita: 0xE3ECF6,
    koniec_kity: 0xFFFFFF,
    uszy: &OKRAGLE,
    ucho: 0xD3DEEA,
    srodek_ucha: 0xF3CFCF,
    czubki_uszu: None,
    smuga: 0xFFFFFF,
    ..RUDY
};
const SREBRNY: Zwierzak = Zwierzak {
    futro: 0x4A4452,
    krem: 0xBDB8C6,
    lapki: 0x37313E,
    kita: 0x4A4452,
    koniec_kity: 0xFFFFFF,
    ucho: 0x37313E,
    srodek_ucha: 0x9A93A6,
    czubki_uszu: None,
    smuga: 0xBDB8C6,
    wzor: Wzor::Srebro,
    ..RUDY
};
const KRZYZAK: Zwierzak = Zwierzak {
    futro: 0xDD8A4C,
    krem: 0xF6E3CC,
    lapki: 0x43343C,
    kita: 0x6B5254,
    koniec_kity: 0xFFFFFF,
    ucho: 0x5A464B,
    czubki_uszu: Some(0x43343C),
    smuga: 0x5A464B,
    wzor: Wzor::Krzyz,
    ..RUDY
};

impl Postac for Zwierzak {
    fn futro(&self) -> u32 {
        self.futro
    }
    fn lapki(&self) -> u32 {
        self.lapki
    }
    fn odruch(&self) -> (&'static str, f32) {
        ("Chowa się za kitą", 3.2)
    }
    fn ruch_odruchu(&self, k: f32, z: &mut Poza) -> Uklad {
        let strach = ((k / 0.11).min(1.0) * TAU / 2.0).sin();
        let boi = zaslona(k).clamp(0.0, 1.0);
        z.siad = 1.0;
        z.smutek = if k < 0.76 { 0.45 } else { 0.0 };
        z.radosc = if k > 0.84 { 1.0 } else { 0.0 };
        // Zza kity zerka najpierw w jedną, potem w drugą stronę.
        z.patrz = if k < 0.42 { (0.0, -0.6) } else if k < 0.56 { (-1.0, -0.4) } else if k < 0.72 { (1.0, -0.4) } else { (0.3, 0.0) };
        let drzy = gladko(k, 0.16, 0.2) * (1.0 - gladko(k, 0.38, 0.44));
        Uklad { dx: (z.czas * 58.0).sin() * 1.4 * drzy, lot: 17.0 * strach, sy: 1.0 + 0.06 * strach - 0.05 * boi, sx: 1.0 + 0.03 * boi, ..Default::default() }
    }
    fn efekty(&self, p: &mut Plotno, z: &Poza) {
        let t = zaslona(z.odruch);
        if t > 0.12 {
            // Kita owija się z przodu i zakrywa pyszczek; biały koniec na nosie.
            let obrys: [P; 9] = [(66., 192.), (88., 213.), (146., 215.), (194., 192.), (196., 120.), (90., 118.), (92., 148.), (88., 170.), (74., 184.)];
            p.grupa(|p| {
                // Wysuwa się zza biodra, gdy ta z tyłu się chowa.
                p.skaluj(t, t, 78.0, 206.0);
                p.obroc((z.czas * 2.6).sin() * 1.5, 120.0, 190.0);
                // Kosmyk na nosku, między oczami.
                let s = gladko(t, 0.75, 1.0).max(0.01);
                let kosmyk: [P; 6] = [(116., 124.), (130., 111.), (141., 101.), (152., 111.), (166., 124.), (141., 138.)].map(|q| lerp_p((141., 128.), q, s));
                // Cień na buzi odcina białą kitę od białych policzków.
                p.przytnij(&elipsa(133.0, 101.0, 50.0, 43.0).unwrap(), |p| {
                    let cien = alfa(ciemniej(self.futro, 0.7), 0.3 * s);
                    p.plama(&obrys.map(|(x, y)| (x - 1.0, y - 3.0)), cien);
                    p.plama(&kosmyk.map(|(x, y)| (x, y - 3.0)), cien);
                });
                self.kita(p, &obrys);
                p.przytnij(&plama(&obrys), |p| {
                    p.linia(&[(172., 149.), (204., 170.)], 24.0, ciemniej(self.kita, 0.12));
                    p.plama(&[(176., 92.), (168., 112.), (179., 122.), (166., 131.), (174., 143.), (156., 148.), (150., 162.), (128., 154.), (108., 166.), (92., 156.), (60., 160.), (60., 92.)], self.koniec_kity);
                });
                p.plama(&kosmyk, self.koniec_kity);
            });
        }
    }
    fn ogon(&self, p: &mut Plotno, z: &Poza) {
        let chowa = 1.0 - zaslona(z.odruch) / 0.5;
        if chowa < 0.01 {
            return;
        }
        p.skaluj(chowa, chowa, 0.0, 0.0);
        let m = rytm(z.czas, 2.6, 11.0, z.radosc, 0.0) * lerp(5.0, 11.0, z.radosc) * (1.0 - z.sen * 0.85)
            + ((z.krok - 0.2) * TAU).sin() * 6.0 * z.ruch;
        p.obroc(m * (1.0 - 0.7 * z.smutek) - 8.0 * z.zlosc * (1.0 - z.radosc), 0.0, 0.0);
        p.skaluj(0.95, 0.97, 0.0, 0.0);
        // Stoi: kita do góry; śpi: leży za plecami i zawija się nad grzbietem.
        self.kita(p, &miedzy(
            &KITA_STOI,
            &[(10., 14.), (-14., 18.), (-34., 8.), (-39., -14.), (-26., -38.), (2., -50.), (-2., -34.), (2., -22.), (16., -8.)],
            z.sen.max(z.smutek * 0.85),
        ));
    }
    fn wzor_tulowia(&self, p: &mut Plotno, z: &Poza) {
        p.elipsa(lerp(134.0, 124.0, z.sen), lerp(188.0, 212.0, z.sen), 34.0, lerp(32.0, 20.0, z.sen), self.krem);
        if self.wzor == Wzor::Gladki {
            return;
        }
        let grzbiet = miedzy(
            &miedzy(&[(62., 170.), (72., 151.), (92., 142.), (112., 140.), (108., 164.), (110., 200.)], &[(68., 196.), (72., 168.), (88., 149.), (108., 141.), (104., 168.), (112., 206.)], z.siad),
            &[(44., 192.), (54., 171.), (74., 161.), (98., 160.), (96., 180.), (100., 210.)],
            z.sen,
        );
        if self.wzor == Wzor::Krzyz {
            // Pręga wzdłuż grzbietu i druga w dół po łopatkach.
            p.linia(&grzbiet[..4], 17.0, self.lapki);
            p.linia(&grzbiet[3..], 15.0, self.lapki);
        } else {
            szron(p, &grzbiet[..4]);
        }
    }
    fn uszy_tyl(&self, p: &mut Plotno, z: &Poza) {
        let maj = (z.czas * 1.9).sin() * 1.5 + (z.krok * TAU * 2.0).cos() * 5.0 * z.ruch + (z.czas * 12.0).sin() * 3.0 * z.radosc;
        for (x, s) in [(-31.0, 1.0), (37.0, -1.0)] {
            p.grupa(|p| {
                p.przesun(x - 3.0 * z.tyl, -24.0);
                p.skaluj(s, 1.0, 0.0, 0.0);
                p.obroc(maj * s - 5.0 - 32.0 * z.smutek * (1.0 - 0.7 * z.sen) - 30.0 * z.zlosc - 8.0 * z.sen, 0.0, 0.0);
                p.skaluj(1.0, 1.0 - 0.12 * z.zlosc, 0.0, 0.0);
                let ucho = plama(&self.uszy.0);
                p.wypelnij(&ucho, pion(-56.0, self.ucho, 6.0, self.futro));
                if z.tyl > 0.5 {
                    // Lisie uszy są z tyłu ciemne prawie do nasady.
                    if let Some(c) = self.czubki_uszu {
                        p.przytnij(&ucho, |p| p.plama(&[(-40., -2.), (-18., -9.), (-4., -3.), (10., -11.), (30., -4.), (20., -76.), (-30., -76.)], c));
                    }
                    return;
                }
                if let Some(c) = self.czubki_uszu {
                    p.przytnij(&ucho, |p| p.plama(&[(-40., -30.), (-18., -36.), (6., -30.), (10., -70.), (-20., -76.)], c));
                }
                p.plama(&self.uszy.1, self.srodek_ucha);
            });
        }
    }
    fn wzor_glowy(&self, p: &mut Plotno, _z: &Poza) {
        match self.wzor {
            Wzor::Gladki => {}
            // Jasne plamy pod oczami i brwiami, inaczej zginęłyby w czerni.
            Wzor::Srebro => {
                for x in [-17.0, 33.0] {
                    p.elipsa(x, 1.0, 17.0, 20.0, 0x9A94A5);
                }
            }
            Wzor::Krzyz => p.plama(&[(8., -60.), (21., -42.), (14., -14.), (17., 13.), (8., 20.), (-1., 13.), (2., -14.), (-5., -42.)], self.smuga),
        }
        // Dwa białe policzki schodzą się pod nosem.
        p.plama(&[(8., 12.), (-6., 15.), (-24., 13.), (-44., 4.), (-66., 6.), (-56., 44.), (-16., 56.), (8., 58.), (32., 56.), (70., 44.), (72., 6.), (58., 4.), (40., 13.), (22., 15.)], self.krem);
        p.plama(&[(8., -48.), (13., -34.), (8., -14.), (3., -34.)], alfa(self.smuga, 0.75));
    }
    fn tyl_tulowia(&self, p: &mut Plotno, _z: &Poza) {
        match self.wzor {
            Wzor::Gladki => {
                p.plama(&[(110., 110.), (123., 130.), (125., 160.), (117., 188.), (110., 198.), (103., 188.), (95., 160.), (97., 130.)], alfa(ciemniej(self.futro, 0.14), 0.6));
                kosmyki(p, &[(110., 148.), (101., 161.), (119., 161.), (110., 174.)], ciemniej(self.futro, 0.35));
            }
            Wzor::Srebro => {
                szron(p, &[(84., 138.), (80., 160.), (84., 186.)]);
                szron(p, &[(108., 136.), (108., 160.), (108., 190.)]);
                szron(p, &[(128., 138.), (132., 160.), (128., 186.)]);
            }
            // Krzyż na łopatkach, od którego krzyżak ma nazwę.
            Wzor::Krzyz => {
                p.linia(&[(110., 120.), (110., 165.), (110., 200.)], 19.0, self.lapki);
                p.linia(&[(70., 166.), (86., 149.), (110., 143.), (134., 149.), (150., 166.)], 16.0, self.lapki);
            }
        }
    }
    fn tyl_glowy(&self, p: &mut Plotno, _z: &Poza) {
        match self.wzor {
            Wzor::Gladki => kosmyki(p, &[(0., -16.), (-10., -3.), (10., -3.), (0., 10.)], ciemniej(self.futro, 0.35)),
            Wzor::Srebro => {
                szron(p, &[(-24., -32.), (-28., -8.), (-22., 20.)]);
                szron(p, &[(12., -36.), (15., -10.), (12., 20.)]);
            }
            Wzor::Krzyz => p.plama(&[(-12., -60.), (12., -60.), (8., -20.), (9., 20.), (12., 60.), (-12., 60.), (-9., 20.), (-8., -20.)], self.smuga),
        }
    }
    /// Najpierw dyryguje kitą, a potem poluje na nuty: przyczaja się, kręci kuprem i skacze nosem w dół.
    fn ruch_tanca(&self, b: f32, z: &mut Poza) -> Option<Uklad> {
        let (poluje, bum, bok) = (druga_czesc(b), bum(b), na_boki(b));
        // Co dwa uderzenia: jedno na przyczajenie, jedno na skok zakończony równo z muzyką.
        let u = b.rem_euclid(2.0);
        let (czai, skok) = (gorka(u, 0.0, 1.0) * poluje, (u - 1.0).max(0.0));
        let lot = gorka(skok, 0.0, 1.0) * poluje;
        z.siad = 1.0 - poluje;
        (z.krok, z.ruch) = (0.2, 0.9 * lot);
        z.radosc = (lot > 0.3) as u8 as f32;
        z.patrz = lerp_p((0.8 * bok, -0.3), (0.5, 0.8), poluje);
        z.glowa = (0.0, lerp(3.0 * bum, 7.0 * czai, poluje), -7.0 * bok * (1.0 - poluje));
        z.merda = lerp(20.0 * bok, 12.0 * (b * TAU * 3.0).sin() * czai, poluje);
        Some(Uklad {
            lot: 34.0 * lot,
            obrot: (2.5 * (b * TAU * 3.0).sin() * czai - 15.0 * gorka(skok, 0.0, 0.5) + 17.0 * gorka(skok, 0.5, 1.0)) * poluje,
            sx: 1.0 + 0.05 * czai,
            sy: 1.0 - 0.11 * czai + 0.05 * lot,
            ..Default::default()
        })
    }
    fn pyszczek(&self, p: &mut Plotno, z: &Poza) {
        usmiech(p, 8.0, 21.0, z);
        p.plama(&[(0.5, 13.), (8., 11.), (15.5, 13.), (13., 19.), (8., 22.5), (3., 19.)], CIEMNY);
        p.elipsa(5.5, 14.2, 2.7, 1.5, alfa(0xFFFFFF, 0.75));
    }

    fn sztuczka(&self) -> (&'static str, f32) {
        ("Nurkuje w śnieg", 3.0)
    }
    fn cien_x(&self, z: &Poza) -> f32 {
        // Do zaspy i z powrotem.
        -34.0 * gladko(z.trik, 0.02, 0.16) + 88.0 * gladko(z.trik, 0.16, 0.325) - 54.0 * gladko(z.trik, 0.72, 0.93)
    }
    fn calosc(&self, p: &mut Plotno, z: &Poza) -> bool {
        let t = z.trik;
        if t <= 0.0 {
            return false;
        }
        const ZASPA: P = (164.0, 212.0);
        let (wskok, wyskok) = (0.325, 0.72);
        let snieg = gladko(t, 0.0, 0.1) - gladko(t, 0.92, 1.0);
        let z0 = Poza { trik: 0.0, ruch: 0.0, ..*z };
        for i in 0..9 {
            let f = (t * 1.6 + i as f32 * 0.377).fract();
            let x = 18.0 + (i * 53 % 205) as f32 + (f * 7.0 + i as f32).sin() * 6.0;
            sniezynka(p, x, 14.0 + f * 170.0, 6.0 * snieg * (f * 6.0).min(1.0) * ((1.0 - f) * 5.0).min(1.0), f * 120.0);
        }
        if t < wskok {
            // Przysiad, skok łukiem i nosem w dół.
            let lot = ((t - 0.16) / 0.2).max(0.0);
            let przysiad = gladko(t, 0.05, 0.14) * (1.0 - gladko(t, 0.16, 0.2));
            let mniej = gladko(t, 0.02, 0.16);
            p.grupa(|p| {
                p.przesun(-34.0 * mniej + 62.0 * lot, -235.0 * lot * (0.92 - lot) * (1.0 - 0.1 * lot));
                p.skaluj(1.0 - 0.3 * mniej, (1.0 - 0.3 * mniej) * (1.0 - 0.16 * przysiad), OS, ZIEMIA);
                p.obroc(-12.0 * gladko(t, 0.14, 0.2) + 142.0 * lot * lot, 120.0, 150.0);
                rysuj(p, self, &z0);
            });
        } else if t < wyskok {
            // Ze śniegu wystaje tylko kuper: kita macha, łapki przebierają.
            let wystaje = 1.0 - 0.25 * gladko(t, 0.6, 0.68) + 0.12 * ((t - wskok) * 60.0).sin() * (1.0 - gladko(t, wskok, 0.5));
            p.grupa(|p| {
                p.przesun(ZASPA.0 - 6.0, ZASPA.1 - 22.0);
                p.skaluj(0.78, 0.78 * wystaje, 0.0, 0.0);
                p.obroc((t * 75.0).sin() * 5.0, 0.0, 0.0);
                p.grupa(|p| {
                    p.przesun(-6.0, -46.0);
                    p.obroc(38.0 + (t * 90.0).sin() * 12.0, 0.0, 0.0);
                    self.ogon(p, &Poza { sen: 0.0, smutek: 0.0, zlosc: 0.0, radosc: 0.0, ..z0 });
                });
                let kop = (t * 110.0).sin() * 9.0;
                let but = z.stroj.buty.then_some(But::Kalosz);
                let nogawka = z.stroj.spodenki.then_some(SPODENKI);
                lapka(p, self, ((20.0, -30.0), (44.0, -56.0 - kop)), true, nogawka, but);
                let kuper = plama(&[(-34., 18.), (-34., -20.), (-20., -48.), (6., -56.), (28., -42.), (36., -10.), (34., 18.)]);
                p.wypelnij(&kuper, pion(-56.0, jasniej(self.futro(), 0.08), 20.0, ciemniej(self.futro(), 0.14)));
                if z.stroj.spodenki {
                    p.wypelnij(&kuper, pion(-56.0, jasniej(SPODENKI, 0.1), 20.0, ciemniej(SPODENKI, 0.1)));
                }
                lapka(p, self, ((8.0, -22.0), (36.0, -40.0 + kop)), false, nogawka, but);
            });
        } else {
            // Wyskakuje ze śniegiem na głowie i otrząsa się.
            let s = (t - wyskok) / (1.0 - wyskok);
            let lot = (s / 0.42).min(1.0);
            let skala = 0.5 + 0.2 * gladko(s, 0.0, 0.25) + 0.3 * gladko(t, 0.8, 0.97);
            let otrzepanie = (t * 150.0).sin() * 5.0 * gladko(t, 0.83, 0.86) * (1.0 - gladko(t, 0.9, 0.96));
            p.grupa(|p| {
                p.przesun(lerp(24.0, 0.0, gladko(s, 0.0, 0.75)), -150.0 * lot * (1.0 - lot));
                p.skaluj(skala, skala, OS, ZIEMIA);
                p.obroc(-24.0 * (1.0 - gladko(s, 0.0, 0.4)) + otrzepanie, 120.0, 150.0);
                rysuj(p, self, &Poza { radosc: z.radosc.max(1.0 - gladko(t, 0.93, 1.0)), ..z0 });
                let czapa = 1.0 - gladko(t, 0.84, 0.9);
                let g = srodek_glowy(self, &z0);
                for (x, y, r) in [(-18., -45., 11.), (0., -50., 14.), (19., -46., 11.)] {
                    p.elipsa(g.0 + x, g.1 + y, r * czapa, r * 0.7 * czapa, 0xFFFFFF);
                }
            });
        }
        zaspa(p, ZASPA, snieg);
        // Wybuch śniegu przy nurkowaniu i przy wyskoku zasłania podmianę pozy.
        for (start, ile) in [(wskok - 0.025, 1.0), (wyskok - 0.015, 0.7)] {
            let w = (t - start) / 0.16;
            if (0.0..1.0).contains(&w) {
                for i in 0..13 {
                    let a = (i as f32 / 12.0 - 0.5) * 2.5;
                    let v = 46.0 + (i * 37 % 23) as f32 * 1.6;
                    let (x, y) = (a.sin() * v * w.sqrt() * 1.1, -a.cos() * v * 1.9 * w * (1.5 - w) * ile);
                    let r = (15.0 - (i % 4) as f32 * 2.0) * (1.0 - w).sqrt();
                    p.elipsa((ZASPA.0 - 6.0 + x).min(218.0), ZASPA.1 - 34.0 + y, r, r, if i % 3 == 0 { 0xDDEBFA } else { 0xFFFFFF });
                }
            }
        }
        true
    }

    fn domek(&self) -> &'static str {
        "nora pod korzeniem"
    }
    fn w_domku(&self) -> P {
        (-8.0, -6.0)
    }
    fn domek_tyl(&self, p: &mut Plotno, _czas: f32) {
        p.plama(&[(46., 212.), (44., 120.), (70., 78.), (110., 66.), (150., 78.), (176., 120.), (174., 212.)], pion(80.0, 0x70483C, 210.0, 0x9A6A4C));
        p.elipsa(110.0, 208.0, 60.0, 11.0, 0xE8A24C);
        for (x, y, k, c) in [(74., 204., -70., 0xF4C04E), (98., 208., 60., 0xD9693C), (128., 207., -50., 0xF4C04E), (150., 203., 80., 0xD9693C)] {
            listek(p, (x, y), k, 15.0, c);
        }
    }
    fn domek_przod(&self, p: &mut Plotno, czas: f32) {
        const KORA: u32 = 0x9A6547;
        // Pagórek z wejściem, na nim pień, a korzenie obejmują otwór.
        let pagorek = plama(&[(8., 214.), (12., 160.), (36., 100.), (74., 62.), (110., 54.), (146., 62.), (184., 100.), (208., 160.), (212., 214.), (110., 219.)]);
        let wejscie = plama(&[(58., 216.), (55., 150.), (72., 100.), (110., 80.), (148., 100.), (165., 150.), (162., 216.), (110., 222.)]);
        p.z_otworem(&pagorek, &wejscie, pion(56.0, 0x93BF63, 214.0, 0x6B9A4F));
        let pien = plama(&[(78., 14.), (84., 38.), (78., 58.), (58., 78.), (110., 80.), (162., 78.), (142., 58.), (136., 38.), (142., 14.), (110., 8.)]);
        p.wypelnij(&pien, pion(10.0, jasniej(KORA, 0.12), 84.0, KORA));
        for (l, w) in [([(72., 74.), (54., 98.), (42., 146.), (33., 210.)], 17.0), ([(148., 74.), (166., 98.), (178., 146.), (187., 210.)], 17.0)] {
            p.linia(&l, w, ciemniej(KORA, 0.06));
            p.linia(&l.map(|(x, y)| (x - 3.0, y)), 3.0, alfa(jasniej(KORA, 0.5), 0.45));
        }
        p.linia(&[(64., 80.), (86., 77.), (110., 75.), (134., 77.), (156., 80.)], 13.0, KORA);
        for l in [[(94., 24.), (96., 44.), (90., 68.)], [(126., 22.), (124., 42.), (131., 70.)], [(110., 54.), (111., 64.), (109., 74.)]] {
            p.linia(&l, 2.6, alfa(ciemniej(KORA, 0.6), 0.45));
        }
        p.elipsa(110.0, 38.0, 8.5, 10.5, ciemniej(KORA, 0.25));
        p.elipsa(110.0, 38.0, 4.5, 6.0, ciemniej(KORA, 0.5));
        p.elipsa(110.0, 13.0, 31.0, 7.5, 0xF0CFA0);
        p.obrysuj(&elipsa(110.0, 13.0, 15.0, 4.0).unwrap(), 2.0, 0xCF9C68);
        // Muchomorki i trawa.
        let w = (czas * 1.4).sin() * 3.0;
        for (x, y, s) in [(196., 208., 1.0), (18., 210., 0.75)] {
            p.linia(&[(x, y), (x, y - 16.0 * s)], 9.0 * s, 0xFFF4E2);
            p.plama(&[(x - 16.0 * s, y - 14.0 * s), (x - 11.0 * s, y - 27.0 * s), (x, y - 33.0 * s), (x + 11.0 * s, y - 27.0 * s), (x + 16.0 * s, y - 14.0 * s), (x, y - 12.0 * s)], 0xE4524F);
            for (dx, dy, r) in [(-6., -20., 2.6), (3., -26., 3.0), (8., -18., 2.2)] {
                p.elipsa(x + dx * s, y + dy * s, r * s, r * s, 0xFFFFFF);
            }
        }
        for (x, k) in [(48., -16.), (54., 8.), (166., -10.), (172., 14.)] {
            listek(p, (x, 215.0), k + w, 20.0, 0x7DB256);
        }
    }
}

impl Zwierzak {
    /// Puszysta kita z końcem w innym kolorze.
    fn kita(&self, p: &mut Plotno, obrys: &[P; 9]) {
        let ksztalt = plama(obrys);
        p.wypelnij(&ksztalt, pion(-70.0, jasniej(self.kita, 0.12), 14.0, ciemniej(self.kita, 0.12)));
        p.przytnij(&ksztalt, |p| {
            if self.wzor == Wzor::Srebro {
                szron(p, &obrys[1..5]);
            }
            let [.., d, e, f, g, _, _] = *obrys;
            let (a, b) = (lerp_p(d, e, 0.45), g);
            let s = lerp_p(a, b, 0.5);
            // Ząbkowana granica bieli i wszystko powyżej niej.
            let dalej = |q: P, k: f32| (q.0 + (f.0 - s.0) * k, q.1 + (f.1 - s.1) * k);
            p.plama(&[dalej(a, -0.1), dalej(lerp_p(a, b, 0.28), 0.22), dalej(s, -0.1), dalej(lerp_p(a, b, 0.72), 0.22), dalej(b, -0.1), dalej(b, 2.0), dalej(s, 2.6), dalej(a, 2.0), (a.0 - 14.0, a.1 - 10.0)], self.koniec_kity);
        });
    }
}

/// Srebrne włoski biegnące z sierścią, po prawej stronie linii.
fn szron(p: &mut Plotno, linia: &[P]) {
    for (i, w) in linia.windows(2).enumerate() {
        let (kx, ky) = kierunek(w[0], w[1]);
        for (j, bok) in [5.0, 13.0, 8.0].into_iter().enumerate() {
            let a = lerp_p(w[0], w[1], (j as f32 + 0.3 * (i % 2) as f32) / 3.0);
            let (x, y) = (a.0 - ky * bok, a.1 + kx * bok);
            p.linia(&[(x, y), (x + kx * 6.0 - ky * 2.0, y + ky * 6.0 + kx * 2.0)], 2.4, alfa(0xDAD6E2, 0.8));
        }
    }
}

fn zaspa(p: &mut Plotno, (x, y): P, s: f32) {
    if s < 0.02 {
        return;
    }
    p.grupa(|p| {
        p.przesun(x, y);
        p.skaluj(s, s, 0.0, 0.0);
        p.plama(&[(-70., 0.), (-58., -14.), (-38., -24.), (-20., -40.), (4., -44.), (26., -36.), (42., -20.), (58., -12.), (64., 0.), (0., 5.)], pion(-44.0, 0xFFFFFF, 4.0, 0xC9DDF2));
        p.linia(&[(-30., -20.), (-14., -31.), (2., -34.)], 3.5, 0xFFFFFF);
    });
}

fn sniezynka(p: &mut Plotno, x: f32, y: f32, r: f32, kat: f32) {
    if r < 0.5 {
        return;
    }
    for i in 0..3 {
        let (s, c) = (kat + i as f32 * 60.0).to_radians().sin_cos();
        p.linia(&[(x - c * r, y - s * r), (x + c * r, y + s * r)], 2.6, 0x8FC4F2);
    }
}

/// Listek od nasady `o`, kąt od pionu w stopniach.
pub fn listek(p: &mut Plotno, o: P, kat: f32, dl: f32, k: u32) {
    p.grupa(|p| {
        p.przesun(o.0, o.1);
        p.obroc(kat, 0.0, 0.0);
        p.plama(&[(0., 0.), (dl * 0.24, -dl * 0.45), (0., -dl), (-dl * 0.24, -dl * 0.45)], k);
    });
}

/// Odmiany do wyboru w oknie; pierwsza jest domyślna.
pub const ODMIANY: &[super::Odmiana] = &[("Rudy", &RUDY), ("Lis polarny", &POLARNY), ("Srebrny", &SREBRNY), ("Krzyżak", &KRZYZAK)];

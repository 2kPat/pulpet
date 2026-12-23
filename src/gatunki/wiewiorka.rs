use super::{lis::listek, panda::gladko};
use crate::{plotno::*, szkielet::*, tyl::Je};
use std::f32::consts::TAU;

pub struct Zwierzak {
    futro: u32,
    /// Policzki i brzuch.
    krem: u32,
    lapki: u32,
    /// Kita na górze; ku nasadzie przechodzi w kolor futra.
    kita: u32,
    /// Smugi w środku kity: szeroka i wąska.
    pas: [u32; 2],
    kosmyki: u32,
    ucho: u32,
    srodek_ucha: u32,
    pedzelki: Option<u32>,
    wokol_oczu: u32,
    /// Pręgowiec: paski na pysku i grzbiecie, mniejsza kita.
    paski: bool,
}

const RUDA: Zwierzak = Zwierzak {
    futro: 0xC9673A,
    krem: 0xFFEBD2,
    lapki: 0xB4552F,
    kita: 0xE58B4E,
    pas: [0xFFC58A, 0xFFE3BC],
    kosmyki: 0x7B3A2B,
    ucho: 0xB4552F,
    srodek_ucha: 0xF6B894,
    pedzelki: Some(0x7B3A2B),
    wokol_oczu: 0xFFD9AE,
    paski: false,
};
const SZARA: Zwierzak = Zwierzak {
    futro: 0xA39A97,
    krem: 0xFFFCF7,
    lapki: 0x928885,
    kita: 0xDDDADF,
    pas: [0x75696A, 0x9A8A84],
    kosmyki: 0xFFFFFF,
    ucho: 0x8C817E,
    srodek_ucha: 0xE9C2B4,
    pedzelki: None,
    wokol_oczu: 0xF3EFEF,
    ..RUDA
};
const CZARNA: Zwierzak = Zwierzak {
    futro: 0x4B3F45,
    krem: 0xFFF3E3,
    lapki: 0x3A2F36,
    kita: 0x5D4F56,
    pas: [0x8A7780, 0xA08C94],
    kosmyki: 0x241C22,
    ucho: 0x3A2F36,
    srodek_ucha: 0xC79A94,
    pedzelki: Some(0x2C232A),
    wokol_oczu: 0xF3D9C6,
    ..RUDA
};
const PREGOWIEC: Zwierzak = Zwierzak {
    futro: 0xD3935A,
    krem: 0xFFF4DE,
    lapki: 0xC48450,
    kita: 0xC08A5C,
    pas: [0x6B4636, 0xE9C08C],
    kosmyki: 0x5A3A30,
    ucho: 0xB97B48,
    srodek_ucha: 0xFAD3B4,
    pedzelki: None,
    wokol_oczu: 0xFFF4DE,
    paski: true,
};
const BIALA: Zwierzak = Zwierzak {
    futro: 0xF1EDF0,
    krem: 0xFFFFFF,
    lapki: 0xE4DEE3,
    kita: 0xFFFFFF,
    pas: [0xDAD2DA, 0xF3EEF3],
    kosmyki: 0xB7AAB6,
    ucho: 0xDDD5DC,
    srodek_ucha: 0xF7C3BF,
    pedzelki: None,
    wokol_oczu: 0xFFFFFF,
    ..RUDA
};
const CIEMNY_PASEK: u32 = 0x5A3A30;

/// Jak wysoko kita staje w odruchu.
fn parasol(k: f32) -> f32 {
    (gladko(k, 0.05, 0.16) * 1.07 - gladko(k, 0.16, 0.25) * 0.07) * (1.0 - gladko(k, 0.82, 0.96))
}
/// Ostre szarpnięcia kity, tak wiewiórki ostrzegają inne.
fn drgniecie(k: f32) -> f32 {
    [0.34, 0.42, 0.5, 0.66, 0.74].iter().map(|s| gladko(k, s - 0.015, *s) * (1.0 - gladko(k, *s, s + 0.055))).sum()
}

impl Zwierzak {
    /// Od tyłu kita stoi na plecach, a jej czubek zawija się w bok pod uchem.
    fn kita_z_tylu(&self, p: &mut Plotno) {
        let obrys = [(16., 7.), (9., -14.), (11., -40.), (8., -66.), (-8., -88.), (-34., -97.), (-55., -88.), (-62., -69.), (-52., -58.), (-40., -62.), (-38., -46.), (-45., -26.), (-38., -4.), (-13., 10.)];
        let kita = plama(&obrys);
        p.linia(&obrys[..5], 5.0, alfa(ciemniej(self.futro, 0.7), 0.22));
        p.wypelnij(&kita, pion(-92.0, self.kita, 10.0, ciemniej(self.kita, 0.14)));
        p.przytnij(&kita, |p| {
            let pas = [(2., 4.), (-13., -14.), (-15., -40.), (-17., -62.), (-30., -79.), (-49., -74.)];
            p.linia(&pas, 23.0, alfa(self.pas[0], 0.5));
            p.linia(&pas, 9.0, alfa(self.pas[1], 0.6));
            for (i, (dx, dy)) in [(1, (-7., 9.)), (2, (-7., 9.)), (10, (7., 8.)), (11, (8., 7.)), (12, (9., 5.))] {
                for s in [0.25, 0.75] {
                    let a = lerp_p(obrys[i], obrys[i + 1], s);
                    p.linia(&[a, (a.0 + dx, a.1 + dy)], 2.4, alfa(self.kosmyki, 0.4));
                }
            }
        });
    }
}
impl Postac for Zwierzak {
    fn futro(&self) -> u32 {
        self.futro
    }
    fn lapki(&self) -> u32 {
        self.lapki
    }
    fn ogon(&self, p: &mut Plotno, z: &Poza) {
        let m = rytm(z.czas, 2.2, 9.0, z.radosc, 0.0) * lerp(2.0, 3.5, z.radosc) * (1.0 - z.sen * 0.7) + ((z.krok - 0.2) * TAU).sin() * 3.0 * z.ruch;
        let n = parasol(z.odruch);
        p.obroc(m * (1.0 - n) - 4.0 * z.zlosc - 9.0 * drgniecie(z.odruch), 0.0, 0.0);
        if self.paski {
            p.skaluj(0.74, 0.8, 0.0, 0.0);
        }
        if z.tyl > 0.5 {
            return self.kita_z_tylu(p);
        }
        // Stoi: wielkie „S” nad grzbietem; śpi albo smutna: kita opada na plecy jak kołderka.
        let t = z.sen.max(z.smutek * 0.55);
        let obrys = miedzy(
            &[(12., 10.), (-20., 13.), (-46., -10.), (-55., -52.), (-45., -92.), (-15., -113.), (16., -106.), (32., -80.), (18., -58.), (2., -46.), (-2., -26.), (12., -10.)],
            &[(12., 16.), (-16., 16.), (-34., -2.), (-39., -32.), (-26., -62.), (4., -80.), (38., -74.), (56., -48.), (42., -30.), (18., -30.), (6., -18.), (12., -6.)],
            t,
        );
        // Na alarm staje wysoko i zawija się nad głową jak parasol.
        let obrys = miedzy(&obrys, &[(12., 10.), (-20., 13.), (-56., -22.), (-70., -82.), (-58., -146.), (-20., -188.), (32., -204.), (74., -182.), (40., -164.), (4., -140.), (-12., -90.), (12., -20.)], n);
        let kita = plama(&obrys);
        p.wypelnij(&kita, pion(-110.0, self.kita, 10.0, ciemniej(self.futro, 0.08)));
        p.przytnij(&kita, |p| {
            let pas = miedzy(&[(2., 6.), (-24., -14.), (-29., -52.), (-22., -78.), (-2., -88.), (12., -78.)], &[(2., 8.), (-18., -8.), (-20., -32.), (-6., -52.), (16., -58.), (36., -48.)], t);
            let pas = miedzy(&pas, &[(2., 6.), (-32., -30.), (-42., -84.), (-30., -140.), (6., -172.), (50., -184.)], n);
            p.linia(&pas, 24.0, alfa(self.pas[0], 0.5));
            p.linia(&pas, 10.0, alfa(self.pas[1], 0.6));
            // Kosmyki przy zewnętrznej krawędzi.
            for (i, (dx, dy)) in [(1, (8., 9.)), (2, (10., 7.)), (3, (10., 3.)), (4, (8., -3.))] {
                for s in [0.2, 0.7] {
                    let a = lerp_p(obrys[i], obrys[i + 1], s);
                    p.linia(&[a, (a.0 + dx, a.1 + dy)], 2.4, alfa(self.kosmyki, 0.4));
                }
            }
        });
    }
    fn wzor_tulowia(&self, p: &mut Plotno, z: &Poza) {
        if self.paski {
            let grzbiet = miedzy(
                &miedzy(&[(56., 176.), (69., 152.), (92., 142.), (122., 138.)], &[(64., 200.), (69., 170.), (87., 150.), (116., 138.)], z.siad),
                &[(38., 194.), (51., 171.), (74., 161.), (106., 160.)],
                z.sen,
            );
            let grzbiet = miedzy(&grzbiet, &[(74., 190.), (79., 154.), (94., 129.), (122., 123.)], z.slupek);
            for (i, k) in [CIEMNY_PASEK, self.krem, CIEMNY_PASEK].into_iter().enumerate() {
                let d = 3.0 + i as f32 * 6.5;
                p.linia(&grzbiet.map(|(x, y)| (x + d * 0.7, y + d)), 6.0, k);
            }
        }
        p.elipsa(lerp(134.0, 122.0, z.sen) - 8.0 * z.slupek, lerp(184.0, 212.0, z.sen), 33.0, lerp(37.0, 20.0, z.sen), self.krem);
    }
    fn uszy_tyl(&self, p: &mut Plotno, z: &Poza) {
        let maj = (z.czas * 2.3).sin() * 1.5 + (z.krok * TAU * 2.0).cos() * 5.0 * z.ruch + (z.czas * 13.0).sin() * 3.0 * z.radosc;
        for (x, s) in [(-32.0, 1.0), (38.0, -1.0)] {
            p.grupa(|p| {
                p.przesun(x, -28.0);
                p.skaluj(s, 1.0, 0.0, 0.0);
                p.obroc(maj * s - 8.0 - 32.0 * z.smutek * (1.0 - 0.6 * z.sen) - 28.0 * z.zlosc, 0.0, 0.0);
                // Pędzelki dowiewają chwilę po uchu.
                let w = (z.czas * 2.3 - 0.7).sin() * 1.5 - (z.krok * TAU * 2.0 - 0.8).cos() * 3.0 * z.ruch;
                if let Some(c) = self.pedzelki {
                    p.plama(&[(-13., -26.), (-16. + w, -44.), (-9. + w * 1.4, -61.), (-5. + w, -49.), (1. + w, -54.), (3., -26.)], c);
                } else {
                    // Uszy bez pędzelków są też krótsze.
                    p.skaluj(1.0, 0.72, 0.0, 10.0);
                }
                p.plama(&[(-15., 14.), (-18., -8.), (-14., -28.), (-6., -40.), (6., -26.), (16., -6.), (16., 14.)], pion(-38.0, self.ucho, 6.0, self.futro));
                if z.tyl < 0.5 {
                    p.plama(&[(-9., 8.), (-11., -8.), (-7., -26.), (2., -17.), (9., -2.), (8., 8.)], self.srodek_ucha);
                }
            });
        }
    }
    fn wzor_glowy(&self, p: &mut Plotno, z: &Poza) {
        for (x, y) in self.oczy() {
            p.elipsa(x + z.patrz.0 * 2.0, y - 1.0, 16.5, 19.0, alfa(self.wokol_oczu, 0.6));
        }
        for x in [-9.0, 25.0] {
            p.elipsa(x, 33.0, 25.0, 19.0, self.krem);
        }
        if self.paski {
            for s in [-1.0, 1.0] {
                for (l, w, k) in [
                    ([(10., -2.), (24., -13.), (44., -13.), (64., -4.)], 7.0, self.krem),
                    ([(39., 5.), (46., 2.5), (54., 3.), (66., 8.)], 7.5, CIEMNY_PASEK),
                    ([(14., 22.), (28., 21.), (46., 13.), (64., 20.)], 6.0, self.krem),
                ] {
                    p.linia(&l.map(|(x, y): P| (8.0 + s * x, y)), w, k);
                }
            }
            p.plama(&[(8., -62.), (14.5, -42.), (8., -18.), (1.5, -42.)], CIEMNY_PASEK);
        }
    }
    fn pyszczek(&self, p: &mut Plotno, z: &Poza) {
        usmiech(p, 8.0, 20.0, z);
        // Dwa siekacze.
        if z.smutek.max(z.zlosc) < 0.5 || z.pysk > 0.2 {
            p.linia(&[(5.2, 27.0), (5.2, 29.7), (10.8, 29.7), (10.8, 27.0)], 6.4, 0xC99A7C);
            for x in [5.4, 10.6] {
                p.linia(&[(x, 26.5), (x, 29.5)], 4.6, 0xFFFFFF);
            }
            p.linia(&[(8.0, 25.5), (8.0, 31.0)], 0.8, alfa(CIEMNY, 0.35));
            p.linia(&[(2.5, 25.0), (8.0, 21.0), (13.5, 25.0)], 2.8, CIEMNY);
        }
        p.plama(&[(1.5, 13.5), (8., 11.5), (14.5, 13.5), (12.5, 18.5), (8., 21.5), (3.5, 18.5)], CIEMNY);
        p.elipsa(5.8, 14.4, 2.4, 1.4, alfa(0xFFFFFF, 0.75));
    }

    fn je_popcorn(&self) -> Je {
        Je::Lapka
    }
    fn tyl_tulowia(&self, p: &mut Plotno, _z: &Poza) {
        if self.paski {
            for (d, k) in [(-20.0, CIEMNY_PASEK), (-10.0, self.krem), (0.0, CIEMNY_PASEK), (10.0, self.krem), (20.0, CIEMNY_PASEK)] {
                p.linia(&[(110.0 + d * 0.6, 114.0), (110.0 + d, 148.0), (110.0 + d * 1.1, 180.0), (110.0 + d * 0.6, 203.0)], 6.5, k);
            }
        }
    }
    fn tyl_glowy(&self, p: &mut Plotno, _z: &Poza) {
        if self.paski {
            p.plama(&[(0., -62.), (7., -38.), (5., 0.), (0., 30.), (-5., 0.), (-7., -38.)], CIEMNY_PASEK);
            for s in [-1.0, 1.0] {
                p.linia(&[(s * 60.0, -8.0), (s * 38.0, -13.0)], 7.0, self.krem);
                p.linia(&[(s * 60.0, 5.0), (s * 42.0, 1.0)], 7.0, CIEMNY_PASEK);
                p.linia(&[(s * 60.0, 17.0), (s * 40.0, 14.0)], 6.0, self.krem);
            }
        }
    }
    /// Przeskakuje z boku na bok, a kita leci w drugą stronę; potem staje i ogryza niewidzialny orzech dwa razy szybciej niż muzyka.
    fn ruch_tanca(&self, b: f32, z: &mut Poza) -> Option<Uklad> {
        let (bok, szybko, t) = (na_boki(b), bum(b * 2.0), b.rem_euclid(8.0));
        let gryzie = gladko(t, 3.5, 4.0) * (1.0 - gladko(t, 7.5, 8.0));
        let skacze = 1.0 - gryzie;
        z.slupek = gryzie;
        z.lapki = (0.12 + 0.2 * szybko, 0.12 + 0.2 * szybko);
        (z.ruch, z.krok) = (0.5 * skacze, (b * 0.5).rem_euclid(1.0).max(0.001));
        (z.radosc, z.pysk) = (skacze, 0.6 * szybko * gryzie);
        z.patrz = (0.0, 0.4 * gryzie);
        z.glowa = (0.0, 2.0 * bum(b) * skacze + 8.0 * szybko * gryzie, -5.0 * bok * skacze + 13.0 * na_boki(b * 0.5) * gryzie);
        z.merda = -13.0 * bok * skacze - 22.0 * na_boki(b * 0.5) * gryzie;
        Some(Uklad {
            dx: lerp(11.0 * bok, 12.0 * na_boki(b * 0.5), gryzie),
            lot: 11.0 * (1.0 - bum(b)) * skacze,
            obrot: lerp(3.5 * bok, 9.0 * na_boki(b * 0.5), gryzie),
            sx: 1.0 + 0.05 * szybko * gryzie,
            sy: 1.0 - lerp(0.05 * bum(b), 0.08 * szybko, gryzie),
        })
    }

    fn odruch(&self) -> (&'static str, f32) {
        ("Alarm z kitą nad głową", 2.8)
    }
    fn ruch_odruchu(&self, k: f32, z: &mut Poza) -> Uklad {
        let strach = ((k / 0.1).min(1.0) * TAU / 2.0).sin();
        let d = drgniecie(k);
        z.slupek = (k < 0.86) as u8 as f32;
        // Zastyga z łapkami przy piersi; przy drgnięciach kity rusza tylko głową.
        z.lapki = (0.12 + 0.14 * d, 0.12 + 0.14 * d);
        z.patrz = if k < 0.36 { (0.0, -0.3) } else if k < 0.54 { (-0.9, 0.0) } else if k < 0.7 { (0.9, 0.0) } else { (0.2, 0.0) };
        z.pysk = 0.7 * d;
        Uklad { lot: 16.0 * strach + 2.0 * d, sx: 1.0 - 0.03 * strach, sy: 1.0 + 0.06 * strach - 0.025 * d, ..Default::default() }
    }
    fn sztuczka(&self) -> (&'static str, f32) {
        ("Zakopuje orzech", 3.4)
    }
    fn calosc(&self, p: &mut Plotno, z: &Poza) -> bool {
        let t = z.trik;
        if t <= 0.0 {
            return false;
        }
        const DOLEK: P = (172.0, 210.0);
        const ZIEMISTY: u32 = 0x9A6547;
        let mniej = gladko(t, 0.0, 0.1) - gladko(t, 0.92, 1.0);
        let kopie = gladko(t, 0.12, 0.17) - gladko(t, 0.42, 0.46);
        let klepanie = gladko(t, 0.57, 0.6) - gladko(t, 0.78, 0.81);
        // Trzy klepnięcia: przednie łapki idą w górę i opadają na kopczyk.
        let faza = ((t - 0.57) / 0.07).max(0.0);
        let w_gorze = (faza * TAU / 2.0).sin().abs() * klepanie;
        let koniec = 1.0 - gladko(t, 0.93, 1.0);
        let kopczyk = (gladko(t, 0.14, 0.4) * 0.75 + gladko(t, 0.5, 0.58) * 0.25) * koniec;
        let u = Uklad { dx: -14.0 * mniej + 11.0 * klepanie, obrot: 9.0 * kopie + (t * 95.0).sin() * 2.0 * kopie - 13.0 * w_gorze, sx: 1.0 - 0.16 * mniej, sy: 1.0 - 0.16 * mniej, ..Default::default() };

        // Grudki ziemi lecą spod łapek; kopczyk jest za łapkami.
        for i in 0..10 {
            let f = (t * 9.0 + i as f32 * 0.618).fract();
            let sila = (gladko(t, 0.14, 0.2) - gladko(t, 0.4, 0.45)) * (1.0 - f * 0.6);
            if sila > 0.05 {
                let v = 24.0 + (i * 29 % 31) as f32;
                let x = DOLEK.0 - 4.0 + if i % 3 == 0 { -v * 1.5 } else { v * 0.9 } * f;
                p.elipsa(x.min(228.0), DOLEK.1 - 6.0 - v * 5.0 * f * (1.0 - f), 5.0 * sila, 4.4 * sila, if i % 2 == 0 { ZIEMISTY } else { ciemniej(ZIEMISTY, 0.25) });
            }
        }
        let zasypany = gladko(t, 0.5, 0.58);
        let plask = 1.0 - 0.22 * klepanie * (1.0 - w_gorze);
        if kopczyk > 0.03 {
            p.grupa(|p| {
            p.przesun(DOLEK.0, DOLEK.1 + 3.0);
            p.skaluj(kopczyk, kopczyk * plask, 0.0, 0.0);
            p.plama(&[(-34., 0.), (-22., -11. - 6.0 * zasypany), (-4., -8. - 14.0 * zasypany), (16., -14. - 5.0 * zasypany), (34., 0.), (0., 4.)], pion(-22.0, jasniej(ZIEMISTY, 0.15), 3.0, ciemniej(ZIEMISTY, 0.15)));
            for (x, y) in [(-16., -5.), (4., -9.), (18., -5.)] {
                p.elipsa(x, y, 2.6, 1.9, alfa(ciemniej(ZIEMISTY, 0.5), 0.5));
            }
        });
        }
        // Kiełek wyrasta z zakopanego orzecha.
        let k = gladko(t, 0.8, 0.88) * koniec;
        if k > 0.02 {
            let (x, y) = (DOLEK.0 + 2.0, DOLEK.1 - 17.0);
            p.linia(&[(x, y + 4.0), (x + 1.0, y - 12.0 * k)], 3.4, 0x6BA352);
            listek(p, (x + 1.0, y - 11.0 * k), -52.0, 17.0 * k, 0x86C163);
            listek(p, (x + 1.0, y - 11.0 * k), 52.0, 17.0 * k, 0x79B457);
        }
        // Orzech spada z pyszczka do dołka.
        let lot = ((t - 0.43) / 0.07).clamp(0.0, 1.0);
        let z0 = Poza { trik: 0.0, ruch: 1.1 * kopie, krok: (t * 21.0).fract(), siad: z.siad * (1.0 - mniej), sen: z.sen * (1.0 - mniej), radosc: z.radosc.max(gladko(t, 0.8, 0.84) * koniec), pysk: 0.3 * klepanie, ..*z };
        let pysk = u.punkt(miejsce_pyska(self, &z0));
        let orzech = |p: &mut Plotno| {
            let s = gladko(t, 0.02, 0.1) * 0.85;
            zoladz(p, lerp_p((pysk.0 + 1.0, pysk.1 + 15.0), (DOLEK.0, DOLEK.1 - 11.0), lot * lot), s * (1.0 - 0.3 * lot), 20.0 + 320.0 * lot);
        };
        if lot > 0.5 && lot < 1.0 {
            orzech(p);
        }
        p.grupa(|p| {
            u.zastosuj(p);
            rysuj(p, self, &z0);
        });
        if lot <= 0.5 {
            orzech(p);
        }
        true
    }

    fn domek(&self) -> &'static str {
        "dziupla"
    }
    fn w_domku(&self) -> P {
        (-8.0, -7.0)
    }
    fn domek_tyl(&self, p: &mut Plotno, _czas: f32) {
        p.plama(&[(46., 206.), (44., 130.), (66., 84.), (110., 70.), (154., 84.), (176., 130.), (174., 206.), (110., 212.)], pion(76.0, 0x7D5140, 206.0, 0xA97955));
        p.elipsa(110.0, 203.0, 58.0, 11.0, 0xE3B56A);
        for (x0, x1, y) in [(70., 96., 200.), (90., 124., 205.), (122., 152., 199.)] {
            p.linia(&[(x0, y), ((x0 + x1) / 2.0, y - 3.0), (x1, y)], 2.4, 0xF6D793);
        }
    }
    fn domek_przod(&self, p: &mut Plotno, czas: f32) {
        const KORA: u32 = 0xA06C4C;
        let pien = plama(&[(40., 40.), (38., 90.), (34., 150.), (24., 196.), (8., 216.), (60., 217.), (110., 220.), (160., 217.), (212., 216.), (196., 196.), (186., 150.), (182., 90.), (180., 40.), (110., 30.)]);
        let otwor = plama(&[(52., 188.), (49., 136.), (68., 91.), (110., 74.), (152., 91.), (171., 136.), (168., 188.), (144., 205.), (110., 208.), (76., 205.)]);
        p.z_otworem(&pien, &otwor, pion(20.0, jasniej(KORA, 0.1), 216.0, ciemniej(KORA, 0.1)));
        for l in [&[(46., 60.), (43., 110.), (42., 160.), (34., 200.)][..], &[(176., 62.), (178., 112.), (178., 160.), (188., 200.)], &[(66., 214.), (72., 209.)], &[(150., 214.), (146., 209.)]] {
            p.linia(l, 3.0, alfa(ciemniej(KORA, 0.55), 0.4));
        }
        p.obrysuj(&otwor, 9.0, ciemniej(KORA, 0.22));
        p.obrysuj(&otwor, 4.5, jasniej(KORA, 0.4));
        // Korona drzewa.
        let w = (czas * 1.1).sin() * 1.5;
        for (x, y, r, k) in [(30., 44., 24., 0x5E9A4F), (190., 44., 24., 0x5E9A4F), (62., 32., 27., 0x6FAE58), (158., 32., 27., 0x6FAE58), (110., 34., 32., 0x84C168)] {
            p.elipsa(x + w, y, r, r * 0.92, k);
        }
        for (x, y) in [(52., 24.), (104., 18.), (160., 24.)] {
            p.linia(&[(x - 12.0 + w, y + 5.0), (x + w, y - 2.0), (x + 12.0 + w, y + 2.0)], 4.0, alfa(0xD9F0B5, 0.6));
        }
        for (x, k) in [(134., 14.), (86., -8.)] {
            zoladz(p, (x + w, 62.0), 0.62, k + w * 3.0);
        }
    }
}

/// Żołądź z czapeczką; `s` = skala, wysokość około 30.
fn zoladz(p: &mut Plotno, (x, y): P, s: f32, kat: f32) {
    if s < 0.05 {
        return;
    }
    p.grupa(|p| {
        p.przesun(x, y);
        p.skaluj(s, s, 0.0, 0.0);
        p.obroc(kat, 0.0, 0.0);
        p.plama(&[(-11., -5.), (-10., 6.), (-4., 14.), (0., 17.), (4., 14.), (10., 6.), (11., -5.)], pion(-4.0, 0xF0B45C, 16.0, 0xC97F38));
        p.linia(&[(-5., 0.), (-4., 7.)], 3.0, alfa(0xFFFFFF, 0.5));
        p.linia(&[(0., -14.), (2., -20.)], 4.0, 0x6B4132);
        p.plama(&[(-14., -5.), (-10., -13.), (0., -16.), (10., -13.), (14., -5.), (0., -2.)], 0x86553C);
        p.linia(&[(-8., -9.), (0., -11.), (8., -9.)], 2.0, alfa(0xFFFFFF, 0.25));
    });
}

/// Odmiany do wyboru w oknie; pierwsza jest domyślna.
pub const ODMIANY: &[super::Odmiana] = &[("Ruda", &RUDA), ("Szara", &SZARA), ("Czarna", &CZARNA), ("Pręgowiec", &PREGOWIEC), ("Biała", &BIALA)];

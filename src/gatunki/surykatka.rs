use super::{
    kangur::zwezany,
    panda::{gladko, jasne_powieki, obwodka_oczu},
};
use crate::{plotno::*, szkielet::*, tyl::Je};
use std::f32::consts::{PI, TAU};

const PIASEK: u32 = 0xE8B86C;

pub struct Zwierzak {
    futro: u32,
    /// Policzki, pyszczek i brzuch.
    jasne: u32,
    /// Plamy wokół oczu, uszy i koniec ogona.
    ciemne: u32,
    pasy: u32,
}
const PIASKOWA: Zwierzak = Zwierzak { futro: 0xE2BD88, jasne: 0xFFF4E0, ciemne: 0x5C4138, pasy: 0x9C7048 };
const RUDA: Zwierzak = Zwierzak { futro: 0xDE8D50, jasne: 0xFFEAD2, ciemne: 0x5A352F, pasy: 0x9E5230 };
const CIEMNA: Zwierzak = Zwierzak { futro: 0x957762, jasne: 0xE8D4BE, ciemne: 0x43302F, pasy: 0x56403A };

impl Postac for Zwierzak {
    fn futro(&self) -> u32 {
        self.futro
    }
    fn ogon(&self, p: &mut Plotno, z: &Poza) {
        let m = rytm(z.czas, 2.0, 12.0, z.radosc, 0.0) * lerp(4.0, 10.0, z.radosc) * (1.0 - z.sen * 0.85) * (1.0 - 0.7 * z.slupek) + ((z.krok - 0.2) * TAU).sin() * 7.0 * z.ruch;
        p.obroc(m - 16.0 * z.zlosc, 0.0, 0.0);
        // Cienki; w słupku leży na ziemi jak trzecia noga.
        let stoi = [(8., 6.), (-12., 2.), (-29., -10.), (-39., -30.), (-36., -52.)];
        let lezy = [(8., 2.), (-14., 9.), (-30., 12.), (-45., 11.), (-58., 3.)];
        let spi = [(10., 12.), (-10., 15.), (-26., 12.), (-37., 0.), (-32., -16.)];
        let os = miedzy(&miedzy(&stoi, &lezy, z.slupek.max(z.smutek * 0.8)), &spi, z.sen);
        let ogon = zwezany(&os, [9.0, 7.5, 6.5, 5.8, 4.8]);
        p.wypelnij(&ogon, ciemniej(self.futro, 0.06));
        let (kx, ky) = kierunek(os[3], os[4]);
        p.przytnij(&ogon, |p| p.linia(&[lerp_p(os[3], os[4], 0.5), (os[4].0 + kx * 9.0, os[4].1 + ky * 9.0)], 18.0, self.ciemne));
    }
    fn wzor_tulowia(&self, p: &mut Plotno, z: &Poza) {
        let b = lerp_p(lerp_p(lerp_p((128., 194.), (124., 190.), z.siad), (128., 212.), z.sen), (118., 176.), z.slupek);
        p.elipsa(b.0, b.1, lerp(34.0, 23.0, z.slupek), lerp(24.0, 40.0, z.slupek), self.jasne);
        // Prążki w poprzek grzbietu, od zadu do łopatek.
        let grzbiet = miedzy(
            &miedzy(&miedzy(&[(62., 178.), (70., 151.), (94., 140.), (124., 138.)], &[(69., 196.), (72., 166.), (90., 147.), (112., 138.)], z.siad), &[(44., 194.), (52., 171.), (76., 160.), (108., 161.)], z.sen),
            &[(83., 200.), (81., 170.), (86., 146.), (100., 127.)],
            z.slupek,
        );
        for i in 0..8 {
            let t = 0.35 + i as f32 * 0.33;
            let (j, f) = (t as usize, t.fract());
            let (x, y) = lerp_p(grzbiet[j], grzbiet[j + 1], f);
            let (kx, ky) = kierunek(grzbiet[j], grzbiet[j + 1]);
            let dl = 17.0 + (i % 2) as f32 * 4.0;
            p.linia(&[(x + ky * 5.0, y - kx * 5.0), (x - ky * dl * 0.6 - kx * 1.5, y + kx * dl * 0.6 - ky * 1.5), (x - ky * dl - kx * 5.0, y + kx * dl - ky * 5.0)], 4.6, alfa(self.pasy, 0.75));
        }
    }
    /// Patrzy całą głową, najmocniej na warcie.
    fn uklad_glowy(&self, z: &Poza) -> Uklad {
        let w = z.patrz.0 * z.slupek;
        Uklad { dx: 7.0 * w, lot: 3.0 * z.slupek, obrot: 3.0 * w, sx: 0.94 - 0.05 * w.abs(), sy: 0.96 }
    }
    fn uszy_tyl(&self, p: &mut Plotno, z: &Poza) {
        let maj = (z.czas * 2.1).sin() * 2.0 + (z.krok * TAU * 2.0).cos() * 5.0 * z.ruch + (z.czas * 12.0).sin() * 4.0 * z.radosc;
        for s in [-1.0, 1.0] {
            // Małe półksiężyce nisko po bokach głowy.
            p.grupa(|p| {
                p.przesun(s * 47.0, -14.0);
                p.skaluj(s, 1.0, 0.0, 0.0);
                p.obroc(maj + 26.0 * z.smutek + 10.0 * z.sen - 22.0 * z.zlosc, 0.0, 0.0);
                p.plama(&[(-10., -13.), (4., -16.), (13., -8.), (14., 5.), (6., 14.), (-10., 13.)], pion(-16.0, jasniej(self.ciemne, 0.12), 14.0, self.ciemne));
                if z.tyl < 0.5 {
                    p.plama(&[(-6., -6.), (3., -9.), (8., -3.), (8., 4.), (3., 8.), (-6., 7.)], miks(self.ciemne, self.futro, 0.4));
                }
            });
        }
    }
    fn wzor_glowy(&self, p: &mut Plotno, z: &Poza) {
        // Jasna twarz, na niej skośne ciemne plamy i ciemniejszy czubek pyszczka.
        p.plama(&[(8., -15.), (22., -22.), (42., -20.), (58., -4.), (62., 22.), (44., 48.), (8., 54.), (-28., 48.), (-52., 22.), (-46., -4.), (-26., -20.), (-6., -22.)], self.jasne);
        p.plama(&[(8., -58.), (20., -36.), (15., -14.), (8., 0.), (1., -14.), (-4., -36.)], self.futro);
        for ((x, y), s) in self.oczy().into_iter().zip([-1.0, 1.0]) {
            p.plama(&[(x - s * 15.0, y + 8.0), (x - s * 12.0, y - 9.0), (x + s * 2.0, y - 18.5), (x + s * 16.0, y - 13.0), (x + s * 21.0, y + 5.0), (x + s * 13.0, y + 18.0), (x - s * 4.0, y + 19.0)], self.ciemne);
        }
        obwodka_oczu(p, self.oczy(), z);
    }
    fn pyszczek(&self, p: &mut Plotno, z: &Poza) {
        jasne_powieki(p, self.oczy(), z);
        // Spiczasty ryjek: węższy i ciemniejszy ku noskowi.
        p.plama(&[(8., 6.), (15., 13.), (23., 25.), (20., 36.), (8., 40.), (-4., 36.), (-7., 25.), (1., 13.)], jasniej(self.jasne, 0.35));
        p.plama(&[(8., 3.), (13., 10.), (17., 19.), (8., 23.), (-1., 19.), (3., 10.)], miks(self.ciemne, self.jasne, 0.35));
        usmiech(p, 8.0, 23.0, z);
        let n = (z.czas * 9.0).sin() * (z.czas * 0.7).sin().max(0.0) * (1.0 - z.sen);
        p.plama(&[(1.5, 14.5 + n * 0.6), (8., 12.0 + n * 0.6), (14.5, 14.5 + n * 0.6), (12.5, 20.), (8., 23.), (3.5, 20.)], CIEMNY);
        p.elipsa(5.8, 15.0 + n * 0.6, 2.4, 1.4, alfa(0xFFFFFF, 0.75));
    }

    fn sztuczka(&self) -> (&'static str, f32) {
        ("Kopie norkę", 4.4)
    }
    fn calosc(&self, p: &mut Plotno, z: &Poza) -> bool {
        let t = z.trik;
        // Siada jak na czatach: prosto, na zadku.
        let prosto = 0.72 * z.siad * (1.0 - z.sen);
        if t <= 0.0 {
            if z.slupek < prosto {
                rysuj(p, self, &Poza { slupek: prosto, ..*z });
                return true;
            }
            return false;
        }
        // Usypuje kopczyk, wskakuje do środka, ostrożnie wygląda, cieszy się i wyskakuje.
        const NORA: P = (171.0, 212.0);
        let kopie = gladko(t, 0.04, 0.09) - gladko(t, 0.31, 0.35);
        let kopczyk = gladko(t, 0.07, 0.33) - gladko(t, 0.92, 1.0);
        let (wskok, wyskok) = (((t - 0.35) / 0.13).clamp(0.0, 1.0), ((t - 0.83) / 0.13).clamp(0.0, 1.0));
        let radosc = gladko(t, 0.71, 0.74) - gladko(t, 0.95, 1.0);
        let z0 = Poza {
            trik: 0.0,
            siad: z.siad * (1.0 - gladko(t, 0.0, 0.05)),
            krok: (t * 28.0).fract(),
            ruch: 0.8 * kopie,
            radosc: z.radosc.max(radosc),
            patrz: lerp_p(z.patrz, (0.8, 1.0), kopie),
            ..*z
        };
        // Piach leci do tyłu, za surykatką.
        for i in 0..14 {
            let f = (t * 11.0 + i as f32 * 0.381).fract();
            let r = (3.0 + (i % 4) as f32) * kopie * (1.0 - f * 0.6);
            let x = 140.0 - f * (84.0 + (i * 17 % 36) as f32);
            p.elipsa(x, 200.0 - (f * PI).sin() * (46.0 + (i * 23 % 48) as f32), r, r, if i % 2 == 0 { PIASEK } else { ciemniej(PIASEK, 0.18) });
        }
        let nora = |p: &mut Plotno, przod: bool| {
            p.grupa(|p| {
                p.przesun(NORA.0, NORA.1);
                p.skaluj(0.4 + 0.6 * kopczyk, kopczyk, 0.0, 0.0);
                if przod {
                    p.plama(&[(-41., -42.), (-22., -36.), (0., -34.5), (22., -36.), (41., -42.), (47., -26.), (60., -3.), (52., 3.), (0., 5.), (-52., 3.), (-60., -3.), (-47., -26.)], pion(-42.0, jasniej(PIASEK, 0.28), 4.0, ciemniej(PIASEK, 0.1)));
                    for l in [[(-34., -18.), (-26., -15.), (-17., -17.)], [(8., -24.), (17., -21.), (26., -23.)], [(22., -8.), (32., -6.), (41., -8.)]] {
                        p.linia(&l, 3.0, alfa(ciemniej(PIASEK, 0.45), 0.3));
                    }
                } else {
                    p.elipsa(0.0, -41.0, 42.0, 8.5, ciemniej(PIASEK, 0.2));
                    p.elipsa(0.0, -40.0, 36.0, 6.5, 0x4A3030);
                }
            });
        };
        nora(p, false);
        let srodek = |p: &mut Plotno, lot: f32, w: f32| {
            // W locie do nory maleje, żeby schować się za kopczykiem.
            let s = lerp(1.0, 0.18, w);
            p.grupa(|p| {
                p.przesun(lerp(-14.0 * gladko(t, 0.0, 0.08) * (1.0 - wyskok), NORA.0 - 118.0, w), -lot);
                p.skaluj(s, s, 118.0, ZIEMIA);
                p.obroc(9.0 * kopie, OS, ZIEMIA);
                rysuj(p, self, &z0);
            });
        };
        if wskok < 1.0 {
            srodek(p, 62.0 * (wskok * PI).sin(), wskok);
        } else if wyskok > 0.0 {
            srodek(p, 62.0 * (wyskok * PI).sin(), 1.0 - wyskok);
        } else if t > 0.535 {
            // Z nory widać samą głowę: najpierw po oczy, potem całą.
            let (oczy, cala) = (gladko(t, 0.53, 0.58), gladko(t, 0.7, 0.74) - gladko(t, 0.79, 0.83));
            let chowa = gladko(t, 0.8, 0.83);
            let s = lerp(0.3, 0.8, oczy * (1.0 - chowa));
            let g = Poza {
                slupek: 1.0,
                siad: 0.0,
                patrz: (-((t - 0.59) / 0.11 * TAU).sin() * (gladko(t, 0.58, 0.6) - gladko(t, 0.7, 0.71)), -0.2),
                ..z0
            };
            p.grupa(|p| {
                p.przesun(NORA.0, 198.0 - 44.0 * oczy - 26.0 * cala + 44.0 * chowa);
                p.skaluj(s, s, 0.0, 0.0);
                let c = srodek_glowy(self, &g);
                p.przesun(-c.0, -c.1);
                glowa_na_miejscu(p, self, &g);
                if !z.stroj.czapka {
                    for (x, y, r) in [(-14., -45., 9.), (15., -46., 8.), (0., -49., 12.)] {
                        let r = r * (1.0 - gladko(t, 0.7, 0.76));
                        p.elipsa(c.0 + x + g.patrz.0 * 7.0, c.1 + y, r, r * 0.7, PIASEK);
                    }
                }
            });
        }
        nora(p, true);
        // Łapki oparte na krawędzi.
        let l = gladko(t, 0.71, 0.75) - gladko(t, 0.79, 0.82);
        if l > 0.05 {
            for (x, dalsza) in [(27.0, true), (-30.0, false)] {
                let b = (NORA.0 + x, 176.0 + 16.0 * (1.0 - l) - (t * 90.0 + x).sin().max(0.0) * 4.0 * l);
                p.grupa(|p| {
                    p.skaluj(0.85 * l, 0.85 * l, b.0, b.1);
                    lapka(p, self, ((b.0, b.1 - 5.0), b), dalsza, None, z.stroj.rekawiczki.then_some(But::Rekawiczka));
                });
            }
        }
        // Obłoczki piachu zasłaniają zniknięcie i wyjście.
        for s in [0.45, 0.82] {
            let w = (t - s) / 0.1;
            if (0.0..1.0).contains(&w) {
                for i in 0..9 {
                    let a = -PI + (i as f32 + 0.5) / 9.0 * PI;
                    let r = (13.0 - (i % 3) as f32 * 2.5) * (1.0 - w);
                    p.elipsa(NORA.0 + a.cos() * (22.0 + 24.0 * w), NORA.1 - 42.0 + a.sin() * 36.0 * w.sqrt(), r, r, if i % 2 == 0 { jasniej(PIASEK, 0.3) } else { PIASEK });
                }
            }
        }
        true
    }

    fn odruch(&self) -> (&'static str, f32) {
        ("Staje na baczność", 3.2)
    }
    fn ruch_odruchu(&self, k: f32, z: &mut Poza) -> Uklad {
        // Zryw w górę, spojrzenie w lewo, w prawo, a na koniec salut.
        let stoi = gladko(k, 0.02, 0.1) - gladko(k, 0.93, 1.0);
        let wzrok = gladko(k, 0.32, 0.38) * 2.0 - 1.0;
        let salut = gladko(k, 0.66, 0.72) - gladko(k, 0.88, 0.93);
        z.slupek = 1.0;
        z.lapki = (0.92 * salut, 0.0);
        z.patrz = (wzrok * (gladko(k, 0.1, 0.16) - gladko(k, 0.58, 0.64)), -0.3 * stoi);
        z.radosc = gladko(k, 0.7, 0.74) - gladko(k, 0.92, 0.98);
        // Sprężyście wyciąga się na palcach.
        let sprezyna = 0.07 * stoi + 0.06 * ((k - 0.04) * 45.0).sin() * (-(k - 0.04).max(0.0) * 16.0).exp() * stoi;
        Uklad { sx: 1.0 - sprezyna * 0.6, sy: 1.0 + sprezyna, ..Default::default() }
    }

    fn je_popcorn(&self) -> Je {
        Je::Lapka
    }
    fn tyl_tulowia(&self, p: &mut Plotno, _z: &Poza) {
        // Prążki w poprzek pleców, na przemian krótsze i dłuższe.
        for i in 0..8 {
            let (y, w) = (143.0 + 8.4 * i as f32, 22.0 + 2.2 * i as f32 - 7.0 * (i % 2) as f32);
            p.linia(&[(110.0 - w, y + 4.0), (110.0 - w * 0.5, y + 0.6), (110.0, y), (110.0 + w * 0.5, y + 0.6), (110.0 + w, y + 4.0)], 4.4, alfa(self.pasy, 0.75));
        }
    }
    fn tyl_glowy(&self, p: &mut Plotno, _z: &Poza) {
        p.plama(&[(0., -54.), (26., -44.), (22., -14.), (13., 14.), (0., 34.), (-13., 14.), (-22., -14.), (-26., -44.)], alfa(self.pasy, 0.28));
    }
    /// Najpierw warta: na palcach, spojrzenie w prawo i w lewo; potem wyskakuje jak z norki, raz tu, raz tam.
    fn ruch_tanca(&self, b: f32, z: &mut Poza) -> Option<Uklad> {
        let (bum, bok, t) = (bum(b), na_boki(b), b.rem_euclid(8.0));
        let norka = gladko(t, 3.6, 4.0) - gladko(t, 7.6, 8.0);
        z.slupek = 1.0;
        z.lapki = (0.75 * bum * norka, 0.75 * bum * norka);
        z.patrz = (bok * (1.0 - 0.6 * norka), -0.3 * (1.0 - norka));
        (z.radosc, z.pysk) = (norka, 0.7 * bum * norka);
        z.glowa = (0.0, lerp(3.0 * bum, 9.0 * (1.0 - bum), norka), lerp(4.0, 6.0, norka) * bok);
        z.merda = 8.0 * bok;
        // Wysoka w chwili uderzenia, a przesuwa się skulona.
        let wys = lerp(1.05 - 0.04 * bum, 0.84 + 0.22 * bum, norka);
        Some(Uklad { dx: 14.0 * bok * norka, sy: wys, sx: 1.0 + 0.5 * (1.0 - wys), ..Default::default() })
    }

    fn domek(&self) -> &'static str {
        "nora ze strażnicą"
    }
    fn w_domku(&self) -> P {
        (-7.0, -6.0)
    }
    fn domek_tyl(&self, p: &mut Plotno, _czas: f32) {
        p.plama(&[(48., 212.), (46., 156.), (62., 108.), (110., 86.), (158., 108.), (174., 156.), (172., 212.)], pion(88.0, 0x5A3A34, 210.0, 0x99653F));
        for (x, y, r) in [(66., 140., 4.), (84., 112., 3.), (140., 116., 4.), (156., 150., 3.)] {
            p.elipsa(x, y, r, r * 0.7, alfa(0xE8B86C, 0.3));
        }
        p.elipsa(110.0, 207.0, 62.0, 11.0, jasniej(PIASEK, 0.2));
    }
    fn domek_przod(&self, p: &mut Plotno, czas: f32) {
        const DREWNO: u32 = 0xA06A48;
        // Strażnica: słupki, podest i daszek z trawy, na nim chorągiewka.
        let w = (czas * 3.0).sin() * 2.5;
        p.linia(&[(138., 22.), (138., 8.)], 3.0, DREWNO);
        p.plama(&[(139., 7.), (150., 8.0 + w * 0.4), (162., 11.0 + w), (150., 14.0 + w * 0.4), (139., 16.)], 0xE4524F);
        for x in [80.0, 140.0] {
            p.linia(&[(x, 26.0), (x, 84.0)], 6.5, ciemniej(DREWNO, 0.1));
        }
        p.wypelnij(&plama(&[(66., 34.), (84., 20.), (110., 14.), (136., 20.), (154., 34.), (110., 38.)]), pion(14.0, 0xE9CB72, 38.0, 0xC79A45));
        for i in 0..12 {
            let x = 70.0 + i as f32 * 7.3;
            p.linia(&[(x, 32.0), (x + (i as f32 * 1.7).sin() * 2.0, 39.0 + (i % 3) as f32 * 1.6)], 4.4, [0xD9B255, 0xEDD283, 0xC79A45][i % 3]);
        }
        p.linia(&[(72., 60.), (148., 60.)], 5.0, jasniej(DREWNO, 0.15));
        for x in [88.0, 101.0, 119.0, 132.0] {
            p.linia(&[(x, 60.0), (x, 74.0)], 4.0, DREWNO);
        }
        p.linia(&[(66., 77.), (154., 77.)], 8.0, jasniej(DREWNO, 0.22));
        // Kopiec z warstwami piachu i wejściem.
        let kopiec = plama(&[(8., 212.), (18., 164.), (44., 110.), (76., 82.), (110., 76.), (144., 82.), (176., 110.), (202., 164.), (212., 212.), (110., 218.)]);
        let wejscie = plama(&[(54., 214.), (52., 156.), (66., 114.), (110., 94.), (154., 114.), (168., 156.), (166., 214.), (110., 214.)]);
        p.z_otworem(&kopiec, &wejscie, pion(76.0, jasniej(PIASEK, 0.28), 216.0, ciemniej(PIASEK, 0.12)));
        p.linia(&[(52., 178.), (53., 154.), (67., 115.), (110., 95.), (153., 115.), (167., 154.), (168., 178.)], 7.0, ciemniej(PIASEK, 0.26));
        p.linia(&[(49., 172.), (50., 153.), (64., 112.), (110., 91.), (156., 112.)], 2.6, alfa(0xFFFFFF, 0.35));
        for l in [[(24., 158.), (31., 160.), (39., 157.)], [(42., 122.), (50., 124.), (56., 121.)], [(182., 134.), (174., 136.), (168., 133.)], [(16., 196.), (28., 199.), (40., 195.)], [(203., 194.), (192., 197.), (182., 193.)]] {
            p.linia(&l, 3.2, alfa(ciemniej(PIASEK, 0.45), 0.35));
        }
        // Drabinka na podest i boczne wyjście z tunelu.
        p.linia(&[(34., 134.), (68., 74.)], 4.2, DREWNO);
        p.linia(&[(48., 142.), (82., 80.)], 4.2, DREWNO);
        for i in 0..5 {
            let q = lerp_p((36., 132.), (68., 76.), i as f32 / 4.6 + 0.06);
            p.linia(&[q, (q.0 + 13.0, q.1 + 7.0)], 3.6, jasniej(DREWNO, 0.2));
        }
        p.elipsa(190.0, 168.0, 9.5, 11.5, ciemniej(PIASEK, 0.26));
        p.elipsa(190.0, 170.0, 7.0, 9.0, 0x5A3A34);
        // Kamienie i sucha trawa.
        for (x, y, rx, ry, k) in [(196., 208., 17., 10., 0xC9A58A), (214., 212., 10., 6., 0xB38E78), (22., 210., 13., 8., 0xC9A58A)] {
            p.elipsa(x, y, rx, ry, ciemniej(k, 0.18));
            p.elipsa(x - 1.0, y - 1.4, rx * 0.93, ry * 0.86, k);
        }
        for (x, y) in [(38., 214.), (180., 215.)] {
            for (i, k) in [-34.0, -14.0, 6.0, 26.0].into_iter().enumerate() {
                super::lis::listek(p, (x, y), k + (czas * 1.4).sin() * 3.0, 19.0 + (i % 2) as f32 * 6.0, [0xB9A24C, 0xD3BE68][i % 2]);
            }
        }
    }
}

/// Odmiany do wyboru w oknie; pierwsza jest domyślna.
pub const ODMIANY: &[super::Odmiana] = &[("Piaskowa", &PIASKOWA), ("Ruda", &RUDA), ("Ciemna", &CIEMNA)];

use super::{lis::listek, panda::gladko, pandka::{druga_czesc, kosmyki, na_stopach}};
use crate::{plotno::*, ptak::gorka, szkielet::*};
use std::f32::consts::{PI, TAU};

const NOS: u32 = 0x40353F;

pub struct Zwierzak {
    futro: u32,
    /// Łapki i dół uszu.
    lapki: u32,
    ucho: u32,
    klaczki: u32,
    puch: u32,
    /// Długość futra: o ile dalej od ucha odstają kłaczki; powyżej zera są też na policzkach.
    kudly: f32,
}
const SZARY: Zwierzak = Zwierzak { futro: 0xA7AFC3, lapki: 0x97A0B6, ucho: 0xB4BCCE, klaczki: 0x9CA5BB, puch: 0xF7F1F3, kudly: 0.0 };
const POLUDNIOWY: Zwierzak = Zwierzak { futro: 0xA38E7F, lapki: 0x8C7768, ucho: 0xB5A192, klaczki: 0x958070, puch: 0xFBF3E9, kudly: 5.0 };
const BIALY: Zwierzak = Zwierzak { futro: 0xF6F0EA, lapki: 0xE7DCD6, ucho: 0xFBF7F3, klaczki: 0xEDE4DE, puch: 0xFFFFFF, kudly: 0.0 };

/// Jak mocno koala przytula drzewko w danej chwili odruchu.
fn tulenie(k: f32) -> f32 {
    gladko(k, 0.14, 0.26) - gladko(k, 0.84, 0.92)
}

/// Młody eukaliptus wyrastający obok koali; `s` = 0..1 wzrost.
fn drzewko(p: &mut Plotno, s: f32, czas: f32) {
    if s < 0.03 {
        return;
    }
    p.grupa(|p| {
        p.przesun(162.0, ZIEMIA);
        p.skaluj(s, s, 0.0, 0.0);
        let w = (czas * 1.4).sin() * 3.0;
        for (x, y, kat, dl) in [(2., -148., -34., 32.), (2., -150., 6., 36.), (4., -146., 44., 32.), (6., -104., 74., 28.), (6., -88., 112., 26.)] {
            listek(p, (x, y), kat + w, dl, if (kat as i32) % 4 == 0 { 0x6FAE86 } else { 0x8CC49A });
        }
        p.plama(&[(-11., 1.), (-8., -20.), (-7., -90.), (-4., -152.), (4., -152.), (8., -90.), (9., -20.), (13., 1.)], pion(-152.0, 0xD9C3AC, 0.0, 0xB9977F));
        for (x, y) in [(-4., -24.), (2., -58.), (-3., -92.), (1., -122.)] {
            p.linia(&[(x - 2.0, y), (x + 3.5, y - 2.0)], 2.6, 0x9C7A66);
        }
    });
}

impl Postac for Zwierzak {
    fn futro(&self) -> u32 {
        self.futro
    }
    fn lapki(&self) -> u32 {
        self.lapki
    }
    // Koala nie ma ogona.
    fn ogon(&self, _p: &mut Plotno, _z: &Poza) {}
    fn wzor_tulowia(&self, p: &mut Plotno, z: &Poza) {
        p.elipsa(lerp(134.0, 122.0, z.sen), lerp(182.0, 211.0, z.sen), 34.0, lerp(38.0, 21.0, z.sen), self.puch);
    }
    fn uszy_tyl(&self, p: &mut Plotno, z: &Poza) {
        let maj = (z.czas * 1.5).sin() * 1.6 + (z.krok * TAU * 2.0).cos() * 4.0 * z.ruch + (z.czas * 10.0).sin() * 4.0 * z.radosc;
        for (x, s) in [(-45.0, 1.0), (53.0 - 6.0 * z.sen, -1.0)] {
            p.grupa(|p| {
                p.obroc(s * (maj - 24.0 * z.smutek * (1.0 - 0.7 * z.sen) - 8.0 * z.zlosc), 0.0, 0.0);
                p.przesun(x - 4.0 * z.tyl, -24.0);
                let duze = lerp(1.15, 1.03, z.sen);
                p.skaluj(s * duze, duze * (1.0 - 0.2 * z.zlosc), 0.0, 0.0);
                // Kłaczki dookoła dużego okrągłego ucha; od tyłu widać tylko ich jasne końce i ciemniejszy środek.
                let (klaczki, srodek) = if z.tyl > 0.5 {
                    (miks(self.klaczki, self.puch, 0.55), Farba::from(ciemniej(self.lapki, 0.03)))
                } else {
                    (self.klaczki, pion(-24.0, self.ucho, 24.0, self.lapki))
                };
                for i in 0..8 {
                    let a = (150.0 + i as f32 * 30.0).to_radians();
                    let r = 18.0 + self.kudly * (1.0 - 0.5 * (i % 2) as f32);
                    p.elipsa(a.cos() * r, a.sin() * r, 9.0, 9.0, klaczki);
                }
                p.elipsa(0.0, 0.0, 22.5 - 4.0 * z.tyl, 22.5 - 4.0 * z.tyl, srodek);
                if z.tyl > 0.5 {
                    return;
                }
                for (dx, dy, r) in [(-10., 4., 9.), (-9., -7., 9.), (1., -11., 9.), (0., 9., 10.), (5., 0., 11.)] {
                    p.elipsa(dx, dy, r, r, self.puch);
                }
                p.elipsa(2.0, 2.0, 10.0, 10.5, 0xF3CBD3);
            });
            // Gęste futro: takie same kłaczki odstają z policzków.
            if self.kudly > 0.0 {
                for (x, y) in [(51., 11.), (49., 23.), (40., 32.)] {
                    p.elipsa(-s * x, y, 8.5, 8.5, self.klaczki);
                }
            }
        }
    }
    fn wzor_glowy(&self, p: &mut Plotno, _z: &Poza) {
        p.elipsa(8.0, 41.0, 27.0, 15.0, alfa(self.puch, 0.9));
    }
    fn tyl_tulowia(&self, p: &mut Plotno, _z: &Poza) {
        // Koale mają jasny, nakrapiany kuperek.
        p.elipsa(110.0, 210.0, 33.0, 19.0, alfa(self.puch, 0.7));
        for (x, y, r) in [(83., 190., 3.5), (95., 184., 4.), (110., 182., 3.2), (125., 185., 4.), (138., 191., 3.3)] {
            p.elipsa(x, y, r, r * 0.85, alfa(self.puch, 0.75));
        }
        kosmyki(p, &[(110., 140.), (99., 151.), (121., 151.), (110., 162.)], ciemniej(self.lapki, 0.25));
    }
    fn tyl_glowy(&self, p: &mut Plotno, _z: &Poza) {
        kosmyki(p, &[(0., -18.), (-11., -5.), (11., -5.), (0., 8.)], ciemniej(self.lapki, 0.25));
    }
    fn je_popcorn(&self) -> crate::tyl::Je {
        crate::tyl::Je::Lapka
    }
    /// Kołysze się przytulona sama do siebie, a potem przysypia: głowa opada z każdym uderzeniem, aż nagle się podrywa.
    fn ruch_tanca(&self, b: f32, z: &mut Poza) -> Option<Uklad> {
        let (t, spi, s) = (b.rem_euclid(8.0), druga_czesc(b), (b * TAU / 4.0).sin());
        let budzi = gladko(t, 7.0, 7.2);
        let opada = [4.0, 5.0, 6.0].map(|od| gladko(t, od, od + 0.45)).iter().sum::<f32>() * (1.0 - budzi);
        (z.siad, z.slupek) = (spi, 1.0 - spi);
        z.lapki = (-0.08, 0.06);
        // Zaspane, półprzymknięte oczy; szeroko otwarte tylko przy pobudce.
        z.mrug = lerp(0.34, 1.0, gladko(t, 4.0, 4.5)) * (1.0 - budzi) + 0.34 * gladko(t, 7.7, 8.0);
        z.pysk = 0.6 * gorka(t, 7.0, 7.8);
        z.glowa = (4.0 * s * (1.0 - spi) + 2.0 * opada, 5.0 * opada - 5.0 * gorka(t, 7.0, 7.6) + 2.0 * bum(b) * (1.0 - spi), lerp(10.0 * s, 4.5 * opada, spi));
        let u = na_stopach(6.0 * s * (1.0 - spi));
        Some(Uklad { lot: 9.0 * gorka(t, 7.0, 7.5), sy: 1.0 - 0.012 * opada, ..u })
    }
    fn pyszczek(&self, p: &mut Plotno, z: &Poza) {
        // `pysk` ponad 1 to wielkie ziewnięcie: nos ucieka w górę, buzia rośnie.
        let ziew = (z.pysk - 1.0).max(0.0);
        if ziew > 0.0 {
            let (rx, ry) = (8.0 + 6.0 * ziew, 7.5 + 6.5 * ziew);
            let buzia = elipsa(8.0, 32.0, rx, ry).unwrap();
            p.wypelnij(&buzia, 0x8C3044);
            p.przytnij(&buzia, |p| p.elipsa(8.0, 34.0 + ry, rx * 0.8, ry * 0.8, 0xFF8E97));
            p.obrysuj(&buzia, 2.6, CIEMNY);
        } else {
            usmiech(p, 8.0, 26.0, z);
        }
        p.przesun(0.0, -7.0 * ziew);
        p.elipsa(8.0, 14.5, 10.5, 14.5, pion(0.0, 0x5B4D59, 28.0, NOS));
        p.elipsa(4.8, 7.0, 3.2, 4.4, alfa(0xFFFFFF, 0.6));
        for x in [4.0, 12.0] {
            p.elipsa(x, 24.0, 1.9, 1.5, alfa(0x1E161D, 0.7));
        }
    }
    fn uklad_glowy(&self, z: &Poza) -> Uklad {
        let ziew = (z.pysk - 1.0).max(0.0);
        // Ujemny `odruch` przychodzi z `calosc`: tuli policzek do drzewka.
        let tuli = tulenie(-z.odruch);
        Uklad { obrot: -11.0 * ziew + tuli * (11.0 + 2.5 * (z.czas * 2.6).sin()), lot: 3.0 * ziew - 2.0 * tuli, dx: -3.0 * ziew + 6.0 * tuli, ..Default::default() }
    }

    fn sztuczka(&self) -> (&'static str, f32) {
        ("Drzemka z bańką", 5.0)
    }
    fn odruch(&self) -> (&'static str, f32) {
        ("Tuli się do drzewka", 3.4)
    }
    fn ruch_odruchu(&self, k: f32, z: &mut Poza) -> Uklad {
        z.slupek = gladko(k, 0.05, 0.1) - gladko(k, 0.93, 1.0);
        let t = tulenie(k);
        z.lapki = (0.0, 0.12 * t);
        z.patrz = (0.6 * (1.0 - t), 0.0);
        let hop = (k / 0.12).min(1.0);
        Uklad { lot: 26.0 * hop * (1.0 - hop), dx: 3.0 * t, ..Default::default() }
    }
    fn wlasne_lapki(&self, z: &Poza) -> (bool, bool) {
        // Bliższą, tulącą drzewko, rysuje `calosc`.
        (false, z.odruch < 0.0 && z.slupek > 0.9)
    }
    fn calosc(&self, p: &mut Plotno, z: &Poza) -> bool {
        if z.odruch > 0.0 {
            let (k, t) = (z.odruch, tulenie(z.odruch));
            let s = gladko(k, 0.0, 0.1) - gladko(k, 0.92, 1.0) + 0.12 * (PI * ((k - 0.06) / 0.1).clamp(0.0, 1.0)).sin();
            drzewko(p, s, z.czas);
            // Dwa długie, błogie mrugnięcia.
            let mrug = gladko(k, 0.3, 0.36) - gladko(k, 0.5, 0.55) + gladko(k, 0.64, 0.69) - gladko(k, 0.82, 0.86);
            rysuj(p, self, &Poza { odruch: -k, mrug: z.mrug.max(mrug), ..*z });
            if z.slupek > 0.9 {
                let (rekaw, but) = (z.stroj.rekaw(), z.stroj.rekawiczki.then_some(But::Rekawiczka));
                lapka(p, self, ((100.0, 150.0), lerp_p((116.0, 170.0), (156.0, 170.0 + (z.czas * 5.0).sin()), t)), false, rekaw, but);
            }
            for i in 0..2 {
                let f = (k - 0.38 - i as f32 * 0.22) / 0.26;
                if (0.0..1.0).contains(&f) {
                    let r = 10.0 * gladko(f, 0.0, 0.2) * (1.0 - gladko(f, 0.75, 1.0));
                    if r > 2.0 {
                        serce(p, 92.0 - 7.0 * (f * 5.0).sin(), if z.stroj.czapka { -2.0 } else { 28.0 } - 40.0 * f, r, 0xF4756B);
                    }
                }
            }
            return true;
        }
        let t = z.trik;
        if t <= 0.0 {
            return false;
        }
        const PEKA: f32 = 0.78;
        // Siada, ziewa jak smok, zasypia, bańka z nosa pęka i koala budzi się zdziwiona.
        let ziew = gladko(t, 0.07, 0.17) - gladko(t, 0.27, 0.33);
        let sen = gladko(t, 0.34, 0.45) - gladko(t, PEKA + 0.01, PEKA + 0.07);
        let hop = ((t - PEKA) / 0.09).clamp(0.0, 1.0);
        let bez = |x: f32| x * (1.0 - gladko(t, 0.0, 0.06) + gladko(t, 0.94, 1.0));
        let z0 = Poza {
            trik: 0.0,
            ruch: 0.0,
            siad: z.siad.max(gladko(t, 0.0, 0.07) - gladko(t, 0.93, 1.0)),
            sen: bez(z.sen).max(sen),
            mrug: z.mrug.max(gladko(t, 0.08, 0.13) - gladko(t, 0.29, 0.33)).max(0.55 * (gladko(t, 0.3, 0.33) - gladko(t, 0.42, 0.45))),
            pysk: bez(z.pysk).max(2.0 * ziew).max(0.6 * (gladko(t, PEKA, PEKA + 0.03) - gladko(t, 0.88, 0.93))),
            radosc: bez(z.radosc),
            ..*z
        };
        p.grupa(|p| {
            p.przesun(0.0, -36.0 * hop * (1.0 - hop));
            p.skaluj(1.0, 1.0 + 0.05 * ziew - 0.02 * (hop * TAU).sin(), OS, ZIEMIA);
            rysuj(p, self, &z0);
        });
        let nos = (170.0, 187.0);
        if (0.44..PEKA).contains(&t) {
            // Bańka rośnie i maleje w rytm oddechu, za każdym razem większa.
            let w = (t - 0.44) / (PEKA - 0.44);
            let r = 3.0 + 17.0 * w + 6.0 * (w * TAU * 2.5 - 1.6).sin() * gladko(w, 0.0, 0.3);
            let (x, y) = (nos.0 + r * 0.85, nos.1 + r * 0.05);
            p.elipsa(x, y, r, r, alfa(0xBCE4FA, 0.72));
            p.obrysuj(&elipsa(x, y, r, r).unwrap(), 2.0, 0x7CBFEA);
            p.elipsa(x - r * 0.35, y - r * 0.4, r * 0.26, r * 0.2, 0xFFFFFF);
            p.elipsa(x + r * 0.4, y + r * 0.42, r * 0.12, r * 0.1, alfa(0xFFFFFF, 0.8));
        }
        let b = (t - PEKA) / 0.07;
        if (0.0..1.0).contains(&b) {
            for i in 0..8 {
                let (s, c) = (i as f32 / 8.0 * TAU + 0.3).sin_cos();
                let d = |k: f32| (nos.0 + 17.0 + c * k, nos.1 + s * k * 0.85);
                p.linia(&[d(17.0 + 7.0 * b), d(20.0 + 13.0 * b)], 4.0 * (1.0 - b * b), 0x7CC3F0);
            }
        }
        // „Z” ulatują nad głową.
        for i in 0..3 {
            let f = (t * 5.0 - i as f32 / 3.0).rem_euclid(1.0);
            let r = 8.0 * (0.5 + 0.7 * f) * (f * 6.0).min(1.0) * ((1.0 - f) * 4.0).min(1.0) * gladko(sen, 0.8, 1.0);
            if r > 1.0 {
                let (x, y) = (70.0 - f * 22.0 + (f * 7.0).sin() * 4.0, 136.0 - f * 74.0);
                for l in [[(x - r, y - r), (x + r, y - r)], [(x + r, y - r), (x - r, y + r)], [(x - r, y + r), (x + r, y + r)]] {
                    p.linia(&l, 4.2, 0x7C8FD0);
                }
            }
        }
        true
    }

    fn domek(&self) -> &'static str {
        "eukaliptus"
    }
    fn w_domku(&self) -> P {
        (-12.0, -45.0)
    }
    fn domek_tyl(&self, p: &mut Plotno, czas: f32) {
        // Korona w tle, żeby koala nie siedziała na gołym niebie.
        for (x, y, r, k) in [(48., 74., 38., 0x86B79B), (172., 74., 38., 0x86B79B), (84., 46., 36., 0x92C2A4), (138., 46., 36., 0x92C2A4), (110., 96., 60., 0x7CAE92), (110., 134., 46., 0x7CAE92), (70., 126., 40., 0x7CAE92), (150., 126., 40., 0x7CAE92)] {
            p.elipsa(x, y, r, r, k);
        }
        let w = (czas * 1.2).sin() * 3.0;
        for (x, y, k) in [(74., 66., -30.), (104., 50., 10.), (140., 62., 36.), (60., 104., -52.), (160., 104., 52.), (120., 78., 24.), (92., 86., -18.)] {
            lisc(p, (x, y), k + w, 26.0, 0x679A80);
        }
    }
    fn domek_przod(&self, p: &mut Plotno, czas: f32) {
        // Gładki pień rozwidla się w szerokie „U”, w którym siedzi koala.
        let pien = plama(&[(20., 22.), (30., 14.), (40., 22.), (46., 80.), (56., 132.), (74., 160.), (110., 167.), (146., 160.), (164., 132.), (174., 80.), (180., 22.), (190., 14.), (200., 22.), (196., 90.), (184., 150.), (158., 186.), (156., 204.), (170., 215.), (110., 218.), (50., 215.), (64., 204.), (62., 186.), (36., 150.), (24., 90.)]);
        p.wypelnij(&pien, pion(14.0, 0xEBDDC8, 216.0, 0xC4A98F));
        p.przytnij(&pien, |p| {
            for (x, y, rx, ry, k) in [(34., 60., 9., 20., 0xC9CDB4), (190., 96., 9., 24., 0xD9AE8C), (52., 150., 12., 20., 0xD9AE8C), (150., 190., 13., 18., 0xC9CDB4), (92., 196., 12., 22., 0xDDB795), (186., 34., 8., 14., 0xC9CDB4)] {
                p.elipsa(x, y, rx, ry, alfa(k, 0.8));
            }
            for l in [[(66., 172.), (90., 180.), (112., 180.)], [(118., 196.), (128., 204.), (126., 220.)], [(28., 100.), (34., 122.), (46., 140.)], [(188., 60.), (184., 84.), (180., 104.)]] {
                p.linia(&l, 2.6, alfa(0x8A6452, 0.4));
            }
        });
        let w = (czas * 1.2).sin() * 4.0;
        for (x, y, s) in [(30., 20., 1.0), (190., 20., -1.0)] {
            for (i, (k, dl)) in [(-150., 32.), (-108., 23.), (-70., 21.), (-24., 14.), (30., 14.), (78., 26.), (125., 32.)].into_iter().enumerate() {
                lisc(p, (x, y + 3.0), s * k + w, dl, [0x8FC0A2, 0x6FA68A][i % 2]);
            }
        }
        for (x, k) in [(48., -40.), (52., -8.), (170., 34.), (166., 4.)] {
            listek(p, (x, 216.0), k + w * 0.6, 18.0, 0x7DB256);
        }
    }
}

/// Długi, sierpowaty liść eukaliptusa.
fn lisc(p: &mut Plotno, o: P, kat: f32, dl: f32, k: u32) {
    p.grupa(|p| {
        p.przesun(o.0, o.1);
        p.obroc(kat, 0.0, 0.0);
        p.skaluj(dl / 30.0, dl / 30.0, 0.0, 0.0);
        p.plama(&[(0., 0.), (6., -10.), (5., -21.), (-1., -31.), (-3., -20.), (-3., -9.)], k);
        p.linia(&[(0., -3.), (2., -13.), (0., -25.)], 1.3, alfa(0xFFFFFF, 0.35));
    });
}

/// Odmiany do wyboru w oknie; pierwsza jest domyślna.
pub const ODMIANY: &[super::Odmiana] = &[("Szary", &SZARY), ("Południowy", &POLUDNIOWY), ("Biały", &BIALY)];

use super::zolw::{plynnie, szeroki_usmiech};
use crate::{plotno::*, szkielet::*};
use std::f32::consts::{PI, TAU};

pub struct Zwierzak {
    futro: u32,
    lapki: u32,
    brzuch: u32,
    /// Wnętrze ucha i koniec trąby.
    roz: u32,
    kitka: u32,
    /// Prawe ucho w układzie głowy; lewe to lustro.
    uszy: [P; 10],
    /// Różowe piegi na trąbie, czole i brzegach uszu.
    piegi: Option<u32>,
    /// Dwa garby na czubku głowy (słonie azjatyckie).
    garby: bool,
}
const AFRYKANSKI: Zwierzak = Zwierzak {
    futro: 0xA7B1C4,
    lapki: 0x959FB4,
    brzuch: 0xCBD2DE,
    roz: 0xEFB3B8,
    kitka: 0x5F6478,
    uszy: [(34., -30.), (50., -45.), (71., -45.), (87., -31.), (91., -8.), (85., 15.), (75., 35.), (62., 45.), (53., 31.), (42., 20.)],
    piegi: None,
    garby: false,
};
const INDYJSKI: Zwierzak = Zwierzak {
    futro: 0xB3A5A0,
    lapki: 0xA1928E,
    brzuch: 0xD6CBC5,
    roz: 0xF0B0AC,
    kitka: 0x6B5A5C,
    uszy: [(36., -24.), (47., -33.), (61., -32.), (71., -22.), (74., -6.), (71., 11.), (65., 27.), (57., 36.), (49., 26.), (42., 12.)],
    piegi: Some(0xF7B3AE),
    garby: true,
};
const LESNY: Zwierzak = Zwierzak {
    futro: 0x838091,
    lapki: 0x737082,
    brzuch: 0xA9A5B3,
    roz: 0xD59AA0,
    kitka: 0x484456,
    uszy: [(40., -21.), (51., -31.), (65., -34.), (79., -30.), (89., -18.), (91., -3.), (87., 11.), (76., 21.), (61., 24.), (45., 17.)],
    ..AFRYKANSKI
};
const BIALY: Zwierzak = Zwierzak { futro: 0xF6E2DC, lapki: 0xEBCDC7, brzuch: 0xFFF5F0, roz: 0xF9B4B7, kitka: 0xD9B99A, piegi: Some(0xF5B5B0), ..INDYJSKI };

/// Położenie trąby: punkty krzywej Béziera w układzie głowy.
type Traba = [P; 4];
const ZWISA: Traba = [(8., 6.), (4., 44.), (14., 70.), (37., 47.)];
const WESOLA: Traba = [(8., 6.), (5., 50.), (40., 54.), (63., 17.)];
const SMUTNA: Traba = [(8., 6.), (6., 30.), (7., 48.), (3., 64.)];
const LEZY: Traba = [(8., 6.), (6., 42.), (24., 46.), (52., 33.)];
const PIJE: Traba = [(8., 6.), (6., 60.), (58., 24.), (63., 79.)];
const PRYSZNIC: Traba = [(8., 6.), (18., 92.), (118., 0.), (32., -68.)];
/// Do muzyki zwisa pod słuchawkami i buja się w rytm: skrajnie w lewo i w prawo.
const W_LEWO: Traba = [(8., 6.), (6., 40.), (-10., 66.), (-34., 48.)];
const W_PRAWO: Traba = [(8., 6.), (8., 40.), (22., 68.), (50., 47.)];
const TRABI: Traba = [(8., 6.), (20., 84.), (118., 36.), (76., -66.)];

/// Odruch: jak bardzo słonik trąbi, 0..1.
fn alarm(k: f32) -> f32 {
    plynnie(0.12, 0.24, k) - plynnie(0.8, 0.97, k)
}
/// Podczas sztuczki: ile trąby jest w kałuży i ile nad głową.
fn etapy(t: f32) -> (f32, f32) {
    (plynnie(0.02, 0.12, t) - plynnie(0.24, 0.36, t), plynnie(0.24, 0.38, t) - plynnie(0.76, 0.9, t))
}

impl Zwierzak {
    fn traba(&self, p: &mut Plotno, z: &Poza) {
        let wesola = z.radosc.max(z.pysk * 0.8) * (1.0 - z.sen);
        let mut k = miedzy(&miedzy(&miedzy(&ZWISA, &WESOLA, wesola), &SMUTNA, z.smutek), &LEZY, z.sen);
        let (pije, gora) = etapy(-z.trik);
        k = miedzy(&miedzy(&k, &PIJE, pije), &PRYSZNIC, gora);
        // Między kałużą a głową trąba idzie łukiem, żeby nie przejeżdżała po oku.
        k[2].0 += 160.0 * gora * (1.0 - gora);
        k[3].0 += 160.0 * gora * (1.0 - gora);
        // Do muzyki kołysze się z ogonem, a w słupku unosi się nad głowę.
        let buja = miedzy(&W_LEWO, &W_PRAWO, 0.5 + z.merda / 44.0);
        k = miedzy(&k, &buja, z.sluchawki * (1.0 - z.sen) * (1.0 - z.smutek));
        let alarm = alarm(z.odruch).max(z.sluchawki * z.slupek);
        k = miedzy(&k, &TRABI, alarm);
        // Końcówka kołysze się w czasie i spóźnia za krokiem.
        let maj = rytm(z.czas, 1.7, 7.0, z.radosc, 0.0) * 4.0 * (1.0 - z.sen * 0.8) * (1.0 - pije) - (z.krok * TAU * 2.0 - 1.2).sin() * 6.0 * z.ruch;
        k[3].0 += maj;
        k[2].0 += maj * 0.5;
        k[3].1 += (z.czas * 1.3).cos() * 2.0 * (1.0 - z.sen) * (1.0 - pije);
        let os = |t: f32| {
            let (a, b, c) = (lerp_p(k[0], k[1], t), lerp_p(k[1], k[2], t), lerp_p(k[2], k[3], t));
            let (d, e) = (lerp_p(a, b, t), lerp_p(b, c, t));
            (lerp_p(d, e, t), kierunek(d, e))
        };
        // Łyk wody wędruje od końca trąby do góry.
        let lyk = lerp(1.1, 0.0, (-z.trik - 0.1) / 0.16);
        let r = |t: f32| lerp(11.5, 6.6, t) - 3.0 * (1.0 - t * 5.0).max(0.0) + 3.4 * pije * (-((t - lyk) / 0.13).powi(2)).exp();
        let brzeg = |t: f32, s: f32| {
            let (q, n) = os(t);
            (q.0 - n.1 * r(t) * s, q.1 + n.0 * r(t) * s)
        };
        let t = |i: i32| i as f32 / 9.0;
        let (q, n) = os(1.0);
        let mut ksztalt: Vec<P> = (0..=9).map(|i| brzeg(t(i), 1.0)).collect();
        ksztalt.push((q.0 + n.0 * 4.5, q.1 + n.1 * 4.5));
        ksztalt.extend((0..=9).rev().map(|i| brzeg(t(i), -1.0)));
        let jasny = jasniej(self.futro, 0.13);
        // Cień tylko pod górną częścią, dalej wystawałby poza obrys.
        let cien: Vec<P> = (0..10).map(|i| brzeg(0.1 + t(i) * 0.5, 1.0)).chain((0..10).rev().map(|i| brzeg(0.1 + t(i) * 0.5, -1.0))).map(|q| (q.0 - 3.0, q.1 + 0.5)).collect();
        p.plama(&cien, alfa(ciemniej(self.futro, 0.7), 0.35 * (1.0 - wesola.max(gora).max(alarm))));
        p.plama(&ksztalt, jasny);
        for i in 0..5 {
            let t = 0.26 + i as f32 * 0.14;
            let (q, n) = os(t);
            let w = |s: f32, d: f32| (q.0 - n.1 * r(t) * s + n.0 * d, q.1 + n.0 * r(t) * s + n.1 * d);
            p.linia(&[w(-0.8, -0.8), w(-0.3, 0.6), w(0.25, 0.8)], 2.0, alfa(ciemniej(self.futro, 0.5), 0.4));
        }
        for (t, s, d) in [(0.2, 0.35, 2.4), (0.32, -0.3, 2.0), (0.45, 0.5, 2.6), (0.56, 0.05, 1.8), (0.7, 0.45, 2.2), (0.84, -0.1, 2.0)] {
            if let Some(k) = self.piegi {
                let (q, n) = os(t);
                p.elipsa(q.0 - n.1 * r(t) * s, q.1 + n.0 * r(t) * s, d, d, alfa(k, 0.6));
            }
        }
        p.grupa(|p| {
            p.przesun(q.0 + n.0 * 1.6, q.1 + n.1 * 1.6);
            p.obroc(n.1.atan2(n.0).to_degrees(), 0.0, 0.0);
            p.elipsa(0.0, 0.0, 3.4, 5.4, self.roz);
            for s in [-2.1, 2.1] {
                p.elipsa(0.4, s, 1.2, 1.3, ciemniej(self.roz, 0.6));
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
        let m = rytm(z.czas, 2.2, 10.0, z.radosc, 0.0) * lerp(6.0, 14.0, z.radosc) * (1.0 - z.sen * 0.9) + ((z.krok - 0.2) * TAU).sin() * 9.0 * z.ruch;
        p.obroc(m, 0.0, 0.0);
        let stoi = [(6., 2.), (-10., -3.), (-18., 9.), (-19., 27.)];
        let wesoly = [(6., 2.), (-10., -6.), (-20., -16.), (-22., -32.)];
        // Od tyłu leży wyżej, żeby nie wpadał pod podłogę.
        let lezy = if z.tyl > 0.5 { [(8., 3.), (-5., -5.), (-17., -6.), (-28., -2.)] } else { [(8., 6.), (-4., 4.), (-11., 8.), (-19., 12.)] };
        let os = miedzy(&miedzy(&miedzy(&stoi, &lezy, z.siad.max(z.slupek)), &wesoly, z.radosc * (1.0 - z.smutek)), &lezy, z.sen);
        p.linia(&os, 6.5, ciemniej(self.futro, 0.12));
        // Kitka dogania koniec ogonka.
        let n = kierunek(os[2], os[3]);
        p.przesun(os[3].0, os[3].1);
        p.obroc(n.1.atan2(n.0).to_degrees() - m * 0.6, 0.0, 0.0);
        p.plama(&[(-4., 0.), (4., -6.5), (14., -5.), (21., 1.), (13., 6.), (4., 6.)], self.kitka);
        p.linia(&[(3., 0.), (13., 0.5)], 2.0, alfa(0xFFFFFF, 0.25));
    }
    fn wzor_tulowia(&self, p: &mut Plotno, z: &Poza) {
        let siad = z.siad.max(z.slupek);
        p.elipsa(lerp(132.0, 138.0, z.sen), lerp(lerp(200.0, 192.0, siad), 214.0, z.sen), 46.0, lerp(22.0, 36.0, siad * (1.0 - z.sen)), self.brzuch);
        // Zmarszczki na zadzie.
        let (x, y) = lerp_p(lerp_p((74., 156.), (78., 172.), z.siad), (62., 178.), z.sen);
        for (dx, dy, d) in [(0., 0., 11.), (3., 7., 9.), (24., -8., 8.)] {
            p.linia(&[(x + dx, y + dy), (x + dx + d * 0.5, y + dy + 2.4), (x + dx + d, y + dy + 1.0)], 2.4, alfa(ciemniej(self.futro, 0.5), 0.4));
        }
    }
    fn na_tulowiu(&self, p: &mut Plotno, z: &Poza) {
        p.przesun(0.0, podskok(z));
        paznokcie(p, z, true, ciemniej(self.brzuch, 0.12));
    }
    fn efekty(&self, p: &mut Plotno, z: &Poza) {
        paznokcie(p, z, false, jasniej(self.brzuch, 0.5));
        // Krótkie kreski dźwięku nad końcem trąby pulsują.
        let sila = alarm(z.odruch);
        if sila > 0.85 {
            let g = srodek_glowy(self, z);
            for i in 0..5 {
                let (s, c) = (-0.2 + (i as f32 - 2.0) * 0.52).sin_cos();
                let r = 17.0 + 4.0 * (z.odruch * 60.0 + (i % 2) as f32 * PI).sin();
                let q = |r: f32| (g.0 + 77.0 + s * r, g.1 - 68.0 - c * r);
                p.linia(&[q(r), q(r + 11.0 * sila)], 4.6, 0xFFD35C);
            }
        }
    }
    fn uklad_glowy(&self, z: &Poza) -> Uklad {
        // Ujemny `trik` przychodzi z `calosc`; we śnie prawe ucho sięgałoby brzegu płótna.
        let (pije, _) = etapy(-z.trik);
        let otrzep = plynnie(0.8, 0.84, -z.trik) - plynnie(0.93, 0.98, -z.trik);
        Uklad { dx: -2.0 * pije - 13.0 * z.sen, lot: -13.0 * pije, obrot: 5.0 * pije + (z.trik * 110.0).sin() * 7.0 * otrzep, ..Default::default() }
    }
    fn uszy_tyl(&self, p: &mut Plotno, z: &Poza) {
        let otrzep = plynnie(0.8, 0.84, -z.trik) - plynnie(0.95, 1.0, -z.trik);
        if self.garby && !z.stroj.czapka {
            for (x, k) in [(-21.0, 0.17), (22.0, 0.08)] {
                p.elipsa(x, -34.0, 19.0, 18.5, jasniej(self.futro, k));
            }
        }
        let alarm = alarm(z.odruch);
        for s in [-1.0, 1.0] {
            // Ucho jest ciężkie: rusza później niż głowa i dłużej się buja.
            let wach = rytm(z.czas, 1.5, 8.0, z.radosc, 0.0) * lerp(0.05, 0.11, z.radosc) * (1.0 - z.sen * 0.7) + (z.trik * 110.0 - 1.2).sin() * 0.16 * otrzep;
            let maj = -((z.krok - 0.22) * TAU * 2.0).sin() * 7.0 * z.ruch * s + (z.czas * 1.5 - 0.7).sin() * 2.0 * (1.0 - z.sen) - z.patrz.0 * 4.0 * s + 15.0 * z.smutek - 9.0 * z.zlosc + 6.0 * z.sen - 9.0 * alarm;
            p.grupa(|p| {
                p.skaluj(s, 1.0, 0.0, 0.0);
                p.obroc(maj, 42.0, -8.0);
                p.skaluj((1.0 + wach) * (1.0 - 0.16 * z.sen - 0.2 * z.zlosc - 0.06 * z.smutek + 0.2 * alarm), 1.0 - 0.1 * z.sen + 0.1 * alarm, 42.0, -8.0);
                p.plama(&self.uszy, pion(-46.0, jasniej(self.futro, 0.06), 46.0, ciemniej(self.futro, 0.14)));
                let srodek = lerp_p(self.uszy[4], self.uszy[9], 0.42);
                if z.tyl > 0.5 {
                    // Od tyłu gładka skóra z fałdkami rozchodzącymi się od głowy.
                    for i in [2, 4, 6] {
                        let os = [0.5, 0.65, 0.8].map(|d| lerp_p((40.0, -6.0), self.uszy[i], d));
                        p.linia(&[os[0], (os[1].0, os[1].1 + 1.5), os[2]], 2.6, alfa(ciemniej(self.futro, 0.5), 0.26));
                    }
                } else {
                    p.plama(&self.uszy.map(|q| lerp_p(srodek, q, 0.74)), pion(-34.0, self.roz, 34.0, ciemniej(self.roz, 0.1)));
                }
                if let Some(k) = self.piegi {
                    for (i, d) in [(1, 2.2), (2, 2.8), (3, 2.0), (4, 2.6), (5, 2.0), (6, 2.6)] {
                        let q = lerp_p(self.uszy[i], srodek, 0.13);
                        p.elipsa(q.0, q.1, d, d, alfa(k, 0.8));
                    }
                }
            });
        }
    }
    fn wzor_glowy(&self, p: &mut Plotno, _z: &Poza) {
        for (y, d) in [(-24., 9.), (-17., 7.)] {
            p.linia(&[(8.0 - d, y), (8.0, y + 1.8), (8.0 + d, y)], 2.4, alfa(ciemniej(self.futro, 0.5), 0.3));
        }
        if let Some(k) = self.piegi {
            for (x, y, r) in [(-6., -32., 2.6), (2., -36., 2.0), (20., -33., 2.4), (27., -27., 1.9), (-15., -26., 2.0)] {
                p.elipsa(x, y, r, r, alfa(k, 0.7));
            }
        }
    }
    fn pyszczek(&self, p: &mut Plotno, z: &Poza) {
        // Gdy trąba idzie w bok, buzia wychodzi spod niej.
        let w = (z.radosc.max(z.pysk * 0.8) * (1.0 - z.sluchawki)).max(etapy(-z.trik).1).max(alarm(z.odruch)).max(z.sluchawki * z.slupek) * (1.0 - z.sen);
        szeroki_usmiech(p, lerp(8.0, -5.0, w), lerp(27.0, 30.0, w), if z.smutek.max(z.zlosc) > 0.5 { 32.0 } else { lerp(20.0, 11.5, w) }, z);
        self.traba(p, z);
    }
    fn uszy_przod(&self, p: &mut Plotno, z: &Poza) {
        // Kilka dziecięcych włosków na czubku.
        if !z.stroj.czapka {
            let maj = (z.czas * 2.0).sin() * 1.5 - (z.krok * TAU * 2.0).sin() * 3.0 * z.ruch;
            for (x, dx, h) in [(-6., -7., 11.), (0., -1., 15.), (7., 6., 12.)] {
                p.linia(&[(x, -44.0), (x + dx * 0.4, -45.0 - h * 0.6), (x + dx + maj, -45.0 - h)], 3.2, self.kitka);
            }
        }
    }

    fn je_popcorn(&self) -> crate::tyl::Je {
        crate::tyl::Je::Traba
    }
    fn tyl_tulowia(&self, p: &mut Plotno, _z: &Poza) {
        // Skóra o numer za duża: fałdki na bokach i nad ogonem.
        let k = alfa(ciemniej(self.futro, 0.5), 0.34);
        for s in [-1.0, 1.0] {
            for (x, y, d) in [(31., 147., 13.), (34., 155., 10.), (37., 163., 7.)] {
                p.linia(&[(110.0 + s * x, y), (110.0 + s * (x - d * 0.5), y + 3.0), (110.0 + s * (x - d), y + 2.0)], 2.6, k);
            }
        }
    }
    fn tyl_glowy(&self, p: &mut Plotno, _z: &Poza) {
        for (y, d) in [(25., 15.), (33., 11.)] {
            p.linia(&[(-d, y), (0.0, y + 2.6), (d, y)], 2.6, alfa(ciemniej(self.futro, 0.5), 0.3));
        }
        if let Some(k) = self.piegi {
            for (x, y, r) in [(-14., -32., 2.6), (-5., -37., 2.0), (11., -34., 2.4), (19., -28., 1.9), (-22., -25., 2.0), (3., -29., 1.8)] {
                p.elipsa(x, y, r, r, alfa(k, 0.7));
            }
        }
    }
    /// Przestępuje ciężko z nogi na nogę i macha trąbą, a potem staje na tylnych i trąbi w sufit.
    fn ruch_tanca(&self, b: f32, z: &mut Poza) -> Option<Uklad> {
        let (bum, bok, t) = (bum(b), na_boki(b), b.rem_euclid(8.0));
        let stoi = plynnie(4.2, 4.9, t) - plynnie(7.2, 7.9, t);
        // Przysiad przed wstaniem i ciężkie lądowanie.
        let ugiecie = plynnie(3.7, 4.2, t) - plynnie(4.2, 4.6, t);
        z.slupek = stoi;
        z.lapki = (0.45, 0.45);
        (z.ruch, z.krok) = (0.6 * (1.0 - stoi), (b * 0.5).rem_euclid(1.0).max(0.001));
        (z.radosc, z.pysk) = (1.0, stoi);
        z.glowa = (8.0 * bok * (1.0 - stoi), 8.0 * bum * (1.0 - 0.5 * stoi), 10.0 * bok * (1.0 - 0.5 * stoi));
        z.merda = 22.0 * bok;
        let ciezar = bum * bum * (1.0 - 0.7 * stoi) + 1.4 * ugiecie;
        Some(Uklad { dx: 11.0 * bok * (1.0 - stoi), obrot: 4.0 * bok, sx: 1.0 + 0.045 * ciezar, sy: 1.0 - 0.06 * ciezar, ..Default::default() })
    }

    fn sztuczka(&self) -> (&'static str, f32) {
        ("Prysznic z trąby", 3.8)
    }
    fn calosc(&self, p: &mut Plotno, z: &Poza) -> bool {
        let t = z.trik;
        if t <= 0.0 {
            return false;
        }
        let w = plynnie(0.0, 0.1, t) - plynnie(0.92, 1.0, t);
        let (pije, gora) = etapy(t);
        let z0 = Poza {
            trik: -t,
            ruch: z.ruch * (1.0 - w),
            siad: z.siad * (1.0 - w),
            sen: z.sen * (1.0 - w),
            radosc: z.radosc.max(plynnie(0.36, 0.44, t) - plynnie(0.92, 1.0, t)),
            patrz: lerp_p(lerp_p(z.patrz, (0.9, 0.8), pije), (0.3, -0.7), gora),
            ..*z
        };
        // Kałuża, z której nabiera wody.
        let k = plynnie(0.0, 0.08, t) - plynnie(0.3, 0.42, t);
        if k > 0.02 {
            p.elipsa(188.0, 210.0, 27.0 * k, 7.0 * k, 0x6FC3EC);
            p.elipsa(186.0, 208.8, 20.0 * k, 4.2 * k, 0xA5DFF6);
            let f = (t * 22.0).fract();
            p.obrysuj(&plama(&[(186.0 - 15.0 * f, 209.), (186., 209.0 - 4.0 * f), (186.0 + 15.0 * f, 209.), (186., 209.0 + 4.0 * f)]), 1.6, alfa(0xFFFFFF, pije * (1.0 - f)));
        }
        rysuj(p, self, &z0);
        // Fontanna rozchodzi się wachlarzem i opada na głowę i plecy.
        let g = srodek_glowy(self, &z0);
        let (x0, y0) = (g.0 + 31.0, g.1 - 73.0);
        for i in 0..40 {
            let u = (t - 0.38 - i as f32 * 0.0088) / 0.2;
            if !(0.0..1.0).contains(&u) {
                continue;
            }
            let bok = [-88., -30., 34., -62., -8., -108., 14., -46., 44., -74.][i % 10];
            let (x, y) = (x0 + bok * u, y0 - 62.0 * u + 185.0 * u * u);
            let r = [5.2, 4.0, 4.6, 3.6][i % 4] * plynnie(0.0, 0.12, u) * (1.0 - plynnie(0.82, 1.0, u));
            if r > 0.6 {
                p.plama(&[(x - bok * 0.03, y - r * 1.9), (x + r, y + r * 0.2), (x, y + r * 1.1), (x - r, y + r * 0.2)], 0x74C8F0);
                p.elipsa(x - r * 0.25, y + r * 0.1, r * 0.35, r * 0.45, alfa(0xFFFFFF, 0.85));
            }
        }
        true
    }

    fn odruch(&self) -> (&'static str, f32) {
        ("Trąbi na alarm", 2.6)
    }
    fn ruch_odruchu(&self, k: f32, z: &mut Poza) -> Uklad {
        // Przysiad, potem staje dęba z trąbą w górze i uszami na boki.
        let zamach = plynnie(0.0, 0.08, k) - plynnie(0.12, 0.2, k);
        let a = alarm(k);
        z.slupek = a;
        z.lapki = (0.25 + 0.2 * (k * 34.0).sin(), 0.25 - 0.2 * (k * 34.0).sin());
        z.pysk = a;
        z.patrz = (0.3 * a, -0.6 * a + 0.5 * zamach);
        z.radosc = if k > 0.86 { 1.0 } else { 0.0 };
        let laduje = plynnie(0.9, 0.95, k) - plynnie(0.95, 1.0, k);
        Uklad { obrot: (k * 90.0).sin() * 1.3 * a - 3.0 * a, sx: 1.0 + 0.05 * (zamach + laduje), sy: 1.0 - 0.09 * (zamach + laduje), ..Default::default() }
    }

    fn domek(&self) -> &'static str {
        "dziupla w baobabie"
    }
    fn w_domku(&self) -> P {
        (-13.0, -6.0)
    }
    fn domek_tyl(&self, p: &mut Plotno, _czas: f32) {
        p.plama(&[(36., 212.), (36., 150.), (50., 104.), (84., 84.), (140., 84.), (174., 104.), (188., 150.), (188., 212.), (112., 218.)], promien((112., 180.), 105.0, 0x9A6A55, 0x4B3036));
        for (x, y0) in [(66., 108.), (90., 96.), (136., 97.), (160., 110.)] {
            p.linia(&[(x, y0), (x + (112.0 - x) * 0.06, 200.0)], 2.6, alfa(0x3A2430, 0.25));
        }
        p.elipsa(112.0, 209.0, 72.0, 12.0, 0xEBCB86);
        for i in 0..11 {
            let f = i as f32;
            let (x, s) = (54.0 + f * 11.6, (f * 2.3).sin() * 4.0);
            p.linia(&[(x - 8.0, 206.0 + s * 0.5), (x + 8.0, 206.0 - s)], 3.0, [0xF6DE9F, 0xD9B266, 0xFBE9B8][i % 3]);
        }
    }
    fn domek_przod(&self, p: &mut Plotno, czas: f32) {
        const KORA: u32 = 0xC79F88;
        let maj = |x: f32| (czas * 1.2 + x * 0.05).sin() * 1.8;
        // Krótkie, grube konary z parasolami liści.
        for os in [[(58., 74.), (44., 46.), (28., 34.)], [(92., 60.), (86., 34.), (74., 22.)], [(132., 60.), (138., 34.), (150., 22.)], [(166., 74.), (180., 46.), (196., 34.)]] {
            p.linia(&os, 15.0, ciemniej(KORA, 0.1));
        }
        for (x, y, r) in [(30., 36., 21.), (194., 36., 21.), (74., 24., 23.), (150., 24., 23.), (112., 30., 24.)] {
            for (dx, dy, m, k) in [(0., 5., 1.0, 0x5FA45B), (-0.5, 0., 0.92, 0x7ABF66), (-0.2, -3., 0.55, 0x9BD67C)] {
                p.elipsa(x + dx * r * 0.3 + maj(x), y + dy, r * m, r * 0.52 * m, k);
            }
        }
        let pien = plama(&[(12., 217.), (24., 200.), (31., 160.), (33., 116.), (38., 80.), (62., 60.), (112., 54.), (162., 60.), (186., 80.), (191., 116.), (193., 160.), (200., 200.), (212., 217.), (112., 223.)]);
        let wejscie = plama(&[(48., 206.), (45., 160.), (54., 118.), (80., 98.), (112., 93.), (144., 98.), (170., 118.), (179., 160.), (176., 206.), (112., 216.)]);
        p.z_otworem(&pien, &wejscie, pion(54.0, jasniej(KORA, 0.2), 218.0, ciemniej(KORA, 0.16)));
        p.linia(&[(48., 206.), (45., 160.), (54., 118.), (80., 98.), (112., 93.), (144., 98.), (170., 118.), (179., 160.), (176., 206.)], 6.0, jasniej(KORA, 0.42));
        for os in [[(38., 104.), (37., 134.), (35., 158.)], [(186., 100.), (187., 130.), (189., 156.)], [(66., 72.), (60., 84.), (50., 94.)], [(156., 72.), (163., 84.), (173., 94.)], [(100., 66.), (99., 74.), (97., 82.)], [(128., 68.), (129., 75.), (131., 81.)]] {
            p.linia(&os, 2.6, alfa(ciemniej(KORA, 0.7), 0.4));
        }
        // Owoce baobabu na długich szypułkach.
        for (x, y, d) in [(22., 46., 26.), (203., 46., 20.), (112., 40., 22.)] {
            p.grupa(|p| {
                p.obroc((czas * 1.3 + x).sin() * 5.0, x, y);
                p.linia(&[(x, y), (x, y + d)], 2.2, 0x7B8A4C);
                p.elipsa(x, y + d + 8.0, 6.5, 9.5, 0xB7A45A);
                p.elipsa(x - 2.0, y + d + 5.0, 2.0, 3.6, alfa(0xFFFFFF, 0.4));
            });
        }
        // Trawa i kwiatki u korzeni.
        for (i, x) in [10., 19., 28., 38., 186., 196., 205., 214.].into_iter().enumerate() {
            let h = [15., 22., 17., 11., 12., 19., 23., 14.][i];
            p.plama(&[(x - 4.5, 219.), (x - 1.0 + maj(x), 219.0 - h), (x + 4.5, 219.)], if i % 2 == 0 { 0x7FBF5F } else { 0x5FA552 });
        }
        for (x, k) in [(33., 0xFFD35C), (191., 0xF58FA8)] {
            for i in 0..5 {
                let (s, c) = (i as f32 * TAU / 5.0 - PI / 2.0).sin_cos();
                p.elipsa(x + c * 4.0, 210.0 + s * 4.0, 2.8, 2.8, k);
            }
            p.elipsa(x, 210.0, 2.4, 2.4, 0xFFF6E4);
        }
    }
}

/// Jasne paznokcie na stopach; szkielet stawia stopy w tych samych punktach.
pub(super) fn paznokcie(p: &mut Plotno, z: &Poza, dalsze: bool, kolor: u32) {
    let ([tyl, przod], [nr_tyl, nr_przod]) = if dalsze {
        ([[(102., 203.), (116., 204.), (90., 205.)], [(148., 203.), (149., 204.), (166., 205.)]], [TYL_D, PRZOD_D])
    } else {
        ([[(77., 204.), (97., 205.), (72., 206.)], [(123., 204.), (127., 205.), (144., 206.)]], [TYL_B, PRZOD_B])
    };
    // Dalszą tylną stopę zasłania siedzący tułów, a bliższą przednią śpiąca głowa. W słupku widać tylko bliższą tylną.
    let tyl_schowany = z.stroj.buty || dalsze && z.siad.max(z.sen).max(z.slupek) > 0.3;
    let przod_schowany = z.stroj.rekawiczki || z.slupek > 0.3 || !dalsze && z.sen > 0.3;
    for ([stoi, siedzi, spi], nr, schowane) in [(tyl, nr_tyl, tyl_schowany), (przod, nr_przod, przod_schowany)] {
        if schowane {
            continue;
        }
        let q = lerp_p(lerp_p(lerp_p(stoi, siedzi, z.siad), spi, z.sen), (96.0, 206.0), z.slupek);
        let (dx, dy) = wymach(z, nr);
        let (x, y) = (q.0 + dx, q.1 + dy);
        for (dx, dy, r) in [(0.5, 4.2, 3.0), (7.5, 3.8, 3.0), (13.3, 1.4, 2.3)] {
            p.elipsa(x + dx, y + dy, r, 2.5, kolor);
        }
    }
}

/// Odmiany do wyboru w oknie; pierwsza jest domyślna.
pub const ODMIANY: &[super::Odmiana] = &[("Afrykański", &AFRYKANSKI), ("Indyjski", &INDYJSKI), ("Leśny", &LESNY), ("Biały", &BIALY)];

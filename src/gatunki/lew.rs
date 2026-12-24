use super::panda::gladko;
use crate::{plotno::*, szkielet::*};
use std::f32::consts::TAU;

pub struct Zwierzak {
    futro: u32,
    /// Pyszczek i brzuch.
    krem: u32,
    lapki: u32,
    /// Kolor zewnętrznych i wewnętrznych kosmyków oraz wielkość grzywy.
    grzywa: Option<(u32, u32, f32)>,
    /// Pędzelek na ogonie i tył uszu.
    pedzel: u32,
    srodek_ucha: u32,
    nos: u32,
    oczy: Option<u32>,
}

const LEWEK: Zwierzak = Zwierzak {
    futro: 0xF4BE6C,
    krem: 0xFFF2DC,
    lapki: 0xF0B561,
    grzywa: Some((0xC06F35, 0xDD8F48, 1.0)),
    pedzel: 0xB06230,
    srodek_ucha: 0xFFDDBE,
    nos: 0x8E4A48,
    oczy: None,
};

const LWICA: Zwierzak = Zwierzak {
    futro: 0xE9B878,
    lapki: 0xE2AE6C,
    grzywa: None,
    pedzel: 0x7A4B38,
    ..LEWEK
};
const BIALY: Zwierzak = Zwierzak {
    futro: 0xFFF3E0,
    krem: 0xFFFFFF,
    lapki: 0xF8E9D2,
    grzywa: Some((0xDDC6A2, 0xF3E3C6, 1.0)),
    pedzel: 0xD3B88F,
    srodek_ucha: 0xFFD9CC,
    nos: 0xC9787A,
    oczy: Some(0x5AAEE6),
};
const CIEMNOGRZYWY: Zwierzak = Zwierzak {
    futro: 0xE5A856,
    lapki: 0xDC9D4C,
    grzywa: Some((0x4B3331, 0x83502F, 1.06)),
    pedzel: 0x4B3331,
    ..LEWEK
};

/// Przestraszony lew: jak bardzo jest najeżony (0..1) i kąt głowy, gdy się otrząsa.
fn strach(z: &Poza) -> (f32, f32) {
    let k = z.odruch;
    let otrzasa = gladko(k, 0.46, 0.53) - gladko(k, 0.74, 0.84);
    (gladko(k, 0.05, 0.13) - gladko(k, 0.55, 0.86), (k * TAU * 9.0).sin() * 15.0 * otrzasa)
}

impl Zwierzak {
    /// Kosmyki dookoła głowy; `r` = promień względem całej grzywy.
    fn kosmyki(&self, p: &mut Plotno, z: &Poza, ile: usize, r: f32, faza: f32, farba: u32) {
        let ryk = z.trik.min(0.0).abs();
        let (jezy, kat) = strach(z);
        // Śpiący leży brodą na ziemi, a pod grzywą musi być widać kołnierz kurtki; od tyłu grzywa zakrywa kołnierz i obróżkę w całości.
        let dol = if z.tyl > 0.5 && (z.stroj.kurtka || z.stroj.szyja) { 72.0 } else { lerp(if z.stroj.kurtka { 50.0 } else { 66.0 }, 44.0, z.sen) };
        let mut o = Vec::with_capacity(ile * 2);
        for i in 0..ile * 2 {
            // Przy otrząsaniu i w tańcu grzywa zostaje w tyle za głową.
            let k = (i as f32 + faza) / ile as f32 * TAU / 2.0 - (kat + z.glowa.2) * 0.018;
            let czubek = i % 2 == 0;
            let wiatr = (z.czas * 1.8 + i as f32 * 1.3).sin() * 0.012 + (z.krok * TAU * 2.0 + k).sin() * 0.03 * z.ruch + (z.czas * 15.0 + i as f32).sin() * 0.03 * ryk;
            // Czubek jest lekko skręcony, żeby kosmyki układały się jak płomyki.
            let (s, c) = (k + if czubek { 0.10 + wiatr } else { 0.0 }).sin_cos();
            let r = r * if czubek { 1.0 + wiatr + 0.1 * ryk + 0.26 * jezy } else { 0.88 + 0.06 * jezy };
            o.push((2.0 + c * 74.0 * r, 1.0 + s * r * if s > 0.0 { dol } else { 66.0 }));
        }
        p.plama(&o, farba);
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
        let stoi: [P; 6] = [(8., 6.), (-12., 4.), (-29., -8.), (-37., -28.), (-34., -48.), (-24., -60.)];
        let spi: [P; 6] = [(10., 12.), (-6., 16.), (-21., 13.), (-32., 3.), (-33., -11.), (-24., -20.)];
        let mut o = miedzy(&stoi, &spi, z.sen.max(z.smutek * 0.8));
        for (i, q) in o.iter_mut().enumerate() {
            let i = i as f32;
            q.0 += i * (1.0 - 0.8 * z.sen) * ((z.czas * 2.0 - i * 0.5).sin() + (z.czas * 8.0 - i * 0.6).sin() * z.radosc.max(z.zlosc) + (z.krok * TAU - i * 0.6).sin() * z.ruch);
        }
        p.linia(&o, 9.5, pion(-50.0, self.futro, 10.0, ciemniej(self.futro, 0.14)));
        let (a, b) = (o[4], o[5]);
        p.przesun(b.0, b.1);
        p.obroc((b.1 - a.1).atan2(b.0 - a.0).to_degrees() + 90.0, 0.0, 0.0);
        let jezy = 1.0 + 0.6 * strach(z).0;
        p.skaluj(jezy, jezy, 0.0, 6.0);
        p.plama(&[(0., 9.), (-9., 2.), (-11., -9.), (-5., -15.), (1., -25.), (6., -15.), (11., -8.), (9., 2.)], pion(-24.0, jasniej(self.pedzel, 0.12), 8.0, self.pedzel));
    }
    fn wzor_tulowia(&self, p: &mut Plotno, z: &Poza) {
        p.elipsa(lerp(134.0, 124.0, z.sen), lerp(190.0, 213.0, z.sen), 32.0, lerp(30.0, 20.0, z.sen), self.krem);
    }
    fn uszy_tyl(&self, p: &mut Plotno, z: &Poza) {
        if let Some((zew, _, r)) = self.grzywa {
            self.kosmyki(p, z, 13, r, 0.0, zew);
        }
        let kat = (z.czas * 1.8).sin() * 1.5 + (z.krok * TAU * 2.0).cos() * 4.0 * z.ruch + (z.czas * 12.0).sin() * 3.0 * z.radosc + 22.0 * z.smutek.max(z.zlosc) + 6.0 * z.sen;
        for (x, s) in [(-38.0, -1.0), (42.0, 1.0)] {
            p.grupa(|p| {
                // Spod czapki uszy wychodzą na boki.
                let bok = if z.stroj.czapka { 6.0 } else { 0.0 };
                // Najeżona grzywa wypycha uszy.
                let jezy = if self.grzywa.is_some() { strach(z).0 } else { 0.0 };
                p.przesun(x + (bok + 9.0 * jezy) * s, -32.0 + bok - 9.0 * jezy);
                p.skaluj(s, 1.0, 0.0, 0.0);
                p.obroc(kat + bok * 2.0, -6.0, 14.0);
                let brzeg = if self.grzywa.is_some() {
                    ciemniej(self.futro, 0.18)
                } else {
                    p.skaluj(0.92, 0.92, -8.0, 14.0);
                    miks(self.futro, self.pedzel, 0.75)
                };
                p.elipsa(4.0, -9.0, 18.0, 18.0, pion(-26.0, brzeg, 8.0, self.futro));
                if z.tyl < 0.5 {
                    p.elipsa(3.0, -6.0, 11.0, 11.5, self.srodek_ucha);
                }
            });
        }
        if let Some((_, wew, r)) = self.grzywa {
            self.kosmyki(p, z, 12, r * 0.87, 1.0, wew);
        }
    }
    fn wzor_glowy(&self, p: &mut Plotno, _z: &Poza) {
        // Jasny, szeroki grzbiet nosa odróżnia lwa od kota.
        p.plama(&[(8., -30.), (15., -10.), (18., 12.), (8., 20.), (-2., 12.), (1., -10.)], alfa(jasniej(self.futro, 0.5), 0.6));
        if self.grzywa.is_none() {
            // Bez grzywy: jasne plamy nad oczami i cętki, które mają prawdziwe lwiątka.
            for x in [-16.0, 32.0] {
                p.elipsa(x, -2.0, 14.0, 17.0, alfa(self.krem, 0.6));
            }
            for (x, y) in [(-22., -31.), (-9., -36.), (-3., -26.), (19., -26.), (25., -36.), (38., -31.), (8., -41.)] {
                p.elipsa(x, y, 3.6, 2.8, alfa(self.pedzel, 0.35));
            }
        }
        for x in [-11.0, 27.0] {
            p.elipsa(x, 32.0, 27.0, 19.0, self.krem);
        }
    }
    fn kolor_powieki(&self) -> Option<u32> {
        self.grzywa.is_none().then_some(self.futro)
    }
    fn pyszczek(&self, p: &mut Plotno, z: &Poza) {
        if let Some(k) = self.oczy {
            super::kot::oczy(p, self.oczy(), z, [k; 2], CIEMNY, CIEMNY);
        }
        for x in [-9.0, 25.0] {
            for (dx, dy) in [(-6., 0.), (0., 4.), (6., 0.)] {
                p.elipsa(x + dx, 27.0 + dy, 1.5, 1.5, alfa(self.nos, 0.55));
            }
        }
        p.grupa(|p| {
            // Ryk nie mieści się w zwykłej buzi.
            let ryk = 1.0 + 0.35 * z.trik.min(0.0).abs();
            p.skaluj(ryk, ryk, 8.0, 18.0);
            usmiech(p, 8.0, 21.0, z);
        });
        p.plama(&[(-2., 12.5), (8., 10.5), (18., 12.5), (15., 18.5), (8., 23.), (1., 18.5)], self.nos);
        p.elipsa(5.0, 13.8, 3.2, 1.6, alfa(0xFFFFFF, 0.65));
    }
    fn uszy_przod(&self, p: &mut Plotno, z: &Poza) {
        if let (Some((zew, wew, _)), true) = (self.grzywa, z.tyl < 0.5) {
            // Czuprynka nad czołem.
            let w = (z.czas * 1.8).sin() * 1.2 + (z.krok * TAU * 2.0).sin() * 2.0 * z.ruch;
            p.plama(&[(-26., -40.), (-20. + w, -25.), (-9., -34.), (-1. + w, -17.), (8., -33.), (19. + w, -22.), (22., -34.), (32., -38.), (18., -54.), (-10., -56.)], pion(-54.0, zew, -20.0, wew));
        }
    }

    fn sztuczka(&self) -> (&'static str, f32) {
        ("Wielki ryk", 3.6)
    }
    fn calosc(&self, p: &mut Plotno, z: &Poza) -> bool {
        let t = z.trik;
        if t <= 0.0 {
            return false;
        }
        // Najpierw wychodzi tylko pisk, potem głęboki wdech i prawdziwy ryk.
        let mniej = gladko(t, 0.0, 0.1) - gladko(t, 0.92, 1.0);
        let pisk = gladko(t, 0.14, 0.18) - gladko(t, 0.24, 0.29);
        let wdech = gladko(t, 0.4, 0.54) - gladko(t, 0.54, 0.58);
        let ryk = gladko(t, 0.55, 0.59) - gladko(t, 0.8, 0.85);
        let duma = gladko(t, 0.83, 0.87) * (1.0 - gladko(t, 0.95, 1.0));
        let mrug = 1.0 - ((t - 0.34).abs() / 0.02).min(1.0);
        p.grupa(|p| {
            p.przesun(-2.0 * wdech + 4.0 * ryk + (t * 260.0).sin() * 1.3 * ryk, 0.0);
            p.skaluj(1.0 + 0.03 * ryk, 1.0 + 0.06 * wdech - 0.04 * ryk, OS, ZIEMIA);
            p.obroc(-5.0 * wdech + 5.0 * ryk, OS, ZIEMIA);
            // Ujemny `trik` to siła ryku: nadyma grzywę i powiększa buzię, a sztuczka nie zaczyna się od nowa.
            rysuj(p, self, &Poza {
                trik: -ryk,
                ruch: 0.0,
                siad: lerp(z.siad, 1.0 - gladko(t, 0.36, 0.46), mniej),
                sen: z.sen * (1.0 - mniej),
                pysk: z.pysk.max(0.22 * pisk + ryk),
                zlosc: z.zlosc.max(0.75 * ryk),
                radosc: z.radosc.max(duma),
                mrug: mrug.max(z.mrug),
                patrz: lerp_p(z.patrz, (0.4, -0.5 * wdech), mniej),
                ..*z
            });
        });
        let fala = |p: &mut Plotno, r: f32, kat: f32, w: f32| {
            let l = [-1.0, -0.5, 0.0, 0.5, 1.0].map(|i: f32| {
                let (s, c) = (i * kat - 0.12).sin_cos();
                (136.0 + c * r, 126.0 + s * r)
            });
            p.linia(&l, w, 0xFFB638);
        };
        if pisk > 0.1 {
            fala(p, 90.0, 0.14, 5.0 * pisk);
        }
        for i in 0..3 {
            let f = (t * 13.0 + i as f32 / 3.0).fract();
            let sila = ryk * (f * 5.0).min(1.0) * ((1.0 - f) * 3.0).min(1.0);
            if sila > 0.1 {
                fala(p, 92.0 + 46.0 * f, 0.34 + 0.16 * f, 7.5 * sila);
            }
        }
        true
    }

    fn odruch(&self) -> (&'static str, f32) {
        ("Jeży grzywę", 2.8)
    }
    fn ruch_odruchu(&self, k: f32, z: &mut Poza) -> Uklad {
        // Podskakuje ze strachu, zastyga najeżony, otrząsa się i siada dumny, że nic się nie stało.
        let lot = ((k - 0.07) / 0.2).clamp(0.0, 1.0);
        let przysiad = gladko(k, 0.0, 0.05) - gladko(k, 0.06, 0.09);
        let klap = gladko(k, 0.25, 0.28) - gladko(k, 0.29, 0.36);
        let zamarl = gladko(k, 0.1, 0.14) - gladko(k, 0.44, 0.5);
        z.pysk = 0.6 * (gladko(k, 0.06, 0.1) - gladko(k, 0.26, 0.32));
        z.patrz = (0.9 * zamarl * ((k - 0.27) * 24.0).sin(), -0.3 * zamarl);
        z.radosc = gladko(k, 0.47, 0.5);
        z.siad = gladko(k, 0.72, 0.82);
        Uklad { lot: 150.0 * lot * (1.0 - lot), obrot: (k * 190.0).sin() * 1.2 * zamarl, sx: 1.0 + 0.07 * (przysiad + klap), sy: 1.0 - 0.13 * (przysiad + klap), ..Default::default() }
    }
    fn uklad_glowy(&self, z: &Poza) -> Uklad {
        Uklad { obrot: strach(z).1, ..Default::default() }
    }

    fn tyl_tulowia(&self, p: &mut Plotno, _z: &Poza) {
        // Jaśniejsze boki i ciemniejszy grzbiet.
        p.plama(&[(110., 110.), (124., 130.), (123., 170.), (110., 212.), (97., 170.), (96., 130.)], alfa(self.pedzel, 0.22));
        if self.grzywa.is_none() {
            for (x, y) in [(86., 150.), (134., 150.), (78., 168.), (142., 168.), (90., 178.), (130., 178.), (82., 194.), (138., 194.)] {
                p.elipsa(x, y, 4.2, 3.4, alfa(self.pedzel, 0.3));
            }
        }
    }
    fn tyl_glowy(&self, p: &mut Plotno, _z: &Poza) {
        if self.grzywa.is_none() {
            for (x, y) in [(0., -36.), (16., -30.), (-16., -30.), (7., -20.), (-8., -20.), (28., -18.), (-28., -18.), (0., -7.), (17., -8.), (-17., -8.)] {
                p.elipsa(x, y, 3.8, 3.0, alfa(self.pedzel, 0.32));
            }
        }
    }
    /// Od tyłu grzywa zasłania całą głowę: kosmyki rosną od czubka na zewnątrz.
    fn tyl_uszu(&self, p: &mut Plotno, z: &Poza) {
        let Some((zew, wew, r)) = self.grzywa else { return };
        for (i, (ile, d)) in [(12, 0.92), (11, 0.7), (9, 0.5), (7, 0.3)].into_iter().enumerate() {
            let i = i as f32;
            p.przesun(0.0, -3.0 * i);
            self.kosmyki(p, z, ile, r * d, i * 0.7 + 1.0, miks(zew, jasniej(wew, 0.16), 0.55 + 0.15 * i));
        }
    }
    /// Siedzi i macha grzywą jak na koncercie rockowym, potem wstaje, kręci nią kółka i kończy rykiem.
    fn ruch_tanca(&self, b: f32, z: &mut Poza) -> Option<Uklad> {
        let (bum, bok, t) = (bum(b), na_boki(b), b.rem_euclid(8.0));
        let kreci = gladko(t, 3.6, 4.1) - gladko(t, 7.5, 8.0);
        let ryk = gladko(t, 6.6, 6.95) - gladko(t, 7.4, 7.7);
        let wir = (b * TAU / 2.0).sin();
        z.siad = 1.0 - kreci;
        z.radosc = 1.0;
        z.pysk = (0.3 * bum).max(ryk);
        z.glowa = (8.0 * bok * kreci, lerp(13.0 * bum - 3.0, 6.0 * wir - 5.0 * ryk, kreci), lerp(13.0 * bum - 4.0, 12.0 * bok, kreci));
        z.merda = 15.0 * bok;
        Some(Uklad { obrot: lerp(1.5 * bum, 2.0 * bok, kreci), sy: 1.0 - 0.03 * bum + 0.03 * ryk, ..Default::default() })
    }

    fn domek(&self) -> &'static str {
        "jaskinia w skale"
    }
    fn w_domku(&self) -> P {
        (-10.0, -5.0)
    }
    fn domek_tyl(&self, p: &mut Plotno, _czas: f32) {
        p.plama(&[(44., 212.), (42., 124.), (66., 82.), (110., 68.), (154., 82.), (178., 124.), (176., 212.)], pion(74.0, 0x6E4A42, 210.0, 0xA5744F));
        p.elipsa(110.0, 208.0, 62.0, 11.0, 0xE9BD6B);
        for (x0, x1, y) in [(66., 94., 205.), (92., 126., 210.), (124., 156., 204.)] {
            p.linia(&[(x0, y), ((x0 + x1) / 2.0, y - 3.0), (x1, y)], 2.4, 0xF8DC9A);
        }
    }
    fn domek_przod(&self, p: &mut Plotno, czas: f32) {
        const SKALA: u32 = 0xD39B6A;
        // Akacja stoi za skałą.
        let w = (czas * 1.2).sin() * 1.2;
        p.linia(&[(44., 66.), (47., 44.), (42., 22.)], 6.0, 0x8A5A42);
        p.linia(&[(47., 44.), (58., 24.)], 4.5, 0x8A5A42);
        for (x, y, rx, k) in [(44., 22., 34., 0x7FA84C), (58., 15., 25., 0x97BE5B)] {
            p.elipsa(x + w, y, rx, 9.0, k);
        }
        let skala = plama(&[(12., 214.), (15., 168.), (25., 118.), (36., 76.), (70., 56.), (120., 50.), (164., 58.), (190., 96.), (202., 150.), (214., 214.), (110., 219.)]);
        let wejscie = plama(&[(56., 216.), (52., 150.), (68., 100.), (110., 79.), (152., 100.), (168., 150.), (164., 216.), (110., 222.)]);
        p.z_otworem(&skala, &wejscie, pion(50.0, jasniej(SKALA, 0.12), 216.0, ciemniej(SKALA, 0.12)));
        // Półka, z której lew ogląda swoje królestwo.
        let polka = plama(&[(26., 78.), (40., 58.), (90., 46.), (150., 34.), (206., 26.), (222., 34.), (206., 50.), (170., 66.), (110., 76.), (60., 86.)]);
        p.wypelnij(&polka, pion(28.0, jasniej(SKALA, 0.35), 84.0, SKALA));
        p.przytnij(&polka, |p| p.linia(&[(30., 86.), (70., 84.), (115., 75.), (172., 64.), (214., 46.)], 9.0, alfa(ciemniej(SKALA, 0.45), 0.35)));
        for l in [&[(28., 120.), (38., 128.), (36., 146.)][..], &[(184., 112.), (180., 128.), (188., 142.)], &[(24., 178.), (36., 184.)], &[(190., 180.), (180., 188.)], &[(112., 54.), (118., 62.)]] {
            p.linia(l, 3.2, alfa(ciemniej(SKALA, 0.55), 0.45));
        }
        for (x, dx, dl, k) in [(14., -7., 22., 0xC99A3F), (21., -2., 33., 0xE2B04E), (29., 5., 28., 0xC99A3F), (36., 9., 18., 0xE2B04E), (184., -8., 19., 0xE2B04E), (191., -4., 30., 0xC99A3F), (199., 2., 34., 0xE2B04E), (206., 6., 21., 0xC99A3F)] {
            p.plama(&[(x - 4.5, 216.), (x - 3.0 + dx * 0.3, 216.0 - dl * 0.6), (x + dx + w, 216.0 - dl), (x + 3.0 + dx * 0.4, 216.0 - dl * 0.55), (x + 4.5, 216.)], k);
        }
    }
}

/// Odmiany do wyboru w oknie; pierwsza jest domyślna.
pub const ODMIANY: &[super::Odmiana] = &[("Lewek", &LEWEK), ("Lwica", &LWICA), ("Biały lew", &BIALY), ("Ciemnogrzywy", &CIEMNOGRZYWY)];

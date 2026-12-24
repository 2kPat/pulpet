use crate::{plotno::*, ptak::{self, gorka, od}, szkielet::*, tyl::{piorka, Je}};

const POMARANCZ: u32 = 0xFF9A3C;
const BIEL: u32 = 0xFFF9F0;

/// Jak bardzo leży na brzuchu w trakcie ślizgu.
fn lezy(t: f32) -> f32 {
    od(t, 0.16, 0.34) * (1.0 - od(t, 0.74, 0.92))
}

pub struct Pingwin {
    futro: u32,
    lapki: u32,
    dziob: u32,
    /// Góra brzucha i wysokość, na której przechodzi w dolny kolor.
    brzuch: (u32, f32, u32),
    /// Piórka na czubku: kąt i długość.
    czub: &'static [(f32, f32)],
    glowa: fn(&mut Plotno, &Poza),
    /// Pióropusze nad oczami.
    brwi: Option<u32>,
    /// Co z barw twarzy widać od tyłu po bokach głowy.
    boki: fn(&mut Plotno),
}
impl Postac for Pingwin {
    fn futro(&self) -> u32 {
        self.futro
    }
    fn lapki(&self) -> u32 {
        self.lapki
    }
    fn ptak(&self) -> bool {
        true
    }
    fn skrzydla(&self) -> u32 {
        self.futro()
    }
    fn ogon(&self, p: &mut Plotno, z: &Poza) {
        p.obroc(rytm(z.czas, 3.0, 14.0, z.radosc, 0.0) * lerp(4.0, 14.0, z.radosc) * (1.0 - z.sen * 0.8), 0.0, 0.0);
        p.plama(&[(6., -8.), (-8., -6.), (-17., 2.), (-8., 8.), (6., 10.)], ciemniej(self.futro(), 0.1));
    }
    fn wzor_tulowia(&self, p: &mut Plotno, z: &Poza) {
        let y = lerp(180.0, 192.0, z.sen);
        p.elipsa(114.0, y, 32.0, 36.0, pion(150.0, self.brzuch.0, self.brzuch.1, self.brzuch.2));
    }
    fn uszy_tyl(&self, p: &mut Plotno, z: &Poza) {
        if z.tyl > 0.5 {
            self.pioropusze(p, z, [(-14.0, -1.0), (14.0, 1.0)]);
        }
        // Piórka na czubku kładą się w smutku i w biegu.
        let m = (z.czas * 2.1).sin() * 3.0 - (12.0 * z.ruch).min(18.0) - 22.0 * z.smutek - 10.0 * z.sen;
        for (kat, h) in self.czub.iter().copied() {
            p.grupa(|p| {
                p.przesun(1.0, -42.0);
                p.obroc(kat + m, 0.0, 0.0);
                p.linia(&[(0., 4.), (0., -h * 0.5), (2., -h)], 7.0, self.futro());
            });
        }
    }
    fn wzor_glowy(&self, p: &mut Plotno, z: &Poza) {
        (self.glowa)(p, z);
    }
    fn uszy_przod(&self, p: &mut Plotno, z: &Poza) {
        if z.tyl < 0.5 {
            self.pioropusze(p, z, [(-3.0, -1.0), (19.0, 1.0)]);
        }
    }
    fn je_popcorn(&self) -> Je {
        Je::Lapka
    }
    fn tyl_tulowia(&self, p: &mut Plotno, _z: &Poza) {
        piorka(p, (110.0, 148.0), 5, alfa(jasniej(self.futro, 0.35), 0.35));
    }
    fn tyl_glowy(&self, p: &mut Plotno, _z: &Poza) {
        (self.boki)(p);
    }
    /// Kołysze się z nogi na nogę z rozłożonymi skrzydłami, a potem stepuje i dostojnie kiwa głową.
    fn ruch_tanca(&self, b: f32, z: &mut Poza) -> Option<Uklad> {
        let (bum, bok, step) = (bum(b), na_boki(b), druga_czesc(b));
        z.slupek = 1.0;
        z.lapki = (lerp(0.7 + 0.12 * bok, 0.24 + 0.1 * bum, step), lerp(0.7 - 0.12 * bok, 0.24 + 0.1 * bum, step));
        (z.ruch, z.krok) = (0.9 * step, b.rem_euclid(1.0).max(0.001));
        z.radosc = 1.0 - step;
        z.glowa = (0.0, 7.0 * bum * step, lerp(-6.0 * bok, 5.0 * bok, step));
        z.merda = 14.0 * bok;
        // Przechyla się nad jedną stopą, więc druga odrywa się od ziemi.
        let obrot = lerp(11.0, 2.0, step) * bok;
        let s = obrot.to_radians().sin();
        Some(Uklad { dx: 60.0 * s, lot: 16.0 * s.abs(), obrot, sy: 1.0 - 0.03 * bum * step, ..Default::default() })
    }
    fn kolor_powieki(&self) -> Option<u32> {
        // Skalny ma czerwone obwódki, które myliłyby odczyt z obrazka.
        self.brwi.map(|_| BIEL)
    }
    fn pyszczek(&self, p: &mut Plotno, z: &Poza) {
        ptak::dziob(p, 11.0, 12.0, self.dziob, z);
    }

    fn sztuczka(&self) -> (&'static str, f32) {
        ("Ślizg na brzuchu", 2.4)
    }
    fn uklad_glowy(&self, z: &Poza) -> Uklad {
        // Tułów leży, a głowa patrzy prosto.
        let l = lezy(z.trik);
        Uklad { dx: -14.0 * l, obrot: -80.0 * l, ..Uklad::default() }
    }
    fn calosc(&self, p: &mut Plotno, z: &Poza) -> bool {
        let t = z.trik;
        if t <= 0.0 {
            let k = z.odruch;
            let s = od(k, 0.05, 0.13) * (1.0 - od(k, 0.86, 0.98));
            if s <= 0.0 {
                return false;
            }
            // Śnieżek sypie się spod drepczących stópek.
            let pedzi = panika(k);
            for i in 0..8 {
                let f = (k * 8.0 + i as f32 * 0.29).fract();
                let r = 7.0 * pedzi * (f * std::f32::consts::PI).sin();
                p.elipsa(84.0 + (i % 3) as f32 * 12.0 - f * 58.0, 207.0 - (f * std::f32::consts::PI).sin() * (6.0 + (i % 4) as f32 * 6.0), r, r, if i % 2 == 0 { 0xFFFFFF } else { 0xCBEBFA });
            }
            let [a, b] = ptak::skrzydla(z);
            let kat = 84.0 + 17.0 * (k * 64.0).sin();
            ptak::cialo_ze_skrzydlami(p, self, z, [lerp(a, kat, s), lerp(b, kat - 6.0, s)]);
            return true;
        }
        let l = lezy(t);
        let przysiad = gorka(t, 0.0, 0.18) + 0.7 * gorka(t, 0.9, 1.0);
        let dx = -24.0 * od(t, 0.02, 0.32) + 44.0 * od(t, 0.3, 0.72) - 20.0 * od(t, 0.74, 0.96);
        let pedzi = gorka(t, 0.3, 0.76);
        p.elipsa(114.0 + dx, 208.0, 80.0 * l, 6.0 * l, 0xBFE6F7);
        for (x, y, d) in [(36., 150., 26.), (26., 168., 30.), (38., 186., 24.)] {
            p.linia(&[(x + dx * 0.4 - 6.0, y), (x + dx * 0.4 - 6.0 + d * pedzi, y)], 4.0, alfa(0xBFE6F7, pedzi));
        }
        p.grupa(|p| {
            Uklad { dx, lot: 16.0 * (gorka(t, 0.14, 0.36) + gorka(t, 0.74, 0.92)) - 21.0 * l, obrot: 80.0 * l - 9.0 * przysiad, sx: 1.0 + 0.05 * przysiad, sy: 1.0 - 0.11 * przysiad }.zastosuj(p);
            let [a, b] = ptak::skrzydla(z);
            let plynie = 34.0 + (z.czas * 14.0).sin() * 12.0;
            ptak::cialo_ze_skrzydlami(p, self, &Poza { radosc: z.radosc.max(l), ..*z }, [lerp(a, plynie, l), lerp(b, -4.0, l)]);
        });
        // Śnieg tryska spod brzucha.
        for i in 0..7 {
            let f = (z.czas * 2.2 + i as f32 * 0.37).fract();
            let (x, y) = (66.0 + i as f32 * 3.0 - f * 32.0, 206.0 - (f * std::f32::consts::PI).sin() * (8.0 + (i % 3) as f32 * 8.0));
            let r = 7.5 * pedzi * (1.0 - f * 0.6);
            p.elipsa(x + dx, y, r, r, if i % 2 == 0 { 0xFFFFFF } else { 0xCBEBFA });
        }
        true
    }

    fn odruch(&self) -> (&'static str, f32) {
        ("Biegnie w miejscu", 2.6)
    }
    fn ruch_odruchu(&self, k: f32, z: &mut Poza) -> Uklad {
        // Przysiad, podskok ze strachu, drobny bieg i chwiejne hamowanie.
        let b = panika(k);
        z.ruch = 1.2 * b;
        z.krok = (k * 10.0).fract();
        z.pysk = 0.75 * od(k, 0.08, 0.14) * (1.0 - od(k, 0.76, 0.9));
        z.patrz = (0.7 * (k * 14.0).sin() * b, -0.2 * b);
        let (zamach, stop) = (gorka(k, 0.0, 0.13), gorka(k, 0.78, 0.94));
        Uklad {
            dx: 5.0 * b * (k * 19.0).sin(),
            lot: 15.0 * gorka(k, 0.09, 0.22),
            obrot: 7.0 * b - 9.0 * stop + 4.0 * gorka(k, 0.92, 1.0),
            sx: 1.0 + 0.06 * zamach - 0.04 * gorka(k, 0.09, 0.2),
            sy: 1.0 - 0.11 * zamach + 0.06 * gorka(k, 0.09, 0.2),
        }
    }

    fn domek(&self) -> &'static str {
        "igloo"
    }
    fn w_domku(&self) -> P {
        (-6.0, -3.0)
    }
    fn domek_tyl(&self, p: &mut Plotno, _czas: f32) {
        p.wypelnij(&plama(&[(48., 212.), (50., 130.), (110., 92.), (170., 130.), (172., 212.)]), pion(100.0, 0x2F4E7C, 210.0, 0x5C8FC0));
        p.elipsa(110.0, 212.0, 58.0, 13.0, 0xEAF8FF);
    }
    fn domek_przod(&self, p: &mut Plotno, czas: f32) {
        const LOD: u32 = 0xD8F0FB;
        const SPOINA: u32 = 0x9CCBE4;
        let kopula = plama(&[(18., 212.), (20., 160.), (44., 104.), (84., 72.), (136., 72.), (176., 104.), (200., 160.), (202., 212.), (110., 216.)]);
        let wejscie = plama(&[(66., 210.), (62., 160.), (76., 124.), (110., 108.), (144., 124.), (158., 160.), (154., 210.), (110., 213.)]);
        p.z_otworem(&kopula, &wejscie, pion(70.0, 0xF7FDFF, 214.0, 0xBFE2F4));
        p.przytnij(&kopula, |p| {
            for (l, s, y) in [(18., 62., 178.), (26., 64., 144.), (44., 84., 110.)] {
                p.linia(&[(l, y + 2.0), (s, y - 2.0)], 3.0, SPOINA);
                p.linia(&[(220.0 - l, y + 2.0), (220.0 - s, y - 2.0)], 3.0, SPOINA);
            }
            p.linia(&[(66., 92.), (110., 86.), (154., 92.)], 3.0, SPOINA);
            for (x, y0, y1) in [(42., 178., 212.), (178., 178., 212.), (52., 144., 176.), (168., 144., 176.), (58., 112., 142.), (162., 112., 142.), (92., 72., 86.), (128., 72., 86.)] {
                p.linia(&[(x, y0), (x, y1)], 3.0, SPOINA);
            }
        });
        // Obramowanie wejścia z grubych bloków lodu.
        let luk = [(64., 210.), (62., 160.), (76., 124.), (110., 108.), (144., 124.), (158., 160.), (156., 210.)];
        p.linia(&luk, 15.0, SPOINA);
        p.linia(&luk, 11.0, LOD);
        p.linia(&[(44., 128.), (60., 106.), (82., 92.)], 5.0, alfa(0xFFFFFF, 0.9));
        p.linia(&[(56., 214.), (110., 216.), (164., 214.)], 7.0, 0xFFFFFF);
        // Zaspy po bokach i czerwona chorągiewka.
        for (x, r) in [(28., 20.), (52., 13.), (192., 20.), (168., 13.)] {
            p.elipsa(x, 212.0, r, r * 0.55, 0xFFFFFF);
        }
        p.linia(&[(110., 72.), (110., 34.)], 4.5, 0xB9713F);
        let f = (czas * 3.0).sin() * 3.0;
        p.plama(&[(111., 35.), (124., 34. + f), (140., 41. + f), (124., 49. + f * 0.5), (111., 52.)], 0xF25353);
    }
}

impl Pingwin {
    fn pioropusze(&self, p: &mut Plotno, z: &Poza, nasady: [P; 2]) {
        let Some(k) = self.brwi else { return };
        // Końce pióropuszy podskakują w kroku i opadają w smutku.
        let m = (z.czas * 2.1 - 0.6).sin() * 2.0 + (z.krok * std::f32::consts::TAU * 2.0).sin() * 3.0 * z.ruch - 7.0 * z.radosc + 10.0 * z.smutek + 3.0 * z.sen;
        for (x, s) in nasady {
            for (d, y, c) in [(47.0, 20.0, 0.18), (57.0, 11.0, 0.09), (61.0, -2.0, 0.0)] {
                // W ślizgu pęd powietrza kładzie pióra bliżej głowy.
                let d = d * (1.0 - 0.3 * lezy(z.trik));
                let q = |a: f32, b: f32| (x + s * a, b);
                p.plama(&[q(0.0, -19.0), q(18.0, -28.0), q(d * 0.72, -25.0 + y * 0.35 + m * 0.4), q(d, -12.0 + y + m), q(d * 0.66, -16.0 + y * 0.5 + m * 0.4), q(18.0, -19.0)], ciemniej(k, c));
            }
        }
    }
}

/// Odruch: jak mocno drepcze.
fn panika(k: f32) -> f32 {
    od(k, 0.18, 0.26) * (1.0 - od(k, 0.74, 0.84))
}

/// Serce: dwa płaty nad oczami, wcięcie na czole, zwężenie ku brodzie.
fn serce_na_twarzy(p: &mut Plotno, k: u32) {
    p.plama(&[(8., -14.), (20., -27.), (38., -25.), (49., -5.), (46., 20.), (30., 40.), (8., 50.), (-14., 40.), (-32., 20.), (-35., -5.), (-23., -25.), (-4., -27.)], k);
}

const ADELI: Pingwin = Pingwin {
    futro: 0x3C4562,
    lapki: POMARANCZ,
    dziob: POMARANCZ,
    brzuch: (BIEL, 210.0, 0xF1E4DA),
    czub: &[(-24.0, 15.0), (22.0, 14.0), (0.0, 20.0)],
    glowa: |p, _| serce_na_twarzy(p, BIEL),
    brwi: None,
    boki: |_| {},
};
/// Pomarańczowe plamy za oczami cesarskiego.
fn ucha(p: &mut Plotno, x: [f32; 2]) {
    for (x, k) in [(x[0], -10.), (x[1], 10.)] {
        p.grupa(|p| {
            p.obroc(k, x, 20.0);
            p.plama(&[(x, -8.), (x + 11., 4.), (x + 12., 22.), (x, 44.), (x - 12., 22.), (x - 11., 4.)], pion(-8.0, 0xFF9A2E, 40.0, 0xFFDD62));
        });
    }
}
const CESARSKI: Pingwin = Pingwin {
    futro: 0x363B50,
    lapki: 0x5A5668,
    dziob: 0x5A5668,
    brzuch: (0xFFC94A, 182.0, BIEL),
    czub: &[],
    glowa: |p, _| {
        serce_na_twarzy(p, BIEL);
        ucha(p, [-37.0, 53.0]);
    },
    boki: |p| ucha(p, [-46.0, 46.0]),
    ..ADELI
};
const SKALNY: Pingwin = Pingwin {
    lapki: 0xF7A6A0,
    dziob: 0xF0603C,
    czub: &[(-46.0, 20.0), (30.0, 20.0), (-26.0, 27.0), (12.0, 26.0), (-7.0, 30.0)],
    glowa: |p, z| {
        serce_na_twarzy(p, BIEL);
        ptak::teczowka(p, [(-15.0, 7.5), (31.0, 7.5)], z, 0xE4574F);
    },
    brwi: Some(0xFFD93B),
    ..ADELI
};
const MASKOWY: Pingwin = Pingwin {
    futro: 0x353A4C,
    lapki: 0xF5A79A,
    dziob: 0x4A4552,
    czub: &[],
    boki: |p| [-54.0, 54.0].into_iter().for_each(|x| p.elipsa(x, 20.0, 11.0, 24.0, BIEL)),
    glowa: |p, _| {
        p.plama(&[(8., -12.), (26., -17.), (46., -10.), (64., 8.), (64., 60.), (8., 70.), (-60., 60.), (-60., 14.), (-34., -8.), (-14., -17.)], BIEL);
        p.linia(&[(-45., 0.), (-42., 12.), (-33., 26.), (-14., 37.), (8., 40.5), (30., 37.), (46., 26.), (51., 12.), (51., -2.)], 3.0, 0x353A4C);
    },
    ..ADELI
};
const MALY: Pingwin = Pingwin {
    futro: 0x5B8AD2,
    lapki: 0xF8BFB0,
    dziob: 0x4A4F66,
    czub: &[],
    boki: |p| [-46.0, 46.0].into_iter().for_each(|x| p.elipsa(x, 36.0, 13.0, 14.0, BIEL)),
    glowa: |p, z| {
        p.plama(&[(8., 24.), (30., 20.), (62., 26.), (62., 60.), (8., 70.), (-60., 60.), (-56., 30.), (-20., 20.)], BIEL);
        ptak::teczowka(p, [(-15.0, 7.5), (31.0, 7.5)], z, 0xDDEBF5);
    },
    ..ADELI
};

pub const ODMIANY: &[super::Odmiana] =
    &[("Adeli", &ADELI), ("Cesarski", &CESARSKI), ("Skalny", &SKALNY), ("Maskowy", &MASKOWY), ("Mały niebieski", &MALY)];

use super::{
    smok::w_pozie,
    tygrys::{gladko, pasek},
};
use crate::{plotno::*, szkielet::*};
use std::f32::consts::{PI, TAU};

const PIASEK: u32 = 0xEDBE7C;

/// Umaszczenie: jeden rysunek, różne kolory.
pub struct Zwierzak {
    futro: u32,
    lapki: u32,
    /// Policzki, brzuszek i włoski w uszach.
    krem: u32,
    grzbiet: u32,
    czubek_ogona: u32,
}

const PIASKOWY: Zwierzak = Zwierzak { futro: 0xF6D6A2, lapki: 0xFFF1DC, krem: 0xFFF8EC, grzbiet: 0xE3B476, czubek_ogona: 0x6B4A3E };
const JASNY: Zwierzak = Zwierzak { futro: 0xFCEFD9, lapki: 0xFFFBF4, krem: 0xFFFFFF, grzbiet: 0xEFD9B8, czubek_ogona: 0xA98668 };
const RUDAWY: Zwierzak = Zwierzak { futro: 0xEBA871, lapki: 0xFFE9D2, krem: 0xFFF4E6, grzbiet: 0xCB7F4C, czubek_ogona: 0x4F3636 };

/// Jak płasko leży w odruchu: 0 = stoi, 1 = przywarł do piasku.
fn plask(k: f32) -> f32 {
    gladko(0.34, 0.4, k) * (1.0 - gladko(0.76, 0.88, k))
}

impl Postac for Zwierzak {
    fn futro(&self) -> u32 {
        self.futro
    }
    fn lapki(&self) -> u32 {
        self.lapki
    }
    fn ogon(&self, p: &mut Plotno, z: &Poza) {
        let m = rytm(z.czas, 2.4, 10.0, z.radosc, 0.0) * lerp(4.0, 9.0, z.radosc) * (1.0 - 0.85 * z.sen) + ((z.krok - 0.2) * TAU).sin() * 6.0 * z.ruch;
        p.obroc(m - 12.0 * z.smutek - 6.0 * z.zlosc, 0.0, 0.0);
        let stoi: [P; 9] = [(9., 7.), (-10., 14.), (-30., 9.), (-44., -8.), (-46., -28.), (-37., -42.), (-25., -27.), (-14., -10.), (4., -8.)];
        let spi: [P; 9] = [(10., 14.), (-10., 17.), (-26., 11.), (-33., -4.), (-26., -20.), (-9., -29.), (0., -22.), (2., -12.), (12., -4.)];
        let kita = plama(&miedzy(&stoi, &spi, z.sen.max(z.smutek * 0.5)));
        p.wypelnij(&kita, pion(-40.0, jasniej(self.futro, 0.12), 16.0, ciemniej(self.futro, 0.08)));
        p.przytnij(&kita, |p| {
            let c = lerp_p((-43., -40.), (-6., -34.), z.sen.max(z.smutek * 0.5));
            p.elipsa(c.0, c.1, 19.0, 17.0, self.czubek_ogona);
        });
    }
    fn wzor_tulowia(&self, p: &mut Plotno, z: &Poza) {
        let g = w_pozie(z, [(92., 138.), (80., 158.), (78., 160.), (84., 148.)]);
        p.elipsa(g.0, g.1, 34.0, 13.0, alfa(self.grzbiet, 0.7));
        let (x, y) = w_pozie(z, [(128., 194.), (130., 184.), (122., 212.), (130., 176.)]);
        let (rx, ry) = w_pozie(z, [(38., 26.), (28., 34.), (42., 20.), (25., 38.)]);
        p.elipsa(x, y, rx, ry, self.krem);
    }
    /// Głowa trochę niżej i mniejsza, żeby zmieściły się uszy.
    fn uklad_glowy(&self, z: &Poza) -> Uklad {
        let t = -z.trik;
        let nasluch = gladko(0.0, 0.12, t) * (1.0 - gladko(0.86, 1.0, t));
        Uklad { lot: -8.0, sx: 0.92, sy: 0.92, obrot: (t * 13.0).sin() * 5.0 * nasluch, ..Default::default() }
    }
    fn uszy_tyl(&self, p: &mut Plotno, z: &Poza) {
        let t = -z.trik;
        let radar = gladko(0.0, 0.1, t) * (1.0 - gladko(0.84, 0.96, t));
        let plasko = plask(z.odruch);
        // Co kilka sekund ucho samo łapie jakiś szmer.
        let strzyg = (z.czas * 0.8).sin().max(0.0).powi(20) * (z.czas * 22.0).sin() * 6.0 * (1.0 - z.sen);
        let czapka = if z.stroj.czapka { 1.0 } else { 0.0 };
        for (x, s) in [(-27.0, -1.0), (33.0, 1.0)] {
            let kiw = (z.czas * 1.6 + s).sin() * 1.5 + (z.krok * TAU * 2.0 - 0.6).sin() * 5.0 * z.ruch - 4.0 * z.radosc;
            let nastroj = 58.0 * z.smutek.max(z.zlosc * 0.55).max(plasko * 1.25).max(z.sen * 0.55);
            // Prawe ucho we śnie zostaje w górze, inaczej wyszłoby poza płótno.
            // Od tyłu, gdy nurkuje w kubełku, prawe ucho stawia prosto w górę z tego samego powodu.
            let granica = if s > 0.0 && z.tyl > 0.5 { lerp(44.0, -16.0, z.siega.0) } else if s > 0.0 { lerp(100.0, 12.0, if plasko > 0.0 { 0.22 * plasko } else { gladko(0.0, 0.2, z.sen) }) } else { 100.0 };
            // W rytm muzyki uszy na zmianę się kładą, a przy lądowaniu rozchylają.
            let taniec = z.sluchawki * (0.8 * s * z.merda + 1.6 * z.glowa.1);
            let kat = (23.0 + kiw + nastroj + 24.0 * czapka + taniec).min(granica) + if s > 0.0 { strzyg } else { 0.0 };
            // Położone ucho widać w skrócie.
            let dl = 1.0 - 0.27 * gladko(45.0, 88.0, kat);
            // Radar: każde ucho kręci się wokół własnej osi w swoim tempie.
            let fi = radar * if s < 0.0 { gladko(0.08, 0.42, t) * TAU + gladko(0.6, 0.8, t) * PI * 0.5 } else { -gladko(0.2, 0.62, t) * TAU - gladko(0.66, 0.8, t) * PI * 0.4 };
            let obrot = fi.cos();
            p.grupa(|p| {
                p.przesun(x + 9.0 * s * czapka, -22.0 + 7.0 * czapka);
                // Od tyłu głowa ma zwykłą wielkość i jest wyżej, więc to uszy muszą być mniejsze.
                let w = 1.0 - 0.14 * z.tyl;
                p.skaluj(s * w, w, 0.0, 12.0);
                p.obroc(kat, 0.0, 0.0);
                p.skaluj(obrot.abs().max(0.3), dl * (1.0 + 0.04 * radar), 0.0, 0.0);
                let ucho = plama(&[(-20., 10.), (-29., -20.), (-25., -50.), (-9., -76.), (2., -79.), (16., -56.), (23., -24.), (20., 10.), (0., 16.)]);
                p.wypelnij(&ucho, pion(-78.0, miks(self.futro, self.grzbiet, 0.55), 6.0, self.futro));
                if obrot > 0.0 && z.tyl < 0.5 {
                    p.plama(&[(-12., 8.), (-20., -19.), (-18., -45.), (-6., -66.), (0., -67.), (10., -47.), (15., -20.), (12., 8.)], pion(-64.0, 0xF4A9A6, 6.0, 0xFFD9CF));
                    // Włoski u nasady.
                    for (a, b) in [((-15., 4.), (-13., -34.)), ((-9., 10.), (-4., -20.)), ((13., 6.), (8., -24.))] {
                        pasek(p, [a, lerp_p(a, b, 0.5), b], 6.5, self.krem);
                    }
                }
            });
        }
    }
    fn wzor_glowy(&self, p: &mut Plotno, _z: &Poza) {
        p.plama(&[(8., 10.), (-6., 15.), (-24., 15.), (-44., 6.), (-66., 6.), (-56., 46.), (-16., 58.), (8., 60.), (32., 58.), (70., 46.), (72., 6.), (58., 6.), (40., 15.), (22., 15.)], self.krem);
        for x in [-15.0, 31.0] {
            p.elipsa(x, -11.0, 9.5, 5.5, miks(self.krem, self.futro, 0.25));
        }
        // Ciemne smugi od oczu do noska i delikatna strzałka na czole.
        pasek(p, [(-3., 14.), (0., 21.), (-1., 29.)], 4.5, self.grzbiet);
        pasek(p, [(19., 14.), (16., 21.), (17., 29.)], 4.5, self.grzbiet);
        p.plama(&[(8., -50.), (16., -36.), (8., -14.), (0., -36.)], alfa(self.grzbiet, 0.55));
    }
    fn pyszczek(&self, p: &mut Plotno, z: &Poza) {
        let d = (z.czas * 1.3).sin() * 1.2 - 3.0 * z.radosc;
        for (x, k) in [(-29.0, -1.0), (45.0, 1.0)] {
            for (y, dy) in [(24.0, -3.0), (30.0, 3.0)] {
                p.linia(&[(x, y), (x + 13.0 * k, y + dy * 0.4), (x + 22.0 * k, y + dy + d)], 1.7, ciemniej(self.grzbiet, 0.35));
            }
        }
        usmiech(p, 8.0, 20.5, z);
        p.plama(&[(2., 13.5), (8., 12.), (14., 13.5), (12., 18.), (8., 21.), (4., 18.)], CIEMNY);
        p.elipsa(6.0, 14.6, 2.2, 1.2, alfa(0xFFFFFF, 0.75));
    }
    fn efekty(&self, p: &mut Plotno, z: &Poza) {
        // Fale dźwięku wpadają do uszu.
        let t = -z.trik;
        for (x, y, s, od) in [(66., 52., -1.0, 0.12), (192., 52., 1.0, 0.3), (66., 52., -1.0, 0.56), (192., 52., 1.0, 0.64)] {
            for i in 0..3 {
                let e = (t - od - i as f32 * 0.05) / 0.2;
                if (0.0..1.0).contains(&e) {
                    let r = lerp(38.0, 12.0, e);
                    let q = |a: f32| (x + s * a.cos() * r, y - a.sin() * r);
                    p.linia(&[q(-0.3), q(0.1), q(0.5), q(0.9)], 4.0 * (e * PI).sin().max(0.1), 0xFFD36E);
                }
            }
        }
        // Obłoczki piasku przy lądowaniu.
        let e = (z.odruch - 0.36) / 0.16;
        if (0.0..1.0).contains(&e) {
            for x in [-1.0, -0.62, 0.62, 1.0f32] {
                p.elipsa(112.0 + x * (56.0 + 26.0 * e), 207.0 - 8.0 * e * (1.4 - x.abs()), 9.0 * (1.0 - e), 6.5 * (1.0 - e), jasniej(PIASEK, 0.35));
            }
        }
    }

    fn sztuczka(&self) -> (&'static str, f32) {
        ("Uszy jak radary", 3.6)
    }
    fn calosc(&self, p: &mut Plotno, z: &Poza) -> bool {
        let t = z.trik;
        if t <= 0.0 || t >= 1.0 {
            return false;
        }
        let w = gladko(0.0, 0.12, t) * (1.0 - gladko(0.9, 1.0, t));
        let zerka = gladko(0.1, 0.2, t) * (1.0 - gladko(0.3, 0.4, t)) * -1.0 + gladko(0.4, 0.5, t) * (1.0 - gladko(0.7, 0.8, t));
        // Ujemny `trik` = postęp dla uszu i fal.
        rysuj(p, self, &Poza { trik: -t, siad: lerp(z.siad, 1.0, w), ruch: z.ruch * (1.0 - w), patrz: lerp_p(z.patrz, (zerka, -0.5), w), radosc: z.radosc.max(gladko(0.8, 0.86, t) * w), ..*z });
        true
    }

    fn odruch(&self) -> (&'static str, f32) {
        ("Hop i na płask", 2.6)
    }
    fn ruch_odruchu(&self, k: f32, z: &mut Poza) -> Uklad {
        // Wystrzeliwuje prosto w górę, a potem przywiera do ziemi i tylko oczy chodzą na boki.
        let zamach = gladko(0.0, 0.06, k) * (1.0 - gladko(0.08, 0.12, k));
        let u = ((k - 0.1) / 0.27).clamp(0.0, 1.0);
        let lot = (u * PI).sin();
        let lezy = plask(k);
        let uderza = 1.0 - gladko(0.0, 0.05, (k - 0.39).abs());
        z.sen = 0.48 * lezy;
        z.ruch = 1.2 * lot;
        z.krok = 0.25;
        z.pysk = 0.6 * lot;
        z.patrz = (((k - 0.42) * 17.0).sin() * lezy, -0.4 * lezy);
        z.radosc = gladko(0.84, 0.9, k);
        Uklad { lot: 48.0 * lot, sx: 1.0 + 0.06 * zamach - 0.08 * lot + 0.12 * uderza + 0.04 * lezy, sy: 1.0 - 0.12 * zamach + 0.08 * lot - 0.16 * uderza - 0.05 * lezy, ..Default::default() }
    }

    fn tyl_tulowia(&self, p: &mut Plotno, _z: &Poza) {
        p.plama(&[(110., 108.), (140., 122.), (134., 150.), (120., 176.), (110., 206.), (100., 176.), (86., 150.), (80., 122.)], alfa(self.grzbiet, 0.75));
    }
    fn tyl_glowy(&self, p: &mut Plotno, _z: &Poza) {
        p.plama(&[(0., -54.), (20., -46.), (17., -18.), (10., 12.), (0., 36.), (-10., 12.), (-17., -18.), (-20., -46.)], alfa(self.grzbiet, 0.6));
    }
    /// Siedzi i na zmianę kładzie uszy jak wskazówki metronomu, a potem wyskakuje wysoko i ląduje co drugie uderzenie.
    fn ruch_tanca(&self, b: f32, z: &mut Poza) -> Option<Uklad> {
        let (bum, bok, t) = (bum(b), na_boki(b), b.rem_euclid(8.0));
        let skacze = gladko(3.6, 4.0, t) * (1.0 - gladko(7.6, 8.0, t));
        let lot = (b * PI / 2.0).sin().abs() * skacze;
        let laduje = (1.0 - lot).powi(3) * skacze;
        z.siad = 1.0 - skacze;
        (z.ruch, z.krok) = (0.9 * lot, 0.25);
        (z.radosc, z.pysk) = (1.0, 0.2 + 0.4 * lot);
        z.glowa = (2.0 * bok, lerp(3.0 * bum, 7.0 * laduje, skacze), 7.0 * bok * (1.0 - skacze));
        z.merda = 17.0 * bok * (1.0 - 0.6 * skacze);
        Some(Uklad { lot: 30.0 * lot, obrot: 3.0 * (b * PI).sin() * skacze, sx: 1.0 + 0.06 * laduje - 0.04 * lot, sy: 1.0 - 0.1 * laduje + 0.05 * lot - 0.02 * bum * (1.0 - skacze), ..Default::default() })
    }

    fn domek(&self) -> &'static str {
        "nora w wydmie"
    }
    fn w_domku(&self) -> P {
        (-6.0, -7.0)
    }
    fn domek_tyl(&self, p: &mut Plotno, _czas: f32) {
        p.plama(&[(42., 212.), (38., 150.), (56., 98.), (110., 72.), (164., 98.), (182., 150.), (178., 212.)], pion(76.0, 0x5B3A36, 208.0, 0x94634A));
        // Kolorowy dywanik w środku.
        p.elipsa(110.0, 204.0, 64.0, 10.0, 0xC9564E);
        p.elipsa(110.0, 203.0, 54.0, 7.5, 0xF2C35A);
        p.elipsa(110.0, 202.5, 42.0, 5.2, 0x4FA3A0);
    }
    fn domek_przod(&self, p: &mut Plotno, czas: f32) {
        let wydma = plama(&[(9., 206.), (10., 176.), (20., 140.), (38., 104.), (64., 70.), (98., 46.), (134., 40.), (152., 54.), (172., 80.), (194., 116.), (208., 162.), (212., 206.), (196., 215.), (110., 217.), (24., 215.)]);
        let nora = plama(&[(48., 208.), (44., 152.), (60., 106.), (86., 82.), (112., 76.), (138., 82.), (162., 106.), (176., 152.), (172., 208.), (110., 212.)]);
        p.z_otworem(&wydma, &nora, pion(36.0, jasniej(PIASEK, 0.3), 216.0, ciemniej(PIASEK, 0.12)));
        p.obrysuj(&nora, 7.0, ciemniej(PIASEK, 0.34));
        // Fale na piasku, układane przez wiatr.
        for l in [[(74., 76.), (96., 64.), (120., 63.)], [(100., 55.), (118., 50.), (136., 53.)], [(26., 152.), (34., 146.), (41., 149.)], [(18., 182.), (28., 176.), (41., 180.)], [(178., 126.), (184., 122.), (190., 126.)], [(180., 160.), (190., 155.), (200., 160.)], [(178., 190.), (192., 184.), (206., 189.)], [(38., 124.), (45., 118.), (52., 119.)]] {
            p.linia(&l, 3.0, alfa(ciemniej(PIASEK, 0.4), 0.4));
        }
        // Róża pustyni.
        for (dx, kat, h) in [(-9., -48., 15.), (9., 46., 15.), (-4., -20., 20.), (5., 18., 20.), (0., 0., 17.)] {
            p.grupa(|p| {
                p.przesun(192.0 + dx, 213.0);
                p.obroc(kat, 0.0, 0.0);
                p.plama(&[(-7., 2.), (-8., -h * 0.6), (0., -h), (8., -h * 0.6), (7., 2.)], pion(-h, 0xFBDDC2, 0.0, 0xD79A86));
            });
        }
        // Suche trawy na wietrze.
        for (x, y, h) in [(22., 213., 26.), (38., 215., 18.), (140., 46., 15.)] {
            for (i, d) in [-0.5, -0.1, 0.25, 0.6].into_iter().enumerate() {
                let m = (czas * 1.6 + x + i as f32).sin() * 1.8;
                p.linia(&[(x + d * 6.0, y), (x + d * h * 0.5, y - h * 0.55), (x + d * h + m, y - h * (1.0 - d.abs() * 0.4))], 3.0, [0xA9B06A, 0x8D9A58][i % 2]);
            }
        }
        // Skarabeusz wędruje tam i z powrotem po grzbiecie wydmy.
        let w = (czas * 0.35).sin();
        let (x, y) = (66.0 + 13.0 * w, 69.5 - 9.5 * w);
        p.grupa(|p| {
            p.przesun(x, y - 3.0);
            p.obroc(-37.0, 0.0, 0.0);
            for i in [-1.0, 0.0, 1.0] {
                p.linia(&[(i * 3.6, 0.0), (i * 4.6 + (czas * 9.0 + i * 2.0).sin(), 5.0)], 1.6, 0x2F4A4C);
            }
            p.elipsa(0.0, 0.0, 7.5, 5.2, 0x3E8E8C);
            p.elipsa(6.5, 0.5, 3.2, 3.0, 0x2F4A4C);
            p.linia(&[(-5., -2.), (0., -3.6), (4., -2.)], 1.6, 0x9BE0D2);
        });
    }
}

/// Odmiany do wyboru w oknie; pierwsza jest domyślna.
pub const ODMIANY: &[super::Odmiana] = &[("Piaskowy", &PIASKOWY), ("Jasny", &JASNY), ("Rudawy", &RUDAWY)];

use super::tygrys::gladko;
use crate::{plotno::*, szkielet::*};
use std::f32::consts::{PI, TAU};

const SKALA: u32 = 0x8D8AA3;
const ZLOTO: u32 = 0xFFC93C;

/// Barwa smoka: jeden rysunek, różne kolory i drobiazgi.
pub struct Zwierzak {
    futro: u32,
    /// Prążkowany brzuszek i pyszczek.
    brzuch: u32,
    pyszczek: u32,
    /// Błony skrzydeł, uszu i grot ogona.
    blona: u32,
    kolce: u32,
    rogi: u32,
    /// Czym kicha: iskry i serduszko.
    iskry: [u32; 3],
    oczy: Option<u32>,
    /// Zamknięte oczy i brwi, jasne na ciemnej skórze.
    kreska: u32,
    /// Nocny: gwiazdki na skrzydłach.
    gwiazdki: bool,
    /// Wawelski: baranek wypchany siarką.
    baranek: bool,
}

const ZIELONY: Zwierzak = Zwierzak {
    futro: 0x86CC7C,
    brzuch: 0xFFF0B8,
    pyszczek: 0xA9DD9A,
    blona: 0xF7A55E,
    kolce: 0xF7A55E,
    rogi: 0xFFEFD0,
    iskry: [0xFF7A4D, 0xFFC93C, 0xFFE68A],
    oczy: None,
    kreska: CIEMNY,
    gwiazdki: false,
    baranek: false,
};
const OGNISTY: Zwierzak = Zwierzak {
    futro: 0xF2705A,
    brzuch: 0xFFDF9A,
    pyszczek: 0xF99A7C,
    blona: 0xFFC04A,
    kolce: 0xFFC04A,
    rogi: 0x6B3F42,
    oczy: Some(0xFFC23C),
    ..ZIELONY
};
const LODOWY: Zwierzak = Zwierzak {
    futro: 0x9FD6F0,
    brzuch: 0xF6FCFF,
    pyszczek: 0xC6E9F8,
    blona: 0xD9F1FC,
    kolce: 0xEAF9FF,
    rogi: 0xF4FCFF,
    iskry: [0x8CC8F0, 0xDFF4FF, 0xFFFFFF],
    oczy: Some(0x4FA0EE),
    ..ZIELONY
};
const NOCNY: Zwierzak = Zwierzak {
    futro: 0x57528A,
    brzuch: 0xA9A2D4,
    pyszczek: 0x827CB4,
    blona: 0x8673C4,
    kolce: 0xB9A4EE,
    rogi: 0xE8DCF8,
    iskry: [0xB99CFF, 0xFFE68A, 0xFFFFFF],
    oczy: Some(0xFFD95A),
    kreska: 0xF6E9D8,
    gwiazdki: true,
    ..ZIELONY
};
const WAWELSKI: Zwierzak = Zwierzak {
    futro: 0x9DAE5E,
    brzuch: 0xFFE9A6,
    pyszczek: 0xBCC97E,
    blona: 0xDB5F50,
    kolce: 0xDB5F50,
    baranek: true,
    ..ZIELONY
};

/// Zwykłe miejsce punktu w czterech pozach: stoi, siedzi, śpi, słupek.
pub(super) fn w_pozie(z: &Poza, [stoi, siedzi, spi, slupek]: [P; 4]) -> P {
    lerp_p(lerp_p(lerp_p(stoi, siedzi, z.siad), spi, z.sen), slupek, z.slupek)
}

impl Postac for Zwierzak {
    fn futro(&self) -> u32 {
        self.futro
    }
    fn lata(&self) -> bool {
        true
    }
    fn skrzydla(&self) -> u32 {
        self.blona
    }
    fn ogon(&self, p: &mut Plotno, z: &Poza) {
        let stoi: [P; 6] = [(10., 6.), (-8., 20.), (-24., 24.), (-36., 15.), (-37., -1.), (-29., -14.)];
        let siedzi: [P; 6] = [(10., 4.), (-8., 12.), (-25., 13.), (-38., 4.), (-40., -11.), (-32., -24.)];
        let spi: [P; 6] = [(10., 10.), (-6., 14.), (-19., 10.), (-25., 0.), (-22., -12.), (-12., -18.)];
        let mut o = miedzy(&miedzy(&stoi, &siedzi, z.siad.max(z.slupek)), &spi, z.sen);
        for (i, q) in o.iter_mut().enumerate() {
            let i = i as f32;
            let fala = (z.czas * 2.0 - i * 0.6).sin() * 0.9 + (z.czas * 8.0 - i * 0.7).sin() * z.radosc + (z.krok * TAU - i * 0.6).sin() * 0.8 * z.ruch;
            q.0 += fala * i * (1.0 - 0.8 * z.sen);
            q.1 += (5.0 * z.smutek - 4.0 * z.zlosc) * (i / 5.0) * i * 0.5 * (1.0 - z.siad * 0.7);
        }
        for i in [1, 2] {
            let (a, b) = (lerp_p(o[i], o[i + 1], 0.5), o[i + 1]);
            let (dx, dy) = kierunek(a, b);
            kolec(p, (a.0 + dy * 5.0, a.1 - dx * 5.0), dy.atan2(dx).to_degrees(), 10.0, self.kolce);
        }
        // Grot na końcu.
        let (dx, dy) = kierunek(o[4], o[5]);
        p.grupa(|p| {
            p.przesun(o[5].0, o[5].1);
            p.obroc(dy.atan2(dx).to_degrees() + 90.0, 0.0, 0.0);
            p.plama(&[(0., -19.), (7., -8.), (13., 2.), (5., 3.), (0., 1.), (-5., 3.), (-13., 2.), (-7., -8.)], pion(-19.0, jasniej(self.blona, 0.2), 4.0, ciemniej(self.blona, 0.08)));
        });
        // Zwęża się ku końcowi.
        for (n, g) in [(6, 9.0), (5, 10.5), (4, 12.5), (3, 14.5), (2, 17.0)] {
            p.linia(&o[..n], g, self.futro);
        }
    }
    fn za_cialem(&self, p: &mut Plotno, z: &Poza) {
        for (q, kat) in [
            ([(67., 158.), (71., 178.), (50., 177.), (82., 168.)], -62.0),
            ([(77., 144.), (78., 158.), (63., 163.), (84., 148.)], -44.0),
            ([(93., 137.), (91., 144.), (82., 157.), (92., 132.)], -20.0),
        ] {
            kolec(p, w_pozie(z, q), kat - 14.0 * z.slupek, 16.0, self.kolce);
        }
        self.skrzydlo(p, z, true);
    }
    fn wzor_tulowia(&self, p: &mut Plotno, z: &Poza) {
        let (x, y) = w_pozie(z, [(126., 196.), (129., 184.), (120., 210.), (130., 178.)]);
        let (rx, ry) = w_pozie(z, [(40., 22.), (27., 34.), (44., 20.), (26., 38.)]);
        p.elipsa(x, y, rx, ry, self.brzuch);
        for i in -3..=3 {
            let dy = i as f32 * 9.0 + 3.0;
            let w = rx * (1.0 - (dy / ry).powi(2)).max(0.0).sqrt() - 3.0;
            if w > 4.0 {
                p.linia(&[(x - w, y + dy - 1.5), (x, y + dy + 1.5), (x + w, y + dy - 1.5)], 2.2, alfa(ciemniej(self.brzuch, 0.4), 0.4));
            }
        }
    }
    fn na_tulowiu(&self, p: &mut Plotno, z: &Poza) {
        self.skrzydlo(p, z, false);
    }
    fn uszy_tyl(&self, p: &mut Plotno, z: &Poza) {
        for (x, h) in [(-7.0, 15.0), (7.0, 19.0), (20.0, 15.0)] {
            kolec(p, (x - 7.0 * z.tyl, -42.0), (x - 6.0) * 0.9, h, self.kolce);
        }
        let kat = (z.czas * 1.7).sin() * 2.0 + (z.krok * TAU * 2.0).cos() * 4.0 * z.ruch - 8.0 * z.radosc + 26.0 * z.smutek.max(z.zlosc * 0.6) + 8.0 * z.sen;
        // Spod czapki rogi wychodzą na boki.
        let bok = if z.stroj.czapka { 1.0 } else { 0.0 };
        for s in [-1.0, 1.0] {
            p.grupa(|p| {
                p.skaluj(s, 1.0, 0.0, 0.0);
                p.grupa(|p| {
                    p.przesun(45.0, -13.0);
                    p.obroc(kat, 0.0, 0.0);
                    p.plama(&[(-4., -9.), (12., -17.), (26., -18.), (21., -8.), (25., 3.), (15., 5.), (8., 14.), (-6., 10.)], pion(-18.0, jasniej(self.blona, 0.15), 14.0, self.blona));
                    for q in [(20., -14.), (19., 1.)] {
                        p.linia(&[(0., -1.), q], 2.2, alfa(ciemniej(self.blona, 0.35), 0.45));
                    }
                });
                p.przesun(30.0 + 9.0 * bok, -32.0 + 5.0 * bok);
                p.obroc(30.0 * bok, 0.0, 0.0);
                let rog = plama(&[(-9., 6.), (-7., -8.), (0., -22.), (12., -33.), (17., -30.), (13., -18.), (11., -4.), (9., 8.)]);
                p.wypelnij(&rog, pion(-33.0, self.rogi, 6.0, ciemniej(self.rogi, 0.16)));
                for (a, b) in [((-7., -5.), (11., -1.)), ((-4., -14.), (12., -10.))] {
                    p.linia(&[a, b], 2.0, alfa(ciemniej(self.rogi, 0.5), 0.35));
                }
            });
        }
    }
    fn wzor_glowy(&self, p: &mut Plotno, _z: &Poza) {
        p.elipsa(8.0, 32.0, 31.0, 19.0, self.pyszczek);
        for (x, y, r) in [(-34., -20., 3.6), (-26., -28., 2.6), (-40., -10., 2.4), (44., -24., 3.4), (38., -32., 2.4)] {
            p.elipsa(x, y, r, r, alfa(ciemniej(self.futro, 0.3), 0.45));
        }
    }
    fn pyszczek(&self, p: &mut Plotno, z: &Poza) {
        if let Some(tecza) = self.oczy {
            super::kot::oczy(p, self.oczy(), z, [tecza; 2], self.kreska, self.kreska);
        }
        usmiech(p, 8.0, 22.0, z);
        // Jeden kieł wystaje, żeby było groźnie.
        p.plama(&[(12.5, 27.5), (18.5, 26.), (16.5, 33.)], 0xFFFFFF);
        for x in [1.0, 15.0] {
            p.elipsa(x, 17.5, 2.6, 2.0, ciemniej(self.futro, 0.6));
        }
    }
    fn tyl_tulowia(&self, p: &mut Plotno, _z: &Poza) {
        for (x, y, r) in [(84., 192., 3.6), (92., 199., 2.6), (134., 190., 3.6), (127., 198., 2.6), (143., 180., 2.4), (78., 180., 2.4)] {
            p.elipsa(x, y, r, r, alfa(ciemniej(self.futro, 0.3), 0.45));
        }
    }
    fn tyl_glowy(&self, p: &mut Plotno, _z: &Poza) {
        for (x, y, r) in [(-34., -18., 3.6), (-26., -27., 2.6), (-39., -6., 2.4), (33., -20., 3.4), (25., -29., 2.4), (38., -8., 2.4)] {
            p.elipsa(x, y, r, r, alfa(ciemniej(self.futro, 0.3), 0.45));
        }
    }
    fn tyl_uszu(&self, p: &mut Plotno, _z: &Poza) {
        for (y, h) in [(-26.0, 13.0), (-6.0, 13.0), (13.0, 12.0), (31.0, 11.0)] {
            kolec(p, (0.0, y), 0.0, h, self.kolce);
        }
    }
    fn tyl_grzbiet(&self, p: &mut Plotno, z: &Poza) {
        // Złożone skrzydła po obu stronach grzebienia.
        let drga = (z.czas * 2.1).sin() * 2.5;
        for s in [-1.0, 1.0] {
            p.grupa(|p| {
                p.przesun(110.0 + s * 9.0, 160.0);
                p.skaluj(-0.68 * s, 0.86, 0.0, 0.0);
                p.obroc(drga - 36.0, 0.0, 0.0);
                self.blona_skrzydla(p, self.blona, self.futro);
            });
        }
        for (i, h) in [12.0, 11.0, 10.0, 9.0].into_iter().enumerate() {
            kolec(p, (110.0, 149.0 + i as f32 * 16.0), 0.0, h, self.kolce);
        }
    }
    /// Siedzi i klaszcze skrzydłami, a potem przypada do ziemi i wzbija się z uniesionymi skrzydłami, raz tu, raz tam. Skrzydła słuchają kiwania głowy, patrz `skrzydlo`.
    fn ruch_tanca(&self, b: f32, z: &mut Poza) -> Option<Uklad> {
        let (bum, bok, takt) = (bum(b), na_boki(b), b.rem_euclid(8.0));
        let lata = gladko(3.4, 4.0, takt) * (1.0 - gladko(7.4, 8.0, takt));
        let w_gorze = 1.0 - bum;
        z.siad = 1.0 - lata;
        (z.radosc, z.pysk) = (lata, 0.4 * w_gorze);
        // W powietrzu podkurcza łapy.
        (z.ruch, z.krok) = (0.9 * w_gorze * lata, 0.2);
        z.glowa = (4.0 * bok * (1.0 - lata), lerp(9.0 * bum - 1.0, 11.0 * bum - 6.0, lata), lerp(6.0 * bok, 7.0 * bum - 5.0, lata));
        z.merda = lerp(14.0 * (b * PI * 0.5).sin(), 26.0 * bum - 14.0, lata);
        Some(Uklad {
            dx: 11.0 * bok * lata,
            lot: 28.0 * w_gorze * lata,
            obrot: -11.0 * w_gorze * lata,
            sx: 1.0 + (0.02 + 0.07 * lata) * bum,
            sy: 1.0 - (0.04 + 0.12 * lata) * bum,
        })
    }
    fn efekty(&self, p: &mut Plotno, z: &Poza) {
        if self.baranek {
            baranek(p, z);
        }
        let (x, y) = miejsce_pyska(self, z);
        let t = -z.trik;
        if t > 0.46 {
            let e = (t - 0.46) / 0.3;
            for i in 0..9 {
                let a = (i as f32 - 4.0) * 0.12 + 0.05;
                let d = 16.0 + 92.0 * e.min(1.0).sqrt() * (0.45 + 0.55 * ((i * 5 % 9) as f32 / 8.0));
                let r = 5.5 * (1.0 - e).max(0.0) * (0.6 + 0.4 * ((i * 7 % 5) as f32 / 4.0));
                if r > 0.4 {
                    p.elipsa(x + a.cos() * d, y + a.sin() * d + 10.0 * e * e, r, r, self.iskry[i % 3]);
                }
            }
            // Dymek układa się w serduszko i odlatuje.
            let s = gladko(0.46, 0.64, t) * (1.0 - gladko(0.88, 0.98, t));
            let g = (t - 0.46) / 0.54;
            let (sx, sy) = (x + 18.0 + 62.0 * gladko(0.45, 0.62, t) + (g * 8.0).sin() * 4.0, y + 4.0 - 62.0 * g * g);
            serce(p, sx, sy, 16.0 * s, promien((sx - 4.0, sy - 8.0), 26.0, self.iskry[2], self.iskry[0]));
        }
        let o = (z.odruch - 0.5) / 0.42;
        if (0.0..1.0).contains(&o) {
            let r = 11.0 * (o * PI).sin().sqrt();
            let (x, y) = (x + 42.0 + 18.0 * o, y - 4.0 - 26.0 * o);
            for (dx, dy, m) in [(-0.8, 0.2, 0.75), (0.8, 0.25, 0.7), (0.0, -0.4, 0.95), (0.1, 0.3, 0.8)] {
                p.elipsa(x + dx * r, y + dy * r, r * m, r * m, miks(0xFFFFFF, self.iskry[1], 0.18));
            }
        }
    }
    fn uklad_glowy(&self, z: &Poza) -> Uklad {
        // Wdech na dwa razy, a potem kichnięcie.
        let t = -z.trik;
        let wdech = (0.5 * gladko(0.05, 0.16, t) + 0.5 * gladko(0.24, 0.38, t)) * (1.0 - gladko(0.43, 0.47, t));
        let kich = gladko(0.43, 0.48, t) * (1.0 - gladko(0.52, 0.72, t));
        Uklad { dx: 7.0 * kich - 3.0 * wdech, lot: 3.0 * wdech - 4.0 * kich, obrot: 11.0 * kich - 10.0 * wdech, ..Default::default() }
    }

    fn sztuczka(&self) -> (&'static str, f32) {
        ("Kicha serduszkiem", 3.0)
    }
    fn calosc(&self, p: &mut Plotno, z: &Poza) -> bool {
        let t = z.trik;
        if t > 0.0 && t < 1.0 {
            let wdech = gladko(0.05, 0.38, t) * (1.0 - gladko(0.43, 0.47, t));
            let kich = gladko(0.43, 0.48, t) * (1.0 - gladko(0.52, 0.64, t));
            p.skaluj(1.0 + 0.05 * wdech - 0.03 * kich, 1.0 + 0.03 * wdech - 0.05 * kich, OS, ZIEMIA);
            // Ujemny `trik` = postęp dla głowy i iskier.
            rysuj(p, self, &Poza { trik: -t, mrug: z.mrug.max(wdech.max(kich)), pysk: z.pysk.max(0.5 * wdech + kich), radosc: z.radosc.max(gladko(0.7, 0.78, t) * (1.0 - gladko(0.94, 1.0, t))), ..*z });
            return true;
        }
        if z.leci > 0.02 && z.wisi < z.leci {
            // W locie łapki zwisają, a nos idzie lekko w górę.
            p.obroc(-7.0 * z.leci, OS, 150.0);
            rysuj(p, self, &Poza { wisi: z.leci, siad: z.siad * (1.0 - z.leci), ..*z });
            return true;
        }
        false
    }

    fn odruch(&self) -> (&'static str, f32) {
        ("Straszny obłoczek", 2.8)
    }
    fn ruch_odruchu(&self, k: f32, z: &mut Poza) -> Uklad {
        // Rośnie na dwóch łapkach, nadyma się, a wychodzi z tego mały pyk.
        let stoi = gladko(0.02, 0.12, k) * (1.0 - gladko(0.84, 0.93, k));
        let nadety = gladko(0.12, 0.42, k) * (1.0 - gladko(0.48, 0.53, k));
        let pyk = gladko(0.48, 0.52, k) * (1.0 - gladko(0.56, 0.68, k));
        z.slupek = stoi;
        z.lapki = (0.35 + 0.5 * nadety, 0.35 + 0.5 * nadety);
        z.zlosc = 0.9 * gladko(0.06, 0.14, k) * (1.0 - gladko(0.46, 0.5, k));
        z.pysk = 0.3 * nadety + pyk;
        z.patrz = (0.7 * stoi, -0.5 * gladko(0.56, 0.62, k) * stoi);
        z.radosc = gladko(0.84, 0.9, k);
        Uklad { obrot: 5.0 * pyk - 4.0 * nadety, sx: 1.0 + 0.10 * nadety - 0.05 * pyk, sy: 1.0 + 0.04 * nadety - 0.05 * pyk, ..Default::default() }
    }

    fn domek(&self) -> &'static str {
        "jama ze skarbem"
    }
    fn w_domku(&self) -> P {
        (-6.0, -10.0)
    }
    fn domek_tyl(&self, p: &mut Plotno, _czas: f32) {
        p.plama(&[(36., 212.), (32., 150.), (50., 98.), (110., 72.), (170., 98.), (188., 150.), (184., 212.)], pion(76.0, 0x34304A, 206.0, 0x5C4E66));
        for (x, y, r) in [(62., 190., 30.), (96., 196., 34.), (132., 196., 34.), (162., 190., 30.)] {
            p.elipsa(x, y + 6.0, r, 12.0, ciemniej(ZLOTO, 0.22));
        }
        p.elipsa(110.0, 204.0, 70.0, 11.0, ZLOTO);
        for i in 0..14 {
            moneta(p, 48.0 + i as f32 * 9.5, 198.0 + (i as f32 * 2.3).sin() * 4.0, 5.5);
        }
    }
    fn domek_przod(&self, p: &mut Plotno, czas: f32) {
        let gora = plama(&[(12., 206.), (10., 164.), (22., 130.), (34., 92.), (52., 74.), (66., 46.), (86., 50.), (108., 30.), (128., 50.), (152., 48.), (166., 76.), (188., 94.), (198., 130.), (210., 164.), (208., 206.), (196., 215.), (110., 217.), (24., 215.)]);
        let jama = plama(&[(44., 208.), (38., 152.), (54., 106.), (84., 84.), (110., 79.), (138., 84.), (168., 106.), (182., 152.), (176., 208.), (110., 212.)]);
        p.z_otworem(&gora, &jama, pion(32.0, jasniej(SKALA, 0.25), 216.0, ciemniej(SKALA, 0.22)));
        p.obrysuj(&jama, 5.0, ciemniej(SKALA, 0.42));
        // Stalaktyty jak zęby smoka.
        for (x, y, h) in [(66., 94., 15.), (84., 83., 20.), (110., 78., 15.), (136., 83., 20.), (155., 94., 15.)] {
            p.plama(&[(x - 6.5, y - 3.0), (x, y - 5.0), (x + 6.5, y - 3.0), (x + 3.0, y + h * 0.6), (x, y + h), (x - 3.0, y + h * 0.6)], pion(y - 4.0, ciemniej(SKALA, 0.2), y + h, jasniej(SKALA, 0.35)));
        }
        for l in [[(28., 128.), (36., 122.), (43., 125.)], [(17., 170.), (27., 165.), (35., 168.)], [(180., 118.), (188., 114.), (194., 118.)], [(184., 172.), (194., 168.), (204., 171.)], [(76., 62.), (88., 60.), (98., 64.)], [(124., 62.), (136., 60.), (146., 64.)]] {
            p.linia(&l, 2.8, alfa(ciemniej(SKALA, 0.5), 0.45));
        }
        // Kryształy rosną z boków skały.
        for (x, y, kat, h, k) in [(30., 104., -34., 22., 0xC9A7F5), (40., 90., -18., 17., 0x8FD6F2), (182., 92., 26., 22., 0x8FD6F2), (193., 108., 42., 17., 0xF7A9C4)] {
            p.grupa(|p| {
                p.przesun(x, y);
                p.obroc(kat, 0.0, 0.0);
                p.wypelnij(&wielokat(&[(-6., 6.), (-6., -h * 0.6), (0., -h), (6., -h * 0.6), (6., 6.)]), k);
                p.wypelnij(&wielokat(&[(-6., 6.), (-6., -h * 0.6), (0., -h), (-1., 6.)]), jasniej(k, 0.45));
            });
        }
        // Złoto wysypuje się z jamy i raz po raz błyska.
        for (x0, n) in [(20.0, 4), (168.0, 5)] {
            for w in 0..3 {
                for i in 0..(n - w) {
                    moneta(p, x0 + i as f32 * 9.0 + w as f32 * 4.5, 211.0 - w as f32 * 7.0, 6.5);
                }
            }
        }
        p.plama(&[(190., 180.), (197., 184.), (190., 193.), (183., 184.)], pion(180.0, 0xFF9DB0, 193.0, 0xE0506C));
        for (i, (x, y)) in [(34., 196.), (186., 200.), (204., 206.)].into_iter().enumerate() {
            blysk(p, x, y - 6.0, 7.0 * (czas * 1.7 + i as f32 * 2.1).sin().max(0.0).powi(4));
        }
    }
}

impl Zwierzak {
    fn skrzydlo(&self, p: &mut Plotno, z: &Poza, dalsze: bool) {
        let (x, y) = w_pozie(z, [(88., 152.), (88., 164.), (80., 172.), (92., 154.)]);
        let k = if dalsze { ciemniej(self.blona, 0.2) } else { self.blona };
        let wzbity = z.radosc * z.ruch.min(1.0) * z.sluchawki;
        // W locie szerokie machnięcia, na ziemi skrzydła tylko drżą.
        let mach = (z.czas * 17.0 - if dalsze { 0.5 } else { 0.0 }).sin() * 40.0 * z.leci
            + (z.czas * 2.1).sin() * 2.5
            + (z.czas * 19.0).sin() * 9.0 * z.radosc
            + (z.krok * TAU * 2.0).sin() * 4.0 * z.ruch
            // Do muzyki klapią w dół razem z kiwnięciem głowy.
            - 5.5 * z.glowa.1 * z.sluchawki
            // W podskoku tańca rozkładają się szeroko.
            - 58.0 * wzbity;
        p.grupa(|p| {
            p.przesun(x + if dalsze { 12.0 } else { 0.0 }, y - if dalsze { 6.0 } else { 0.0 });
            p.obroc(mach + 14.0 * dalsze as u8 as f32 - 34.0 * z.sen - 26.0 * z.smutek * (1.0 - z.sen) + 12.0 * z.zlosc, 0.0, 0.0);
            let s = 1.0 + 0.22 * z.leci + 0.25 * wzbity - 0.12 * z.sen;
            p.skaluj(s, s, 0.0, 0.0);
            self.blona_skrzydla(p, k, if dalsze { ciemniej(self.futro, 0.22) } else { self.futro });
        });
    }
    /// Skrzydło w lewo i w górę od barku w (0,0); kość w kolorze skóry.
    fn blona_skrzydla(&self, p: &mut Plotno, k: u32, kosc: u32) {
        let blona = plama(&[(4., 4.), (1., -14.), (-8., -32.), (-24., -47.), (-41., -52.), (-38., -38.), (-46., -24.), (-35., -17.), (-36., -3.), (-22., -3.), (-14., 7.)]);
        p.wypelnij(&blona, promien((0.0, 0.0), 62.0, ciemniej(k, 0.1), jasniej(k, 0.2)));
        if self.gwiazdki {
            for (x, y, r) in [(-26., -36., 3.6), (-32., -24., 2.6), (-18., -22., 3.0), (-24., -11., 2.4)] {
                blysk(p, x, y, r * 1.5);
            }
        }
        for q in [(-43., -24.), (-33., -4.)] {
            p.linia(&[(-7., -28.), lerp_p((-7., -28.), q, 0.5), q], 2.6, alfa(ciemniej(k, 0.35), 0.45));
        }
        p.linia(&[(0., 2.), (-3., -16.), (-10., -31.), (-24., -44.), (-40., -50.)], 6.5, kosc);
    }
}

/// Miękki kolec; (x, y) = środek podstawy, kąt 0 = w górę.
pub(super) fn kolec(p: &mut Plotno, (x, y): P, kat: f32, h: f32, farba: u32) {
    p.grupa(|p| {
        p.przesun(x, y);
        p.obroc(kat, 0.0, 0.0);
        let w = h * 0.55;
        p.plama(&[(-w, 5.0), (-w * 0.55, -h * 0.45), (-1.5, -h), (1.5, -h), (w * 0.55, -h * 0.45), (w, 5.0)], pion(-h, jasniej(farba, 0.2), 4.0, ciemniej(farba, 0.08)));
    });
}

fn moneta(p: &mut Plotno, x: f32, y: f32, r: f32) {
    p.elipsa(x, y + 1.2, r, r * 0.72, ciemniej(ZLOTO, 0.35));
    p.elipsa(x, y, r, r * 0.72, ZLOTO);
    p.elipsa(x, y, r * 0.6, r * 0.42, 0xFFE28A);
}

/// Czteroramienna gwiazdka.
fn blysk(p: &mut Plotno, x: f32, y: f32, r: f32) {
    if r > 0.6 {
        let m = r * 0.26;
        p.wypelnij(&wielokat(&[(x, y - r), (x + m, y - m), (x + r, y), (x + m, y + m), (x, y + r), (x - m, y + m), (x - r, y), (x - m, y - m)]), 0xFFF7D6);
    }
}

/// Baranek z legendy, z łatą i wystającą siarką; w biegu znika, żeby się nie ślizgał.
fn baranek(p: &mut Plotno, z: &Poza) {
    // Gdy smok skacze do muzyki, baranek nie skacze z nim.
    let s = (1.0 - z.ruch).clamp(0.0, 1.0) * (1.0 - z.leci) * (1.0 - z.wisi) * (1.0 - z.sluchawki * z.radosc * (1.0 - z.siad));
    if s < 0.03 {
        return;
    }
    p.grupa(|p| {
        p.przesun(196.0 + 11.0 * z.sen, 212.0);
        p.skaluj(s, s * (1.0 + (z.czas * 2.0).sin() * 0.02), 0.0, 0.0);
        for x in [-10.0, 0.0] {
            p.linia(&[(x, -8.0), (x, 0.0)], 5.0, 0x5B4650);
        }
        // Siarka sypie się ze szwu.
        for (x, y) in [(-19., -1.), (-23., 0.5), (-15., 1.)] {
            p.elipsa(x, y, 2.8, 2.2, 0xF6DE3E);
        }
        for (x, y, r) in [(-14., -13., 8.), (-5., -19., 9.), (4., -13., 8.), (-5., -9., 9.)] {
            p.elipsa(x, y, r, r, pion(-28.0, 0xFFFDF6, 0.0, 0xE6DAD2));
        }
        p.plama(&[(-18., -16.), (-10., -17.), (-9., -9.), (-17., -8.)], 0xF6DE3E);
        for q in [[(-19., -14.), (-16., -13.)], [(-14., -18.), (-13., -15.)], [(-10., -12.), (-7., -12.)], [(-14., -9.), (-14., -6.)]] {
            p.linia(&q, 1.5, 0x9A7A3A);
        }
        p.elipsa(10.0, -17.0, 7.0, 7.5, 0x6B5560);
        p.elipsa(4.5, -20.0, 4.5, 2.6, 0x5B4650);
        p.elipsa(9.0, -24.0, 5.5, 4.0, 0xFFFDF6);
        for x in [8.5, 13.5] {
            p.elipsa(x, -17.5, 1.5, 1.9, 0xFFFFFF);
        }
    });
}

/// Odmiany do wyboru w oknie; pierwsza jest domyślna.
pub const ODMIANY: &[super::Odmiana] =
    &[("Zielony", &ZIELONY), ("Ognisty", &OGNISTY), ("Lodowy", &LODOWY), ("Nocny", &NOCNY), ("Wawelski", &WAWELSKI)];

use super::panda::{gladko, jasne_powieki};
use super::renifer::{kosmyk, oczy_na_plotnie, stopy};
use crate::{plotno::*, szkielet::*};
use std::f32::consts::{PI, TAU};

#[derive(Clone, Copy, PartialEq)]
enum Wzor {
    /// Białe szczenięce futerko z kosmykami.
    Puch,
    Cetki,
    Obraczki,
    Harfa,
}

/// Foczka: zamiast łapek płetwy, brzuszek leży na ziemi i zasłania nogi szkieletu.
#[derive(Clone, Copy)]
pub struct Zwierzak {
    futro: u32,
    /// Dół tułowia w cieniu.
    cien: u32,
    jasne: u32,
    pletwy: u32,
    wzor: Wzor,
    kolor_wzoru: u32,
    wasy: u32,
    /// Ustawia `calosc`: rysunek już przygotowany; rękawiczki na gołych płetwach; głowa zadarta 0..1 (nos w górze).
    gotowa: bool,
    na_pletwach: bool,
    zadarta: f32,
}
const SZARA: Zwierzak = Zwierzak {
    futro: 0xFBF8F3,
    cien: 0xCFD8E4,
    jasne: 0xFFFFFF,
    pletwy: 0xDCE1E9,
    wzor: Wzor::Puch,
    kolor_wzoru: 0xE3E7EE,
    wasy: 0x8E99A8,
    gotowa: false,
    na_pletwach: false,
    zadarta: 0.0,
};
const POSPOLITA: Zwierzak = Zwierzak { futro: 0xAAB4C0, cien: 0x8794A3, jasne: 0xEEF1F4, pletwy: 0x8C99A8, wzor: Wzor::Cetki, kolor_wzoru: 0x657282, wasy: 0x5D6876, ..SZARA };
const OBRACZKOWANA: Zwierzak = Zwierzak { futro: 0x8B8791, cien: 0x6C6873, jasne: 0xE2DEDC, pletwy: 0x716D79, wzor: Wzor::Obraczki, kolor_wzoru: 0xDAD6D8, wasy: 0x524E5A, ..SZARA };
const HARFOWA: Zwierzak = Zwierzak { futro: 0xE6E9EC, cien: 0xBAC3CD, jasne: 0x9C96A3, pletwy: 0xB9C1CB, wzor: Wzor::Harfa, kolor_wzoru: 0x4B4553, wasy: 0x6E6877, ..SZARA };

/// Brzuszek w czterech pozach: stoi, siedzi, śpi, słupek.
const TULOW: [[P; 9]; 4] = [
    [(54., 186.), (61., 158.), (84., 141.), (122., 136.), (149., 150.), (159., 178.), (151., 204.), (106., 214.), (64., 208.)],
    [(61., 190.), (68., 160.), (90., 140.), (122., 134.), (148., 150.), (155., 180.), (147., 206.), (106., 214.), (71., 210.)],
    [(38., 194.), (50., 172.), (76., 160.), (108., 160.), (138., 172.), (150., 192.), (134., 211.), (86., 214.), (48., 210.)],
    [(72., 184.), (78., 152.), (95., 128.), (122., 124.), (147., 146.), (155., 180.), (144., 207.), (110., 214.), (79., 209.)],
];

fn w_pozie(z: &Poza, [stoi, siedzi, spi, slupek]: [P; 4]) -> P {
    lerp_p(lerp_p(lerp_p(stoi, siedzi, z.siad), spi, z.sen), slupek, z.slupek)
}

/// Wymach płetwy w kroku: dłuższy niż zwykłej łapy.
const WYMACH: f32 = 17.0;

impl Zwierzak {
    /// Płetwa od nasady `a` do palców `b`, na końcu wachlarz z pięciu palców.
    fn pletwa(&self, p: &mut Plotno, a: P, b: P, w: f32, dalsza: bool) {
        let k = if dalsza { ciemniej(self.pletwy, 0.17) } else { self.pletwy };
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let (ux, uy) = kierunek(a, b);
        let q = |(u, v): P| (a.0 + dx * u - uy * v * w, a.1 + dy * u + ux * v * w);
        p.plama(&[(-0.05, -0.36), (0.4, -0.42), (0.78, -0.54), (0.98, -0.46), (0.98, -0.27), (1.08, -0.13), (1.03, 0.04), (1.08, 0.2), (0.96, 0.31), (0.94, 0.47), (0.76, 0.52), (0.4, 0.42), (-0.05, 0.36)].map(q), k);
        for v in [-0.24, 0.02, 0.27] {
            p.linia(&[q((0.76, v * 0.9)), q((0.97, v))], 1.9, alfa(ciemniej(k, 0.5), 0.45));
        }
    }
    /// Przednia płetwa bez rękawa, w razie czego z rękawiczką na końcu.
    fn pletwa_naga(&self, p: &mut Plotno, (a, b): (P, P), w: f32, dalsza: bool) {
        self.pletwa(p, a, b, w, dalsza);
        if self.na_pletwach {
            rekawiczka(p, b, dalsza);
        }
    }
    /// Przednie płetwy: bliższa i dalsza, nasada i palce.
    fn przednie(z: &Poza) -> [(P, P); 2] {
        let ruch = |q: P, faza: f32, s: f32| {
            // Płetwy stawia razem i podciąga na nich brzuch.
            let (dx, dy) = wymach(&Poza { wisi: 0.0, ..*z }, TYL_B);
            let macha = (z.czas * 7.0 + faza * TAU).sin() * 7.0 * z.wisi;
            // Z radości klepie płetwami o ziemię.
            let klepie = (z.czas * 11.0 + faza * 3.0).sin().max(0.0) * 9.0 * z.radosc * (1.0 - z.slupek) * (1.0 - z.sen);
            (q.0 + dx * WYMACH / ZASIEG + s * macha, q.1 + dy * 1.6 - klepie + 3.0 * z.wisi)
        };
        [
            (w_pozie(z, [(110., 180.), (110., 174.), (112., 188.), (97., 152.)]), ruch(w_pozie(z, [(143., 207.), (141., 207.), (82., 207.), lerp_p((116., 176.), (52., 112.), z.lapki.0)]), 0.0, 1.0)),
            (w_pozie(z, [(140., 182.), (138., 174.), (160., 196.), (139., 152.)]), ruch(w_pozie(z, [(173., 205.), (170., 205.), (194., 206.), lerp_p((147., 176.), (186., 112.), z.lapki.1)]), 0.5, -1.0)),
        ]
    }
    /// Cętki, obrączki albo kosmyki w podanych miejscach (x, y, promień).
    fn znaki(&self, p: &mut Plotno, miejsca: &[(f32, f32, f32)]) {
        for &(x, y, r) in miejsca {
            match self.wzor {
                Wzor::Puch => kosmyk(p, (x, y - r), (x - 3.0, y + r), (x + 3.0, y + r * 2.2), r * 1.6, self.kolor_wzoru),
                Wzor::Cetki => p.elipsa(x, y, r, r * 0.78, self.kolor_wzoru),
                Wzor::Obraczki => {
                    p.elipsa(x, y, r * 1.45, r * 1.2, self.kolor_wzoru);
                    p.elipsa(x, y, r * 0.8, r * 0.62, ciemniej(self.futro, 0.12));
                }
                Wzor::Harfa => {}
            }
        }
    }
    fn wzor(&self, p: &mut Plotno, z: &Poza) {
        let b = w_pozie(z, [(118., 204.), (122., 200.), (92., 213.), (114., 190.)]);
        let harfa = self.wzor == Wzor::Harfa;
        p.elipsa(b.0, b.1, 40.0, lerp(20.0, 30.0, z.siad.max(z.slupek)) - 8.0 * z.sen, alfa(if harfa { 0xFFFFFF } else { self.jasne }, 0.85));
        let c = w_pozie(z, [(100., 168.), (106., 168.), (86., 182.), (112., 162.)]);
        let s = w_pozie(z, [(1.0, 1.0), (0.88, 1.08), (1.05, 0.72), (0.76, 1.25)]);
        p.grupa(|p| {
            p.przesun(c.0, c.1);
            p.skaluj(s.0, s.1, 0.0, 0.0);
            const PLAMKI: [(f32, f32, f32); 14] = [(-36., 4., 5.5), (-25., -13., 6.), (-10., -23., 4.5), (-14., -5., 5.), (-26., 18., 5.), (4., -13., 5.5), (-5., 11., 4.2), (17., -23., 5.), (24., -7., 4.5), (12., 3., 3.8), (38., -16., 4.5), (-40., 24., 4.), (-13., 27., 3.6), (42., 3., 4.)];
            match self.wzor {
                Wzor::Puch => PLAMKI.chunks(2).for_each(|c| self.znaki(p, &c[..1])),
                Wzor::Cetki | Wzor::Obraczki => self.znaki(p, &PLAMKI),
                // Ciemna „harfa” na grzbiecie.
                Wzor::Harfa => p.plama(&[(-46., 14.), (-42., -8.), (-24., -25.), (0., -34.), (22., -30.), (30., -14.), (22., 3.), (14., -8.), (0., -14.), (-16., -8.), (-26., 6.), (-34., 20.)], self.kolor_wzoru),
            }
        });
    }
    /// Brzuszek i bliższe płetwy: na łapkach szkieletu, pod głową. Układ płótna.
    fn brzuszek(&self, p: &mut Plotno, z: &Poza) {
        let goly = !z.stroj.kurtka && !z.stroj.spodenki;
        let ([(tyl_d, _), _, (tyl, _), (przod, _)], na_oczach) = (stopy(z, oczy_na_plotnie(self, z)), z.zakrywa > 0.3);
        if goly {
            let t = miedzy(&miedzy(&miedzy(&TULOW[0], &TULOW[1], z.siad), &TULOW[2], z.sen), &TULOW[3], z.slupek);
            let oddech = rytm(z.czas, 2.4, 1.3, z.sen, 0.0);
            p.grupa(|p| {
                p.przesun(0.0, -podskok(z));
                p.skaluj(1.0, 1.0 + oddech * 0.012 + 0.05 * z.wisi, 108.0, 206.0);
                // Brzuszek trzęsie się po każdym klepnięciu.
                let trzesie = klepie(z.odruch).0 * (z.odruch * TAU * 10.0 - 0.8).sin();
                p.skaluj(1.0 + 0.035 * trzesie, 1.0 - 0.02 * trzesie, 112.0, 206.0);
                if self.wzor == Wzor::Puch {
                    for i in [0, 1, 2, 7, 8] {
                        let (q, s) = (t[i], t[(i + 8) % 9]);
                        for u in [0.25, 0.7] {
                            let (a, (ux, uy)) = (lerp_p(q, s, u), kierunek(s, q));
                            kosmyk(p, (a.0 - uy * 4.0, a.1 + ux * 4.0), (a.0 + uy * 2.0, a.1 - ux * 2.0), (a.0 + uy * 4.0 + ux * 7.0, (a.1 - ux * 4.0 + uy * 7.0).min(213.0)), 13.0, miks(self.futro, self.cien, ((a.1 - 140.0) / 70.0).clamp(0.0, 1.0)));
                        }
                    }
                }
                let ksztalt = plama(&t);
                p.wypelnij(&ksztalt, pion(140.0, self.futro, 211.0, self.cien));
                p.przytnij(&ksztalt, |p| {
                    self.wzor(p, z);
                    let g = w_pozie(z, [(136., 152.), (134., 148.), (152., 178.), (118., 134.)]);
                    p.elipsa(g.0, g.1 + 2.0, 48.0, 15.0, alfa(ciemniej(self.cien, 0.6), 0.2));
                });
                crate::ubranka::na_plecach(p, self, z);
            });
            for (stopa, nr) in [(tyl_d, TYL_D), (tyl, TYL_B)] {
                if let Some(but) = z.but(nr) {
                    but.rysuj(p, stopa, nr == TYL_D);
                }
            }
        } else if !z.stroj.spodenki && !z.stroj.buty {
            // Sama kurtka: biodro zasłania nogę szkieletu.
            let q = w_pozie(z, [(81., 192.), (94., 194.), (68., 194.), (100., 197.)]);
            p.elipsa(q.0, q.1, 28.0, lerp(21.0, 18.0, z.sen), pion(q.1 - 20.0, miks(self.futro, self.cien, 0.4), q.1 + 20.0, self.cien));
        } else if !z.stroj.buty {
            self.pletwa(p, (tyl.0 - 6.0, tyl.1 - 7.0), (tyl.0 + 20.0, tyl.1 + 2.0), 24.0, false);
        }
        if na_oczach {
            return;
        }
        let [(a, b), dalsza] = Self::przednie(z);
        if goly && z.slupek > 0.5 {
            self.pletwa_naga(p, dalsza, 25.0, true);
        }
        if z.stroj.rekawiczki {
            // Rysuje je szkielet na łapkach wystających z ubranka.
        } else if z.stroj.kurtka {
            let (ux, uy) = lerp_p((0.9, 0.35), kierunek(a, przod), z.slupek);
            self.pletwa(p, (przod.0 - ux * 9.0, przod.1 - uy * 9.0 - 5.0 * (1.0 - z.slupek)), (przod.0 + ux * 19.0, przod.1 + uy * 12.0), 26.0, false);
        } else {
            // Cień odcina płetwę od brzuszka.
            p.linia(&[(a.0 - 2.0, a.1 + 3.0), lerp_p(a, b, 0.86)], 25.0, alfa(ciemniej(self.cien, 0.5), 0.22));
            self.pletwa_naga(p, (a, b), 27.0, false);
        }
    }
}

impl Postac for Zwierzak {
    fn futro(&self) -> u32 {
        self.futro
    }
    fn lapki(&self) -> u32 {
        self.pletwy
    }
    fn ogon(&self, p: &mut Plotno, z: &Poza) {
        // Tylne płetwy leżą na ziemi i trzepoczą jak wachlarz.
        let y = if z.tyl > 0.5 { 5.0 } else { w_pozie(z, [(0., 34.), (0., 12.), (0., 9.), (0., 7.)]).1 };
        let m = rytm(z.czas, 2.2, 10.0, z.radosc, 0.0) * lerp(3.0, 11.0, z.radosc) * (1.0 - 0.8 * z.sen) + (z.krok * TAU).sin() * 9.0 * z.ruch.min(1.0);
        p.przesun(0.0, y);
        for (kat, d, dalsza) in [(24.0 + m * 0.7 + 8.0 * z.radosc, 37.0, true), (-3.0 + m.max(-4.0) - 6.0 * z.smutek, 41.0, false)] {
            p.grupa(|p| {
                p.obroc(kat, 0.0, 0.0);
                self.pletwa(p, (10.0, 0.0), (-d, -2.0), 27.0, dalsza);
            });
        }
    }
    fn wzor_tulowia(&self, p: &mut Plotno, z: &Poza) {
        self.wzor(p, z);
    }
    fn na_tulowiu(&self, p: &mut Plotno, z: &Poza) {
        let [_, (przod, _), ..] = stopy(z, oczy_na_plotnie(self, z));
        if z.zakrywa > 0.3 {
            return;
        }
        if z.stroj.rekawiczki {
            // W słupku dalsza rękawiczka jest przed brzuszkiem, a szkielet rysuje ją za nim.
            if z.slupek > 0.5 {
                rekawiczka(p, przod, true);
            }
        } else if z.stroj.kurtka {
            self.pletwa(p, (przod.0 - 4.0, przod.1 - 7.0), (przod.0 + 20.0, przod.1 + 1.0), 24.0, true);
        } else {
            self.pletwa_naga(p, Self::przednie(z)[1], 25.0, true);
        }
    }
    fn efekty(&self, p: &mut Plotno, z: &Poza) {
        if z.zakrywa <= 0.3 || z.stroj.rekawiczki {
            return;
        }
        // Płetwy na oczach leżą na głowie i zasłaniają łapki szkieletu.
        let ([blizsza, dalsza], [_, (d, _), _, (b, _)]) = (Self::przednie(z), stopy(z, oczy_na_plotnie(self, z)));
        for ((a, _), oko) in [(dalsza, d), (blizsza, b)] {
            let (ux, uy) = kierunek(a, oko);
            let nasada = if z.stroj.kurtka { (oko.0 - ux * 15.0, oko.1 - uy * 15.0) } else { a };
            self.pletwa_naga(p, (nasada, (oko.0 + ux * 13.0, oko.1 + uy * 13.0)), 31.0, false);
        }
    }
    fn tyl_tulowia(&self, p: &mut Plotno, _z: &Poza) {
        p.elipsa(110.0, 214.0, 60.0, 30.0, alfa(self.cien, 0.7));
        if self.wzor == Wzor::Harfa {
            // Dwa ramiona harfy schodzą od karku po bokach grzbietu.
            for s in [-1.0, 1.0] {
                let q = |x: f32, y: f32| (110.0 + s * x, y);
                p.plama(&[q(-2., 134.), q(12., 132.), q(28., 146.), q(37., 170.), q(33., 192.), q(25., 197.), q(21., 184.), q(21., 168.), q(11., 154.), q(-2., 152.)], self.kolor_wzoru);
            }
        }
        self.znaki(p, &[(92., 148., 5.), (112., 146., 4.5), (130., 150., 5.5), (102., 160., 5.5), (122., 164., 4.5), (84., 166., 5.), (140., 170., 5.), (108., 176., 5.), (92., 184., 4.5), (128., 182., 5.5), (112., 193., 4.5), (78., 184., 4.)]);
    }
    fn tyl_glowy(&self, p: &mut Plotno, _z: &Poza) {
        // Szczenię ma na głowie tylko delikatny puch.
        let ja = if self.wzor == Wzor::Puch { Zwierzak { kolor_wzoru: ciemniej(self.futro, 0.06), ..*self } } else { *self };
        ja.znaki(p, &[(-36., -14., 4.5), (-24., -30., 5.), (-6., -37., 4.2), (13., -33., 4.8), (31., -26., 4.4), (-14., -16., 5.), (7., -14., 4.2), (28., -6., 5.), (-41., 8., 4.), (-22., 4., 4.5), (0., 6., 5.), (18., 14., 4.4), (42., 10., 4.4), (-32., 24., 4.6), (-8., 25., 4.), (33., 28., 4.)]);
    }
    /// Przednie płetwy podpierają ją po bokach, na miejscu łapek szkieletu.
    fn tyl_na_wierzchu(&self, p: &mut Plotno, z: &Poza) {
        if !z.stroj.buty {
            for s in [-1.0, 1.0] {
                self.pletwa(p, (110.0 + s * 34.0, 193.0), (110.0 + s * 53.0, 207.0), 25.0 * -s, false);
            }
        }
    }
    /// Klaszcze płetwami do rytmu, a potem kładzie się i śpiewa, falując całym brzuszkiem.
    fn ruch_tanca(&self, b: f32, z: &mut Poza) -> Option<Uklad> {
        let (bum, bok, faluje) = (bum(b), na_boki(b), druga_czesc(b));
        z.slupek = 1.0 - faluje;
        let klask = lerp(0.3, -0.2, bum);
        z.lapki = (klask, klask);
        z.radosc = 1.0 - faluje;
        z.mrug = faluje;
        z.pysk = lerp(0.3, 0.9 * (0.5 - 0.5 * bok), faluje);
        z.glowa = (4.0 * bok * faluje, lerp(4.0 * bum, -7.0 * bok, faluje), lerp(7.0 * bok, -9.0 * bok, faluje));
        z.merda = lerp(9.0 * bok, 15.0 * bok, faluje);
        Some(Uklad { dx: 6.0 * bok * (1.0 - faluje), obrot: 4.0 * bok * (1.0 - faluje), sx: 1.0 + 0.05 * bok * faluje, sy: 1.0 - 0.05 * bok * faluje - 0.03 * bum * (1.0 - faluje), ..Default::default() })
    }
    fn chod(&self) -> Chod {
        Chod::Wlasny
    }
    fn zasieg_kroku(&self) -> f32 {
        WYMACH
    }
    fn uklad_glowy(&self, z: &Poza) -> Uklad {
        // W sztuczce głowa schodzi niżej, żeby piłka zmieściła się nad nosem; ugina się przy odbiciu.
        let t = z.trik;
        Uklad { lot: -25.0 * popis(t) - 5.0 * odbicie(t).1, obrot: 5.0 * popis(t) * chybot(t), ..Default::default() }
    }
    fn pod_glowa(&self, p: &mut Plotno, z: &Poza) {
        self.brzuszek(p, z);
    }
    fn uszy_tyl(&self, p: &mut Plotno, _z: &Poza) {
        if self.wzor == Wzor::Puch {
            for s in [-1.0, 1.0] {
                for (x, y, dx, dy) in [(44., 18., 10., 11.), (37., 29., 9., 12.)] {
                    kosmyk(p, (s * x, y), (s * (x + dx * 0.8), y + dy * 0.2), (s * (x + dx), y + dy), 17.0, ciemniej(self.futro, 0.06));
                }
            }
        }
    }
    fn wzor_glowy(&self, p: &mut Plotno, z: &Poza) {
        let gora = -52.0 * self.zadarta;
        match self.wzor {
            Wzor::Puch => {}
            Wzor::Harfa => {
                // Ciemna maska od czoła po brodę.
                p.plama(&[(8., -17.), (22., -25.), (42., -22.), (56., -6.), (55., 16.), (38., 36.), (8., 60.), (-22., 36.), (-39., 16.), (-40., -6.), (-26., -22.), (-6., -25.)].map(|(x, y)| (x, y + gora * 0.35)), self.kolor_wzoru);
            }
            _ => {
                for (x, y, r) in [(-38., -14., 4.5), (-26., -29., 5.), (-8., -38., 4.2), (12., -33., 4.8), (30., -36., 4.), (44., -21., 4.6), (-46., 4., 3.6), (0., -24., 3.2), (52., -5., 3.6), (-14., -21., 3.), (25., -23., 3.2)] {
                    if self.wzor == Wzor::Cetki {
                        p.elipsa(x, y, r, r * 0.8, self.kolor_wzoru);
                    } else {
                        p.elipsa(x, y, r * 1.35, r * 1.15, self.kolor_wzoru);
                        p.elipsa(x, y, r * 0.72, r * 0.58, ciemniej(self.futro, 0.06));
                    }
                }
                p.elipsa(8.0, 34.0 + gora, 34.0, 24.0, self.jasne);
            }
        }
        // Ciemne tło powiększa oczy szkieletu; mruga razem z nimi.
        if z.radosc <= 0.5 && z.sen <= 0.5 && z.mrug <= 0.7 {
            for (x, y) in self.oczy() {
                let (x, y) = (x + z.patrz.0 * 2.0, y + z.patrz.1 * 1.5);
                let s = 1.0 - z.mrug * 0.8;
                if self.wzor == Wzor::Harfa {
                    p.elipsa(x, y + 1.6 * z.mrug, 16.8, 19.4 * s, 0xD9D5DE);
                }
                p.elipsa(x, y + 1.6 * z.mrug, 14.0, 16.6 * s, pion(y - 8.0, CIEMNY, y + 17.0, 0x7E4B4A));
            }
        }
    }
    fn powieka(&self) -> P {
        (14.6, 17.2)
    }
    fn oczy(&self) -> [P; 2] {
        let y = 6.5 - 17.0 * self.zadarta;
        [(-16.0, y), (32.0, y)]
    }
    fn kolor_powieki(&self) -> Option<u32> {
        (self.wzor == Wzor::Harfa).then_some(self.kolor_wzoru)
    }
    fn pyszczek(&self, p: &mut Plotno, z: &Poza) {
        let harfa = self.wzor == Wzor::Harfa;
        if harfa {
            jasne_powieki(p, self.oczy(), z);
            // Brwi szkieletu są ciemne i giną na masce.
            let sila = z.smutek.max(z.zlosc);
            if sila > 0.1 {
                let (k, y) = if z.zlosc > z.smutek { (5.0 * sila, -20.0 + 3.0 * sila) } else { (-4.5 * sila, -20.0) };
                for (o, s) in self.oczy().into_iter().zip([1.0, -1.0]) {
                    p.linia(&[(o.0 - 9.0, o.1 + y - k * s), (o.0 + 9.0, o.1 + y + k * s)], 4.4, 0xFFF6E4);
                }
            }
        }
        // Kropki nad oczami, z których rosną „brwi” z wąsików.
        for (x, y) in self.oczy().into_iter().filter(|_| !crate::usposobienie::brwi(z)) {
            for dx in [-3.0, 3.5] {
                p.elipsa(x + dx, y - 22.0 + dx * dx * 0.1, 1.7, 1.7, alfa(if harfa { 0xFFFFFF } else { CIEMNY }, 0.6));
            }
        }
        p.przesun(0.0, -56.0 * self.zadarta);
        let drga = (z.czas * 2.9).sin() * 1.1 + 4.0 * z.radosc - 4.0 * z.smutek;
        for s in [-1.0, 1.0] {
            for (y, dy) in [(21.5, 0.0), (24.5, 5.0), (27.5, 10.0)] {
                p.linia(&[(8.0 + s * 14.0, y), (8.0 + s * 25.0, y + dy * 0.4 - 1.5 - drga * 0.4), (8.0 + s * 35.0, y + dy - drga)], 1.9, self.wasy);
            }
        }
        usmiech(p, 8.0, 22.5, z);
        let k = if self.wzor == Wzor::Puch { 0xF1F2F5 } else { self.jasne };
        for s in [-1.0, 1.0] {
            p.elipsa(8.0 + s * 8.8, 21.0, 11.5, 9.2, promien((8.0 + s * 8.0, 17.0), 14.0, jasniej(k, 0.5), ciemniej(k, 0.04)));
            for (x, y) in [(12.5, 19.5), (9.5, 24.0), (15.5, 23.5)] {
                p.elipsa(8.0 + s * x, y, 1.1, 1.1, alfa(CIEMNY, 0.45));
            }
        }
        if z.smutek.max(z.zlosc) > 0.5 {
            usmiech(p, 8.0, 23.0, z);
        } else {
            for s in [-1.0, 1.0] {
                p.linia(&[(8.0 + s * 17.0, 26.0), (8.0 + s * 9.0, 30.5), (8.0, 24.5)], 2.7, CIEMNY);
            }
        }
        p.linia(&[(8., 17.), (8., 24.5)], 2.5, CIEMNY);
        p.plama(&[(-0.5, 11.5), (8., 9.), (16.5, 11.5), (14.5, 16.), (8., 19.5), (1.5, 16.)], CIEMNY);
        p.elipsa(5.0, 12.4, 3.0, 1.5, alfa(0xFFFFFF, 0.7));
    }
    fn uszy_przod(&self, p: &mut Plotno, z: &Poza) {
        if self.wzor == Wzor::Puch && !z.stroj.czapka && self.zadarta < 0.3 {
            let w = (z.czas * 1.9).sin() * 1.5 - (z.krok * TAU * 2.0).sin() * 3.0 * z.ruch;
            for (a, s, b) in [((-1., -42.), (-6., -49.), (-13., -51.)), ((5., -42.), (6., -50.), (14., -54.))] {
                kosmyk(p, a, s, (b.0 + w, b.1), 11.0, self.futro);
            }
        }
    }

    fn sztuczka(&self) -> (&'static str, f32) {
        ("Piłka na nosie i brawa", 3.8)
    }
    fn calosc(&self, p: &mut Plotno, z: &Poza) -> bool {
        if self.gotowa {
            return false;
        }
        let t = z.trik;
        let w = popis(t);
        let mut ja = Zwierzak { gotowa: true, ..*self };
        let mut z1 = *z;
        let naga = !z.stroj.kurtka && !z.stroj.spodenki;
        if naga {
            z1.ruch *= 0.35; // schowane nogi nie mogą wystawać spod brzuszka
            ja.na_pletwach = std::mem::take(&mut z1.stroj.rekawiczki);
        }
        if t > 0.0 {
            // W czapce nie zadziera głowy (nos wszedłby pod futerko), tylko trzyma piłkę na jej rąbku.
            ja.zadarta = if z.stroj.czapka { 0.0 } else { w };
            let klask = 0.5 - 0.5 * (gladko(t, 0.3, 0.8) * 5.0 * TAU).cos();
            (z1.slupek, z1.siad, z1.sen, z1.ruch) = (w, z.siad * (1.0 - w), z.sen * (1.0 - w), z1.ruch * (1.0 - w));
            // Ujemne = niżej i do środka, tam płetwy się spotykają.
            let l = lerp(-0.2, 0.22, klask) * w;
            z1.lapki = (l, l);
            z1.patrz = lerp_p(z.patrz, (0.25 * chybot(t), -0.6), w);
            z1.pysk = z.pysk.max(0.5 * klask * w);
            z1.mrug = z.mrug.max((4.6 * ja.zadarta * (1.0 - ja.zadarta)).min(1.0));
            z1.radosc = if t > 0.86 && t < 0.97 { 1.0 } else { z.radosc };
        }
        let zamach = gladko(t, 0.0, 0.05) * (1.0 - gladko(t, 0.06, 0.13)) + 0.5 * odbicie(t).1;
        // Idzie jak foka: brzuszek sunie falą, na zmianę spłaszczony i wyciągnięty.
        let fala = if naga { (z.krok * TAU).sin() * 0.06 * z.ruch } else { 0.0 };
        p.grupa(|p| {
            p.skaluj(1.0 + fala + 0.05 * zamach, 1.0 - fala - 0.07 * zamach, OS, ZIEMIA);
            rysuj(p, &ja, &z1);
        });
        if t > 0.08 && t < 0.97 {
            const R: f32 = 21.0;
            let (u, g) = (ja.uklad_glowy(&z1), srodek_glowy(self, &z1));
            let nos = if z.stroj.czapka { -36.0 } else { 10.0 - 56.0 * ja.zadarta };
            let gora = (g.0 + 8.0 + chybot(t) * (5.0 - nos * 0.09), g.1 - u.lot + nos - R - 1.0 - odbicie(t).0);
            // Z płetw łukiem obok głowy na nos, na koniec tą samą drogą z powrotem.
            let f = gladko(t, 0.15, 0.25) * (1.0 - gladko(t, 0.79, 0.88));
            let luk = (f * PI).sin();
            let q = lerp_p((132.0, 180.0), gora, f);
            let s = gladko(t, 0.08, 0.14) * (1.0 - gladko(t, 0.89, 0.96));
            pilka(p, (q.0 + 46.0 * luk, q.1 - 8.0 * luk), (R * s).max(0.5), t * 500.0);
        }
        // Kreski przy każdym klaśnięciu.
        let k = (gladko(t, 0.3, 0.8) * 5.0 + 0.2).fract();
        if t > 0.33 && t < 0.79 && k < 0.45 {
            for s in [-1.0, 1.0] {
                kreski(p, (134.0, 188.0), s, k);
            }
        }
        // To samo przy klepnięciu w brzuszek, raz z jednej, raz z drugiej strony.
        let nr = z.odruch * 10.0 + 0.1;
        let (w, k) = (klepie(z.odruch).0, nr.fract());
        if w > 0.5 && k < 0.45 {
            let s = if nr as i32 % 2 == 0 { 1.0 } else { -1.0 };
            kreski(p, (116.0 + s * 12.0, 186.0), s, k);
        }
        true
    }

    fn odruch(&self) -> (&'static str, f32) {
        ("Klepie się po brzuszku", 2.6)
    }
    fn ruch_odruchu(&self, k: f32, z: &mut Poza) -> Uklad {
        let (w, p) = klepie(k);
        let zamach = gladko(k, 0.0, 0.06) * (1.0 - gladko(k, 0.06, 0.16));
        z.slupek = w;
        // Płetwy na zmianę: 0.4 = uniesiona, -0.12 = klepie.
        z.lapki = (w * lerp(-0.12, 0.4, 0.5 + 0.5 * p), w * lerp(-0.12, 0.4, 0.5 - 0.5 * p));
        z.radosc = if (0.14..0.9).contains(&k) { 1.0 } else { 0.0 };
        Uklad { obrot: 3.0 * w * (k * TAU * 3.0).sin(), sx: 1.0 + 0.05 * zamach, sy: 1.0 - 0.09 * zamach, ..Default::default() }
    }

    fn domek(&self) -> &'static str {
        "kra na zimnym morzu"
    }
    fn w_domku(&self) -> P {
        (-4.0, -26.0)
    }
    fn domek_tyl(&self, p: &mut Plotno, czas: f32) {
        // Lodowe skałki za krą.
        for (q, k0, k1) in [
            (vec![(12., 190.), (24., 122.), (44., 84.), (58., 92.), (78., 142.), (86., 192.)], 0xE9F7FD, 0x8FC4E0),
            (vec![(134., 192.), (146., 118.), (164., 58.), (180., 52.), (196., 96.), (210., 190.)], 0xF1FBFF, 0x84BBDB),
            (vec![(50., 194.), (66., 116.), (92., 62.), (112., 34.), (130., 52.), (146., 106.), (166., 194.)], 0xFFFFFF, 0xA3D2EA),
        ] {
            p.wypelnij(&wielokat(&q), pion(40.0, k0, 192.0, k1));
        }
        for (q, a) in [([(112., 34.), (130., 52.), (146., 106.), (166., 194.), (122., 194.), (120., 100.)], 0.5), ([(180., 52.), (196., 96.), (210., 190.), (184., 190.), (182., 110.), (178., 80.)], 0.5), ([(44., 84.), (58., 92.), (78., 142.), (86., 192.), (56., 190.), (50., 130.)], 0.45)] {
            p.wypelnij(&wielokat(&q), alfa(0x6FAACE, a));
        }
        // Śnieg na czubkach i mrugające kryształki.
        p.plama(&[(92., 66.), (98., 48.), (112., 31.), (126., 44.), (134., 64.), (124., 60.), (116., 72.), (106., 62.)], 0xFFFFFF);
        p.plama(&[(159., 76.), (163., 57.), (172., 48.), (182., 52.), (189., 72.), (180., 68.), (171., 80.)], 0xFFFFFF);
        p.plama(&[(33., 106.), (38., 88.), (48., 80.), (59., 90.), (64., 108.), (54., 101.), (44., 112.)], 0xFFFFFF);
        for (i, (x, y)) in [(76., 128.), (150., 130.), (194., 126.), (34., 146.)].into_iter().enumerate() {
            let r = 6.0 * (czas * 1.3 + i as f32 * 1.7).sin().max(0.0);
            if r > 1.0 {
                p.plama(&[(x, y - r), (x + r * 0.22, y - r * 0.22), (x + r, y), (x + r * 0.22, y + r * 0.22), (x, y + r), (x - r * 0.22, y + r * 0.22), (x - r, y), (x - r * 0.22, y - r * 0.22)], 0xFFFFFF);
            }
        }
        // Kra: boczna ścianka i ośnieżony wierzch.
        p.plama(&[(8., 186.), (30., 176.), (110., 172.), (190., 176.), (212., 186.), (208., 210.), (184., 224.), (110., 228.), (36., 224.), (12., 210.)], pion(184.0, 0xBFE6F6, 224.0, 0x5FA5CF));
        p.plama(&[(8., 186.), (24., 177.), (60., 173.), (110., 171.), (160., 173.), (196., 177.), (212., 186.), (196., 195.), (166., 197.), (140., 203.), (104., 200.), (72., 204.), (44., 197.), (22., 195.)], pion(172.0, 0xFFFFFF, 204.0, 0xDDEFF8));
    }
    fn domek_przod(&self, p: &mut Plotno, czas: f32) {
        for (x, y0, y1) in [(36., 203., 214.), (88., 206., 216.), (150., 205., 217.), (188., 200., 211.)] {
            p.linia(&[(x, y0), (x + 4.0, y1)], 2.6, alfa(0xFFFFFF, 0.6));
        }
        // Rybka wyskakuje z wody co kilka sekund.
        let f = (czas / 4.5).fract() / 0.24;
        if f < 1.0 {
            p.grupa(|p| {
                p.przesun(lerp(160.0, 204.0, f), 222.0 - (f * PI).sin() * 34.0);
                p.obroc(lerp(-58.0, 58.0, f), 0.0, 0.0);
                p.plama(&[(-8., 0.), (-17., -7.), (-15., 0.), (-17., 7.)], 0xF08A4B);
                p.plama(&[(-10., 0.), (-2., -6.), (8., -4.5), (12., 0.), (8., 4.5), (-2., 6.)], pion(-6.0, 0xFFB067, 6.0, 0xF08A4B));
                p.elipsa(6.5, -1.2, 1.5, 1.5, CIEMNY);
            });
        }
        // Dwa rzędy fal przed krą.
        for (rzad, k0, k1) in [(0.0, 0x7CC7E6, 0x4C9DCB), (1.0, 0x5BB2DB, 0x3A86B8)] {
            let y = 214.0 + rzad * 7.0;
            let fala: Vec<P> = (0..=12).map(|i| (10.0 + i as f32 * 16.7, y + (czas * (1.6 - 0.4 * rzad) + i as f32 * 1.35 + rzad * 2.0).sin() * 2.4)).collect();
            let mut woda = fala.clone();
            woda.extend([(214., 226.), (190., 233.), (110., 235.), (30., 233.), (6., 226.)]);
            p.plama(&woda, pion(y, k0, 235.0, k1));
            p.linia(&fala[1..12], 2.6, alfa(0xFFFFFF, 0.75));
        }
    }
}

/// Jak bardzo trwa popis: wstaje na początku, siada na końcu.
fn popis(t: f32) -> f32 {
    gladko(t, 0.06, 0.18) * (1.0 - gladko(t, 0.86, 0.98))
}
/// Odruch: jak bardzo siedzi w słupku i która płetwa jest w górze (-1..1).
fn klepie(k: f32) -> (f32, f32) {
    (gladko(k, 0.05, 0.17) * (1.0 - gladko(k, 0.86, 0.98)), (k * TAU * 5.0).cos())
}
/// Kreski uderzenia rozchodzące się od `q` w stronę `s`; `k` 0..0.45.
fn kreski(p: &mut Plotno, q: P, s: f32, k: f32) {
    for (dx, dy) in [(24., -8.), (28., 4.), (22., 15.)] {
        let r = 1.0 + 0.7 * k;
        p.linia(&[(q.0 + s * dx * r, q.1 + dy * r), (q.0 + s * dx * (r + 0.28), q.1 + dy * (r + 0.28))], 3.2, alfa(0xFFD65A, 1.0 - k * 1.8));
    }
}
/// Chybotanie piłki i głowy na boki.
fn chybot(t: f32) -> f32 {
    (t * 5.0 * TAU).sin() * gladko(t, 0.24, 0.32) * (1.0 - gladko(t, 0.76, 0.84))
}
/// Wysokość piłki nad nosem i ugięcie karku tuż po odbiciu.
fn odbicie(t: f32) -> (f32, f32) {
    let ugiecie = |od: f32| gladko(t, od, od + 0.02) * (1.0 - gladko(t, od + 0.02, od + 0.08));
    let skok = |a: f32, b: f32, h: f32| if t > a && t < b { let u = (t - a) / (b - a); h * 4.0 * u * (1.0 - u) } else { 0.0 };
    (skok(0.42, 0.5, 13.0) + skok(0.6, 0.69, 15.0), ugiecie(0.24) + 0.7 * ugiecie(0.5) + 0.8 * ugiecie(0.69) + ugiecie(0.76))
}
/// Plażowa piłka w kolorowe kliny.
fn pilka(p: &mut Plotno, (x, y): P, r: f32, kat: f32) {
    let Some(kolo) = elipsa(x, y, r, r) else { return };
    p.wypelnij(&kolo, 0xFFFFFF);
    p.przytnij(&kolo, |p| {
        p.grupa(|p| {
            p.przesun(x - r * 0.2, y - r * 0.2);
            p.obroc(kat, 0.0, 0.0);
            for k in [0xF25353, 0xFFC93C, 0x4A93DB] {
                p.obroc(120.0, 0.0, 0.0);
                p.plama(&[(0., 0.), (r * 0.8, -r * 0.42), (r * 1.6, -r * 0.5), (r * 1.7, r * 0.5), (r * 0.8, r * 0.42)], k);
            }
            p.elipsa(0.0, 0.0, r * 0.2, r * 0.2, 0xFFF3D6);
        });
        p.elipsa(x + r * 0.35, y + r * 0.55, r * 1.1, r * 0.75, alfa(0x3B3A66, 0.12));
        p.elipsa(x - r * 0.42, y - r * 0.5, r * 0.24, r * 0.15, alfa(0xFFFFFF, 0.8));
    });
}

/// Odmiany do wyboru w oknie; pierwsza jest domyślna.
pub const ODMIANY: &[super::Odmiana] = &[("Szara", &SZARA), ("Pospolita", &POSPOLITA), ("Obrączkowana", &OBRACZKOWANA), ("Harfowa", &HARFOWA)];

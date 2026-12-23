use super::{panda::gladko, pies::kolor_oczu};
use crate::{plotno::*, szkielet::*};
use std::f32::consts::{PI, TAU};

/// Kangur zawsze stoi na tylnych łapach (`slupek` szkieletu), a zamiast chodzić skacze.
pub struct Zwierzak {
    futro: u32,
    /// Brzuch, kieszonka i pyszczek.
    jasne: u32,
    /// Końcówki łapek i smuga na policzku.
    ciemne: u32,
    lapki: u32,
    uszy: u32,
    srodek_ucha: u32,
    nos: u32,
    oczy: Option<u32>,
    /// Ciemne pierścienie na ogonie i pręga na grzbiecie.
    obraczki: bool,
    /// Długość uszu.
    ucho: f32,
    /// Tylko w ruchu i sztuczce: skok (-1 wybicie, 1 lądowanie) i ręka grzebiąca w kieszonce.
    skok: f32,
    grzebie: f32,
}
const RUDY: Zwierzak = Zwierzak { futro: 0xD9864F, jasne: 0xFCE6CB, ciemne: 0x5B3B40, lapki: 0xD07C47, uszy: 0xC97542, srodek_ucha: 0xF8CDB4, nos: CIEMNY, oczy: None, obraczki: false, ucho: 1.0, skok: 0.0, grzebie: 0.0 };
const SZARY: Zwierzak = Zwierzak { futro: 0xA39A9C, jasne: 0xEFE8E4, ciemne: 0x4A414A, lapki: 0x958B8E, uszy: 0x857B80, srodek_ucha: 0xE9CFC8, ..RUDY };
const WALABIA: Zwierzak = Zwierzak { futro: 0xB7A093, jasne: 0xFFF6E8, ciemne: 0x5D4038, lapki: 0xE2904A, uszy: 0xE2904A, srodek_ucha: 0xFFE0C0, obraczki: true, ucho: 0.84, ..RUDY };
const ALBINOS: Zwierzak = Zwierzak { futro: 0xFFF6F0, jasne: 0xFFFFFF, ciemne: 0xF3C9C4, lapki: 0xFBECE5, uszy: 0xF8E4DC, srodek_ucha: 0xF7B1B4, nos: 0xEE8795, oczy: Some(0xD9546E), ..RUDY };

/// Stopa albo dłoń tam, gdzie stawia ją szkielet.
fn koniec(z: &Poza, stoi: P, siedzi: P, spi: P, slupek: P, faza: f32) -> P {
    let q = lerp_p(lerp_p(lerp_p(stoi, siedzi, z.siad), spi, z.sen), slupek, z.slupek);
    (q.0 + (z.czas * 7.0 + faza * TAU).sin() * 4.0 * z.wisi, q.1 + 5.0 * z.wisi)
}

impl Zwierzak {
    /// Poza, w której naprawdę stoi: słupek, tylko śpi na leżąco.
    fn pionowo(z: &Poza) -> Poza {
        Poza { slupek: z.slupek.max((1.0 - z.sen) * (1.0 - 0.3 * z.siad)), lapki: (z.lapki.0.max(0.13), z.lapki.1.max(0.1)), trik: 0.0, ..*z }
    }
    /// Jeden sus na cykl kroku, obie nogi razem.
    fn sus(z: &Poza) -> Uklad {
        let (sila, lot) = (z.ruch.min(1.4), (z.krok * PI).sin());
        Uklad {
            // W czapce jest mniej miejsca u góry.
            lot: if z.stroj.czapka { 7.0 } else { 13.0 } * lot * sila,
            obrot: -7.0 * (z.krok * PI).cos() * sila,
            sx: 1.0 + 0.05 * (1.0 - lot).powi(3) * sila,
            sy: 1.0 - 0.07 * (1.0 - lot).powi(3) * sila,
            ..Default::default()
        }
    }
    fn dlon_b(&self, z: &Poza) -> P {
        let q = koniec(z, (123., 204.), (127., 205.), (144., 206.), lerp_p((116., 170.), (47., 100.), z.lapki.0), 0.5);
        self.na_oku(z, 0, lerp_p(q, z.chwyt.1, z.chwyt.0))
    }
    fn dlon_d(&self, z: &Poza) -> P {
        self.na_oku(z, 1, koniec(z, (148., 203.), (149., 204.), (166., 205.), lerp_p((146., 168.), (190., 100.), z.lapki.1), 0.0))
    }
    /// Dłoń w drodze na oko, tak jak prowadzi ją szkielet.
    fn na_oku(&self, z: &Poza, i: usize, q: P) -> P {
        let (g, o) = (srodek_glowy(self, z), self.oczy()[i]);
        lerp_p(q, (g.0 + o.0, g.1 + o.1 + 1.0), z.zakrywa)
    }
    /// Długa stopa z ciemnymi palcami.
    fn stopa(&self, p: &mut Plotno, (x, y): P, dalsza: bool) {
        let cien = |k: u32| if dalsza { ciemniej(k, 0.22) } else { k };
        let ksztalt = plama(&[(x - 11.0, y - 6.0), (x + 4.0, y - 9.0), (x + 20.0, y - 4.0), (x + 27.0, y + 2.5), (x + 20.0, y + 7.0), (x - 6.0, y + 7.0), (x - 13.0, y + 2.0)]);
        p.wypelnij(&ksztalt, cien(self.lapki));
        p.przytnij(&ksztalt, |p| {
            p.elipsa(x + 25.0, y, 12.0, 14.0, cien(self.ciemne));
        });
        for d in [15.0, 21.0] {
            p.linia(&[(x + d, y + 0.5), (x + d + 1.0, y + 4.5)], 1.8, alfa(jasniej(self.ciemne, 0.5), 0.6));
        }
    }
    fn dlon(&self, p: &mut Plotno, (x, y): P, s: f32, dalsza: bool) {
        p.elipsa(x + 3.0, y - 1.0, 13.6 * s, 9.6 * s, if dalsza { ciemniej(self.ciemne, 0.15) } else { self.ciemne });
        for d in [4.0, 9.0] {
            p.linia(&[(x + d, y + 1.0), (x + d + 0.5, y + 5.0)], 1.8 * s, alfa(jasniej(self.ciemne, 0.5), 0.6));
        }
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
        let macha = rytm(z.czas, 1.8, 9.0, z.radosc, 0.0) * lerp(2.0, 6.0, z.radosc) * (1.0 - z.sen * 0.8);
        p.obroc(macha + 9.0 * z.zlosc + 14.0 * self.skok.max(0.0) - 8.0 * self.skok.min(0.0), 0.0, 0.0);
        // Gruby u nasady, zwęża się i na końcu lekko podnosi.
        let os = miedzy(&[(12., -4.), (-10., 4.), (-32., 10.), (-52., 7.), (-65., -8.)], &[(16., 2.), (-6., 10.), (-22., 12.), (-35., 4.), (-36., -14.)], z.sen);
        // Od tyłu wyrasta ze środka pleców i leży na podłodze.
        let (os, gr) = if z.tyl > 0.5 { ([(25., -18.), (8., -4.), (-18., 3.), (-44., 0.), (-58., -15.)], [10.0, 15.0, 11.5, 8.5, 5.5]) } else { (os, [22.0, 15.0, 10.5, 8.0, 5.5]) };
        let ogon = zwezany(&os, gr);
        let (kx, ky) = kierunek(os[3], os[4]);
        p.wypelnij(&ogon, pion(-16.0, jasniej(self.futro, 0.06), 20.0, ciemniej(self.futro, 0.16)));
        p.przytnij(&ogon, |p| {
            if self.obraczki {
                for i in 0..6 {
                    let t = 1.0 + i as f32 * 0.52;
                    let (j, f) = (t as usize, t.fract());
                    let (x, y) = lerp_p(os[j], os[j + 1], f);
                    let (kx, ky) = kierunek(os[j], os[j + 1]);
                    p.linia(&[(x - ky * 18.0, y + kx * 18.0), (x + ky * 18.0, y - kx * 18.0)], 5.6, self.ciemne);
                }
            } else {
                p.linia(&[lerp_p(os[3], os[4], 0.55), (os[4].0 + kx * 9.0, os[4].1 + ky * 9.0)], 20.0, self.ciemne);
            }
        });
    }
    fn wzor_tulowia(&self, p: &mut Plotno, z: &Poza) {
        let s = lerp_p((126., 210.), (120., 172.), z.slupek);
        p.elipsa(s.0, s.1, lerp(34.0, 24.0, z.slupek), lerp(18.0, 42.0, z.slupek), self.jasne);
        if self.obraczki {
            p.linia(&[lerp_p((46., 184.), (82., 196.), z.slupek), lerp_p((70., 164.), (82., 158.), z.slupek), lerp_p((108., 162.), (98., 126.), z.slupek)], 12.0, self.ciemne);
        }
    }
    fn na_tulowiu(&self, p: &mut Plotno, z: &Poza) {
        if !z.stroj.spodenki {
            // Udo i kieszonka z ciemnym wejściem; `grzebie` wypycha ją od środka.
            let (x, y) = lerp_p((112., 206.), (122., 189.), z.slupek);
            let kieszen = miks(self.jasne, self.futro, 0.3);
            let s = lerp(0.6, 1.0, z.slupek);
            if z.sen < 0.5 {
                let g = self.grzebie * 3.0;
                p.elipsa(x, y - 7.0 * s, 20.5 * s, 6.5 * s, ciemniej(self.futro, 0.5));
                p.plama(&[(x - 21.0 * s, y - 7.0 * s), (x - 10.0 * s, y - 3.0 * s), (x + 2.0, y - 2.0 * s), (x + 12.0 * s, y - 3.5 * s), (x + 21.0 * s, y - 7.0 * s), (x + 20.0 * s + g, y + 8.0 * s), (x + 9.0 * s + g, y + 17.0 * s), (x - 9.0 * s, y + 17.0 * s), (x - 20.0 * s, y + 8.0 * s)], pion(y - 8.0, kieszen, y + 17.0, ciemniej(kieszen, 0.12)));
                p.linia(&[(x - 20.0 * s, y - 6.0 * s), (x - 9.0 * s, y - 2.0 * s), (x + 2.0, y - 0.8 * s), (x + 12.0 * s, y - 2.4 * s), (x + 20.0 * s, y - 6.0 * s)], 3.6, self.jasne);
            }
            let u = lerp_p((68., 190.), (92., 188.), z.slupek);
            p.elipsa(u.0, u.1, 21.0, 19.0, pion(168.0, self.lapki, 208.0, ciemniej(self.lapki, 0.1)));
        }
        if !z.stroj.buty {
            self.stopa(p, koniec(z, (102., 203.), (116., 204.), (90., 205.), (131., 204.), 0.5), true);
        }
        if !z.stroj.rekawiczki && z.zakrywa <= 0.3 {
            self.dlon(p, self.dlon_d(z), 1.0 - z.sen, true);
        }
    }
    fn efekty(&self, p: &mut Plotno, z: &Poza) {
        if !z.stroj.buty {
            self.stopa(p, koniec(z, (77., 204.), (97., 205.), (72., 206.), (96., 206.), 0.0), false);
        }
        if !z.stroj.rekawiczki && z.sen < 0.6 {
            self.dlon(p, self.dlon_b(z), 1.0 - z.sen, false);
            if z.zakrywa > 0.3 {
                self.dlon(p, self.dlon_d(z), 1.0 - z.sen, false);
            }
        }
        // Do boksu zakłada rękawice, także gdy boksuje do muzyki.
        let s = (gladko(z.odruch, 0.02, 0.1) - gladko(z.odruch, 0.88, 0.97)).max(z.sluchawki * gladko(z.zlosc, 0.1, 0.5));
        if s > 0.03 {
            // Na wełnianą rękawiczkę trzeba większej.
            let s = if z.stroj.rekawiczki { s * 1.3 } else { s };
            for (q, bok) in [(self.dlon_d(z), 1.0), (self.dlon_b(z), -1.0)] {
                p.grupa(|p| {
                    p.przesun(q.0 + 3.0, q.1 - 3.0);
                    p.skaluj(s * bok, s, 0.0, 0.0);
                    p.linia(&[(-5., 13.), (6., 12.)], 9.0, 0xFFF3DC);
                    p.elipsa(-10.0, 1.0, 7.0, 8.5, 0xC9303F);
                    p.elipsa(1.0, -1.0, 15.5, 14.0, promien((-4.0, -6.0), 24.0, 0xF7645C, 0xCB3040));
                    p.elipsa(-3.0, -7.0, 4.6, 3.0, alfa(0xFFFFFF, 0.5));
                });
            }
        }
    }
    /// Uszy potrzebują miejsca, więc głowa jest mniejsza i niżej niż w zwykłym słupku. W kurtce pilnuje kołnierza.
    fn uklad_glowy(&self, z: &Poza) -> Uklad {
        let (dx, lot) = if z.stroj.kurtka { (-1.0, -5.0) } else { (5.0, -12.0) };
        let (dx, lot) = lerp_p((dx, lot), (-1.8, -1.9), z.zakrywa);
        Uklad { dx: dx * z.slupek - 2.0 * z.sen, lot: lot * z.slupek, sx: 0.88, sy: 0.88, obrot: 4.0 * self.skok, ..Default::default() }
    }
    /// Punkt (8, 26) mniejszej głowy przeniesiony razem ze słupkiem i susem.
    fn przesun_pysk(&self, z: &Poza) -> P {
        let (g, w) = (srodek_glowy(self, z), Self::pionowo(z));
        let (n, u) = (srodek_glowy(self, &w), self.uklad_glowy(&w));
        let q = Self::sus(z).punkt((n.0 + u.dx + 8.0 * u.sx, n.1 - u.lot + 26.0 * u.sy));
        (q.0 - g.0 - 8.0, q.1 - g.1 - 26.0)
    }
    fn uszy_tyl(&self, p: &mut Plotno, z: &Poza) {
        // Każde ucho nasłuchuje osobno, w skoku kładą się do tyłu.
        let maj = (z.czas * 1.7).sin() * 2.0 + (z.czas * 12.0).sin() * 3.0 * z.radosc - 12.0 * self.skok;
        let slucha = (z.czas * 0.9).sin().max(0.0).powi(6) * 16.0 * (1.0 - z.sen);
        for (x, s) in [(-29.0, 1.0), (39.0, -1.0)] {
            p.grupa(|p| {
                p.przesun(x, -30.0);
                p.skaluj(s, 1.0, 0.0, 0.0);
                p.obroc(maj * s - 17.0 - slucha * s.max(0.0) - 60.0 * z.smutek * (1.0 - z.sen) - 34.0 * z.zlosc - 18.0 * z.sen, 0.0, 0.0);
                p.skaluj(1.0, self.ucho, 0.0, 0.0);
                let ucho = plama(&[(-11., 12.), (-16., -10.), (-15., -34.), (-4., -50.), (8., -38.), (14., -13.), (11., 12.)]);
                p.wypelnij(&ucho, pion(-48.0, ciemniej(self.uszy, 0.12), 4.0, self.uszy));
                if z.tyl > 0.5 {
                    p.linia(&[(-2., -34.), (-1., -20.), (0., -4.)], 3.0, alfa(ciemniej(self.uszy, 0.5), 0.3));
                } else {
                    p.plama(&[(-5., 8.), (-9., -10.), (-9., -30.), (-3., -40.), (3., -31.), (7., -11.), (5., 8.)], self.srodek_ucha);
                }
            });
        }
    }
    fn wzor_glowy(&self, p: &mut Plotno, _z: &Poza) {
        // Ciemna smuga od nosa i jasny policzek pod nią, dalej podłużny jasny pysk.
        for s in [-1.0, 1.0] {
            p.linia(&[(8.0 + s * 12.0, 20.0), (8.0 + s * 34.0, 23.0), (8.0 + s * 62.0, 12.0)], 9.0, alfa(self.ciemne, 0.3));
            p.linia(&[(8.0 + s * 10.0, 31.0), (8.0 + s * 34.0, 33.0), (8.0 + s * 64.0, 22.0)], 13.0, self.jasne);
        }
        p.plama(&[(8., -13.), (15., -2.), (23., 11.), (31., 26.), (24., 42.), (8., 48.), (-8., 42.), (-15., 26.), (-7., 11.), (1., -2.)], self.jasne);
    }
    fn pyszczek(&self, p: &mut Plotno, z: &Poza) {
        if let Some(k) = self.oczy {
            kolor_oczu(p, self.oczy(), z, k);
        }
        usmiech(p, 8.0, 23.5, z);
        p.plama(&[(-2., 13.5), (8., 10.5), (18., 13.5), (16.5, 20.), (8., 24.5), (-0.5, 20.)], self.nos);
        p.elipsa(5.0, 14.0, 3.6, 1.8, alfa(0xFFFFFF, 0.7));
        for (x, y) in [(-6., 29.), (-9., 25.), (22., 29.), (25., 25.)] {
            p.elipsa(x, y, 1.3, 1.3, alfa(self.ciemne, 0.6));
        }
    }

    fn chod(&self) -> Chod {
        Chod::Wlasny
    }
    /// Długie susy.
    fn zasieg_kroku(&self) -> f32 {
        18.0
    }
    fn je_popcorn(&self) -> crate::tyl::Je {
        crate::tyl::Je::Lapka
    }
    fn tyl_tulowia(&self, p: &mut Plotno, _z: &Poza) {
        if self.obraczki {
            // Pręga na grzbiecie, taka jak z boku.
            p.linia(&[(110., 112.), (111., 150.), (109., 188.)], 13.0, self.ciemne);
            return;
        }
        // Ciemniejszy płaszczyk na plecach.
        p.plama(&[(110., 104.), (134., 122.), (136., 152.), (124., 182.), (110., 192.), (96., 182.), (84., 152.), (86., 122.)], alfa(ciemniej(self.uszy, 0.2), 0.32));
    }
    fn tyl_glowy(&self, p: &mut Plotno, _z: &Poza) {
        if self.obraczki {
            p.plama(&[(-17., -56.), (17., -56.), (12., -22.), (7., 14.), (7., 56.), (-7., 56.), (-7., 14.), (-12., -22.)], self.ciemne);
        } else {
            // Ciemniejszy czubek głowy między uszami.
            p.plama(&[(-46., -40.), (-26., -60.), (26., -60.), (46., -40.), (30., -20.), (12., -8.), (0., 6.), (-12., -8.), (-30., -20.)], alfa(ciemniej(self.uszy, 0.2), 0.32));
        }
    }
    fn tyl_grzbiet(&self, p: &mut Plotno, z: &Poza) {
        // Ciemna dłoń na końcu łapki, którą sięga do kubełka; na tle pleców jeszcze jej nie widać.
        if crate::tyl::wyciagnieta(z) && !z.stroj.rekawiczki {
            let d = crate::tyl::dlon(z);
            p.elipsa(d.0 + 1.0, d.1, 11.5, 9.5, alfa(self.ciemne, gladko(d.0, 140.0, 150.0)));
            if crate::tyl::z_ziarnem(z) {
                crate::tyl::ziarno(p, d.0 + 1.0, d.1 - 10.0, 8.0, 0.4);
            }
        }
    }
    /// Boksuje w rękawicach w rytm, a potem skacze na dwóch łapach coraz wyżej.
    fn ruch_tanca(&self, b: f32, z: &mut Poza) -> Option<Uklad> {
        let (bum, bok, t) = (bum(b), na_boki(b), b.rem_euclid(8.0));
        let skacze = gladko(t, 3.6, 4.1) - gladko(t, 7.4, 8.0);
        let boks = 1.0 - skacze;
        // Lewa bije w parzyste uderzenia, prawa w nieparzyste.
        let (l, p) = (bok.max(0.0).powi(2), (-bok).max(0.0).powi(2));
        z.slupek = 1.0;
        z.lapki = ((0.3 + 0.6 * l) * boks + 0.35 * skacze, (0.3 + 0.6 * p) * boks + 0.35 * skacze);
        (z.zlosc, z.radosc, z.pysk) = (0.7 * boks, skacze, 0.3);
        z.glowa = (8.0 * (p - l) * boks, 5.0 * bum, 8.0 * bok * boks);
        z.merda = 6.0 * bok * boks - 10.0 * bum * skacze;
        let laduje = bum * bum * skacze;
        let wysoko = lerp(20.0, 38.0, (t - 4.0).clamp(0.0, 3.0) / 3.0);
        Some(Uklad {
            dx: 11.0 * (p - l) * boks,
            lot: (1.0 - bum) * (5.0 * boks + wysoko * skacze),
            obrot: 5.0 * (p - l) * boks,
            sx: 1.0 + 0.07 * laduje,
            sy: 1.0 - 0.1 * laduje + 0.03 * (1.0 - bum) * skacze,
        })
    }

    fn sztuczka(&self) -> (&'static str, f32) {
        ("Bumerang z kieszonki", 4.2)
    }
    fn calosc(&self, p: &mut Plotno, z: &Poza) -> bool {
        let t = z.trik;
        if t <= 0.0 && z.ruch < 0.01 && z.slupek >= (1.0 - z.sen) * (1.0 - 0.3 * z.siad) {
            return false;
        }
        // Łapki trochę wyżej niż w słupku, żeby nie zasłaniały kieszonki.
        let z = Self::pionowo(z);
        if t <= 0.0 {
            p.grupa(|p| {
                let sus = Self::sus(&z);
                sus.zastosuj(p);
                // Oparta łapka zostaje w miejscu, choć reszta podskakuje.
                let chwyt = (z.chwyt.0, (z.chwyt.1.0, z.chwyt.1.1 + sus.lot));
                rysuj(p, &Zwierzak { skok: -(z.krok * PI).cos() * z.ruch.min(1.4) * 0.6, ..*self }, &Poza { ruch: 0.0, chwyt, ..z });
            });
            return true;
        }
        // Szpera w kieszonce, wyjmuje bumerang, rzuca nim dookoła siebie, łapie i chowa.
        let (rzut, lapie) = (0.42, 0.76);
        let grzebie = gladko(t, 0.05, 0.1) - gladko(t, 0.25, 0.3) + gladko(t, 0.88, 0.92) - gladko(t, 0.95, 1.0);
        let reka = gladko(t, 0.28, 0.35) - gladko(t, 0.45, 0.5) + gladko(t, 0.68, 0.75) - gladko(t, 0.86, 0.92);
        let zamach = gladko(t, 0.35, 0.4) - 2.0 * gladko(t, 0.4, 0.44) + gladko(t, 0.46, 0.54);
        let w = ((t - rzut) / (lapie - rzut)).clamp(0.0, 1.0);
        let kat = PI + w * TAU;
        let leci = w > 0.0 && w < 1.0;
        let wzrok = if leci { (kat.cos(), kat.sin() * 0.8) } else { lerp_p((0.1, 0.0), (0.3, 1.0), grzebie) };
        let szpera = (t * 95.0).sin() * grzebie;
        let z0 = Poza {
            ruch: 0.0,
            lapki: (0.13 + 0.87 * reka - 0.33 * grzebie + 0.05 * szpera, 0.1 + 0.15 * reka),
            patrz: lerp_p(z.patrz, wzrok, gladko(t, 0.0, 0.05) - gladko(t, 0.95, 1.0)),
            radosc: z.radosc.max(gladko(t, 0.77, 0.79) - gladko(t, 0.88, 0.9)),
            ..z
        };
        let ja = Zwierzak { grzebie: szpera, ..*self };
        let q = if leci { (122.0 + 72.0 * kat.cos(), 112.0 + 60.0 * kat.sin()) } else { let d = self.dlon_b(&z0); (d.0 - 1.0, d.1 - 10.0) };
        // W dolnej połowie toru jest przed kangurkiem, w górnej za nim.
        let z_przodu = kat.sin() > 0.0 || !leci;
        let widac = gladko(t, 0.27, 0.31) - gladko(t, 0.88, 0.91);
        let rysuj_bumerang = |p: &mut Plotno| bumerang(p, q, widac * (1.0 + 0.2 * if leci { kat.sin() } else { 0.0 }), if leci { w * 1800.0 } else { -20.0 });
        if !z_przodu {
            rysuj_bumerang(p);
        }
        p.grupa(|p| {
            p.obroc(-7.0 * zamach, OS, ZIEMIA);
            rysuj(p, &ja, &z0);
        });
        if z_przodu {
            rysuj_bumerang(p);
        }
        true
    }

    fn odruch(&self) -> (&'static str, f32) {
        ("Boksuje", 3.0)
    }
    fn ruch_odruchu(&self, k: f32, z: &mut Poza) -> Uklad {
        // Garda, seria ciosów na zmianę i zwycięski podskok z obiema łapkami w górze.
        let walka = gladko(k, 0.12, 0.2) - gladko(k, 0.7, 0.76);
        let (b, d) = ((k * 40.0).sin().max(0.0), (-(k * 40.0).sin()).max(0.0));
        let wygrana = gladko(k, 0.74, 0.8) - gladko(k, 0.92, 1.0);
        let garda = 0.4 * (gladko(k, 0.05, 0.14) - gladko(k, 0.92, 1.0));
        z.slupek = 1.0;
        z.lapki = (lerp(garda + 0.55 * b * walka, 1.0, wygrana), lerp(garda + 0.55 * d * walka, 1.0, wygrana));
        z.zlosc = 0.9 * walka;
        z.radosc = wygrana;
        z.patrz = ((d - b) * walka * 0.8, 0.0);
        Uklad {
            dx: (d - b) * 5.0 * walka,
            lot: (k * 40.0).sin().abs() * 4.0 * walka + 22.0 * (((k - 0.76) / 0.16).clamp(0.0, 1.0) * PI).sin(),
            obrot: (d - b) * 4.0 * walka,
            ..Default::default()
        }
    }

    fn domek(&self) -> &'static str {
        "namiot w buszu"
    }
    fn w_domku(&self) -> P {
        (-7.0, -5.0)
    }
    fn domek_tyl(&self, p: &mut Plotno, czas: f32) {
        p.plama(&[(110., 26.), (74., 76.), (52., 140.), (40., 212.), (180., 212.), (168., 140.), (146., 76.)], pion(30.0, 0x5A3A33, 210.0, 0x9C6648));
        // Lampka pod sufitem i koc w kratkę.
        p.elipsa(110.0, 66.0, 24.0, 24.0, alfa(0xFFDE8A, 0.16 + 0.04 * (czas * 4.0).sin()));
        p.linia(&[(110., 34.), (110., 56.)], 2.2, 0x3F2A2C);
        p.linia(&[(105., 57.), (115., 57.)], 4.0, 0x3F2A2C);
        p.elipsa(110.0, 66.0, 7.0, 8.0, 0xFFE9A8);
        p.linia(&[(105., 75.), (115., 75.)], 4.0, 0x3F2A2C);
        p.elipsa(110.0, 208.0, 62.0, 11.0, 0x3E8E86);
        for x in [70., 90., 110., 130., 150.] {
            p.linia(&[(x, 200.0), (x, 216.0)], 3.4, alfa(0xFFF3DC, 0.55));
        }
        p.linia(&[(54., 207.), (166., 207.)], 3.0, alfa(0xFFF3DC, 0.55));
    }
    fn domek_przod(&self, p: &mut Plotno, czas: f32) {
        const PLOTNO: u32 = 0xEDC78C;
        const PIASEK: u32 = 0xD9774A;
        // Tyczki krzyżują się nad płótnem.
        for s in [-1.0, 1.0] {
            p.linia(&[(110.0 - s * 12.0, 10.0), (110.0 + s * 12.0, 44.0)], 6.5, 0x8A5A42);
        }
        p.plama(&[(10., 214.), (22., 204.), (70., 208.), (150., 208.), (206., 203.), (228., 214.), (120., 219.)], PIASEK);
        let namiot = plama(&[(110., 18.), (122., 30.), (150., 82.), (174., 140.), (196., 208.), (188., 213.), (110., 214.), (32., 213.), (24., 208.), (46., 140.), (70., 82.), (98., 30.)]);
        let wejscie = plama(&[(110., 40.), (128., 72.), (146., 110.), (158., 156.), (166., 214.), (110., 213.), (54., 214.), (62., 156.), (74., 110.), (92., 72.)]);
        p.z_otworem(&namiot, &wejscie, pion(20.0, jasniej(PLOTNO, 0.3), 214.0, ciemniej(PLOTNO, 0.12)));
        for s in [-1.0, 1.0] {
            let x = |d: f32| 110.0 + s * d;
            // Odwinięta poła przewiązana wstążką, szwy i śledzie.
            p.plama(&[(x(17.0), 60.0), (x(37.0), 96.0), (x(53.0), 140.0), (x(66.0), 176.0), (x(68.0), 206.0), (x(56.0), 208.0), (x(54.0), 170.0), (x(43.0), 124.0)], pion(60.0, 0xFFF4DE, 208.0, 0xEBD0A4));
            p.linia(&[(x(46.0), 166.0), (x(56.0), 163.0), (x(66.0), 164.0)], 6.0, 0xD9525A);
            p.linia(&[(x(22.0), 52.0), (x(56.0), 128.0), (x(77.0), 204.0)], 2.0, alfa(ciemniej(PLOTNO, 0.5), 0.45));
            p.linia(&[(x(82.0), 196.0), (x(94.0), 211.0)], 2.6, 0xFFF3DC);
            p.linia(&[(x(95.0), 205.0), (x(92.0), 214.0)], 4.5, 0x8A5A42);
        }
        // Kępa trawy, kamień i znak „uwaga, kangury”.
        let w = (czas * 1.4).sin() * 3.0;
        for (i, k) in [-42.0, -22.0, -4.0, 16.0, 34.0].into_iter().enumerate() {
            super::lis::listek(p, (17.0, 213.0), k + w, 24.0 + (i % 2) as f32 * 7.0, [0xC9B25A, 0xA9A24E][i % 2]);
        }
        p.plama(&[(26., 215.), (29., 204.), (40., 200.), (50., 206.), (53., 215.), (40., 217.)], pion(200.0, 0xE59263, 216.0, 0xB65F40));
        p.linia(&[(207., 214.), (207., 150.)], 5.5, 0x9AA7AE);
        p.obrysuj(&wielokat(&[(207., 122.), (229., 145.), (207., 168.), (185., 145.)]), 5.0, 0x4A3A3C);
        p.wypelnij(&wielokat(&[(207., 122.), (229., 145.), (207., 168.), (185., 145.)]), 0xFFC93C);
        p.plama(&[(211., 133.), (216., 137.), (212., 141.), (211., 148.), (214., 155.), (206., 155.), (203., 150.), (196., 151.), (192., 146.), (199., 146.), (204., 140.), (208., 137.)], 0x4A3A3C);
        p.linia(&[(210., 134.), (207., 129.)], 2.2, 0x4A3A3C);
        p.linia(&[(212., 143.), (217., 145.)], 2.0, 0x4A3A3C);
    }
}

/// Ogon o zmiennej grubości: `gr` = połowa szerokości w kolejnych punktach osi.
pub fn zwezany(os: &[P; 5], gr: [f32; 5]) -> tiny_skia::Path {
    let bok = |i: usize, s: f32| {
        let (x, y) = kierunek(os[i.max(1) - 1], os[(i + 1).min(4)]);
        (os[i].0 - y * gr[i] * s, os[i].1 + x * gr[i] * s)
    };
    let (kx, ky) = kierunek(os[3], os[4]);
    let mut obrys: Vec<P> = (0..5).map(|i| bok(i, 1.0)).collect();
    obrys.push((os[4].0 + kx * gr[4], os[4].1 + ky * gr[4]));
    obrys.extend((0..5).rev().map(|i| bok(i, -1.0)));
    plama(&obrys)
}

/// Bumerang: środek `q`, wielkość `s`, kąt w stopniach.
fn bumerang(p: &mut Plotno, q: P, s: f32, kat: f32) {
    if s < 0.03 {
        return;
    }
    p.grupa(|p| {
        p.przesun(q.0, q.1);
        p.skaluj(s, s, 0.0, 0.0);
        p.obroc(kat, 0.0, 0.0);
        let ksztalt = plama(&[(0., -11.), (9., -5.), (21., 9.), (20., 15.), (13., 14.), (0., 1.), (-13., 14.), (-20., 15.), (-21., 9.), (-9., -5.)]);
        p.wypelnij(&ksztalt, pion(-11.0, 0xE9A45C, 15.0, 0xB9713F));
        p.przytnij(&ksztalt, |p| {
            for x in [-1.0, 1.0] {
                p.linia(&[(x * 9.0, 9.0), (x * 16.0, 0.0)], 3.4, 0xFFF3DC);
                p.linia(&[(x * 13.0, 14.0), (x * 21.0, 4.0)], 3.4, 0xD9525A);
            }
            p.elipsa(0.0, -4.5, 3.0, 3.0, 0xFFF3DC);
        });
    });
}

/// Odmiany do wyboru w oknie; pierwsza jest domyślna.
pub const ODMIANY: &[super::Odmiana] = &[("Rudy", &RUDY), ("Szary", &SZARY), ("Walabia", &WALABIA), ("Albinos", &ALBINOS)];

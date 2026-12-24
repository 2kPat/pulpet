use super::{
    kucyk::{Pasmo, grzywa_z_tylu, grzywka, iskra, konski_ogon, konski_pysk, konskie_uszy, kopytka, na_ziemi, wlosy},
    panda::{gladko, jasne_powieki, obwodka_oczu},
    zebra::{na_ciele, podskok, rekawiczka_na_wierzch},
};
use crate::{plotno::*, szkielet::*};
use std::f32::consts::{PI, TAU};

pub struct Zwierzak {
    futro: u32,
    lapki: u32,
    /// Kolejne pasma grzywy i ogona.
    grzywa: &'static [u32],
    /// Róg od czubka do nasady.
    rog: (u32, u32),
    kopyto: u32,
    pysk: (u32, u32),
    znak: Znak,
}
/// Znak na boku; Nocny ma do tego gwiazdki na całej sierści, a Różany różę przy uchu.
#[derive(PartialEq)]
enum Znak {
    Gwiazda,
    Ksiezyc,
    Serce,
    Slonce,
}
const TECZA: [u32; 6] = [0xFF93AE, 0xFFBE85, 0xFFE07A, 0x96E0AE, 0x8AC8F7, 0xBFA2F2];

/// W środku sztuczki `trik` jest ujemny (patrz `calosc`); wtedy i w odruchu róg świeci.
fn blask(z: &Poza) -> f32 {
    let t = z.odruch.max(-z.trik);
    // W galopie do muzyki róg błyska razem z kiwnięciem głowy, czyli w rytm.
    gladko(t, 0.1, 0.2) - gladko(t, 0.8, 0.95) + z.sluchawki * ((z.ruch - 1.1) * 2.5).clamp(0.0, 1.0) * (z.glowa.1 / 6.0).clamp(0.0, 1.0)
}
fn wiatr(z: &Poza) -> f32 {
    // Do muzyki grzywa podlatuje, gdy głowa idzie w dół.
    16.0 * z.ruch.min(1.6) + 14.0 * z.slupek + 3.5 * z.glowa.1 * z.sluchawki
}
/// Róża za uchem.
fn roza(p: &mut Plotno) {
    for (x, y, kat) in [(-36., -30., -70.), (-22., -40., 40.)] {
        super::lis::listek(p, (x, y), kat, 15.0, 0x7DB88A);
    }
    for (r, k) in [(11.0, 0xD94F7C), (7.6, 0xF0809F), (4.0, 0xFFC2CF)] {
        p.elipsa(-29.0 + (11.0 - r) * 0.15, -36.0 - (11.0 - r) * 0.2, r, r * 0.94, k);
    }
    p.linia(&[(-34., -34.), (-29., -31.5), (-23.5, -35.)], 1.8, alfa(0xB03560, 0.6));
}
/// To samo ustawienie głowy co w szkielecie: róg ma być na wierzchu także na czapce.
fn na_glowie(p: &mut Plotno, k: &Zwierzak, z: &Poza, f: impl FnOnce(&mut Plotno)) {
    let (gx, gy) = srodek_glowy(k, z);
    let oddech = rytm(z.czas, 2.4, 1.3, z.sen, 0.0);
    let kiw = ((z.krok - 0.12) * TAU * 2.0).sin() * 1.6 * z.ruch;
    p.grupa(|p| {
        let u = crate::usposobienie::glowa(z);
        p.przesun(gx + z.glowa.0 + u.0, gy + z.glowa.1 + u.1 + kiw - podskok(z) + oddech * 0.7);
        p.obroc((z.czas * 1.1).sin() * 1.2 + z.patrz.0 * 2.0 + 5.0 * z.sen + z.glowa.2 + u.2, 0.0, 40.0);
        p.przesun(k.uklad_glowy(z).dx, 0.0);
        f(p);
    });
}

impl Postac for Zwierzak {
    fn futro(&self) -> u32 {
        self.futro
    }
    fn lapki(&self) -> u32 {
        self.lapki
    }
    fn ogon(&self, p: &mut Plotno, z: &Poza) {
        konski_ogon(p, z, self.grzywa, 0.4 * wiatr(z));
    }
    fn wzor_tulowia(&self, p: &mut Plotno, z: &Poza) {
        let q = na_ciele(z, 0.27, 0.4);
        self.znaczek(p, q);
        if self.znak == Znak::Ksiezyc {
            for (i, (u, v)) in [(0.05, 0.6), (0.13, 0.15), (0.45, 0.15), (0.5, 0.65), (0.68, 0.35), (0.9, 0.7), (0.32, 0.85), (0.97, 0.3)].into_iter().enumerate() {
                self.migotka(p, z, na_ciele(z, u, v), i);
            }
        }
    }
    fn na_tulowiu(&self, p: &mut Plotno, z: &Poza) {
        p.przesun(0.0, podskok(z));
        kopytka(p, z, true, self.kopyto, jasniej(self.lapki, 0.45));
    }
    fn efekty(&self, p: &mut Plotno, z: &Poza) {
        kopytka(p, z, false, self.kopyto, jasniej(self.lapki, 0.45));
        rekawiczka_na_wierzch(p, z);
        let b = blask(z);
        na_glowie(p, self, z, |p| {
            self.rog(p, b);
            // Czubek iskrzy, gdy róg czaruje.
            iskra(p, (8.5, -66.0), (15.0 + 3.0 * (z.czas * 11.0).sin()) * b, 0xFFD65A);
            iskra(p, (8.5, -66.0), 8.0 * b, 0xFFFFFF);
        });
    }
    fn uklad_glowy(&self, z: &Poza) -> Uklad {
        Uklad { dx: -8.0 * z.sen, ..Default::default() }
    }
    fn uszy_tyl(&self, p: &mut Plotno, z: &Poza) {
        // Końce pasm wywijają się na zewnątrz jak loki.
        const GRZYWA: [Pasmo; 7] = [
            ([(18., -46.), (48., -42.), (64., -18.), (57., 6.), (72., 21.)], 21.0),
            ([(20., -42.), (46., -32.), (58., -6.), (49., 18.), (62., 35.)], 19.0),
            ([(-2., -46.), (-40., -50.), (-69., -26.), (-64., 6.), (-84., 22.)], 24.0),
            ([(-6., -45.), (-43., -41.), (-67., -10.), (-57., 21.), (-77., 42.)], 25.0),
            ([(-8., -44.), (-42., -30.), (-58., 3.), (-46., 33.), (-64., 57.)], 24.0),
            ([(-8., -42.), (-38., -20.), (-47., 12.), (-34., 40.), (-47., 65.)], 22.0),
            ([(-6., -40.), (-30., -14.), (-36., 18.), (-22., 42.), (-31., 63.)], 18.0),
        ];
        if z.tyl > 0.5 {
            // Zza głowy wystaje czubek rogu.
            p.grupa(|p| {
                p.skaluj(-1.0, 1.0, 0.0, 0.0);
                self.rog(p, 0.0);
            });
            return konskie_uszy(p, z, self.futro);
        }
        wlosy(p, z, &na_ziemi(z, &GRZYWA), self.grzywa, wiatr(z));
        if self.znak == Znak::Ksiezyc {
            for (i, q) in [(-60., -22.), (-54., 14.), (-66., 34.), (57., -12.)].into_iter().enumerate() {
                self.migotka(p, z, q, i + 3);
            }
        }
        konskie_uszy(p, z, self.futro);
    }
    fn wzor_glowy(&self, p: &mut Plotno, z: &Poza) {
        if self.znak == Znak::Ksiezyc {
            for (i, q) in [(-44., 18.), (52., 4.), (-34., 34.), (45., 33.)].into_iter().enumerate() {
                self.migotka(p, z, q, i);
            }
            obwodka_oczu(p, self.oczy(), z);
        }
    }
    fn miejsce_na_brwi(&self) -> bool {
        false
    }
    fn pyszczek(&self, p: &mut Plotno, z: &Poza) {
        if self.znak == Znak::Ksiezyc {
            jasne_powieki(p, self.oczy(), z);
        } else if z.radosc.max(z.sen) <= 0.5 && z.mrug <= 0.7 {
            // Długie rzęsy.
            for ((x, y), s) in self.oczy().into_iter().zip([-1.0, 1.0]) {
                for (dx, dy, ex, ey) in [(8.5, -8.0, 14.0, -13.0), (10.6, -3.5, 17.0, -6.0)] {
                    p.linia(&[(x + s * dx, y + dy), (x + s * ex, y + ey)], 2.6, CIEMNY);
                }
            }
        }
        konski_pysk(p, z, self.pysk);
    }
    fn je_popcorn(&self) -> crate::tyl::Je {
        crate::tyl::Je::Pysk
    }
    fn tyl_kopytko(&self) -> Option<u32> {
        Some(self.kopyto)
    }
    fn tyl_tulowia(&self, p: &mut Plotno, z: &Poza) {
        self.znaczek(p, (140.0, 182.0));
        if self.znak == Znak::Ksiezyc {
            for (i, q) in [(82., 154.), (90., 178.), (139., 152.), (124., 196.), (78., 192.), (147., 168.)].into_iter().enumerate() {
                self.migotka(p, z, q, i);
            }
        }
    }
    fn tyl_glowy(&self, p: &mut Plotno, z: &Poza) {
        if self.znak == Znak::Ksiezyc {
            for (i, q) in [(-41., -8.), (42., -14.), (-34., 24.), (38., 20.)].into_iter().enumerate() {
                self.migotka(p, z, q, i + 2);
            }
        }
    }
    fn tyl_uszu(&self, p: &mut Plotno, z: &Poza) {
        // Fale do połowy pleców, końce wywijają się na zewnątrz jak loki.
        const GRZYWA: [Pasmo; 8] = [
            ([(-5., -46.), (-30., -40.), (-37., -14.), (-28., 12.), (-44., 34.)], 21.0),
            ([(5., -46.), (30., -40.), (37., -14.), (28., 12.), (43., 33.)], 21.0),
            ([(-4., -47.), (-24., -28.), (-27., 4.), (-18., 32.), (-35., 56.)], 23.0),
            ([(4., -47.), (24., -28.), (27., 4.), (19., 32.), (35., 55.)], 23.0),
            ([(-3., -48.), (-14., -24.), (-17., 12.), (-7., 46.), (-22., 74.)], 23.0),
            ([(3., -48.), (14., -24.), (17., 12.), (9., 46.), (22., 73.)], 23.0),
            ([(-1., -49.), (-6., -18.), (-6., 20.), (3., 56.), (-8., 87.)], 22.0),
            ([(1., -49.), (6., -20.), (7., 14.), (0., 46.), (9., 78.)], 20.0),
        ];
        grzywa_z_tylu(p, z, &GRZYWA, self.grzywa);
        if self.znak == Znak::Ksiezyc {
            for (i, q) in [(-20., -14.), (14., 6.), (-10., 34.), (12., 58.)].into_iter().enumerate() {
                self.migotka(p, z, q, i);
            }
        }
        if self.znak == Znak::Serce {
            p.skaluj(-1.0, 1.0, 0.0, 0.0);
            roza(p);
        }
    }
    /// Paraduje dostojnie z zadartą głową, a potem galopuje w miejscu: na każde uderzenie ląduje, zarzuca grzywą i błyska rogiem.
    fn ruch_tanca(&self, b: f32, z: &mut Poza) -> Option<Uklad> {
        let (bum, bok, takt) = (bum(b), na_boki(b), b.rem_euclid(8.0));
        let galop = gladko(takt, 3.4, 4.0) * (1.0 - gladko(takt, 7.4, 8.0));
        let (w_gorze, plynie) = (1.0 - bum, (b * PI * 0.5).sin());
        z.radosc = galop;
        (z.ruch, z.krok) = (lerp(0.9, 1.6, galop), (b * 0.5).rem_euclid(1.0).max(0.001));
        z.glowa = (0.0, lerp(-5.0 * w_gorze, 10.0 * bum - 3.0, galop), lerp(-10.0 + 5.0 * bok, 12.0 * bum - 8.0, galop));
        z.merda = lerp(9.0 * bok, 22.0 * w_gorze - 6.0, galop);
        let kat = (11.0 * bum - 13.0 * w_gorze) * galop;
        // Pochylony do przodu unosi się o tyle, żeby przednie kopytka nie weszły w ziemię.
        let lot = lerp(6.0, 22.0, galop) * w_gorze + 42.0 * kat.max(0.0).to_radians().sin();
        Some(Uklad { dx: lerp(12.0, 7.0, galop) * plynie, lot, obrot: kat, sy: 1.0 - 0.06 * bum * galop, ..Default::default() })
    }
    fn uszy_przod(&self, p: &mut Plotno, z: &Poza) {
        if z.tyl > 0.5 {
            return;
        }
        const GRZYWKA: [Pasmo; 5] = [
            ([(16., -48.), (36., -46.), (51., -31.), (49., -13.), (62., -1.)], 18.0),
            ([(4., -48.), (-20., -50.), (-41., -36.), (-43., -14.), (-60., 0.)], 20.0),
            ([(6., -49.), (-14., -46.), (-31., -32.), (-31., -13.), (-46., 1.)], 20.0),
            ([(8., -49.), (-6., -43.), (-17., -31.), (-17., -16.), (-29., -5.)], 19.0),
            ([(13., -48.), (25., -43.), (34., -32.), (32., -18.), (42., -9.)], 17.0),
        ];
        grzywka(p, z, &GRZYWKA, self.grzywa, 0.3 * wiatr(z));
        if self.znak == Znak::Serce {
            roza(p);
        }
    }

    fn sztuczka(&self) -> (&'static str, f32) {
        ("Tęcza spod kopytek", 3.8)
    }
    fn calosc(&self, p: &mut Plotno, z: &Poza) -> bool {
        // Staje dęba, tupie, a spod kopytek wystrzela tęcza i sypią się gwiazdki.
        let t = z.trik;
        if t <= 0.0 {
            return false;
        }
        let deba = gladko(t, 0.08, 0.17) - gladko(t, 0.3, 0.35);
        let przysiad = gladko(t, 0.0, 0.06) - gladko(t, 0.08, 0.14) + gladko(t, 0.33, 0.36) - gladko(t, 0.38, 0.44);
        let (poczatek, koniec) = (gladko(t, 0.84, 0.98), gladko(t, 0.34, 0.56));
        for (i, k) in TECZA.into_iter().enumerate() {
            let r = i as f32 * 5.8;
            let luk: Vec<P> = (0..=24)
                .map(|j| {
                    let (s, c) = (PI * lerp(poczatek, koniec, j as f32 / 24.0)).sin_cos();
                    (118.0 + c * (106.0 - r), 206.0 - s * (184.0 - r))
                })
                .collect();
            if koniec - poczatek > 0.01 {
                p.linia(&luk, 6.6, k);
            }
        }
        for (x, od, do_) in [(208.0, 0.34, 0.86), (28.0, 0.52, 0.94)] {
            let s = gladko(t, od, od + 0.06) - gladko(t, do_, do_ + 0.06);
            for (dx, dy, r, k) in [(-13., 1., 11., 0xDDEBFA), (13., 1., 11., 0xDDEBFA), (0., -5., 14., 0xFFFFFF), (-7., 2., 11., 0xFFFFFF), (8., 3., 10., 0xFFFFFF)] {
                p.elipsa(x + dx * s, 203.0 + dy * s, r * s, r * 0.85 * s, k);
            }
        }
        // Gwiazdki spadają z góry i gasną tuż nad ziemią.
        for i in 0..11 {
            let f = (t - 0.46 - 0.021 * ((i * 7) % 11) as f32) / 0.27;
            if (0.0..1.0).contains(&f) {
                let x = 20.0 + i as f32 * 19.6 + (f * 7.0 + i as f32).sin() * 4.0;
                let r = [9.0, 6.5, 7.5][i % 3] * (f * 8.0).min(1.0) * ((1.0 - f) * 5.0).min(1.0);
                p.grupa(|p| {
                    p.przesun(x, 16.0 + f * f * 168.0);
                    p.obroc((f * 5.0 + i as f32).sin() * 24.0, 0.0, 0.0);
                    gwiazda(p, (0.0, 0.0), r, [0xFFD257, 0xFFF0A8, 0xFFB3C7][i % 3]);
                });
            }
        }
        let hop = (t - 0.56) / 0.26;
        let hop = if (0.0..1.0).contains(&hop) { (hop * TAU).sin().abs() } else { 0.0 };
        let macha = (t * 60.0).sin() * 0.17;
        let z0 = Poza {
            trik: -t,
            siad: z.siad * (1.0 - gladko(t, 0.0, 0.08) + gladko(t, 0.94, 1.0)),
            slupek: deba,
            lapki: (0.22 + macha, 0.34 - macha),
            pysk: z.pysk.max(0.8 * deba),
            radosc: z.radosc.max(gladko(t, 0.4, 0.45) - gladko(t, 0.92, 0.98)),
            ..*z
        };
        p.grupa(|p| {
            let s = 1.0 - 0.1 * deba;
            Uklad { dx: 6.0 * przysiad.max(deba), lot: 12.0 * hop, obrot: -7.0 * deba, sx: s + 0.05 * przysiad, sy: s - 0.1 * przysiad }.zastosuj(p);
            rysuj(p, self, &z0);
        });
        true
    }

    fn odruch(&self) -> (&'static str, f32) {
        ("Staje dęba", 2.4)
    }
    fn ruch_odruchu(&self, k: f32, z: &mut Poza) -> Uklad {
        let deba = gladko(k, 0.1, 0.22) - gladko(k, 0.82, 0.92);
        let przysiad = gladko(k, 0.0, 0.07) - gladko(k, 0.09, 0.16) + gladko(k, 0.88, 0.92) - gladko(k, 0.94, 1.0);
        // Kopytka młócą powietrze na zmianę.
        let macha = (k * TAU * 4.0).sin() * 0.2;
        z.slupek = deba;
        z.lapki = (0.24 + macha, 0.37 - macha);
        z.pysk = 0.8 * (gladko(k, 0.18, 0.26) - gladko(k, 0.5, 0.6));
        z.radosc = gladko(k, 0.55, 0.62) - gladko(k, 0.92, 1.0);
        Uklad { lot: 9.0 * deba * (k * TAU * 2.0).sin().abs(), obrot: -11.0 * deba + 3.0 * macha * 5.0 * deba, dx: 4.0 * deba, sx: 1.0 + 0.06 * przysiad, sy: 1.0 - 0.1 * przysiad }
    }

    fn domek(&self) -> &'static str {
        "zamek w chmurach"
    }
    fn w_domku(&self) -> P {
        (-3.0, -7.0)
    }
    fn domek_tyl(&self, p: &mut Plotno, czas: f32) {
        // Środkowa wieżyczka za murem i wieczorne niebo w bramie.
        p.wypelnij(&wielokat(&[(86., 46.), (134., 46.), (134., 100.), (86., 100.)]), pion(46.0, 0xD8C8F4, 100.0, 0xC5B1EA));
        choragiewka(p, (110.0, 23.0), 0xFFD257, czas);
        dach(p, 110.0, 54.0, 31.0, 35.0, 0x8AC8F7);
        gwiazda(p, (110.0, 71.0), 9.0, 0xFFE9A8);
        p.wypelnij(&wielokat(&[(48., 98.), (172., 98.), (172., 211.), (48., 211.)]), pion(92.0, 0x57509A, 206.0, 0xB78FD0));
        for (i, (x, y)) in [(70., 134.), (84., 116.), (110., 126.), (137., 114.), (152., 136.), (98., 146.), (128., 142.)].into_iter().enumerate() {
            iskra(p, (x, y), 5.5 + 1.8 * (czas * 1.7 + i as f32 * 1.9).sin(), 0xFFF0B8);
        }
        // Posłanie z chmurki.
        for (x, y, r) in [(62., 208., 13.), (158., 208., 13.), (80., 205., 14.), (140., 205., 14.), (100., 204., 14.), (120., 204., 14.)] {
            p.elipsa(x, y, r, r * 0.8, 0xF3ECFF);
        }
    }
    fn domek_przod(&self, p: &mut Plotno, czas: f32) {
        const MUR: u32 = 0xEFE4FC;
        let mur = wielokat(&[(40., 212.), (40., 84.), (58., 84.), (58., 92.), (72., 92.), (72., 84.), (90., 84.), (90., 92.), (103., 92.), (103., 84.), (117., 84.), (117., 92.), (130., 92.), (130., 84.), (148., 84.), (148., 92.), (162., 92.), (162., 84.), (180., 84.), (180., 212.)]);
        let brama = plama(&[(52., 213.), (52., 158.), (62., 122.), (110., 102.), (158., 122.), (168., 158.), (168., 213.), (110., 213.)]);
        p.z_otworem(&mur, &brama, pion(84.0, jasniej(MUR, 0.3), 212.0, ciemniej(MUR, 0.08)));
        // Tęcza nad bramą.
        for (i, k) in TECZA.into_iter().enumerate() {
            let r = 11.5 - i as f32 * 2.6;
            p.linia(&[(52.0 - r, 176.), (52.0 - r, 156.), (61.0 - r * 0.8, 120.0 - r * 0.6), (110., 101.0 - r), (159.0 + r * 0.8, 120.0 - r * 0.6), (168.0 + r, 156.), (168.0 + r, 176.)], 2.9, k);
        }
        for (x, k, f) in [(27.0, 0xFF93AE, 0xBFA2F2), (193.0, 0x96E0AE, 0xFF93AE)] {
            choragiewka(p, (x, 26.0), f, czas + x);
            p.wypelnij(&wielokat(&[(x - 18.0, 70.), (x + 18.0, 70.), (x + 18.0, 212.), (x - 18.0, 212.)]), pion(70.0, 0xE4D6F9, 212.0, 0xCBB9EC));
            for (dx, y) in [(-9., 128.), (7., 142.), (-6., 178.), (9., 168.)] {
                p.linia(&[(x + dx - 4.0, y), (x + dx + 4.0, y)], 3.2, alfa(0x9C84CC, 0.4));
            }
            p.plama(&[(x - 8.0, 113.), (x - 8.0, 98.), (x, 88.), (x + 8.0, 98.), (x + 8.0, 113.), (x, 115.)], 0xFFFFFF);
            p.plama(&[(x - 5.2, 110.), (x - 5.2, 99.), (x, 92.), (x + 5.2, 99.), (x + 5.2, 110.), (x, 111.5)], 0xFFDF8E);
            dach(p, x, 74.0, 25.0, 48.0, k);
        }
        // Chmury u stóp zamku.
        let w = (czas * 0.9).sin() * 1.6;
        for (x, y, r, k) in [(14., 206., 13., 0xDCE9FA), (208., 206., 13., 0xDCE9FA), (32., 200., 14., 0xEDF4FE), (188., 200., 14., 0xEDF4FE), (22., 209., 13., 0xFFFFFF), (43., 211., 11., 0xFFFFFF), (198., 209., 13., 0xFFFFFF), (177., 211., 11., 0xFFFFFF)] {
            p.elipsa(x + w, y, r, r * 0.8, k);
        }
    }
}
impl Zwierzak {
    /// Znak na boku.
    fn znaczek(&self, p: &mut Plotno, (x, y): P) {
        match self.znak {
            Znak::Gwiazda => gwiazda(p, (x, y), 9.5, 0xFFC95C),
            Znak::Serce => serce(p, x, y, 8.5, 0xE8698E),
            Znak::Slonce => {
                for i in 0..8 {
                    let (s, c) = (i as f32 / 8.0 * TAU).sin_cos();
                    p.linia(&[(x + c * 8.0, y + s * 8.0), (x + c * 10.5, y + s * 10.5)], 2.8, 0xF2AE35);
                }
                p.elipsa(x, y, 5.8, 5.8, 0xF2AE35);
            }
            Znak::Ksiezyc => {
                p.elipsa(x, y, 9.0, 9.0, 0xFFE9A8);
                p.elipsa(x + 4.5, y - 2.5, 7.6, 7.6, self.futro);
            }
        }
    }
    /// Róg na czole; `b` = jak mocno świeci.
    fn rog(&self, p: &mut Plotno, b: f32) {
        p.obroc(7.0, 8.0, -26.0);
        let rog = plama(&[(0.5, -27.), (3., -44.), (7., -65.), (8.5, -68.), (10., -65.), (13.5, -44.), (15.5, -27.), (8., -23.)]);
        p.wypelnij(&rog, pion(-66.0, jasniej(self.rog.0, 0.6 * b), -26.0, self.rog.1));
        p.przytnij(&rog, |p| {
            for i in 0..4 {
                let y = -29.0 - i as f32 * 9.5;
                p.linia(&[(-2., y - 1.0), (8., y - 1.5), (18., y - 7.0)], 2.2, alfa(ciemniej(self.rog.1, 0.3), 0.65));
            }
            p.linia(&[(4., -28.), (7.5, -60.)], 2.4, alfa(0xFFFFFF, 0.55));
        });
    }
    /// Gwiazdka w sierści, każda migocze w swoim rytmie.
    fn migotka(&self, p: &mut Plotno, z: &Poza, q: P, i: usize) {
        iskra(p, q, 4.9 + 1.7 * (z.czas * 1.9 + i as f32 * 2.1).sin(), 0xFFF0B8);
    }
}

/// Pulchna pięcioramienna gwiazdka.
fn gwiazda(p: &mut Plotno, (x, y): P, r: f32, k: u32) {
    if r > 1.0 {
        let punkty: [P; 10] = std::array::from_fn(|i| {
            let (s, c) = (i as f32 / 10.0 * TAU - PI / 2.0).sin_cos();
            let r = if i % 2 == 0 { r } else { r * 0.56 };
            (x + c * r, y + s * r)
        });
        p.plama(&punkty, k);
    }
}
/// Stożek na wieży: (x, y) = środek podstawy.
fn dach(p: &mut Plotno, x: f32, y: f32, pol: f32, wys: f32, k: u32) {
    p.plama(&[(x - pol, y), (x - pol * 0.42, y - wys * 0.5), (x, y - wys), (x + pol * 0.42, y - wys * 0.5), (x + pol, y), (x, y + 5.0)], pion(y - wys, jasniej(k, 0.3), y + 4.0, ciemniej(k, 0.08)));
    p.linia(&[(x - pol * 0.6, y - 3.0), (x - pol * 0.28, y - wys * 0.5)], 3.0, alfa(0xFFFFFF, 0.4));
}
fn choragiewka(p: &mut Plotno, (x, y): P, k: u32, czas: f32) {
    let w = (czas * 3.0).sin() * 2.0;
    p.linia(&[(x, y + 8.0), (x, y - 14.0)], 2.6, 0xC9A24A);
    p.plama(&[(x + 1.0, y - 15.0), (x + 9.0, y - 13.5 + w * 0.5), (x + 18.0, y - 10.0 + w), (x + 9.0, y - 6.0 + w * 0.5), (x + 1.0, y - 4.0)], k);
}

/// Odmiany do wyboru w oknie; pierwsza jest domyślna.
pub const ODMIANY: &[super::Odmiana] = &[
    ("Tęczowy", &Zwierzak { futro: 0xFDF7FB, lapki: 0xF3E6F2, grzywa: &TECZA, rog: (0xFFF2B0, 0xF0B23E), kopyto: 0xC79BE0, pysk: (0xFDE3EA, 0xF6C6D4), znak: Znak::Gwiazda }),
    ("Nocny", &Zwierzak { futro: 0x4B559B, lapki: 0x424B8C, grzywa: &[0x7E6BCB, 0x323A7C, 0x5AA3DE, 0xB49AF0], rog: (0xFFFFFF, 0xAEBBEA), kopyto: 0xB9C4EE, pysk: (0x7A83C2, 0x626BAE), znak: Znak::Ksiezyc }),
    ("Różany", &Zwierzak { futro: 0xFBD0DA, lapki: 0xF3BBC9, grzywa: &[0xE8698E, 0xFFF0F2, 0xF595AF, 0xD9547F], rog: (0xFFF0E0, 0xE5A488), kopyto: 0xD9547F, pysk: (0xFFE7EA, 0xF9C3CE), znak: Znak::Serce }),
    ("Złoty", &Zwierzak { futro: 0xFFEFC4, lapki: 0xF9DFA2, grzywa: &[0xF4BC42, 0xFFF7DD, 0xFFD977, 0xE29C30], rog: (0xFFFBE0, 0xF0B23E), kopyto: 0xD99A2B, pysk: (0xFFE2B4, 0xF2C083), znak: Znak::Slonce }),
];

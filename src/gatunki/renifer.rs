use super::panda::{gladko, jasne_powieki, obwodka_oczu};
use crate::{plotno::*, szkielet::*, ubranka};
use std::f32::consts::{PI, TAU};
use tiny_skia::PathBuilder;

const CZERWONY: u32 = 0xF5333C;

/// Mały renifer: poroże w meszku, puszysty kołnierz i wielki nos.
pub struct Zwierzak {
    futro: u32,
    /// Czoło, uszy i grzbiet.
    ciemne: u32,
    /// Kołnierz, pyszczek, brzuch i skarpetki.
    jasne: u32,
    lapki: u32,
    poroze: u32,
    nos: u32,
    /// Nos świeci zawsze, nie tylko w sztuczce.
    swieci: bool,
    /// Ciemna sierść: oczy i powieki dostają jasną obwódkę.
    ciemny: bool,
}
const BRAZOWY: Zwierzak = Zwierzak {
    futro: 0xB08464,
    ciemne: 0x8A6350,
    jasne: 0xFBEEDD,
    lapki: 0x86604E,
    poroze: 0xC79C70,
    nos: 0x47303A,
    swieci: false,
    ciemny: false,
};
const LESNY: Zwierzak = Zwierzak { futro: 0x705850, ciemne: 0x523F3C, jasne: 0xD8C7B4, lapki: 0x574440, poroze: 0xBC9876, nos: 0x34242C, ciemny: true, ..BRAZOWY };
const BIALY: Zwierzak = Zwierzak { futro: 0xF3EDE6, ciemne: 0xE0D5CB, jasne: 0xFFFFFF, lapki: 0xDCD0C5, poroze: 0xD3AE88, nos: 0x7C5258, ..BRAZOWY };
const CZERWONONOSY: Zwierzak = Zwierzak { futro: 0xC9955F, ciemne: 0xA06D44, jasne: 0xFFF3DC, lapki: 0x9A6A47, poroze: 0xE0B884, swieci: true, ..BRAZOWY };

/// Stopy tak, jak stawia je szkielet, i obrót uniesionej łapki: dalsza tylna i przednia, bliższa tylna i przednia.
/// `oczy` na płótnie są po to, że łapki potrafią je zakryć.
pub(super) fn stopy(z: &Poza, oczy: [P; 2]) -> [(P, f32); 4] {
    let mut q = [
        ((102., 203.), (116., 204.), (90., 205.), (131., 204.), TYL_D),
        ((148., 203.), (149., 204.), (166., 205.), lerp_p((146., 168.), (190., 100.), z.lapki.1), PRZOD_D),
        ((77., 204.), (97., 205.), (72., 206.), (96., 206.), TYL_B),
        ((123., 204.), (127., 205.), (144., 206.), lerp_p((116., 170.), (47., 100.), z.lapki.0), PRZOD_B),
    ]
    .map(|(stoi, siedzi, spi, slupek, nr)| {
        let q = lerp_p(lerp_p(lerp_p(stoi, siedzi, z.siad), spi, z.sen), slupek, z.slupek);
        let (dx, dy) = wymach(z, nr);
        ((q.0 + dx, q.1 + dy), 0.0)
    });
    let biodra = [((144., 178.), (139., 172.), (136., 194.), (136., 150.)), ((124., 180.), (122., 172.), (122., 196.), (100., 150.))];
    for (i, (stoi, siedzi, spi, slupek)) in biodra.into_iter().enumerate() {
        let a = lerp_p(lerp_p(lerp_p(stoi, siedzi, z.siad), spi, z.sen), slupek, z.slupek);
        let (b, kat) = &mut q[i * 2 + 1];
        *b = lerp_p(*b, (oczy[1 - i].0, oczy[1 - i].1 + 1.0), z.zakrywa);
        let dy = b.1 - (a.1 - 8.0 * z.zakrywa);
        *kat = -(b.0 - a.0).atan2(dy).to_degrees() * (-dy / 30.0).clamp(0.0, 1.0);
    }
    q
}
/// Odkręca ruch odruchu: zaspa, kałuża albo słońce stoją w miejscu, choć zwierzak się pochyla i skacze.
pub(super) fn bez_ruchu(p: &mut Plotno, k: &dyn Postac, z: &Poza) {
    let u = k.ruch_odruchu(z.odruch, &mut Poza::default());
    p.obroc(-u.obrot, OS, 145.0);
    p.skaluj(1.0 / u.sx, 1.0 / u.sy, OS, ZIEMIA);
    p.przesun(-u.dx, u.lot);
}
/// Opaska z porożem: renifer ma wtedy tylko te rogi, nie dwie pary.
fn w_opasce(z: &Poza) -> bool {
    z.stroj.czapka && z.stroj.jakie[ubranka::GLOWA].0 == 6
}
/// Środki oczu na płótnie.
pub(super) fn oczy_na_plotnie(k: &dyn Postac, z: &Poza) -> [P; 2] {
    let g = srodek_glowy(k, z);
    k.oczy().map(|o| (g.0 + o.0, g.1 + o.1))
}

impl Zwierzak {
    /// Szerokie, rozdwojone kopytko i jasna skarpetka nad nim.
    fn kopytko(&self, p: &mut Plotno, ((x, y), kat): (P, f32), dalsza: bool) {
        p.grupa(|p| {
            p.obroc(kat, x, y);
            self.kopytko_prosto(p, (x, y), dalsza);
        });
    }
    fn kopytko_prosto(&self, p: &mut Plotno, (x, y): P, dalsza: bool) {
        let cien = |k: u32| if dalsza { ciemniej(k, 0.22) } else { k };
        let k = cien(0x4B3A40);
        p.plama(&[(x - 9.0, y - 6.0), (x + 2.6, y - 5.0), (x + 3.4, y + 7.0), (x - 4.0, y + 8.8), (x - 12.5, y + 6.4)], k);
        p.plama(&[(x + 5.2, y - 5.0), (x + 14.0, y - 6.0), (x + 19.0, y + 5.8), (x + 11.0, y + 8.8), (x + 4.8, y + 7.0)], k);
        let j = cien(miks(self.jasne, self.lapki, 0.12));
        p.elipsa(x + 2.5, y - 9.0, 13.0, 7.0, j);
        for (dx, dl) in [(-8.5, 5.0), (0.0, 7.0), (7.5, 6.5), (13.0, 4.0)] {
            kosmyk(p, (x + dx, y - 9.0), (x + dx * 1.15 - 1.0, y - 4.0), (x + dx * 1.2 + 1.5, y - 5.0 + dl), 10.0, j);
        }
    }
    /// Jak mocno świeci nos: 0 wcale, 1 pełny blask.
    fn blask(&self, z: &Poza) -> f32 {
        let stale = if self.swieci { (0.62 + 0.12 * (z.czas * 2.2).sin()) * (1.0 - 0.35 * z.sen) } else { 0.0 };
        let t = -z.trik;
        let popis = wskok(t, 0.14) * (1.0 - gladko(t, 0.86, 0.96)) * (0.88 + 0.12 * (t * 14.0 * TAU).cos());
        stale.max(popis)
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
        let m = rytm(z.czas, 2.4, 15.0, z.radosc, 0.0) * lerp(5.0, 13.0, z.radosc) * (1.0 - 0.85 * z.sen) + (z.krok * TAU * 2.0).sin() * 7.0 * z.ruch;
        p.obroc(m + 18.0 * z.radosc - 42.0 * z.smutek - 26.0 * z.sen * (1.0 - z.smutek), 0.0, 0.0);
        // Krótki ogonek, biały od spodu.
        p.plama(&[(8., 8.), (-4., 10.), (-15., 1.), (-21., -13.), (-17., -19.), (-6., -15.), (6., -8.)], self.jasne);
        p.plama(&[(8., 0.), (-4., 0.), (-13., -8.), (-19.5, -17.), (-15., -20.), (-4., -15.), (6., -10.)], self.ciemne);
    }
    fn wzor_tulowia(&self, p: &mut Plotno, z: &Poza) {
        let poza3 = |stoi: P, siedzi: P, spi: P| lerp_p(lerp_p(stoi, siedzi, z.siad), spi, z.sen);
        // Jasny brzuch i lusterko pod ogonem, ciemniejszy grzbiet.
        let b = poza3((112., 199.), (122., 200.), (98., 213.));
        p.elipsa(b.0, b.1, 48.0, lerp(17.0, 13.0, z.sen), self.jasne);
        let t = poza3((62., 172.), (69., 196.), (44., 198.));
        p.elipsa(t.0, t.1, 13.0, 17.0, self.jasne);
        let g = poza3((100., 136.), (86., 144.), (82., 156.));
        p.elipsa(g.0, g.1, 40.0, 14.0, alfa(self.ciemne, 0.55));
    }
    fn na_tulowiu(&self, p: &mut Plotno, z: &Poza) {
        // Tu, bo bliższe łapki mają zasłonić dalsze kopytka.
        let [tyl, przod, ..] = stopy(z, oczy_na_plotnie(self, z));
        p.przesun(0.0, podskok(z));
        if !z.stroj.buty {
            self.kopytko(p, tyl, true);
        }
        if !z.stroj.rekawiczki && z.zakrywa <= 0.3 {
            self.kopytko(p, przod, true);
        }
    }
    fn efekty(&self, p: &mut Plotno, z: &Poza) {
        let [_, dalsza, tyl, przod] = stopy(z, oczy_na_plotnie(self, z));
        if !z.stroj.rekawiczki && z.zakrywa > 0.3 {
            self.kopytko(p, dalsza, false);
        }
        if !z.stroj.buty {
            self.kopytko(p, tyl, false);
        }
        // W leżeniu przednie stopy są pod głową.
        if !z.stroj.rekawiczki && z.sen < 0.3 {
            self.kopytko(p, przod, false);
        } else if z.sen.max(z.slupek).max(z.zakrywa) < 0.3 {
            // Tylne kopytko nie wchodzi w kroku na rękawiczkę.
            rekawiczka(p, przod.0, false);
        }
        let k = z.odruch;
        let zaspa = gladko(k, 0.02, 0.12) * (1.0 - gladko(k, 0.86, 0.98));
        if zaspa > 0.0 {
            // Zaspa przed noskiem, kule śniegu lecą spod kopytek do tyłu, a na koniec z poroża na boki.
            let (sx, sy) = (31.0 * zaspa, 25.0 * zaspa * (1.0 - 0.3 * gladko(k, 0.2, 0.5)));
            p.grupa(|p| {
                bez_ruchu(p, self, z);
                p.plama(&[(182.0 - sx * 1.25, 213.0), (182.0 - sx * 0.8, 212.0 - sy * 0.55), (182.0 - sx * 0.1, 212.0 - sy), (182.0 + sx * 0.6, 212.0 - sy * 0.7), (182.0 + sx * 1.2, 213.0), (182.0, 215.0)], pion(212.0 - sy, 0xFFFFFF, 215.0, 0xCFE3F1));
            });
            for i in 0..9 {
                let f = (k * 7.0 + i as f32 * 0.37).fract();
                let r = (4.0 + (i % 3) as f32 * 2.0) * grzebie(k) * (1.0 - 0.5 * f);
                kulka(p, (150.0 - f * (90.0 + (i % 4) as f32 * 12.0), 202.0 - (f * PI).sin() * (12.0 + (i % 5) as f32 * 6.0)), r);
            }
            for i in 0..14 {
                let f = (k - 0.6 - (i % 7) as f32 * 0.025) / 0.18;
                if (0.0..1.0).contains(&f) {
                    let kat = PI * (0.04 + 0.92 * (i as f32 * 0.618).fract());
                    let g = srodek_glowy(self, z);
                    kulka(p, (g.0 + kat.cos() * (58.0 + 44.0 * f), g.1 - kat.sin() * (52.0 + 34.0 * f) + 46.0 * f * f), (3.4 + (i % 3) as f32 * 1.5) * (1.0 - f * f));
                }
            }
        }
    }
    fn uklad_glowy(&self, z: &Poza) -> Uklad {
        // Ujemny `trik` przychodzi z `calosc`.
        let t = -z.trik;
        let g = grzebie(z.odruch);
        Uklad {
            dx: -6.0 * z.sen + 9.0 * g,
            lot: -7.0 * zamach(t) - (30.0 + 4.0 * (z.odruch * TAU * 9.0).sin()) * g,
            obrot: 9.0 * taniec(t) * (t * 7.0 * TAU).sin() + 11.0 * g + 14.0 * otrzasa(z.odruch) * (z.odruch * TAU * 13.0).sin(),
            ..Default::default()
        }
    }
    fn uszy_tyl(&self, p: &mut Plotno, z: &Poza) {
        let t = -z.trik;
        if !z.stroj.kurtka {
            // Kołnierz: długie kosmyki z tyłu, jaśniejsze i krótsze z przodu.
            let wiatr = (z.czas * 1.7).sin() * 1.4 - (z.krok * TAU * 2.0).sin() * 3.0 * z.ruch;
            let dl = lerp(1.0, 0.55, z.sen);
            for (n, r, w, k) in [(8, 53.0, 27.0, ciemniej(self.jasne, 0.13)), (6, 42.0, 29.0, self.jasne)] {
                for i in 0..n {
                    // Od boków do środka, żeby środkowe pasma leżały na wierzchu.
                    let bok = if i % 2 == 0 { 1.0 } else { -1.0 };
                    let a = PI * (0.5 + bok * lerp(0.44, 0.07, (i / 2) as f32 / (n / 2 - 1) as f32));
                    let (s, c) = a.sin_cos();
                    let x = 3.0 + c * r;
                    kosmyk(p, (3.0 + c * 30.0, 18.0 + s * 10.0 * dl), (x * 1.12 - 6.0 * s, 26.0 + s * r * 0.4 * dl), (x - c * 4.0 + 5.0 * s + wiatr, 26.0 + (s * r * 0.72 + [17.0, 10.0, 13.0][i % 3]) * dl), w, k);
                }
            }
            p.elipsa(0.0, 36.0, 44.0, 15.0, alfa(ciemniej(self.futro, 0.6), 0.16));
        }
        let s = znika(t) * wskok(t, 0.2);
        if s > 0.02 {
            // Czerwona wstążka z największym dzwonkiem pod brodą.
            p.linia(&[(-42., 34.), (-20., 48.), (4., 52.), (28., 48.), (46., 34.)], 7.0 * s.min(1.0), 0xD9303E);
            dzwonek(p, (4.0, 53.0), 15.0 * s, 24.0 * taniec(t) * (t * 14.0 * TAU).cos());
        }
        let maj = (z.czas * 1.6).sin() * 3.0 + (z.krok * TAU * 2.0).cos() * 7.0 * z.ruch + (z.czas * 11.0).sin() * 5.0 * z.radosc;
        for s in [-1.0, 1.0] {
            p.grupa(|p| {
                p.skaluj(s, 1.0, 0.0, 0.0);
                if !w_opasce(z) {
                    self.poroze(p);
                }
                p.obroc(maj + 34.0 * z.smutek + 14.0 * z.sen - 14.0 * z.zlosc, 44.0, -8.0);
                p.skaluj(1.0, 1.0 - 0.25 * z.zlosc, 44.0, -8.0);
                p.plama(&[(38., -18.), (54., -25.), (71., -22.), (84., -11.), (72., -1.), (55., 3.), (38., 0.)], self.ciemne);
                if z.tyl < 0.5 {
                    p.plama(&[(44., -12.), (57., -18.), (70., -15.), (77., -10.), (68., -4.), (55., -2.), (44., -4.)], ciemniej(self.jasne, 0.05));
                }
            });
        }
    }
    fn wzor_glowy(&self, p: &mut Plotno, z: &Poza) {
        // Ciemne czoło schodzi klinem na nos, dookoła pyszczka jasno.
        p.plama(&[(-60., -30.), (-34., -20.), (-14., -15.), (0., -4.), (8., 12.), (16., -4.), (30., -15.), (48., -20.), (70., -30.), (40., -60.), (-34., -60.)], alfa(self.ciemne, 0.75));
        p.elipsa(8.0, 33.0, 29.0, 19.0, self.jasne);
        if self.ciemny {
            obwodka_oczu(p, self.oczy(), z);
        }
        let b = self.blask(z);
        if b > 0.0 {
            swiatlo(p, (8.0, 20.0), 44.0, 0.42 * b);
        }
    }
    fn pyszczek(&self, p: &mut Plotno, z: &Poza) {
        if self.ciemny {
            jasne_powieki(p, self.oczy(), z);
        }
        usmiech(p, 8.0, 27.5, z);
        let b = self.blask(z);
        if b > 0.0 {
            swiatlo(p, (8.0, 20.0), 22.0 + 4.0 * b, 0.8 * b);
        }
        let nos = miks(self.nos, CZERWONY, b.min(1.0));
        p.grupa(|p| {
            let s = 1.0 + 0.1 * b;
            p.skaluj(s, s, 8.0, 20.0);
            p.plama(&[(-6., 15.5), (8., 11.5), (22., 15.5), (20.5, 24.), (8., 29.), (-4.5, 24.)], promien((4.0, 15.0), 19.0, jasniej(nos, 0.22 + 0.2 * b), nos));
            p.elipsa(3.0, 16.4, 5.2, 2.7, alfa(0xFFFFFF, 0.72));
        });
        // Czapa śniegu na nosie po grzebaniu; spada przy otrząsaniu.
        let s = gladko(z.odruch, 0.4, 0.48) * (1.0 - gladko(z.odruch, 0.66, 0.72));
        if s > 0.05 {
            p.skaluj(s, s, 8.0, 14.0);
            p.plama(&[(-6., 15.), (-4., 7.), (3., 5.), (8., 1.), (15., 5.), (21., 8.), (22., 15.), (16., 18.), (11., 15.), (5., 19.), (0., 15.)], pion(1.0, 0xFFFFFF, 19.0, 0xD3E6F3));
        }
    }
    fn uszy_przod(&self, p: &mut Plotno, z: &Poza) {
        if !z.stroj.czapka {
            // Czuprynka między rogami.
            let w = (z.czas * 1.9).sin() * 1.5 - (z.krok * TAU * 2.0).sin() * 3.0 * z.ruch;
            for (a, s, b, k) in [((-8., -42.), (-20., -46.), (-24., -31.), self.ciemne), ((12., -43.), (24., -47.), (28., -33.), self.ciemne), ((0., -44.), (-6., -44.), (-8., -24.), self.jasne), ((6., -44.), (12., -46.), (12., -26.), self.jasne)] {
                kosmyk(p, a, s, (b.0 + w, b.1), 15.0, k);
            }
        }
        // Dzwoneczki wiszą na rogach i pojawiają się po kolei.
        let t = -z.trik;
        for (i, (x, y)) in [(-72., -48.), (72., -48.), (-54., -69.), (54., -69.)].into_iter().enumerate() {
            let s = znika(t) * wskok(t, 0.24 + 0.04 * i as f32);
            if s > 0.02 && !w_opasce(z) {
                dzwonek(p, (x, y), [11.5, 9.5][i / 2] * s, 30.0 * taniec(t) * (t * 14.0 * TAU - 0.7 * i as f32).sin());
            }
        }
    }

    fn je_popcorn(&self) -> crate::tyl::Je {
        crate::tyl::Je::Pysk
    }
    fn tyl_tulowia(&self, p: &mut Plotno, _z: &Poza) {
        // Ciemne siodło na grzbiecie i jasne lusterko wokół ogonka.
        p.plama(&[(110., 108.), (136., 122.), (143., 152.), (130., 176.), (110., 184.), (90., 176.), (77., 152.), (84., 122.)], alfa(self.ciemne, 0.6));
        p.elipsa(90.0, 206.0, 27.0, 19.0, self.jasne);
        for (x, y, d) in [(-14., 172., 10.), (0., 179., 12.), (14., 172., 10.)] {
            kosmyk(p, (110.0 + x, y - 6.0), (110.0 + x * 1.1, y), (110.0 + x * 1.15, y + d), 13.0, miks(self.futro, self.ciemne, 0.55));
        }
    }
    fn tyl_glowy(&self, p: &mut Plotno, _z: &Poza) {
        // Ciemna czapka schodzi klinem na kark.
        p.plama(&[(-60., -8.), (-40., 2.), (-20., 7.), (0., 24.), (20., 7.), (40., 2.), (60., -8.), (44., -60.), (-44., -60.)], alfa(self.ciemne, 0.75));
    }
    fn tyl_na_wierzchu(&self, p: &mut Plotno, z: &Poza) {
        super::zebra::kopyta_z_tylu(p, z, 0x4B3A40);
    }
    /// Dzwoni porożem na boki, a potem rozbieg jak przed saniami, skok na szóste uderzenie i lądowanie na siódme.
    fn ruch_tanca(&self, b: f32, z: &mut Poza) -> Option<Uklad> {
        let (bum, bok, t) = (bum(b), na_boki(b), b.rem_euclid(8.0));
        let start = gladko(t, 3.6, 4.2) - gladko(t, 7.4, 8.0);
        let dzwoni = 1.0 - start;
        let u = (t - 6.0).clamp(0.0, 1.0);
        let (lot, przysiad) = (4.0 * u * (1.0 - u), gladko(t, 5.5, 5.9) - gladko(t, 6.0, 6.2) + gladko(t, 6.9, 7.0) - gladko(t, 7.05, 7.5));
        (z.ruch, z.krok) = (0.5 * dzwoni + 1.15 * start, b.rem_euclid(1.0).max(0.001));
        (z.radosc, z.pysk) = (1.0, 0.8 * lot);
        // Dzwoneczki brzęczą jeszcze między uderzeniami.
        z.glowa = (8.0 * bok * dzwoni, 6.0 * bum * dzwoni - 5.0 * lot + 5.0 * przysiad, (10.0 * bok + 3.5 * (b * TAU * 1.5).sin()) * dzwoni - 6.0 * lot);
        z.merda = 14.0 * bok;
        Some(Uklad { dx: 8.0 * bok * dzwoni, lot: 3.0 * (1.0 - bum) * dzwoni + 36.0 * lot, obrot: -10.0 * (u * TAU).cos() * lot - 2.0 * start * (1.0 - lot), sx: 1.0 + 0.05 * przysiad, sy: 1.0 - 0.1 * przysiad + 0.05 * lot, ..Default::default() })
    }

    fn sztuczka(&self) -> (&'static str, f32) {
        ("Dzwoni i świeci noskiem", 3.6)
    }
    fn calosc(&self, p: &mut Plotno, z: &Poza) -> bool {
        let t = z.trik;
        if t <= 0.0 {
            return false;
        }
        // Zaciska oczy, zapala nos i drepcze w rytm dzwoneczków.
        let (w, zam) = (taniec(t), zamach(t));
        let ja = Poza {
            trik: -t,
            siad: z.siad * (1.0 - w),
            krok: z.krok + t * 7.0,
            ruch: lerp(z.ruch, 0.55, w),
            mrug: z.mrug.max(zam),
            radosc: if w > 0.5 { 1.0 } else { z.radosc },
            patrz: lerp_p(z.patrz, (0.0, 0.0), w),
            ..*z
        };
        p.grupa(|p| {
            p.skaluj(1.0 + 0.03 * zam, 1.0 - 0.06 * zam, OS, ZIEMIA);
            rysuj(p, self, &ja);
        });
        // Iskierki strzelają dookoła głowy.
        for (i, (x, y)) in [(30., 104.), (222., 150.), (44., 60.), (134., 16.), (221., 40.), (22., 146.), (206., 184.), (86., 14.)].into_iter().enumerate() {
            let f = (t * 5.0 + i as f32 * 0.37).fract();
            let r = 9.5 * (f * PI).sin() * w;
            if r > 1.5 {
                let kolor = [0xFFD65A, 0xFFF3C4, 0xFF7B7B][i % 3];
                p.plama(&[(x, y - r), (x + r * 0.24, y - r * 0.24), (x + r, y), (x + r * 0.24, y + r * 0.24), (x, y + r), (x - r * 0.24, y + r * 0.24), (x - r, y), (x - r * 0.24, y - r * 0.24)], kolor);
            }
        }
        true
    }

    fn odruch(&self) -> (&'static str, f32) {
        ("Grzebie w śniegu", 3.2)
    }
    fn ruch_odruchu(&self, k: f32, z: &mut Poza) -> Uklad {
        let (g, o) = (grzebie(k), otrzasa(k));
        z.ruch = 0.85 * g;
        z.krok = 0.5 + 0.22 * (k * TAU * 9.0).sin();
        z.patrz = lerp_p((0.3, 0.0), (0.5, 0.8), g);
        z.radosc = if (0.62..0.94).contains(&k) { 1.0 } else { 0.0 };
        let hop = gladko(k, 0.5, 0.56) * (1.0 - gladko(k, 0.56, 0.63));
        Uklad { dx: 2.0 * g * (k * TAU * 9.0).cos(), lot: 9.0 * hop, obrot: 5.0 * g + 2.5 * o * (k * TAU * 13.0).cos(), sx: 1.0 - 0.02 * hop, sy: 1.0 + 0.04 * hop }
    }

    fn domek(&self) -> &'static str {
        "szałas w śniegu"
    }
    fn w_domku(&self) -> P {
        (-14.0, -5.0)
    }
    fn domek_tyl(&self, p: &mut Plotno, _czas: f32) {
        p.plama(&[(32., 212.), (36., 140.), (66., 76.), (110., 58.), (154., 76.), (184., 140.), (188., 212.)], pion(70.0, 0x4A3438, 212.0, 0x7A5546));
        for (a, b) in [((58., 206.), (90., 76.)), ((90., 206.), (103., 70.)), ((130., 206.), (117., 70.)), ((162., 206.), (130., 76.))] {
            p.linia(&[a, b], 5.0, alfa(0x9A6E54, 0.5));
        }
        // Posłanie z mchu i siana.
        p.elipsa(110.0, 207.0, 64.0, 11.0, 0x7FA06A);
        p.elipsa(108.0, 205.0, 56.0, 8.0, 0xA3C186);
    }
    fn domek_przod(&self, p: &mut Plotno, czas: f32) {
        // Skrzyżowane żerdzie na szczycie.
        for (a, b, k) in [((130., 16.), (90., 70.), 0x8A5E48), ((90., 15.), (130., 70.), 0xA87355), ((111., 11.), (109., 60.), 0x9A6A50)] {
            p.linia(&[a, b], 9.0, k);
            p.elipsa(a.0, a.1, 5.0, 4.0, 0xF0D0A0);
        }
        // Ściana i wejście to połówki elips; wejście kanciastsze (wykładnik 2.5), żeby zmieściło się poroże.
        let luk = |rx: f32, ry: f32, n: f32| -> Vec<P> { (0..=12).map(|i| PI * i as f32 / 12.0).map(|a| (110.0 - rx * a.cos().signum() * a.cos().abs().powf(2.0 / n), 205.0 - ry * a.sin().max(0.0).powf(2.0 / n))).collect() };
        let polowka = |rx: f32, ry: f32, n: f32| {
            let mut q = luk(rx, ry, n);
            q.push((110.0, 219.0));
            plama(&q)
        };
        p.z_otworem(&polowka(95.0, 166.0, 2.0), &polowka(66.0, 134.0, 2.5), pion(40.0, 0x4F8A63, 212.0, 0x35694F));
        // Świerkowe gałązki od dołu ku górze, na każdym piętrze trochę śniegu.
        for (pietro, y) in [172.0, 146.0, 120.0, 95.0, 71.0, 50.0].into_iter().enumerate() {
            let na = |rx: f32, ry: f32, n: f32| rx * (1.0 - ((205.0 - y) / ry).powf(n)).max(0.0).powf(1.0 / n);
            let x1 = na(95.0, 166.0, 2.0);
            let x0 = (na(66.0, 134.0, 2.5) + 8.0).min(x1 - 22.0).max(4.0);
            let dl = [33.0, 33.0, 33.0, 31.0, 24.0, 20.0][pietro];
            for s in [-1.0, 1.0] {
                for i in 0..4 {
                    let u = i as f32 / 3.0;
                    let a = (110.0 + s * lerp(x0, x1 - 4.0, u), y + 7.0 * u * u);
                    let odchyl = s * (5.0 + 8.0 * u);
                    kosmyk(p, a, (a.0 + odchyl * 0.8, a.1 + dl * 0.5), (a.0 + odchyl, a.1 + if x0 < 5.0 && i < 2 { 14.0 } else { dl }), 17.0, [0x3F7A5A, 0x57956B, 0x4A8762][(i + pietro) % 3]);
                }
                let sn = |u: f32, dy: f32| (110.0 + s * lerp(x0 - 4.0, x1 + 3.0, u), y + 7.0 * u * u + dy);
                p.plama(&[sn(0.0, 0.0), sn(0.25, -7.0), sn(0.65, -8.0), sn(1.0, -3.0), sn(1.04, 6.0), sn(0.8, 4.0), sn(0.55, 9.0), sn(0.3, 4.0), sn(0.08, 7.0)], pion(y - 8.0, 0xFFFFFF, y + 10.0, 0xD3E6F3));
            }
        }
        p.plama(&[(76., 60.), (86., 42.), (102., 33.), (120., 33.), (136., 43.), (145., 61.), (133., 56.), (121., 65.), (109., 57.), (98., 66.), (88., 57.)], pion(30.0, 0xFFFFFF, 66.0, 0xD6E8F4));
        // Lampki wokół wejścia zapalają się na zmianę.
        let luk = luk(70.0, 137.0, 2.5);
        p.linia(&luk, 2.6, 0x2F4F42);
        for (i, q) in luk.iter().enumerate() {
            let k = [0xF25353, 0xFFD25A, 0x6FC3F2, 0xFFFFFF][i % 4];
            let jasno = 0.5 + 0.5 * (czas * 2.0 + i as f32 * PI / 2.0).sin();
            p.elipsa(q.0, q.1 + 4.0, 9.0, 9.0, alfa(k, 0.32 * jasno));
            p.elipsa(q.0, q.1 + 4.0, 4.4, 5.2, miks(ciemniej(k, 0.18), jasniej(k, 0.25), jasno));
        }
        dzwonek(p, (110.0, 62.0), 11.0, (czas * 1.6).sin() * 8.0);
        // Zaspy po bokach wejścia.
        p.plama(&[(8., 218.), (10., 203.), (22., 196.), (36., 203.), (50., 212.), (80., 217.), (110., 218.), (140., 217.), (170., 212.), (184., 203.), (198., 196.), (211., 203.), (214., 218.), (170., 225.), (110., 227.), (50., 225.)], pion(196.0, 0xFFFFFF, 227.0, 0xCFE3F1));
        for (x, y) in [(24., 209.), (70., 221.), (150., 221.), (194., 209.)] {
            p.linia(&[(x - 8.0, y), (x + 8.0, y + 1.0)], 2.6, alfa(0xA9CBE2, 0.7));
        }
    }
}

impl Zwierzak {
    /// Prawy róg w układzie głowy; zaczyna się obok czapki. Wyższy wystawałby z kadru w salcie i fikołku.
    fn poroze(&self, p: &mut Plotno) {
        let k = pion(-73.0, jasniej(self.poroze, 0.42), -26.0, ciemniej(self.poroze, 0.16));
        for (punkty, w) in [([(34., -25.), (46., -37.), (56., -52.), (52., -65.5)], 11.0), ([(46., -39.), (60., -41.), (69., -46.), (72., -54.)], 9.5), ([(55., -52.), (62., -57.), (68., -62.), (70., -68.)], 8.5)] {
            p.linia(&punkty, w, k);
        }
        p.linia(&[(41., -34.), (49., -45.), (52., -55.)], 2.6, alfa(0xFFFFFF, 0.3));
    }
}

/// Szybki wyskok z lekkim przestrzeleniem, od chwili `a`.
fn wskok(t: f32, a: f32) -> f32 {
    let x = gladko(t, a, a + 0.07);
    x * (1.0 + 0.45 * (x * PI).sin())
}
fn znika(t: f32) -> f32 {
    1.0 - gladko(t, 0.88, 0.96)
}
/// Przysiad przed zapaleniem nosa.
fn zamach(t: f32) -> f32 {
    gladko(t, 0.0, 0.08) * (1.0 - gladko(t, 0.12, 0.18))
}
fn taniec(t: f32) -> f32 {
    gladko(t, 0.2, 0.3) * (1.0 - gladko(t, 0.86, 0.97))
}
/// Odruch: najpierw grzebie w śniegu, potem otrząsa poroże.
fn grzebie(k: f32) -> f32 {
    gladko(k, 0.05, 0.16) * (1.0 - gladko(k, 0.46, 0.55))
}
fn otrzasa(k: f32) -> f32 {
    gladko(k, 0.58, 0.64) * (1.0 - gladko(k, 0.78, 0.92))
}
fn kulka(p: &mut Plotno, (x, y): P, r: f32) {
    if r > 0.6 {
        p.elipsa(x, y, r, r, 0xFFFFFF);
        p.elipsa(x + r * 0.2, y + r * 0.3, r * 0.6, r * 0.5, 0xD3E6F3);
    }
}
/// Czerwona poświata gasnąca ku brzegowi.
fn swiatlo(p: &mut Plotno, s: P, r: f32, sila: f32) {
    p.elipsa(s.0, s.1, r, r, Farba::Promien { s, r, c0: kolor(CZERWONY, sila.min(1.0)), c1: kolor(CZERWONY, 0.0) });
}
/// Złoty dzwoneczek z kokardką, zawieszony w punkcie `q` i odchylony o `kat` stopni.
fn dzwonek(p: &mut Plotno, q: P, r: f32, kat: f32) {
    p.grupa(|p| {
        p.przesun(q.0, q.1);
        p.obroc(kat, 0.0, 0.0);
        p.skaluj(r, r, 0.0, 0.0);
        p.elipsa(-kat * 0.008, 2.0, 0.3, 0.3, 0xB9762A);
        p.plama(&[(0., 0.1), (0.58, 0.4), (0.7, 1.1), (1.05, 1.72), (0., 1.92), (-1.05, 1.72), (-0.7, 1.1), (-0.58, 0.4)], promien((-0.3, 0.7), 1.7, 0xFFEFA0, 0xEBA32F));
        p.linia(&[(-0.85, 1.55), (0.0, 1.68), (0.85, 1.55)], 0.2, alfa(0xB9762A, 0.7));
        for s in [-1.0, 1.0] {
            p.plama(&[(0., 0.15), (s * 0.7, -0.4), (s * 0.85, 0.3)], 0xE23B48);
        }
        p.elipsa(0.0, 0.12, 0.26, 0.26, 0xB9262F);
    });
}
/// Kosmyk: szeroki przy skórze `a`, wygięty w stronę `s`, spiczasty w `b`.
pub(super) fn kosmyk(p: &mut Plotno, a: P, s: P, b: P, w: f32, farba: impl Into<Farba>) {
    let ((ax, ay), (bx, by)) = (kierunek(a, s), kierunek(a, b));
    let (r, r2) = (w * 0.5, w * 0.62);
    let mut k = PathBuilder::new();
    k.move_to(a.0 - ay * r, a.1 + ax * r);
    k.quad_to(s.0 - by * r2, s.1 + bx * r2, b.0, b.1);
    k.quad_to(s.0 + by * r2, s.1 - bx * r2, a.0 + ay * r, a.1 - ax * r);
    k.quad_to(a.0 - ax * w, a.1 - ay * w, a.0 - ay * r, a.1 + ax * r);
    k.close();
    if let Some(k) = k.finish() {
        p.wypelnij(&k, farba);
    }
}

/// Odmiany do wyboru w oknie; pierwsza jest domyślna.
pub const ODMIANY: &[super::Odmiana] = &[("Brązowy", &BRAZOWY), ("Leśny", &LESNY), ("Biały", &BIALY), ("Czerwononosy", &CZERWONONOSY)];

use super::panda::{gladko, jasne_powieki, obwodka_oczu};
use crate::{plotno::*, szkielet::*};
use std::f32::consts::{PI, TAU};
use tiny_skia::{Path, PathBuilder};

/// Szkocka krowa wyżynna: długa grzywka, rogi na boki, kudłate futro.
#[derive(Clone, Copy)]
pub struct Zwierzak {
    futro: u32,
    jasne: u32,
    ciemne: u32,
    pysk: u32,
    nos: u32,
    /// Ciemna sierść: oczy i brwi dostają jasny kolor.
    czarna: bool,
    /// Tylko w sztuczce: 0..1 nastroszenie i grzywka (1 = zdmuchnięta w górę, -1 = zasłania oczy).
    puch: f32,
    dmuch: f32,
}
const RUDA: Zwierzak = Zwierzak { futro: 0xCC7638, jasne: 0xE59A55, ciemne: 0xAE5C2B, pysk: 0xF3CDA2, nos: 0xF29C9A, czarna: false, puch: 0.0, dmuch: 0.0 };
const CZARNA: Zwierzak = Zwierzak { futro: 0x4A404B, jasne: 0x685B69, ciemne: 0x352D38, pysk: 0xAE999D, nos: 0xD49499, czarna: true, ..RUDA };
const ZOLTAWA: Zwierzak = Zwierzak { futro: 0xE9C586, jasne: 0xF8E0B0, ciemne: 0xCFA25F, pysk: 0xFFF2DA, nos: 0xF4A6A0, ..RUDA };
const BIALA: Zwierzak = Zwierzak { futro: 0xF4ECE0, jasne: 0xFFFDF7, ciemne: 0xD8CABB, pysk: 0xFFF9F1, nos: 0xF4AFAE, ..RUDA };
const SREBRNA: Zwierzak = Zwierzak { futro: 0xB3AFB6, jasne: 0xD6D3D8, ciemne: 0x8B8690, pysk: 0xEFE9E8, nos: 0xE3A5A8, ..RUDA };

/// Bryknięcia: zad w górę, przód w górę, zad jeszcze wyżej. Zwraca przechył, wysokość i postęp bieżącego susa.
fn sus(k: f32) -> (f32, f32, f32) {
    let f = ((k - 0.09) / 0.8).clamp(0.0, 0.9999) * 3.0;
    let (obrot, wys) = [(22.0, 8.0), (-17.0, 12.0), (29.0, 16.0)][f as usize];
    (obrot, wys, f.fract())
}

impl Zwierzak {
    /// Stopy tak, jak stawia je szkielet, i obrót racicy: dalsza tylna i przednia, bliższa tylna i przednia.
    fn stopy(&self, z: &Poza) -> [(P, f32); 4] {
        let (g, oczy) = (srodek_glowy(self, z), self.oczy());
        let przednia = |piers: P, gora: P, w: f32, o: P| lerp_p(lerp_p(piers, gora, w), (g.0 + o.0, g.1 + o.1 + 1.0), z.zakrywa);
        [
            ((102., 203.), (116., 204.), (90., 205.), (131., 204.), (128., 192.), TYL_D),
            ((148., 203.), (149., 204.), (166., 205.), przednia((146., 168.), (190., 100.), z.lapki.1, oczy[1]), (136., 150.), PRZOD_D),
            ((77., 204.), (97., 205.), (72., 206.), (96., 206.), (97., 192.), TYL_B),
            ((123., 204.), (127., 205.), (144., 206.), przednia((116., 170.), (47., 100.), z.lapki.0, oczy[0]), (100., 150.), PRZOD_B),
        ]
        .map(|(stoi, siedzi, spi, slupek, bark, nr)| {
            let q = lerp_p(lerp_p(lerp_p(stoi, siedzi, z.siad), spi, z.sen), slupek, z.slupek);
            let (dx, dy) = wymach(z, nr);
            // Uniesiona racica celuje w górę razem z ramieniem.
            let kat = -(slupek.0 - bark.0).atan2(slupek.1 - bark.1).to_degrees() * ((bark.1 - slupek.1) / 30.0).clamp(0.0, 1.0) * z.slupek;
            ((q.0 + dx, q.1 + dy), kat)
        })
    }
    /// Racica i kudły nad nią.
    fn racica(&self, p: &mut Plotno, ((x, y), kat): (P, f32), dalsza: bool) {
        p.grupa(|p| {
            p.obroc(kat, x, y);
            let cien = |k: u32| if dalsza { ciemniej(k, 0.22) } else { k };
            let r = cien(0x70503F);
            p.plama(&[(x - 9.0, y - 5.0), (x + 2.8, y - 5.0), (x + 3.2, y + 5.8), (x - 3.0, y + 7.6), (x - 11.0, y + 5.0)], r);
            p.plama(&[(x + 5.0, y - 5.0), (x + 14.0, y - 5.0), (x + 17.0, y + 4.4), (x + 10.5, y + 7.6), (x + 4.8, y + 5.8)], r);
            for (i, dx) in [-9.0, 13.0, -2.5, 8.0, 2.5].into_iter().enumerate() {
                let k = if i > 2 { self.jasne } else { self.futro };
                kosmyk(p, (x + dx * 0.72, y - 15.0), (x + dx * 1.05, y - 8.0), (x + dx * 1.12, y + 0.4), 10.0, cien(k));
            }
        });
    }
    /// Kudłata kula wokół tułowia (sztuczka).
    fn kula(&self, p: &mut Plotno, czas: f32) {
        let s = (108.0, 142.0);
        let r = 57.0 * self.puch;
        p.wypelnij(&nastroszone(s, r, 13.0 * self.puch, 24, czas), ciemniej(self.ciemne, 0.05));
        p.wypelnij(&nastroszone((s.0, s.1 - 1.0), r * 0.95, 11.0 * self.puch, 21, czas + 1.0), promien((s.0 - 16.0, s.1 - 26.0), r * 1.5, self.jasne, self.futro));
        for i in 0..11 {
            let a = i as f32 * 2.4;
            let q = (s.0 + a.cos() * r * (0.35 + 0.045 * i as f32), s.1 + a.sin() * r * (0.35 + 0.045 * i as f32));
            let d = 13.0 * self.puch;
            p.linia(&[q, (q.0 + d * 0.15, q.1 + d * 0.5), (q.0 + d * 0.5, q.1 + d)], 2.8, alfa(self.ciemne, 0.55));
        }
    }
}

impl Postac for Zwierzak {
    fn futro(&self) -> u32 {
        self.futro
    }
    fn ogon(&self, p: &mut Plotno, z: &Poza) {
        let m = rytm(z.czas, 2.2, 9.0, z.radosc, 0.0) * lerp(6.0, 12.0, z.radosc) * (1.0 - z.sen.max(z.siad * (1.0 - z.radosc) * 0.7) * 0.9) + ((z.krok - 0.2) * TAU).sin() * 9.0 * z.ruch;
        p.obroc(m, 0.0, 0.0);
        let stoi = [(6., 2.), (-12., -8.), (-23., 4.), (-24., 20.), (-22., 42.)];
        let radosny = [(6., 2.), (-12., -10.), (-24., -24.), (-26., -40.), (-14., -60.)];
        // Od tyłu leży wyżej, żeby nie wpadał pod podłogę.
        let lezy = if z.tyl > 0.5 { [(8., 3.), (-8., -4.), (-19., -5.), (-28., -2.), (-43., 0.)] } else { [(8., 6.), (-8., 2.), (-18., 6.), (-26., 11.), (-41., 15.)] };
        let [a, b, c, d, e] = miedzy(&miedzy(&miedzy(&stoi, &lezy, z.siad.max(z.slupek)), &radosny, z.radosc * (1.0 - z.smutek)), &lezy, z.sen);
        p.linia(&[a, b, c, d], 8.5, self.ciemne);
        // Pędzelek dogania koniec ogona.
        let (ux, uy) = kierunek(d, e);
        for (s, k) in [(-1.0, self.ciemne), (1.0, self.futro), (0.0, self.jasne)] {
            let bok = |q: P, w: f32| (q.0 - uy * w * s - m * 0.12, q.1 + ux * w * s);
            let koniec = (e.0 - ux * 4.0 * f32::abs(s), e.1 - uy * 4.0 * f32::abs(s));
            kosmyk(p, (d.0 - ux * 5.0, d.1 - uy * 5.0), bok(lerp_p(d, e, 0.5), 7.5), bok(koniec, 6.5), 11.0, k);
        }
    }
    fn wzor_tulowia(&self, p: &mut Plotno, z: &Poza) {
        for w in 0..4 {
            for i in 0..8 {
                let x = 56.0 - 10.0 * z.sen + i as f32 * 14.0 + (w % 2) as f32 * 7.0;
                let y = 144.0 + 14.0 * z.sen + w as f32 * 15.0 + (i as f32 * 1.9).sin() * 3.0;
                let k = if (i + w) % 2 == 0 { self.jasne } else { self.ciemne };
                kosmyk(p, (x, y - 4.0), (x - 4.0, y + 7.0), (x + 2.0, y + 17.0), 7.5, alfa(k, 0.45));
            }
        }
    }
    fn na_tulowiu(&self, p: &mut Plotno, z: &Poza) {
        let poza4 = |stoi: P, siedzi: P, spi: P, slupek: P| lerp_p(lerp_p(lerp_p(stoi, siedzi, z.siad), spi, z.sen), slupek, z.slupek);
        let wiatr = (z.czas * 1.8).sin() * 1.2 - (z.krok * TAU * 2.0).sin() * 3.0 * z.ruch;
        let (dol, gora) = (!z.stroj.kurtka, !z.stroj.spodenki);
        // Frędzle pod brzuchem; na siedząco i w leżeniu brzuch dotyka ziemi, więc się chowają.
        let dl = 17.0 * (1.0 - z.siad.max(z.sen).max(z.slupek));
        for i in [0, 2, 4, 6, 1, 3, 5] {
            let x = 82.0 + i as f32 * 10.5;
            if dl > 1.0 && if x < 101.0 { gora } else { dol } {
                let y = 187.0 + (i as f32 * 0.5).sin() * 2.0;
                kosmyk(p, (x, y - 5.0), (x - 2.0, y + dl * 0.5), (x + 2.0 + wiatr, y + dl), 13.0, if i % 2 == 0 { ciemniej(self.ciemne, 0.08) } else { self.futro });
            }
        }
        // Kosmyki na zadzie i na piersi psują gładki obrys.
        if gora {
            for (a, b, k) in [
                (poza4((70., 156.), (72., 172.), (52., 178.), (84., 174.)), poza4((57., 170.), (60., 186.), (39., 194.), (71., 191.)), self.futro),
                (poza4((80., 146.), (80., 156.), (66., 168.), (86., 156.)), poza4((64., 154.), (65., 168.), (48., 176.), (71., 172.)), self.jasne),
                (poza4((94., 142.), (92., 146.), (84., 163.), (91., 141.)), poza4((78., 142.), (76., 151.), (66., 163.), (75., 154.)), self.futro),
            ] {
                kosmyk(p, a, (lerp(a.0, b.0, 0.6), a.1 - 1.0), (b.0 + wiatr, b.1), 13.0, k);
            }
        }
        if dol && z.sen < 0.5 {
            let q = poza4((144., 160.), (142., 160.), (140., 180.), (134., 146.));
            for (dx, dy, k) in [(10.0, 24.0, self.futro), (3.0, 28.0, self.jasne)] {
                kosmyk(p, q, (q.0 + dx + 2.0, q.1 + dy * 0.5), (q.0 + dx + wiatr, q.1 + dy), 14.0, k);
            }
        }
        // Tu, bo bliższe łapki mają zasłonić dalsze racice.
        let [tyl, przod, ..] = self.stopy(z);
        p.przesun(0.0, podskok(z));
        if !z.stroj.buty {
            self.racica(p, tyl, true);
        }
        if !z.stroj.rekawiczki && z.zakrywa < 0.3 {
            self.racica(p, przod, true);
        }
    }
    fn efekty(&self, p: &mut Plotno, z: &Poza) {
        let [_, dalszy, tyl, przod] = self.stopy(z);
        if !z.stroj.buty {
            self.racica(p, tyl, false);
        }
        super::zebra::rekawiczka_na_wierzch(p, z);
        // W leżeniu przednie stopy są pod głową.
        if !z.stroj.rekawiczki && z.sen < 0.3 {
            if z.zakrywa >= 0.3 {
                self.racica(p, dalszy, false);
            }
            self.racica(p, przod, false);
        }
    }

    /// We śnie rogi sięgałyby prawego brzegu płótna.
    fn uklad_glowy(&self, z: &Poza) -> Uklad {
        Uklad { dx: -7.0 * z.sen, ..Default::default() }
    }
    fn uszy_tyl(&self, p: &mut Plotno, z: &Poza) {
        if self.puch > 0.0 {
            p.wypelnij(&nastroszone((0.0, 2.0), 50.0, 15.0 * self.puch, 20, z.czas), self.ciemne);
        }
        if !z.stroj.kurtka {
            // Kudłata broda pod policzkami.
            for (x, k) in [(-36., self.ciemne), (-22., self.futro), (-8., self.ciemne), (36., self.ciemne), (22., self.futro), (8., self.ciemne)] {
                kosmyk(p, (x, 30.0), (x * 1.12, 46.0), (x * 1.1 + 2.0, lerp(57.0 - x.abs() * 0.12, 42.0, z.sen)), 15.0, k);
            }
        }
        let maj = (z.czas * 1.5).sin() * 3.0 + (z.krok * TAU * 2.0).cos() * 7.0 * z.ruch + (z.czas * 11.0).sin() * 5.0 * z.radosc;
        for s in [-1.0, 1.0] {
            p.grupa(|p| {
                p.skaluj(s, 1.0, 0.0, 0.0);
                // Róg: jasny u nasady, ciemny na czubku.
                p.plama(&[(34., -33.), (52., -33.), (64., -38.), (72., -53.), (76., -52.), (73.5, -35.), (62., -20.), (38., -14.)], pion(-54.0, 0x7A5648, -33.0, 0xF6E8CC));
                p.linia(&[(50., -31.), (53., -20.)], 2.2, alfa(0xC9A67E, 0.7));
                p.linia(&[(58., -33.), (62., -23.)], 2.2, alfa(0xC9A67E, 0.7));
                // Ucho w bok, z długimi włosami.
                p.obroc(maj + 24.0 * z.smutek + 14.0 * z.sen - 12.0 * z.zlosc, 44.0, -6.0);
                p.skaluj(1.0, 1.0 - 0.2 * z.zlosc, 44.0, -6.0);
                for (a, b) in [((50., 0.), (54., 21.)), ((60., 1.), (68., 21.)), ((68., 0.), (80., 14.))] {
                    kosmyk(p, a, (lerp(a.0, b.0, 0.3), lerp(a.1, b.1, 0.6)), b, 13.0, self.ciemne);
                }
                p.plama(&[(38., -14.), (54., -18.), (70., -11.), (79., 1.), (66., 7.), (50., 6.), (38., 2.)], self.futro);
                if z.tyl < 0.5 {
                    p.plama(&[(44., -7.), (56., -10.), (70., -2.), (60., 2.), (46., 1.)], miks(self.nos, self.futro, 0.25));
                }
                kosmyk(p, (46., -12.), (56., -10.), (66., 4.), 9.0, self.jasne);
            });
        }
    }
    fn wzor_glowy(&self, p: &mut Plotno, z: &Poza) {
        p.elipsa(8.0, 33.0, 30.0, 20.0, self.pysk);
        if self.czarna {
            obwodka_oczu(p, self.oczy(), z);
        }
    }
    fn miejsce_na_brwi(&self) -> bool {
        false
    }
    fn pyszczek(&self, p: &mut Plotno, z: &Poza) {
        if self.czarna {
            jasne_powieki(p, self.oczy(), z);
        }
        if self.dmuch > 0.2 && z.ruch < 0.1 {
            p.elipsa(8.0, 35.0, 4.6, 5.0, 0x8C3044);
        } else {
            usmiech(p, 8.0, 27.5, z);
        }
        p.plama(&[(-6., 14.5), (8., 12.), (22., 14.5), (26., 21.), (18., 28.5), (8., 30.), (-2., 28.5), (-10., 21.)], promien((4.0, 15.0), 22.0, jasniej(self.nos, 0.25), self.nos));
        for s in [-1.0, 1.0] {
            p.grupa(|p| {
                p.obroc(s * -24.0, 8.0 + s * 8.0, 21.5);
                p.elipsa(8.0 + s * 8.0, 21.5, 3.6, 2.6, ciemniej(self.nos, 0.62));
            });
        }
        p.linia(&[(-0.5, 15.8), (6.0, 14.6)], 2.4, alfa(0xFFFFFF, 0.65));
    }
    fn uszy_przod(&self, p: &mut Plotno, z: &Poza) {
        p.przesun(z.patrz.0 * 3.0 - 7.0 * z.tyl, z.patrz.1 * 2.0);
        if !z.stroj.czapka {
            p.plama(&[(-31., -33.), (-22., -47.), (-4., -53.), (14., -54.), (30., -47.), (38., -33.), (4., -24.)], self.futro);
        }
        // Pasma od tyłu do przodu: nasada, wygięcie, czubek. Nad oczami krótsze, żeby oczy wyglądały spod grzywki.
        let pasma: [(P, P, P, f32, u32); 12] = [
            ((-24., -38.), (-48., -18.), (-43., 20.), 17.0, self.ciemne),
            ((32., -38.), (58., -18.), (56., 20.), 17.0, self.ciemne),
            ((-8., -42.), (-26., -18.), (-25., 1.), 16.0, self.ciemne),
            ((24., -42.), (42., -18.), (43., 1.), 16.0, self.ciemne),
            ((8., -44.), (6., -14.), (5., 14.), 17.0, self.ciemne),
            ((-18., -42.), (-40., -22.), (-36., 9.), 16.0, self.futro),
            ((30., -42.), (52., -22.), (49., 9.), 16.0, self.futro),
            ((-6., -46.), (-18., -20.), (-17., -1.5), 15.0, self.jasne),
            ((20., -46.), (34., -20.), (32., -1.5), 15.0, self.jasne),
            ((2., -48.), (-7., -18.), (-3., 7.), 14.0, self.futro),
            ((15., -48.), (22., -18.), (17., 7.), 14.0, self.futro),
            ((8., -49.), (7., -20.), (9., 5.), 13.0, self.jasne),
        ];
        // Pod czapką grzywka tylko się unosi, żeby nie wystawała zza niej.
        let (rozrzut, szczyt) = if z.stroj.czapka { (0.8, -52.0) } else { (1.25, -88.0) };
        for (i, (a, s, b, w, k)) in pasma.into_iter().enumerate() {
            let f = i as f32;
            // Z tyłu głowy te same pasma są długie aż po kark.
            let (s, b, w) = if z.tyl > 0.5 { ((s.0, s.1 + 12.0), (8.0 + (b.0 - 8.0) * 0.92, b.1 * 0.6 + 38.0), w * 1.1) } else { (s, b, w) };
            let d = (1.5 * self.dmuch.abs() - (b.0 - 8.0).abs() / 100.0).clamp(0.0, 1.0);
            let fala = (z.czas * 1.7 + f * 0.8).sin() * 1.3 - ((z.krok - 0.1) * TAU * 2.0 + f * 0.3).sin() * 3.5 * z.ruch + z.glowa.0 * 0.9 * z.sluchawki;
            // Zdmuchnięta leci do góry i trzepocze, nastroszona opada na oczy.
            let (s2, b2) = if self.dmuch > 0.0 {
                (((s.0 - 8.0) * rozrzut + 8.0, szczyt * 0.7), ((b.0 - 8.0) * rozrzut + 8.0 + (z.czas * 30.0 + f).sin() * 2.5, szczyt + (b.0 - 8.0).abs() * 0.62))
            } else {
                (s, (b.0, b.1.max(4.0) + 13.0))
            };
            // Nad okularami kończy się wyżej, żeby nie poszatkować oprawek.
            let dol = if z.stroj.okulary && z.tyl < 0.5 && (b.0 - 8.0).abs() < 42.0 { b.1.min(-7.0) } else { b.1 };
            let w = if self.dmuch < 0.0 { w * (1.0 + 0.4 * d) } else { w };
            kosmyk(p, a, lerp_p(s, s2, (1.5 * d).min(1.0)), lerp_p((b.0 + fala, dol), b2, (1.5 * d - 0.5).max(0.0)), w, k);
        }
        // Brwi szkieletu są pod grzywką, więc minę widać dopiero, gdy leżą na niej.
        let sila = z.smutek.max(z.zlosc);
        if sila > 0.1 {
            let zly = z.zlosc > z.smutek;
            let (k, y) = if zly { (5.0 * sila, -9.0) } else { (-4.5 * sila, -12.0) };
            for (o, s) in self.oczy().into_iter().zip([1.0, -1.0]) {
                p.linia(&[(o.0 - 9.0, o.1 + y - k * s), (o.0 + 9.0, o.1 + y + k * s)], 4.4, if self.czarna { 0xFFF6E4 } else { CIEMNY });
            }
        }
    }

    fn je_popcorn(&self) -> crate::tyl::Je {
        crate::tyl::Je::Pysk
    }
    fn tyl_tulowia(&self, p: &mut Plotno, _z: &Poza) {
        for w in 0..6 {
            for i in 0..8 {
                let x = 57.0 + i as f32 * 14.0 + (w % 2) as f32 * 7.0;
                let y = 124.0 + w as f32 * 14.0 + (i as f32 * 1.9).sin() * 3.0;
                let k = if (i + w) % 2 == 0 { self.jasne } else { self.ciemne };
                kosmyk(p, (x, y - 4.0), (x + (x - 110.0) * 0.06, y + 8.0), (x + (x - 110.0) * 0.03, y + 19.0), 8.5, alfa(k, 0.5));
            }
        }
    }
    fn tyl_grzbiet(&self, p: &mut Plotno, z: &Poza) {
        // Kudły na bokach psują gładki obrys, tak jak z boku.
        for (x, y, strona, k) in [(24., 134., z.stroj.kurtka, self.futro), (34., 151., z.stroj.kurtka, self.ciemne), (39., 170., z.stroj.spodenki, self.futro), (40., 188., z.stroj.spodenki, self.ciemne)] {
            for s in [-1.0, 1.0] {
                if !strona {
                    let q = |dx: f32, dy: f32| (110.0 + s * (x + dx), y + dy);
                    kosmyk(p, q(-4.0, -7.0), q(5.0, 1.0), q(8.0, 13.0), 14.0, k);
                }
            }
        }
    }
    fn tyl_na_wierzchu(&self, p: &mut Plotno, z: &Poza) {
        super::zebra::kopyta_z_tylu(p, z, 0x70503F);
    }
    /// Dwa kroki w prawo, dwa w lewo jak na wiejskiej zabawie, a potem siada i kręci grzywką młynki.
    fn ruch_tanca(&self, b: f32, z: &mut Poza) -> Option<Uklad> {
        let (bum, bok, t) = (bum(b), na_boki(b), b.rem_euclid(8.0));
        let siedzi = gladko(t, 3.6, 4.2) - gladko(t, 7.4, 8.0);
        let krok = 1.0 - siedzi;
        // Młynek: jedno kółko głowy na dwa uderzenia, na boku zawsze w rytm.
        let (kx, ky) = (bok, (b * PI).sin());
        z.siad = siedzi;
        (z.ruch, z.krok) = (0.8 * krok, (b * 0.5).rem_euclid(1.0).max(0.001));
        (z.radosc, z.pysk) = (1.0, 0.25 + 0.25 * (b * TAU).sin());
        z.glowa = (11.0 * kx * siedzi + 7.0 * bok * krok, 6.0 * ky * siedzi + 6.0 * bum * krok, 13.0 * kx * siedzi - 9.0 * bok * krok);
        z.merda = lerp(18.0, 26.0, siedzi) * bok;
        Some(Uklad { dx: 15.0 * (b * PI / 2.0).sin() * krok, lot: 5.0 * (1.0 - bum) * krok, obrot: 2.0 * bok, sy: 1.0 - 0.03 * bum, ..Default::default() })
    }

    fn sztuczka(&self) -> (&'static str, f32) {
        ("Puchata kulka", 3.2)
    }
    fn odruch(&self) -> (&'static str, f32) {
        ("Bryka", 2.6)
    }
    fn ruch_odruchu(&self, k: f32, z: &mut Poza) -> Uklad {
        let (obrot, wys, u) = sus(k);
        let (lot, w) = ((u * PI).sin(), gladko(k, 0.0, 0.08) * (1.0 - gladko(k, 0.9, 1.0)));
        z.ruch = 1.4 * lot;
        z.krok = 1.0 + k * 4.5;
        z.radosc = gladko(k, 0.3, 0.36) * w;
        z.pysk = 0.7 * gladko(k, 0.08, 0.14) * w;
        // Obrót wciska kopytka w ziemię, więc całość unosi się o tyle samo.
        let kat = obrot * lot;
        let g = (1.0 - gladko(u.min(1.0 - u), 0.0, 0.2)) * w;
        Uklad { lot: wys * lot + 42.0 * kat.to_radians().sin().abs(), obrot: kat, sx: 1.0 + 0.07 * g - 0.03 * lot, sy: 1.0 - 0.1 * g + 0.04 * lot, ..Default::default() }
    }
    fn calosc(&self, p: &mut Plotno, z: &Poza) -> bool {
        if z.odruch > 0.0 {
            // Grzywka zostaje w tyle: podlatuje, gdy krówka opada.
            let (.., u) = sus(z.odruch);
            let dmuch = 0.28 * (PI * ((u - 0.4) / 0.6).max(0.0)).sin();
            rysuj(p, &Zwierzak { dmuch, ..*self }, &Poza { odruch: 0.0, ..*z });
            return true;
        }
        let t = z.trik;
        if t <= 0.0 {
            return false;
        }
        // Otrzepuje się, robi się kulką z grzywką na oczach, zdmuchuje ją i klapnie z powrotem.
        let sila = gladko(t, 0.06, 0.13) * (1.0 - gladko(t, 0.34, 0.42));
        let trzep = (t * 19.0 * TAU).sin() * sila;
        let sprezyna = ((t - 0.3) / 0.22).clamp(0.0, 1.0) * PI;
        let puch = gladko(t, 0.3, 0.4) * (1.0 - gladko(t, 0.86, 0.97)) + 0.1 * sprezyna.sin();
        let wdech = gladko(t, 0.52, 0.6) * (1.0 - gladko(t, 0.61, 0.65));
        let zaslona = gladko(t, 0.3, 0.42) * (1.0 - gladko(t, 0.6, 0.64));
        let ja = Zwierzak { puch, dmuch: gladko(t, 0.62, 0.68) * (1.0 - gladko(t, 0.8, 0.9)) - zaslona, ..*self };
        let z0 = Poza { trik: 0.0, ruch: 0.0, patrz: lerp_p(z.patrz, (0.0, -0.4 * wdech), puch.min(1.0)), ..*z };
        let przysiad = gladko(t, 0.0, 0.05) * (1.0 - gladko(t, 0.07, 0.13));
        p.grupa(|p| {
            p.skaluj(1.0 + 0.03 * wdech, 1.0 - 0.07 * przysiad + 0.03 * wdech, OS, ZIEMIA);
            p.obroc(trzep * 5.5, OS, 170.0);
            let ubrana = z.stroj.kurtka || z.stroj.spodenki;
            if ubrana && puch > 0.02 {
                ja.kula(p, z.czas); // futro wystaje spod ubranka
            }
            rysuj(p, &ja, &z0);
            if !ubrana && puch > 0.02 {
                ja.kula(p, z.czas);
                for q in self.stopy(&z0) {
                    ja.racica(p, q, false);
                }
                glowa_na_miejscu(p, &ja, &z0);
            }
        });
        // Kłaczki lecą na boki przy otrzepywaniu.
        for i in 0..8 {
            let f = ((t - 0.1) * 5.0 + i as f32 * 0.29).fract();
            let bok = if i % 2 == 0 { 1.0 } else { -1.0 };
            let (x, y) = (112.0 + bok * (52.0 + f * 46.0), 176.0 - i as f32 * 14.0 - (f * PI).sin() * 16.0);
            let r = 9.0 * sila * (f * PI).sin();
            if r > 2.5 {
                kosmyk(p, (x, y), (x + r * 0.7 * bok, y - r * 0.6), (x + r * 1.5 * bok, y + r * 0.3), r * 0.8, self.jasne);
            }
        }
        // Podmuch: smużki od buzi w górę.
        let g = srodek_glowy(self, &z0);
        let w = (t - 0.62) / 0.16;
        if (0.0..1.0).contains(&w) {
            for i in -1..=1 {
                let f = i as f32;
                let y = g.1 - 6.0 - w * 58.0;
                p.linia(&[(g.0 + 8.0 + f * 12.0, y + 20.0), (g.0 + 8.0 + f * 17.0, y + 8.0), (g.0 + 8.0 + f * 24.0, y - 4.0)], 3.4, alfa(0xE3F1FA, 0.95 * (w * PI).sin()));
            }
        }
        true
    }

    fn domek(&self) -> &'static str {
        "szopka ze słomą"
    }
    fn w_domku(&self) -> P {
        (-13.0, -5.0)
    }
    fn domek_tyl(&self, p: &mut Plotno, _czas: f32) {
        p.wypelnij(&wielokat(&[(44., 74.), (176., 74.), (176., 209.), (44., 209.)]), pion(74.0, 0x5B3A34, 209.0, 0x8A5C46));
        for x in [66., 88., 110., 132., 154.] {
            p.linia(&[(x, 76.0), (x, 206.0)], 2.4, alfa(0x3F2626, 0.4));
        }
        // Kopka siana z tyłu i posłanie.
        p.plama(&[(46., 210.), (48., 178.), (66., 166.), (92., 176.), (124., 174.), (152., 164.), (174., 178.), (176., 210.)], pion(164.0, 0xE2B24C, 210.0, 0xC9923A));
        slomki(p, 50.0, 172.0, 190.0, 13, 0xF6D47C);
        p.elipsa(110.0, 208.0, 66.0, 9.0, 0xF2C75C);
    }
    fn domek_przod(&self, p: &mut Plotno, czas: f32) {
        const DESKA: u32 = 0xB57B52;
        let sciana = wielokat(&[(32., 92.), (110., 30.), (188., 92.), (188., 212.), (32., 212.)]);
        let wejscie = plama(&[(54., 214.), (52., 150.), (56., 104.), (76., 88.), (110., 84.), (144., 88.), (164., 104.), (168., 150.), (166., 214.), (110., 224.)]);
        p.z_otworem(&sciana, &wejscie, pion(40.0, jasniej(DESKA, 0.12), 212.0, ciemniej(DESKA, 0.1)));
        for (x, y0) in [(42., 92.), (178., 92.), (84., 58.), (110., 44.), (136., 58.)] {
            p.linia(&[(x, y0), (x, if y0 > 80.0 { 208.0 } else { 80.0 })], 2.2, alfa(ciemniej(DESKA, 0.6), 0.4));
        }
        for x in [47.0, 173.0] {
            p.linia(&[(x, 98.0), (x, 210.0)], 11.0, 0xD9A06B);
            p.linia(&[(x - 2.5, 100.0), (x - 2.5, 206.0)], 2.2, alfa(0xFFFFFF, 0.3));
        }
        p.linia(&[(47., 98.), (76., 84.), (110., 80.), (144., 84.), (173., 98.)], 10.0, 0xD9A06B);
        // Strzecha: dwa rzędy słomianych kosmyków, najpierw dolny.
        for (rzad, k) in [(0.0, 0xD9A53F), (1.0, 0xEDC158)] {
            for i in 0..11 {
                for s in [-1.0, 1.0] {
                    let t = i as f32 / 10.0;
                    let a = (110.0 + s * (4.0 + t * 84.0), 24.0 + t * 68.0 - rzad * 5.0);
                    let b = (a.0 + s * 13.0, a.1 + 22.0 - rzad * 7.0 + (i as f32 * 2.1).sin() * 2.5);
                    kosmyk(p, a, (a.0 + s * 5.0, a.1 + 11.0), b, 16.0, if i % 2 == 0 { k } else { jasniej(k, 0.22) });
                }
            }
        }
        p.linia(&[(14., 96.), (60., 58.), (110., 17.)], 13.0, 0xF2CC68);
        p.linia(&[(110., 17.), (160., 58.), (206., 96.)], 13.0, 0xE8BB52);
        p.linia(&[(18., 91.), (60., 55.), (106., 17.)], 3.0, alfa(0xFFFFFF, 0.4));
        for q in [(37., 77.), (72., 48.), (148., 48.), (183., 77.)] {
            p.linia(&[(q.0 - 4.0, q.1 - 5.0), (q.0 + 4.0, q.1 + 5.0)], 3.4, 0xB9713F);
        }
        // Serduszko wycięte w szczycie i latarenka.
        serce(p, 110.0, 62.0, 8.0, 0x6B4238);
        let w = (czas * 1.4).sin() * 5.0;
        p.grupa(|p| {
            p.obroc(w, 192.0, 104.0);
            p.linia(&[(192., 100.), (192., 112.)], 2.4, 0x6B4A42);
            p.elipsa(192.0, 123.0, 17.0, 17.0, alfa(0xFFE28A, 0.22 + 0.06 * (czas * 5.0).sin()));
            p.linia(&[(187., 118.), (187., 128.)], 9.0, 0xFFD968);
            p.linia(&[(197., 118.), (197., 128.)], 9.0, 0xFFD968);
            p.linia(&[(192., 118.), (192., 128.)], 9.0, 0xFFF1B8);
            p.linia(&[(185., 113.), (199., 113.)], 5.0, 0x8A4B3C);
            p.linia(&[(185., 133.), (199., 133.)], 5.0, 0x8A4B3C);
        });
        // Słoma wysypuje się przed wejście.
        slomki(p, 28.0, 194.0, 214.0, 21, 0xF2C75C);
    }
}

/// Kosmyk: szeroki przy skórze `a`, wygięty w stronę `s`, spiczasty w `b`.
fn kosmyk(p: &mut Plotno, a: P, s: P, b: P, w: f32, farba: impl Into<Farba>) {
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
/// Koło z kosmykami dookoła, lekko zakręconymi.
fn nastroszone(s: P, r: f32, dl: f32, ile: usize, czas: f32) -> Path {
    let q = |i: f32, r: f32| {
        let a = i / ile as f32 * TAU;
        (s.0 + a.cos() * r, s.1 + a.sin() * r)
    };
    let mut b = PathBuilder::new();
    let a = q(0.0, r);
    b.move_to(a.0, a.1);
    for i in 0..ile {
        let f = i as f32;
        let d = dl * (0.8 + 0.3 * (f * 2.3).sin() + 0.08 * (czas * 6.0 + f * 1.3).sin());
        for (k, c) in [(q(f + 0.05, r + d * 0.75), q(f + 0.75, r + d)), (q(f + 0.85, r + d * 0.35), q(f + 1.0, r))] {
            b.quad_to(k.0, k.1, c.0, c.1);
        }
    }
    b.close();
    b.finish().unwrap()
}
/// Rozsypane źdźbła na wysokości `y` między `x0` a `x1`.
fn slomki(p: &mut Plotno, x0: f32, x1: f32, y: f32, ile: usize, k: u32) {
    for i in 0..ile {
        let f = i as f32;
        let x = lerp(x0, x1, f / (ile - 1) as f32);
        let (s, c) = ((f * 2.4).sin() * 0.6).sin_cos();
        let q = (x, y + (f * 1.7).sin() * 3.0);
        p.linia(&[(q.0 - c * 9.0, q.1 - s * 9.0), (q.0 + c * 9.0, q.1 + s * 9.0)], 3.0, [k, ciemniej(k, 0.18), jasniej(k, 0.4)][i % 3]);
    }
}

/// Odmiany do wyboru w oknie; pierwsza jest domyślna.
pub const ODMIANY: &[super::Odmiana] = &[("Ruda", &RUDA), ("Czarna", &CZARNA), ("Żółtawa", &ZOLTAWA), ("Biała", &BIALA), ("Srebrna", &SREBRNA)];

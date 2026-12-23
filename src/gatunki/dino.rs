use super::{
    smok::{kolec, w_pozie},
    tygrys::{gladko, lisc, pasek},
};
use crate::{plotno::*, szkielet::*};
use std::f32::consts::{PI, TAU};

const SKORUPA: u32 = 0xFFF1DA;

#[derive(Clone, Copy, PartialEq)]
enum Rodzaj {
    Stegozaur,
    Triceratops,
    /// Chodzi na dwóch łapach, przednie ma maciupkie.
    Rex,
    /// Mała głowa na długiej szyi.
    Diplodok,
}
use Rodzaj::*;

/// Gatunek dinozaura: wspólne ciało, inna głowa, grzbiet i postawa.
pub struct Zwierzak {
    rodzaj: Rodzaj,
    futro: u32,
    brzuch: u32,
    pysk: u32,
    cetki: u32,
    /// Płytki, kryza i plamki na skorupce jajka.
    plytki: [u32; 2],
}

const STEGOZAUR: Zwierzak =
    Zwierzak { rodzaj: Stegozaur, futro: 0x74C7C0, brzuch: 0xFFF4D2, pysk: 0xA6E0D8, cetki: 0x4FA5A3, plytki: [0xFF9A7A, 0xFFC868] };
const TRICERATOPS: Zwierzak =
    Zwierzak { rodzaj: Triceratops, futro: 0xB8A0E0, brzuch: 0xF6EFFF, pysk: 0xD9CBF1, cetki: 0x967BC6, plytki: [0xF6A6BC, 0xFFD98F] };
const REX: Zwierzak = Zwierzak { rodzaj: Rex, futro: 0xC8D46C, brzuch: 0xFFF7D0, pysk: 0xE0E89A, cetki: 0x8FA244, plytki: [0xF2845C, 0x7CC4B0] };
const DIPLODOK: Zwierzak =
    Zwierzak { rodzaj: Diplodok, futro: 0x8AB6EA, brzuch: 0xF4F9FF, pysk: 0xBBD7F6, cetki: 0x5F8BCB, plytki: [0x7C9BE0, 0xF7B7C6] };

impl Postac for Zwierzak {
    fn futro(&self) -> u32 {
        self.futro
    }
    fn ogon(&self, p: &mut Plotno, z: &Poza) {
        let bicz = self.rodzaj == Diplodok;
        let stoi: [P; 6] = if bicz { [(10., 4.), (-8., 14.), (-28., 18.), (-44., 9.), (-49., -9.), (-41., -25.)] } else { [(10., 6.), (-8., 13.), (-23., 15.), (-34., 10.), (-40., 0.), (-40., -11.)] };
        let siedzi: [P; 6] = [(10., 2.), (-8., 8.), (-25., 11.), (-37., 6.), (-43., -5.), (-42., -17.)];
        let spi: [P; 6] = [(10., 8.), (-6., 11.), (-17., 9.), (-23., 1.), (-24., -9.), (-19., -18.)];
        let mut o = miedzy(&miedzy(&stoi, &siedzi, z.siad.max(z.slupek)), &spi, z.sen);
        for (i, q) in o.iter_mut().enumerate() {
            let i = i as f32;
            let fala = (z.czas * 1.8 - i * 0.6).sin() * 0.7 + (z.czas * 8.0 - i * 0.7).sin() * z.radosc + (z.krok * TAU - i * 0.6).sin() * 0.8 * z.ruch;
            q.0 += fala * i * 0.7 * (1.0 - 0.8 * z.sen);
            q.1 += (4.0 * z.smutek - 4.0 * z.zlosc) * (i / 5.0) * i * 0.5 * (1.0 - z.siad * 0.7);
        }
        if self.rodzaj == Stegozaur {
            // Miękkie kolce na końcu ogona, po dwa z każdej strony.
            for i in [3, 4] {
                let (dx, dy) = kierunek(o[i], o[i + 1]);
                let kat = dy.atan2(dx).to_degrees();
                kolec(p, o[i + 1], kat + 38.0, 14.0, 0xFFF1D6);
                kolec(p, o[i + 1], kat + 142.0, 14.0, 0xFFF1D6);
            }
        }
        for (n, g) in if bicz { [(6, 7.0), (5, 10.0), (4, 14.0), (3, 19.0), (2, 25.0)] } else { [(6, 11.0), (5, 14.0), (4, 18.0), (3, 23.0), (2, 28.0)] } {
            p.linia(&o[..n], g, self.futro);
        }
        if self.rodzaj == Rex {
            for i in 1..5 {
                let (dx, dy) = kierunek(o[i], o[i + 1]);
                let g = 9.0 - i as f32 * 1.5;
                p.linia(&[(o[i].0 + dy * g, o[i].1 - dx * g), o[i]], 5.0, self.cetki);
            }
        }
    }
    fn za_cialem(&self, p: &mut Plotno, z: &Poza) {
        if self.rodzaj != Stegozaur {
            return;
        }
        // Dwa rzędy płytek na przemian; lekko falują, gdy idzie albo się cieszy.
        for (i, (q, kat, h)) in [
            ([(67., 168.), (69., 190.), (44., 184.), (81., 184.)], -80.0, 17.0),
            ([(67., 153.), (70., 171.), (54., 171.), (80., 164.)], -56.0, 24.0),
            ([(82., 143.), (80., 155.), (71., 162.), (84., 146.)], -34.0, 29.0),
            ([(99., 139.), (94., 143.), (90., 160.), (94., 132.)], -14.0, 27.0),
        ]
        .into_iter()
        .enumerate()
        {
            let w = (z.czas * 9.0 - i as f32 * 0.9).sin() * 4.0 * z.radosc + (z.krok * TAU * 2.0 - i as f32 * 0.7).sin() * 3.0 * z.ruch;
            plytka(p, w_pozie(z, q), kat + w - 10.0 * z.slupek, h, self.plytki[i % 2]);
        }
    }
    fn wzor_tulowia(&self, p: &mut Plotno, z: &Poza) {
        let (x, y) = w_pozie(z, [(124., 196.), (127., 186.), (118., 211.), (128., 178.)]);
        let (rx, ry) = w_pozie(z, [(40., 21.), (28., 33.), (44., 19.), (27., 36.)]);
        p.elipsa(x, y, rx, ry, self.brzuch);
        for (q, r) in [([(85., 157.), (80., 174.), (74., 175.), (92., 160.)], 6.0), ([(101., 149.), (92., 157.), (93., 167.), (99., 145.)], 4.4), ([(74., 172.), (76., 191.), (59., 188.), (88., 178.)], 4.4)] {
            let (x, y) = w_pozie(z, q);
            if self.rodzaj == Rex {
                p.linia(&[(x - 9.0, y - 10.0), (x + 5.0, y + 7.0)], 6.5, self.cetki);
            } else {
                p.elipsa(x, y, r, r, alfa(self.cetki, 0.7));
            }
        }
    }
    fn na_tulowiu(&self, p: &mut Plotno, z: &Poza) {
        if self.rodzaj == Diplodok {
            let (g, u) = (srodek_glowy(self, z), self.uklad_glowy(z));
            let a = w_pozie(z, [(122., 162.), (118., 158.), (122., 184.), (112., 148.)]);
            let b = (g.0 + u.dx - 3.0 + z.glowa.0, g.1 - u.lot + 12.0 + z.glowa.1);
            // Szyja lekko w łuk, z cieniem głowy.
            let s = lerp_p(a, b, 0.5);
            p.linia(&[a, (s.0 - 3.0, s.1), b], 35.0, ciemniej(self.futro, 0.05));
            p.elipsa(b.0 + 2.0, b.1 + 24.0, 17.0, 5.0, alfa(ciemniej(self.futro, 0.8), 0.12));
        }
    }
    fn uklad_glowy(&self, z: &Poza) -> Uklad {
        if self.rodzaj != Diplodok {
            return Uklad::default();
        }
        let u = 1.0 - z.sen;
        // Długa szyja kołysze się z opóźnieniem; ze smutku opada.
        Uklad { dx: (7.0 + (z.czas * 1.4).sin() * 2.0 + 3.0 * z.smutek) * u, lot: (23.0 - 10.0 * z.smutek - 3.0 * z.zlosc) * u - 5.0 * z.sen, obrot: 4.0 * z.smutek * u, sx: 0.8, sy: 0.8 }
    }
    fn przesun_pysk(&self, z: &Poza) -> P {
        let (g, u) = (srodek_glowy(self, z), self.uklad_glowy(z));
        // T-rex prostuje się sam, a punkt (8, 26) głowy diplodoka jedzie z szyją.
        let n = if self.rodzaj == Rex { srodek_glowy(self, &Poza { slupek: z.slupek.max(wyprost(z)), ..*z }) } else { g };
        let (s, c) = u.obrot.to_radians().sin_cos();
        (n.0 - g.0 + u.dx + (8.0 * c - 26.0 * s) * u.sx - 8.0, n.1 - g.1 - u.lot + (8.0 * s + 26.0 * c) * u.sy - 26.0)
    }
    fn uszy_tyl(&self, p: &mut Plotno, z: &Poza) {
        match self.rodzaj {
            Stegozaur => {
                for (i, (x, h)) in [(-20.0, 15.0), (-3.0, 21.0), (15.0, 19.0)].into_iter().enumerate() {
                    plytka(p, (x + 3.0 * z.tyl, -40.0), x * 0.9, h, self.plytki[i % 2]);
                }
            }
            // Zza kryzy wystają czubki rogów.
            Triceratops if z.tyl > 0.5 => {
                for s in [-1.0, 1.0] {
                    kolec(p, (s * 26.0, -50.0), s * 14.0, 25.0, 0xFFF1D6);
                }
            }
            Triceratops => self.kryza(p, z),
            Rex | Diplodok => {}
        }
    }
    fn wzor_glowy(&self, p: &mut Plotno, _z: &Poza) {
        let szczeka = if self.rodzaj == Rex { 6.0 } else { 0.0 };
        p.elipsa(8.0, 32.0, 31.0 + szczeka, 19.0 + szczeka * 0.5, self.pysk);
        if self.rodzaj == Rex {
            for (x, s) in [(-24.0, -1.0), (2.0, 0.0), (28.0, 1.0)] {
                pasek(p, [(x, -52.0), (x - s * 1.0, -38.0), (x - s * 4.0, -25.0)], 9.0, self.cetki);
            }
            for s in [-1.0, 1.0] {
                pasek(p, [(s * 58.0, -8.0), (s * 47.0, -5.0), (s * 38.0, -4.0)], 7.5, self.cetki);
            }
        } else {
            for (x, y, r) in [(-34., -20., 4.2), (-25., -29., 3.0), (-41., -9., 2.8), (45., -22., 3.8), (38., -31., 2.8)] {
                p.elipsa(x, y, r, r, alfa(self.cetki, 0.65));
            }
        }
    }
    fn pyszczek(&self, p: &mut Plotno, z: &Poza) {
        if self.rodzaj == Triceratops {
            // Dziobek i rożek na nosie.
            p.plama(&[(-3., 24.), (-1., 16.), (8., 12.5), (17., 16.), (19., 24.), (8., 27.)], jasniej(self.plytki[1], 0.35));
            kolec(p, (8.0, 13.0), 0.0, 15.0, 0xFFF1D6);
        }
        usmiech(p, 8.0, 22.5, z);
        if self.rodzaj == Rex {
            for x in [-2.0, 18.0] {
                p.plama(&[(x - 2.8, 25.0), (x + 2.8, 25.5), (x, 31.5)], 0xFFFFFF);
            }
        }
        for x in [2.0, 14.0] {
            p.elipsa(x, 17.5, 2.4, 1.9, ciemniej(self.futro, 0.55));
        }
    }
    fn uszy_przod(&self, p: &mut Plotno, z: &Poza) {
        if self.rodzaj == Triceratops && z.tyl < 0.5 {
            for (x, kat) in [(-17.0, -16.0), (33.0, 16.0)] {
                kolec(p, (x, -26.0), kat + (z.czas * 1.7).sin(), 29.0, 0xFFF1D6);
            }
        }
    }
    /// Rogi stoją przed pałąkiem.
    fn na_sluchawkach(&self, p: &mut Plotno, z: &Poza) {
        self.uszy_przod(p, z);
    }
    fn tyl_uklad_glowy(&self, z: &Poza) -> Uklad {
        let u = self.uklad_glowy(z);
        // Do kubełka schyla całą szyję.
        Uklad { dx: u.dx * 0.3, lot: u.lot * (1.0 - 0.6 * z.siega.0), ..u }
    }
    fn tyl_tulowia(&self, p: &mut Plotno, _z: &Poza) {
        if self.rodzaj == Rex {
            for s in [-1.0, 1.0] {
                for (i, y) in [146.0, 163.0, 180.0, 197.0].into_iter().enumerate() {
                    let dl = [27.0, 30.0, 32.0, 28.0][i];
                    pasek(p, [(110.0 + s * 48.0, y - 3.0), (110.0 + s * 32.0, y), (110.0 + s * (48.0 - dl), y + 3.0)], 8.5, self.cetki);
                }
            }
            return;
        }
        for (x, y, r) in [(80., 158., 5.5), (90., 146., 4.), (76., 178., 4.2), (140., 158., 5.5), (130., 146., 4.), (145., 178., 4.2), (134., 190., 5.), (88., 192., 5.)] {
            p.elipsa(x, y, r, r, alfa(self.cetki, 0.7));
        }
    }
    fn tyl_glowy(&self, p: &mut Plotno, _z: &Poza) {
        if self.rodzaj == Rex {
            for (i, y) in [-20.0, -3.0, 14.0].into_iter().enumerate() {
                for s in [-1.0, 1.0] {
                    pasek(p, [(s * 56.0, y - 6.0), (s * 40.0, y - 1.0), (s * [24.0, 20.0, 26.0][i], y)], 8.5, self.cetki);
                }
            }
            return pasek(p, [(0.0, -52.0), (0.0, -38.0), (0.0, -25.0)], 9.0, self.cetki);
        }
        for (x, y, r) in [(-34., -18., 4.2), (-24., -28., 3.0), (-41., -4., 2.8), (35., -18., 3.8), (27., -29., 2.8), (-30., 16., 3.4), (32., 12., 3.8)] {
            p.elipsa(x, y, r, r, alfa(self.cetki, 0.65));
        }
    }
    fn tyl_uszu(&self, p: &mut Plotno, z: &Poza) {
        match self.rodzaj {
            Stegozaur => {
                for (i, (y, h)) in [(-20.0, 24.0), (4.0, 25.0), (28.0, 26.0)].into_iter().enumerate() {
                    let s = [-1.0, 1.0][i % 2];
                    plytka(p, (s * 7.0, y), s * 9.0, h, self.plytki[i % 2]);
                }
            }
            Triceratops => {
                self.kryza(p, z);
                for x in [-34.0, -17.0, 0.0, 17.0, 34.0f32] {
                    p.linia(&[(x * 0.35, 18.0), (x * 0.8, -12.0), (x, -38.0 + x.abs() * 0.35)], 3.0, alfa(ciemniej(self.plytki[0], 0.4), 0.3));
                }
            }
            Rex | Diplodok => {}
        }
    }
    fn tyl_grzbiet(&self, p: &mut Plotno, z: &Poza) {
        if self.rodzaj == Diplodok {
            return self.szyja_z_tylu(p, z);
        }
        if self.rodzaj == Stegozaur {
            // Dwa rzędy płytek na przemian; niższe zachodzą na wyższe.
            for (i, (y, h)) in [(152.0, 29.0), (165.0, 29.0), (178.0, 26.0), (190.0, 22.0), (201.0, 18.0)].into_iter().enumerate() {
                let s = [1.0, -1.0][i % 2];
                // Na ubraniu wyglądałyby jak plamy; odstające od gołej skóry też.
                if super::owieczka::golo(z, y) && super::owieczka::golo(z, y - h) {
                    plytka(p, (110.0 + s * 10.0, y), s * 12.0, h, self.plytki[i % 2]);
                }
            }
        }
    }
    /// Tup, tup i wielki hop, aż ziemia się trzęsie, a potem siada i wybija rytm ogonem.
    fn ruch_tanca(&self, b: f32, z: &mut Poza) -> Option<Uklad> {
        let (bum, bok, takt) = (bum(b), na_boki(b), b.rem_euclid(8.0));
        let siedzi = gladko(3.6, 4.2, takt) * (1.0 - gladko(7.5, 8.0, takt));
        // Między uderzeniami `bum` = 0, a na nich 1, więc każde uderzenie może mieć własną siłę bez przeskoku.
        let hop = [7.0, 7.0, 30.0, 7.0][b.floor().rem_euclid(4.0) as usize] * (1.0 - siedzi);
        let ciezko = [0.0, 0.0, 0.0, bum][b.round().rem_euclid(4.0) as usize] * (1.0 - siedzi);
        (z.siad, z.radosc, z.pysk) = (siedzi, siedzi, ciezko);
        (z.ruch, z.krok) = (0.8 * (1.0 - siedzi), (b * 0.5).rem_euclid(1.0).max(0.001));
        z.glowa = (7.0 * (b * PI * 0.5).sin() * siedzi, 4.0 * bum + 5.0 * ciezko, lerp(5.0 * bok, 9.0 * (b * PI * 0.5).sin(), siedzi));
        // Ogon unosi się i spada na ziemię równo z uderzeniem.
        z.merda = lerp(8.0 * bok, 24.0 * (1.0 - bum) - 4.0, siedzi);
        Some(Uklad { lot: hop * (1.0 - bum), obrot: 3.0 * bok * (1.0 - siedzi), sx: 1.0 + 0.03 * bum + 0.06 * ciezko, sy: 1.0 - 0.04 * bum - 0.08 * ciezko, ..Default::default() })
    }
    fn efekty(&self, p: &mut Plotno, z: &Poza) {
        let k = z.odruch;
        if k <= 0.0 {
            return;
        }
        let (g, u) = (srodek_glowy(self, z), self.uklad_glowy(z));
        let (x, y) = (g.0 + u.dx + 12.0 * u.sx, g.1 - u.lot + 24.0 * u.sy);
        for i in 0..3 {
            let e = (k - 0.19 - i as f32 * 0.055) / 0.15;
            if (0.0..1.0).contains(&e) {
                let r = lerp(34.0, 66.0, e);
                let q = |a: f32| (x + a.cos() * r, y + a.sin() * r * 0.8);
                p.linia(&[q(-0.5), q(-0.17), q(0.17), q(0.5)], 5.0 * (e * PI).sin().max(0.1), self.plytki[1]);
            }
        }
        // Wykrzyknik: „to ja tak ryknąłem?!”.
        let s = gladko(0.4, 0.44, k) * (1.0 - gladko(0.6, 0.66, k));
        if s > 0.02 {
            p.grupa(|p| {
                p.przesun(g.0 + u.dx + 58.0, g.1 - u.lot - 44.0);
                p.obroc(14.0, 0.0, 0.0);
                p.skaluj(s, s, 0.0, 8.0);
                p.plama(&[(-5.5, -22.), (0., -26.), (5.5, -22.), (2.6, -2.), (0., 0.), (-2.6, -2.)], 0xFFB92E);
                p.elipsa(0.0, 7.0, 3.8, 3.8, 0xFFB92E);
            });
        }
    }

    fn sztuczka(&self) -> (&'static str, f32) {
        ("Wykluwa się z jajka", 3.9)
    }
    fn calosc(&self, p: &mut Plotno, z: &Poza) -> bool {
        let t = z.trik;
        if t <= 0.0 || t >= 1.0 {
            let pion = wyprost(z);
            if self.rodzaj != Rex || z.slupek + 0.001 >= pion {
                return false;
            }
            rysuj(p, self, &Poza { slupek: pion, lapki: lerp_p((0.3, 0.1), z.lapki, z.slupek / pion), ..*z });
            return true;
        }
        let w = gladko(0.0, 0.1, t) * (1.0 - gladko(0.9, 1.0, t));
        let trzask = gladko(0.6, 0.64, t);
        let schowany = gladko(0.04, 0.16, t) * (1.0 - trzask);
        let s = 1.0 - 0.28 * schowany - 0.15 * trzask * (1.0 - gladko(0.86, 0.97, t));
        // Trzy szarpnięcia, każde mocniejsze i z nowym pęknięciem.
        let szarpie = |a: f32| gladko(a, a + 0.02, t) * (1.0 - gladko(a + 0.03, a + 0.09, t));
        let kat = (t * 130.0).sin() * (4.0 * szarpie(0.31) + 6.0 * szarpie(0.41) + 9.0 * szarpie(0.51));
        let dol = gladko(0.0, 0.1, t) * (1.0 - gladko(0.86, 0.97, t));
        let odlot = gladko(0.6, 0.76, t);
        let czubek = gladko(0.13, 0.22, t) * (1.0 - gladko(0.65, 0.77, t));
        let lot = 24.0 * (1.0 - gladko(0.18, 0.26, t)) + 22.0 * trzask + 14.0 * odlot;
        p.obroc(kat, 110.0, ZIEMIA);
        if dol > 0.02 {
            p.grupa(|p| {
                p.skaluj(lerp(0.8, 1.0, dol), dol, 110.0, ZIEMIA);
                p.elipsa(110.0, 140.0, 73.0, 13.0, ciemniej(SKORUPA, 0.35));
            });
        }
        // W zamkniętym jajku nie ma czego rysować, a w otwartym siedzi na dnie skorupki.
        let zamkniete = (0.265..0.6).contains(&t);
        p.grupa(|p| {
            if zamkniete {
                return;
            }
            // Okienko w kształcie skorupki zwęża się, gdy ona rośnie, więc ogon i stopy spod niej nie wystają.
            let m = gladko(0.5, 1.0, dol);
            let q = |(x, y): P| (110.0 + x * lerp(2.6, 0.97, m), ZIEMIA + (y - ZIEMIA) * dol + 30.0 * (1.0 - m));
            let mut okno = vec![(-200., -200.), (420., -200.)];
            okno.extend([(200., 140.), (74., 140.), (66., 180.), (38., 204.), (0., 209.), (-38., 204.), (-66., 180.), (-74., 140.), (-200., 140.)].map(q));
            p.przytnij(&wielokat(&okno), |p| {
                p.przesun(7.0 * dol * w, -9.0 * dol * w);
                p.skaluj(s, s, 110.0, 208.0);
                let radosc = gladko(0.64, 0.68, t) * (1.0 - gladko(0.92, 1.0, t));
                rysuj(p, self, &Poza { trik: 0.0, siad: lerp(z.siad, 1.0, w), ruch: z.ruch * (1.0 - w), pysk: z.pysk.max(radosc), radosc: z.radosc.max(radosc), ..*z });
            });
        });
        if dol > 0.02 {
            p.grupa(|p| {
                p.skaluj(lerp(0.8, 1.0, dol), dol, 110.0, ZIEMIA);
                self.skorupka(p, false, t);
            });
        }
        if czubek > 0.02 {
            p.grupa(|p| {
                p.przesun(-62.0 * odlot, -lot);
                p.obroc(-34.0 * trzask - 60.0 * odlot, 110.0, 90.0);
                p.skaluj(czubek, czubek, 110.0, 100.0);
                self.skorupka(p, true, t);
            });
        }
        // Okruchy skorupki.
        let e = (t - 0.61) / 0.22;
        if (0.0..0.8).contains(&e) {
            for i in 0..8 {
                let a = PI + (i as f32 + 0.5) / 8.0 * PI;
                let (x, y) = (110.0 + a.cos() * (52.0 + 48.0 * e), 128.0 + a.sin() * 74.0 * (e * 1.3).min(1.0) + 60.0 * e * e);
                let r = 6.5 * (1.0 - e);
                p.wypelnij(&wielokat(&[(x - r, y - r * 0.4), (x + r * 0.5, y - r), (x + r, y + r * 0.7)]), [SKORUPA, self.plytki[0], self.plytki[1]][i % 3]);
            }
        }
        true
    }

    fn odruch(&self) -> (&'static str, f32) {
        ("Straszy sam siebie", 3.0)
    }
    fn ruch_odruchu(&self, k: f32, z: &mut Poza) -> Uklad {
        // Wielki wdech, malutki ryk, a potem podskok ze strachu i kucanie.
        let wdech = gladko(0.02, 0.14, k) * (1.0 - gladko(0.16, 0.2, k));
        let ryk = gladko(0.16, 0.2, k) * (1.0 - gladko(0.35, 0.4, k));
        let strach = gladko(0.4, 0.45, k) * (1.0 - gladko(0.78, 0.9, k));
        let kuca = gladko(0.5, 0.56, k) * (1.0 - gladko(0.76, 0.86, k));
        let skok = (((k - 0.41) / 0.13).clamp(0.0, 1.0) * PI).sin();
        z.zlosc = 0.9 * gladko(0.05, 0.12, k) * (1.0 - gladko(0.35, 0.39, k));
        z.pysk = ryk.max(0.5 * skok);
        z.sen = 0.47 * kuca;
        z.smutek = 0.56 * strach;
        // Rozgląda się, kto tak ryknął.
        z.patrz = ((k * 26.0).sin() * kuca, -0.3 * strach);
        z.radosc = gladko(0.88, 0.93, k);
        Uklad {
            dx: -13.0 * strach,
            lot: 26.0 * skok,
            obrot: 5.0 * ryk - 7.0 * wdech + (k * 170.0).sin() * 1.3 * kuca,
            sx: 1.0 + 0.04 * wdech - 0.05 * skok + 0.03 * kuca,
            sy: 1.0 + 0.04 * wdech + 0.05 * skok - 0.04 * kuca,
        }
    }

    fn domek(&self) -> &'static str {
        "wielkie jajo"
    }
    fn w_domku(&self) -> P {
        (-6.0, -8.0)
    }
    fn domek_tyl(&self, p: &mut Plotno, _czas: f32) {
        p.plama(&[(38., 210.), (34., 150.), (52., 94.), (110., 70.), (168., 94.), (186., 150.), (182., 210.)], pion(76.0, 0x9A7468, 208.0, 0xD9AF8C));
        // Posłanie z siana.
        p.elipsa(110.0, 205.0, 68.0, 11.0, 0xE3B65C);
        for i in 0..13 {
            let x = 50.0 + i as f32 * 10.0;
            let d = (i as f32 * 2.7).sin() * 9.0;
            p.linia(&[(x - d, 207.0), (x + d * 0.4, 196.0 + (i % 3) as f32 * 2.0)], 3.4, [0xF6D583, 0xD9A548][i % 2]);
        }
    }
    fn domek_przod(&self, p: &mut Plotno, czas: f32) {
        let jajo = plama(&[(110., 18.), (150., 32.), (182., 76.), (201., 130.), (196., 180.), (164., 209.), (110., 215.), (56., 209.), (24., 180.), (19., 130.), (38., 76.), (70., 32.)]);
        let otwor = wielokat(&[(48., 209.), (41., 190.), (51., 174.), (38., 154.), (52., 138.), (46., 117.), (65., 112.), (70., 92.), (89., 98.), (103., 78.), (118., 94.), (135., 80.), (147., 100.), (164., 99.), (165., 119.), (181., 130.), (171., 147.), (184., 163.), (172., 177.), (180., 193.), (172., 209.)]);
        p.z_otworem(&jajo, &otwor, promien((84.0, 62.0), 170.0, jasniej(SKORUPA, 0.6), ciemniej(SKORUPA, 0.14)));
        p.obrysuj(&otwor, 5.0, ciemniej(SKORUPA, 0.24));
        // Plamki w barwach lokatora, tylko na skorupce.
        for (i, (x, y, r)) in [(82., 56., 12.), (122., 44., 8.), (148., 62., 11.), (31., 126., 8.), (34., 168., 6.), (190., 142., 7.), (52., 88., 7.), (178., 96., 7.), (102., 32., 5.), (191., 176., 5.)].into_iter().enumerate() {
            p.elipsa(x, y, r, r * 0.92, self.plytki[i % 2]);
        }
        for l in [[(103., 78.), (99., 66.), (105., 57.)], [(164., 99.), (170., 88.), (166., 80.)], [(46., 117.), (36., 108.), (38., 98.)]] {
            p.linia(&l, 2.6, ciemniej(SKORUPA, 0.32));
        }
        // Gniazdo z gałązek i paprocie po bokach.
        for i in 0..12 {
            let x = 26.0 + i as f32 * 15.2;
            let d = (i as f32 * 1.9).sin() * 5.0;
            p.linia(&[(x - 12.0, 211.0 + d * 0.4), (x + 14.0, 211.0 - d * 0.5)], 6.0, [0xB98A5C, 0x9A6E48, 0xCDA070][i % 3]);
        }
        for (x, s) in [(22.0, -1.0), (198.0, 1.0)] {
            for (i, (kat, dl)) in [(-34.0, 30.0), (30.0, 32.0), (-6.0, 44.0)].into_iter().enumerate() {
                let w = (czas * 1.5 + i as f32 + s).sin() * 2.5;
                lisc(p, (x, 213.0), kat * s + w, dl, [0x57A46A, 0x6FBF74, 0x86CF82][i]);
            }
        }
        // Ważka krąży nad skorupką.
        let (a, b) = ((czas * 0.7).cos(), (czas * 1.4).sin());
        p.grupa(|p| {
            p.przesun(166.0 + 13.0 * a, 34.0 + 6.0 * b);
            p.obroc(12.0 * b, 0.0, 0.0);
            let m = 1.0 + 0.35 * (czas * 30.0).sin();
            for (x, kat) in [(-3.0, -28.0), (3.0, 24.0)] {
                p.grupa(|p| {
                    p.przesun(x, -1.0);
                    p.obroc(kat, 0.0, 0.0);
                    p.elipsa(0.0, -8.0 * m, 3.4, 8.5 * m, 0xCDEFFA);
                });
            }
            p.linia(&[(-15., 1.), (4., 0.)], 3.4, 0x3E9BB5);
            p.elipsa(7.0, 0.0, 4.2, 3.8, 0x2F7F9B);
        });
    }
}

impl Zwierzak {
    /// Szyja diplodoka od tyłu wyrasta z barków tym samym kolorem co plecy, więc nie widać, gdzie się zaczyna.
    fn szyja_z_tylu(&self, p: &mut Plotno, z: &Poza) {
        let obr = |(x, y): P, kat: f32| {
            let (s, c) = kat.to_radians().sin_cos();
            (x * c - y * s, x * s + y * c)
        };
        // Podstawa głowy w układzie pleców: te same obroty co w `tyl::rysuj`.
        let (g, u, s) = (crate::tyl::srodek_glowy(self, z), self.tyl_uklad_glowy(z), z.siega.0);
        let v = obr((u.dx, -26.0 - u.lot), 27.0 * s + z.glowa.2);
        let v = obr((g.0 + z.glowa.0 + v.0 - 110.0, g.1 + z.glowa.1 + 40.0 + v.1 - 205.0), -8.0 * s);
        let (c, h) = ((110.0, 131.0), (110.0 + v.0, 205.0 + v.1));
        let (dx, dy) = kierunek(c, h);
        let q = |t: f32, r: f32| {
            let (x, y) = lerp_p(c, h, t);
            // U nasady szerokość leży w poziomie, wyżej w poprzek szyi.
            let n = lerp_p((1.0, 0.0), (-dy, dx), (t * 2.0).min(1.0));
            (x + n.0 * r, y + n.1 * r)
        };
        // W ubraniu wychodzi z kołnierza, bez poszerzenia na barki.
        let dol: &[P] = if z.stroj.kurtka { &[(17.0, 131.0), (-17.0, 131.0)] } else { &[(26.5, 131.0), (32.5, 143.0), (22.0, 152.0), (0.0, 155.0), (-22.0, 152.0), (-32.5, 143.0), (-26.5, 131.0)] };
        let mut os: Vec<P> = [(0.28, -19.5), (0.55, -16.5), (1.0, -15.0), (1.0, 15.0), (0.55, 16.5), (0.28, 19.5)].map(|(t, r)| q(t, r)).to_vec();
        os.extend(dol.iter().map(|&(x, y)| (110.0 + x, y)));
        p.plama(&os, pion(124.0, jasniej(self.futro, 0.05), 210.0, ciemniej(self.futro, 0.16)));
        for (t, r, w) in [(0.05, -0.75, 4.0), (0.12, 0.7, 4.0)] {
            let (x, y) = q(t, r * lerp(27.0, 16.0, (t * 2.0).min(1.0)));
            p.elipsa(x, y, w, w, alfa(self.cetki, 0.7));
        }
    }
    /// Kryza rozkłada się z radości i ze złości, a ze smutku opada.
    fn kryza(&self, p: &mut Plotno, z: &Poza) {
        let k = 1.0 + 0.05 * z.radosc.max(z.zlosc) - 0.1 * z.smutek + 0.012 * (z.czas * 2.2).sin();
        p.grupa(|p| {
            p.skaluj(k, k, 0.0, 16.0);
            for i in 0..9 {
                let a = PI + (i as f32 / 8.0) * PI * 1.16 - 0.08 * PI;
                p.elipsa(1.0 + a.cos() * 63.0, -6.0 + a.sin() * 57.0, 8.0, 8.0, self.plytki[1]);
            }
            let kryza = plama(&[(-52., 26.), (-65., 2.), (-61., -32.), (-36., -56.), (1., -64.), (38., -56.), (63., -32.), (67., 2.), (54., 26.), (1., 34.)]);
            p.wypelnij(&kryza, promien((0.0, 0.0), 68.0, ciemniej(self.plytki[0], 0.12), jasniej(self.plytki[0], 0.12)));
            for (x, y) in [(-54., -8.), (-47., -34.), (-24., -52.), (26., -52.), (49., -34.), (56., -8.)] {
                p.elipsa(x, y, 4.6, 4.6, jasniej(self.plytki[0], 0.5));
            }
        });
    }
    /// Połówka jajka do sztuczki; pęknięcia przybywają z postępem `t`.
    fn skorupka(&self, p: &mut Plotno, gora: bool, t: f32) {
        let mut krawedz: Vec<P> = (0..=12).map(|i| (20.0 + i as f32 * 15.0, 138.0 + if i % 2 == 0 { 8.0 } else { -8.0 })).collect();
        krawedz.extend(if gora { [(200., 20.), (20., 20.)] } else { [(200., 220.), (20., 220.)] });
        let jajo = plama(&[(110., 34.), (145., 50.), (172., 90.), (184., 136.), (176., 180.), (148., 205.), (110., 211.), (72., 205.), (44., 180.), (36., 136.), (48., 90.), (75., 50.)]);
        p.przytnij(&wielokat(&krawedz), |p| {
            p.wypelnij(&jajo, promien((88.0, 88.0), 140.0, jasniej(SKORUPA, 0.6), ciemniej(SKORUPA, 0.14)));
            for (i, (x, y, r)) in [(84., 78., 11.), (132., 66., 8.), (152., 108., 12.), (64., 118., 8.), (108., 104., 7.), (62., 172., 11.), (104., 182., 8.), (146., 172., 12.), (166., 150., 5.), (90., 158., 6.)].into_iter().enumerate() {
                p.elipsa(x, y, r, r * 0.92, self.plytki[i % 2]);
            }
            for (od, l) in [(0.32, [(66., 130.), (74., 112.), (66., 98.), (76., 86.)]), (0.42, [(140., 134.), (132., 116.), (142., 102.), (134., 88.)]), (0.52, [(104., 132.), (110., 112.), (100., 94.), (108., 74.)])] {
                if t > od {
                    p.linia(&l, 3.0, ciemniej(SKORUPA, 0.5));
                }
            }
        });
    }
}

/// T-rex stoi na tylnych łapach; do snu kładzie się jak reszta.
fn wyprost(z: &Poza) -> f32 {
    0.6 * (1.0 - z.sen)
}

/// Miękka, zaokrąglona płytka; (x, y) = środek podstawy, kąt 0 = w górę.
fn plytka(p: &mut Plotno, (x, y): P, kat: f32, h: f32, farba: u32) {
    p.grupa(|p| {
        p.przesun(x, y);
        p.obroc(kat, 0.0, 0.0);
        let w = h * 0.52;
        p.plama(&[(-w * 0.6, 6.0), (-w, -h * 0.42), (-w * 0.45, -h * 0.86), (0.0, -h), (w * 0.45, -h * 0.86), (w, -h * 0.42), (w * 0.6, 6.0)], pion(-h, jasniej(farba, 0.22), 5.0, ciemniej(farba, 0.1)));
        p.linia(&[(0.0, -h * 0.66), (0.0, -h * 0.2)], 2.6, alfa(ciemniej(farba, 0.4), 0.35));
    });
}

/// Odmiany do wyboru w oknie; pierwsza jest domyślna.
pub const ODMIANY: &[super::Odmiana] = &[("Stegozaur", &STEGOZAUR), ("Triceratops", &TRICERATOPS), ("T-rex", &REX), ("Diplodok", &DIPLODOK)];

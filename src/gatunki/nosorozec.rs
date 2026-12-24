use super::{slon::paznokcie, zolw::{plynnie, szeroki_usmiech}};
use crate::{plotno::*, szkielet::*};
use std::f32::consts::TAU;

#[derive(PartialEq)]
enum Skora {
    Gladka,
    /// Fałdy jak płyty zbroi, z guzkami.
    Plyty,
    /// Kudłaty.
    Wlosy,
}

pub struct Zwierzak {
    futro: u32,
    lapki: u32,
    brzuch: u32,
    pysk: u32,
    /// Fałdy skóry, a u kudłatego pasma włosów.
    faldy: u32,
    /// Wysokość przedniego i tylnego rogu (0 = nie ma).
    rogi: (f32, f32),
    skora: Skora,
    /// Wąski pysk ze spiczastą górną wargą.
    warga: bool,
}
const SZARY: Zwierzak = Zwierzak {
    futro: 0xBDB5B2,
    lapki: 0xABA29F,
    brzuch: 0xDDD6D0,
    pysk: 0xCFC6C0,
    faldy: 0x8F8488,
    rogi: (34.0, 19.0),
    skora: Skora::Gladka,
    warga: false,
};
const CZARNY: Zwierzak = Zwierzak { futro: 0x7D7784, lapki: 0x6C6673, brzuch: 0xA39CA8, pysk: 0x9A93A0, faldy: 0x4C4654, rogi: (37.0, 24.0), warga: true, ..SZARY };
const INDYJSKI: Zwierzak = Zwierzak { futro: 0xA5A0AC, lapki: 0x938E9B, brzuch: 0xC9C2CA, pysk: 0xB6B0BA, faldy: 0x7C6673, rogi: (25.0, 0.0), skora: Skora::Plyty, ..SZARY };
const SUMATRZANSKI: Zwierzak = Zwierzak { futro: 0xB98670, lapki: 0xA3725E, brzuch: 0xDDB5A0, pysk: 0xCFA390, faldy: 0x85503F, rogi: (23.0, 11.0), skora: Skora::Wlosy, ..SZARY };

impl Zwierzak {
    /// Zaokrąglony róg o podstawie w (0,0), lekko zagięty w stronę, w którą patrzy zwierzak.
    fn rog(p: &mut Plotno, w: f32, h: f32) {
        let ksztalt = plama(&[(-w, 0.), (-w * 0.82, -h * 0.38), (-w * 0.46, -h * 0.78), (-w * 0.02, -h * 0.99), (w * 0.44, -h * 0.94), (w * 0.68, -h * 0.66), (w * 0.86, -h * 0.3), (w, 0.), (0., w * 0.4)]);
        p.wypelnij(&ksztalt, pion(-h, 0xFFF3DC, 2.0, 0xCDB496));
        p.przytnij(&ksztalt, |p| {
            p.linia(&[(-w, -h * 0.17), (0., -h * 0.08), (w, -h * 0.17)], 2.2, alfa(0x9C7F68, 0.55));
            p.linia(&[(-w, -h * 0.4), (0., -h * 0.31), (w, -h * 0.4)], 2.0, alfa(0x9C7F68, 0.4));
            p.linia(&[(-w * 0.45, -h * 0.34), (-w * 0.12, -h * 0.76)], 3.0, alfa(0xFFFFFF, 0.6));
        });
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
        let m = rytm(z.czas, 2.0, 11.0, z.radosc, 0.0) * lerp(6.0, 15.0, z.radosc) * (1.0 - z.sen * 0.9) + ((z.krok - 0.2) * TAU).sin() * 9.0 * z.ruch;
        p.obroc(m, 0.0, 0.0);
        let stoi = [(6., 3.), (-7., -1.), (-13., 9.), (-14., 21.)];
        let wesoly = [(6., 3.), (-8., -5.), (-15., -14.), (-15., -26.)];
        let lezy = if z.tyl > 0.5 { [(8., 3.), (-5., -4.), (-16., -5.), (-26., -2.)] } else { [(8., 5.), (-4., 4.), (-11., 8.), (-19., 12.)] };
        let os = miedzy(&miedzy(&miedzy(&stoi, &lezy, z.siad.max(z.slupek)), &wesoly, z.radosc * (1.0 - z.smutek)), &lezy, z.sen);
        p.linia(&os, 7.0, ciemniej(self.futro, 0.12));
        let n = kierunek(os[2], os[3]);
        p.przesun(os[3].0, os[3].1);
        p.obroc(n.1.atan2(n.0).to_degrees() - m * 0.6, 0.0, 0.0);
        p.plama(&[(-4., 0.), (3., -5.5), (11., -4.), (16., 1.), (10., 5.), (3., 5.)], ciemniej(self.faldy, 0.25));
    }
    fn wzor_tulowia(&self, p: &mut Plotno, z: &Poza) {
        let siad = z.siad.max(z.slupek);
        p.elipsa(lerp(132.0, 138.0, z.sen), lerp(lerp(202.0, 194.0, siad), 216.0, z.sen), 46.0, lerp(20.0, 36.0, siad * (1.0 - z.sen)), self.brzuch);
        let poza4 = |a: [P; 3], b, c, d| miedzy(&miedzy(&miedzy(&a, &b, z.siad), &c, z.sen), &d, z.slupek);
        // Fałdy za barkiem i przed zadem.
        let bark = poza4([(116., 132.), (108., 158.), (113., 196.)], [(108., 134.), (104., 160.), (112., 190.)], [(108., 156.), (106., 182.), (112., 212.)], [(112., 124.), (103., 143.), (82., 153.)]);
        let zad = poza4([(90., 134.), (95., 156.), (86., 196.)], [(84., 146.), (100., 168.), (104., 210.)], [(76., 154.), (84., 178.), (80., 212.)], [(80., 172.), (94., 177.), (98., 196.)]);
        match self.skora {
            Skora::Gladka => {
                for os in [bark, zad] {
                    p.linia(&os, 3.0, alfa(self.faldy, 0.75));
                }
            }
            Skora::Plyty => {
                // Zad dzieli się jeszcze w poprzek; każda płyta ma jasny brzeg nad ciemną fałdą.
                let udo = [(zad[1].0, zad[1].1 + 9.0), (zad[1].0 - 17.0, zad[1].1 + 15.0), (zad[1].0 - 42.0, zad[1].1 + 5.0)];
                for (os, dx, dy) in [(udo, 0.0, -3.6), (bark, 3.8, 0.0), (zad, -3.8, 0.0)] {
                    p.linia(&os.map(|q| (q.0 + dx, q.1 + dy)), 5.0, jasniej(self.futro, 0.24));
                    p.linia(&os, 4.2, self.faldy);
                }
                for (s, d) in [(zad[1], -1.0), (bark[1], 1.0)] {
                    for (dx, dy) in [(13., -13.), (23., -10.), (14., -4.), (25., -1.), (34., -6.)] {
                        p.elipsa(s.0 + dx * d, s.1 + dy, 2.5, 2.3, alfa(self.faldy, 0.6));
                    }
                }
            }
            Skora::Wlosy => {
                for i in 0..26 {
                    let f = i as f32;
                    let (x, y) = (lerp(62.0, 48.0, z.sen) + (f * 37.0) % 90.0, lerp(142.0, 164.0, z.sen) + (f * 23.0) % 50.0);
                    kudel(p, (x, y - 3.0), (x - 5.0, y + 12.0), 7.0, alfa(if i % 2 == 0 { self.faldy } else { jasniej(self.futro, 0.35) }, 0.5));
                }
            }
        }
    }
    fn za_cialem(&self, p: &mut Plotno, z: &Poza) {
        // Kurz spod łapek.
        let (grzebie, pedzi) = szarza(z.odruch);
        let sila = pedzi.max(grzebie * 0.6);
        for i in 0..7 {
            let u = (z.odruch * 6.0 + i as f32 / 7.0).fract();
            let r = 13.0 * sila * (u * 3.1).sin().max(0.0);
            if r > 1.0 {
                p.elipsa(82.0 - 62.0 * u, 206.0 - 20.0 * u * u - (i % 3) as f32 * 4.0, r, r * 0.85, if i % 2 == 0 { 0xE3CDAE } else { 0xD2B893 });
            }
        }
    }
    fn na_tulowiu(&self, p: &mut Plotno, z: &Poza) {
        if self.skora == Skora::Wlosy && !z.stroj.spodenki {
            // Kudły na grzbiecie i zadzie psują gładki obrys.
            let wiatr = (z.czas * 1.8).sin() * 1.2 - (z.krok * TAU * 2.0).sin() * 2.5 * z.ruch;
            for (i, (stoi, siedzi, spi)) in [((68., 174.), (72., 184.), (50., 186.)), ((69., 160.), (73., 172.), (53., 175.)), ((76., 149.), (79., 159.), (64., 166.)), ((88., 142.), (88., 148.), (78., 161.))].into_iter().enumerate() {
                let q = lerp_p(lerp_p(stoi, siedzi, z.siad), spi, z.sen);
                kudel(p, (q.0 + 5.0, q.1 - 3.0), (q.0 - 9.0 + wiatr, q.1 + 9.0 - i as f32 * 2.0), 12.0, if i % 2 == 0 { self.futro } else { miks(self.futro, self.faldy, 0.45) });
            }
        }
        p.przesun(0.0, podskok(z));
        paznokcie(p, z, true, ciemniej(self.brzuch, 0.12));
    }
    fn efekty(&self, p: &mut Plotno, z: &Poza) {
        paznokcie(p, z, false, jasniej(self.brzuch, 0.5));
    }
    fn uklad_glowy(&self, z: &Poza) -> Uklad {
        // Ujemny `trik` przychodzi z `calosc`: zamach przed kichnięciem i samo kichnięcie.
        let (wdech, psik) = kich(-z.trik);
        // W odruchu celuje rogiem do przodu.
        let (grzebie, pedzi) = szarza(z.odruch);
        let celuje = grzebie.max(pedzi);
        Uklad { dx: 5.0 * celuje, lot: 5.0 * wdech - 13.0 * psik - 15.0 * celuje, obrot: -8.0 * wdech + 10.0 * psik + 11.0 * celuje, ..Default::default() }
    }
    fn uszy_tyl(&self, p: &mut Plotno, z: &Poza) {
        if z.tyl > 0.5 {
            // Zza czubka głowy wystaje róg: po nim od razu widać, kto siedzi.
            p.grupa(|p| {
                p.przesun(4.0, -36.0);
                // Kudłatemu zasłania go czupryna, więc jest dłuższy.
                Self::rog(p, 13.0, 14.0 + 0.8 * self.rogi.0 + if self.skora == Skora::Wlosy { 17.0 } else { 0.0 });
            });
        }
        // Uszka kręcą się osobno jak małe radary.
        for (x, s) in [(-31.0, 1.0), (41.0, -1.0)] {
            let nasluch = ((z.czas * 0.8 + s).sin().max(0.0).powi(6)) * (z.czas * 9.0).sin() * 9.0 * (1.0 - z.sen);
            let maj = nasluch + (z.krok * TAU * 2.0 - 0.6).cos() * 6.0 * z.ruch + lerp(34.0, 14.0, z.sen) * z.smutek + 14.0 * z.sen - 16.0 * z.zlosc + (z.czas * 12.0).sin() * 5.0 * z.radosc;
            p.grupa(|p| {
                p.przesun(x, -33.0);
                p.skaluj(s, 1.0, 0.0, 0.0);
                p.obroc(-20.0 - maj, 0.0, 8.0);
                p.plama(&[(-9., 9.), (-12.5, -6.), (-6., -20.), (1., -25.), (8., -18.), (11., -5.), (9., 9.)], pion(-24.0, ciemniej(self.futro, 0.04), 6.0, ciemniej(self.futro, 0.18)));
                if z.tyl < 0.5 {
                    p.plama(&[(-4.5, 5.), (-7., -6.), (-2.5, -15.), (1., -18.), (4.5, -13.), (6., -4.), (4.5, 5.)], 0xE7A9A6);
                }
                if self.skora == Skora::Wlosy {
                    // Frędzle na brzegu ucha.
                    for (a, b, k) in [((4., -20.), (9., -32.), 0.2), ((-3., -20.), (-9., -33.), 0.5), ((-8., -13.), (-20., -9.), 0.2), ((-9., -5.), (-19., 5.), 0.5)] {
                        kudel(p, a, b, 10.0, miks(self.futro, self.faldy, k));
                    }
                }
            });
        }
    }
    fn wzor_glowy(&self, p: &mut Plotno, _z: &Poza) {
        // Fałdki pod oczami i na policzkach.
        for os in [[(-29., 13.), (-19., 26.), (-24., 42.)], [(45., 13.), (35., 26.), (40., 42.)]] {
            p.linia(&os, if self.skora == Skora::Plyty { 3.4 } else { 2.4 }, alfa(self.faldy, 0.4));
        }
    }
    fn miejsce_na_brwi(&self) -> bool {
        self.skora != Skora::Wlosy
    }
    fn pyszczek(&self, p: &mut Plotno, z: &Poza) {
        let w = if self.warga { 0.8 } else { 1.0 };
        let x = |dx: f32| 8.0 + dx * w;
        p.plama(&[(x(-19.), 13.), (8., 9.), (x(19.), 13.), (x(29.), 24.), (x(29.), 37.), (x(19.), 46.), (8., if self.warga { 50.5 } else { 48. }), (x(-19.), 46.), (x(-29.), 37.), (x(-29.), 24.)], pion(9.0, self.pysk, 49.0, jasniej(self.pysk, 0.35)));
        for s in [-1.0, 1.0] {
            p.grupa(|p| {
                p.obroc(s * 24.0, x(s * 19.0), 25.0);
                p.elipsa(x(s * 19.0), 25.0, 3.2, 4.4, ciemniej(self.pysk, 0.66));
            });
        }
        szeroki_usmiech(p, 8.0, 33.5, 13.0 * w, z);
        if self.warga && z.typ == Default::default() && z.pysk.max(z.radosc).max(z.smutek).max(z.zlosc) < 0.1 {
            p.plama(&[(2., 37.5), (8., 38.5), (14., 37.5), (11., 43.), (8., 45.5), (5., 43.)], jasniej(self.pysk, 0.3));
            p.linia(&[(3.0, 38.6), (6.0, 43.6), (8., 45.2), (10.0, 43.6), (13.0, 38.6)], 2.7, CIEMNY);
        }
        let (przedni, tylny) = self.rogi;
        if tylny > 0.0 {
            p.grupa(|p| {
                p.przesun(8.0, -19.0);
                Self::rog(p, 8.5, tylny);
            });
        }
        p.przesun(8.0, 20.0);
        p.elipsa(0.0, 1.0, 14.0, 6.0, alfa(ciemniej(self.pysk, 0.6), 0.3));
        Self::rog(p, 12.0, przedni);
    }
    fn uszy_przod(&self, p: &mut Plotno, z: &Poza) {
        if self.skora == Skora::Wlosy && !z.stroj.czapka {
            let maj = (z.czas * 1.8).sin() * 1.5 - (z.krok * TAU * 2.0).sin() * 3.0 * z.ruch;
            // Czupryna z przedziałkiem opada na boki, dwa kosmyki sterczą.
            for (a, b, w, k) in [
                ((0., -44.), (-6., -63.), 11.0, 0.9),
                ((6., -44.), (10., -66.), 12.0, 0.5),
                ((-6., -43.), (-45., -20.), 19.0, 0.9),
                ((12., -43.), (50., -20.), 19.0, 0.9),
                ((-3., -45.), (-35., -17.), 17.0, 0.6),
                ((9., -45.), (43., -17.), 17.0, 0.6),
                ((0., -47.), (-20., -19.), 15.0, 0.3),
                ((6., -47.), (29., -19.), 15.0, 0.3),
            ] {
                let maj = if b.1 < -50.0 { maj * 2.0 } else { maj };
                kudel(p, a, (b.0 + maj, b.1), w, miks(self.futro, self.faldy, k));
            }
        }
    }

    fn tyl_tulowia(&self, p: &mut Plotno, z: &Poza) {
        // Te same fałdy co z boku: nad łopatkami i nad zadem.
        let lopatki = [(60., 142.), (86., 152.), (110., 155.), (134., 152.), (160., 142.)];
        let zad = [(56., 186.), (84., 176.), (110., 172.), (136., 176.), (164., 186.)];
        match self.skora {
            Skora::Gladka => {
                for os in [lopatki, zad] {
                    p.linia(&os, 3.0, alfa(self.faldy, 0.75));
                }
            }
            Skora::Plyty => {
                for (os, dy) in [(lopatki, -3.8), (zad, 3.8)] {
                    p.linia(&os.map(|q| (q.0, q.1 + dy)), 5.0, jasniej(self.futro, 0.24));
                    p.linia(&os, 4.2, self.faldy);
                }
                p.linia(&[(110., 156.), (111., 164.), (110., 171.)], 4.2, self.faldy);
                for (x, y) in [(8., 140.), (20., 137.), (15., 146.), (28., 145.), (12., 184.), (24., 187.), (17., 194.), (31., 196.), (7., 196.), (22., 163.), (32., 165.)] {
                    for s in [-1.0, 1.0] {
                        p.elipsa(110.0 + s * x, y, 2.5, 2.3, alfa(self.faldy, 0.6));
                    }
                }
            }
            Skora::Wlosy => {
                for i in 0..34 {
                    let f = i as f32;
                    let (x, y) = (66.0 + (f * 37.0) % 90.0, 130.0 + (f * 23.0) % 72.0);
                    kudel(p, (x, y - 3.0), (x + (x - 110.0) * 0.08, y + 13.0), 7.5, alfa(if i % 2 == 0 { self.faldy } else { jasniej(self.futro, 0.35) }, 0.5));
                }
            }
        }
        // Mocny cień głowy na karku idzie za nią do kubełka i odcina ją od tułowia.
        let (x, y) = crate::tyl::srodek_glowy(z);
        p.obroc(-8.0 * z.schyla, 110.0, 205.0);
        p.elipsa(x - 3.0 * z.schyla, y + 14.0, 57.0, 45.0, alfa(ciemniej(self.futro, 0.6), 0.4));
    }
    fn tyl_grzbiet(&self, p: &mut Plotno, z: &Poza) {
        if self.skora == Skora::Wlosy && !z.stroj.kurtka && !z.stroj.spodenki {
            for s in [-1.0, 1.0] {
                for (i, (x, y)) in [(27., 134.), (34., 152.), (40., 170.), (41., 187.)].into_iter().enumerate() {
                    kudel(p, (110.0 + s * (x - 3.0), y - 5.0), (110.0 + s * (x + 9.0), y + 9.0), 12.0, if i % 2 == 0 { self.futro } else { miks(self.futro, self.faldy, 0.45) });
                }
            }
        }
    }
    fn tyl_glowy(&self, p: &mut Plotno, _z: &Poza) {
        if self.skora == Skora::Wlosy {
            for i in 0..22 {
                let f = i as f32;
                let (x, y) = (-46.0 + (f * 37.0) % 92.0, -18.0 + (f * 17.0) % 52.0);
                kudel(p, (x, y - 3.0), (x * 1.06, y + 13.0), 8.0, alfa(if i % 2 == 0 { self.faldy } else { jasniej(self.futro, 0.35) }, 0.5));
            }
            return;
        }
        for (y, d) in [(24., 24.), (34., 18.)] {
            p.linia(&[(-d, y), (0.0, y + 4.0), (d, y)], if self.skora == Skora::Plyty { 4.0 } else { 2.8 }, alfa(self.faldy, if self.skora == Skora::Plyty { 0.8 } else { 0.55 }));
        }
    }
    /// Rockman: trzepie głową na całego, a potem szarżuje w miejscu i co drugie uderzenie dźga rogiem powietrze.
    fn ruch_tanca(&self, b: f32, z: &mut Poza) -> Option<Uklad> {
        let (bum, bok, t) = (bum(b), na_boki(b), b.rem_euclid(8.0));
        let szarza = plynnie(3.6, 4.1, t) - plynnie(7.5, 8.0, t);
        let trzepie = 1.0 - szarza;
        // Dźgnięcie w uderzenia 4, 6 i 8, cofnięcie w nieparzyste.
        let dzga = (0.5 + 0.5 * bok) * szarza;
        (z.ruch, z.krok) = (1.1 * szarza, b.rem_euclid(1.0).max(0.001));
        (z.radosc, z.pysk) = (1.0, 0.5 * bum * trzepie);
        z.glowa = (4.0 * bum * trzepie + 7.0 * dzga, (17.0 * bum - 5.0) * trzepie + 5.0 * dzga, 15.0 * bum * trzepie + 9.0 * dzga);
        z.merda = 16.0 * bok;
        Some(Uklad { dx: 13.0 * bok * szarza, lot: 4.0 * (1.0 - bum) * szarza, obrot: 2.0 * bum * trzepie + 4.0 * dzga, sy: 1.0 - 0.05 * bum, ..Default::default() })
    }

    fn sztuczka(&self) -> (&'static str, f32) {
        ("Motylek na rogu", 4.0)
    }
    fn calosc(&self, p: &mut Plotno, z: &Poza) -> bool {
        let t = z.trik;
        if t <= 0.0 {
            return false;
        }
        // Motyl okrąża głowę, siada na rogu, a wtedy kręci w nosie: a-psik!
        let w = plynnie(0.0, 0.08, t) - plynnie(0.94, 1.0, t);
        let (wdech, psik) = kich(t);
        let mut z0 = Poza {
            trik: -t,
            ruch: z.ruch * (1.0 - w),
            sen: z.sen * (1.0 - w),
            radosc: if t > 0.82 && t < 0.97 { 1.0 } else { z.radosc },
            pysk: z.pysk.max(0.45 * wdech).max(psik),
            mrug: z.mrug.max(0.6 * wdech).max(plynnie(0.68, 0.7, t) - plynnie(0.77, 0.8, t)),
            ..*z
        };
        let g = srodek_glowy(self, &z0);
        let rog = (g.0 + 13.0, g.1 + 17.0 - self.rogi.0 - 5.0 * wdech);
        let okrazenie = |t: f32| {
            let a = t * 15.0 - 1.2;
            (g.0 + 4.0 + a.cos() * 68.0, g.1 - 50.0 + a.sin() * 24.0)
        };
        let q = if t < 0.7 {
            lerp_p(okrazenie(t.min(0.4)), rog, plynnie(0.27, 0.41, t))
        } else {
            // Zdmuchnięty odlatuje w górę, kręcąc kółka.
            let u = (t - 0.7) / 0.26;
            (rog.0 + 60.0 * plynnie(0.0, 0.8, u) + (u * 13.0).sin() * 9.0 * u, rog.1 - 44.0 * u + (u * 13.0).cos() * 9.0 * u)
        };
        let siedzi = plynnie(0.38, 0.42, t) - plynnie(0.69, 0.71, t);
        let ku = (((q.0 - g.0 - 8.0) / 50.0).clamp(-1.0, 1.0), ((q.1 - g.1) / 40.0).clamp(-1.0, 1.0));
        z0.patrz = lerp_p(z.patrz, ku, w);
        p.grupa(|p| {
            p.skaluj(1.0 + 0.05 * psik - 0.02 * wdech, 1.0 - 0.07 * psik + 0.03 * wdech, OS, ZIEMIA);
            rysuj(p, self, &z0);
        });
        if psik > 0.05 {
            for (dx, dy) in [(26., -8.), (31., 3.), (28., 14.)] {
                let a = (g.0 + 14.0 + dx * (0.7 + 0.5 * psik), g.1 + 42.0 + dy * (0.6 + 0.6 * psik));
                p.linia(&[a, (a.0 + 15.0 * psik, a.1 + dy * 0.45)], 5.0 * psik, 0xDDF1FA);
            }
        }
        let s = plynnie(0.02, 0.1, t) - plynnie(0.9, 0.97, t);
        if s > 0.02 {
            p.przesun(q.0, q.1);
            p.obroc(if t < 0.7 { 10.0 * (1.0 - siedzi) } else { (t - 0.7) * 700.0 }, 0.0, 0.0);
            p.skaluj(s * 1.25, s * 1.25, 0.0, 0.0);
            // Siedząc, składa skrzydełka powoli.
            motyl(p, if siedzi > 0.5 { (t * 38.0).sin() } else { (t * 170.0).sin() });
        }
        true
    }

    fn odruch(&self) -> (&'static str, f32) {
        ("Szarżuje w miejscu", 2.8)
    }
    fn ruch_odruchu(&self, k: f32, z: &mut Poza) -> Uklad {
        // Grzebie łapką, pędzi w miejscu, hamuje i jest z siebie bardzo dumny.
        let (grzebie, pedzi) = szarza(k);
        let hamuje = plynnie(0.76, 0.8, k) - plynnie(0.82, 0.94, k);
        z.zlosc = grzebie.max(pedzi) * 0.9;
        z.ruch = (0.55 * grzebie).max(1.6 * pedzi);
        z.krok = if k < 0.36 { 1.0 + 0.2 * (k * 62.0).sin() } else { 1.0 + (k - 0.36) * 13.0 };
        z.radosc = if k > 0.84 { 1.0 } else { 0.0 };
        z.patrz = (0.8 * grzebie.max(pedzi), 0.0);
        Uklad {
            dx: -9.0 * grzebie + 12.0 * pedzi + 8.0 * hamuje,
            lot: (k * 82.0).sin().abs() * 5.0 * pedzi,
            obrot: -2.0 * grzebie + 4.0 * pedzi - 6.0 * hamuje,
            sx: 1.0 - 0.06 * hamuje,
            sy: 1.0 + 0.04 * hamuje - 0.05 * grzebie,
        }
    }

    fn domek(&self) -> &'static str {
        "błotko pod akacją"
    }
    fn w_domku(&self) -> P {
        (-15.0, -7.0)
    }
    fn domek_tyl(&self, p: &mut Plotno, czas: f32) {
        let maj = |x: f32| (czas * 1.1 + x * 0.05).sin() * 1.6;
        // Zachodzące słońce, pagórek i akacja z płaską koroną.
        p.elipsa(66.0, 128.0, 50.0, 50.0, pion(78.0, 0xFFE08A, 178.0, 0xFF9E6B));
        p.elipsa(66.0, 128.0, 37.0, 37.0, alfa(0xFFF3C4, 0.45));
        p.plama(&[(15., 212.), (18., 174.), (52., 158.), (104., 154.), (160., 156.), (204., 172.), (214., 212.), (112., 220.)], pion(152.0, 0xF3CF78, 216.0, 0xD9A650));
        const PIEN: u32 = 0x9A6A4C;
        p.linia(&[(186., 206.), (180., 168.), (172., 128.), (158., 92.), (138., 62.)], 13.0, PIEN);
        p.linia(&[(174., 134.), (184., 98.), (194., 66.)], 10.0, PIEN);
        p.linia(&[(162., 100.), (134., 82.), (96., 64.)], 8.0, PIEN);
        p.linia(&[(183., 200.), (177., 166.), (169., 130.)], 3.0, alfa(jasniej(PIEN, 0.5), 0.6));
        for (x, y, r, h) in [(92., 56., 42., 13.), (186., 60., 38., 13.), (140., 44., 58., 17.)] {
            p.elipsa(x + maj(x), y + 5.0, r, h, 0x5C9A4E);
            p.elipsa(x - 1.0 + maj(x), y, r * 0.95, h * 0.85, 0x7DBB5B);
            p.elipsa(x - r * 0.12 + maj(x), y - 4.0, r * 0.62, h * 0.42, 0xA0D672);
        }
        // Bąkojad, najlepszy przyjaciel nosorożca, siedzi na koronie.
        p.grupa(|p| {
            p.przesun(168.0 + maj(140.0), 25.0 - (czas * 2.6).sin().max(0.0).powi(8) * 5.0);
            p.plama(&[(-15., 5.), (-6., -3.), (4., -5.), (8., 1.), (3., 7.), (-6., 7.)], 0x9B7A5E);
            p.elipsa(7.0, -5.0, 6.5, 6.0, 0xAE8C6C);
            p.plama(&[(12., -7.), (20., -4.), (12., -1.5)], 0xF0554A);
            p.elipsa(9.0, -6.0, 1.9, 1.9, CIEMNY);
            p.elipsa(1.0, 3.0, 5.0, 3.0, 0xF0DDB4);
        });
        // Wysoka trawa za plecami.
        for i in 0..13 {
            let f = i as f32;
            let (x, h) = (18.0 + f * 14.6, 24.0 + (f * 2.7).sin() * 9.0);
            p.plama(&[(x - 4.0, 190.), (x - 2.0 + maj(x) * 1.6, 190.0 - h), (x + 4.0, 190.)], if i % 2 == 0 { 0xE2B655 } else { 0xC99B45 });
        }
        p.elipsa(108.0, 206.0, 84.0, 14.0, 0x8A5B45);
        p.elipsa(106.0, 204.0, 74.0, 10.0, 0xA1705A);
    }
    fn domek_przod(&self, p: &mut Plotno, czas: f32) {
        // Bliższy brzeg błotka: zasłania tylko stopy.
        p.plama(&[(24., 208.), (52., 206.), (82., 209.), (112., 207.), (146., 209.), (174., 206.), (193., 208.), (186., 219.), (150., 225.), (108., 227.), (64., 225.), (32., 219.)], pion(205.0, 0xA06F57, 227.0, 0x79503F));
        p.linia(&[(44., 211.), (72., 213.), (98., 212.)], 3.0, alfa(0xFFE9D2, 0.4));
        p.linia(&[(136., 214.), (158., 212.)], 3.0, alfa(0xFFE9D2, 0.4));
        // Bąble błota rosną i pękają.
        for (i, (x, y)) in [(60., 219.), (124., 219.), (166., 217.)].into_iter().enumerate() {
            let u = (czas * 0.45 + i as f32 * 0.37).fract();
            let r = 5.5 * plynnie(0.0, 0.7, u) * (1.0 - plynnie(0.94, 1.0, u));
            if r > 0.5 {
                p.elipsa(x, y - r * 0.4, r, r * 0.9, 0xB9866C);
                p.elipsa(x - r * 0.3, y - r * 0.75, r * 0.3, r * 0.25, alfa(0xFFFFFF, 0.6));
            }
        }
        for (i, x) in [16., 25., 34., 188., 198., 208.].into_iter().enumerate() {
            let h = [17., 26., 15., 14., 25., 18.][i];
            let maj = (czas * 1.4 + x * 0.06).sin() * 2.4;
            p.plama(&[(x - 4.5, 222.), (x - 1.0 + maj, 222.0 - h), (x + 4.5, 222.)], if i % 2 == 0 { 0x8DBB57 } else { 0x6BA04C });
        }
    }
}

/// Kudeł szeroki przy skórze `a` i spiczasty w `b`.
fn kudel(p: &mut Plotno, a: P, b: P, w: f32, farba: impl Into<Farba>) {
    let (x, y) = kierunek(a, b);
    let bok = |t: f32, s: f32| {
        let q = lerp_p(a, b, t);
        (q.0 - y * w * s, q.1 + x * w * s)
    };
    p.plama(&[bok(-0.15, 0.0), bok(0.05, 0.42), bok(0.5, 0.36), b, bok(0.45, -0.36), bok(0.05, -0.42)], farba);
}

/// Odruch: grzebanie łapką i bieg w miejscu, oba 0..1.
fn szarza(k: f32) -> (f32, f32) {
    (plynnie(0.0, 0.1, k) - plynnie(0.33, 0.4, k), plynnie(0.34, 0.42, k) - plynnie(0.74, 0.8, k))
}

/// Wdech przed kichnięciem i samo kichnięcie, oba 0..1.
fn kich(t: f32) -> (f32, f32) {
    (plynnie(0.54, 0.67, t) - plynnie(0.68, 0.71, t), plynnie(0.68, 0.71, t) - plynnie(0.74, 0.84, t))
}

/// Motylek widziany z góry; `f` -1..1 składa i rozkłada skrzydła.
fn motyl(p: &mut Plotno, f: f32) {
    for s in [-1.0, 1.0] {
        p.grupa(|p| {
            p.skaluj(s * lerp(0.35, 1.0, (f + 1.0) / 2.0), 1.0, 0.0, 0.0);
            p.plama(&[(0., -1.), (5., -11.), (14., -13.), (16., -5.), (9., 1.)], 0xFF9F45);
            p.plama(&[(0., 0.), (9., 0.), (13., 6.), (8., 11.), (2., 6.)], 0xFF7F92);
            p.elipsa(10.5, -7.5, 2.8, 2.8, 0xFFE28A);
        });
    }
    p.linia(&[(0., -5.), (0., 7.)], 3.4, CIEMNY);
    for s in [-1.0, 1.0] {
        p.linia(&[(0., -6.), (s * 2.5, -10.), (s * 5.0, -12.)], 1.5, CIEMNY);
    }
}

/// Odmiany do wyboru w oknie; pierwsza jest domyślna.
pub const ODMIANY: &[super::Odmiana] = &[("Szary", &SZARY), ("Czarny", &CZARNY), ("Indyjski", &INDYJSKI), ("Sumatrzański", &SUMATRZANSKI)];

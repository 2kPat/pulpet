use super::pies::Cialo;
use crate::{plotno::*, szkielet::*, tyl::Je};
use std::f32::consts::{PI, TAU};

const KREM: u32 = 0xFFF3E6;
const ROZ: u32 = 0xF7A3AE;
const KOCYK: u32 = 0xF28C98;
const WIKLINA: u32 = 0xD9A066;

fn gladko(a: f32, b: f32, t: f32) -> f32 {
    let x = ((t - a) / (b - a)).clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

/// Umaszczenie: jeden rysunek, różne kolory i wzory.
pub struct Zwierzak {
    futro: u32,
    lapki: u32,
    /// Brzuszek i pyszczek.
    jasne: u32,
    pregi: Option<u32>,
    /// Lewe i prawe ucho, potem ich środek i wielkość.
    uszy: [u32; 2],
    w_uszach: u32,
    wielkosc_uszu: f32,
    ogon: u32,
    czubek_ogona: u32,
    grubosc_ogona: f32,
    nos: u32,
    wasy: u32,
    /// Ciemna twarz syjama.
    maska: Option<u32>,
    /// Rude i czarne łaty.
    laty: bool,
    /// Tęczówki; bez nich zostają ciemne oczy ze szkieletu.
    oczy: Option<[u32; 2]>,
    /// Zamknięte oczy i brwi, jasne na ciemnym futrze.
    kreska: u32,
}

const SZARY: Zwierzak = Zwierzak {
    futro: 0xB4B1BE,
    lapki: KREM,
    jasne: KREM,
    pregi: Some(0x7F7990),
    uszy: [0xB4B1BE; 2],
    w_uszach: ROZ,
    wielkosc_uszu: 1.0,
    ogon: 0xB4B1BE,
    czubek_ogona: KREM,
    grubosc_ogona: 14.0,
    nos: 0xE8707F,
    wasy: 0x76667B,
    maska: None,
    laty: false,
    oczy: None,
    kreska: CIEMNY,
};
const RUDY: Zwierzak = Zwierzak {
    futro: 0xF5AE66,
    pregi: Some(0xD67B34),
    uszy: [0xF5AE66; 2],
    ogon: 0xF5AE66,
    wasy: 0xA9603C,
    ..SZARY
};
const CZARNY: Zwierzak = Zwierzak {
    futro: 0x4A4152,
    lapki: 0x574D60,
    jasne: 0x7D7288,
    pregi: None,
    uszy: [0x4A4152; 2],
    w_uszach: 0x9A7488,
    ogon: 0x4A4152,
    czubek_ogona: 0x4A4152,
    nos: 0x3A2430,
    wasy: 0xB3A8BC,
    oczy: Some([0xF2C230; 2]),
    kreska: 0xF3E3C8,
    ..SZARY
};
const SYJAMSKI: Zwierzak = Zwierzak {
    futro: 0xF6E8D3,
    lapki: 0x6E4C42,
    jasne: 0xFFF6E8,
    pregi: None,
    uszy: [0x6E4C42; 2],
    w_uszach: 0xB98078,
    wielkosc_uszu: 1.1,
    ogon: 0x6E4C42,
    czubek_ogona: 0x6E4C42,
    grubosc_ogona: 11.5,
    nos: 0x3A2430,
    wasy: 0xC7A897,
    maska: Some(0x6E4C42),
    oczy: Some([0x4FA8F0; 2]),
    kreska: 0xFBE9CF,
    ..SZARY
};
const TRIKOLOR: Zwierzak = Zwierzak {
    futro: 0xFFF6EC,
    lapki: 0xFFF8F0,
    jasne: 0xFFFFFF,
    pregi: None,
    uszy: [RUDE, CZARNE],
    ogon: RUDE,
    czubek_ogona: CZARNE,
    laty: true,
    oczy: Some([0x9CC24A; 2]),
    ..SZARY
};
const BRYTYJSKI: Zwierzak = Zwierzak {
    futro: 0x93A3BC,
    lapki: 0x9DACC4,
    jasne: 0xB4C1D4,
    pregi: None,
    uszy: [0x93A3BC; 2],
    w_uszach: 0xD9A5B4,
    wielkosc_uszu: 0.76,
    ogon: 0x93A3BC,
    czubek_ogona: 0x93A3BC,
    grubosc_ogona: 19.0,
    nos: 0x5F6B88,
    wasy: 0x66718C,
    oczy: Some([0xF08A24; 2]),
    ..SZARY
};
const BIALY: Zwierzak = Zwierzak {
    futro: 0xFFF8F1,
    lapki: 0xFFFDFA,
    jasne: 0xFFFFFF,
    pregi: None,
    uszy: [0xFFF8F1; 2],
    ogon: 0xF6EEE8,
    czubek_ogona: 0xF6EEE8,
    wasy: 0xB9A9B0,
    oczy: Some([0x56B4F2, 0xEFAA2E]),
    ..SZARY
};
const RUDE: u32 = 0xF0A05A;
const CZARNE: u32 = 0x51475A;

/// Kolorowe tęczówki na oczach ze szkieletu; zamknięte oczy i brwi rysuje jeszcze raz podanym kolorem.
pub(super) fn oczy(p: &mut Plotno, oczy: [P; 2], z: &Poza, tecza: [u32; 2], kreska: u32, brwi: u32) {
    let sila = z.smutek.max(z.zlosc);
    let zly = z.zlosc > z.smutek;
    for (i, (x, y)) in oczy.into_iter().enumerate() {
        if z.stroj.ciemne_szkla() {
            // Zostają same brwi.
        } else if z.radosc > 0.5 {
            p.linia(&[(x - 9.0, y + 3.0), (x, y - 5.5), (x + 9.0, y + 3.0)], 4.2, kreska);
        } else if z.sen > 0.5 || z.mrug > 0.7 {
            let r = 9.0 - 5.0 * z.zakrywa;
            p.linia(&[(x - r, y), (x, y + 5.0), (x + r, y)], 4.0, kreska);
        } else {
            p.grupa(|p| {
                p.skaluj(1.0, 1.0 - z.mrug * 0.8, x, y + 4.0);
                p.elipsa(x, y + 0.6, 9.6, 11.8, pion(y - 10.0, ciemniej(tecza[i], 0.15), y + 10.0, jasniej(tecza[i], 0.4)));
                p.elipsa(x + z.patrz.0, y + z.patrz.1, 5.0, 7.4, CIEMNY);
                p.elipsa(x - 3.2 + z.patrz.0, y - 5.0 + z.patrz.1, 4.9, 5.5, 0xFFFFFF);
                p.elipsa(x + 4.2, y + 5.4, 2.5, 2.5, alfa(0xFFFFFF, 0.9));
            });
        }
        if sila >= 0.1 {
            let s = if i == 0 { 1.0 } else { -1.0 };
            let (k, y) = if zly { (5.0 * sila, y - 20.0 + 3.0 * sila) } else { (-4.5 * sila, y - 20.0) };
            p.linia(&[(x - 9.0 * s, y - k), (x + 8.0 * s, y + k)], 4.2, brwi);
        }
    }
}

/// Wygięty w łuk, na wyprostowanych łapkach blisko siebie, głowa niżej niż grzbiet.
const GRZBIET: Cialo = Cialo {
    tulow: [(60., 146.), (60., 106.), (80., 78.), (110., 80.), (142., 118.), (152., 156.), (134., 174.), (104., 158.), (74., 168.)],
    tyl: [((78., 160.), (84., 205.)), ((100., 162.), (105., 203.))],
    przod: [((122., 166.), (119., 205.)), ((140., 166.), (141., 203.))],
    ogon: (64., 132.),
    glowa: (156., 134.),
};
/// Przednie łapki daleko, pierś przy ziemi, pupa w górze.
const PRZECIAGA: Cialo = Cialo {
    tulow: [(56., 150.), (60., 124.), (80., 112.), (112., 132.), (144., 162.), (156., 186.), (140., 203.), (102., 192.), (66., 174.)],
    tyl: [((74., 160.), (72., 204.)), ((96., 166.), (97., 203.))],
    przod: [((126., 190.), (174., 206.)), ((146., 186.), (194., 203.))],
    ogon: (62., 134.),
    glowa: (152., 150.),
};
/// Ujemne `lapki` podaje `ruch_tanca`: jak mocno kot się przeciąga i jak mocno wygina grzbiet.
fn prezy(z: &Poza) -> P {
    ((-z.lapki.0).clamp(0.0, 1.0), (-z.lapki.1).clamp(0.0, 1.0))
}
/// Jak mocno kot jest wygięty: szybko w górę z przegięciem, powoli z powrotem.
fn grzbiet(k: f32) -> f32 {
    (gladko(0.05, 0.15, k) * 1.1 - gladko(0.15, 0.24, k) * 0.1) * (1.0 - gladko(0.8, 0.98, k))
}

impl Postac for Zwierzak {
    fn futro(&self) -> u32 {
        self.futro
    }
    fn lapki(&self) -> u32 {
        self.lapki
    }
    fn ogon(&self, p: &mut Plotno, z: &Poza) {
        let stoi: [P; 7] = [(8., 8.), (-12., 4.), (-27., -10.), (-32., -30.), (-27., -48.), (-13., -54.), (-6., -44.)];
        let spi: [P; 7] = [(10., 10.), (-6., 14.), (-20., 11.), (-29., 1.), (-28., -11.), (-18., -16.), (-11., -9.)];
        let opada: [P; 7] = [(8., 8.), (-10., 12.), (-24., 16.), (-35., 12.), (-40., 2.), (-35., -8.), (-26., -5.)];
        let mut o = miedzy(&miedzy(&stoi, &opada, z.smutek * (1.0 - z.siad * 0.5)), &spi, z.sen);
        for (i, q) in o.iter_mut().enumerate() {
            // Fala biegnie od nasady do czubka; w złości ogon bije na boki.
            let i = i as f32;
            let fala = (z.czas * 2.2 - i * 0.55).sin() * 1.1
                + (z.czas * 7.0 - i * 0.7).sin() * (z.radosc + z.zlosc * 0.9)
                + (z.krok * TAU - i * 0.6).sin() * 0.9 * z.ruch;
            q.0 += fala * i * (1.0 - 0.85 * z.sen);
        }
        let n = grzbiet(z.odruch);
        let (przeciaga, garb) = prezy(z);
        if przeciaga + garb > 0.02 {
            // Tę pozę rysuje `Cialo`, które samo nie macha ogonem.
            p.obroc(z.merda, 0.0, 0.0);
        }
        // Ze strachu ogon staje jak szczotka do butelek.
        o = miedzy(&o, &[(6., 8.), (-6., -8.), (-13., -26.), (-16., -46.), (-15., -66.), (-10., -84.), (-5., -96.)], n.max(garb));
        let g = self.grubosc_ogona + 5.0 * z.zlosc * (1.0 - n) + 9.0 * n;
        if n > 0.05 {
            for i in 0..18 {
                let t = 1.2 + i as f32 * 0.27;
                let a = lerp_p(o[t as usize], o[t as usize + 1], t.fract());
                let bok = if i % 2 == 0 { 1.0 } else { -1.0 };
                p.linia(&[a, (a.0 + bok * (g / 2.0 + 4.0) * n, a.1 - 9.0 * n)], 7.0, if t > 5.0 { self.czubek_ogona } else { self.ogon });
            }
        }
        p.linia(&o, g, self.ogon);
        for (i, pregi) in [2, 3, 4].into_iter().zip([self.pregi; 3]).filter_map(|(i, k)| Some((i, k?))) {
            let (a, b) = (lerp_p(o[i], o[i + 1], 0.18), lerp_p(o[i], o[i + 1], 0.42));
            let (dx, dy) = kierunek(a, b);
            let s = lerp_p(a, b, 0.5);
            let r = g / 2.0 - 2.4;
            p.linia(&[(s.0 - dy * r, s.1 + dx * r), (s.0 + dy * r, s.1 - dx * r)], 5.0, pregi);
        }
        p.linia(&[lerp_p(o[5], o[6], 0.2), o[6]], g, self.czubek_ogona);
    }
    fn wzor_tulowia(&self, p: &mut Plotno, z: &Poza) {
        p.elipsa(lerp(124.0, 138.0, z.slupek), lerp(lerp(198.0, 213.0, z.sen), 184.0, z.slupek), 44.0, lerp(20.0, 38.0, z.slupek), self.jasne);
        if self.laty {
            for (stoi, siedzi, spi, k) in [((100., 141.), (98., 150.), (94., 163.), RUDE), ((68., 160.), (74., 180.), (54., 181.), CZARNE)] {
                let (x, y) = lerp_p(lerp_p(stoi, siedzi, z.siad), spi, z.sen);
                p.elipsa(x, y, 21.0, 17.0, k);
            }
        }
        let Some(pregi) = self.pregi else { return };
        let paski: [[[P; 2]; 3]; 3] = [
            [[(60., 164.), (80., 167.)], [(62., 178.), (84., 176.)], [(46., 180.), (66., 184.)]],
            [[(72., 144.), (86., 158.)], [(66., 160.), (88., 163.)], [(58., 163.), (72., 176.)]],
            [[(92., 134.), (100., 154.)], [(78., 146.), (95., 154.)], [(80., 154.), (90., 172.)]],
        ];
        let luk = [[(56., 130.), (78., 136.)], [(58., 100.), (80., 112.)], [(80., 72.), (94., 96.)]];
        for ([stoi, siedzi, spi], luk) in paski.into_iter().zip(luk) {
            p.linia(&miedzy(&miedzy(&miedzy(&stoi, &siedzi, z.siad), &spi, z.sen), &luk, grzbiet(z.odruch).max(prezy(z).1)), 7.5, pregi);
        }
    }
    fn uszy_tyl(&self, p: &mut Plotno, z: &Poza) {
        // Co kilka sekund ucho samo strzyże.
        let strzyg = (z.czas * 0.9).sin().max(0.0).powi(24) * (z.czas * 26.0).sin() * 7.0 * (1.0 - z.sen);
        let kat = (z.czas * 1.7).sin() * 1.5 + (z.krok * TAU * 2.0).cos() * 3.0 * z.ruch - 4.0 * z.radosc
            + 34.0 * z.smutek.max(z.zlosc * 0.85) + 8.0 * z.sen;
        // Od tyłu lewe i prawe ucho zamieniają się miejscami.
        let tyl = z.tyl > 0.5;
        for (x, s, futro) in [(-29.0, -1.0, self.uszy[tyl as usize]), (33.0, 1.0, self.uszy[!tyl as usize])] {
            p.grupa(|p| {
                // Spod czapki uszy wychodzą na boki, lewe dalej, bo tam wisi pompon.
                let bok = if z.stroj.czapka { 9.0 - 3.0 * s } else { 0.0 };
                p.przesun(x + bok * s, -28.0 + bok * 0.4);
                p.skaluj(s, 1.0, 0.0, 0.0);
                p.obroc((kat + bok * 2.6).min(33.0) + if s > 0.0 { strzyg } else { 0.0 }, 0.0, 4.0);
                p.skaluj(self.wielkosc_uszu, self.wielkosc_uszu, 0.0, 6.0);
                p.plama(&[(-22., 8.), (-12., -16.), (4., -39.), (10., -42.), (14., -37.), (20., -12.), (22., 14.), (0., 20.)], pion(-42.0, ciemniej(futro, 0.12), 6.0, futro));
                if !tyl {
                    p.plama(&[(-10., 6.), (-3., -12.), (7., -29.), (10., -28.), (13., -10.), (14., 8.), (2., 14.)], pion(-28.0, self.w_uszach, 6.0, jasniej(self.w_uszach, 0.35)));
                }
            });
        }
    }
    fn wzor_glowy(&self, p: &mut Plotno, _z: &Poza) {
        if let Some(pregi) = self.pregi {
            for (a, b) in [((8., -50.), (8., -27.)), ((-9., -50.), (-5., -31.)), ((25., -50.), (21., -31.))] {
                p.linia(&[a, b], 7.0, pregi);
            }
            for (x, k) in [(-56.0, 1.0), (64.0, -1.0)] {
                p.linia(&[(x, -7.0), (x + 17.0 * k, -3.0)], 6.0, pregi);
                p.linia(&[(x, 7.0), (x + 14.0 * k, 9.0)], 6.0, pregi);
            }
        }
        if self.laty {
            p.plama(&[(-60., -50.), (2., -54.), (3., -36.), (-7., -16.), (-14., 6.), (-30., 14.), (-60., 6.)], RUDE);
            p.plama(&[(16., -54.), (60., -50.), (62., -8.), (46., -10.), (28., -16.), (18., -30.)], CZARNE);
        }
        if let Some(m) = self.maska {
            // Maska rozpływa się ku brzegom głowy.
            p.grupa(|p| {
                p.skaluj(1.35, 1.0, 8.0, 14.0);
                for r in [40.0, 38.0, 36.0] {
                    p.elipsa(8.0, 14.0, r, r, Farba::Promien { s: (8.0, 14.0), r, c0: kolor(m, 1.0), c1: kolor(m, 0.0) });
                }
            });
        }
        p.plama(&[(8., 6.), (20., 14.), (36., 24.), (36., 40.), (8., 50.), (-20., 40.), (-20., 24.), (-4., 14.)], self.maska.map_or(self.jasne, |m| jasniej(m, 0.22)));
    }
    fn pyszczek(&self, p: &mut Plotno, z: &Poza) {
        let d = (z.czas * 1.3).sin() * 1.2 - 3.0 * z.radosc + 5.0 * z.smutek;
        for (x, k) in [(-27.0, -1.0), (43.0, 1.0)] {
            for (y, dy) in [(19.0, -4.0), (26.5, 3.0)] {
                p.linia(&[(x, y), (x + 15.0 * k, y + dy * 0.4), (x + 25.0 * k, y + dy + d)], 1.9, self.wasy);
            }
        }
        if let Some(tecza) = self.oczy {
            // Brwi syjama wypadają już nad maską, na jasnym czole.
            let brwi = if self.maska.is_some() { CIEMNY } else { self.kreska };
            oczy(p, self.oczy(), z, tecza, self.kreska, brwi);
        }
        usmiech(p, 8.0, 20.5, z);
        p.plama(&[(1.5, 14.5), (8., 13.), (14.5, 14.5), (12., 19.), (8., 21.8), (4., 19.)], self.nos);
        p.elipsa(6.0, 15.6, 2.4, 1.2, alfa(0xFFFFFF, 0.7));
    }

    fn je_popcorn(&self) -> Je {
        Je::Lapka
    }
    fn tyl_tulowia(&self, p: &mut Plotno, _z: &Poza) {
        if self.laty {
            p.elipsa(134.0, 150.0, 25.0, 20.0, RUDE);
            p.elipsa(92.0, 178.0, 21.0, 18.0, CZARNE);
        }
        let Some(pregi) = self.pregi else { return };
        p.linia(&[(110., 112.), (110., 203.)], 8.0, pregi);
        for y in [142.0, 159.0, 176.0, 193.0] {
            for s in [-1.0, 1.0] {
                p.linia(&[(110.0 + s * 50.0, y - 4.0), (110.0 + s * 34.0, y), (110.0 + s * 20.0, y + 6.0)], 7.0, pregi);
            }
        }
    }
    fn tyl_glowy(&self, p: &mut Plotno, _z: &Poza) {
        if self.laty {
            p.plama(&[(60., -50.), (-2., -54.), (-3., -36.), (7., -16.), (12., 10.), (30., 20.), (60., 12.)], RUDE);
            p.plama(&[(-16., -54.), (-60., -50.), (-62., -6.), (-46., -8.), (-28., -14.), (-18., -30.)], CZARNE);
        }
        let Some(pregi) = self.pregi else { return };
        for (x, y) in [(-17.0, -22.0), (0.0, -12.0), (17.0, -22.0)] {
            p.linia(&[(x, -52.0), (x * 0.8, y)], 7.0, pregi);
        }
        for s in [-1.0, 1.0] {
            for y in [-4.0, 11.0] {
                p.linia(&[(s * 58.0, y - 3.0), (s * 37.0, y + 2.0)], 6.0, pregi);
            }
        }
    }
    /// Ugniata łapkami i kołysze się z zamkniętymi oczami, a potem na zmianę wygina koci grzbiet i przeciąga się z ziewnięciem.
    fn ruch_tanca(&self, b: f32, z: &mut Poza) -> Option<Uklad> {
        let (bum, bok, prezy_sie) = (bum(b), na_boki(b), druga_czesc(b));
        let ugniata = 1.0 - prezy_sie;
        let (grzbiet, przeciaga) = (bok.max(0.0).powf(0.7) * prezy_sie, (-bok).max(0.0).powf(0.7) * prezy_sie);
        z.lapki = (-przeciaga, -grzbiet);
        z.siad = ugniata;
        (z.ruch, z.krok) = (1.1 * ugniata, (b * 0.5).rem_euclid(1.0).max(0.001));
        (z.mrug, z.pysk) = (ugniata.max(przeciaga), przeciaga);
        z.glowa = (8.0 * bok * ugniata, 6.0 * bum * ugniata, 10.0 * bok * ugniata + 10.0 * grzbiet - 12.0 * przeciaga);
        z.merda = 16.0 * bok;
        Some(Uklad { dx: 8.0 * bok * ugniata, obrot: 6.0 * bok * ugniata, sx: 1.0 + 0.04 * bum * ugniata, sy: 1.0 - 0.06 * bum * ugniata, ..Default::default() })
    }

    fn odruch(&self) -> (&'static str, f32) {
        ("Robi koci grzbiet", 2.8)
    }
    fn ruch_odruchu(&self, k: f32, z: &mut Poza) -> Uklad {
        // Wyskakuje w górę ze strachu, potem skacze bokiem jak krab: dwa susy w tył i dwa z powrotem.
        let strach = ((k / 0.15).min(1.0) * PI).sin();
        let f = ((k - 0.34) / 0.11).clamp(0.0, 4.0);
        let sus = (f.fract() * PI).sin();
        let droga = f.floor() + gladko(0.0, 1.0, f.fract());
        let w = grzbiet(k);
        z.zlosc = if k < 0.8 { 1.0 } else { 0.0 };
        z.pysk = if (0.12..0.36).contains(&k) { 0.9 } else { 0.0 };
        z.patrz = (0.6, 0.0);
        Uklad {
            dx: -17.0 * droga.min(4.0 - droga) + (z.czas * 70.0).sin() * 1.1 * w * (1.0 - gladko(0.3, 0.36, k)),
            lot: 24.0 * strach + 13.0 * sus,
            sx: 1.0 - 0.05 * strach,
            sy: 1.0 + 0.07 * strach + 0.04 * sus,
            ..Default::default()
        }
    }
    fn sztuczka(&self) -> (&'static str, f32) {
        ("Ugniata kocyk", 3.2)
    }
    fn calosc(&self, p: &mut Plotno, z: &Poza) -> bool {
        if z.odruch > 0.05 {
            let w = grzbiet(z.odruch);
            let c = Cialo::szkielet(z).ku(&GRZBIET, w);
            // Kępki najeżonego futra wzdłuż grzbietu.
            for i in 0..9 {
                let t = 0.35 + i as f32 * 0.29;
                let (a, b) = (c.tulow[t as usize], c.tulow[t as usize + 1]);
                let (dx, dy) = kierunek(a, b);
                let q = lerp_p(a, b, t.fract());
                let ubranko = if t > 2.2 { z.stroj.kurtka } else { z.stroj.spodenki };
                if !ubranko {
                    let d = 13.0 * w - 5.0;
                    p.linia(&[(q.0 - dy * 6.0, q.1 + dx * 6.0), (q.0 + dy * d - dx * 4.0 * w, q.1 - dx * d - dy * 4.0 * w)], 7.5, self.futro);
                }
            }
            c.rysuj(p, self, z);
            return true;
        }
        let (przeciaga, garb) = prezy(z);
        if przeciaga + garb > 0.02 {
            Cialo::szkielet(z).ku(&PRZECIAGA, przeciaga).ku(&GRZBIET, garb).rysuj(p, self, z);
            return true;
        }
        if z.trik <= 0.0 || z.trik >= 1.0 {
            return false;
        }
        let w = gladko(0.0, 0.14, z.trik) * (1.0 - gladko(0.86, 1.0, z.trik));
        let krok = (z.trik * 6.0).fract();
        let nacisk = (krok * TAU).cos();
        // Kocyk rośnie spod łapek, pod każdą łapką robi się dołek.
        let koc = |p: &mut Plotno, f: &dyn Fn(&mut Plotno)| {
            p.grupa(|p| {
                p.skaluj(w.max(0.01), w.max(0.01), 118.0, 212.0);
                f(p);
            })
        };
        koc(p, &|p| p.elipsa(118.0, 203.0, 72.0, 12.0, ciemniej(KOCYK, 0.22)));
        p.grupa(|p| {
            p.przesun(0.0, -8.0 * w);
            p.obroc(nacisk * 1.8 * w, 110.0, 200.0);
            let poza = Poza {
                trik: 0.0,
                krok,
                ruch: lerp(z.ruch, 0.95, w),
                siad: lerp(z.siad, 1.0, w),
                radosc: z.radosc.max(w),
                pysk: 0.0,
                ..*z
            };
            rysuj(p, self, &poza);
        });
        koc(p, &|p| {
            let (l, r) = (3.0 * nacisk, -3.0 * nacisk);
            let kontur = plama(&[(46., 204.), (64., 199.), (94., 202.), (124., 203.5 + l), (138., 200.), (152., 203.5 + r), (176., 199.), (190., 204.), (186., 213.), (118., 216.), (50., 213.)]);
            p.wypelnij(&kontur, pion(198.0, jasniej(KOCYK, 0.18), 216.0, ciemniej(KOCYK, 0.1)));
            p.przytnij(&kontur, |p| {
                for i in 0..7 {
                    p.elipsa(58.0 + i as f32 * 20.0, 209.0 + (i % 2) as f32 * 2.0, 2.6, 2.2, alfa(0xFFFFFF, 0.8));
                }
            });
        });
        for (i, (x, y)) in [(50., 104.), (214., 96.), (62., 80.), (220., 76.)].into_iter().enumerate() {
            let t = (z.trik * 3.0 + i as f32 * 0.27).fract();
            let r = 8.5 * (t * std::f32::consts::PI).sin() * w;
            if r > 1.5 {
                serce(p, x + (t * 7.0).sin() * 4.0, y - 34.0 * t, r, [0xF25353, 0xFF8E97][i % 2]);
            }
        }
        true
    }

    fn domek(&self) -> &'static str {
        "wiklinowy koszyk"
    }
    fn w_domku(&self) -> P {
        (-6.0, -20.0)
    }
    fn domek_tyl(&self, p: &mut Plotno, _czas: f32) {
        // Oparcie koszyka z kocimi uszami.
        for (x, s) in [(62.0, 1.0), (158.0, -1.0)] {
            p.grupa(|p| {
                p.przesun(x, 82.0);
                p.skaluj(s, 1.0, 0.0, 0.0);
                p.plama(&[(-26., 26.), (-20., -14.), (-13., -36.), (-6., -36.), (12., -20.), (28., -4.), (10., 20.)], ciemniej(WIKLINA, 0.12));
                p.plama(&[(-13., 6.), (-12., -12.), (-9., -23.), (4., -12.), (14., -4.)], ROZ);
            });
        }
        let oparcie = plama(&[(26., 190.), (28., 140.), (46., 94.), (80., 66.), (110., 60.), (140., 66.), (174., 94.), (192., 140.), (194., 190.), (110., 206.)]);
        splot(p, &oparcie, 56.0);
        let wnetrze = plama(&[(44., 196.), (45., 146.), (60., 108.), (86., 86.), (110., 81.), (134., 86.), (160., 108.), (175., 146.), (176., 196.), (110., 206.)]);
        p.wypelnij(&wnetrze, pion(82.0, 0x6E4636, 200.0, 0x8F5F45));
        p.elipsa(110.0, 192.0, 64.0, 16.0, KOCYK);
        p.elipsa(110.0, 189.0, 58.0, 11.0, jasniej(KOCYK, 0.25));
    }
    fn domek_przod(&self, p: &mut Plotno, _czas: f32) {
        let przod = plama(&[(20., 186.), (48., 192.), (110., 196.), (172., 192.), (200., 186.), (196., 204.), (180., 214.), (110., 218.), (40., 214.), (24., 204.)]);
        splot(p, &przod, 184.0);
        p.linia(&[(22., 186.), (60., 192.5), (110., 195.), (160., 192.5), (198., 186.)], 8.0, jasniej(WIKLINA, 0.2));
        for i in 0..16 {
            let x = 28.0 + i as f32 * 11.0;
            let y = 194.6 - ((x - 110.0) / 88.0).powi(2) * 8.5;
            p.linia(&[(x - 2.0, y - 2.5), (x + 2.0, y + 2.5)], 2.0, alfa(ciemniej(WIKLINA, 0.6), 0.5));
        }
        // Kocyk przewieszony przez brzeg.
        let koc = plama(&[(44., 188.), (66., 190.), (86., 191.), (87., 202.), (82., 211.), (66., 209.), (50., 209.), (45., 200.)]);
        p.wypelnij(&koc, pion(188.0, jasniej(KOCYK, 0.2), 211.0, KOCYK));
        for (x, y) in [(54., 196.), (66., 199.), (78., 197.), (59., 205.), (73., 206.)] {
            p.elipsa(x, y, 2.3, 2.3, alfa(0xFFFFFF, 0.85));
        }
    }
}

/// Wiklina: ciemny kształt i jasne, mijankowe pasemka.
fn splot(p: &mut Plotno, ksztalt: &tiny_skia::Path, y0: f32) {
    p.wypelnij(ksztalt, ciemniej(WIKLINA, 0.35));
    p.przytnij(ksztalt, |p| {
        for w in 0..18 {
            for k in 0..10 {
                let (x, y) = (14.0 + k as f32 * 22.0 + (w % 2) as f32 * 11.0, y0 + w as f32 * 9.0);
                p.linia(&[(x - 7.5, y + 1.0), (x, y - 1.0), (x + 7.5, y + 1.0)], 6.6, [WIKLINA, jasniej(WIKLINA, 0.12)][w % 2]);
            }
        }
    });
}

/// Odmiany do wyboru w oknie; pierwsza jest domyślna.
pub const ODMIANY: &[super::Odmiana] = &[
    ("Szary pręgowany", &SZARY),
    ("Rudy pręgowany", &RUDY),
    ("Czarny", &CZARNY),
    ("Syjamski", &SYJAMSKI),
    ("Trikolor", &TRIKOLOR),
    ("Brytyjski niebieski", &BRYTYJSKI),
    ("Biały", &BIALY),
];

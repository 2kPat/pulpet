use crate::{plotno::*, ptak::{self, gorka, od}, szkielet::*, tyl::{kuperek, piorka}};
use std::f32::consts::{PI, TAU};

const KREM: u32 = 0xFFF3B8;
const WODA: u32 = 0x7CC8F5;

/// Otrzepywanie: siła i wychylenie -1..1.
fn trzesie(t: f32) -> (f32, f32) {
    (gorka(t, 0.12, 0.64), (t * 84.0).sin())
}
/// Kręcenie kuperkiem na koniec.
fn kreci(t: f32) -> f32 {
    gorka(t, 0.6, 0.97) * (t * 62.0).sin()
}

pub struct Kaczka {
    futro: u32,
    lapki: u32,
    skrzydla: u32,
    dziob: u32,
    brzuch: u32,
    kuper: u32,
    /// Zawinięte piórko kaczora nad kuprem.
    loczek: Option<u32>,
    /// Pióra na czubku: kąt, długość, kolor.
    czub: &'static [(f32, f32, u32)],
    glowa: fn(&mut Plotno),
    /// Wzór tułowia; liczba to wysokość, na której spod głowy wychodzi szyja.
    tulow: fn(&mut Plotno, f32),
    /// Pomarańczowe żagle mandarynki.
    zagle: bool,
    /// Wzór na plecach i z tyłu głowy.
    plecy: fn(&mut Plotno),
    kark: fn(&mut Plotno),
}
impl Postac for Kaczka {
    fn futro(&self) -> u32 {
        self.futro
    }
    fn lapki(&self) -> u32 {
        self.lapki
    }
    fn ptak(&self) -> bool {
        true
    }
    fn lata(&self) -> bool {
        true
    }
    fn skrzydla(&self) -> u32 {
        self.skrzydla
    }
    fn ogon(&self, p: &mut Plotno, z: &Poza) {
        if z.tyl > 0.5 {
            // Gdy nurkuje do kubełka, kuperek idzie do góry.
            return kuperek(p, z, 21.0 + 7.0 * z.siega.0, self.kuper, self.loczek);
        }
        if self.zagle {
            zagiel(p, z);
        }
        let m = rytm(z.czas, 2.6, 17.0, z.radosc, 0.0) * lerp(4.0, 15.0, z.radosc) * (1.0 - z.sen * 0.8);
        p.obroc(m - 30.0 * z.smutek - 10.0 * z.sen - 40.0 * z.leci + 34.0 * kreci(z.trik), 0.0, 0.0);
        // Kuperek: trzy piórka zadarte do góry.
        for (kat, d, c) in [(-24.0, 20.0, 0.16), (26.0, 19.0, 0.10), (0.0, 25.0, 0.03)] {
            p.grupa(|p| {
                p.obroc(kat, 4.0, 0.0);
                p.linia(&[(6., 0.), (-d * 0.55, -1.), (-d * 0.95, -9.), (-d, -18.)], 12.5, ciemniej(self.kuper, c));
            });
        }
        if let Some(k) = self.loczek {
            p.linia(&[(-6., -8.), (-19., -20.), (-24., -35.), (-14., -44.), (-6., -36.), (-13., -31.)], 5.0, k);
        }
    }
    fn wzor_tulowia(&self, p: &mut Plotno, z: &Poza) {
        p.elipsa(116.0, lerp(186.0, 196.0, z.sen), 31.0, 32.0, self.brzuch);
        (self.tulow)(p, lerp(lerp(150.0, 160.0, z.siad), 196.0, z.sen));
    }
    fn uszy_tyl(&self, p: &mut Plotno, z: &Poza) {
        // Zawinięty czubek dogania głowę.
        let m = (z.czas * 2.3).sin() * 4.0 - (13.0 * z.ruch).min(20.0) - 26.0 * z.smutek - 12.0 * z.sen - 18.0 * z.leci + 26.0 * trzesie(z.trik).0 * (z.trik * 84.0 - 1.2).sin();
        for (kat, h, c) in self.czub.iter().copied() {
            p.grupa(|p| {
                p.przesun(0.0, -41.0);
                p.obroc(kat + m, 0.0, 0.0);
                p.linia(&[(0., 5.), (-1., -h * 0.5), (3., -h * 0.9), (9., -h)], 7.5, c);
            });
        }
    }
    fn wzor_glowy(&self, p: &mut Plotno, _z: &Poza) {
        (self.glowa)(p);
    }
    fn pyszczek(&self, p: &mut Plotno, z: &Poza) {
        p.przesun(0.0, 4.0);
        ptak::dziob(p, 18.0, 13.0, self.dziob, z);
        for x in [3.5, 12.5] {
            p.elipsa(x, 14.5, 1.7, 1.3, alfa(ciemniej(self.dziob, 0.8), 0.6));
        }
    }

    fn tyl_tulowia(&self, p: &mut Plotno, _z: &Poza) {
        (self.plecy)(p);
    }
    fn tyl_glowy(&self, p: &mut Plotno, _z: &Poza) {
        (self.kark)(p);
    }
    /// Żagle mandarynki stoją po obu stronach grzbietu.
    fn tyl_grzbiet(&self, p: &mut Plotno, z: &Poza) {
        if !self.zagle {
            return;
        }
        for s in [-1.0, 1.0] {
            p.grupa(|p| {
                p.przesun(110.0 + s * 14.0, 200.0);
                p.skaluj(s * -0.8, 0.95, 0.0, 0.0);
                p.obroc(16.0, 0.0, 0.0);
                zagiel(p, z);
            });
        }
    }
    /// Kręci kuperkiem dwa razy szybciej niż muzyka, a potem wiosłuje skrzydłami i kołysze się jak łódka na fali.
    fn ruch_tanca(&self, b: f32, z: &mut Poza) -> Option<Uklad> {
        let (bum, plynie) = (bum(b), druga_czesc(b));
        let (kuper, fala) = ((b * TAU).cos(), (b * PI / 2.0).sin());
        z.slupek = 1.0;
        let wioslo = 0.42 + 0.34 * na_boki(b);
        z.lapki = (lerp(0.22, wioslo, plynie), lerp(0.22, wioslo, plynie));
        (z.ruch, z.krok) = (0.7 * plynie, (b * 0.5).rem_euclid(1.0).max(0.001));
        (z.radosc, z.pysk) = (0.45 + 0.55 * plynie, 0.6 * (1.0 - bum));
        // Głowa zostaje w miejscu, gdy tył lata na boki.
        z.glowa = (-4.0 * kuper * (1.0 - plynie), 5.0 * bum, lerp(3.0 * kuper, -8.0 * fala, plynie));
        z.merda = lerp(26.0 * kuper, 12.0 * fala, plynie);
        let obrot = lerp(-4.5 * kuper, 9.0 * fala, plynie);
        let s = obrot.to_radians().sin();
        Some(Uklad { dx: lerp(30.0 * s, 100.0 * s, plynie), lot: 16.0 * s.abs(), obrot, sy: 1.0 - 0.03 * bum, ..Default::default() })
    }

    fn sztuczka(&self) -> (&'static str, f32) {
        ("Otrzepuje się z wody", 2.2)
    }
    fn uklad_glowy(&self, z: &Poza) -> Uklad {
        let (sila, w) = trzesie(z.trik);
        // Przy kręceniu kuperkiem głowa zostaje prawie w miejscu.
        let k = kreci(z.trik);
        // Pod wodą głowa maleje i chowa się przy szyi: `przytnij` w środku rysunku głowy zastępuje cięcie taflą.
        let g = od(pod_woda(z.odruch), 0.4, 0.95);
        Uklad { dx: 5.0 * sila * w - 7.0 * k, obrot: 13.0 * sila * w - 8.0 * k, lot: -31.0 * g, sx: 1.0 - 0.8 * g, sy: 1.0 - 0.8 * g }
    }
    fn calosc(&self, p: &mut Plotno, z: &Poza) -> bool {
        let t = z.trik;
        if t <= 0.0 {
            if z.odruch > 0.0 {
                self.nurkuje(p, z);
            }
            return z.odruch > 0.0;
        }
        let (sila, w) = trzesie(t);
        let k = kreci(t);
        let przysiad = gorka(t, 0.0, 0.16);
        let zadowolona = od(t, 0.56, 0.66) * (1.0 - od(t, 0.92, 1.0));
        let kaluza = od(t, 0.15, 0.5) * (1.0 - od(t, 0.8, 0.98));
        p.elipsa(110.0, 209.0, 58.0 * kaluza, 5.0 * kaluza, alfa(WODA, 0.8));
        // Kropelki wylatują zza kaczki, żeby nie zasłaniały buzi.
        for i in 0..32 {
            let start = 0.13 + i as f32 * 0.014;
            let f = (t - start) / 0.24;
            if !(0.0..0.92).contains(&f) {
                continue;
            }
            let kat = -PI * (i as f32 * 0.618).fract();
            let r = 54.0 + (i % 3) as f32 * 7.0 + 34.0 * f;
            let (x, y) = (112.0 + kat.cos() * r, 124.0 + kat.sin() * r + 62.0 * f * f);
            let v = 6.5 * (1.0 - f * f);
            p.plama(&[(x, y - v * 1.5), (x + v, y + v * 0.3), (x, y + v), (x - v, y + v * 0.3)], WODA);
            p.elipsa(x - v * 0.25, y, v * 0.28, v * 0.35, 0xFFFFFF);
        }
        p.grupa(|p| {
            // Piórka się puszą, tułów idzie w przeciwną stronę niż głowa.
            Uklad { dx: -4.0 * sila * w + 6.0 * k, obrot: -4.0 * sila * w + 8.0 * k, sx: 1.0 + 0.06 * sila + 0.05 * przysiad, sy: 1.0 + 0.02 * sila - 0.10 * przysiad, ..Uklad::default() }.zastosuj(p);
            let [a, b] = ptak::skrzydla(z);
            let (g, d) = (48.0 + 22.0 * w, 48.0 - 22.0 * w);
            let s = sila.max(0.4 * zadowolona);
            ptak::cialo_ze_skrzydlami(p, self, &Poza { radosc: z.radosc.max(zadowolona), mrug: z.mrug.max(od(sila, 0.2, 0.6)), ..*z }, [lerp(a, g, s), lerp(b, d, s)]);
        });
        true
    }

    fn odruch(&self) -> (&'static str, f32) {
        ("Kuperek do góry", 3.2)
    }
    fn ruch_odruchu(&self, k: f32, z: &mut Poza) -> Uklad {
        // Cały ruch jest w `nurkuje`, bo kałuża zostaje na ziemi.
        z.patrz = (0.3, 0.9 * gorka(k, 0.0, 0.3));
        z.krok = (k * 9.0).fract();
        z.ruch = 0.9 * pod_woda(k);
        z.radosc = od(k, 0.77, 0.8) * (1.0 - od(k, 0.95, 0.97));
        z.pysk = 0.6 * gorka(k, 0.76, 0.96);
        Uklad::default()
    }

    fn domek(&self) -> &'static str {
        "gniazdo w szuwarach"
    }
    fn w_domku(&self) -> P {
        (-3.0, -22.0)
    }
    fn domek_tyl(&self, p: &mut Plotno, czas: f32) {
        p.elipsa(110.0, 213.0, 102.0, 13.0, pion(202.0, 0xA9DDF2, 224.0, 0x6DB8DE));
        for (x, h, faza) in [(30., 128., 0.0), (62., 100., 1.3), (92., 82., 2.0), (134., 92., 0.7), (160., 112., 2.6), (194., 122., 1.8)] {
            lisc(p, x, 208.0, h, czas, faza, 0x5DA45A);
        }
        for (x, h, faza) in [(44., 160., 0.4), (76., 134., 2.2), (150., 146., 1.1), (178., 170., 3.0)] {
            palka(p, x, h, czas, faza);
        }
        p.elipsa(110.0, 184.0, 78.0, 15.0, pion(170.0, 0x7A4C2C, 198.0, 0x9C6A3C));
        for (x, k) in [(92., -10.), (122., 9.)] {
            p.grupa(|p| {
                p.obroc(k, x, 180.0);
                p.plama(&[(x, 156.), (x + 12., 172.), (x + 10., 188.), (x, 193.), (x - 10., 188.), (x - 12., 172.)], promien((x - 4.0, 168.0), 28.0, 0xFFFBEF, 0xEBDCC0));
            });
        }
    }
    fn domek_przod(&self, p: &mut Plotno, czas: f32) {
        const SLOMA: u32 = 0xDDA95C;
        let misa = plama(&[(26., 182.), (66., 191.), (110., 193.), (154., 191.), (194., 182.), (186., 204.), (156., 218.), (110., 221.), (64., 218.), (34., 204.)]);
        p.wypelnij(&misa, pion(182.0, SLOMA, 220.0, ciemniej(SLOMA, 0.3)));
        p.przytnij(&misa, |p| {
            for i in 0..16 {
                let x = 18.0 + i as f32 * 12.0;
                let (s, y) = (if i % 2 == 0 { 1.0 } else { -1.0 }, 200.0 + (i * 5 % 4) as f32 * 5.0);
                p.linia(&[(x - 16.0, y - 6.0 * s), (x, y), (x + 18.0, y + 5.0 * s)], 3.2, if i % 3 == 0 { jasniej(SLOMA, 0.4) } else { ciemniej(SLOMA, 0.28) });
            }
        });
        // Wystające słomki i pleciony brzeg.
        for (a, b) in [((36., 186.), (14., 174.)), ((60., 194.), (40., 204.)), ((184., 186.), (208., 176.)), ((168., 194.), (186., 206.)), ((44., 190.), (24., 192.))] {
            p.linia(&[a, b], 3.5, ciemniej(SLOMA, 0.12));
        }
        p.linia(&[(30., 183.), (66., 191.), (110., 194.), (154., 191.), (190., 183.)], 13.0, ciemniej(SLOMA, 0.12));
        for i in 0..11 {
            let x = 32.0 + i as f32 * 15.0;
            let y = 193.0 - ((x - 110.0) / 80.0).powi(2) * 9.0;
            p.linia(&[(x - 7.0, y + 3.0), (x + 9.0, y - 3.5)], 5.0, jasniej(SLOMA, if i % 2 == 0 { 0.45 } else { 0.22 }));
        }
        for (x, h, faza) in [(20., 58., 0.9), (32., 42., 2.4), (190., 46., 0.2), (203., 60., 1.6)] {
            lisc(p, x, 216.0, h, czas, faza, 0x79BD62);
        }
        for (x, y, r) in [(58., 222., 16.), (152., 223., 20.)] {
            p.linia(&[(x - r, y), (x + r, y)], 2.4, alfa(0xFFFFFF, 0.8));
        }
    }
}

/// Liść szuwaru kołysany wiatrem.
/// Odruch: 0..1, jak głęboko głowa jest pod wodą.
fn pod_woda(k: f32) -> f32 {
    od(k, 0.17, 0.31) * (1.0 - od(k, 0.66, 0.77))
}

impl Kaczka {
    /// Odruch: głowa znika w kałuży, a kuperek sterczy i macha nóżkami.
    fn nurkuje(&self, p: &mut Plotno, z: &Poza) {
        const TAFLA: f32 = 205.0;
        let k = z.odruch;
        let (l, kal) = (pod_woda(k), od(k, 0.02, 0.15) * (1.0 - od(k, 0.86, 0.99)));
        p.elipsa(110.0, TAFLA + 2.0, 82.0 * kal, 13.0 * kal, pion(TAFLA - 10.0, 0xB9E6F7, TAFLA + 14.0, WODA));
        let kaczka = |p: &mut Plotno| {
            p.grupa(|p| {
                let (przysiad, wyskok) = (gorka(k, 0.04, 0.2), gorka(k, 0.72, 0.88));
                Uklad {
                    dx: 6.0 * l,
                    lot: -46.0 * l + 12.0 * wyskok,
                    obrot: 128.0 * l + 8.0 * l * (k * TAU * 9.0).sin() - 6.0 * przysiad + 5.0 * gorka(k, 0.78, 0.98) * (k * 75.0).sin(),
                    sx: 1.0 + 0.05 * przysiad - 0.03 * wyskok,
                    sy: 1.0 - 0.09 * przysiad + 0.05 * wyskok,
                }
                .zastosuj(p);
                let [a, b] = ptak::skrzydla(z);
                ptak::cialo_ze_skrzydlami(p, self, z, [a + 22.0 * l, b + 22.0 * l]);
            });
        };
        if l > 0.0 {
            // Pod taflą nic nie widać; brzeg cięcia chowa się pod przodem kałuży.
            p.przytnij(&wielokat(&[(-90., -90.), (330., -90.), (330., TAFLA), (-90., TAFLA)]), kaczka);
        } else {
            kaczka(p);
        }
        p.plama(&[(110.0 - 82.0 * kal, TAFLA + 1.0), (110.0 - 40.0 * kal, TAFLA - 2.0 * kal), (110.0, TAFLA - 3.0 * kal), (110.0 + 40.0 * kal, TAFLA - 2.0 * kal), (110.0 + 82.0 * kal, TAFLA + 1.0), (110.0 + 60.0 * kal, TAFLA + 14.0 * kal), (110.0, TAFLA + 20.0 * kal), (110.0 - 60.0 * kal, TAFLA + 14.0 * kal)], alfa(WODA, 0.93));
        // Kręgi rozchodzą się od zanurzonej szyi, obok idą bąbelki.
        for i in 0..2 {
            let f = (k * 5.0 + i as f32 * 0.5).fract();
            let r = 26.0 + 40.0 * f;
            p.linia(&[(112.0 - r, TAFLA + 3.0), (112.0 - r * 0.5, TAFLA + 3.0 + r * 0.1), (112.0 + r * 0.5, TAFLA + 3.0 + r * 0.1), (112.0 + r, TAFLA + 3.0)], 2.4, alfa(0xFFFFFF, 0.85 * (1.0 - f) * l));
        }
        for i in 0..4 {
            let f = (k * 6.0 + i as f32 * 0.27).fract();
            let r = (2.5 + (i % 3) as f32 * 1.3) * l * (f * PI).sin();
            p.elipsa(158.0 + (i % 3) as f32 * 8.0, TAFLA + 4.0 - f * 13.0, r, r, alfa(0xFFFFFF, 0.9));
        }
        // Chlup przy zanurzeniu i przy wynurzeniu.
        for (start, i) in (0..18).map(|i| (if i < 7 { 0.24 } else { 0.7 }, i)) {
            let f = (k - start - (i % 4) as f32 * 0.012) / 0.17;
            if (0.0..1.0).contains(&f) {
                let kat = PI * (0.08 + 0.84 * (i as f32 * 0.618).fract());
                let (x, y) = (116.0 + kat.cos() * (30.0 + 74.0 * f), TAFLA - kat.sin() * 100.0 * (f * PI).sin() * 0.9);
                let v = 6.5 * (1.0 - f * f);
                p.plama(&[(x, y - v * 1.5), (x + v, y + v * 0.3), (x, y + v), (x - v, y + v * 0.3)], WODA);
            }
        }
    }
}

fn lisc(p: &mut Plotno, x: f32, y: f32, h: f32, czas: f32, faza: f32, k: u32) {
    let w = (czas * 1.3 + faza).sin() * h * 0.05 + (faza - 1.4) * h * 0.08;
    p.plama(&[(x - 6.0, y), (x - 4.5 + w * 0.4, y - h * 0.6), (x + w, y - h), (x + 5.0 + w * 0.4, y - h * 0.55), (x + 6.0, y)], pion(y - h, jasniej(k, 0.2), y, ciemniej(k, 0.12)));
}
/// Pałka wodna.
fn palka(p: &mut Plotno, x: f32, h: f32, czas: f32, faza: f32) {
    let w = (czas * 1.1 + faza).sin() * 4.0;
    let y = 208.0 - h;
    p.linia(&[(x, 208.), (x + w * 0.4, 208.0 - h * 0.5), (x + w, y)], 4.0, 0x6FAE55);
    p.linia(&[(x + w, y + 6.0), (x + w * 0.85, y + 32.0)], 12.0, 0x8A5234);
    p.linia(&[(x + w - 2.5, y + 7.0), (x + w * 0.85 - 2.5, y + 26.0)], 2.5, alfa(0xFFFFFF, 0.3));
}

/// Żagiel mandarynki; (0,0) = nasada ogona.
fn zagiel(p: &mut Plotno, z: &Poza) {
    p.grupa(|p| {
        p.obroc((z.czas * 2.0).sin() * 2.0 + 7.0 * z.radosc - 14.0 * z.smutek - 8.0 * z.sen, 12.0, -6.0);
        p.plama(&[(20., 0.), (-6., -4.), (-26., -26.), (-35., -62.), (-16., -56.), (8., -42.), (24., -22.)], 0xFFE3B0);
        p.plama(&[(20., -2.), (-5., -8.), (-21., -28.), (-29., -55.), (-14., -50.), (7., -37.), (22., -19.)], pion(-56.0, 0xFFA040, 0.0, 0xE56E22));
        p.linia(&[(10., -10.), (-8., -28.), (-20., -46.)], 2.2, alfa(0xA8431A, 0.4));
    });
}

fn policzki(p: &mut Plotno, k: u32) {
    for x in [-24.0, 40.0] {
        p.elipsa(x, 24.0, 23.0, 17.0, alfa(k, 0.55));
    }
}

const KACZATKO: Kaczka = Kaczka {
    futro: 0xFFDE55,
    lapki: 0xFF9634,
    skrzydla: 0xFBBE36,
    dziob: 0xFF8A2B,
    brzuch: KREM,
    kuper: 0xFFDE55,
    loczek: None,
    czub: &[(-34.0, 17.0, 0xEBC952), (26.0, 18.0, 0xF3D253), (-4.0, 25.0, 0xFFDE55)],
    glowa: |p| policzki(p, KREM),
    tulow: |_, _| {},
    zagle: false,
    plecy: |p| piorka(p, (110.0, 148.0), 5, alfa(0xDDA72C, 0.6)),
    kark: |p| piorka(p, (0.0, -28.0), 5, alfa(0xDDA72C, 0.3)),
};
const KACZOR: Kaczka = Kaczka {
    futro: 0xD5D1CF,
    lapki: 0xFF8A34,
    skrzydla: 0x3F66CF,
    dziob: 0xFFCB3D,
    brzuch: 0xECE8E4,
    kuper: 0xFFFBF2,
    loczek: Some(0x3B3440),
    czub: &[],
    glowa: |p| {
        p.elipsa(0.0, 0.0, 75.0, 65.0, promien((-14.0, -26.0), 92.0, 0x52C48C, 0x1C8460));
        policzki(p, 0xEAF6CC);
    },
    tulow: |p, y| {
        p.elipsa(112.0, y, 62.0, 29.0, 0x9A5238);
        p.elipsa(118.0, y - 5.0, 56.0, 13.0, 0xFFFFFF);
    },
    plecy: |p| {
        p.plama(&[(110., 110.), (134., 128.), (130., 160.), (122., 184.), (98., 184.), (90., 160.), (86., 128.)], 0x9C8F8B);
        piorka(p, (110.0, 156.0), 3, alfa(0x6E6264, 0.6));
        // Czarny kuper i biała obroża.
        p.elipsa(110.0, 212.0, 42.0, 24.0, 0x3B3440);
        p.elipsa(110.0, 134.0, 46.0, 15.0, 0xFFFFFF);
    },
    kark: |p| p.elipsa(0.0, 0.0, 75.0, 65.0, promien((-14.0, -26.0), 92.0, 0x52C48C, 0x1C8460)),
    ..KACZATKO
};
const SAMICA: Kaczka = Kaczka {
    futro: 0xCFA273,
    lapki: 0xF58A3C,
    skrzydla: 0x4C6CC6,
    dziob: 0xEB9443,
    brzuch: 0xE8C99E,
    kuper: 0xCFA273,
    czub: &[],
    glowa: |p| {
        const BRAZ: u32 = 0x85583A;
        p.elipsa(0.0, 0.0, 75.0, 65.0, 0xE3C093);
        // Ciemna czapeczka i pasek przez oko.
        p.plama(&[(8., -8.), (22., -25.), (48., -24.), (60., -60.), (0., -70.), (-60., -60.), (-46., -22.), (-8., -25.)], BRAZ);
        p.linia(&[(-60., 6.), (-40., 4.), (-15., 7.)], 6.0, BRAZ);
        p.linia(&[(31., 7.), (46., 4.), (60., 6.)], 6.0, BRAZ);
        policzki(p, 0xF6E0BD);
    },
    tulow: |p, y| {
        for i in 0..4 {
            for j in 0..5 - i % 2 {
                let (x, y) = (82.0 + j as f32 * 16.0 + (i % 2) as f32 * 8.0, y + 8.0 + i as f32 * 11.0);
                p.linia(&[(x - 4.0, y), (x, y + 4.0), (x + 4.0, y)], 3.2, alfa(0x85583A, 0.7));
            }
        }
    },
    plecy: |p| piorka(p, (110.0, 146.0), 6, alfa(0x85583A, 0.75)),
    kark: |p| {
        p.elipsa(0.0, 0.0, 75.0, 65.0, promien((-14.0, -26.0), 92.0, 0xEBCFA8, 0xCFA67A));
        // Czapeczka schodzi klinem na kark.
        p.plama(&[(-60., -20.), (-40., -66.), (40., -66.), (60., -20.), (34., -10.), (16., 14.), (8., 56.), (-8., 56.), (-16., 14.), (-34., -10.)], 0x85583A);
    },
    ..KACZATKO
};
const PEKINSKA: Kaczka = Kaczka {
    futro: 0xFFFDF6,
    skrzydla: 0xFFF0D2,
    dziob: 0xFFA02E,
    brzuch: 0xFFFFFF,
    kuper: 0xFFFDF6,
    czub: &[],
    glowa: |p| policzki(p, 0xFFF3DC),
    plecy: |p| piorka(p, (110.0, 148.0), 5, 0xEADCC4),
    kark: |p| piorka(p, (0.0, -28.0), 5, alfa(0xEADCC4, 0.5)),
    ..KACZATKO
};
const MANDARYNKA: Kaczka = Kaczka {
    futro: 0xE3AC6C,
    lapki: 0xF2A04A,
    skrzydla: 0x2F6FA6,
    dziob: 0xE8443E,
    brzuch: 0xFFFAEE,
    kuper: 0x8A5A3C,
    czub: &[(-96.0, 30.0, 0x2C8F86), (-76.0, 33.0, 0xFFFAEE), (-58.0, 34.0, 0xC2572E), (-38.0, 28.0, 0x2C8F86)],
    glowa: |p| {
        p.elipsa(0.0, 0.0, 75.0, 65.0, 0xFFFAEE);
        // Miedziana czapeczka z zielonym czołem, pod oczami rude bokobrody.
        p.plama(&[(8., 6.), (18., -14.), (42., -20.), (60., -30.), (60., -70.), (-60., -70.), (-60., -22.), (-26., -20.), (-2., -14.)], 0xC2572E);
        p.plama(&[(8., 14.), (17., -8.), (22., -30.), (14., -60.), (2., -60.), (-6., -30.), (-1., -8.)], 0x2C8F86);
        for (x, s) in [(-15.0, -1.0), (31.0, 1.0)] {
            for (dx, dy, k) in [(42.0, -3.0, 0xEE8A35), (40.0, 7.0, 0xF7A548), (32.0, 16.0, 0xEE8A35), (21.0, 21.0, 0xF7A548)] {
                p.linia(&[(x, 24.0), (x + s * dx, 24.0 + dy)], 7.0, k);
            }
        }
    },
    tulow: |p, y| {
        p.elipsa(114.0, y, 44.0, 28.0, 0x7D4590);
        for x in [80.0, 146.0] {
            p.linia(&[(x - 4.0, y - 8.0), (x, y + 10.0), (x + if x < 100.0 { 7.0 } else { -7.0 }, y + 26.0)], 5.0, 0xFFFAEE);
        }
    },
    zagle: true,
    plecy: |p| {
        p.plama(&[(110., 108.), (142., 128.), (138., 170.), (128., 212.), (92., 212.), (82., 170.), (78., 128.)], 0x8A5A3C);
        p.elipsa(110.0, 132.0, 52.0, 17.0, 0x7D4590);
        p.linia(&[(66., 142.), (110., 152.), (154., 142.)], 4.0, 0xFFFAEE);
    },
    // Miedziany kark z zieloną pręgą, po bokach kremowy.
    kark: |p| {
        p.elipsa(0.0, 0.0, 75.0, 65.0, promien((-14.0, -26.0), 92.0, 0xFFFAEE, 0xEAD9C4));
        p.plama(&[(-60., -24.), (-30., -66.), (30., -66.), (60., -24.), (36., -6.), (26., 24.), (20., 60.), (-20., 60.), (-26., 24.), (-36., -6.)], 0xC2572E);
        p.plama(&[(-12., -66.), (12., -66.), (14., -20.), (9., 20.), (5., 60.), (-5., 60.), (-9., 20.), (-14., -20.)], 0x2C8F86);
    },
    ..KACZATKO
};

pub const ODMIANY: &[super::Odmiana] = &[
    ("Żółte kaczątko", &KACZATKO),
    ("Kaczor krzyżówka", &KACZOR),
    ("Kaczka krzyżówka", &SAMICA),
    ("Pekińska", &PEKINSKA),
    ("Mandarynka", &MANDARYNKA),
];

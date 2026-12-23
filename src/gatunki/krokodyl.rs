use super::zolw::{plynnie, teczowki};
use crate::{plotno::*, szkielet::*};
use std::f32::consts::{PI, TAU};

const LZA: u32 = 0x74C6F2;

fn gorka(a: f32, b: f32, t: f32) -> f32 {
    (PI * ((t - a) / (b - a)).clamp(0.0, 1.0)).sin()
}
/// Szloch w sztuczce: 0 = spokój, 1 = ryk na całe gardło.
fn szloch(t: f32) -> f32 {
    plynnie(0.12, 0.2, t) - plynnie(0.5, 0.56, t)
}

/// Trzy kłapnięcia w odruchu: (otwarcie paszczy, odbicie tuż po zatrzaśnięciu).
fn klap(k: f32) -> (f32, f32) {
    let (mut o, mut b) = (0.0, 0.0);
    for s in [0.06, 0.3, 0.54] {
        o += plynnie(s, s + 0.13, k) - plynnie(s + 0.15, s + 0.185, k);
        b += gorka(s + 0.16, s + 0.26, k);
    }
    (o, b)
}

pub struct Zwierzak {
    futro: u32,
    lapki: u32,
    /// Brzuszek i dolna szczęka.
    spod: u32,
    grzebien: u32,
    oko: u32,
    /// Długość i grubość pyszczka względem krokodyla nilowego.
    pysk: P,
    /// Dolny ząb widać przy zamkniętej paszczy u krokodyla, ale nie u aligatora.
    dolny_zab: bool,
    /// Guz na końcu pyska gawiala.
    guz: bool,
}
impl Postac for Zwierzak {
    fn futro(&self) -> u32 {
        self.futro
    }
    fn lapki(&self) -> u32 {
        self.lapki
    }
    fn ogon(&self, p: &mut Plotno, z: &Poza) {
        // Gruby ogon z grzebieniem; fala idzie od nasady ku końcowi.
        let sila = 3.0 * (1.0 - 0.6 * z.sen) + 5.0 * z.radosc + 4.0 * z.ruch.min(1.0) + 3.0 * z.zlosc;
        let punkt = |u: f32| {
            let maj = (rytm(z.czas, 1.8, 0.9, z.sen, z.krok * TAU) * (1.0 - u) + rytm(z.czas, 1.8, 0.9, z.sen, z.krok * TAU - 1.6) * u) * sila * u * u;
            let q = [(10., 6.), (-14., 13.), (-34., 12.), (-50., -4.)];
            let k = u * 3.0;
            let i = (k as usize).min(2);
            let (a, b) = (lerp_p(q[i], q[i + 1], k - i as f32), k - i as f32);
            // Łuk zaokrągla załamania; śpiącemu nasada wypada bliżej brzegu, więc podwija ogon.
            (a.0 * lerp(1.0, 0.76, z.sen), a.1 + 3.0 * (b * PI).sin() + maj + 7.0 * u * u * z.smutek)
        };
        let grubosc = |u: f32| lerp(27.0, 8.0, u);
        for i in 0..5 {
            let u = 0.14 + i as f32 * 0.19;
            let (a, b) = (punkt(u - 0.05), punkt(u + 0.05));
            let (nx, ny) = (b.1 - a.1, a.0 - b.0);
            let d = nx.hypot(ny);
            let (q, g) = (punkt(u), grubosc(u) * 0.42);
            kolec(p, (q.0 - nx / d * g, q.1 - ny / d * g), (-nx).atan2(ny).to_degrees(), 9.5 - 3.0 * u, self.grzebien);
        }
        for i in 0..=16 {
            let u = i as f32 / 16.0;
            let q = punkt(u);
            p.elipsa(q.0, q.1, grubosc(u) / 2.0, grubosc(u) / 2.0, self.futro);
        }
    }
    fn za_cialem(&self, p: &mut Plotno, z: &Poza) {
        // Grzebień na grzbiecie wystaje zza tułowia, więc widać go też nad kurtką.
        let stoi = [(65., 160., -68.), (74., 147., -38.), (87., 140., -20.), (101., 137., -8.)];
        let siedzi = [(69., 180., -78.), (74., 163., -66.), (83., 150., -50.), (95., 142., -38.)];
        let spi = [(48., 178., -62.), (58., 166., -38.), (72., 160., -16.), (87., 158., -4.)];
        let slupek = [(79., 184., -92.), (79., 168., -90.), (81., 152., -82.), (87., 138., -62.)];
        let podskok = podskok(z);
        for i in 0..4 {
            let m = |f: fn(&(f32, f32, f32)) -> f32| lerp(lerp(lerp(f(&stoi[i]), f(&siedzi[i]), z.siad), f(&spi[i]), z.sen), f(&slupek[i]), z.slupek);
            kolec(p, (m(|k| k.0), m(|k| k.1) - podskok), m(|k| k.2), 11.0, self.grzebien);
        }
    }
    fn wzor_tulowia(&self, p: &mut Plotno, z: &Poza) {
        let (x, y) = lerp_p(lerp_p((128., 202.), (130., 190.), z.siad), (134., 212.), z.sen);
        let (x, y) = lerp_p((x, y), (142., 182.), z.slupek);
        let ry = lerp(21.0, 37.0, z.siad.max(z.slupek) * (1.0 - z.sen));
        p.elipsa(x, y, 50.0, ry, self.spod);
        for i in 0..4 {
            let y = y - ry + 11.0 + i as f32 * 11.0;
            p.linia(&[(x - 44.0, y + 3.0), (x, y), (x + 44.0, y + 3.0)], 2.4, alfa(ciemniej(self.spod, 0.35), 0.4));
        }
        // Ciemniejsze plamy na bokach.
        let (x, y) = lerp_p(lerp_p((74., 158.), (84., 170.), z.siad), (62., 178.), z.sen);
        let (x, y) = lerp_p((x, y), (82., 142.), z.slupek);
        for (dx, dy, r) in [(0., 8., 7.), (17., 0., 8.), (34., 6., 6.5)] {
            p.elipsa(x + dx, y + dy, r, r * 0.8, alfa(self.grzebien, 0.45));
        }
    }
    fn uszy_tyl(&self, p: &mut Plotno, z: &Poza) {
        if z.tyl > 0.5 {
            // Reszta grzebienia biegnie środkiem karku, patrz `tyl_uszu`.
            return kolec(p, (0.0, -44.0), 0.0, 13.0, self.grzebien);
        }
        let r = 10.5 + 2.5 * z.zlosc - 2.5 * z.smutek + (z.czas * 9.0).sin().abs() * 1.5 * z.radosc;
        let kiw = (z.krok * TAU * 2.0 - 0.8).sin() * 6.0 * z.ruch;
        for (x, y, k) in [(-49., -14., -72.), (-38., -31., -47.), (-19., -41.5, -22.), (3., -44., 2.)] {
            kolec(p, (x, y), k + kiw, r, self.grzebien);
        }
    }
    fn wzor_glowy(&self, p: &mut Plotno, _z: &Poza) {
        for (x, y, r) in [(-2., -33., 5.), (12., -29., 3.8), (22., -36., 4.4), (-42., 4., 4.2), (-36., -9., 3.2)] {
            p.elipsa(x, y, r, r * 0.8, alfa(self.grzebien, 0.4));
        }
    }
    fn oczy(&self) -> [P; 2] {
        [(-17.0, -5.0), (31.0, -5.0)]
    }
    fn pyszczek(&self, p: &mut Plotno, z: &Poza) {
        // Mocniejszy rumieniec: na zieleni sam róż szkieletu wychodzi brązowy.
        p.elipsa(-31.0, 23.0, 8.5, 5.6, alfa(0xFF9A98, 0.5));
        teczowki(p, self.oczy(), z, self.oko, (4.6, 8.8));
        self.paszcza(p, z);
    }
    /// Długi pysk wystaje przed słuchawki.
    fn na_sluchawkach(&self, p: &mut Plotno, z: &Poza) {
        if z.tyl < 0.5 {
            p.przesun(z.patrz.0 * 4.0, z.patrz.1 * 3.0);
            self.paszcza(p, z);
        }
    }
    fn tyl_tulowia(&self, p: &mut Plotno, _z: &Poza) {
        for (x, y, r) in [(82., 152., 6.5), (88., 172., 8.), (74., 186., 6.5), (139., 150., 6.5), (133., 171., 8.), (146., 188., 6.5)] {
            p.elipsa(x, y, r, r * 0.8, alfa(self.grzebien, 0.45));
        }
    }
    fn tyl_glowy(&self, p: &mut Plotno, _z: &Poza) {
        for (x, y, r) in [(-24., -30., 4.6), (-36., -12., 5.4), (-25., 12., 4.4), (26., -28., 5.2), (37., -6., 4.4), (24., 14., 5.)] {
            p.elipsa(x, y, r, r * 0.8, alfa(self.grzebien, 0.4));
        }
    }
    fn tyl_uszu(&self, p: &mut Plotno, _z: &Poza) {
        for y in [-27.0, -9.0, 9.0, 27.0] {
            kolec(p, (0.0, y), 0.0, 9.5, self.grzebien);
        }
    }
    fn tyl_grzbiet(&self, p: &mut Plotno, z: &Poza) {
        // Dwa rzędy kolców zbiegają się ku ogonowi, jak u prawdziwego krokodyla.
        for i in 0..4 {
            let u = i as f32 / 3.0;
            let y = lerp(148.0, 197.0, u);
            // Na ubraniu wyglądałyby jak plamy.
            if !super::owieczka::golo(z, y) || !super::owieczka::golo(z, y - 10.0) {
                continue;
            }
            for s in [-1.0, 1.0] {
                kolec(p, (110.0 + s * lerp(12.0, 8.0, u), y), s * 9.0, lerp(9.5, 7.5, u), self.grzebien);
            }
        }
    }
    /// Kłapie na całą szerokość paszczy i wali ogonem w ziemię na każde uderzenie, a potem pełza na brzuchu z boku na bok i zamiata ogonem.
    fn ruch_tanca(&self, b: f32, z: &mut Poza) -> Option<Uklad> {
        let (bum, bok, takt) = (bum(b), na_boki(b), b.rem_euclid(8.0));
        let pelza = plynnie(3.4, 4.0, takt) * (1.0 - plynnie(7.4, 8.0, takt));
        let (otwarta, plynie) = (1.0 - bum, (b * PI * 0.5).sin());
        // Poniżej połowy `sen` oczy zostają otwarte.
        (z.sen, z.radosc) = (0.49 * pelza, pelza);
        z.pysk = 2.5 * otwarta * (1.0 - pelza);
        (z.ruch, z.krok) = (1.2 * pelza, (b * 0.5).rem_euclid(1.0).max(0.001));
        z.glowa = (lerp(9.0 * bum - 4.0, 0.0, pelza), lerp(9.0 * bum - 3.0, 3.0 * bum, pelza), lerp(8.0 * bum - 17.0 * otwarta, 11.0 * bok, pelza));
        z.merda = lerp(52.0 * otwarta - 12.0, 26.0 * bok, pelza);
        Some(Uklad {
            dx: lerp(9.0 * bum - 5.0, 16.0 * plynie, pelza),
            obrot: -3.0 * otwarta * (1.0 - pelza),
            sx: 1.0 + 0.06 * bum,
            sy: 1.0 - 0.09 * bum,
            ..Default::default()
        })
    }
    fn uklad_glowy(&self, z: &Poza) -> Uklad {
        // Ujemny `trik` przychodzi z `calosc`: głowa odchyla się do płaczu i drży.
        let t = -z.trik;
        let (o, b) = klap(z.odruch);
        Uklad { obrot: -szloch(t) * (9.0 + (t * 150.0).sin() * 2.0) - 11.0 * o + 5.0 * b, dx: 6.0 * b - 4.0 * o, ..Default::default() }
    }
    fn odruch(&self) -> (&'static str, f32) {
        ("Kłapie paszczą", 2.4)
    }
    fn ruch_odruchu(&self, k: f32, z: &mut Poza) -> Uklad {
        z.radosc = if k > 0.8 && k < 0.97 { 1.0 } else { 0.0 };
        let (o, b) = klap(k);
        Uklad { lot: 7.0 * b, sx: 1.0 + 0.03 * o - 0.02 * b, sy: 1.0 - 0.04 * o + 0.03 * b, ..Default::default() }
    }

    fn sztuczka(&self) -> (&'static str, f32) {
        ("Krokodyle łzy", 3.8)
    }
    fn calosc(&self, p: &mut Plotno, z: &Poza) -> bool {
        let t = z.trik;
        if t <= 0.0 {
            return false;
        }
        // Udaje płacz, sprawdza, czy ktoś patrzy, i szczerzy ząbki.
        let s = szloch(t);
        let zerka = gorka(0.55, 0.66, t) - gorka(0.64, 0.75, t);
        let gra = plynnie(0.0, 0.06, t) - plynnie(0.94, 1.0, t);
        let cieszy = t > 0.76 && t < 0.95;
        let z0 = Poza {
            trik: -t,
            ruch: 0.0,
            sen: z.sen * (1.0 - gra),
            mrug: z.mrug.max(plynnie(0.13, 0.18, t) - plynnie(0.52, 0.56, t)),
            pysk: z.pysk.max(s * (0.85 + 0.15 * (t * 75.0).sin())),
            smutek: z.smutek.max(plynnie(0.02, 0.12, t) - plynnie(0.56, 0.64, t)),
            radosc: if cieszy { 1.0 } else { z.radosc },
            patrz: (z.patrz.0 * (1.0 - gra) + zerka * 1.2, z.patrz.1 * (1.0 - gra)),
            ..*z
        };
        let k = plynnie(0.2, 0.5, t) - plynnie(0.84, 0.98, t);
        if k > 0.01 {
            p.elipsa(118.0, 209.0, 100.0 * k, 13.0 * k, LZA);
            p.elipsa(118.0, 207.5, 92.0 * k, 9.5 * k, jasniej(LZA, 0.35));
        }
        let hop = (gorka(0.76, 0.85, t) + 0.5 * gorka(0.85, 0.92, t)) * if z.stroj.czapka { 6.0 } else { 14.0 };
        let ugiecie = 0.06 * (gorka(0.7, 0.77, t) + gorka(0.83, 0.88, t));
        p.grupa(|p| {
            p.przesun(0.0, -hop);
            p.skaluj(1.0 + ugiecie, 1.0 - ugiecie, OS, ZIEMIA);
            rysuj(p, self, &z0);
        });
        // Łzy tryskają łukiem z obu oczu.
        let g = srodek_glowy(self, &z0);
        for i in 0..22 {
            let u = (t - 0.17 - (i / 2) as f32 * 0.032) / 0.12;
            if (0.0..1.0).contains(&u) {
                let b = if i % 2 == 0 { -1.0 } else { 1.0 };
                let (x0, y0) = (g.0 + if b < 0.0 { -29.0 } else { 38.0 }, g.1 - 4.0);
                let y = lerp(y0, 206.0, u * u) - 95.0 * u * (1.0 - u);
                let r = 7.0 * plynnie(0.0, 0.2, u);
                p.plama(&[(x0 + b * 48.0 * u, y - r * 1.5), (x0 + b * 48.0 * u + r * 0.85, y + r * 0.2), (x0 + b * 48.0 * u, y + r), (x0 + b * 48.0 * u - r * 0.85, y + r * 0.2)], LZA);
                p.elipsa(x0 + b * 48.0 * u - r * 0.25, y, r * 0.25, r * 0.35, alfa(0xFFFFFF, 0.85));
            }
        }
        // Błysk na ząbku.
        let b = gorka(0.79, 0.93, t);
        if b > 0.01 {
            p.przesun(g.0 - 17.0 + 79.0 * self.pysk.0, g.1 + 36.0 - hop);
            p.obroc(t * 200.0, 0.0, 0.0);
            p.skaluj(b, b, 0.0, 0.0);
            let gwiazda: Vec<P> = (0..8).map(|i| { let (s, c) = (i as f32 * TAU / 8.0).sin_cos(); let r = if i % 2 == 0 { 20.0 } else { 5.0 }; (s * r, c * r) }).collect();
            p.wypelnij(&wielokat(&gwiazda), 0xFFD95A);
            p.elipsa(0.0, 0.0, 4.5, 4.5, 0xFFFFFF);
        }
        true
    }

    fn domek(&self) -> &'static str {
        "łódka z żaglem"
    }
    fn w_domku(&self) -> P {
        (-2.0, -25.0)
    }
    fn domek_tyl(&self, p: &mut Plotno, czas: f32) {
        p.elipsa(112.0, 214.0, 100.0, 15.0, 0x9AD8F2);
        let wiatr = (czas * 1.3).sin() * 3.0;
        // Maszt, dwa żagle w paski i proporczyk.
        for (zagiel, dol) in [
            (plama(&[(120., 40.), (146., 66. - wiatr * 0.3), (176. + wiatr, 110.), (196. + wiatr, 150.), (160., 157.), (120., 158.), (119., 100.)]), 158.0),
            (plama(&[(103., 54.), (86., 76.), (60. + wiatr * 0.8, 112.), (36. + wiatr * 0.8, 146.), (70., 154.), (103., 156.), (104., 104.)]), 156.0),
        ] {
            p.wypelnij(&zagiel, 0xFFF4DE);
            p.przytnij(&zagiel, |p| {
                for i in 0..4 {
                    let y = dol - 14.0 - i as f32 * 30.0;
                    p.linia(&[(10., y - 4.0), (112., y + 4.0), (214., y - 4.0)], 13.0, 0xF58A72);
                }
                p.linia(&[(112., 30.), (112., 170.)], 26.0, alfa(0x9B6B4C, 0.16));
            });
        }
        p.linia(&[(111.5, 34.), (111.5, 196.)], 8.0, 0xA8744A);
        p.linia(&[(109.5, 36.), (109.5, 190.)], 2.4, alfa(0xFFFFFF, 0.3));
        let f = (czas * 3.2).sin() * 2.5;
        p.plama(&[(113., 23.), (128., 25. + f), (142., 31. - f), (127., 36. + f), (113., 37.)], 0x4FB59A);
        p.elipsa(111.5, 29.0, 4.5, 4.5, 0xFFC93C);
        // Wnętrze łódki za zwierzakiem.
        p.plama(&[(14., 172.), (60., 180.), (112., 182.), (164., 180.), (210., 172.), (198., 200.), (112., 208.), (26., 200.)], 0x7E5238);
    }
    fn domek_przod(&self, p: &mut Plotno, czas: f32) {
        let burta = plama(&[(9., 169.), (40., 184.), (76., 191.), (112., 193.), (148., 191.), (184., 184.), (215., 169.), (208., 196.), (188., 219.), (112., 226.), (36., 219.), (16., 196.)]);
        p.wypelnij(&burta, pion(170.0, 0xD69A62, 226.0, 0xA66B43));
        p.przytnij(&burta, |p| {
            for d in [12.0, 23.0] {
                p.linia(&[(5., 170. + d), (40., 185. + d), (112., 193. + d), (184., 185. + d), (219., 170. + d)], 2.4, alfa(0x6B4028, 0.45));
            }
        });
        p.linia(&[(11., 171.), (40., 184.5), (76., 191.), (112., 193.), (148., 191.), (184., 184.5), (213., 171.)], 7.0, 0xF0BD82);
        // Koło ratunkowe.
        p.obrysuj(&elipsa(58.0, 206.0, 9.5, 9.5).unwrap(), 7.0, 0xFFFFFF);
        for i in 0..4 {
            let (s, c) = (i as f32 * TAU / 4.0 + 0.4).sin_cos();
            p.elipsa(58.0 + c * 9.5, 206.0 + s * 9.5, 4.0, 4.0, 0xF25353);
        }
        // Fale przed łódką.
        for (y, k, faza) in [(216., 0x6FC3EC, 0.0), (222., 0x55AEDF, 1.9)] {
            let mut fala: Vec<P> = (0..=9).map(|i| (14.0 + i as f32 * 21.8, y + ((i as f32 * 2.2 + czas * 1.6 + faza).sin()) * 2.6)).collect();
            fala.extend([(200., y + 11.0), (112., 235.0f32.min(y + 13.0)), (24., y + 11.0)]);
            p.plama(&fala, k);
        }
        for (x, y) in [(40., 226.), (120., 229.), (176., 225.)] {
            p.linia(&[(x, y), (x + 9.0, y + 1.5), (x + 18.0, y)], 2.4, alfa(0xFFFFFF, 0.6));
        }
    }
}

impl Zwierzak {
    fn paszcza(&self, p: &mut Plotno, z: &Poza) {
        let (klapie, odbicie) = klap(z.odruch);
        // Śpiący leży z brodą na ziemi, więc otwiera paszczę tylko trochę.
        let o = z.pysk.max(z.radosc * 0.75).max(klapie * 2.1) * (1.0 - 0.6 * z.sen);
        // W hełmie krótszy, żeby nos nie był ucięty na szybie.
        p.skaluj(if z.stroj.w_helmie() { self.pysk.0.min(0.84) } else { self.pysk.0 }, self.pysk.1, -17.0, 24.0);
        // Kącik buzi: w górę = uśmiech, w dół = smutek albo złość.
        let zdziwiony = if z.okragle { z.pysk.min(0.5) } else { 0.0 };
        let k = lerp(23.0, 41.0, (z.smutek * 2.5).max(z.zlosc).max(zdziwiony).min(1.0));
        // Dolna szczęka opada wokół kącika.
        let (sn, cs) = (15.0 * o).to_radians().sin_cos();
        let obr = |x: f32, y: f32| (-16.0 + (x + 16.0) * cs - (y - 30.0) * sn, 30.0 + (x + 16.0) * sn + (y - 30.0) * cs);
        if o > 0.03 {
            let buzia = plama(&[(-14., 30.), (10., 34.), (34., 34.), (55., 31.), obr(55., 34.), obr(30., 36.), obr(4., 36.)]);
            p.wypelnij(&buzia, 0x8C3044);
            let j = obr(25.0, 37.0);
            p.przytnij(&buzia, |p| {
                p.grupa(|p| {
                    p.obroc(15.0 * o, j.0, j.1);
                    p.elipsa(j.0, j.1, 21.0, 7.0, 0xFF8E97);
                })
            });
        }
        p.grupa(|p| {
            p.obroc(15.0 * o, -16.0, 30.0);
            for x in [21.0, 36.0, 50.0] {
                p.plama(&[(x - 4.0, 37.), (x - 2.6, 30.), (x, 26.5), (x + 2.6, 30.), (x + 4.0, 37.)], 0xFFFDF4);
            }
            p.plama(&[(-13., 28.), (6., 33.), (34., 33.), (55., 30.), (58., 37.), (48., 45.), (24., 49.), (0., 48.), (-14., 41.)], pion(35.0, ciemniej(self.spod, 0.2), 47.0, self.spod));
        });
        for x in [0.0, 14.0, 28.0] {
            p.plama(&[(x - 4.6, 33.), (x - 3.0, 40.), (x, 44.5), (x + 3.0, 40.), (x + 4.6, 33.)], 0xFFFDF4);
        }
        let gora = plama(&[(-17., 21.), (-8., 13.), (12., 12.), (32., 14.), (44., 11.5), (56., 11.), (65., 19.), (65., 28.), (55., 34.), (30., 36.5), (6., 36.), (-11., 32.)]);
        p.plama(&[(-18., 20.), (-9., 10.), (12., 9.), (32., 11.), (43., 10.), (40., 20.), (0., 24.)], alfa(self.grzebien, 0.35));
        p.wypelnij(&gora, pion(11.0, jasniej(self.futro, 0.28), 37.0, self.futro));
        if self.guz {
            p.elipsa(55.0, 13.5, 11.5, 10.5, jasniej(self.futro, 0.2));
        }
        if self.dolny_zab {
            p.plama(&[(43.5, 35.5), (45., 29.5), (47.5, 26.5), (50., 29.), (51.5, 34.5)], 0xFFFDF4);
        }
        p.linia(&[(-23., k), (-13., lerp(k, 32.0, 0.7)), (6., 36.), (30., 36.5), (55., 34.), (64., 28.5)], 2.8, CIEMNY);
        for (x, y) in [(47.0, 17.5), (58.5, 18.5)] {
            p.elipsa(x, y, 2.7, 3.4, CIEMNY);
        }
        p.linia(&[(-2., 17.5), (14., 16.5), (28., 18.)], 3.0, alfa(0xFFFFFF, 0.28));
        // Kreski „kłap!” przy czubku pyszczka.
        if odbicie > 0.35 {
            for (x, y) in [(6.0, -9.0), (9.0, 1.0), (6.0, 11.0)] {
                p.linia(&[(65.0 + x, 30.0 + y), (65.0 + x * (1.0 + odbicie), 30.0 + y * (1.0 + 0.8 * odbicie))], 3.6 * odbicie, 0xFFC93C);
            }
        }
    }
}

/// Zaokrąglony kolec grzebienia; (x, y) = środek podstawy, `kat` = odchylenie od pionu.
fn kolec(p: &mut Plotno, (x, y): P, kat: f32, r: f32, farba: u32) {
    p.grupa(|p| {
        p.przesun(x, y);
        p.obroc(kat, 0.0, 0.0);
        p.plama(&[(-r * 0.85, r * 0.6), (-r * 0.45, -r * 0.45), (0., -r), (r * 0.45, -r * 0.45), (r * 0.85, r * 0.6)], farba);
    });
}

const NILOWY: Zwierzak = Zwierzak { futro: 0x74BA7C, lapki: 0x66A972, spod: 0xF6EDB8, grzebien: 0x3F7F63, oko: 0xEDBE3F, pysk: (1.0, 1.0), dolny_zab: true, guz: false };

/// Odmiany do wyboru w oknie; pierwsza jest domyślna.
pub const ODMIANY: &[super::Odmiana] = &[
    ("Nilowy", &NILOWY),
    ("Aligator", &Zwierzak { futro: 0x5F7F70, lapki: 0x527061, grzebien: 0x37504A, oko: 0xD8B75C, pysk: (0.95, 1.18), dolny_zab: false, ..NILOWY }),
    ("Gawial", &Zwierzak { futro: 0xB3B87C, lapki: 0xA2A76D, spod: 0xFBF3D2, grzebien: 0x7C8553, oko: 0x9CCB62, pysk: (1.09, 0.68), dolny_zab: true, guz: true }),
    ("Albinos", &Zwierzak { futro: 0xFAE9DC, lapki: 0xF2D9CB, spod: 0xFFFBF0, grzebien: 0xEFB0A6, oko: 0xF2798C, ..NILOWY }),
];

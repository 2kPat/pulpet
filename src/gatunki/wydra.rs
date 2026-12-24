use super::zolw::plynnie;
use crate::{plotno::*, szkielet::*, tyl::Je};
use std::f32::consts::{PI, TAU};

/// Jak rozkłada się jasne futro na głowie i pod szyją.
#[derive(PartialEq)]
enum Jasne {
    /// Policzki, broda i brzuch.
    Policzki,
    /// Cała głowa i pierś.
    Glowa,
    /// Tylko nieregularna plama na gardle.
    Gardlo,
}

pub struct Zwierzak {
    futro: u32,
    lapki: u32,
    jasne: u32,
    gdzie: Jasne,
    /// Poduszki pod nosem.
    pysk: u32,
    wasy: u32,
    /// Skala uszu i ich przesunięcie w dół głowy.
    uszy: (f32, f32),
    /// Długość i grubość ogona.
    ogon: (f32, f32),
}
impl Zwierzak {
    fn gruby_ogon(&self, p: &mut Plotno, z: &Poza) {
        // Gruby ogon zwężający się ku końcowi, ciągnie się nisko nad ziemią.
        let m = rytm(z.czas, 2.6, 12.0, z.radosc, 0.0) * lerp(4.0, 11.0, z.radosc) * (1.0 - z.sen * 0.85) + (z.krok * TAU).sin() * 5.0 * z.ruch;
        // W słupku kładzie się na ziemi tak jak na siedząco, a na plecach leży pod grzbietem.
        let siad = z.siad.max(0.7 * z.slupek);
        p.przesun(9.0 * na_plecach(z.odruch), 6.0 * (1.0 - siad) * (1.0 - z.sen));
        let kat = m + lerp(lerp(-26.0, 4.0, siad), 6.0, z.sen) + 14.0 * z.radosc - 8.0 * z.smutek * (1.0 - siad);
        // Gdy wydra leży na plecach, ogon leży płasko na ziemi, choć ona się buja.
        p.obroc(lerp(kat, -96.0 - bujanie(z.odruch), na_plecach(z.odruch)), 0.0, 0.0);
        let s = lerp(1.0, 0.78, z.sen);
        p.skaluj(s * self.ogon.0, s * self.ogon.1, 0.0, 0.0);
        let barwa = pion(-14.0, jasniej(self.futro, 0.06), 16.0, ciemniej(self.futro, 0.2));
        p.plama(&[(14., -15.), (-10., -14.), (-34., -10.), (-52., -8.), (-57., -1.), (-49., 5.), (-26., 11.), (14., 17.)], barwa);
        p.linia(&[(2., -8.), (-24., -6.), (-44., -3.)], 3.5, alfa(jasniej(self.futro, 0.5), 0.35));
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
        // Od tyłu rysuje go `tyl_za_cialem`: nasada chowa się pod zadem.
        if z.tyl < 0.5 {
            self.gruby_ogon(p, z);
        }
    }
    fn wzor_tulowia(&self, p: &mut Plotno, z: &Poza) {
        if self.gdzie == Jasne::Policzki {
            p.elipsa(lerp(134.0, 138.0, z.sen), lerp(lerp(188.0, 182.0, z.siad), 208.0, z.sen), 40.0, lerp(28.0, 44.0, z.siad * (1.0 - z.sen)), self.jasne);
            return;
        }
        let (x, y) = lerp_p(lerp_p((134., 150.), (132., 150.), z.siad), (146., 176.), z.sen);
        if self.gdzie == Jasne::Glowa {
            p.elipsa(x, y, 34.0, 22.0, self.jasne);
        } else {
            p.plama(&[(x - 24., y - 14.), (x + 14., y - 14.), (x + 13., y + 12.), (x + 4., y + 17.), (x - 2., y + 31.), (x - 11., y + 20.), (x - 20., y + 18.)], self.jasne);
        }
    }
    fn uszy_tyl(&self, p: &mut Plotno, z: &Poza) {
        let maj = (z.czas * 2.1).sin() * 2.0 + (z.krok * TAU * 2.0).cos() * 5.0 * z.ruch + 16.0 * z.smutek - 8.0 * z.zlosc;
        for (x, s) in [(-42.0, 1.0), (45.0, -1.0)] {
            p.grupa(|p| {
                p.przesun(x, -26.0 + self.uszy.1);
                p.skaluj(s * self.uszy.0, self.uszy.0, 0.0, 0.0);
                p.obroc(-30.0 - maj, 6.0, 6.0);
                p.elipsa(-2.0, -5.0, 12.5, 13.0, ciemniej(self.futro, 0.12));
                if z.tyl < 0.5 {
                    p.elipsa(-1.5, -4.0, 7.0, 7.5, 0xE9A48F);
                }
            });
        }
    }
    fn wzor_glowy(&self, p: &mut Plotno, z: &Poza) {
        match self.gdzie {
            Jasne::Policzki => {
                // Jasne policzki i broda schodzą w szyję.
                p.plama(&[(8., 4.), (26., 8.), (48., 6.), (62., 20.), (50., 60.), (8., 66.), (-36., 60.), (-62., 20.), (-34., 6.), (-10., 8.)], self.jasne);
                if !crate::usposobienie::brwi(z) {
                    p.elipsa(-14.0, -13.0, 5.5, 3.6, alfa(self.jasne, 0.75));
                    p.elipsa(30.0, -13.0, 5.5, 3.6, alfa(self.jasne, 0.75));
                }
            }
            // Trzy warstwy, żeby ciemne futro nie prześwitywało na wygładzonej krawędzi.
            Jasne::Glowa => (0..3).for_each(|_| p.elipsa(0.0, 0.0, 70.0, 60.0, promien((-14.0, -26.0), 92.0, jasniej(self.jasne, 0.4), ciemniej(self.jasne, 0.1)))),
            Jasne::Gardlo => {
                p.plama(&[(-22., 40.), (-8., 34.), (8., 37.), (25., 33.), (38., 41.), (30., 56.), (-16., 56.)], self.jasne);
                // Jaśniejsze futro wokół oczu, inaczej giną w ciemnym.
                for (x, y) in self.oczy() {
                    p.elipsa(x, y + 2.0, 25.0, 25.0, Farba::Promien { s: (x, y + 2.0), r: 25.0, c0: kolor(self.pysk, 1.0), c1: kolor(self.pysk, 0.0) });
                }
            }
        }
    }
    fn je_popcorn(&self) -> Je {
        Je::Lapka
    }
    fn tyl_za_cialem(&self, p: &mut Plotno, z: &Poza) {
        p.przesun(80.0, 187.0);
        p.obroc(z.merda - 12.0, 0.0, 0.0);
        self.gruby_ogon(p, z);
    }
    fn tyl_tulowia(&self, p: &mut Plotno, _z: &Poza) {
        // Mokre futerko: ciemniejszy grzbiet i połyskujące kosmyki.
        p.plama(&[(110., 112.), (128., 130.), (134., 168.), (126., 214.), (94., 214.), (86., 168.), (92., 130.)], alfa(ciemniej(self.futro, 0.3), 0.45));
        for (x, y) in [(98., 152.), (120., 158.), (106., 170.), (126., 180.), (94., 184.), (112., 192.)] {
            p.linia(&[(x, y - 5.0), (x + 1.0, y + 1.0), (x - 1.0, y + 6.0)], 3.0, alfa(jasniej(self.futro, 0.5), 0.4));
        }
        if self.gdzie == Jasne::Glowa {
            p.elipsa(110.0, 130.0, 42.0, 22.0, self.jasne);
        }
    }
    fn tyl_glowy(&self, p: &mut Plotno, _z: &Poza) {
        if self.gdzie == Jasne::Glowa {
            // Trzy warstwy, jak z przodu.
            (0..3).for_each(|_| p.elipsa(0.0, 0.0, 70.0, 60.0, promien((-14.0, -26.0), 92.0, jasniej(self.jasne, 0.4), ciemniej(self.jasne, 0.1))));
        }
        let k = if self.gdzie == Jasne::Glowa { alfa(ciemniej(self.jasne, 0.4), 0.35) } else { alfa(jasniej(self.futro, 0.5), 0.35) };
        for (x, y) in [(-14., -26.), (10., -30.), (-2., -14.), (22., -12.), (-26., -6.), (-10., 6.), (14., 8.)] {
            p.linia(&[(x, y - 5.0), (x + 1.0, y + 1.0), (x - 1.0, y + 6.0)], 3.0, k);
        }
    }
    /// Jeździ ślizgiem z boku na bok, ogon ciągnie się z tyłu, a potem staje słupka i giętko faluje całym ciałem, z łapkami przy piersi.
    fn ruch_tanca(&self, b: f32, z: &mut Poza) -> Option<Uklad> {
        let (bum, bok, faluje) = (bum(b), na_boki(b), druga_czesc(b));
        let jedzie = 1.0 - faluje;
        let (x, v) = ((b * PI / 2.0).sin(), (b * PI / 2.0).cos());
        z.slupek = faluje;
        z.lapki = (0.12, 0.12);
        (z.radosc, z.pysk) = (faluje, 0.4 * jedzie * v.abs());
        z.patrz.0 = 0.8 * v * jedzie;
        // Tułów kładzie się w bok, głowa kontruje przechyłem, a ogon zamiata w drugą stronę; stopy zostają na ziemi.
        let kat = lerp(-5.0 * v, 10.0 * bok, faluje);
        let s = kat.to_radians().sin() * faluje;
        z.glowa = (9.0 * bok * faluje, 5.0 * bum, lerp(9.0 * v, -14.0 * bok, faluje));
        z.merda = lerp(-16.0 * v, 18.0 * bok, faluje);
        Some(Uklad { dx: 20.0 * x * jedzie + 60.0 * s, lot: 16.0 * s.abs(), obrot: kat, sy: 1.0 - 0.04 * bum, ..Default::default() })
    }
    fn pyszczek(&self, p: &mut Plotno, z: &Poza) {
        // Pulchne poduszki z wąsami i szeroki, płaski nos.
        let drga = (z.czas * 3.1).sin() * 1.2 + 3.0 * z.radosc - 3.0 * z.smutek;
        for s in [-1.0, 1.0] {
            for (y, dy) in [(20.0, -4.0), (24.5, 1.0), (29.0, 6.0)] {
                // Dolny prawy jest krótszy, bo półprzezroczysty koniec za brzegiem głowy robi szarą plamkę.
                let l = 1.0 - f32::max(s * dy, 0.0) * 0.045;
                p.linia(&[(8.0 + s * 14.0, y), (8.0 + s * 25.0 * l, y + dy * 0.5 - drga * 0.4), (8.0 + s * 35.0 * l, y + dy - drga)], 1.9, alfa(self.wasy, 0.8));
            }
        }
        usmiech(p, 8.0, 23.0, z);
        p.elipsa(-0.5, 22.0, 11.0, 8.5, self.pysk);
        p.elipsa(16.5, 22.0, 11.0, 8.5, self.pysk);
        for (x, y) in [(-5., 21.), (-1., 25.), (21., 21.), (17., 25.)] {
            p.elipsa(x, y, 1.2, 1.2, alfa(0x7A5244, 0.75));
        }
        if z.smutek.max(z.zlosc) > 0.5 {
            usmiech(p, 8.0, 23.0, z);
        } else {
            p.linia(&[(-10.0, 25.5), (-1.5, 30.5), (8.0, 25.0)], 2.8, CIEMNY);
            p.linia(&[(26.0, 25.5), (17.5, 30.5), (8.0, 25.0)], 2.8, CIEMNY);
        }
        p.linia(&[(8., 18.), (8., 25.)], 2.6, CIEMNY);
        p.plama(&[(-3., 11.5), (8., 8.5), (19., 11.5), (17., 17.), (8., 21.), (-1., 17.)], CIEMNY);
        p.elipsa(4.0, 12.4, 3.8, 1.8, alfa(0xFFFFFF, 0.7));
    }
    fn uklad_glowy(&self, z: &Poza) -> Uklad {
        // Ujemny `trik` przychodzi z `calosc`: o ile jednostek (/100) głowa ugina się pod kamykiem.
        Uklad { lot: 100.0 * z.trik.min(0.0), ..Default::default() }
    }

    fn sztuczka(&self) -> (&'static str, f32) {
        ("Żongluje kamykiem", 3.0)
    }
    fn odruch(&self) -> (&'static str, f32) {
        ("Kładzie się na plecy", 3.6)
    }
    fn ruch_odruchu(&self, k: f32, z: &mut Poza) -> Uklad {
        let w = na_plecach(k);
        z.slupek = 1.0;
        z.patrz = (0.7 * (1.0 - w) * (k * 22.0).sin(), -0.3 * w);
        z.radosc = plynnie(0.34, 0.4, k) - plynnie(0.72, 0.78, k);
        // Na plecach klepie się po brzuszku, raz jedną, raz drugą łapką.
        let klep = |f: f32| (k * 62.0 + f).sin().max(0.0);
        z.lapki = (0.16 * w * klep(0.0), w * (0.12 + 0.3 * klep(PI)));
        let zamach = plynnie(0.12, 0.17, k) - plynnie(0.17, 0.24, k);
        let obrot = 7.0 * zamach - 86.0 * w + bujanie(k);
        // Najniższy punkt (głowa, plecy, stopy) zawsze leży na ziemi.
        let (s, c) = obrot.to_radians().sin_cos();
        let dol = [(118., 86., 50.), (112., 166., 32.), (97., 204., 8.), (131., 204., 8.)].iter().map(|&(x, y, r): &(f32, f32, f32)| 145.0 + (x - OS) * s + (y - 145.0) * c + r).fold(0.0, f32::max);
        // Kładzie się i wstaje małym hopem, więc ogon ma miejsce, żeby się przełożyć.
        let hop = |a: f32, b: f32| (PI * ((k - a) / (b - a)).clamp(0.0, 1.0)).sin();
        Uklad { dx: 8.0 * w, lot: dol - 212.0 + 40.0 * hop(0.19, 0.36) + 34.0 * hop(0.76, 0.92), obrot, sy: 1.0 - 0.07 * zamach, ..Default::default() }
    }
    fn calosc(&self, p: &mut Plotno, z: &Poza) -> bool {
        let t = z.trik;
        if t <= 0.0 {
            return false;
        }
        const LAPKA: P = (170.0, 196.0);
        const START: f32 = 0.3;
        const ODBICIE: f32 = 0.1;
        let w = plynnie(0.0, 0.1, t) - plynnie(0.9, 1.0, t);
        // Czubek głowy albo czapki: tu kamyk się odbija.
        let y0 = if z.stroj.czapka { 26.0 } else { 53.0 };
        let gora = |i: f32| (if i % 2.0 == 0.0 { 116.0 } else { 152.0 }, y0);
        let boczny = |u: f32| { // z łapki łukiem obok głowy na jej czubek
            let q = lerp_p(LAPKA, gora(0.0), u);
            (q.0 + 52.0 * (u * PI).sin(), q.1 - 34.0 * (u * PI).sin() * u)
        };
        let nr = ((t - START) / ODBICIE).floor();
        let u = ((t - START) / ODBICIE).fract();
        let (kamyk, dolek) = if t < START {
            (boczny(((t - 0.12) / (START - 0.12)).clamp(0.0, 1.0)), 0.0)
        } else if nr < 4.0 {
            let q = lerp_p(gora(nr), gora(nr + 1.0), u);
            ((q.0, q.1 - (y0 - 17.0) * 4.0 * u * (1.0 - u)), (PI * (u * 2.5).min(1.0)).sin() * 6.0)
        } else {
            let v = ((t - START - 4.0 * ODBICIE) / 0.17).clamp(0.0, 1.0);
            (boczny(1.0 - v), (PI * (v * 4.0).min(1.0)).sin() * 6.0)
        };
        let g = srodek_glowy(self, &Poza { siad: 1.0, sen: 0.0, ..*z });
        let patrz = lerp_p(z.patrz, (((kamyk.0 - g.0) / 50.0).clamp(-1.0, 1.0), ((kamyk.1 - g.1) / 50.0).clamp(-1.0, 0.8)), w);
        rysuj(p, self, &Poza {
            trik: -(9.0 * w + dolek) / 100.0,
            siad: lerp(z.siad, 1.0, w),
            sen: lerp(z.sen, 0.0, w),
            ruch: z.ruch * (1.0 - w),
            radosc: if t > 0.87 && t < 0.97 { 1.0 } else { z.radosc },
            patrz,
            ..*z
        });
        let s = plynnie(0.03, 0.1, t) - plynnie(0.9, 0.97, t);
        if s > 0.01 {
            p.przesun(kamyk.0, kamyk.1);
            p.obroc(t * 900.0, 0.0, 0.0);
            p.skaluj(s, s, 0.0, 0.0);
            p.plama(&[(-10., -2.), (-5., -8.5), (4., -8.), (10.5, -1.), (7., 6.5), (-3., 8.), (-9., 4.)], pion(-9.0, 0xD5DCE6, 9.0, 0x8E98AD));
            p.elipsa(-3.0, -3.5, 3.6, 2.2, alfa(0xFFFFFF, 0.7));
        }
        true
    }

    fn domek(&self) -> &'static str {
        "norka nad wodą"
    }
    fn w_domku(&self) -> P {
        (-6.0, -7.0)
    }
    fn domek_tyl(&self, p: &mut Plotno, _czas: f32) {
        p.plama(&[(22., 208.), (30., 150.), (60., 94.), (112., 70.), (164., 94.), (194., 150.), (202., 208.), (112., 214.)], 0x6E4636);
        // Gałęzie ułożone wzdłuż łuku norki, od zewnątrz do środka.
        for (r, n) in [(1.0, 11), (0.87, 10), (0.74, 9)] {
            for i in 0..n {
                let a = lerp(184.0, 356.0, (i as f32 + 0.5) / n as f32).to_radians();
                let nr = i * 3 + n;
                let skos = ((nr * 29) % 36) as f32 - 18.0;
                galaz(p, 112.0 + a.cos() * 84.0 * r, 203.0 + a.sin() * 126.0 * r, a.to_degrees() + 90.0 + skos, 23.0, nr);
            }
        }
        p.plama(&[(58., 206.), (56., 162.), (70., 126.), (95., 109.), (129., 109.), (154., 126.), (168., 162.), (166., 206.), (112., 212.)], promien((112., 200.), 100.0, 0x7A4C42, 0x3F282E));
        p.elipsa(112.0, 206.0, 54.0, 9.0, 0xC9A06B);
        for (x, y, k) in [(38., 128., -40.), (178., 112., 35.), (92., 76., -12.)] {
            for d in [-28.0, 22.0] {
                p.grupa(|p| {
                    p.przesun(x, y);
                    p.obroc(k + d, 0.0, 0.0);
                    p.plama(&[(0., 2.), (-6., -8.), (0., -20.), (6., -8.)], if d > 0.0 { 0x86C766 } else { 0x64AE5C });
                });
            }
        }
    }
    fn domek_przod(&self, p: &mut Plotno, czas: f32) {
        for (x, y, kat, d, nr) in [(40., 207., 6., 24., 1), (182., 207., -7., 24., 2), (76., 211., -4., 26., 3), (146., 211., 5., 26., 4), (111., 212., 1., 24., 0)] {
            galaz(p, x, y, kat, d, nr);
        }
        // Woda faluje przed wejściem.
        let f = |x: f32| (czas * 1.7 + x * 0.05).sin() * 1.6;
        let fala: Vec<P> = (0..=10).map(|i| 12.0 + i as f32 * 20.0).map(|x| (x, 217.0 + f(x) + if (x as i32 / 20) % 2 == 0 { 1.5 } else { -1.5 })).collect();
        let mut woda = fala.clone();
        woda.extend([(214., 224.), (180., 231.), (112., 233.), (44., 231.), (10., 224.)]);
        p.plama(&woda, pion(214.0, 0x8FDCEB, 233.0, 0x4FA9D6));
        p.linia(&fala, 3.2, alfa(0xFFFFFF, 0.85));
        for (x, y) in [(60., 225.), (128., 227.), (172., 224.)] {
            p.linia(&[(x - 8.0 + f(x), y), (x + 8.0 + f(x), y)], 2.4, alfa(0xFFFFFF, 0.6));
        }
    }
}

/// Ile wydra leży na plecach w danej chwili odruchu.
fn na_plecach(k: f32) -> f32 {
    plynnie(0.18, 0.36, k) - plynnie(0.76, 0.92, k)
}

/// Kołysanie na plecach w stopniach.
fn bujanie(k: f32) -> f32 {
    5.0 * (k * 31.0).sin() * (plynnie(0.36, 0.42, k) - plynnie(0.68, 0.75, k))
}

fn galaz(p: &mut Plotno, x: f32, y: f32, kat: f32, d: f32, nr: usize) {
    let k = [0xA8704A, 0x8D5A3E, 0xBC8557, 0x9A6545][nr % 4];
    p.grupa(|p| {
        p.przesun(x, y);
        p.obroc(kat, 0.0, 0.0);
        p.linia(&[(-d, 1.0), (0.0, -1.0), (d, 1.0)], 11.5, k);
        p.linia(&[(-d + 3.0, -2.0), (0.0, -4.0), (d - 5.0, -2.0)], 2.6, alfa(jasniej(k, 0.6), 0.45));
        p.elipsa(d, 1.0, 4.4, 5.6, 0xF0D0A0);
        p.elipsa(d, 1.0, 2.0, 2.8, alfa(k, 0.6));
    });
}

/// Odmiany do wyboru w oknie; pierwsza jest domyślna.
pub const ODMIANY: &[super::Odmiana] = &[
    ("Europejska", &EUROPEJSKA),
    ("Kałan morski", &Zwierzak {
        futro: 0x6E5045,
        lapki: 0x5C4139,
        jasne: 0xE9D9C2,
        gdzie: Jasne::Glowa,
        wasy: 0x9A8272,
        uszy: (0.72, 14.0),
        ogon: (0.78, 1.0),
        ..EUROPEJSKA
    }),
    ("Arirania", &Zwierzak {
        futro: 0x7E5140,
        lapki: 0x6B4335,
        jasne: 0xFFE9BE,
        gdzie: Jasne::Gardlo,
        pysk: 0xB98A72,
        wasy: 0xE8CDB4,
        uszy: (0.75, 8.0),
        ogon: (1.0, 1.35),
    }),
    ("Wyderka orientalna", &Zwierzak {
        futro: 0xA39081,
        lapki: 0x8C796B,
        jasne: 0xFFF7EA,
        uszy: (1.12, 2.0),
        ogon: (0.92, 0.8),
        ..EUROPEJSKA
    }),
];

const EUROPEJSKA: Zwierzak = Zwierzak {
    futro: 0xB07F5E,
    lapki: 0x9C6B4E,
    jasne: 0xFBE7CB,
    gdzie: Jasne::Policzki,
    pysk: 0xFFF6E6,
    wasy: 0x7A5244,
    uszy: (1.0, 0.0),
    ogon: (1.0, 1.0),
};

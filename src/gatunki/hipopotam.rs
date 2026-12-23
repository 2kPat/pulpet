use super::zolw::{plynnie, szeroki_usmiech};
use crate::{plotno::*, szkielet::*};
use std::f32::consts::{PI, TAU};

const WODA: u32 = 0x63BDEC;

fn gorka(a: f32, b: f32, t: f32) -> f32 {
    (PI * ((t - a) / (b - a)).clamp(0.0, 1.0)).sin()
}
/// Wysokość zwierzaka w kałuży: zamach w górę, zanurzenie po nozdrza, wyskok z lekkim przestrzeleniem.
fn wynurzenie(t: f32) -> f32 {
    1.0 + 0.05 * gorka(0.06, 0.16, t) - 0.66 * (plynnie(0.14, 0.23, t) - plynnie(0.67, 0.75, t)) + 0.07 * gorka(0.73, 0.85, t)
}

/// Ziewnięcie w odruchu: 1 = paszcza otwarta na oścież.
fn ziew(k: f32) -> f32 {
    plynnie(0.16, 0.4, k) - plynnie(0.7, 0.82, k)
}

pub struct Zwierzak {
    futro: u32,
    lapki: u32,
    pysk: u32,
    /// Różowe wnętrze uszu, brzuszek i okolice oczu.
    roz: u32,
    nozdrza: u32,
    /// Wielkość głowy i pyszczka względem hipopotama nilowego.
    glowa: f32,
    szer: f32,
    /// Szare łaty jasnej odmiany.
    laty: Option<u32>,
}
impl Postac for Zwierzak {
    fn futro(&self) -> u32 {
        self.futro
    }
    fn lapki(&self) -> u32 {
        self.lapki
    }
    fn ogon(&self, p: &mut Plotno, z: &Poza) {
        // Krótki ogonek-wiosełko; hipopotamy naprawdę nim kręcą.
        let maj = rytm(z.czas, 2.0, 0.8, z.sen, 0.0) * 9.0 + (z.czas * 16.0).sin() * 16.0 * z.radosc + (z.krok * TAU).sin() * 9.0 * z.ruch;
        // Od tyłu leży w bok, żeby nie wpadał pod podłogę.
        p.obroc(maj + 18.0 * z.zlosc - 22.0 * z.smutek + 60.0 * z.tyl, 2.0, 0.0);
        p.linia(&[(6., 0.), (-7., 2.), (-14., 12.)], 9.5, self.futro);
        p.plama(&[(-9., 9.), (-10., 20.), (-17., 25.), (-21., 18.), (-18., 9.)], ciemniej(self.futro, 0.35));
    }
    fn wzor_tulowia(&self, p: &mut Plotno, z: &Poza) {
        let siad = z.siad.max(z.slupek);
        p.elipsa(lerp(126.0, 134.0, z.sen), lerp(lerp(202.0, 192.0, siad), 212.0, z.sen), 54.0, lerp(22.0, 36.0, siad * (1.0 - z.sen)), alfa(self.roz, 0.75));
        if let Some(k) = self.laty {
            let (x, y) = lerp_p(lerp_p((82., 158.), (86., 170.), z.siad), (70., 180.), z.sen);
            p.plama(&[(x - 12.0, y - 2.0), (x - 4.0, y - 11.0), (x + 9.0, y - 7.0), (x + 8.0, y + 4.0), (x - 5.0, y + 7.0)], k);
            p.elipsa(x + 24.0, y - 2.0, 6.0, 4.5, k);
            p.elipsa(x + 17.0, y + 13.0, 4.0, 3.2, k);
        }
    }
    fn uszy_tyl(&self, p: &mut Plotno, z: &Poza) {
        let t = -z.trik;
        let furkot = (t * 190.0).sin() * 26.0 * (gorka(0.36, 0.46, t) + gorka(0.54, 0.64, t));
        let drgniecie = (z.czas * 0.8).sin().max(0.0).powi(14) * (z.czas * 32.0).sin() * 14.0;
        let maj = furkot + drgniecie + (z.krok * TAU * 2.0).cos() * 5.0 * z.ruch + 26.0 * z.smutek + 20.0 * z.zlosc + (z.czas * 13.0).sin() * 7.0 * z.radosc + 8.0 * z.sen;
        for (x, s) in [(-39.0, 1.0), (43.0, -1.0)] {
            p.grupa(|p| {
                p.przesun(x, -31.0);
                p.skaluj(s, 1.0, 0.0, 0.0);
                p.obroc(-38.0 - maj, 0.0, 9.0);
                p.plama(&[(-6., 9.), (-10.5, -3.), (-6., -13.), (5., -13.), (10., -3.), (6., 9.)], ciemniej(self.futro, 0.12));
                if z.tyl < 0.5 {
                    p.elipsa(0.0, -3.5, 5.2, 6.6, self.roz);
                }
            });
        }
    }
    fn wzor_glowy(&self, p: &mut Plotno, _z: &Poza) {
        for (x, y) in self.oczy() {
            p.elipsa(x, y, 24.0, 24.0, Farba::Promien { s: (x, y), r: 24.0, c0: kolor(self.roz, 0.9), c1: kolor(self.roz, 0.0) });
        }
        if let Some(k) = self.laty {
            p.plama(&[(8., -52.), (12., -36.), (24., -28.), (37., -31.), (48., -48.)], k);
            for (x, y, r) in [(0., -33., 4.), (-44., -3., 6.), (-38., 8., 3.5), (18., -21., 3.)] {
                p.elipsa(x, y, r, r * 0.8, k);
            }
        }
    }
    fn oczy(&self) -> [P; 2] {
        [(-17.0, -4.0), (33.0, -4.0)]
    }
    fn pyszczek(&self, p: &mut Plotno, z: &Poza) {
        p.skaluj(self.szer, self.szer, 8.0, 18.0);
        // Szeroki pyszczek z dwoma garbkami na nozdrza; przy ziewaniu opada cały dół.
        let zi = ziew(z.odruch);
        let w = 27.0 * zi;
        let ksztalt = |d: f32| plama(&[(-13., 12. - d), (8., 15.5 - d), (29., 12. - d), (46., 19. - d), (53., 33. + w * 0.3), (45., 46. + w), (26., 50.5 + w), (8., 51.5 + w), (-10., 50.5 + w), (-29., 46. + w), (-39.5, 33. + w * 0.3), (-34., 20. - d)]);
        p.wypelnij(&ksztalt(3.0), alfa(ciemniej(self.futro, 0.55), 0.22));
        p.wypelnij(&ksztalt(0.0), pion(11.0, jasniej(self.pysk, 0.22), 52.0 + w, ciemniej(self.pysk, 0.06)));
        for (x, k) in [(-11.0, 12.0), (27.0, -12.0)] {
            p.grupa(|p| {
                p.obroc(k, x, 21.0);
                p.elipsa(x, 21.0, 4.6, 5.8, self.nozdrza);
            });
            p.linia(&[(x - 3.5, 14.2), (x + 3.5, 14.2)], 2.6, alfa(0xFFFFFF, 0.4));
        }
        for x in [-25.0, 41.0] {
            p.elipsa(x, 33.0, 8.5, 5.6, alfa(0xFF7F86, 0.42 + 0.2 * z.radosc));
        }
        if zi > 0.02 {
            let s = lerp(19.0, 31.0, zi);
            p.skaluj(1.0, zi, 8.0, 33.0);
            let paszcza = plama(&[(8. - s, 34.), (-6., 30.), (22., 30.), (8. + s, 34.), (8. + s, 52.), (8. + s * 0.72, 69.), (8., 74.), (8. - s * 0.72, 69.), (8. - s, 52.)]);
            p.wypelnij(&paszcza, pion(30.0, 0x7A2740, 72.0, 0xB8405A));
            p.przytnij(&paszcza, |p| {
                p.elipsa(8.0, 72.0, 20.0, 18.0, 0xFF8E97);
                p.linia(&[(8., 58.), (8., 74.)], 2.6, alfa(0xD9566B, 0.6));
            });
            // Górne siekacze i duże dolne kły.
            for x in [0.0, 16.0] {
                p.plama(&[(x - 4.0, 29.), (x - 3.4, 35.), (x, 37.5), (x + 3.4, 35.), (x + 4.0, 29.)], 0xFFFDF4);
            }
            for x in [-12.0, 28.0] {
                p.plama(&[(x - 5.0, 70.), (x - 4.8, 55.), (x, 50.), (x + 4.8, 55.), (x + 5.0, 70.), (x, 72.)], 0xFFFDF4);
            }
            return;
        }
        if z.smutek.max(z.zlosc) <= 0.5 || z.pysk >= 0.2 {
            for x in [-5.0, 21.0] {
                p.plama(&[(x - 3.4, 37.), (x - 2.8, 30.5), (x, 28.8), (x + 2.8, 30.5), (x + 3.4, 37.)], 0xFFFDF4);
            }
        }
        szeroki_usmiech(p, 8.0, 32.5, 19.0, z);
    }
    fn uklad_glowy(&self, z: &Poza) -> Uklad {
        // Ujemny `trik` przychodzi z `calosc`: tułów się zanurza, ale głowa zachowuje proporcje.
        let (k, zi) = (z.odruch, ziew(z.odruch));
        let sy = self.glowa / if z.trik < 0.0 { wynurzenie(-z.trik) } else { 1.0 };
        // Przed ziewnięciem kiwa w dół, potem odchyla głowę.
        Uklad { obrot: 6.0 * gorka(0.02, 0.24, k) - 11.0 * zi, lot: 5.0 * zi - 42.0 * (1.0 - self.glowa), sx: self.glowa, sy, ..Default::default() }
    }
    fn odruch(&self) -> (&'static str, f32) {
        ("Ziewa ogromnie", 3.0)
    }
    fn ruch_odruchu(&self, k: f32, z: &mut Poza) -> Uklad {
        // Po ziewnięciu mlaska.
        z.pysk = 0.4 * (gorka(0.83, 0.89, k) + gorka(0.9, 0.96, k));
        let s = 0.05 * ziew(k) - 0.04 * gorka(0.02, 0.24, k) - 0.03 * gorka(0.76, 0.88, k);
        Uklad { sx: 1.0 - s * 0.6, sy: 1.0 + s, ..Default::default() }
    }

    fn tyl_uklad_glowy(&self, _z: &Poza) -> Uklad {
        Uklad { lot: -42.0 * (1.0 - self.glowa), sx: self.glowa, sy: self.glowa, ..Default::default() }
    }
    fn tyl_tulowia(&self, p: &mut Plotno, _z: &Poza) {
        // Różowe boczki z wałeczkami.
        for s in [-1.0, 1.0] {
            p.elipsa(110.0 + s * 46.0, 178.0, 15.0, 30.0, alfa(self.roz, 0.6));
            for (y, d) in [(147., 15.), (160., 12.)] {
                p.linia(&[(110.0 + s * 42.0, y - 2.0), (110.0 + s * (40.0 - d * 0.6), y + 2.5), (110.0 + s * (38.0 - d), y + 1.0)], 3.0, alfa(ciemniej(self.futro, 0.6), 0.3));
            }
        }
        if let Some(k) = self.laty {
            p.plama(&[(120., 142.), (131., 137.), (141., 146.), (138., 157.), (126., 158.), (119., 151.)], k);
            for (x, y, r) in [(84., 176., 8.), (97., 187., 4.5), (112., 168., 3.8), (133., 169., 4.), (92., 149., 4.)] {
                p.elipsa(x, y, r, r * 0.8, k);
            }
        }
    }
    fn tyl_glowy(&self, p: &mut Plotno, _z: &Poza) {
        if let Some(k) = self.laty {
            p.plama(&[(-52., -20.), (-36., -44.), (-18., -50.), (-15., -36.), (-25., -26.), (-34., -12.)], k);
            for (x, y, r) in [(-7., -28., 4.), (24., -14., 6.5), (34., -4., 3.8), (12., 6., 3.2), (-30., 14., 5.)] {
                p.elipsa(x, y, r, r * 0.8, k);
            }
        }
        // Fałdki na grubym karku.
        for (y, d) in [(26., 19.), (35., 14.)] {
            p.linia(&[(-d, y), (0.0, y + 3.4), (d, y)], 3.0, alfa(ciemniej(self.futro, 0.6), 0.3));
        }
    }
    /// Buja się na fali i zanurza na każde uderzenie, a potem baletnica: na palcach, z łapkami nad głową.
    fn ruch_tanca(&self, b: f32, z: &mut Poza) -> Option<Uklad> {
        let (bum, bok, t) = (bum(b), na_boki(b), b.rem_euclid(8.0));
        let balet = plynnie(3.5, 4.2, t) - plynnie(7.3, 8.0, t);
        let fala = 1.0 - balet;
        z.slupek = balet;
        z.lapki = (0.95, 0.95);
        z.pysk = 0.9 * (1.0 - bum) * fala;
        (z.radosc, z.merda) = (1.0, 26.0 * (b * TAU).sin());
        z.glowa = (5.0 * bok * balet, 9.0 * bum * fala, 4.0 * bok * fala - 9.0 * bok * balet);
        Some(Uklad {
            dx: 13.0 * (b * PI / 2.0).sin() * balet,
            lot: 14.0 * (1.0 - bum) * balet,
            obrot: 2.5 * bok * fala + 5.0 * bok * balet,
            sx: 1.0 + 0.08 * bum * fala + 0.03 * bum * balet,
            sy: 1.0 - 0.15 * bum * fala - 0.04 * bum * balet,
        })
    }

    fn sztuczka(&self) -> (&'static str, f32) {
        ("Nurkuje w kałuży", 3.8)
    }
    fn calosc(&self, p: &mut Plotno, z: &Poza) -> bool {
        let t = z.trik;
        // Zaciska oczy przy ziewaniu; silnik mruga po swojemu, więc powieki domyka rysunek.
        let mrug = plynnie(0.2, 0.32, z.odruch) - plynnie(0.76, 0.84, z.odruch);
        if t <= 0.0 && mrug > z.mrug {
            rysuj(p, self, &Poza { mrug, ..*z });
            return true;
        }
        if t <= 0.0 {
            return false;
        }
        let k = plynnie(0.0, 0.1, t) - plynnie(0.9, 1.0, t);
        let na_boki = gorka(0.26, 0.44, t) - gorka(0.44, 0.62, t);
        let z0 = Poza {
            trik: -t,
            ruch: 0.0,
            sen: z.sen * (1.0 - plynnie(0.0, 0.08, t) + plynnie(0.92, 1.0, t)),
            mrug: z.mrug.max(gorka(0.19, 0.25, t)),
            radosc: if t > 0.74 && t < 0.93 { 1.0 } else { z.radosc },
            patrz: (z.patrz.0 * (1.0 - k) + na_boki, z.patrz.1 * (1.0 - k) + gorka(0.0, 0.14, t)),
            ..*z
        };
        let woda = |p: &mut Plotno, f: &dyn Fn(&mut Plotno)| {
            p.grupa(|p| {
                p.skaluj(k.max(0.01), k.max(0.01), 120.0, 210.0);
                f(p);
            })
        };
        woda(p, &|p| p.elipsa(120.0, 206.0, 103.0, 20.0, jasniej(WODA, 0.35)));
        p.grupa(|p| {
            p.skaluj(1.0, wynurzenie(t), 0.0, 206.0);
            rysuj(p, self, &z0);
        });
        let fala = |i: f32| (z.czas * 4.0 + i * 2.1).sin() * 1.3;
        woda(p, &|p| {
            p.plama(&[(17., 206.), (66., 201. + fala(0.)), (120., 200. + fala(1.)), (174., 201. + fala(2.)), (223., 206.), (196., 219.), (120., 226.), (44., 219.)], pion(200.0, WODA, 226.0, ciemniej(WODA, 0.12)));
            p.linia(&[(44., 209.), (62., 212.), (82., 213.)], 3.0, alfa(0xFFFFFF, 0.65));
            p.linia(&[(176., 212.), (196., 209.)], 3.0, alfa(0xFFFFFF, 0.65));
        });
        let kropla = |p: &mut Plotno, x: f32, y: f32, r: f32| {
            p.elipsa(x, y, r, r * 1.15, WODA);
            p.elipsa(x - r * 0.3, y - r * 0.35, r * 0.3, r * 0.35, alfa(0xFFFFFF, 0.85));
        };
        // Plusk przy zanurzeniu i wynurzeniu, a na koniec fontanna z nozdrzy.
        for (start, sila) in [(0.19, 1.0), (0.68, 1.25)] {
            let u = (t - start) / 0.17;
            if (0.0..1.0).contains(&u) {
                for i in 0..10 {
                    let b = (0.4 + (i / 2) as f32 * 0.15) * if i % 2 == 0 { -1.0 } else { 1.0 };
                    let h = (46.0 + (i * 7 % 4) as f32 * 9.0) * sila;
                    kropla(p, 122.0 + b * (62.0 + 34.0 * u), 202.0 - 4.0 * h * u * (1.0 - u), 6.0 * (1.0 - u * 0.7));
                }
            }
        }
        let g = srodek_glowy(self, &z0);
        for i in 0..14 {
            let u = (t - 0.75 - (i / 2) as f32 * 0.013) / 0.1;
            if (0.0..1.0).contains(&u) {
                let b = if i % 2 == 0 { -1.0 } else { 1.0 };
                kropla(p, g.0 + 8.0 + b * (19.0 + 66.0 * u), g.1 + 18.0 - 270.0 * u * (1.0 - u) + 30.0 * u, 6.5 * (1.0 - u * 0.6));
            }
        }
        true
    }

    fn domek(&self) -> &'static str {
        "błotne spa"
    }
    fn w_domku(&self) -> P {
        (-4.0, -6.0)
    }
    fn domek_tyl(&self, p: &mut Plotno, czas: f32) {
        // Wachlarz wielkich liści bananowca.
        for (i, (kat, dl, k)) in [(-66., 100., 0x4FA36A), (62., 104., 0x4FA36A), (-40., 138., 0x5DB574), (38., 140., 0x5DB574), (-13., 160., 0x74C985), (14., 156., 0x68BF7C)].into_iter().enumerate() {
            p.grupa(|p| {
                p.obroc(kat + (czas * 1.1 + i as f32 * 1.7).sin() * 1.5, 112.0, 196.0);
                p.przesun(112.0, 196.0);
                p.plama(&[(-8., 0.), (-23., -dl * 0.4), (-20., -dl * 0.75), (0., -dl), (20., -dl * 0.75), (23., -dl * 0.4), (8., 0.)], pion(-dl, jasniej(k, 0.16), 0.0, ciemniej(k, 0.2)));
                p.linia(&[(0., 0.), (0., -dl * 0.9)], 3.6, jasniej(k, 0.45));
                for j in 1..6 {
                    let y = -dl * (0.16 + 0.125 * j as f32);
                    for s in [-1.0, 1.0] {
                        p.linia(&[(0., y), (s * 14.0, y - 11.0)], 2.2, alfa(jasniej(k, 0.45), 0.7));
                    }
                }
            });
        }
        p.elipsa(112.0, 206.0, 98.0, 21.0, 0x9B6B4C);
        p.elipsa(112.0, 205.0, 90.0, 17.0, 0xB98563);
    }
    fn domek_przod(&self, p: &mut Plotno, czas: f32) {
        // Błoto z przodu, leniwie bulgocze.
        p.plama(&[(22., 209.), (60., 211.), (112., 213.), (164., 211.), (202., 209.), (182., 221.), (112., 227.), (42., 221.)], pion(208.0, 0xB98563, 227.0, 0x8F6043));
        for (i, x) in [74.0, 116.0, 150.0].into_iter().enumerate() {
            let u = (czas * 0.35 + i as f32 * 0.37).fract();
            let r = 6.5 * plynnie(0.0, 0.7, u) * (1.0 - plynnie(0.92, 1.0, u));
            if r > 0.3 {
                p.elipsa(x, 217.0 - r * 0.3, r, r * 0.8, 0xCB9A78);
                p.elipsa(x - r * 0.3, 217.0 - r * 0.6, r * 0.3, r * 0.22, alfa(0xFFFFFF, 0.6));
            }
        }
        for (x, y, r, k) in [(24., 213., 13., 0xB9BBC6), (43., 222., 10., 0xA3A6B4), (182., 221., 11., 0xA3A6B4), (201., 212., 14., 0xB9BBC6)] {
            p.elipsa(x, y, r, r * 0.74, pion(y - r, jasniej(k, 0.3), y + r, ciemniej(k, 0.15)));
        }
        // Czapelka złotawa: w naturze też trzyma się hipopotamów.
        p.grupa(|p| {
            p.przesun(202.0, 203.0);
            let kiw = (czas * 1.7).sin().max(0.0).powi(6) * 7.0;
            for x in [-3.0, 3.0] {
                p.linia(&[(x, -14.), (x, 0.)], 2.4, 0xF0A23C);
            }
            p.plama(&[(-15., -22.), (-4., -29.), (8., -26.), (10., -17.), (0., -11.), (-9., -14.)], 0xFFFFFF);
            p.linia(&[(5., -23.), (9., -34.), (5., -43. + kiw)], 6.5, 0xFFFFFF);
            p.elipsa(3.0, -45.0 + kiw, 7.0, 6.2, 0xFFFFFF);
            p.elipsa(4.0, -50.0 + kiw, 4.5, 3.0, 0xF7CF94);
            p.plama(&[(-3., -47. + kiw), (-15., -43. + kiw), (-3., -42. + kiw)], 0xF7A63C);
            p.elipsa(0.0, -46.0 + kiw, 1.5, 1.8, CIEMNY);
        });
    }
}

const NILOWY: Zwierzak = Zwierzak { futro: 0xB0A0BC, lapki: 0x9C8CA9, pysk: 0xD9B3C2, roz: 0xF0B6C0, nozdrza: 0x6B4A62, glowa: 1.0, szer: 1.0, laty: None };

/// Odmiany do wyboru w oknie; pierwsza jest domyślna.
pub const ODMIANY: &[super::Odmiana] = &[
    ("Nilowy", &NILOWY),
    ("Karłowaty", &Zwierzak { futro: 0x716A7C, lapki: 0x625B6D, pysk: 0xA9979F, roz: 0xD9A3AC, nozdrza: 0x433443, glowa: 0.93, szer: 0.82, laty: None }),
    ("Różowy", &Zwierzak { futro: 0xF6BEC1, lapki: 0xEBAAB1, pysk: 0xF9C9C9, roz: 0xF795A4, nozdrza: 0xB25F74, laty: Some(0xB3A3B4), ..NILOWY }),
];

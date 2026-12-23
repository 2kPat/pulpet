use super::{panda::{gladko, jasne_powieki, obwodka_oczu}, pandka::{druga_czesc, kolysze, kosmyki}};
use crate::{plotno::*, ptak::gorka, szkielet::*};
use std::f32::consts::TAU;

pub struct Zwierzak {
    futro: u32,
    /// Łapki, prążki na ogonie i dół maski.
    ciemne: u32,
    /// Góra maski, pasek na czole i dół wnętrza ucha: trochę jaśniejsze od `ciemne`.
    maska: u32,
    pasek: u32,
    ucho: u32,
    /// Brwi, pyszczek i brzeg uszu, niżej jego cień i brzuszek.
    jasne: u32,
    cien: u32,
    brzuch: u32,
}
const SZARY: Zwierzak = Zwierzak { futro: 0xA3A0AE, ciemne: 0x463E4C, maska: 0x554C5B, pasek: 0x645B6C, ucho: 0x6A6172, jasne: 0xFAF5F0, cien: 0xD8D2D8, brzuch: 0xE6E1E6 };
const BLOND: Zwierzak = Zwierzak { futro: 0xF0D9AE, ciemne: 0xAB7644, maska: 0xB98552, pasek: 0xD0A26C, ucho: 0xC99A6A, jasne: 0xFFFBF2, cien: 0xF0DFC2, brzuch: 0xFFF3DC };
const RUDY: Zwierzak = Zwierzak { futro: 0xCB8148, ciemne: 0x6B3A2C, maska: 0x7A4634, pasek: 0x8C5238, ucho: 0x8E5A44, jasne: 0xFFF0DD, cien: 0xEBCDB0, brzuch: 0xF3D2AC };
const CIEMNY_SZOP: Zwierzak = Zwierzak { futro: 0x54474A, ciemne: 0x2C2428, maska: 0x352B30, pasek: 0x382E32, ucho: 0x453A3F, jasne: 0xA8979A, cien: 0x7E6F73, brzuch: 0x736468 };

impl Postac for Zwierzak {
    fn futro(&self) -> u32 {
        self.futro
    }
    fn lapki(&self) -> u32 {
        self.ciemne
    }
    fn ogon(&self, p: &mut Plotno, z: &Poza) {
        let m = rytm(z.czas, 2.4, 10.0, z.radosc, 0.0) * lerp(3.5, 5.0, z.radosc) * (1.0 - z.sen * 0.8) + ((z.krok - 0.2) * TAU).sin() * 3.5 * z.ruch;
        p.przesun(0.0, -9.0 * z.tyl);
        p.obroc(m - 3.0 * z.zlosc, 0.0, 0.0);
        let os = miedzy(
            &[(8., 2.), (-12., 6.), (-29., -8.), (-34., -34.), (-28., -62.), (-15., -84.)],
            &[(10., 4.), (-8., 8.), (-21., 0.), (-23., -20.), (-10., -38.), (12., -46.)],
            z.sen.max(z.smutek * 0.7),
        );
        const W: [f32; 6] = [9.0, 13.0, 16.5, 18.0, 16.5, 7.0];
        let bok = |i: usize, s: f32| {
            let (dx, dy) = kierunek(os[i.max(1) - 1], os[(i + 1).min(5)]);
            (os[i].0 - dy * s * W[i], os[i].1 + dx * s * W[i])
        };
        let obrys: Vec<P> = (0..6).map(|i| bok(i, 1.0)).chain((0..6).rev().map(|i| bok(i, -1.0))).collect();
        let ksztalt = plama(&obrys);
        p.wypelnij(&ksztalt, pion(-84.0, jasniej(self.futro, 0.3), 10.0, self.futro));
        p.przytnij(&ksztalt, |p| {
            // Prążki w poprzek ogona, końcówka cała ciemna.
            for (i, t) in [(1, 0.35), (2, 0.3), (3, 0.1), (3, 0.85), (4, 0.75), (4, 1.0)] {
                let (a, b) = (lerp_p(bok(i, 1.3), bok(i + 1, 1.3), t), lerp_p(bok(i, -1.3), bok(i + 1, -1.3), t));
                let (dx, dy) = kierunek(os[i], os[i + 1]);
                let s = lerp_p(a, b, 0.5);
                p.linia(&[a, (s.0 + dx * 3.0, s.1 + dy * 3.0), b], 9.5, self.ciemne);
            }
        });
    }
    fn wzor_tulowia(&self, p: &mut Plotno, z: &Poza) {
        p.elipsa(lerp(134.0, 122.0, z.sen), lerp(186.0, 212.0, z.sen), 33.0, lerp(34.0, 19.0, z.sen), self.brzuch);
    }
    fn wlasne_lapki(&self, z: &Poza) -> (bool, bool) {
        (z.odruch > 0.0 && z.slupek > 0.9, false)
    }
    fn na_tulowiu(&self, p: &mut Plotno, z: &Poza) {
        // Dalsza łapka pociera o bliższą: leży na brzuszku.
        if self.wlasne_lapki(z).0 {
            let (w, t) = pocieranie(z.odruch);
            let (rekaw, but) = (z.stroj.rekaw(), z.stroj.rekawiczki.then_some(But::Rekawiczka));
            lapka(p, self, ((138.0, 150.0), lerp_p((146.0, 168.0), (128.0 - 7.0 * t, 171.0 + 6.0 * t), w)), true, rekaw, but);
        }
    }
    fn uszy_tyl(&self, p: &mut Plotno, z: &Poza) {
        let maj = (z.czas * 1.9).sin() * 1.5 + (z.krok * TAU * 2.0).cos() * 5.0 * z.ruch + (z.czas * 12.0).sin() * 3.5 * z.radosc;
        for (x, s) in [(-35.0, 1.0), (41.0, -1.0)] {
            p.grupa(|p| {
                p.przesun(x - 3.0 * z.tyl, -28.0);
                p.skaluj(s, 1.0, 0.0, 0.0);
                p.obroc(maj * s - 10.0 - 32.0 * z.smutek * (1.0 - 0.6 * z.sen) - 26.0 * z.zlosc, 0.0, 0.0);
                p.plama(&[(-17., 14.), (-20., -8.), (-15., -26.), (-3., -33.), (11., -23.), (19., -6.), (18., 14.)], pion(-32.0, self.jasne, 4.0, self.cien));
                if z.tyl > 0.5 {
                    p.plama(&[(-15., 16.), (-16., -7.), (-11., -21.), (-3., -26.), (7., -19.), (14., -4.), (14., 16.)], pion(-26.0, self.pasek, 8.0, self.futro));
                    return;
                }
                p.plama(&[(-10., 12.), (-13., -7.), (-9., -20.), (-2., -24.), (7., -16.), (13., -3.), (11., 12.)], pion(-24.0, self.ciemne, 8.0, self.ucho));
            });
        }
    }
    fn wzor_glowy(&self, p: &mut Plotno, z: &Poza) {
        // Białe brwi i pyszczek, na tym czarna maska, przez czoło ciemny pasek.
        p.plama(&[(8., -4.), (-4., -17.), (-20., -21.), (-40., -12.), (-60., 8.), (-58., 36.), (-20., 54.), (8., 58.), (36., 54.), (74., 36.), (76., 8.), (56., -12.), (36., -21.), (20., -17.)], self.jasne);
        p.plama(&[(8., -54.), (15., -36.), (14., -12.), (8., 6.), (2., -12.), (1., -36.)], self.pasek);
        p.plama(&[(8., 2.), (-4., -8.), (-20., -10.), (-37., 0.), (-54., 18.), (-46., 28.), (-26., 27.), (-7., 22.), (8., 13.), (23., 22.), (42., 27.), (62., 28.), (70., 18.), (53., 0.), (36., -10.), (20., -8.)], pion(-10.0, self.maska, 28.0, self.ciemne));
        obwodka_oczu(p, self.oczy(), z);
    }
    fn tyl_tulowia(&self, p: &mut Plotno, _z: &Poza) {
        p.plama(&[(110., 108.), (124., 128.), (128., 160.), (119., 190.), (110., 202.), (101., 190.), (92., 160.), (96., 128.)], alfa(self.pasek, 0.45));
        kosmyki(p, &[(110., 146.), (100., 159.), (120., 159.), (110., 172.)], self.ciemne);
    }
    /// Pasek z czoła biegnie przez głowę aż na kark.
    fn tyl_glowy(&self, p: &mut Plotno, _z: &Poza) {
        p.plama(&[(-7., -54.), (7., -54.), (9., -26.), (8., 10.), (16., 56.), (-16., 56.), (-8., 10.), (-9., -26.)], alfa(self.pasek, 0.75));
        kosmyki(p, &[(-22., -12.), (22., -12.), (-26., 10.), (26., 10.)], self.pasek);
    }
    fn je_popcorn(&self) -> crate::tyl::Je {
        crate::tyl::Je::Lapka
    }
    /// Didżej: jedna łapka przy słuchawce, druga skreczuje. Potem skrada się na bok, rozgląda i wraca, jakby nigdy nic.
    fn ruch_tanca(&self, b: f32, z: &mut Poza) -> Option<Uklad> {
        let (t, kradnie, bum) = (b.rem_euclid(8.0), druga_czesc(b), bum(b));
        z.slupek = 1.0 - kradnie;
        z.lapki = (0.74 + 0.03 * bum, 0.36 + 0.26 * (b * TAU * 2.0).cos());
        let krok = gorka(t, 4.2, 5.0) + gorka(t, 6.2, 7.0);
        (z.krok, z.ruch) = ((b * 1.25).rem_euclid(1.0).max(0.001), 0.8 * krok * kradnie);
        // Zatrzymany zerka przez ramię, a na końcu w drugą stronę.
        z.patrz = lerp_p((0.5, 0.4), (gorka(t, 6.9, 7.8) - 1.3 * gorka(t, 4.9, 6.3), 0.0), kradnie);
        z.radosc = (t < 3.6) as u8 as f32;
        z.glowa = (0.0, lerp(9.0 * bum, 5.0 + 2.0 * bum, kradnie), lerp(-9.0 + 7.0 * bum, 6.0 * z.patrz.0, kradnie));
        z.merda = lerp(7.0 * na_boki(b), 10.0 * bum - 6.0, kradnie);
        let u = kolysze(7.0 * na_boki(b) * (1.0 - kradnie), 14.0);
        Some(Uklad { dx: u.dx + 16.0 * (gladko(t, 4.2, 5.0) - gladko(t, 6.2, 7.0)), sy: 1.0 - lerp(0.08 * bum, 0.07 - 0.03 * krok, kradnie), ..u })
    }
    fn pyszczek(&self, p: &mut Plotno, z: &Poza) {
        jasne_powieki(p, self.oczy(), z);
        usmiech(p, 8.0, 21.0, z);
        p.plama(&[(0., 13.5), (8., 11.5), (16., 13.5), (13.5, 19.5), (8., 23.), (2.5, 19.5)], CIEMNY);
        p.elipsa(5.5, 14.8, 2.8, 1.6, alfa(0xFFFFFF, 0.75));
    }

    fn sztuczka(&self) -> (&'static str, f32) {
        ("Myje jabłko", 3.6)
    }
    fn odruch(&self) -> (&'static str, f32) {
        ("Zaciera łapki", 2.8)
    }
    fn ruch_odruchu(&self, k: f32, z: &mut Poza) -> Uklad {
        let (w, t) = pocieranie(k);
        z.slupek = 1.0;
        z.lapki = (0.13 * t, 0.0);
        // Najpierw rozgląda się, czy nikt nie widzi, potem knuje, na końcu jest z siebie zadowolony.
        z.patrz = lerp_p(((k * 26.0).sin(), 0.0), (0.4, 0.8), w);
        z.radosc = gladko(k, 0.62, 0.68) - gladko(k, 0.94, 1.0);
        Uklad { obrot: 2.5 * (k * 24.0).sin() * w, sy: 1.0 - 0.02 * w + 0.012 * t, ..Default::default() }
    }
    fn calosc(&self, p: &mut Plotno, z: &Poza) -> bool {
        let t = z.trik;
        if t <= 0.0 {
            return false;
        }
        const DX: f32 = -12.0;
        let siad = gladko(t, 0.0, 0.08) - gladko(t, 0.93, 1.0);
        let balia = gladko(t, 0.07, 0.16) - gladko(t, 0.86, 0.94);
        let rece = gladko(t, 0.15, 0.22) - gladko(t, 0.8, 0.87);
        let szoruje = gladko(t, 0.22, 0.26) - gladko(t, 0.58, 0.62);
        let pokaz = gladko(t, 0.6, 0.68) - gladko(t, 0.8, 0.87);
        let ruch = (t * 85.0).sin() * szoruje;
        let z0 = Poza {
            trik: 0.0,
            ruch: 0.0,
            siad: z.siad.max(siad),
            sen: z.sen * (1.0 - siad),
            radosc: z.radosc.max(pokaz),
            patrz: lerp_p(z.patrz, (0.5, 0.9), rece * (1.0 - pokaz)),
            ..*z
        };
        let jablko = lerp_p((151.0 + ruch * 3.0, 168.0 - ruch.abs() * 2.0), (189.0, 139.0 + (t * 60.0).sin() * 1.5), pokaz);
        // Bańki unoszą się znad balii za plecami szopa, żeby nie zasłaniać buzi.
        for i in 0..9 {
            let f = (t * 2.2 + i as f32 * 0.618).fract();
            let sila = gladko(t, 0.24, 0.3) - gladko(t, 0.78, 0.88);
            let r = (6.0 + (i * 5 % 7) as f32) * sila * (f * 7.0).min(1.0) * ((1.0 - f) * 12.0).min(1.0);
            let x = 152.0 + (i * 47 % 66) as f32 + (f * 6.0 + i as f32).sin() * 5.0;
            banka(p, x, 176.0 - f * 155.0, r);
        }
        p.grupa(|p| {
            p.przesun(DX * siad, 0.0);
            p.obroc(ruch * 1.4, OS, ZIEMIA);
            rysuj(p, self, &z0);
        });
        let (rekaw, but) = (z.stroj.rekaw(), z.stroj.rekawiczki.then_some(But::Rekawiczka));
        // Ręce startują dokładnie tam, gdzie siedzący szop trzyma przednie łapki, więc podmiany nie widać.
        let reka = |p: &mut Plotno, a: P, b: P, cel: P, dalsza: bool| {
            lapka(p, self, ((a.0 + DX, a.1), lerp_p((b.0 + DX, b.1), cel, rece)), dalsza, rekaw, but);
        };
        let widac = siad > 0.99;
        if widac {
            reka(p, (139., 172.), (149., 204.), (jablko.0 + 11.0 + ruch * 6.0 - 18.0 * pokaz, jablko.1 + 4.0 + 9.0 * pokaz), true);
        }
        let s = gladko(t, 0.17, 0.22) - gladko(t, 0.8, 0.86);
        if s > 0.03 {
            p.grupa(|p| {
                p.przesun(jablko.0, jablko.1);
                p.skaluj(s * (1.0 + 0.12 * pokaz), s * (1.0 + 0.12 * pokaz), 0.0, 0.0);
                p.obroc(ruch * 14.0, 0.0, 0.0);
                p.plama(&[(0., -10.), (8., -13.), (14., -5.), (12., 7.), (5., 13.), (0., 11.5), (-5., 13.), (-12., 7.), (-14., -5.), (-8., -13.)], promien((-4.0, -5.0), 20.0, 0xF7645C, 0xD23A45));
                p.linia(&[(0., -10.), (2., -17.)], 2.8, 0x6B4132);
                p.plama(&[(2., -14.), (8., -20.), (14., -18.), (9., -13.)], 0x7DB256);
                p.elipsa(-6.0, -5.0, 3.2, 4.2, alfa(0xFFFFFF, 0.4 + 0.5 * pokaz));
            });
        }
        balia_z_piana(p, (145.0, 212.0), balia, t, ruch);
        if widac {
            reka(p, (122., 172.), (127., 205.), lerp_p((jablko.0 - 17.0 - ruch * 6.0, jablko.1 + 9.0), (126.0, 178.0), pokaz), false);
        }

        for (i, (dx, dy)) in [(-22., -14.), (20., -18.), (24., 10.)].into_iter().enumerate() {
            let b = ((t - 0.64) * 26.0 - i as f32 * 1.1).sin().max(0.0) * pokaz;
            iskierka(p, jablko.0 + dx, jablko.1 + dy, 8.5 * b);
        }
        true
    }

    fn domek(&self) -> &'static str {
        "przewrócony kosz"
    }
    fn w_domku(&self) -> P {
        (-20.0, -13.0)
    }
    fn domek_tyl(&self, p: &mut Plotno, _czas: f32) {
        const BLACHA: u32 = 0x93A9B5;
        // Leżący walec: elipsy od dna do wylotu, co jakiś czas przetłoczenie w blasze.
        p.linia(&[(134., 62.), (138., 42.), (160., 38.), (170., 54.)], 6.0, 0x748A97);
        for i in 0..=24 {
            let t = i as f32 / 24.0;
            let e = elipsa(lerp(172.0, 98.0, t), lerp(114.0, 136.0, t), lerp(50.0, 80.0, t), lerp(56.0, 76.0, t)).unwrap();
            p.wypelnij(&e, pion(48.0, jasniej(BLACHA, 0.35), 205.0, ciemniej(BLACHA, 0.28)));
            if i % 6 == 2 && i < 20 {
                p.obrysuj(&e, 3.4, ciemniej(BLACHA, 0.32));
            }
        }
        p.wypelnij(&wylot(), promien((98.0, 120.0), 84.0, 0x667B89, 0x43525F));
        p.przytnij(&wylot(), |p| {
            p.elipsa(98.0, 214.0, 74.0, 27.0, 0xE58C72);
            p.elipsa(98.0, 212.0, 62.0, 19.0, 0xF4AE8F);
        });
    }
    fn domek_przod(&self, p: &mut Plotno, _czas: f32) {
        p.obrysuj(&wylot(), 13.0, 0x7E94A1);
        p.obrysuj(&wylot(), 8.0, 0xBFD0D9);
        p.linia(&[(27., 106.), (42., 82.), (66., 67.)], 3.5, alfa(0xFFFFFF, 0.8));
        // Pokrywa oparta z boku.
        p.grupa(|p| {
            p.przesun(200.0, 176.0);
            p.obroc(16.0, 0.0, 0.0);
            p.elipsa(2.0, 1.0, 22.0, 36.0, 0x748A97);
            p.elipsa(-1.0, 0.0, 21.0, 35.0, 0xA6BAC5);
            p.obrysuj(&elipsa(-1.0, 0.0, 13.0, 24.0).unwrap(), 2.6, 0x849AA6);
            p.linia(&[(-3., -9.), (4., -6.), (4., 6.), (-3., 9.)], 4.5, 0x5E7280);
        });
        // Skórka od banana i ogryzek.
        for l in [[(28., 198.), (20., 203.), (12., 213.)], [(28., 198.), (29., 206.), (26., 215.)], [(28., 198.), (38., 203.), (44., 213.)]] {
            p.linia(&l, 8.5, 0xF5C842);
            p.linia(&l.map(|(x, y)| (x + 1.0, y - 1.5)), 2.4, 0xFFE68A);
        }
        p.linia(&[(28., 197.), (27., 189.)], 5.0, 0x9A7A3A);
        p.plama(&[(62., 200.), (69., 197.), (76., 200.), (72., 207.), (76., 215.), (69., 217.), (62., 215.), (66., 207.)], 0xFFF1C9);
        p.linia(&[(63.5, 200.), (74.5, 200.)], 4.5, 0xE4524F);
        p.linia(&[(63.5, 215.), (74.5, 215.)], 4.5, 0xE4524F);
        p.linia(&[(69., 198.), (71., 191.)], 2.4, 0x6B4132);
    }
}

/// Zacieranie łapek w odruchu: siła i wychylenie -1..1.
fn pocieranie(k: f32) -> P {
    let w = gladko(k, 0.22, 0.32) - gladko(k, 0.86, 0.94);
    (w, (k * 75.0).sin() * w)
}

/// Wylot leżącego kosza.
fn wylot() -> tiny_skia::Path {
    elipsa(98.0, 136.0, 78.0, 74.0).unwrap()
}

fn balia_z_piana(p: &mut Plotno, (x, y): P, s: f32, t: f32, ruch: f32) {
    if s < 0.03 {
        return;
    }
    const DREWNO: u32 = 0x6FA8D6;
    p.grupa(|p| {
        p.przesun(x, y);
        p.skaluj(s, s, 0.0, 0.0);
        let balia = plama(&[(-46., -30.), (0., -33.), (46., -30.), (43., -12.), (36., 0.), (0., 3.), (-36., 0.), (-43., -12.)]);
        p.wypelnij(&balia, pion(-32.0, jasniej(DREWNO, 0.15), 2.0, ciemniej(DREWNO, 0.2)));
        p.linia(&[(-42., -11.), (0., -7.), (42., -11.)], 4.0, jasniej(DREWNO, 0.45));
        // Piana faluje w rytm szorowania.
        for i in 0..9 {
            let fx = -42.0 + i as f32 * 10.5;
            let r = 8.5 + (i * 7 % 5) as f32;
            let fy = -33.0 + (t * 40.0 + i as f32 * 1.9).sin() * 1.6 - ruch.abs() * (i % 3) as f32;
            p.elipsa(fx, fy + 1.5, r, r * 0.85, 0xCFE6F6);
            p.elipsa(fx - 1.0, fy - 0.5, r * 0.9, r * 0.75, 0xFFFFFF);
        }
    });
}

pub fn banka(p: &mut Plotno, x: f32, y: f32, r: f32) {
    if r < 1.0 {
        return;
    }
    p.elipsa(x, y, r, r, promien((x - r * 0.3, y - r * 0.3), r * 1.4, 0xF2FBFF, 0xA9DAF7));
    p.obrysuj(&elipsa(x, y, r, r).unwrap(), 1.4, 0x7CBFEA);
    p.elipsa(x - r * 0.35, y - r * 0.38, r * 0.26, r * 0.2, 0xFFFFFF);
}

fn iskierka(p: &mut Plotno, x: f32, y: f32, r: f32) {
    if r > 0.5 {
        let k = r * 0.22;
        p.wypelnij(&wielokat(&[(x, y - r), (x + k, y - k), (x + r, y), (x + k, y + k), (x, y + r), (x - k, y + k), (x - r, y), (x - k, y - k)]), 0xFFC93C);
    }
}

/// Odmiany do wyboru w oknie; pierwsza jest domyślna.
pub const ODMIANY: &[super::Odmiana] = &[("Szary", &SZARY), ("Blond", &BLOND), ("Rudobrązowy", &RUDY), ("Ciemny", &CIEMNY_SZOP)];

use super::pandka::{druga_czesc, kolysze, kosmyki};
use crate::{plotno::*, ptak::{gorka, od}, szkielet::*};
use std::f32::consts::{PI, TAU};

const ZEBY: u32 = 0xFF9A3C;
const DREWNO: [u32; 4] = [0x9A6A45, 0xB98556, 0x7F5539, 0xA97850];
const WODA: u32 = 0x86CDEE;

pub struct Bobr {
    futro: u32,
    /// Pyszczek, policzki i brzuch.
    jasne: u32,
    lapki: u32,
    ogon: u32,
    /// Kanadyjski ma wyraźnie szersze „wiosło”.
    szeroki: f32,
}
impl Postac for Bobr {
    fn futro(&self) -> u32 {
        self.futro
    }
    fn lapki(&self) -> u32 {
        self.lapki
    }
    fn ogon(&self, p: &mut Plotno, z: &Poza) {
        let spokojny = lerp(lerp(lerp(-30.0, -7.0, z.siad), -5.0, z.sen), -3.0, z.slupek);
        let macha = rytm(z.czas, 1.7, 9.0, z.radosc, 0.0) * lerp(1.5, 9.0, z.radosc) * (1.0 - z.sen) + (z.krok * TAU * 2.0).sin() * 4.0 * z.ruch;
        let kat = spokojny + macha.max(-3.0) - 5.0 * z.smutek + 62.0 * uniesiony(z.odruch);
        let m = 1.0 - 0.29 * z.sen;
        p.przesun(0.0, -12.0 * self.szeroki * z.tyl);
        p.obroc(kat, 6.0, 0.0);
        p.skaluj(m, m * (1.0 - 0.2 * uderza(z.odruch)), 6.0, 0.0);
        p.linia(&[(12., 0.), (-14., 1.)], 19.0, ciemniej(self.futro, 0.12));
        let s = self.szeroki;
        let wioslo = plama(&[(-8., -8.), (-26., -15. * s), (-46., -15. * s), (-58., -8. * s), (-61., 1.), (-58., 10. * s), (-46., 17. * s), (-26., 17. * s), (-8., 10.)]);
        p.wypelnij(&wioslo, pion(-18.0, jasniej(self.ogon, 0.14), 18.0, self.ogon));
        p.przytnij(&wioslo, |p| {
            // Łuski: rzędy łuków zachodzących na siebie jak dachówki.
            for i in 0..8 {
                for j in -3..=3 {
                    let (x, y) = (-12.0 - i as f32 * 7.0, j as f32 * 8.0 + (i % 2) as f32 * 4.0);
                    p.linia(&[(x + 2.5, y - 4.0), (x - 2.8, y), (x + 2.5, y + 4.0)], 1.7, alfa(jasniej(self.ogon, 0.42), 0.75));
                }
            }
        });
    }
    fn wzor_tulowia(&self, p: &mut Plotno, z: &Poza) {
        p.elipsa(lerp(124.0, 138.0, z.slupek), lerp(lerp(198.0, 214.0, z.sen), 184.0, z.slupek), 42.0, lerp(27.0, 38.0, z.slupek), self.jasne);
    }
    fn uszy_tyl(&self, p: &mut Plotno, z: &Poza) {
        let dol = 6.0 * z.smutek.max(z.zlosc);
        for (i, x) in [-36.0, 43.0].into_iter().enumerate() {
            let drga = (z.czas * 0.8 + i as f32 * 2.4).sin().max(0.0).powi(10) * (z.czas * 19.0).sin() * 2.5 * (1.0 - z.sen);
            let x = x - 3.5 * z.tyl;
            p.elipsa(x, -35.0 + dol + drga, 14.0, 14.0, ciemniej(self.futro, 0.08));
            if z.tyl < 0.5 {
                p.elipsa(x + 0.5, -33.0 + dol + drga, 8.0, 8.5, ciemniej(self.futro, 0.34));
            }
        }
    }
    fn wzor_glowy(&self, p: &mut Plotno, _z: &Poza) {
        // Puszyste policzki i szeroki pyszczek.
        p.plama(&[(8., 9.), (22., 10.), (39., 20.), (46., 34.), (34., 52.), (8., 56.), (-18., 52.), (-32., 34.), (-24., 20.), (-6., 10.)], self.jasne);
        p.plama(&[(1., -50.), (15., -50.), (12., -31.), (8., -22.), (4., -31.)], ciemniej(self.futro, 0.12));
    }
    fn tyl_tulowia(&self, p: &mut Plotno, _z: &Poza) {
        p.plama(&[(110., 108.), (126., 128.), (131., 160.), (122., 192.), (110., 204.), (98., 192.), (89., 160.), (94., 128.)], ciemniej(self.futro, 0.12));
        kosmyki(p, &[(110., 142.), (99., 154.), (121., 154.), (110., 166.)], ciemniej(self.futro, 0.45));
    }
    fn tyl_glowy(&self, p: &mut Plotno, _z: &Poza) {
        p.plama(&[(-10., -52.), (10., -52.), (9., -20.), (13., 20.), (18., 56.), (-18., 56.), (-13., 20.), (-9., -20.)], ciemniej(self.futro, 0.12));
        kosmyki(p, &[(0., -14.), (-11., -1.), (11., -1.), (0., 12.)], ciemniej(self.futro, 0.45));
    }
    fn je_popcorn(&self) -> crate::tyl::Je {
        crate::tyl::Je::Lapka
    }
    /// Perkusista: ogon trzaska o ziemię w każde uderzenie, a potem na dwóch łapkach obgryza niewidzialną gałązkę i bębni dwa razy szybciej.
    fn ruch_tanca(&self, b: f32, z: &mut Poza) -> Option<Uklad> {
        let (t, gryzie, bum) = (b.rem_euclid(8.0), druga_czesc(b), bum(b));
        // Powolny zamach i szybkie trzaśnięcie.
        let zamach = |b: f32| od(b.rem_euclid(1.0), 0.15, 0.6) * (1.0 - od(b.rem_euclid(1.0), 0.8, 1.0));
        z.slupek = gryzie;
        z.lapki = (0.08, 0.1);
        z.merda = lerp(52.0 * zamach(b), 24.0 * zamach(2.0 * b), gryzie);
        z.pysk = gryzie * (0.5 + 0.5 * (b * TAU * 2.0).cos());
        z.radosc = (gryzie < 0.5) as u8 as f32;
        z.patrz = (0.3, 0.6 * gryzie);
        // Zęby jadą wzdłuż gałązki jak po kolbie kukurydzy i wracają na początek.
        let wzdluz = (lerp(-1.0, 1.0, (t - 4.0) / 3.0) * (1.0 - od(t, 7.0, 7.5)) - od(t, 7.0, 7.5)) * gryzie;
        z.glowa = (10.0 * wzdluz, lerp(4.0 * bum, 4.0 + 4.0 * (b * TAU * 2.0).cos(), gryzie), lerp(5.0 * na_boki(b), 9.0 * wzdluz, gryzie));
        let odbicie = gorka(b.rem_euclid(1.0), 0.05, 0.5) * (1.0 - gryzie);
        let u = kolysze(6.0 * wzdluz, 14.0);
        Some(Uklad { dx: u.dx, lot: u.lot + 8.0 * odbicie, obrot: u.obrot + 2.5 * odbicie, sx: 1.0 + 0.03 * bum, sy: 1.0 - 0.07 * bum })
    }
    fn pyszczek(&self, p: &mut Plotno, z: &Poza) {
        usmiech(p, 8.0, 20.0, z);
        // Zęby bobra są naprawdę pomarańczowe: w szkliwie jest żelazo.
        for x in [4.3, 11.7] {
            p.linia(&[(x, 27.0), (x, 35.5)], 7.2, ciemniej(ZEBY, 0.22));
            p.linia(&[(x, 26.6), (x, 34.6)], 5.7, ZEBY);
            p.linia(&[(x - 0.8, 27.0), (x - 0.8, 30.5)], 1.5, alfa(0xFFFFFF, 0.55));
        }
        p.plama(&[(8., 7.), (17., 9.), (18.5, 14.5), (12., 20.), (8., 21.), (4., 20.), (-2.5, 14.5), (-1., 9.)], 0x47333A);
        p.elipsa(4.5, 11.0, 3.6, 1.9, alfa(0xFFFFFF, 0.6));
        for s in [-1.0, 1.0] {
            for i in 0..3 {
                p.elipsa(8.0 + s * (17.0 + 4.5 * (i % 2) as f32), 24.0 + 4.0 * i as f32, 1.3, 1.3, alfa(0x47333A, 0.45));
            }
        }
    }

    fn odruch(&self) -> (&'static str, f32) {
        ("Klapie ogonem", 2.6)
    }
    fn ruch_odruchu(&self, k: f32, z: &mut Poza) -> Uklad {
        // Bóbr ostrzega innych: unosi ogon, a potem trzaska nim o ziemię, aż sam podskakuje.
        let (u, t) = (uniesiony(k), uderza(k));
        z.patrz = (-0.9 * gorka(k, 0.0, 0.3) + 0.5 * gorka(k, 0.66, 1.0), 0.0);
        z.mrug = t;
        Uklad {
            lot: 11.0 * (gorka(k, 0.33, 0.44) + gorka(k, 0.62, 0.73)),
            obrot: 5.0 * u - 3.0 * t,
            sx: 1.0 + 0.05 * t,
            sy: 1.0 - 0.07 * t - 0.05 * u,
            ..Uklad::default()
        }
    }
    fn efekty(&self, p: &mut Plotno, z: &Poza) {
        // W sztuczce (`trik` ujemny) bóbr rusza się inaczej niż w odruchu.
        if z.odruch > 0.0 && z.trik >= 0.0 {
            super::renifer::bez_ruchu(p, self, z);
        }
        for u in UDERZENIA {
            let f = (z.odruch - u) / 0.2;
            if !(0.0..1.0).contains(&f) || z.odruch <= 0.0 {
                continue;
            }
            p.elipsa(28.0, 208.0, (14.0 + 40.0 * f) * (1.0 - f * f), 5.0 * (1.0 - f * f), WODA);
            for i in 0..5 {
                let (bok, gora) = [(-1.0, 30.0), (-0.55, 58.0), (0.05, 76.0), (0.5, 50.0), (0.9, 26.0)][i];
                let r = (6.5 - (i % 3) as f32) * (1.0 - f.powi(4));
                p.elipsa(26.0 + bok * 40.0 * f, 204.0 - gora * 4.0 * f * (1.0 - f), r, r * 1.2, WODA);
            }
        }
    }

    fn sztuczka(&self) -> (&'static str, f32) {
        ("Buduje tamę", 4.4)
    }
    fn calosc(&self, p: &mut Plotno, z: &Poza) -> bool {
        let t = z.trik;
        if t <= 0.0 || t >= 1.0 {
            return false;
        }
        const M: f32 = 0.7;
        const PIEN: P = (121.0, 166.0);
        let w = od(t, 0.0, 0.09) * (1.0 - od(t, 0.9, 0.99));
        let scena = od(t, 0.03, 0.11) * (1.0 + 0.1 * gorka(t, 0.09, 0.15)) * (1.0 - od(t, 0.88, 0.95));
        let gryzie = od(t, 0.13, 0.16) * (1.0 - od(t, 0.36, 0.39));
        let zab = (t * TAU * 26.0).sin();
        let upada = od(t, 0.38, 0.46);
        let idzie = od(t, 0.47, 0.64);
        let rzut = od(t, 0.67, 0.75);
        let lezy = gorka(t, 0.74, 0.8);
        let poza = Poza {
            trik: -t,
            siad: z.siad * (1.0 - w),
            sen: z.sen * (1.0 - w),
            krok: z.krok + 2.5 * idzie,
            ruch: lerp(z.ruch, gorka(t, 0.47, 0.64), w),
            radosc: z.radosc.max(od(t, 0.75, 0.77) * (1.0 - od(t, 0.93, 0.96))),
            pysk: z.pysk.max(gryzie * (0.5 + 0.5 * zab)),
            patrz: lerp_p(z.patrz, (0.7, 0.3), w * (1.0 - od(t, 0.74, 0.78))),
            // Na koniec zadowolone klapnięcie ogonem.
            odruch: if t < 0.93 { ((t - 0.75) / 0.18).max(0.0) } else { 0.0 },
            ..*z
        };
        let m = lerp(1.0, M, w);
        let ukl = Uklad {
            dx: w * (-44.0 + 64.0 * idzie + 5.0 * gryzie * zab),
            lot: 9.0 * (gorka(t, 0.66, 0.73) + gorka(t, 0.8, 0.86)),
            obrot: gryzie * (7.0 + 3.0 * zab) - 6.0 * gorka(t, 0.44, 0.52) + 8.0 * gorka(t, 0.67, 0.75),
            sx: m,
            sy: m,
        };
        // Pieniek ostrzy się jak ołówek.
        let ostrze = lerp(7.0, 1.5, od(t, 0.14, 0.37));
        if scena > 0.02 {
            p.grupa(|p| {
                p.przesun(212.0, ZIEMIA);
                p.skaluj(scena * (1.0 + 0.05 * lezy), scena * (1.0 - 0.09 * lezy), 0.0, 0.0);
                tama(p);
            });
            p.grupa(|p| {
                p.przesun(PIEN.0, ZIEMIA);
                p.skaluj(scena, scena, 0.0, 0.0);
                p.wypelnij(&wielokat(&[(-9., 0.), (-7.5, -32.), (-ostrze, -44.), (ostrze, -44.), (7.5, -32.), (9., 0.)]), DREWNO[1]);
                p.wypelnij(&wielokat(&[(-7.5, -32.), (-ostrze, -44.), (ostrze, -44.), (7.5, -32.)]), 0xF0D3A2);
            });
        }
        // Drzewko: stoi na pieńku za bobrem, przechyla się do zębów, a na końcu ląduje na tamie.
        let drzewko = |p: &mut Plotno| {
            let q = miejsce_pyska(self, &poza);
            let zeby = ukl.punkt((q.0 + 2.0, q.1 + 11.0));
            let r = lerp_p(lerp_p((PIEN.0, PIEN.1 - 32.0), zeby, upada), (212.0, 171.0), rzut);
            p.przesun(r.0, ZIEMIA - (ZIEMIA - r.1) * scena - 30.0 * gorka(rzut, 0.0, 1.0) + 3.0 * lezy);
            p.obroc(92.0 * upada - 4.0 * rzut + 3.0 * gryzie * zab, 0.0, 0.0);
            p.skaluj(scena, scena, 0.0, 0.0);
            p.wypelnij(&wielokat(&[(-ostrze, 32.), (-7., 21.), (7., 21.), (ostrze, 32.)]), 0xF0D3A2);
            p.wypelnij(&wielokat(&[(-7., 21.), (-5.5, -34.), (5.5, -34.), (7., 21.)]), DREWNO[1]);
            p.linia(&[(-2., 14.), (-2., 2.)], 1.6, DREWNO[2]);
            for (x, y, r, k) in [(-12., -36., 13., 0x6FB765), (12., -38., 13., 0x7CC46F), (0., -50., 15., 0x8AD07A)] {
                p.elipsa(x, y, r, r, k);
            }
        };
        let w_zebach = upada > 0.35;
        if scena > 0.02 && !w_zebach {
            p.grupa(drzewko);
        }
        p.grupa(|p| {
            ukl.zastosuj(p);
            rysuj(p, self, &poza);
        });
        if scena > 0.02 && w_zebach {
            p.grupa(drzewko);
        }
        for i in 0..6 {
            let f = (t * 13.0 + i as f32 / 6.0).fract();
            let r = 3.6 * gryzie * (1.0 - f);
            p.grupa(|p| {
                p.przesun(PIEN.0 + (i as f32 - 2.0) * 13.0 * f, PIEN.1 - 26.0 * f + 58.0 * f * f);
                p.obroc(f * 300.0, 0.0, 0.0);
                p.elipsa(0.0, 0.0, r * 1.5, r * 0.8, 0xF0D3A2);
            });
        }
        true
    }

    fn domek(&self) -> &'static str {
        "żeremie"
    }
    fn w_domku(&self) -> P {
        (-9.0, -7.0)
    }
    fn domek_tyl(&self, p: &mut Plotno, _czas: f32) {
        p.elipsa(110.0, 156.0, 62.0, 60.0, promien((110.0, 168.0), 68.0, 0x8A5F42, 0x4B3329));
        p.elipsa(110.0, 208.0, 50.0, 9.0, 0xD9B27C);
    }
    fn domek_przod(&self, p: &mut Plotno, czas: f32) {
        let kopula = plama(&[(12., 208.), (20., 158.), (46., 104.), (82., 70.), (112., 60.), (142., 70.), (176., 104.), (200., 158.), (208., 208.), (110., 214.)]);
        let wejscie = plama(&[(62., 158.), (71., 128.), (110., 108.), (149., 128.), (158., 158.), (153., 190.), (138., 206.), (110., 208.), (82., 206.), (67., 190.)]);
        // Gałązka z listkami na szczycie.
        let f = (czas * 1.8).sin() * 3.0;
        p.linia(&[(112., 70.), (116., 46.), (124. + f * 0.5, 28.)], 5.0, DREWNO[2]);
        for (x, y, kat) in [(126. + f * 0.6, 22., 62.), (112. + f * 0.3, 38., -48.), (131. + f * 0.4, 42., 100.)] {
            p.grupa(|p| {
                p.przesun(x, y);
                p.obroc(kat + f, 0.0, 0.0);
                p.elipsa(0.0, 0.0, 6.5, 11.0, 0x7CC46F);
                p.linia(&[(0., -7.), (0., 9.)], 1.5, 0x5BA456);
            });
        }
        p.z_otworem(&kopula, &wejscie, pion(60.0, 0x8F6444, 212.0, 0x6B4833));
        // Patyki ułożone warstwami dookoła wejścia, od brzegu do środka.
        for (rzad, ile) in [(1.0, 17), (0.86, 15), (0.72, 13)] {
            for i in 0..ile {
                let n = i as f32 + (rzad * 50.0) as i32 as f32;
                let a = PI * (0.03 + 0.94 * i as f32 / (ile - 1) as f32);
                let (x, y) = (110.0 - a.cos() * 92.0 * rzad, 208.0 - a.sin() * 140.0 * rzad);
                let kat = (140.0 * a.cos()).atan2(92.0 * a.sin()) + (n * 2.4).sin() * 0.42;
                let d = 15.0 + 4.0 * (n * 1.7).cos();
                let (s, c) = kat.sin_cos();
                let (l, r) = ((x - c * d, (y + s * d).min(208.0)), (x + c * d, (y - s * d).min(208.0)));
                let k = DREWNO[(i * 3 + ile) % 4];
                p.linia(&[l, r], 11.0, ciemniej(k, 0.3));
                p.linia(&[(l.0, l.1 - 1.2), (r.0, r.1 - 1.2)], 8.0, k);
                p.elipsa(r.0, r.1 - 1.2, 3.2, 3.2, 0xE9C692);
            }
        }
        p.obrysuj(&wejscie, 6.0, 0x5A3C2C);
        // Woda po obu stronach wejścia.
        for (x, s) in [(30.0, 1.0), (190.0, -1.0)] {
            let fala = (czas * 1.6 + s).sin() * 2.0;
            p.elipsa(x + fala * 0.5, 210.0, 28.0, 6.5, WODA);
            p.linia(&[(x - 14.0 + fala, 209.0), (x - 6.0 + fala, 207.5), (x + 2.0 + fala, 209.0)], 2.0, alfa(0xFFFFFF, 0.85));
        }
    }
}

const UDERZENIA: [f32; 2] = [0.34, 0.63];
/// Jak wysoko jest ogon (0..1) i jak mocno właśnie trzasnął o ziemię.
fn uniesiony(k: f32) -> f32 {
    od(k, 0.08, 0.24) * (1.0 - od(k, 0.29, 0.34)) + 0.85 * od(k, 0.42, 0.54) * (1.0 - od(k, 0.58, 0.63))
}
fn uderza(k: f32) -> f32 {
    UDERZENIA.map(|u| gorka(k, u - 0.02, u + 0.07)).iter().sum()
}

/// Tama z patyków i błota; (0, 0) to środek na ziemi.
fn tama(p: &mut Plotno) {
    p.elipsa(4.0, -3.0, 46.0, 6.5, WODA);
    p.plama(&[(-36., 0.), (-30., -16.), (-12., -30.), (10., -31.), (28., -18.), (36., 0.), (0., 3.)], 0x7A5640);
    for (i, (a, b)) in [((-36., -5.), (8., -10.)), ((-6., -4.), (37., -8.)), ((-30., -18.), (12., -21.)), ((-4., -14.), (31., -21.)), ((-20., -30.), (20., -30.)), ((-26., -8.), (-8., -30.)), ((24., -6.), (12., -32.))].into_iter().enumerate() {
        let k = DREWNO[i % 4];
        p.linia(&[a, b], 10.0, ciemniej(k, 0.3));
        p.linia(&[(a.0, a.1 - 1.0), (b.0, b.1 - 1.0)], 7.4, k);
        p.elipsa(b.0, b.1 - 1.0, 3.0, 3.0, 0xE9C692);
    }
}

const EUROPEJSKI: Bobr = Bobr { futro: 0xB07C50, jasne: 0xEBCFA6, lapki: 0x7A5343, ogon: 0x6E5452, szeroki: 1.0 };
const KANADYJSKI: Bobr = Bobr { futro: 0x8E5033, jasne: 0xDDA57C, lapki: 0x59382F, ogon: 0x51403F, szeroki: 1.25 };
const CZARNY: Bobr = Bobr { futro: 0x5F4F56, jasne: 0xA8949A, lapki: 0x443840, ogon: 0x463C44, szeroki: 1.0 };

pub const ODMIANY: &[super::Odmiana] = &[("Europejski", &EUROPEJSKI), ("Kanadyjski", &KANADYJSKI), ("Czarny", &CZARNY)];

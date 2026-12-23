use crate::{plotno::*, ptak::{gorka, od}, szkielet::*, tyl::Je};
use std::f32::consts::{PI, TAU};

const SKORA: u32 = 0xF5A9A6;
const SER: u32 = 0xFFCB45;

pub struct Mysz {
    futro: u32,
    /// Pyszczek i brzuszek.
    jasne: u32,
    /// Bliższe i dalsze ucho.
    uszy: [u32; 2],
    laty: Option<u32>,
    czerwone_oczy: bool,
}
impl Postac for Mysz {
    fn futro(&self) -> u32 {
        self.futro
    }
    fn lapki(&self) -> u32 {
        0xFBC9C2
    }
    fn ogon(&self, p: &mut Plotno, z: &Poza) {
        // Ogonek z krótkich kroków, które skręcają coraz mocniej; fala biegnie po nim do czubka.
        let zwiniety = z.sen.max(z.slupek);
        let zywo = z.radosc.max(z.ruch * 0.6).min(1.0);
        let sila = lerp(7.0, 16.0, z.radosc) * (1.0 - 0.8 * z.sen) * (1.0 - zastyga(z.odruch));
        let mut q = (6.0, 2.0);
        let mut v = vec![q];
        for i in 1..=16 {
            let f = i as f32 / 16.0;
            let kat = lerp(150.0, 128.0, z.smutek) + lerp(225.0, 205.0, z.smutek) * f.powf(1.4) + rytm(z.czas, 2.2, 8.0, zywo, -f * 4.0) * sila * f;
            let (s, c) = kat.to_radians().sin_cos();
            let krok = lerp(7.0, 5.2, zwiniety.max(z.smutek * 0.6));
            q = (q.0 + krok * c, q.1 + krok * s);
            v.push(q);
        }
        for (ile, grubosc) in [(17, 5.0), (12, 6.0), (8, 7.0), (4, 8.0)] {
            p.linia(&v[..ile], grubosc, ciemniej(SKORA, 0.08));
        }
    }
    fn wzor_tulowia(&self, p: &mut Plotno, z: &Poza) {
        p.elipsa(lerp(122.0, 138.0, z.slupek), lerp(lerp(196.0, 212.0, z.sen), 184.0, z.slupek), 44.0, lerp(26.0, 38.0, z.slupek), self.jasne);
        if let Some(k) = self.laty {
            let (x, y) = lerp_p(lerp_p((82., 158.), (84., 170.), z.siad), (66., 178.), z.sen);
            p.elipsa(x, y, 21.0, 17.0, k);
        }
    }
    fn uszy_tyl(&self, p: &mut Plotno, z: &Poza) {
        // Wielkie okrągłe uszy: łowią każdy szmer, w smutku i złości kładą się na boki.
        let cofniete = z.smutek.max(z.zlosc * 0.8).max(z.sen * 0.2);
        let czujne = (z.czas * 31.0).sin() * 3.0 * weszy(z.odruch);
        for (i, (x, s)) in [(-37.0, -1.0), (44.0, 1.0)].into_iter().enumerate() {
            let szmer = (z.czas * 0.7 + i as f32 * 2.0).sin().max(0.0).powi(8) * (z.czas * 17.0).sin() * 6.0 * (1.0 - z.sen);
            let kiw = (z.czas * 1.9 + s).sin() * 2.0 + (z.krok * TAU * 2.0 - 0.5).cos() * 5.0 * z.ruch + szmer + czujne;
            p.grupa(|p| {
                // We śnie głowa leży przy brzegu płótna, więc uszy się zbliżają.
                p.przesun(x - s * 9.0 * z.sen, -24.0 - 5.0 * z.sen);
                p.skaluj(s, 1.0, 0.0, 0.0);
                p.obroc(26.0 + kiw + 34.0 * cofniete, 0.0, 0.0);
                p.skaluj(1.0 - 0.2 * cofniete, 1.0 - 0.12 * cofniete, 0.0, 0.0);
                // Od tyłu bliższe ucho jest po prawej i nie widać różu.
                let tyl = z.tyl > 0.5;
                let k = self.uszy[if tyl { 1 - i } else { i }];
                p.elipsa(0.0, -20.0, 27.0, 28.0, pion(-48.0, k, 6.0, ciemniej(k, 0.14)));
                if !tyl {
                    p.elipsa(0.5, -18.0, 19.0, 20.5, pion(-38.0, SKORA, 4.0, jasniej(SKORA, 0.4)));
                }
            });
        }
    }
    fn wzor_glowy(&self, p: &mut Plotno, _z: &Poza) {
        if let Some(k) = self.laty {
            p.plama(&[(-60., -60.), (4., -60.), (3., -32.), (-1., -10.), (-6., 16.), (-24., 24.), (-60., 12.)], k);
        }
        p.plama(&[(8., 6.), (20., 15.), (38., 22.), (40., 38.), (8., 52.), (-24., 38.), (-22., 22.), (-4., 15.)], self.jasne);
    }
    fn pyszczek(&self, p: &mut Plotno, z: &Poza) {
        if self.czerwone_oczy && z.radosc <= 0.5 && z.sen <= 0.5 && z.mrug <= 0.7 {
            // Rubinowy połysk na dole oka, u góry zostaje ciemne: łagodnie, nie strasznie.
            for (x, y) in self.oczy() {
                p.elipsa(x, y + 4.0, 9.0, 8.5 * (1.0 - z.mrug * 0.8), pion(y - 4.0, 0x5A2438, y + 12.0, 0xF0788A));
                p.elipsa(x - 3.2 + z.patrz.0, y - 5.0 + z.patrz.1, 4.9, 5.5 * (1.0 - z.mrug * 0.8), 0xFFFFFF);
                p.elipsa(x + 4.2, y + 5.4, 2.5, 2.5 * (1.0 - z.mrug * 0.8), alfa(0xFFFFFF, 0.9));
            }
        }
        usmiech(p, 8.0, 20.0, z);
        let w = weszy(z.odruch);
        let n = (z.czas * 12.0).sin() * ((z.czas * 0.9).sin().max(0.0) * (1.0 - z.sen)).max(w);
        for s in [-1.0, 1.0] {
            for (i, (dx, dy)) in [(42.0, -7.0), (45.0, 2.0), (41.0, 11.0)].into_iter().enumerate() {
                let drga = n * 1.6 + (z.czas * 41.0 + i as f32).sin() * 2.6 * w + 5.0 * z.smutek;
                p.linia(&[(8.0 + s * 16.0, 22.0 + i as f32 * 2.5), (8.0 + s * (16.0 + dx * 0.45), 21.0 + dy * 0.6 + i as f32 * 1.5), (8.0 + s * (10.0 + dx), 22.0 + dy + drga)], 1.7, alfa(0x6B5560, 0.6));
            }
        }
        p.elipsa(8.0, 16.5, 6.2 + n * 0.6, 5.0 - n * 0.4, 0xEE7F8E);
        p.elipsa(6.0, 14.8, 2.1, 1.3, alfa(0xFFFFFF, 0.8));
    }

    fn je_popcorn(&self) -> Je {
        Je::Lapka
    }
    fn tyl_tulowia(&self, p: &mut Plotno, _z: &Poza) {
        if let Some(k) = self.laty {
            p.plama(&[(120., 156.), (136., 146.), (158., 152.), (162., 186.), (140., 194.), (122., 180.)], k);
        }
    }
    fn tyl_glowy(&self, p: &mut Plotno, _z: &Poza) {
        if let Some(k) = self.laty {
            p.plama(&[(60., -60.), (-4., -60.), (-3., -32.), (2., -10.), (6., 14.), (24., 26.), (60., 16.)], k);
        }
    }
    /// Drepcze na paluszkach w prawo i w lewo, a potem na zmianę robi piruet i kręci ogonkiem.
    fn ruch_tanca(&self, b: f32, z: &mut Poza) -> Option<Uklad> {
        let (bum, bok, t, wiruje) = (bum(b), na_boki(b), b.rem_euclid(8.0), druga_czesc(b));
        let drepcze = 1.0 - wiruje;
        // Piruet kończy się równo z uderzeniem; w następnym ogonek i pupa kręcą kółko.
        let piruet = gorka(t, 4.0, 5.0) + gorka(t, 6.0, 7.0);
        let kreci = (b * TAU).sin() * wiruje * (1.0 - piruet);
        let obrot = ((od(t, 4.0, 5.0) + od(t, 6.0, 7.0)) * TAU).cos() * 1.6;
        z.slupek = wiruje;
        z.lapki = (0.12 + 0.3 * piruet, 0.12 + 0.3 * piruet);
        (z.ruch, z.krok) = (0.9 * drepcze, b.rem_euclid(1.0).max(0.001));
        (z.radosc, z.pysk) = (wiruje, 0.2 + 0.5 * piruet);
        let droga = (b * PI / 2.0).sin();
        z.patrz = (0.6 * droga * drepcze, 0.0);
        z.glowa = (0.0, 4.0 * bum, 3.0 * bok * drepcze + 12.0 * kreci);
        z.merda = 9.0 * bok * drepcze - 30.0 * kreci + 25.0 * piruet;
        Some(Uklad {
            dx: 15.0 * droga * drepcze + 10.0 * kreci,
            lot: 4.0 * (1.0 - bum) * drepcze + 16.0 * piruet,
            obrot: -9.0 * kreci,
            // Bokiem do nas jest węższa, ale nie znika.
            sx: obrot.abs().clamp(0.35, 1.0).copysign(obrot) * (1.0 + 0.04 * bum),
            sy: 1.0 - 0.05 * bum + 0.05 * piruet,
        })
    }

    fn odruch(&self) -> (&'static str, f32) {
        ("Węszy i zastyga", 3.0)
    }
    fn ruch_odruchu(&self, k: f32, z: &mut Poza) -> Uklad {
        // Przysiad, hop na dwie łapki, węszenie w dwie strony, a potem ani drgnie.
        let zamach = gorka(k, 0.0, 0.12);
        z.slupek = od(k, 0.08, 0.16) * (1.0 - od(k, 0.9, 1.0));
        let w = weszy(k);
        z.patrz = (-0.9 * gorka(k, 0.14, 0.36) + 0.9 * od(k, 0.36, 0.46) * (1.0 - od(k, 0.86, 0.95)), -0.5 * w);
        let lapki = 0.12 + 0.1 * (k * 60.0).sin() * w;
        z.lapki = (lapki, 0.24 - lapki);
        z.mrug = gorka(k, 0.8, 0.86);
        Uklad { dx: (k * 170.0).sin() * 0.9 * w, lot: 9.0 * gorka(k, 0.08, 0.2), sx: 1.0 + 0.07 * zamach, sy: 1.0 - 0.12 * zamach + 0.03 * zastyga(k), ..Uklad::default() }
    }

    fn sztuczka(&self) -> (&'static str, f32) {
        ("Ciągnie wielki ser", 4.0)
    }
    fn calosc(&self, p: &mut Plotno, z: &Poza) -> bool {
        let t = z.trik;
        if t <= 0.0 || t >= 1.0 {
            return false;
        }
        const M: f32 = 0.58;
        let w = od(t, 0.0, 0.1) * (1.0 - od(t, 0.89, 0.99));
        // Trzy szarpnięcia: najpierw wysiłek, dopiero potem ser rusza.
        let szarpie = [0.14, 0.29, 0.44].map(|a| (gorka(t, a, a + 0.15), od(t, a + 0.05, a + 0.13)));
        let wysilek = szarpie.iter().map(|s| s.0).sum::<f32>();
        let ser_x = 126.0 + 8.0 * szarpie.iter().map(|s| s.1).sum::<f32>();
        // Trzy kęsy; mysz idzie za znikającym brzegiem.
        let kesy = [0.7, 0.76, 0.82].map(|a| od(t, a, a + 0.03)).iter().sum::<f32>() / 3.0;
        let je = od(t, 0.67, 0.69) * (1.0 - od(t, 0.86, 0.88));
        let sen = z.sen * (1.0 - w);
        let poza = Poza {
            trik: 0.0,
            siad: z.siad * (1.0 - w),
            sen,
            krok: z.krok - 4.0 * od(t, 0.14, 0.6),
            ruch: lerp(z.ruch, 0.9 * wysilek, w),
            zlosc: z.zlosc.max(0.8 * wysilek),
            radosc: z.radosc.max(od(t, 0.6, 0.62) * (1.0 - od(t, 0.92, 0.95))),
            pysk: z.pysk.max(0.35 * wysilek).max(je * (0.5 + 0.5 * (t * TAU * 33.0).sin())),
            patrz: lerp_p(z.patrz, (0.4, 0.2), w),
            ..*z
        };
        let obrot = -11.0 * wysilek + 5.0 * je * (t * TAU * 33.0).sin();
        let m = lerp(1.0, M, w);
        let ukl = Uklad {
            dx: w * (ser_x - 124.0 * kesy - 72.0),
            lot: 14.0 * gorka(t, 0.58, 0.65),
            obrot,
            sx: m * ((PI * w).cos() * 3.0).clamp(-1.0, 1.0),
            sy: m,
        };
        let pojaw = od(t, 0.03, 0.1) * (1.0 + 0.12 * gorka(t, 0.08, 0.14));
        if pojaw > 0.02 && kesy < 0.99 {
            p.grupa(|p| {
                p.przesun(ser_x, ZIEMIA);
                p.skaluj(pojaw, pojaw, -62.0, 0.0);
                p.obroc(2.5 * wysilek, -124.0, 0.0);
                if kesy > 0.0 {
                    // Nadgryziony brzeg: rządek półkolistych śladów ząbków.
                    let x = -124.0 * kesy;
                    let mut v: Vec<P> = (0..=32).map(|i| -112.0 + i as f32 * 4.0).map(|y| (x - 9.0 * (y * PI / 26.0).sin().abs(), y)).collect();
                    v.extend([(-150.0, 16.0), (-150.0, -112.0)]);
                    p.przytnij(&wielokat(&v), ser);
                } else {
                    ser(p);
                }
            });
        }
        // Kurz spod sera i okruszki przy jedzeniu.
        for i in 0..5 {
            let f = (t * 11.0 + i as f32 * 0.2).fract();
            let r = 6.0 * wysilek * (1.0 - f);
            p.elipsa(ser_x - 118.0 + i as f32 * 26.0 - 12.0 * f, 208.0 - 7.0 * f, r, r * 0.8, alfa(0xE9DDCB, 0.9));
            let r = 3.4 * je * (1.0 - f);
            p.elipsa(ser_x - 124.0 * kesy + (i as f32 - 2.0) * 9.0 * f, 172.0 - 16.0 * f + 50.0 * f * f, r, r, SER);
        }
        p.grupa(|p| {
            ukl.zastosuj(p);
            rysuj(p, self, &poza);
        });
        true
    }

    fn domek(&self) -> &'static str {
        "dziura w serze"
    }
    fn w_domku(&self) -> P {
        (-9.0, -7.0)
    }
    fn domek_tyl(&self, p: &mut Plotno, _czas: f32) {
        p.elipsa(110.0, 156.0, 62.0, 60.0, promien((110.0, 170.0), 66.0, 0xE29B35, 0xA8652A));
        p.elipsa(110.0, 208.0, 50.0, 9.0, 0xF7C04A);
    }
    fn domek_przod(&self, p: &mut Plotno, czas: f32) {
        let bok = wielokat(&[(20., 100.), (200., 100.), (200., 207.), (20., 207.)]);
        let gora = wielokat(&[(20., 98.), (150., 54.), (200., 98.)]);
        // Wykałaczka z chorągiewką jak na przyjęciu.
        p.linia(&[(140., 66.), (140., 20.)], 4.0, 0xC98A54);
        let f = (czas * 2.6).sin() * 2.5;
        p.plama(&[(141., 20.), (154., 19. + f), (169., 24. + f), (160., 31. + f), (168., 39. + f), (154., 39. + f * 0.6), (141., 41.)], 0xF25D6B);
        let wejscie = plama(&[(60., 158.), (70., 126.), (110., 106.), (150., 126.), (160., 158.), (154., 190.), (138., 206.), (110., 208.), (82., 206.), (66., 190.)]);
        p.obrysuj(&gora, 12.0, jasniej(SER, 0.5));
        p.wypelnij(&gora, jasniej(SER, 0.5));
        p.z_otworem(&bok, &wejscie, pion(98.0, jasniej(SER, 0.12), 210.0, 0xF6AE35));
        for v in [&[(20., 100.), (200., 100.)][..], &[(20., 207.), (68., 207.)], &[(152., 207.), (200., 207.)]] {
            p.linia(v, 12.0, if v[0].1 < 150.0 { jasniej(SER, 0.12) } else { 0xF6AE35 });
        }
        for x in [20., 200.] {
            p.wypelnij(&wielokat(&[(x - 6.0, 100.), (x + 6.0, 100.), (x + 6.0, 207.), (x - 6.0, 207.)]), pion(98.0, jasniej(SER, 0.12), 210.0, 0xF6AE35));
        }
        p.obrysuj(&wejscie, 5.0, 0xFFE08A);
        for (x, y, rx, ry) in [(38., 132., 11., 12.), (44., 180., 14., 13.), (180., 124., 13., 12.), (184., 162., 8., 9.), (172., 190., 11., 10.), (58., 112., 6., 6.), (30., 156., 5., 5.)] {
            dziura(p, x, y, rx, ry);
        }
        for (x, y, rx, ry) in [(96., 86., 12., 5.), (158., 82., 13., 6.), (128., 72., 7., 3.)] {
            p.elipsa(x, y, rx, ry, 0xF3B545);
        }
    }
}

/// Węszenie w odruchu, a po nim bezruch.
fn weszy(k: f32) -> f32 {
    od(k, 0.12, 0.18) * (1.0 - od(k, 0.46, 0.52)) + gorka(k, 0.84, 0.94)
}
fn zastyga(k: f32) -> f32 {
    od(k, 0.48, 0.53) * (1.0 - od(k, 0.8, 0.86))
}

fn dziura(p: &mut Plotno, x: f32, y: f32, rx: f32, ry: f32) {
    p.elipsa(x, y, rx, ry, 0xE0962F);
    p.elipsa(x + rx * 0.12, y + ry * 0.18, rx * 0.8, ry * 0.78, 0xEFAA3A);
}

/// Klin sera; (0, 0) to prawy dolny róg, szerokość 124, wysokość 100.
fn ser(p: &mut Plotno) {
    let bok = wielokat(&[(-120., -58.), (-4., -58.), (-4., -4.), (-120., -4.)]);
    let gora = wielokat(&[(-120., -60.), (-30., -96.), (-4., -60.)]);
    p.obrysuj(&gora, 8.0, jasniej(SER, 0.5));
    p.wypelnij(&gora, jasniej(SER, 0.5));
    p.obrysuj(&bok, 8.0, SER);
    p.wypelnij(&bok, pion(-60.0, jasniej(SER, 0.1), 0.0, 0xF6AE35));
    for (x, y, rx, ry) in [(-98., -32., 13., 13.), (-60., -40., 9., 9.), (-66., -13., 7., 7.), (-28., -22., 12., 12.), (-112., -8., 6., 5.)] {
        dziura(p, x, y, rx, ry);
    }
    for (x, y, rx, ry) in [(-64., -70., 12., 5.), (-32., -78., 8., 4.)] {
        p.elipsa(x, y, rx, ry, 0xF3B545);
    }
}

const SZARA: Mysz = Mysz { futro: 0xB3B4C4, jasne: 0xF7F1F0, uszy: [0xB3B4C4; 2], laty: None, czerwone_oczy: false };
const BIALA: Mysz = Mysz { futro: 0xFFFBF6, jasne: 0xFFFFFF, uszy: [0xFFFBF6; 2], czerwone_oczy: true, ..SZARA };
const BRAZOWA: Mysz = Mysz { futro: 0xB98556, jasne: 0xFFF0D9, uszy: [0xB98556; 2], ..SZARA };
const LACIATA: Mysz = Mysz { futro: 0xFFF7EC, jasne: 0xFFFFFF, uszy: [0x6E5A62, 0xFFF7EC], laty: Some(0x6E5A62), ..SZARA };

pub const ODMIANY: &[super::Odmiana] = &[("Szara", &SZARA), ("Biała", &BIALA), ("Brązowa", &BRAZOWA), ("Łaciata", &LACIATA)];

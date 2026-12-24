use crate::{plotno::*, szkielet::*, tyl::Je};
use std::f32::consts::{PI, TAU};

const KREM: u32 = 0xFFF5E6;
const ROZ: u32 = 0xF2A79B;
const DREWNO: u32 = 0xE3B27A;
const TROCINY: u32 = 0xF6DDA4;

fn gladko(a: f32, b: f32, t: f32) -> f32 {
    let x = ((t - a) / (b - a)).clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

pub struct Zwierzak {
    futro: u32,
    lapki: u32,
    /// Ogonek i wnętrze uszu.
    skora: u32,
    /// Klin na czole.
    klin: Option<u32>,
    /// Pręga wzdłuż grzbietu.
    grzbiet: Option<u32>,
    /// Białe brwi chomika Roborowskiego.
    brwi: bool,
}

const SYRYJSKI: Zwierzak = Zwierzak {
    futro: 0xF4B04C,
    lapki: 0xFFE3CC,
    skora: ROZ,
    klin: Some(0xD29348),
    grzbiet: None,
    brwi: false,
};
const DZUNGARSKI: Zwierzak = Zwierzak {
    futro: 0xA9A2AA,
    lapki: 0xFFF6EE,
    skora: 0xE3ABA6,
    klin: Some(0x625A67),
    grzbiet: Some(0x625A67),
    brwi: false,
};
const ROBOROWSKI: Zwierzak = Zwierzak {
    futro: 0xDDB385,
    lapki: 0xFFF3E4,
    skora: 0xE9AE9E,
    klin: None,
    grzbiet: None,
    brwi: true,
};
const KREMOWY: Zwierzak = Zwierzak {
    futro: 0xFFE2B8,
    lapki: 0xFFEBDD,
    skora: 0xF4B3AC,
    klin: None,
    grzbiet: None,
    brwi: false,
};
const PERLOWY: Zwierzak = Zwierzak {
    futro: 0xFAF4F0,
    lapki: 0xFFFFFF,
    skora: 0xF4B3AC,
    klin: Some(0xB3AAB4),
    grzbiet: Some(0xB3AAB4),
    brwi: false,
};

/// Kiedy w odruchu chomik trzyma się za buzię.
fn ojej(k: f32) -> f32 {
    gladko(0.5, 0.57, k) * (1.0 - gladko(0.79, 0.86, k))
}

/// Ujemne `lapki` podaje `ruch_tanca`: pierwsza = kołowrotek za chomikiem.
fn kolowrotek(z: &Poza) -> f32 {
    (-z.lapki.0).clamp(0.0, 1.0) * (1.0 - z.slupek)
}
/// Druga: do połowy obie łapki idą na policzki, od połowy policzki pęcznieją.
fn upycha(z: &Poza) -> P {
    let u = (-z.lapki.1).clamp(0.0, 1.0) * z.slupek;
    ((u * 2.0).min(1.0), (u * 2.0 - 1.0).max(0.0))
}

impl Postac for Zwierzak {
    fn futro(&self) -> u32 {
        self.futro
    }
    fn lapki(&self) -> u32 {
        self.lapki
    }
    fn ogon(&self, p: &mut Plotno, z: &Poza) {
        let m = (z.czas * 3.0).sin() * 3.0 + (z.czas * 16.0).sin() * 8.0 * z.radosc;
        // Od tyłu krótki ogonek wystaje zza biodra.
        p.przesun(-15.0 * z.tyl, -7.0 * z.tyl);
        p.obroc(m - 12.0 * z.smutek, 0.0, 0.0);
        p.linia(&[(6., 6.), (-4., 1.), (-10., -5.)], 11.0, self.skora);
    }
    fn wzor_tulowia(&self, p: &mut Plotno, z: &Poza) {
        if let Some(k) = self.grzbiet {
            let stoi = [(62., 170.), (72., 150.), (94., 141.), (126., 140.)];
            let siedzi = [(66., 192.), (74., 165.), (93., 146.), (124., 138.)];
            let spi = [(42., 192.), (53., 172.), (77., 161.), (110., 163.)];
            let slupek = [(78., 186.), (81., 154.), (95., 130.), (122., 124.)];
            p.linia(&miedzy(&miedzy(&miedzy(&stoi, &siedzi, z.siad), &spi, z.sen), &slupek, z.slupek), 13.0, k);
        }
        p.elipsa(lerp(122.0, 142.0, z.slupek), lerp(lerp(194.0, 211.0, z.sen), 184.0, z.slupek), lerp(50.0, 46.0, z.slupek), lerp(25.0, 38.0, z.slupek), KREM);
    }
    /// Duża głowa i drobne ciałko.
    fn uklad_glowy(&self, _z: &Poza) -> Uklad {
        Uklad { sx: 1.04, sy: 1.04, ..Default::default() }
    }
    fn uszy_tyl(&self, p: &mut Plotno, z: &Poza) {
        let bok = if z.stroj.czapka { 12.0 } else { 0.0 };
        let cofniete = z.smutek.max(z.zlosc * 0.9).max(z.sen * 0.4);
        for (x, s) in [(-31.0, -1.0), (37.0, 1.0)] {
            let kiw = (z.czas * 2.1 + s).sin() * 2.0 + (z.krok * TAU * 2.0).cos() * 5.0 * z.ruch + (z.czas * 11.0).sin() * 3.0 * z.radosc;
            p.grupa(|p| {
                p.przesun(x + bok * s * 0.85, -33.0 + bok * 0.8);
                p.skaluj(s, 1.0, 0.0, 0.0);
                p.obroc(18.0 + kiw + 26.0 * cofniete + bok * 2.0, 0.0, 6.0);
                p.skaluj(1.0, 1.0 - 0.25 * cofniete, 0.0, 6.0);
                p.elipsa(0.0, -8.0, 16.0, 17.0, pion(-24.0, ciemniej(self.futro, 0.2), 8.0, self.futro));
                if z.tyl < 0.5 {
                    p.elipsa(0.5, -5.5, 10.0, 11.5, pion(-16.0, self.skora, 6.0, jasniej(self.skora, 0.3)));
                }
            });
        }
        if z.tyl > 0.5 {
            // Zza głowy wystają same napchane policzki, w kolorze futra; rosną przy chrupaniu.
            for x in [-43.0, 43.0] {
                let r = 18.0 + 5.0 * z.pysk;
                p.elipsa(x, 24.0, r, r * 0.93, pion(8.0, self.futro, 42.0, ciemniej(self.futro, 0.14)));
            }
            return;
        }
        p.grupa(|p| {
            p.przesun(z.patrz.0 * 2.0, z.patrz.1 * 1.5);
            policzki(p, z);
        });
    }
    fn wzor_glowy(&self, p: &mut Plotno, z: &Poza) {
        if let Some(k) = self.klin {
            p.plama(&[(8., -60.), (15., -44.), (11., -22.), (8., -14.), (5., -22.), (1., -44.)], k);
        }
        if self.brwi {
            for (x, s) in [(-15.0, 1.0), (31.0, -1.0)] {
                p.plama(&[(x - 11.0 * s, -8.0), (x - 4.0 * s, -18.0), (x + 7.0 * s, -17.0), (x + 11.0 * s, -8.0), (x + 4.0 * s, -4.0), (x - 6.0 * s, -3.0)], 0xFFFDF8);
            }
        }
        p.elipsa(8.0, 33.0, 27.0, 18.0, KREM);
        policzki(p, z);
    }
    fn miejsce_na_brwi(&self) -> bool {
        !self.brwi
    }
    fn pyszczek(&self, p: &mut Plotno, z: &Poza) {
        usmiech(p, 8.0, 20.0, z);
        let n = (z.czas * 10.0).sin() * (z.czas * 0.9).sin().max(0.0) * 0.8 * (1.0 - z.sen);
        p.elipsa(8.0, 17.0, 5.6 + n, 4.2 - n * 0.4, 0xE8707F);
        p.elipsa(6.3, 15.6, 2.0, 1.1, alfa(0xFFFFFF, 0.75));
    }

    /// Policzki wystają poza głowę: tu przykrywają jej krawędź, omijając oczy i okulary.
    fn uszy_przod(&self, p: &mut Plotno, z: &Poza) {
        if z.tyl > 0.5 {
            return;
        }
        let (dx, dy) = (z.patrz.0 * 4.0, z.patrz.1 * 3.0);
        let brzeg: [P; 5] = if z.stroj.okulary {
            [(-49., -30.), (-49., 8.), (-37., 12.), (-26., 26.), (-8., 29.)]
        } else {
            [(-27., -30.), (-27., 14.), (-22., 20.5), (-8., 27.), (-8., 29.)]
        };
        for prawy in [false, true] {
            let mut v: Vec<P> = brzeg.iter().map(|&(x, y)| (if prawy { 16.0 - x } else { x } + dx, y + dy)).collect();
            if prawy && z.smutek > 0.5 {
                // Nie zasłania łezki.
                v.iter_mut().for_each(|q| q.0 = q.0.max(46.0 + dx));
            }
            let bok = if prawy { 140.0 } else { -120.0 };
            v.extend([(v[4].0, 90.0), (bok, 90.0), (bok, v[0].1)]);
            p.przytnij(&wielokat(&v), |p| {
                p.grupa(|p| {
                    p.przesun(dx * 0.5, dy * 0.5);
                    policzki(p, z);
                });
                for x in [-30.0, 44.0] {
                    p.elipsa(x + dx, 23.0 + dy, 9.5, 6.2, alfa(0xFF7F86, 0.42 + 0.2 * z.radosc));
                }
            });
        }
    }

    fn za_cialem(&self, p: &mut Plotno, z: &Poza) {
        let w = kolowrotek(z);
        if w < 0.02 {
            return;
        }
        p.grupa(|p| {
            p.przesun(112.0, 120.0);
            p.skaluj(w, w, 0.0, 92.0);
            p.elipsa(0.0, 0.0, 88.0, 88.0, alfa(0xFFFFFF, 0.45));
            for i in 0..8 {
                // Szczebelki jadą razem z krokiem.
                let (s, c) = ((i as f32 + z.krok) * TAU / 8.0).sin_cos();
                p.linia(&[(0., 0.), (c * 88.0, s * 88.0)], 4.0, 0xB4BEE8);
            }
            p.obrysuj(&elipsa(0.0, 0.0, 88.0, 88.0).unwrap(), 9.0, 0x7F8DD6);
            p.obrysuj(&elipsa(0.0, 0.0, 89.5, 89.5).unwrap(), 2.5, 0xB4BEE8);
        });
    }
    fn wlasne_lapki(&self, z: &Poza) -> (bool, bool) {
        let swoje = upycha(z).0 > 0.05;
        (swoje, swoje)
    }
    fn je_popcorn(&self) -> Je {
        Je::Lapka
    }
    fn tyl_tulowia(&self, p: &mut Plotno, _z: &Poza) {
        if let Some(k) = self.grzbiet {
            p.linia(&[(110., 110.), (110., 196.)], 13.0, k);
        }
    }
    fn tyl_glowy(&self, p: &mut Plotno, _z: &Poza) {
        if let Some(k) = self.klin {
            // Klin z czoła schodzi na kark, a u pręgowanych łączy się z pręgą na grzbiecie.
            let dol = if self.grzbiet.is_some() { 60.0 } else { 14.0 };
            p.plama(&[(0., -60.), (8., -40.), (6.5, dol - 26.0), (0., dol), (-6.5, dol - 26.0), (-8., -40.)], k);
        }
    }
    /// Pędzi w kołowrotku, dwa razy szybciej niż muzyka, a potem obiema łapkami upycha policzki, które w rytm rosną.
    fn ruch_tanca(&self, b: f32, z: &mut Poza) -> Option<Uklad> {
        let (bum, bok, wolno, stoi) = (bum(b), na_boki(b), na_boki(b * 0.5), druga_czesc(b));
        let biega = 1.0 - stoi;
        // Z każdym uderzeniem w buzi jest więcej, na końcu wszystko naraz znika.
        let pelne = 0.6 * ((b.rem_euclid(8.0) - 4.0) / 3.4).clamp(0.0, 1.0) + 0.4 * bum;
        z.slupek = stoi;
        z.lapki = (-biega, -stoi * (0.5 + 0.5 * pelne));
        (z.ruch, z.krok) = (1.5 * biega, b.rem_euclid(1.0).max(0.001));
        z.radosc = biega;
        z.glowa = (0.0, 5.0 * bum, 6.0 * bok * biega + 5.0 * wolno * stoi);
        z.merda = 16.0 * bok;
        Some(Uklad {
            dx: 8.0 * wolno * stoi,
            obrot: 4.0 * bok * biega + 6.0 * wolno * stoi,
            sx: 1.0 + 0.07 * bum * stoi,
            sy: 1.0 - lerp(0.03, 0.08, stoi) * bum,
            ..Default::default()
        })
    }

    fn odruch(&self) -> (&'static str, f32) {
        ("Łapie się za policzki", 2.8)
    }
    fn ruch_odruchu(&self, k: f32, z: &mut Poza) -> Uklad {
        let strach = ((k / 0.11).min(1.0) * PI).sin();
        // Zastyga słupka z łapkami przy piersi, zerka w bok i w bok, a potem łapie się za buzię.
        let ojej = ojej(k);
        z.slupek = (k < 0.88) as u8 as f32;
        z.lapki = (0.08 + 0.48 * ojej, 0.08 + 0.38 * ojej);
        z.patrz = if k < 0.2 { (0.0, -0.4) } else if k < 0.35 { (-1.0, 0.0) } else if k < 0.5 { (1.0, 0.0) } else { (0.0, 0.0) };
        z.smutek = 0.45 * ojej;
        z.pysk = 0.9 * ojej;
        Uklad {
            dx: (z.czas * 62.0).sin() * 1.3 * ojej,
            lot: 15.0 * strach,
            sx: 1.0 - 0.03 * strach,
            sy: 1.0 + 0.06 * strach + 0.03 * ojej,
            ..Default::default()
        }
    }
    /// Dłonie na policzkach: szkielet chowa łapki za głową, więc ich końce są tu, na wierzchu.
    fn efekty(&self, p: &mut Plotno, z: &Poza) {
        let (upycha, pelne) = upycha(z);
        let o = (ojej(z.odruch) * z.slupek).max(upycha);
        if o < 0.05 {
            return;
        }
        for (a, b, dlon, cien) in [((146., 168.), (190., 100.), (157., 118.), 0.12), ((116., 170.), (47., 100.), (83., 119.), 0.0)] {
            let a = lerp_p(a, b, if cien > 0.0 { z.lapki.1 } else { z.lapki.0 }.max(0.0));
            // W tańcu dłonie jadą na pęczniejących policzkach.
            let bok = if cien > 0.0 { 1.0 } else { -1.0 };
            let q = lerp_p(a, (dlon.0 + (z.glowa.0 + 15.0 * bok * pelne) * upycha, dlon.1 + (z.glowa.1 + 3.0) * upycha), o);
            let k = ciemniej(if z.stroj.rekawiczki { 0x3FB68B } else { self.lapki }, cien);
            p.linia(&[(a.0, a.1 + 1.5), (q.0, q.1 + 1.5)], lerp(22.0, 25.0, upycha), alfa(ciemniej(self.futro, 0.75), lerp(0.22, 0.5, upycha) * o));
            p.linia(&[a, q], 20.0, k);
            if let (true, Some(r)) = (upycha > 0.0, z.stroj.rekaw()) {
                p.linia(&[a, lerp_p(a, q, 0.5)], 23.0, ciemniej(r, cien));
            }
            for d in if z.stroj.rekawiczki { &[][..] } else { &[-3.5, 3.5] } {
                p.linia(&[(q.0 + d, q.1 - 8.0), (q.0 + d, q.1 - 4.0)], 1.8, alfa(ciemniej(k, 0.7), 0.5));
            }
        }
    }
    fn sztuczka(&self) -> (&'static str, f32) {
        ("Napycha policzki", 4.0)
    }
    fn calosc(&self, p: &mut Plotno, z: &Poza) -> bool {
        if z.trik <= 0.0 || z.trik >= 1.0 {
            return false;
        }
        const ILE: usize = 6;
        let t = z.trik;
        let w = gladko(0.0, 0.08, t) * (1.0 - gladko(0.92, 1.0, t));
        let wlot = |i: usize| (t - 0.08 - i as f32 * 0.065) / 0.1;
        let wylot = |i: usize| (t - 0.68 - i as f32 * 0.03) / 0.09;
        // Każde ziarenko dopycha policzki, potem wszystko ląduje w woreczku na zapas.
        let pelne = (0..ILE).map(|i| gladko(0.85, 1.35, wlot(i)) - gladko(0.0, 0.7, wylot(i))).sum::<f32>() / ILE as f32;
        let zuje = gladko(0.12, 0.2, t) * (1.0 - gladko(0.5, 0.56, t));
        let poza = Poza {
            // Ujemny `trik` niesie wypełnienie policzków do `policzki`.
            trik: -pelne.max(0.001),
            siad: lerp(z.siad, 1.0, w),
            ruch: z.ruch * (1.0 - w),
            radosc: z.radosc.max(gladko(0.54, 0.6, t) * (1.0 - gladko(0.64, 0.68, t))).max(gladko(0.88, 0.91, t) * (1.0 - gladko(0.95, 1.0, t))),
            pysk: zuje * (0.45 + 0.4 * (t * 4.0 * TAU * 2.6).sin()) + 0.8 * gladko(0.66, 0.69, t) * (1.0 - gladko(0.87, 0.9, t)),
            patrz: lerp_p(z.patrz, (0.5, 0.5), w),
            ..*z
        };
        let kupka: P = (204.0, 203.0);
        let miejsce = |i: usize| (kupka.0 + [-13., 0., 13., -7., 7., 0.][i], kupka.1 + [0., 1., 0., -8., -8., -16.][i]);
        rysuj(p, self, &poza);
        let pysk = miejsce_pyska(self, &poza);
        let pojaw = gladko(0.0, 0.06, t);
        for i in (0..ILE).rev() {
            let u = wlot(ILE - 1 - i).clamp(0.0, 1.0);
            if u < 1.0 {
                let q = lerp_p(miejsce(i), pysk, u * u * (3.0 - 2.0 * u));
                ziarno(p, (q.0, q.1 - 26.0 * (u * PI).sin()), i as f32 * 50.0 - 60.0 - 200.0 * u, pojaw * (1.0 - 0.75 * gladko(0.55, 1.0, u)));
            }
        }
        let worek = gladko(0.6, 0.66, t) * (1.0 - gladko(0.94, 0.995, t));
        if worek > 0.02 {
            let syty = (0..ILE).map(|i| gladko(0.9, 1.2, wylot(i))).sum::<f32>() / ILE as f32;
            for i in 0..ILE {
                let u = wylot(i);
                if (0.0..1.0).contains(&u) {
                    let q = lerp_p(pysk, (kupka.0, 176.0), u);
                    ziarno(p, (q.0, q.1 - 24.0 * (u * PI).sin()), 200.0 * u, 0.3 + 0.7 * gladko(0.0, 0.5, u));
                }
            }
            woreczek(p, kupka.0, worek, syty, gladko(0.88, 0.92, t));
        }
        true
    }

    fn domek(&self) -> &'static str {
        "drewniany domek"
    }
    fn w_domku(&self) -> P {
        (-13.0, -8.0)
    }
    fn domek_tyl(&self, p: &mut Plotno, _czas: f32) {
        p.plama(&[(40., 208.), (42., 130.), (66., 86.), (110., 70.), (154., 86.), (178., 130.), (180., 208.)], pion(90.0, 0x55352E, 208.0, 0x7D5140));
        p.plama(&[(42., 212.), (50., 198.), (74., 192.), (110., 195.), (146., 192.), (170., 198.), (178., 212.)], ciemniej(TROCINY, 0.12));
    }
    fn domek_przod(&self, p: &mut Plotno, _czas: f32) {
        let sciana = plama(&[(24., 212.), (22., 144.), (40., 80.), (110., 48.), (180., 80.), (198., 144.), (196., 212.), (110., 214.)]);
        let wejscie = plama(&[(50., 211.), (46., 150.), (62., 102.), (110., 82.), (158., 102.), (174., 150.), (170., 211.), (110., 212.)]);
        p.z_otworem(&sciana, &wejscie, pion(66.0, jasniej(DREWNO, 0.2), 212.0, ciemniej(DREWNO, 0.1)));
        // Pionowe deseczki.
        for (x, y0, y1) in [(35., 128., 206.), (185., 128., 206.), (58., 70., 100.), (82., 60., 86.), (138., 60., 86.), (162., 70., 100.)] {
            p.linia(&[(x, y0), (x, y1)], 2.4, alfa(ciemniej(DREWNO, 0.6), 0.4));
        }
        p.linia(&[(50., 206.), (46., 150.), (62., 102.), (110., 82.), (158., 102.), (174., 150.), (170., 206.)], 5.5, jasniej(DREWNO, 0.6));
        // Półokrągły dach z listewek.
        for i in 0..=10 {
            let a = (-168.0 + 15.6 * i as f32).to_radians();
            let (x, y) = (110.0 + a.cos() * 94.0, 144.0 + a.sin() * 102.0);
            p.grupa(|p| {
                p.przesun(x, y);
                p.obroc(a.to_degrees() + 90.0, 0.0, 0.0);
                p.linia(&[(-9., 0.), (9., 0.)], 17.0, [0xB8714A, 0xC98258][i % 2]);
                p.linia(&[(-8., -4.), (7., -4.)], 2.6, alfa(0xFFFFFF, 0.3));
            });
        }
        // Słonecznik nad wejściem.
        for i in 0..10 {
            let a = i as f32 / 10.0 * TAU;
            p.elipsa(110.0 + a.cos() * 11.5, 60.0 + a.sin() * 11.5, 5.6, 5.6, [0xFFC93C, 0xFFB52E][i % 2]);
        }
        p.elipsa(110.0, 60.0, 9.5, 9.5, 0x8A5538);
        for (x, y) in [(-3., -3.), (3., -2.), (0., 3.)] {
            p.elipsa(110.0 + x, 60.0 + y, 1.5, 1.5, 0xC98258);
        }
        // Trociny wysypują się przez próg.
        p.plama(&[(14., 212.), (26., 201.), (46., 199.), (66., 204.), (92., 206.), (128., 206.), (154., 204.), (174., 199.), (196., 201.), (207., 212.), (160., 217.), (60., 217.)], pion(198.0, jasniej(TROCINY, 0.35), 217.0, TROCINY));
        for i in 0..22 {
            let f = i as f32;
            let (x, y) = (24.0 + f * 8.2, 209.5 + (f * 2.3).sin() * 3.0);
            p.linia(&[(x - 2.6, y + (f * 1.7).sin() * 1.6), (x + 2.6, y - (f * 1.7).sin() * 1.6)], 2.2, [ciemniej(TROCINY, 0.22), 0xFFFFFF, ciemniej(TROCINY, 0.12)][i % 3]);
        }
    }
}

fn policzki(p: &mut Plotno, z: &Poza) {
    // W tańcu pompują w rytm kiwania głową.
    let n = (-z.trik).max(0.0) + 0.045 * z.glowa.1.max(0.0) + 0.8 * upycha(z).1;
    let drga = (z.czas * 14.0).sin() * n * z.pysk;
    for (x, s) in [(-35.0, -1.0), (42.0, 1.0)] {
        let r = 19.0 + 15.0 * n + drga;
        let (x, y) = (x + lerp(0.0, 10.0 + 2.0 * s, n) * s, 25.0 + 2.0 * n);
        p.elipsa(x, y, r, r * lerp(0.93, 1.02, n), promien((x - 4.0 * s, y - 8.0), 46.0, 0xFFFCF7, 0xF5D9C0));
    }
}

/// Pestka słonecznika w paski.
fn ziarno(p: &mut Plotno, (x, y): P, kat: f32, s: f32) {
    p.grupa(|p| {
        p.przesun(x, y);
        p.obroc(kat, 0.0, 0.0);
        p.skaluj(s, s, 0.0, 0.0);
        p.plama(&[(0., -9.5), (4.5, -1.), (4., 5.5), (0., 8.), (-4., 5.5), (-4.5, -1.)], 0x5B4650);
        p.linia(&[(-1.6, -3.5), (-2.0, 4.5)], 1.6, KREM);
        p.linia(&[(1.6, -3.5), (2.0, 4.5)], 1.6, KREM);
    });
}

/// Woreczek na zapasy: pęcznieje, gdy wpadają ziarenka, a na końcu się zawiązuje.
fn woreczek(p: &mut Plotno, x: f32, s: f32, syty: f32, wezel: f32) {
    const LEN: u32 = 0xE58A6A;
    p.grupa(|p| {
        p.przesun(x, 212.0);
        p.skaluj(s, s, 0.0, 0.0);
        let b = 17.0 + 4.0 * syty;
        let g = lerp(13.0, 9.0, wezel);
        p.plama(&[(-g, -37.0), (0., -34.0 - 3.0 * wezel), (g, -37.0), (g * 0.7, -29.0), (b, -14.0), (b - 3.0, 0.0), (0., 1.0), (3.0 - b, 0.0), (-b, -14.0), (-g * 0.7, -29.0)], pion(-38.0, jasniej(LEN, 0.25), 2.0, ciemniej(LEN, 0.1)));
        p.linia(&[(-g * 0.72, -29.0), (0., -27.5), (g * 0.72, -29.0)], 4.0, 0xFFF3DC);
        serce(p, 0.0, -12.0, 6.0, 0xFFF3DC);
    });
}

/// Odmiany do wyboru w oknie; pierwsza jest domyślna.
pub const ODMIANY: &[super::Odmiana] = &[
    ("Syryjski złoty", &SYRYJSKI),
    ("Dżungarski", &DZUNGARSKI),
    ("Roborowskiego", &ROBOROWSKI),
    ("Kremowy", &KREMOWY),
    ("Perłowy", &PERLOWY),
];

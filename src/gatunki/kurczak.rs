use crate::{plotno::*, ptak::{self, gorka, od}, szkielet::*, tyl::{kuperek, piorka}};
use std::f32::consts::{PI, TAU};

const SKORUPA: u32 = 0xFFF3E2;
const DESKA: u32 = 0xD9A066;
const SLOMA: u32 = 0xF3CE72;
/// Gdzie pęka jajko w trakcie sztuczki.
const PEKNIECIE: P = (110.0, 138.0);

pub struct Kurczak {
    futro: u32,
    lapki: u32,
    dziob: u32,
    brzuch: u32,
    glowa: fn(&mut Plotno),
    /// Wielki pompon z puchu zamiast trzech piórek.
    pompon: bool,
    /// Wzór na plecach i z tyłu głowy.
    plecy: fn(&mut Plotno),
    kark: fn(&mut Plotno),
}
impl Postac for Kurczak {
    fn futro(&self) -> u32 {
        self.futro
    }
    fn lapki(&self) -> u32 {
        self.lapki
    }
    fn ptak(&self) -> bool {
        true
    }
    fn skrzydla(&self) -> u32 {
        self.futro
    }
    fn ogon(&self, p: &mut Plotno, z: &Poza) {
        if z.tyl > 0.5 {
            return kuperek(p, z, 22.0, self.futro, None);
        }
        let s = z.siad.max(z.sen);
        if z.stroj == Stroj::default() {
            // Puch wokół tułowia; pod ubrankiem by sterczał.
            p.grupa(|p| {
                // W tańcu macha sam kuperek, a nie cały puch.
                p.obroc(-z.merda, 0.0, 0.0);
                puch(p, lerp_p((37., -15.), (43., -12.), s), lerp_p((44., 34.), (50., 29.), s), (150.0, 390.0), 18, self.futro, z);
            });
        }
        p.obroc(rytm(z.czas, 3.0, 16.0, z.radosc, 0.0) * lerp(4.0, 14.0, z.radosc) * (1.0 - z.sen * 0.8) - 22.0 * z.smutek, 0.0, 0.0);
        for (kat, d, c) in [(-20.0, 11.0, 0.14), (24.0, 12.0, 0.1), (0.0, 16.0, 0.04)] {
            p.grupa(|p| {
                p.obroc(kat, 4.0, -4.0);
                p.linia(&[(6., -4.), (-d * 0.6, -7.), (-d, -14.)], 11.0, ciemniej(self.futro, c));
            });
        }
    }
    fn wzor_tulowia(&self, p: &mut Plotno, z: &Poza) {
        p.elipsa(116.0, lerp(186.0, 196.0, z.sen), 32.0, 31.0, self.brzuch);
    }
    fn uszy_tyl(&self, p: &mut Plotno, z: &Poza) {
        puch(p, (0., 0.), (52., 44.5), (152.0, 388.0), 19, self.futro, z);
        let m = (z.czas * 2.4).sin() * 4.0 - (13.0 * z.ruch).min(20.0) - 24.0 * z.smutek - 10.0 * z.sen + (z.czas * 19.0).sin() * 5.0 * z.radosc;
        p.grupa(|p| {
            p.przesun(0.0, -40.0);
            p.obroc(m * if self.pompon { 0.4 } else { 1.0 }, 0.0, 0.0);
            if self.pompon {
                for (x, y, r, c) in [(-25., 1., 15., 0.12), (25., 1., 15., 0.12), (-14., -9., 17., 0.08), (15., -9., 17., 0.08), (0., -12., 19., 0.03)] {
                    puch(p, (x, y), (r, r), (0.0, 360.0), 12, ciemniej(self.futro, c), z);
                    p.elipsa(x, y, r, r, ciemniej(self.futro, c));
                }
            } else {
                for (kat, h) in [(-30.0, 13.0), (28.0, 13.0), (0.0, 19.0)] {
                    p.grupa(|p| {
                        p.obroc(kat, 0.0, 0.0);
                        p.linia(&[(0., 4.), (-1., -h * 0.5), (3., -h)], 6.5, self.futro);
                    });
                }
            }
        });
    }
    fn wzor_glowy(&self, p: &mut Plotno, _z: &Poza) {
        (self.glowa)(p);
    }
    fn pyszczek(&self, p: &mut Plotno, z: &Poza) {
        p.przesun(0.0, 2.0);
        ptak::dziob(p, 9.0, 10.5, self.dziob, z);
    }

    fn tyl_za_cialem(&self, p: &mut Plotno, z: &Poza) {
        if z.stroj == Stroj::default() {
            puch(p, (108., 172.), (47., 36.), (110.0, 430.0), 20, self.futro, z);
        }
    }
    fn tyl_tulowia(&self, p: &mut Plotno, _z: &Poza) {
        (self.plecy)(p);
    }
    fn tyl_glowy(&self, p: &mut Plotno, _z: &Poza) {
        (self.kark)(p);
    }
    /// Podfruwa w miejscu na każde uderzenie, a potem na zmianę grzebie nóżką i dziobie ziarenka.
    fn ruch_tanca(&self, b: f32, z: &mut Poza) -> Option<Uklad> {
        let (bum, szuka) = (bum(b), druga_czesc(b));
        // Dziobie w nieparzyste uderzenia, grzebie w parzyste.
        let dziobie = szuka * crate::szkielet::bum((b + 1.0) / 2.0);
        let grzebie = szuka - dziobie;
        z.slupek = 1.0;
        let macha = 0.15 + 0.7 * (1.0 - bum);
        z.lapki = (lerp(macha, 0.1 + 0.3 * dziobie, szuka), lerp(macha, 0.1 + 0.3 * dziobie, szuka));
        (z.ruch, z.krok) = (1.1 * grzebie, b.rem_euclid(1.0).max(0.001));
        (z.radosc, z.pysk) = (1.0 - szuka, 0.5 * (1.0 - bum) * (1.0 - szuka));
        z.patrz = (0.3 * szuka, 0.8 * szuka);
        z.glowa = (12.0 * dziobie, lerp(4.0 * bum, 26.0 * dziobie, szuka), lerp(6.0 * na_boki(b), 20.0 * dziobie, szuka));
        z.merda = 24.0 * dziobie;
        let obrot = 13.0 * dziobie;
        let s = obrot.to_radians().sin();
        Some(Uklad { dx: 60.0 * s, lot: 15.0 * (1.0 - bum) * (1.0 - szuka) + 16.0 * s, obrot, sx: 1.0 + 0.05 * bum * (1.0 - szuka), sy: 1.0 - 0.07 * bum * (1.0 - szuka) })
    }

    fn odruch(&self) -> (&'static str, f32) {
        ("Trzepocze i skacze w kółko", 2.4)
    }
    fn ruch_odruchu(&self, k: f32, z: &mut Poza) -> Uklad {
        // Zamach, dwa kółka drobnych podskoków, mały dojazd.
        let zamach = gorka(k, 0.0, 0.14);
        let w = od(k, 0.1, 0.2) * (1.0 - od(k, 0.88, 0.98));
        let kat = od(k, 0.1, 0.94) * TAU * 2.0;
        let hop = (k * TAU * 4.5).sin().abs() * w;
        z.wisi = w;
        z.pysk = 0.7 * w;
        z.radosc = w * od(k, 0.45, 0.5);
        Uklad { dx: 24.0 * kat.sin(), lot: 20.0 * hop, obrot: 5.0 * (k * TAU * 4.5).sin() * w, sx: (kat.cos() * 3.0).clamp(-1.0, 1.0) * (1.0 + 0.07 * zamach - 0.05 * hop), sy: 1.0 - 0.13 * zamach + 0.06 * hop }
    }

    fn sztuczka(&self) -> (&'static str, f32) {
        ("Wykluwa się z jajka", 4.0)
    }
    fn calosc(&self, p: &mut Plotno, z: &Poza) -> bool {
        let t = z.trik;
        if t <= 0.0 || t >= 1.0 {
            return false;
        }
        let jajo = od(t, 0.02, 0.13);
        let pyk = od(t, 0.5, 0.58);
        let wyskok = od(t, 0.76, 0.88);
        // Jajko kiwa się seriami, każda mocniejsza; przed samym pęknięciem przysiada.
        let kiw = (t * 95.0).sin() * (4.0 * gorka(t, 0.16, 0.24) + 6.0 * gorka(t, 0.27, 0.36) + 8.0 * gorka(t, 0.39, 0.49));
        let przysiad = gorka(t, 0.46, 0.54);
        let cale = |p: &mut Plotno| {
            p.skaluj(jajo * (1.0 + 0.06 * przysiad), jajo * (1.0 - 0.08 * przysiad) * (1.0 + 0.1 * gorka(t, 0.08, 0.17)), OS, ZIEMIA);
            p.obroc(kiw, OS, ZIEMIA);
        };
        if pyk > 0.0 && wyskok < 1.0 {
            p.elipsa(PEKNIECIE.0, PEKNIECIE.1 + 3.0, 55.0 * (1.0 - wyskok), 11.0 * (1.0 - wyskok), ciemniej(SKORUPA, 0.35));
        }
        let poza = Poza {
            trik: 0.0,
            siad: z.siad * (1.0 - jajo),
            ruch: z.ruch * (1.0 - jajo),
            radosc: z.radosc.max(od(t, 0.6, 0.62) * (1.0 - od(t, 0.93, 0.96))),
            pysk: z.pysk.max(gorka(t, 0.5, 0.64)),
            ..*z
        };
        let ukl = if t < 0.5 {
            Uklad { lot: 14.0 * jajo, sx: 1.0 - 0.5 * jajo, sy: 1.0 - 0.5 * jajo, ..Uklad::default() }
        } else {
            let s = lerp(lerp(0.5, 0.82, pyk), 1.0, wyskok);
            let hop = gorka(t, 0.76, 0.88);
            let dzwon = (t * 60.0).sin() * 0.05 * (1.0 - od(t, 0.56, 0.72)) * pyk;
            Uklad { lot: lerp(lerp(14.0, 28.0, pyk) + 8.0 * gorka(t, 0.52, 0.62), 0.0, wyskok) + 14.0 * hop, sx: s * (1.0 - dzwon), sy: s * (1.0 + dzwon), obrot: 4.0 * (t * 50.0).sin() * od(t, 0.6, 0.64) * (1.0 - od(t, 0.72, 0.76)), ..Uklad::default() }
        };
        if jajo < 1.0 || pyk > 0.0 {
            p.grupa(|p| {
                ukl.zastosuj(p);
                rysuj(p, self, &poza);
            });
        }
        if pyk == 0.0 {
            // Tło pod obiema połówkami, żeby przed pęknięciem nie było widać szwu.
            p.grupa(|p| {
                cale(p);
                p.elipsa(PEKNIECIE.0, PEKNIECIE.1, 57.0, 71.0, SKORUPA);
            });
        }
        // Dolna połówka stoi, potem rozchyla się na boki.
        if wyskok < 0.92 {
            for s in [-1.0, 1.0] {
                p.grupa(|p| {
                    cale(p);
                    p.obroc(s * 48.0 * wyskok, PEKNIECIE.0 + s * 40.0, ZIEMIA);
                    p.skaluj(1.0 - 0.7 * wyskok, 1.0 - wyskok, PEKNIECIE.0 + s * 40.0, ZIEMIA);
                    polowka(p, 58.0, 72.0, if wyskok > 0.0 { s } else { 0.0 }, false);
                });
                if wyskok == 0.0 {
                    break;
                }
            }
        }
        // Górna połówka ląduje na głowie jak czapeczka i dopiero na końcu spada.
        let glowa = ptak::glowa_w(&poza);
        let na = ukl.punkt((glowa.0, glowa.1 - if z.stroj == Stroj::default() { 24.0 } else { 46.0 }));
        let zrzut = od(t, 0.92, 0.99);
        p.grupa(|p| {
            if pyk == 0.0 {
                cale(p);
            }
            let q = lerp_p((0., 0.), (na.0 - PEKNIECIE.0, na.1 - PEKNIECIE.1), pyk);
            p.przesun(q.0 - 26.0 * zrzut, q.1 - 26.0 * gorka(t, 0.5, 0.59) - 34.0 * gorka(t, 0.92, 1.04));
            p.obroc(-9.0 * pyk + ukl.obrot * pyk - 120.0 * zrzut, PEKNIECIE.0, PEKNIECIE.1);
            p.skaluj(1.0 - zrzut, 1.0 - zrzut, PEKNIECIE.0, PEKNIECIE.1);
            polowka(p, lerp(58.0, 41.0, pyk), lerp(80.0, 33.0, pyk), 0.0, true);
        });
        if pyk == 0.0 {
            p.grupa(|p| {
                cale(p);
                // Rysa biegnie po jajku ze środka na boki.
                let u = 0.35 * od(t, 0.18, 0.24) + 0.3 * od(t, 0.29, 0.36) + 0.35 * od(t, 0.41, 0.48);
                let rysa: Vec<P> = zygzak(58.0).into_iter().filter(|q| (q.0 - PEKNIECIE.0).abs() <= 58.0 * u).collect();
                if rysa.len() > 1 {
                    p.obrysuj(&lamana(&rysa), 2.6, ciemniej(SKORUPA, 0.55));
                }
            });
        }
        // Okruchy skorupki przy pęknięciu.
        for i in 0..9 {
            let f = (t - 0.5) / 0.16;
            if !(0.0..1.0).contains(&f) {
                break;
            }
            let a = PI * (1.08 + 0.84 * i as f32 / 8.0);
            let r = 40.0 + (52.0 + (i % 3) as f32 * 12.0) * od(f, 0.0, 1.0);
            let (x, y) = (PEKNIECIE.0 + a.cos() * r, PEKNIECIE.1 + a.sin() * r * 0.8 + 60.0 * f * f);
            let v = 7.0 * (1.0 - f) * od(f, 0.0, 0.12);
            p.wypelnij(&wielokat(&[(x - v, y + v * 0.6), (x, y - v), (x + v, y + v * 0.4)]), SKORUPA);
        }
        true
    }

    fn domek(&self) -> &'static str {
        "skrzynka na jajka"
    }
    fn w_domku(&self) -> P {
        (-6.0, -25.0)
    }
    fn domek_tyl(&self, p: &mut Plotno, _czas: f32) {
        p.wypelnij(&wielokat(&[(32., 122.), (188., 122.), (188., 208.), (32., 208.)]), pion(122.0, 0x7A4E34, 208.0, 0x5E3B2B));
        for (y, c) in [(118., 0.06), (142., 0.12), (166., 0.18)] {
            p.linia(&[(34., y), (186., y)], 17.0, ciemniej(DESKA, c));
            p.linia(&[(34., y - 5.0), (186., y - 5.0)], 2.4, alfa(0xFFFFFF, 0.25));
        }
        // Siano i dwa jajka po bokach lokatora.
        p.plama(&[(34., 208.), (36., 184.), (62., 174.), (110., 178.), (158., 174.), (184., 184.), (186., 208.)], ciemniej(SLOMA, 0.12));
        for (x, k, c) in [(52., -14., 0xFFF3E2), (168., 16., 0xEBC19A)] {
            p.grupa(|p| {
                p.obroc(k, x, 176.0);
                p.plama(&[(x, 150.), (x + 12., 164.), (x + 12., 180.), (x, 188.), (x - 12., 180.), (x - 12., 164.)], promien((x - 4.0, 163.0), 30.0, jasniej(c, 0.4), ciemniej(c, 0.1)));
            });
        }
    }
    fn domek_przod(&self, p: &mut Plotno, _czas: f32) {
        // Źdźbła sterczą zza deski.
        for i in 0..19 {
            let f = i as f32;
            let x = 34.0 + f * 8.4;
            let h = 13.0 + (f * 2.1).sin() * 5.0 - if (70.0..150.0).contains(&x) { 5.0 } else { 0.0 };
            p.linia(&[(x, 194.), (x + (f * 1.7).sin() * 4.0, 190.0 - h * 0.5), (x + (f * 1.7).sin() * 9.0, 190.0 - h)], 4.2, [SLOMA, jasniej(SLOMA, 0.35), ciemniej(SLOMA, 0.14)][i % 3]);
        }
        for (y, c) in [(188., 0.0), (206., 0.05)] {
            p.linia(&[(30., y), (190., y)], 17.0, ciemniej(DESKA, c));
            p.linia(&[(32., y - 5.0), (188., y - 5.0)], 2.6, alfa(0xFFFFFF, 0.35));
            for x in [64., 142.] {
                p.linia(&[(x, y + 2.0), (x + 17.0, y + 1.0)], 1.8, alfa(ciemniej(DESKA, 0.6), 0.35));
            }
        }
        for x in [27., 193.] {
            p.linia(&[(x, 110.), (x, 209.)], 15.0, jasniej(DESKA, 0.12));
            for y in [120., 144., 168., 188., 206.] {
                p.elipsa(x, y, 2.3, 2.3, alfa(ciemniej(DESKA, 0.7), 0.6));
            }
        }
        // Wypalony znaczek: jajko z serduszkiem.
        p.plama(&[(110., 182.), (119., 192.), (119., 203.), (110., 209.), (101., 203.), (101., 192.)], 0xFFF8EC);
        serce(p, 110.0, 198.0, 5.0, 0xF25D6B);
    }
}

/// Kosmyki puchu na obwodzie elipsy, od kąta do kąta; lekko oddychają.
fn puch(p: &mut Plotno, (sx, sy): P, (rx, ry): P, (od, do_): P, ile: usize, k: u32, z: &Poza) {
    for i in 0..ile {
        let a = (od + (do_ - od) * i as f32 / ile as f32).to_radians();
        let d = 1.0 + (i % 3) as f32 * 1.3 + (z.czas * 3.0 + i as f32 * 1.9).sin() * 0.8 + 2.0 * z.radosc.max(z.zlosc);
        let (c, s) = (a.cos(), a.sin());
        p.linia(&[(sx + c * (rx - 7.0), sy + s * (ry - 7.0)), (sx + c * (rx + d) - s * 3.0, sy + s * (ry + d) + c * 3.0)], 9.5, ciemniej(k, 0.05));
    }
}

/// Brzeg pękniętej skorupki.
fn zygzak(rx: f32) -> [P; 9] {
    std::array::from_fn(|i| (PEKNIECIE.0 + rx * (i as f32 - 4.0) / 3.8, PEKNIECIE.1 + if i % 2 == 0 { -5.5 } else { 5.5 }))
}
fn lamana(q: &[P]) -> tiny_skia::Path {
    let mut b = tiny_skia::PathBuilder::new();
    b.move_to(q[0].0, q[0].1);
    q[1..].iter().for_each(|q| b.line_to(q.0, q.1));
    b.finish().unwrap()
}
/// Połowa jajka; `bok` -1/1 zostawia tylko lewą/prawą część.
fn polowka(p: &mut Plotno, rx: f32, ry: f32, bok: f32, gora: bool) {
    let mut v = zygzak(rx).to_vec();
    if bok != 0.0 {
        v.retain(|q| (q.0 - PEKNIECIE.0) * bok >= -0.1);
    }
    let y = PEKNIECIE.1 + if gora { -200.0 } else { 200.0 };
    v.extend([(v[v.len() - 1].0, y), (v[0].0, y)]);
    p.przytnij(&wielokat(&v), |p| {
        p.elipsa(PEKNIECIE.0, PEKNIECIE.1, rx, ry, promien((PEKNIECIE.0 - rx * 0.35, PEKNIECIE.1 - ry * 0.4), ry * 1.5, 0xFFFDF8, ciemniej(SKORUPA, 0.14)));
        for (x, y) in [(-0.5, -0.45), (0.3, -0.6), (0.62, -0.2), (-0.1, -0.25), (-0.6, 0.35), (0.15, 0.4), (0.55, 0.5), (-0.2, 0.75)] {
            p.elipsa(PEKNIECIE.0 + x * rx, PEKNIECIE.1 + y * ry, 3.4, 2.8, alfa(0xE5BE92, 0.6));
        }
    });
}

const ZOLTY: Kurczak = Kurczak {
    futro: 0xFFE169,
    lapki: 0xFFA64A,
    dziob: 0xFF9A3D,
    brzuch: 0xFFF3B4,
    glowa: |p| {
        for x in [-26.0, 42.0] {
            p.elipsa(x, 24.0, 22.0, 16.0, alfa(0xFFF6C8, 0.6));
        }
    },
    pompon: false,
    plecy: |p| piorka(p, (110.0, 148.0), 5, alfa(0xE0AE3C, 0.55)),
    kark: |p| piorka(p, (0.0, -28.0), 5, alfa(0xE0AE3C, 0.3)),
};
const CZARNY: Kurczak = Kurczak {
    futro: 0x4B4552,
    lapki: 0x8A7F86,
    dziob: 0x9A8D90,
    brzuch: 0xFFF0C9,
    glowa: |p| {
        // Czarne pisklęta mają jasną buzię i brzuszek.
        p.plama(&[(8., -4.), (22., -15.), (42., -12.), (52., 8.), (46., 32.), (26., 46.), (8., 49.), (-10., 46.), (-30., 32.), (-36., 8.), (-26., -12.), (-6., -15.)], 0xFFF0C9);
    },
    plecy: |p| piorka(p, (110.0, 148.0), 5, alfa(0x8A7F86, 0.5)),
    kark: |p| {
        piorka(p, (0.0, -10.0), 5, alfa(0x8A7F86, 0.3));
        // Jasna plamka na potylicy, znak czarnych kurcząt.
        p.elipsa(0.0, -33.0, 13.0, 8.0, 0xFFF0C9);
    },
    ..ZOLTY
};
const ZIELONONOZKA: Kurczak = Kurczak {
    futro: 0xE2B877,
    lapki: 0x9DB36A,
    dziob: 0xE0A868,
    brzuch: 0xFFEFCB,
    glowa: |p| {
        const BRAZ: u32 = 0x7A4A2E;
        // Pręga przez czubek głowy i kreski za oczami, jak u dzikich kuraków.
        p.elipsa(8.0, 30.0, 46.0, 24.0, alfa(0xFFEFCB, 0.8));
        for x in [-10.0, 24.0] {
            p.linia(&[(x, -60.), (x * 0.9 + 0.8, -30.), (x * 0.55 + 3.6, -12.)], 6.0, 0xFFEFCB);
        }
        p.plama(&[(-4., -60.), (18., -60.), (18., -34.), (8., -4.), (-2., -34.)], BRAZ);
        for (a, b) in [(-15., -60.), (31., 66.)] {
            p.linia(&[(a, 4.), (lerp(a, b, 0.5), 0.), (b, 6.)], 6.5, BRAZ);
        }
    },
    // Pręga dzikich kuraków biegnie od czubka głowy przez całe plecy.
    plecy: |p| {
        for x in [-19.0, 19.0] {
            p.linia(&[(110.0 + x * 0.8, 116.0), (110.0 + x, 165.0), (110.0 + x * 0.5, 212.0)], 6.0, 0xFFEFCB);
        }
        p.plama(&[(98., 108.), (122., 108.), (125., 165.), (115., 214.), (105., 214.), (95., 165.)], 0x7A4A2E);
    },
    kark: |p| {
        for x in [-18.0, 18.0] {
            p.linia(&[(x, -60.0), (x * 1.1, -10.0), (x * 0.8, 56.0)], 6.0, 0xFFEFCB);
        }
        p.plama(&[(-12., -60.), (12., -60.), (15., -10.), (10., 60.), (-10., 60.), (-15., -10.)], 0x7A4A2E);
    },
    ..ZOLTY
};
const JEDWABISTY: Kurczak = Kurczak {
    futro: 0xFFF9EC,
    lapki: 0x7E889E,
    dziob: 0x68708A,
    brzuch: 0xFFFFFF,
    glowa: |p| {
        // Błękitne płatki przy uszach.
        for x in [-45.0, 55.0] {
            p.elipsa(x, 14.0, 6.5, 9.0, 0x7CC9D8);
        }
    },
    pompon: true,
    plecy: |p| piorka(p, (110.0, 148.0), 5, 0xEBDFCB),
    kark: |p| piorka(p, (0.0, -10.0), 4, alfa(0xEBDFCB, 0.7)),
};

pub const ODMIANY: &[super::Odmiana] =
    &[("Żółty", &ZOLTY), ("Czarny", &CZARNY), ("Zielononóżka", &ZIELONONOZKA), ("Jedwabisty", &JEDWABISTY)];

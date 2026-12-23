use crate::{plotno::*, ptak::{self, gorka, od}, szkielet::*, tyl::{piorka, Je}};
use std::f32::consts::{PI, TAU};

const KREM: u32 = 0xFFF0D6;

/// Wartość `trik` spoza 0..1: przód głowy rysowany w trakcie obrotu, bez pióropuszy (te idą osobno).
const SAMA_BUZIA: f32 = 2.0;

/// O ile głowa jest obrócona w trakcie sztuczki: pół obrotu, chwila przerwy tyłem, drugie pół.
fn obrot_glowy(t: f32) -> f32 {
    PI * (od(t, 0.12, 0.42) + od(t, 0.54, 0.84))
}

#[derive(Clone, Copy, PartialEq)]
enum Rodzaj {
    Uszatka,
    Sniezna,
    Plomykowka,
    Puszczyk,
    Pojdzka,
}

pub struct Zwierzak {
    rodzaj: Rodzaj,
    futro: u32,
    /// Czoło, lotki, ogon i pióropusze.
    ciemny: u32,
    /// Tarcza wokół oczu i jej brzeg.
    tarcza: u32,
    brzeg: u32,
    brzuch: u32,
    znaki: u32,
    dziob: u32,
    lapki: u32,
    teczowka: Option<u32>,
}
impl Postac for Zwierzak {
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
        self.ciemny
    }
    fn ogon(&self, p: &mut Plotno, z: &Poza) {
        let m = rytm(z.czas, 2.0, 12.0, z.radosc, 0.0) * lerp(3.0, 11.0, z.radosc) * (1.0 - z.sen * 0.8);
        for (kat, d, c) in [(-22.0, 19.0, 0.18), (8.0, 18.0, 0.10), (-7.0, 23.0, 0.0)] {
            p.grupa(|p| {
                p.obroc(kat + m, 0.0, 0.0);
                p.linia(&[(6., 0.), (-d, 3.)], 12.0, ciemniej(self.ciemny, c));

            });
        }
    }
    fn wzor_tulowia(&self, p: &mut Plotno, z: &Poza) {
        let dy = 11.0 * z.sen;
        p.elipsa(115.0, 184.0 + dy, 33.0, 35.0, self.brzuch);
        for i in 0..4 {
            for j in 0..4 {
                let (x, y) = (95.0 + j as f32 * 13.0 + (i % 2) as f32 * 6.5, 164.0 + i as f32 * 10.0 + dy);
                let c = alfa(self.znaki, 0.75);
                match self.rodzaj {
                    Rodzaj::Plomykowka => p.elipsa(x, y + 3.0, 1.8, 2.2, c),
                    Rodzaj::Puszczyk | Rodzaj::Pojdzka => p.linia(&[(x, y - 1.0), (x, y + 5.0)], 3.6, c),
                    Rodzaj::Sniezna if (i + j) % 2 == 1 => {}
                    _ => p.linia(&[(x - 5.0, y), (x - 3.0, y + 4.0), (x, y + 5.5), (x + 3.0, y + 4.0), (x + 5.0, y)], 2.6, c),
                }
            }
        }
    }
    fn uszy_tyl(&self, p: &mut Plotno, z: &Poza) {
        ptak::nastroszenie(p, (0.0, 2.0), (48.0, 41.0), 17.0 * puszy(z.odruch), 22, self.futro);
    }
    fn wzor_glowy(&self, p: &mut Plotno, z: &Poza) {
        if self.rodzaj == Rodzaj::Plomykowka {
            // Szlara w kształcie serca z ciemną krawędzią.
            let serce = plama(&[(8., -17.), (21., -31.), (41., -29.), (53., -7.), (49., 19.), (31., 37.), (8., 47.), (-15., 37.), (-33., 19.), (-37., -7.), (-25., -29.), (-5., -31.)]);
            p.obrysuj(&serce, 7.0, self.brzeg);
            p.wypelnij(&serce, self.tarcza);
            p.linia(&[(8., -14.), (8., 10.)], 4.0, alfa(self.futro, 0.4));
        } else {
            // Ciemne czoło schodzi w klin między tarczami wokół oczu.
            match self.rodzaj {
                Rodzaj::Sniezna => {}
                Rodzaj::Uszatka => p.plama(&[(8., 14.), (18., -8.), (44., -26.), (40., -60.), (8., -64.), (-24., -60.), (-30., -26.), (-2., -8.)], self.ciemny),
                // Bez pióropuszy widać boki głowy, więc ciemna czapeczka schodzi na skronie.
                _ => p.plama(&[(8., 14.), (18., -8.), (40., -18.), (62., -4.), (56., -56.), (8., -66.), (-46., -56.), (-60., 0.), (-34., -16.), (-2., -8.)], self.ciemny),
            }
            let kregi: &[(f32, u32)] = match self.rodzaj {
                // Puszczyk ma na szlarze współśrodkowe kręgi.
                Rodzaj::Puszczyk => &[(29.0, self.brzeg), (26.0, self.tarcza), (21.5, self.brzeg), (19.0, self.tarcza)],
                _ => &[(29.0, self.brzeg), (25.0, self.tarcza)],
            };
            for &(r, c) in kregi {
                for x in [-17.0, 33.0] {
                    p.elipsa(x, 9.0, r, r, c);
                }
            }
            p.plama(&[(8., 4.), (22., 22.), (20., 36.), (8., 41.), (-4., 36.), (-6., 22.)], self.tarcza);
        }
        self.czubek(p, 8.0);
        match self.rodzaj {
            // Jasne pasy nad oczami: u puszczyka pionowe na ciemieniu, u pójdźki srogie brwi.
            Rodzaj::Puszczyk => {
                for s in [-1.0, 1.0] {
                    p.linia(&[(8.0 + s * 5.0, -5.0), (8.0 + s * 12.0, -22.0), (8.0 + s * 15.0, -42.0)], 5.5, self.brzuch);
                }
            }
            Rodzaj::Pojdzka => {
                for s in [-1.0, 1.0] {
                    p.linia(&[(8.0 + s * 4.0, 2.0), (8.0 + s * 12.0, -12.0), (8.0 + s * 30.0, -18.5), (8.0 + s * 43.0, -15.0)], 7.0, self.brzuch);
                }
            }
            _ => {}
        }
        if let Some(k) = self.teczowka {
            ptak::teczowka(p, self.oczy(), z, k);
        }
    }
    fn pyszczek(&self, p: &mut Plotno, z: &Poza) {
        ptak::dziob(p, 8.5, 13.0, self.dziob, z);
    }
    fn uszy_przod(&self, p: &mut Plotno, z: &Poza) {
        if z.trik == SAMA_BUZIA {
            return;
        }
        let kat = obrot_glowy(z.trik);
        if kat > 0.0 && kat < TAU {
            self.obrocona_glowa(p, z, kat);
        }
        if self.rodzaj == Rodzaj::Uszatka {
            for s in [-1.0, 1.0] {
                self.uszko(p, z, s * kat.cos());
            }
        }
    }

    fn je_popcorn(&self) -> Je {
        Je::Lapka
    }
    fn tyl_tulowia(&self, p: &mut Plotno, _z: &Poza) {
        piorka(p, (110.0, 146.0), 6, alfa(self.ciemny, if self.rodzaj == Rodzaj::Sniezna { 0.9 } else { 0.55 }));
        let k = match self.rodzaj {
            Rodzaj::Sniezna => self.znaki,
            Rodzaj::Uszatka => self.ciemny,
            _ => self.brzuch,
        };
        // Plamki na końcach piór, w kolorze gatunku.
        for i in 0..5 {
            for j in [-1.0, 0.0, 1.0] {
                p.elipsa(110.0 + j * 15.0 + (i % 2) as f32 * 7.5, 147.0 + i as f32 * 12.0, 2.6, 2.0, alfa(k, 0.85));
            }
        }
    }
    fn tyl_glowy(&self, p: &mut Plotno, z: &Poza) {
        if !matches!(self.rodzaj, Rodzaj::Sniezna | Rodzaj::Plomykowka) {
            p.elipsa(0.0, -44.0, if self.rodzaj == Rodzaj::Uszatka { 40.0 } else { 54.0 }, 24.0, self.ciemny);
        }
        for i in 0..5 {
            for j in 0..7 {
                let (x, y) = (-48.0 + j as f32 * 16.0 + (i % 2) as f32 * 8.0, -20.0 + i as f32 * 13.0);
                p.linia(&[(x - 6.0, y), (x, y + 6.0), (x + 6.0, y)], 3.0, alfa(self.ciemny, 0.45));
            }
        }
        self.czubek(p, 0.0);
        match self.rodzaj {
            // Pójdźka naprawdę ma na karku „drugą twarz”.
            Rodzaj::Pojdzka => {
                for x in [-20.0, 20.0] {
                    // W kinie to tylko małe ciemne plamki, żeby nie czytały się jak zamknięte oczy.
                    if z.tyl > 0.5 {
                        p.elipsa(x * 0.8, -4.0, 6.0, 4.5, ciemniej(self.ciemny, 0.15));
                    } else {
                        p.elipsa(x, -2.0, 15.0, 11.0, self.brzuch);
                        p.elipsa(x, 0.0, 10.0, 8.0, self.ciemny);
                    }
                }
            }
            // Jasne pasy na ciemieniu puszczyka schodzą też z tyłu.
            Rodzaj::Puszczyk => {
                for s in [-1.0, 1.0] {
                    p.linia(&[(s * 11.0, -50.0), (s * 13.0, -34.0), (s * 9.0, -22.0)], 5.5, self.brzuch);
                }
            }
            _ => {}
        }
    }
    /// Ciało prawie stoi, tańczy głowa: sunie na boki, a potem przechyla się po sowiemu, gdy skrzydła otwierają się jak książka.
    fn ruch_tanca(&self, b: f32, z: &mut Poza) -> Option<Uklad> {
        let (bum, bok, czyta) = (bum(b), na_boki(b), druga_czesc(b));
        let wolno = na_boki(b / 2.0);
        z.glowa = (lerp(15.0 * bok, 5.0 * wolno, czyta), 4.0 * bum, lerp(-7.0 * bok, 31.0 * wolno, czyta));
        z.slupek = czyta;
        let otwarta = 0.08 + 0.72 * (0.5 + 0.5 * bok);
        z.lapki = (otwarta, otwarta);
        z.radosc = czyta;
        // Mruga raz na cztery uderzenia, dokładnie w rytm.
        z.mrug = if (b.rem_euclid(4.0) - 3.0).abs() < 0.15 { 1.0 } else { 0.0 };
        z.merda = 9.0 * bok;
        Some(Uklad { sy: 1.0 - 0.03 * bum, ..Default::default() })
    }

    fn sztuczka(&self) -> (&'static str, f32) {
        ("Kręci głową dookoła", 2.6)
    }
    fn uklad_glowy(&self, z: &Poza) -> Uklad {
        // Mały zamach w przeciwną stronę, potem dobicie po zatrzymaniu.
        let m = gorka(z.trik, 0.02, 0.2) - 0.7 * gorka(z.trik, 0.80, 0.93);
        Uklad { dx: -5.0 * m, obrot: -7.0 * m, ..Uklad::default() }
    }
    fn calosc(&self, p: &mut Plotno, z: &Poza) -> bool {
        let t = z.trik;
        if t <= 0.0 {
            let s = puszy(z.odruch);
            if s > 0.0 {
                ptak::nastroszenie(p, (107.0, 164.0), (45.0, 27.0), 17.0 * s, 18, self.ciemny);
                let [a, b] = ptak::skrzydla(z);
                let drzy = (z.odruch * 70.0).sin() * 4.0;
                ptak::cialo_rozpostarte(p, self, z, [lerp(a, 112.0 + drzy, s), lerp(b, 106.0 - drzy, s)], s);
            }
            return s > 0.0;
        }
        let dumna = od(t, 0.80, 0.86) * (1.0 - od(t, 0.93, 1.0));
        let [a, b] = ptak::skrzydla(z);
        let kat = 12.0 * gorka(t, 0.1, 0.84) + 34.0 * dumna * (1.0 + 0.4 * (t * 90.0).sin());
        ptak::cialo_ze_skrzydlami(p, self, &Poza { radosc: z.radosc.max(dumna), ..*z }, [a + kat, b + kat]);
        true
    }

    fn odruch(&self) -> (&'static str, f32) {
        ("Stroszy pióra", 2.8)
    }
    fn ruch_odruchu(&self, k: f32, z: &mut Poza) -> Uklad {
        // Kuli się, rozdyma i buja groźnie na boki, potem otrzepuje się i maleje.
        let (s, zamach, otrzep) = (puszy(k), gorka(k, 0.0, 0.16), gorka(k, 0.74, 0.96));
        z.zlosc = s;
        z.pysk = 0.45 * gorka(k, 0.26, 0.7);
        z.siad = 0.6 * zamach;
        Uklad {
            obrot: 6.0 * s * ((k - 0.24) * TAU * 3.0).sin() + 5.0 * otrzep * (k * 80.0).sin(),
            sx: 1.0 + 0.24 * s - 0.05 * zamach,
            sy: 1.0 + 0.2 * s - 0.08 * zamach,
            ..Uklad::default()
        }
    }

    fn domek(&self) -> &'static str {
        "dziupla"
    }
    fn w_domku(&self) -> P {
        (-5.0, -6.0)
    }
    fn domek_tyl(&self, p: &mut Plotno, _czas: f32) {
        p.elipsa(110.0, 160.0, 58.0, 56.0, pion(108.0, 0x3E2530, 212.0, 0x6B4238));
        p.elipsa(110.0, 208.0, 50.0, 10.0, 0xD9A25E);
    }
    fn domek_przod(&self, p: &mut Plotno, czas: f32) {
        const KORA: u32 = 0xA06E49;
        // Gałąź z listkami wychodzi zza pnia.
        p.linia(&[(168., 112.), (192., 106.), (214., 92.)], 11.0, ciemniej(KORA, 0.15));
        for (x, y, k) in [(216., 86., -60.), (206., 104., 70.), (196., 96., -100.)] {
            listek(p, (x, y), k + (czas * 1.4 + x).sin() * 5.0, 0x6DBB5C);
        }
        let pien = plama(&[(14., 215.), (36., 200.), (43., 160.), (42., 110.), (48., 58.), (110., 46.), (172., 58.), (178., 110.), (177., 160.), (184., 200.), (206., 215.), (110., 219.)]);
        let dziupla = plama(&[(70., 204.), (59., 166.), (71., 128.), (110., 110.), (149., 128.), (161., 166.), (150., 204.), (110., 211.)]);
        p.z_otworem(&pien, &dziupla, pion(60.0, jasniej(KORA, 0.16), 216.0, ciemniej(KORA, 0.15)));
        p.przytnij(&pien, |p| {
            let c = alfa(ciemniej(KORA, 0.55), 0.4);
            for l in [[(52., 90.), (50., 120.), (54., 142.)], [(48., 156.), (50., 178.), (44., 202.)], [(170., 84.), (172., 108.), (167., 134.)], [(170., 164.), (168., 184.), (176., 206.)], [(70., 84.), (66., 98.), (68., 110.)], [(148., 82.), (153., 96.), (150., 110.)]] {
                p.linia(&l, 3.2, c);
            }
        });
        p.obrysuj(&dziupla, 11.0, ciemniej(KORA, 0.22));
        p.obrysuj(&dziupla, 6.5, jasniej(KORA, 0.5));
        // Muchomorek przy korzeniu.
        p.linia(&[(34., 213.), (34., 202.)], 9.0, 0xFFF4E2);
        p.plama(&[(20., 201.), (24., 190.), (34., 185.), (44., 190.), (48., 201.), (34., 204.)], pion(185.0, 0xF2606A, 203.0, 0xD9434F));
        for (x, y, r) in [(29., 195., 2.6), (38., 191., 2.2), (41., 198., 2.0)] {
            p.elipsa(x, y, r, r, 0xFFFFFF);
        }
        // Korona: kępy od ciemnych z tyłu do jasnych z przodu.
        for (i, (x, y, r, k)) in [(46., 66., 30., 0x4C9E57), (174., 66., 30., 0x4C9E57), (110., 44., 36., 0x4C9E57), (76., 50., 32., 0x62B560), (146., 50., 32., 0x62B560), (58., 74., 21., 0x7CCB6C), (110., 64., 25., 0x7CCB6C), (162., 74., 21., 0x7CCB6C), (86., 76., 19., 0x7CCB6C), (136., 76., 19., 0x7CCB6C)].into_iter().enumerate() {
            let w = (czas * 1.2 + i as f32 * 0.9).sin() * 1.4;
            p.elipsa(x + w, y, r, r * 0.82, pion(y - r, jasniej(k, 0.2), y + r, k));
        }
    }
}

/// Odruch: 0..1, jak bardzo jest nastroszona.
fn puszy(k: f32) -> f32 {
    od(k, 0.12, 0.24) * (1.0 - od(k, 0.72, 0.84))
}

impl Zwierzak {
    /// Kropki i plamki na ciemieniu; `x` = środek głowy (z przodu twarz jest lekko w prawo).
    fn czubek(&self, p: &mut Plotno, x: f32) {
        let (kolor, r) = match self.rodzaj {
            Rodzaj::Sniezna => (self.znaki, 2.6),
            Rodzaj::Plomykowka => (self.brzeg, 1.9),
            Rodzaj::Pojdzka => (self.brzuch, 2.4),
            _ => return,
        };
        for (dx, y) in [(-37., -20.), (-29., -31.), (-15., -39.), (0., -33.), (0., -43.), (15., -39.), (29., -31.), (38., -20.)] {
            p.elipsa(x + dx, y, r * 1.25, r, kolor);
        }
    }

    /// Pióropusz z trzech piór: `s` od -1 (lewy) do 1 (prawy); w trakcie obrotu przechodzi przez środek.
    fn uszko(&self, p: &mut Plotno, z: &Poza, s: f32) {
        let ruch = (z.czas * 1.8 + s).sin() * 2.0 + 6.0 * (z.krok * TAU * 2.0).cos() * z.ruch.min(1.0);
        p.grupa(|p| {
            p.przesun(1.0 + s * 33.0, -41.0 + s * s * 9.0);
            p.obroc(s * (24.0 + 34.0 * z.smutek + 8.0 * z.sen + ruch) - 24.0 * z.zlosc - 6.0 * z.ruch - 12.0 * z.leci, 0.0, 6.0);
            p.skaluj(1.0, 1.0 + 0.12 * z.radosc - 0.12 * z.zlosc, 0.0, 6.0);
            let rozstaw = 1.0 + 0.3 * z.radosc - 0.4 * z.sen;
            for (kat, h, c) in [(34.0, 21.0, ciemniej(self.ciemny, 0.12)), (17.0, 27.0, jasniej(self.ciemny, 0.22)), (-2.0, 32.0, self.ciemny)] {
                p.grupa(|p| {
                    p.obroc(s * kat * rozstaw, 0.0, 8.0);
                    p.linia(&[(0., 8.), (-s * 2.0, 4.0 - h * 0.5), (s * 2.0, 6.0 - h)], 12.0, c);
                });
            }
        });
    }

    /// Tył głowy zakrywa narysowaną już buzię, a na nim leży przód zsunięty ku krawędzi, tak jak widać obracaną kulę.
    fn obrocona_glowa(&self, p: &mut Plotno, z: &Poza, kat: f32) {
        let f = self.futro();
        let ksztalt = plama(&[(0., -46.), (34., -36.), (53., -4.), (47., 26.), (24., 43.), (0., 46.), (-25., 43.), (-48., 26.), (-54., -4.), (-34., -36.)]);
        p.wypelnij(&ksztalt, promien((-14.0, -26.0), 92.0, jasniej(f, 0.22), ciemniej(f, 0.10)));
        p.przytnij(&ksztalt, |p| self.tyl_glowy(p, z));
        let sx = (1.0 + kat.cos()) / 2.0;
        if sx < 0.06 {
            return;
        }
        // Niższa przy krawędzi, żeby nie wystawała poza okrągły zarys głowy.
        let sy = (1.0 - (1.0 - sx).powi(2)).sqrt();
        let strona = if kat < PI { 1.0 } else { -1.0 };
        p.grupa(|p| p.przytnij(&ksztalt, |p| {
            p.przesun(54.0 * (1.0 - sx) * strona, 0.0);
            p.skaluj(sx, sy, 0.0, 0.0);
            // Głowa prosto z wspólnego szkieletu; cofamy jej własne ustawienie na płótnie.
            let prosto = Poza { mrug: z.mrug, radosc: z.radosc, pysk: z.pysk, trik: SAMA_BUZIA, stroj: Stroj { okulary: z.stroj.okulary, jakie: z.stroj.jakie, ..Default::default() }, ..Default::default() };
            let (x, y) = ptak::glowa_w(&prosto);
            p.przesun(-x, -y);
            glowa_na_miejscu(p, self, &prosto);
        }));
    }
}

fn listek(p: &mut Plotno, (x, y): P, kat: f32, k: u32) {
    p.grupa(|p| {
        p.przesun(x, y);
        p.obroc(kat, 0.0, 0.0);
        p.plama(&[(-2., 0.), (6., -6.), (18., 0.), (6., 6.)], k);
        p.linia(&[(0., 0.), (12., 0.)], 1.6, ciemniej(k, 0.25));
    });
}

pub const ODMIANY: &[super::Odmiana] = &[
    ("Uszatka", &Zwierzak { rodzaj: Rodzaj::Uszatka, futro: 0xBC8757, ciemny: 0x8F5D3C, tarcza: KREM, brzeg: 0xD1AB84, brzuch: KREM, znaki: 0xBC8757, dziob: 0xFFA93A, lapki: 0xF3A545, teczowka: None }),
    ("Śnieżna", &Zwierzak { rodzaj: Rodzaj::Sniezna, futro: 0xFBF8F1, ciemny: 0xD3CFD0, tarcza: 0xFFFFFF, brzeg: 0xE9E3DC, brzuch: 0xFFFFFF, znaki: 0x7F7986, dziob: 0x5A5563, lapki: 0xEFE6DA, teczowka: Some(0xFFC51F) }),
    ("Płomykówka", &Zwierzak { rodzaj: Rodzaj::Plomykowka, futro: 0xE3AC62, ciemny: 0xB98A5E, tarcza: 0xFFFAF1, brzeg: 0xA66C3C, brzuch: 0xFFF8EC, znaki: 0x9A6B45, dziob: 0xEB9C78, lapki: 0xE0AE92, teczowka: None }),
    ("Puszczyk", &Zwierzak { rodzaj: Rodzaj::Puszczyk, futro: 0x9C8A7A, ciemny: 0x6C5A4F, tarcza: 0xE6D9C6, brzeg: 0xB5A390, brzuch: 0xF1E6D5, znaki: 0x6C5A4F, dziob: 0xF0CB5E, lapki: 0xD8C7AE, teczowka: None }),
    ("Pójdźka", &Zwierzak { rodzaj: Rodzaj::Pojdzka, futro: 0x9A7350, ciemny: 0x75543A, tarcza: 0xEADBC4, brzeg: 0xBFA283, brzuch: 0xFFF7E8, znaki: 0x8A6341, dziob: 0xEFD36A, lapki: 0xE9D9BE, teczowka: Some(0xFFD21F) }),
];

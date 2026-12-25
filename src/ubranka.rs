//! Szafa: lista ubranek w każdym miejscu ciała i rysunki tych, których nie ma w `szkielet.rs`.
//! Wybór trzyma `Stroj`: przełączniki mówią, czy coś tam jest, a `jakie` – co dokładnie i w jakim kolorze.
use crate::{plotno::*, szkielet::*, zabawki::{iskierka, luk, na_elipsie}};
use std::f32::consts::{PI, TAU};

pub struct Ubranko {
    pub nazwa: &'static str,
    /// Wersje kolorystyczne; pierwsza jest domyślna.
    pub kolory: &'static [u32],
    /// Układ współrzędnych zależy od miejsca, opis przy `GLOWA` i następnych.
    rysuj: fn(&mut Plotno, &Poza, u32),
    /// Od którego poziomu przyjaźni jest w szafie; 0 = od początku.
    pub od: u32,
}
const fn u(nazwa: &'static str, kolory: &'static [u32], rysuj: fn(&mut Plotno, &Poza, u32)) -> Ubranko {
    Ubranko { nazwa, kolory, rysuj, od: 0 }
}
/// Nagroda za przyjaźń.
const fn n(od: u32, nazwa: &'static str, kolory: &'static [u32], rysuj: fn(&mut Plotno, &Poza, u32)) -> Ubranko {
    Ubranko { nazwa, kolory, rysuj, od }
}
/// Co dostaje się na tym poziomie.
pub fn nagroda(poziom: u32) -> Option<&'static Ubranko> {
    MIEJSCA.iter().flat_map(|m| m.1).find(|r| r.od == poziom && poziom > 0)
}

/// Układ głowy, na samym wierzchu.
pub const GLOWA: usize = 0;
/// Wołane dla każdego oka osobno, środek oka w (0,0).
pub const OCZY: usize = 1;
/// Układ głowy, ale pod nią, nad uszami i grzywą.
pub const SZYJA: usize = 2;
/// Przycięte do tułowia: (0,0) = środek pasa, x rośnie w stronę głowy, y w poprzek (±30).
pub const TULOW: usize = 3;
/// Układ płótna, na tułowiu; ptaki dostają tu pozę słupka.
pub const PLECY: usize = 4;
/// Spodenki, rękawiczki i buty rysuje sam szkielet.
pub const NOGI: usize = 5;
pub const LAPKI: usize = 6;
pub const STOPY: usize = 7;

const NAUSZNIKI: usize = 2;
const HELM: u8 = 7;
const SLONECZNE: u8 = 3;
pub const PELERYNA: u8 = 2;
pub const GWIEZDNA: u8 = 3;
/// Buty, na których zwierzak jeździ, zamiast chodzić.
pub const LYZWY: u8 = 1;
pub const ROLKI: u8 = 2;

/// Numery rzeczy i kolorów są w zapisanych ustawieniach, więc nowe dopisuj na końcu.
pub static MIEJSCA: [(&str, &[Ubranko]); 8] = [
    ("Głowa", &[
        u("Czapka Mikołaja", &[0xF25353], |p, z, _| czapka(p, z)),
        u("Zimowa czapka", &[0x4FA3D9, 0xE8606B, 0x5DB07A, 0x9A78CF], pompon),
        u("Nauszniki", &[0xF58FB0, 0x7CC4EC, 0xFFF3DF], nauszniki),
        u("Wianek", &[0xF58FB0, 0xFFFDF6, 0x8E9BEA], wianek),
        u("Kapelusz maga", &[0x6C51B5, 0x2F6DB5], czarodziej),
        u("Korona", &[0xFFC93C], korona),
        u("Poroże", &[0xA9714B], poroze),
        u("Hełm kosmonauty", &[0xF2994A, 0x4FA3D9], helm),
        u("Kokarda", &[0xF2607D, 0x4FA3D9, 0xFFC93C, 0x9A78CF], kokarda),
        u("Czapka żabka", &[0x7CC45E], zabka),
        n(2, "Imprezowa czapeczka", &[0xF2607D, 0x3FA7E0, 0x5DB07A, 0x9A78CF], imprezowa),
        n(4, "Opaska z serduszkami", &[0xF2476B, 0xFFC93C, 0x9A5BD0], serduszka),
        n(10, "Aureola", &[0xFFD24D], aureola),
    ]),
    ("Oczy", &[
        u("Okrągłe okulary", &[0x6B3FA0], |_, _, _| ()),
        u("Serduszka", &[0xF2476B, 0x9A5BD0], serduszko),
        u("Gwiazdki", &[0xFFC22E, 0x3FA7E0], gwiazdka),
        u("Słoneczne", &[0x3A2F45, 0xE8505B, 0xFFF3DF], sloneczne),
    ]),
    ("Szyja", &[
        u("Szalik", &[0xE8505B, 0x3FA37C, 0x4B93D8, 0xF2A93B], szalik),
        u("Muszka", &[0x3D6FC2, 0xE8505B, 0x8A5BC4], muszka),
        u("Dzwoneczek", &[0xE8505B, 0x4B93D8, 0x3FA37C], obroza),
        n(6, "Medal przyjaźni", &[0x3D66C9, 0xE23D4E, 0x3FA37C], medal),
    ]),
    ("Tułów", &[
        u("Kurtka", &[KURTKA], |_, _, _| ()),
        u("Zimowy sweter", &[0xD9434F, 0x2F8F6B, 0x3F6FB5], sweter),
        u("Sztormiak", &[0xFFCB3D, 0x6CC5D9], plaszcz),
        u("Strój pszczółki", &[0xFFC936], pszczolka),
    ]),
    ("Plecy", &[
        u("Plecaczek", &[0xF0786B, 0x5C9FE0, 0x68B57A], plecaczek),
        u("Skrzydełka", &[0xCDEBFA, 0xFAD1E3], skrzydelka),
        u("Peleryna", &[0xE23D4E, 0x3D66C9, 0x7A4FB8], peleryna),
        n(8, "Gwiezdna peleryna", &[0x2B2F6B, 0x5A2A6E], gwiezdna),
    ]),
    ("Nogi", &[u("Spodenki", &[SPODENKI], |_, _, _| ())]),
    ("Łapki", &[u("Rękawiczki", &[0x3FB68B], |_, _, _| ())]),
    ("Stopy", &[
        u("Kalosze", &[0xFFC93C], |_, _, _| ()),
        u("Łyżwy", &[0xFFFAF2, 0x7CC4EC, 0xF58FB0, 0xE8505B], |_, _, _| ()),
        u("Rolki", &[0xF2607D, 0x3FA7E0, 0x5DB07A, 0x9A78CF], |_, _, _| ()),
    ]),
];

impl Stroj {
    /// Największe rzeczy naraz: do sprawdzania, czy nic nie wychodzi poza obrazek.
    pub const NAJWIEKSZY: Stroj = Stroj { szyja: true, plecy: true, jakie: [(4, 0), (2, 0), (0, 0), (2, 0), (2, 0), (0, 0), (0, 0), (0, 0)], ..Stroj::PELNY };

    pub fn pole(&mut self, m: usize) -> &mut bool {
        [&mut self.czapka, &mut self.okulary, &mut self.szyja, &mut self.kurtka, &mut self.plecy, &mut self.spodenki, &mut self.rekawiczki, &mut self.buty].into_iter().nth(m).unwrap()
    }
    /// Co jest w danym miejscu: numer rzeczy i koloru.
    pub fn ma(mut self, m: usize) -> Option<(usize, usize)> {
        let (r, k) = self.jakie[m];
        self.pole(m).then_some((r as usize, k as usize))
    }
    pub fn zaloz(&mut self, m: usize, rzecz: usize, kolor: usize) {
        self.jakie[m] = (rzecz as u8, kolor as u8);
        *self.pole(m) = true;
    }
    /// Zakłada, a gdy to już jest na sobie, zdejmuje.
    pub fn przelacz(&mut self, m: usize, rzecz: usize) {
        if self.ma(m).is_some_and(|(r, _)| r == rzecz) {
            *self.pole(m) = false;
        } else {
            self.zaloz(m, rzecz, 0);
        }
    }
    /// Losuje z tego, co jest w szafie na danym poziomie przyjaźni.
    pub fn losowy(poziom: u32) -> Stroj {
        let mut s = Stroj::default();
        for (m, szansa) in [0.9, 0.45, 0.6, 0.6, 0.45, 0.3, 0.3, 0.4].into_iter().enumerate() {
            if fastrand::f32() < szansa {
                let Some(r) = fastrand::choice((0..MIEJSCA[m].1.len()).filter(|r| MIEJSCA[m].1[*r].od <= poziom).collect::<Vec<_>>()) else { continue };
                s.zaloz(m, r, fastrand::usize(..MIEJSCA[m].1[r].kolory.len()));
            }
        }
        // Jedna czapka to jeszcze nie strój.
        if (0..MIEJSCA.len()).filter(|&m| s.ma(m).is_some()).count() < 3 { Stroj::losowy(poziom) } else { s }
    }
    /// Numer spoza listy (plik z nowszej wersji) to po prostu pierwsza rzecz.
    pub(crate) fn rzecz(&self, m: usize) -> (&'static Ubranko, u32) {
        let (r, k) = self.jakie[m];
        let u = MIEJSCA[m].1.get(r as usize).unwrap_or(&MIEJSCA[m].1[0]);
        (u, *u.kolory.get(k as usize).unwrap_or(&u.kolory[0]))
    }
    /// Kolor rękawów; None = goła łapka.
    pub fn rekaw(&self) -> Option<u32> {
        self.kurtka.then(|| self.rzecz(TULOW).1)
    }
    /// Oczu nie widać zza szkła; ważne dla oczu rysowanych w `pyszczek`, czyli już po okularach.
    pub fn ciemne_szkla(&self) -> bool {
        self.okulary && self.jakie[OCZY].0 == SLONECZNE
    }
    pub fn w_helmie(&self) -> bool {
        self.czapka && self.jakie[GLOWA].0 == HELM
    }
}

/// But do kostki na płozie albo na kółkach (`kolka` = ich obrót); (0,0) = stopa, ziemia jest na y = 15.
pub(crate) fn do_jazdy(p: &mut Plotno, k: u32, kolka: Option<f32>, dalsza: bool) {
    let cien = |c: u32| if dalsza { ciemniej(c, 0.22) } else { c };
    if let Some(obrot) = kolka {
        p.linia(&[(-8.0, 9.0), (4.0, 10.5), (16.0, 9.0)], 4.5, cien(0x5B5470));
        for x in [-8.5, 4.0, 16.5] {
            p.elipsa(x, 10.4, 4.7, 4.7, cien(0x3A3448));
            p.elipsa(x, 10.4, 2.9, 2.9, cien(0xFFE39A));
            let (s, c) = obrot.to_radians().sin_cos();
            p.linia(&[(x - 2.6 * c, 10.4 - 2.6 * s), (x + 2.6 * c, 10.4 + 2.6 * s)], 1.6, cien(0xC97A2B));
        }
    } else {
        for x in [-5.0, 11.0] {
            p.linia(&[(x, 7.0), (x, 12.0)], 4.0, cien(0x7F90A3));
        }
        p.linia(&[(-11.0, 12.8), (4.0, 13.1), (17.0, 12.8), (22.5, 8.8)], 3.8, cien(0x8FA1B4));
        p.linia(&[(-10.0, 12.2), (4.0, 12.4), (16.0, 12.2)], 1.5, cien(0xF2F8FF));
    }
    p.linia(&[(0.0, -7.0), (0.0, -4.5)], 21.0, k);
    p.elipsa(5.0, -0.5, 15.5, 8.6, k);
    p.linia(&[(-8.0, 6.6), (17.5, 6.6)], 3.6, ciemniej(k, 0.5));
    // Sznurówki na podbiciu i puchaty mankiet.
    for i in 0..3 {
        let (x, y) = (5.0 + i as f32 * 2.6, -8.5 + i as f32 * 3.4);
        p.linia(&[(x - 2.5, y + 1.2), (x + 3.2, y - 1.0)], 1.7, ciemniej(k, 0.42));
    }
    p.linia(&[(-8.0, -15.0), (8.5, -15.0)], 6.0, if kolka.is_some() { jasniej(k, 0.55) } else { cien(0xFFFFFF) });
    p.linia(&[(-8.0, -12.4), (8.5, -12.4)], 1.4, alfa(ciemniej(k, 0.55), 0.35));
}

/// Rysuje to, co zwierzak ma w danym miejscu, w układzie współrzędnych tego miejsca.
pub fn ubierz(p: &mut Plotno, z: &Poza, m: usize) {
    if z.stroj.ma(m).is_some() {
        let (u, k) = z.stroj.rzecz(m);
        p.grupa(|p| (u.rysuj)(p, z, k));
    }
}

/// Czapka i słuchawki. Pałąk leży na czapce, a puchate nauszniki ustępują miejsca słuchawkom.
pub fn na_glowie(p: &mut Plotno, k: &dyn Postac, z: &Poza) {
    if z.sluchawki < 0.5 || z.stroj.ma(GLOWA).is_none_or(|(rzecz, _)| rzecz != NAUSZNIKI) {
        p.grupa(|p| {
            // Od tyłu widać drugą stronę: kokarda i pompon przechodzą na drugi bok.
            if z.tyl > 0.5 && !z.stroj.w_helmie() {
                p.skaluj(-1.0, 1.0, 0.0, 0.0);
            }
            ubierz(p, z, GLOWA);
        });
    }
    if z.sluchawki > 0.01 {
        p.grupa(|p| {
            if z.stroj.w_helmie() {
                p.skaluj(1.2, 1.2, 2.0, -4.0);
            } else {
                // Czapka żaby siedzi wyżej, ale pałąk zostaje na głowie: oczy wystają nad nim.
                p.przesun(0.0, k.wyzej_czapka());
            }
            sluchawki(p, z, k.futro());
        });
        if !z.stroj.w_helmie() {
            p.grupa(|p| k.na_sluchawkach(p, z));
        }
    }
}
/// Kolor najbardziej odległy od futra, żeby słuchawki było widać na każdym.
fn sluchawki(p: &mut Plotno, z: &Poza, futro: u32) {
    let odleglosc = |k: u32| (0..3).map(|i| ((k >> (i * 8) & 255) as i32 - (futro >> (i * 8) & 255) as i32).pow(2)).sum::<i32>();
    let k = [0xF2607D, 0x2FA89A, 0x5B6FD8].into_iter().max_by_key(|k| odleglosc(*k)).unwrap();
    let s = z.sluchawki;
    // Spadają z góry szeroko rozchylone i zaciskają się na uszach.
    p.przesun(0.0, -85.0 * (1.0 - s));
    p.skaluj(lerp(1.35, 1.0, s) * (s * 4.0).min(1.0), (s * 4.0).min(1.0), 2.0, 0.0);
    let srodek = 3.0 * (1.0 - z.tyl);
    let palak = [(-52., -2.), (-47., -26.), (-27., -44.), (0., -49.5), (27., -44.), (47., -26.), (52., -2.)].map(|(x, y)| (x + srodek, y));
    p.linia(&palak, 9.0, 0x3A3448);
    p.linia(&palak[1..6], 3.0, alfa(jasniej(k, 0.4), 0.9));
    for s in [-1.0, 1.0] {
        p.grupa(|p| {
            p.przesun(srodek + s * 53.0, 6.0);
            p.obroc(s * -4.0, 0.0, 0.0);
            p.elipsa(s * -4.0, 0.0, 11.0, 19.0, 0x3A3448);
            p.elipsa(s * 3.0, 0.0, 11.5, 17.0, pion(-17.0, jasniej(k, 0.2), 17.0, ciemniej(k, 0.1)));
            p.elipsa(s * 4.5, 0.0, 5.5, 8.5, alfa(0xFFFFFF, 0.55));
        });
    }
}

/// Od tyłu widać tylko pasek na karku, a szalik jest zawiązany z przodu.
pub fn szyja_z_tylu(p: &mut Plotno, z: &Poza) {
    let Some((rzecz, _)) = z.stroj.ma(SZYJA) else { return };
    let kol = z.stroj.rzecz(SZYJA).1;
    let l = [(-36., 34.), (-18., 43.), (0., 45.), (18., 43.), (36., 34.)];
    if rzecz == 0 {
        p.linia(&l, 19.0, ciemniej(kol, 0.1));
        p.linia(&l.map(|(x, y)| (x, y - 2.0)), 15.0, kol);
        for x in [-22.0, -7.0, 8.0, 23.0f32] {
            p.linia(&[(x, 36.0 - x.abs() * 0.12), (x - 2.0, 49.0 - x.abs() * 0.2)], 3.4, jasniej(kol, 0.45));
        }
    } else {
        p.linia(&l, 10.0, ciemniej(kol, 0.2));
        p.linia(&l, 7.0, kol);
    }
}
/// Plecak, skrzydełka albo peleryna widziane od tyłu; układ płótna.
pub fn z_tylu(p: &mut Plotno, z: &Poza) {
    let Some((rzecz, _)) = z.stroj.ma(PLECY) else { return };
    let kol = z.stroj.rzecz(PLECY).1;
    match rzecz as u8 {
        PELERYNA | GWIEZDNA => {
            let f = |i: f32| (z.czas * 1.6 + i).sin() * 1.6;
            let s = plama(&[(82., 130.), (110., 136.), (138., 130.), (158., 172.), (166. + f(0.0), 207.), (138., 203. + f(1.0)), (110., 208. + f(2.0)), (82., 203. + f(3.0)), (54. + f(4.0), 207.), (62., 172.)]);
            p.wypelnij(&s, pion(130.0, jasniej(kol, 0.1), 208.0, ciemniej(kol, 0.12)));
            p.przytnij(&s, |p| {
                for x in [-26.0, 26.0] {
                    p.linia(&[(110.0 + x * 0.5, 140.0), (110.0 + x, 175.0), (110.0 + x * 1.3, 208.0)], 3.0, alfa(ciemniej(kol, 0.6), 0.28));
                }
            });
            // W grupie, bo po pelerynie rysują się jeszcze skrzydła ptaków.
            p.grupa(|p| {
                p.przesun(110.0, 170.0);
                p.wypelnij(&gwiazda(15.0, 0.48), 0xFFD24D);
                if rzecz as u8 == GWIEZDNA {
                    gwiazdki(p, z, 1.5);
                }
            });
        }
        0 => p.grupa(|p| {
            p.linia(&[(88., 132.), (84., 150.)], 7.0, ciemniej(kol, 0.36));
            p.linia(&[(132., 132.), (136., 150.)], 7.0, ciemniej(kol, 0.36));
            p.przesun(110.0, 188.0);
            p.skaluj(1.4, 1.25, 0.0, 0.0);
            p.linia(&[(-5., -37.), (0., -42.), (5., -37.)], 3.4, ciemniej(kol, 0.36));
            let s = plama(&[(-18., 2.), (-19., -16.), (-15., -33.), (0., -37.), (15., -33.), (19., -16.), (18., 2.), (0., 5.)]);
            p.wypelnij(&s, pion(-37.0, jasniej(kol, 0.16), 5.0, ciemniej(kol, 0.14)));
            p.plama(&[(-12., 0.), (-12.5, -13.), (0., -15.), (12.5, -13.), (12., 0.), (0., 2.)], jasniej(kol, 0.3));
            p.linia(&[(-17., -20.), (-8., -15.5), (0., -14.5), (8., -15.5), (17., -20.)], 3.0, ciemniej(kol, 0.3));
            serce(p, 0.0, -5.5, 4.4, 0xFFF6E8);
            p.elipsa(0.0, -17.0, 3.0, 3.6, 0xFFC93C);
        }),
        _ => {
            let trzepot = (z.czas * 2.6).sin() * 7.0 + 8.0 * z.radosc;
            for s in [-1.0, 1.0] {
                for (kat, dl, sz) in [(-22.0, 66.0, 21.0), (22.0, 46.0, 16.0)] {
                    p.grupa(|p| {
                        p.przesun(110.0 + s * 5.0, 160.0);
                        p.skaluj(s, 1.0, 0.0, 0.0);
                        p.obroc(kat - trzepot, 0.0, 0.0);
                        let c = plama(&[(0., 0.), (dl * 0.35, -sz * 0.8), (dl * 0.8, -sz), (dl, -sz * 0.1), (dl * 0.8, sz * 0.8), (dl * 0.35, sz * 0.55)]);
                        p.wypelnij(&c, Farba::Promien { s: (dl * 0.4, -sz * 0.2), r: dl * 0.7, c0: kolor(jasniej(kol, 0.7), 0.95), c1: kolor(kol, 0.95) });
                        p.obrysuj(&c, 2.2, miks(kol, 0x6E86C9, 0.35));
                    });
                }
            }
        }
    }
}

/// `pas` to dwa końce linii pasa; dalej układ opisany przy `TULOW`.
pub fn na_tulowiu(p: &mut Plotno, z: &Poza, (a, b): (P, P)) {
    p.grupa(|p| {
        p.przesun((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0);
        p.obroc((a.0 - b.0).atan2(b.1 - a.1).to_degrees(), 0.0, 0.0);
        ubierz(p, z, TULOW);
    });
}
pub fn na_plecach(p: &mut Plotno, k: &dyn Postac, z: &Poza) {
    p.grupa(|p| {
        p.przesun(-0.5 * k.grzbiet(), -0.87 * k.grzbiet());
        ubierz(p, z, PLECY);
        if !k.ptak() {
            zapiecie(p, z, w_pozie(z, [(136., 142.), (130., 140.), (146., 196.), (122., 126.)]), k.szer_kolnierza(z).powi(2));
        }
    });
}
/// Sznurek i klamra peleryny na piersi, pod brodą; `c` = środek szyi.
pub fn zapiecie(p: &mut Plotno, z: &Poza, c: P, szer: f32) {
    if z.stroj.ma(PLECY).is_none_or(|(rzecz, _)| !matches!(rzecz as u8, PELERYNA | GWIEZDNA)) {
        return;
    }
    let k = z.stroj.rzecz(PLECY).1;
    let sznur = [(-30., -2.), (-14., 11.), (4., 14.), (20., 9.), (30., -3.)].map(|(x, y)| ((x + 34.0) * szer - 34.0 + c.0, y + c.1));
    p.linia(&sznur, 7.0, jasniej(k, 0.12));
    p.elipsa(sznur[2].0, sznur[2].1, 6.5, 6.5, 0xE9A92C);
    p.elipsa(sznur[2].0 - 0.5, sznur[2].1 - 1.0, 5.0, 5.0, 0xFFD66B);
}

// ---------- Kształty ----------
fn gwiazda(r: f32, wciecie: f32) -> tiny_skia::Path {
    wielokat(&std::array::from_fn::<P, 10, _>(|i| {
        let r = if i % 2 == 0 { r } else { r * wciecie };
        na_elipsie((0.0, 0.0), r, r, i as f32 * PI / 5.0 - PI / 2.0)
    }))
}
/// Puszysta kulka: jasny środek na wianku z ciemniejszych kłębków.
fn puch(p: &mut Plotno, (x, y): P, r: f32, k: u32) {
    for i in 0..9 {
        let q = na_elipsie((x, y), r * 0.72, r * 0.72, i as f32 * TAU / 9.0);
        p.elipsa(q.0, q.1, r * 0.4, r * 0.4, ciemniej(k, 0.1));
    }
    p.elipsa(x - r * 0.06, y - r * 0.08, r * 0.86, r * 0.86, promien((x - r * 0.3, y - r * 0.4), r * 1.4, jasniej(k, 0.4), k));
}
fn kwiatek(p: &mut Plotno, (x, y): P, r: f32, obrot: f32, k: u32) {
    for i in 0..5 {
        let q = na_elipsie((x, y), r * 0.56, r * 0.56, obrot + i as f32 * TAU / 5.0);
        p.elipsa(q.0, q.1, r * 0.5, r * 0.5, k);
    }
    p.elipsa(x, y, r * 0.36, r * 0.36, 0xFFC93C);
}
fn dzwoneczek(p: &mut Plotno, x: f32, y: f32, r: f32) {
    p.elipsa(x, y, r, r, promien((x - r * 0.3, y - r * 0.4), r * 1.7, 0xFFE07A, 0xEFA52A));
    p.linia(&[(x - r * 0.72, y + r * 0.15), (x + r * 0.72, y + r * 0.15)], r * 0.2, 0xB97A12);
    p.linia(&[(x, y + r * 0.2), (x, y + r * 0.62)], r * 0.3, 0x8A5410);
    p.elipsa(x - r * 0.35, y - r * 0.42, r * 0.24, r * 0.16, alfa(0xFFFFFF, 0.85));
}

// ---------- Głowa ----------
fn pompon(p: &mut Plotno, z: &Poza, k: u32) {
    p.obroc(-6.0, 0.0, -20.0);
    let maj = (z.czas * 3.0).sin() * 1.2 + (z.krok * TAU).sin() * 3.0 * z.ruch;
    puch(p, (maj, -70.0), 12.5, 0xFFF6E8);
    let kopula = plama(&[(-46., -16.), (-43., -36.), (-26., -55.), (0., -61.), (26., -55.), (43., -36.), (47., -16.), (0., -24.)]);
    p.wypelnij(&kopula, pion(-62.0, jasniej(k, 0.16), -18.0, ciemniej(k, 0.1)));
    p.przytnij(&kopula, |p| {
        let zygzak: Vec<P> = (0..=16).map(|i| (-48.0 + i as f32 * 6.0, if i % 2 == 0 { -38.0 } else { -45.0 })).collect();
        p.obrysuj(&otwarta(&zygzak), 3.4, 0xFFF6E8);
        for x in [-24.0, -8.0, 8.0, 24.0] {
            p.elipsa(x, -52.5, 2.0, 2.0, 0xFFF6E8);
        }
    });
    p.linia(&[(-45., -17.), (0., -28.), (46., -17.)], 15.0, jasniej(k, 0.3));
    for i in -5..=5 {
        let x = i as f32 * 8.4;
        let y = -28.0 + (x / 45.0).powi(2) * 11.0;
        p.linia(&[(x, y - 4.5), (x + x * 0.03, y + 4.5)], 1.8, alfa(ciemniej(k, 0.4), 0.4));
    }
}
/// Łamana bez zamykania.
fn otwarta(q: &[P]) -> tiny_skia::Path {
    let mut b = tiny_skia::PathBuilder::new();
    b.move_to(q[0].0, q[0].1);
    for w in &q[1..] {
        b.line_to(w.0, w.1);
    }
    b.finish().unwrap()
}

fn nauszniki(p: &mut Plotno, _: &Poza, k: u32) {
    let palak = [(-52., 0.), (-45., -29.), (-26., -45.), (0., -50.), (27., -44.), (45., -33.), (55., 0.)];
    p.linia(&palak, 7.0, ciemniej(k, 0.34));
    p.linia(&palak[1..6], 2.2, alfa(0xFFFFFF, 0.5));
    puch(p, (-52.0, 5.0), 16.0, k);
    puch(p, (58.0, 6.0), 14.0, k);
}

fn wianek(p: &mut Plotno, _: &Poza, k: u32) {
    let miejsce = |i: f32| na_elipsie((0.0, -4.0), 48.0, 38.0, PI + 0.30 + i * (PI - 0.60) / 12.0);
    p.linia(&(0..=12).map(|i| miejsce(i as f32)).collect::<Vec<_>>(), 5.0, 0x4F9E58);
    for i in 0..=12 {
        let ((x, y), bok) = (miejsce(i as f32), if i % 2 == 0 { -1.0 } else { 1.0 });
        p.grupa(|p| {
            p.przesun(x, y);
            p.obroc(i as f32 * 12.0 - 72.0 + 90.0 * bok, 0.0, 0.0);
            p.plama(&[(0., 0.), (5., -4.5), (13., 0.), (5., 4.5)], [0x6CBF6A, 0x57A862][i % 2]);
        });
    }
    for (i, (r, biel)) in [(6.5, 0.7), (9.0, 0.0), (7.5, 0.55), (11.0, 0.0), (7.5, 0.55), (9.0, 0.0), (6.5, 0.7)].into_iter().enumerate() {
        kwiatek(p, miejsce(i as f32 * 2.0), r, i as f32, miks(k, 0xFFFFFF, biel));
    }
}

fn czarodziej(p: &mut Plotno, z: &Poza, k: u32) {
    p.obroc(-5.0, 0.0, -30.0);
    let maj = (z.czas * 2.2).sin() * 2.0 + (z.krok * TAU).sin() * 3.0 * z.ruch;
    let stozek = plama(&[(-35., -30.), (-27., -48.), (-17., -66.), (-2. + maj * 0.4, -80.), (20. + maj, -84.), (38. + maj, -73.), (22. + maj * 0.7, -70.), (25., -54.), (36., -30.), (0., -24.)]);
    p.wypelnij(&stozek, pion(-84.0, jasniej(k, 0.2), -30.0, ciemniej(k, 0.08)));
    p.przytnij(&stozek, |p| {
        p.linia(&[(-40., -39.), (0., -34.), (42., -39.)], 9.0, 0xFFC93C);
        for (x, y, r) in [(-12., -52., 6.), (11., -60., 7.5), (20., -46., 4.5), (4., -75., 4.)] {
            p.grupa(|p| {
                p.przesun(x, y);
                p.obroc(x, 0.0, 0.0);
                p.wypelnij(&gwiazda(r, 0.45), 0xFFE28A);
            });
        }
    });
    p.plama(&[(-60., -27.), (-38., -34.), (0., -31.), (38., -34.), (60., -27.), (38., -19.), (0., -17.), (-38., -19.)], pion(-34.0, jasniej(k, 0.12), -17.0, ciemniej(k, 0.14)));
    p.linia(&[(-50., -28.), (-28., -30.5), (0., -28.5)], 2.4, alfa(0xFFFFFF, 0.35));
}

fn korona(p: &mut Plotno, z: &Poza, k: u32) {
    p.obroc(-7.0, 0.0, -30.0);
    let s = wielokat(&[(-28., -36.), (-34., -64.), (-17., -52.), (0., -72.), (17., -52.), (34., -64.), (28., -36.), (14., -32.5), (0., -31.5), (-14., -32.5)]);
    let zloto = pion(-72.0, jasniej(k, 0.4), -32.0, ciemniej(k, 0.16));
    p.obrysuj(&s, 5.0, zloto);
    p.wypelnij(&s, zloto);
    for (x, y) in [(-34., -65.), (0., -73.), (34., -65.)] {
        p.elipsa(x, y, 5.0, 5.0, jasniej(k, 0.45));
    }
    p.linia(&[(-28., -38.), (0., -34.), (28., -38.)], 3.0, alfa(ciemniej(k, 0.5), 0.35));
    for (x, y, r, c) in [(0., -46., 5.6, 0xF2476B), (-18., -44.5, 4.0, 0x4FB8E8), (18., -44.5, 4.0, 0x4FB8E8)] {
        p.elipsa(x, y, r, r * 1.15, c);
        p.elipsa(x - r * 0.3, y - r * 0.4, r * 0.3, r * 0.3, alfa(0xFFFFFF, 0.85));
    }
    let t = (z.czas * 0.5).fract();
    iskierka(p, -20.0, -56.0, 9.0 * (t * 2.2 * PI).sin().max(0.0) * (t < 0.46) as u8 as f32 + 0.01, 0xFFFFFF);
}

fn poroze(p: &mut Plotno, z: &Poza, k: u32) {
    let maj = (z.krok * TAU).sin() * 2.0 * z.ruch;
    for s in [-1.0, 1.0] {
        p.grupa(|p| {
            p.przesun(s * 19.0, -40.0);
            p.skaluj(s, 1.0, 0.0, 0.0);
            p.obroc(maj, 0.0, 0.0);
            for g in [&[(0., 2.), (4., -14.), (14., -27.), (17., -42.)][..], &[(5., -16.), (-4., -26.), (-6., -36.)], &[(13., -26.), (25., -29.), (31., -38.)]] {
                p.linia(g, 8.0, pion(-42.0, jasniej(k, 0.22), 2.0, k));
            }
        });
    }
    p.linia(&[(-43., -25.), (-24., -40.), (0., -46.), (24., -40.), (43., -25.)], 7.0, 0xD9434F);
    for (x, kat) in [(-6., 200.0), (6., -20.0)] {
        p.grupa(|p| {
            p.przesun(x * 0.6, -44.0);
            p.obroc(kat, 0.0, 0.0);
            p.plama(&[(0., 0.), (6., -6.), (17., -1.), (7., 5.)], 0x3E9A54);
        });
    }
    for (x, y) in [(-4., -42.), (4., -42.), (0., -48.)] {
        p.elipsa(x, y, 4.0, 4.0, 0xF2476B);
    }
}

fn helm(p: &mut Plotno, z: &Poza, k: u32) {
    p.linia(&[(30., -60.), (37., -76.)], 3.4, 0xB9C4D2);
    p.elipsa(37.0, -77.0, 4.6, 4.6, if (z.czas * 1.2).fract() < 0.5 { 0xFF6B6B } else { k });
    let szyba = elipsa(SZYBA.0, SZYBA.1, SZYBA.2, SZYBA.2).unwrap();
    p.wypelnij(&szyba, Farba::Promien { s: (-20.0, -30.0), r: 110.0, c0: kolor(0xFFFFFF, 0.02), c1: kolor(0x8FD0F5, 0.34) });
    p.obrysuj(&szyba, 4.6, 0xEEF2F8);
    p.linia(&luk((SZYBA.0, SZYBA.1), 55.0, 55.0, 3.5, 4.35), 6.0, alfa(0xFFFFFF, 0.75));
    p.linia(&luk((SZYBA.0, SZYBA.1), 55.0, 55.0, 4.55, 4.7), 6.0, alfa(0xFFFFFF, 0.75));
    // Kołnierz skafandra zasłania łączenie z szyją.
    let kolnierz = [(-38., 46.), (-16., 56.), (4., 58.5), (24., 56.), (45., 45.)];
    p.linia(&kolnierz, 15.0, 0xC9D3E0);
    p.linia(&kolnierz.map(|(x, y)| (x, y - 1.5)), 11.5, 0xF6F9FD);
    p.linia(&kolnierz.map(|(x, y)| (x, y - 0.5)), 3.4, k);
}
const SZYBA: (f32, f32, f32) = (2.0, -4.0, 63.0);
/// Głowa w hełmie jest ciut mniejsza, a uszy, rogi i grzywa kończą się na szybie; szyja poniżej zostaje.
pub fn pod_szyba(p: &mut Plotno, glowa: impl FnOnce(&mut Plotno)) {
    p.elipsa(SZYBA.0, SZYBA.1, SZYBA.2, SZYBA.2, 0xDDF0FB);
    let mut b = tiny_skia::PathBuilder::new();
    b.push_circle(SZYBA.0, SZYBA.1, SZYBA.2 - 1.0);
    b.push_rect(tiny_skia::Rect::from_xywh(-60.0, 46.0, 124.0, 80.0).unwrap());
    p.przytnij(&b.finish().unwrap(), |p| p.grupa(|p| {
        p.skaluj(0.93, 0.93, 0.0, 40.0);
        glowa(p);
    }));
}

fn kokarda(p: &mut Plotno, z: &Poza, k: u32) {
    p.przesun(-27.0, -39.0);
    p.obroc(-24.0 + (z.krok * TAU).sin() * 3.0 * z.ruch, 0.0, 0.0);
    kokardka(p, 1.0, k);
}
/// Kokarda ze środkiem w (0,0), szeroka na 60.
fn kokardka(p: &mut Plotno, s: f32, k: u32) {
    p.skaluj(s, s, 0.0, 0.0);
    for b in [-1.0, 1.0] {
        p.plama(&[(b * 2., 2.), (b * 9., 13.), (b * 19., 21.), (b * 11., 22.), (b * 2., 10.)], ciemniej(k, 0.2));
        p.plama(&[(0., -2.), (b * 12., -14.), (b * 26., -15.), (b * 30., 0.), (b * 26., 14.), (b * 12., 11.), (0., 3.)], pion(-15.0, jasniej(k, 0.2), 14.0, ciemniej(k, 0.06)));
        p.linia(&[(b * 7., -1.), (b * 14., -4.), (b * 21., -4.)], 2.4, alfa(ciemniej(k, 0.5), 0.4));
        p.linia(&[(b * 7., 3.), (b * 13., 4.5)], 2.2, alfa(ciemniej(k, 0.5), 0.35));
    }
    p.elipsa(0.0, 0.0, 7.4, 8.2, promien((-2.0, -3.0), 12.0, jasniej(k, 0.3), k));
}

fn zabka(p: &mut Plotno, z: &Poza, k: u32) {
    p.obroc(-5.0, 0.0, -20.0);
    let mruga = (z.czas * 0.35).fract() > 0.96;
    for x in [-24.0, 24.0] {
        p.elipsa(x, -56.0, 15.0, 15.0, pion(-72.0, jasniej(k, 0.22), -42.0, k));
    }
    let kopula = [(-48., -14.), (-45., -36.), (-26., -53.), (0., -57.), (26., -53.), (45., -36.), (49., -14.), (0., -23.)];
    p.plama(&kopula, pion(-58.0, jasniej(k, 0.12), -14.0, ciemniej(k, 0.1)));
    p.linia(&[(-46., -15.5), (0., -24.5), (47., -15.5)], 5.0, ciemniej(k, 0.18));
    // Buzia jest tylko z przodu.
    if z.tyl > 0.5 {
        return;
    }
    for x in [-24.0, 24.0] {
        if mruga {
            p.linia(&[(x - 7.0, -56.0), (x, -53.0), (x + 7.0, -56.0)], 3.2, CIEMNY);
            continue;
        }
        p.elipsa(x, -57.0, 10.0, 10.0, 0xFFFFFF);
        p.elipsa(x + 1.5, -56.0, 6.0, 6.6, CIEMNY);
        p.elipsa(x - 0.5, -58.5, 2.2, 2.4, 0xFFFFFF);
    }
    p.linia(&[(-15., -37.), (-7., -32.5), (0., -31.5), (7., -32.5), (15., -37.)], 3.0, ciemniej(k, 0.62));
    for x in [-26.0, 26.0] {
        p.elipsa(x, -34.0, 5.5, 3.8, alfa(0xFF8E97, 0.75));
    }
}

fn imprezowa(p: &mut Plotno, z: &Poza, k: u32) {
    p.obroc(-9.0, 0.0, -30.0);
    let s = plama(&[(-25., -33.), (-13., -53.), (-3., -72.), (0., -75.), (3., -72.), (13., -53.), (25., -33.), (0., -27.5)]);
    p.wypelnij(&s, pion(-76.0, jasniej(k, 0.25), -30.0, ciemniej(k, 0.06)));
    p.przytnij(&s, |p| {
        for y in [-34.0, -51.0, -67.0] {
            p.linia(&[(-34., y + 9.0), (34., y - 9.0)], 6.0, 0xFFF6E8);
        }
    });
    p.linia(&[(-25., -33.), (0., -27.5), (25., -33.)], 3.0, alfa(ciemniej(k, 0.45), 0.45));
    let maj = (z.czas * 3.1).sin() * 0.8 + (z.krok * TAU).sin() * 2.5 * z.ruch;
    puch(p, (maj, -75.0), 7.5, 0xFFD24D);
}
fn serduszka(p: &mut Plotno, z: &Poza, k: u32) {
    p.linia(&[(-46., -18.), (-28., -38.), (0., -45.), (28., -38.), (46., -18.)], 6.5, ciemniej(k, 0.18));
    p.linia(&[(-27., -39.), (0., -45.8), (27., -39.)], 2.0, alfa(0xFFFFFF, 0.5));
    for s in [-1.0, 1.0] {
        p.grupa(|p| {
            p.przesun(s * 19.0, -41.0);
            // Sprężynki kiwają się każda po swojemu i odchylają od podskoku.
            p.skaluj(0.92, 0.92, 0.0, 0.0);
            p.obroc(s * 9.0 + (z.czas * 2.7 + s).sin() * 5.0 + (z.krok * TAU + s).sin() * 12.0 * z.ruch, 0.0, 0.0);
            let sprezyna: Vec<P> = (0..=12).map(|i| ((i as f32 * PI / 2.0).sin() * 2.6, -i as f32 * 1.7)).collect();
            p.linia(&sprezyna, 2.6, 0x8C93A6);
            p.obroc(s * 6.0, 0.0, -28.0);
            serce(p, 0.0, -30.0, 10.0, k);
            p.elipsa(-4.0, -33.0, 2.6, 2.0, alfa(0xFFFFFF, 0.75));
        });
    }
}
fn aureola(p: &mut Plotno, z: &Poza, k: u32) {
    p.obroc(-7.0, 0.0, -40.0);
    p.przesun(0.0, (z.czas * 2.0).sin() * 1.6 - 66.0);
    let kolo = elipsa(0.0, 0.0, 29.0, 8.5).unwrap();
    p.obrysuj(&kolo, 12.0, alfa(jasniej(k, 0.4), 0.3));
    p.obrysuj(&kolo, 6.4, pion(-9.0, ciemniej(k, 0.1), 9.0, k));
    p.obrysuj(&elipsa(0.0, -0.8, 29.0, 8.5).unwrap(), 2.0, alfa(0xFFFFFF, 0.8));
}

// ---------- Oczy ----------
/// Mostek i zausznik wspólne dla wszystkich nowych okularów, potem oprawka przy każdym oku.
pub fn na_oczach(p: &mut Plotno, [l, r]: [P; 2], z: &Poza) {
    if z.stroj.jakie[OCZY].0 == 0 {
        return okulary(p, [l, r]);
    }
    let k = z.stroj.rzecz(OCZY).1;
    p.linia(&[(l.0 + 15.0, l.1 - 3.0), ((l.0 + r.0) / 2.0, (l.1 + r.1) / 2.0 - 6.5), (r.0 - 15.0, r.1 - 3.0)], 4.2, k);
    p.linia(&[(l.0 - 16.0, l.1 - 4.0), (l.0 - 31.0, l.1 - 8.0)], 4.2, k);
    for (x, y) in [l, r] {
        p.grupa(|p| {
            p.przesun(x, y);
            ubierz(p, z, OCZY);
        });
    }
}
fn blik(p: &mut Plotno) {
    p.linia(&[(-12.5, 1.0), (-8.0, 8.5)], 2.6, alfa(0xFFFFFF, 0.75));
}
fn serduszko(p: &mut Plotno, _: &Poza, k: u32) {
    let s = plama(&[(0., -11.), (10., -19.), (19.5, -8.), (12., 9.), (0., 20.), (-12., 9.), (-19.5, -8.), (-10., -19.)]);
    p.wypelnij(&s, alfa(k, 0.2));
    p.obrysuj(&s, 4.8, k);
    p.linia(&[(-15.0, -11.0), (-10.5, -15.5)], 2.2, alfa(0xFFFFFF, 0.8));
}
fn gwiazdka(p: &mut Plotno, _: &Poza, k: u32) {
    let s = gwiazda(23.5, 0.62);
    p.wypelnij(&s, alfa(k, 0.16));
    p.obrysuj(&s, 4.8, k);
    p.linia(&[(0.0, -20.0), (-3.5, -14.0)], 2.0, alfa(0xFFFFFF, 0.8));
}
fn sloneczne(p: &mut Plotno, _: &Poza, k: u32) {
    let s = plama(&[(-19., -12.), (0., -14.5), (19., -12.), (19.5, 0.), (13., 12.5), (0., 15.), (-13., 12.5), (-19.5, 0.)]);
    p.wypelnij(&s, Farba::Pion { y0: -14.0, c0: kolor(0x2A2234, 0.97), y1: 16.0, c1: kolor(0x7A5A86, 0.93) });
    p.przytnij(&s, |p| {
        for (x, g) in [(-6.0, 5.0), (3.0, 2.6)] {
            p.linia(&[(x + 6.0, -18.0), (x - 8.0, 18.0)], g, alfa(0xFFFFFF, 0.28));
        }
    });
    p.obrysuj(&s, 4.2, k);
    blik(p);
}

// ---------- Szyja ----------
fn szalik(p: &mut Plotno, z: &Poza, k: u32) {
    let jasny = jasniej(k, 0.62);
    // Końce zostają w tyle za biegiem, a we śnie leżą przed łapkami.
    let fala = |f: f32| rytm(z.czas, 1.7, 9.0, z.ruch.min(1.0), f) * lerp(3.0, 7.0, z.ruch.min(1.0)) * (1.0 - z.sen);
    for (dx, baza, dl, f) in [(-3.0, 20.0, 32.0, 0.0), (3.0, 2.0, 38.0, 1.1)] {
        p.grupa(|p| {
            p.przesun(-14.0 + dx, 47.0);
            p.obroc(lerp(baza + 46.0 * z.ruch.min(1.6), 84.0 + baza * 0.3, z.sen) + fala(f), 0.0, 0.0);
            let koniec = plama(&[(-7., 0.), (0., -3.), (7., 0.), (8.5, dl * 0.5), (8.5, dl), (0., dl + 1.0), (-8.5, dl), (-8., dl * 0.5)]);
            for x in [-6.5, -2.2, 2.2, 6.5] {
                p.linia(&[(x, dl), (x * 1.1, dl + 6.0)], 2.8, ciemniej(k, 0.1));
            }
            p.wypelnij(&koniec, pion(0.0, ciemniej(k, 0.16), dl, k));
            p.przytnij(&koniec, |p| {
                for y in [dl - 14.0, dl - 6.0] {
                    p.linia(&[(-12.0, y), (12.0, y)], 3.6, jasny);
                }
            });
        });
    }
    let zwoj = [(-43., 30.), (-24., 45.), (2., 52.), (28., 46.), (45., 31.)];
    p.linia(&zwoj, 18.0, ciemniej(k, 0.14));
    p.linia(&zwoj.map(|(x, y)| (x, y - 1.5)), 14.5, k);
    for (x, y, kat) in [(-33., 38., -48.), (-8., 50., -18.), (12., 51., 12.), (36., 39., 45.)] {
        p.grupa(|p| {
            p.przesun(x, y - 1.0);
            p.obroc(kat, 0.0, 0.0);
            p.linia(&[(-1., -6.), (1., 6.)], 4.0, jasny);
        });
    }
    p.plama(&[(-24., 42.), (-13., 39.), (-4., 45.), (-6., 56.), (-16., 59.), (-25., 53.)], pion(40.0, jasniej(k, 0.12), 58.0, ciemniej(k, 0.04)));
}
fn muszka(p: &mut Plotno, z: &Poza, k: u32) {
    p.linia(&[(-34., 37.), (-18., 45.), (6., 50.), (26., 46.), (37., 36.)], 6.0, ciemniej(k, 0.2));
    p.przesun(7.0, 53.0);
    p.obroc((z.czas * 1.7).sin() * 2.0 + (z.krok * TAU).sin() * 5.0 * z.ruch, 0.0, 0.0);
    for b in [-1.0, 1.0] {
        let s = plama(&[(0., -3.), (b * 9., -9.), (b * 20., -11.), (b * 22., 0.), (b * 20., 11.), (b * 9., 8.), (0., 4.)]);
        p.wypelnij(&s, pion(-11.0, jasniej(k, 0.2), 11.0, ciemniej(k, 0.08)));
        p.przytnij(&s, |p| {
            for (x, y) in [(9., -3.), (15., 4.), (17., -5.), (9., 5.)] {
                p.elipsa(b * x, y, 1.8, 1.8, 0xFFF6E8);
            }
        });
    }
    p.plama(&[(-5., -5.), (5., -5.), (5.5, 5.5), (-5.5, 5.5)], ciemniej(k, 0.18));
}
fn obroza(p: &mut Plotno, z: &Poza, k: u32) {
    let pasek = [(-42., 32.), (-22., 45.), (4., 50.5), (28., 45.), (44., 32.)];
    p.linia(&pasek, 10.0, ciemniej(k, 0.2));
    p.linia(&pasek.map(|(x, y)| (x, y - 1.0)), 7.0, k);
    // W śnie dzwoneczek leży obok brody, a nie pod ziemią.
    p.obroc((z.czas * 2.3).sin() * 3.0 * (1.0 - z.sen) + (z.krok * TAU + 0.6).sin() * 14.0 * z.ruch + 60.0 * z.sen, 6.0, 50.0);
    dzwoneczek(p, 6.0, 59.5, 8.5);
}

fn medal(p: &mut Plotno, z: &Poza, k: u32) {
    let wstazka = [(-41., 32.), (-22., 44.), (4., 50.), (28., 44.), (44., 32.)];
    p.linia(&wstazka, 9.0, ciemniej(k, 0.2));
    p.linia(&wstazka.map(|(x, y)| (x, y - 0.8)), 6.5, k);
    p.linia(&wstazka.map(|(x, y)| (x, y - 0.8)), 2.0, 0xFFF6E8);
    p.obroc((z.czas * 1.9).sin() * 2.5 * (1.0 - z.sen) + (z.krok * TAU + 0.6).sin() * 11.0 * z.ruch + 82.0 * z.sen, 5.0, 49.0);
    p.linia(&[(5., 50.), (5., 56.)], 7.0, ciemniej(k, 0.2));
    p.elipsa(5.0, 64.0, 11.5, 11.5, 0xC98516);
    p.elipsa(5.0, 63.4, 10.0, 10.0, promien((1.0, 59.0), 16.0, 0xFFE58A, 0xF0A92E));
    p.grupa(|p| {
        p.obroc(-82.0 * z.sen, 5.0, 63.4);
        serce(p, 5.0, 63.8, 5.6, 0xE23D4E);
    });
    p.elipsa(0.8, 58.4, 2.2, 1.5, alfa(0xFFFFFF, 0.85));
}

// ---------- Tułów ----------
/// Materiał od brzegu `x0` w stronę głowy; brzeg jest lekko wygięty jak na brzuszku.
fn material(p: &mut Plotno, x0: f32, k: u32) {
    p.wypelnij(&wielokat(&[(x0, -70.), (x0 - 3.5, -28.), (x0 - 5., 0.), (x0 - 3.5, 28.), (x0, 70.), (120., 70.), (120., -70.)]), pion(-28.0, jasniej(k, 0.12), 30.0, ciemniej(k, 0.12)));
}
fn w_poprzek(p: &mut Plotno, x: f32, g: f32, f: impl Into<Farba>) {
    p.linia(&[(x + 4.0, -60.0), (x - 3.0, -28.0), (x - 5.0, 0.0), (x - 3.0, 28.0), (x + 4.0, 60.0)], g, f);
}
fn sweter(p: &mut Plotno, _: &Poza, k: u32) {
    const KREM: u32 = 0xFFF6E8;
    material(p, -24.0, k);
    for x in [-15.0, 12.0, 40.0] {
        let zygzak: Vec<P> = (0..=20).map(|i| (x + if i % 2 == 0 { 0.0 } else { 5.0 }, -50.0 + i as f32 * 5.0)).collect();
        p.obrysuj(&otwarta(&zygzak), 2.6, KREM);
    }
    for y in [-36.0, -18.0, 0.0, 18.0, 36.0] {
        for (x, i) in [0.0, 28.5].into_iter().flat_map(|x| (0..3).map(move |i| (x, i))) {
            let (s, c) = (i as f32 * PI / 3.0).sin_cos();
            p.linia(&[(x - c * 6.0, y - s * 6.0), (x + c * 6.0, y + s * 6.0)], 2.0, KREM);
        }
    }
    w_poprzek(p, -25.0, 8.0, ciemniej(k, 0.22));
    for i in -7..=7 {
        let y = i as f32 * 6.0;
        p.linia(&[(-32.0, y), (-26.5, y)], 1.6, alfa(jasniej(k, 0.5), 0.5));
    }
}
fn plaszcz(p: &mut Plotno, z: &Poza, k: u32) {
    material(p, -33.0, k);
    w_poprzek(p, -33.0, 5.0, jasniej(k, 0.5));
    p.linia(&[(-22., -20.), (0., -23.), (16., -22.)], 4.2, alfa(0xFFFFFF, 0.5));
    if z.tyl > 0.5 {
        return;
    }
    // Kieszeń z klapką i zatrzaski.
    p.linia(&[(-14., 2.), (-3., 2.), (-3., 14.), (-14., 14.), (-14., 2.)], 2.2, alfa(ciemniej(k, 0.5), 0.6));
    p.linia(&[(-2.5, 1.), (-2.5, 15.)], 5.0, ciemniej(k, 0.14));
    for x in [2.0, 18.0, 34.0] {
        p.elipsa(x + 4.0, 24.0, 3.2, 3.2, 0xFFFDF6);
    }
}
fn pszczolka(p: &mut Plotno, _: &Poza, k: u32) {
    material(p, -90.0, k);
    for x in [-36.0, -15.0, 6.0, 27.0, 48.0] {
        w_poprzek(p, x, 9.5, 0x4A3440);
    }
    p.linia(&[(-30., -21.), (-6., -24.), (20., -23.)], 4.0, alfa(0xFFFFFF, 0.35));
}

// ---------- Plecy ----------
/// Punkt w pozie: stoi, siedzi, śpi, słupek.
fn w_pozie(z: &Poza, [stoi, siedzi, spi, slupek]: [P; 4]) -> P {
    lerp_p(lerp_p(lerp_p(stoi, siedzi, z.siad), spi, z.sen), slupek, z.slupek)
}
/// Układ grzbietu: x wzdłuż pleców w stronę głowy, y w dół do brzuszka.
fn na_grzbiecie(p: &mut Plotno, z: &Poza) {
    let s = w_pozie(z, [(67., 149.), (72., 164.), (65., 170.), (82., 154.)]);
    p.przesun(s.0, s.1);
    p.obroc(w_pozie(z, [(-24., 0.), (-52., 0.), (-14., 0.), (-74., 0.)]).0, 0.0, 0.0);
}
fn plecaczek(p: &mut Plotno, z: &Poza, k: u32) {
    na_grzbiecie(p, z);
    // W biegu podskakuje chwilę po zwierzaku.
    p.przesun(0.0, ((z.krok - 0.14) * TAU).sin().abs() * -3.0 * z.ruch.min(1.0));
    p.linia(&[(11., -22.), (21., -8.), (22., 8.), (14., 24.)], 6.0, ciemniej(k, 0.36));
    let s = plama(&[(-17., 2.), (-19., -16.), (-14., -33.), (0., -37.), (13., -33.), (17., -16.), (15., 2.), (0., 5.)]);
    p.wypelnij(&s, pion(-37.0, jasniej(k, 0.16), 5.0, ciemniej(k, 0.14)));
    p.linia(&[(-4., -37.), (0., -41.5), (4., -37.)], 3.4, ciemniej(k, 0.36));
    p.plama(&[(-12., 0.), (-12.5, -13.), (0., -15.), (11., -13.), (10.5, 0.), (0., 2.)], jasniej(k, 0.3));
    p.linia(&[(-16.5, -20.), (-8., -15.5), (0., -14.5), (8., -15.5), (15.5, -20.)], 3.0, ciemniej(k, 0.3));
    serce(p, -0.5, -5.5, 4.4, 0xFFF6E8);
    p.elipsa(0.0, -17.0, 3.0, 3.6, 0xFFC93C);
}
fn skrzydelka(p: &mut Plotno, z: &Poza, k: u32) {
    na_grzbiecie(p, z);
    let trzepot = rytm(z.czas, 2.6, 15.0, z.radosc.max(z.ruch * 0.6).min(1.0), 0.0) * lerp(7.0, 13.0, z.radosc) * (1.0 - 0.7 * z.sen);
    for (dalsze, x) in [(true, 9.0), (false, 0.0)] {
        for (kat, dl, sz) in [(-58.0, 50.0, 15.0), (-100.0, 34.0, 12.0)] {
            p.grupa(|p| {
                p.przesun(x, -4.0);
                p.obroc(kat - 34.0 + trzepot * if dalsze { -0.8 } else { 1.0 } + if dalsze { 30.0 } else { 0.0 } - 18.0 * z.sen, 0.0, 0.0);
                let s = plama(&[(0., 0.), (dl * 0.35, -sz * 0.8), (dl * 0.8, -sz), (dl, -sz * 0.1), (dl * 0.8, sz * 0.8), (dl * 0.35, sz * 0.55)]);
                let kol = if dalsze { ciemniej(k, 0.12) } else { k };
                p.wypelnij(&s, Farba::Promien { s: (dl * 0.4, -sz * 0.2), r: dl * 0.7, c0: kolor(jasniej(kol, 0.7), 0.95), c1: kolor(kol, 0.95) });
                p.obrysuj(&s, 2.2, miks(kol, 0x6E86C9, 0.35));
                for q in [(dl * 0.78, -sz * 0.45), (dl * 0.72, sz * 0.35)] {
                    p.linia(&[(3., 0.), (dl * 0.4, q.1 * 0.7), q], 1.5, alfa(miks(kol, 0x6E86C9, 0.6), 0.6));
                }
            });
        }
    }
}
fn peleryna(p: &mut Plotno, z: &Poza, k: u32) {
    pelerynka(p, z, k, false);
}
fn gwiezdna(p: &mut Plotno, z: &Poza, k: u32) {
    pelerynka(p, z, k, true);
}
fn pelerynka(p: &mut Plotno, z: &Poza, k: u32, drobne: bool) {
    let fala = |i: f32| (rytm(z.czas, 1.8, 10.0, z.ruch.min(1.0), -i) * lerp(2.0, 4.5, z.ruch.min(1.0))) * (1.0 - z.sen);
    let bieg = z.ruch.min(1.6) * (1.0 - z.siad.max(z.sen).max(z.slupek));
    // Brzeg od karku po grzbiecie do luźnego końca i z powrotem bokiem; ostatni kształt to bieg.
    let ksztalty = [
        ([(134., 142.), (128., 138.), (138., 170.), (126., 128.)], (134., 140.)),
        ([(100., 136.), (98., 141.), (108., 159.), (97., 126.)], (104., 129.)),
        ([(74., 144.), (78., 156.), (78., 157.), (80., 150.)], (76., 122.)),
        ([(54., 160.), (62., 180.), (50., 170.), (68., 180.)], (46., 125.)),
        ([(38., 182.), (46., 205.), (28., 194.), (52., 206.)], (14., 118.)),
        ([(52., 196.), (64., 211.), (40., 210.), (70., 211.)], (18., 160.)),
        ([(78., 186.), (88., 203.), (74., 205.), (88., 200.)], (52., 170.)),
        ([(104., 176.), (106., 182.), (106., 196.), (100., 176.)], (86., 168.)),
        ([(130., 162.), (124., 160.), (132., 184.), (120., 148.)], (130., 158.)),
    ];
    // Fala rośnie od karku do luźnego końca.
    let luz = [0.0, 0.2, 0.5, 0.8, 1.0, 1.0, 0.8, 0.4, 0.0];
    let brzeg: [P; 9] = std::array::from_fn(|i| {
        let (x, y) = lerp_p(w_pozie(z, ksztalty[i].0), ksztalty[i].1, (bieg * 0.8).min(1.0));
        let odleglosc = if i < 5 { i } else { 9 - i } as f32;
        (x + luz[i] * fala(odleglosc + 2.0) * 0.5, y + luz[i] * fala(odleglosc) * lerp(0.4, 1.6, bieg.min(1.0)))
    });
    let s = plama(&brzeg);
    p.wypelnij(&s, pion(136.0, jasniej(k, 0.1), 212.0, ciemniej(k, 0.12)));
    p.przytnij(&s, |p| {
        for t in [0.3, 0.55, 0.8] {
            let (a, b) = (lerp_p(brzeg[1], brzeg[8], t), lerp_p(brzeg[4], brzeg[5], t));
            p.linia(&[a, lerp_p(lerp_p(brzeg[2], brzeg[7], t), b, 0.3), b], 3.0, alfa(ciemniej(k, 0.6), 0.28));
        }
        p.linia(&[brzeg[3], brzeg[4], brzeg[5], brzeg[6]], 6.0, alfa(jasniej(k, 0.55), 0.8));
    });
    // Gwiazda bohatera na środku.
    let g = lerp_p(lerp_p(brzeg[2], brzeg[7], 0.42), brzeg[4], 0.18);
    if drobne {
        p.przytnij(&s, |p| p.grupa(|p| {
            p.przesun(g.0, g.1);
            gwiazdki(p, z, 1.0);
        }));
    }
    p.przesun(g.0, g.1);
    p.obroc(-14.0, 0.0, 0.0);
    p.wypelnij(&gwiazda(11.0, 0.48), 0xFFD24D);
}
/// Drobne gwiazdki wokół dużej; po kolei mrugają.
fn gwiazdki(p: &mut Plotno, z: &Poza, skala: f32) {
    for (i, (x, y, r)) in [(-17.0, -9.0, 3.6), (15.0, -14.0, 4.2), (17.0, 9.0, 3.2), (-12.0, 15.0, 4.0), (3.0, 20.0, 2.8), (-3.0, -20.0, 3.0)].into_iter().enumerate() {
        p.grupa(|p| {
            p.przesun(x * skala, y * skala);
            p.obroc(i as f32 * 25.0, 0.0, 0.0);
            p.wypelnij(&gwiazda(r * skala, 0.45), alfa(0xFFF1B8, 0.7 + 0.3 * (z.czas * 2.2 + i as f32 * 1.7).sin()));
        });
    }
}

#[cfg(test)]
mod testy {
    use super::*;

    #[test]
    fn nagrody_co_dwa_poziomy() {
        let od: Vec<_> = (1..=10).filter(|n| nagroda(*n).is_some()).collect();
        assert_eq!(od, [2, 4, 6, 8, 10]);
        assert!(nagroda(0).is_none());
        let ma = |poziom| (0..400).any(|_| { let s = Stroj::losowy(poziom); (0..8).any(|m| s.ma(m).is_some_and(|(r, _)| MIEJSCA[m].1[r].od > 0)) });
        assert!(!ma(1) && ma(2));
    }
    #[test]
    fn stary_zapis_i_wybor() {
        let stary: Stroj = serde_json::from_str(r#"{"czapka":true,"okulary":false,"kurtka":true,"spodenki":false,"rekawiczki":false,"buty":true}"#).unwrap();
        assert_eq!(stary, Stroj { czapka: true, kurtka: true, buty: true, ..Default::default() });
        assert_eq!(stary.ma(GLOWA), Some((0, 0)));
        let mut s = stary;
        s.przelacz(GLOWA, 5);
        assert_eq!(s.ma(GLOWA), Some((5, 0)));
        assert_eq!(serde_json::from_str::<Stroj>(&serde_json::to_string(&s).unwrap()).unwrap(), s);
        s.przelacz(GLOWA, 5);
        assert_eq!(s.ma(GLOWA), None);
        // Plik z nowszej wersji: nieznane numery nie mogą wywrócić rysowania.
        let obcy = Stroj { jakie: [(200, 200); 8], ..Stroj::NAJWIEKSZY };
        let k = crate::gatunki::WSZYSTKIE[0].postac;
        obraz(0.3, |p| rysuj(p, k, &Poza { stroj: obcy, ..Default::default() }));
    }
}

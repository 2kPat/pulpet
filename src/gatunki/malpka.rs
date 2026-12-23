use super::panda::gladko;
use crate::{plotno::*, szkielet::*, tyl::Je};
use std::f32::consts::TAU;

#[derive(PartialEq)]
enum Ogon {
    Zakrecony,
    /// Makak ma tylko krótki kikutek.
    Krotki,
    /// Szympans to małpa bez ogona.
    Brak,
}

pub struct Zwierzak {
    futro: u32,
    lapki: u32,
    brzuch: u32,
    twarz: u32,
    /// Ciemna czapeczka na czubku głowy.
    czapeczka: Option<u32>,
    /// Pyszczek w innym kolorze niż twarz.
    pysk: Option<u32>,
    ucho: u32,
    wielkosc_uszu: f32,
    ogon: Ogon,
    kolor_ogona: u32,
    koniec_ogona: u32,
    /// Puszyste futro po bokach głowy.
    baki: Option<u32>,
    wasy: bool,
}

const KAPUCYNKA: Zwierzak = Zwierzak {
    futro: 0xA8714E,
    lapki: 0x8A5A40,
    brzuch: 0xFFE9CF,
    twarz: 0xFFE9CF,
    czapeczka: Some(0x6B4434),
    pysk: None,
    ucho: 0xF6C3A0,
    wielkosc_uszu: 1.0,
    ogon: Ogon::Zakrecony,
    kolor_ogona: 0x9A6546,
    koniec_ogona: 0x6B4434,
    baki: None,
    wasy: false,
};

const MAKAK: Zwierzak = Zwierzak {
    futro: 0xC4B8AA,
    lapki: 0xA3968A,
    brzuch: 0xE8DFD3,
    twarz: 0xF7A99D,
    czapeczka: None,
    ucho: 0xF0A79B,
    wielkosc_uszu: 0.8,
    ogon: Ogon::Krotki,
    kolor_ogona: 0xB3A698,
    baki: Some(0xD6CBBE),
    ..KAPUCYNKA
};
const SZYMPANSIK: Zwierzak = Zwierzak {
    futro: 0x4C424A,
    lapki: 0x3D343C,
    brzuch: 0x74656C,
    twarz: 0xF5CFAB,
    czapeczka: None,
    ucho: 0xF0BE9A,
    wielkosc_uszu: 1.16,
    ogon: Ogon::Brak,
    ..KAPUCYNKA
};
const SAJMIRI: Zwierzak = Zwierzak {
    futro: 0xC2B27C,
    lapki: 0xF3B64C,
    brzuch: 0xFFF5DF,
    twarz: 0xFFFCF4,
    czapeczka: Some(0x6B6252),
    pysk: Some(0x8A737C),
    ucho: 0xFFE2C6,
    wielkosc_uszu: 0.88,
    kolor_ogona: 0xB3A46F,
    koniec_ogona: 0x40373C,
    ..KAPUCYNKA
};
const TAMARYNA: Zwierzak = Zwierzak {
    futro: 0x918789,
    lapki: 0x5D5157,
    brzuch: 0xD0A283,
    twarz: 0xCFC4C0,
    czapeczka: Some(0x5D5157),
    pysk: Some(0x8A7A80),
    ucho: 0xB9A19B,
    wielkosc_uszu: 0.8,
    kolor_ogona: 0xCB7442,
    koniec_ogona: 0x9A4F2E,
    wasy: true,
    ..KAPUCYNKA
};

/// Jak mocno drapie się po głowie w odruchu, 0..1.
fn drapie(k: f32) -> f32 {
    gladko(k, 0.16, 0.22) - gladko(k, 0.52, 0.58)
}

impl Postac for Zwierzak {
    fn futro(&self) -> u32 {
        self.futro
    }
    fn lapki(&self) -> u32 {
        self.lapki
    }
    fn ogon(&self, p: &mut Plotno, z: &Poza) {
        match self.ogon {
            Ogon::Brak => return,
            Ogon::Krotki => {
                let m = rytm(z.czas, 2.5, 12.0, z.radosc, 0.0) * 2.0 * (1.0 - z.sen);
                p.plama(&[(6., 12.), (-10., 10.), (-19., 0. + m), (-17., -12. + m), (-6., -11.), (8., -6.)], pion(-12.0, jasniej(self.kolor_ogona, 0.15), 12.0, self.kolor_ogona));
                return;
            }
            Ogon::Zakrecony => {}
        }
        // Stoi: znak zapytania ze spiralką; śpi albo smutna: leży zwinięty za plecami.
        let stoi: [P; 9] = [(8., 6.), (-14., 6.), (-35., -7.), (-45., -31.), (-39., -57.), (-20., -65.), (-7., -52.), (-15., -39.), (-26., -45.)];
        let spi: [P; 9] = [(10., 14.), (-8., 17.), (-24., 14.), (-35., 2.), (-33., -15.), (-19., -22.), (-8., -13.), (-13., -3.), (-22., -7.)];
        let mut o = miedzy(&stoi, &spi, z.sen.max(z.smutek * 0.8));
        for (i, q) in o.iter_mut().enumerate() {
            let i = (i as f32).min(5.0);
            q.0 += i * (1.0 - 0.85 * z.sen) * ((z.czas * 1.9 - i * 0.4).sin() * 0.7 + (z.czas * 8.0 - i * 0.5).sin() * 0.7 * z.radosc.max(z.zlosc) + (z.krok * TAU - i * 0.5).sin() * 0.8 * z.ruch);
        }
        p.linia(&o, 11.0, pion(-50.0, self.kolor_ogona, 10.0, ciemniej(self.kolor_ogona, 0.12)));
        p.linia(&o[6..], 11.0, self.koniec_ogona);
    }
    fn wzor_tulowia(&self, p: &mut Plotno, z: &Poza) {
        p.elipsa(lerp(134.0, 122.0, z.sen), lerp(184.0, 212.0, z.sen), 31.0, lerp(35.0, 20.0, z.sen), self.brzuch);
    }
    fn uszy_tyl(&self, p: &mut Plotno, z: &Poza) {
        let maj = (z.czas * 2.0).sin() * 1.5 + (z.krok * TAU * 2.0).cos() * 4.0 * z.ruch + (z.czas * 13.0).sin() * 4.0 * z.radosc + 16.0 * z.smutek - 12.0 * z.zlosc;
        let uszy = [(-50.0, -1.0), (53.0, 1.0)];
        for (x, s) in uszy {
            p.grupa(|p| {
                p.przesun(x, -2.0);
                p.skaluj(s * self.wielkosc_uszu, self.wielkosc_uszu, 0.0, 0.0);
                p.obroc(maj, -6.0, 6.0);
                p.elipsa(4.0, 0.0, 18.0, 19.5, pion(-18.0, self.futro, 20.0, ciemniej(self.futro, 0.14)));
                if z.tyl < 0.5 {
                    p.elipsa(5.0, 1.0, 11.5, 13.0, self.ucho);
                    p.elipsa(2.0, 2.0, 7.5, 9.0, alfa(ciemniej(self.ucho, 0.5), 0.35));
                }
            });
        }
        if let Some(k) = self.baki {
            for (_, s) in uszy {
                let bok = [(24., -40.), (45., -39.), (50., -28.), (62., -20.), (60., -8.), (69., 4.), (62., 14.), (66., 27.), (54., 31.), (50., 44.), (24., 44.)];
                p.plama(&bok.map(|(x, y): P| (1.0 + s * (x + (maj * 0.25 + y * 0.1).sin()), y)), k);
            }
        }
    }
    fn wzor_glowy(&self, p: &mut Plotno, _z: &Poza) {
        if let Some(k) = self.czapeczka {
            p.plama(&[(8., -14.), (-8., -28.), (-34., -24.), (-60., -10.), (-60., -60.), (70., -60.), (70., -10.), (48., -24.), (24., -28.)], k);
        }
        // Twarz w kształcie serca: dwa kółka wokół oczu i szeroki pyszczek.
        p.plama(&[(8., -13.), (22., -18.), (42., -12.), (50., 6.), (45., 24.), (36., 46.), (8., 52.), (-20., 46.), (-29., 24.), (-34., 6.), (-26., -12.), (-6., -18.)], self.twarz);
        if let Some(k) = self.pysk {
            p.elipsa(8.0, 28.0, 21.0, 16.0, k);
        }
    }
    fn pyszczek(&self, p: &mut Plotno, z: &Poza) {
        if self.wasy {
            let w = (z.czas * 1.7).sin() * 1.5 + (z.krok * TAU * 2.0).sin() * 3.0 * z.ruch;
            for s in [-1.0, 1.0] {
                // Śpiąc, kładzie wąsy na boki, bo głowa leży na ziemi.
                let was = miedzy(
                    &[(1., 20.), (18., 21.), (36., 34.), (45. + w, 52.), (56. + w, 63.), (40. + w, 60.), (29., 45.), (15., 32.), (1., 27.)],
                    &[(1., 20.), (18., 20.), (36., 27.), (50., 35.), (62., 37.), (50., 43.), (32., 38.), (15., 30.), (1., 27.)],
                    z.sen,
                );
                p.plama(&was.map(|(x, y)| (8.0 + s * x, y)), pion(28.0, 0xFFFFFF, 64.0, 0xDDD6DF));
            }
        }
        usmiech(p, 8.0, 22.0, z);
        for x in [4.2, 11.8] {
            p.linia(&[(x, 17.5), (x + (x - 8.0) * 0.25, 19.0)], 3.4, CIEMNY);
        }
    }

    fn sztuczka(&self) -> (&'static str, f32) {
        ("Skórka od banana", 4.0)
    }
    fn calosc(&self, p: &mut Plotno, z: &Poza) -> bool {
        let t = z.trik;
        if t <= 0.0 {
            return false;
        }
        const SKORKA: P = (184.0, 209.0);
        let mniej = gladko(t, 0.0, 0.08) - gladko(t, 0.93, 1.0);
        let s = 1.0 - 0.24 * mniej;
        // Banan spada do buzi, skórka ląduje na ziemi, małpka się na niej wykłada i dostaje nią w głowę.
        let lot = |a: f32, b: f32| ((t - a) / (b - a)).clamp(0.0, 1.0);
        let (spada, rzut, salto) = (lot(0.03, 0.14), lot(0.31, 0.39), lot(0.52, 0.74));
        let je = gladko(t, 0.14, 0.16) - gladko(t, 0.27, 0.3);
        let bieg = gladko(t, 0.4, 0.44) - gladko(t, 0.5, 0.52);
        let siad = gladko(t, 0.66, 0.74);
        let dx = lerp(-24.0 * gladko(t, 0.0, 0.08), 24.0, gladko(t, 0.4, 0.54)) * (1.0 - gladko(t, 0.88, 1.0));
        let bum = 1.0 - ((t - 0.76).abs() / 0.03).min(1.0);
        let z0 = Poza {
            trik: 0.0,
            ruch: 1.4 * bieg,
            krok: (t * 22.0).fract(),
            siad: lerp(lerp(z.siad, 0.0, mniej), 1.0, siad * mniej),
            sen: z.sen * (1.0 - mniej),
            pysk: z.pysk.max(gladko(t, 0.05, 0.1) - gladko(t, 0.13, 0.15)).max(je * (0.5 + 0.5 * (t * 160.0).sin())).max((salto * TAU / 2.0).sin()),
            radosc: z.radosc.max(gladko(t, 0.16, 0.17) - gladko(t, 0.48, 0.5)).max(gladko(t, 0.86, 0.87) * (1.0 - gladko(t, 0.96, 1.0))),
            wisi: (salto * TAU / 2.0).sin(),
            patrz: lerp_p(z.patrz, (0.5, -gladko(t, 0.0, 0.05) * (1.0 - gladko(t, 0.12, 0.16))), mniej),
            ..*z
        };
        let u = Uklad { dx, lot: 96.0 * salto * (1.0 - salto) * 4.0 * 0.5, obrot: -360.0 * gladko(salto, 0.0, 1.0), sx: s * (1.0 + 0.1 * bum), sy: s * (1.0 - 0.16 * bum) };
        let glowa = |dy: f32| {
            let g = srodek_glowy(self, &z0);
            u.punkt((g.0 + 4.0, g.1 + dy))
        };
        let pysk = u.punkt(miejsce_pyska(self, &z0));
        // Skórka: z buzi na ziemię, spod nóg w górę i na głowę.
        let lezy = lerp_p(pysk, SKORKA, rzut);
        let mut skorka_w = (lezy.0, lezy.1 - 150.0 * rzut * (1.0 - rzut));
        let (w_gore, kat) = (lot(0.53, 0.84), lot(0.53, 0.84) * 720.0 + rzut * 360.0);
        if w_gore > 0.0 {
            let cel = lerp_p(SKORKA, glowa(-46.0), w_gore);
            skorka_w = (cel.0, cel.1 - 4.0 * 78.0 * w_gore * (1.0 - w_gore));
        }
        let widac = gladko(t, 0.3, 0.32) * (1.0 - gladko(t, 0.93, 0.98)) * 0.9;
        if w_gore < 0.9 && rzut > 0.0 {
            skorka(p, skorka_w, widac, kat);
        }
        p.grupa(|p| {
            u.zastosuj(p);
            rysuj(p, self, &z0);
        });
        if w_gore >= 0.9 || (rzut <= 0.0 && widac > 0.0) {
            skorka(p, skorka_w, widac, kat);
        }
        if t < 0.3 {
            let zjedzony = 1.0 - gladko(t, 0.16, 0.28);
            banan(p, (pysk.0 + 6.0, lerp(32.0, pysk.1 + 4.0, spada * spada)), 0.95 * zjedzony * gladko(t, 0.01, 0.06), -30.0 + 200.0 * (1.0 - spada));
        }
        // Gwiazdki po lądowaniu.
        let g = gladko(t, 0.75, 0.78) - gladko(t, 0.84, 0.88);
        for i in 0..3 {
            let k = t * 40.0 + i as f32 * TAU / 3.0;
            let c = glowa(-58.0);
            gwiazdka(p, (c.0 + k.cos() * 36.0, c.1 + k.sin() * 8.0), 6.5 * g);
        }
        true
    }

    fn odruch(&self) -> (&'static str, f32) {
        ("Drapie się po głowie", 3.2)
    }
    fn ruch_odruchu(&self, k: f32, z: &mut Poza) -> Uklad {
        // Podrywa się z łapkami w górze, drapie się zdziwiona po głowie i boku, a potem skacze: „u-u-a-a!”.
        let hop = ((k - 0.03) / 0.12).clamp(0.0, 1.0);
        let drapie = drapie(k);
        let skacze = gladko(k, 0.58, 0.62) - gladko(k, 0.9, 0.96);
        let faza = (k - 0.6) / 0.1 * TAU / 2.0;
        let w_gorze = 1.0 - gladko(k, 0.14, 0.2);
        z.slupek = 1.0 - gladko(k, 0.95, 1.0);
        z.lapki = (
            w_gorze + 0.7 * drapie + skacze * (0.45 + 0.3 * faza.sin()),
            w_gorze + drapie * (0.15 + 0.2 * (k * TAU * 11.0).sin()) + skacze * (0.45 - 0.3 * faza.sin()),
        );
        z.pysk = 0.5 * w_gorze + skacze * faza.sin().abs();
        z.patrz = (0.5 * drapie, -0.8 * drapie);
        z.radosc = gladko(k, 0.57, 0.6);
        Uklad { lot: 88.0 * hop * (1.0 - hop) + 15.0 * faza.sin().abs() * skacze, obrot: 4.0 * drapie + 5.0 * faza.sin() * skacze, ..Default::default() }
    }
    fn uklad_glowy(&self, z: &Poza) -> Uklad {
        // Przechyla głowę do drapiącej łapki.
        let drapie = drapie(z.odruch);
        Uklad { dx: 5.0 * drapie, obrot: -11.0 * drapie, ..Default::default() }
    }
    fn efekty(&self, p: &mut Plotno, z: &Poza) {
        let drapie = drapie(z.odruch);
        if drapie > 0.03 {
            // Szkielet chowa łapkę za głową, więc przedramię od łokcia w górę jest dorysowane na wierzchu.
            let lokiec = lerp_p((116.0, 170.0), (47.0, 100.0), z.lapki.0);
            let skrob = (z.odruch * TAU * 13.0).sin();
            let dlon = lerp_p(lokiec, (71.0 + 4.0 * skrob, 60.0 - 5.0 * skrob), drapie);
            p.linia(&[lokiec, dlon].map(|(x, y)| (x + 3.0, y)), 21.0, alfa(ciemniej(self.futro, 0.75), 0.35 * drapie));
            if z.stroj.rekawiczki {
                // Rękawiczka ze szkieletu została na łokciu: znika pod rękawem.
                p.linia(&[lerp_p(lokiec, (100.0, 150.0), 0.35), lokiec], 34.0, z.stroj.rekaw().unwrap_or(self.lapki()));
            }
            lapka(p, self, (lokiec, dlon), false, z.stroj.rekaw(), z.stroj.rekawiczki.then_some(But::Rekawiczka));
        }
    }

    fn je_popcorn(&self) -> Je {
        Je::Lapka
    }
    fn tyl_tulowia(&self, p: &mut Plotno, _z: &Poza) {
        // Ciemniejszy grzbiet i barki, jak rozlana peleryna.
        let k = self.czapeczka.unwrap_or(ciemniej(self.futro, 0.3));
        p.plama(&[(70., 112.), (150., 112.), (148., 138.), (127., 150.), (118., 178.), (110., 204.), (102., 178.), (93., 150.), (72., 138.)], alfa(k, 0.4));
    }
    fn tyl_glowy(&self, p: &mut Plotno, _z: &Poza) {
        if let Some(k) = self.czapeczka {
            p.plama(&[(-60., -56.), (60., -56.), (58., -12.), (34., -2.), (16., 18.), (0., 34.), (-16., 18.), (-34., -2.), (-58., -12.)], k);
        }
    }
    /// Bębni łapkami w brzuszek i kołysze się ciężko na boki, potem skacze z rękami w górze: „u-u-a-a!”.
    fn ruch_tanca(&self, b: f32, z: &mut Poza) -> Option<Uklad> {
        let (bum, bok, t) = (bum(b), na_boki(b), b.rem_euclid(8.0));
        let skacze = gladko(t, 3.6, 4.0) - gladko(t, 7.6, 8.0);
        // Jedna łapka trafia w brzuszek w uderzenie, druga pomiędzy.
        let beben = |f: f32| 0.17 - 0.17 * (f * TAU).cos();
        z.slupek = 1.0;
        z.lapki = (lerp(beben(b), 0.8 + 0.2 * bok, skacze), lerp(beben(b + 0.5), 0.8 - 0.2 * bok, skacze));
        (z.radosc, z.pysk) = (1.0, lerp(0.25, 0.8, skacze) * bum);
        z.glowa = (3.0 * bok, 4.0 * bum, 7.0 * bok);
        z.merda = 14.0 * bok;
        Some(Uklad { dx: 6.0 * bok, lot: 17.0 * (b * TAU / 2.0).sin().abs() * skacze, obrot: lerp(5.0, 7.0, skacze) * bok, sy: 1.0 - 0.05 * bum, ..Default::default() })
    }

    fn domek(&self) -> &'static str {
        "domek na drzewie"
    }
    fn w_domku(&self) -> P {
        (-10.0, -34.0)
    }
    fn domek_tyl(&self, p: &mut Plotno, _czas: f32) {
        p.wypelnij(&wielokat(&[(42., 62.), (178., 62.), (178., 182.), (42., 182.)]), pion(62.0, 0x71493A, 182.0, 0xA87650));
        for x in [66., 88., 110., 132., 154.] {
            p.linia(&[(x, 62.0), (x, 180.0)], 2.2, alfa(0x4E3029, 0.35));
        }
    }
    fn domek_przod(&self, p: &mut Plotno, czas: f32) {
        const KORA: u32 = 0x9A6A48;
        const DESKA: u32 = 0xC98F58;
        // Pień pod domkiem i drabinka ze sznura.
        let pien = plama(&[(84., 184.), (86., 200.), (74., 216.), (110., 219.), (146., 216.), (134., 200.), (136., 184.)]);
        p.wypelnij(&pien, pion(184.0, ciemniej(KORA, 0.25), 216.0, KORA));
        for l in [[(100., 190.), (98., 212.)], [(120., 192.), (124., 211.)]] {
            p.linia(&l, 2.6, alfa(ciemniej(KORA, 0.6), 0.5));
        }
        for x in [44.0, 66.0] {
            p.linia(&[(x, 182.0), (x, 215.0)], 3.0, 0xE8CF9A);
        }
        for y in [193.0, 204.0, 214.0] {
            p.linia(&[(42.0, y), (68.0, y)], 5.0, DESKA);
        }
        // Ściany z desek po bokach wejścia.
        let sciana = wielokat(&[(32., 66.), (110., 36.), (188., 66.), (188., 184.), (32., 184.)]);
        let wejscie = plama(&[(54., 182.), (52., 124.), (68., 84.), (110., 68.), (152., 84.), (168., 124.), (166., 182.), (110., 190.)]);
        p.z_otworem(&sciana, &wejscie, pion(60.0, jasniej(DESKA, 0.08), 184.0, ciemniej(DESKA, 0.1)));
        for (y, a, b) in [(82., 32., 66.), (104., 32., 54.), (126., 32., 50.), (148., 32., 50.), (82., 154., 188.), (104., 166., 188.), (126., 170., 188.), (148., 170., 188.)] {
            p.linia(&[(a, y), (b, y)], 2.4, alfa(ciemniej(DESKA, 0.55), 0.4));
        }
        p.linia(&[(54., 180.), (52., 124.), (68., 84.), (110., 68.), (152., 84.), (168., 124.), (166., 180.)], 6.0, jasniej(DESKA, 0.4));
        p.linia(&[(26., 182.), (194., 182.)], 13.0, KORA);
        p.linia(&[(26., 179.), (194., 179.)], 3.5, alfa(jasniej(KORA, 0.5), 0.6));
        // Dach z liści palmy.
        let w = (czas * 1.3).sin() * 2.0;
        for (i, k) in [122.0, 106.0, 90.0, 72.0, 44.0, 14.0].into_iter().enumerate() {
            let (dl, kolor) = [(88., 0x4F9350), (92., 0x5FA656), (90., 0x72B85F), (72., 0x7FC268), (46., 0x8CCC70), (36., 0x9AD67A)][i];
            for s in [-1.0, 1.0] {
                p.grupa(|p| {
                    p.przesun(110.0, 46.0);
                    p.obroc(s * (k + w), 0.0, 0.0);
                    p.plama(&[(0., 8.), (-13., -dl * 0.35), (-9., -dl * 0.75), (0., -dl), (9., -dl * 0.75), (13., -dl * 0.35)], kolor);
                    p.linia(&[(0., 0.), (0., -dl * 0.85)], 2.2, alfa(0xE4F6C4, 0.5));
                });
            }
        }
        for (dx, k) in [(-8., 24.), (0., 0.), (8., -24.)] {
            banan(p, (178.0 + dx, 98.0 + w * 0.4), 0.62, 62.0 + k + w);
        }
    }
}

/// Banan wygięty w łódkę; `s` = skala, długość około 44.
fn banan(p: &mut Plotno, (x, y): P, s: f32, kat: f32) {
    if s < 0.05 {
        return;
    }
    p.grupa(|p| {
        p.przesun(x, y);
        p.obroc(kat, 0.0, 0.0);
        p.skaluj(s, s, 0.0, 0.0);
        p.plama(&[(-21., -9.), (-14., 4.), (0., 10.), (14., 4.), (21., -9.), (12., -4.), (0., -1.), (-12., -4.)], pion(-8.0, 0xFFE36E, 10.0, 0xF4BE35));
        p.linia(&[(-14., -1.), (0., 5.), (14., -1.)], 1.8, alfa(0xC98A24, 0.5));
        p.linia(&[(20., -8.), (22., -13.)], 4.5, 0x7A5A34);
        p.elipsa(-21.0, -9.0, 2.6, 2.6, 0x7A5A34);
    });
}

/// Pusta skórka: trzy płatki i ogonek.
fn skorka(p: &mut Plotno, (x, y): P, s: f32, kat: f32) {
    if s < 0.05 {
        return;
    }
    p.grupa(|p| {
        p.przesun(x, y - 8.0 * s);
        p.obroc(kat, 0.0, 0.0);
        p.skaluj(s, s, 0.0, 0.0);
        for (l, k) in [([(0., -8.), (12., -2.), (24., 9.)], 0xF1B932), ([(0., -8.), (-12., -2.), (-24., 9.)], 0xF7C93F), ([(0., -8.), (2., 1.), (0., 10.)], 0xFFDD5E)] {
            p.linia(&l, 9.0, k);
        }
        p.linia(&[(0., -8.), (1., -17.)], 6.0, 0xFFDD5E);
        p.linia(&[(1., -18.), (1., -20.)], 5.0, 0x7A5A34);
    });
}

fn gwiazdka(p: &mut Plotno, (x, y): P, r: f32) {
    if r < 0.5 {
        return;
    }
    let o: [P; 10] = std::array::from_fn(|i| {
        let (s, c) = (i as f32 / 10.0 * TAU).sin_cos();
        let r = if i % 2 == 0 { r } else { r * 0.5 };
        (x + s * r, y - c * r)
    });
    p.plama(&o, 0xFFD24D);
}

/// Odmiany do wyboru w oknie; pierwsza jest domyślna.
pub const ODMIANY: &[super::Odmiana] = &[("Kapucynka", &KAPUCYNKA), ("Makak japoński", &MAKAK), ("Szympansik", &SZYMPANSIK), ("Sajmiri", &SAJMIRI), ("Tamaryna cesarska", &TAMARYNA)];

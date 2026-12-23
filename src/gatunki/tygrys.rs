use crate::{plotno::*, szkielet::*, tyl::Je};
use std::f32::consts::{PI, TAU};

const KAMIEN: u32 = 0xB9AE9E;
const LISCIE: [u32; 3] = [0x4F9A57, 0x6CB765, 0x3F8450];

pub(super) fn gladko(a: f32, b: f32, t: f32) -> f32 {
    let x = ((t - a) / (b - a)).clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

/// Umaszczenie: jeden rysunek, różne kolory.
pub struct Zwierzak {
    futro: u32,
    lapki: u32,
    /// Policzki, brzuszek i plamki nad oczami.
    biel: u32,
    pasy: u32,
    nos: u32,
    /// Puszystość bokobrodów i grubość ogona.
    puch: f32,
    /// Tęczówki; bez nich zostają ciemne oczy ze szkieletu.
    oczy: Option<u32>,
}

const BENGALSKI: Zwierzak = Zwierzak {
    futro: 0xF79A45,
    lapki: 0xFBB067,
    biel: 0xFFF8EE,
    pasy: 0x4A3036,
    nos: 0xE9808A,
    puch: 1.0,
    oczy: None,
};
const SYBERYJSKI: Zwierzak =
    Zwierzak { futro: 0xF8B26C, lapki: 0xFFF1DF, biel: 0xFFFDF8, pasy: 0x5F4240, puch: 1.22, ..BENGALSKI };
const BIALY: Zwierzak = Zwierzak {
    futro: 0xFAF3EC,
    lapki: 0xFFFBF6,
    biel: 0xFFFFFF,
    pasy: 0x5B4F58,
    nos: 0xF0969C,
    oczy: Some(0x58B2F2),
    ..BENGALSKI
};
const ZLOTY: Zwierzak = Zwierzak {
    futro: 0xF7D08E,
    lapki: 0xFFF0D6,
    biel: 0xFFF8EA,
    pasy: 0xC87B45,
    nos: 0xF0969C,
    oczy: Some(0xE0A23C),
    ..BENGALSKI
};

impl Postac for Zwierzak {
    fn futro(&self) -> u32 {
        self.futro
    }
    fn lapki(&self) -> u32 {
        self.lapki
    }
    fn ogon(&self, p: &mut Plotno, z: &Poza) {
        let o = ogon_kota(z);
        let g = 14.0 * self.puch + 4.0 * z.zlosc;
        p.linia(&o, g, self.futro);
        for i in 1..5 {
            let (a, b) = (lerp_p(o[i], o[i + 1], 0.25), lerp_p(o[i], o[i + 1], 0.5));
            let (dx, dy) = kierunek(a, b);
            let r = g / 2.0 - 2.0;
            p.linia(&[(a.0 - dy * r, a.1 + dx * r), (a.0 + dy * r, a.1 - dx * r)], 4.6, self.pasy);
        }
        p.linia(&[lerp_p(o[5], o[6], 0.45), o[6]], g, self.pasy);
    }
    fn wzor_tulowia(&self, p: &mut Plotno, z: &Poza) {
        let siad = z.siad.max(z.slupek);
        p.elipsa(lerp(126.0, 130.0, z.slupek), lerp(lerp(200.0, 213.0, z.sen), 180.0, z.slupek), lerp(44.0, 26.0, z.slupek), lerp(20.0, 36.0, z.slupek), self.biel);
        let paski: [[[P; 3]; 3]; 4] = [
            [[(58., 162.), (74., 168.), (88., 166.)], [(64., 188.), (78., 188.), (92., 183.)], [(42., 185.), (54., 189.), (68., 188.)]],
            [[(66., 146.), (78., 157.), (93., 160.)], [(66., 168.), (80., 173.), (94., 171.)], [(52., 168.), (62., 178.), (76., 182.)]],
            [[(84., 135.), (91., 148.), (103., 155.)], [(75., 151.), (86., 160.), (99., 162.)], [(72., 155.), (80., 168.), (92., 175.)]],
            [[(106., 132.), (109., 146.), (118., 155.)], [(94., 138.), (101., 150.), (111., 157.)], [(94., 155.), (99., 168.), (107., 176.)]],
        ];
        for [stoi, siedzi, spi] in paski {
            pasek(p, miedzy(&miedzy(&stoi, &siedzi, siad), &spi, z.sen), 8.0, self.pasy);
        }
    }
    fn uszy_tyl(&self, p: &mut Plotno, z: &Poza) {
        uszy(p, z, self.pasy, self.biel, 0xF3A8A8, 1.0);
        bokobrody(p, if z.tyl > 0.5 { ciemniej(self.futro, 0.06) } else { self.biel }, 0.5 + 0.5 * self.puch);
    }
    fn wzor_glowy(&self, p: &mut Plotno, _z: &Poza) {
        for x in [-15.0, 31.0] {
            p.plama(&[(x - 11.0, -8.0), (x - 6.0, -16.0), (x + 3.0, -18.0), (x + 11.0, -11.0), (x + 5.0, -5.0), (x - 5.0, -4.0)], miks(self.biel, self.futro, 0.22));
        }
        p.plama(&[(-60., 4.), (-44., 9.), (-33., 20.), (-20., 26.), (-12., 60.), (-64., 60.)], self.biel);
        p.plama(&[(66., 4.), (56., 9.), (46., 20.), (36., 26.), (28., 60.), (70., 60.)], self.biel);
        // Znak na czole: słupek i dwa łuki.
        pasek(p, [(8., -52.), (8., -36.), (8., -17.)], 7.0, self.pasy);
        pasek(p, [(-10., -38.), (8., -31.), (26., -38.)], 6.5, self.pasy);
        pasek(p, [(-5., -26.), (8., -21.), (21., -26.)], 5.5, self.pasy);
        for (x, k) in [(-57.0, 1.0), (65.0, -1.0)] {
            pasek(p, [(x + 22.0 * k, -48.0), (x + 27.0 * k, -38.0), (x + 34.0 * k, -29.0)], 7.0, self.pasy);
            pasek(p, [(x, -20.0), (x + 12.0 * k, -15.0), (x + 21.0 * k, -14.0)], 7.0, self.pasy);
            pasek(p, [(x - 1.0 * k, -5.0), (x + 10.0 * k, -1.0), (x + 19.0 * k, 2.0)], 7.0, self.pasy);
            pasek(p, [(x, 12.0), (x + 9.0 * k, 14.0), (x + 16.0 * k, 13.0)], 6.0, self.pasy);
        }
        poduszki(p, self.biel);
    }
    fn pyszczek(&self, p: &mut Plotno, z: &Poza) {
        if let Some(tecza) = self.oczy {
            super::kot::oczy(p, self.oczy(), z, [tecza; 2], CIEMNY, CIEMNY);
        }
        pysk(p, z, self.nos, self.pasy);
    }

    fn sztuczka(&self) -> (&'static str, f32) {
        ("Skok z zasadzki", 3.0)
    }
    fn calosc(&self, p: &mut Plotno, z: &Poza) -> bool {
        let t = z.trik;
        if t <= 0.0 || t >= 1.0 {
            return false;
        }
        // Rosną liście, tygrysek się przyczaja, kręci kuperkiem i wyskakuje.
        let krzak = gladko(0.0, 0.14, t) * (1.0 - gladko(0.88, 1.0, t));
        let czai = gladko(0.08, 0.2, t) * (1.0 - gladko(0.54, 0.6, t));
        let u = ((t - 0.56) / 0.24).clamp(0.0, 1.0);
        let lot = (u * PI).sin();
        let kreci = (t * 95.0).sin() * gladko(0.28, 0.34, t) * (1.0 - gladko(0.5, 0.55, t));
        let laduje = 1.0 - gladko(0.0, 0.07, (t - 0.83).abs());
        let wys = if z.stroj.czapka { 10.0 } else { 30.0 };
        p.grupa(|p| {
            Uklad {
                dx: -5.0 * gladko(0.08, 0.2, t) * (1.0 - u) + kreci * 2.0,
                lot: wys * lot,
                obrot: -13.0 * lot * (1.0 - u * 0.6) + kreci * 1.6,
                sx: 1.0 + 0.07 * laduje,
                sy: 1.0 - 0.09 * laduje - 0.05 * czai,
            }
            .zastosuj(p);
            let poza = Poza {
                trik: 0.0,
                sen: lerp(z.sen, 0.46, czai),
                siad: z.siad * (1.0 - krzak),
                krok: lerp(z.krok, 0.22, lot),
                ruch: z.ruch.max(1.5 * lot),
                pysk: z.pysk.max(lot),
                radosc: z.radosc.max(gladko(0.78, 0.84, t) * krzak),
                ..*z
            };
            rysuj(p, self, &poza);
        });
        for (i, (x, kat, dl)) in [(44., -34., 48.), (70., -12., 40.), (96., 8., 44.), (122., -10., 38.), (148., 12., 44.), (174., 4., 40.), (196., 30., 46.), (58., -58., 36.), (184., 56., 36.)].into_iter().enumerate() {
            let szelest = (t * 60.0 + i as f32 * 1.7).sin() * (2.0 + 9.0 * lot + 3.0 * kreci.abs());
            lisc(p, (x, 213.0), kat + szelest, dl * krzak, LISCIE[i % 3]);
        }
        true
    }

    fn odruch(&self) -> (&'static str, f32) {
        ("Pac, pac łapką", 2.6)
    }
    fn ruch_odruchu(&self, k: f32, z: &mut Poza) -> Uklad {
        // Odskakuje, kładzie uszy białą plamką do przodu i pacą na zmianę odgania straszydło.
        let hop = (gladko(0.02, 0.18, k) * PI).sin();
        let groza = gladko(0.04, 0.12, k) * (1.0 - gladko(0.76, 0.84, k));
        let (dalsza, blizsza) = (pac(k, 0.36) + pac(k, 0.68), pac(k, 0.52));
        z.slupek = groza;
        z.zlosc = groza;
        z.lapki = (0.15 + 0.85 * blizsza, 0.15 + 0.85 * dalsza);
        z.pysk = 0.7 * groza;
        z.patrz = (0.8 * groza, 0.0);
        z.radosc = gladko(0.82, 0.88, k);
        let cios: f32 = [0.36, 0.52, 0.68].iter().map(|s| 1.0 - gladko(0.0, 0.07, (k - s - 0.02).abs())).sum();
        Uklad { dx: -10.0 * groza + 14.0 * cios, lot: 16.0 * hop, obrot: -5.0 * groza + 9.0 * cios, sx: 1.0 - 0.05 * hop, sy: 1.0 + 0.05 * hop - 0.04 * cios }
    }
    fn efekty(&self, p: &mut Plotno, z: &Poza) {
        // Świst powietrza za dalszą łapką.
        for s in [0.36, 0.68] {
            let t = (z.odruch - s) / 0.09;
            if (0.0..1.0).contains(&t) {
                for (i, r) in [30.0, 40.0].into_iter().enumerate() {
                    let q = |a: f32| (166.0 + a.cos() * r, 138.0 + a.sin() * r);
                    let a = -0.9 + 1.2 * t + i as f32 * 0.15;
                    p.linia(&[q(a), q(a + 0.35), q(a + 0.7)], 4.0 * (t * PI).sin() + 0.5, alfa(0xFFFFFF, 0.9));
                }
            }
        }
    }

    fn je_popcorn(&self) -> Je {
        Je::Lapka
    }
    fn tyl_tulowia(&self, p: &mut Plotno, _z: &Poza) {
        for (i, y) in [136.0, 152.0, 168.0, 184.0, 200.0].into_iter().enumerate() {
            for s in [-1.0, 1.0] {
                let y = y + 2.5 * s;
                pasek(p, [(110.0 + s * 50.0, y - 9.0), (110.0 + s * 32.0, y - 1.0), (110.0 + s * (12.0 + (i % 2) as f32 * 5.0), y + 1.0)], 7.5, self.pasy);
            }
        }
        for y in [144.0, 160.0, 176.0, 192.0] {
            pasek(p, [(101.0, y - 3.0), (110.0, y + 1.0), (119.0, y - 3.0)], 5.5, self.pasy);
        }
    }
    fn tyl_glowy(&self, p: &mut Plotno, _z: &Poza) {
        pasek(p, [(0., -52.), (0., -36.), (0., -18.)], 7.0, self.pasy);
        for (y, szer) in [(-32.0, 18.0), (-8.0, 13.0), (8.0, 16.0), (24.0, 13.0)] {
            pasek(p, [(-szer, y - 5.0), (0.0, y + 1.0), (szer, y - 5.0)], 6.0, self.pasy);
        }
        for s in [-1.0, 1.0] {
            for l in [[(36., -46.), (31., -34.), (24., -24.)], [(56., -20.), (42., -14.), (27., -12.)], [(58., -2.), (43., 3.), (27., 3.)], [(56., 15.), (42., 19.), (27., 18.)], [(44., 34.), (34., 34.), (22., 32.)]] {
                pasek(p, l.map(|(x, y): P| (s * x, y)), 7.0, self.pasy);
            }
        }
    }
    /// Czai się nisko i kręci kuperkiem, cofa się i skacze na zdobycz, ryczy, po czym odskakuje z powrotem.
    fn ruch_tanca(&self, b: f32, z: &mut Poza) -> Option<Uklad> {
        let (bum, bok, t) = (bum(b), na_boki(b), b.rem_euclid(8.0));
        let skacze = gladko(3.5, 4.0, t) * (1.0 - gladko(7.3, 8.0, t));
        // Skok w przód ląduje w piątym uderzeniu, odskok w siódmym.
        let (u, kier): P = if (4.0..5.0).contains(&t) { (t - 4.0, 1.0) } else if (6.0..7.0).contains(&t) { (t - 6.0, -1.0) } else { (0.0, 0.0) };
        let lot = gladko(0.1, 0.5, u) - gladko(0.5, 0.92, u);
        let ryk = gladko(4.95, 5.2, t) * (1.0 - gladko(5.6, 5.95, t));
        z.sen = 0.42 * (1.0 - skacze);
        (z.ruch, z.krok) = (0.9 * lot, 0.25);
        z.patrz = (0.5 + 0.3 * bok * (1.0 - skacze), 0.0);
        z.pysk = ryk.max(0.4 * lot);
        z.glowa = (6.0 * ryk, lerp(3.0, 8.0, skacze) * bum - 9.0 * ryk, -4.0 * bok * (1.0 - skacze) - 10.0 * ryk);
        z.merda = lerp(19.0, 14.0, skacze) * bok;
        let dx = 28.0 * (gladko(0.1, 0.9, t - 4.0) - gladko(0.1, 0.9, t - 6.0)) - 14.0;
        Some(Uklad {
            dx: lerp(8.0 * bok, dx, skacze),
            lot: 28.0 * lot,
            obrot: lerp(3.5 * bok, -13.0 * kier * (u * TAU).sin(), skacze),
            sx: 1.0 + 0.05 * bum * skacze,
            sy: 1.0 - lerp(0.04, 0.12, skacze) * bum + 0.05 * lot,
        })
    }

    fn domek(&self) -> &'static str {
        "ruiny w dżungli"
    }
    fn w_domku(&self) -> P {
        (-6.0, -6.0)
    }
    fn domek_tyl(&self, p: &mut Plotno, _czas: f32) {
        p.wypelnij(&wielokat(&[(30., 70.), (190., 70.), (190., 212.), (30., 212.)]), pion(80.0, 0x3B3A3C, 210.0, 0x6B5C50));
        for (i, (x, kat)) in [(56., -66.), (84., -80.), (110., -84.), (136., 84.), (164., 70.), (110., 80.)].into_iter().enumerate() {
            lisc(p, (x, 206.0), kat, 36.0, LISCIE[i % 3]);
        }
    }
    fn domek_przod(&self, p: &mut Plotno, czas: f32) {
        let szpara = ciemniej(KAMIEN, 0.5);
        p.wypelnij(&wielokat(&[(16., 66.), (204., 66.), (204., 82.), (16., 82.)]), szpara);
        for (x, kol) in [(10.0, 0), (178.0, 1)] {
            p.wypelnij(&wielokat(&[(x + 4.0, 80.), (x + 28.0, 80.), (x + 28.0, 210.), (x + 4.0, 210.)]), szpara);
            for i in 0..4 {
                let d = ((i * 2 + kol) as f32 * 2.3).sin() * 2.0;
                glaz(p, x + d - 1.0, 84.0 + i as f32 * 32.0, 33.0, 31.0, (i + kol) % 2);
            }
        }
        for (i, (x, sz)) in [(9., 49.), (59., 52.), (112., 48.), (161., 50.)].into_iter().enumerate() {
            glaz(p, x, 56.0, sz, 28.0, i % 2);
        }
        for (i, (x, sz)) in [(30., 40.), (71., 78.), (150., 38.)].into_iter().enumerate() {
            glaz(p, x, 29.0 - if i == 1 { 5.0 } else { 0.0 }, sz, if i == 1 { 32.0 } else { 27.0 }, (i + 1) % 2);
        }
        // Wykuty odcisk łapy.
        let ryt = ciemniej(KAMIEN, 0.34);
        p.plama(&[(110., 38.), (119., 46.), (116., 52.), (110., 50.5), (104., 52.), (101., 46.)], ryt);
        for (x, y) in [(98., 39.), (105.5, 33.), (114.5, 33.), (122., 39.)] {
            p.elipsa(x, y, 3.4, 4.2, ryt);
        }
        // Mech na krawędziach.
        for (x, y, r) in [(24., 57., 15.), (44., 30., 12.), (192., 57., 14.), (174., 30., 10.), (138., 25., 9.), (18., 149., 9.), (202., 117., 9.)] {
            p.plama(&[(x - r, y + 1.0), (x - r * 0.5, y - 4.0), (x + r * 0.5, y - 4.0), (x + r, y + 1.0), (x + r * 0.6, y + 5.0), (x + r * 0.2, y + 2.5), (x - r * 0.3, y + 7.0), (x - r * 0.7, y + 3.5)], 0x7DB35C);
        }
        // Pnącza kołyszą się na końcach.
        for (x, y, n, f) in [(42., 58., 6, 0.0), (58., 84., 2, 1.0), (178., 58., 5, 2.0)] {
            let q = |i: f32| (x + (czas * 1.3 + f + i * 0.4).sin() * i * 0.9, y + i * 14.0);
            let os: Vec<P> = (0..=n).map(|i| q(i as f32)).collect();
            p.linia(&os, 3.2, LISCIE[2]);
            for (i, &q) in os.iter().enumerate().skip(1) {
                lisc(p, q, if i % 2 == 0 { 118.0 } else { -118.0 }, 15.0, LISCIE[i % 2]);
            }
        }
        for (i, (x, kat, dl)) in [(24., -32., 32.), (22., -4., 42.), (26., 26., 30.), (192., -24., 30.), (199., 6., 42.), (204., 34., 32.)].into_iter().enumerate() {
            lisc(p, (x, 214.0), kat + (czas * 1.2 + x).sin() * 2.0, dl, LISCIE[i % 3]);
        }
    }
}

/// Łapka unosi się powoli i spada szybko; `s` = chwila uderzenia.
fn pac(k: f32, s: f32) -> f32 {
    gladko(s - 0.14, s - 0.03, k) * (1.0 - gladko(s, s + 0.04, k))
}

// ---------- Wspólne dla dużych kotów ----------

/// Długi ogon zwieszony w „S”; (0,0) = nasada.
pub(super) fn ogon_kota(z: &Poza) -> [P; 7] {
    let stoi: [P; 7] = [(8., 8.), (-11., 9.), (-28., 0.), (-36., -16.), (-34., -34.), (-25., -48.), (-29., -62.)];
    let spi: [P; 7] = [(10., 10.), (-6., 14.), (-20., 11.), (-29., 1.), (-28., -11.), (-18., -16.), (-11., -9.)];
    let opada: [P; 7] = [(8., 8.), (-10., 12.), (-24., 17.), (-36., 14.), (-42., 4.), (-38., -6.), (-29., -5.)];
    let mut o = miedzy(&miedzy(&stoi, &opada, z.smutek * (1.0 - z.siad * 0.5)), &spi, z.sen);
    for (i, q) in o.iter_mut().enumerate() {
        let i = i as f32;
        let fala = (z.czas * 2.0 - i * 0.55).sin() + (z.czas * 7.0 - i * 0.7).sin() * (z.radosc * 0.8 + z.zlosc * 0.7) + (z.krok * TAU - i * 0.6).sin() * 0.7 * z.ruch;
        q.0 += fala * i * (1.0 - 0.85 * z.sen);
    }
    o
}

/// Smuga zwężająca się na obu końcach.
pub(super) fn pasek(p: &mut Plotno, [a, s, b]: [P; 3], szer: f32, farba: u32) {
    let (dx, dy) = kierunek(a, b);
    let r = szer / 2.0;
    p.plama(&[a, (s.0 - dy * r, s.1 + dx * r), b, (s.0 + dy * r, s.1 - dx * r)], farba);
}

/// Krągłe uszy, od tyłu ciemne z białą plamką; w złości obracają się tyłem do przodu.
pub(super) fn uszy(p: &mut Plotno, z: &Poza, tyl: u32, biel: u32, roz: u32, wielkosc: f32) {
    let strzyg = (z.czas * 0.9).sin().max(0.0).powi(24) * (z.czas * 26.0).sin() * 7.0 * (1.0 - z.sen);
    let kat = (z.czas * 1.7).sin() * 1.5 + (z.krok * TAU * 2.0).cos() * 3.0 * z.ruch - 3.0 * z.radosc + 30.0 * z.smutek.max(z.zlosc * 0.8) + 8.0 * z.sen;
    for (x, s) in [(-35.0, -1.0), (39.0, 1.0)] {
        p.grupa(|p| {
            // Spod czapki uszy wychodzą na boki, lewe dalej, bo tam wisi pompon.
            let bok = if z.stroj.czapka { 10.0 - 3.0 * s } else { 0.0 };
            p.przesun(x + bok * s, -29.0 + bok * 0.5);
            p.skaluj(s * wielkosc, wielkosc, 0.0, 6.0);
            p.obroc((kat + bok * 2.0).min(36.0) + if s > 0.0 { strzyg } else { 0.0 }, 0.0, 6.0);
            let ucho = plama(&[(-19., 8.), (-19., -10.), (-9., -23.), (6., -25.), (18., -15.), (21., 2.), (15., 16.), (0., 20.)]);
            p.wypelnij(&ucho, pion(-25.0, jasniej(tyl, 0.06), 14.0, tyl));
            let przod = if z.tyl > 0.5 { 0.0 } else { 1.0 - z.zlosc };
            p.elipsa(lerp(3.0, 11.0, przod), lerp(-9.0, -16.5, przod), lerp(7.0, 4.0, przod), lerp(6.5, 3.4, przod), biel);
            p.elipsa(-2.0, -1.0, 13.0 * przod, 14.0 * przod, pion(-14.0, roz, 8.0, biel));
        });
    }
}

/// Białe kępki po bokach głowy; `k` = puszystość.
pub(super) fn bokobrody(p: &mut Plotno, biel: u32, k: f32) {
    for s in [-1.0, 1.0] {
        p.grupa(|p| {
            p.skaluj(s * k, k, 0.0, 18.0);
            p.plama(&[(36., -8.), (55., -2.), (65., 11.), (57., 14.), (64., 27.), (54., 28.), (55., 40.), (43., 38.), (30., 46.), (20., 20.)], pion(0.0, biel, 44.0, ciemniej(biel, 0.12)));
        });
    }
}

/// Wydatne poduszki pod nosem i broda.
pub(super) fn poduszki(p: &mut Plotno, biel: u32) {
    p.elipsa(8.0, 36.0, 13.0, 9.0, biel);
    for x in [-3.5, 19.5] {
        p.elipsa(x, 27.8, 15.0, 11.0, ciemniej(biel, 0.12));
        p.elipsa(x, 26.0, 15.0, 11.0, biel);
    }
}
pub(super) fn pysk(p: &mut Plotno, z: &Poza, nos: u32, kropki: u32) {
    for (x, y) in [(-9., 24.), (-5., 29.), (-13., 29.), (25., 24.), (21., 29.), (29., 29.)] {
        p.elipsa(x, y, 1.4, 1.4, alfa(kropki, 0.65));
    }
    usmiech(p, 8.0, 22.0, z);
    p.plama(&[(-1.5, 12.5), (8., 10.5), (17.5, 12.5), (14., 19.), (8., 23.), (2., 19.)], nos);
    p.elipsa(5.0, 14.0, 3.0, 1.5, alfa(0xFFFFFF, 0.65));
}

/// Szeroki liść z żyłką: (x, y) = nasada, kąt 0 = w górę.
pub(super) fn lisc(p: &mut Plotno, (x, y): P, kat: f32, dl: f32, farba: u32) {
    if dl < 1.0 {
        return;
    }
    p.grupa(|p| {
        p.przesun(x, y);
        p.obroc(kat, 0.0, 0.0);
        p.skaluj(dl / 40.0, dl / 40.0, 0.0, 0.0);
        p.plama(&[(0., 2.), (-9., -9.), (-10., -22.), (0., -40.), (10., -22.), (9., -9.)], pion(-40.0, jasniej(farba, 0.18), 0.0, ciemniej(farba, 0.12)));
        p.linia(&[(0., 0.), (0., -32.)], 1.8, alfa(jasniej(farba, 0.6), 0.6));
    });
}

/// Blok muru z miękkimi rogami.
fn glaz(p: &mut Plotno, x: f32, y: f32, w: f32, h: f32, odcien: usize) {
    let k = [KAMIEN, jasniej(KAMIEN, 0.14)][odcien];
    let r = 6.0;
    p.plama(&[(x, y + r), (x + r, y), (x + w / 2.0, y - 0.5), (x + w - r, y), (x + w, y + r), (x + w, y + h - r), (x + w - r, y + h), (x + w / 2.0, y + h), (x + r, y + h), (x, y + h - r)], pion(y, jasniej(k, 0.2), y + h, ciemniej(k, 0.12)));
    p.linia(&[(x + w * 0.62, y + h * 0.66), (x + w * 0.78, y + h * 0.6)], 2.0, alfa(ciemniej(k, 0.5), 0.35));
}

/// Odmiany do wyboru w oknie; pierwsza jest domyślna.
pub const ODMIANY: &[super::Odmiana] = &[
    ("Bengalski", &BENGALSKI),
    ("Syberyjski", &SYBERYJSKI),
    ("Biały", &BIALY),
    ("Złoty", &ZLOTY),
];

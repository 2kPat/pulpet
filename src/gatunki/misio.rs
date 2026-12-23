use super::{
    smok::w_pozie,
    tygrys::{gladko, pasek},
};
use crate::{plotno::*, szkielet::*};
use std::f32::consts::TAU;

const LOD: u32 = 0xBFE6F7;
const SNIEG: u32 = 0xF4FAFF;

/// Gatunek niedźwiadka: jeden rysunek, różne futra.
pub struct Zwierzak {
    futro: u32,
    lapki: u32,
    pysk: u32,
    ucho: u32,
    nos: u32,
    brzuch: u32,
    /// Jasna plama na piersi.
    plama: Option<u32>,
    /// Zamknięte oczy i brwi, jasne na ciemnym futrze.
    kreska: u32,
    tecza: Option<u32>,
}

const POLARNY: Zwierzak = Zwierzak {
    futro: 0xF6F2EC,
    lapki: 0xFFFDF9,
    pysk: 0xFFFFFF,
    ucho: 0xD9C6C8,
    nos: 0x3A2F3C,
    brzuch: 0xFFFFFF,
    plama: None,
    kreska: CIEMNY,
    tecza: None,
};
const BRUNATNY: Zwierzak = Zwierzak { futro: 0xB07B52, lapki: 0x8F5F40, pysk: 0xE8C49C, ucho: 0xE3AE8C, brzuch: 0xC7966C, ..POLARNY };
const CZARNY: Zwierzak = Zwierzak {
    futro: 0x5A4E5E,
    lapki: 0x4B4150,
    pysk: 0xD3AC8A,
    ucho: 0x8A7480,
    nos: 0x2C2230,
    brzuch: 0x685B6C,
    plama: Some(0xFFEBC6),
    kreska: 0xF3E3C8,
    tecza: Some(0x9A6238),
};
const SPIRIT: Zwierzak =
    Zwierzak { futro: 0xF8E2B4, lapki: 0xEBC98F, pysk: 0xFFF6E0, ucho: 0xEDB68E, nos: 0x7A5248, brzuch: 0xFFF1D2, ..POLARNY };

impl Postac for Zwierzak {
    fn futro(&self) -> u32 {
        self.futro
    }
    fn lapki(&self) -> u32 {
        self.lapki
    }
    fn ogon(&self, p: &mut Plotno, z: &Poza) {
        // Mały pompon, merda szybko, gdy jest wesoło.
        let m = rytm(z.czas, 2.0, 14.0, z.radosc, 0.0) * lerp(1.0, 3.0, z.radosc) * (1.0 - z.sen);
        // Od tyłu pompon siedzi na środku kuperka.
        p.przesun(30.0 * z.tyl, -4.0 * z.tyl);
        for (x, y, r) in [(-5., -4., 9.), (-10., 2., 9.), (-4., 6., 9.), (0., 0., 11.)] {
            p.elipsa(x + m, y - 2.0, r, r, pion(-14.0, jasniej(self.futro, 0.1), 14.0, ciemniej(self.futro, 0.1)));
        }
    }
    fn za_cialem(&self, p: &mut Plotno, z: &Poza) {
        drzewo(p, z);
    }
    fn wzor_tulowia(&self, p: &mut Plotno, z: &Poza) {
        let (x, y) = w_pozie(z, [(122., 196.), (124., 188.), (116., 212.), (122., 180.)]);
        let (rx, ry) = w_pozie(z, [(38., 20.), (28., 30.), (42., 18.), (27., 32.)]);
        p.elipsa(x, y, rx, ry, self.brzuch);
        if let Some(c) = self.plama {
            // Półksiężyc jak rozłożony kołnierzyk.
            let (x, y) = w_pozie(z, [(140., 164.), (134., 158.), (142., 192.), (120., 146.)]);
            p.plama(&[(x - 27., y - 12.), (x - 14., y - 5.), (x, y - 1.), (x + 14., y - 5.), (x + 27., y - 12.), (x + 17., y + 8.), (x, y + 17.), (x - 17., y + 8.)], c);
        }
    }
    fn uszy_tyl(&self, p: &mut Plotno, z: &Poza) {
        let strzyg = (z.czas * 0.9).sin().max(0.0).powi(24) * (z.czas * 26.0).sin() * 8.0 * (1.0 - z.sen);
        let kat = (z.krok * TAU * 2.0).cos() * 3.0 * z.ruch - 4.0 * z.radosc + 26.0 * z.smutek.max(z.zlosc * 0.7) + 6.0 * z.sen;
        // Spod czapki uszy wychodzą na boki, lewe dalej, bo tam wisi pompon.
        for (x, s) in [(-33.0, -1.0), (47.0, 1.0)] {
            let bok = if z.stroj.czapka { 9.0 - 3.0 * s } else { 0.0 };
            p.grupa(|p| {
                p.przesun(x + bok * s - 7.0 * z.tyl, -31.0 + bok);
                p.skaluj(s, 1.0, 0.0, 0.0);
                p.obroc(kat + if s > 0.0 { strzyg } else { 0.0 }, -4.0, 12.0);
                p.elipsa(0.0, 0.0, 18.0, 17.5, pion(-17.0, jasniej(self.futro, 0.08), 16.0, ciemniej(self.futro, 0.06)));
                if z.tyl < 0.5 {
                    p.elipsa(0.5, 2.0, 11.0, 10.5, pion(-9.0, ciemniej(self.ucho, 0.06), 12.0, self.ucho));
                }
            });
        }
        // Puszyste policzki wystają poza okrąg głowy.
        let c = ciemniej(self.futro, 0.05);
        for s in [-1.0, 1.0] {
            p.grupa(|p| {
                p.skaluj(s, 1.0, 0.0, 0.0);
                p.plama(&[(30., -6.), (51., 0.), (61., 11.), (57., 17.), (61., 26.), (53., 31.), (51., 41.), (39., 42.), (26., 48.), (16., 20.)], pion(0.0, self.futro, 46.0, ciemniej(c, 0.07)));
            });
        }
    }
    fn wzor_glowy(&self, p: &mut Plotno, _z: &Poza) {
        // Czuprynka.
        for (a, b) in [((-6., -40.), (-10., -52.)), ((2., -38.), (2., -52.)), ((10., -40.), (14., -52.))] {
            pasek(p, [a, lerp_p(a, b, 0.5), b], 5.0, ciemniej(self.futro, 0.09));
        }
        p.elipsa(8.0, 28.0, 27.0, 20.0, self.pysk);
        if self.tecza.is_some() {
            for x in [-13.0, 29.0] {
                p.elipsa(x, -12.0, 6.5, 4.5, alfa(self.pysk, 0.8));
            }
        }
    }
    fn je_popcorn(&self) -> crate::tyl::Je {
        crate::tyl::Je::Lapka
    }
    fn tyl_tulowia(&self, p: &mut Plotno, _z: &Poza) {
        self.kepki(p, &[(88., 160.), (124., 152.), (108., 173.)]);
    }
    fn tyl_glowy(&self, p: &mut Plotno, _z: &Poza) {
        for (a, b) in [((-8., -38.), (-13., -52.)), ((0., -36.), (0., -52.)), ((8., -38.), (13., -52.))] {
            pasek(p, [a, lerp_p(a, b, 0.5), b], 5.0, ciemniej(self.futro, 0.09));
        }
        self.kepki(p, &[(-26., -4.), (14., -14.), (30., 10.), (-8., 20.)]);
    }
    /// Drapie plecy o drzewo, w dół na każde uderzenie, aż mruży oczy, a potem turla się przez głowę tam i z powrotem.
    fn ruch_tanca(&self, b: f32, z: &mut Poza) -> Option<Uklad> {
        let (bum, bok, takt) = (bum(b), na_boki(b), b.rem_euclid(8.0));
        let turla = gladko(3.4, 4.0, takt) * (1.0 - gladko(7.4, 8.0, takt));
        (z.siad, z.slupek) = (1.0, 1.0 - turla);
        z.krok = (b * 0.5).rem_euclid(1.0).max(0.001);
        z.lapki = (0.1 + 0.25 * bum, 0.1 + 0.25 * bum);
        (z.mrug, z.radosc) = (1.0 - turla, turla);
        z.glowa = (0.0, lerp(10.0 * bum, 2.0 * bum, turla), lerp(-15.0 + 3.0 * bok, 0.0, turla));
        z.merda = 14.0 * bok;
        let (d, kat) = (drapie(z), 360.0 * (gladko(4.1, 5.8, takt) - gladko(6.1, 7.8, takt)));
        // Toczy się po ziemi: podnosi się o tyle, o ile głowa, kuperek albo łapy wystają pod spód.
        let (s, c) = kat.to_radians().sin_cos();
        let dol = [(133.0, 98.0, 61.0), (108.0, 168.0, 41.0), (146.0, 200.0, 9.0), (66.0, 190.0, 12.0)].map(|(x, y, r): (f32, f32, f32)| 145.0 + (x - OS) * s + (y - 145.0) * c + r);
        let lot = dol.into_iter().fold(ZIEMIA, f32::max) - ZIEMIA;
        Some(Uklad { dx: (kat / 15.0 - 12.0) * turla, lot, obrot: d.obrot + kat, sx: d.sx, sy: d.sy })
    }
    fn pyszczek(&self, p: &mut Plotno, z: &Poza) {
        if let Some(tecza) = self.tecza {
            super::kot::oczy(p, self.oczy(), z, [tecza; 2], self.kreska, self.kreska);
        }
        p.linia(&[(8., 20.), (8., 26.)], 2.6, CIEMNY);
        usmiech(p, 8.0, 26.5, z);
        p.plama(&[(-2., 14.), (2., 10.5), (8., 9.8), (14., 10.5), (18., 14.), (14., 20.), (8., 22.5), (2., 20.)], self.nos);
        p.elipsa(5.0, 13.2, 3.6, 1.8, alfa(0xFFFFFF, 0.7));
    }

    fn sztuczka(&self) -> (&'static str, f32) {
        ("Zjeżdża na brzuszku", 3.2)
    }
    fn calosc(&self, p: &mut Plotno, z: &Poza) -> bool {
        let t = z.trik;
        if t <= 0.0 || t >= 1.0 {
            return false;
        }
        let okno = |a: f32, b: f32, c: f32, d: f32| gladko(a, b, t) * (1.0 - gladko(c, d, t));
        let przysiad = okno(0.0, 0.09, 0.11, 0.16);
        let skok = okno(0.12, 0.2, 0.22, 0.31);
        let lezy = okno(0.18, 0.31, 0.84, 0.94);
        let slizg = okno(0.27, 0.34, 0.68, 0.8);
        let dx = -9.0 * gladko(0.0, 0.1, t) - 7.0 * gladko(0.28, 0.32, t) + 25.0 * gladko(0.26, 0.74, t) - 9.0 * gladko(0.84, 0.97, t);
        // Lodowa tafla z rysami.
        let tafla = okno(0.05, 0.2, 0.86, 0.98);
        p.elipsa(118.0, 210.0, 108.0 * tafla, 9.0 * tafla, LOD);
        p.elipsa(112.0, 208.5, 84.0 * tafla, 5.0 * tafla, jasniej(LOD, 0.5));
        for (x, y, d) in [(20., 172., 24.), (10., 187., 28.), (26., 199., 18.)] {
            p.linia(&[(x, y), (x + d * slizg, y)], 4.0, alfa(LOD, slizg));
        }
        p.grupa(|p| {
            Uklad { dx, lot: 13.0 * skok, obrot: 7.0 * skok + (t * 30.0).sin() * 3.0 * slizg, sx: 1.0 + 0.06 * przysiad, sy: 1.0 - 0.1 * przysiad }.zastosuj(p);
            // Bliższe łapki rozjeżdżają się na boki; oczy zostają otwarte (`sen` poniżej połowy).
            rysuj(p, self, &Poza { trik: 0.0, sen: lerp(z.sen, 0.49, lezy), siad: z.siad * (1.0 - lezy), krok: lerp(z.krok, 0.75, lezy), ruch: lerp(z.ruch, 1.5, lezy), pysk: z.pysk.max(0.8 * slizg), radosc: z.radosc.max(okno(0.68, 0.74, 0.9, 1.0)), ..*z });
        });
        for i in 0..7 {
            let f = (z.czas * 2.0 + i as f32 * 0.37).fract();
            let r = 7.0 * slizg * (1.0 - 0.7 * f);
            p.elipsa(62.0 + dx + i as f32 * 4.0 - f * 34.0, 207.0 - (f * std::f32::consts::PI).sin() * (7.0 + (i % 3) as f32 * 7.0), r, r, if i % 2 == 0 { 0xFFFFFF } else { LOD });
        }
        true
    }

    fn odruch(&self) -> (&'static str, f32) {
        ("Wstaje i macha", 3.0)
    }
    fn ruch_odruchu(&self, k: f32, z: &mut Poza) -> Uklad {
        let stoi = gladko(0.03, 0.15, k) * (1.0 - gladko(0.84, 0.94, k));
        let macha = gladko(0.16, 0.24, k) * (1.0 - gladko(0.74, 0.82, k));
        let zamach = gladko(0.0, 0.04, k) * (1.0 - gladko(0.05, 0.1, k));
        z.slupek = stoi;
        z.lapki = (0.12 * stoi, macha * (0.72 + 0.3 * (k * 44.0).sin()));
        z.radosc = gladko(0.3, 0.36, k) * (1.0 - gladko(0.62, 0.68, k));
        z.pysk = 0.5 * macha;
        // Ciężki kuperek kołysze się w rytm machania.
        Uklad { obrot: (k * 22.0).sin() * 3.5 * macha, sx: 1.0 + 0.05 * zamach, sy: 1.0 - 0.08 * zamach, ..Default::default() }
    }

    fn domek(&self) -> &'static str {
        "gawra w zaspie"
    }
    fn w_domku(&self) -> P {
        (-6.0, -8.0)
    }
    fn domek_tyl(&self, p: &mut Plotno, czas: f32) {
        let wnetrze = plama(&[(40., 212.), (36., 150.), (54., 98.), (110., 72.), (166., 98.), (184., 150.), (180., 212.)]);
        p.wypelnij(&wnetrze, pion(76.0, 0x3C4F78, 208.0, 0x6F8DB8));
        // Lampion daje ciepłe światło, trochę mruga.
        let s = 0.42 + 0.05 * (czas * 3.1).sin();
        p.przytnij(&wnetrze, |p| p.elipsa(70.0, 118.0, 62.0, 62.0, Farba::Promien { s: (70.0, 118.0), r: 62.0, c0: kolor(0xFFC76B, s), c1: kolor(0xFFC76B, 0.0) }));
        p.linia(&[(70., 88.), (70., 106.)], 2.5, 0x2F3B58);
        p.elipsa(70.0, 117.0, 9.5, 11.0, pion(106.0, 0xFFE9A8, 128.0, 0xFFB04F));
        p.linia(&[(65., 107.), (75., 107.)], 4.0, 0x6B4A3E);
        p.linia(&[(65., 127.5), (75., 127.5)], 4.0, 0x6B4A3E);
        // Posłanie z koca w kratkę.
        p.plama(&[(46., 206.), (58., 196.), (110., 193.), (162., 196.), (174., 206.), (110., 213.)], 0xD8584F);
        for x in [70.0, 96.0, 122.0, 148.0] {
            p.linia(&[(x, 195.5), (x - 3.0, 210.0)], 4.0, alfa(0xFFE3B0, 0.75));
        }
    }
    fn domek_przod(&self, p: &mut Plotno, czas: f32) {
        // Świerki za zaspą.
        for (x, y, s) in [(34., 116., 1.0), (190., 122., 0.86)] {
            p.grupa(|p| {
                p.przesun(x, y);
                p.skaluj(s, s, 0.0, 0.0);
                for (g, w, h) in [(0., 27., 34.), (-20., 22., 30.), (-39., 16., 26.)] {
                    p.plama(&[(-w, g + 3.0), (-w * 0.45, g - h * 0.5), (0., g - h), (w * 0.45, g - h * 0.5), (w, g + 3.0), (0., g + 7.0)], pion(g - h, 0x5FA08A, g + 6.0, 0x3E7A6C));
                    p.plama(&[(-w * 0.62, g - h * 0.3), (0., g - h), (w * 0.62, g - h * 0.3), (w * 0.2, g - h * 0.42), (0., g - h * 0.24), (-w * 0.24, g - h * 0.42)], SNIEG);
                }
            });
        }
        let zaspa = plama(&[(8., 206.), (12., 170.), (26., 134.), (44., 96.), (70., 58.), (104., 42.), (140., 48.), (170., 76.), (190., 116.), (206., 158.), (213., 206.), (196., 215.), (110., 217.), (24., 215.)]);
        let otwor = plama(&[(46., 208.), (42., 152.), (58., 107.), (84., 86.), (110., 80.), (138., 86.), (164., 107.), (178., 152.), (174., 208.), (110., 212.)]);
        p.z_otworem(&zaspa, &otwor, pion(44.0, 0xFFFFFF, 216.0, 0xC9DFF2));
        p.obrysuj(&otwor, 6.0, 0xAFCBE6);
        // Sople u wejścia.
        for (x, y, h) in [(68., 97., 17.), (82., 87., 25.), (97., 82., 15.), (126., 83., 19.), (142., 89., 28.), (155., 98., 15.)] {
            p.plama(&[(x - 5.0, y - 3.0), (x, y - 5.0), (x + 5.0, y - 3.0), (x + 2.2, y + h * 0.6), (x, y + h), (x - 2.2, y + h * 0.6)], pion(y, 0xE6F5FF, y + h, 0x9CD0F0));
        }
        for l in [[(64., 78.), (84., 64.), (108., 60.)], [(126., 58.), (142., 61.), (156., 72.)], [(20., 172.), (28., 166.), (36., 168.)], [(186., 146.), (193., 142.), (199., 146.)], [(184., 178.), (195., 173.), (206., 177.)]] {
            p.linia(&l, 3.0, alfa(0x8FB4D8, 0.45));
        }
        // Rybki suszą się na sznurku.
        let (a, b) = ((168., 104.), (206., 150.));
        p.linia(&[a, (184., 134.), b], 2.2, 0x9A7A5A);
        p.linia(&[(206., 213.), (207., 148.)], 5.0, 0x9C6E4A);
        for (i, (x, y)) in [(181., 129.), (195., 143.)].into_iter().enumerate() {
            p.grupa(|p| {
                p.przesun(x, y);
                p.obroc((czas * 1.6 + i as f32 * 1.4).sin() * 7.0, 0.0, 0.0);
                let k = [0x6FA9D6, 0xF2A07A][i];
                p.plama(&[(0., 20.), (7., 29.), (0., 26.5), (-7., 29.)], ciemniej(k, 0.12));
                p.plama(&[(0., 0.), (5.5, 7.), (4., 16.), (0., 23.), (-4., 16.), (-5.5, 7.)], pion(0.0, k, 24.0, jasniej(k, 0.3)));
                p.elipsa(1.8, 6.0, 1.3, 1.3, CIEMNY);
            });
        }
        // Ślady łap prowadzą do środka.
        for (x, y) in [(20., 201.), (33., 209.)] {
            p.elipsa(x, y, 4.6, 3.0, 0x9DBDDC);
            for d in [-4.0, 0.0, 4.0] {
                p.elipsa(x + d, y - 4.6 + d.abs() * 0.25, 1.4, 1.2, 0x9DBDDC);
            }
        }
        // Płatki śniegu lecą powoli.
        for i in 0..5 {
            let f = (czas * 0.12 + i as f32 * 0.23).fract();
            let x = 26.0 + i as f32 * 42.0 + (czas * 0.9 + i as f32).sin() * 5.0;
            let r = 3.0 * (f * std::f32::consts::PI).sin();
            if r > 0.5 {
                p.elipsa(x, 24.0 + 176.0 * f, r, r, 0xFFFFFF);
            }
        }
    }
}

impl Zwierzak {
    /// Kępki sierści: małe „v” na plecach i karku.
    fn kepki(&self, p: &mut Plotno, gdzie: &[P]) {
        for &(x, y) in gdzie {
            p.linia(&[(x - 5.0, y), (x - 1.0, y + 5.0), (x, y + 1.0), (x + 1.0, y + 5.0), (x + 5.0, y)], 2.2, alfa(ciemniej(self.futro, 0.4), 0.3));
        }
    }
}

/// Ugięcie i przechył przy drapaniu, policzone z samej pozy, żeby `drzewo` umiało je cofnąć i stać w miejscu.
/// `krok` to tu faza dwóch uderzeń: łapy stoją, a on jako jedyny przechodzi przez silnik bez wygładzania.
fn drapie(z: &Poza) -> Uklad {
    let (bum, bok) = (bum(2.0 * z.krok) * z.slupek, na_boki(2.0 * z.krok));
    Uklad { obrot: (1.8 * bok - 9.0) * z.slupek, sx: 1.0 + 0.06 * bum, sy: 1.0 - 0.19 * bum, ..Default::default() }
}
/// Pień za plecami wyrasta tylko w tańcu: nigdzie indziej miś w słuchawkach nie stoi słupka z głową odchyloną tak mocno.
fn drzewo(p: &mut Plotno, z: &Poza) {
    let w = z.sluchawki * z.slupek * ((-z.glowa.2 - 8.0) / 3.0).clamp(0.0, 1.0);
    if w < 0.02 {
        return;
    }
    let u = drapie(z);
    p.grupa(|p| {
        p.obroc(-u.obrot, OS, 145.0);
        p.skaluj(1.0 / u.sx, w / u.sy, OS, ZIEMIA);
        let pien = plama(&[(36., 211.), (45., 196.), (47., 150.), (46., 100.), (48., 58.), (62., 53.), (77., 58.), (78., 100.), (77., 150.), (80., 196.), (90., 211.), (62., 208.)]);
        p.wypelnij(&pien, 0xA0714F);
        p.przytnij(&pien, |p| {
            p.linia(&[(74., 50.), (75., 215.)], 14.0, alfa(0x4A2C22, 0.18));
            for (x, y, h) in [(54., 78., 24.), (63., 112., 30.), (53., 136., 26.), (62., 168., 24.), (52., 186., 16.)] {
                p.linia(&[(x, y), (x + 1.5, y + h * 0.5), (x, y + h)], 3.0, alfa(0x4A2C22, 0.35));
            }
        });
        // Czapa śniegu.
        p.plama(&[(43., 61.), (45., 50.), (62., 44.), (79., 50.), (82., 61.), (74., 66.), (66., 61.), (56., 67.), (49., 62.)], SNIEG);
    });
}

/// Odmiany do wyboru w oknie; pierwsza jest domyślna.
pub const ODMIANY: &[super::Odmiana] = &[("Polarny", &POLARNY), ("Brunatny", &BRUNATNY), ("Czarny", &CZARNY), ("Spirit", &SPIRIT)];

use super::tygrys::gladko;
use crate::{plotno::*, szkielet::*};

enum Uszy {
    /// Długość.
    Wiszace(f32),
    /// Szerokość i wysokość.
    Stojace(f32, f32),
    /// Pudel: długie uszy z loczków i czub na głowie.
    Kudlate,
}
enum Ogon {
    /// Grubość.
    Prosty(f32),
    Pioro,
    Zawiniety,
    Kikut,
    /// Cienki, z puchatą kulą na końcu.
    Pompon,
}
#[derive(PartialEq)]
enum Pysk {
    /// Biała strzałka na czole.
    Strzalka,
    /// Jasny tylko pyszczek.
    Jasny,
    /// Szara czapka z klinem między oczami.
    Husky,
    /// Ciemny pas od czoła do nosa.
    Wilczy,
    /// Wąski, gładko ostrzyżony.
    Waski,
    /// Płaski nos, fałdy na czole i ciężkie fafle z dolnymi ząbkami.
    Buldog,
    /// Biała strzałka, miękkie fafle i worki pod oczami.
    Basset,
}
pub struct Zwierzak {
    futro: u32,
    lapki: u32,
    brzuch: u32,
    pysk: u32,
    ucho: u32,
    koniec_ogona: u32,
    uszy: Uszy,
    ogon: Ogon,
    twarz: Pysk,
    /// Ciemny czaprak na grzbiecie.
    czaprak: Option<u32>,
    kropki: Option<u32>,
    oczy: Option<u32>,
}
/// Własna poza ciała na odruch (ukłon psa, koci grzbiet).
pub(super) struct Cialo {
    pub tulow: [P; 9],
    /// Biodro i stopa: bliższa i dalsza łapka.
    pub tyl: [(P, P); 2],
    pub przod: [(P, P); 2],
    pub ogon: P,
    pub glowa: P,
}
/// Zwykłe pozy, te same liczby co w `szkielet::cialo`: odruch zaczyna się z nich bez przeskoku.
const SIEDZI: Cialo = Cialo {
    tulow: [(68., 190.), (73., 164.), (92., 144.), (122., 136.), (143., 150.), (147., 176.), (138., 202.), (106., 208.), (80., 206.)],
    tyl: [((86., 190.), (97., 205.)), ((106., 192.), (116., 204.))],
    przod: [((122., 172.), (127., 205.)), ((139., 172.), (149., 204.))],
    ogon: (74., 186.),
    glowa: (132., 100.),
};
const SPI: Cialo = Cialo {
    tulow: [(44., 190.), (52., 170.), (76., 159.), (108., 161.), (136., 172.), (144., 192.), (128., 208.), (88., 209.), (54., 207.)],
    tyl: [((66., 196.), (72., 206.)), ((84., 196.), (90., 205.))],
    przod: [((122., 196.), (144., 206.)), ((136., 194.), (166., 205.))],
    ogon: (50., 188.),
    glowa: (150., 163.),
};
const STOI: Cialo = Cialo {
    tulow: [(64., 168.), (71., 149.), (94., 139.), (124., 138.), (146., 150.), (150., 174.), (134., 192.), (98., 194.), (72., 187.)],
    tyl: [((78., 184.), (77., 204.)), ((99., 184.), (102., 203.))],
    przod: [((124., 180.), (123., 204.)), ((144., 178.), (148., 203.))],
    ogon: (68., 160.),
    glowa: (134., 105.),
};
const UKLON: Cialo = Cialo {
    tulow: [(56., 156.), (62., 132.), (82., 121.), (112., 136.), (142., 162.), (154., 186.), (138., 203.), (102., 192.), (68., 178.)],
    tyl: [((76., 166.), (74., 204.)), ((98., 172.), (99., 203.))],
    przod: [((126., 190.), (172., 206.)), ((146., 186.), (194., 203.))],
    ogon: (64., 140.),
    glowa: (150., 146.),
};
impl Cialo {
    pub fn szkielet(z: &Poza) -> Cialo {
        STOI.ku(&SIEDZI, z.siad).ku(&SPI, z.sen)
    }
    pub fn ku(&self, cel: &Cialo, t: f32) -> Cialo {
        let noga = |a: [(P, P); 2], b: [(P, P); 2]| std::array::from_fn(|i| (lerp_p(a[i].0, b[i].0, t), lerp_p(a[i].1, b[i].1, t)));
        Cialo {
            tulow: miedzy(&self.tulow, &cel.tulow, t),
            tyl: noga(self.tyl, cel.tyl),
            przod: noga(self.przod, cel.przod),
            ogon: lerp_p(self.ogon, cel.ogon, t),
            glowa: lerp_p(self.glowa, cel.glowa, t),
        }
    }
    /// To samo co `szkielet::cialo`, tylko w tej pozie.
    pub fn rysuj(&self, p: &mut Plotno, k: &dyn Postac, z: &Poza) {
        let z = &Poza { slupek: 0.0, ruch: 0.0, ..*z };
        let (rekaw, nogawka) = (z.stroj.rekaw(), z.stroj.spodenki.then_some(SPODENKI));
        let rekawiczka = z.stroj.rekawiczki.then_some(But::Rekawiczka);
        let [tyl_b, tyl_d] = [0, 1].map(|i| {
            let (a, b) = self.tyl[i];
            ((a.0, a.1 - podskok(z)), (b.0, b.1 + wymach(z, i).1))
        });
        p.grupa(|p| {
            p.przesun(self.ogon.0, self.ogon.1 - podskok(z));
            k.ogon(p, z);
        });
        lapka(p, k, tyl_d, true, nogawka, z.but(TYL_D));
        lapka(p, k, self.przod[1], true, rekaw, rekawiczka);
        p.grupa(|p| {
            p.przesun(0.0, -podskok(z));
            p.skaluj(1.0, 1.0 + (z.czas * 2.4).sin() * 0.012, 108.0, 206.0);
            let (t, f) = (&self.tulow, k.futro());
            let ksztalt = plama(t);
            p.wypelnij(&ksztalt, pion(138.0, f, 208.0, ciemniej(f, 0.16)));
            p.przytnij(&ksztalt, |p| {
                k.wzor_tulowia(p, z);
                p.elipsa(self.glowa.0 + 2.0, self.glowa.1 + 46.0, 46.0, 14.0, alfa(ciemniej(f, 0.8), 0.14));
                ubranko(p, t, nogawka, rekaw);
                for (a, b) in [self.tyl[0], self.przod[0]] {
                    p.linia(&[(a.0 - 1.0, a.1 - 1.5), (b.0 - 1.0, b.1)], 26.0, alfa(ciemniej(f, 0.75), 0.30));
                }
            });
            k.na_tulowiu(p, z);
        });
        lapka(p, k, tyl_b, false, nogawka, z.but(TYL_B));
        lapka(p, k, self.przod[0], false, rekaw, rekawiczka);
        p.grupa(|p| {
            let g = srodek_glowy(k, z);
            p.przesun(self.glowa.0 - g.0, self.glowa.1 - g.1);
            glowa_na_miejscu(p, k, z);
        });
        k.efekty(p, z);
    }
}
/// Spodenki i kurtka przycięte do tułowia; kopia prywatnych funkcji ze `szkielet`, żeby strój nie mrugnął na wejściu w odruch.
fn ubranko(p: &mut Plotno, t: &[P; 9], spodenki: Option<u32>, kurtka: Option<u32>) {
    let (g, d) = (lerp_p(t[2], t[3], 0.25), lerp_p(t[7], t[6], 0.25));
    let s = lerp_p(g, d, 0.5);
    if let Some(c) = spodenki {
        p.plama(&[(g.0 + 4.0, g.1 - 10.0), s, (d.0 + 4.0, d.1 + 12.0), (20.0, d.1 + 14.0), (22.0, g.1 - 8.0)], pion(g.1, jasniej(c, 0.1), d.1, ciemniej(c, 0.1)));
        for (x, y) in [(-12., -16.), (-26., -4.), (-10., 6.), (-28., 16.), (-40., 6.), (-14., 24.), (-38., -18.)] {
            p.elipsa(s.0 + x, s.1 + y, 3.2, 3.2, alfa(0xFFFFFF, 0.85));
        }
        p.linia(&[(g.0, g.1 - 6.0), (s.0 - 5.0, s.1), (d.0, d.1 + 6.0)], 7.0, jasniej(c, 0.45));
    }
    if let Some(c) = kurtka {
        p.plama(&[(g.0, g.1 - 12.0), (200.0, g.1 - 30.0), (205.0, d.1 + 12.0), (d.0, d.1 + 10.0), (s.0 - 5.0, s.1)], pion(g.1, jasniej(c, 0.12), d.1, ciemniej(c, 0.12)));
        for x in [15.0, 30.0] {
            p.linia(&[(g.0 + x, g.1 - 8.0), (s.0 - 4.0 + x, s.1), (d.0 + x, d.1 + 8.0)], 2.2, alfa(ciemniej(c, 0.5), 0.45));
        }
        p.linia(&[(g.0, g.1 - 6.0), (s.0 - 5.0, s.1), (d.0, d.1 + 6.0)], 8.0, 0xFFF3DC);
        for i in 0..3 {
            let q = lerp_p(t[4], t[5], i as f32 * 0.55 + 0.15);
            p.elipsa(q.0 - 7.0, q.1, 3.0, 3.0, 0xFFD24D);
        }
    }
}
/// Jak nisko pies się kłania: lekki zamach w górę, przegięcie w dół, na końcu wraca.
fn uklon(k: f32) -> f32 {
    (gladko(0.12, 0.22, k) * 1.08 - gladko(0.22, 0.3, k) * 0.08) * (1.0 - gladko(0.84, 0.97, k)) - 0.14 * gladko(0.04, 0.09, k) * (1.0 - gladko(0.1, 0.15, k))
}

impl Zwierzak {
    fn pudel(&self) -> bool {
        matches!(self.uszy, Uszy::Kudlate)
    }
}
impl Postac for Zwierzak {
    fn futro(&self) -> u32 {
        self.futro
    }
    fn lapki(&self) -> u32 {
        self.lapki
    }
    fn ogon(&self, p: &mut Plotno, z: &Poza) {
        let u = uklon(z.odruch).max(0.0);
        let m = rytm(z.czas, 5.0, 16.0, z.radosc, 0.0) * lerp(7.0, 16.0, z.radosc) * (1.0 - z.sen * 0.9) + ((z.czas * 19.0).sin() * 14.0 + 14.0) * u;
        match self.ogon {
            Ogon::Prosty(w) => {
                p.obroc(m - 40.0 * z.sen, 0.0, 0.0);
                p.linia(&[(4., 6.), (-14., -2.), (-22., -20.), (-14., -34.)], w, self.futro);
                p.linia(&[(-20., -25.), (-14., -34.)], w + 0.4, self.koniec_ogona);
                if let Some(k) = self.kropki {
                    for (x, y) in [(-9., 3.), (-19., -9.), (-22., -23.), (-12., -33.)] {
                        p.elipsa(x, y, 3.4, 3.0, k);
                    }
                }
            }
            Ogon::Pioro => {
                // Długi włos zwisa z ogona jak chorągiewka.
                p.obroc(m * 0.7 - 16.0 * z.smutek - 6.0 * z.sen, 0.0, 0.0);
                p.skaluj(1.0 - 0.2 * z.sen, 1.0 - 0.2 * z.sen, 0.0, 0.0);
                let pioro = plama(&[(8., 10.), (-10., 14.), (-30., 9.), (-46., -8.), (-46., -32.), (-34., -44.), (-26., -28.), (-12., -14.), (6., -8.)]);
                p.wypelnij(&pioro, pion(-44.0, self.koniec_ogona, 14.0, self.futro));
                p.przytnij(&pioro, |p| {
                    if let Some(k) = self.czaprak {
                        p.linia(&[(10., -8.), (-14., -13.), (-28., -26.), (-36., -46.)], 15.0, k);
                    }
                    for l in [[(-12., 5.), (-22., 4.), (-31., -1.)], [(-26., -2.), (-34., -9.), (-39., -19.)]] {
                        p.linia(&l, 2.4, alfa(ciemniej(self.futro, 0.45), 0.3));
                    }
                });
            }
            Ogon::Zawiniety => {
                p.obroc(m * 0.6 - 20.0 * z.smutek * (1.0 - z.sen), 0.0, 0.0);
                p.linia(&[(4., 6.), (-14., -2.), (-22., -22.), (-12., -42.), (8., -42.)], 23.0, self.futro);
                p.linia(&[(-13., 0.), (-17., -20.), (-9., -36.), (4., -39.)], 11.0, self.brzuch);
                p.linia(&[(-3., -44.), (8., -42.)], 23.4, self.koniec_ogona);
            }
            Ogon::Kikut => {
                p.elipsa(-1.0, 3.0 + m * 0.15, 14.0, 15.0, self.futro);
                p.elipsa(-4.0, 6.0 + m * 0.15, 10.0, 11.0, self.koniec_ogona);
            }
            Ogon::Pompon => {
                p.obroc(m * 0.8 - 26.0 * z.smutek * (1.0 - z.sen) - 12.0 * z.sen, 0.0, 0.0);
                p.linia(&[(6., 8.), (-8., -3.), (-14., -20.)], 11.0, self.futro);
                loczki(p, &[(-24., -28., 9.), (-6., -27., 9.), (-25., -39., 9.), (-6., -39., 9.), (-15., -46., 9.), (-15., -33., 12.)], self.koniec_ogona);
            }
        }
    }
    fn odruch(&self) -> (&'static str, f32) {
        ("Zaprasza do zabawy", 2.8)
    }
    fn ruch_odruchu(&self, k: f32, z: &mut Poza) -> Uklad {
        // Ukłon rysuje `calosc`; tu dwa wesołe szczeknięcia i podskok na powrót.
        let hau = [0.42, 0.6].map(|s| ((k - s) / 0.11).clamp(0.0, 1.0) * std::f32::consts::PI).map(f32::sin).iter().sum::<f32>();
        let powrot = (((k - 0.86) / 0.12).clamp(0.0, 1.0) * std::f32::consts::PI).sin();
        z.radosc = if k > 0.82 { 1.0 } else { 0.45 };
        z.pysk = if hau > 0.1 { 1.0 } else { 0.25 };
        z.patrz = (0.5, -0.7);
        Uklad {
            lot: 9.0 * hau + 14.0 * powrot,
            obrot: (z.czas * 19.0).sin() * 1.3 * uklon(k).max(0.0) - 3.0 * hau,
            sy: 1.0 + 0.04 * hau + 0.05 * powrot,
            ..Default::default()
        }
    }
    fn sztuczka(&self) -> (&'static str, f32) {
        ("Goni własny ogon", 1.8)
    }
    fn calosc(&self, p: &mut Plotno, z: &Poza) -> bool {
        if z.odruch > 0.05 {
            Cialo::szkielet(z).ku(&UKLON, uklon(z.odruch)).rysuj(p, self, z);
            return true;
        }
        if z.trik <= 0.0 {
            return false;
        }
        // Kręci się w miejscu coraz szybciej, a potem zwalnia; ogon ucieka przed noskiem.
        let k = z.trik * z.trik * (3.0 - 2.0 * z.trik);
        let f = (k * std::f32::consts::TAU * 5.0).cos();
        // Odbity pies jest szerszy z lewej, więc odsuwa się od krawędzi.
        p.przesun(5.0 * (1.0 - f) * (z.trik * std::f32::consts::PI).sin(), 0.0);
        // Pies ma swoją grubość, więc bokiem nie robi się z niego kreska.
        p.skaluj(f.signum() * f.abs().max(0.45), 1.0, OS, ZIEMIA);
        p.obroc((z.trik * std::f32::consts::PI).sin() * 7.0, OS, ZIEMIA);
        rysuj(p, self, &Poza { trik: 0.0, radosc: 1.0, smutek: z.smutek * (1.0 - (z.trik * std::f32::consts::PI).sin()), ruch: 1.0, krok: (z.trik * 6.0).fract(), ..*z });
        true
    }
    fn domek(&self) -> &'static str {
        "buda"
    }
    fn w_domku(&self) -> P {
        (-7.0, -3.0)
    }
    fn domek_tyl(&self, p: &mut Plotno, _czas: f32) {
        p.wypelnij(&wielokat(&[(52., 100.), (168., 100.), (168., 209.), (52., 209.)]), pion(100.0, 0x4A2A2C, 209.0, 0x6B3F38));
        p.elipsa(110.0, 208.0, 50.0, 10.0, 0xF4756B);
    }
    fn domek_przod(&self, p: &mut Plotno, _czas: f32) {
        const DESKA: u32 = 0xE08A5B;
        let sciana = wielokat(&[(38., 104.), (110., 44.), (182., 104.), (182., 212.), (38., 212.)]);
        let wejscie = plama(&[(66., 214.), (64., 150.), (78., 118.), (110., 106.), (142., 118.), (156., 150.), (154., 214.), (110., 222.)]);
        p.z_otworem(&sciana, &wejscie, pion(60.0, jasniej(DESKA, 0.15), 212.0, ciemniej(DESKA, 0.12)));
        for (x0, x1, y) in [(40., 62., 132.), (40., 60., 164.), (40., 61., 192.), (158., 180., 132.), (160., 180., 164.), (159., 180., 192.)] {
            p.linia(&[(x0, y), (x1, y)], 2.2, alfa(ciemniej(DESKA, 0.6), 0.45));
        }
        p.linia(&[(66., 210.), (64., 150.), (78., 118.), (110., 106.), (142., 118.), (156., 150.), (154., 210.)], 5.0, jasniej(DESKA, 0.55));
        // Dach z okapem nachodzi na ścianę.
        p.linia(&[(26., 112.), (110., 42.)], 19.0, 0xC2414B);
        p.linia(&[(110., 42.), (194., 112.)], 19.0, 0xD9525A);
        p.linia(&[(29., 105.), (108., 39.)], 3.5, alfa(0xFFFFFF, 0.35));
        p.elipsa(110.0, 84.0, 11.0, 11.0, 0xFFF4E2);
        kostka(p, 110.0, 84.0, 0.42, 0xC2414B);
    }
    /// Tupie w miejscu, a potem staje na tylnych łapach i macha przednimi; ogon bije dwa razy szybciej niż muzyka.
    fn ruch_tanca(&self, b: f32, z: &mut Poza) -> Option<Uklad> {
        let (bum, bok) = (bum(b), na_boki(b));
        let stoi = gladko(3.6, 4.0, b.rem_euclid(8.0)) * (1.0 - gladko(7.6, 8.0, b.rem_euclid(8.0)));
        z.slupek = stoi;
        z.lapki = (0.55 + 0.45 * bok, 0.55 - 0.45 * bok);
        (z.ruch, z.krok) = (0.9 * (1.0 - stoi), (b * 0.5).rem_euclid(1.0).max(0.001));
        (z.radosc, z.pysk) = (1.0, 0.3);
        z.glowa = (0.0, 4.0 * bum, 7.0 * bok);
        z.merda = 16.0 * (b * std::f32::consts::TAU).sin();
        Some(Uklad { lot: 7.0 * (1.0 - bum), sy: 1.0 - 0.04 * bum, dx: 5.0 * bok * stoi, ..Default::default() })
    }
    fn tyl_tulowia(&self, p: &mut Plotno, _z: &Poza) {
        if let Some(k) = self.czaprak {
            p.plama(&[(110., 112.), (140., 124.), (146., 160.), (134., 192.), (110., 200.), (86., 192.), (74., 160.), (80., 124.)], k);
        }
        if let Some(k) = self.kropki {
            for (x, y, r) in [(84., 146., 5.5), (103., 158., 6.5), (128., 144., 5.), (141., 164., 6.), (118., 178., 5.), (90., 180., 6.), (76., 166., 4.), (136., 190., 4.5), (100., 196., 4.), (112., 138., 4.)] {
                p.elipsa(x, y, r, r * 0.92, k);
            }
        }
    }
    fn tyl_glowy(&self, p: &mut Plotno, _z: &Poza) {
        match self.twarz {
            // Od tyłu z maski zostaje ciemna czapka na karku.
            Pysk::Husky => p.elipsa(0.0, 46.0, 40.0, 12.0, self.pysk),
            Pysk::Wilczy => p.plama(&[(-54., -20.), (-30., -56.), (30., -56.), (54., -20.), (30., -8.), (16., 24.), (0., 56.), (-16., 24.), (-30., -8.)], self.ucho),
            _ => {}
        }
        if let Some(k) = self.kropki {
            for (x, y, r) in [(-20., -26., 5.), (8., -34., 4.5), (27., -14., 6.), (-4., -8., 5.5), (-30., 6., 4.5), (14., 12., 5.), (-14., 24., 5.5), (32., 24., 4.5)] {
                p.elipsa(x, y, r, r * 0.92, k);
            }
        }
    }
    /// Pudel ma puchatą kryzę na piersi i mankiety nad łapkami, resztę ciała ostrzyżoną.
    fn na_tulowiu(&self, p: &mut Plotno, z: &Poza) {
        if !self.pudel() {
            return;
        }
        if !z.stroj.kurtka {
            let q = |a: P, b: P, c: P, r: f32| {
                let (x, y) = lerp_p(lerp_p(a, b, z.siad), c, z.sen);
                let u = uklon(z.odruch);
                (x + (UKLON.glowa.0 - STOI.glowa.0) * u, y + (UKLON.glowa.1 - STOI.glowa.1 - 6.0) * u, r)
            };
            loczki(p, &[
                q((104., 146.), (102., 146.), (92., 170.), 11.),
                q((144., 154.), (142., 154.), (112., 192.), 11.),
                q((110., 160.), (108., 160.), (94., 186.), 12.),
                q((142., 169.), (140., 170.), (116., 180.), 10.),
                q((127., 167.), (125., 170.), (104., 178.), 13.),
            ], self.brzuch);
        }
        self.mankiety(p, z, true);
    }
    fn efekty(&self, p: &mut Plotno, z: &Poza) {
        if self.pudel() {
            self.mankiety(p, z, false);
        }
    }
    fn uklad_glowy(&self, z: &Poza) -> Uklad {
        Uklad { sx: if self.pudel() { 0.95 } else { 1.0 }, obrot: -9.0 * uklon(z.odruch), ..Default::default() }
    }
    fn wzor_tulowia(&self, p: &mut Plotno, z: &Poza) {
        let y = lerp(196.0, 212.0, z.sen);
        p.elipsa(124.0, y, 46.0, 22.0, self.brzuch);
        if let Some(k) = self.czaprak {
            // Leży na grzbiecie, a siedzącemu psu zjeżdża na plecy.
            let ((x, y), (rx, ry)) = (lerp_p(lerp_p((96., 141.), (76., 160.), z.siad), (88., 164.), z.sen), lerp_p(lerp_p((46., 24.), (32., 38.), z.siad), (56., 19.), z.sen));
            p.elipsa(x, y, rx, ry, k);
        }
        if let Some(k) = self.kropki {
            for (x, y, r) in [(78., 160., 6.), (96., 149., 5.), (92., 171., 6.5), (111., 163., 5.), (74., 180., 4.5), (107., 184., 5.), (131., 160., 4.5), (86., 192., 4.), (138., 182., 5.), (122., 178., 3.5), (120., 199., 4.5)] {
                p.elipsa(x - 16.0 * z.sen, y + 16.0 * z.sen, r, r * 0.9, k);
            }
        }
    }
    fn wzor_glowy(&self, p: &mut Plotno, _z: &Poza) {
        match self.twarz {
            // Biała strzałka na czole rozlewa się w biały pyszczek.
            Pysk::Strzalka | Pysk::Basset => p.plama(&[(8., -50.), (15., -26.), (15., -4.), (34., 14.), (40., 34.), (8., 52.), (-24., 34.), (-18., 14.), (1., -4.), (1., -26.)], self.pysk),
            Pysk::Jasny => p.elipsa(8.0, 33.0, 29.0, 21.0, self.pysk),
            Pysk::Buldog => {
                p.plama(&[(8., -52.), (19., -30.), (17., -8.), (38., 6.), (50., 30.), (38., 54.), (8., 60.), (-22., 54.), (-34., 30.), (-22., 6.), (-1., -8.), (-3., -30.)], self.pysk);
                // Fałdki między brwiami.
                for (y, w) in [(-27.0, 7.0), (-20.0, 9.5)] {
                    p.linia(&[(8.0 - w, y - 2.5), (8.0, y + 1.0), (8.0 + w, y - 2.5)], 2.2, alfa(ciemniej(self.futro, 0.45), 0.4));
                }
            }
            Pysk::Waski => p.plama(&[(8., 4.), (16., 12.), (25., 28.), (22., 42.), (8., 50.), (-6., 42.), (-9., 28.), (0., 12.)], self.pysk),
            Pysk::Husky => {
                p.plama(&[(8., 6.), (2., -9.), (-7., -20.), (-20., -23.), (-34., -13.), (-46., 4.), (-66., 14.), (-58., 42.), (-16., 56.), (8., 58.), (32., 56.), (76., 42.), (82., 14.), (62., 4.), (50., -13.), (36., -23.), (23., -20.), (14., -9.)], self.pysk);
                p.plama(&[(8., -50.), (12., -34.), (8., -16.), (4., -34.)], alfa(self.pysk, 0.75));
            }
            Pysk::Wilczy => {
                p.elipsa(8.0, 38.0, 34.0, 20.0, self.pysk);
                for x in [-17.0, 33.0] {
                    p.elipsa(x, -13.0, 8.0, 5.0, self.pysk);
                }
                p.plama(&[(8., -56.), (44., -48.), (34., -29.), (19., -21.), (14., -4.), (21., 9.), (21., 20.), (8., 24.), (-5., 20.), (-5., 9.), (2., -4.), (-3., -21.), (-18., -29.), (-28., -48.)], pion(-12.0, self.ucho, 16.0, jasniej(self.ucho, 0.24)));
            }
        }
        if let Some(k) = self.kropki {
            for (x, y, r) in [(-6., -33., 5.5), (12., -38., 4.), (24., -26., 6.), (6., -19., 4.), (-24., -21., 4.5), (-43., 2., 5.), (-37., 36., 4.), (51., 5., 4.), (30., 39., 3.5), (46., -14., 4.5), (-14., 41., 3.)] {
                p.elipsa(x, y, r, r * 0.92, k);
            }
        }
    }
    fn miejsce_na_brwi(&self) -> bool {
        !self.pudel()
    }
    fn pyszczek(&self, p: &mut Plotno, z: &Poza) {
        if let Some(k) = self.oczy {
            kolor_oczu(p, self.oczy(), z, k);
        }
        match self.twarz {
            Pysk::Buldog => return self.fafle(p, z, 1.16),
            Pysk::Basset => {
                // Obwisła skóra pod oczami; przy zamkniętych oczach znika razem z nimi.
                if z.radosc <= 0.5 && z.sen <= 0.5 {
                    for (x, y) in self.oczy() {
                        p.linia(&[(x - 8.5, y + 15.0), (x, y + 19.0), (x + 8.5, y + 15.0)], 2.2, alfa(ciemniej(self.futro, 0.5), 0.45));
                    }
                }
                return self.fafle(p, z, 0.72);
            }
            _ => {}
        }
        usmiech(p, 8.0, 21.0, z);
        p.plama(&[(0., 13.5), (8., 11.5), (16., 13.5), (14., 19.5), (8., 23.), (2., 19.5)], CIEMNY);
        p.elipsa(5.5, 14.8, 2.8, 1.6, alfa(0xFFFFFF, 0.75));
    }
    fn uszy_tyl(&self, p: &mut Plotno, z: &Poza) {
        let Uszy::Stojace(sz, wys) = self.uszy else { return };
        let maj = (z.czas * 1.8).sin() * 1.5 + (z.krok * std::f32::consts::TAU * 2.0).cos() * 5.0 * z.ruch + (z.czas * 12.0).sin() * 3.0 * z.radosc;
        for (x, s) in [(-33.0, 1.0), (39.0, -1.0)] {
            p.grupa(|p| {
                p.przesun(x, -26.0);
                p.skaluj(s, 1.0, 0.0, 0.0);
                p.obroc(maj * s - 6.0 - 34.0 * z.smutek * (1.0 - 0.6 * z.sen) - 28.0 * z.zlosc, 0.0, 0.0);
                p.skaluj(sz, wys, 0.0, 0.0);
                p.plama(&[(-14., 14.), (-19., -8.), (-16., -32.), (-8., -43.), (3., -33.), (17., -12.), (21., 6.), (4., 16.)], pion(-42.0, ciemniej(self.ucho, 0.12), 8.0, self.ucho));
                if z.tyl < 0.5 {
                    p.plama(&[(-8., 8.), (-12., -8.), (-10., -24.), (-5., -31.), (2., -23.), (10., -8.), (12., 6.)], 0xF6C6B4);
                }
            });
        }
    }
    fn uszy_przod(&self, p: &mut Plotno, z: &Poza) {
        if self.pudel() {
            self.loki_glowy(p, z);
        }
        let Uszy::Wiszace(dl) = self.uszy else { return };
        let b = self.ucho;
        let maj = (z.czas * 1.7).sin() * 2.0 + (z.krok * std::f32::consts::TAU * 2.0).cos() * 7.0 * z.ruch;
        // Długie ucho basseta nie może wejść na oko.
        for (x, s) in [(-34.0, 1.0), (if dl > 1.5 { 46.0 } else { 38.0 }, -1.0)] {
            p.grupa(|p| {
                p.przesun(x, -34.0);
                p.skaluj(s, 1.0, 0.0, 0.0);
                p.obroc(maj * s + 6.0, 0.0, 0.0);
                p.skaluj(1.0, dl, 0.0, 0.0);
                p.plama(&[(8., -8.), (12., 4.), (0., 22.), (-8., 46.), (-22., 50.), (-30., 34.), (-24., 8.), (-10., -8.)], pion(-8.0, b, 50.0, ciemniej(b, 0.25)));
                p.linia(&[(-16., 10.), (-21., 28.), (-18., 40.)], 3.0, alfa(jasniej(b, 0.5), 0.35));
            });
        }
    }
}

impl Zwierzak {
    /// Fałdy pyska zwisające po obu stronach nosa; `w` = jak ciężkie.
    fn fafle(&self, p: &mut Plotno, z: &Poza, w: f32) {
        let buldog = self.twarz == Pysk::Buldog;
        let k = |dx: f32, s: f32| 8.0 + s * dx * w;
        let zwis = (z.krok * std::f32::consts::TAU * 2.0).sin() * 1.6 * z.ruch;
        let (dol, otwarte) = (24.0 + 24.0 * w + zwis, z.pysk.max(z.radosc * 0.75));
        // Broda i otwarta buzia wystają spod fafli.
        if buldog {
            p.elipsa(8.0, 44.0 + 5.0 * otwarte, 17.0, 12.0, ciemniej(self.pysk, 0.1));
        }
        if otwarte > 0.05 {
            let h = 6.0 + 13.0 * otwarte;
            let buzia = elipsa(8.0, dol - 12.0 + h * 0.5, 9.5, h * 0.5 + 3.0).unwrap();
            p.wypelnij(&buzia, 0x8C3044);
            p.przytnij(&buzia, |p| p.elipsa(8.0, dol - 9.0 + h, 7.5, 6.5, 0xFF8E97));
        }
        for s in [-1.0, 1.0] {
            let fafel = [(k(-1.0, s), 19.0), (k(14.0, s), 18.0), (k(25.0, s), 27.0), (k(27.0, s), dol - 9.0), (k(18.0, s), dol), (k(7.0, s), dol - 6.0), (k(0.0, s), dol - 14.0)];
            p.plama(&fafel, pion(18.0, jasniej(self.pysk, 0.2), dol, ciemniej(self.pysk, 0.07)));
            p.linia(&fafel[2..], 2.6, alfa(CIEMNY, 0.8));
            for (dx, y) in [(11.0, 30.0), (17.0, 33.0), (12.0, 36.5)] {
                p.elipsa(k(dx, s), y, 1.3, 1.3, alfa(ciemniej(self.pysk, 0.6), 0.55));
            }
        }
        if buldog && otwarte < 0.3 {
            for s in [-1.0, 1.0] {
                p.plama(&[(k(4.0, s), 43.0 + zwis), (k(6.8, s), 34.0 + zwis), (k(10.2, s), 44.5 + zwis)], 0xFFFFFF);
                p.linia(&[(k(4.0, s), 42.5 + zwis), (k(6.8, s), 34.5 + zwis), (k(10.2, s), 44.0 + zwis)], 1.8, alfa(CIEMNY, 0.8));
            }
        }
        p.linia(&[(8.0, 20.0), (8.0, dol - 14.0)], 2.4, CIEMNY);
        let (nx, ny) = if buldog { (11.5, 7.0) } else { (9.0, 6.0) };
        p.plama(&[(8.0 - nx, 13.0), (8.0, 12.5 - ny * 0.4), (8.0 + nx, 13.0), (8.0 + nx * 0.72, 14.5 + ny * 0.8), (8.0, 15.5 + ny), (8.0 - nx * 0.72, 14.5 + ny * 0.8)], CIEMNY);
        p.elipsa(5.0, 13.6, 3.2, 1.6, alfa(0xFFFFFF, 0.75));
    }
    /// Uszy z loczków zwisają falą, na nich siedzi czub.
    fn loki_glowy(&self, p: &mut Plotno, z: &Poza) {
        // Prawe ucho dalej od środka, bo twarz jest przesunięta w prawo.
        for (x, s) in [(-39.0, 1.0), (50.0, -1.0)] {
            p.grupa(|p| {
                p.przesun(x, -22.0);
                p.skaluj(s, 1.0, 0.0, 0.0);
                p.obroc(4.0 - 8.0 * z.zlosc, 0.0, 0.0);
                let ucho = [(1., 0., 10.), (-7., 12., 10.), (-5., 24., 10.), (-16., 23., 10.), (-18., 36., 9.), (-4., 37., 10.), (-6., 49., 10.), (-17., 48., 10.), (-12., 36., 12.)].map(|(x, y, r): (f32, f32, f32)| {
                    let fala = (z.czas * 1.7 - y * 0.03).sin() * 1.6 + (z.krok * std::f32::consts::TAU * 2.0 - y * 0.03).cos() * 6.0 * z.ruch;
                    (x + fala * s * y / 50.0, y, r)
                });
                loczki(p, &ucho, self.ucho);
            });
        }
        if z.stroj.czapka {
            // Spod czapki wystaje tylko grzywka.
            loczki(p, &[(-34., -25., 9.), (40., -24., 9.), (-19., -24., 8.), (25., -23., 8.), (-4., -24., 8.), (11., -24., 8.)], self.koniec_ogona);
            return;
        }
        let maj = (z.czas * 2.0).sin() * 0.8 + (z.krok * std::f32::consts::TAU).sin() * 2.5 * z.ruch;
        let czub = [(-33., -29., 11.), (39., -29., 11.), (-32., -45., 12.), (38., -45., 12.), (-17., -58., 13.), (23., -58., 13.), (3., -64., 13.), (-20., -34., 12.), (26., -34., 12.), (-10., -46., 15.), (16., -46., 15.), (3., -34., 12.)]
            .map(|(x, y, r): (f32, f32, f32)| (x + maj * (-y - 30.0) / 34.0, y, r));
        loczki(p, &czub, self.koniec_ogona);
    }

    /// Puchate mankiety nad stopami; miejsca stóp takie jak w `szkielet::cialo`.
    fn mankiety(&self, p: &mut Plotno, z: &Poza, dalsze: bool) {
        let poza3 = |[a, b, c]: [P; 3]| lerp_p(lerp_p(a, b, z.siad), c, z.sen);
        let c = STOI.ku(&UKLON, uklon(z.odruch));
        let (t, d) = (c.tyl[dalsze as usize], c.przod[dalsze as usize]);
        let (tyl, przod) = if dalsze {
            (([t.0, (106., 192.), (84., 196.)], [t.1, (116., 204.), (90., 205.)], TYL_D), ([d.0, (139., 172.), (136., 194.)], [d.1, (149., 204.), (166., 205.)], PRZOD_D))
        } else {
            (([t.0, (86., 190.), (66., 196.)], [t.1, (97., 205.), (72., 206.)], TYL_B), ([d.0, (122., 172.), (122., 196.)], [d.1, (127., 205.), (144., 206.)], PRZOD_B))
        };
        for ((biodro, stopa, nr), ubrana, r) in [
            (tyl, z.stroj.spodenki || z.stroj.buty, 1.0),
            // Przednie łapki śpiącego psa są pod głową.
            (przod, z.stroj.kurtka || z.stroj.rekawiczki, 1.0 - z.sen),
        ] {
            if ubrana || r < 0.05 {
                continue;
            }
            let (b, s, (dx, dy)) = (poza3(biodro), poza3(stopa), wymach(z, nr));
            let s = (s.0 + dx, s.1 + dy);
            let (x, y) = lerp_p(s, b, 0.42);
            let k = if dalsze { ciemniej(self.koniec_ogona, 0.18) } else { self.koniec_ogona };
            loczki(p, &[(-9., 0., 7.), (9., 0., 7.), (-5., -5., 7.), (5., -5., 7.), (-4., 4., 7.), (4., 4., 7.)].map(|(dx, dy, w)| (x + dx * r, y + dy * r, w * r)), k);
        }
    }
}

/// Puszyste futro: kule cieniowane osobno, więc wyglądają jak loczki. (x, y, promień)
fn loczki(p: &mut Plotno, kule: &[(f32, f32, f32)], k: u32) {
    for &(x, y, r) in kule {
        p.elipsa(x, y, r, r, promien((x - r * 0.25, y - r * 0.35), r * 1.35, jasniej(k, 0.3), ciemniej(k, 0.10)));
    }
    for &(x, y, r) in kule {
        let w = |a: f32, d: f32| (x + a.cos() * r * d, y + a.sin() * r * d);
        p.linia(&[w(0.6, 0.62), w(1.7, 0.62), w(2.9, 0.5), w(4.2, 0.3)], 1.7, alfa(ciemniej(k, 0.45), 0.28));
    }
}

/// Kolorowa tęczówka na otwartym oku; wołać z `pyszczek`.
pub fn kolor_oczu(p: &mut Plotno, oczy: [P; 2], z: &Poza, k: u32) {
    if z.radosc > 0.5 || z.sen > 0.5 || z.mrug > 0.7 {
        return;
    }
    for (x, y) in oczy {
        p.grupa(|p| {
            p.skaluj(1.0, 1.0 - z.mrug * 0.8, x, y + 4.0);
            p.elipsa(x, y + 1.0, 8.8, 10.8, pion(y - 9.0, ciemniej(k, 0.35), y + 10.0, jasniej(k, 0.35)));
            p.elipsa(x + z.patrz.0, y + z.patrz.1, 4.6, 6.2, CIEMNY);
            p.elipsa(x - 3.2 + z.patrz.0, y - 5.0 + z.patrz.1, 4.4, 5.0, 0xFFFFFF);
            p.elipsa(x + 4.2, y + 5.4, 2.4, 2.4, alfa(0xFFFFFF, 0.9));
        });
    }
}

/// Kość na szyldzie budy.
fn kostka(p: &mut Plotno, x: f32, y: f32, s: f32, k: u32) {
    p.linia(&[(x - 11.0 * s, y), (x + 11.0 * s, y)], 7.0 * s, k);
    for (dx, dy) in [(-13., -4.5), (-13., 4.5), (13., -4.5), (13., 4.5)] {
        p.elipsa(x + dx * s, y + dy * s, 5.5 * s, 5.5 * s, k);
    }
}

/// Odmiany do wyboru w oknie; pierwsza jest domyślna.
pub const ODMIANY: &[super::Odmiana] = &[
    ("Kundelek", &KUNDELEK),
    (
        "Husky",
        &Zwierzak {
            futro: 0x737D8F,
            lapki: 0xF8F6F3,
            brzuch: 0xFBF8F4,
            pysk: 0xFFFCF7,
            ucho: 0x626B7C,
            koniec_ogona: 0xFBF8F4,
            uszy: Uszy::Stojace(0.95, 1.0),
            ogon: Ogon::Zawiniety,
            twarz: Pysk::Husky,
            oczy: Some(0x4FA8E8),
            ..KUNDELEK
        },
    ),
    (
        "Dalmatyńczyk",
        &Zwierzak {
            futro: 0xFCF9F5,
            lapki: 0xFFFCF8,
            brzuch: 0xFFFFFF,
            pysk: 0xFFFFFF,
            ucho: 0x4A424C,
            koniec_ogona: 0xFCF9F5,
            ogon: Ogon::Prosty(14.0),
            twarz: Pysk::Jasny,
            kropki: Some(0x4A424C),
            ..KUNDELEK
        },
    ),
    (
        "Owczarek niemiecki",
        &Zwierzak {
            futro: 0xDDA062,
            lapki: 0xE8B478,
            brzuch: 0xEFC48D,
            pysk: 0xF6D7A8,
            ucho: 0x564850,
            koniec_ogona: 0xDDA062,
            uszy: Uszy::Stojace(1.05, 1.22),
            ogon: Ogon::Pioro,
            twarz: Pysk::Wilczy,
            czaprak: Some(0x564850),
            ..KUNDELEK
        },
    ),
    (
        "Labrador",
        &Zwierzak {
            futro: 0x96634A,
            lapki: 0x8C5B43,
            brzuch: 0xA6735A,
            pysk: 0xB38268,
            ucho: 0x7C4D3A,
            koniec_ogona: 0x96634A,
            uszy: Uszy::Wiszace(0.88),
            ogon: Ogon::Prosty(20.0),
            twarz: Pysk::Jasny,
            ..KUNDELEK
        },
    ),
    (
        "Golden retriever",
        &Zwierzak {
            futro: 0xF3CB87,
            lapki: 0xF7D69B,
            brzuch: 0xFCE8BE,
            pysk: 0xFCE8C2,
            ucho: 0xDFA75C,
            koniec_ogona: 0xFCE3B0,
            uszy: Uszy::Wiszace(1.14),
            ogon: Ogon::Pioro,
            twarz: Pysk::Jasny,
            ..KUNDELEK
        },
    ),
    (
        "Corgi",
        &Zwierzak {
            futro: 0xEE9C50,
            lapki: 0xFFFAF2,
            brzuch: 0xFFFAF2,
            pysk: 0xFFFAF2,
            ucho: 0xE08C42,
            koniec_ogona: 0xFFFAF2,
            uszy: Uszy::Stojace(1.2, 1.12),
            ogon: Ogon::Kikut,
            ..KUNDELEK
        },
    ),
    (
        "Pudel",
        &Zwierzak {
            futro: 0xEBA880,
            lapki: 0xEDAE87,
            brzuch: 0xF7C4A2,
            pysk: 0xFBD9C0,
            ucho: 0xDD946B,
            koniec_ogona: 0xF7C4A2,
            uszy: Uszy::Kudlate,
            ogon: Ogon::Pompon,
            twarz: Pysk::Waski,
            ..KUNDELEK
        },
    ),
    (
        "Buldog",
        &Zwierzak {
            futro: 0xE3B184,
            lapki: 0xFFF6EA,
            brzuch: 0xFFF6EA,
            pysk: 0xFFF3E4,
            ucho: 0xC98F62,
            koniec_ogona: 0xE3B184,
            uszy: Uszy::Wiszace(0.52),
            ogon: Ogon::Kikut,
            twarz: Pysk::Buldog,
            ..KUNDELEK
        },
    ),
    (
        "Basset",
        &Zwierzak {
            futro: 0xCF8A55,
            lapki: 0xFFF8EE,
            brzuch: 0xFFF8EE,
            pysk: 0xFFF6EA,
            ucho: 0xA8653C,
            koniec_ogona: 0xFFF8EE,
            uszy: Uszy::Wiszace(1.72),
            ogon: Ogon::Prosty(14.0),
            twarz: Pysk::Basset,
            czaprak: Some(0x564850),
            ..KUNDELEK
        },
    ),
];

const KUNDELEK: Zwierzak = Zwierzak {
    futro: 0xF2B36B,
    lapki: 0xFFEBCF,
    brzuch: 0xFFEBCF,
    pysk: 0xFFF4E2,
    ucho: 0xB9713F,
    koniec_ogona: 0xFFEBCF,
    uszy: Uszy::Wiszace(1.0),
    ogon: Ogon::Prosty(17.0),
    twarz: Pysk::Strzalka,
    czaprak: None,
    kropki: None,
    oczy: None,
};

/// Tylko dla `examples/animacja.rs`, które rysuje pieska jako `&Zwierzak`; usunąć, gdy przejdzie na `ODMIANY[0].1`.
#[allow(non_upper_case_globals)]
pub const Zwierzak: Zwierzak = KUNDELEK;

use super::{
    kot,
    panda::gladko,
    pandka::{ogon_w_prazki, poduszki},
};
use crate::{plotno::*, ptak::gorka, szkielet::*, tyl::Je};
use std::f32::consts::TAU;

const CZERN: u32 = 0x3E3540;

pub struct Zwierzak {
    futro: u32,
    lapki: u32,
    brzuch: u32,
    /// Twarz: jasna z łatami na oczach (katta) albo cała czarna.
    twarz: u32,
    /// Okolice nosa; na czarnej twarzy jaśniejsze, żeby było widać uśmiech.
    pysk: u32,
    czepek: Option<u32>,
    ucho: u32,
    w_uchu: u32,
    male_uszy: bool,
    /// Puszysta kryza wokół głowy.
    kryza: Option<u32>,
    ogon: u32,
    prazki: Option<u32>,
    gruby: f32,
    /// Jasne siodło na grzbiecie.
    siodlo: Option<u32>,
    /// Łaty na barku i udzie.
    laty: Option<u32>,
    tecza: u32,
}
const KATTA: Zwierzak = Zwierzak {
    futro: 0xB9AEB2,
    lapki: 0xA79BA1,
    brzuch: 0xFBF6F1,
    twarz: 0xFFFBF5,
    pysk: 0x6A5C66,
    czepek: Some(0x7D717A),
    ucho: 0xFBF6F1,
    w_uchu: 0xC9B4B6,
    male_uszy: false,
    kryza: None,
    ogon: 0xFBF6F1,
    prazki: Some(CZERN),
    gruby: 10.5,
    siodlo: None,
    laty: None,
    tecza: 0xF58A1F,
};
const WARI: Zwierzak = Zwierzak {
    futro: 0x453C48,
    lapki: 0x3A323E,
    brzuch: 0x5A505D,
    twarz: CZERN,
    pysk: 0x8B7E88,
    czepek: None,
    ucho: 0xFFFBF5,
    w_uchu: 0xDCD2D2,
    kryza: Some(0xFFFBF5),
    ogon: 0x453C48,
    prazki: None,
    gruby: 14.0,
    siodlo: Some(0xFFFBF5),
    tecza: 0xF7BE34,
    ..KATTA
};
const WARI_RUDY: Zwierzak = Zwierzak { futro: 0xC9572C, brzuch: 0x5B3A3C, ucho: 0xD9683A, w_uchu: 0x9A3E27, kryza: Some(0xE07A44), siodlo: None, ..WARI };
const SIFAKA: Zwierzak = Zwierzak {
    futro: 0xFFF8EE,
    lapki: 0x9B5445,
    brzuch: 0xFFFFFF,
    twarz: CZERN,
    pysk: 0x8B7E88,
    czepek: None,
    ucho: 0x574B57,
    w_uchu: CZERN,
    male_uszy: true,
    ogon: 0xFFF8EE,
    prazki: None,
    gruby: 11.0,
    laty: Some(0x9B5445),
    tecza: 0xF7C93C,
    ..KATTA
};

impl Postac for Zwierzak {
    fn futro(&self) -> u32 {
        self.futro
    }
    fn lapki(&self) -> u32 {
        self.lapki
    }
    fn ogon(&self, p: &mut Plotno, z: &Poza) {
        // Bardzo długi ogon w kształcie znaku zapytania; we śnie leży łukiem za grzbietem.
        let mut os = miedzy(
            &[(8., 4.), (-12., 10.), (-29., 3.), (-38., -20.), (-34., -50.), (-25., -78.), (-20., -102.), (-23., -122.), (-37., -133.)],
            &[(10., 2.), (-8., 6.), (-23., 2.), (-31., -11.), (-26., -29.), (-10., -41.), (12., -47.), (36., -46.), (58., -38.)],
            z.sen.max(z.smutek * 0.8),
        );
        for (i, q) in os.iter_mut().enumerate() {
            let i = i as f32;
            let fala = (z.czas * 2.0 - i * 0.6).sin() * 0.5 + (z.czas * 7.0 - i * 0.7).sin() * 0.7 * z.radosc.max(z.zlosc) + (z.krok * TAU - i * 0.6).sin() * 0.6 * z.ruch;
            q.0 += fala * i * (1.0 - 0.85 * z.sen);
        }
        let g = self.gruby;
        let w = [g * 0.7, g * 0.9, g, g, g, g, g, g * 0.9, g * 0.7];
        let k = self.prazki.unwrap_or(self.ogon);
        let miejsca = [0.7, 1.5, 2.2, 2.8, 3.35, 3.9, 4.45, 5.0, 5.55, 6.15, 6.8, 7.5];
        ogon_w_prazki(p, &os, &w, self.ogon, if self.prazki.is_some() { &miejsca } else { &[] }, 8.0, k);
    }
    fn wzor_tulowia(&self, p: &mut Plotno, z: &Poza) {
        let miejsce = |stoi: P, siedzi: P, spi: P, slupek: P| lerp_p(lerp_p(lerp_p(stoi, siedzi, z.siad), spi, z.sen), slupek, z.slupek);
        if let Some(k) = self.siodlo {
            let (x, y) = miejsce((84., 158.), (86., 176.), (80., 176.), (84., 170.));
            p.elipsa(x, y, 27.0, 26.0, k);
        }
        if let Some(k) = self.laty {
            for (x, y) in [miejsce((78., 180.), (88., 192.), (66., 192.), (94., 196.)), miejsce((124., 172.), (120., 166.), (118., 192.), (100., 146.))] {
                p.elipsa(x, y, 19.0, 21.0, k);
            }
        }
        let (x, y) = miejsce((136., 188.), (136., 188.), (122., 213.), (120., 178.));
        p.elipsa(x, y, 31.0, lerp(33.0, 20.0, z.sen), self.brzuch);
    }
    fn na_tulowiu(&self, p: &mut Plotno, z: &Poza) {
        // To samo na grzbiecie: jasne siodło do samej krawędzi.
        if let (Some(k), false) = (self.siodlo, z.stroj.spodenki) {
            let stoi = miedzy(&[(65., 167.), (72., 150.), (88., 142.)], &[(71., 184.), (75., 164.), (88., 148.)], z.siad);
            p.linia(&miedzy(&miedzy(&stoi, &[(53., 172.), (62., 166.), (78., 160.)], z.sen), &[(81., 180.), (83., 153.), (90., 138.)], z.slupek), 3.0, k);
        }
    }
    fn uszy_tyl(&self, p: &mut Plotno, z: &Poza) {
        let maj = (z.czas * 1.8).sin() * 1.5 + (z.krok * TAU * 2.0).cos() * 5.0 * z.ruch + (z.czas * 12.0).sin() * 3.5 * z.radosc;
        for (x, s) in [(-38.0, 1.0), (46.0, -1.0)] {
            p.grupa(|p| {
                p.przesun(x, -22.0);
                p.skaluj(s, 1.0, 0.0, 0.0);
                if self.male_uszy {
                    // Sifaka: krótkie uszka z boku głowy, ledwo wystają z futra.
                    p.przesun(-8.0, 9.0);
                    p.obroc(-22.0, 0.0, 0.0);
                    p.skaluj(0.85, 0.6, 0.0, 0.0);
                }
                p.obroc(maj * s - 22.0 - 26.0 * z.smutek * (1.0 - 0.6 * z.sen) - 24.0 * z.zlosc, 0.0, 0.0);
                p.plama(&[(-17., 14.), (-20., -6.), (-13., -26.), (0., -36.), (12., -24.), (18., -5.), (17., 14.)], pion(-34.0, self.ucho, 8.0, ciemniej(self.ucho, 0.1)));
                if z.tyl < 0.5 {
                    p.plama(&[(-9., 12.), (-11., -5.), (-6., -18.), (0., -23.), (6., -15.), (10., -2.), (9., 12.)], self.w_uchu);
                }
            });
            // Kryza: kłębki futra od ucha po brodę.
            if let Some(k) = self.kryza {
                for (i, (kx, ky, r)) in [(47., -14., 15.), (53., 3., 15.), (52., 20., 15.), (43., 35., 14.), (26., 44., 12.)].into_iter().enumerate() {
                    let drga = (z.czas * 2.0 + i as f32).sin() * 0.7;
                    p.elipsa(-s * (kx + drga), ky, r, r, if i % 2 == 0 { ciemniej(k, 0.07) } else { k });
                }
            }
        }
    }
    fn wzor_glowy(&self, p: &mut Plotno, z: &Poza) {
        if let Some(k) = self.czepek {
            p.plama(&[(-60., -10.), (-34., -24.), (-10., -27.), (8., -12.), (26., -27.), (50., -24.), (70., -10.), (60., -60.), (-50., -60.)], k);
        }
        if let Some(k) = self.kryza {
            // Futro kryzy zachodzi na policzki.
            p.plama(&[(-60., -14.), (-42., -8.), (-34., 16.), (-16., 36.), (8., 41.), (32., 36.), (50., 16.), (58., -8.), (76., -14.), (76., 60.), (-60., 60.)], k);
        }
        let czarna = self.twarz == CZERN;
        let twarz: [P; 10] = if czarna {
            [(8., -14.), (-10., -20.), (-31., -10.), (-36., 10.), (-22., 30.), (8., 42.), (38., 30.), (52., 10.), (47., -10.), (26., -20.)]
        } else {
            [(8., -6.), (-10., -20.), (-34., -16.), (-46., 8.), (-36., 36.), (8., 52.), (52., 36.), (62., 8.), (50., -16.), (26., -20.)]
        };
        p.plama(&twarz, self.twarz);
        if !czarna {
            for (x, y) in self.oczy() {
                let s = if x < 8.0 { 1.0 } else { -1.0 };
                p.plama(&[(x - 3.0 * s, y - 20.0), (x + 12.0 * s, y - 9.0), (x + 13.5 * s, y + 7.0), (x + 4.0 * s, y + 20.0), (x - 9.0 * s, y + 16.0), (x - 17.5 * s, y + 1.0), (x - 14.0 * s, y - 12.0)], CZERN);
            }
        }
        p.elipsa(8.0 + z.patrz.0 * 2.0, if czarna { 24.0 } else { 14.0 } + z.patrz.1 * 1.5, if czarna { 15.5 } else { 9.0 }, if czarna { 13.0 } else { 9.0 }, self.pysk);
    }
    fn kolor_powieki(&self) -> Option<u32> {
        Some(CZERN)
    }
    fn pyszczek(&self, p: &mut Plotno, z: &Poza) {
        kot::oczy(p, self.oczy(), z, [self.tecza; 2], 0xFFF3DC, if self.twarz == CZERN { 0xFFF3DC } else { CIEMNY });
        usmiech(p, 8.0, 21.0, z);
        p.plama(&[(0.5, 13.), (8., 11.), (15.5, 13.), (13., 19.5), (8., 23.), (3., 19.5)], CIEMNY);
        p.elipsa(5.5, 14.4, 2.7, 1.5, alfa(0xFFFFFF, 0.75));
    }

    fn uszy_przod(&self, p: &mut Plotno, _z: &Poza) {
        // Zakrywa ciemny włosek na styku głowy z kryzą.
        if let Some(k) = self.kryza {
            p.linia(&[(-51., -14.), (-54., -4.), (-48., 26.), (-25., 43.), (0., 46.), (24., 43.), (47., 26.), (53., -4.), (50., -14.)], 3.5, k);
        }
    }
    fn efekty(&self, p: &mut Plotno, z: &Poza) {
        poduszki(p, z, 0x6A5C66);
        // Słońce, do którego lemur wystawia brzuszek.
        let s = gladko(z.odruch, 0.05, 0.2) - gladko(z.odruch, 0.86, 0.98);
        if s > 0.02 {
            p.grupa(|p| {
                super::renifer::bez_ruchu(p, self, z);
                p.przesun(217.0, 24.0);
                p.skaluj(s, s, 0.0, 0.0);
                p.obroc(z.odruch * 100.0, 0.0, 0.0);
                for i in 0..8 {
                    let (sn, c) = (i as f32 / 8.0 * TAU).sin_cos();
                    let dl = 22.0 + 2.0 * (z.odruch * 40.0 + i as f32 * 1.6).sin();
                    p.linia(&[(c * 18.0, sn * 18.0), (c * dl, sn * dl)], 5.0, 0xFFC93C);
                }
                p.elipsa(0.0, 0.0, 13.5, 13.5, promien((-4.0, -5.0), 20.0, 0xFFE68A, 0xFFBE2E));
            });
        }
    }
    fn odruch(&self) -> (&'static str, f32) {
        ("Opala brzuszek", 3.4)
    }
    fn ruch_odruchu(&self, k: f32, z: &mut Poza) -> Uklad {
        // Siada do słońca, rozkłada łapki i kołysze się z błogą miną.
        let stoi = gladko(k, 0.04, 0.14) - gladko(k, 0.9, 0.97);
        let slonce = gladko(k, 0.14, 0.24) - gladko(k, 0.84, 0.92);
        z.slupek = stoi;
        z.lapki = (slonce * (0.92 + 0.08 * (k * 22.0).sin()), slonce * (0.92 - 0.08 * (k * 22.0).sin()));
        z.radosc = gladko(k, 0.26, 0.3) - gladko(k, 0.84, 0.88);
        z.patrz = (0.9 * stoi, -0.9 * stoi);
        Uklad { obrot: 4.0 * (k * 22.0).sin() * slonce, sy: 1.0 - 0.1 * gorka(k, 0.0, 0.08) + 0.04 * slonce, ..Default::default() }
    }

    fn sztuczka(&self) -> (&'static str, f32) {
        ("Skacze bokiem", 3.2)
    }
    fn calosc(&self, p: &mut Plotno, z: &Poza) -> bool {
        let t = z.trik;
        if t <= 0.0 {
            return false;
        }
        // Taniec sifaki: na dwóch łapkach, z rękami w górze, trzy susy w prawo i trzy z powrotem.
        let zwykle = 1.0 - gladko(t, 0.0, 0.08) + gladko(t, 0.92, 1.0);
        let tanczy = gladko(t, 0.02, 0.12) - gladko(t, 0.88, 0.97);
        let sus = ((t - 0.14) / 0.72).clamp(0.0, 1.0) * 6.0;
        let (nr, u) = (sus.floor(), sus.fract());
        let gdzie = |n: f32| -30.0 + 20.0 * (if n > 3.0 { 6.0 - n } else { n });
        let kier = if nr < 3.0 { 1.0 } else { -1.0 };
        let x = lerp(gdzie(nr), gdzie((nr + 1.0).min(6.0)), gladko(u, 0.12, 0.88));
        let lot = (gladko(u, 0.08, 0.5) - gladko(u, 0.5, 0.92)) * tanczy;
        let laduje = if (0.01..5.99).contains(&sus) { gorka(u, 0.0, 0.16) + gorka(u, 0.86, 1.0) } else { 0.0 };
        let mniej = 1.0 - 0.22 * tanczy;
        p.przesun(x * tanczy, -34.0 * lot);
        p.skaluj(mniej * (1.0 + 0.07 * laduje - 0.04 * lot), mniej * (1.0 - 0.1 * laduje + 0.05 * lot), OS, ZIEMIA);
        p.obroc(9.0 * kier * lot, OS, 190.0);
        let macha = (sus * TAU / 2.0).sin() * 0.25;
        rysuj(
            p,
            self,
            &Poza {
                trik: 0.0,
                ruch: 0.0,
                slupek: z.slupek.max(tanczy),
                lapki: (tanczy * (0.75 + macha), tanczy * (0.75 - macha)),
                sen: z.sen * zwykle,
                smutek: z.smutek * zwykle,
                zlosc: z.zlosc * zwykle,
                radosc: (z.radosc * zwykle).max(gladko(t, 0.4, 0.44) - gladko(t, 0.92, 0.96)),
                patrz: lerp_p(z.patrz, (0.9 * kier, 0.0), tanczy),
                ..*z
            },
        );
        true
    }

    fn je_popcorn(&self) -> Je {
        Je::Lapka
    }
    fn tyl_tulowia(&self, p: &mut Plotno, _z: &Poza) {
        if let Some(k) = self.siodlo {
            p.plama(&[(110., 146.), (134., 152.), (158., 176.), (156., 212.), (110., 216.), (64., 212.), (62., 176.), (86., 152.)], k);
        } else if self.laty.is_none() {
            // Ciemniejszy pas wzdłuż grzbietu.
            p.plama(&[(110., 112.), (124., 132.), (121., 172.), (110., 206.), (99., 172.), (96., 132.)], alfa(ciemniej(self.futro, 0.4), 0.35));
        }
        if let Some(k) = self.laty {
            for (x, y) in [(76., 146.), (144., 146.), (72., 192.), (148., 192.)] {
                p.elipsa(x, y, 17.0, 21.0, k);
            }
        }
    }
    fn tyl_glowy(&self, p: &mut Plotno, _z: &Poza) {
        if let Some(k) = self.czepek {
            p.plama(&[(-40., -52.), (40., -52.), (44., -24.), (24., -6.), (12., 14.), (0., 36.), (-12., 14.), (-24., -6.), (-44., -24.)], k);
        }
        if let Some(k) = self.kryza {
            // Kryza schodzi się na karku.
            p.plama(&[(-34., 52.), (-22., 34.), (0., 27.), (22., 34.), (34., 52.)], k);
        }
    }
    fn tyl_uszu(&self, p: &mut Plotno, _z: &Poza) {
        // Rudy wari: szeroka jasna łata na karku o miękkich brzegach, na wierzchu kryzy.
        if self.kryza.is_some() && self.siodlo.is_none() {
            p.skaluj(1.0, 0.34, 0.0, 33.0);
            p.elipsa(0.0, 33.0, 46.0, 46.0, Farba::Promien { s: (0.0, 33.0), r: 46.0, c0: kolor(0xFFEBD6, 1.0), c1: kolor(0xFFEBD6, 0.0) });
        }
    }
    /// Cztery długie susy bokiem jak sifaka: łapki przy piersi, ogon w górze; potem siada, a ogon odmierza takt jak metronom.
    fn ruch_tanca(&self, b: f32, z: &mut Poza) -> Option<Uklad> {
        let (bum, bok, t) = (bum(b), na_boki(b), b.rem_euclid(8.0));
        let siada = gladko(t, 4.0, 4.5) - gladko(t, 7.2, 7.8);
        // Sus trwa jedno uderzenie: środek → prawo → środek → lewo → środek.
        let (nr, u) = (t.floor() as usize, t.fract());
        let (skad, kier): P = [(0.0, 1.0), (1.0, -1.0), (0.0, -1.0), (-1.0, 1.0)].get(nr).copied().unwrap_or((0.0, 0.0));
        let lot = (gladko(u, 0.1, 0.5) - gladko(u, 0.5, 0.92)) * kier.abs();
        let stoi = 1.0 - siada;
        z.slupek = stoi;
        z.siad = siada;
        z.lapki = (0.3 * lot, 0.3 * lot);
        (z.pysk, z.mrug) = (0.7 * lot, siada);
        z.patrz = (kier, -0.4 * lot);
        z.glowa = (-7.0 * kier * lot + 4.0 * bok * siada, lerp(9.0, 4.0, siada) * bum, -13.0 * kier * lot - 10.0 * bok * siada);
        z.merda = lerp(-14.0 - 12.0 * kier * lot, 21.0 * bok, siada);
        Some(Uklad {
            dx: 28.0 * (skad + kier * gladko(u, 0.1, 0.9)),
            lot: 30.0 * lot,
            obrot: 12.0 * kier * lot,
            sx: 1.0 + 0.07 * bum * stoi - 0.05 * lot,
            sy: 1.0 - lerp(0.12, 0.04, siada) * bum + 0.07 * lot,
        })
    }

    fn domek(&self) -> &'static str {
        "wachlarz palmy"
    }
    fn w_domku(&self) -> P {
        (-10.0, -20.0)
    }
    fn domek_tyl(&self, p: &mut Plotno, czas: f32) {
        // Ravenala, „drzewo podróżnych” z Madagaskaru: liście rosną płasko jak wachlarz.
        for i in [0, 8, 1, 7, 2, 6, 3, 5, 4] {
            let kat = (i as f32 - 4.0) * 19.0 + (czas * 1.1 + i as f32 * 0.8).sin() * 1.2;
            let k = [0x6DB56C, 0x579F63][i % 2];
            p.grupa(|p| {
                p.obroc(kat, 110.0, 176.0);
                // Boczne liście krótsze, żeby wachlarz zmieścił się na płótnie.
                p.skaluj(1.0, 1.0 - 0.006 * (kat.abs() - 20.0).max(0.0), 110.0, 176.0);
                p.linia(&[(110., 176.), (110., 100.)], 9.0, 0xA9C97A);
                p.plama(&[(110., 112.), (94., 96.), (90., 62.), (97., 28.), (110., 12.), (123., 28.), (130., 62.), (126., 96.)], pion(12.0, jasniej(k, 0.12), 112.0, ciemniej(k, 0.1)));
                p.linia(&[(110., 108.), (110., 24.)], 3.0, alfa(0xE4F2B8, 0.8));
                for y in [44., 64., 84.] {
                    for s in [-1.0, 1.0] {
                        p.linia(&[(110. + s * 5., y + 6.0), (110. + s * 15., y - 1.0)], 1.8, alfa(0x2F6B4A, 0.35));
                    }
                }
            });
        }
        p.elipsa(110.0, 142.0, 64.0, 58.0, pion(84.0, 0x3C7A58, 200.0, 0x2F5F4B));
        p.elipsa(110.0, 190.0, 58.0, 14.0, 0xC9A15C);
        p.elipsa(110.0, 187.0, 48.0, 9.0, 0xE3C37C);
    }
    fn domek_przod(&self, p: &mut Plotno, _czas: f32) {
        // Nasady liści splecione w miskę.
        let miska = plama(&[(38., 164.), (50., 180.), (80., 190.), (110., 193.), (140., 190.), (170., 180.), (182., 164.), (178., 190.), (156., 210.), (110., 217.), (64., 210.), (42., 190.)]);
        p.wypelnij(&miska, pion(164.0, 0xC6D68A, 216.0, 0x8FAE5E));
        p.przytnij(&miska, |p| {
            for i in 0..7 {
                let x = i as f32 * 22.0;
                p.linia(&[(26. + x, 160.), (50. + x, 192.), (62. + x, 222.)], 3.0, alfa(0x5E8446, 0.55));
                p.linia(&[(194. - x, 160.), (170. - x, 192.), (158. - x, 222.)], 3.0, alfa(0x5E8446, 0.55));
            }
        });
        p.linia(&[(39., 166.), (52., 181.), (80., 190.), (110., 193.), (140., 190.), (168., 181.), (181., 166.)], 6.0, 0xDDE8A8);
    }
}

/// Odmiany do wyboru w oknie; pierwsza jest domyślna.
pub const ODMIANY: &[super::Odmiana] = &[("Katta", &KATTA), ("Wari czarno-biały", &WARI), ("Wari rudy", &WARI_RUDY), ("Sifaka", &SIFAKA)];

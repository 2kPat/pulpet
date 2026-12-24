use super::tygrys::{bokobrody, gladko, lisc, ogon_kota, poduszki, pysk, uszy};
use crate::{plotno::*, szkielet::*};
use std::f32::consts::{PI, TAU};

const SKALA: u32 = 0xD9A877;
const KORA: u32 = 0x9A6B4B;
const LISCIE: [u32; 2] = [0x7DB35C, 0x5E9A52];

/// Umaszczenie: jeden rysunek, różne kolory i rozetki.
pub struct Zwierzak {
    futro: u32,
    lapki: u32,
    /// Policzki i brzuszek, potem poduszki pod nosem.
    biel: u32,
    pyszczek: u32,
    /// Obwódka rozetki i jej środek.
    plamy: u32,
    srodek: u32,
    /// Jaguar: większe rozetki z kropką w środku.
    kropki: bool,
    /// Tył i wnętrze ucha.
    ucho: [u32; 2],
    wielkosc_uszu: f32,
    /// Grubość ogona i o ile jest dłuższy.
    ogon: (f32, f32),
    /// Puszyste policzki.
    puch: bool,
    nos: u32,
    /// Tęczówki; bez nich zostają ciemne oczy ze szkieletu.
    oczy: Option<u32>,
    /// Zamknięte oczy i brwi, jasne na ciemnym futrze.
    kreska: u32,
}

const LAMPART: Zwierzak = Zwierzak {
    futro: 0xF7C873,
    lapki: 0xFAD590,
    biel: 0xFFF6E6,
    pyszczek: 0xFFF6E6,
    plamy: 0x5A3B38,
    srodek: 0xE09A4C,
    kropki: false,
    ucho: [0x5A3B38, 0xF3A8A8],
    wielkosc_uszu: 0.9,
    ogon: (13.0, 1.0),
    puch: false,
    nos: 0xD9737C,
    oczy: None,
    kreska: CIEMNY,
};
const PANTERA: Zwierzak = Zwierzak {
    futro: 0x4C4356,
    lapki: 0x584E63,
    biel: 0x675C73,
    pyszczek: 0x857A90,
    plamy: 0x352C3C,
    srodek: 0x554B60,
    ucho: [0x3E3547, 0x9A7488],
    nos: 0x3A2430,
    oczy: Some(0xC3D94E),
    kreska: 0xF3E3C8,
    ..LAMPART
};
const IRBIS: Zwierzak = Zwierzak {
    futro: 0xE3E1E6,
    lapki: 0xF1EFF2,
    biel: 0xFFFFFF,
    pyszczek: 0xFFFFFF,
    plamy: 0x6A6374,
    srodek: 0xBDB7C3,
    ucho: [0x6A6374, 0xF0B4B8],
    wielkosc_uszu: 0.76,
    ogon: (24.0, 1.22),
    puch: true,
    nos: 0xD98A94,
    oczy: Some(0x7ED0B6),
    ..LAMPART
};
const JAGUAR: Zwierzak = Zwierzak {
    futro: 0xEFA850,
    lapki: 0xF3B768,
    plamy: 0x48302F,
    srodek: 0xCB7A34,
    kropki: true,
    ucho: [0x48302F, 0xE99C98],
    ogon: (16.0, 0.86),
    oczy: Some(0xE8B93A),
    ..LAMPART
};

impl Postac for Zwierzak {
    fn futro(&self) -> u32 {
        self.futro
    }
    fn lapki(&self) -> u32 {
        self.lapki
    }
    fn ogon(&self, p: &mut Plotno, z: &Poza) {
        // Ujemny `trik` podaje `calosc`: ogon zwisa z gałęzi.
        let zwis = (-z.trik).max(0.0);
        let b = (z.czas * 2.4).sin() * 4.0;
        let o = miedzy(&ogon_kota(z), &[(8., 6.), (-8., 4.), (-20., 10.), (-26. + b * 0.3, 27.), (-24. + b * 0.7, 44.), (-15. + b, 55.), (-5. + b * 1.3, 51.)], zwis);
        let (g, dl) = self.ogon;
        let g = g + 4.0 * z.zlosc;
        let dl = lerp(dl, 1.0, zwis.max(z.sen));
        let o = o.map(|(x, y)| (x, y * dl));
        p.linia(&o, g, self.futro);
        for i in 0..8 {
            let t = 1.0 + i as f32 * 0.5;
            let k = t as usize;
            let (a, b) = (lerp_p(o[k], o[k + 1], t.fract()), lerp_p(o[k], o[k + 1], t.fract() + 0.1));
            let (dx, dy) = kierunek(a, b);
            // Cętki, a bliżej czubka obrączki.
            if i < 5 {
                let r = g * 0.24 * if i % 2 == 0 { 1.0 } else { -1.0 };
                p.elipsa(a.0 - dy * r, a.1 + dx * r, g * 0.2, g * 0.2, self.plamy);
            } else {
                let r = g / 2.0 - 2.0;
                p.linia(&[(a.0 - dy * r, a.1 + dx * r), (a.0 + dy * r, a.1 - dx * r)], 4.0, self.plamy);
            }
        }
        p.linia(&[lerp_p(o[5], o[6], 0.6), o[6]], g, self.plamy);
    }
    fn wzor_tulowia(&self, p: &mut Plotno, z: &Poza) {
        let siad = z.siad.max(z.slupek);
        p.elipsa(lerp(126.0, 130.0, z.slupek), lerp(lerp(201.0, 214.0, z.sen), 180.0, z.slupek), lerp(42.0, 26.0, z.slupek), lerp(18.0, 36.0, z.slupek), self.biel);
        let rozetki: [[P; 3]; 9] = [
            [(72., 154.), (75., 171.), (55., 178.)],
            [(89., 146.), (87., 154.), (72., 167.)],
            [(85., 163.), (90., 172.), (71., 185.)],
            [(103., 157.), (103., 164.), (88., 178.)],
            [(108., 141.), (101., 146.), (93., 163.)],
            [(68., 171.), (73., 189.), (50., 193.)],
            [(101., 175.), (106., 183.), (89., 194.)],
            [(119., 169.), (117., 158.), (105., 184.)],
            [(140., 180.), (120., 178.), (108., 170.)],
        ];
        for (i, [stoi, siedzi, spi]) in rozetki.into_iter().enumerate() {
            // Jaguar ma ich mniej, za to są większe.
            if self.kropki && [2, 4, 7, 8].contains(&i) {
                continue;
            }
            let q = lerp_p(lerp_p(stoi, siedzi, siad), spi, z.sen);
            self.rozetka(p, q, if self.kropki { 9.2 } else { 7.6 }, i as f32 * 1.9);
        }
    }
    fn za_cialem(&self, p: &mut Plotno, z: &Poza) {
        // Skrada się w tańcu: łopatki wystają nad grzbiet, każda w innym uderzeniu; pod ubraniem ich nie widać.
        let ile = z.sluchawki * (z.sen * z.ruch * 5.0).min(1.0);
        if ile < 0.05 || z.stroj.kurtka || z.stroj.spodenki {
            return;
        }
        let (bok, dol) = ((z.krok * TAU * 2.0).cos(), 160.0 - podskok(z));
        for (x, s, k) in [(97.0, -1.0, ciemniej(self.futro, 0.12)), (83.0, 1.0, self.futro)] {
            let h = ile * (17.0 + 9.0 * s * bok);
            p.plama(&[(x - 19.0, dol), (x - 11.0, dol - 7.0 - h * 0.6), (x, dol - 9.0 - h), (x + 11.0, dol - 7.0 - h * 0.6), (x + 19.0, dol)], k);
            for (dx, dy) in [(-6.0, 0.5), (1.0, 3.5), (7.0, -1.0)] {
                p.elipsa(x + dx, dol - h - dy + 2.0, 2.8, 2.2, self.plamy);
            }
        }
    }
    fn uszy_tyl(&self, p: &mut Plotno, z: &Poza) {
        uszy(p, z, self.ucho[0], self.biel, self.ucho[1], self.wielkosc_uszu);
        if self.puch {
            bokobrody(p, if z.tyl > 0.5 { ciemniej(self.futro, 0.06) } else { self.biel }, 1.0);
        }
    }
    fn wzor_glowy(&self, p: &mut Plotno, _z: &Poza) {
        for x in [-15.0, 31.0] {
            p.plama(&[(x - 10.0, -8.0), (x - 5.0, -14.0), (x + 3.0, -16.0), (x + 10.0, -10.0), (x + 5.0, -4.0), (x - 5.0, -4.0)], miks(self.biel, self.futro, 0.35));
        }
        p.plama(&[(8., 14.), (30., 24.), (48., 22.), (66., 26.), (60., 60.), (-50., 60.), (-62., 26.), (-32., 22.), (-14., 24.)], self.biel);
        // Drobne pełne cętki na czole i skroniach.
        for (x, y, r) in [(0., -39., 3.4), (12., -34., 3.0), (20., -41., 3.4), (3., -28., 2.8), (-12., -33., 3.4), (31., -33., 3.4), (16., -23., 2.5), (-24., -41., 3.2), (40., -42., 3.0), (-28., -27., 3.4), (44., -26., 3.2), (-41., -22., 3.2), (-37., -9., 3.0), (-47., -9., 2.8), (-40., 5., 2.8), (-50., 7., 3.0), (52., -13., 3.0), (52., 3., 2.6), (-46., 19., 2.4), (56., 15., 2.4)] {
            p.elipsa(x, y, r * 1.1, r, self.plamy);
        }
        poduszki(p, self.pyszczek);
    }
    fn pyszczek(&self, p: &mut Plotno, z: &Poza) {
        if let Some(tecza) = self.oczy {
            super::kot::oczy(p, self.oczy(), z, [tecza; 2], self.kreska, self.kreska);
        }
        pysk(p, z, self.nos, self.plamy);
    }

    fn sztuczka(&self) -> (&'static str, f32) {
        ("Leniuchuje na gałęzi", 4.0)
    }
    fn calosc(&self, p: &mut Plotno, z: &Poza) -> bool {
        let t = z.trik;
        if t <= 0.0 || t >= 1.0 {
            return false;
        }
        let w = gladko(0.0, 0.16, t) * (1.0 - gladko(0.86, 1.0, t));
        p.grupa(|p| {
            p.obroc((t * 14.0).sin() * 2.2 * w, 112.0, 120.0);
            let gora = 24.0 * w;
            p.grupa(|p| {
                p.przesun(0.0, -gora);
                let poza = Poza { trik: -w, sen: lerp(z.sen, 0.48, w), siad: z.siad * (1.0 - w), ruch: z.ruch * (1.0 - w), mrug: z.mrug.max(0.4 * w), ..*z };
                rysuj(p, self, &poza);
            });
            p.grupa(|p| {
                p.skaluj(w.max(0.01), w.max(0.01), 116.0, 188.0);
                galaz(p, z.czas);
            });
            // Bliższe łapki przekładają się przez gałąź i dyndają.
            let zwis = |f: f32| (z.czas * 2.2 + f).sin() * 4.0 * w;
            let s = z.siad * (1.0 - w);
            let tyl = (lerp_p(lerp_p((78., 184.), (86., 190.), s), (76., 172.), w), lerp_p(lerp_p((77., 204.), (97., 205.), s), (74. + zwis(0.0), 205.), w));
            let tyl = (tyl.0, (tyl.1.0, tyl.1.1 + wymach(z, TYL_B).1));
            let przod = (lerp_p(lerp_p((124., 180.), (122., 172.), s), (124., 172.), w), lerp_p(lerp_p((123., 204.), (127., 205.), s), (125. + zwis(1.4), 208.), w));
            lapka(p, self, tyl, false, z.stroj.spodenki.then_some(SPODENKI), z.but(TYL_B));
            lapka(p, self, przod, false, z.stroj.rekaw(), z.stroj.rekawiczki.then_some(But::Rekawiczka));
        });
        true
    }

    fn odruch(&self) -> (&'static str, f32) {
        ("Czai się i daje susa", 2.8)
    }
    fn ruch_odruchu(&self, k: f32, z: &mut Poza) -> Uklad {
        // Przywiera do ziemi, daje długiego susa do przodu i odskakuje na miejsce.
        let czai = gladko(0.0, 0.1, k) * (1.0 - gladko(0.36, 0.42, k));
        let kreci = (k * 105.0).sin() * gladko(0.16, 0.22, k) * (1.0 - gladko(0.32, 0.36, k));
        let u = ((k - 0.38) / 0.24).clamp(0.0, 1.0);
        let v = ((k - 0.7) / 0.18).clamp(0.0, 1.0);
        let (sus, hop) = ((u * PI).sin(), (v * PI).sin());
        let laduje: f32 = [0.65, 0.91].iter().map(|s| 1.0 - gladko(0.0, 0.05, (k - s).abs())).sum();
        z.sen = 0.46 * czai;
        z.patrz = (0.7 * czai, 0.5 * czai);
        z.krok = 0.24;
        z.ruch = 1.6 * sus.max(0.6 * hop);
        z.pysk = 0.8 * sus;
        z.radosc = gladko(0.64, 0.7, k);
        Uklad {
            dx: -22.0 * gladko(0.0, 0.14, k) * (1.0 - u) + 30.0 * u * (1.0 - v) + kreci * 2.0,
            lot: 46.0 * sus + 18.0 * hop,
            obrot: (-20.0 + 32.0 * u) * sus + kreci * 1.5,
            sx: 1.0 + 0.05 * czai + 0.08 * laduje,
            sy: 1.0 - 0.06 * czai - 0.11 * laduje,
        }
    }

    fn tyl_tulowia(&self, p: &mut Plotno, _z: &Poza) {
        // Jaguar ma ich mniej, za to są większe.
        let (r, rozetki): (f32, &[P]) = if self.kropki {
            (10.0, &[(110., 143.), (88., 150.), (132., 151.), (77., 171.), (101., 166.), (124., 171.), (147., 173.), (90., 188.), (113., 191.), (136., 193.)])
        } else {
            (7.8, &[(100., 138.), (120., 138.), (83., 146.), (137., 146.), (110., 153.), (92., 160.), (128., 160.), (75., 166.), (145., 166.), (110., 171.), (93., 178.), (127., 178.), (76., 184.), (144., 185.), (109., 189.), (91., 197.), (127., 197.)])
        };
        for (i, q) in rozetki.iter().enumerate() {
            self.rozetka(p, *q, r, i as f32 * 1.9);
        }
    }
    fn tyl_glowy(&self, p: &mut Plotno, _z: &Poza) {
        for (x, y) in [(0., -39.), (15., -36.), (-15., -35.), (29., -28.), (-29., -27.), (7., -26.), (-8., -23.), (20., -19.), (-21., -15.), (40., -15.), (-41., -13.), (3., -11.), (31., -5.), (-31., -1.), (15., -2.), (-14., 2.), (46., 2.), (-46., 5.), (2., 10.), (27., 11.), (-28., 14.), (40., 18.), (-41., 21.), (13., 23.), (-11., 24.), (27., 28.), (-26., 31.), (1., 36.)] {
            p.elipsa(x, y, 3.9, 3.5, self.plamy);
        }
    }
    /// Skrada się: krok i przysiad na każde uderzenie, łopatki na zmianę w górę, ogon bije; potem kładzie się, wybija takt ogonem i ziewa.
    fn ruch_tanca(&self, b: f32, z: &mut Poza) -> Option<Uklad> {
        let (bum, bok, t) = (bum(b), na_boki(b), b.rem_euclid(8.0));
        let lezy = gladko(3.6, 4.3, t) * (1.0 - gladko(7.2, 8.0, t));
        let ziewa = gladko(5.6, 6.2, t) * (1.0 - gladko(6.7, 7.2, t));
        let idzie = 1.0 - lezy;
        // Stawia łapę i zastyga do następnego uderzenia.
        let kroki = |b: f32| b.floor() + gladko(0.0, 0.7, b.fract());
        z.sen = lerp(0.3, 0.48, lezy);
        (z.ruch, z.krok) = (0.9 * idzie, (kroki(b) * 0.25).rem_euclid(1.0).max(0.001));
        (z.pysk, z.mrug) = (ziewa, lerp(0.25, 0.35 + 0.65 * ziewa, lezy));
        z.patrz = (lerp(1.0, 0.3, lezy), lerp(0.2, -0.3 * ziewa, lezy));
        z.glowa = (lerp(13.0, 3.0 * bok, lezy), lerp(2.0 + 11.0 * bum, 4.0 * bum * (1.0 - ziewa) - 3.0 * ziewa, lezy), lerp(4.0 + 5.0 * bok, 4.0 * bok - 7.0 * ziewa, lezy));
        z.merda = 26.0 * bok;
        let dx = 22.0 * (kroki(t).min(4.0) / 4.0) * (1.0 - gladko(7.0, 8.0, t)) - 11.0;
        Some(Uklad { dx, obrot: 3.0 * idzie, sx: 1.0 + 0.05 * bum * idzie, sy: 1.0 - lerp(0.13, 0.03, lezy) * bum, ..Default::default() })
    }

    fn domek(&self) -> &'static str {
        "skalna grota"
    }
    fn w_domku(&self) -> P {
        (-6.0, -7.0)
    }
    fn domek_tyl(&self, p: &mut Plotno, czas: f32) {
        // Mała akacja rośnie na skale.
        let maj = (czas * 1.1).sin() * 1.5;
        p.linia(&[(150., 76.), (152., 56.), (147. + maj * 0.4, 38.)], 6.0, KORA);
        p.linia(&[(152., 56.), (162. + maj * 0.4, 40.)], 4.5, KORA);
        for (x, y, rx, k) in [(152., 36., 33., 1), (140., 30., 24., 0), (164., 29., 22., 0)] {
            p.elipsa(x + maj, y, rx, 8.5, LISCIE[k]);
        }
        p.plama(&[(40., 212.), (36., 150.), (54., 98.), (110., 76.), (166., 98.), (184., 150.), (180., 212.)], pion(80.0, 0x4A302E, 210.0, 0x7E543E));
        p.elipsa(110.0, 204.0, 66.0, 10.0, 0xD9B064);
        for i in 0..13 {
            let x = 52.0 + i as f32 * 9.6;
            p.linia(&[(x, 207.0), (x + 7.0 * (i as f32 * 2.1).sin(), 199.0)], 2.6, 0xF1D28C);
        }
    }
    fn domek_przod(&self, p: &mut Plotno, czas: f32) {
        let skala = plama(&[(12., 206.), (12., 160.), (24., 138.), (28., 104.), (48., 84.), (62., 62.), (104., 56.), (152., 60.), (176., 80.), (192., 106.), (194., 138.), (208., 160.), (208., 206.), (196., 215.), (110., 217.), (24., 215.)]);
        let grota = plama(&[(46., 208.), (42., 154.), (56., 106.), (86., 86.), (126., 84.), (162., 104.), (178., 152.), (174., 208.), (110., 212.)]);
        p.z_otworem(&skala, &grota, pion(58.0, jasniej(SKALA, 0.22), 216.0, ciemniej(SKALA, 0.2)));
        p.obrysuj(&grota, 6.0, ciemniej(SKALA, 0.38));
        // Warstwy skały i pęknięcia.
        for l in [[(28., 118.), (40., 113.), (47., 116.)], [(17., 162.), (28., 158.), (38., 161.)], [(180., 118.), (187., 115.), (193., 118.)], [(183., 172.), (194., 168.), (205., 171.)], [(66., 72.), (86., 68.), (104., 71.)], [(14., 188.), (26., 185.), (39., 188.)]] {
            p.linia(&l, 2.8, alfa(ciemniej(SKALA, 0.5), 0.45));
        }
        for l in [[(33., 104.), (42., 95.), (52., 88.)], [(18., 152.), (22., 145.), (28., 140.)], [(70., 63.), (88., 60.), (106., 59.)], [(168., 80.), (176., 88.), (183., 97.)]] {
            p.linia(&l, 3.4, alfa(0xFFF6E4, 0.55));
        }
        // Odciski łapek przy wejściu i kępki suchej trawy.
        for (x, y) in [(27., 176.), (194., 150.)] {
            let c = alfa(ciemniej(SKALA, 0.55), 0.5);
            p.elipsa(x, y, 4.2, 3.4, c);
            for (dx, dy) in [(-4.5, -4.0), (-1.6, -6.2), (1.6, -6.2), (4.5, -4.0)] {
                p.elipsa(x + dx, y + dy, 1.5, 1.8, c);
            }
        }
        for (x, y, h) in [(20., 214., 24.), (36., 215., 16.), (186., 215., 17.), (202., 214., 26.), (58., 66., 13.), (118., 58., 10.)] {
            for (i, d) in [-0.5, -0.15, 0.2, 0.55].into_iter().enumerate() {
                let m = (czas * 1.6 + x + i as f32).sin() * 1.4;
                p.linia(&[(x + d * 6.0, y), (x + d * h * 0.5, y - h * 0.55), (x + d * h + m, y - h * (1.0 - d.abs() * 0.4))], 3.2, [0xE3BE6B, 0xC99E4E][i % 2]);
            }
        }
    }
}

impl Zwierzak {
    /// Poszarpany pierścień z cieplejszym środkiem.
    fn rozetka(&self, p: &mut Plotno, (x, y): P, r: f32, kat: f32) {
        p.elipsa(x, y, r * 0.8, r * 0.72, self.srodek);
        for i in 0..3 {
            let a = kat + i as f32 * TAU / 3.0;
            let q = |d: f32| (x + (a + d).cos() * r * 0.85, y + (a + d).sin() * r * 0.75);
            p.linia(&[q(-0.62), q(0.0), q(0.55)], r * 0.46, self.plamy);
        }
        if self.kropki {
            p.elipsa(x, y, r * 0.24, r * 0.24, self.plamy);
        }
    }
}

/// Gruba gałąź, na której leży cętkowany leniuch.
fn galaz(p: &mut Plotno, czas: f32) {
    let maj = |f: f32| (czas * 1.5 + f).sin() * 4.0;
    for (i, (x, y, kat, dl)) in [(30., 184., -62., 26.), (34., 180., -20., 24.), (204., 184., 58., 26.), (200., 180., 16., 24.)].into_iter().enumerate() {
        lisc(p, (x, y), kat + maj(i as f32), dl, LISCIE[i % 2]);
    }
    let g = plama(&[(24., 184.), (34., 177.), (76., 180.), (118., 177.), (160., 180.), (200., 177.), (210., 185.), (200., 194.), (158., 193.), (116., 196.), (74., 193.), (34., 194.)]);
    p.wypelnij(&g, pion(176.0, jasniej(KORA, 0.2), 196.0, ciemniej(KORA, 0.18)));
    for (x0, x1, y) in [(40., 66., 186.), (92., 112., 190.), (148., 190., 186.)] {
        p.linia(&[(x0, y), (lerp(x0, x1, 0.5), y + 1.2), (x1, y)], 2.0, alfa(ciemniej(KORA, 0.6), 0.4));
    }
}

/// Odmiany do wyboru w oknie; pierwsza jest domyślna.
pub const ODMIANY: &[super::Odmiana] = &[
    ("Lampart", &LAMPART),
    ("Czarna pantera", &PANTERA),
    ("Irbis śnieżny", &IRBIS),
    ("Jaguar", &JAGUAR),
];

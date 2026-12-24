use super::{lis::listek, panda::{gladko, jasne_powieki}};
use crate::{plotno::*, ptak::gorka, szkielet::*};
use std::f32::consts::TAU;

const BAMBUS: u32 = 0x8CC26B;

#[derive(Clone, Copy)]
pub struct Zwierzak {
    futro: u32,
    /// Łapki, brzuch i koniec ogona.
    ciemne: u32,
    /// Smugi od oczu do brody.
    lza: u32,
    szer_lzy: f32,
    /// Policzki, pyszczek, brwi i uszy, niżej ich cień.
    biel: u32,
    cien: u32,
    w_uchu: u32,
    prazki: u32,
    /// Pęd bambusa w sztuczce: jak wyrósł i jak wysoko siedzi na nim panda; zero poza sztuczką.
    bambus: P,
}
const HIMALAJSKA: Zwierzak = Zwierzak { futro: 0xDB7440, ciemne: 0x4E3036, lza: 0xA44E32, szer_lzy: 0.85, biel: 0xFFF9F0, cien: 0xEBD8CA, w_uchu: 0x7C4238, prazki: 0xF9CB92, bambus: (0.0, 0.0) };
const CHINSKA: Zwierzak = Zwierzak { futro: 0xB5452D, ciemne: 0x38222A, lza: 0x6B2A28, szer_lzy: 1.2, biel: 0xFBE3CC, cien: 0xDDB9A0, w_uchu: 0x56282A, prazki: 0xE59A60, bambus: (0.0, 0.0) };
const JASNA: Zwierzak = Zwierzak { futro: 0xF4D6A6, ciemne: 0xB58A68, lza: 0xDDAA74, szer_lzy: 0.85, biel: 0xFFFEFA, cien: 0xF3E4CD, w_uchu: 0xD8AE86, prazki: 0xFFF6E4, bambus: (0.0, 0.0) };

impl Postac for Zwierzak {
    fn futro(&self) -> u32 {
        self.futro
    }
    fn lapki(&self) -> u32 {
        self.ciemne
    }
    fn ogon(&self, p: &mut Plotno, z: &Poza) {
        let m = rytm(z.czas, 2.2, 9.0, z.radosc, 0.0) * lerp(3.0, 5.0, z.radosc) * (1.0 - z.sen * 0.8) + ((z.krok - 0.2) * TAU).sin() * 3.5 * z.ruch;
        p.przesun(0.0, -11.0 * z.tyl);
        p.obroc(m - 3.0 * z.zlosc, 0.0, 0.0);
        let os = miedzy(
            &[(8., 2.), (-12., 6.), (-28., -6.), (-34., -33.), (-29., -62.), (-17., -86.)],
            &[(10., 2.), (-8., 5.), (-22., -4.), (-24., -22.), (-10., -40.), (14., -48.)],
            z.sen.max(z.smutek * 0.7),
        );
        ogon_w_prazki(p, &os, &[10.0, 16.0, 20.0, 21.0, 20.0, 10.0], self.futro, &[0.7, 1.5, 2.2, 2.85, 3.5, 4.1], 7.5, self.prazki);
    }
    fn wzor_tulowia(&self, p: &mut Plotno, z: &Poza) {
        let (x, y) = lerp_p(lerp_p((134., 190.), (122., 213.), z.sen), (116., 180.), z.slupek);
        p.elipsa(x, y, 35.0, lerp(33.0, 20.0, z.sen), miks(self.ciemne, self.futro, 0.22));
    }
    fn uszy_tyl(&self, p: &mut Plotno, z: &Poza) {
        let maj = (z.czas * 1.8).sin() * 1.5 + (z.krok * TAU * 2.0).cos() * 5.0 * z.ruch + (z.czas * 12.0).sin() * 3.5 * z.radosc;
        for (x, s) in [(-38.0, 1.0), (46.0 - 3.0 * z.sen, -1.0)] {
            p.grupa(|p| {
                p.przesun(x - 4.0 * z.tyl, -24.0);
                p.skaluj(s, 1.0, 0.0, 0.0);
                p.obroc(maj * s - 16.0 - 28.0 * z.smutek * (1.0 - 0.6 * z.sen) - 24.0 * z.zlosc, 0.0, 0.0);
                p.plama(&[(-20., 14.), (-23., -8.), (-15., -29.), (-1., -36.), (13., -27.), (21., -7.), (19., 14.)], pion(-34.0, self.biel, 6.0, self.cien));
                if z.tyl > 0.5 {
                    // Od tyłu rude, z białą obwódką.
                    p.plama(&[(-16., 16.), (-17., -7.), (-11., -23.), (-1., -29.), (9., -22.), (15., -5.), (15., 16.)], pion(-28.0, ciemniej(self.futro, 0.2), 10.0, ciemniej(self.futro, 0.06)));
                    return;
                }
                p.plama(&[(-12., 12.), (-14., -6.), (-8., -20.), (0., -24.), (8., -17.), (13., -3.), (11., 12.)], self.w_uchu);
                // Biały kosmyk w środku ucha.
                p.plama(&[(-13., 12.), (-12., -5.), (-5., -13.), (-4., -4.), (1., -8.), (2., 12.)], self.biel);
            });
        }
    }
    fn wzor_glowy(&self, p: &mut Plotno, _z: &Poza) {
        // Biały pyszczek z policzkami, przecięty „łzami”, nad oczami białe brwi.
        p.plama(&[(8., 6.), (-5., 11.), (-22., 12.), (-38., 0.), (-62., -8.), (-60., 40.), (-20., 56.), (8., 58.), (36., 56.), (76., 40.), (78., -8.), (54., 0.), (38., 12.), (21., 11.)], self.biel);
        for s in [-1.0, 1.0] {
            p.grupa(|p| {
                p.przesun(8.0, 0.0);
                p.skaluj(s, 1.0, 0.0, 0.0);
                let w = self.szer_lzy;
                p.plama(&[(11., 6.), (23., -7.), (36., 3.), (27. + 8. * w, 22.), (27. + 6. * w, 38.), (30. + 4. * w, 54.), (28. - 4. * w, 54.), (22. - 5. * w, 36.), (17., 20.)], pion(4.0, miks(self.futro, self.lza, 0.35), 28.0, self.lza));
                p.plama(&[(13., -15.), (18., -24.), (30., -23.), (38., -13.), (27., -15.)], self.biel);
            });
        }
    }
    fn miejsce_na_brwi(&self) -> bool {
        false
    }
    fn pyszczek(&self, p: &mut Plotno, z: &Poza) {
        if self.szer_lzy > 1.0 {
            jasne_powieki(p, self.oczy(), z);
        }
        usmiech(p, 8.0, 21.0, z);
        p.plama(&[(0., 13.5), (8., 11.5), (16., 13.5), (13.5, 19.5), (8., 23.), (2.5, 19.5)], CIEMNY);
        p.elipsa(5.5, 14.8, 2.8, 1.6, alfa(0xFFFFFF, 0.75));
    }

    fn je_popcorn(&self) -> crate::tyl::Je {
        crate::tyl::Je::Lapka
    }
    fn tyl_tulowia(&self, p: &mut Plotno, _z: &Poza) {
        // Ciemne nogi zachodzą na biodra, wzdłuż grzbietu biegnie ciemniejsza pręga.
        for x in [64.0, 156.0] {
            p.elipsa(x, 208.0, 27.0, 31.0, miks(self.ciemne, self.futro, 0.22));
        }
        p.plama(&[(110., 110.), (122., 130.), (124., 160.), (117., 188.), (110., 198.), (103., 188.), (96., 160.), (98., 130.)], ciemniej(self.futro, 0.09));
        kosmyki(p, &[(110., 148.), (101., 161.), (119., 161.), (110., 174.)], ciemniej(self.futro, 0.3));
    }
    fn tyl_glowy(&self, p: &mut Plotno, _z: &Poza) {
        p.plama(&[(-9., -52.), (9., -52.), (15., -20.), (12., 20.), (0., 56.), (-12., 20.), (-15., -20.)], alfa(ciemniej(self.futro, 0.16), 0.5));
        kosmyki(p, &[(0., -16.), (-10., -3.), (10., -3.), (0., 10.)], ciemniej(self.futro, 0.3));
    }
    /// Najsłodsza groźba świata: na dwóch łapkach straszy w rytm i przekrzywia głowę, a potem z radości skacze.
    fn ruch_tanca(&self, b: f32, z: &mut Poza) -> Option<Uklad> {
        let (cieszy, bum, bok, u) = (druga_czesc(b), bum(b), na_boki(b), b.rem_euclid(1.0));
        // Co drugie uderzenie „grr!” na całą wysokość, a pomiędzy nimi tupie raz prawą, raz lewą nogą.
        let (grr, s) = (gladko(bok, 0.3, 1.0), (b * TAU / 4.0).sin());
        let lot = 4.0 * u * (1.0 - u) * cieszy;
        z.slupek = 1.0;
        // Straszy z łapkami w górze (po stronie przechyłu niżej, żeby nie wpaść na słuchawkę), a skacze z łapkami przy brzuszku.
        z.lapki = (lerp(0.88 + 0.42 * s.min(0.0), 0.02 + 0.22 * lot, cieszy), lerp(0.88 - 0.42 * s.max(0.0), 0.02 + 0.22 * lot, cieszy));
        z.pysk = lerp(0.85 * grr, 0.4, cieszy);
        z.radosc = cieszy;
        z.glowa = (3.0 * s, lerp(-4.0 * grr, 7.0 * bum, cieszy), lerp(8.0 * s, 9.0 * bok, cieszy));
        z.merda = lerp(-12.0 * s, 20.0 * bok, cieszy);
        let u = kolysze(9.0 * s * (1.0 - cieszy), 14.0);
        Some(Uklad {
            dx: u.dx + 15.0 * s * cieszy,
            lot: u.lot + 26.0 * lot,
            obrot: u.obrot + 7.0 * s * lot,
            sx: 1.0 + lerp(-0.02 * grr, 0.07 * bum, cieszy),
            sy: 1.0 + lerp(0.07 * grr, -0.11 * bum, cieszy),
        })
    }

    fn efekty(&self, p: &mut Plotno, z: &Poza) {
        poduszki(p, z, miks(self.ciemne, 0xF7A8A6, 0.75));
    }
    fn odruch(&self) -> (&'static str, f32) {
        ("Straszy na dwóch łapkach", 2.6)
    }
    fn ruch_odruchu(&self, k: f32, z: &mut Poza) -> Uklad {
        // Przysiad, hop na dwie łapki, łapki w górę i „groźny” ryk, a na koniec chichot.
        let stoi = gladko(k, 0.07, 0.13) - gladko(k, 0.9, 0.96);
        let groza = gladko(k, 0.2, 0.26) - gladko(k, 0.58, 0.62);
        let smiech = gladko(k, 0.62, 0.66) - gladko(k, 0.9, 0.96);
        let drzy = (k * 62.0).sin();
        z.slupek = stoi;
        z.lapki = (stoi * (1.0 - 0.45 * smiech + 0.1 * drzy * groza), stoi * (1.0 - 0.45 * smiech - 0.1 * drzy * groza));
        z.zlosc = groza;
        z.pysk = 0.8 * groza + 0.45 * gorka(k, 0.08, 0.24);
        z.radosc = smiech;
        z.patrz = (0.35 * stoi, -0.3 * stoi);
        let zamach = gorka(k, 0.0, 0.1) + gorka(k, 0.9, 1.0) * 0.6;
        Uklad {
            lot: 20.0 * gorka(k, 0.08, 0.22) + 5.0 * smiech * (k * 48.0).sin().abs(),
            obrot: 5.0 * (k * 25.0).sin() * stoi * (1.0 - smiech),
            sx: 1.0 + 0.07 * zamach - 0.04 * gorka(k, 0.09, 0.2),
            sy: 1.0 - 0.12 * zamach + 0.08 * gorka(k, 0.09, 0.2),
            ..Default::default()
        }
    }

    fn na_tulowiu(&self, p: &mut Plotno, z: &Poza) {
        // Bambus przechodzi przed brzuszkiem, a za łapkami i głową.
        let (rosnie, wysoko) = self.bambus;
        if rosnie > 0.02 {
            let (dol, gora) = (212.0 + wysoko, 212.0 + wysoko - 272.0 * rosnie);
            p.linia(&[(120., dol), (120., gora)], 15.0, BAMBUS);
            p.linia(&[(116.5, dol), (116.5, gora)], 2.6, alfa(0xFFFFFF, 0.4));
            for i in 1..8 {
                let y = dol - 36.0 * i as f32;
                if y > gora + 4.0 {
                    p.linia(&[(113., y), (127., y)], 3.0, ciemniej(BAMBUS, 0.35));
                    let s = gladko(y - gora, 4.0, 40.0) * 26.0;
                    let bok = if i % 2 == 0 { 1.0 } else { -1.0 };
                    listek(p, (120. + 6. * bok, y), 48.0 * bok, s, 0x79B85F);
                    listek(p, (120. + 6. * bok, y), 78.0 * bok, s * 0.8, 0x5FA35A);
                }
            }
            for kat in [-36.0, 4.0, 40.0] {
                listek(p, (120., gora + 3.0), kat, 24.0 * rosnie, 0x79B85F);
            }
            // Dalsza łapka obejmuje łodygę od przodu; ta ze szkieletu chowa się wtedy za tułowiem (ujemne `lapki`).
            if z.slupek > 0.7 && z.lapki.1 < 0.0 {
                lapka(p, self, ((146., 152.), (124., 144.0 - 60.0 * z.lapki.1)), true, z.stroj.rekaw(), z.stroj.rekawiczki.then_some(But::Rekawiczka));
            }
        }
    }
    fn sztuczka(&self) -> (&'static str, f32) {
        ("Wspina się na bambus", 3.8)
    }
    fn calosc(&self, p: &mut Plotno, z: &Poza) -> bool {
        let t = z.trik;
        if t <= 0.0 {
            return false;
        }
        // Spod łapek wyrasta bambus; panda wchodzi po nim skokami, cieszy się na górze i zjeżdża.
        let zwykle = 1.0 - gladko(t, 0.0, 0.08) + gladko(t, 0.92, 1.0);
        let trzyma = gladko(t, 0.03, 0.12) - gladko(t, 0.88, 0.96);
        let krok = ((t - 0.15) / 0.35).clamp(0.0, 1.0) * 4.0;
        let wspina = (krok.floor() + gladko(krok.fract(), 0.1, 0.75)) / 4.0;
        let zjazd = ((t - 0.68) / 0.13).clamp(0.0, 1.0).powi(2);
        let wysoko = 62.0 * wspina * (1.0 - zjazd);
        let mniej = 1.0 - 0.3 * trzyma;
        let rad = gladko(t, 0.5, 0.54) - gladko(t, 0.86, 0.9);
        let lapki = |faza: f32| trzyma * (0.12 + 0.14 * (krok * TAU / 2.0 + faza).sin() * (t < 0.5) as u8 as f32);
        p.skaluj(mniej, mniej, OS, ZIEMIA);
        p.przesun(0.0, -wysoko);
        let ladowanie = gorka(t, 0.8, 0.88);
        p.skaluj(1.0 + 0.06 * ladowanie, 1.0 - 0.09 * ladowanie, OS, ZIEMIA);
        p.obroc((t * 40.0).sin() * 3.0 * rad * (1.0 - zjazd), 120.0, 200.0);
        rysuj(
            p,
            &Zwierzak { bambus: (gladko(t, 0.0, 0.14) - gladko(t, 0.86, 0.96), wysoko), ..*self },
            &Poza {
                trik: 0.0,
                ruch: 0.0,
                slupek: z.slupek.max(trzyma),
                lapki: (lapki(0.0), lapki(3.14) - 0.45 * trzyma + 1.35 * (gladko(t, 0.52, 0.56) - gladko(t, 0.66, 0.7))),
                sen: z.sen * zwykle,
                smutek: z.smutek * zwykle,
                zlosc: z.zlosc * zwykle,
                radosc: (z.radosc * zwykle).max(rad),
                patrz: lerp_p(z.patrz, (0.2, -0.9), gladko(t, 0.08, 0.14) - gladko(t, 0.48, 0.52)),
                ..*z
            },
        );
        true
    }

    fn domek(&self) -> &'static str {
        "czerwony lampion"
    }
    fn w_domku(&self) -> P {
        (-9.0, -23.0)
    }
    fn domek_tyl(&self, p: &mut Plotno, _czas: f32) {
        p.wypelnij(&otwor(), promien((110.0, 104.0), 86.0, 0xFFF1BE, 0xF3AE48));
        p.przytnij(&otwor(), |p| {
            for rx in [22.0, 60.0] {
                p.obrysuj(&elipsa(110.0, 118.0, rx, 88.0).unwrap(), 2.4, alfa(0xD9822E, 0.3));
            }
            p.elipsa(110.0, 198.0, 78.0, 22.0, 0xB9343C);
            p.elipsa(110.0, 195.0, 66.0, 15.0, 0xE8655A);
        });
    }
    fn domek_przod(&self, p: &mut Plotno, czas: f32) {
        const ZLOTO: u32 = 0xF3BE4C;
        let kula = plama(&[(110., 28.), (168., 40.), (206., 78.), (214., 118.), (204., 160.), (166., 196.), (110., 206.), (54., 196.), (16., 160.), (6., 118.), (14., 78.), (52., 40.)]);
        p.z_otworem(&kula, &otwor(), promien((84.0, 70.0), 150.0, 0xF4675A, 0xC02F3C));
        p.przytnij(&kula, |p| {
            // Druciane żebra widać tylko na papierze wokół wejścia.
            for (y, rx) in [(48., 40.), (62., 76.)] {
                p.linia(&[(110.0 - rx, y + 8.0), (110.0, y - 2.0), (110.0 + rx, y + 8.0)], 2.4, alfa(0x8E1F33, 0.35));
            }
            for s in [-1.0, 1.0] {
                for (a, b, c) in [(48., 82., 46.), (28., 96., 26.)] {
                    p.linia(&[(110. + s * a, 30.), (110. + s * b, 76.), (110. + s * (b + 5.), 118.), (110. + s * b, 160.), (110. + s * c, 206.)], 2.4, alfa(0x8E1F33, 0.35));
                }
            }
            p.linia(&[(24., 92.), (36., 68.), (56., 50.)], 6.0, alfa(0xFFFFFF, 0.4));
        });
        p.obrysuj(&otwor(), 7.0, 0xD9952F);
        p.obrysuj(&otwor(), 4.0, 0xFFDB7E);
        // Złote dekle, uchwyt i frędzle.
        p.obrysuj(&elipsa(110.0, 16.0, 10.0, 9.0).unwrap(), 4.5, 0xC98A2C);
        for (y, w) in [(29., 36.), (207., 46.)] {
            p.linia(&[(110. - w, y), (110. + w, y)], 13.0, 0xD9952F);
            p.linia(&[(110. - w, y - 1.5), (110. + w, y - 1.5)], 9.0, ZLOTO);
            p.linia(&[(110. - w + 4., y - 3.5), (110. + w * 0.3, y - 3.5)], 2.4, alfa(0xFFFFFF, 0.6));
        }
        for (x, s) in [(28.0, 1.0), (192.0, -1.0)] {
            p.linia(&[(110.0 - s * 36.0, 28.0), (x + s * 18.0, 30.0), (x, 42.0)], 2.6, 0xD9952F);
            p.grupa(|p| {
                p.obroc((czas * 1.6 + s).sin() * 6.0, x, 42.0);
                p.linia(&[(x, 42.), (x, 54.)], 2.6, 0xD9952F);
                for d in [-5.0, 0.0, 5.0] {
                    p.linia(&[(x + d * 0.4, 60.), (x + d, 82.)], 5.0, if d == 0.0 { ZLOTO } else { 0xE0A038 });
                }
                p.elipsa(x, 58.0, 6.0, 6.0, 0xFFDB7E);
            });
        }
    }
}

/// Do tańca: 0 przez pierwsze cztery uderzenia, 1 przez następne cztery, z płynnym przejściem.
pub(super) fn druga_czesc(b: f32) -> f32 {
    let t = b.rem_euclid(8.0);
    gladko(t, 3.5, 4.0) - gladko(t, 7.5, 8.0)
}
/// Przechyla całego zwierzaka wokół łapy, która stoi na ziemi o `x` od osi.
pub(super) fn na_lapie(kat: f32, x: f32) -> Uklad {
    let ((s, c), y) = (kat.to_radians().sin_cos(), ZIEMIA - 145.0);
    Uklad { obrot: kat, dx: x * (1.0 - c) + y * s, lot: x * s - y * (1.0 - c), ..Default::default() }
}
/// Kołysze z nogi na nogę: ta po stronie przechyłu stoi, druga się odrywa. `x` = pół rozstawu łap.
pub(super) fn kolysze(kat: f32, x: f32) -> Uklad {
    na_lapie(kat, x.copysign(kat))
}
pub(super) fn na_stopach(kat: f32) -> Uklad {
    na_lapie(kat, 0.0)
}
/// Kilka ząbków sierści, żeby plecy nie były gołe.
pub(super) fn kosmyki(p: &mut Plotno, gdzie: &[P], k: u32) {
    for &(x, y) in gdzie {
        p.linia(&[(x - 4.5, y - 3.0), (x, y + 2.5), (x + 4.5, y - 3.0)], 2.4, alfa(k, 0.5));
    }
}

/// Wejście do lampionu.
fn otwor() -> tiny_skia::Path {
    plama(&[(110., 68.), (152., 78.), (178., 108.), (182., 146.), (166., 180.), (110., 192.), (54., 180.), (38., 146.), (42., 108.), (68., 78.)])
}

/// Gruby ogon wzdłuż linii `os` (szerokości `w`) z poprzecznymi prążkami; ich miejsca to numer punktu plus ułamek.
pub fn ogon_w_prazki<const N: usize>(p: &mut Plotno, os: &[P; N], w: &[f32; N], futro: u32, prazki: &[f32], grubosc: f32, k: u32) {
    let bok = |i: usize, s: f32| {
        let (dx, dy) = kierunek(os[i.max(1) - 1], os[(i + 1).min(N - 1)]);
        (os[i].0 - dy * s * w[i], os[i].1 + dx * s * w[i])
    };
    let obrys: Vec<P> = (0..N).map(|i| bok(i, 1.0)).chain((0..N).rev().map(|i| bok(i, -1.0))).collect();
    let ksztalt = plama(&obrys);
    p.wypelnij(&ksztalt, pion(-90.0, jasniej(futro, 0.12), 12.0, ciemniej(futro, 0.08)));
    p.przytnij(&ksztalt, |p| {
        for &m in prazki {
            let i = (m as usize).min(N - 2);
            let u = m - i as f32;
            let (a, b) = (lerp_p(bok(i, 1.3), bok(i + 1, 1.3), u), lerp_p(bok(i, -1.3), bok(i + 1, -1.3), u));
            let (dx, dy) = kierunek(os[i], os[i + 1]);
            let s = lerp_p(a, b, 0.5);
            p.linia(&[a, (s.0 + dx * 3.0, s.1 + dy * 3.0), b], grubosc, k);
        }
    });
}

/// Poduszki na łapkach uniesionych w słupku; wołać z `efekty`.
pub fn poduszki(p: &mut Plotno, z: &Poza, k: u32) {
    if z.stroj.rekawiczki {
        return;
    }
    for (l, a, b) in [(z.lapki.0, (116., 170.), (47., 100.)), (z.lapki.1, (146., 168.), (190., 100.))] {
        let (x, y) = lerp_p(a, b, l);
        let s = gladko(l, 0.3, 0.7) * z.slupek * (1.0 - z.zakrywa);
        if s > 0.05 {
            p.elipsa(x + 3.0, y + 1.0, 5.5 * s, 4.0 * s, k);
            for (dx, dy) in [(-4.5, -3.0), (3.0, -5.0), (10.5, -3.0)] {
                p.elipsa(x + dx, y + dy, 2.3 * s, 2.0 * s, k);
            }
        }
    }
}

/// Odmiany do wyboru w oknie; pierwsza jest domyślna.
pub const ODMIANY: &[super::Odmiana] = &[("Himalajska", &HIMALAJSKA), ("Chińska", &CHINSKA), ("Jasna", &JASNA)];

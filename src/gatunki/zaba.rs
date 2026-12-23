use super::zolw::{plynnie, szeroki_usmiech, teczowki};
use crate::{plotno::*, szkielet::*, tyl::Je};
use std::f32::consts::{PI, TAU};

#[derive(PartialEq)]
enum Wzor {
    Plamki,
    /// Ciemny pas od nozdrzy przez oko wzdłuż boku.
    Pas,
    /// Niebieskie boki w żółte prążki.
    Prazki,
    /// Czarne łaty na całym ciele.
    Laty,
    /// Ciemna plama za okiem i cętki na grzbiecie.
    Maska,
    Brodawki,
}

fn gorka(a: f32, b: f32, t: f32) -> f32 {
    (PI * ((t - a) / (b - a)).clamp(0.0, 1.0)).sin()
}
/// Podgardle w odruchu: krótkie „kum” i długie „kuuum”.
fn rechot(k: f32) -> f32 {
    0.7 * (plynnie(0.03, 0.12, k) - plynnie(0.19, 0.26, k)) + plynnie(0.27, 0.4, k) - plynnie(0.52, 0.59, k)
}

pub struct Zwierzak {
    futro: u32,
    brzuch: u32,
    lapki: u32,
    /// Kolor znaków z `wzor`.
    znak: u32,
    wzor: Wzor,
    /// Tęczówka i półosie źrenicy.
    oko: Option<(u32, P)>,
}
const WODNA: Zwierzak = Zwierzak { futro: 0xA9DB62, brzuch: 0xF3F8C6, lapki: 0x9AD056, znak: 0x91A757, wzor: Wzor::Plamki, oko: None };
impl Postac for Zwierzak {
    fn futro(&self) -> u32 {
        self.futro
    }
    fn lapki(&self) -> u32 {
        self.lapki
    }
    fn ogon(&self, _p: &mut Plotno, _z: &Poza) {}
    fn wzor_tulowia(&self, p: &mut Plotno, z: &Poza) {
        let siad = z.siad.max(z.slupek);
        p.elipsa(lerp(130.0, 136.0, z.sen), lerp(lerp(194.0, 188.0, siad), 210.0, z.sen), 46.0, lerp(24.0, 36.0, siad * (1.0 - z.sen)), self.brzuch);
        let (x, y) = lerp_p(lerp_p((78., 158.), (80., 172.), z.siad), (72., 176.), z.sen);
        match self.wzor {
            Wzor::Plamki => {
                for (dx, dy, r) in [(0., 0., 7.), (14., -8., 5.), (-6., 13., 4.5), (15., 7., 4.)] {
                    p.elipsa(x + dx, y + dy, r, r * 0.8, alfa(ciemniej(self.futro, 0.3), 0.5));
                }
            }
            Wzor::Pas => {
                p.linia(&[(x - 18.0, y + 16.0), (x + 4.0, y + 8.0), (x + 40.0, y + 2.0), (x + 72.0, y + 4.0)], 10.0, 0xF4F3C4);
                p.linia(&[(x - 18.0, y + 13.0), (x + 4.0, y + 5.0), (x + 40.0, y - 1.0), (x + 72.0, y + 1.0)], 7.5, self.znak);
            }
            Wzor::Prazki => {
                p.linia(&[(x - 20.0, y + 20.0), (x + 6.0, y + 15.0), (x + 40.0, y + 13.0), (x + 76.0, y + 14.0)], 25.0, self.znak);
                for i in 0..8 {
                    let q = x - 13.0 + i as f32 * 11.0;
                    p.linia(&[(q, y + 6.0), (q + 3.0, y + 25.0)], 4.2, 0xFFE27A);
                }
            }
            Wzor::Laty => {
                for (dx, dy, r) in [(-4., 2., 9.), (15., -8., 7.), (14., 12., 7.5), (33., 2., 7.), (-9., 21., 5.5), (32., 21., 5.), (52., 12., 6.), (56., 32., 5.)] {
                    lata(p, x + dx, y + dy, r, self.znak);
                }
            }
            Wzor::Maska => {
                for (dx, dy, r) in [(-3., 1., 8.), (13., -8., 6.), (14., 9., 6.5), (31., -1., 6.), (-8., 17., 5.)] {
                    p.elipsa(x + dx, y + dy, r, r * 0.75, alfa(self.znak, 0.75));
                }
            }
            Wzor::Brodawki => {
                for (dx, dy, r) in [(-6., 0., 5.), (6., -9., 4.), (8., 5., 5.5), (20., -4., 4.5), (-8., 14., 4.), (3., 17., 3.5), (24., 10., 4.), (33., 0., 3.5), (18., 19., 3.)] {
                    brodawka(p, x + dx, y + dy, r, self);
                }
            }
        }
    }
    fn wyzej_czapka(&self) -> f32 {
        8.0
    }
    fn oczy(&self) -> [P; 2] {
        [(-18.0, -7.5), (33.0, -7.5)]
    }
    fn uszy_tyl(&self, p: &mut Plotno, z: &Poza) {
        // Część wypukłości wystająca nad głowę; przesunięta tak samo jak wzór głowy.
        p.grupa(|p| {
            p.przesun(z.patrz.0 * 2.0, z.patrz.1 * 1.5);
            self.wypuklosci(p, z);
        });
    }
    fn wzor_glowy(&self, p: &mut Plotno, z: &Poza) {
        p.plama(&[(-60., 20.), (-30., 19.), (8., 25.), (44., 19.), (62., 20.), (60., 60.), (8., 64.), (-60., 60.)], self.brzuch);
        for x in [-21.0, 34.0] {
            p.elipsa(x, -16.0, 22.0, 31.5, alfa(ciemniej(self.futro, 0.35), 0.35));
        }
        self.wypuklosci(p, z);
        match self.wzor {
            Wzor::Plamki => {
                for (x, y, r) in [(9., -34., 4.5), (4., -25., 3.2), (12., -21., 2.6)] {
                    p.elipsa(x, y, r, r * 0.8, alfa(ciemniej(self.futro, 0.3), 0.5));
                }
            }
            Wzor::Pas => {
                for q in [[(-64., 12.), (-48., 4.), (-32., -3.)], [(68., 10.), (56., 3.), (47., -3.)]] {
                    p.linia(&q, 8.5, self.znak);
                }
            }
            Wzor::Prazki => {}
            Wzor::Laty => {
                for (x, y, r) in [(7., -31., 8.), (6., -10., 5.5), (-46., 0., 7.), (-11., 12., 4.5), (24., 11., 4.), (51., 3., 5.), (-35., 36., 6.), (-12., 38., 4.5), (31., 37., 5.5), (-28., 12., 3.5)] {
                    lata(p, x, y, r, self.znak);
                }
            }
            Wzor::Maska => {
                for q in [[(-30., -7.), (-44., -5.), (-58., 8.), (-52., 15.), (-38., 8.)], [(44., -7.), (52., -5.), (66., 8.), (60., 15.), (50., 8.)]] {
                    p.plama(&q, self.znak);
                }
                for (x, y, r) in [(7., -33., 5.5), (0., -22., 3.4), (13., -21., 3.8)] {
                    p.elipsa(x, y, r, r * 0.75, alfa(self.znak, 0.7));
                }
            }
            Wzor::Brodawki => {
                for (x, y, r) in [(5., -35., 4.5), (12., -26., 3.6), (2., -20., 3.), (9., -12., 2.6), (-47., 2., 5.5), (-40., 11., 3.6), (-52., 11., 3.4), (52., 6., 4.2), (-9., 11., 2.4), (25., 11., 2.4)] {
                    brodawka(p, x, y, r, self);
                }
            }
        }
    }
    fn je_popcorn(&self) -> Je {
        Je::Jezyk
    }
    /// Złożone tylne nogi wystają po bokach.
    fn tyl_za_cialem(&self, p: &mut Plotno, _z: &Poza) {
        for (x, k) in [(70.0, 24.0), (149.0, -24.0)] {
            p.grupa(|p| {
                p.obroc(k, x, 186.0);
                p.elipsa(x, 186.0, 15.0, 22.0, pion(164.0, self.futro, 208.0, ciemniej(self.futro, 0.2)));
            });
        }
    }
    fn tyl_tulowia(&self, p: &mut Plotno, _z: &Poza) {
        match self.wzor {
            Wzor::Plamki => {
                p.linia(&[(110., 110.), (110., 165.), (110., 215.)], 8.0, alfa(jasniej(self.futro, 0.55), 0.8));
                for (x, y, r) in [(92., 152., 6.), (128., 158., 6.5), (87., 172., 5.), (96., 188., 6.), (133., 180., 5.), (124., 196., 5.)] {
                    p.elipsa(x, y, r, r * 0.8, alfa(ciemniej(self.futro, 0.3), 0.5));
                }
            }
            // Pas z boku widać na obu brzegach pleców.
            Wzor::Pas => {
                for s in [-1.0, 1.0] {
                    let q = [(110.0 + s * 24.0, 124.0), (110.0 + s * 33.0, 152.0), (110.0 + s * 38.0, 184.0), (110.0 + s * 32.0, 212.0)];
                    p.linia(&q.map(|(x, y)| (x - s * 4.0, y)), 9.0, 0xF4F3C4);
                    p.linia(&q, 8.0, self.znak);
                }
            }
            Wzor::Prazki => {
                for s in [-1.0, 1.0] {
                    p.linia(&[(110.0 + s * 36.0, 140.0), (110.0 + s * 43.0, 172.0), (110.0 + s * 42.0, 210.0)], 25.0, self.znak);
                    for i in 0..5 {
                        let y = 148.0 + i as f32 * 12.0;
                        p.linia(&[(110.0 + s * 26.0, y + 1.0), (110.0 + s * 48.0, y + 5.0)], 4.2, 0xFFE27A);
                    }
                }
            }
            Wzor::Laty => {
                for (x, y, r) in [(95., 150., 8.), (124., 146., 6.5), (112., 166., 9.), (134., 168., 7.), (86., 174., 7.5), (102., 188., 7.), (126., 190., 8.), (142., 194., 5.), (78., 194., 5.)] {
                    lata(p, x, y, r, self.znak);
                }
            }
            Wzor::Maska => {
                // Dwie wypukłe listwy wzdłuż grzbietu i cętki między nimi.
                for s in [-1.0, 1.0] {
                    p.linia(&[(110.0 + s * 17.0, 120.0), (110.0 + s * 23.0, 160.0), (110.0 + s * 18.0, 208.0)], 4.0, alfa(jasniej(self.futro, 0.5), 0.7));
                }
                for (x, y, r) in [(110., 150., 7.), (101., 168., 6.), (119., 176., 6.5), (108., 194., 6.), (82., 162., 5.5), (140., 160., 5.), (80., 186., 6.), (142., 184., 6.)] {
                    p.elipsa(x, y, r, r * 0.75, alfa(self.znak, 0.75));
                }
            }
            Wzor::Brodawki => {
                for (x, y, r) in [(98., 148., 5.), (120., 150., 5.5), (110., 162., 4.), (88., 164., 5.5), (132., 166., 5.), (102., 176., 5.), (122., 178., 4.5), (84., 184., 4.), (112., 190., 5.5), (138., 184., 4.5), (96., 196., 4.), (128., 197., 4.)] {
                    brodawka(p, x, y, r, self);
                }
            }
        }
    }
    fn tyl_glowy(&self, p: &mut Plotno, z: &Poza) {
        for x in [-27.0, 27.0] {
            p.elipsa(x, -20.0, 22.5, 27.0, alfa(ciemniej(self.futro, 0.35), 0.3));
        }
        self.wypuklosci(p, z);
        match self.wzor {
            Wzor::Plamki => {
                p.linia(&[(0., -60.), (0., 60.)], 8.0, alfa(jasniej(self.futro, 0.55), 0.8));
                for (x, y, r) in [(-24., 18., 5.), (22., 14., 5.5), (-12., 30., 4.), (34., 26., 4.)] {
                    p.elipsa(x, y, r, r * 0.8, alfa(ciemniej(self.futro, 0.3), 0.5));
                }
            }
            Wzor::Pas => [-1.0, 1.0].into_iter().for_each(|s| p.linia(&[(s * 60.0, 0.0), (s * 44.0, 12.0), (s * 34.0, 30.0), (s * 28.0, 56.0)], 8.5, self.znak)),
            Wzor::Prazki => {}
            Wzor::Laty => {
                for (x, y, r) in [(0., -28., 7.), (-6., 2., 6.5), (-32., 18., 8.), (14., 16., 8.), (40., 12., 6.), (-12., 32., 6.), (32., 34., 5.5)] {
                    lata(p, x, y, r, self.znak);
                }
            }
            Wzor::Maska => {
                for (x, y, r) in [(-50., 12., 9.), (50., 12., 9.), (0., 4., 6.5), (-20., 22., 5.), (18., 26., 6.)] {
                    p.elipsa(x, y, r, r * 0.75, alfa(self.znak, 0.75));
                }
            }
            Wzor::Brodawki => {
                for (x, y, r) in [(0., -22., 4.), (-8., 4., 4.5), (12., 10., 5.), (-28., 18., 5.), (34., 18., 4.5), (-10., 26., 4.), (20., 30., 4.), (-42., 6., 3.6), (46., 4., 3.6)] {
                    brodawka(p, x, y, r, self);
                }
            }
        }
    }
    /// Dwa przysiady i wielki sus w rytm, a potem królewskie pozdrowienie: obie łapki w górę na każde uderzenie.
    fn ruch_tanca(&self, b: f32, z: &mut Poza) -> Option<Uklad> {
        let (bum, bok, macha) = (bum(b), na_boki(b), druga_czesc(b));
        let skacze = 1.0 - macha;
        // Wybija się po drugim uderzeniu i ląduje dokładnie na czwarte.
        let sus = gorka(1.2, 3.0, b.rem_euclid(8.0)) * skacze;
        let kuca = bum * skacze;
        z.siad = 0.8 * (1.0 - sus) * skacze;
        z.slupek = macha;
        let gora = 0.3 + 0.6 * bum;
        z.lapki = (gora, gora);
        z.radosc = sus.max(macha);
        z.pysk = 0.9 * bum * (1.0 - sus);
        z.glowa = (0.0, lerp(7.0 * kuca, 3.0 * bum, macha), 9.0 * bok * macha);
        Some(Uklad { dx: 9.0 * bok * macha, lot: 34.0 * sus, obrot: 0.0, sx: 1.0 + 0.07 * kuca - 0.05 * sus, sy: 1.0 - 0.1 * kuca + 0.07 * sus })
    }
    fn pyszczek(&self, p: &mut Plotno, z: &Poza) {
        if let Some((kolor, zrenica)) = self.oko {
            teczowki(p, self.oczy(), z, kolor, zrenica);
        }
        for x in [4.0, 12.0] {
            p.elipsa(x, 8.0, 1.8, 2.2, alfa(CIEMNY, 0.7));
        }
        szeroki_usmiech(p, 8.0, 17.0, 23.0, z);
        let r = rechot(z.odruch) * (1.0 + 0.03 * (z.czas * 38.0).sin());
        if r > 0.02 {
            // Balon podgardla rośnie w dół od brody.
            let (x, y, rx, ry) = (8.0, 27.0 + 28.0 * r, 40.0 * r, 29.5 * r);
            p.elipsa(x, y, rx, ry, ciemniej(self.brzuch, 0.22));
            p.elipsa(x, y - 1.2 * r, rx - 2.2 * r, ry - 2.2 * r, promien((x - rx * 0.3, y - ry * 0.4), rx * 1.5, jasniej(self.brzuch, 0.6), ciemniej(self.brzuch, 0.06)));
            p.elipsa(x - rx * 0.42, y - ry * 0.42, rx * 0.2, ry * 0.16, alfa(0xFFFFFF, 0.85));
        }
    }
    fn uklad_glowy(&self, z: &Poza) -> Uklad {
        Uklad { lot: 5.0 * rechot(z.odruch), ..Default::default() }
    }
    fn odruch(&self) -> (&'static str, f32) {
        ("Nadyma się i skacze", 2.6)
    }
    fn ruch_odruchu(&self, k: f32, z: &mut Poza) -> Uklad {
        let (kuca, lot, laduje) = (gorka(0.56, 0.68, k), gorka(0.65, 0.86, k), gorka(0.85, 0.95, k));
        z.patrz.1 = -0.6 * plynnie(0.56, 0.64, k) * (1.0 - plynnie(0.84, 0.92, k));
        z.radosc = if k > 0.66 && k < 0.96 { 1.0 } else { 0.0 };
        let s = 0.03 * rechot(k) + 0.09 * lot - 0.13 * kuca - 0.1 * laduje;
        Uklad { lot: 42.0 * lot, sx: 1.0 - 0.7 * s, sy: 1.0 + s, ..Default::default() }
    }

    fn chod(&self) -> Chod {
        Chod::Kica
    }
    fn sztuczka(&self) -> (&'static str, f32) {
        ("Łapie muchę", 2.4)
    }
    fn calosc(&self, p: &mut Plotno, z: &Poza) -> bool {
        let t = z.trik;
        if t <= 0.0 {
            return false;
        }
        // Mucha bzyczy z prawej, język łapie ją w 0.5 i wciąga.
        let g = srodek_glowy(self, z);
        let kreci = 1.0 - plynnie(0.36, 0.44, t);
        let mut mucha = (217.0 + (t * 34.0).sin() * 6.0 * kreci, g.1 + 8.0 + (t * 51.0).sin() * 12.0 * kreci - 46.0 * (1.0 - plynnie(0.0, 0.2, t)));
        let jezyk = plynnie(0.44, 0.5, t) - plynnie(0.53, 0.61, t);
        let uwaga = plynnie(0.04, 0.16, t) - plynnie(0.6, 0.7, t);
        let patrz = lerp_p(z.patrz, (0.9, ((mucha.1 - g.1) / 40.0).clamp(-0.9, 0.5)), uwaga);
        let najedzona = t > 0.64 && t < 0.92;

        // Zamach przed strzałem, wyciągnięcie w trakcie, potem radosny podskok.
        let zamach = plynnie(0.3, 0.42, t) - plynnie(0.43, 0.49, t);
        let hop = (PI * ((t - 0.68) / 0.2).clamp(0.0, 1.0)).sin() * if z.stroj.czapka { 0.4 } else { 1.0 };
        p.grupa(|p| {
            p.przesun(0.0, -12.0 * hop);
            p.skaluj(1.0 + 0.05 * zamach - 0.03 * hop, 1.0 - 0.08 * zamach + 0.04 * hop, OS, ZIEMIA);
            let z0 = Poza { trik: 0.0, patrz, pysk: z.pysk.max(plynnie(0.42, 0.45, t) - plynnie(0.61, 0.65, t)), radosc: if najedzona { 1.0 } else { z.radosc }, ..*z };
            rysuj(p, self, &z0);
        });

        let pysk = (g.0 + 8.0 + patrz.0 * 4.0, g.1 + 29.0 + patrz.1 * 3.0);
        if jezyk > 0.01 {
            let koniec = lerp_p(pysk, (mucha.0 - 3.0, mucha.1 + 2.0), jezyk);
            if t > 0.5 {
                mucha = (koniec.0 + 3.0, koniec.1 - 2.0);
            }
            let s = lerp_p(pysk, koniec, 0.5);
            p.linia(&[pysk, (s.0, s.1 + 7.0 * (jezyk * PI).sin()), koniec], 8.0, 0xF7788A);
            p.elipsa(koniec.0, koniec.1, 8.0, 7.0, 0xFF93A0);
        }
        if t < 0.5 || jezyk > 0.05 {
            let s = plynnie(0.0, 0.08, t) * if t > 0.5 { lerp(0.5, 1.0, jezyk) } else { 1.0 };
            p.grupa(|p| {
                p.przesun(mucha.0, mucha.1);
                p.skaluj(s.max(0.01), s.max(0.01), 0.0, 0.0);
                let trzepot = (z.czas * 70.0).sin() * 14.0;
                for k in [-1.0, 1.0] {
                    p.grupa(|p| {
                        p.obroc(k * (32.0 + trzepot), 0.0, 0.0);
                        p.elipsa(0.0, -9.0, 4.6, 8.0, alfa(0xE4F4FF, 0.92));
                    });
                }
                p.elipsa(0.0, 0.0, 7.5, 6.2, 0x4C3B4A);
                p.elipsa(-3.2, -1.5, 2.4, 2.6, 0xFFFFFF);
                p.elipsa(2.6, -1.5, 2.4, 2.6, 0xFFFFFF);
                p.elipsa(-3.4, -1.2, 1.2, 1.4, CIEMNY);
                p.elipsa(2.2, -1.2, 1.2, 1.4, CIEMNY);
            });
        }
        true
    }

    fn domek(&self) -> &'static str {
        "staw"
    }
    fn w_domku(&self) -> P {
        (-4.0, -6.0)
    }
    fn domek_tyl(&self, p: &mut Plotno, czas: f32) {
        let w = |f: f32| (czas * 1.2 + f).sin();
        // Trawa i pałki wodne za stawem.
        for (x, wys, pochyl, k) in [(24., 78., -10., 0x5FA85A), (44., 104., 8., 0x74BE62), (70., 66., 12., 0x5FA85A), (164., 62., -8., 0x74BE62), (182., 88., 10., 0x5FA85A), (200., 60., 12., 0x74BE62)] {
            let c = (x + pochyl + w(x) * 3.0, 200.0 - wys);
            p.plama(&[(x - 6.0, 202.0), (lerp(x, c.0, 0.45) - 6.0, 200.0 - wys * 0.5), c, (lerp(x, c.0, 0.45) + 5.0, 200.0 - wys * 0.5), (x + 6.0, 202.0)], k);
        }
        for (x, y, pochyl) in [(34., 62., -5.), (58., 84., 4.), (192., 92., 5.)] {
            let c = (x + pochyl + w(x * 0.7) * 3.0, y);
            p.linia(&[(x, 202.0), (lerp(x, c.0, 0.4), lerp(202.0, y, 0.5)), c], 4.5, 0x6DB35C);
            p.linia(&[(c.0, y - 6.0), (c.0, y - 13.0)], 3.0, 0x6DB35C);
            p.linia(&[(c.0 - pochyl * 0.12, y + 26.0), c], 12.5, 0x96603F);
            p.linia(&[(c.0 - 2.5 - pochyl * 0.1, y + 21.0), (c.0 - 2.5, y + 3.0)], 3.0, alfa(0xFFFFFF, 0.25));
        }
        p.elipsa(112.0, 206.0, 106.0, 25.0, 0x7CC36A);
        p.elipsa(112.0, 206.0, 99.0, 21.0, pion(188.0, 0x9BE3E4, 226.0, 0x4FAFD0));
        let f = w(0.0) * 3.0;
        p.linia(&[(34. + f, 203.), (50. + f, 202.)], 2.6, alfa(0xFFFFFF, 0.7));
        p.linia(&[(170. - f, 198.), (184. - f, 199.)], 2.6, alfa(0xFFFFFF, 0.7));
        // Płaski kamień.
        p.plama(&[(60., 206.), (68., 198.), (90., 194.), (136., 194.), (158., 198.), (166., 206.), (156., 217.), (112., 221.), (70., 217.)], pion(204.0, 0xB9B2BF, 221.0, 0x8F87A0));
        p.plama(&[(62., 204.), (72., 197.5), (92., 194.), (134., 194.), (154., 197.5), (164., 204.), (140., 210.), (112., 211.), (84., 210.)], 0xDDD8DE);
    }
    fn domek_przod(&self, p: &mut Plotno, czas: f32) {
        // Lilie przed kamieniem unoszą się na wodzie.
        let f = (czas * 1.5).sin() * 1.2;
        lilia(p, 42.0, 214.0 + f, 20.0, true);
        lilia(p, 182.0, 213.0 - f, 16.0, false);
        lilia(p, 152.0, 222.0 + f * 0.6, 10.0, false);
        for (x, y) in [(80., 221.), (112., 224.)] {
            p.linia(&[(x - 9.0 + f, y), (x + f, y + 1.5), (x + 9.0 + f, y)], 2.6, alfa(0xFFFFFF, 0.75));
        }
    }
}

impl Zwierzak {
    /// Oczy żaby siedzą w jasnych wypukłościach na czubku głowy.
    fn wypuklosci(&self, p: &mut Plotno, z: &Poza) {
        let y = -21.0 + (z.krok * TAU * 2.0).cos() * 1.2 * z.ruch + 3.0 * z.smutek + (z.czas * 1.8).sin() * 0.5;
        // Od tyłu widać krótsze kopułki, które gładko przechodzą w kark.
        let (xs, dol, h) = if z.tyl > 0.5 { ([-27.0, 27.0], 0.0, 27.0) } else { ([-21.0, 34.0], 0.08, 33.0) };
        for x in xs {
            p.elipsa(x, y - 33.0 + h, 21.0, h, pion(y - 33.0, jasniej(self.futro, 0.36), y - 33.0 + 2.0 * h, jasniej(self.futro, dol)));
            // Znaki na czubku wypukłości: tu, bo wzór głowy jest przycięty do jej obrysu.
            let s = if x < 0.0 { 1.0 } else { -1.0 };
            match self.wzor {
                Wzor::Laty => {
                    lata(p, x - 3.0 * s, y - 20.0, 7.5, self.znak);
                    lata(p, x + 11.0 * s, y - 14.0, 4.0, self.znak);
                }
                Wzor::Maska => {
                    p.elipsa(x - 2.0 * s, y - 22.0, 6.0, 4.5, alfa(self.znak, 0.7));
                    p.elipsa(x + 8.0 * s, y - 15.0, 3.6, 2.8, alfa(self.znak, 0.7));
                }
                Wzor::Brodawki => {
                    for (dx, dy, r) in [(-5., -20., 4.2), (5., -24., 3.2), (9., -16., 2.8), (-11., -11., 2.8)] {
                        brodawka(p, x + dx * s, y + dy, r, self);
                    }
                }
                _ => {}
            }
        }
    }
}

/// Nieregularna, zaokrąglona łata; kształt zależy tylko od `r`, żeby nie drgał w ruchu.
fn lata(p: &mut Plotno, x: f32, y: f32, r: f32, k: u32) {
    let q: [P; 7] = std::array::from_fn(|i| {
        let (s, c) = (i as f32 * TAU / 7.0 + r).sin_cos();
        let r = r * (0.92 + 0.1 * (i as f32 * 2.4 + r * 3.0).sin());
        (x + c * r, y + s * r * 0.86)
    });
    p.plama(&q, k);
}

fn brodawka(p: &mut Plotno, x: f32, y: f32, r: f32, k: &Zwierzak) {
    p.elipsa(x + 0.6, y + 1.2, r, r * 0.9, alfa(k.znak, 0.7));
    p.elipsa(x, y, r * 0.85, r * 0.75, jasniej(k.futro, 0.3));
}

fn lilia(p: &mut Plotno, x: f32, y: f32, r: f32, kwiat: bool) {
    p.grupa(|p| {
        p.przesun(x, y);
        p.skaluj(1.0, 0.42, 0.0, 0.0);
        // Liść z klinem wyciętym z prawej.
        let mut brzeg: Vec<P> = (0..=20).map(|i| (0.45 + (TAU - 0.9) * i as f32 / 20.0).sin_cos()).map(|(s, c)| (c * r, s * r)).collect();
        brzeg.push((r * 0.15, 0.0));
        let w = wielokat(&brzeg);
        p.wypelnij(&w, 0x5DB45A);
        p.obrysuj(&w, 3.0, 0x7FCB69);
        for a in [1.4_f32, 2.5, 3.8, 4.9] {
            p.linia(&[(0., 0.), (a.cos() * r * 0.75, a.sin() * r * 0.75)], 2.0, alfa(0xD9F5B8, 0.6));
        }
    });
    if kwiat {
        for (a, k) in [(-64., 0xF58FB0), (64., 0xF58FB0), (-34., 0xFFAEC6), (34., 0xFFAEC6), (0., 0xFFD0DE)] {
            p.grupa(|p| {
                p.przesun(x - 3.0, y - 1.0);
                p.obroc(a, 0.0, 0.0);
                p.plama(&[(0., 1.), (-4.5, -8.), (0., -17.), (4.5, -8.)], k);
            });
        }
        p.elipsa(x - 3.0, y - 3.5, 3.6, 2.8, 0xFFD75E);
    }
}

/// Odmiany do wyboru w oknie; pierwsza jest domyślna.
pub const ODMIANY: &[super::Odmiana] = &[
    ("Żaba wodna", &WODNA),
    ("Rzekotka drzewna", &Zwierzak { futro: 0x7ED348, brzuch: 0xFFFBE8, lapki: 0x74C73F, znak: 0x5A4433, wzor: Wzor::Pas, oko: Some((0xD9A441, (6.5, 8.0))) }),
    ("Chwytnica kolorowa", &Zwierzak { futro: 0x62CC4E, brzuch: 0xFFF6E0, lapki: 0xFF8F3F, znak: 0x3F6FD8, wzor: Wzor::Prazki, oko: Some((0xF2382F, (3.6, 9.0))) }),
    ("Drzewołaz niebieski", &Zwierzak { futro: 0x3F94EE, brzuch: 0x86C6FB, lapki: 0x2C6BD0, znak: 0x232A4D, wzor: Wzor::Laty, oko: None }),
    ("Żaba trawna", &Zwierzak { futro: 0xC4935C, brzuch: 0xFBEBCB, lapki: 0xB5834F, znak: 0x5F4034, wzor: Wzor::Maska, oko: Some((0xD79A3C, (7.0, 8.0))) }),
    ("Ropucha szara", &Zwierzak { futro: 0xB09B6C, brzuch: 0xF3E7C6, lapki: 0xA08A5E, znak: 0x7A6240, wzor: Wzor::Brodawki, oko: Some((0xF08A2A, (7.0, 5.5))) }),
];

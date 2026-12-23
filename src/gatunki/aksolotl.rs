use super::{pandka::{druga_czesc, kolysze}, zolw::{plynnie, szeroki_usmiech, teczowki}};
use crate::{plotno::*, ptak::gorka, szkielet::*};
use std::f32::consts::{PI, TAU};

/// Umaszczenie.
pub struct Zwierzak {
    futro: u32,
    lapki: u32,
    skrzela: u32,
    pletwa: [u32; 2],
    brzuch: u32,
    brodka: u32,
    piegi: u32,
    /// Ciemne łaty na całym ciele.
    laty: Option<u32>,
    /// Ciemne futro: jaśniejsza buzia, żeby było widać oczy i uśmiech.
    maska: Option<u32>,
    /// Kolor tęczówek i półosie źrenicy, gdy inne niż u wszystkich zwierzaków.
    oczy: Option<(u32, P)>,
}
/// Machanie łapką w odruchu: jak wysoko jest i wychylenie -1..1.
fn machanie(k: f32) -> P {
    let w = plynnie(0.24, 0.34, k) - plynnie(0.86, 0.94, k);
    (w, (k * 45.0).sin() * w)
}

impl Postac for Zwierzak {
    fn futro(&self) -> u32 {
        self.futro
    }
    fn lapki(&self) -> u32 {
        self.lapki
    }
    fn ogon(&self, p: &mut Plotno, z: &Poza) {
        let m = rytm(z.czas, 2.4, 11.0, z.radosc, 0.0) * lerp(5.0, 13.0, z.radosc) * (1.0 - z.sen * 0.8) + (z.krok * TAU).sin() * 6.0 * z.ruch;
        p.przesun(0.0, 4.0 - 4.0 * z.siad - 9.0 * z.tyl);
        p.obroc(m + 10.0 * (1.0 - z.sen) + 10.0 * z.siad - 20.0 * z.smutek, 0.0, 0.0);
        let s = lerp(1.0, 0.78, z.sen);
        p.skaluj(s, s, 0.0, 0.0);
        // Szeroka jasna płetwa z falującym brzegiem, w środku różowy ogon.
        let f = (z.czas * 3.0).sin() * 1.5;
        // Od tyłu nasada zwęża się i wtapia w plecy.
        let nasada = z.tyl;
        p.plama(&[(30. - 14. * nasada, -26. + 10. * nasada), (6., -20.), (-14., -25. + f), (-36., -24.), (-54., -12. - f), (-57., 2.), (-44., 14.), (-24., 17. + f), (12., 18.)], pion(-26.0, self.pletwa[0], 20.0, self.pletwa[1]));
        for (a, b) in [((-20., -8.), (-26., -18.)), ((-32., -6.), (-41., -15.)), ((-24., 4.), (-32., 11.)), ((-37., 2.), (-47., 4.))] {
            p.linia(&[a, b], 2.6, alfa(self.skrzela, 0.35));
        }
        p.plama(&[(14. + 12. * nasada, -13.), (-12., -9. - 2. * nasada), (-34., -4.), (-44., -2.), (-34., 2.), (-12., 9.), (14. + 8. * nasada, 14. - 6. * nasada)], ciemniej(self.futro, 0.05 + 0.08 * nasada));
        if let Some(k) = self.laty {
            for (x, y, r) in [(-6., -2., 4.5), (-20., 2., 3.4), (-30., -2., 2.6), (-24., -16., 3.4), (-43., -11., 3.8), (-36., 9., 3.2)] {
                p.elipsa(x, y, r * 1.2, r, alfa(k, 0.5));
            }
        }
    }
    fn wzor_tulowia(&self, p: &mut Plotno, z: &Poza) {
        let siad = z.siad.max(z.slupek);
        p.elipsa(lerp(132.0, 138.0, z.sen), lerp(lerp(194.0, 186.0, siad), 210.0, z.sen), 44.0, lerp(23.0, 38.0, siad * (1.0 - z.sen)), self.brzuch);
        let (x, y) = lerp_p(lerp_p((80., 158.), (80., 174.), z.siad), (72., 178.), z.sen);
        for (dx, dy, r) in [(0., 0., 3.6), (9., -8., 2.8), (-6., 11., 2.6), (12., 5., 2.4)] {
            p.elipsa(x + dx, y + dy, r, r, alfa(self.piegi, 0.5));
        }
        if let Some(k) = self.laty {
            for (dx, dy, r) in [(-9., -2., 5.0), (22., -10., 6.0), (24., 6., 4.2), (3., 20., 4.6), (40., -6., 4.6), (-12., 22., 4.0)] {
                p.elipsa(x + dx, y + dy, r * 1.2, r, alfa(k, 0.5));
            }
        }
    }
    fn uszy_tyl(&self, p: &mut Plotno, z: &Poza) {
        // Od tyłu rysuje je dopiero `tyl_uszu`.
        if z.tyl > 0.5 {
            return;
        }
        // Sześć pierzastych skrzeli: falują jak w wodzie, w kroku doganiają głowę, w odruchu się stroszą.
        let stroszy = plynnie(0.04, 0.14, z.odruch) - plynnie(0.82, 0.96, z.odruch) + 0.25 * (PI * ((z.odruch - 0.08) / 0.12).clamp(0.0, 1.0)).sin();
        for (s, x) in [(-1.0, -44.0), (1.0, 44.0)] {
            for (i, (y, kat, d)) in [(16., 24., 33.), (-24., -48., 37.), (-4., -13., 39.)].into_iter().enumerate() {
                p.grupa(|p| {
                    // Słuchawki rozsuwają skrzela: górne w górę, dolne w dół, a środkowe wystaje zza nausznika.
                    p.przesun(x + s * [0.0, -3.0, 9.0][i] * z.sluchawki, y + [7.0, -5.0, 6.0][i] * z.sluchawki);
                    p.skaluj(s, 1.0, 0.0, 0.0);
                    let fala = rytm(z.czas, 2.2, 9.0, z.radosc, i as f32 * 1.1 + s) * lerp(4.0, 7.0, z.radosc) + (z.krok * TAU * 2.0 - 0.8).cos() * 7.0 * z.ruch;
                    p.obroc(kat + fala * (1.0 - z.sen * 0.6) + 22.0 * z.smutek - 12.0 * z.zlosc - [-10.0, 14.0, 2.0][i] * stroszy, 0.0, 0.0);
                    let w = lerp(1.0, 0.8, z.sen) + 0.32 * stroszy;
                    p.skaluj(w, w, 0.0, 0.0);
                    skrzele(p, d, self.skrzela);
                });
            }
        }
    }
    fn tyl_tulowia(&self, p: &mut Plotno, _z: &Poza) {
        for (x, y, r) in [(84., 160., 3.6), (92., 148., 2.8), (134., 156., 3.2), (127., 145., 2.6), (139., 172., 2.6), (130., 184., 3.2)] {
            p.elipsa(x, y, r, r, alfa(self.piegi, 0.5));
        }
        if let Some(k) = self.laty {
            for (x, y, r) in [(82., 146., 5.0), (92., 166., 6.0), (128., 168., 5.6), (138., 148., 5.0), (122., 192., 5.4), (80., 180., 5.0), (145., 186., 4.6)] {
                p.elipsa(x, y, r * 1.2, r, alfa(k, 0.5));
            }
        }
    }
    fn tyl_glowy(&self, p: &mut Plotno, _z: &Poza) {
        for (x, y, r) in [(-18., -33., 3.8), (-7., -37., 2.8), (-27., -26., 2.6), (18., -34., 3.4), (27., -27., 2.5), (6., -29., 2.6)] {
            p.elipsa(x, y, r, r * 0.85, alfa(self.piegi, 0.5));
        }
        if let Some(k) = self.laty {
            for (x, y, r) in [(-22., -14., 6.0), (4., -18., 6.4), (24., -8., 5.4), (-8., 4., 5.0), (14., 14., 5.6), (-20., 22., 5.0), (4., 32., 4.0), (32., 22., 4.0)] {
                p.elipsa(x, y, r * 1.2, r, alfa(k, 0.5));
            }
        }
    }
    /// Od tyłu skrzela wyrastają przed głową, bliżej nas.
    fn tyl_uszu(&self, p: &mut Plotno, z: &Poza) {
        self.uszy_tyl(p, &Poza { tyl: 0.0, ..*z });
    }
    /// Płetwa biegnie wzdłuż grzbietu aż do ogona.
    fn tyl_grzbiet(&self, p: &mut Plotno, z: &Poza) {
        if z.stroj.kurtka || z.stroj.plecy {
            return;
        }
        let f = (z.czas * 3.0).sin() * 1.2;
        p.plama(&[(110., 134.), (114. + f, 148.), (113., 160.), (116. - f, 174.), (112., 188.), (100., 200.), (96., 192.), (105., 178.), (106., 160.), (107., 146.)], pion(134.0, self.pletwa[0], 200.0, self.pletwa[1]));
    }
    /// Pływa nad ziemią, wiosłując ogonem, a potem na dwóch łapkach faluje jak wodorost.
    fn ruch_tanca(&self, b: f32, z: &mut Poza) -> Option<Uklad> {
        let (t, przy_dnie, bok, s) = (b.rem_euclid(8.0), druga_czesc(b), na_boki(b), (b * TAU / 4.0).sin());
        let plynie = plynnie(0.0, 0.8, t) - plynnie(3.2, 4.0, t);
        // W toni płynie łagodną falą: pyszczkiem w górę, potem w dół.
        let nurkuje = -10.0 * (b * TAU / 4.0).cos();
        // Na dnie, rozpłaszczony, wije się głową i ogonem w przeciwne strony, a na 7 wyskakuje po łyk powietrza.
        let (lyk, wije) = (gorka(t, 6.2, 7.8), przy_dnie * (1.0 - gorka(t, 5.8, 8.2)));
        (z.krok, z.ruch) = ((b * 0.5).rem_euclid(1.0).max(0.001), 0.7 * plynie + 0.6 * wije);
        z.radosc = (6.9..7.7).contains(&t) as u8 as f32;
        z.pysk = 0.8 * gorka(t, 6.4, 7.3);
        z.patrz = (0.3, -0.5 * plynie - 0.8 * lyk);
        z.glowa = (8.0 * bok * wije, 3.0 * bum(b) - 4.0 * lyk, 5.0 * bok * plynie + 13.0 * bok * wije - 6.0 * lyk);
        z.merda = lerp(20.0 * na_boki(b - 0.3), 24.0 * na_boki(b - 0.3) * wije - 14.0 * lyk, przy_dnie);
        let u = kolysze(5.0 * bok * wije, 26.0);
        Some(Uklad {
            dx: u.dx + 15.0 * s * plynie,
            lot: u.lot + (24.0 + 9.0 * (1.0 - bum(b))) * plynie + 32.0 * lyk,
            obrot: u.obrot + nurkuje * plynie - 15.0 * lyk,
            sx: 1.0 + 0.05 * wije + 0.05 * gorka(t, 5.7, 6.5),
            sy: 1.0 - 0.1 * wije - 0.1 * gorka(t, 5.7, 6.5) + 0.05 * lyk,
        })
    }
    fn wzor_glowy(&self, p: &mut Plotno, _z: &Poza) {
        if let Some(k) = self.maska {
            p.elipsa(8.0, 16.0, 52.0, 42.0, Farba::Promien { s: (8.0, 14.0), r: 42.0, c0: kolor(k, 1.0), c1: kolor(k, 0.0) });
        }
        p.elipsa(8.0, 44.0, 42.0, 24.0, self.brodka);
        for (x, y, r) in [(-14., -33., 3.8), (-4., -37., 2.8), (-22., -26., 2.6), (26., -34., 3.4), (35., -27., 2.5)] {
            p.elipsa(x, y, r, r * 0.85, alfa(self.piegi, 0.5));
        }
        if let Some(k) = self.laty {
            for (x, y, r) in [(-36., -16., 6.0), (10., -30., 6.4), (12., -14., 4.0), (43., -14., 5.4), (-44., 4., 4.4), (49., 6., 4.0), (-25., 33., 3.6), (38., 34., 3.4)] {
                p.elipsa(x, y, r * 1.2, r, alfa(k, 0.5));
            }
        }
    }
    fn pyszczek(&self, p: &mut Plotno, z: &Poza) {
        if let Some((k, zrenica)) = self.oczy {
            teczowki(p, self.oczy(), z, k, zrenica);
        }
        szeroki_usmiech(p, 8.0, 22.0, 13.5, z);
    }

    fn sztuczka(&self) -> (&'static str, f32) {
        ("Puszcza bąbelki", 3.4)
    }
    fn odruch(&self) -> (&'static str, f32) {
        ("Stroszy skrzela i macha", 2.8)
    }
    fn ruch_odruchu(&self, k: f32, z: &mut Poza) -> Uklad {
        z.slupek = 1.0;
        let (w, macha) = machanie(k);
        z.lapki.0 = w.min(0.25); // chowa się pod łapką z `efekty`
        z.radosc = plynnie(0.4, 0.46, k) - plynnie(0.92, 1.0, k);
        z.pysk = 0.8 * (plynnie(0.03, 0.08, k) - plynnie(0.22, 0.32, k));
        // Najpierw podskakuje ze zdziwienia, potem buja się w rytm machania.
        let u = ((k - 0.03) / 0.16).clamp(0.0, 1.0);
        Uklad { lot: 14.0 * (u * PI).sin(), obrot: -3.0 * w + 3.5 * macha, sy: 1.0 + 0.05 * (u * TAU).sin(), sx: 1.0 - 0.04 * (u * TAU).sin(), ..Default::default() }
    }
    fn efekty(&self, p: &mut Plotno, z: &Poza) {
        // Machająca łapka na wierzchu, bo skrzela i głowa zasłoniłyby tę ze szkieletu.
        let (w, macha) = machanie(z.odruch);
        if w > 0.01 && z.slupek > 0.8 {
            let (rekaw, but) = (z.stroj.rekaw(), z.stroj.rekawiczki.then_some(But::Rekawiczka));
            p.grupa(|p| {
                p.obroc(14.0 * macha + 5.0 * w, 101.0, 151.0);
                lapka(p, self, ((101.0, 151.0), lerp_p((114.0, 167.0), (56.0, 111.0), w)), false, rekaw, but);
            });
        }
    }
    fn calosc(&self, p: &mut Plotno, z: &Poza) -> bool {
        let t = z.trik;
        if t <= 0.0 {
            return false;
        }
        let w = plynnie(0.12, 0.38, t) - plynnie(0.78, 0.96, t);
        let wys = if z.stroj.czapka { 4.0 } else { 21.0 };
        let kolysz = (t * PI * 5.0).sin() * w;
        let uklad = Uklad { dx: kolysz * 4.0, lot: wys * w + kolysz.abs() * 2.0, obrot: -5.0 * w + kolysz * 3.0, ..Default::default() };
        // Dmucha seriami, w środku lotu mruży oczy ze szczęścia.
        let dmucha = plynnie(0.04, 0.1, t) - plynnie(0.62, 0.7, t);
        let z0 = Poza {
            trik: 0.0,
            wisi: z.wisi.max(w),
            ruch: z.ruch * (1.0 - w),
            pysk: z.pysk.max(dmucha * (0.35 + 0.25 * (t * 60.0).sin())),
            radosc: if t > 0.68 && t < 0.92 { 1.0 } else { z.radosc },
            patrz: lerp_p(z.patrz, (0.7, -0.6), dmucha),
            ..*z
        };
        // Drobne bąbelki w tle: na chwilę jest jak pod wodą.
        for i in 0..8 {
            let u = (t - 0.1 - i as f32 * 0.06) / 0.38;
            if (0.0..1.0).contains(&u) {
                let x = [34., 206., 58., 188., 24., 220., 76., 172.][i] + (u * 8.0 + i as f32).sin() * 4.0;
                babelek(p, x, 206.0 - 182.0 * u, [7.0, 5.0, 4.5, 6.5, 5.0, 4.0, 6.0, 5.0][i] * plynnie(0.0, 0.2, u) * (1.0 - plynnie(0.88, 1.0, u)), 1.0);
            }
        }
        p.grupa(|p| {
            uklad.zastosuj(p);
            rysuj(p, self, &z0);
        });
        let pysk = miejsce_pyska(self, &z0);
        for i in 0..11 {
            let u = (t - 0.06 - i as f32 * 0.052) / 0.3;
            if !(0.0..1.0).contains(&u) {
                continue;
            }
            // Bąbelek mija oko dołem, potem płynie w górę i znika.
            let skad = uklad.punkt((pysk.0 + 7.0, pysk.1 + 4.0));
            let x = lerp(skad.0, [206.0, 222.0, 198.0, 214.0][i % 4], plynnie(0.0, 0.42, u)) + (u * 9.0 + i as f32).sin() * 3.0;
            let w_gore = ((u - 0.2) / 0.8).max(0.0).powf(1.4);
            let y = lerp(skad.1 + 7.0 * plynnie(0.0, 0.2, u), 20.0, w_gore);
            let r = [9.5, 6.0, 8.0, 5.0][i % 4] * plynnie(0.0, 0.4, u) * (1.0 - plynnie(0.9, 1.0, u));
            babelek(p, x, y, r, 1.0);
        }
        true
    }

    fn domek(&self) -> &'static str {
        "akwarium"
    }
    fn w_domku(&self) -> P {
        (-1.0, -8.0)
    }
    fn domek_tyl(&self, p: &mut Plotno, czas: f32) {
        let szyba = wielokat(&[(26., 72.), (198., 72.), (198., 214.), (26., 214.)]);
        p.wypelnij(&szyba, 0xE6F8FC);
        p.obrysuj(&szyba, 14.0, 0xE6F8FC);
        let woda = wielokat(&[(24., 88.), (200., 88.), (200., 214.), (24., 214.)]);
        p.wypelnij(&woda, pion(88.0, 0xB5ECF5, 214.0, 0x63B9E0));
        // Snopy światła z góry.
        for x in [60.0, 118.0, 160.0] {
            p.wypelnij(&wielokat(&[(x, 88.), (x + 16.0, 88.), (x - 6.0, 206.), (x - 34.0, 206.)]), alfa(0xFFFFFF, 0.13));
        }
        p.grupa(|p| {
            p.skaluj(0.92, 0.9, 50.0, 208.0);
            zamek(p, czas);
        });
        // Wodorosty.
        for (x, wys, k, faza) in [(168., 78., 0x5DBB7B, 0.0), (184., 98., 0x46A56E, 1.0), (152., 46., 0x7CCB78, 2.0), (34., 44., 0x5DBB7B, 3.0)] {
            let f = |h: f32| (czas * 1.5 + faza + h * 3.0).sin() * 7.0 * h;
            let os: Vec<P> = (0..=5).map(|i| i as f32 / 5.0).map(|h| (x + f(h), 206.0 - wys * h)).collect();
            p.linia(&os, 6.0, k);
            for (i, q) in os.iter().enumerate().skip(1) {
                let d = if i % 2 == 0 { 7.0 } else { -7.0 };
                p.linia(&[(q.0, q.1 + 6.0), (q.0 + d, q.1)], 6.0, k);
            }
        }
        for i in 0..5 {
            let t = (czas * 0.22 + i as f32 * 0.2).fract();
            babelek(p, [142., 44., 176., 100., 150.][i] + (t * 14.0 + i as f32).sin() * 3.0, 200.0 - t * 108.0, [4.0, 3.0, 5.0, 3.5, 2.6][i], (t * 6.0).min((1.0 - t) * 6.0).min(1.0));
        }
        p.plama(&[(24., 216.), (24., 201.), (70., 196.), (112., 199.), (156., 196.), (200., 201.), (200., 216.), (112., 218.)], 0xFBE3B2);
    }
    fn domek_przod(&self, p: &mut Plotno, czas: f32) {
        p.plama(&[(24., 218.), (24., 209.), (66., 207.), (112., 208.5), (160., 207.), (200., 209.), (200., 218.), (112., 220.)], pion(206.0, 0xFDEBC4, 219.0, 0xEBC88B));
        for (x, y, r, k) in [(40., 213., 4.5, 0xF59BB1), (52., 215., 3.4, 0xFFFFFF), (150., 214., 4.0, 0x9AD3E8), (186., 213., 5.0, 0xC9A8E6), (96., 215.5, 3.0, 0xF7B26A)] {
            p.elipsa(x, y, r, r * 0.75, k);
        }
        let f = |x: f32| (czas * 1.8 + x * 0.07).sin() * 1.4;
        let fala: Vec<P> = (0..=8).map(|i| 24.0 + i as f32 * 22.0).map(|x| (x, 88.0 + f(x))).collect();
        p.linia(&fala, 3.5, alfa(0xFFFFFF, 0.9));
        // Szyba: odblask, ramka i podstawa.
        p.linia(&[(36., 104.), (36., 150.)], 5.0, alfa(0xFFFFFF, 0.65));
        p.linia(&[(36., 162.), (36., 170.)], 5.0, alfa(0xFFFFFF, 0.65));
        p.obrysuj(&wielokat(&[(22., 70.), (202., 70.), (202., 218.), (22., 218.)]), 6.0, 0x8FC9DD);
        p.linia(&[(20., 69.), (204., 69.)], 10.0, 0x5E8FB8);
        p.linia(&[(20., 220.), (204., 220.)], 10.0, 0x5E8FB8);
        p.linia(&[(22., 67.), (202., 67.)], 2.6, alfa(0xFFFFFF, 0.4));
    }
}

/// Pierzaste skrzele rosnące w prawo od (0,0).
fn skrzele(p: &mut Plotno, d: f32, k: u32) {
    let os = |t: f32| (d * t, -7.0 * (t * PI).sin() * t);
    for i in 1..=6 {
        let t = i as f32 / 6.0;
        let (x, y) = os(t);
        let l = 10.5 - 5.0 * t;
        for s in [-1.0, 1.0] {
            p.linia(&[(x - 3.0, y), (x + l * 0.55, y + s * l)], 5.2, if i % 2 == 0 { k } else { jasniej(k, 0.16) });
        }
    }
    p.linia(&[(-8., 0.), os(0.3), os(0.65), os(1.0)], 7.5, jasniej(k, 0.32));
}

fn babelek(p: &mut Plotno, x: f32, y: f32, r: f32, a: f32) {
    if r < 0.5 || a < 0.02 {
        return;
    }
    p.elipsa(x, y, r, r, alfa(0xBFEBFA, 0.75 * a));
    p.elipsa(x + r * 0.12, y + r * 0.15, r * 0.72, r * 0.72, alfa(0xE8FAFF, 0.6 * a));
    p.elipsa(x - r * 0.35, y - r * 0.38, r * 0.26, r * 0.26, alfa(0xFFFFFF, a));
}

fn zamek(p: &mut Plotno, czas: f32) {
    const MUR: u32 = 0xC9B3E8;
    let blanki = |p: &mut Plotno, x0: f32, x1: f32, y: f32, k: u32| {
        let n = ((x1 - x0) / 9.0).round();
        for i in 0..=n as i32 {
            let x = lerp(x0 + 2.5, x1 - 2.5, i as f32 / n);
            p.linia(&[(x, y - 4.0), (x, y + 4.0)], 5.5, k);
        }
    };
    let mur = |x0: f32, y0: f32, x1: f32| wielokat(&[(x0, y0), (x1, y0), (x1, 208.), (x0, 208.)]);
    p.wypelnij(&mur(50., 150., 116.), pion(150.0, MUR, 208.0, ciemniej(MUR, 0.12)));
    blanki(p, 74., 116., 148., MUR);
    p.wypelnij(&mur(44., 122., 76.), pion(122.0, jasniej(MUR, 0.25), 208.0, MUR));
    p.linia(&[(43., 122.), (77., 122.)], 7.0, jasniej(MUR, 0.35));
    let dach = wielokat(&[(43., 117.), (60., 93.), (77., 117.)]);
    p.wypelnij(&dach, 0xF08FAE);
    p.obrysuj(&dach, 5.0, 0xF08FAE);
    p.linia(&[(60., 92.), (60., 80.)], 2.4, 0x9C86C4);
    let f = (czas * 2.4).sin() * 2.5;
    p.plama(&[(60., 79.), (68., 80. + f), (75., 82. - f), (68., 86. + f), (60., 87.)], 0xFFD24D);
    p.elipsa(60.0, 140.0, 5.5, 7.5, 0x6A5596);
    p.plama(&[(90., 210.), (90., 184.), (99., 174.), (108., 184.), (108., 210.)], 0x6A5596);
    for (x, y) in [(66., 164.), (54., 178.), (84., 166.)] {
        p.linia(&[(x - 4.0, y), (x + 4.0, y)], 3.4, alfa(0xFFFFFF, 0.35));
    }
}

/// Odmiany do wyboru w oknie; pierwsza jest domyślna.
pub const ODMIANY: &[super::Odmiana] = &[
    ("Różowy", &ROZOWY),
    ("Dziki", &Zwierzak {
        futro: 0x7F8155,
        lapki: 0x6E7047,
        skrzela: 0x9A4660,
        pletwa: [0xA3A373, 0x8A8B5E],
        brzuch: 0xCDC99C,
        brodka: 0xC2BE90,
        piegi: 0xF3D36A,
        laty: Some(0x3E4430),
        oczy: Some((0xF5C33B, (7.6, 9.8))),
        ..ROZOWY
    }),
    ("Złoty", &Zwierzak {
        futro: 0xFBD470,
        lapki: 0xF2C152,
        skrzela: 0xF28571,
        pletwa: [0xFFF0BE, 0xFBDC88],
        brzuch: 0xFFF4D2,
        brodka: 0xFFEFC2,
        piegi: 0xE79A2C,
        oczy: Some((0xE8705C, (5.6, 7.4))),
        ..ROZOWY
    }),
    ("Czarny", &Zwierzak {
        futro: 0x544F66,
        lapki: 0x474259,
        skrzela: 0x7A5C93,
        pletwa: [0x77718C, 0x605A75],
        brzuch: 0x8E88A2,
        brodka: 0xA59EB8,
        piegi: 0x35304A,
        maska: Some(0xA39CB8),
        ..ROZOWY
    }),
    ("Albinos", &Zwierzak {
        futro: 0xFFF3EE,
        lapki: 0xFBE2DD,
        skrzela: 0xE33F52,
        pletwa: [0xFFFFFF, 0xFBE4E1],
        brzuch: 0xFFFFFF,
        brodka: 0xFFFFFF,
        piegi: 0xF6CFCB,
        oczy: Some((0xEE4560, (5.2, 7.0))),
        ..ROZOWY
    }),
];

const ROZOWY: Zwierzak = Zwierzak {
    futro: 0xFDBCCB,
    lapki: 0xF9A9BD,
    skrzela: 0xEE6F92,
    pletwa: [0xFFDCE4, 0xFFC4D2],
    brzuch: 0xFFEDF0,
    brodka: 0xFFE3E9,
    piegi: 0xEE6F92,
    laty: None,
    maska: None,
    oczy: None,
};

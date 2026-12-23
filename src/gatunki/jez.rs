use super::zolw::{plynnie, teczowki};
use crate::{plotno::*, szkielet::*};
use std::f32::consts::{PI, TAU};

pub struct Zwierzak {
    /// Futro z igiełkami na głowie i grzbiecie.
    kolce: u32,
    /// Czubki kolców (warstwa z tyłu) i ich środek (warstwa z przodu).
    czubki: u32,
    srodek: u32,
    igly: u32,
    buzia: u32,
    pyszczek: u32,
    lapki: u32,
    ucho: (u32, u32),
    /// 1 = zwykłe uszka, więcej = długie uszy jeża uszatego.
    dlugie_uszy: f32,
    nos: u32,
    oko: Option<u32>,
    /// Białe łaty kolców.
    laty: Option<u32>,
}
const EUROPEJSKI: Zwierzak = Zwierzak {
    kolce: 0x9A6448,
    czubki: 0x885545,
    srodek: 0x9A6448,
    igly: 0xC7A68E,
    buzia: 0xFCEBD0,
    pyszczek: 0xFFF8E8,
    lapki: 0xF3CFA2,
    ucho: (0xE8B98A, 0xF79C98),
    dlugie_uszy: 1.0,
    nos: CIEMNY,
    oko: None,
    laty: None,
};

/// Kępka miękkich kolców na łuku elipsy (kąty w stopniach, 270 = góra); obrys zaokrągla czubki.
fn kolce(p: &mut Plotno, s: P, (rx, ry): P, (od, do_): P, n: usize, dlugosc: f32, k: u32) {
    let punkty: Vec<P> = (0..=n * 2)
        .map(|i| {
            let d = if i % 2 == 1 { dlugosc } else { 0.0 };
            let (sn, cs) = lerp(od, do_, i as f32 / (n * 2) as f32).to_radians().sin_cos();
            (s.0 + cs * (rx + d), s.1 + sn * (ry + d))
        })
        .collect();
    let w = wielokat(&punkty);
    p.wypelnij(&w, k);
    p.obrysuj(&w, 6.0, k);
}

/// Krótkie jasne kreseczki: igiełki w środku futra.
fn igly(p: &mut Plotno, k: u32, punkty: &[P], kat: impl Fn(P) -> f32) {
    for &(x, y) in punkty {
        let (s, c) = kat((x, y)).to_radians().sin_cos();
        p.linia(&[(x, y), (x + c * 8.0, y + s * 8.0)], 3.4, alfa(k, 0.8));
    }
}

/// Kolce stają dęba w odruchu.
fn strosz(k: f32) -> f32 {
    plynnie(0.08, 0.17, k) - plynnie(0.72, 0.9, k)
}
/// Trzy fuknięcia, każde z podskokiem.
fn fuk(k: f32) -> [f32; 3] {
    [0.17, 0.36, 0.55].map(|s| ((k - s) / 0.17).clamp(0.0, 1.0))
}

fn dlugosc(z: &Poza) -> f32 {
    // Złość stroszy kolce, smutek je kładzie, a w tańcu jeżą się przy każdym kiwnięciu głową.
    let s = strosz(z.odruch);
    s * (11.0 + (z.czas * 42.0).sin() * 1.3) + 11.0 + 5.0 * z.zlosc - 4.0 * z.smutek + 0.8 * z.glowa.1.max(0.0) + 6.0 * (-z.lapki.0).clamp(0.0, 1.0) + rytm(z.czas, 2.0, 14.0, z.radosc, 0.0) * lerp(0.7, 1.8, z.radosc)
}

/// Środek zwiniętej kulki w trakcie sztuczki: turla się w prawo, w lewo i wraca.
fn kulka_x(t: f32) -> f32 {
    112.0 + 56.0 * plynnie(0.16, 0.36, t) - 98.0 * plynnie(0.36, 0.66, t) + 42.0 * plynnie(0.66, 0.86, t)
}

impl Zwierzak {
    /// Od tyłu cały jest w kolcach: krąg ledwo ciemniejszy od futra i jasne igiełki.
    fn warstwy(&self, p: &mut Plotno, s: P, r: P, z: &Poza) {
        kolce(p, s, (r.0 * 0.6, r.1 * 0.6), (0., 360.), 13, dlugosc(z) * 0.7, ciemniej(self.kolce, 0.07));
        for (t, n) in [(0.82, 14), (0.5, 9), (0.16, 4)] {
            let q: Vec<P> = (0..n).map(|i| ((i as f32 + 0.5) * TAU / n as f32).sin_cos()).map(|(sn, cs)| (s.0 + cs * r.0 * t, s.1 + sn * r.1 * t)).collect();
            igly(p, self.igly, &q, |(x, y)| (y - s.1).atan2(x - s.0).to_degrees());
        }
    }
}
impl Postac for Zwierzak {
    fn futro(&self) -> u32 {
        self.kolce
    }
    fn lapki(&self) -> u32 {
        self.lapki
    }
    fn ogon(&self, p: &mut Plotno, z: &Poza) {
        if z.tyl > 0.5 {
            return; // Kolce na plecach rysuje wtedy `tyl_za_cialem`.
        }
        // Kolce na grzbiecie wystają zza tułowia, więc ubranka leżą na wierzchu.
        let poza4 = |a: P, b: P, c: P, d: P| lerp_p(lerp_p(lerp_p(a, b, z.siad), c, z.sen), d, z.slupek);
        let s = poza4((38., 6.), (34., -12.), (42., 0.), (28., -28.));
        let r = poza4((48., 34.), (46., 40.), (50., 32.), (39., 44.));
        p.obroc(lerp(lerp(-4.0, -24.0, z.siad) * (1.0 - z.sen), -46.0, z.slupek), s.0, s.1);
        let d = dlugosc(z);
        kolce(p, s, r, (150., 330.), 10, d, self.czubki);
        kolce(p, (s.0 + 2.0, s.1 + 3.0), (r.0 - 4.0, r.1 - 4.0), (158., 330.), 9, d * 0.8, self.srodek);
        if let Some(k) = self.laty {
            // Te same kąty co pod spodem, żeby białe kolce trafiały dokładnie w brązowe.
            kolce(p, s, r, (186., 222.), 2, d, ciemniej(k, 0.1));
            kolce(p, (s.0 + 2.0, s.1 + 3.0), (r.0 - 4.0, r.1 - 4.0), (177.1, 234.4), 3, d * 0.8, k);
        }
    }
    fn wzor_tulowia(&self, p: &mut Plotno, z: &Poza) {
        let poza3 = |a: P, b: P, c: P| lerp_p(lerp_p(a, b, z.siad), c, z.sen);
        let (x, y) = poza3((92., 152.), (84., 166.), (80., 172.));
        let siad = z.siad.max(z.slupek);
        p.elipsa(lerp(138.0, 142.0, z.sen), lerp(lerp(196.0, 190.0, siad), 210.0, z.sen), 48.0, lerp(24.0, 36.0, siad * (1.0 - z.sen)), self.buzia);
        if let Some(k) = self.laty {
            p.plama(&[(x - 34.0, y - 6.0), (x - 18.0, y - 20.0), (x - 2.0, y - 12.0), (x - 6.0, y + 3.0), (x - 24.0, y + 10.0)], k);
        }
        igly(p, self.igly, &[(x - 22.0, y + 4.0), (x - 12.0, y - 8.0), (x - 8.0, y + 12.0), (x + 4.0, y + 2.0), (x + 12.0, y + 15.0), (x + 20.0, y + 4.0)], |_| 215.0);
    }
    fn uszy_tyl(&self, p: &mut Plotno, z: &Poza) {
        let d = dlugosc(z);
        if z.tyl > 0.5 {
            // Zza kolców wystają same koniuszki uszu; nad kubełkiem długie uszy kładą się w tył.
            for s in [-1.0, 1.0] {
                p.grupa(|p| {
                    p.przesun(s * 43.0, -36.0);
                    p.obroc(s * 28.0 - 65.0 * z.siega.0, 0.0, 0.0);
                    // Długie uszy z przodu leżą na kolcach, więc stąd widać z nich niewiele więcej.
                    let d = lerp(1.0, self.dlugie_uszy, 0.3);
                    p.skaluj(1.0, d, 0.0, 9.0);
                    p.elipsa(0.0, -8.0, 11.0, 12.0, self.ucho.0);
                });
            }
            kolce(p, (0., -3.), (56., 50.), (0., 360.), 22, d, self.czubki);
            kolce(p, (0., -2.), (52., 46.), (9., 369.), 20, d * 0.85, self.srodek);
            if let Some(k) = self.laty {
                kolce(p, (0., -3.), (56., 50.), (196.36, 261.82), 4, d, ciemniej(k, 0.1));
                kolce(p, (0., -2.), (52., 46.), (189., 261.), 4, d * 0.85, k);
            }
            return;
        }
        kolce(p, (-3., -4.), (57., 51.), (150., 388.), 15, d, self.czubki);
        kolce(p, (-3., -2.), (53., 47.), (156., 382.), 14, d * 0.85, self.srodek);
        if let Some(k) = self.laty {
            kolce(p, (-3., -4.), (57., 51.), (276.93, 340.4), 4, d, ciemniej(k, 0.1));
            kolce(p, (-3., -2.), (53., 47.), (269., 349.7), 5, d * 0.85, k);
        }
    }
    fn wzor_glowy(&self, p: &mut Plotno, _z: &Poza) {
        if let Some(k) = self.laty {
            p.plama(&[(-4., -56.), (1., -36.), (14., -27.), (30., -25.), (46., -18.), (66., -14.), (50., -60.)], k);
        }
        igly(p, self.igly, &[(-14., -34.), (0., -39.), (16., -35.), (30., -28.), (-28., -26.), (-39., -13.), (-45., 3.), (-7., -25.), (10., -26.), (-47., 18.)], |(x, y)| (y - 20.0).atan2(x - 6.0).to_degrees());
        p.plama(&[(8., -8.), (22., -21.), (42., -14.), (55., 6.), (54., 34.), (8., 56.), (-38., 36.), (-40., 6.), (-27., -14.), (-6., -21.)], self.buzia);
    }
    fn pyszczek(&self, p: &mut Plotno, z: &Poza) {
        if let Some(kolor) = self.oko {
            teczowki(p, self.oczy(), z, kolor, (5.5, 7.0));
        }
        p.plama(&[(8., 10.), (17., 14.), (25., 25.), (18., 34.), (8., 36.), (-2., 34.), (-9., 25.), (-1., 14.)], self.pyszczek);
        usmiech(p, 8.0, 22.0, z);
        p.plama(&[(0., 14.), (8., 9.5), (16., 14.), (13., 21.), (8., 23.), (3., 21.)], self.nos);
        p.elipsa(5.5, 13.8, 2.8, 1.8, alfa(0xFFFFFF, 0.8));
        for u in fuk(z.odruch) {
            let r = (u.powf(1.2) * PI).sin() * 12.0;
            if r > 0.3 {
                for (dx, dy, k) in [(0.0, 0.0, 1.0), (10.0, -5.0, 0.8), (11.0, 5.0, 0.65)] {
                    p.elipsa(28.0 + (48.0 + dx) * u, 22.0 + dy * u, r * k, r * k * 0.9, 0xE3EFF7);
                }
            }
        }
    }
    fn uszy_przod(&self, p: &mut Plotno, z: &Poza) {
        if z.tyl > 0.5 {
            return;
        }
        // Zakrywa cienki brązowy prześwit futra na krawędzi brody.
        p.linia(&[(51., 8.), (46., 26.), (24., 42.), (0., 45.), (-25., 42.), (-41., 32.)], 3.0, self.buzia);
        let maj = (z.czas * 1.9).sin() * 3.0 + (z.krok * TAU * 2.0).cos() * 5.0 * z.ruch + 16.0 * z.smutek - 10.0 * z.zlosc;
        for (x, s) in [(-32.0, 1.0), (44.0, -1.0)] {
            p.grupa(|p| {
                p.przesun(x, -20.0);
                p.skaluj(s, 1.0, 0.0, 0.0);
                p.obroc(-24.0 + 11.0 * (self.dlugie_uszy - 1.0) - maj, 0.0, 8.0);
                let d = self.dlugie_uszy;
                p.skaluj(lerp(1.0, d, 0.25), d, 0.0, 9.0);
                p.elipsa(0.0, 0.0, 11.0, 12.0, self.ucho.0);
                p.elipsa(0.5, 1.5, 6.6, 7.6, self.ucho.1);
            });
        }
    }
    fn uklad_glowy(&self, z: &Poza) -> Uklad {
        // Ujemny `trik` przychodzi z `calosc`: tam głowa jest rysowana osobno, na kulce.
        let s = if z.trik < 0.0 { 0.001 } else { 1.0 };
        Uklad { sx: s, sy: s, ..Default::default() }
    }
    /// Z kolcami głowa jest szersza niż kubełek, więc schylona chowa się w ramiona.
    fn tyl_uklad_glowy(&self, z: &Poza) -> Uklad {
        let s = z.siega.0;
        Uklad { dx: -14.0 * s, lot: 7.0 * s, sx: 1.0 - 0.16 * s, sy: 1.0 - 0.14 * s, ..Default::default() }
    }
    fn tyl_za_cialem(&self, p: &mut Plotno, z: &Poza) {
        // Nad kubełkiem pochyla się razem z grzbietem, tak jak w `tyl::rysuj`.
        p.obroc(8.0 * z.siega.0, 110.0, 205.0);
        let d = dlugosc(z);
        kolce(p, (110., 164.), (46., 46.), (145., 395.), 13, d, self.czubki);
        kolce(p, (110., 166.), (43., 43.), (150., 390.), 12, d * 0.8, self.srodek);
        if let Some(k) = self.laty {
            kolce(p, (110., 164.), (46., 46.), (337.31, 375.77), 2, d, ciemniej(k, 0.1));
            kolce(p, (110., 166.), (43., 43.), (330., 370.), 2, d * 0.8, k);
        }
    }
    fn tyl_tulowia(&self, p: &mut Plotno, z: &Poza) {
        self.warstwy(p, (110., 170.), (46., 44.), z);
        if let Some(k) = self.laty {
            p.plama(&[(122., 172.), (134., 156.), (150., 158.), (166., 154.), (168., 188.), (148., 193.), (134., 184.)], k);
        }
    }
    fn tyl_glowy(&self, p: &mut Plotno, z: &Poza) {
        self.warstwy(p, (0., 0.), (50., 44.), z);
        if let Some(k) = self.laty {
            p.plama(&[(6., -56.), (0., -36.), (-13., -27.), (-24., -20.), (-34., -8.), (-60., -6.), (-60., -60.)], k);
        }
    }
    /// Siedzi, buja się całym sobą i w każdym uderzeniu puchnie z nastroszonymi kolcami, a potem skacze jak na koncercie.
    fn ruch_tanca(&self, b: f32, z: &mut Poza) -> Option<Uklad> {
        let (bum, bok, skacze) = (bum(b), na_boki(b), druga_czesc(b));
        let puchnie = 1.0 - skacze;
        // Ujemne `lapki` czyta `dlugosc`.
        z.lapki.0 = -bum * puchnie;
        (z.siad, z.mrug) = (puchnie, puchnie);
        (z.radosc, z.pysk) = (skacze, 0.7 * skacze);
        z.glowa = (5.0 * bok * puchnie, 9.0 * bum, 12.0 * bok);
        z.merda = 8.0 * bok;
        Some(Uklad {
            dx: 9.0 * bok * puchnie,
            lot: 26.0 * (1.0 - bum) * skacze,
            obrot: 8.0 * bok * puchnie,
            sx: 1.0 + 0.07 * bum,
            sy: 1.0 - 0.09 * bum,
        })
    }

    fn odruch(&self) -> (&'static str, f32) {
        ("Stroszy kolce i fuka", 2.6)
    }
    fn ruch_odruchu(&self, k: f32, z: &mut Poza) -> Uklad {
        let s = strosz(k);
        z.zlosc = if k < 0.76 { s } else { 0.0 };
        z.radosc = if k > 0.84 && k < 0.97 { 1.0 } else { 0.0 };
        let hop: f32 = fuk(k).iter().map(|u| (u * PI).sin()).sum();
        let zamach = plynnie(0.0, 0.07, k) - plynnie(0.07, 0.15, k);
        Uklad { lot: 9.0 * hop, sx: 1.0 + 0.05 * s + 0.03 * zamach, sy: 1.0 - 0.06 * zamach + 0.03 * hop, ..Default::default() }
    }

    fn sztuczka(&self) -> (&'static str, f32) {
        ("Turla się w kulce", 2.8)
    }
    fn cien_x(&self, z: &Poza) -> f32 {
        kulka_x(z.trik) - 112.0
    }
    fn calosc(&self, p: &mut Plotno, z: &Poza) -> bool {
        let h = plynnie(0.02, 0.16, z.trik) - plynnie(0.86, 0.98, z.trik);
        if z.trik <= 0.0 || h < 0.001 {
            return false;
        }
        const Y: f32 = 158.0;
        let x = kulka_x(z.trik);
        let obrot = (x - 112.0) * 3.0;
        // Rozciąga się w pędzie, spłaszcza przy zwijaniu.
        let ped = (kulka_x(z.trik + 0.01) - kulka_x(z.trik - 0.01)).abs() / 16.0;
        p.skaluj(1.0 + 0.07 * ped, 1.0 - 0.05 * ped, x, ZIEMIA);
        let z0 = Poza { trik: 0.0, ruch: 0.0, siad: 0.0, sen: 0.0, ..*z };
        if h < 0.99 {
            p.grupa(|p| {
                p.skaluj(1.0 - h, 1.0 - h, 112.0, 172.0);
                rysuj(p, self, &Poza { trik: -1.0, ..z0 });
            });
        }
        p.grupa(|p| {
            p.przesun(x, Y);
            p.obroc(obrot, 0.0, 0.0);
            p.skaluj(h, h, 0.0, 0.0);
            kolce(p, (0., 0.), (42., 42.), (0., 360.), 17, 10.0, self.czubki);
            kolce(p, (0., 0.), (38., 38.), (10., 370.), 15, 9.0, self.srodek);
            if let Some(k) = self.laty {
                kolce(p, (0., 0.), (42., 42.), (275.3, 338.8), 3, 10.0, ciemniej(k, 0.1));
                kolce(p, (0., 0.), (38., 38.), (274., 346.), 3, 9.0, k);
            }
        });
        let g = srodek_glowy(self, &z0);
        p.przesun(lerp(g.0, x, h), lerp(g.1, Y, h));
        p.obroc(obrot, 0.0, 0.0);
        let s = lerp(1.0, 0.66, h);
        p.skaluj(s, s, 0.0, 0.0);
        p.przesun(-g.0, -g.1);
        glowa_na_miejscu(p, self, &Poza { radosc: if h > 0.5 { 1.0 } else { z.radosc }, ..z0 });
        true
    }

    fn domek(&self) -> &'static str {
        "sterta liści"
    }
    fn w_domku(&self) -> P {
        (-6.0, -4.0)
    }
    fn domek_tyl(&self, p: &mut Plotno, czas: f32) {
        p.plama(&[(26., 212.), (28., 168.), (52., 104.), (110., 72.), (170., 102.), (196., 166.), (198., 212.), (112., 220.)], 0xA85532);
        // Od zewnątrz do środka, żeby liście układały się jak dachówki.
        for (r, n) in [(1.0, 15), (0.86, 14), (0.72, 12)] {
            for i in 0..n {
                let a = lerp(180.0, 360.0, i as f32 / (n - 1) as f32).to_radians();
                let (x, y) = (112.0 + a.cos() * 87.0 * r, 200.0 + a.sin() * 128.0 * r);
                let nr = i + n;
                let wiatr = (czas * 1.7 + nr as f32).sin() * 3.0;
                lisc(p, x, y, a.to_degrees() + 90.0 + ((nr * 37) % 50) as f32 - 25.0 + wiatr, 1.0, nr);
            }
        }
        p.plama(&[(56., 208.), (54., 162.), (68., 122.), (94., 103.), (130., 103.), (156., 122.), (170., 162.), (168., 208.), (112., 214.)], promien((112., 200.), 105.0, 0xF2BE77, 0xA85E3C));
        p.elipsa(112.0, 208.0, 56.0, 9.0, 0xF7D79A);
    }
    fn domek_przod(&self, p: &mut Plotno, czas: f32) {
        for i in 0..13 {
            let x = 30.0 + i as f32 * 13.7;
            let bok = ((x - 112.0) / 88.0).abs();
            lisc(p, x, 214.0 - 6.0 * bok * bok, 80.0 + ((i * 53) % 70) as f32 - 35.0, 0.8, i * 3 + 1);
        }
        // Grzybek obok i liść spadający z góry.
        p.linia(&[(190., 212.), (189., 200.)], 11.0, 0xFFF1D8);
        p.plama(&[(172., 198.), (178., 184.), (190., 179.), (202., 185.), (207., 198.), (190., 202.)], pion(180.0, 0xEE5B4F, 202.0, 0xCB3B41));
        for (x, y, r) in [(183., 190., 3.0), (194., 186., 2.4), (199., 194., 2.6)] {
            p.elipsa(x, y, r, r * 0.85, 0xFFF6E8);
        }
        let t = (czas * 0.22).fract();
        p.grupa(|p| {
            p.przesun(196.0 + (t * 9.0).sin() * 9.0, 40.0 + t * 130.0);
            let s = (t * 8.0).min((1.0 - t) * 8.0).min(1.0);
            p.skaluj(s.max(0.01), s.max(0.01), 0.0, 0.0);
            lisc(p, 0.0, 0.0, 30.0 + (t * 9.0).cos() * 40.0, 0.75, 2);
        });
    }
}

fn lisc(p: &mut Plotno, x: f32, y: f32, kat: f32, s: f32, nr: usize) {
    let k = [0xF08A3C, 0xD9563B, 0xF7B944, 0xC96A35, 0xE8743A][nr % 5];
    p.grupa(|p| {
        p.przesun(x, y);
        p.obroc(kat, 0.0, 0.0);
        p.skaluj(s, s, 0.0, 0.0);
        if nr % 3 == 0 {
            // Klonowy.
            let w = wielokat(&[(0., -19.), (5., -9.), (16., -11.), (12., -1.), (17., 7.), (6., 8.), (0., 13.), (-6., 8.), (-17., 7.), (-12., -1.), (-16., -11.), (-5., -9.)]);
            p.wypelnij(&w, k);
            p.obrysuj(&w, 4.0, k);
        } else {
            p.plama(&[(0., -21.), (9., -9.), (10., 5.), (0., 16.), (-10., 5.), (-9., -9.)], pion(-20.0, jasniej(k, 0.18), 16.0, ciemniej(k, 0.1)));
        }
        let zylka = alfa(ciemniej(k, 0.45), 0.5);
        p.linia(&[(0., -13.), (0., 20.)], 2.0, zylka);
        for d in [-1.0, 1.0] {
            p.linia(&[(0., 1.), (6. * d, -5.)], 1.6, zylka);
        }
    });
}

/// Odmiany do wyboru w oknie; pierwsza jest domyślna.
pub const ODMIANY: &[super::Odmiana] = &[
    ("Europejski", &EUROPEJSKI),
    ("Białobrzuchy", &Zwierzak {
        kolce: 0x8F8285,
        czubki: 0xFFF7EA,
        srodek: 0x6B5C62,
        igly: 0xFFF7EA,
        buzia: 0xFFFAF1,
        pyszczek: 0xF1DDCF,
        lapki: 0xF6D9CB,
        ucho: (0xC9B3AE, 0xF5AFA9),
        ..EUROPEJSKI
    }),
    ("Uszaty", &Zwierzak {
        kolce: 0xC79F6E,
        czubki: 0xF3DDB4,
        srodek: 0xB3875A,
        igly: 0xF6E4C2,
        buzia: 0xFFF6E6,
        pyszczek: 0xFFEBD3,
        lapki: 0xF4D6AE,
        ucho: (0xE9C797, 0xF9B3A6),
        dlugie_uszy: 2.35,
        ..EUROPEJSKI
    }),
    ("Cynamonowy", &Zwierzak {
        kolce: 0xDE9F6C,
        czubki: 0xFFF1DC,
        srodek: 0xCB7F4C,
        igly: 0xFFF1DC,
        buzia: 0xFFFAF0,
        pyszczek: 0xFFEDDF,
        lapki: 0xFBD3BF,
        ucho: (0xF2B795, 0xFBA79F),
        nos: 0x9A5348,
        ..EUROPEJSKI
    }),
    ("Łaciaty", &Zwierzak {
        lapki: 0xFBD9C6,
        buzia: 0xFFF6E8,
        laty: Some(0xFFF3E0),
        ..EUROPEJSKI
    }),
    ("Albinos", &Zwierzak {
        kolce: 0xFFF6E9,
        czubki: 0xF0DCCB,
        srodek: 0xFFF3E4,
        igly: 0xE3C6B4,
        buzia: 0xFFFDF9,
        pyszczek: 0xFFEDEA,
        lapki: 0xFFD0C8,
        ucho: (0xFFD6CE, 0xFFA9A6),
        nos: 0xEE7F8D,
        oko: Some(0xE8435E),
        ..EUROPEJSKI
    }),
];

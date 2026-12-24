use super::{
    lis::listek,
    panda::gladko,
    zebra::{na_ciele, na_oczach, nogi, podskok, rekawiczka_na_wierzch},
};
use crate::{plotno::*, szkielet::*};
use std::f32::consts::{PI, TAU};

/// Kucyk szetlandzki: grzywa większa od głowy i szczotki nad kopytami.
pub struct Zwierzak {
    futro: u32,
    lapki: u32,
    /// Pasma grzywy i ogona na zmianę.
    grzywa: [u32; 3],
    /// Pyszczek od góry do dołu.
    pysk: (u32, u32),
    szczotki: u32,
    wzor: Wzor,
}
enum Wzor {
    /// Biała strzałka przez całą głowę.
    Strzalka,
    Gwiazdka,
    /// Jasne „jabłka” na szarej sierści.
    Jablka,
    Laty(u32),
    Gladki,
}

// ---------- Wspólne z jednorożcem ----------
pub type Pasmo = ([P; 5], f32);

/// Pasma włosów: `wiatr` w stopniach odchyla końce do tyłu i w górę, nasada stoi.
pub fn wlosy(p: &mut Plotno, z: &Poza, pasma: &[Pasmo], kolory: &[u32], wiatr: f32) {
    for (i, (os, w)) in pasma.iter().enumerate() {
        let os: [P; 5] = std::array::from_fn(|j| {
            let t = j as f32 / 4.0;
            let fala = rytm(z.czas, 1.8, 4.5, (wiatr / 60.0).clamp(0.0, 1.0), i as f32 * 0.8 - t * 1.8) * 5.0 * (1.0 - 0.7 * z.sen);
            let (s, c) = ((wiatr + fala) * t).to_radians().sin_cos();
            let (dx, dy) = (os[j].0 - os[0].0, os[j].1 - os[0].1);
            (os[0].0 + dx * c - dy * s, os[0].1 + dx * s + dy * c)
        });
        let bok = |i: usize, s: f32| {
            let (dx, dy) = kierunek(os[i.max(1) - 1], os[(i + 1).min(4)]);
            let t = i as f32 / 4.0;
            let r = s * w * 0.5 * (1.0 - t * t * t) * (0.75 + 0.5 * t);
            (os[i].0 - dy * r, os[i].1 + dx * r)
        };
        let k = kolory[i % kolory.len()];
        let ksztalt: Vec<P> = (0..5).map(|i| bok(i, 1.0)).chain((0..4).rev().map(|i| bok(i, -1.0))).collect();
        p.plama(&ksztalt, k);
        p.linia(&[bok(0, 0.45), bok(1, 0.4), bok(2, 0.35), bok(3, 0.2)], w * 0.09, alfa(ciemniej(k, 0.5), 0.3));
        p.linia(&[bok(1, -0.35), bok(2, -0.4), bok(3, -0.35)], w * 0.13, alfa(jasniej(k, 0.45), 0.6));
    }
}
/// We śnie głowa leży na ziemi, więc końce pasm układają się na niej.
pub fn na_ziemi(z: &Poza, pasma: &[Pasmo]) -> Vec<Pasmo> {
    pasma.iter().map(|(os, w)| (os.map(|(x, y)| (x, lerp(y, y.min(38.0 - x * 0.08), z.sen))), *w)).collect()
}
/// Grzywka bez wiatru sięga brwi; nad okularami i przy złości podciąga się, żeby było widać oprawki i brwi.
pub fn grzywka(p: &mut Plotno, z: &Poza, pasma: &[Pasmo], kolory: &[u32], wiatr: f32) {
    let k = (z.stroj.okulary as u8 as f32).max(z.zlosc);
    let pasma: Vec<Pasmo> = pasma.iter().map(|(os, w)| (os.map(|(x, y)| (x, lerp(y, os[0].1 + (y - os[0].1) * 0.6, k))), *w)).collect();
    wlosy(p, z, &pasma, kolory, wiatr * (1.0 - k));
}
/// Długi ogon do ziemi; gdy kucyk siada, kładzie się za nim.
pub fn konski_ogon(p: &mut Plotno, z: &Poza, kolory: &[u32], wiatr: f32) {
    const STOI: [Pasmo; 4] = [
        ([(6., 2.), (-14., -10.), (-32., 2.), (-38., 24.), (-52., 40.)], 17.0),
        ([(6., 4.), (-10., -5.), (-22., 10.), (-22., 30.), (-31., 46.)], 17.0),
        ([(6., 2.), (-14., -13.), (-34., -8.), (-44., 10.), (-58., 20.)], 15.0),
        ([(6., 3.), (-12., -8.), (-27., 5.), (-30., 28.), (-42., 45.)], 15.0),
    ];
    const LEZY: [Pasmo; 4] = [
        ([(6., 2.), (-10., -10.), (-26., -4.), (-34., 8.), (-44., 14.)], 15.0),
        ([(6., 6.), (-8., 0.), (-18., 8.), (-28., 14.), (-38., 18.)], 15.0),
        ([(6., 0.), (-10., -14.), (-26., -12.), (-36., -2.), (-43., 2.)], 13.0),
        ([(6., 3.), (-10., -6.), (-22., 2.), (-32., 11.), (-42., 17.)], 13.0),
    ];
    let lezy = z.siad.max(z.sen).max(z.slupek);
    let pasma: [Pasmo; 4] = std::array::from_fn(|i| (miedzy(&STOI[i].0, &LEZY[i].0, lezy), lerp(STOI[i].1, LEZY[i].1, lezy)));
    let macha = rytm(z.czas, 2.2, 8.0, z.radosc, 0.0) * lerp(4.0, 9.0, z.radosc) * (1.0 - 0.8 * z.sen);
    wlosy(p, z, &pasma, kolory, macha * (1.0 - 0.6 * lezy) + (30.0 * z.ruch.min(1.5) + 12.0 * z.radosc - 6.0 * z.smutek) * (1.0 - lezy) + wiatr);
}
/// Od tyłu grzywa spływa środkiem karku na plecy; schylonemu do kubełka zostaje na grzbiecie, żeby było widać popcorn.
pub fn grzywa_z_tylu(p: &mut Plotno, z: &Poza, pasma: &[Pasmo], kolory: &[u32]) {
    wlosy(p, z, pasma, kolory, 9.0 * z.schyla);
}
pub fn konskie_uszy(p: &mut Plotno, z: &Poza, futro: u32) {
    let maj = (z.czas * 1.9).sin() * 2.0 + (z.krok * TAU * 2.0).cos() * 5.0 * z.ruch + (z.czas * 12.0).sin() * 3.5 * z.radosc;
    for (x, s) in [(-31.0, 1.0), (39.0, -1.0)] {
        p.grupa(|p| {
            p.przesun(x - 4.0 * z.tyl, -30.0);
            p.skaluj(s, 1.0, 0.0, 0.0);
            p.obroc(maj * s - 12.0 - 38.0 * z.smutek * (1.0 - 0.6 * z.sen) - 38.0 * z.zlosc, 0.0, 0.0);
            p.plama(&[(-10., 12.), (-13., -8.), (-10., -24.), (-1., -37.), (8., -24.), (12., -8.), (10., 12.)], pion(-36.0, ciemniej(futro, 0.12), 4.0, futro));
            if z.tyl < 0.5 {
                p.plama(&[(-5., 8.), (-7.5, -7.), (-5., -19.), (0., -27.), (4.5, -19.), (7., -7.), (5., 8.)], miks(futro, 0xF3AEA8, 0.6));
            }
        });
    }
}
/// Długi koński pyszczek wystaje pod brodę.
pub fn konski_pysk(p: &mut Plotno, z: &Poza, (gora, dol): (u32, u32)) {
    p.elipsa(8.0, 31.5, 27.0, 18.5, pion(12.0, gora, 50.0, dol));
    for (x, s) in [(-3.5, 1.0), (19.5, -1.0)] {
        p.grupa(|p| {
            p.obroc(24.0 * s, x, 23.0);
            p.elipsa(x, 23.0, 2.5, 3.6, ciemniej(CIEMNY, 0.05));
        });
    }
    usmiech(p, 8.0, 28.0, z);
}
/// Kopytka ze szczotkami. Dalsze woła się z `na_tulowiu`, bliższe z `efekty`, bo szkielet rysuje bliższe łapki po tułowiu.
pub fn kopytka(p: &mut Plotno, z: &Poza, dalsze: bool, kopyto_k: u32, szczotki: u32) {
    let [td, pd, tb, pb] = nogi(z);
    let (tyl, przod) = if dalsze { (td, pd) } else { (tb, pb) };
    let (buty, rekawiczki, na_oczach) = (z.stroj.buty, z.stroj.rekawiczki, na_oczach(z));
    // Schowana za piersią albo pod śpiącą głową stopa nie może przebijać na wierzch.
    let schowana = if dalsze { z.slupek > 0.3 && z.lapki.1 < 0.15 || na_oczach } else { z.sen > 0.75 };
    // Na oczach leżą obie przednie, na samym wierzchu.
    for (((ax, ay), (x, y)), ciemne, widac) in [(tyl, dalsze, !buty), (pd, false, !rekawiczki && !dalsze && na_oczach), (przod, dalsze, !rekawiczki && !schowana)] {
        if widac {
            let cien = |k: u32| if ciemne { ciemniej(k, 0.2) } else { k };
            p.grupa(|p| {
                // Uniesione kopytko celuje w górę razem z nóżką.
                p.obroc(-(x - ax).atan2(y - ay).to_degrees() * ((ay - y) / 30.0).clamp(0.0, 1.0), x, y);
                p.plama(&[(x - 11.0, y - 2.0), (x + 3.0, y - 7.0), (x + 16.5, y - 3.0), (x + 13.5, y + 7.5), (x + 3.0, y + 11.2), (x - 8.0, y + 8.8)], cien(kopyto_k));
                let fredzle = [(-9., -13.), (2., -16.), (13., -13.), (16.5, -2.5), (11.5, -2.), (8., 2.), (4., -1.), (0., 2.5), (-4., -1.), (-8., 1.5), (-12.5, -2.5)];
                p.plama(&fredzle.map(|(dx, dy)| (x + dx, y + dy)), cien(szczotki));
            });
        }
    }
}

// ---------- Kucyk ----------
/// Jak mocno wieje w sztuczce; w jej środku `trik` jest ujemny (patrz `calosc`).
fn dmucha(z: &Poza) -> f32 {
    let t = -z.trik;
    gladko(t, 0.14, 0.26) - gladko(t, 0.72, 0.84)
}
/// Grzywa odrywa się od karku przy każdym bryknięciu.
fn wiatr(z: &Poza) -> f32 {
    let (.., u) = bryk(z.odruch);
    // W tańcu grzywa podlatuje przy każdym mocnym kiwnięciu.
    54.0 * dmucha(z) + 16.0 * z.ruch.min(1.6) + 26.0 * (u * PI).sin() + 3.0 * z.glowa.1 * z.sluchawki
}
/// Które bryknięcie trwa: obrót w jego szczycie, wysokość i postęp 0..1.
fn bryk(k: f32) -> (f32, f32, f32) {
    let u = ((k - 0.1) / 0.8).clamp(0.0, 0.999) * 3.0;
    let (obrot, lot) = [(21.0, 12.0), (-15.0, 9.0), (26.0, 24.0)][u as usize];
    (obrot, lot, u.fract())
}
impl Postac for Zwierzak {
    fn futro(&self) -> u32 {
        self.futro
    }
    fn lapki(&self) -> u32 {
        self.lapki
    }
    fn ogon(&self, p: &mut Plotno, z: &Poza) {
        konski_ogon(p, z, &self.grzywa, 0.5 * wiatr(z));
    }
    fn wzor_tulowia(&self, p: &mut Plotno, z: &Poza) {
        match self.wzor {
            Wzor::Laty(k) => {
                for (u, v, rx, ry) in [(0.12, 0.35, 21.0, 19.0), (0.3, 0.1, 18.0, 13.0), (0.92, 0.45, 19.0, 24.0)] {
                    let q = na_ciele(z, u, v);
                    p.elipsa(q.0, q.1, rx, ry, k);
                }
            }
            Wzor::Jablka => {
                let q = na_ciele(z, 0.2, 0.35);
                p.elipsa(q.0, q.1, 40.0, 32.0, alfa(ciemniej(self.futro, 0.2), 0.6));
                for (i, (u, v)) in [(0.05, 0.3), (0.17, 0.12), (0.18, 0.5), (0.3, 0.3), (0.42, 0.1), (0.45, 0.5), (0.58, 0.28), (0.32, 0.72), (0.06, 0.65), (0.72, 0.5)].into_iter().enumerate() {
                    let q = na_ciele(z, u, v);
                    let r = [6.0, 4.6, 5.3][i % 3];
                    p.elipsa(q.0, q.1, r, r * 0.88, alfa(0xFFFFFF, 0.6));
                }
            }
            _ => {}
        }
    }
    fn na_tulowiu(&self, p: &mut Plotno, z: &Poza) {
        p.przesun(0.0, podskok(z));
        kopytka(p, z, true, KOPYTO, self.szczotki);
    }
    fn efekty(&self, p: &mut Plotno, z: &Poza) {
        kopytka(p, z, false, KOPYTO, self.szczotki);
        rekawiczka_na_wierzch(p, z);
    }
    fn uklad_glowy(&self, z: &Poza) -> Uklad {
        // Zamach w dół, potem rzut głową do tyłu.
        let t = -z.trik;
        let zamach = gladko(t, 0.03, 0.12) - gladko(t, 0.13, 0.2);
        Uklad { obrot: 13.0 * zamach - 12.0 * dmucha(z), lot: 4.0 * dmucha(z) - 5.0 * zamach, dx: -5.0 * z.sen, ..Default::default() }
    }
    fn uszy_tyl(&self, p: &mut Plotno, z: &Poza) {
        const GRZYWA: [Pasmo; 7] = [
            ([(20., -44.), (46., -40.), (60., -18.), (62., 8.), (68., 30.)], 20.0),
            ([(24., -40.), (46., -30.), (56., -8.), (55., 18.), (58., 40.)], 18.0),
            ([(-4., -46.), (-40., -44.), (-62., -18.), (-68., 14.), (-76., 42.)], 24.0),
            ([(-8., -44.), (-42., -34.), (-60., -4.), (-60., 30.), (-66., 58.)], 24.0),
            ([(-10., -42.), (-40., -26.), (-54., 6.), (-50., 40.), (-54., 66.)], 23.0),
            ([(-10., -40.), (-38., -20.), (-46., 12.), (-40., 44.), (-41., 68.)], 21.0),
            ([(-8., -40.), (-32., -14.), (-37., 16.), (-29., 44.), (-28., 66.)], 18.0),
        ];
        if z.tyl < 0.5 {
            wlosy(p, z, &na_ziemi(z, &GRZYWA), &self.grzywa, wiatr(z));
        }
        konskie_uszy(p, z, self.futro);
    }
    fn je_popcorn(&self) -> crate::tyl::Je {
        crate::tyl::Je::Pysk
    }
    fn tyl_kopytko(&self) -> Option<u32> {
        Some(KOPYTO)
    }
    fn tyl_tulowia(&self, p: &mut Plotno, _z: &Poza) {
        match self.wzor {
            Wzor::Laty(k) => {
                for (x, y, rx, ry) in [(74., 150., 20., 17.), (146., 172., 19., 22.), (92., 200., 24., 13.)] {
                    p.elipsa(x, y, rx, ry, k);
                }
            }
            Wzor::Jablka => {
                p.elipsa(110.0, 196.0, 48.0, 34.0, alfa(ciemniej(self.futro, 0.2), 0.6));
                for (i, (x, y)) in [(78., 176.), (142., 176.), (90., 190.), (131., 189.), (76., 194.), (145., 194.), (104., 200.), (119., 201.), (80., 158.), (140., 158.)].into_iter().enumerate() {
                    let r = [6.0, 4.6, 5.3][i % 3];
                    p.elipsa(x, y, r, r * 0.88, alfa(0xFFFFFF, 0.6));
                }
            }
            _ => {}
        }
    }
    fn tyl_glowy(&self, p: &mut Plotno, _z: &Poza) {
        if let Wzor::Laty(k) = self.wzor {
            p.elipsa(-46.0, -14.0, 26.0, 30.0, k);
            p.elipsa(48.0, 20.0, 22.0, 24.0, k);
        }
    }
    fn tyl_uszu(&self, p: &mut Plotno, z: &Poza) {
        const GRZYWA: [Pasmo; 9] = [
            ([(-6., -46.), (-29., -38.), (-37., -14.), (-34., 14.), (-39., 38.)], 21.0),
            ([(6., -46.), (29., -38.), (37., -14.), (34., 14.), (38., 38.)], 21.0),
            ([(-5., -47.), (-23., -30.), (-28., 0.), (-24., 30.), (-29., 58.)], 22.0),
            ([(5., -47.), (23., -30.), (28., 0.), (24., 30.), (28., 57.)], 22.0),
            ([(-4., -48.), (-15., -24.), (-18., 10.), (-13., 44.), (-18., 73.)], 22.0),
            ([(4., -48.), (15., -24.), (18., 10.), (14., 44.), (18., 72.)], 22.0),
            ([(-2., -49.), (-7., -20.), (-8., 16.), (-4., 52.), (-8., 84.)], 21.0),
            ([(2., -49.), (7., -20.), (8., 16.), (6., 52.), (8., 83.)], 21.0),
            ([(0., -50.), (0., -18.), (-1., 20.), (2., 58.), (0., 90.)], 20.0),
        ];
        grzywa_z_tylu(p, z, &GRZYWA, &self.grzywa);
    }
    /// Rockman: rzuca grzywą na każde uderzenie, a potem buja się jak konik na biegunach.
    fn ruch_tanca(&self, b: f32, z: &mut Poza) -> Option<Uklad> {
        let (bum, bok, takt) = (bum(b), na_boki(b), b.rem_euclid(8.0));
        let bieguny = gladko(takt, 3.5, 4.0) * (1.0 - gladko(takt, 7.5, 8.0));
        z.radosc = bieguny;
        z.pysk = 0.6 * bum * (1.0 - bieguny);
        z.glowa = (0.0, 11.0 * bum * (1.0 - bieguny), lerp(13.0 * bok * bum, -5.0 * bok, bieguny));
        z.merda = 12.0 * bok;
        // Nogi rozstawione jak płozy.
        (z.ruch, z.krok) = (0.7 * bieguny, 0.8);
        let kat = 10.0 * bok * bieguny;
        // Tyle trzeba unieść, żeby kopytka nie weszły w ziemię.
        Some(Uklad { obrot: kat, lot: 34.0 * kat.to_radians().sin().abs(), sy: 1.0 - 0.05 * bum * (1.0 - bieguny), ..Default::default() })
    }
    fn wzor_glowy(&self, p: &mut Plotno, _z: &Poza) {
        match self.wzor {
            Wzor::Strzalka => p.plama(&[(8., -34.), (14., -16.), (15., 6.), (20., 24.), (8., 34.), (-4., 24.), (1., 6.), (2., -16.)], 0xFFF9EF),
            Wzor::Gwiazdka => p.plama(&[(8., -11.), (12., -2.), (8., 9.), (4., -2.)], 0xFFF4E4),
            Wzor::Laty(k) => {
                p.plama(&[(-60., -44.), (-6., -50.), (-2., -20.), (-3., 2.), (-14., 24.), (-34., 30.), (-60., 26.)], k);
                p.elipsa(54.0, -16.0, 24.0, 22.0, k);
            }
            _ => {}
        }
    }
    fn miejsce_na_brwi(&self) -> bool {
        false
    }
    fn pyszczek(&self, p: &mut Plotno, z: &Poza) {
        konski_pysk(p, z, self.pysk);
    }
    fn uszy_przod(&self, p: &mut Plotno, z: &Poza) {
        if z.tyl > 0.5 {
            return;
        }
        // Bujna grzywka z przedziałkiem, aż na brwi.
        const GRZYWKA: [Pasmo; 7] = [
            ([(2., -50.), (-20., -46.), (-38., -30.), (-47., -10.), (-54., 10.)], 19.0),
            ([(14., -50.), (34., -46.), (48., -30.), (55., -10.), (61., 8.)], 18.0),
            ([(3., -51.), (-14., -44.), (-28., -28.), (-35., -12.), (-41., 3.)], 19.0),
            ([(13., -51.), (28., -44.), (39., -29.), (45., -14.), (50., 1.)], 18.0),
            ([(12., -52.), (22., -43.), (29., -30.), (32., -16.), (35., -5.)], 17.0),
            ([(5., -52.), (-7., -43.), (-16., -29.), (-20., -15.), (-24., -4.)], 18.0),
            ([(10., -53.), (4., -42.), (1., -28.), (-2., -14.), (-6., -3.)], 18.0),
        ];
        grzywka(p, z, &GRZYWKA, &self.grzywa, 0.32 * wiatr(z));
    }

    fn sztuczka(&self) -> (&'static str, f32) {
        ("Grzywa jak z reklamy", 3.8)
    }
    fn calosc(&self, p: &mut Plotno, z: &Poza) -> bool {
        // Rzut głową, grzywa płynie na wietrze i lśni, na koniec promienny uśmiech.
        let t = z.trik;
        if t <= 0.0 {
            return false;
        }
        let z0 = Poza { trik: -t, ..*z };
        let w = dmucha(&z0);
        let usmiech = gladko(t, 0.78, 0.83) - gladko(t, 0.94, 1.0);
        rysuj(p, self, &Poza { mrug: z.mrug.max(w), pysk: z.pysk.max(0.8 * usmiech), patrz: lerp_p(z.patrz, (0.2, -0.2), w.max(usmiech)), ..z0 });
        for (i, (x, y)) in [(30., 62.), (56., 36.), (8., 100.), (88., 22.), (34., 132.), (196., 48.)].into_iter().enumerate() {
            let f = (t * 7.0 + i as f32 * 0.29).fract();
            iskra(p, (x, y), 11.0 * (f * PI).sin() * w, [0xFFD65A, 0xBFE4FF][i % 2]);
        }
        iskra(p, (164.0, 130.0), 14.0 * (PI * ((t - 0.83) / 0.1).clamp(0.0, 1.0)).sin(), 0xFFFFFF);
        true
    }

    fn odruch(&self) -> (&'static str, f32) {
        ("Bryka zadkiem", 2.4)
    }
    fn ruch_odruchu(&self, k: f32, z: &mut Poza) -> Uklad {
        let (obrot, wys, u) = bryk(k);
        let lot = (u * PI).sin();
        let zgniot = (1.0 - gladko(u.min(1.0 - u), 0.0, 0.2)) * gladko(k, 0.0, 0.08) * (1.0 - gladko(k, 0.92, 1.0));
        z.radosc = gladko(k, 0.08, 0.14) - gladko(k, 0.94, 1.0);
        // W tej fazie kroku tylne nogi wierzgają do tyłu.
        z.krok = 0.8;
        z.ruch = 1.5 * lot;
        // Opiera się na przednich albo tylnych kopytkach: tyle trzeba, żeby nie weszły w ziemię.
        let kat = (obrot * lot).to_radians();
        Uklad { lot: wys * lot + 34.0 * kat.sin().abs(), obrot: kat.to_degrees(), sx: 1.0 + 0.07 * zgniot, sy: 1.0 - 0.1 * zgniot, ..Default::default() }
    }

    fn domek(&self) -> &'static str {
        "czerwona stajenka"
    }
    fn w_domku(&self) -> P {
        (-3.0, -6.0)
    }
    fn domek_tyl(&self, p: &mut Plotno, _czas: f32) {
        p.wypelnij(&wielokat(&[(44., 76.), (176., 76.), (176., 210.), (44., 210.)]), pion(76.0, 0x5A3A38, 210.0, 0x8C5D48));
        for x in [66., 88., 110., 132., 154.] {
            p.linia(&[(x, 80.), (x, 206.)], 2.6, alfa(0x3F2629, 0.4));
        }
        // Belka z uzdą i siano na podłodze.
        p.linia(&[(48., 126.), (172., 126.)], 7.0, 0xA87350);
        p.elipsa(110.0, 207.0, 64.0, 13.0, 0xDDAA4C);
        for i in 0..15 {
            let x = 52.0 + i as f32 * 8.3;
            listek(p, (x, 208.0), (i as f32 * 2.4).sin() * 48.0, 19.0 + (i * 5 % 7) as f32, [0xF0C869, 0xE2B254, 0xFBDD8E][i % 3]);
        }
    }
    fn domek_przod(&self, p: &mut Plotno, czas: f32) {
        const CZERWIEN: u32 = 0xD0574C;
        const LISTWA: u32 = 0xFFF6E6;
        let sciana = wielokat(&[(26., 212.), (26., 100.), (44., 58.), (110., 24.), (176., 58.), (194., 100.), (194., 212.)]);
        let wejscie = wielokat(&[(52., 214.), (52., 112.), (66., 96.), (154., 96.), (168., 112.), (168., 214.)]);
        p.z_otworem(&sciana, &wejscie, pion(24.0, jasniej(CZERWIEN, 0.12), 212.0, ciemniej(CZERWIEN, 0.12)));
        for x in [32., 40., 47., 173., 180., 188.] {
            p.linia(&[(x, 112.), (x, 208.)], 1.8, alfa(ciemniej(CZERWIEN, 0.5), 0.35));
        }
        p.obrysuj(&wejscie, 6.5, LISTWA);
        // Łamany dach.
        for (w, k) in [(17.0, 0x5E4A55), (9.0, 0x7C6470)] {
            for d in [(18., 108.), (40., 54.), (110., 17.), (180., 54.), (202., 108.)].windows(2) {
                p.linia(d, w, k);
            }
        }
        // Podkowa na szczęście, otwarta do góry.
        let podkowa = [(98., 48.), (95., 62.), (101., 76.), (110., 80.), (119., 76.), (125., 62.), (122., 48.)];
        p.linia(&podkowa, 9.0, 0xB98A3C);
        p.linia(&podkowa, 5.5, 0xF6CB62);
        for (x, y) in [(96.5, 58.), (101., 74.), (119., 74.), (123.5, 58.)] {
            p.elipsa(x, y, 1.6, 1.6, 0x8A6328);
        }
        // Dolne drzwi otwarte na boki.
        for s in [1.0, -1.0] {
            p.grupa(|p| {
                p.przesun(110.0, 0.0);
                p.skaluj(s, 1.0, 0.0, 0.0);
                p.wypelnij(&wielokat(&[(60., 156.), (86., 150.), (86., 218.), (60., 212.)]), ciemniej(CZERWIEN, 0.08));
                p.linia(&[(63., 160.), (83., 211.)], 4.5, LISTWA);
                p.linia(&[(83., 156.), (63., 208.)], 4.5, LISTWA);
                p.obrysuj(&wielokat(&[(61., 157.), (85., 152.), (85., 216.), (61., 211.)]), 5.0, LISTWA);
            });
        }
        // Wiaderko marchewek i źdźbła przed wejściem.
        for (x, kat) in [(203., -16.), (211., 4.), (219., 20.)] {
            for d in [-24.0, 0.0, 24.0] {
                listek(p, (x, 180.0), kat + d + (czas * 1.6).sin() * 3.0, 15.0, 0x7DB256);
            }
            listek(p, (x - kat * 0.1, 204.0), kat, 30.0, 0xF58A3C);
        }
        p.wypelnij(&wielokat(&[(197., 192.), (225., 192.), (221., 216.), (201., 216.)]), pion(192.0, 0xB6CAD6, 216.0, 0x8FA8B8));
        p.linia(&[(197., 192.), (225., 192.)], 4.5, 0xDCE8EE);
        for (x, kat) in [(12., -30.), (18., 6.), (24., 34.), (60., -28.), (66., 12.), (156., -14.), (163., 26.)] {
            listek(p, (x, 218.0), kat, 14.0, 0xF0C869);
        }
    }
}
const KOPYTO: u32 = 0x55454C;

/// Czteroramienna iskierka.
pub fn iskra(p: &mut Plotno, (x, y): P, r: f32, k: u32) {
    if r > 3.0 {
        let s = r * 0.24;
        p.plama(&[(x, y - r), (x + s, y - s), (x + r, y), (x + s, y + s), (x, y + r), (x - s, y + s), (x - r, y), (x - s, y - s)], k);
    }
}

/// Odmiany do wyboru w oknie; pierwsza jest domyślna.
pub const ODMIANY: &[super::Odmiana] = &[
    ("Kasztanowy", &Zwierzak { futro: 0xC9763E, lapki: 0xBE6B37, grzywa: [0xF7DDA4, 0xEABF7A, 0xFFEBC0], pysk: (0xEBB48C, 0xCB8A66), szczotki: 0xFFF1D8, wzor: Wzor::Strzalka }),
    ("Gniady", &Zwierzak { futro: 0x9E5C3B, lapki: 0x4A3A40, grzywa: [0x463840, 0x5C4A52, 0x392D35], pysk: (0x7C5548, 0x54403F), szczotki: 0x5C4A50, wzor: Wzor::Gwiazdka }),
    ("Siwy", &Zwierzak { futro: 0xCED3DC, lapki: 0xA0A6B4, grzywa: [0xF2F4F8, 0xDDE2EA, 0xFFFFFF], pysk: (0xAFB2BF, 0x858796), szczotki: 0xF0F2F6, wzor: Wzor::Jablka }),
    ("Srokaty", &Zwierzak { futro: 0xFCF5EC, lapki: 0xF6ECE0, grzywa: [0x8E533A, 0xFFF9EF, 0xA9683F], pysk: (0xF8D0C4, 0xEBB1A6), szczotki: 0xFFFFFF, wzor: Wzor::Laty(0xA5633F) }),
    ("Izabelowaty", &Zwierzak { futro: 0xF0C376, lapki: 0xE8B768, grzywa: [0xFFFAEC, 0xFBECCB, 0xFFFFFF], pysk: (0xF3CFA4, 0xDBA67E), szczotki: 0xFFF7E4, wzor: Wzor::Gladki }),
];

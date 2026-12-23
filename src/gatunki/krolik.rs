use crate::{plotno::*, szkielet::*};
use std::f32::consts::{PI, TAU};

const ROZ: u32 = 0xF7A9B2;
const TRAWA: u32 = 0x86BE5A;
const ZIEMIA_: u32 = 0x8A5A42;
const MARCHEW: u32 = 0xF58A3C;

fn gladko(a: f32, b: f32, t: f32) -> f32 {
    let x = ((t - a) / (b - a)).clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

/// Kiedy w odruchu łapa uderza w ziemię.
const TUPIE: [f32; 3] = [0.5, 0.59, 0.72];

/// Umaszczenie i uszy: jeden rysunek, różne kolory.
pub struct Zwierzak {
    futro: u32,
    lapki: u32,
    /// Łata na grzbiecie i grzywka.
    lata: Option<u32>,
    /// Brzuszek i pyszczek.
    jasne: u32,
    /// Środek i brzeg puszka.
    ogon: [u32; 2],
    uszy: u32,
    /// Ciemne końce uszu.
    czubki: Option<u32>,
    nos: u32,
    /// Ciemna plama wokół nosa.
    maska: Option<u32>,
    /// Jasne obwódki oczu.
    obwodki: bool,
    /// Tęczówki; bez nich zostają ciemne oczy ze szkieletu.
    oczy: Option<u32>,
    /// Uszy stale oklapnięte.
    baran: bool,
}

const LACIATY: Zwierzak = Zwierzak {
    futro: 0xFFF6EC,
    lapki: 0xFFF8F0,
    lata: Some(0xCFA189),
    jasne: 0xFFFFFF,
    ogon: [0xFFFFFF, 0xFFF6EC],
    uszy: 0xCFA189,
    czubki: None,
    nos: 0xEE7F90,
    maska: None,
    obwodki: false,
    oczy: None,
    baran: false,
};
const DZIKI: Zwierzak = Zwierzak {
    futro: 0xB69A7F,
    lapki: 0xC4A98D,
    lata: Some(0x94775F),
    jasne: 0xFBEEDC,
    uszy: 0xA88B70,
    czubki: Some(0x5E4840),
    nos: 0xC9737C,
    obwodki: true,
    ..LACIATY
};
const WIEDENSKI: Zwierzak =
    Zwierzak { futro: 0xFFF9F3, lata: None, uszy: 0xFBEFE8, oczy: Some(0x58B2F2), ..LACIATY };
const BARAN: Zwierzak = Zwierzak {
    futro: 0xC4BFC9,
    lata: Some(0x9A92A6),
    uszy: 0x9A92A6,
    baran: true,
    ..LACIATY
};
const KALIFORNIJSKI: Zwierzak = Zwierzak {
    futro: 0xFFF9F3,
    lapki: 0x6B5560,
    lata: None,
    ogon: [0x8D7783, 0x6B5560],
    uszy: 0x6B5560,
    nos: 0x3A2430,
    maska: Some(0x6B5560),
    oczy: Some(0xD94F6E),
    ..LACIATY
};

impl Postac for Zwierzak {
    fn futro(&self) -> u32 {
        self.futro
    }
    fn lapki(&self) -> u32 {
        self.lapki
    }
    fn ogon(&self, p: &mut Plotno, z: &Poza) {
        let m = (z.czas * 2.0).sin() * 1.0 + (z.czas * 17.0).sin() * 3.0 * z.radosc;
        if z.tyl > 0.5 {
            // Od tyłu puszek siedzi na samym środku.
            p.przesun(34.0, -6.0);
            p.skaluj(1.25, 1.25, 0.0, 0.0);
        }
        p.przesun(-7.0 + z.sen * 4.0, -4.0 + m - 3.0 * z.zlosc + 5.0 * z.smutek);
        for (x, y, r) in [(-7., 5., 9.), (-9., -5., 9.), (1., -10., 9.), (3., 7., 9.), (-1., -1., 13.)] {
            p.elipsa(x, y, r, r, promien((-4.0, -6.0), 24.0, self.ogon[0], ciemniej(self.ogon[1], 0.16)));
        }
    }
    fn wzor_tulowia(&self, p: &mut Plotno, z: &Poza) {
        let s = lerp_p(lerp_p(lerp_p((80., 146.), (74., 168.), z.siad), (66., 168.), z.sen), (86., 152.), z.slupek);
        if let Some(lata) = self.lata {
            p.elipsa(s.0, s.1, 30.0, 21.0, lata);
        }
        p.elipsa(lerp(124.0, 138.0, z.slupek), lerp(lerp(200.0, 214.0, z.sen), 184.0, z.slupek), 42.0, lerp(18.0, 38.0, z.slupek), self.jasne);
    }
    /// Głowa trochę niżej i mniejsza, żeby zmieściły się uszy.
    fn uklad_glowy(&self, _z: &Poza) -> Uklad {
        Uklad { lot: -7.0, sx: 0.95, sy: 0.95, ..Default::default() }
    }
    fn uszy_tyl(&self, p: &mut Plotno, z: &Poza) {
        if !self.baran {
            self.uszy(p, z);
        }
    }
    fn uszy_przod(&self, p: &mut Plotno, z: &Poza) {
        if self.baran {
            self.uszy(p, z);
        }
    }
    fn wzor_glowy(&self, p: &mut Plotno, _z: &Poza) {
        // Grzywka między uszami i jaśniejszy pyszczek.
        if let Some(lata) = self.lata {
            p.plama(&[(-24., -56.), (8., -62.), (40., -56.), (24., -40.), (8., -29.), (-8., -40.)], lata);
        }
        if self.obwodki {
            for (x, y) in self.oczy() {
                p.elipsa(x, y + 0.5, 13.6, 16.4, miks(self.jasne, self.futro, 0.25));
            }
        }
        p.elipsa(8.0, 31.0, 26.0, 17.0, self.jasne);
        if let Some(m) = self.maska {
            for r in [19.0, 17.0] {
                p.elipsa(8.0, 13.0, r, r, Farba::Promien { s: (8.0, 13.0), r, c0: kolor(m, 0.9), c1: kolor(m, 0.0) });
            }
        }
    }
    fn pyszczek(&self, p: &mut Plotno, z: &Poza) {
        if let Some(tecza) = self.oczy {
            super::kot::oczy(p, self.oczy(), z, [tecza; 2], CIEMNY, CIEMNY);
        }
        let otwarta = z.pysk.max(z.radosc * 0.75) > 0.05;
        let zabki = |p: &mut Plotno| {
            for x in [5.2, 10.8] {
                p.linia(&[(x, 27.5), (x, 31.0)], 6.6, alfa(CIEMNY, 0.55));
            }
            for x in [5.2, 10.8] {
                p.linia(&[(x, 27.0), (x, 30.8)], 4.8, 0xFFFFFF);
            }
        };
        if !otwarta && z.smutek.max(z.zlosc) < 0.5 {
            zabki(p);
        }
        usmiech(p, 8.0, 21.0, z);
        if otwarta {
            zabki(p);
            p.linia(&[(-3.0, 23.0), (1.5, 27.0), (8.0, 22.0), (14.5, 27.0), (19.0, 23.0)], 2.8, CIEMNY);
        }
        // Nosek niucha.
        let n = (z.czas * 9.0).sin() * (z.czas * 0.8).sin().max(0.0) * (1.0 - z.sen);
        p.plama(&[(1.0 - n, 14.5), (8., 13.0), (15.0 + n, 14.5), (12., 19.0 - n * 0.6), (8., 21.5), (4., 19.0 - n * 0.6)], self.nos);
        p.elipsa(6.0, 15.6, 2.4, 1.2, alfa(0xFFFFFF, 0.7));
    }

    fn tyl_tulowia(&self, p: &mut Plotno, _z: &Poza) {
        if let Some(lata) = self.lata {
            p.plama(&[(110., 134.), (134., 140.), (143., 158.), (130., 175.), (110., 170.), (88., 178.), (76., 160.), (88., 140.)], lata);
        }
    }
    fn tyl_glowy(&self, p: &mut Plotno, _z: &Poza) {
        if let Some(lata) = self.lata {
            p.plama(&[(-34., -56.), (0., -62.), (34., -56.), (22., -34.), (9., -20.), (0., -4.), (-9., -20.), (-22., -34.)], lata);
        }
    }
    /// Tupie i na zmianę strzyże uszami, a potem kica dwa razy w prawo i dwa razy w lewo.
    fn ruch_tanca(&self, b: f32, z: &mut Poza) -> Option<Uklad> {
        let (bum, bok, t) = (bum(b), na_boki(b), b.rem_euclid(8.0));
        let kica = gladko(3.6, 4.1, t) * (1.0 - gladko(7.5, 8.0, t));
        z.slupek = 1.0 - kica;
        z.lapki = (0.1 + 0.1 * bum, 0.1 + 0.1 * bum);
        (z.ruch, z.krok) = (0.8 * kica, b.rem_euclid(1.0).max(0.001));
        (z.radosc, z.pysk) = (kica, 0.2);
        z.glowa = (0.0, 4.0 * bum, 7.0 * bok);
        z.merda = 10.0 * bok;
        let droga = (b * PI / 2.0).sin();
        Some(Uklad {
            dx: 15.0 * droga * kica,
            // Tupnięcie: krótko w górze i mocno w ziemię.
            lot: lerp(6.0, 15.0, kica) * (1.0 - bum),
            obrot: 4.0 * na_boki(b * 0.5) * kica * (1.0 - bum),
            sx: 1.0 + 0.04 * bum,
            sy: 1.0 - 0.06 * bum,
        })
    }

    fn odruch(&self) -> (&'static str, f32) {
        ("Nasłuchuje i tupie", 3.0)
    }
    fn ruch_odruchu(&self, k: f32, z: &mut Poza) -> Uklad {
        let strach = ((k / 0.1).min(1.0) * PI).sin();
        z.slupek = (k < 0.86) as u8 as f32;
        z.lapki = (0.10 + 0.05 * (z.czas * 9.0).sin(), 0.10 - 0.05 * (z.czas * 9.0).sin());
        z.patrz = (((k - 0.06) * 15.0).sin() * (1.0 - gladko(0.4, 0.46, k)), -0.3);
        z.zlosc = if (0.44..0.8).contains(&k) { 0.45 } else { 0.0 };
        // Tupnięcie: unosi się i wali łapą w ziemię, całe ciałko podskakuje.
        let (mut wgore, mut wdol) = (0.0f32, 0.0f32);
        for s in TUPIE {
            wgore += gladko(s - 0.055, s - 0.02, k) * (1.0 - gladko(s - 0.02, s, k));
            wdol += gladko(s - 0.01, s, k) * (1.0 - gladko(s, s + 0.05, k));
        }
        Uklad {
            lot: 16.0 * strach + 7.0 * wgore,
            obrot: -4.0 * wgore + 1.5 * wdol,
            sx: 1.0 + 0.05 * wdol,
            sy: 1.0 + 0.05 * strach + 0.02 * wgore - 0.07 * wdol,
            ..Default::default()
        }
    }
    fn efekty(&self, p: &mut Plotno, z: &Poza) {
        // Kurz i kreski spod tupiącej łapy.
        for s in TUPIE {
            let k = (z.odruch - s) / 0.09;
            if (0.0..1.0).contains(&k) {
                for (x, y) in [(-1.0, 0.0), (-0.6, 5.0), (0.6, 5.0), (1.0f32, 0.0)] {
                    p.elipsa(112.0 + x * (46.0 + 24.0 * k), 206.0 - (y + 6.0) * k, 9.0 * (1.0 - k), 6.5 * (1.0 - k), 0xE9DCCB);
                }
            }
        }
    }
    fn chod(&self) -> Chod {
        Chod::Kica
    }
    fn sztuczka(&self) -> (&'static str, f32) {
        ("Radosny hops", 2.0)
    }
    fn calosc(&self, p: &mut Plotno, z: &Poza) -> bool {
        if z.trik <= 0.0 || z.trik >= 1.0 {
            return false;
        }
        // Dwa skoki: przysiad, lot ze skrętem w jedną i w drugą stronę, miękkie lądowanie.
        let t = z.trik;
        let (u, strona) = if t < 0.5 { ((t - 0.12) / 0.32, -1.0) } else { ((t - 0.56) / 0.32, 1.0) };
        let lot = if (0.0..1.0).contains(&u) { (u * PI).sin() } else { 0.0 };
        let kuca = [0.09, 0.5, 0.92].iter().map(|s| 1.0 - gladko(0.0, 0.08, (t - s).abs())).fold(0.0, f32::max);
        let w = gladko(0.0, 0.1, t) * (1.0 - gladko(0.92, 1.0, t));
        // Z czapką jest mniej miejsca u góry.
        let wys = if z.stroj.czapka { 16.0 } else { 32.0 };
        for s in [0.46, 0.9] {
            let k = (t - s) / 0.1;
            if (0.0..1.0).contains(&k) {
                for x in [-1.0, -0.6, 0.6, 1.0f32] {
                    p.elipsa(112.0 + x * (50.0 + 26.0 * k), 206.0 - 7.0 * k * (1.4 - x.abs()), 9.0 * (1.0 - k), 6.5 * (1.0 - k), 0xE9DCCB);
                }
            }
        }
        p.grupa(|p| {
            let ukl = Uklad {
                lot: wys * lot,
                obrot: strona * 17.0 * lot,
                sx: 1.0 + 0.10 * kuca - 0.07 * lot,
                sy: 1.0 - 0.13 * kuca + 0.03 * lot,
                ..Default::default()
            };
            ukl.zastosuj(p);
            let poza = Poza {
                trik: -(lot * 1.7).min(1.0),
                siad: z.siad * (1.0 - w),
                krok: lerp(z.krok, 0.25 + 0.5 * u.clamp(0.0, 1.0), w),
                ruch: z.ruch.max(1.3 * lot),
                radosc: z.radosc.max(w),
                ..*z
            };
            rysuj(p, self, &poza);
        });
        true
    }

    fn domek(&self) -> &'static str {
        "norka w pagórku"
    }
    fn w_domku(&self) -> P {
        (-6.0, -6.0)
    }
    fn domek_tyl(&self, p: &mut Plotno, _czas: f32) {
        p.plama(&[(48., 212.), (44., 152.), (60., 102.), (110., 78.), (160., 102.), (176., 152.), (172., 212.)], pion(80.0, 0x3F2A2C, 210.0, 0x6E4636));
        p.elipsa(110.0, 204.0, 62.0, 10.0, 0xE9C98A);
        for i in 0..11 {
            let x = 58.0 + i as f32 * 10.0;
            p.linia(&[(x, 206.0), (x + 7.0 * (i as f32 * 2.1).sin(), 199.0)], 2.4, 0xF6DFA8);
        }
    }
    fn domek_przod(&self, p: &mut Plotno, czas: f32) {
        let pagorek = plama(&[(12., 200.), (20., 142.), (50., 78.), (110., 44.), (170., 78.), (200., 142.), (208., 200.), (200., 214.), (110., 217.), (20., 214.)]);
        let nora = plama(&[(50., 206.), (46., 152.), (62., 104.), (110., 80.), (158., 104.), (174., 152.), (170., 206.), (110., 211.)]);
        for (x, y, k) in [(36., 92., -32.), (62., 66., -18.), (166., 70., 22.)] {
            marchewka(p, x, y, k + (czas * 1.4 + x).sin() * 3.0, 1.0);
        }
        p.z_otworem(&pagorek, &nora, pion(46.0, jasniej(TRAWA, 0.18), 216.0, ciemniej(TRAWA, 0.18)));
        p.obrysuj(&nora, 9.0, ZIEMIA_);
        p.linia(&[(47., 180.), (48., 148.), (64., 106.), (110., 83.), (156., 106.), (172., 148.), (173., 180.)], 2.6, alfa(jasniej(ZIEMIA_, 0.5), 0.6));
        for (x, y) in [(96., 60.), (134., 62.), (36., 130.), (184., 126.), (28., 172.), (190., 172.)] {
            for d in [-4.0, 0.0, 4.0] {
                p.linia(&[(x + d * 0.5, y), (x + d, y - 6.0 + d.abs() * 0.5)], 2.4, ciemniej(TRAWA, 0.28));
            }
        }
        for (x, y, k) in [(112., 57., 0xFFFFFF), (188., 148., 0xFFD9E4), (32., 150., 0xFFFFFF)] {
            for i in 0..5 {
                let a = i as f32 / 5.0 * TAU;
                p.elipsa(x + a.cos() * 4.2, y + a.sin() * 4.2, 3.2, 3.2, k);
            }
            p.elipsa(x, y, 2.8, 2.8, 0xFFC93C);
        }
        // Kępki trawy przy ziemi i zapas marchewek.
        for i in 0..23 {
            let x = 16.0 + i as f32 * 8.4;
            let h = if (56.0..166.0).contains(&x) { 4.0 } else { 11.0 };
            p.linia(&[(x, 214.0), (x + (i as f32 * 1.9).sin() * 3.0, 213.0 - h)], 5.0, [ciemniej(TRAWA, 0.08), jasniej(TRAWA, 0.1)][i % 2]);
        }
        marchewka(p, 204.0, 184.0, 48.0, 1.0);
        marchewka(p, 206.0, 203.0, 80.0, 1.05);
    }
}

/// Marchewka: (x, y) = górny koniec korzenia, natka w kierunku kąta.
fn marchewka(p: &mut Plotno, x: f32, y: f32, kat: f32, s: f32) {
    p.grupa(|p| {
        p.przesun(x, y);
        p.obroc(kat, 0.0, 0.0);
        p.skaluj(s, s, 0.0, 0.0);
        for (dx, h) in [(-8., -15.), (8., -15.), (0., -21.)] {
            p.linia(&[(0., 2.), (dx * 0.6, h * 0.55), (dx, h)], 5.0, if dx == 0.0 { 0x6BAF4A } else { 0x549A3E });
        }
        p.plama(&[(-9., 3.), (0., -2.), (9., 3.), (6., 20.), (0., 36.), (-6., 20.)], pion(0.0, jasniej(MARCHEW, 0.15), 34.0, ciemniej(MARCHEW, 0.12)));
        for (a, b, y) in [(-6., -1., 9.), (1., 6., 15.), (-4., 0., 21.)] {
            p.linia(&[(a, y), (b, y + 0.6)], 1.8, alfa(ciemniej(MARCHEW, 0.5), 0.6));
        }
    });
}

impl Zwierzak {
    fn uszy(&self, p: &mut Plotno, z: &Poza) {
        if z.tyl > 0.5 {
            if self.baran {
                // Futro w załamaniu ucha: bez niego między uchem a głową prześwituje tło.
                let r = 12.0 * (1.0 - z.siega.0);
                for x in [-43.0, 43.0] {
                    p.elipsa(x, -21.0, r, r, promien((-14.0, -26.0), 92.0, jasniej(self.futro, 0.2), ciemniej(self.futro, 0.12)));
                }
            }
            // Od tyłu oklapnięte ucho jest po lewej, a całość niżej, żeby zmieściła się na obrazku.
            p.przesun(0.0, 1.0);
            p.skaluj(-0.92, 0.88, 0.0, -30.0);
        }
        // Nasada oraz kąt u nasady i na czubku (0 = w górę, dodatnie = w prawo).
        let c = z.stroj.czapka;
        let zwykle = if self.baran { [(-20., -38., -84., -177.), (30., -38., 84., 177.)] } else if c { [(-36., -22., -84., -34.), (40., -26., 50., 134.)] } else { [(-20., -34., -15., -3.), (27., -34., 9., 112.)] };
        let smutne = if self.baran { [(-23., -36., -106., -185.), (33., -36., 106., 185.)] } else { [(-38., -26., -112., -184.), (42., -26., 112., 184.)] };
        let tyl = if self.baran { [(-20., -38., -78., -148.), (30., -38., 78., 148.)] } else { [(-28., -30., -78., -118.), (-4., -38., -66., -112.)] };
        // Ujemny `trik` podaje `calosc`: siła lotu w skoku.
        let t = if self.baran { (-z.trik).max(0.0) } else { z.sen.max(z.zlosc * 0.7).max(-z.trik) };
        // Nasłuchuje: oba uszy stają i na zmianę obracają się jak radary.
        let nas = gladko(0.03, 0.12, z.odruch) * (1.0 - gladko(0.84, 0.97, z.odruch));
        let radar = [(z.odruch * 17.0).sin() * 17.0, (z.odruch * 17.0 + 2.2).sin() * 17.0];
        let czujne = |i: usize| {
            let s = if i == 0 { -1.0 } else { 1.0 };
            let (x, y, a, b) = (zwykle[i].0, zwykle[i].1, if self.baran { 58.0 } else if c { 48.0 } else { 9.0 }, if self.baran { 112.0 } else if c { 22.0 } else { 5.0 });
            (x, y, a * s + radar[i] * 0.4, b * s + radar[i])
        };
        for i in [1, 0] {
            let mix = |a: (f32, f32, f32, f32), b: (f32, f32, f32, f32), t: f32| (lerp(a.0, b.0, t), lerp(a.1, b.1, t), lerp(a.2, b.2, t), lerp(a.3, b.3, t));
            let (x, y, k0, k1) = mix(mix(mix(zwykle[i], smutne[i], z.smutek), tyl[i], t), czujne(i), nas);
            let f = i as f32 * 1.3;
            let kiw = (z.czas * 1.5 - f).sin() * 2.0 + (z.krok * TAU * 2.0 - f).sin() * 6.0 * z.ruch * (1.0 - t) + (z.czas * 8.0 - f).sin() * 3.0 * z.radosc;
            // W rytm muzyki uszy strzygą na zmianę: raz lewe, raz prawe.
            let s = if (i == 0) != self.baran { -1.0 } else { 1.0 };
            let strzyg = (s * z.glowa.2).max(0.0) * s;
            // Nad kubełkiem głowa się pochyla, a uszy zostają w tyle (od tyłu są odbite, stąd plus).
            // Prawe ucho barana zwisa wtedy przy samej głowie.
            let zostaje = if self.baran && i == 0 { (-20.0, 15.0) } else { (26.0, 40.0) };
            let w = z.siega.0 * z.tyl;
            self.ucho(p, (x, y), k0 + kiw * 0.4 + strzyg * 1.5 + zostaje.0 * w, k1 + kiw * 2.0 + strzyg * 5.0 + zostaje.1 * w, z.tyl);
        }
    }

    /// Długie ucho, które może się zginać mniej więcej w połowie.
    fn ucho(&self, p: &mut Plotno, baza: P, k0: f32, k1: f32, tyl: f32) {
        const N: usize = 8;
        let krok = if self.baran { 11.2 } else { 7.2 };
        let mut os = [(baza, 0.0f32); N + 1];
        for i in 1..=N {
            let t = i as f32 / N as f32;
            let a = lerp(k0, k1, if self.baran { gladko(0.1, 0.62, t) } else { gladko(0.25, 0.8, t) }).to_radians();
            let q = os[i - 1].0;
            os[i] = ((q.0 + a.sin() * krok, q.1 - a.cos() * krok), a);
        }
        os[0].1 = os[1].1;
        let ksztalt = |od: usize, do_: usize, szer: f32| {
            let bok = |i: usize, s: f32| {
                let ((x, y), a) = os[i];
                let t = i as f32 / N as f32;
                let r = szer * if self.baran { 0.5 + 0.42 * (t * PI * 0.65).sin() } else { 0.72 + 0.42 * (t * PI).sin() } * if i == do_ { 0.8 } else { 1.0 };
                (x + a.cos() * r * s, y + a.sin() * r * s)
            };
            let (k, a) = os[do_];
            let mut v: Vec<P> = (od..=do_).map(|i| bok(i, -1.0)).collect();
            v.push((k.0 + a.sin() * 5.0, k.1 - a.cos() * 5.0));
            v.extend((od..=do_).rev().map(|i| bok(i, 1.0)));
            plama(&v)
        };
        let futro = ksztalt(0, N, 12.5);
        if self.baran && tyl < 0.5 {
            // Ucho wisi wnętrzem do policzka, więc róż widać tylko na brzegu.
            p.grupa(|p| {
                p.przesun(-3.0 * k0.signum(), 2.0);
                p.wypelnij(&futro, ROZ);
            });
        }
        p.wypelnij(&futro, promien(baza, 62.0, jasniej(self.uszy, 0.25), ciemniej(self.uszy, 0.06)));
        if let Some(c) = self.czubki {
            let (x, y) = os[N].0;
            p.przytnij(&futro, |p| p.elipsa(x, y, 14.0, 14.0, c));
        }
        if !self.baran && tyl < 0.5 {
            p.wypelnij(&ksztalt(1, N - 1, 6.2), promien(baza, 60.0, ROZ, jasniej(ROZ, 0.35)));
        }
    }
}

/// Odmiany do wyboru w oknie; pierwsza jest domyślna.
pub const ODMIANY: &[super::Odmiana] = &[
    ("Łaciaty", &LACIATY),
    ("Dziki", &DZIKI),
    ("Wiedeński biały", &WIEDENSKI),
    ("Baran", &BARAN),
    ("Kalifornijski", &KALIFORNIJSKI),
];

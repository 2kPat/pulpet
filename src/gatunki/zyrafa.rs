use super::{
    lis::listek,
    panda::gladko,
    zebra::{goly, kopyto, na_ciele, na_oczach, nogi, rekawiczka_na_wierzch},
};
use crate::{plotno::*, szkielet::*};
use std::f32::consts::{PI, TAU};

/// Mniejsza głowa na podniesionej szyi: stąd widać, że to żyrafa.
const GLOWA: f32 = 0.9;
pub const CALA: f32 = 0.88;

pub struct Zwierzak {
    futro: u32,
    lapki: u32,
    lata: u32,
    /// Środek łaty, gdy ma jaśniejszy brzeg.
    rdzen: u32,
    r: f32,
    /// Postrzępione jak liść winorośli zamiast wielokątów.
    liscie: bool,
    grzywa: u32,
    pysk: u32,
    /// „Skarpetki”: nóżki bez łat.
    skarpetki: bool,
}
impl Postac for Zwierzak {
    fn futro(&self) -> u32 {
        self.futro
    }
    fn lapki(&self) -> u32 {
        self.lapki
    }
    fn ogon(&self, p: &mut Plotno, z: &Poza) {
        let m = rytm(z.czas, 2.0, 8.0, z.radosc, 0.0) * lerp(5.0, 13.0, z.radosc) * (1.0 - 0.8 * z.sen) + ((z.krok - 0.2) * TAU).sin() * 7.0 * z.ruch;
        p.obroc(m + 14.0 * z.radosc.max(z.ruch.min(1.0)) + 44.0 * z.siad.max(z.sen).max(z.slupek) + 14.0 * z.sen, 0.0, 0.0);
        p.linia(&[(8., 0.), (-9., 0.), (-18., 10.), (-21., 26.)], 6.5, ciemniej(self.futro, 0.08));
        p.plama(&[(-19., 20.), (-13., 30.), (-15., 42.), (-23., 51.), (-30., 43.), (-29., 30.), (-24., 21.)], self.grzywa);
    }
    fn wzor_tulowia(&self, p: &mut Plotno, z: &Poza) {
        let laty = [(0.12, 0.05), (0.37, 0.08), (0.62, 0.08), (0.88, 0.1), (0.0, 0.52), (0.24, 0.5), (0.5, 0.5), (0.76, 0.5), (1.0, 0.5), (0.12, 0.95), (0.38, 0.93), (0.63, 0.93), (0.9, 0.95)];
        for (i, (u, v)) in laty.into_iter().enumerate() {
            self.lata(p, na_ciele(z, u, v), (self.r, self.r), i);
        }
    }
    fn na_tulowiu(&self, p: &mut Plotno, z: &Poza) {
        p.grupa(|p| {
            p.przesun(0.0, crate::gatunki::zebra::podskok(z));
            let [tyl, przod, ..] = nogi(z);
            self.noga(p, z, tyl, true, false);
            if !na_oczach(z) {
                self.noga(p, z, przod, true, true);
            }
        });
        // Grzywa sterczy z karku, potem szyja w kolorze tułowia, żeby nie było szwu.
        let w = (z.czas * 2.1).sin() * 0.05 + (z.krok * TAU * 2.0).cos() * 0.08 * z.ruch;
        let mut grzywa: Vec<P> = (0..=8).map(|i| self.na_szyi(z, 0.12 + i as f32 * 0.11, if i % 2 == 0 { -1.22 } else { -1.62 + w })).collect();
        grzywa.extend([self.na_szyi(z, 1.0, 0.0), self.na_szyi(z, 0.1, 0.0)]);
        p.plama(&grzywa, self.grzywa);
        let dol = if z.stroj.kurtka { 0.12 } else { 0.0 };
        let boki = [(dol, -1.0), (0.3, -1.0), (0.6, -1.0), (1.0, -1.0), (1.0, 1.0), (0.6, 1.0), (0.3, 1.0), (dol, 1.0), (dol - 0.12, 0.0)];
        let szyja = plama(&boki.map(|(u, v)| self.na_szyi(z, u, v)));
        p.wypelnij(&szyja, pion(138.0, self.futro, 208.0, ciemniej(self.futro, 0.16)));
        let (a, b) = (self.na_szyi(z, 0.0, 0.0), self.na_szyi(z, 1.0, 0.0));
        let ry = self.r * 0.86 * ((b.1 - a.1).hypot(b.0 - a.0) / 80.0).clamp(0.8, 1.7);
        p.przytnij(&szyja, |p| {
            for (i, (u, v)) in [(0.02, 0.5), (0.2, -0.62), (0.36, 0.55), (0.52, -0.6), (0.68, 0.55)].into_iter().enumerate() {
                self.lata(p, self.na_szyi(z, u, v), (self.r * 0.86, ry), i + 3);
            }
            p.elipsa(b.0, b.1 + 34.0, 30.0, 10.0, alfa(ciemniej(self.futro, 0.8), 0.13));
        });
    }
    fn efekty(&self, p: &mut Plotno, z: &Poza) {
        let [_, przod_d, tyl, przod] = nogi(z);
        self.noga(p, z, tyl, false, false);
        rekawiczka_na_wierzch(p, z);
        if na_oczach(z) {
            self.noga(p, z, przod_d, false, true);
        }
        // Śpiąca żyrafa chowa bliższą przednią nóżkę pod głową.
        if z.sen < 0.35 {
            self.noga(p, z, przod, false, true);
        }
    }
    fn uszy_tyl(&self, p: &mut Plotno, z: &Poza) {
        let maj = (z.czas * 1.9).sin() * 2.5 + (z.krok * TAU * 2.0).cos() * 6.0 * z.ruch + (z.czas * 12.0).sin() * 4.0 * z.radosc;
        // Uszy odstają na boki pod różkami.
        for s in [1.0, -1.0] {
            p.grupa(|p| {
                p.przesun(-43.0 * s, -20.0);
                p.skaluj(s, 1.0, 0.0, 0.0);
                p.obroc(maj + 8.0 - 30.0 * z.smutek * (1.0 - 0.6 * z.sen) + 26.0 * z.zlosc - 10.0 * z.sen, 0.0, 0.0);
                p.plama(&[(12., -9.), (-10., -14.), (-28., -11.), (-40., 0.), (-28., 9.), (-10., 11.), (12., 9.)], pion(-14.0, self.futro, 11.0, ciemniej(self.futro, 0.12)));
                if z.tyl < 0.5 {
                    p.plama(&[(4., -3.), (-12., -7.), (-26., -5.), (-32., 0.), (-24., 4.), (-10., 5.), (4., 4.)], 0xF2B7A4);
                }
            });
        }
        // Różki; czapka rozpycha je na boki.
        for (x, kat) in [(-17.0, -9.0), (19.0, 9.0)] {
            p.grupa(|p| {
                let bok = if z.stroj.czapka { 3.2 } else { 1.0 };
                p.przesun(x * if z.stroj.czapka { 1.5 } else { 1.0 }, -36.0);
                p.obroc(kat * bok + maj * 0.25, 0.0, 0.0);
                p.linia(&[(0., 8.), (0., -30.)], 11.0, pion(-30.0, self.futro, 4.0, ciemniej(self.futro, 0.14)));
                p.elipsa(0.0, -34.0, 9.5, 8.5, promien((-3.0, -38.0), 14.0, jasniej(self.grzywa, 0.2), self.grzywa));
            });
        }
        p.plama(&[(-10., -38.), (-9., -50.), (-3., -47.), (1., -57.), (6., -48.), (12., -51.), (12., -38.)], self.grzywa);
    }
    fn wzor_glowy(&self, p: &mut Plotno, _z: &Poza) {
        for (i, (x, y, r)) in [(-24., -30., 0.95), (4., -36., 0.8), (31., -31., 0.9), (-47., -6., 0.85), (-50., 19., 0.7), (55., -8., 0.8), (4., -14., 0.5)].into_iter().enumerate() {
            self.lata(p, (x, y), (self.r * r, self.r * r), i + 2);
        }
        p.elipsa(8.0, 35.0, 35.0, 21.0, pion(14.0, jasniej(self.pysk, 0.25), 48.0, self.pysk));
    }
    fn pyszczek(&self, p: &mut Plotno, z: &Poza) {
        for x in [-3.0, 19.0] {
            p.elipsa(x, 20.5, 3.6, 2.6, ciemniej(self.grzywa, 0.3));
        }
        usmiech(p, 8.0, 26.0, z);
        // Długie rzęsy.
        if !z.stroj.okulary {
            for (x, s) in [(-15.0, -1.0), (31.0, 1.0)] {
                let y = if z.radosc > 0.5 || z.sen > 0.5 || z.mrug > 0.7 { 7.5 } else { 1.0 };
                p.linia(&[(x + 9.0 * s, y), (x + 15.5 * s, y - 3.5)], 2.6, CIEMNY);
                p.linia(&[(x + 10.0 * s, y + 4.0), (x + 16.5 * s, y + 2.5)], 2.6, CIEMNY);
            }
        }
    }
    fn uklad_glowy(&self, z: &Poza) -> Uklad {
        let t = postep(z);
        let o = (t - 0.57).max(0.0);
        // Odruch: głowa schodzi do kałuży i odskakuje na sprężynie.
        let pije = pije(z);
        let po = (z.odruch - 0.66).max(0.0);
        let odskok = (1.0 - z.sen) * 16.0 * (po * 34.0).sin() * (-po * 11.0).exp() + 7.0 * gladko(z.odruch, 0.02, 0.09) * (1.0 - gladko(z.odruch, 0.1, 0.2)) + 2.5 * pije * (z.odruch * 60.0).sin();
        let w_gorze = gladko(t, 0.28, 0.36) - gladko(t, 0.48, 0.57);
        // Zamach w dół, wystrzał w górę i powrót na sprężynie.
        let sztuczka = 56.0 * w_gorze - 16.0 * (gladko(t, 0.17, 0.26) - gladko(t, 0.28, 0.32)) - 20.0 * (o * 58.0).sin() * (-o * 13.0).exp();
        // Do zakrywania oczu głowa schodzi tam, gdzie sięgają łapki.
        let skala = lerp(GLOWA, 1.0, z.zakrywa);
        Uklad {
            dx: 7.0 * (t * 42.0).sin() * w_gorze + 4.0 * z.smutek * (1.0 - z.sen) + 54.0 * pije,
            lot: (36.0 + 2.5 * z.radosc - 12.0 * z.smutek - 5.0 * z.zlosc) * (1.0 - z.sen) * (1.0 - z.zakrywa) + sztuczka + odskok - 85.0 * pije,
            obrot: 14.0 * pije + 5.0 * (t * 42.0 - 0.8).sin() * w_gorze + 5.0 * z.smutek * (1.0 - z.sen),
            sx: skala,
            sy: skala,
        }
    }

    fn szer_kolnierza(&self, z: &Poza) -> f32 {
        lerp(0.76, 1.0, z.sen)
    }
    fn przesun_pysk(&self, z: &Poza) -> P {
        // Punkt (8, 26) głowy przeniesiony przez podniesioną szyję i pomniejszenie całości.
        let (g, u) = (srodek_glowy(self, z), self.uklad_glowy(z));
        let (s, c) = u.obrot.to_radians().sin_cos();
        let (x, y) = (g.0 + u.dx + (8.0 * c - 26.0 * s) * u.sx, g.1 - u.lot + (8.0 * s + 26.0 * c) * u.sy);
        (lerp(OS, x, CALA) - g.0 - 8.0, lerp(ZIEMIA, y, CALA) - g.1 - 26.0)
    }

    fn je_popcorn(&self) -> crate::tyl::Je {
        crate::tyl::Je::Jezyk
    }
    fn tyl_uklad_glowy(&self, z: &Poza) -> Uklad {
        // Do kubełka trochę się nachyla, resztę załatwia język.
        let s = z.siega.0;
        Uklad { dx: 7.0 * s, lot: 45.0 - 17.0 * s, obrot: 9.0 * s, sx: GLOWA, sy: GLOWA }
    }
    fn tyl_tulowia(&self, p: &mut Plotno, _z: &Poza) {
        for (i, (x, y)) in [(82., 146.), (139., 147.), (74., 168.), (96., 163.), (124., 165.), (147., 169.), (84., 187.), (107., 184.), (131., 187.), (68., 201.), (97., 203.), (121., 204.), (151., 193.)].into_iter().enumerate() {
            self.lata(p, (x, y), (self.r, self.r), i);
        }
    }
    fn tyl_grzbiet(&self, p: &mut Plotno, z: &Poza) {
        // Długa szyja wyrasta z pleców; środkiem biegnie grzywa.
        let u = self.tyl_uklad_glowy(z);
        let gora = (110.0 + u.dx + z.glowa.0, 98.0 - u.lot + z.glowa.1);
        let q = |t: f32, bok: f32| {
            let (x, y) = lerp_p((110.0, if z.stroj.kurtka { 132.0 } else { 150.0 }), gora, t);
            (x + bok * lerp(24.0, 14.5, (t * 1.5).min(1.0)), y)
        };
        let szyja = plama(&[q(0.0, -1.0), q(0.3, -1.0), q(0.6, -1.0), q(1.0, -1.0), q(1.0, 1.0), q(0.6, 1.0), q(0.3, 1.0), q(0.0, 1.0)]);
        p.wypelnij(&szyja, pion(60.0, jasniej(self.futro, 0.05), 210.0, ciemniej(self.futro, 0.16)));
        p.przytnij(&szyja, |p| {
            for (i, (t, bok)) in [(0.1, -0.62), (0.2, 0.66), (0.4, -0.75), (0.52, 0.72), (0.7, -0.7), (0.84, 0.75)].into_iter().enumerate() {
                self.lata(p, q(t, bok), (self.r * 0.8, self.r * 0.8), i + 3);
            }
        });
        // Na plecach zwęża się w szpic.
        let zab = |s: f32| move |i: usize| (i as f32 / 8.0, s * [0.03, 0.2, 0.17, 0.34, 0.22, 0.4, 0.24, 0.42, 0.26][i]);
        p.plama(&(0..9).map(zab(-1.0)).chain((0..9).rev().map(zab(1.0))).map(|(t, bok)| q(t, bok)).collect::<Vec<P>>(), self.grzywa);
    }
    fn tyl_glowy(&self, p: &mut Plotno, _z: &Poza) {
        for (i, (x, y, r)) in [(-26., -28., 0.95), (27., -29., 0.9), (-45., -4., 0.8), (44., -3., 0.85), (-22., 0., 0.85), (22., 2., 0.8), (-36., 23., 0.85), (37., 24., 0.8), (-15., 27., 0.7), (17., 29., 0.75)].into_iter().enumerate() {
            self.lata(p, (x, y), (self.r * r, self.r * r), i + 2);
        }
        let zab = |s: f32| move |i: usize| (s * if i % 2 == 0 { 4.0 } else { 7.5 }, -52.0 + i as f32 * 13.0);
        p.plama(&(0..9).map(zab(-1.0)).chain((0..9).rev().map(zab(1.0))).collect::<Vec<P>>(), self.grzywa);
    }
    fn tyl_na_wierzchu(&self, p: &mut Plotno, z: &Poza) {
        super::zebra::kopyta_z_tylu(p, z, ciemniej(self.grzywa, 0.25));
    }
    /// Szyja kołysze się jak wahadło, a potem robi peryskop: w dół na uderzenie i z powrotem do góry.
    fn ruch_tanca(&self, b: f32, z: &mut Poza) -> Option<Uklad> {
        let (bum, bok, t) = (bum(b), na_boki(b), b.rem_euclid(8.0));
        let peryskop = gladko(t, 3.5, 4.0) - gladko(t, 7.5, 8.0);
        let wahadlo = 1.0 - peryskop;
        (z.ruch, z.krok) = (0.45, (b * 0.5).rem_euclid(1.0).max(0.001));
        (z.radosc, z.pysk) = (1.0, 0.5 * (1.0 - bum) * peryskop);
        // W peryskopie na zmianę zerka w lewo i w prawo.
        z.glowa = (5.0 * bok * peryskop + 8.0 * bok * wahadlo, 4.0 * bum * wahadlo + (31.0 * bum - 6.0) * peryskop, 13.0 * bok * wahadlo + 5.0 * bok * peryskop);
        z.merda = -16.0 * bok;
        Some(Uklad { dx: -8.0 * bok * wahadlo, sy: 1.0 - 0.02 * bum - 0.03 * bum * peryskop, ..Default::default() })
    }

    fn sztuczka(&self) -> (&'static str, f32) {
        ("Sięga po listek", 3.6)
    }
    fn calosc(&self, p: &mut Plotno, z: &Poza) -> bool {
        // Ujemny `trik` = rysunek w środku: całość zmniejszona tak samo jak na co dzień.
        if z.trik < 0.0 {
            return false;
        }
        let t = z.trik;
        let trwa = gladko(t, 0.0, 0.08) - gladko(t, 0.92, 1.0);
        let patrzy = gladko(t, 0.03, 0.08) - gladko(t, 0.34, 0.4);
        let zuje = gladko(t, 0.5, 0.56) - gladko(t, 0.86, 0.94);
        let z0 = Poza {
            trik: -1.0 - t,
            siad: z.siad * (1.0 - trwa),
            sen: z.sen * (1.0 - trwa),
            ruch: z.ruch * (1.0 - trwa),
            patrz: lerp_p(z.patrz, (0.5, -1.0), patrzy),
            pysk: z.pysk.max(gladko(t, 0.3, 0.34) - gladko(t, 0.36, 0.38)).max(zuje * (0.4 + 0.4 * (t * 75.0).sin())),
            radosc: z.radosc.max(gladko(t, 0.57, 0.6) - gladko(t, 0.92, 1.0)),
            ..*z
        };
        p.grupa(|p| {
            p.skaluj(CALA, CALA, OS, ZIEMIA);
            rysuj(p, self, &z0);
            // Listek spada kołysząc się, a po złapaniu znika w pyszczku.
            let rosnie = gladko(t, 0.08, 0.16) * (1.0 - gladko(t, 0.52, 0.8));
            if rosnie > 0.02 {
                let u = self.uklad_glowy(&z0);
                let g = srodek_glowy(self, &z0);
                let pysk = (g.0 + u.dx + 9.0, g.1 - u.lot + 29.0);
                let leci = (174.0 + (t * 34.0).sin() * 13.0, lerp(-16.0, 24.0, (t / 0.34).min(1.0)));
                let (x, y) = lerp_p(leci, pysk, gladko(t, 0.31, 0.35));
                p.przesun(x, y);
                // W pyszczku układa się w bok, żeby nie zasłaniać oka.
                p.obroc(lerp((t * 34.0).cos() * 16.0 + 38.0, 108.0 + 5.0 * (t * 75.0).sin(), gladko(t, 0.31, 0.35)), 0.0, 0.0);
                p.skaluj(rosnie * 1.25, rosnie * 1.25, 0.0, 0.0);
                p.linia(&[(0., 4.), (0., -26.)], 3.0, 0x6B8F3C);
                for (y, kat, k) in [(-2., -62., 0x7DB04A), (-2., 62., 0x8FC456), (-14., -50., 0x7DB04A), (-14., 50., 0x8FC456), (-24., 0., 0x9FD166)] {
                    listek(p, (0.0, y), kat, 20.0, k);
                }
            }
        });
        true
    }

    fn odruch(&self) -> (&'static str, f32) {
        ("Pije w rozkroku", 3.2)
    }
    fn ruch_odruchu(&self, k: f32, z: &mut Poza) -> Uklad {
        let garb = |a: f32, b: f32| (((k - a) / (b - a)).clamp(0.0, 1.0) * PI).sin();
        // Rozstawia nóżki, chłepce, a potem prostuje się z podskokiem.
        let rozkrok = gladko(k, 0.08, 0.26) - gladko(k, 0.6, 0.68);
        (z.krok, z.ruch) = (0.25, 1.5 * rozkrok);
        z.patrz = (0.4 * rozkrok, 0.9 * rozkrok);
        z.pysk = if (0.3..0.6).contains(&k) { 0.3 + 0.3 * (k * 110.0).sin() } else { 0.5 * garb(0.64, 0.76) };
        z.radosc = gladko(k, 0.76, 0.8);
        Uklad { lot: 16.0 * garb(0.61, 0.75), sy: 1.0 - 0.06 * rozkrok - 0.08 * garb(0.74, 0.86), ..Default::default() }
    }
    fn za_cialem(&self, p: &mut Plotno, z: &Poza) {
        // Kałuża z kręgami na wodzie, do której schyla się w odruchu.
        let r = gladko(z.odruch, 0.04, 0.18) * (1.0 - gladko(z.odruch, 0.76, 0.92));
        if r > 0.02 {
            // Podskakuje tylko żyrafa, woda zostaje na ziemi.
            p.przesun(0.0, self.ruch_odruchu(z.odruch, &mut Poza::default()).lot / CALA);
            p.elipsa(198.0, 207.0, 46.0 * r, 8.5 * r, 0x8CCBEA);
            let k = z.odruch * 9.0 % 1.0;
            p.obrysuj(&elipsa(200.0, 207.0, (12.0 + 30.0 * k) * r, (2.0 + 5.5 * k) * r).unwrap(), 1.8, alfa(0xFFFFFF, 0.8 * (1.0 - k)));
        }
    }

    fn domek(&self) -> &'static str {
        "wysoka chatka"
    }
    fn w_domku(&self) -> P {
        (-3.0, -4.0)
    }
    fn domek_tyl(&self, p: &mut Plotno, _czas: f32) {
        p.plama(&[(34., 206.), (30., 140.), (44., 90.), (110., 62.), (176., 90.), (190., 140.), (186., 206.), (110., 212.)], promien((110.0, 150.0), 92.0, 0xC58B5C, 0x6E4636));
        p.elipsa(110.0, 205.0, 78.0, 11.0, 0xE3B768);
    }
    fn domek_przod(&self, p: &mut Plotno, czas: f32) {
        // Gliniana ściana z wysokim wejściem i malowanym szlaczkiem.
        let sciana = plama(&[(24., 208.), (22., 150.), (30., 92.), (110., 70.), (190., 92.), (198., 150.), (196., 208.), (110., 214.)]);
        let wejscie = plama(&[(48., 216.), (47., 150.), (58., 100.), (110., 78.), (162., 100.), (173., 150.), (172., 216.), (110., 226.)]);
        p.z_otworem(&sciana, &wejscie, pion(80.0, 0xF0B47C, 210.0, 0xD48A5A));
        for (x0, x1) in [(26.0, 46.0), (175.0, 195.0)] {
            for (y, k) in [(132., 0xFFF1D6), (152., 0xB6503C), (172., 0xFFF1D6)] {
                p.linia(&[(x0, y), ((x0 + x1) / 2.0, y - 8.0), (x1, y)], 4.4, k);
            }
        }
        // Strzecha: trzy warstwy słomy, każda z postrzępionym brzegiem.
        let w = (czas * 1.2).sin() * 1.2;
        for (y, r, gora, k) in [(76.0, 100.0, 42.0, 0xC98F3E), (57.0, 74.0, 30.0, 0xDDA94F), (38.0, 46.0, 17.0, 0xEEC468)] {
            let mut dach = vec![(110.0 - r * 0.34, gora), (110.0 + r * 0.34, gora)];
            let n = (r / 7.0) as i32;
            for i in (-n..=n).rev() {
                let u = i as f32 / n as f32;
                let dol = y - 16.0 * u * u.abs().powf(0.6) * u.signum() + 8.0 * u.abs();
                dach.push((110.0 + r * u + w * 0.5, dol + if i % 2 == 0 { 5.0 } else { -2.0 }));
            }
            p.wypelnij(&wielokat(&dach), pion(gora, jasniej(k, 0.15), y + 6.0, ciemniej(k, 0.1)));
            p.obrysuj(&wielokat(&dach), 3.0, ciemniej(k, 0.06));
        }
        p.plama(&[(98., 26.), (101., 10.), (110., 5.), (119., 10.), (122., 26.), (110., 30.)], 0xB6503C);
        p.linia(&[(101., 20.), (110., 23.), (119., 20.)], 3.4, 0xFFF1D6);
        // Akacjowe gałązki przy progu.
        for (x, s) in [(30.0, 1.0), (192.0, -1.0)] {
            for (dx, kat, k) in [(-6., -34., 0x6F9A48), (8., 30., 0x7FAE52), (1., -4., 0x95C263)] {
                listek(p, (x + dx, 216.0), (kat + w * 2.0) * s, 30.0, k);
            }
        }
    }
}
impl Zwierzak {
    fn lata(&self, p: &mut Plotno, (x, y): P, r: P, ziarno: usize) {
        let n = if self.liscie { 12 } else { 6 };
        let z = ziarno as f32;
        let ksztalt = |s: f32| {
            let punkty: Vec<P> = (0..n)
                .map(|i| {
                    let a = (i as f32 + z * 0.37) / n as f32 * TAU;
                    let f = s * (0.9 + 0.14 * (i as f32 * 2.4 + z * 1.7).sin()) * if self.liscie && i % 2 == 1 { 0.55 } else { 1.0 };
                    (x + a.cos() * r.0 * f, y + a.sin() * r.1 * f)
                })
                .collect();
            wielokat(&punkty)
        };
        // Obrys w tym samym kolorze zaokrągla rogi.
        for (s, k) in [(0.88, self.lata), (0.5, self.rdzen)] {
            if s > 0.8 || k != self.lata {
                p.wypelnij(&ksztalt(s), k);
                p.obrysuj(&ksztalt(s), 3.0, k);
            }
        }
    }
    fn noga(&self, p: &mut Plotno, z: &Poza, (a, b): (P, P), dalsza: bool, przod: bool) {
        let (nogawka, but) = if przod { (z.stroj.kurtka, z.stroj.rekawiczki) } else { (z.stroj.spodenki, z.stroj.buty) };
        if !self.skarpetki && !nogawka {
            let (dx, dy) = kierunek(a, b);
            for (i, (v, bok, r)) in [(-0.05, -2.0, 0.62), (0.4, 3.5, 0.54), (0.68, -4.5, 0.42)].into_iter().enumerate() {
                if (!dalsza || v > 0.5) && v < goly(a, b, but) {
                    let s = lerp_p(a, b, v);
                    let r = self.r * r;
                    self.lata(p, (s.0 - dy * bok, s.1 + dx * bok), (r, r), i + przod as usize);
                }
            }
        }
        if but {
            return;
        }
        let k = ciemniej(self.grzywa, 0.25);
        kopyto(p, (a, b), if dalsza { ciemniej(k, 0.2) } else { k });
    }
    /// Punkt na szyi: `u` od barków (0) do głowy (1), `v` od karku (-1) do gardła (1).
    fn na_szyi(&self, z: &Poza, u: f32, v: f32) -> P {
        let dol = lerp_p(lerp_p(lerp_p((124., 156.), (122., 152.), z.siad), (120., 188.), z.sen), (114., 140.), z.slupek);
        let (g, k) = (srodek_glowy(self, z), self.uklad_glowy(z));
        // W tańcu głowa wychyla się z całą szyją, a nie sama.
        let gora = (g.0 + k.dx + z.glowa.0 + (40.0 + k.lot) * z.glowa.2.to_radians().sin(), g.1 - k.lot + 6.0 + z.glowa.1);
        let (dx, dy) = kierunek(dol, gora);
        let s = lerp(21.0, 14.5, (u * 1.6).clamp(0.0, 1.0));
        // Lekki łuk, jak u łabędzia.
        let bok = s * v - 14.0 * u * (1.0 - u) * (1.0 - z.sen);
        let c = lerp_p(dol, gora, u);
        (c.0 - dy * bok, c.1 + dx * bok)
    }
}

/// Jak nisko głowa jest w odruchu, 0..1. Budząca się żyrafa i tak ma ją przy ziemi.
fn pije(z: &Poza) -> f32 {
    (gladko(z.odruch, 0.1, 0.28) - gladko(z.odruch, 0.6, 0.67)) * (1.0 - z.sen)
}
/// Postęp sztuczki także wewnątrz `calosc`, gdzie `trik` jest ujemny.
fn postep(z: &Poza) -> f32 {
    if z.trik < 0.0 { -1.0 - z.trik } else { z.trik }
}

/// Odmiany do wyboru w oknie; pierwsza jest domyślna.
pub const ODMIANY: &[super::Odmiana] = &[
    ("Siatkowana", &SIATKOWANA),
    ("Masajska", &Zwierzak { futro: 0xF9DDA2, lapki: 0xF9DDA2, lata: 0x8F5033, rdzen: 0x8F5033, r: 12.6, liscie: true, grzywa: 0x5E3528, ..SIATKOWANA }),
    ("Rothschilda", &Zwierzak { futro: 0xFFEBC4, lapki: 0xFFF9EC, lata: 0xD8924F, rdzen: 0x96502F, skarpetki: true, ..SIATKOWANA }),
    // Rzadka, leucystyczna: łaty ledwie widać, ale oczy zostają ciemne.
    ("Biała", &Zwierzak { futro: 0xFFFBF3, lapki: 0xFFFBF3, lata: 0xECD3B2, rdzen: 0xECD3B2, grzywa: 0xD2AC86, pysk: 0xFFEFE6, ..SIATKOWANA }),
];

const SIATKOWANA: Zwierzak = Zwierzak { futro: 0xFFE3AE, lapki: 0xFFE3AE, lata: 0xC4713A, rdzen: 0xC4713A, r: 11.5, liscie: false, grzywa: 0x7A4430, pysk: 0xFFF2DC, skarpetki: false };

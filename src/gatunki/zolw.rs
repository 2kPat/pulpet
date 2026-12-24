use crate::{plotno::*, szkielet::*};
use std::f32::consts::{FRAC_PI_3, TAU};

#[derive(Clone, Copy, PartialEq)]
enum Tarczki {
    Zwykle,
    /// Ciemna plama w środku każdej tarczki.
    Plamy,
    /// Żółte promienie rozchodzące się ze środka.
    Gwiazdy,
    /// Żółte obrysy tarczek i prążkowany brzeg.
    Linie,
    /// Żółte kropki.
    Kropki,
    /// Smugi i niski, opływowy pancerz.
    Smugi,
}
#[derive(Clone, Copy, PartialEq)]
enum Glowa {
    Plamki,
    /// Żółte paski i czerwona plama za okiem.
    Paski,
    /// Ciemna czapeczka na czubku.
    Czapeczka,
    Kropki,
    /// Ciemne tarczki z jasnymi szwami.
    Luski,
}

pub struct Zwierzak {
    futro: u32,
    lapki: u32,
    /// Broda i brzuch.
    broda: u32,
    brzuch: u32,
    skorupa: u32,
    /// Kolor znaków na tarczkach.
    znak: u32,
    /// Brzeg skorupy: ciemniejszy i jaśniejszy.
    brzeg: (u32, u32),
    tarczki: Tarczki,
    glowa: Glowa,
    oko: Option<u32>,
}
const KLASYCZNY: Zwierzak = Zwierzak {
    futro: 0x9CCF74,
    lapki: 0x9CCF74,
    broda: 0xCEE3AC,
    brzuch: 0xF7EDB9,
    skorupa: 0xCB8B50,
    znak: 0,
    brzeg: (0xEBC887, 0xF9E3B4),
    tarczki: Tarczki::Zwykle,
    glowa: Glowa::Plamki,
    oko: None,
};
/// Środek otworu skorupy, do którego żółw się chowa.
const OTWOR: P = (134.0, 176.0);

/// 0..1 z łagodnym początkiem i końcem, gdy t idzie od a do b.
pub fn plynnie(a: f32, b: f32, t: f32) -> f32 {
    let x = ((t - a) / (b - a)).clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

/// Górka 0..1..0 dla t między a i b.
fn gorka(a: f32, b: f32, t: f32) -> f32 {
    (std::f32::consts::PI * ((t - a) / (b - a)).clamp(0.0, 1.0)).sin()
}

/// Szeroki uśmiech gadów i płazów; reaguje na te same pola pozy co `usmiech`.
pub fn szeroki_usmiech(p: &mut Plotno, x: f32, y: f32, w: f32, z: &Poza) {
    if z.okragle && z.pysk > 0.05 {
        return okragla(p, x, y + 2.0, z.pysk);
    }
    if z.smutek.max(z.zlosc) > 0.5 && z.pysk < 0.2 {
        p.linia(&[(x - w * 0.6, y + 6.0), (x, y + 1.0), (x + w * 0.6, y + 6.0)], 3.0, CIEMNY);
        return;
    }
    if crate::usposobienie::usta(p, x, y, w * 0.62, z) {
        return;
    }
    let o = z.pysk.max(z.radosc * 0.75);
    if o > 0.05 {
        let h = 5.0 + 11.0 * o;
        let buzia = plama(&[(x - w * 0.8, y + 2.5), (x, y + 5.0), (x + w * 0.8, y + 2.5), (x + w * 0.5, y + h - 1.0), (x, y + h + 2.0), (x - w * 0.5, y + h - 1.0)]);
        p.wypelnij(&buzia, 0x8C3044);
        p.przytnij(&buzia, |p| p.elipsa(x, y + h + 2.0, w * 0.55, 6.0, 0xFF8E97));
    }
    p.linia(&[(x - w, y), (x - w * 0.5, y + 4.5), (x, y + 6.0), (x + w * 0.5, y + 4.5), (x + w, y)], 2.9, CIEMNY);
}

/// Kolorowe tęczówki na otwartych oczach szkieletu; `zrenica` = półosie źrenicy.
pub fn teczowki(p: &mut Plotno, oczy: [P; 2], z: &Poza, kolor: u32, zrenica: P) {
    if z.radosc > 0.5 || z.sen > 0.5 || z.mrug > 0.7 || z.stroj.ciemne_szkla() {
        return;
    }
    for (x, y) in oczy {
        p.grupa(|p| {
            p.skaluj(1.0, 1.0 - z.mrug * 0.8, x, y + 4.0);
            p.elipsa(x, y, 9.8, 12.3, pion(y - 11.0, miks(CIEMNY, kolor, 0.45), y + 6.0, kolor));
            p.elipsa(x + z.patrz.0, y - 0.5, zrenica.0, zrenica.1, CIEMNY);
            p.elipsa(x - 3.2 + z.patrz.0, y - 5.0 + z.patrz.1, 4.9, 5.5, 0xFFFFFF);
            p.elipsa(x + 4.2, y + 5.4, 2.5, 2.5, alfa(0xFFFFFF, 0.9));
        });
    }
}

fn schowany(t: f32) -> f32 {
    plynnie(0.08, 0.24, t) - plynnie(0.76, 0.92, t)
}

impl Zwierzak {
    /// (0,0) = środek dolnej krawędzi; `otwor` 0..1 pokazuje ciemne wejście z przodu.
    fn rysuj_skorupe(&self, p: &mut Plotno, otwor: f32) {
        let sk = self.skorupa;
        if self.tarczki == Tarczki::Smugi {
            p.skaluj(1.05, lerp(0.84, 1.0, otwor), 0.0, 6.0);
        }
        let ksztalt = plama(&[(-50., -4.), (-45., -34.), (-26., -58.), (0., -66.), (26., -58.), (45., -34.), (50., -4.), (28., 6.), (0., 9.), (-28., 6.)]);
        let szew = if self.tarczki == Tarczki::Linie { self.znak } else { ciemniej(sk, 0.42) };
        p.wypelnij(&ksztalt, szew);
        p.przytnij(&ksztalt, |p| {
            self.rysuj_tarczki(p, &[(-20., -34.), (-20., -65.), (-20., -3.), (-47., -18.5), (-47., -49.5), (7., -18.5), (7., -49.5), (34., -34.), (34., -65.), (34., -3.), (61., -18.5)]);
            p.elipsa(-24.0, -56.0, 17.0, 6.0, alfa(0xFFFFFF, 0.22));
        });
        p.linia(&[(-48., -3.), (-26., 5.), (0., 8.), (26., 5.), (48., -3.)], 12.0, self.brzeg.0);
        p.linia(&[(-48., -5.5), (-26., 2.5), (0., 5.5), (26., 2.5), (48., -5.5)], 5.0, self.brzeg.1);
        if self.tarczki == Tarczki::Linie || self.tarczki == Tarczki::Gwiazdy {
            for (x, y) in [(-43., -2.), (-31., 3.), (-18., 6.), (-5., 8.), (8., 8.), (21., 6.), (34., 2.), (45., -3.)] {
                p.linia(&[(x, y - 3.5), (x + x * 0.02, y + 3.5)], 3.4, self.znak);
            }
        }
        if otwor > 0.01 {
            p.elipsa(20.0, -21.0, 27.0 * otwor, 23.0 * otwor, if self.tarczki == Tarczki::Zwykle { 0xF3D59B } else { miks(self.brzeg.0, self.brzeg.1, 0.6) });
            p.elipsa(20.0, -20.0, 22.5 * otwor, 19.0 * otwor, pion(-38.0, 0x4A2A30, -2.0, 0x70443F));
        }
    }
    /// Sześciokątne tarczki w podanych miejscach; kolor ciemnieje ku dołowi, od y = -60 do 0.
    fn rysuj_tarczki(&self, p: &mut Plotno, srodki: &[P]) {
        let sk = self.skorupa;
        for &(x, y) in srodki {
            let szesc = |r: f32| wielokat(&std::array::from_fn::<P, 6, _>(|i| {
                let (s, c) = (i as f32 * FRAC_PI_3).sin_cos();
                (x + c * r, y + s * r)
            }));
            let k = miks(jasniej(sk, 0.18), ciemniej(sk, 0.14), ((y + 60.0) / 60.0).clamp(0.0, 1.0));
            p.wypelnij(&szesc(11.0), k);
            p.obrysuj(&szesc(11.0), 6.5, k);
            let promien = |p: &mut Plotno, od: f32, do_: f32, g: f32, kolor: Farba| {
                for i in 0..6 {
                    let (s, c) = ((i as f32 + 0.5) * FRAC_PI_3).sin_cos();
                    p.linia(&[(x + c * od, y + s * od), (x + c * do_, y + s * do_)], g, kolor);
                }
            };
            match self.tarczki {
                Tarczki::Zwykle => {
                    p.obrysuj(&szesc(5.5), 5.0, jasniej(k, 0.28));
                    p.wypelnij(&szesc(5.5), jasniej(k, 0.28));
                }
                Tarczki::Plamy => {
                    p.plama(&[(x - 8.5, y - 1.0), (x - 2.0, y - 7.0), (x + 7.0, y - 5.0), (x + 8.0, y + 3.0), (x + 1.0, y + 7.5), (x - 6.0, y + 5.5)], self.znak);
                }
                Tarczki::Gwiazdy => {
                    promien(p, 0.0, 11.5, 2.8, self.znak.into());
                    p.elipsa(x, y, 4.2, 4.2, self.znak);
                }
                Tarczki::Linie => p.obrysuj(&szesc(6.0), 2.0, alfa(self.znak, 0.7)),
                Tarczki::Kropki => {
                    for i in 0..5 {
                        let (s, c) = (i as f32 * TAU / 5.0 + x).sin_cos();
                        p.elipsa(x + c * 7.6, y + s * 7.6, 1.8, 1.8, self.znak);
                    }
                    p.elipsa(x, y, 2.0, 2.0, self.znak);
                }
                Tarczki::Smugi => promien(p, 3.0, 11.5, 2.8, alfa(self.brzeg.1, 0.6)),
            }
        }
    }
    /// Cały pancerz widziany od tyłu; (0,0) = środek dolnej krawędzi.
    fn skorupa_z_tylu(&self, p: &mut Plotno) {
        let ksztalt = plama(&[(0., -70.), (27., -63.), (43., -36.), (42., -8.), (27., 10.), (0., 16.), (-27., 10.), (-42., -8.), (-43., -36.), (-27., -63.)]);
        p.wypelnij(&ksztalt, if self.tarczki == Tarczki::Linie { self.znak } else { ciemniej(self.skorupa, 0.42) });
        p.przytnij(&ksztalt, |p| {
            self.rysuj_tarczki(p, &[(0., -59.), (0., -28.), (0., 3.), (-27., -74.5), (-27., -43.5), (-27., -12.5), (-27., 18.5), (27., -74.5), (27., -43.5), (27., -12.5), (27., 18.5), (-54., -28.), (54., -28.), (-54., 3.), (54., 3.)]);
            p.elipsa(-17.0, -57.0, 14.0, 5.0, alfa(0xFFFFFF, 0.22));
        });
        p.obrysuj(&ksztalt, 11.0, self.brzeg.0);
        p.obrysuj(&ksztalt, 4.5, self.brzeg.1);
        if self.tarczki == Tarczki::Linie || self.tarczki == Tarczki::Gwiazdy {
            for i in 0..16 {
                let (s, c) = ((i as f32 + 0.5) * TAU / 16.0).sin_cos();
                p.linia(&[(c * 40.0, -27.0 + s * 40.0), (c * 46.0, -27.0 + s * 45.0)], 3.4, self.znak);
            }
        }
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
        let m = rytm(z.czas, 3.0, 13.0, z.radosc, 0.0) * lerp(5.0, 14.0, z.radosc) * (1.0 - z.sen * 0.9);
        let q = lerp_p(lerp_p((-19.0, 19.0), (-24.0, 14.0), z.siad), (0.0, 6.0), z.sen);
        let q = lerp_p(lerp_p(q, (-14.0, 6.0), z.slupek), (-12.0, 4.0), z.tyl);
        p.przesun(q.0, q.1);
        p.obroc(m - 14.0 * z.smutek, 0.0, 0.0);
        p.plama(&[(8., -9.), (-10., -8.), (-27., -5.), (-32., 0.), (-22., 5.), (8., 9.)], ciemniej(self.lapki, 0.06));
    }
    fn wzor_tulowia(&self, p: &mut Plotno, z: &Poza) {
        p.elipsa(lerp(132.0, 138.0, z.slupek), lerp(lerp(194.0, 210.0, z.sen), 178.0, z.slupek), lerp(48.0, 40.0, z.slupek), lerp(20.0, 40.0, z.slupek), self.brzuch);
    }
    fn na_tulowiu(&self, p: &mut Plotno, z: &Poza) {
        // W słupku skorupa siedzi na plecach jak plecak.
        let poza4 = |a: f32, b: f32, c: f32, d: f32| lerp(lerp(lerp(a, b, z.siad), c, z.sen), d, z.slupek);
        // Ujemny `trik` przychodzi z `calosc`: ciało maleje do otworu, a skorupa rośnie na jego miejscu.
        let h = -z.trik.min(0.0);
        p.skaluj(1.0 / (1.0 - h), 1.0 / (1.0 - h), OTWOR.0, OTWOR.1);
        let drga = (z.czas * 22.0).sin() * 3.5 * plynnie(0.9, 1.0, h);
        p.przesun(lerp(poza4(82., 84., 78., 91.), 110.0, h), lerp(poza4(172., 187., 197., 168.), 201.0, h));
        p.obroc(poza4(0., -20., 0., -68.) * (1.0 - h) + drga, 0.0, 0.0);
        let s = lerp(poza4(1.0, 1.0, 0.95, 0.86), 1.22, h);
        p.skaluj(s, s, 0.0, 0.0);
        self.rysuj_skorupe(p, h);
    }
    fn grzbiet(&self) -> f32 {
        25.0
    }
    fn wzor_glowy(&self, p: &mut Plotno, _z: &Poza) {
        let f = self.futro;
        if self.glowa == Glowa::Luski {
            // Jasne szwy między ciemnymi tarczkami: policzki w łuskach, czoło w dużych płytkach.
            for (x, y, rx, ry) in [(8., -31., 11., 9.), (-13., -30., 9., 8.), (29., -30., 9., 8.), (-3., -45., 9., 6.), (18., -45., 9., 6.), (8., -13., 7., 8.), (-32., -21., 9., 8.), (46., -19., 8., 8.), (-41., -5., 8., 7.), (-46., 9., 7., 6.), (-34., 8., 5., 5.), (55., -3., 7., 7.), (-49., 23., 6., 6.), (57., 12., 6., 6.)] {
                p.elipsa(x, y, rx + 1.8, ry + 1.8, alfa(self.broda, 0.9));
                p.elipsa(x, y, rx, ry, self.znak);
            }
        }
        p.elipsa(8.0, 38.0, 40.0, 25.0, self.broda);
        match self.glowa {
            Glowa::Plamki => {
                for (x, y, r) in [(-12., -36., 8.), (6., -41., 6.), (-28., -26., 5.), (22., -34., 4.5)] {
                    p.elipsa(x, y, r, r * 0.75, alfa(ciemniej(f, 0.35), 0.55));
                }
            }
            Glowa::Paski => {
                for q in [[(-3., -48.), (-1., -32.), (2., -20.)], [(8., -50.), (8., -32.), (8., -16.)], [(19., -48.), (17., -32.), (14., -20.)]] {
                    p.linia(&q, 3.0, self.znak);
                }
                for q in [[(-58., 16.), (-44., 15.), (-28., 24.)], [(-54., 28.), (-40., 27.), (-26., 34.)], [(70., 14.), (57., 14.), (44., 24.)]] {
                    p.linia(&q, 3.0, self.znak);
                }
                for q in [[(-29., 4.), (-42., 0.), (-60., -4.)], [(45., 4.), (54., 0.), (70., -4.)]] {
                    p.linia(&q, 10.0, 0xE8503F);
                }
            }
            Glowa::Czapeczka => {
                p.elipsa(6.0, -45.0, 29.0, 19.0, self.skorupa);
            }
            Glowa::Kropki => {
                for (x, y, r) in [(-10., -36., 2.8), (4., -40., 2.4), (18., -36., 2.8), (30., -28., 2.2), (-24., -28., 2.6), (-4., -26., 2.2), (11., -27., 2.4), (-36., -16., 2.8), (44., -16., 2.4), (-42., -3., 2.2), (-30., -14., 1.8), (-48., 8., 2.6), (4., -14., 1.8), (18., -16., 2.0), (52., 2., 2.2), (-46., 20., 2.0)] {
                    p.elipsa(x, y, r, r, self.znak);
                }
            }
            Glowa::Luski => {}
        }
    }
    fn pyszczek(&self, p: &mut Plotno, z: &Poza) {
        if let Some(kolor) = self.oko {
            teczowki(p, self.oczy(), z, kolor, (7.0, 8.5));
        }
        p.elipsa(4.5, 15.0, 1.7, 2.0, alfa(CIEMNY, 0.75));
        p.elipsa(11.5, 15.0, 1.7, 2.0, alfa(CIEMNY, 0.75));
        szeroki_usmiech(p, 8.0, 21.0, 14.0, z);
    }
    fn uklad_glowy(&self, z: &Poza) -> Uklad {
        Uklad { dx: 4.0 - 4.0 * z.sen, lot: -4.0 * z.smutek, ..Default::default() }
    }
    fn tyl_glowy(&self, p: &mut Plotno, _z: &Poza) {
        match self.glowa {
            Glowa::Plamki => {
                for (x, y, r) in [(-17., -34., 8.), (4., -38., 6.), (-33., -20., 5.), (23., -31., 7.), (-5., -20., 5.), (36., -14., 4.5), (12., -12., 4.)] {
                    p.elipsa(x, y, r, r * 0.75, alfa(ciemniej(self.futro, 0.35), 0.55));
                }
            }
            Glowa::Paski => {
                for (x, y) in [(-13.0, -20.0), (0.0, -14.0), (13.0, -20.0)] {
                    p.linia(&[(x * 0.8, -50.0), (x, y)], 3.0, self.znak);
                }
                for x in [-30.0, -10.0, 10.0, 30.0f32] {
                    p.linia(&[(x, 22.0), (x * 0.9, 50.0)], 3.0, self.znak);
                }
                for s in [-1.0, 1.0] {
                    p.linia(&[(s * 46.0, 2.0), (s * 60.0, -2.0)], 10.0, 0xE8503F);
                }
            }
            Glowa::Czapeczka => p.elipsa(0.0, -40.0, 34.0, 27.0, self.skorupa),
            Glowa::Kropki => {
                for i in 0..34 {
                    // Rozsiane po spirali, więc równo i bez rządków.
                    let (s, c) = (i as f32 * 2.4).sin_cos();
                    let r = 9.0 * (i as f32 + 0.6).sqrt();
                    let w = 1.9 + 0.8 * (i % 3) as f32 * 0.5;
                    p.elipsa(c * r, s * r * 0.9 - 4.0, w, w, self.znak);
                }
            }
            Glowa::Luski => {
                for (y, xs) in [(-37., &[-16., 0., 16.][..]), (-21., &[-32., -11., 11., 32.]), (-3., &[-43., -22., 0., 22., 43.]), (15., &[-34., -12., 12., 34.])] {
                    for &x in xs {
                        p.elipsa(x, y, 10.8, 9.8, alfa(self.broda, 0.9));
                        p.elipsa(x, y, 8.8, 7.8, self.znak);
                    }
                }
            }
        }
    }
    fn tyl_grzbiet(&self, p: &mut Plotno, z: &Poza) {
        for s in [-1.0, 1.0] {
            p.linia(&[(110.0 + s * 30.0, 138.0), (110.0 + s * 49.0, 157.0)], 17.0, z.stroj.rekaw().unwrap_or(ciemniej(self.lapki, 0.05)));
        }
        p.przesun(110.0, 188.0);
        self.skorupa_z_tylu(p);
    }
    /// W uderzeniu chowa głowę w skorupę i powoli ją wysuwa, a potem staje i kiwa się dostojnie jak wahadło zegara.
    fn ruch_tanca(&self, b: f32, z: &mut Poza) -> Option<Uklad> {
        let (bum, wolno, t) = (bum(b), na_boki(b * 0.5), b.rem_euclid(8.0));
        let stoi = plynnie(3.3, 4.0, t) * (1.0 - plynnie(7.3, 8.0, t));
        let chowa = bum * (1.0 - stoi);
        z.slupek = stoi;
        // Łapki szeroko, dla równowagi.
        z.lapki = (0.4, 0.4);
        (z.radosc, z.mrug, z.pysk) = (stoi, chowa, 0.25 * stoi);
        z.glowa = (-9.0 * chowa, 13.0 * chowa - 4.0 * (1.0 - stoi) + 6.0 * bum * stoi, 14.0 * wolno * stoi);
        z.merda = 14.0 * na_boki(b);
        Some(Uklad { dx: 15.0 * wolno * stoi, obrot: 12.0 * wolno * stoi, sx: 1.0 + 0.05 * bum * stoi, sy: 1.0 - lerp(0.05, 0.08, stoi) * bum, ..Default::default() })
    }
    fn sztuczka(&self) -> (&'static str, f32) {
        ("A kuku ze skorupy", 3.0)
    }
    fn odruch(&self) -> (&'static str, f32) {
        ("Chowa się ze strachu", 3.4)
    }
    fn ruch_odruchu(&self, k: f32, z: &mut Poza) -> Uklad {
        // Podskakuje z „o!”, a skorupa opada z plaśnięciem.
        z.pysk = gorka(0.0, 0.16, k);
        let u = gorka(0.17, 0.27, k);
        Uklad { lot: 10.0 * gorka(0.0, 0.12, k), sx: 1.0 + 0.05 * u, sy: 1.0 - 0.09 * u, ..Default::default() }
    }
    fn calosc(&self, p: &mut Plotno, z: &Poza) -> bool {
        // Ze strachu znika szybko, a wychodzi bardzo powoli.
        let strach = plynnie(0.09, 0.18, z.odruch) - plynnie(0.76, 0.97, z.odruch);
        let h = schowany(z.trik).max(strach).min(0.995);
        if z.trik.max(z.odruch) <= 0.0 || h < 0.001 {
            return false;
        }
        p.grupa(|p| {
            p.skaluj(1.0 - h, 1.0 - h, OTWOR.0, OTWOR.1);
            let z = Poza { trik: -h, odruch: 0.0, ruch: 0.0, ..*z };
            // Prawie schowany żółw byłby tylko kropką w wejściu.
            if h > 0.95 {
                self.na_tulowiu(p, &z);
            } else {
                rysuj(p, self, &z);
            }
        });
        // Z ciemności widać same oczy: zerkają na boki i mrugają.
        let widac = plynnie(0.28, 0.33, z.odruch) - plynnie(0.7, 0.76, z.odruch);
        if widac > 0.01 {
            let bok = gorka(0.38, 0.54, z.odruch) - gorka(0.52, 0.68, z.odruch);
            let otwarte = widac * (1.0 - gorka(0.34, 0.38, z.odruch) - gorka(0.56, 0.6, z.odruch) - gorka(0.61, 0.65, z.odruch)).max(0.08);
            for x in [-11.0, 11.0] {
                let (x, y) = (OTWOR.0 + x - 3.0 * bok, OTWOR.1);
                if otwarte < 0.25 {
                    p.linia(&[(x - 6.0, y), (x, y + 2.5), (x + 6.0, y)], 2.8, 0xFFFDF4);
                    continue;
                }
                p.elipsa(x, y, 8.0, 10.0 * otwarte, 0xFFFDF4);
                p.elipsa(x - 2.6 * bok, y, 5.2, 7.2 * otwarte, CIEMNY);
                p.elipsa(x - 2.6 * bok - 1.6, y - 2.6 * otwarte, 2.0, 2.3 * otwarte, 0xFFFFFF);
            }
        }
        // Wychyla się z otworu, zerka w lewo i w prawo, na koniec się śmieje.
        let w = plynnie(0.32, 0.42, z.trik) - plynnie(0.68, 0.76, z.trik);
        if w > 0.05 {
            let bok = 1.0 - 2.0 * plynnie(0.48, 0.55, z.trik);
            p.przesun(OTWOR.0 - 9.0 * bok * w, OTWOR.1 - 3.0 * w);
            p.skaluj(0.62 * w, 0.62 * w, 0.0, 0.0);
            p.przesun(-138.0, -105.0);
            let radosc = if z.trik > 0.58 { 1.0 } else { z.radosc };
            glowa_na_miejscu(p, self, &Poza { trik: 0.0, patrz: (-bok, 0.0), siad: 0.0, sen: 0.0, radosc, ruch: 0.0, stroj: Stroj { kurtka: false, ..z.stroj }, ..*z });
        }
        true
    }

    fn domek(&self) -> &'static str {
        "wysepka"
    }
    fn w_domku(&self) -> P {
        (2.0, -6.0)
    }
    fn domek_tyl(&self, p: &mut Plotno, czas: f32) {
        p.elipsa(112.0, 209.0, 100.0, 20.0, pion(190.0, 0x8FDDE6, 229.0, 0x55B7D3));
        // Palma: pień z pierścieniami, za nim i przed nim liście kołyszące się na wietrze.
        let w = (czas * 1.3).sin();
        let korona = (74.0 + w * 1.5, 74.0);
        let pien = [(48., 206.), (47., 170.), (54., 126.), korona];
        let lisc = |p: &mut Plotno, kat: f32, d: f32, k: u32| p.grupa(|p| {
            p.przesun(korona.0, korona.1);
            p.obroc(kat + w * 3.0 * (kat * 0.05).cos(), 0.0, 0.0);
            p.plama(&[(-3., 3.), (d * 0.3, -11.), (d * 0.7, -8.), (d, 12.), (d * 0.72, 7.), (d * 0.35, 6.)], k);
            p.linia(&[(3., 0.), (d * 0.4, -4.), (d * 0.8, 2.)], 2.0, alfa(jasniej(k, 0.6), 0.55));
        });
        for (kat, d) in [(-150., 52.), (-28., 62.)] {
            lisc(p, kat, d, 0x4E9E5C);
        }
        p.linia(&pien, 15.0, 0xB9804F);
        p.linia(&[(45., 206.), (44., 170.), (51., 126.), (korona.0 - 3.0, korona.1)], 5.0, 0xD09A66);
        for (x, y) in [(47., 188.), (47.5, 168.), (50., 148.), (54.5, 128.), (61., 108.), (68., 90.)] {
            p.linia(&[(x - 7.0, y), (x, y + 2.5), (x + 7.0, y - 1.0)], 2.4, alfa(ciemniej(0xB9804F, 0.6), 0.5));
        }
        for (kat, d) in [(178., 50.), (142., 46.), (-88., 44.), (4., 66.), (40., 56.)] {
            lisc(p, kat, d, 0x6BBF6A);
        }
        for (dx, dy) in [(-7., 9.), (5., 11.)] {
            p.elipsa(korona.0 + dx, korona.1 + dy, 7.5, 7.5, promien((korona.0 + dx - 2.0, korona.1 + dy - 3.0), 10.0, 0xB97A4E, 0x80503A));
        }
        // Kamień i piasek.
        p.plama(&[(150., 208.), (152., 182.), (166., 166.), (184., 170.), (196., 190.), (196., 210.)], pion(166.0, 0xC9C6CC, 210.0, 0x9A93A3));
        p.plama(&[(160., 178.), (168., 170.), (180., 173.), (170., 178.)], alfa(0xFFFFFF, 0.4));
        p.plama(&[(26., 210.), (50., 198.), (110., 192.), (176., 197.), (200., 210.), (112., 218.)], 0xF7DFA6);
    }
    fn domek_przod(&self, p: &mut Plotno, czas: f32) {
        let brzeg = plama(&[(24., 210.), (60., 208.), (110., 206.), (164., 208.), (202., 210.), (184., 220.), (112., 226.), (42., 220.)]);
        p.wypelnij(&brzeg, pion(205.0, 0xF9E4B2, 226.0, 0xE9C27F));
        let f = (czas * 1.6).sin() * 1.5;
        p.linia(&[(18., 212. + f), (42., 222.), (76., 226. + f), (112., 227.), (150., 226. + f), (184., 221.), (206., 212. + f)], 4.5, alfa(0xFFFFFF, 0.9));
        // Rozgwiazda i muszelka.
        let gwiazda = wielokat(&std::array::from_fn::<P, 10, _>(|i| {
            let (s, c) = (i as f32 * std::f32::consts::PI / 5.0 - 1.4).sin_cos();
            let r = if i % 2 == 0 { 7.5 } else { 3.5 };
            (60.0 + c * r, 215.0 + s * r * 0.8)
        }));
        p.wypelnij(&gwiazda, 0xFF8A6B);
        p.obrysuj(&gwiazda, 3.0, 0xFF8A6B);
        p.elipsa(166.0, 215.0, 6.0, 4.5, 0xFFC3CF);
        p.linia(&[(166., 218.), (164., 212.)], 1.4, 0xE88FA4);
        p.linia(&[(166., 218.), (168.5, 212.)], 1.4, 0xE88FA4);
    }
}

/// Odmiany do wyboru w oknie; pierwsza jest domyślna.
pub const ODMIANY: &[super::Odmiana] = &[
    ("Klasyczny", &KLASYCZNY),
    ("Błotny", &Zwierzak {
        futro: 0x66734F,
        lapki: 0x5C6847,
        broda: 0xCDC687,
        brzuch: 0xEBD88A,
        skorupa: 0x55614A,
        znak: 0xF3DC62,
        brzeg: (0x3F4A3B, 0x5E6B4E),
        tarczki: Tarczki::Kropki,
        glowa: Glowa::Kropki,
        oko: Some(0xE9B63C),
    }),
    ("Stepowy", &Zwierzak {
        futro: 0xD3BC7E,
        lapki: 0xC4AA6C,
        broda: 0xEFE1B4,
        brzuch: 0xE9D9A4,
        skorupa: 0xD2B966,
        znak: 0x6B4E38,
        brzeg: (0xBFA052, 0xE6D08A),
        tarczki: Tarczki::Plamy,
        glowa: Glowa::Plamki,
        oko: None,
    }),
    ("Czerwonolicy", &Zwierzak {
        futro: 0x5FA357,
        lapki: 0x56964F,
        broda: 0xC9DE8E,
        brzuch: 0xF6DE74,
        skorupa: 0x5C8048,
        znak: 0xF2E070,
        brzeg: (0x4A6B3E, 0x6E9455),
        tarczki: Tarczki::Linie,
        glowa: Glowa::Paski,
        oko: None,
    }),
    ("Promienisty", &Zwierzak {
        futro: 0xEFCD6B,
        lapki: 0xE5BE5C,
        broda: 0xFBEBB4,
        brzuch: 0xF7E3A0,
        skorupa: 0x54403C,
        znak: 0xF8D562,
        brzeg: (0x463431, 0x64504A),
        tarczki: Tarczki::Gwiazdy,
        glowa: Glowa::Czapeczka,
        oko: None,
    }),
    ("Zielony morski", &Zwierzak {
        futro: 0xA5C8A4,
        lapki: 0x74A58D,
        broda: 0xF4EFD4,
        brzuch: 0xFBF3D2,
        skorupa: 0xA27F47,
        znak: 0x5E927C,
        brzeg: (0xBE9C5C, 0xF0D594),
        tarczki: Tarczki::Smugi,
        glowa: Glowa::Luski,
        oko: None,
    }),
];

use super::{lis::listek, panda::gladko};
use crate::{
    plotno::*,
    szkielet::*,
    tyl::{self, Je},
    ubranka,
};
use std::f32::consts::TAU;

const PAZUR: u32 = 0xEBD6A8;

pub struct Zwierzak {
    futro: u32,
    /// Końce kosmyków i włosy na głowie.
    kosmyki: u32,
    lapki: u32,
    buzia: u32,
    /// Smugi przy oczach.
    smugi: Option<u32>,
    pysk: u32,
    nos: u32,
    /// Pazury przednich łapek; tylne mają zawsze trzy.
    pazury: usize,
    dlugie: f32,
    /// Glony i listki w futrze.
    glony: bool,
}
const TROJ: Zwierzak = Zwierzak { futro: 0xB39A80, kosmyki: 0x967C64, lapki: 0xA38970, buzia: 0xFBEDD3, smugi: Some(0x77533F), pysk: 0xFFF7E8, nos: 0x4A3338, pazury: 3, dlugie: 1.0, glony: false };
const DWU: Zwierzak = Zwierzak { futro: 0xD9B27C, kosmyki: 0xBE9159, lapki: 0xC79C66, buzia: 0xF6DDB4, smugi: None, pysk: 0xEBC0A2, nos: 0x9A5F58, pazury: 2, dlugie: 1.35, glony: false };
const ZIELONY: Zwierzak = Zwierzak { futro: 0xA3AA72, kosmyki: 0x7D9152, lapki: 0x929A68, buzia: 0xF7EFCB, smugi: Some(0x6B5A3C), pysk: 0xFDF8E2, glony: true, ..TROJ };

impl Zwierzak {
    /// Rzędy kudłów widziane od tyłu, od najniższego; (wysokość, połowa szerokości).
    fn sierc(&self, p: &mut Plotno, (x0, y0): P, rzedy: &[P]) {
        for (nr, &(y, w)) in rzedy.iter().enumerate() {
            for i in 0..5 {
                let x = (i as f32 - 2.0 + 0.5 * (nr % 2) as f32) * w / 2.0;
                kosmyk(p, (x0 + x, y0 + y), 180.0 - x * 0.5, 23.0 + 3.0 * self.dlugie, ciemniej(self.futro, 0.04 + 0.07 * ((i + nr) % 2) as f32));
            }
        }
    }
    /// Trzy (albo dwa) długie pazury; (0,0) = łapka, pazury idą w górę i zakrzywiają się w prawo.
    fn pazury(p: &mut Plotno, ile: usize, start: f32, s: f32) {
        for i in 0..ile {
            let x = (i as f32 - (ile - 1) as f32 / 2.0) * 5.2;
            let l = [(x, -start), (x * 1.15 + 0.5, -start - 7.0 * s), (x * 1.2 + 4.0, -start - 13.0 * s)];
            p.linia(&l, 5.0, ciemniej(PAZUR, 0.3));
            p.linia(&l, 3.2, PAZUR);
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
        // Ogonek leniwca to krótki kikut schowany w futrze; od tyłu wcale go nie widać.
        if z.tyl > 0.5 {
            return;
        }
        for (y, kat) in [(-3.0, -84.0), (6.0, -108.0)] {
            kosmyk(p, (6.0, y), kat, 24.0, ciemniej(self.futro, 0.12));
        }
    }
    fn wzor_tulowia(&self, p: &mut Plotno, z: &Poza) {
        let miejsce = |stoi: P, siedzi: P, spi: P, slupek: P| lerp_p(lerp_p(lerp_p(stoi, siedzi, z.siad), spi, z.sen), slupek, z.slupek);
        let (x, y) = miejsce((138., 190.), (138., 188.), (122., 213.), (122., 178.));
        p.elipsa(x, y, 27.0, lerp(30.0, 18.0, z.sen), jasniej(self.futro, 0.4));
        if self.glony {
            let g = miejsce((85., 156.), (86., 170.), (80., 173.), (90., 168.));
            for (dx, dy, rx, ry) in [(-8., 6., 13., 9.), (12., -6., 12., 7.), (4., 18., 10., 7.)] {
                p.elipsa(g.0 + dx, g.1 + dy, rx, ry, alfa(0x6FA04A, 0.75));
            }
        }
    }
    fn na_tulowiu(&self, p: &mut Plotno, z: &Poza) {
        let punkty = |stoi: &[P; 4], siedzi: &[P; 4], spi: &[P; 4], slupek: &[P; 4]| miedzy(&miedzy(&miedzy(stoi, siedzi, z.siad), spi, z.sen), slupek, z.slupek);
        if !z.stroj.spodenki {
            // Kudły na zadzie i grzbiecie.
            let k = punkty(&[(68., 184.), (65., 171.), (69., 156.), (82., 145.)], &[(74., 200.), (70., 186.), (74., 168.), (86., 152.)], &[(47., 198.), (47., 184.), (58., 170.), (76., 162.)], &[(84., 196.), (81., 180.), (82., 160.), (88., 142.)]);
            // Pod swetrem, płaszczem i pszczółką kudły się chowają.
            let ile = match z.stroj.ma(ubranka::TULOW) { Some((1 | 2, _)) => 2, Some((3, _)) => 0, _ => 4 };
            for (i, q) in k.into_iter().take(ile).enumerate() {
                let i = i as f32;
                kosmyk(p, (q.0 + 7.0, q.1 - 4.0), -150.0 + 12.0 * i + (z.czas * 1.4 + i).sin() * 3.0, 19.0 * self.dlugie, ciemniej(self.futro, 0.12 - 0.03 * i));
            }
        }
        if !z.stroj.kurtka {
            // Ręka zaczyna się wysoko na barku, dlatego wygląda na długą.
            let [a, b, ..] = punkty(&[(104., 158.), (123., 180.), (0., 0.), (0., 0.)], &[(106., 156.), (121., 174.), (0., 0.), (0., 0.)], &[(108., 180.), (122., 196.), (0., 0.), (0., 0.)], &[(100., 150.), (100., 150.), (0., 0.), (0., 0.)]);
            p.linia(&[(a.0 - 1.0, a.1 - 1.0), b], 25.0, alfa(ciemniej(self.futro, 0.75), 0.25));
            p.linia(&[a, b], 22.0, self.lapki);
        }
    }
    fn uszy_tyl(&self, p: &mut Plotno, z: &Poza) {
        // Zamiast uszu kudły zwisające z policzków i czubek na głowie.
        let w = |i: usize| (z.czas * 1.5 + i as f32 * 0.9).sin() * 3.0 + (z.krok * TAU * 2.0).cos() * 3.0 * z.ruch;
        let opada = 10.0 * z.smutek - 14.0 * z.zlosc;
        for s in [1.0, -1.0] {
            for (i, (x, y, kat)) in [(43., 2., -128.), (43., 15., -140.), (38., 27., -152.), (28., 35., -166.)].into_iter().enumerate() {
                kosmyk(p, (-s * x, y), s * (kat - opada) + w(i), 23.0 * self.dlugie, ciemniej(self.futro, 0.06 + 0.06 * (i % 2) as f32));
            }
        }
        for (i, (x, kat)) in [(-4., -34.), (4., -4.), (12., 28.)].into_iter().enumerate() {
            kosmyk(p, (x, -38.0), kat + w(i), 21.0, self.kosmyki);
        }
    }
    fn wzor_glowy(&self, p: &mut Plotno, _z: &Poza) {
        // Jasna buzia w kształcie serca, w poprzek oczu ciemne smugi.
        p.plama(&[(8., -13.), (-8., -21.), (-28., -17.), (-41., 2.), (-38., 24.), (-20., 38.), (8., 42.), (36., 38.), (54., 24.), (57., 2.), (44., -17.), (24., -21.)], self.buzia);
        for (x, y) in self.oczy() {
            p.grupa(|p| {
                p.przesun(x, y);
                p.skaluj(if x < 8.0 { 1.0 } else { -1.0 }, 1.0, 0.0, 0.0);
                match self.smugi {
                    Some(k) => p.plama(&[(12., -11.), (15., -3.), (8., 13.), (-9., 17.), (-23., 19.), (-28., 12.), (-18., -4.), (-3., -15.)], k),
                    None => p.elipsa(-1.0, 1.0, 15.5, 17.5, alfa(self.kosmyki, 0.55)),
                }
            });
        }
        // Grzywka z przedziałkiem.
        for (x, kat, dl) in [(-16., -112., 34.), (32., 112., 34.), (-3., -124., 32.), (19., 124., 32.), (5., -146., 21.), (11., 146., 21.)] {
            kosmyk(p, (x, -37.0), kat, dl, self.kosmyki);
        }
        if self.glony {
            for (x, y, rx) in [(-26., -36., 13.), (34., -33., 14.), (4., -44., 12.)] {
                p.elipsa(x, y, rx, 7.0, alfa(0x6FA04A, 0.75));
            }
        }
    }
    fn uszy_przod(&self, p: &mut Plotno, z: &Poza) {
        if self.glony && !z.stroj.czapka {
            // Listek i kwiatek zaplątane w futro.
            listek(p, (-24.0, -34.0), -40.0, 17.0, 0x5FA35A);
            listek(p, (-24.0, -34.0), 12.0, 15.0, 0x79B85F);
            for i in 0..5 {
                let (s, c) = (i as f32 / 5.0 * TAU).sin_cos();
                p.elipsa(-24.0 + c * 4.6, -33.0 + s * 4.6, 3.6, 3.6, 0xFFB3C1);
            }
            p.elipsa(-24.0, -33.0, 3.0, 3.0, 0xFFDB7E);
        }
    }
    fn kolor_powieki(&self) -> Option<u32> {
        Some(self.smugi.unwrap_or(self.kosmyki))
    }
    fn pyszczek(&self, p: &mut Plotno, z: &Poza) {
        super::panda::jasne_powieki(p, self.oczy(), z);
        if z.radosc <= 0.5 && z.sen <= 0.5 && z.mrug <= 0.7 {
            // Zaspany: ciężkie powieki do połowy oka, w smutku i złości trochę wyżej.
            let gora = 3.5 * z.smutek.max(z.zlosc).max(z.pysk.min(1.0));
            for (x, y) in self.oczy() {
                p.grupa(|p| {
                    p.skaluj(1.0, 1.0 - z.mrug * 0.8, x, y + 4.0);
                    p.przytnij(&elipsa(x, y, 11.8, 14.3).unwrap(), |p| {
                        // Zewnętrzny kącik opada, więc spojrzenie jest łagodne.
                        let (d, k) = (y - 5.0 - gora, if x < 8.0 { 3.5 } else { -3.5 });
                        let brzeg = [(x - 14., d + k), (x, d - 0.5), (x + 14., d - k)];
                        // Oko ze szkieletu ma błysk tam, gdzie teraz jest powieka, więc maluje się je od nowa.
                        p.elipsa(x, y, 11.0, 13.5, pion(y - 8.0, CIEMNY, y + 15.0, 0x9A5E55));
                        p.elipsa(x - 2.6 + z.patrz.0, y + 1.0 - gora + z.patrz.1, 4.4, 4.4, 0xFFFFFF);
                        p.elipsa(x + 4.4, y + 7.0, 2.4, 2.4, alfa(0xFFFFFF, 0.9));
                        p.wypelnij(&wielokat(&[(x - 14., y - 18.), (x + 14., y - 18.), brzeg[2], brzeg[1], brzeg[0]]), miks(self.smugi.unwrap_or(self.kosmyki), self.buzia, 0.38));
                        p.linia(&brzeg, 3.0, CIEMNY);
                    });
                });
            }
        }
        p.elipsa(8.0, 23.0, 20.0, 13.5, self.pysk);
        let (x, y) = (8.0, 21.0);
        if z.okragle || z.smutek.max(z.zlosc) > 0.5 && z.pysk < 0.2 {
            usmiech(p, x, y, z);
        } else {
            // Szeroki, błogi uśmiech.
            let o = z.pysk.max(z.radosc * 0.75);
            if o > 0.05 {
                let h = 6.0 + 9.0 * o;
                let buzia = plama(&[(x - 11., y + 5.), (x, y + 7.), (x + 11., y + 5.), (x + 7., y + h), (x, y + h + 2.5), (x - 7., y + h)]);
                p.wypelnij(&buzia, 0x8C3044);
                p.przytnij(&buzia, |p| p.elipsa(x, y + h + 2.0, 7.5, 5.0, 0xFF8E97));
            }
            p.linia(&[(x - 16., y + 0.5), (x - 9., y + 6.), (x, y + 7.5), (x + 9., y + 6.), (x + 16., y + 0.5)], 2.8, CIEMNY);
        }
        p.plama(&[(-1.5, 14.), (8., 11.), (17.5, 14.), (14., 21.), (8., 23.), (2., 21.)], self.nos);
        p.elipsa(5.0, 14.6, 3.0, 1.6, alfa(0xFFFFFF, 0.6));
    }

    fn efekty(&self, p: &mut Plotno, z: &Poza) {
        // Stopy tak, jak stawia je szkielet: bliższa tylna, dalsza i bliższa przednia; dalsza tylna jest zasłonięta.
        let stopy = [
            ((77., 204.), (97., 205.), (72., 206.), (96., 206.), TYL_B, 0.0, 95.0, z.stroj.buty),
            ((148., 203.), (149., 204.), (166., 205.), lerp_p((146., 168.), (190., 100.), z.lapki.1), PRZOD_D, z.lapki.1, 47.0, z.stroj.rekawiczki),
            ((123., 204.), (127., 205.), (144., 206.), lerp_p((116., 170.), (47., 100.), z.lapki.0), PRZOD_B, z.lapki.0, -47.0, z.stroj.rekawiczki),
        ];
        for (i, (stoi, siedzi, spi, slupek, nr, uniesiona, kat, zakryta)) in stopy.into_iter().enumerate() {
            // Przednie pazury chowają się we śnie pod głową i gdy łapki zakrywają oczy.
            let s = if i > 0 { (1.0 - z.sen * (1.0 - z.slupek)) * (1.0 - z.zakrywa) } else { 1.0 };
            // Pazury tylnej stopy nie leżą na rękawiczce, więc maluje się ją jeszcze raz.
            let na_wierzch = i == 2 && zakryta && z.slupek < 0.3 && s > 0.7;
            if (zakryta || s < 0.05) && !na_wierzch {
                continue;
            }
            let q = lerp_p(lerp_p(lerp_p(stoi, siedzi, z.siad), spi, z.sen), slupek, z.slupek);
            let (dx, dy) = wymach(z, nr);
            let w_gore = uniesiona * z.slupek;
            p.grupa(|p| {
                p.przesun(q.0 + dx, q.1 + dy);
                if na_wierzch {
                    return rekawiczka(p, (0.0, 0.0), false);
                }
                p.obroc(lerp(95.0, kat, w_gore), 0.0, 0.0);
                Zwierzak::pazury(p, if i == 0 { 3 } else { self.pazury }, lerp(13.0, 8.0, w_gore), s);
            });
        }
    }

    fn odruch(&self) -> (&'static str, f32) {
        ("Macha w zwolnionym tempie", 3.5)
    }
    fn ruch_odruchu(&self, k: f32, z: &mut Poza) -> Uklad {
        // Wszystko u niego trwa: powoli wstaje, jeszcze wolniej unosi łapkę i macha trzy razy.
        let stoi = gladko(k, 0.02, 0.2) - gladko(k, 0.86, 0.99);
        let reka = gladko(k, 0.16, 0.42) - gladko(k, 0.78, 0.92);
        let macha = (((k - 0.4) / 0.38).clamp(0.0, 1.0) * 3.0 * TAU).sin();
        z.slupek = stoi;
        z.lapki = (0.0, reka * (0.9 + 0.16 * macha));
        z.patrz = (0.7 * stoi, -0.2 * stoi);
        z.pysk = 0.4 * (gladko(k, 0.42, 0.5) - gladko(k, 0.74, 0.8));
        Uklad { obrot: -3.0 * reka + 2.0 * macha * reka, ..Default::default() }
    }

    fn sztuczka(&self) -> (&'static str, f32) {
        ("Zwisa z gałęzi", 4.8)
    }
    fn calosc(&self, p: &mut Plotno, z: &Poza) -> bool {
        let t = z.trik;
        if t <= 0.0 {
            return false;
        }
        // Gałąź unosi go w górę, on powoli przechyla się, zawisa do góry nogami, przysypia i wraca.
        let zwykle = 1.0 - gladko(t, 0.0, 0.06) + gladko(t, 0.94, 1.0);
        let gora = gladko(t, 0.03, 0.16) - gladko(t, 0.88, 0.99);
        let wisi = gladko(t, 0.2, 0.36) - gladko(t, 0.74, 0.88);
        let bujanie = ((t - 0.34).max(0.0) * 42.0).sin() * (26.0 * (-(t - 0.34).max(0.0) * 14.0).exp() + 3.0) * gladko(t, 0.34, 0.36) * (1.0 - gladko(t, 0.7, 0.75));
        let kat = 180.0 * wisi + bujanie - 7.0 * (gladko(t, 0.15, 0.19) - gladko(t, 0.2, 0.25));
        let spi = gladko(t, 0.44, 0.5) - gladko(t, 0.7, 0.74);
        let s = lerp(1.0, 0.56, gora);
        // Oś gałęzi, wokół której się obraca; na starcie i na końcu łapki stoją dokładnie na ziemi.
        let (osx, y) = (lerp(OS, 104.0, gora), lerp(216.0, 118.0, gora));
        let dl = gladko(t, 0.0, 0.08) - gladko(t, 0.92, 1.0);
        let galaz = |p: &mut Plotno| {
            if dl < 0.02 {
                return;
            }
            p.grupa(|p| {
                p.przesun(osx, y);
                p.skaluj(dl, dl, 0.0, 0.0);
                for (x, dy, k, d) in [(-70., 4., -150., 24.), (-58., -3., -20., 22.), (-78., 0., -84., 17.), (92., -3., 30., 24.), (76., 5., 156., 22.), (104., 0., 86., 20.)] {
                    listek(p, (x, dy), k + (z.czas * 1.6 + x).sin() * 4.0, d, if d > 22.0 { 0x79B85F } else { 0x5FA35A });
                }
                p.linia(&[(-79., 1.), (-40., -1.), (10., 1.), (60., -1.), (106., 0.)], 11.0, 0x8A5F47);
                p.linia(&[(-75., -2.), (-40., -4.), (10., -2.), (60., -4.), (100., -3.)], 2.6, alfa(0xD9B08C, 0.7));
            });
        };
        galaz(p);
        p.grupa(|p| {
            p.przesun(osx - OS, y - ZIEMIA);
            p.obroc(kat, OS, ZIEMIA);
            p.przesun(0.0, -lerp(6.0, 4.0, gora));
            p.skaluj(s, s, OS, ZIEMIA);
            rysuj(
                p,
                self,
                &Poza {
                    trik: 0.0,
                    ruch: 0.0,
                    siad: z.siad * zwykle,
                    sen: z.sen * zwykle,
                    smutek: z.smutek * zwykle,
                    zlosc: z.zlosc * zwykle,
                    radosc: (z.radosc * zwykle).max(gladko(t, 0.3, 0.33) - gladko(t, 0.42, 0.45)),
                    mrug: z.mrug.max(spi),
                    patrz: lerp_p(z.patrz, (0.0, 0.6), gora),
                    ..*z
                },
            );
        });
        // Ciche „z” ulatuje obok głowy.
        for i in 0..3 {
            let f = (t * 5.0 + i as f32 / 3.0).fract();
            let r = 6.5 * (0.5 + 0.7 * f) * (f * 6.0).min(1.0) * ((1.0 - f) * 4.0).min(1.0) * spi;
            if r > 1.0 {
                let (x, y) = (156.0 + f * 34.0 + (f * 7.0).sin() * 4.0, 206.0 - f * 62.0);
                for l in [[(x - r, y - r), (x + r, y - r)], [(x + r, y - r), (x - r, y + r)], [(x - r, y + r), (x + r, y + r)]] {
                    p.linia(&l, 3.8, 0x7C8FD0);
                }
            }
        }
        true
    }

    fn je_popcorn(&self) -> Je {
        Je::Lapka
    }
    fn tyl_za_cialem(&self, p: &mut Plotno, z: &Poza) {
        // Kudły wystające zza boków, poza ubraniem.
        for (i, (x, y, kat)) in [(26., 146., 118.), (34., 162., 126.), (38., 178., 132.), (36., 192., 138.)].into_iter().enumerate() {
            if if i < 2 { !z.stroj.kurtka } else { !z.stroj.spodenki } {
                for s in [-1.0, 1.0] {
                    kosmyk(p, (110.0 + s * x, y), s * kat + (z.czas * 1.4 + i as f32).sin() * 3.0, 20.0 * self.dlugie, ciemniej(self.futro, 0.12));
                }
            }
        }
        // Pazury łapki, która sięga po popcorn; samą łapkę rysuje `tyl.rs`.
        if tyl::wyciagnieta(z) && !z.stroj.rekawiczki {
            let (x, y) = tyl::dlon(z);
            p.grupa(|p| {
                p.przesun(x, y);
                p.obroc(lerp(125.0, -30.0, z.siega.1), 0.0, 0.0);
                Zwierzak::pazury(p, self.pazury, 7.0, 0.9);
            });
        }
    }
    fn tyl_tulowia(&self, p: &mut Plotno, _z: &Poza) {
        self.sierc(p, (110.0, 0.0), &[(194., 40.), (177., 38.), (160., 34.), (143., 28.), (126., 20.)]);
        if self.glony {
            for (x, y, rx) in [(92., 150., 15.), (126., 164., 14.), (100., 184., 13.)] {
                p.elipsa(x, y, rx, 8.0, alfa(0x6FA04A, 0.75));
            }
        }
    }
    fn tyl_glowy(&self, p: &mut Plotno, _z: &Poza) {
        self.sierc(p, (0.0, 0.0), &[(24., 42.), (6., 46.), (-12., 44.)]);
        // Na czubku ciemniejsza czupryna, taka jak grzywka z przodu.
        for (x, y, kat) in [(-30., -26., -140.), (30., -26., 140.), (-15., -28., -160.), (15., -28., 160.), (0., -30., 180.)] {
            kosmyk(p, (x, y), kat, 34.0, self.kosmyki);
        }
        p.elipsa(0.0, -40.0, 42.0, 16.0, self.kosmyki);
        if self.glony {
            for (x, y, rx) in [(-22., -30., 14.), (28., -20., 14.), (4., 8., 13.)] {
                p.elipsa(x, y, rx, 7.0, alfa(0x6FA04A, 0.75));
            }
        }
    }
    fn tyl_na_wierzchu(&self, p: &mut Plotno, z: &Poza) {
        if !z.stroj.buty {
            for (x, s) in [(70.0, -1.0), (150.0, 1.0)] {
                p.grupa(|p| {
                    p.przesun(x, 205.0);
                    p.obroc(s * 95.0, 0.0, 0.0);
                    p.skaluj(s, 1.0, 0.0, 0.0);
                    Zwierzak::pazury(p, 3, 11.0, 0.7);
                });
            }
        }
    }
    /// Wszystko w połowie tempa: kiwa się i przysypia, a potem powoli wstaje i przechyla się jak drzewo na wietrze, z głową w tyle za resztą.
    fn ruch_tanca(&self, b: f32, z: &mut Poza) -> Option<Uklad> {
        let (bum, bok, t) = (bum(b * 0.5), na_boki(b * 0.5), b.rem_euclid(8.0));
        let stoi = gladko(t, 3.2, 4.4) - gladko(t, 7.0, 8.0);
        let drzemie = gladko(t, 1.2, 2.4) - gladko(t, 2.9, 3.3);
        // Przechył w prawo w piątym uderzeniu, w lewo w siódmym; głowa spóźnia się o pół uderzenia.
        let wahanie = |b: f32| 24.0 * (b * TAU / 4.0).sin();
        let kat = wahanie(b) * stoi;
        z.siad = 1.0 - stoi;
        z.slupek = stoi;
        z.mrug = drzemie;
        z.radosc = stoi;
        z.pysk = 0.25 * stoi;
        z.glowa = (8.0 * bok * (1.0 - stoi), 3.0 * bum + 12.0 * drzemie, lerp(11.0 * bok, wahanie(b - 0.5) - wahanie(b), stoi));
        z.merda = 6.0 * bok;
        // Silnik obraca wokół środka tułowia, a leniwiec ma się chwiać na stopach: jedna się odrywa, druga nie wchodzi w ziemię.
        let s = kat.to_radians().sin();
        Some(Uklad { dx: 6.0 * bok * (1.0 - stoi) + 60.0 * s, lot: 25.0 * s * s, obrot: kat + 4.0 * bok * (1.0 - stoi), sy: 1.0 - 0.03 * bum, ..Default::default() })
    }

    fn domek(&self) -> &'static str {
        "hamak w liściach"
    }
    fn w_domku(&self) -> P {
        (-12.0, -40.0)
    }
    fn domek_tyl(&self, p: &mut Plotno, czas: f32) {
        let tlo = plama(&[(20., 60.), (60., 30.), (110., 22.), (160., 30.), (200., 60.), (206., 130.), (196., 200.), (110., 212.), (24., 200.), (14., 130.)]);
        p.wypelnij(&tlo, pion(24.0, 0x5FA583, 210.0, 0x36705C));
        p.przytnij(&tlo, |p| {
            for (i, (x, y, k, d)) in [(40., 130., -24., 66.), (70., 120., -6., 70.), (150., 120., 8., 70.), (182., 130., 26., 66.), (110., 112., 0., 74.), (56., 206., -30., 60.), (166., 206., 30., 60.)].into_iter().enumerate() {
                listek(p, (x, y), k + (czas + i as f32).sin() * 1.5, d, [0x4E9474, 0x468A6B][i % 2]);
            }
        });
        // Hamak wymoszczony liśćmi jak gniazdko: wystają zza tylnej krawędzi.
        for (i, (x, y)) in [(34., 106.), (50., 122.), (68., 132.), (88., 138.), (110., 140.), (132., 138.), (152., 132.), (170., 122.), (186., 106.)].into_iter().enumerate() {
            listek(p, (x, y + 6.0), (x - 110.0) * 0.55 + (czas * 1.3 + i as f32).sin() * 2.0, 34.0, [0x8CC26B, 0x6FB35C][i % 2]);
        }
        p.plama(&[(24., 92.), (58., 126.), (110., 138.), (162., 126.), (196., 92.), (172., 172.), (110., 200.), (48., 172.)], pion(100.0, 0xC95F58, 196.0, 0x9E4550));
    }
    fn domek_przod(&self, p: &mut Plotno, czas: f32) {
        // Paski biegną wzdłuż hamaka, od pnia do pnia.
        let brzeg = |d: f32| [(22., 92. + d * 0.15), (46., 146. + d * 0.7), (76., 168. + d), (110., 174. + d), (144., 168. + d), (174., 146. + d * 0.7), (198., 92. + d * 0.15)];
        for (i, k) in [(4, 0xE0665E), (3, 0xFFF1D6), (2, 0x4FB3A5), (1, 0xFFD166), (0, 0xF2796B)] {
            p.linia(&brzeg(i as f32 * 8.0), 11.0, k);
        }
        p.linia(&brzeg(-3.5), 2.4, alfa(0xFFFFFF, 0.6));
        for x in [22.0, 198.0] {
            p.linia(&[(x, 40.), (x + 1.0, 120.), (x, 206.)], 19.0, 0x8A5F47);
            p.linia(&[(x - 5.0, 48.), (x - 4.0, 120.), (x - 5.0, 200.)], 3.0, alfa(0xD9B08C, 0.6));
            for y in [88., 95.] {
                p.linia(&[(x - 9.0, y), (x + 9.0, y + 1.0)], 5.0, 0xF1DDB4);
            }
            for (dx, k) in [(-8., -44.), (-3., -14.), (3., 16.), (8., 46.)] {
                listek(p, (x + dx, 214.0), k, 20.0, 0x79B85F);
            }
        }
        // Korony nad pniami i liany między nimi.
        let w = (czas * 1.2).sin() * 3.0;
        p.linia(&[(28., 40.), (70., 54.), (110., 48.), (150., 56.), (192., 40.)], 4.5, 0x5B9A52);
        for (x, y, k) in [(56., 51., 170.), (84., 53., -172.), (112., 48., 176.), (138., 53., -170.), (166., 51., 172.)] {
            listek(p, (x, y), k + w, 20.0, 0x79B85F);
        }
        for x in [22.0, 198.0] {
            for (i, k) in [-104., 104., -72., 72., -38., 38., 0.].into_iter().enumerate() {
                let kat = if x < 110.0 { k + 14.0 } else { k - 14.0 };
                p.grupa(|p| {
                    p.obroc(kat + w * 0.6, x, 42.0);
                    p.skaluj(1.3, 1.0, x, 42.0);
                    let dl = if x < 110.0 && kat < -20.0 || x > 110.0 && kat > 20.0 { 20.0 } else { 38.0 };
                    listek(p, (x, 42.0), 0.0, dl, [0x5FA35A, 0x79B85F][i % 2]);
                });
            }
        }
    }
}

/// Szeroki kosmyk futra; `o` = środek nasady, kąt od pionu w stopniach.
fn kosmyk(p: &mut Plotno, o: P, kat: f32, dl: f32, k: u32) {
    p.grupa(|p| {
        p.przesun(o.0, o.1);
        p.obroc(kat, 0.0, 0.0);
        p.plama(&[(-0.34, 0.15), (-0.27, -0.35), (0.05, -1.0), (0.27, -0.35), (0.34, 0.15)].map(|(x, y): P| (x * dl, y * dl)), k);
    });
}

/// Odmiany do wyboru w oknie; pierwsza jest domyślna.
pub const ODMIANY: &[super::Odmiana] = &[("Trójpalczasty", &TROJ), ("Dwupalczasty", &DWU), ("Zielonkawy", &ZIELONY)];

use crate::{plotno::*, szkielet::*, tyl::Je};
use std::f32::consts::TAU;

const BAMBUS: u32 = 0x8CC26B;

pub struct Zwierzak {
    futro: u32,
    /// Łapki i dół ciemnych łat.
    ciemny: u32,
    ucho: u32,
    wnetrze_ucha: u32,
    latka: u32,
    /// Pas na barkach: góra, dół i krawędź piersi.
    pas: [u32; 3],
    ogon: [u32; 2],
    nos: u32,
    /// Kolor tęczówek; taka panda ma jasne łatki, więc bez obwódek i jasnych powiek.
    oczy: Option<u32>,
}
impl Postac for Zwierzak {
    fn futro(&self) -> u32 {
        self.futro
    }
    fn lapki(&self) -> u32 {
        self.ciemny
    }
    fn ogon(&self, p: &mut Plotno, z: &Poza) {
        let m = rytm(z.czas, 3.0, 14.0, z.radosc, 0.0) * lerp(1.0, 3.0, z.radosc) * (1.0 - z.sen);
        // Od tyłu ogonek siedzi na środku.
        p.elipsa(-4.0 + 30.0 * z.tyl, 2.0 + m - 5.0 * z.tyl, 14.0, 12.5, pion(-10.0, self.ogon[0], 14.0, self.ogon[1]));
    }
    fn wzor_tulowia(&self, p: &mut Plotno, _z: &Poza) {
        // Ciemny pas na barkach przechodzi w przednie łapki.
        p.plama(&[(108., 126.), (158., 124.), (164., 176.), (150., 214.), (112., 214.), (107., 180.), (104., 152.)], pion(136.0, self.pas[0], 206.0, self.pas[1]));
    }
    fn na_tulowiu(&self, p: &mut Plotno, z: &Poza) {
        // Zakrywa jasny włosek na krawędzi piersi, tam gdzie pas styka się z tłem.
        if !z.stroj.kurtka {
            let brzeg = miedzy(&miedzy(&[(146., 151.), (149., 174.), (135., 190.)], &[(142., 151.), (146., 176.), (138., 200.)], z.siad), &[(136., 173.), (143., 191.), (128., 206.)], z.sen);
            let brzeg = miedzy(&brzeg, &[(141., 147.), (145., 178.), (136., 200.)], z.slupek);
            p.linia(&brzeg, 3.0, self.pas[2]);
        }
    }
    fn uszy_tyl(&self, p: &mut Plotno, z: &Poza) {
        let maj = (z.czas * 1.7).sin() * 1.5 + (z.krok * TAU * 2.0).cos() * 4.0 * z.ruch + (z.czas * 11.0).sin() * 5.0 * z.radosc;
        for (x, s) in [(-40.0, 1.0), (46.0, -1.0)] {
            p.grupa(|p| {
                p.obroc(s * (maj - 17.0 * z.smutek - 9.0 * z.zlosc), 0.0, 0.0);
                p.skaluj(1.0, 1.0 - 0.2 * z.zlosc, x, -20.0);
                p.elipsa(x, -39.0, 19.5, 19.0, pion(-58.0, self.ucho, -20.0, self.ciemny));
                if z.tyl < 0.5 {
                    p.elipsa(x + s * 2.0, -36.0, 11.0, 11.0, self.wnetrze_ucha);
                }
            });
        }
    }
    fn wzor_glowy(&self, p: &mut Plotno, z: &Poza) {
        for ([x, y], s) in self.oczy().map(|o| [o.0, o.1]).into_iter().zip([1.0, -1.0]) {
            p.grupa(|p| {
                p.przesun(x - s * 3.0, y + 3.0);
                p.obroc(s * 28.0, 0.0, 0.0);
                p.elipsa(0.0, 0.0, 16.5, 21.0, pion(-20.0, self.latka, 20.0, self.ciemny));
            });
        }
        if self.oczy.is_none() {
            obwodka_oczu(p, self.oczy(), z);
        }
    }
    fn kolor_powieki(&self) -> Option<u32> {
        Some(self.latka)
    }
    fn pyszczek(&self, p: &mut Plotno, z: &Poza) {
        match self.oczy {
            Some(k) => super::pies::kolor_oczu(p, self.oczy(), z, k),
            None => jasne_powieki(p, self.oczy(), z),
        }
        usmiech(p, 8.0, 21.0, z);
        p.plama(&[(0., 14.), (8., 12.), (16., 14.), (13.5, 19.5), (8., 22.5), (2.5, 19.5)], self.nos);
        p.elipsa(5.5, 15.0, 2.8, 1.5, alfa(0xFFFFFF, 0.75));
    }

    fn je_popcorn(&self) -> Je {
        Je::Lapka
    }
    fn tyl_tulowia(&self, p: &mut Plotno, _z: &Poza) {
        // Ciemny pas biegnie w poprzek barków i schodzi na ramiona.
        p.plama(&[(110., 106.), (140., 112.), (160., 140.), (160., 164.), (146., 160.), (128., 148.), (110., 145.), (92., 148.), (74., 160.), (60., 164.), (60., 140.), (80., 112.)], pion(118.0, self.pas[0], 164.0, self.pas[1]));
    }
    /// Buja się na pupie w połowie tempa, a potem staje i klepie się po brzuszku, aż cały podryguje.
    fn ruch_tanca(&self, b: f32, z: &mut Poza) -> Option<Uklad> {
        let (bum, bok, wolno, t) = (bum(b), na_boki(b), na_boki(b * 0.5), b.rem_euclid(8.0));
        let stoi = gladko(t, 3.4, 4.0) * (1.0 - gladko(t, 7.4, 8.0));
        let siedzi = 1.0 - stoi;
        (z.siad, z.slupek, z.radosc) = (1.0, stoi, 1.0);
        // Łapka opada na brzuszek dokładnie w uderzeniu, na zmianę.
        z.lapki = (0.19 * (1.0 - bok), 0.19 * (1.0 + bok));
        z.glowa = (4.0 * wolno * siedzi, 4.0 * bum, 9.0 * wolno * siedzi + 4.0 * bok * stoi);
        z.merda = 6.0 * bok;
        Some(Uklad { dx: 6.0 * wolno * siedzi, obrot: 5.0 * wolno * siedzi, sx: 1.0 + 0.045 * bum * stoi, sy: 1.0 - 0.035 * bum * stoi, ..Default::default() })
    }

    fn sztuczka(&self) -> (&'static str, f32) {
        ("Fikołki", 2.8)
    }
    fn odruch(&self) -> (&'static str, f32) {
        ("Zasłania oczka", 3.4)
    }
    fn ruch_odruchu(&self, k: f32, z: &mut Poza) -> Uklad {
        let (w, zerka) = zaslania(k);
        z.slupek = 1.0;
        z.patrz = lerp_p((0.0, 0.0), (0.5, 0.0), zerka);
        z.pysk = 0.6 * (gladko(k, 0.0, 0.06) - gladko(k, 0.14, 0.2));
        z.radosc = gladko(k, 0.86, 0.9) - gladko(k, 0.97, 1.0);
        // Kuli się i lekko dygocze, a gdy zerka, prostuje się.
        let kuli = w * (1.0 - zerka);
        Uklad { dx: 0.8 * (k * 90.0).sin() * kuli, obrot: -4.0 * kuli + 3.0 * zerka, sx: 1.0 + 0.04 * kuli, sy: 1.0 - 0.07 * kuli, ..Default::default() }
    }
    fn wlasne_lapki(&self, z: &Poza) -> (bool, bool) {
        let w = zaslania(z.odruch).0 >= 0.01 && z.slupek >= 0.8;
        (w, w)
    }
    fn efekty(&self, p: &mut Plotno, z: &Poza) {
        if !self.wlasne_lapki(z).0 {
            return;
        }
        let (w, zerka) = zaslania(z.odruch);
        let (rekaw, but) = (z.stroj.rekaw(), z.stroj.rekawiczki.then_some(But::Rekawiczka));
        let g = srodek_glowy(self, z);
        for (a, spod, oko, dalsza) in [((136.0, 150.0), (146.0, 168.0), (g.0 + 31.0 + 9.0 * zerka, g.1 + 9.0 + 27.0 * zerka), true), ((100.0, 150.0), (116.0, 170.0), (g.0 - 15.0, g.1 + 9.0), false)] {
            let q = lerp_p(spod, oko, w);
            let (dx, dy) = if but.is_some() { (3.5, -5.0) } else { (-2.0, 4.0) };
            lapka(p, self, (a, (q.0 + dx * w, q.1 + dy * w)), dalsza, rekaw, but);
            if but.is_none() {
                // Puchata piąstka większa niż oko.
                let k = jasniej(self.ciemny, 0.1);
                p.elipsa(q.0, q.1, lerp(11.0, 18.0, w), lerp(9.0, 17.5, w), k);
                for x in [-6.0, 0.0, 6.0] {
                    p.linia(&[(q.0 + x, q.1 - 11.0 + x.abs() * 0.3), (q.0 + x * 0.9, q.1 - 5.0)], 2.2, alfa(ciemniej(k, 0.6), 0.6 * w));
                }
            }
        }
    }
    fn cien_x(&self, z: &Poza) -> f32 {
        let t = z.trik;
        -24.0 * gladko(t, 0.0, 0.12) + 48.0 * gladko(t, 0.12, 0.48) - 24.0 * gladko(t, 0.54, 0.9)
    }
    fn calosc(&self, p: &mut Plotno, z: &Poza) -> bool {
        let t = z.trik;
        if t <= 0.0 {
            return false;
        }
        // Zwija się w kulkę, turla w prawo, przysiada zadowolona i turla się z powrotem.
        let zwiniecie = gladko(t, 0.0, 0.12) - gladko(t, 0.88, 1.0);
        let (tam, wstecz) = (gladko(t, 0.12, 0.48), gladko(t, 0.54, 0.9));
        let kat = 360.0 * (tam - wstecz) - 14.0 * gladko(t, 0.04, 0.12) * (1.0 - gladko(t, 0.12, 0.2));
        let dx = self.cien_x(z);
        let skala = 1.0 - 0.2 * zwiniecie;
        // Kółka z grubsza pokrywające kulkę: najniższe z nich zawsze dotyka ziemi.
        const S: P = (122.0, 146.0);
        let (sn, cs) = kat.to_radians().sin_cos();
        let dol = [(140., 122., 50.), (178., 84., 20.), (99., 84., 20.), (90., 180., 32.), (158., 200., 10.), (76., 200., 10.)]
            .iter()
            .map(|&(x, y, r): &(f32, f32, f32)| (x - S.0) * sn + (y - S.1) * cs + r)
            .fold(0.0, f32::max);
        p.grupa(|p| {
            p.przesun(dx, lerp(0.0, ZIEMIA - S.1 - dol, zwiniecie));
            p.skaluj(skala, skala, S.0, S.1 + dol);
            p.obroc(kat, S.0, S.1);
            let siad = z.siad.max(zwiniecie);
            rysuj(p, self, &Poza { trik: 0.0, ruch: 0.0, siad, sen: 0.38 * zwiniecie, radosc: z.radosc.max(zwiniecie), ..*z });
        });
        true
    }

    fn domek(&self) -> &'static str {
        "bambusowa altanka"
    }
    fn w_domku(&self) -> P {
        (-13.0, -4.0)
    }
    fn domek_tyl(&self, p: &mut Plotno, _czas: f32) {
        p.wypelnij(&wielokat(&[(44., 86.), (176., 86.), (176., 209.), (44., 209.)]), pion(86.0, 0x4C8463, 209.0, 0x6BA678));
        for (i, x) in [62., 86., 110., 134., 158.].into_iter().enumerate() {
            bambus(p, (x, 80.0), (x, 206.0), 12.0, miks(BAMBUS, 0x3F7358, 0.5 + 0.12 * (i % 2) as f32));
        }
        p.elipsa(110.0, 208.0, 64.0, 9.0, 0xE9CF97);
        p.elipsa(110.0, 207.0, 48.0, 5.5, 0xF6E3B4);
    }
    fn domek_przod(&self, p: &mut Plotno, czas: f32) {
        bambus(p, (30.0, 212.0), (190.0, 212.0), 13.0, 0xC9B262);
        for x in [42.0, 178.0] {
            bambus(p, (x, 88.0), (x, 212.0), 15.0, BAMBUS);
        }
        // Dach z podwiniętymi rogami.
        let dach = plama(&[(12., 78.), (40., 76.), (70., 56.), (96., 30.), (110., 20.), (124., 30.), (150., 56.), (180., 76.), (208., 78.), (194., 98.), (150., 96.), (110., 95.), (70., 96.), (26., 98.)]);
        p.wypelnij(&dach, pion(20.0, 0xF2C774, 98.0, 0xD99A4E));
        p.przytnij(&dach, |p| {
            for i in -5..=5 {
                let x = i as f32;
                p.linia(&[(110.0 + x * 3.0, 18.0), (110.0 + x * 11.0, 62.0), (110.0 + x * 19.0, 102.0)], 2.2, alfa(0x9C5F35, 0.4));
            }
            p.linia(&[(12., 96.), (60., 93.), (110., 91.), (160., 93.), (208., 96.)], 9.0, 0xB9713F);
        });
        p.elipsa(110.0, 20.0, 8.0, 8.0, 0xD9525A);
        p.elipsa(110.0, 68.0, 12.0, 12.0, 0xFFF4E2);
        for k in [-38.0, 0.0, 38.0] {
            lisc(p, (110.0, 76.0), k, 14.0, 0x5FA35A);
        }
        let w = (czas * 1.3).sin() * 4.0;
        for (x, y, k) in [(34., 212., -52.), (34., 212., -18.), (34., 212., 22.), (186., 212., -24.), (186., 212., 16.), (186., 212., 50.)] {
            lisc(p, (x, y), k + w, 32.0, if k.abs() < 30.0 { 0x79B85F } else { 0x5FA35A });
        }
    }
}

/// Odruch: jak bardzo łapki zasłaniają oczy i jak bardzo jedna z nich się odchyla, żeby zerknąć.
fn zaslania(k: f32) -> P {
    (gladko(k, 0.14, 0.24) - gladko(k, 0.82, 0.9), gladko(k, 0.46, 0.54) - gladko(k, 0.64, 0.68) + gladko(k, 0.74, 0.8) - gladko(k, 0.9, 1.0))
}

/// Płynne przejście 0→1 między `a` i `b`.
pub fn gladko(t: f32, a: f32, b: f32) -> f32 {
    let x = ((t - a) / (b - a)).clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

/// Jasna obwódka pod otwartym okiem; wołać z `wzor_glowy` gatunków z ciemną łatką na oczach.
pub fn obwodka_oczu(p: &mut Plotno, oczy: [P; 2], z: &Poza) {
    if z.radosc > 0.5 || z.sen > 0.5 || z.mrug > 0.7 {
        return;
    }
    for (x, y) in oczy {
        p.grupa(|p| {
            // Wzór głowy przesuwa się o połowę mniej niż oczy, stąd reszta przesunięcia.
            p.przesun(z.patrz.0 * 2.0, z.patrz.1 * 1.5);
            p.skaluj(1.0, 1.0 - z.mrug * 0.8, x, y + 4.0);
            p.elipsa(x, y, 13.2, 15.7, 0xFFFBF2);
        });
    }
}

/// Zamknięte oczy na ciemnej łatce muszą być jasne; wołać na początku `pyszczek`.
pub fn jasne_powieki(p: &mut Plotno, oczy: [P; 2], z: &Poza) {
    if z.stroj.ciemne_szkla() {
        return;
    }
    for (x, y) in oczy {
        if z.radosc > 0.5 {
            p.linia(&[(x - 9.0, y + 3.0), (x, y - 5.5), (x + 9.0, y + 3.0)], 4.4, 0xFFF6E4);
        } else if z.sen > 0.5 || z.mrug > 0.7 {
            p.linia(&[(x - 9.0, y), (x, y + 5.0), (x + 9.0, y)], 4.2, 0xFFF6E4);
        }
    }
}

fn bambus(p: &mut Plotno, a: P, b: P, w: f32, k: u32) {
    p.linia(&[a, b], w, k);
    let (dx, dy) = kierunek(a, b);
    let bok = |s: f32, d: P| (d.0 - dy * s, d.1 + dx * s);
    p.linia(&[bok(w * 0.22, a), bok(w * 0.22, b)], w * 0.16, alfa(0xFFFFFF, 0.35));
    let n = ((b.0 - a.0).hypot(b.1 - a.1) / 30.0) as i32;
    for i in 1..=n {
        let s = lerp_p(a, b, i as f32 / (n + 1) as f32);
        p.linia(&[bok(-w * 0.4, s), bok(w * 0.4, s)], 2.6, ciemniej(k, 0.35));
    }
}

/// Listek od nasady `o`, kąt od pionu w stopniach.
fn lisc(p: &mut Plotno, o: P, kat: f32, dl: f32, k: u32) {
    p.grupa(|p| {
        p.przesun(o.0, o.1);
        p.obroc(kat, 0.0, 0.0);
        p.plama(&[(0., 0.), (dl * 0.17, -dl * 0.4), (0., -dl), (-dl * 0.17, -dl * 0.4)], k);
    });
}

/// Odmiany do wyboru w oknie; pierwsza jest domyślna.
pub const ODMIANY: &[super::Odmiana] = &[
    ("Panda wielka", &WIELKA),
    (
        "Brązowa z Qinling",
        &Zwierzak {
            futro: 0xFBEBD6,
            ciemny: 0x6E4A3C,
            ucho: 0x8A6250,
            wnetrze_ucha: 0xA37C68,
            latka: 0x8A6250,
            pas: [0x916A57, 0x7E5847, 0x84604E],
            ogon: [0xFCEBD6, 0xDCC0A4],
            ..WIELKA
        },
    ),
    (
        "Biała",
        &Zwierzak {
            futro: 0xFFFCF8,
            ciemny: 0xF0DDCE,
            ucho: 0xF7ECE2,
            wnetrze_ucha: 0xF7CDCA,
            latka: 0xF7E8DC,
            pas: [0xF8ECE1, 0xF0DFD1, 0xF3E5D9],
            ogon: [0xFFFCF8, 0xEADFD6],
            nos: 0xB8737A,
            oczy: Some(0xD8606E),
        },
    ),
];

const WIELKA: Zwierzak = Zwierzak {
    futro: 0xFFFAF4,
    ciemny: 0x3B3440,
    ucho: 0x4E4654,
    wnetrze_ucha: 0x5F5563,
    latka: 0x554B5A,
    pas: [0x5B5164, 0x4A4251, 0x4F4657],
    ogon: [0xFFFBF5, 0xDFD3CE],
    nos: CIEMNY,
    oczy: None,
};

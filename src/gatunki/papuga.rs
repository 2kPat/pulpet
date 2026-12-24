use crate::{plotno::*, ptak::{self, gorka, od}, szkielet::*, tyl::piorka};
use std::f32::consts::{PI, TAU};

const CZERWIEN: u32 = 0xF2545B;
const ZOLTY: u32 = 0xFFD84F;
const NIEBIESKI: u32 = 0x2F8FE3;
const CZARNY: u32 = 0x4A4552;

pub struct Papuga {
    futro: u32,
    lapki: u32,
    skrzydla: u32,
    /// Pas piór między barkiem a lotkami.
    pokrywy: Option<u32>,
    /// Góra i dół górnej części dzioba, potem żuchwa.
    dziob: [u32; 3],
    /// Goła skóra nad dziobem.
    woskowka: Option<u32>,
    /// Brzuch: góra, dół i łuski.
    brzuch: [u32; 3],
    /// Pióra ogona i czuba: kąt, długość, kolor.
    ogon: [(f32, f32, u32); 4],
    czub: &'static [(f32, f32, u32)],
    glowa: fn(&mut Plotno),
    /// Brzegi piór na plecach i wzór z tyłu głowy.
    luski: u32,
    kark: fn(&mut Plotno),
}
impl Postac for Papuga {
    fn futro(&self) -> u32 {
        self.futro
    }
    fn lapki(&self) -> u32 {
        self.lapki
    }
    fn ptak(&self) -> bool {
        true
    }
    fn lata(&self) -> bool {
        true
    }
    fn skrzydla(&self) -> u32 {
        self.skrzydla
    }
    fn pokrywy(&self) -> Option<u32> {
        self.pokrywy
    }
    fn ogon(&self, p: &mut Plotno, z: &Poza) {
        // Długie pióra rozkładają się w wachlarz z radości, a końcówki dociągają z opóźnieniem.
        let sila = lerp(3.0, 8.0, z.radosc) * (1.0 - z.sen * 0.8);
        let wachlarz = 1.0 + 0.7 * z.radosc - 0.3 * z.smutek;
        for (i, (kat, d, c)) in self.ogon.into_iter().enumerate() {
            let m = |op: f32| rytm(z.czas, 1.9, 9.0, z.radosc, -op - i as f32 * 0.25) * sila;
            p.grupa(|p| {
                p.obroc(kat * wachlarz + 5.0 - 7.0 * z.smutek + 6.0 * z.siad.max(z.sen), 0.0, 0.0);
                p.linia(&[(8., -4.), (-d * 0.4, -4.0 + m(0.3) * 0.4), (-d * 0.75, -9.0 + m(0.8)), (-d, -19.0 + m(1.3) * 1.5)], 11.0, c);
            });
        }
    }
    fn wzor_tulowia(&self, p: &mut Plotno, z: &Poza) {
        let y = lerp(182.0, 194.0, z.sen);
        p.elipsa(115.0, y, 31.0, 34.0, pion(150.0, self.brzuch[0], 210.0, self.brzuch[1]));
        for (i, y) in [172.0, 183.0, 194.0].into_iter().enumerate() {
            for j in 0..3 - i % 2 {
                let x = 101.0 + j as f32 * 14.0 + (i % 2) as f32 * 7.0;
                p.linia(&[(x - 4.0, y), (x, y + 3.0), (x + 4.0, y)], 2.4, alfa(self.brzuch[2], 0.5));
            }
        }
    }
    fn uszy_tyl(&self, p: &mut Plotno, z: &Poza) {
        let g = gada(z.odruch);
        if g > 0.0 {
            // Szyja łączy głowę z tułowiem, gdy ta idzie w górę.
            p.elipsa(-2.0, 42.0, 30.0 * g, 26.0 * g, ciemniej(self.futro, 0.1));
            ptak::nastroszenie(p, (0.0, 2.0), (48.0, 41.0), 14.0 * g, 22, self.futro);
        }
        // Czub: podnosi się z radości, kładzie w smutku i złości.
        let m = (z.czas * 2.0).sin() * 3.0 + 20.0 * z.radosc.max(g) + 12.0 * gorka(z.trik, 0.05, 0.95) - (12.0 * z.ruch).min(18.0) - 34.0 * z.smutek.max(z.zlosc) - 14.0 * z.sen - 20.0 * z.leci;
        for (kat, h, c) in self.czub.iter().copied() {
            p.grupa(|p| {
                p.przesun(0.0, -38.0);
                p.obroc(kat + m * (1.0 + kat / 90.0), 0.0, 0.0);
                p.plama(&[(-7., 6.), (-8., -h * 0.4), (-5., -h * 0.85), (3., -h), (6., -h * 0.7), (6., -h * 0.3), (7., 6.)], pion(-h, jasniej(c, 0.15), 6.0, c));
            });
        }
    }
    fn wzor_glowy(&self, p: &mut Plotno, _z: &Poza) {
        (self.glowa)(p);
    }
    fn kolor_powieki(&self) -> Option<u32> {
        // Falista ma wokół oczu fale, więc z obrazka wychodziłby raz żółty, raz czarny.
        self.woskowka.map(|_| 0xFFE760)
    }
    fn pyszczek(&self, p: &mut Plotno, z: &Poza) {
        let o = z.pysk.max(z.radosc * 0.75);
        let zal = z.smutek.max(z.zlosc) * (1.0 - o);
        let y = 24.0 + 5.0 * o;
        // Kąciki: uśmiech albo podkówka.
        for s in [-1.0, 1.0] {
            p.linia(&[(8.0 + s * 7.0, 26.0), (8.0 + s * 12.0, lerp(28.0, 26.0, zal)), (8.0 + s * 16.0, lerp(24.0, 31.0, zal))], 2.8, CIEMNY);
        }
        if o > 0.02 {
            p.plama(&[(-2., 20.), (18., 20.), (15., y + 7.0), (8., y + 11.0), (1., y + 7.0)], 0x8C3044);
            p.elipsa(8.0, y + 5.0, 5.0, 4.5, 0xFF8E97);
        }
        p.plama(&[(1., y + 4.0), (8., y + 7.0), (15., y + 4.0), (13., y + 11.0), (8., y + 13.5), (3., y + 11.0)], self.dziob[2]);
        p.obroc(-7.0 * zal, 8.0, 14.0);
        p.przesun(0.0, -2.0 * o);
        p.plama(&[(8., 7.), (16., 9.5), (20., 18.), (17., 27.), (11., 34.), (8.5, 37.5), (6., 34.), (-1., 27.), (-4., 18.), (0., 9.5)], pion(7.0, jasniej(self.dziob[0], 0.35), 37.0, self.dziob[1]));
        if let Some(k) = self.woskowka {
            p.plama(&[(8., 6.5), (15., 7.), (18.5, 12.), (14., 17.), (8., 16.), (2., 17.), (-2.5, 12.), (1., 7.)], k);
        }
        for x in [4.5, 11.5] {
            p.elipsa(x, 13.0, 1.6, 1.5, alfa(ciemniej(self.dziob[0], 0.8), 0.55));
        }
    }

    fn tyl_tulowia(&self, p: &mut Plotno, _z: &Poza) {
        piorka(p, (110.0, 146.0), 6, alfa(self.luski, 0.6));
    }
    fn tyl_glowy(&self, p: &mut Plotno, _z: &Poza) {
        (self.kark)(p);
    }
    /// Macha głową jak na koncercie i tupie, a potem rozkłada skrzydła i puszcza nimi falę.
    fn ruch_tanca(&self, b: f32, z: &mut Poza) -> Option<Uklad> {
        let (bum, bok, fala) = (bum(b), na_boki(b), druga_czesc(b));
        z.slupek = 1.0;
        z.lapki = (lerp(0.12, 0.66 + 0.3 * bok, fala), lerp(0.12, 0.66 - 0.3 * bok, fala));
        (z.ruch, z.krok) = (1.1 * (1.0 - fala), (b * 0.5).rem_euclid(1.0).max(0.001));
        (z.radosc, z.pysk) = (1.0, 0.7 * (1.0 - bum));
        z.glowa = (lerp(5.0 * bum, -5.0 * bok, fala), lerp(17.0 * bum - 6.0, 2.0 * bum, fala), lerp(13.0 * bum - 4.0, -13.0 * bok, fala));
        z.merda = lerp(10.0 * bum, 16.0 * bok, fala);
        let obrot = 7.0 * bok * fala;
        Some(Uklad { dx: 60.0 * obrot.to_radians().sin(), lot: 7.0 * (1.0 - bum) * fala, obrot, sy: 1.0 - 0.04 * bum, ..Default::default() })
    }

    fn sztuczka(&self) -> (&'static str, f32) {
        ("Taniec z nutkami", 3.0)
    }
    fn uklad_glowy(&self, z: &Poza) -> Uklad {
        let s = taniec(z.trik);
        let w = (z.trik * TAU * 4.0).sin();
        // W odruchu głowa pompuje w górę i w dół, a na końcu pyta przechyłem.
        let (g, b) = (gada(z.odruch), (z.odruch * TAU * 6.0).sin());
        Uklad { dx: 5.0 * s * w + 4.0 * g * (z.odruch * TAU * 6.0).cos(), obrot: 13.0 * s * w - 17.0 * gorka(z.odruch, 0.76, 1.0), lot: 2.0 * s * w.abs() + 11.0 * g * b, ..Uklad::default() }
    }
    fn odruch(&self) -> (&'static str, f32) {
        ("Kiwa głową i gada", 2.8)
    }
    fn ruch_odruchu(&self, k: f32, z: &mut Poza) -> Uklad {
        let (g, b) = (gada(k), (k * TAU * 6.0).sin());
        z.pysk = 0.8 * g * b.max(0.0);
        z.patrz = (0.4 * (k * 9.0).sin(), -0.3 * g);
        let zamach = gorka(k, 0.0, 0.14);
        Uklad { obrot: 3.0 * g * (k * TAU * 3.0).sin(), sx: 1.0 + 0.04 * zamach - 0.02 * g * b, sy: 1.0 - 0.07 * zamach + 0.03 * g * b, ..Uklad::default() }
    }
    fn calosc(&self, p: &mut Plotno, z: &Poza) -> bool {
        let t = z.trik;
        if t <= 0.0 {
            let g = gada(z.odruch);
            if g > 0.0 {
                let kat = 30.0 * g + 13.0 * g * (z.odruch * TAU * 6.0).cos();
                ptak::cialo_ze_skrzydlami(p, self, z, ptak::skrzydla(z).map(|a| a + kat));
            }
            return g > 0.0;
        }
        let s = taniec(t);
        let w = (t * TAU * 4.0).sin();
        let obrot = (od(t, 0.42, 0.58) * TAU).cos();
        p.grupa(|p| {
            let hop = (t * TAU * 4.0).cos().abs() * s;
            Uklad { dx: -8.0 * s * w, lot: 5.0 * hop, obrot: -9.0 * s * w, sx: obrot * (1.0 - 0.03 * hop), sy: 1.0 + 0.05 * hop - 0.04 * s }.zastosuj(p);
            let [a, b] = ptak::skrzydla(z);
            ptak::cialo_ze_skrzydlami(p, self, &Poza { radosc: z.radosc.max(s), ..*z }, [lerp(a, 65.0 + 42.0 * w, s), lerp(b, 65.0 - 42.0 * w, s)]);
        });
        for i in 0..7 {
            let f = (t - 0.10 - i as f32 * 0.085) / 0.32;
            if !(0.0..1.0).contains(&f) {
                continue;
            }
            let lewa = i % 2 == 0;
            let x = if lewa { 34.0 } else { 196.0 } + (f * 7.0 + i as f32).sin() * 7.0;
            let skala = od(f, 0.0, 0.25) * (1.0 - od(f, 0.75, 1.0)) * (0.9 + (i % 3) as f32 * 0.15);
            if skala < 0.12 {
                continue;
            }
            p.grupa(|p| {
                p.przesun(x, 122.0 - 84.0 * f);
                p.obroc((f * 9.0).sin() * 14.0, 0.0, 0.0);
                p.skaluj(skala, skala, 0.0, 0.0);
                nutka(p, [CZERWIEN, NIEBIESKI, 0xFFC02E, 0x9B6FE0][i % 4], i % 3 == 1);
            });
        }
        true
    }

    fn domek(&self) -> &'static str {
        "domek pod palmą"
    }
    fn w_domku(&self) -> P {
        (-6.0, -8.0)
    }
    fn domek_tyl(&self, p: &mut Plotno, _czas: f32) {
        p.wypelnij(&wielokat(&[(52., 96.), (168., 96.), (168., 211.), (52., 211.)]), pion(96.0, 0x2C4A5E, 211.0, 0x3F7A83));
        p.elipsa(110.0, 212.0, 52.0, 11.0, ZOLTY);
    }
    fn domek_przod(&self, p: &mut Plotno, czas: f32) {
        const DESKA: u32 = 0x42C3BE;
        let sciana = wielokat(&[(42., 96.), (110., 56.), (178., 96.), (178., 213.), (42., 213.)]);
        let wejscie = plama(&[(65., 213.), (62., 156.), (76., 122.), (110., 108.), (144., 122.), (158., 156.), (155., 213.), (110., 213.)]);
        p.z_otworem(&sciana, &wejscie, pion(70.0, jasniej(DESKA, 0.2), 213.0, ciemniej(DESKA, 0.12)));
        for (x0, x1, y, k) in [(43., 58., 124., CZERWIEN), (43., 56., 152., ZOLTY), (43., 57., 180., NIEBIESKI), (162., 177., 124., NIEBIESKI), (164., 177., 152., CZERWIEN), (163., 177., 180., ZOLTY)] {
            p.linia(&[(x0 + 3.0, y), (x1 - 3.0, y)], 9.0, k);
        }
        p.linia(&[(65., 210.), (62., 156.), (76., 122.), (110., 108.), (144., 122.), (158., 156.), (155., 210.)], 6.5, ZOLTY);
        // Żerdź, na której siedzi papuga.
        p.linia(&[(30., 211.), (190., 211.)], 11.0, ciemniej(0xB9713F, 0.15));
        p.linia(&[(30., 209.5), (190., 209.5)], 7.0, 0xC98350);
        for x in [27.0, 193.0] {
            p.elipsa(x, 210.5, 8.5, 8.5, CZERWIEN);
            p.elipsa(x - 2.5, 208.0, 2.6, 2.2, alfa(0xFFFFFF, 0.6));
        }
        // Palmowy daszek: liście od dalszych do bliższych.
        let w = (czas * 1.2).sin() * 2.0;
        for (kx, ky, k) in [(24., 112., 0x3C9A4C), (196., 112., 0x3C9A4C), (46., 116., 0x4FB65B), (174., 116., 0x4FB65B), (30., 82., 0x6CCB66), (190., 82., 0x6CCB66), (76., 106., 0x7BD66F), (144., 106., 0x7BD66F)] {
            lisc_palmy(p, (kx, ky + w * if kx < 110.0 { 1.0 } else { -1.0 }), k);
        }
        for (x, y) in [(99., 60.), (121., 60.), (110., 66.)] {
            p.elipsa(x, y, 10.0, 10.0, 0x8A5234);
            p.elipsa(x - 3.0, y - 3.0, 3.2, 2.8, alfa(0xFFFFFF, 0.3));
        }
    }
}

/// Odruch: jak bardzo kiwa głową i stroszy piórka.
fn gada(k: f32) -> f32 {
    od(k, 0.08, 0.18) * (1.0 - od(k, 0.72, 0.84))
}

fn taniec(t: f32) -> f32 {
    od(t, 0.02, 0.14) * (1.0 - od(t, 0.86, 0.99))
}

fn nutka(p: &mut Plotno, k: u32, podwojna: bool) {
    let glowka = |p: &mut Plotno, x: f32| {
        p.elipsa(x, 8.0, 6.5, 5.2, k);
        p.linia(&[(x + 5.0, 7.0), (x + 5.0, -14.0)], 3.4, k);
    };
    glowka(p, -6.0);
    if podwojna {
        glowka(p, 10.0);
        p.linia(&[(-1., -13.), (15., -13.)], 6.0, k);
    } else {
        p.linia(&[(-1., -14.), (5., -8.), (7., -1.)], 3.8, k);
    }
}

/// Liść palmy z kalenicy (110, 56) do `koniec`.
fn lisc_palmy(p: &mut Plotno, koniec: P, k: u32) {
    let a: P = (110.0, 56.0);
    let szczyt = (lerp(a.0, koniec.0, 0.55), a.1.min(koniec.1) - 6.0);
    let na = |t: f32| lerp_p(lerp_p(a, szczyt, t), lerp_p(szczyt, koniec, t), t);
    let s = (koniec.0 - a.0).signum();
    // Listki po obu stronach nerwu, zwrócone ku końcowi liścia, najdłuższe w środku.
    for i in 0..=8 {
        let t = 0.12 + i as f32 * 0.1;
        let (b, c) = (na(t - 0.12), na(t + 0.06));
        let d = 13.0 + 15.0 * (t * PI).sin();
        let barwa = if i % 2 == 0 { k } else { ciemniej(k, 0.08) };
        p.plama(&[b, (b.0 + s * d * 0.05, b.1 + d * 0.5), (b.0 + s * d * 0.4, b.1 + d), (c.0 + s * d * 0.3, c.1 + d * 0.5), c], barwa);
        p.plama(&[b, (b.0 + s * d * 0.5, b.1 - d * 0.38), (c.0 + s * d * 0.6, c.1 - d * 0.28), (c.0 + s * d * 0.5, c.1), c], barwa);
    }
    p.linia(&[a, na(0.33), na(0.66), koniec], 5.0, ciemniej(k, 0.18));
    p.linia(&[a, na(0.33), na(0.66), koniec], 2.2, jasniej(k, 0.35));
}

/// Czoło, jasne „okulary” wokół oczu i podbródek ary.
fn glowa_ary(p: &mut Plotno, [czolo, broda]: [u32; 2]) {
    p.plama(&[(8., 10.), (22., -14.), (26., -34.), (8., -56.), (-12., -34.), (-6., -14.)], czolo);
    for x in [-18.0, 34.0] {
        p.elipsa(x, 11.0, 21.0, 23.0, 0xFFF7E6);
    }
    p.elipsa(8.0, 47.0, 30.0, 15.0, broda);
}

const ZIELONA: Papuga = Papuga {
    futro: 0x55C462,
    lapki: 0xF7A277,
    skrzydla: NIEBIESKI,
    pokrywy: None,
    dziob: [0xFFB03B, 0xF0862B, 0xCA863B],
    woskowka: None,
    brzuch: [ZOLTY, 0xFFC23E, 0xE08A22],
    ogon: [(13.0, 45.0, NIEBIESKI), (-13.0, 41.0, ZOLTY), (-4.0, 50.0, CZERWIEN), (6.0, 43.0, 0x3FA950)],
    czub: &[(-52.0, 25.0, NIEBIESKI), (-28.0, 31.0, ZOLTY), (-4.0, 34.0, CZERWIEN)],
    glowa: |p| glowa_ary(p, [CZERWIEN, ZOLTY]),
    luski: 0x3FA950,
    kark: |p| p.plama(&[(-15., -60.), (15., -60.), (17., -36.), (9., -14.), (0., 2.), (-9., -14.), (-17., -36.)], CZERWIEN),
};
const CZERWONA: Papuga = Papuga {
    futro: 0xEE4B50,
    pokrywy: Some(ZOLTY),
    lapki: 0x8C8490,
    dziob: [0xFFEBCF, 0xE8C7A4, CZARNY],
    brzuch: [0xF7646A, 0xE8454E, 0xB02A3C],
    ogon: [(13.0, 45.0, NIEBIESKI), (-13.0, 41.0, 0xD93A44), (-4.0, 52.0, CZERWIEN), (6.0, 43.0, 0x57B6F5)],
    czub: &[(-46.0, 14.0, 0xD93A44), (-24.0, 17.0, CZERWIEN), (-2.0, 15.0, CZERWIEN)],
    glowa: |p| glowa_ary(p, [0xF7646A, 0xE8454E]),
    luski: 0xC2303F,
    kark: |p| piorka(p, (0.0, -26.0), 5, alfa(0xC2303F, 0.35)),
    ..ZIELONA
};
const ARARAUNA: Papuga = Papuga {
    futro: 0x3FA4EE,
    lapki: 0x7F7986,
    skrzydla: 0x2467C9,
    dziob: [0x5C5664, 0x35303C, 0x35303C],
    brzuch: [0xFFC93A, 0xFFB52E, 0xE08A22],
    ogon: [(13.0, 45.0, 0x2467C9), (-13.0, 41.0, 0xFFB52E), (-4.0, 52.0, NIEBIESKI), (6.0, 43.0, 0x57B6F5)],
    czub: &[(-46.0, 14.0, 0x3FA4EE), (-24.0, 17.0, 0x45BFA0), (-2.0, 15.0, 0x5CC96A)],
    luski: 0x2467C9,
    kark: |p| p.plama(&[(-30., -60.), (30., -60.), (26., -38.), (12., -30.), (0., -24.), (-12., -30.), (-26., -38.)], 0x5CC96A),
    glowa: |p| {
        glowa_ary(p, [0x5CC96A, CZARNY]);
        // Cienkie czarne piórka na białym policzku.
        for (x, s) in [(-31., -1.), (47., 1.)] {
            for i in 0..3 {
                let y = 20.0 + i as f32 * 5.0;
                p.linia(&[(x, y), (x - s * 9.0, y + 2.0)], 1.5, alfa(CZARNY, 0.7));
            }
        }
    },
    ..ZIELONA
};
const FALISTA: Papuga = Papuga {
    futro: 0x86D44B,
    lapki: 0xB9A5B4,
    skrzydla: 0x4B7058,
    dziob: [0xF0D27A, 0xD9A94A, 0xB98A3E],
    pokrywy: None,
    woskowka: Some(0x4E8FE8),
    brzuch: [0x9BE05C, 0x7CCB43, 0x5BA632],
    ogon: [(13.0, 45.0, 0x2C5FB8), (-13.0, 38.0, 0xFFE25C), (-4.0, 52.0, 0x3473D0), (6.0, 42.0, 0x3E9FB0)],
    czub: &[],
    luski: 0x4B5A3C,
    // Żółty kark w czarne fale, które przechodzą na plecy.
    kark: |p| {
        p.elipsa(0.0, 0.0, 70.0, 60.0, pion(10.0, 0xFFE760, 46.0, 0xA6D94E));
        for i in 0..7 {
            let y = -36.0 + i as f32 * 12.0;
            p.linia(&[(-60., y + 9.0), (-30., y + 1.0), (0., y - 2.0), (30., y + 1.0), (60., y + 9.0)], 2.8, 0x5A5148);
        }
    },
    glowa: |p| {
        const ZOLC: u32 = 0xFFE760;
        p.elipsa(0.0, 0.0, 70.0, 60.0, ZOLC);
        // Fale na ciemieniu i bokach, czysta żółta maska z przodu.
        for i in 0..6 {
            let r = 34.0 + i as f32 * 7.0;
            p.obrysuj(&elipsa(8.0, 22.0, r * 1.05, r).unwrap(), 2.6, 0x5A5148);
        }
        p.plama(&[(8., -28.), (32., -22.), (48., 2.), (46., 30.), (26., 50.), (8., 54.), (-10., 50.), (-30., 30.), (-32., 2.), (-16., -22.)], ZOLC);
        for (x, r) in [(-9., 3.2), (8., 3.6), (25., 3.2)] {
            p.elipsa(x, 42.0, r, r, 0x46404A);
        }
        for (x, k) in [(-20., 24.), (36., -24.)] {
            p.grupa(|p| {
                p.obroc(k, x, 36.0);
                p.elipsa(x, 36.0, 7.5, 4.6, 0x5B73E0);
            });
        }
    },
};
const KAKADU: Papuga = Papuga {
    futro: 0xFFFCF4,
    lapki: 0x8C8490,
    skrzydla: 0xFFF0B8,
    dziob: [0x625B69, 0x3B3641, 0x3B3641],
    pokrywy: None,
    woskowka: None,
    brzuch: [0xFFFFFF, 0xFFF6E2, 0xE8D3B4],
    ogon: [(13.0, 34.0, 0xF3E6D2), (-13.0, 32.0, 0xFFE98F), (-4.0, 37.0, 0xFFFFFF), (6.0, 33.0, 0xFFF3CF)],
    czub: &[(-92.0, 40.0, 0xFFBE1F), (-70.0, 45.0, 0xFFCB2C), (-48.0, 46.0, 0xFFD53A), (-26.0, 43.0, 0xFFDE4C), (-4.0, 36.0, 0xFFE469)],
    luski: 0xE8D3B4,
    kark: |p| piorka(p, (0.0, -26.0), 5, alfa(0xE8D3B4, 0.4)),
    glowa: |p| {
        for x in [-30.0, 46.0] {
            p.elipsa(x, 20.0, 17.0, 14.0, alfa(0xFFE469, 0.55));
        }
    },
};
const ZAKO: Papuga = Papuga {
    futro: 0x9AA2B4,
    lapki: 0x7C7886,
    skrzydla: 0x646C82,
    dziob: [0x5C5664, 0x35303C, 0x35303C],
    pokrywy: None,
    woskowka: None,
    brzuch: [0xBEC4D0, 0xA9B0C0, 0x6B7389],
    ogon: [(13.0, 32.0, 0xC92F3D), (-13.0, 30.0, 0xD93A44), (-4.0, 35.0, 0xF04450), (6.0, 31.0, 0xE23D49)],
    czub: &[],
    luski: 0xD5DAE4,
    kark: |p| piorka(p, (0.0, -34.0), 6, alfa(0xE4E7EE, 0.6)),
    glowa: |p| {
        for x in [-18.0, 34.0] {
            p.elipsa(x, 9.0, 21.0, 21.0, 0xF6F4F2);
        }
        // Jasne brzegi piórek na czole.
        for (y, n) in [(-33., 3), (-23., 4), (-13., 1)] {
            for i in 0..n {
                let x = 8.0 + (i as f32 - (n - 1) as f32 / 2.0) * 14.0;
                p.linia(&[(x - 5.0, y - 2.0), (x, y + 2.0), (x + 5.0, y - 2.0)], 2.2, alfa(0xE4E7EE, 0.75));
            }
        }
    },
};

pub const ODMIANY: &[super::Odmiana] = &[
    ("Ara zielona", &ZIELONA),
    ("Ara czerwona", &CZERWONA),
    ("Ararauna", &ARARAUNA),
    ("Falista", &FALISTA),
    ("Kakadu", &KAKADU),
    ("Żako", &ZAKO),
];

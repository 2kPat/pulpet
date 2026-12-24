//! Śnieg, który się zbiera: na dole ekranu, na górnych krawędziach okien i pod górną krawędzią ekranu,
//! gdy okno jest zmaksymalizowane. Tu są liczby i obraz; okna Windows prowadzi `okna.rs`.
use crate::{plotno::*, snieg::sniezka};
use tiny_skia::{Pixmap, PremultipliedColorU8, Transform};

/// Szerokość jednej kolumny śniegu w pikselach.
const KOLUMNA: f32 = 8.0;
/// Co ile sekund przyrasta: połowa docelowej grubości zbiera się w nieco ponad minutę.
const CZAS: f32 = 110.0;
/// Tyle szybkich zawrotów okna strąca z niego śnieg.
const DO_STRZASNIECIA: f32 = 2.6;
/// Na powiększonym oknie śnieg na dole jest tyle razy niższy.
const NISKO: f32 = 0.4;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Rodzaj {
    Dol,
    Okno,
    /// Zwisa z górnej krawędzi zmaksymalizowanego okna; nie zabiera kliknięć.
    Nawis,
}
struct Grudka {
    p: P,
    v: P,
    r: f32,
}
pub struct Warstwa {
    /// Uchwyt okna, na którym leży; monitory mają numery ujemne.
    pub id: isize,
    pub rodzaj: Rodzaj,
    pub x0: f32,
    pub x1: f32,
    /// Linia, na której śnieg leży (albo z której zwisa).
    pub y: f32,
    h: Vec<f32>,
    maks: f32,
    dpi: f32,
    /// Trzeba narysować od nowa.
    pub zmiana: bool,
    przybylo: f32,
    /// Na każdej osi: w którą stronę okno jedzie i ile już tak przejechało.
    ruch: [P; 2],
    /// Świeże zawroty okna; po kilku śnieg się zsuwa.
    nawroty: f32,
    grudki: Vec<Grudka>,
    spada: f32,
    nisko: bool,
    /// Leży na oknie, którego nie widać: zwierzak tam nie chodzi.
    pub zaslonieta: bool,
}
impl Warstwa {
    pub fn nowa(id: isize, rodzaj: Rodzaj, x0: f32, x1: f32, y: f32, dpi: f32) -> Self {
        let maks = dpi * match rodzaj { Rodzaj::Dol => 26.0, Rodzaj::Okno => 15.0, Rodzaj::Nawis => 9.0 };
        let n = ((x1 - x0) / KOLUMNA).ceil().max(1.0) as usize + 1;
        Warstwa { id, rodzaj, x0, x1, y, h: vec![0.0; n], maks, dpi, zmiana: false, przybylo: 0.0, ruch: [(0.0, 0.0); 2], nawroty: 0.0, grudki: vec![], spada: 0.0, nisko: false, zaslonieta: false }
    }
    /// Docelowa grubość kolumny: łagodne fale, a przy brzegach okna śnieg się zaokrągla.
    fn granica(&self, i: usize) -> f32 {
        let x = i as f32 * KOLUMNA / self.dpi + (self.id.rem_euclid(97)) as f32 * 13.0;
        let fale = 0.68 + 0.17 * (x * 0.013).sin() + 0.1 * (x * 0.041 + 1.3).sin() + 0.05 * (x * 0.11).sin();
        let brzeg = if self.rodzaj == Rodzaj::Okno {
            let od_brzegu = (i.min(self.h.len() - 1 - i)) as f32 * KOLUMNA / (26.0 * self.dpi);
            od_brzegu.min(1.0).sqrt()
        } else {
            1.0
        };
        // Tu i tam sopel.
        let sopel = if self.rodzaj == Rodzaj::Nawis { (x * 0.057).sin().max(0.0).powi(12) * 1.3 } else { 0.0 };
        self.maks * (fale * brzeg + sopel)
    }
    pub fn niech_bedzie_nisko(&mut self, nisko: bool) {
        if self.nisko != nisko {
            self.nisko = nisko;
            self.maks *= if nisko { NISKO } else { 1.0 / NISKO };
            self.zmiana = true;
            for i in 0..self.h.len() {
                self.h[i] = self.h[i].min(self.granica(i));
            }
        }
    }
    pub fn rosnij(&mut self, dt: f32) {
        if self.spada > 0.0 {
            return;
        }
        let k = 1.0 - (-dt / CZAS).exp();
        let mut najwiecej = 0.0f32;
        for i in 0..self.h.len() {
            let d = (self.granica(i) - self.h[i]) * k;
            self.h[i] += d;
            najwiecej = najwiecej.max(d);
        }
        self.przybylo += najwiecej;
        if self.przybylo > 0.5 {
            self.przybylo = 0.0;
            self.zmiana = true;
        }
    }
    fn kolumny(&self, x: f32, promien: f32) -> std::ops::Range<usize> {
        let n = |x: f32| ((x - self.x0) / KOLUMNA).round().clamp(0.0, self.h.len() as f32) as usize;
        n(x - promien)..n(x + promien)
    }
    pub fn grubosc(&self, x: f32) -> f32 {
        let q = &self.h[self.kolumny(x, KOLUMNA)];
        q.iter().sum::<f32>() / q.len().max(1) as f32
    }
    /// Grubość w tym miejscu jako część największej możliwej.
    pub fn pelnosc(&self, x: f32) -> f32 {
        self.grubosc(x) / self.maks
    }
    /// Średnia grubość jako część największej możliwej.
    pub fn srednia(&self) -> f32 {
        self.h.iter().sum::<f32>() / (self.h.len() as f32 * self.maks)
    }
    /// Czy leży tu dość śniegu, żeby zwierzak miał z czego toczyć kulę.
    pub fn do_toczenia(&self) -> bool {
        self.rodzaj != Rodzaj::Nawis && self.spada <= 0.0 && self.srednia() > 0.22
    }
    /// Zgarnia śnieg wokół `x`; zwraca, ile go było (w pikselach grubości).
    pub fn kop(&mut self, x: f32, promien: f32) -> f32 {
        let zakres = self.kolumny(x, promien);
        let mut zebrane = 0.0;
        for i in zakres {
            let d = ((self.x0 + i as f32 * KOLUMNA - x) / promien).abs().min(1.0);
            let bierze = self.h[i] * (1.0 - d * d);
            self.h[i] -= bierze;
            zebrane += bierze;
        }
        self.zmiana |= zebrane > 0.5;
        zebrane
    }
    fn dosyp(&mut self, x0: f32, x1: f32, ile: f32) {
        for i in self.kolumny((x0 + x1) / 2.0, (x1 - x0) / 2.0) {
            self.h[i] = (self.h[i] + ile).min(self.maks * 1.5);
        }
        self.zmiana = true;
    }
    /// Okno się przesunęło: śnieg jedzie razem z nim, a po porządnym szarpaniu spada.
    /// Liczą się szybkie zawroty, spokojne przesuwanie niczego nie zrzuca.
    pub fn przesun(&mut self, dx: f32, dy: f32, dt: f32) {
        self.x0 += dx;
        self.x1 += dx;
        self.y += dy;
        self.nawroty = (self.nawroty - 1.1 * dt).max(0.0);
        for (os, d) in self.ruch.iter_mut().zip([dx, dy]) {
            if d * os.0 >= 0.0 {
                os.1 += d.abs();
            } else {
                self.nawroty += (os.1 > 40.0 * self.dpi) as u8 as f32;
                os.1 = d.abs();
            }
            if d != 0.0 {
                os.0 = d.signum();
            }
        }
        if self.nawroty > DO_STRZASNIECIA {
            self.zrzuc();
        }
    }
    pub fn zrzuc(&mut self) {
        if self.spada > 0.0 || self.rodzaj == Rodzaj::Dol {
            return;
        }
        self.spada = 0.001;
        let mut x = self.x0;
        while x < self.x1 {
            let g = self.grubosc(x);
            if g > 1.0 {
                let r = (g * 0.5 + 1.5) * (0.7 + 0.6 * fastrand::f32());
                self.grudki.push(Grudka { p: (x - self.x0, 0.0), v: ((fastrand::f32() - 0.5) * 160.0, -40.0 * fastrand::f32()), r });
            }
            x += (g * 0.8).max(5.0) * self.dpi.min(1.5);
        }
        self.h.fill(0.0);
    }
    pub fn spada(&self) -> bool {
        self.spada > 0.0
    }
    /// Zwraca false, gdy wszystko już spadło i warstwa jest do wyrzucenia.
    pub fn krok_spadania(&mut self, dt: f32) -> bool {
        if self.spada > 0.0 {
            self.spada += dt;
            for g in &mut self.grudki {
                g.v.1 += 900.0 * self.dpi * dt;
                g.p.0 += g.v.0 * dt;
                g.p.1 += g.v.1 * dt;
            }
            self.zmiana = true;
        }
        self.spada < 0.85
    }
    /// Obraz i miejsce jego lewego górnego rogu.
    pub fn rysuj(&self) -> (Pixmap, P) {
        let w = ((self.x1 - self.x0).round() as u32).max(1);
        if self.spada > 0.0 {
            let mut pm = Pixmap::new(w, (340.0 * self.dpi) as u32).unwrap();
            let gora = 20.0 * self.dpi;
            let znika = (1.0 - (self.spada - 0.4).max(0.0) / 0.45).clamp(0.0, 1.0);
            let mut p = Plotno::nowe(&mut pm, Transform::identity());
            for g in &self.grudki {
                p.elipsa(g.p.0, g.p.1 + gora, g.r, g.r * 0.92, alfa(0xC4D9EA, znika));
                p.elipsa(g.p.0, g.p.1 + gora - g.r * 0.12, g.r * 0.86, g.r * 0.78, alfa(0xFFFFFF, znika));
            }
            return (pm, (self.x0, self.y - gora));
        }
        let najw = self.h.iter().copied().fold(0.0, f32::max);
        let wys = (najw.ceil() as u32 + 1).max(2);
        let mut pm = Pixmap::new(w, wys).unwrap();
        let piksele = pm.pixels_mut();
        for x in 0..w as usize {
            let k = x as f32 / KOLUMNA;
            let (i, f) = (k as usize, k.fract());
            let f = f * f * (3.0 - 2.0 * f);
            let h = lerp(self.h[i.min(self.h.len() - 1)], self.h[(i + 1).min(self.h.len() - 1)], f);
            for od_podloza in 0..h.ceil() as usize {
                let kryje = (h - od_podloza as f32).clamp(0.0, 1.0);
                let glebokosc = h - od_podloza as f32;
                // Niebieskawy brzeg trzyma śnieg widocznym także na białych stronach.
                let c = if glebokosc < 1.6 * self.dpi { [0xB4u8, 0xCF, 0xE4] } else {
                    let t = ((glebokosc - 2.0) / self.maks).clamp(0.0, 1.0);
                    [255 - (t * 38.0) as u8, 255 - (t * 24.0) as u8, 255 - (t * 11.0) as u8]
                };
                let y = if self.rodzaj == Rodzaj::Nawis { od_podloza } else { wys as usize - 1 - od_podloza };
                let m = |v: u8| (v as f32 * kryje) as u8;
                piksele[y * w as usize + x] = PremultipliedColorU8::from_rgba(m(c[0]), m(c[1]), m(c[2]), m(255)).unwrap();
            }
        }
        let y = if self.rodzaj == Rodzaj::Nawis { self.y } else { self.y - wys as f32 };
        (pm, (self.x0, y))
    }
}

/// Śnieg strząśnięty z okna dosypuje się do tego na dole.
pub fn dosyp_na_dole(warstwy: &mut [Warstwa], x0: f32, x1: f32) {
    if let Some(d) = warstwy.iter_mut().find(|d| d.rodzaj == Rodzaj::Dol && d.x0 < x1 && d.x1 > x0) {
        d.dosyp(x0, x1, 3.0 * d.dpi);
    }
}

/// Kula śnieżna dowolnej wielkości na własnym płótnie.
pub fn kula(s: f32, skala: f32, obrot: f32, rozprysk: f32) -> Pixmap {
    let bok = ((64.0 * s * skala).round() as u32).max(8);
    let mut pm = Pixmap::new(bok, bok).unwrap();
    let mut p = Plotno::nowe(&mut pm, Transform::from_scale(s * skala, s * skala));
    p.przesun(32.0, 32.0);
    p.obroc(obrot, 0.0, 6.0);
    sniezka(&mut p, rozprysk);
    pm
}

#[cfg(test)]
mod testy {
    use super::*;
    #[test]
    fn na_powiekszonym_oknie_jest_nizszy() {
        let mut w = Warstwa::nowa(-1, Rodzaj::Dol, 0.0, 1920.0, 1000.0, 1.0);
        w.rosnij(400.0);
        let (gruby, czesc) = (w.grubosc(900.0), w.srednia());
        w.niech_bedzie_nisko(true);
        assert!(w.grubosc(900.0) < gruby * 0.45 && w.grubosc(900.0) < 12.0);
        assert!((w.srednia() - czesc).abs() < 0.05 && w.do_toczenia());
        w.niech_bedzie_nisko(false);
        w.rosnij(400.0);
        assert!(w.grubosc(900.0) > gruby * 0.9);
    }
    fn okno() -> Warstwa {
        let mut w = Warstwa::nowa(7, Rodzaj::Okno, 100.0, 900.0, 300.0, 1.0);
        w.rosnij(400.0);
        w
    }
    #[test]
    fn zbiera_sie_i_daje_sie_zgarnac() {
        let mut w = okno();
        let g = w.grubosc(500.0);
        assert!(g > 6.0 && g < 16.0, "{g}");
        assert!(w.do_toczenia());
        assert!(w.kop(500.0, 30.0) > 10.0);
        assert!(w.grubosc(500.0) < g * 0.3 && w.grubosc(700.0) > 5.0);
    }
    #[test]
    fn spada_po_potrzasnieciu_ale_nie_po_przesunieciu() {
        let mut w = okno();
        for i in 0..60 {
            w.przesun(if i < 30 { i as f32 } else { 60.0 - i as f32 }, 2.0, 0.016);
        }
        assert!(!w.spada(), "zwykłe przesuwanie");
        for i in 0..40 {
            w.przesun(if i % 12 < 6 { 25.0 } else { -25.0 }, 0.0, 0.016);
        }
        assert!(w.spada(), "potrząsanie");
        while w.krok_spadania(0.016) {
            w.rysuj();
        }
    }
}

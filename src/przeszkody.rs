//! Narysowane kreski są dla zwierzaka prawdziwe: nie przechodzi przez nie, tylko na nie wskakuje, a zamknięty w kółku siedzi w pułapce.
//! Moduł jest częścią silnika (widzi jego prywatne pola).
use super::{zabawy::plynnie, *};
use crate::{
    ptak::gorka,
    rysunek::{Robi, Rysunek},
};

/// Po tylu sekundach w pułapce sam wychodzi górą.
const DOSC_CZEKANIA: f32 = 75.0;
/// Wnętrze większe niż ta część ekranu to już nie pułapka, tylko podział pulpitu.
const NAJWIEKSZA: f32 = 0.3;
/// Ciało zwierzaka, przez które nie może przejść kreska: połowa szerokości oraz od i do jakiej wysokości nad łapkami.
const POL: f32 = 28.0;
const WYS: P = (4.0, 160.0);

/// Kratka na cały ekran: gdzie są kreski, a gdzie da się dojść od zwierzaka.
struct Kratka {
    od: P,
    bok: f32,
    w: usize,
    h: usize,
    pole: Vec<u8>,
}
const WOLNE: u8 = 0;
const SCIANA: u8 = 1;
const WNETRZE: u8 = 2;
impl Kratka {
    fn nr(&self, p: P) -> Option<usize> {
        let (i, j) = ((p.0 - self.od.0) / self.bok, (p.1 - self.od.1) / self.bok);
        (i >= 0.0 && j >= 0.0 && (i as usize) < self.w && (j as usize) < self.h).then(|| j as usize * self.w + i as usize)
    }
    fn co(&self, p: P) -> u8 {
        self.nr(p).map_or(SCIANA, |n| self.pole[n])
    }
    /// Zalewa od punktu; krawędź ekranu też zamyka. `None`, gdy rozlało się na zbyt duży kawałek ekranu.
    fn zalej(&mut self, start: P) -> Option<(P, P)> {
        let n = self.nr(start).filter(|n| self.pole[*n] == WOLNE)?;
        self.pole[n] = WNETRZE;
        let (mut stos, dosc) = (vec![n], (self.pole.len() as f32 * NAJWIEKSZA) as usize);
        let (mut ile, mut a, mut b) = (0, (usize::MAX, usize::MAX), (0, 0));
        while let Some(n) = stos.pop() {
            ile += 1;
            if ile > dosc {
                return None;
            }
            let (i, j) = (n % self.w, n / self.w);
            (a, b) = ((a.0.min(i), a.1.min(j)), (b.0.max(i), b.1.max(j)));
            for (jest, m) in [(i > 0, n.wrapping_sub(1)), (i + 1 < self.w, n + 1), (j > 0, n.wrapping_sub(self.w)), (j + 1 < self.h, n + self.w)] {
                if jest && self.pole[m] == WOLNE {
                    self.pole[m] = WNETRZE;
                    stos.push(m);
                }
            }
        }
        let p = |q: (usize, usize)| (self.od.0 + q.0 as f32 * self.bok, self.od.1 + q.1 as f32 * self.bok);
        Some((p(a), p((b.0 + 1, b.1 + 1))))
    }
}

pub(super) struct Pulapka {
    k: Kratka,
    etap: u8,
    t: f32,
    razem: f32,
    odbicia: u32,
    od_prosby: f32,
}
/// Wskakiwanie na kreskę i zeskakiwanie po drugiej stronie.
pub(super) struct Przeskok {
    droga: Vec<P>,
    etap: usize,
    t: f32,
    /// Numer punktu, na którym chwilę stoi: wierzch kreski.
    szczyt: usize,
    /// Zostaje na kresce i siada.
    siada: bool,
    /// Co mówi po wylądowaniu po drugiej stronie.
    potem: Option<&'static str>,
}
/// Siedzi na kresce: miejsce i oba zejścia.
type NaGorze = (P, [P; 2]);

#[derive(Default)]
pub struct Przeszkody {
    /// Rysunki, które narysowano przy drugim zwierzaku.
    pub obce: Vec<Rysunek>,
    pub(super) pulapka: Option<Pulapka>,
    pub(super) przeskok: Option<Przeskok>,
    na_gorze: Option<NaGorze>,
    /// Ktoś wyjął go z pułapki ręką.
    pub(super) wyjety: bool,
    /// Za ile sekund znów wolno skomentować kreskę na drodze.
    za_komentarz: f32,
    /// Co powie za chwilę: najpierw widać, co się stało, a potem dymek.
    za_chwile: Option<(f32, &'static str)>,
    /// Ile sekund zostało z susa nad kreską, gdy za czymś biegnie.
    sus: f32,
}

impl Silnik {
    fn stojace(&self) -> impl Iterator<Item = &Rysunek> {
        self.malowanie.rysunki.iter().chain(&self.przeszkody.obce).filter(|r| r.stoi())
    }
    pub fn w_pulapce(&self) -> bool {
        self.przeszkody.pulapka.is_some()
    }
    pub(super) fn krok_przeszkod(&mut self, dt: f32) {
        self.przeszkody.za_komentarz -= dt;
        if let Some((t, co)) = &mut self.przeszkody.za_chwile {
            *t -= dt;
            if *t <= 0.0 {
                let co = *co;
                self.przeszkody.za_chwile = None;
                self.powiedz_o_rysunku(co);
            }
        }
    }

    /// Po każdym ruchu: z kółka nie wybiegnie za laserem ani za piłką, a wolny przeskakuje nad kreską, zamiast przez nią przebiec.
    pub(super) fn pilnuj_kresek(&mut self, przed: P, dt: f32) {
        const SUS: f32 = 0.5;
        if self.przeszkody.sus > 0.0 {
            self.przeszkody.sus -= dt;
            self.reszta.lot = 78.0 * (PI * (self.przeszkody.sus / SUS).clamp(0.0, 1.0)).sin();
        }
        if self.trzymany() || self.w_domku() || self.stojace().next().is_none() {
            return;
        }
        if let Some(p) = &self.przeszkody.pulapka {
            let w_srodku = |q: P| p.k.co((q.0, q.1 - 60.0 * self.s)) == WNETRZE;
            if w_srodku(przed) && !w_srodku((self.x, self.y)) {
                (self.x, self.y) = przed;
                self.v = (0.0, 0.0);
            }
        } else if self.przeszkody.sus <= 0.0 && !self.w_locie && matches!(self.stan, Stan::Laser | Stan::Zabawa | Stan::TrzymaKursor { .. } | Stan::Toczy { .. }) {
            let v = ((self.x - przed.0) / dt.max(0.001), (self.y - przed.1) / dt.max(0.001));
            let cel = (self.x + 0.4 * v.0, self.y + 0.4 * v.1);
            if v.0.hypot(v.1) > 70.0 * self.s && self.na_drodze(cel, Po::Rysunek(u32::MAX)).is_some() {
                self.przeszkody.sus = SUS;
                self.sluch.przy_okazji("skok");
            }
        }
    }

    // ---------- Pułapka ----------
    fn zamkniety(&self) -> Option<Kratka> {
        let (e, s, (x, y)) = (self.ekran_przy((self.x, self.y)), self.s, (self.x, self.y));
        // We własnym domku i w aucie jest z własnej woli.
        let u_siebie = |r: &Rysunek| matches!(r.robi(), Some(Robi::Wchodzi | Robi::Jedzie)) && self.w_srodku(r);
        if self.stojace().next().is_none() || self.stojace().any(u_siebie) {
            return None;
        }
        let bok = 8.0 * (s / 0.625).clamp(0.7, 2.0);
        let (w, h) = (((e.x1 - e.x0) / bok).ceil() as usize, ((e.y1 - e.y0) / bok).ceil() as usize);
        let mut k = Kratka { od: (e.x0, e.y0), bok, w, h, pole: vec![WOLNE; w * h] };
        for r in self.stojace() {
            for kr in r.na_ekranie() {
                let mut stawiaj = |p: P| {
                    // Ściana grubości trzech pól: mała szpara w kółku nie wypuszcza.
                    for (dx, dy) in [(0.0, 0.0), (-1.0, 0.0), (1.0, 0.0), (0.0, -1.0), (0.0, 1.0)] {
                        if let Some(n) = k.nr((p.0 + dx * bok, p.1 + dy * bok)) {
                            k.pole[n] = SCIANA;
                        }
                    }
                };
                stawiaj(kr.p[0]);
                for o in kr.p.windows(2) {
                    let n = (odl(o[0], o[1]) / (bok * 0.5)).ceil().max(1.0);
                    for i in 1..=n as usize {
                        stawiaj((lerp(o[0].0, o[1].0, i as f32 / n), lerp(o[0].1, o[1].1, i as f32 / n)));
                    }
                }
            }
        }
        let start = [(0.0, -60.0), (0.0, -90.0), (-22.0, -60.0), (22.0, -60.0), (0.0, -35.0)].iter().map(|d| (x + d.0 * s, y + d.1 * s)).find(|p| k.co(*p) == WOLNE)?;
        let (a, b) = k.zalej(start)?;
        // Kółko na samym brzuchu albo okulary na nosie to jeszcze nie pułapka.
        (a.0 < x - 26.0 * s && b.0 > x + 26.0 * s && a.1 < y - 105.0 * s && b.1 > y - 25.0 * s).then_some(k)
    }
    /// Wywoływane, gdy przybyło kresek, ubyło ich albo zmieniły miejsce.
    pub fn kreski_zmienione(&mut self) {
        let byl = self.w_pulapce();
        if self.trzymany() || self.w_domku() || self.ust.ukryty && !byl || self.stan == Stan::Rysunek && !byl {
            return;
        }
        // Siedział na kresce, której już nie ma: spada.
        if let Some((tu, _)) = self.przeszkody.na_gorze
            && self.stan == Stan::Siedzi
            && odl(tu, (self.x, self.y)) < 6.0
            && self.stojace().all(|r| r.odleglosc(tu) > 9.0)
        {
            self.przeszkody.na_gorze = None;
            self.v = (0.0, 0.0);
            self.zacznij(Stan::Laduje, 0.8);
        }
        match self.zamkniety() {
            Some(k) if byl => self.przeszkody.pulapka.as_mut().unwrap().k = k,
            Some(k) => {
                self.przeszkody.pulapka = Some(Pulapka { k, etap: 0, t: 0.0, razem: 0.0, odbicia: 0, od_prosby: 0.0 });
                self.zostaw_kursor();
                self.zacznij(Stan::Pulapka, f32::MAX);
                self.powiedz_o_rysunku("uwieziony");
                self.sluch.dodaj("ojej");
            }
            None if byl => self.uwolniony(),
            None => {}
        }
    }
    /// Puszczony z ręki w kółko znów jest w pułapce, a puszczony obok się cieszy.
    pub(super) fn po_ladowaniu(&mut self) {
        let wyjety = std::mem::take(&mut self.przeszkody.wyjety);
        self.kreski_zmienione();
        if wyjety && !self.w_pulapce() {
            self.uwolniony();
        }
    }
    fn uwolniony(&mut self) {
        self.przeszkody.pulapka = None;
        if self.ust.ukryty {
            return self.zacznij(Stan::Siedzi, 1.0);
        }
        self.zacznij(Stan::Trik(Trik::Podskoki), 1.5);
        self.poza.radosc = 1.0;
        self.dymek.take_if(|d| !d.wazny);
        self.przeszkody.za_chwile = Some((0.5, "wolny"));
        self.serca();
    }
    /// Po głaskaniu albo jedzeniu dalej siedzi w kółku.
    pub(super) fn wroc_do_pulapki(&mut self) -> bool {
        let Some(p) = &self.przeszkody.pulapka else { return false };
        if p.k.co((self.x, self.y - 60.0 * self.s)) != WNETRZE {
            self.przeszkody.pulapka = None;
            return false;
        }
        self.zacznij(Stan::Pulapka, f32::MAX);
        true
    }
    /// Rysunek, w którym siedzi, ktoś przesuwa razem z nim.
    pub(super) fn wez_ze_soba(&mut self, (a, b): (P, P), d: P) {
        let w_srodku = self.x > a.0 && self.x < b.0 && self.y - 50.0 * self.s > a.1 && self.y - 50.0 * self.s < b.1;
        if let Some(p) = self.przeszkody.pulapka.as_mut().filter(|_| w_srodku) {
            p.k.od = (p.k.od.0 + d.0, p.k.od.1 + d.1);
            (self.x, self.y) = (self.x + d.0, self.y + d.1);
        }
    }

    pub(super) fn krok_pulapki(&mut self, dt: f32, c: &mut Cele) -> P {
        let Some(mut p) = self.przeszkody.pulapka.take() else {
            self.zacznij(Stan::Siedzi, 1.0);
            return (0.0, 0.0);
        };
        p.t += dt;
        p.razem += dt;
        p.od_prosby += dt;
        let v = self.siedzi_w_pulapce(&mut p, c);
        if self.stan == Stan::Pulapka {
            self.przeszkody.pulapka = Some(p);
        }
        v
    }
    fn siedzi_w_pulapce(&mut self, p: &mut Pulapka, c: &mut Cele) -> P {
        const STOI: P = (0.0, 0.0);
        let (t, s) = (p.t, self.s);
        let dalej = |p: &mut Pulapka, etap: u8| (p.etap, p.t) = (etap, 0.0);
        c.smutek = 0.35;
        // Dokąd może dojść, żeby nie wejść brzuchem w kreskę.
        let y = self.y - 45.0 * s;
        let zasieg = |n: f32| {
            let mut x = self.x;
            while p.k.co((x + n * p.k.bok, y)) == WNETRZE {
                x += n * p.k.bok;
            }
            x - n * 50.0 * s
        };
        let (l, pr) = (zasieg(-1.0), zasieg(1.0));
        let ciasno = pr - l < 16.0 * s;
        match p.etap {
            // Podskok ze zdziwienia i rozglądanie się na boki.
            0 => {
                let k = (t / 0.55).min(1.0);
                let sy = 1.0 - 0.14 * gorka(t, 0.0, 0.2) + 0.08 * gorka(t, 0.14, 0.5) - 0.12 * gorka(t, 0.5, 0.72);
                self.uklad = Uklad { lot: 30.0 * gorka(k, 0.25, 0.95), sy, sx: 1.0 / sy, ..Default::default() };
                c.patrz = if t > 0.8 { ((t * 5.0).sin(), -0.1) } else { (0.0, -0.4) };
                if t > 2.4 {
                    dalej(p, if ciasno { 3 } else { 1 });
                }
                STOI
            }
            // Idzie sprawdzić, czy z tej strony jest wyjście.
            1 => {
                let cel = if self.kier > 0.0 { pr } else { l };
                let d = cel - self.x;
                c.patrz = (0.7, 0.0);
                if d * self.kier < 4.0 * s || t > 8.0 {
                    dalej(p, 2);
                    return STOI;
                }
                (self.kier * (d.abs() * 5.0).clamp(26.0 * s, 170.0 * s * self.g.tempo.max(0.6)), 0.0)
            }
            // Stuka łebkiem w kreskę, odskakuje i zawraca.
            2 => {
                self.v = (0.0, 0.0);
                let u = gorka(t, 0.1, 0.42);
                self.uklad = Uklad { dx: self.kier * (18.0 * u - 6.0 * gorka(t, 0.0, 0.16)), sx: 1.0 - 0.1 * gorka(t, 0.2, 0.36), sy: 1.0 + 0.07 * gorka(t, 0.2, 0.36), obrot: self.kier * 5.0 * u, ..Default::default() };
                c.zlosc = 0.4 * (p.odbicia % 3 == 2) as u8 as f32;
                if p.od_prosby.is_finite() && t > 0.24 && t - 0.24 < 0.05 && self.czastki.iter().all(|k| k.znak != Znak::Gwiazdka) {
                    self.znak(Znak::Gwiazdka, OS + 80.0 * self.kier, 70.0);
                    self.sluch.przy_okazji("tup");
                }
                if t > 0.75 {
                    p.odbicia += 1;
                    self.kier = -self.kier;
                    dalej(p, if p.odbicia % 2 == 0 { 3 } else { 1 });
                }
                STOI
            }
            // Siada i patrzy na właściciela wielkimi oczami.
            _ => {
                (c.siad, c.smutek) = (1.0, 0.75 * plynnie(t, 0.3, 1.0));
                if t > 1.0 && p.od_prosby > 13.0 && self.dymek.is_none() && !self.malowanie.w_reku {
                    p.od_prosby = 0.0;
                    self.powiedz_o_rysunku("prosi");
                }
                if p.razem > DOSC_CZEKANIA && !self.malowanie.kartka && self.dymek.is_none() {
                    self.wychodzi_gora(p);
                } else if t > if ciasno { 9.0 } else { 6.5 } {
                    dalej(p, if ciasno { 3 } else { 1 });
                }
                STOI
            }
        }
    }
    /// Znudzony wspina się na kreskę i zeskakuje na zewnątrz.
    fn wychodzi_gora(&mut self, p: &Pulapka) {
        let (s, y) = (self.s, self.y - 45.0 * self.s);
        let na_zewnatrz = |n: f32| {
            let mut x = self.x;
            while p.k.nr((x, y)).is_some() && p.k.co((x, y)) != WOLNE {
                x += n * p.k.bok;
            }
            (x + n * 48.0 * s, self.y)
        };
        let miesci = |q: &P| odl(self.w_ekranie(*q), *q) < 2.0;
        let mut strony = [na_zewnatrz(-1.0), na_zewnatrz(1.0)];
        strony.sort_by(|a, b| (a.0 - self.x).abs().total_cmp(&(b.0 - self.x).abs()));
        // Kółko od krawędzi do krawędzi: zostaje wyjście prosto w górę.
        let gora = self.szczyt(self.x - 30.0 * s, self.x + 30.0 * s, None).unwrap_or((self.x, self.y));
        let za = strony.into_iter().find(miesci).unwrap_or((self.x, gora.1 - 30.0 * s));
        let szczyt = self.szczyt(self.x.min(za.0) - 8.0, self.x.max(za.0) + 8.0, None).unwrap_or(gora);
        self.zacznij(Stan::Idzie { cel: self.w_ekranie(za), bieg: false, po: Po::Nic }, 20.0);
        self.przeszkody.przeskok = Some(Przeskok { potem: Some("sam_wyszedl"), ..self.skok_przez(&[szczyt], za, false) });
    }

    // ---------- Kreska na drodze ----------
    /// Najwyższy punkt kresek w pasie od `a` do `b`; `id` ogranicza do jednego rysunku.
    fn szczyt(&self, a: f32, b: f32, id: Option<u32>) -> Option<P> {
        self.stojace().filter(|r| id.is_none_or(|i| r.id == i)).filter_map(|r| r.szczyt(a - r.x, b - r.x).map(|p| (p.0 + r.x, p.1 + r.y))).min_by(|a, b| a.1.total_cmp(&b.1))
    }
    fn skok_przez(&self, wierzch: &[P], za: P, siada: bool) -> Przeskok {
        let (mut droga, pierwszy) = (vec![(self.x, self.y)], wierzch[0]);
        // Na wysoką kreskę wspina się kilkoma susami, trzymając się jej.
        let n = ((self.y - pierwszy.1) / (170.0 * self.s)).floor().max(0.0) as i32;
        droga.extend((1..=n).map(|i| (pierwszy.0, lerp(self.y, pierwszy.1, i as f32 / (n + 1) as f32))));
        droga.extend(wierzch.iter().map(|p| self.w_ekranie(*p)));
        droga.push(self.w_ekranie(za));
        Przeskok { szczyt: droga.len() - 2, droga, etap: 0, t: 0.0, siada, potem: None }
    }
    /// Pierwsze i ostatnie zetknięcie z rysunkiem, który stoi na drodze do celu.
    fn na_drodze(&self, cel: P, po: Po) -> Option<(f32, f32, &Rysunek)> {
        let d = odl(cel, (self.x, self.y));
        if d < 1.0 {
            return None;
        }
        let (s, k) = (self.s, ((cel.0 - self.x) / d, (cel.1 - self.y) / d));
        let widzi = 8.0 * s + 0.13 * self.v.0.hypot(self.v.1);
        // Do tego rysunku idzie, a z domku i z auta wychodzi przez drzwi.
        let omija = |r: &Rysunek| {
            let swoj = self.malowanie.rysunki.iter().any(|m| std::ptr::eq(m, r));
            po == Po::Rysunek(r.id) && swoj || matches!(r.robi(), Some(Robi::Wchodzi | Robi::Jedzie | Robi::Chowa)) && self.w_srodku(r)
        };
        self.stojace().filter(|r| !omija(r)).filter_map(|r| {
            let (a, b) = r.zamiata((self.x, self.y), k, d, POL * s, (WYS.0 * s, WYS.1 * s))?;
            (a <= widzi).then_some((a, b, r))
        }).min_by(|a, b| a.0.total_cmp(&b.0))
    }
    fn w_srodku(&self, r: &Rysunek) -> bool {
        (self.x - r.x).abs() < r.pol.0 && (self.y - 50.0 * self.s - r.y).abs() < r.pol.1
    }
    /// Miejsce na spacer: kreska nie może tam przechodzić przez zwierzaka, a stanąć na niej, zamiast tuż nad nią, jest ładniej.
    pub(super) fn wolne_miejsce(&self, p: P) -> Option<P> {
        let s = self.s;
        if self.stojace().any(|r| r.zamiata(p, (0.0, 1.0), 0.0, POL * s, (WYS.0 * s, WYS.1 * s)).is_some() || r.zamiata(p, (0.0, -1.0), 0.0, POL * s, (WYS.0 * s, WYS.1 * s)).is_some()) {
            return None;
        }
        let pod = self.stojace().filter_map(|r| r.szczyt(p.0 - 10.0 * s - r.x, p.0 + 10.0 * s - r.x).map(|q| q.1 + r.y)).filter(|y| (p.1..p.1 + 70.0 * s).contains(y)).min_by(f32::total_cmp);
        Some((p.0, pod.unwrap_or(p.1)))
    }
    /// Najbliższe takie miejsce, gdy ktoś woła go akurat pod kreskę.
    pub(super) fn obok_kresek(&self, p: P) -> P {
        let s = self.s;
        [(0.0, 0.0), (0.0, 90.0), (90.0, 0.0), (-90.0, 0.0), (0.0, 180.0), (0.0, -90.0), (180.0, 0.0), (-180.0, 0.0)].iter().find_map(|d| self.wolne_miejsce(self.w_ekranie((p.0 + d.0 * s, p.1 + d.1 * s)))).unwrap_or(p)
    }
    /// true, gdy zamiast iść właśnie wskakuje na kreskę albo przez nią przeskakuje.
    pub(super) fn przeskakuje(&mut self, cel: P, po: Po, dt: f32, c: &mut Cele) -> bool {
        if self.przeszkody.przeskok.is_none() {
            if let Some((tu, zejscia)) = self.przeszkody.na_gorze.take()
                && odl(tu, (self.x, self.y)) < 6.0
            {
                // Zeskakuje z kreski po tej stronie, po której ma cel.
                let na = if odl(zejscia[0], cel) < odl(zejscia[1], cel) { zejscia[0] } else { zejscia[1] };
                self.przeszkody.przeskok = Some(Przeskok { droga: vec![tu, na], etap: 0, t: 0.0, szczyt: usize::MAX, siada: false, potem: None });
            } else if self.w_locie && !self.w_pulapce() {
                // Ptak przelatuje górą.
                return false;
            } else {
                let Some((a, b, r)) = self.na_drodze(cel, po) else { return false };
                if self.w_pulapce() {
                    self.v = (0.0, 0.0);
                    self.zacznij(Stan::Pulapka, f32::MAX);
                    return true;
                }
                let (s, d) = (self.s, odl(cel, (self.x, self.y)));
                let k = ((cel.0 - self.x) / d, (cel.1 - self.y) / d);
                let gdzie = |t: f32| (self.x + k.0 * t, self.y + k.1 * t);
                let (p, q, n) = (gdzie(a), gdzie(b), k.0.signum());
                let wierzch = |a: f32, b: f32| r.szczyt(a.min(b) - r.x, a.max(b) - r.x).map(|w| (w.0 + r.x, w.1 + r.y));
                // Po długiej kresce przechodzi górą, krótkimi susami.
                let (x0, x1) = (p.0 + n * POL * s, q.0 - n * POL * s);
                let ile = (((x1 - x0) * n / (110.0 * s)).floor() as i32).min(12);
                let gora: Vec<P> = if ile > 0 {
                    (0..=ile).filter_map(|i| { let x = lerp(x0, x1, i as f32 / ile as f32); wierzch(x - 20.0 * s, x + 20.0 * s) }).collect()
                } else {
                    let m = n * (POL + 8.0) * s;
                    wierzch(p.0 - m, q.0 + m).into_iter().collect()
                };
                let gora = if gora.is_empty() { vec![p] } else { gora };
                let za = gdzie(b + 12.0 * s);
                // Cel leży na kresce albo za nią kończy się ekran: zostaje na górze, chyba że coś ważnego musi się udać.
                let (poza, zostaje) = (odl(self.w_ekranie(za), za) > 3.0, b + 12.0 * s > d);
                let spacer = po == Po::Nic;
                if poza && spacer && self.para {
                    self.v = (0.0, 0.0);
                    self.zacznij(Stan::Siedzi, 2.0);
                    return true;
                }
                let za = if !spacer && (poza || zostaje) { cel } else if poza { (self.x, self.y) } else { za };
                let siada = spacer && !self.para && (poza || zostaje || fastrand::f32() < 0.6);
                self.przeszkody.przeskok = Some(self.skok_przez(&gora, za, siada));
            }
        }
        let Some(mut p) = self.przeszkody.przeskok.take() else { return false };
        p.t += dt;
        self.v = (0.0, 0.0);
        c.radosc = 0.5;
        let (a, b) = (p.droga[p.etap], p.droga[p.etap + 1]);
        // Na wierzchu łapie równowagę, zanim zeskoczy.
        let postoj = if p.etap == p.szczyt { 0.4 } else { 0.0 };
        if p.t < postoj {
            let u = (-7.0 * p.t).exp() * (16.0 * p.t).cos();
            (self.x, self.y) = a;
            self.uklad = Uklad { sy: 1.0 - 0.13 * u, sx: 1.0 + 0.1 * u, ..Default::default() };
        } else {
            let dl = (0.26 + 0.0011 * odl(a, b) / self.s).min(0.6);
            if self.skok(a, b, p.t - postoj, dl) {
                (p.etap, p.t) = (p.etap + 1, 0.0);
                self.sluch.przy_okazji("skok");
                if p.siada && p.etap == p.szczyt {
                    self.przeszkody.na_gorze = Some((b, [p.droga[0], p.droga[p.szczyt + 1]]));
                    self.zacznij(Stan::Siedzi, los(6.0, 11.0));
                    self.poza.radosc = 1.0;
                    if self.przeszkody.za_komentarz <= 0.0 && self.dymek.is_none() && self.bez_odzywki() {
                        self.przeszkody.za_komentarz = los(50.0, 120.0);
                        self.powiedz_o_rysunku("sciana");
                    }
                    return true;
                }
            }
        }
        if p.etap + 1 < p.droga.len() {
            self.przeszkody.przeskok = Some(p);
        } else if let Some(co) = p.potem {
            self.powiedz_o_rysunku(co);
        }
        true
    }

    // ---------- Młotek ----------
    /// Zdarzenie dla zwierzaka, który stał najbliżej rozbitego rysunku.
    pub fn widzial_rozbicie(&mut self) {
        if !self.w_pulapce() && !self.trzymany() {
            self.przeszkody.za_chwile = Some((0.5, "zepsute"));
        }
    }
    /// Stuknięty młotkiem spłaszcza się jak gumka i komicznie protestuje; nic go nie boli.
    pub fn stukniety(&mut self) {
        if self.trzymany() || self.w_domku() {
            return;
        }
        self.zacznij(Stan::Laduje, CZAS_SPADKU + 0.9);
        (self.t, self.v) = (CZAS_SPADKU, (0.0, 0.0));
        self.sluch.dodaj("gumka");
        for x in [70.0, 120.0, 170.0] {
            self.znak(Znak::Gwiazdka, x, 50.0);
        }
        self.przeszkody.za_chwile = Some((0.45, "mlotek"));
    }
}

#[cfg(test)]
mod testy {
    use super::super::testy::*;
    use super::*;
    use crate::rysunek::Kreska;

    fn kreska(p: &[P]) -> Vec<Kreska> {
        vec![Kreska { p: p.to_vec(), kolor: 0xE5484D }]
    }
    fn kolko(s: P, r: f32, szpara: f32) -> Vec<Kreska> {
        let n = 60;
        kreska(&(0..=n).map(|i| { let a = -1.2 + (TAU - szpara) * i as f32 / n as f32; (s.0 + r * a.cos(), s.1 + r * a.sin()) }).collect::<Vec<_>>())
    }
    fn dodaj(z: &mut Silnik, k: Vec<Kreska>) {
        z.dodaj_rysunki(vec![(k, None)]);
        z.kreski_zmienione();
    }
    fn wejscie(kursor: P, lewy: bool) -> Wejscie {
        Wejscie { dt: 1.0 / 60.0, kursor, lewy, bezczynny: 0.0, ekrany: EKRANY.to_vec() }
    }
    fn nowy(x: f32, y: f32) -> (Silnik, Atrapa) {
        let mut z = silnik();
        (z.x, z.y, z.ekrany) = (x, y, EKRANY.to_vec());
        (z, Atrapa::default())
    }

    #[test]
    fn nie_przechodzi_przez_kreske_tylko_na_nia_wskakuje() {
        for (sciana, z_x, cel) in [
            (kreska(&[(900.0, 500.0), (905.0, 1010.0)]), 600.0, (1300.0, 1000.0)),
            (kreska(&[(1500.0, 900.0), (900.0, 940.0), (500.0, 900.0)]), 1000.0, (1000.0, 500.0)),
        ] {
            let (mut z, mut sw) = nowy(z_x, 1000.0);
            z.dodaj_rysunki(vec![(sciana.clone(), None)]);
            z.malowanie.rysunki[0].ogladany = true;
            z.zacznij(Stan::Idzie { cel, bieg: false, po: Po::Domek }, 60.0);
            z.domek = (cel.0, cel.1 - 4.0);
            let (mut poprzednio, mut na_kresce, mut skokow) = ((z.x, z.y), false, 0);
            for _ in 0..40 * 60 {
                przez(&mut z, &mut sw, 1.0 / 60.0, (100.0, 100.0));
                let teraz = (z.x, z.y);
                let mut przeciete = false;
                if z.przeszkody.przeskok.is_none() {
                    let d = odl(teraz, poprzednio).max(0.001);
                    z.malowanie.rysunki[0].przeciecia(poprzednio, ((teraz.0 - poprzednio.0) / d, (teraz.1 - poprzednio.1) / d), d, |_| przeciete = true);
                }
                assert!(!przeciete, "przeszedł przez kreskę w {teraz:?}");
                na_kresce |= z.przeszkody.przeskok.as_ref().is_some_and(|p| p.etap == p.szczyt) && z.malowanie.rysunki[0].odleglosc(teraz) < 8.0;
                skokow += (z.przeszkody.przeskok.is_some()) as u32;
                poprzednio = teraz;
                if z.stan == Stan::WDomku {
                    break;
                }
            }
            assert!(na_kresce && skokow > 0, "nie stanął na kresce");
            assert_eq!(z.stan, Stan::WDomku, "nie doszedł: {:?}", (z.x, z.y));
        }
    }
    fn dotyka(z: &Silnik) -> bool {
        z.wolne_miejsce((z.x, z.y)).is_none()
    }
    /// Półka na wysokości głowy: ani w spacerze, ani na postoju kreska nie przechodzi mu przez głowę.
    #[test]
    fn nie_staje_z_glowa_w_polce() {
        let (mut usiadl, mut zle, mut razem) = (0, 0, 0);
        for ziarno in 0..12 {
            fastrand::seed(ziarno);
            let (mut z, mut sw) = nowy(400.0, 1030.0);
            z.dodaj_rysunki(vec![(kreska(&[(700.0, 975.0), (1200.0, 965.0)]), None)]);
            z.malowanie.rysunki[0].ogladany = true;
            z.kreski_zmienione();
            z.zacznij(Stan::Idzie { cel: (950.0, 1030.0), bieg: false, po: Po::Nic }, 30.0);
            for _ in 0..45 * 60 {
                przez(&mut z, &mut sw, 1.0 / 60.0, (100.0, 100.0));
                let na_gorze = z.przeszkody.na_gorze.is_some();
                usiadl += (na_gorze && z.stan == Stan::Siedzi) as u32;
                razem += 1;
                zle += (z.przeszkody.przeskok.is_none() && !na_gorze && !matches!(z.stan, Stan::Rysunek | Stan::Laduje | Stan::WDomku) && dotyka(&z)) as u32;
            }
        }
        assert!(usiadl > 60 * 12, "prawie nie siedzi na półce: {usiadl}");
        assert!(zle * 50 < razem, "stał w kresce przez {zle} z {razem} klatek");
    }
    /// Gumka zjeżdża po jabłku, które zwierzak właśnie je, a przycisk jest dalej wciśnięty.
    #[test]
    fn gumka_pod_pyszczkiem_i_pod_lapkami() {
        let co = |n: &str| crate::rysunek::RZECZY.iter().position(|r| r.0 == n);
        let (mut z, mut sw) = nowy(900.0, 1000.0);
        z.dodaj_rysunki(vec![(kolko((900.0, 900.0), 60.0, 0.0), co("jablko"))]);
        for _ in 0..60 * 60 {
            przez(&mut z, &mut sw, 1.0 / 60.0, (100.0, 100.0));
            if z.malowanie.rysunki.first().is_some_and(|r| r.gryzy.len() > 1) {
                break;
            }
        }
        assert!(z.malowanie.rysunki[0].gryzy.len() > 1);
        for i in 0..20 {
            z.malowanie.wymaz((800.0, 830.0 + 8.0 * i as f32), (1000.0, 830.0 + 8.0 * i as f32), 20.0);
        }
        przez(&mut z, &mut sw, 2.0, (100.0, 100.0));
        z.po_gumce();
        assert!(z.malowanie.rysunki.is_empty() && z.stan != Stan::Rysunek);
        // Na schodach: po starciu dołu góra zostaje tam, gdzie była.
        let (mut z, mut sw) = nowy(500.0, 1000.0);
        let schody = kreska(&[(700.0, 1000.0), (700.0, 900.0), (800.0, 900.0), (800.0, 800.0), (900.0, 800.0), (900.0, 700.0), (1000.0, 700.0)]);
        z.dodaj_rysunki(vec![(schody, co("schody"))]);
        for _ in 0..60 * 60 {
            przez(&mut z, &mut sw, 1.0 / 60.0, (100.0, 100.0));
            if z.stan == Stan::Rysunek && z.y < 780.0 {
                break;
            }
        }
        assert!(z.stan == Stan::Rysunek);
        z.malowanie.wymaz((600.0, 1000.0), (1100.0, 1000.0), 40.0);
        z.po_gumce();
        z.kreski_zmienione();
        przez(&mut z, &mut sw, 1.0, (100.0, 100.0));
        let (r, gora) = (&z.malowanie.rysunki[0], |r: &Rysunek| r.y - r.pol.1);
        assert!((gora(r) - 700.0).abs() < 2.0, "góra przesunęła się na {}", gora(r));
    }
    #[test]
    fn laser_nie_wyciaga_z_kolka_a_wolnego_przenosi_susem() {
        let (mut z, mut sw) = nowy(900.0, 700.0);
        dodaj(&mut z, kolko((900.0, 640.0), 190.0, 0.0));
        z.daj(Rzecz::Laser, Some(Zabawa::Kropka));
        przez(&mut z, &mut sw, 6.0, (1600.0, 700.0));
        assert!(z.w_pulapce() && odl((z.x, z.y - 60.0), (900.0, 640.0)) < 200.0, "{:?} {:?}", z.stan, (z.x, z.y));
        let (mut z, mut sw) = nowy(600.0, 700.0);
        dodaj(&mut z, kreska(&[(900.0, 500.0), (905.0, 760.0)]));
        z.malowanie.rysunki[0].ogladany = true;
        z.daj(Rzecz::Laser, Some(Zabawa::Kropka));
        let mut najwyzej = 0f32;
        for _ in 0..5 * 60 {
            przez(&mut z, &mut sw, 1.0 / 60.0, (1300.0, 700.0));
            if (z.x - 900.0).abs() < 20.0 {
                najwyzej = najwyzej.max(z.reszta.lot);
            }
        }
        assert!(z.x > 1000.0 && najwyzej > 40.0, "{najwyzej} {:?}", (z.x, z.stan));
    }
    #[test]
    fn schowany_w_kolku_wraca_wolny() {
        let (mut z, mut sw) = nowy(900.0, 700.0);
        dodaj(&mut z, kolko((900.0, 640.0), 190.0, 0.0));
        z.ust.ukryty = true;
        przez(&mut z, &mut sw, 1.0, (100.0, 100.0));
        z.malowanie.zmaz(None);
        z.kreski_zmienione();
        przez(&mut z, &mut sw, 1.0, (100.0, 100.0));
        z.ust.ukryty = false;
        przez(&mut z, &mut sw, 1.0, (100.0, 100.0));
        assert!(!z.w_pulapce() && z.stan != Stan::Pulapka);
    }
    /// Drugi zwierzak nie ma wczytanych wzorców, a po gumce też poznaje, co zostało; auto zgłasza, dokąd odjechało.
    #[test]
    fn drugi_tez_zgaduje_a_auto_zglasza_nowe_miejsce() {
        let (mut z, mut sw) = nowy(900.0, 1000.0);
        z.dodaj_rysunki(vec![(kreska(&[(300.0, 500.0), (500.0, 505.0), (505.0, 700.0), (300.0, 700.0), (300.0, 500.0)]), Some(0))]);
        assert!(z.malowanie.wymaz((280.0, 640.0), (530.0, 640.0), 90.0));
        z.po_gumce();
        let r = &z.malowanie.rysunki[0];
        assert!(r.pol.1 < 60.0 && r.co != Some(0), "{:?} {:?}", r.pol, r.co);
        let auto = crate::rysunek::RZECZY.iter().position(|r| r.0 == "auto");
        z.dodaj_rysunki(vec![(kreska(&[(700.0, 900.0), (900.0, 900.0), (900.0, 1000.0), (700.0, 1000.0), (700.0, 900.0)]), auto)]);
        let (w, x) = (z.malowanie.wersja, z.malowanie.rysunki[1].x);
        for _ in 0..40 * 60 {
            przez(&mut z, &mut sw, 1.0 / 60.0, (100.0, 100.0));
            if (z.malowanie.rysunki[1].x - x).abs() > 60.0 && z.stan != Stan::Rysunek {
                break;
            }
        }
        assert!((z.malowanie.rysunki[1].x - x).abs() > 60.0 && z.malowanie.wersja > w);
    }
    #[test]
    fn kolko_dookola_to_pulapka() {
        let (mut z, mut sw) = nowy(900.0, 700.0);
        dodaj(&mut z, kolko((900.0, 640.0), 190.0, 0.05));
        assert!(z.w_pulapce() && z.stan == Stan::Pulapka);
        assert!(z.dymek.is_some());
        let mut prosil = 0;
        for i in 0..60 * 60 {
            przez(&mut z, &mut sw, 1.0 / 60.0, (100.0, 100.0));
            assert!(odl((z.x, z.y - 60.0), (900.0, 640.0)) < 190.0, "uciekł po {} s", i / 60);
            prosil += (z.dymek.as_ref().is_some_and(|d| d.wiek < 0.02)) as u32;
        }
        assert!(prosil >= 2, "poprosił {prosil} razy");
        // Głaskany i karmiony dalej jest w środku.
        z.poglaszcz();
        przez(&mut z, &mut sw, 6.0, (100.0, 100.0));
        assert!(z.w_pulapce());
        // Młotek go uwalnia.
        let id = z.malowanie.rysunki[0].id;
        z.malowanie.rozbij(id, (900.0, 830.0));
        z.kreski_zmienione();
        assert!(!z.w_pulapce() && z.stan == Stan::Trik(Trik::Podskoki));
        przez(&mut z, &mut sw, 1.5, (100.0, 100.0));
        assert!(z.malowanie.rysunki.is_empty());
    }
    #[test]
    fn sam_wychodzi_gora_i_nie_wraca_do_pulapki() {
        let (mut z, mut sw) = nowy(900.0, 1030.0);
        // Łuk do dołu ekranu też zamyka.
        dodaj(&mut z, kreska(&[(740.0, 1038.0), (750.0, 820.0), (900.0, 760.0), (1050.0, 820.0), (1060.0, 1038.0)]));
        assert!(z.w_pulapce());
        for _ in 0..130 * 60 {
            przez(&mut z, &mut sw, 1.0 / 60.0, (100.0, 100.0));
            if !z.w_pulapce() && z.przeszkody.przeskok.is_none() {
                break;
            }
        }
        assert!(!z.w_pulapce() && (z.x < 750.0 || z.x > 1050.0 || z.y < 860.0), "{:?} {:?}", z.stan, (z.x, z.y));
    }
    #[test]
    fn male_kolko_domek_i_kreska_przez_ekran_to_nie_pulapka() {
        for k in [kolko((900.0, 650.0), 24.0, 0.0), kreska(&[(0.0, 400.0), (1919.0, 420.0)]), kolko((900.0, 640.0), 190.0, 1.6), kolko((1500.0, 640.0), 190.0, 0.0)] {
            let (mut z, _) = nowy(900.0, 700.0);
            dodaj(&mut z, k);
            assert!(!z.w_pulapce());
        }
        let (mut z, _) = nowy(900.0, 700.0);
        z.dodaj_rysunki(vec![(kolko((900.0, 640.0), 190.0, 0.0), Some(0))]);
        z.kreski_zmienione();
        assert!(!z.w_pulapce(), "domek narysowany wokół niego to dom");
    }
    #[test]
    fn wyjety_reka_i_wypuszczony_gumka() {
        let (mut z, mut sw) = nowy(900.0, 700.0);
        dodaj(&mut z, kolko((900.0, 640.0), 190.0, 0.0));
        z.chwyc();
        assert!(!z.w_pulapce());
        let mut we = wejscie((1500.0, 500.0), true);
        for _ in 0..40 {
            z.krok(&we, &mut sw);
        }
        we.lewy = false;
        for _ in 0..90 {
            z.krok(&we, &mut sw);
        }
        assert!(!z.w_pulapce() && z.dymek.is_some());
        // Wrzucony z powrotem znów jest zamknięty.
        z.chwyc();
        let mut we = wejscie((900.0, 560.0), true);
        for _ in 0..60 {
            z.krok(&we, &mut sw);
        }
        we.lewy = false;
        for _ in 0..90 {
            z.krok(&we, &mut sw);
        }
        assert!(z.w_pulapce(), "{:?} {:?}", z.stan, (z.x, z.y));
        assert!(z.malowanie.wymaz((690.0, 640.0), (725.0, 640.0), 22.0));
        z.po_gumce();
        z.kreski_zmienione();
        assert!(!z.w_pulapce());
    }
    /// Kto rysuje, ściera, rozbija, przesuwa, głaszcze i karmi w przypadkowej kolejności, nie może zwierzaka zawiesić ani zgubić.
    #[test]
    fn losowe_rysowanie_niczego_nie_psuje() {
        let wzory: Vec<(usize, Vec<Vec<P>>)> = include_str!("../dane/rysunki.txt").lines().filter_map(|l| {
            let (n, r) = l.split_once(' ')?;
            let kreski = r.split('|').map(|k| k.split_whitespace().filter_map(|q| q.split_once(',')).map(|(a, b)| (a.parse().unwrap(), b.parse().unwrap())).collect()).collect();
            Some((crate::rysunek::RZECZY.iter().position(|r| r.0 == n)?, kreski))
        }).collect();
        assert!(wzory.len() > 200);
        for ziarno in 0..24 {
            fastrand::seed(ziarno);
            let (mut z, mut sw) = nowy(900.0, 900.0);
            let s0 = z.s;
            let (mut stan, mut trwa, mut dalo_rade) = (z.stan, 0.0, 0);
            for i in 0..60 * 60 * 12 {
                if i % 240 == 0 {
                    let gdzie = (los(150.0, 1770.0), los(150.0, 980.0));
                    let ktory = fastrand::choice(z.malowanie.rysunki.iter().map(|r| r.id).collect::<Vec<_>>());
                    match (fastrand::u8(..14), ktory) {
                        (0..=3, _) => {
                            let (co, k) = &wzory[fastrand::usize(..wzory.len())];
                            let sk = los(0.8, 3.5);
                            let kr = k.iter().filter(|k| !k.is_empty()).map(|k| Kreska { p: k.iter().map(|q| (gdzie.0 + (q.0 - 50.0) * sk, gdzie.1 + (q.1 - 50.0) * sk)).collect(), kolor: 1 }).collect();
                            z.dodaj_rysunki(vec![(kr, fastrand::bool().then_some(*co))]);
                        }
                        (4..=5, _) => {
                            let r = los(60.0, 260.0);
                            z.dodaj_rysunki(vec![(kolko((z.x, z.y - 40.0), r, los(0.0, 0.4)), None)]);
                        }
                        (6, Some(id)) => z.malowanie.rozbij(id, gdzie),
                        (7, Some(id)) => z.przesun_rysunek(id, gdzie),
                        (8, Some(_)) => {
                            z.malowanie.wymaz((gdzie.0, 0.0), (z.x, 1000.0), 24.0);
                            z.po_gumce();
                        }
                        (9, Some(id)) => z.klik_rysunku(id),
                        (10, _) => z.poglaszcz(),
                        (11, _) => z.do_domku(),
                        (12, _) => z.stukniety(),
                        _ => {
                            z.chwyc();
                            for _ in 0..30 {
                                z.krok(&wejscie(gdzie, true), &mut sw);
                            }
                        }
                    }
                    z.kreski_zmienione();
                }
                przez(&mut z, &mut sw, 1.0 / 60.0, (100.0, 100.0));
                assert!(z.x > -2000.0 && z.x < 1990.0 && z.y > -400.0 && z.y < 1200.0, "ziarno {ziarno}: uciekł na {:?} w {:?}", (z.x, z.y), z.stan);
                trwa = if z.stan == stan { trwa + 1.0 / 60.0 } else { 0.0 };
                stan = z.stan;
                assert!(trwa < 200.0, "ziarno {ziarno}: utknął w {stan:?}");
                dalo_rade += (z.stan == Stan::Pulapka || z.stan == Stan::Rysunek) as u32;
            }
            assert!(dalo_rade > 600, "ziarno {ziarno}: prawie nic się nie działo");
            z.malowanie.zmaz(None);
            z.kreski_zmienione();
            przez(&mut z, &mut sw, 12.0, (100.0, 100.0));
            assert!(z.malowanie.rysunki.is_empty() && !z.w_pulapce() && (z.s - s0).abs() < 0.001, "ziarno {ziarno}");
        }
    }
    #[test]
    fn widzi_kreski_drugiego_i_siada_na_nich() {
        let mut usiadl = false;
        for ziarno in 0..12 {
            fastrand::seed(ziarno);
            let (mut z, mut sw) = nowy(600.0, 1000.0);
            z.przeszkody.obce = vec![Rysunek::nowy(1, kreska(&[(900.0, 800.0), (900.0, 1040.0)]), None)];
            z.zacznij(Stan::Idzie { cel: (1300.0, 1000.0), bieg: false, po: Po::Nic }, 60.0);
            let mut max_x = 0f32;
            for _ in 0..12 * 60 {
                przez(&mut z, &mut sw, 1.0 / 60.0, (100.0, 100.0));
                if z.stan == Stan::Siedzi && odl((z.x, z.y), (900.0, 800.0)) < 6.0 {
                    usiadl = true;
                    break;
                }
                max_x = max_x.max(z.x);
            }
            assert!(usiadl || max_x > 900.0 || !matches!(z.stan, Stan::Idzie { .. }));
        }
        assert!(usiadl);
    }
}

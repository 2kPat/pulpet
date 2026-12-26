//! Narysowane kreski są dla zwierzaka prawdziwe: nie przechodzi przez nie, tylko na nie wskakuje, a zamknięty w kółku siedzi w pułapce.
//! Moduł jest częścią silnika (widzi jego prywatne pola).
use super::{zabawy::plynnie, *};
use crate::{
    ptak::gorka,
    rysunek::{RZECZY, Robi, Rysunek},
};

/// Po tylu sekundach w pułapce przysypia.
const DOSC_CZEKANIA: f32 = 75.0;
/// Wnętrze większe niż ta część ekranu to już nie pułapka, tylko podział pulpitu.
const NAJWIEKSZA: f32 = 0.3;
/// Ciało zwierzaka, przez które nie może przejść kreska: połowa szerokości oraz od i do jakiej wysokości nad łapkami.
const POL: f32 = 28.0;
const WYS: P = (4.0, 160.0);
/// O tyle pól z każdej strony wolno nie domknąć kreski: w szparę węższą od zwierzaka i tak nie wejdzie.
const SZPARA: usize = 2;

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
const ZEWNATRZ: u8 = 3;
impl Kratka {
    /// Pola o tej wartości w odległości do `r` pól od pola `n`, liczonej w obu kierunkach naraz.
    fn obok(&self, n: usize, r: usize, co: u8) -> bool {
        let (i, j) = (n % self.w, n / self.w);
        (j.saturating_sub(r)..=(j + r).min(self.h - 1)).any(|j| (i.saturating_sub(r)..=(i + r).min(self.w - 1)).any(|i| self.pole[j * self.w + i] == co))
    }
    /// Te same kreski, tylko grubsze o `r` pól: domykają szparę, przez którą i tak by się nie przecisnął.
    fn grubsza(&self, r: usize) -> Self {
        let pole = (0..self.pole.len()).map(|n| if self.obok(n, r, SCIANA) { SCIANA } else { WOLNE }).collect();
        Kratka { pole, ..*self }
    }
    /// Przenosi wnętrze znalezione przy grubszych kreskach, z powrotem aż do samych kresek.
    fn wez_wnetrze(&mut self, g: &Kratka, r: usize) {
        self.pole = (0..self.pole.len()).map(|n| if self.pole[n] == WOLNE && g.obok(n, r, WNETRZE) { WNETRZE } else { self.pole[n] }).collect();
    }
    /// Klatka z prętami: liczy się tylko obrys, więc wnętrzem jest wszystko, do czego nie da się dojść spoza ramki `a`–`b`.
    /// Rysowana bez podłogi dostaje ją z `dno`.
    fn obrys(&mut self, a: P, b: P, dno: bool) -> Option<(P, P)> {
        const LUZ: f32 = 3.0;
        let na = |v: f32, od: f32, ile: usize| (((v - od) / self.bok) as isize).clamp(0, ile as isize - 1) as usize;
        let l = LUZ * self.bok;
        let (i0, i1) = (na(a.0 - l, self.od.0, self.w), na(b.0 + l, self.od.0, self.w));
        let (j0, j1) = (na(a.1 - l, self.od.1, self.h), na(b.1 + l, self.od.1, self.h));
        if dno {
            let j = na(b.1, self.od.1, self.h);
            (na(a.0, self.od.0, self.w)..=na(b.0, self.od.0, self.w)).for_each(|i| self.pole[j * self.w + i] = SCIANA);
        }
        // Bok wystający poza ekran jest zamknięty krawędzią ekranu.
        let kraj = (self.od.0 + self.w as f32 * self.bok, self.od.1 + self.h as f32 * self.bok);
        let boki = (a.0 - l > self.od.0, b.0 + l < kraj.0, a.1 - l > self.od.1, b.1 + l < kraj.1);
        let poziome = (i0..=i1).flat_map(|i| [(boki.2, (i, j0)), (boki.3, (i, j1))]);
        let mut stos: Vec<usize> = poziome.chain((j0..=j1).flat_map(|j| [(boki.0, (i0, j)), (boki.1, (i1, j))])).filter(|b| b.0).map(|(_, (i, j))| j * self.w + i).collect();
        while let Some(n) = stos.pop() {
            if self.pole[n] != WOLNE {
                continue;
            }
            self.pole[n] = ZEWNATRZ;
            let (i, j) = (n % self.w, n / self.w);
            stos.extend([(i > i0, n.wrapping_sub(1)), (i < i1, n + 1), (j > j0, n.wrapping_sub(self.w)), (j < j1, n + self.w)].into_iter().filter(|k| k.0).map(|k| k.1));
        }
        let (mut ile, mut p, mut k) = (0, (usize::MAX, usize::MAX), (0, 0));
        let nowe: Vec<(usize, u8)> = (j0..=j1).flat_map(|j| (i0..=i1).map(move |i| (i, j))).map(|(i, j)| {
            let n = j * self.w + i;
            if self.pole[n] == ZEWNATRZ {
                return (n, WOLNE);
            }
            if self.pole[n] == SCIANA && self.obok(n, 3, ZEWNATRZ) {
                return (n, SCIANA);
            }
            ile += 1;
            (p, k) = ((p.0.min(i), p.1.min(j)), (k.0.max(i), k.1.max(j)));
            (n, WNETRZE)
        }).collect();
        nowe.into_iter().for_each(|(n, co)| self.pole[n] = co);
        let q = |q: (usize, usize)| (self.od.0 + q.0 as f32 * self.bok, self.od.1 + q.1 as f32 * self.bok);
        (ile > 0 && ile <= (self.pole.len() as f32 * NAJWIEKSZA) as usize).then(|| (q(p), q((k.0 + 1, k.1 + 1))))
    }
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
    /// Klatka, której pręty są przed nim.
    krata: Option<u32>,
    /// O ile pól trzeba było pogrubić kreski, żeby się zamknęły.
    szpara: usize,
    etap: u8,
    t: f32,
    razem: f32,
    odbicia: u32,
    od_prosby: f32,
    /// Siedzi już tak długo, że jest mu źle: jedni się złoszczą, inni smutnieją.
    dosc: bool,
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
}
/// Siedzi na kresce: miejsce i oba zejścia.
type NaGorze = (P, [P; 2]);

#[derive(Default)]
pub struct Przeszkody {
    /// Skąd skoczył ostatnio i który to już skok z tego samego miejsca w jednej drodze.
    pub(super) skoki: (u8, P),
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
    pub(super) fn stojace(&self) -> impl Iterator<Item = &Rysunek> {
        self.malowanie.rysunki.iter().chain(&self.przeszkody.obce).filter(|r| r.stoi())
    }
    pub fn w_pulapce(&self) -> bool {
        self.przeszkody.pulapka.is_some()
    }
    pub(super) fn krok_przeszkod(&mut self, dt: f32) {
        self.przeszkody.za_komentarz -= dt;
        self.krok_dojscia_na_tor();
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
                // Szedł do rysunku, w którym siedzi: zamiast dreptać przy kresce, wraca do czekania.
                if matches!(self.stan, Stan::Idzie { .. } | Stan::Tor) {
                    self.zacznij(Stan::Pulapka, f32::MAX);
                }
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
    pub(super) fn krata(&self) -> Option<u32> {
        self.przeszkody.pulapka.as_ref()?.krata
    }
    /// Gdy kreski zamykają go z każdej strony: gdzie jest wnętrze, która klatka ma pręty przed nim i jak duże szpary trzeba było pominąć.
    fn zamkniety(&self) -> Option<(Kratka, Option<u32>, usize)> {
        let (e, s, (x, y)) = (self.ekran_przy((self.x, self.y)), self.s, (self.x, self.y));
        // We własnym domku i w aucie jest z własnej woli. Kwadrat narysowany wokół niego to więzienie, nawet gdy trochę przypomina domek.
        let u_siebie = |r: &Rysunek| r.u_siebie() && self.w_srodku(r);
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
        // Kółko na samym brzuchu albo okulary na nosie to jeszcze nie pułapka.
        let miesci = |(a, b): (P, P)| a.0 < x - 26.0 * s && b.0 > x + 26.0 * s && a.1 < y - 105.0 * s && b.1 > y - 45.0 * s;
        // Kto już siedzi w środku, wyjdzie przez każdą dziurę zrobioną gumką, nawet tak małą, jaką wolno zostawić przy rysowaniu.
        let po_gumce = || self.stojace().any(|r| r.zmiana > 0 && self.w_srodku(r));
        let najwyzej = self.przeszkody.pulapka.as_ref().map_or_else(|| if po_gumce() { 0 } else { SZPARA }, |p| p.szpara);
        for r in [0, SZPARA].into_iter().filter(|r| *r <= najwyzej) {
            let mut g = k.grubsza(r);
            let start = [(0.0, -60.0), (0.0, -90.0), (-22.0, -60.0), (22.0, -60.0), (0.0, -35.0)].iter().map(|d| (x + d.0 * s, y + d.1 * s)).find(|p| g.co(*p) == WOLNE);
            // Przy grubszych kreskach wnętrze jest węższe, niż naprawdę.
            let l = r as f32 * bok;
            if let Some((a, b)) = start.and_then(|p| g.zalej(p)) && miesci(((a.0 - l, a.1 - l), (b.0 + l, b.1 + l))) {
                k.wez_wnetrze(&g, r);
                return Some((k, None, r));
            }
        }
        // Między prętami klatki wolnego miejsca jest za mało, ale z zewnątrz i tak nie ma do niego dojścia.
        self.stojace().filter(|r| r.zmiana == 0 && self.w_srodku(r)).find_map(|r| {
            let mut g = k.grubsza(0);
            let ramka = g.obrys((r.x - r.pol.0, r.y - r.pol.1), (r.x + r.pol.0, r.y + r.pol.1), r.co.is_some_and(|c| RZECZY[c].0 == "klatka"))?;
            let swoj = self.malowanie.rysunki.iter().any(|m| std::ptr::eq(m, r));
            (miesci(ramka) && g.co((x, y - 60.0 * s)) == WNETRZE).then_some((g, swoj.then_some(r.id), najwyzej))
        })
    }
    /// Wywoływane, gdy przybyło kresek, ubyło ich albo zmieniły miejsce.
    pub fn kreski_zmienione(&mut self) {
        let byl = self.w_pulapce();
        if self.trzymany() || self.w_domku() || self.ust.ukryty && !byl || matches!(self.stan, Stan::Rysunek | Stan::Tor) && !byl {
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
            Some((k, krata, szpara)) if byl => {
                let p = self.przeszkody.pulapka.as_mut().unwrap();
                (p.k, p.krata, p.szpara) = (k, krata, szpara);
            }
            Some((k, krata, szpara)) => {
                self.przeszkody.pulapka = Some(Pulapka { k, krata, szpara, etap: 0, t: 0.0, razem: 0.0, odbicia: 0, od_prosby: 0.0, dosc: false });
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
    /// Zaraz ma do powiedzenia coś ważniejszego niż podziękowanie.
    pub fn bez_podziekowan(&mut self) {
        self.przeszkody.za_chwile = None;
    }
    fn uwolniony(&mut self) {
        self.przeszkody.pulapka = None;
        if self.ust.ukryty {
            return self.zacznij(Stan::Siedzi, 1.0);
        }
        // Zły cieszy się tylko w połowie: resztę złości trzeba wygłaskać albo wykarmić.
        if self.zly() {
            self.zacznij(Stan::Siedzi, 2.5);
            self.dymek.take_if(|d| !d.wazny && !d.czeka());
            return self.udobruchaj(0.5);
        }
        self.zacznij(Stan::Trik(Trik::Podskoki), 1.5);
        self.poza.radosc = 1.0;
        self.dymek.take_if(|d| !d.wazny && !d.czeka());
        self.przeszkody.za_chwile = Some((0.5, "wolny"));
        self.serca();
    }
    /// Inny gatunek w tym samym kółku dopiero zaczyna mieć dość.
    pub(super) fn nowy_w_pulapce(&mut self) {
        if let Some(p) = &mut self.przeszkody.pulapka {
            (p.dosc, p.razem) = (false, 0.0);
        }
    }
    /// Po głaskaniu albo jedzeniu dalej siedzi w kółku.
    pub(super) fn wroc_do_pulapki(&mut self) -> bool {
        let Some(p) = &self.przeszkody.pulapka else { return false };
        // Kreska może przechodzić akurat przez ten punkt, dlatego wypuszcza go dopiero pełne sprawdzenie.
        if p.k.co((self.x, self.y - 60.0 * self.s)) != WNETRZE && self.zamkniety().is_none() {
            self.przeszkody.pulapka = None;
            return false;
        }
        // Obudzony głaskaniem albo jedzeniem posiedzi, zanim znów przyśnie.
        if let Some(p) = self.przeszkody.pulapka.as_mut().filter(|p| p.etap == 4) {
            (p.etap, p.t, p.razem) = (3, 0.0, 0.0);
        }
        self.zacznij(Stan::Pulapka, f32::MAX);
        true
    }
    /// Siedzi zamknięty w rysunku o takiej ramce.
    pub(super) fn jedzie_z(&self, (a, b): (P, P)) -> bool {
        self.w_pulapce() && self.x > a.0 && self.x < b.0 && self.y - 50.0 * self.s > a.1 && self.y - 50.0 * self.s < b.1
    }
    /// Rysunek, w którym siedzi, ktoś przesuwa razem z nim.
    pub(super) fn wez_ze_soba(&mut self, ramka: (P, P), d: P) {
        let w_srodku = self.jedzie_z(ramka);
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
        let v = self.siedzi_w_pulapce(&mut p, dt, c);
        if self.stan == Stan::Pulapka {
            self.przeszkody.pulapka = Some(p);
        }
        v
    }
    fn siedzi_w_pulapce(&mut self, p: &mut Pulapka, dt: f32, c: &mut Cele) -> P {
        const STOI: P = (0.0, 0.0);
        let (t, s) = (p.t, self.s);
        let dalej = |p: &mut Pulapka, etap: u8| (p.etap, p.t) = (etap, 0.0);
        if !p.dosc && self.ust.emocje && !self.malowanie.w_reku && p.etap != 0 && p.razem > 14.0 + 4.0 * self.charakter().cierpliwosc() as f32 {
            (p.dosc, p.od_prosby) = (true, 0.0);
            if self.usposobienie().zlosci_sie() {
                self.zdenerwuj();
            }
            if let Some(t) = self.wypowiedz_z_charakterem("uwiezienie") {
                self.powiedz_zaraz(t.into());
            }
            dalej(p, 3);
            return STOI;
        }
        let zly = self.zly();
        // Udobruchany złośnik nie wpada w smutek, tylko dalej grzecznie czeka.
        let smutny = p.dosc && self.ust.emocje && !self.usposobienie().zlosci_sie();
        (c.smutek, c.zlosc) = if zly { (0.0, 0.8) } else { (if smutny { 0.7 } else { 0.35 }, 0.0) };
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
                c.zlosc = c.zlosc.max(0.4 * (p.odbicia % 3 == 2) as u8 as f32);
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
            4 => {
                (c.sen, c.smutek, c.zlosc) = (1.0, 0.0, 0.0);
                if t > 1.0 && fastrand::f32() < dt * 0.7 {
                    self.znak(Znak::Zet, OS + 68.0 * self.kier, 118.0);
                }
                // Budzi się tylko wtedy, gdy ktoś rusza myszą.
                if t > 60.0 && self.kursor_stoi < 5.0 {
                    p.razem = 0.0;
                    dalej(p, if ciasno { 3 } else { 1 });
                }
                STOI
            }
            // Siada i patrzy na właściciela wielkimi oczami.
            _ => {
                // Sam nie wychodzi, tylko w końcu przysypia.
                if p.razem > DOSC_CZEKANIA && !self.malowanie.w_reku && self.dymek.is_none() {
                    p.razem = 0.0;
                    dalej(p, 4);
                    return STOI;
                }
                if zly && t < 1.8 {
                    // Tupie ze złości, a dopiero potem siada z nadętą miną.
                    let f = (t * 11.0).sin().max(0.0);
                    self.uklad = Uklad { lot: 7.0 * f, sy: 1.0 - 0.05 * (1.0 - f), sx: 1.0 + 0.04 * (1.0 - f), ..Default::default() };
                    c.zlosc = 1.0;
                    return STOI;
                }
                c.siad = 1.0;
                if !zly {
                    c.smutek = if smutny { 1.0 } else { 0.75 * plynnie(t, 0.3, 1.0) };
                }
                if t > 1.0 && p.od_prosby > 13.0 && self.dymek.is_none() && !self.malowanie.w_reku {
                    p.od_prosby = 0.0;
                    self.powiedz_o_rysunku("prosi");
                }
                if t > if ciasno { 9.0 } else { 6.5 } {
                    dalej(p, if ciasno { 3 } else { 1 });
                }
                STOI
            }
        }
    }
    /// Zasnął z nudów, więc nie trzeba go rysować tak często.
    pub(super) fn drzemie_w_pulapce(&self) -> bool {
        self.przeszkody.pulapka.as_ref().is_some_and(|p| p.etap == 4)
    }

    // ---------- Kreska na drodze ----------
    #[cfg(test)]
    pub(super) fn gdzie_skacze(&self) -> String {
        self.przeszkody.przeskok.as_ref().map_or(String::new(), |p| format!("etap {} t{:.2} siada {} szczyt {} droga {:?}", p.etap, p.t, p.siada, p.szczyt, p.droga))
    }
    fn skok_przez(&self, wierzch: &[P], za: P, siada: bool) -> Przeskok {
        let (mut droga, pierwszy) = (vec![(self.x, self.y)], self.w_ekranie(wierzch[0]));
        // Na wysoką kreskę wspina się kilkoma susami, trzymając się jej.
        let n = ((self.y - pierwszy.1) / (170.0 * self.s)).floor().max(0.0) as i32;
        droga.extend((1..=n).map(|i| (pierwszy.0, lerp(self.y, pierwszy.1, i as f32 / (n + 1) as f32))));
        droga.extend(wierzch.iter().map(|p| self.w_ekranie(*p)));
        droga.push(self.w_ekranie(za));
        Przeskok { szczyt: droga.len() - 2, droga, etap: 0, t: 0.0, siada }
    }
    /// Pierwsze i ostatnie zetknięcie z rysunkiem, który stoi na drodze do celu.
    fn na_drodze(&self, cel: P, po: Po) -> Option<(f32, f32, &Rysunek)> {
        let d = odl(cel, (self.x, self.y));
        if d < 1.0 {
            return None;
        }
        let (s, k) = (self.s, ((cel.0 - self.x) / d, (cel.1 - self.y) / d));
        let widzi = 8.0 * s + 0.13 * self.v.0.hypot(self.v.1);
        self.stojace().filter(|r| !self.omija(r, po)).filter_map(|r| {
            let (a, b) = r.zamiata((self.x, self.y), k, d, POL * s, (WYS.0 * s, WYS.1 * s))?;
            (a <= widzi).then_some((a, b, r))
        }).min_by(|a, b| a.0.total_cmp(&b.0))
    }
    /// Do tego rysunku idzie, a z domku i z auta wychodzi przez drzwi.
    fn omija(&self, r: &Rysunek, po: Po) -> bool {
        let swoj = self.malowanie.rysunki.iter().any(|m| std::ptr::eq(m, r));
        po == Po::Rysunek(r.id) && swoj || matches!(r.robi(), Some(Robi::Wchodzi | Robi::Jedzie | Robi::Chowa)) && self.w_srodku(r)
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
                self.przeszkody.przeskok = Some(Przeskok { droga: vec![tu, na], etap: 0, t: 0.0, szczyt: usize::MAX, siada: false });
                self.przeszkody.skoki = (0, tu);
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
                let koniec = b + 12.0 * s;
                // Kto skacze drugi raz z tego samego miejsca, trafił między kreski, które odsyłają go do siebie: dłuższy sus wynosi go stamtąd, ale nie przez następną kreskę.
                let ile = if odl(self.przeszkody.skoki.1, (self.x, self.y)) < 110.0 * s {
                    // Przez płotek skacze co kawałek, ale każdy skok zbliża go do celu, więc to nie kręcenie się w miejscu.
                    self.przeszkody.skoki.0 + (odl(self.przeszkody.skoki.1, cel) < d + 30.0 * s) as u8
                } else {
                    0
                };
                let za = gdzie(koniec);
                let najdalej = (d - koniec).clamp(0.0, 238.0 * s);
                let wolne = self.stojace().filter_map(|r| r.zamiata(za, k, najdalej, POL * s, (WYS.0 * s, WYS.1 * s))).map(|p| p.0 - 16.0 * s).fold(najdalej, f32::min).max(0.0);
                let za = if ile == 0 { za } else { gdzie(koniec + wolne) };
                if ile >= 6 {
                    // Nie ma jak przejść, więc odpuszcza, zamiast skakać w kółko.
                    self.v = (0.0, 0.0);
                    self.zacznij(Stan::Siedzi, los(4.0, 7.0));
                    return true;
                }
                // Cel leży na kresce albo za nią kończy się ekran: zostaje na górze, chyba że coś ważnego musi się udać.
                let (poza, zostaje) = (odl(self.w_ekranie(za), za) > 3.0, koniec > d);
                let spacer = po == Po::Nic;
                if poza && spacer && self.para {
                    self.v = (0.0, 0.0);
                    self.zacznij(Stan::Siedzi, 2.0);
                    return true;
                }
                let za = if !spacer && (poza || zostaje) { cel } else if poza { (self.x, self.y) } else { za };
                let siada = spacer && !self.para && (poza || zostaje || fastrand::f32() < 0.6);
                let skok = self.skok_przez(&gora, za, siada);
                self.przeszkody.skoki = (ile, (self.x, self.y));
                self.przeszkody.przeskok = Some(skok);
            }
        }
        let Some(mut p) = self.przeszkody.przeskok.take() else { return false };
        p.t += dt;
        self.v = (0.0, 0.0);
        c.radosc = if self.zly() { 0.0 } else { 0.5 };
        let (a, b) = (p.droga[p.etap], p.droga[p.etap + 1]);
        // Na wierzchu łapie równowagę, zanim zeskoczy.
        let postoj = if p.etap == p.szczyt { 0.4 } else { 0.0 };
        if p.t < postoj {
            let u = (-7.0 * p.t).exp() * (16.0 * p.t).cos();
            (self.x, self.y) = a;
            self.uklad = Uklad { sy: 1.0 - 0.13 * u, sx: 1.0 + 0.1 * u, ..Default::default() };
        } else {
            let dl = (0.26 + 0.0011 * odl(a, b) / self.s).min(1.1);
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
            z.malowanie.rysunki[0].swoj = true;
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
    /// Nad każdą kreską przelatuje górą, także gdy następna stoi tuż za poprzednią, i nie ląduje w zamkniętym kółku.
    #[test]
    fn nie_przelatuje_przez_nastepna_kreske() {
        for odstep in [90.0, 130.0, 150.0, 200.0, 260.0, 400.0] {
            let (mut z, mut sw) = nowy(500.0, 1000.0);
            let xs = [800.0, 1050.0, 1050.0 + odstep];
            for x in xs {
                z.dodaj_rysunki(vec![(kreska(&[(x, 880.0), (x + 2.0, 1010.0)]), None)]);
            }
            z.malowanie.rysunki.iter_mut().for_each(|r| r.swoj = true);
            z.zacznij(Stan::Idzie { cel: (1750.0, 1000.0), bieg: true, po: Po::Schowaj(0) }, 60.0);
            for _ in 0..40 * 60 {
                let przed = z.x;
                przez(&mut z, &mut sw, 1.0 / 60.0, (100.0, 100.0));
                // Wspina się po samej kresce, więc wolno mu być na niej nisko, o ile prowadzi go tam droga.
                let po_niej = |x: f32| z.przeszkody.przeskok.as_ref().is_some_and(|p| p.droga.iter().any(|q| (q.0 - x).abs() < 6.0));
                assert!(xs.iter().all(|x| !(przed < *x && z.x >= *x) || z.y < 895.0 || po_niej(*x)), "odstęp {odstep}: przez kreskę na {:?}", (z.x, z.y));
                if !matches!(z.stan, Stan::Idzie { .. }) {
                    break;
                }
            }
            assert!(z.x > 1700.0, "odstęp {odstep}: został na {}", z.x);
        }
        for srodek in (1150..1400).step_by(25).map(|x| x as f32) {
            let (mut z, mut sw) = nowy(500.0, 1000.0);
            for x in [800.0, 1000.0] {
                z.dodaj_rysunki(vec![(kreska(&[(x, 900.0), (x + 2.0, 1010.0)]), None)]);
            }
            z.dodaj_rysunki(vec![(kolko((srodek, 960.0), 110.0, 0.0), None)]);
            z.malowanie.rysunki.iter_mut().for_each(|r| r.swoj = true);
            z.zacznij(Stan::Idzie { cel: (1750.0, 1000.0), bieg: true, po: Po::Schowaj(0) }, 60.0);
            for _ in 0..40 * 60 {
                przez(&mut z, &mut sw, 1.0 / 60.0, (100.0, 100.0));
                assert!(z.przeszkody.przeskok.is_some() || odl((z.x, z.y - 40.0), (srodek, 960.0)) > 70.0, "wylądował w kółku na {srodek}: {:?}", (z.x, z.y));
            }
        }
    }
    /// Gęsty płotek przeskakuje do końca, zamiast zrezygnować w połowie.
    #[test]
    fn przechodzi_przez_gesty_plotek() {
        for (ile, co) in [(8, 30.0), (8, 45.0), (12, 45.0), (12, 60.0), (4, 90.0)] {
            let (mut z, mut sw) = nowy(500.0, 1000.0);
            for i in 0..ile {
                let x = 800.0 + co * i as f32;
                z.dodaj_rysunki(vec![(kreska(&[(x, 900.0), (x + 2.0, 1010.0)]), None)]);
            }
            z.malowanie.rysunki.iter_mut().for_each(|r| r.swoj = true);
            z.zacznij(Stan::Idzie { cel: (1800.0, 1000.0), bieg: true, po: Po::Schowaj(0) }, 60.0);
            let mut t = 0;
            while matches!(z.stan, Stan::Idzie { .. }) && t < 40 * 60 {
                przez(&mut z, &mut sw, 1.0 / 60.0, (100.0, 100.0));
                t += 1;
            }
            assert!(z.x > 1750.0, "{ile} kresek co {co}: stanął na {} po {} s", z.x, t / 60);
        }
    }
    /// Kreska wystająca ponad ekran nie wyciąga go za jego górną krawędź.
    #[test]
    fn nie_wspina_sie_ponad_ekran() {
        let (mut z, mut sw) = nowy(700.0, 400.0);
        z.dodaj_rysunki(vec![(kreska(&[(900.0, -300.0), (902.0, 450.0)]), None)]);
        z.malowanie.rysunki.iter_mut().for_each(|r| r.swoj = true);
        z.zacznij(Stan::Idzie { cel: (1300.0, 400.0), bieg: true, po: Po::Schowaj(0) }, 60.0);
        let mut najwyzej = z.y;
        for _ in 0..20 * 60 {
            przez(&mut z, &mut sw, 1.0 / 60.0, (100.0, 100.0));
            najwyzej = najwyzej.min(z.y);
        }
        assert!(najwyzej > -40.0 && z.x > 950.0, "najwyżej {najwyzej}, stoi {:?}", (z.x, z.y));
    }
    /// Półka na wysokości głowy: ani w spacerze, ani na postoju kreska nie przechodzi mu przez głowę.
    #[test]
    fn nie_staje_z_glowa_w_polce() {
        let (mut usiadl, mut zle, mut razem) = (0, 0, 0);
        for ziarno in 0..12 {
            let (mut z, mut sw) = nowy(400.0, 1030.0);
            fastrand::seed(ziarno);
            z.dodaj_rysunki(vec![(kreska(&[(700.0, 975.0), (1200.0, 965.0)]), None)]);
            z.malowanie.rysunki[0].swoj = true;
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
        z.po_gumce(1.0);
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
        z.po_gumce(1.0);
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
        z.malowanie.rysunki[0].swoj = true;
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
        z.po_gumce(1.0);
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
        // Młotek go uwalnia; w dobrym humorze od razu skacze z radości.
        z.gniew = 0.0;
        let id = z.malowanie.rysunki[0].id;
        z.malowanie.rozbij(id, (900.0, 830.0));
        z.kreski_zmienione();
        assert!(!z.w_pulapce() && z.stan == Stan::Trik(Trik::Podskoki));
        przez(&mut z, &mut sw, 1.5, (100.0, 100.0));
        assert!(z.malowanie.rysunki.is_empty());
    }
    /// Długo zamknięty: buldog złości się prędko, golden smutnieje, a labrador trzyma się najdłużej.
    #[test]
    fn dlugo_zamkniety_zlosci_sie_albo_smutnieje() {
        let mut kiedy = vec![];
        for (rasa, zly) in [("Buldog", true), ("Golden", false), ("Labrador", false)] {
            let (mut z, mut sw) = nowy(900.0, 700.0);
            z.ust.gatunek = "pies".into();
            z.g = gatunki::znajdz("pies").unwrap();
            let nr = z.g.odmiany.iter().position(|o| o.0.starts_with(rasa)).unwrap();
            z.ust.odmiany.insert("pies".into(), nr);
            dodaj(&mut z, kolko((900.0, 640.0), 190.0, 0.05));
            let mut t = 0.0;
            while !z.przeszkody.pulapka.as_ref().unwrap().dosc {
                przez(&mut z, &mut sw, 0.25, (100.0, 100.0));
                t += 0.25;
            }
            przez(&mut z, &mut sw, 1.0, (100.0, 100.0));
            assert!(z.zly() == zly && z.dymek.is_some(), "{rasa}");
            assert!(if zly { z.poza.zlosc > 0.5 && z.poza.smutek < 0.4 } else { z.poza.smutek > 0.6 && z.poza.zlosc < 0.2 }, "{rasa}: {} {}", z.poza.zlosc, z.poza.smutek);
            // Uwolniony zły tylko trochę mięknie, a smutny od razu się cieszy.
            z.malowanie.zmaz(None);
            z.kreski_zmienione();
            assert!(!z.w_pulapce() && z.zly() == zly && (z.stan == Stan::Trik(Trik::Podskoki)) != zly, "{rasa}");
            kiedy.push(t);
        }
        assert!(kiedy[0] < 25.0 && kiedy[0] < kiedy[1] && kiedy[1] < kiedy[2] && kiedy[2] < DOSC_CZEKANIA, "{kiedy:?}");
        // Udobruchany złośnik nie robi się smutny.
        let (mut z, mut sw) = nowy(900.0, 700.0);
        z.ust.gatunek = "pies".into();
        z.g = gatunki::znajdz("pies").unwrap();
        z.ust.odmiany.insert("pies".into(), z.g.odmiany.iter().position(|o| o.0.starts_with("Buldog")).unwrap());
        dodaj(&mut z, kolko((900.0, 640.0), 260.0, 0.05));
        przez(&mut z, &mut sw, 30.0, (100.0, 100.0));
        assert!(z.zly());
        z.udobruchaj(1.0);
        for _ in 0..600 {
            przez(&mut z, &mut sw, 1.0 / 60.0, (100.0, 100.0));
            assert!(z.poza.smutek < 0.8, "smutek {}", z.poza.smutek);
        }
        // Bez humorów po staremu.
        let (mut z, mut sw) = nowy(900.0, 700.0);
        z.ust.emocje = false;
        dodaj(&mut z, kolko((900.0, 640.0), 190.0, 0.05));
        przez(&mut z, &mut sw, 60.0, (100.0, 100.0));
        assert!(z.przeszkody.pulapka.as_ref().is_some_and(|p| !p.dosc) && !z.zly());
    }
    #[test]
    fn rysunek_z_nim_w_srodku_nie_wywozi_go_za_ekran() {
        for cel in [(5000.0, 640.0), (900.0, 3000.0), (900.0, -900.0), (-900.0, 640.0)] {
            let (mut z, mut sw) = nowy(900.0, 700.0);
            z.ekrany.truncate(1);
            dodaj(&mut z, kolko((900.0, 640.0), 190.0, 0.05));
            let (id, od) = (z.malowanie.rysunki[0].id, (z.malowanie.rysunki[0].x, z.malowanie.rysunki[0].y));
            for i in 1..=20 {
                let k = i as f32 / 20.0;
                z.przesun_rysunek(id, (lerp(od.0, cel.0, k), lerp(od.1, cel.1, k)));
                z.krok(&Wejscie { ekrany: z.ekrany.clone(), ..wejscie((100.0, 100.0), true) }, &mut sw);
            }
            z.kreski_zmienione();
            assert!(odl(z.w_ekranie((z.x, z.y)), (z.x, z.y)) < 6.0 && z.w_pulapce(), "{cel:?}: {:?} {:?}", z.stan, (z.x, z.y));
        }
    }
    #[test]
    fn nie_wchodzi_do_rysunku_za_ekranem() {
        for (x, wchodzi) in [(900.0, true), (2050.0, false)] {
            let (mut z, _) = nowy(700.0, 800.0);
            z.dodaj_rysunki(vec![(kreska(&[(750.0, 560.0), (900.0, 440.0), (1050.0, 560.0), (1050.0, 780.0), (750.0, 780.0), (750.0, 560.0)]), Some(0))]);
            let (id, y) = (z.malowanie.rysunki[0].id, z.malowanie.rysunki[0].y);
            z.przesun_rysunek(id, (x, y));
            z.przy_rysunku(id);
            assert_eq!(z.stan == Stan::Rysunek, wchodzi, "{x}: {:?}", z.stan);
        }
    }
    #[test]
    fn sam_nie_wychodzi_tylko_przysypia() {
        for (nr, gatunek) in ["pies", "papuga", "kot", "zaba"].iter().enumerate() {
            fastrand::seed(nr as u64);
            let (mut z, mut sw) = nowy(900.0, 1030.0);
            z.ust.gatunek = gatunek.to_string();
            z.g = gatunki::znajdz(gatunek).unwrap();
            // Łuk do dołu ekranu też zamyka.
            dodaj(&mut z, kreska(&[(740.0, 1038.0), (750.0, 820.0), (900.0, 760.0), (1050.0, 820.0), (1060.0, 1038.0)]));
            assert!(z.w_pulapce());
            let mut drzemal = 0;
            for i in 0..600 * 20 {
                // Myszka wędruje, czasem zatrzymuje się obok kółka, a co dwie minuty ktoś go głaszcze albo karmi.
                let k = if i / 200 % 3 == 0 { (1200.0, 900.0) } else { (900.0 + 700.0 * (i as f32 * 0.01).sin(), 500.0) };
                match i % 2400 {
                    1000 => z.glaszcze(70.0),
                    2200 => z.daj(z.g.jedzenie[0], None),
                    _ => {}
                }
                przez(&mut z, &mut sw, 1.0 / 20.0, k);
                drzemal += z.drzemie_w_pulapce() as u32;
                assert!(z.w_pulapce() && z.x > 730.0 && z.x < 1070.0 && z.y > 780.0, "{gatunek}, po {} s: {:?} {:?}", i / 20, z.stan, (z.x, z.y));
            }
            assert!(drzemal > 200, "{gatunek} {drzemal}");
        }
    }
    #[test]
    fn male_kolko_domek_i_kreska_przez_ekran_to_nie_pulapka() {
        for k in [kolko((900.0, 650.0), 24.0, 0.0), kreska(&[(0.0, 400.0), (1919.0, 420.0)]), kolko((900.0, 640.0), 190.0, 1.6), kolko((1500.0, 640.0), 190.0, 0.0)] {
            let (mut z, _) = nowy(900.0, 700.0);
            dodaj(&mut z, k);
            assert!(!z.w_pulapce());
        }
        let (mut z, _) = nowy(900.0, 700.0);
        z.dodaj_rysunki(vec![(kreska(&[(750.0, 560.0), (900.0, 440.0), (1050.0, 560.0), (1050.0, 780.0), (750.0, 780.0), (750.0, 560.0)]), Some(0))]);
        z.kreski_zmienione();
        assert!(!z.w_pulapce(), "domek narysowany wokół niego to dom");
    }
    #[test]
    fn kwadrat_krata_i_niedomkniety_rog_to_wiezienie() {
        // Kwadrat wzięty za domek, z rogiem niedomkniętym na 45 pikseli.
        let rogi = [(760.0, 500.0), (1040.0, 505.0), (1045.0, 760.0), (755.0, 755.0), (758.0, 545.0)];
        let (mut z, mut sw) = nowy(900.0, 720.0);
        z.dodaj_rysunki(vec![(kreska(&rogi), Some(0))]);
        z.kreski_zmienione();
        assert!(z.w_pulapce() && z.nad_glowa().is_none());
        przez(&mut z, &mut sw, 40.0, (100.0, 100.0));
        assert!(z.w_pulapce() && z.x > 760.0 && z.x < 1045.0 && z.y < 765.0, "{:?}", (z.x, z.y));
        // Kliknięcie rysunku nie wypuszcza, a „to jest domek” tak.
        let id = z.malowanie.rysunki[0].id;
        z.klik_rysunku(id);
        assert!(z.w_pulapce());
        z.malowanie.naucz(id, 0);
        z.kreski_zmienione();
        assert!(!z.w_pulapce());
        // Pręty przechodzą przez niego, więc są przed nim, a chodzi tylko wewnątrz obrysu.
        let (mut z, mut sw) = nowy(900.0, 720.0);
        let mut k = kreska(&[(760.0, 500.0), (1040.0, 505.0), (1045.0, 760.0), (755.0, 755.0), (760.0, 500.0)]);
        k.extend((1..7).flat_map(|i| kreska(&[(760.0 + 40.0 * i as f32, 500.0), (757.0 + 40.0 * i as f32, 758.0)])));
        dodaj(&mut z, k);
        assert!(z.w_pulapce() && z.nad_glowa() == Some(z.malowanie.rysunki[0].id));
        przez(&mut z, &mut sw, 40.0, (100.0, 100.0));
        assert!(z.w_pulapce() && z.x > 760.0 && z.x < 1045.0 && z.y < 765.0, "{:?}", (z.x, z.y));
        z.malowanie.rozbij(z.malowanie.rysunki[0].id, (900.0, 755.0));
        z.kreski_zmienione();
        assert!(!z.w_pulapce() && z.nad_glowa().is_none());
    }
    /// Dziura po gumce zostaje dziurą, ozdobione pudełko zostaje jego, a wrzucony tam ręką jest więźniem.
    #[test]
    fn wolny_po_gumce_i_u_siebie_po_ozdobieniu() {
        let kw = [(760.0, 500.0), (1040.0, 505.0), (1045.0, 760.0), (755.0, 755.0), (760.0, 500.0)];
        let pudelko = RZECZY.iter().position(|r| r.0 == "pudelko");
        let (mut z, mut sw) = nowy(900.0, 720.0);
        z.dodaj_rysunki(vec![(kreska(&kw), pudelko)]);
        z.kreski_zmienione();
        assert!(z.w_pulapce() && z.malowanie.wymaz((757.0, 620.0), (757.0, 620.0), 18.0));
        z.po_gumce(1.0);
        z.kreski_zmienione();
        assert!(!z.w_pulapce());
        dodaj(&mut z, kreska(&[(100.0, 200.0), (180.0, 200.0)]));
        assert!(!z.w_pulapce(), "kreska daleko obok zamknęła go z powrotem");

        let (mut z, _) = nowy(900.0, 720.0);
        z.dodaj_rysunki(vec![(kreska(&kw), pudelko)]);
        z.malowanie.rysunki[0].swoj = true;
        z.kreski_zmienione();
        assert!(!z.w_pulapce());
        let serce = kreska(&[(850.0, 600.0), (900.0, 640.0), (950.0, 600.0)]);
        let stare = z.zabierz_ruszone(&serce, 26.0);
        assert_eq!(stare.len(), 1);
        z.dodaj_dorysowany(kreska(&kw).into_iter().chain(serce).collect(), RZECZY.iter().position(|r| r.0 == "tort"), &stare);
        z.kreski_zmienione();
        assert!(!z.w_pulapce() && z.malowanie.rysunki[0].co == pudelko);
        z.chwyc();
        let mut we = wejscie((900.0, 580.0), true);
        for i in 0..150 {
            we.lewy = i < 60;
            z.krok(&we, &mut sw);
        }
        assert!(z.w_pulapce(), "{:?} {:?}", z.stan, (z.x, z.y));
    }
    /// Był w pudełku i wyszedł: nałożone na niego jest już więzieniem. Tak samo zamurowany otwarty kształt.
    #[test]
    fn dawna_wizyta_nie_chroni_przed_wiezieniem() {
        let kw = [(760.0, 500.0), (1040.0, 505.0), (1045.0, 760.0), (755.0, 755.0), (760.0, 500.0)];
        let pudelko = RZECZY.iter().position(|r| r.0 == "pudelko");
        for wyszedl in [false, true] {
            let (mut z, mut sw) = nowy(900.0, 720.0);
            z.dodaj_rysunki(vec![(kreska(&kw), pudelko)]);
            z.malowanie.rysunki[0].swoj = true;
            z.zacznij(Stan::Siedzi, 30.0);
            let r = &z.malowanie.rysunki[0];
            let (id, tu) = (r.id, (r.x, r.y));
            if wyszedl {
                z.przesun_rysunek(id, (tu.0 + 600.0, tu.1));
            }
            przez(&mut z, &mut sw, 0.1, (100.0, 100.0));
            z.przesun_rysunek(id, tu);
            z.kreski_zmienione();
            assert_eq!(z.w_pulapce(), wyszedl);
        }
        let (mut z, _) = nowy(900.0, 720.0);
        z.dodaj_rysunki(vec![(kreska(&kw[..4]), None)]);
        z.malowanie.rysunki[0].swoj = true;
        let sciana = kreska(&kw[3..]);
        let stare = z.zabierz_ruszone(&sciana, 26.0);
        assert_eq!(stare.len(), 1);
        z.dodaj_dorysowany(kreska(&kw[..4]).into_iter().chain(sciana).collect(), pudelko, &stare);
        z.kreski_zmienione();
        assert!(z.w_pulapce());
    }
    /// Klatka wystająca poza ekran nie ma tam dziury.
    #[test]
    fn klatka_za_krawedzia_ekranu_wiezi() {
        let (mut z, _) = nowy(90.0, 720.0);
        let mut k = kreska(&[(-60.0, 500.0), (220.0, 505.0), (225.0, 760.0), (-65.0, 755.0), (-60.0, 500.0)]);
        k.extend((1..7).flat_map(|i| kreska(&[(-60.0 + 40.0 * i as f32, 500.0), (-63.0 + 40.0 * i as f32, 758.0)])));
        z.dodaj_rysunki(vec![(k, RZECZY.iter().position(|r| r.0 == "klatka"))]);
        z.kreski_zmienione();
        assert!(z.w_pulapce());
    }
    /// Kształty z pliku narysowane wokół niego, w trzech wielkościach: `KSZTALTY=plik cargo test proba_wiezienia -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn proba_wiezienia() {
        let mut v = std::collections::BTreeMap::<(String, bool), u32>::new();
        let (mut z, _) = nowy(900.0, 700.0);
        for (nr, l) in std::fs::read_to_string(std::env::var("KSZTALTY").unwrap()).unwrap().lines().enumerate() {
            let (n, r) = l.split_once(' ').unwrap();
            let k: Vec<Vec<P>> = r.split('|').map(|k| k.split_whitespace().map(|q| { let (x, y) = q.split_once(',').unwrap(); (x.parse().unwrap(), y.parse().unwrap()) }).collect()).collect();
            let kr: Vec<Kreska> = k.iter().flat_map(|k| kreska(k)).collect();
            let (a, b) = crate::rysunek::ramka(&kr);
            for bok in [190.0, 260.0, 400.0] {
                let m = bok / (b.0 - a.0).min(b.1 - a.1);
                let gdzie = |p: &P| (900.0 + (p.0 - (a.0 + b.0) / 2.0) * m, 640.0 + (p.1 - (a.1 + b.1) / 2.0) * m);
                let kr: Vec<Kreska> = k.iter().flat_map(|k| kreska(&k.iter().map(gdzie).collect::<Vec<_>>())).collect();
                let w = std::mem::take(&mut z.malowanie);
                z = nowy(900.0, 700.0).0;
                z.malowanie = w;
                z.malowanie.rysunki.clear();
                let v2 = z.malowanie.rozpoznaj(&kr, 1.0);
                z.dodaj_rysunki(v2);
                z.kreski_zmienione();
                *v.entry((n.to_string(), z.w_pulapce())).or_default() += 1;
                if z.w_pulapce() == (n == "domek") {
                    println!("  {} {n} bok {bok}: pułapka {}, {:?}", nr + 1, z.w_pulapce(), z.malowanie.rysunki.iter().map(|r| r.co.map(|c| crate::rysunek::RZECZY[c].0)).collect::<Vec<_>>());
                }
            }
        }
        println!("{v:?}");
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
        z.po_gumce(1.0);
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
            let (mut z, mut sw) = nowy(900.0, 900.0);
            fastrand::seed(ziarno);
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
                            z.po_gumce(1.0);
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
                // W chowanego siedzi za krawędzią ekranu, a przez jedną klatkę 400 jednostek w głąb.
                let za = if z.stan == Stan::Zabawa { 400.0 * z.s } else { 80.0 };
                assert!(z.x > -1920.0 - za && z.x < 1920.0 + za && z.y > -400.0 && z.y < 1120.0 + za, "ziarno {ziarno}: uciekł na {:?} w {:?}", (z.x, z.y), z.stan);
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
            let (mut z, mut sw) = nowy(600.0, 1000.0);
            fastrand::seed(ziarno);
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

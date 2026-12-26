//! Wyciąganie śmiesznych obrazków zza krawędzi ekranu. Moduł jest częścią silnika (widzi jego prywatne pola).
//! Scena (`Wyciaganie`) należy do zwierzaka, a odbitka do ekranu: przerwany ją puszcza, a ona sama zjeżdża za krawędź.
use super::zabawy::{Gra, plynnie};
use super::*;
use crate::{
    media::Co,
    obrazki::{self, Obrazek},
    ptak::gorka,
};
use tiny_skia::{FillRule, Mask};

pub struct Obrazki {
    pub odbitka: Option<Odbitka>,
    /// Ile sekund do następnego własnego pomysłu.
    za: f32,
}
impl Default for Obrazki {
    fn default() -> Self {
        Obrazki { odbitka: None, za: 600.0 }
    }
}

/// Zdjęcie w białej ramce; wymiary w pikselach ekranu.
pub struct Odbitka {
    co: &'static Obrazek,
    klatki: Vec<Pixmap>,
    ekran: Prostokat,
    /// Za którą krawędzią ekranu ma schowek: -1 lewa, 1 prawa.
    n: f32,
    /// Bok od strony zwierzaka i linia ziemi.
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    ramka: f32,
    /// Przechył w stopniach i jego prędkość: sprężyna, więc ruch da się przerwać w każdej chwili.
    kat: f32,
    v_kata: f32,
    /// Prędkość ucieczki za krawędź; `None`, dopóki zwierzak się nim zajmuje.
    ucieka: Option<f32>,
    wiek: f32,
}
/// Przechył stojącej odbitki: opiera się w stronę krawędzi ekranu.
const OPARCIE: f32 = 3.5;
impl Odbitka {
    fn brzeg(&self) -> f32 {
        if self.n > 0.0 { self.ekran.x1 } else { self.ekran.x0 }
    }
    /// Gdzie stoi jej bok, gdy cała jest na ekranie; zapas mieści przechył i cień.
    fn stoi(&self) -> f32 {
        self.brzeg() - self.n * (self.w + 0.11 * self.h)
    }
    fn nr_klatki(&self) -> usize {
        (self.wiek * 1000.0 / self.co.ms.max(1) as f32) as usize % self.klatki.len()
    }
    /// Z pikseli odbitki, z (0,0) w środku dolnego boku, na ekran. Dolny róg zawsze dotyka ziemi.
    fn uklad(&self) -> Transform {
        let wyzej = self.w / 2.0 * self.kat.to_radians().sin().abs();
        Transform::from_translate(self.x + self.n * self.w / 2.0, self.y - wyzej).pre_rotate(self.kat)
    }
    fn kartka(&self) -> tiny_skia::Path {
        zaokraglony(-self.w / 2.0, -self.h, self.w / 2.0, 0.0, self.ramka * 0.45)
    }
    /// Bok od strony zwierzaka na wysokości `y` ekranu.
    fn bok(&self, y: f32) -> f32 {
        let (a, r) = (self.uklad(), self.n * self.w / 2.0);
        a.tx - a.sx * r - a.kx * (a.ty - a.ky * r - y) / a.sy
    }
    /// Zawiesza bliższy dolny róg w punkcie ekranu; dalszy ciągnie się po ziemi.
    fn zawies(&mut self, (x, y): P) {
        let kat = ((self.y - y) / self.w).clamp(0.0, 0.5).asin();
        self.x = x - self.n * self.w / 2.0 * (1.0 - kat.cos());
        (self.kat, self.v_kata) = (self.n * kat.to_degrees(), 0.0);
    }
    /// Zajmowany prostokąt bez cienia, także część za krawędzią.
    fn obrys(&self) -> Prostokat {
        let (a, w) = (self.uklad(), self.w / 2.0);
        let rogi = [(-w, 0.0), (w, 0.0), (-w, -self.h), (w, -self.h)].map(|(x, y)| (a.sx * x + a.kx * y + a.tx, a.ky * x + a.sy * y + a.ty));
        let skrajny = |f: fn(f32, f32) -> f32, os: fn(P) -> f32| rogi.into_iter().map(os).reduce(f).unwrap();
        Prostokat { x0: skrajny(f32::min, |r| r.0), y0: skrajny(f32::min, |r| r.1), x1: skrajny(f32::max, |r| r.0), y1: skrajny(f32::max, |r| r.1) }
    }
    /// Obrazek okienka i miejsce jego lewego górnego rogu. Za krawędź ekranu nie wystaje ani piksel.
    fn klatka(&self) -> Option<(Pixmap, P)> {
        let (o, e, r) = (self.obrys(), &self.ekran, self.ramka);
        let (x0, y0) = ((o.x0 - r).max(e.x0).floor(), (o.y0 - r).max(e.y0).floor());
        let (x1, y1) = ((o.x1 + r).min(e.x1).ceil(), (o.y1 + r).min(e.y1).ceil());
        let mut pm = (x1 > x0 && y1 > y0).then(|| Pixmap::new((x1 - x0) as u32, (y1 - y0) as u32))??;
        let t = self.uklad().post_translate(-x0, -y0);
        let (w, h) = (self.w, self.h);
        let zdjecie = &self.klatki[self.nr_klatki()];
        let (iw, ih) = (w - 2.0 * r, h - 4.0 * r);
        let kartka = self.kartka();
        let mut p = Plotno::nowe(&mut pm, t);
        for i in 1..5 {
            p.grupa(|p| {
                p.przesun(0.0, r * 0.14);
                p.obrysuj(&kartka, i as f32 * r * 0.26, alfa(0x14261D, 0.055));
            });
        }
        p.wypelnij(&kartka, pion(-h, 0xFFFFFF, 0.0, 0xF7F3EA));
        p.obrysuj(&kartka, (r * 0.08).max(1.0), alfa(0x14261D, 0.13));
        let (lewy, gora) = (-w / 2.0 + r, -h + r);
        let farba = PixmapPaint { quality: tiny_skia::FilterQuality::Bilinear, ..Default::default() };
        pm.draw_pixmap(0, 0, zdjecie.as_ref(), &farba, t.pre_translate(lewy, gora).pre_scale(iw / zdjecie.width() as f32, ih / zdjecie.height() as f32), None);
        // Obwódka wygładza ząbki przechylonego zdjęcia.
        Plotno::nowe(&mut pm, t).obrysuj(&zaokraglony(lewy, gora, lewy + iw, gora + ih, r * 0.12), (r * 0.16).max(1.5), 0xEDE8DC);
        Some((pm, (x0, y0)))
    }
}
fn zaokraglony(x0: f32, y0: f32, x1: f32, y1: f32, r: f32) -> tiny_skia::Path {
    let mut b = tiny_skia::PathBuilder::new();
    b.move_to(x0 + r, y0);
    b.line_to(x1 - r, y0);
    b.quad_to(x1, y0, x1, y0 + r);
    b.line_to(x1, y1 - r);
    b.quad_to(x1, y1, x1 - r, y1);
    b.line_to(x0 + r, y1);
    b.quad_to(x0, y1, x0, y1 - r);
    b.line_to(x0, y0 + r);
    b.quad_to(x0, y0, x0 + r, y0);
    b.close();
    b.finish().unwrap()
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Etap {
    Idzie,
    /// Wsuwa głowę za krawędź.
    Zaglada,
    Grzebie,
    Ciagnie,
    Pokazuje,
    /// Zamach i kopniak: odbitka wylatuje za ekran.
    Kopie,
}
pub(super) struct Wyciaganie {
    etap: Etap,
    t: f32,
    /// Skąd przesuwa się w tym etapie.
    od: f32,
    /// Jak daleko przed oś sięga, gdy siedzi, w jednostkach rysunku.
    zasieg: f32,
    /// Ile sekund obrazek postoi.
    postoi: f32,
    /// Dymek z komentarzem wisi tak długo, jak stoi obrazek.
    nr_dymka: u32,
    /// Co leciało na początku; nowy film albo piosenka kończy zabawę.
    seans: Option<Co>,
}

/// Jaką część drogi odbitka ma za sobą po każdym szarpnięciu; ostatnie wyrywa ją całą.
const SZARPNIECIA: [f32; 5] = [0.0, 0.2, 0.4, 0.6, 1.0];
const TAKT: f32 = 0.78;
/// W którym momencie kopnięcia trafia.
const CIOS: f32 = 0.43;

/// Szarpanie w chwili `t`: część drogi, zamach i siła, 0..1.
fn szarpie(t: f32) -> (f32, f32, f32) {
    let i = ((t / TAKT) as usize).min(SZARPNIECIA.len() - 2);
    let p = t / TAKT - i as f32;
    let zamach = plynnie(p, 0.0, 0.32) * (1.0 - plynnie(p, 0.32, 0.46));
    let sila = plynnie(p, 0.32, 0.44) * (1.0 - plynnie(p, 0.6, 0.95));
    // Rusza gwałtownie, a kończy łagodnie.
    let ruch = 1.0 - (1.0 - ((p - 0.36) / 0.4).clamp(0.0, 1.0)).powi(3);
    (lerp(SZARPNIECIA[i], SZARPNIECIA[i + 1], ruch) - 0.03 * zamach, zamach, sila)
}

/// Sąsiedni monitor dzieli od krawędzi najwyżej pasek zadań.
const SASIAD: f32 = 400.0;
/// Czy na wysokości od `y - wys` do `y` tuż za krawędzią `n` ekranu `e` nie ma innego monitora.
fn zewnetrzna(ekrany: &[Prostokat], e: &Prostokat, n: f32, y: f32, wys: f32) -> bool {
    !ekrany.iter().any(|o| {
        let obok = if n > 0.0 { o.x1 > e.x1 + 1.0 && o.x0 < e.x1 + SASIAD } else { o.x0 < e.x0 - 1.0 && o.x1 > e.x0 - SASIAD };
        obok && o.y0 < y && o.y1 > y - wys
    })
}

impl Silnik {
    /// Wielkość zdjęcia i ramki: podobne pole dla pionów i poziomów, a małe zwierzaki ciągną trochę większe, żeby było co oglądać.
    fn wymiary(&self, o: &Obrazek, e: &Prostokat) -> (f32, f32, f32) {
        let bok = 460.0 * self.s / self.g.wielkosc.sqrt();
        let (w, h) = (o.w as f32, o.h as f32);
        let k = (bok / (w * h).sqrt()).min(0.42 * (e.x1 - e.x0) / w).min(0.5 * (e.y1 - e.y0) / h);
        ((w * k).round(), (h * k).round(), (0.045 * (w * h).sqrt() * k).round().max(4.0))
    }
    /// Ekran, strona i linia ziemi: najpierw ekran zwierzaka, potem coraz dalsze.
    fn krawedz(&self, o: &Obrazek) -> Option<(Prostokat, f32, f32)> {
        let mut ekrany = self.ekrany.clone();
        let daleko = |e: &Prostokat| odl((self.x, self.y - 1.0), (self.x.clamp(e.x0, e.x1), (self.y - 1.0).clamp(e.y0, e.y1)));
        ekrany.sort_by(|a, b| daleko(a).total_cmp(&daleko(b)));
        ekrany.iter().find_map(|e| {
            let (w, h, r) = self.wymiary(o, e);
            let (s, d) = (self.s, self.domek);
            let wys = (h + 5.0 * r).max(170.0 * s);
            let dol = e.y1 - 2.0;
            // Tu, na dole, nad domkiem albo tuż nad i pod sąsiednim monitorem.
            let mut wysokosci = vec![self.y.clamp(e.y0 + wys, dol.max(e.y0 + wys)), dol, d.1 - 310.0 * s];
            wysokosci.extend(ekrany.iter().flat_map(|q| [q.y0 - 2.0, q.y1 + wys + 2.0]));
            let ocena = |n: f32, y: f32| {
                let brzeg = if n > 0.0 { e.x1 } else { e.x0 };
                let na_domku = self.ust.domek && (brzeg - d.0).abs() < w + 350.0 * s && y > d.1 - 300.0 * s && y - wys < d.1;
                ((!self.ust.caly_ekran || self.ust.grawitacja) && y < dol - 20.0) as u8 * 2 + na_domku as u8
            };
            // W rogu gry tylko z lewej, bo z prawej jest minimapa.
            let boki = [-1.0, 1.0].into_iter().filter(|n| *n < 0.0 || !self.seans.bez_uwag).filter_map(|n| {
                let dobre = wysokosci.iter().filter(|y| **y >= e.y0 + wys && **y <= dol && zewnetrzna(&ekrany, e, n, **y, wys));
                dobre.map(|y| (ocena(n, *y), n, *y)).min_by_key(|m| m.0)
            });
            let boki: Vec<_> = boki.collect();
            let najlepsza = boki.iter().map(|m| m.0).min()?;
            let boki: Vec<_> = boki.into_iter().filter(|m| m.0 == najlepsza).collect();
            fastrand::choice(boki).map(|(_, n, y)| (*e, n, y))
        })
    }
    /// Idzie po następny obrazek. Zwraca false, gdy nie ma czego albo skąd wyciągnąć.
    pub fn wyciagnij_obrazek(&mut self) -> bool {
        self.obrazki.za = los(480.0, 900.0);
        let Some(co) = obrazki::losowy(&mut self.worki) else { return false };
        let Some((ekran, n, y)) = self.krawedz(co) else { return false };
        let (w, h, ramka) = self.wymiary(co, &ekran);
        // Większych klatek nie ma po co robić: pliki mają do 420 pikseli, a rozpakowanie trwałoby zbyt długo.
        let k = (520.0 / w.max(h)).min(1.0);
        let Some(klatki) = obrazki::wczytaj(co, (w * k) as u32, (h * k) as u32) else { return false };
        self.wyjdz_z_domku();
        self.rzecz = None;
        self.w_pysku = None;
        self.przerwij_zabawe();
        self.zacznij(Stan::Zabawa, f32::MAX);
        let o = Odbitka { co, klatki, ekran, n, x: 0.0, y, w: w + 2.0 * ramka, h: h + 4.0 * ramka, ramka, kat: 0.0, v_kata: 0.0, ucieka: None, wiek: 0.0 };
        self.obrazki.odbitka = Some(Odbitka { x: o.brzeg() + n * 99.0, ..o });
        self.zabawy.gra = Some(Gra::Obrazek(Wyciaganie { etap: Etap::Idzie, t: 0.0, od: self.x, zasieg: self.przed_siebie(), postoi: los(14.0, 18.0), nr_dymka: 0, seans: self.seans.co() }));
        true
    }
    /// Sam z siebie, w spokojnej chwili. Zwraca, czy poszedł.
    pub(super) fn sam_wyciagnie(&mut self, kursor_zywy: bool) -> bool {
        let u = &self.ust;
        u.obrazki && !u.cisza && !u.ukryty && !self.drugi_psoci && !self.grzeczny && kursor_zywy && self.obrazki.za <= 0.0 && self.foch <= 0.0 && self.rzecz.is_none() && self.wyciagnij_obrazek()
    }
    /// Kliknięta odbitka wylatuje za ekran.
    pub fn klik_obrazka(&mut self) {
        self.sluch.uslysz();
        self.od_uwagi = 0.0;
        match &mut self.zabawy.gra {
            Some(Gra::Obrazek(g)) if g.etap == Etap::Pokazuje => (g.etap, g.t) = (Etap::Kopie, 0.0),
            Some(Gra::Obrazek(g)) if g.etap == Etap::Ciagnie => self.zacznij(Stan::Siedzi, 3.0),
            _ => {}
        }
    }
    /// Głaskany przy obrazku cieszy się i pokazuje go dalej.
    pub(super) fn poglaskany_przy_obrazku(&mut self) -> bool {
        let pokazuje = matches!(&self.zabawy.gra, Some(Gra::Obrazek(g)) if g.etap == Etap::Pokazuje);
        if pokazuje {
            if !self.zly() {
                self.serca();
            }
            self.zaprzyjaznij(1);
        }
        pokazuje
    }
    /// Odbitka znika od razu, a zwierzak wraca do siebie: schowany, gra na cały ekran, inny układ monitorów.
    pub(super) fn zabierz_obrazek(&mut self) {
        self.odloz_obrazek();
        self.obrazki.odbitka = None;
    }
    /// Grzecznie: puszcza odbitkę, a ona zjeżdża za krawędź.
    pub(super) fn odloz_obrazek(&mut self) {
        if matches!(self.zabawy.gra, Some(Gra::Obrazek(_))) {
            self.zacznij(Stan::Siedzi, 3.0);
        }
    }
    /// Obrazek już stoi, więc wystarczy mniej klatek na sekundę.
    pub(super) fn pokazuje_obrazek(&self) -> bool {
        matches!(&self.zabawy.gra, Some(Gra::Obrazek(g)) if g.etap == Etap::Pokazuje && g.t > 1.5)
    }
    /// Mierzy rysunek, bo każdy gatunek ma inny pyszczek, rogi i czapkę.
    fn przed_siebie(&self) -> f32 {
        let skala = 0.5;
        let z = Poza { siad: 1.0, pysk: 1.0, patrz: (1.0, 0.0), stroj: self.ust.stroj, ..Default::default() };
        let pm = obraz_z(skala, MARG, |p| rysuj(p, self.postac(), &z));
        let w = pm.width() as usize;
        let prawy = pm.pixels().iter().enumerate().filter(|(_, q)| q.alpha() > 90).map(|(i, _)| i % w).max().unwrap_or(0);
        prawy as f32 / skala - MARG[0] - OS
    }
    /// Jak wysoko nad ziemią kończy się rysunek (uszy, rogi, czapka), gdy zwierzak stoi albo siedzi.
    pub fn czubek(&self) -> f32 {
        let skala = 0.5;
        let gora = |siad: f32| {
            let pm = obraz_z(skala, MARG, |p| rysuj(p, self.postac(), &Poza { siad, stroj: self.ust.stroj, ..Default::default() }));
            let nr = pm.pixels().iter().position(|q| q.alpha() > 90).unwrap_or(0);
            ZIEMIA + MARG[1] - (nr / pm.width() as usize) as f32 / skala
        };
        gora(0.0).max(gora(1.0))
    }
    /// Gdzie na płótnie trzyma kartkę w zębach i dokąd sięga przy tym łapka.
    fn buzia(&self) -> (P, P) {
        let m = miejsce_pyska(self.postac(), &self.poza);
        // Długie pyski mają buzię niżej.
        let (dx, dy) = match self.g.id {
            "krokodyl" => (14.0, 9.0),
            "hipopotam" | "nosorozec" | "kapibara" => (0.0, 8.0),
            _ => (0.0, 0.0),
        };
        ((m.0 + dx, m.1 + dy), (m.0 + 38.0, m.1 + 28.0))
    }
    /// Bliższa przednia łapka sięga do punktu płótna `cel`, a ptak podnosi skrzydło; `w` = jak mocno, 0..1.
    fn wyciagnij_lapke(&self, c: &mut Cele, w: f32, cel: P) {
        // Żyrafa cała jest narysowana mniejsza.
        let k = if self.g.id == "zyrafa" { gatunki::zyrafa::CALA } else { 1.0 };
        c.chwyt = (w, (OS + (cel.0 - OS) / k, ZIEMIA + (cel.1 - ZIEMIA) / k));
        if self.postac().ptak() {
            (c.slupek, c.lapki) = (w, (0.0, 0.7 * w));
        }
    }
    fn skomentuj(&mut self, g: &mut Wyciaganie, id: &str) {
        let swoje: Vec<_> = teksty::sekcja(self.g.komentarze, "obrazki").into_iter().filter_map(|l| l.split_once(':')).filter(|(i, _)| i.trim() == id).map(|(_, t)| t.trim()).collect();
        let t = fastrand::choice(swoje).map_or_else(|| self.ogolne("obrazek", ""), String::from);
        self.kolejka.retain(|k| k.1);
        self.dymek.take_if(|d| !d.wazny && !d.czeka());
        self.mow(t);
        // Gdy wisi przypomnienie, komentarz czeka w kolejce jak zwykłe gadanie.
        if let Some(d) = self.dymek.as_mut().filter(|d| !d.wazny && !d.czeka()) {
            d.zostalo = d.zostalo.max(6.0);
            g.nr_dymka = d.nr;
        }
    }

    pub(super) fn krok_wyciagania(&mut self, g: &mut Wyciaganie, dt: f32, c: &mut Cele) -> P {
        let co = self.seans.co();
        let Some(o) = self.obrazki.odbitka.as_ref().filter(|_| co.is_none() || co == g.seans) else {
            self.zacznij(Stan::Siedzi, 1.0);
            self.zza_krawedzi();
            return (0.0, 0.0);
        };
        let (s, n, brzeg, stoi, y, id) = (self.s, o.n, o.brzeg(), o.stoi(), o.y, o.co.id);
        g.t += dt;
        let t = g.t;
        let na = |g: &mut Wyciaganie, etap, x| (g.etap, g.t, g.od) = (etap, 0.0, x);
        let teraz = |kiedy: f32| t >= kiedy && t - dt < kiedy;
        if g.etap != Etap::Idzie {
            dojdz(&mut self.y, y, 12.0, dt);
            (self.v, self.kier) = ((0.0, 0.0), n);
            self.uklad = Uklad::default();
        }
        let przed = self.x;
        let siada = stoi - n * (g.zasieg + 12.0) * s;
        match g.etap {
            Etap::Idzie => match self.biegnij((brzeg - n * 105.0 * s, y), c) {
                Some(_) if t > 25.0 => self.zacznij(Stan::Siedzi, 2.0),
                Some(v) => return v,
                None => na(g, Etap::Zaglada, self.x),
            },
            Etap::Zaglada => {
                // Mały krok w tył i całą głową za krawędź.
                self.x = lerp(g.od, brzeg + n * 20.0 * s, plynnie(t, 0.22, 0.75)) - n * 9.0 * s * plynnie(t, 0.0, 0.2) * (1.0 - plynnie(t, 0.2, 0.4));
                self.uklad.obrot = n * (10.0 * plynnie(t, 0.3, 0.75) - 5.0 * plynnie(t, 0.0, 0.2) * (1.0 - plynnie(t, 0.2, 0.4)));
                c.patrz = (0.8, 0.0);
                if t > 0.8 {
                    na(g, Etap::Grzebie, self.x);
                }
            }
            Etap::Grzebie => {
                // Dwie tury szperania, potem zamiera: znalazł!
                let zapal = plynnie(t, 0.0, 0.15) * (1.0 - plynnie(t, 0.85, 0.95)) + plynnie(t, 1.1, 1.2) * (1.0 - plynnie(t, 1.95, 2.05));
                let f = (t * 21.0).sin();
                self.uklad = Uklad { obrot: n * (10.0 + 6.0 * f * zapal), dx: n * 5.0 * (t * 10.5).cos() * zapal, lot: 5.0 * f.max(0.0) * zapal, ..Default::default() };
                c.radosc = 0.6;
                c.ruch = 1.2 * zapal;
                self.poza.krok = (self.poza.krok + dt * 2.2 * zapal).fract();
                if zapal > 0.5 && fastrand::f32() < dt * 13.0 && self.czastki.len() < 40 {
                    // Zza krawędzi wylatują drobiazgi, które akurat przeszkadzały.
                    let kolor = *fastrand::choice(&[0xF25353, 0xFFC93C, 0x43B88C, 0x4B93D8, 0xE67BC0]).unwrap();
                    self.czastki.push(Czastka { znak: Znak::Okruch(kolor), x: OS + (brzeg - self.x) / s - n * 4.0, y: los(110.0, 170.0), vx: -n * los(50.0, 130.0), vy: los(-150.0, -60.0), zycie: 1.0 });
                }
                if t > 2.35 {
                    na(g, Etap::Ciagnie, self.x);
                }
            }
            Etap::Ciagnie => {
                let (droga, zamach, sila) = szarpie(t);
                let pysk = miejsce_pyska(self.postac(), &Poza { typ: self.poza.typ, ..Default::default() }).0 - OS;
                self.x = lerp(g.od, stoi - n * pysk * s, droga);
                self.uklad = Uklad { obrot: n * (7.0 * zamach - 13.0 * sila), sx: 1.0 + 0.08 * sila - 0.05 * zamach, sy: 1.0 - 0.07 * sila - 0.03 * zamach, ..Default::default() };
                (c.pysk, c.patrz, c.mrug) = (0.45, (0.7, 0.0), 0.7 * sila);
                self.wyciagnij_lapke(c, plynnie(t, 0.0, 0.3), self.buzia().1);
                c.ruch = 0.5 + 0.9 * sila;
                if sila > 0.5 && fastrand::f32() < dt * 12.0 {
                    self.znak(Znak::Para, OS - n * 20.0, 200.0);
                }
                if t > TAKT * (SZARPNIECIA.len() - 1) as f32 - 0.2 {
                    // Wyskoczyła: leci z nią do tyłu.
                    self.sluch.przy_okazji("skok");
                    for x in [-60.0, 0.0, 50.0] {
                        self.znak(Znak::Gwiazdka, OS + x, 55.0);
                    }
                    na(g, Etap::Pokazuje, self.x);
                }
            }
            Etap::Pokazuje => {
                let skok = plynnie(t, 0.0, 0.38);
                self.x = lerp(g.od, siada, skok);
                let osiad = 0.13 * (-(t - 0.34).max(0.0) * 7.0).exp() * ((t - 0.34).max(0.0) * 20.0).sin();
                // Co kilka sekund chichocze z tego, co znalazł.
                let u = (t + 2.6) % 6.0;
                let smiech = plynnie(u, 4.4, 4.6) * (1.0 - plynnie(u, 5.6, 5.8));
                self.uklad = Uklad { lot: 20.0 * (skok * PI).sin() + 5.0 * smiech * (t * 13.0).sin().abs(), obrot: -n * 9.0 * (skok * PI).sin(), sx: 1.0 + osiad, sy: 1.0 - osiad, ..Default::default() };
                self.wyciagnij_lapke(c, 1.0 - plynnie(t, 0.0, 0.25), self.buzia().1);
                c.siad = (t > 0.15) as u8 as f32;
                c.radosc = if t < 1.6 { 1.0 } else { smiech };
                // Zerka to na obrazek, to na nas.
                c.patrz = if t < 1.0 || u % 3.0 < 1.7 { (1.0, -0.25) } else { self.patrz_na(self.kursor) };
                if teraz(0.7) {
                    self.skomentuj(g, id);
                }
                if let Some(d) = self.dymek.as_mut().filter(|d| d.nr == g.nr_dymka) {
                    d.zostalo = d.zostalo.max(0.5);
                }
                if t > g.postoi {
                    na(g, Etap::Kopie, self.x);
                }
            }
            Etap::Kopie => {
                dojdz(&mut self.x, siada, 10.0, dt);
                let zamach = plynnie(t, 0.0, 0.28) * (1.0 - plynnie(t, 0.32, CIOS));
                let cios = plynnie(t, 0.32, CIOS) * (1.0 - plynnie(t, 0.55, 1.0));
                // Łapka trafia w bok kartki dokładnie w chwili ciosu, a rozpęd niesie ciało jeszcze kawałek dalej.
                let (lapka, skok) = ((OS + g.zasieg - 4.0, 150.0), Uklad { obrot: 8.0, lot: 9.0, ..Default::default() });
                let trafia = skok.punkt(lapka);
                if let Some(o) = self.obrazki.odbitka.as_ref().filter(|o| o.ucieka.is_none()) {
                    g.od = o.bok(self.y + (trafia.1 - ZIEMIA) * s);
                }
                let dolot = (g.od - self.x) * n / s - (trafia.0 - OS) - 5.0;
                let dx = dolot * cios - 14.0 * zamach + 9.0 * gorka(t, CIOS, CIOS + 0.3);
                self.uklad = Uklad { dx: n * dx, obrot: n * (skok.obrot * cios - 12.0 * zamach), sy: 1.0 - 0.07 * zamach, sx: 1.0 + 0.05 * zamach, lot: skok.lot * cios };
                self.wyciagnij_lapke(c, plynnie(t, 0.08, 0.3) * (1.0 - plynnie(t, 0.6, 0.95)), lerp_p((lapka.0 - 34.0, lapka.1 + 8.0), lapka, cios));
                (c.radosc, c.patrz) = (if t > CIOS { 1.0 } else { 0.0 }, (1.0, 0.0));
                if teraz(CIOS) {
                    self.sluch.przy_okazji("tup");
                    for y in [-24.0, 0.0, 24.0] {
                        self.znak(Znak::Gwiazdka, OS + (g.od - self.x) / s, trafia.1 + y);
                    }
                    if let Some(o) = &mut self.obrazki.odbitka {
                        o.ucieka = Some(620.0 * s);
                    }
                }
                if t > 1.25 {
                    self.zacznij(Stan::Siedzi, 3.0);
                    self.poza.radosc = 1.0;
                }
            }
        }
        // Tyłem łapki przebierają w drugą stronę.
        if g.etap != Etap::Pokazuje {
            self.przebieraj((self.x - przed) * n);
        }
        (0.0, 0.0)
    }

    /// Odbitka: trzymana pyszczkiem, stojąca albo zjeżdżająca za krawędź. Woła to każdy krok silnika.
    pub(super) fn krok_obrazka(&mut self, dt: f32) {
        self.obrazki.za -= dt;
        let Some(o) = &self.obrazki.odbitka else { return };
        let (s, n, stoi) = (self.s, o.n, o.stoi());
        let etap = if let Some(Gra::Obrazek(g)) = &self.zabawy.gra { Some(g.etap) } else { None };
        let m = self.buzia().0;
        let rog = self.uklad_klatki().punkt((m.0 - 4.0, m.1 + 9.0));
        let rog = (self.x + (rog.0 - OS) * s, self.y + (rog.1 - ZIEMIA) * s);
        let o = self.obrazki.odbitka.as_mut().unwrap();
        let mut cel = OPARCIE;
        match etap {
            Some(Etap::Idzie | Etap::Zaglada | Etap::Grzebie) => return,
            // Historyjka rusza dopiero, gdy ją widać: `wiek` stoi.
            Some(Etap::Ciagnie) => return o.zawies(rog),
            Some(_) if o.ucieka.is_none() => dojdz(&mut o.x, stoi, 14.0, dt),
            _ => {
                // Puszczona rusza powoli, a kopnięta od razu szybko.
                let v = o.ucieka.get_or_insert(0.0);
                *v += 3600.0 * s * dt;
                o.x += n * *v * dt;
                cel = 15.0;
            }
        }
        o.wiek += dt;
        o.v_kata += ((n * cel - o.kat) * 170.0 - o.v_kata * 8.0) * dt;
        o.kat += o.v_kata * dt;
        if o.ucieka.is_some() && (o.x - o.brzeg()) * n > 40.0 * s {
            self.obrazki.odbitka = None;
        }
    }
    /// Róg trzymanej kartki leży przed żuchwą. Okno odbitki jest pod zwierzakiem, więc wystarczy w tym miejscu go zetrzeć.
    pub(super) fn kartka_przed_zuchwa(&self, k: &mut Pixmap) {
        let (Some(Gra::Obrazek(Wyciaganie { etap: Etap::Ciagnie, .. })), Some(o)) = (&self.zabawy.gra, &self.obrazki.odbitka) else { return };
        let (s, u, m) = (self.s, self.uklad_klatki(), self.buzia().0);
        // Pod spodem zostaje wcięcie na łapkę.
        let zuchwa = plama(&[(-12., 1.), (4., 3.), (30., -1.), (50., -6.), (84., -14.), (86., 30.), (58., 28.), (52., 13.), (36., 11.), (18., 21.), (-8., 24.), (-14., 14.)].map(|(x, y)| u.punkt((m.0 + x, m.1 + y))));
        let mut maska = Mask::new(k.width(), k.height()).unwrap();
        maska.fill_path(&zuchwa, FillRule::Winding, true, Transform::from_row(s, 0.0, 0.0, s, MARG[0] * s, MARG[1] * s));
        let farba = tiny_skia::Paint { blend_mode: tiny_skia::BlendMode::DestinationOut, anti_alias: true, ..Default::default() };
        let t = o.uklad().post_translate(-(self.x - (OS + MARG[0]) * s).round(), -(self.y - (ZIEMIA + MARG[1]) * s).round());
        k.fill_path(&o.kartka(), &farba, FillRule::Winding, t, Some(&maska));
    }
    /// Zmienia się tylko wtedy, gdy jest co odrysować: klatka, położenie albo przechył.
    pub fn widok_obrazka(&self) -> Option<(usize, i32, i32)> {
        self.obrazki.odbitka.as_ref().map(|o| (o.nr_klatki(), (o.x * 2.0) as i32, (o.kat * 20.0) as i32))
    }
    pub fn klatka_obrazka(&self) -> Option<(Pixmap, P)> {
        self.obrazki.odbitka.as_ref()?.klatka()
    }
    /// Ekran bez miejsca zajętego przez obrazek: tu mieści się dymek.
    pub fn miejsce_dymka(&self) -> Prostokat {
        let mut e = self.ekran_przy((self.x, self.y));
        if let Some(o) = self.obrazki.odbitka.as_ref().filter(|o| o.ekran == e) {
            let bok = if o.ucieka.is_some() { o.stoi() } else { o.x };
            if o.n > 0.0 { e.x1 = e.x1.min(bok) } else { e.x0 = e.x0.max(bok) }
        }
        e
    }
    /// Przerwany z głową za krawędzią wsuwa się z powrotem płynnie, a nie przeskokiem.
    pub(super) fn zza_krawedzi(&mut self) {
        let (x, y) = (self.x, self.y);
        (self.x, self.y) = self.w_ekranie((x, y));
        self.poprzedni.0.dx += (x - self.x) / self.s;
        self.poprzedni.0.lot += (self.y - y) / self.s;
    }
    /// Zwierzaka nie widać za krawędzią, zza której wyciąga.
    pub(super) fn za_krawedzia(&self, g: &Wyciaganie) -> Option<Prostokat> {
        const DALEKO: f32 = 1e6;
        let o = self.obrazki.odbitka.as_ref().filter(|_| g.etap != Etap::Idzie)?;
        let wszedzie = Prostokat { x0: -DALEKO, y0: -DALEKO, x1: DALEKO, y1: DALEKO };
        Some(if o.n > 0.0 { Prostokat { x0: o.ekran.x1, ..wszedzie } } else { Prostokat { x1: o.ekran.x0, ..wszedzie } })
    }
}

#[cfg(test)]
mod testy {
    use super::super::testy::{Atrapa, EKRANY, silnik};
    use super::*;

    fn ekran(x0: f32, y0: f32, x1: f32, y1: f32) -> Prostokat {
        Prostokat { x0, y0, x1, y1 }
    }
    fn klatka(z: &mut Silnik, sw: &mut Atrapa, ekrany: &[Prostokat]) {
        z.krok(&Wejscie { dt: 1.0 / 60.0, kursor: (700.0, 300.0), lewy: false, bezczynny: 5.0, ekrany: ekrany.to_vec() }, sw);
    }
    fn przez(z: &mut Silnik, sw: &mut Atrapa, sek: f32) {
        (0..(sek * 60.0) as u32).for_each(|_| klatka(z, sw, &EKRANY));
    }
    fn etap(z: &Silnik) -> Option<Etap> {
        if let Some(Gra::Obrazek(g)) = &z.zabawy.gra { Some(g.etap) } else { None }
    }
    /// Zwierzak tuż przy prawej krawędzi, gotowy do wyciągania.
    fn przy_krawedzi(id: &str) -> (Silnik, Atrapa) {
        let (mut z, mut sw) = (silnik(), Atrapa::default());
        z.g = gatunki::znajdz(id).unwrap();
        z.ustaw_skale(1.0);
        z.ust.domek = false;
        przez(&mut z, &mut sw, 0.1);
        (z.x, z.y) = (1700.0, 700.0);
        assert!(z.wyciagnij_obrazek());
        (z, sw)
    }

    #[test]
    fn wybiera_tylko_zewnetrzne_krawedzie() {
        let Some(o) = obrazki::LISTA.first() else { return };
        let (a, b, c) = (ekran(0.0, 0.0, 1920.0, 1032.0), ekran(1920.0, 0.0, 3840.0, 1032.0), ekran(3840.0, 0.0, 5760.0, 1032.0));
        let pod = ekran(0.0, 1080.0, 1920.0, 2112.0);
        let schodek = ekran(1920.0, 600.0, 3840.0, 1632.0);
        let z_paskiem = ekran(1980.0, 0.0, 3840.0, 1032.0);
        // Układ, gdzie stoi zwierzak i jakie (ekran, strona) może wybrać.
        let przypadki: [(&[Prostokat], P, &[(usize, f32)]); 11] = [
            (&[a], (900.0, 700.0), &[(0, -1.0), (0, 1.0)]),
            (&[a, b], (900.0, 700.0), &[(0, -1.0)]),
            (&[a, b], (2500.0, 700.0), &[(1, 1.0)]),
            (&EKRANY, (900.0, 700.0), &[(0, 1.0)]),
            (&EKRANY, (-900.0, 700.0), &[(1, -1.0)]),
            (&[a, pod], (900.0, 700.0), &[(0, -1.0), (0, 1.0)]),
            (&[a, pod], (900.0, 1900.0), &[(1, -1.0), (1, 1.0)]),
            // Środkowy nie ma własnej krawędzi: idzie na bliższy z sąsiadów.
            (&[a, b, c], (2200.0, 700.0), &[(0, -1.0)]),
            (&[a, b, c], (3700.0, 700.0), &[(2, 1.0)]),
            // Nad schodkiem prawa krawędź pierwszego jest wolna, a pod nim lewa drugiego.
            (&[a, schodek], (900.0, 500.0), &[(0, -1.0), (0, 1.0)]),
            // Szpara na pionowy pasek zadań to nadal łączenie ekranów.
            (&[a, z_paskiem], (900.0, 700.0), &[(0, -1.0)]),
        ];
        for (nr, (ekrany, gdzie, moze)) in przypadki.into_iter().enumerate() {
            let mut z = silnik();
            (z.ust.domek, z.ust.caly_ekran) = (false, true);
            z.ekrany = ekrany.to_vec();
            (z.x, z.y) = gdzie;
            let mut byly = vec![];
            for _ in 0..60 {
                let (e, n, y) = z.krawedz(o).unwrap();
                let i = ekrany.iter().position(|q| *q == e).unwrap();
                assert!(moze.contains(&(i, n)), "układ {nr}: ekran {i}, strona {n}");
                let (_, h, r) = z.wymiary(o, &e);
                assert!(y <= e.y1 && y - h - 5.0 * r >= e.y0 && zewnetrzna(ekrany, &e, n, y, h + 5.0 * r), "układ {nr}: wysokość {y}");
                byly.push((i, n));
            }
            assert!(moze.iter().all(|m| byly.contains(m)), "układ {nr}: tylko {byly:?}");
        }
    }

    #[test]
    fn pelny_przebieg_i_powrot_do_zycia() {
        for id in ["pies", "kot", "papuga", "slon", "zolw", "zyrafa", "chomik"] {
            for _ in 0..obrazki::LISTA.len().min(4) {
                let (mut z, mut sw) = przy_krawedzi(id);
                let (mut etapy, mut skomentowal) = (vec![], false);
                for i in 0..70 * 60 {
                    klatka(&mut z, &mut sw, &EKRANY);
                    if let Some(e) = etap(&z) {
                        if etapy.last() != Some(&e) {
                            etapy.push(e);
                        }
                    }
                    // Rysowanie jest powolne, więc ogląda co dziewiątą klatkę.
                    if let Some((pm, (x, y))) = (i % 9 == 0).then(|| z.klatka_obrazka()).flatten() {
                        let e = &EKRANY[0];
                        assert!(x >= e.x0 && y >= e.y0 && x + pm.width() as f32 <= e.x1 && y + pm.height() as f32 <= e.y1, "{id}: wystaje poza ekran");
                    }
                    if z.pokazuje_obrazek() && i % 45 == 0 {
                        let o = z.obrazki.odbitka.as_ref().unwrap();
                        let (r, m) = (o.obrys(), z.miejsce_dymka());
                        assert!(r.x1 <= 1920.0 && r.y1 <= o.y + 1.0, "{id}: {r:?}");
                        // Najdalszy piksel zwierzaka (bez cienia) jest przed ramką.
                        let pm = z.klatka();
                        let prawy = pm.pixels().iter().enumerate().filter(|(_, q)| q.alpha() > 200).map(|(i, _)| i as u32 % pm.width()).max().unwrap();
                        let prawy = z.x - (OS + MARG[0]) * z.s + prawy as f32;
                        assert!(prawy < r.x0 + 1.0, "{id}: zwierzak sięga do {prawy}, a obrazek stoi od {}", r.x0);
                        assert!(m.x1 <= r.x0 + 0.05 * o.h && m.x1 > z.x);
                        skomentowal |= z.dymek.is_some();
                    }
                    if etap(&z).is_none() && z.obrazki.odbitka.is_none() {
                        break;
                    }
                }
                assert_eq!(etapy, [Etap::Idzie, Etap::Zaglada, Etap::Grzebie, Etap::Ciagnie, Etap::Pokazuje, Etap::Kopie], "{id}");
                assert!(skomentowal && z.obrazki.odbitka.is_none() && !z.zabawa_trwa(), "{id}");
                assert_eq!(z.w_ekranie((z.x, z.y)), (z.x, z.y));
                przez(&mut z, &mut sw, 20.0);
            }
        }
    }

    #[test]
    fn mozna_przerwac_w_kazdej_chwili() {
        if obrazki::LISTA.is_empty() {
            return;
        }
        type Przerwa = fn(&mut Silnik);
        let sposoby: [(&str, bool, Przerwa); 9] = [
            ("wołanie", false, |z| z.zawolaj()),
            ("złapanie", false, |z| z.chwyc()),
            ("koniec z menu", false, |z| z.zabawa(super::super::zabawy::KONIEC)),
            ("inna zabawa", false, |z| z.zabawa(super::super::zabawy::PREZENT)),
            ("film", false, |z| z.seans.gra = Some(crate::media::Gra { co: Co::Film, tytul: "Film".into(), wykonawca: String::new(), okno: 0 })),
            ("cisza", false, |z| z.przeladuj(Ustawienia { cisza: true, ..z.ust.clone() }, 1.0)),
            ("inny gatunek", false, |z| z.przeladuj(Ustawienia { gatunek: "kot".into(), ..z.ust.clone() }, 1.0)),
            ("ukrycie", true, |z| z.przeladuj(Ustawienia { ukryty: true, ..z.ust.clone() }, 1.0)),
            ("pełny ekran", true, |z| z.przestan()),
        ];
        for (nazwa, od_razu, przerwij) in sposoby {
            for i in 0..14 {
                let (mut z, mut sw) = przy_krawedzi("pies");
                przez(&mut z, &mut sw, 0.3 + i as f32 * 0.75);
                assert!(etap(&z).is_some());
                przerwij(&mut z);
                assert!(!od_razu || z.obrazki.odbitka.is_none(), "{nazwa} {i}");
                przez(&mut z, &mut sw, 3.0);
                assert!(etap(&z).is_none() && z.obrazki.odbitka.is_none(), "{nazwa} {i}: obrazek został");
                assert!(EKRANY.iter().any(|e| e.zawiera((z.x, z.y - 1.0))), "{nazwa} {i}: {:?}", (z.x, z.y));
            }
        }
        // Odłączony monitor zabiera obrazek od razu.
        let (mut z, mut sw) = przy_krawedzi("pies");
        przez(&mut z, &mut sw, 8.0);
        klatka(&mut z, &mut sw, &EKRANY[1..]);
        assert!(etap(&z).is_none() && z.obrazki.odbitka.is_none());
    }

    #[test]
    fn klik_zamyka_a_glaskanie_nie_przerywa() {
        if obrazki::LISTA.is_empty() {
            return;
        }
        let (mut z, mut sw) = przy_krawedzi("kot");
        while !z.pokazuje_obrazek() {
            klatka(&mut z, &mut sw, &EKRANY);
        }
        z.poglaszcz();
        przez(&mut z, &mut sw, 1.0);
        assert!(z.pokazuje_obrazek());
        // Stojące zdjęcie nie każe się odrysowywać.
        let zmiany = (0..60).filter(|_| {
            let przed = z.widok_obrazka();
            klatka(&mut z, &mut sw, &EKRANY);
            z.widok_obrazka() != przed
        });
        assert!(zmiany.count() <= 25);
        z.klik_obrazka();
        assert_eq!(etap(&z), Some(Etap::Kopie));
        przez(&mut z, &mut sw, 1.3);
        assert!(etap(&z).is_none() && z.obrazki.odbitka.is_none());
    }

    /// Bok kartki siedzi w pyszczku, historyjka czeka na koniec ciągnięcia, a łapka trafia w bok w chwili odlotu.
    #[test]
    fn trzyma_kartke_i_trafia_lapka() {
        for id in ["lew", "papuga", "slon", "zyrafa", "kangur", "krokodyl", "mysz"] {
            let (mut z, mut sw) = przy_krawedzi(id);
            // Punkt rysunku zwierzaka na ekranie.
            let ekran = |z: &Silnik, q: P| {
                let q = z.uklad_klatki().punkt(q);
                (z.x + (q.0 - OS) * z.s, z.y + (q.1 - ZIEMIA) * z.s)
            };
            while etap(&z) != Some(Etap::Pokazuje) {
                klatka(&mut z, &mut sw, &EKRANY);
                if etap(&z) == Some(Etap::Ciagnie) {
                    let (o, m) = (z.obrazki.odbitka.as_ref().unwrap(), ekran(&z, z.buzia().0));
                    let d = (o.bok(m.1) - m.0).abs() / z.s;
                    assert!(d < 6.0 && o.wiek == 0.0, "{id}: bok kartki {d} od pyszczka, wiek {}", o.wiek);
                }
            }
            przez(&mut z, &mut sw, 2.0);
            assert!(z.obrazki.odbitka.as_ref().unwrap().wiek > 1.5, "{id}: historyjka stoi");
            z.klik_obrazka();
            let mut bok = 0.0;
            while z.obrazki.odbitka.as_ref().unwrap().ucieka.is_none() {
                let k = if id == "zyrafa" { gatunki::zyrafa::CALA } else { 1.0 };
                let q = z.poza.chwyt.1;
                let q = ekran(&z, (OS + (q.0 - OS) * k, ZIEMIA + (q.1 - ZIEMIA) * k));
                bok = (z.obrazki.odbitka.as_ref().unwrap().bok(q.1) - q.0) / z.s;
                assert!(bok > 0.0, "{id}: łapka weszła w kartkę przed ciosem");
                klatka(&mut z, &mut sw, &EKRANY);
            }
            assert!(bok < 10.0, "{id}: kartka rusza, gdy łapce brakuje {bok}");
        }
    }
    #[test]
    fn dymek_nad_czapka_i_rogami() {
        let mut z = silnik();
        let mut czubek = |id: &str, stroj: Stroj| {
            (z.g, z.ust.stroj) = (gatunki::znajdz(id).unwrap(), stroj);
            z.czubek()
        };
        assert!(czubek("lew", Stroj::PELNY) > czubek("lew", Stroj::default()) + 10.0);
        assert!(czubek("zyrafa", Stroj::default()) > czubek("mysz", Stroj::default()));
    }

    #[test]
    fn sam_wyciaga_tylko_gdy_wolno() {
        if obrazki::LISTA.is_empty() {
            return;
        }
        // Ktoś siedzi przy komputerze: rusza myszą co kilka sekund.
        let ile = |ust: Ustawienia, drugi_psoci: bool| {
            let (mut z, mut sw) = (silnik(), Atrapa::default());
            (z.ust, z.drugi_psoci) = (ust, drugi_psoci);
            (z.ust.domek, z.ust.snieg) = (false, false);
            let mut razy = 0;
            for i in 0..3600 {
                let bylo = etap(&z).is_some();
                let we = Wejscie { dt: 0.05, kursor: ((i / 6 % 200) as f32 * 5.0, 100.0), lewy: false, bezczynny: 5.0, ekrany: EKRANY.to_vec() };
                (0..20).for_each(|_| z.krok(&we, &mut sw));
                razy += (!bylo && etap(&z).is_some()) as u32;
            }
            razy
        };
        let razy = ile(Ustawienia::default(), false);
        assert!((2..=7).contains(&razy), "{razy} razy na godzinę");
        assert_eq!(ile(Ustawienia { obrazki: false, ..Default::default() }, false), 0);
        assert_eq!(ile(Ustawienia { cisza: true, ..Default::default() }, false), 0);
        assert_eq!(ile(Ustawienia::default(), true), 0);
    }
}

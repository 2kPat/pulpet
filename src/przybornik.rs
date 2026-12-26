//! Przybornik na pulpicie: ołówek, gumka i młotek. Wybrane narzędzie rozkłada na ekranie niewidzialną płachtę, która łapie mysz,
//! a gotowe rysunki mają własne okienka. Moduł jest częścią `okna.rs`.
use super::*;
use crate::{
    pismo,
    plotno::{ciemniej, elipsa, jasniej, wielokat},
    rysunek::{self, KREDKI, Kreska, RZECZY},
};

/// Grubość kredki i promień gumki w punktach.
const KREDKA: f32 = 7.0;
const GUMKA: f32 = 14.0;
/// Po tylu sekundach bez nowej kreski zwierzak ogląda, co powstało.
const PRZERWA: f32 = 1.5;
/// Po tylu sekundach bez myszy narzędzie samo wraca do pudełka, żeby nie blokować komputera.
const BEZ_RUCHU: f32 = 90.0;
/// Rozmiar okna i pudełko w punktach. Nad narzędziami jest miejsce na podpowiedź.
const OKNO: P = (240.0, 176.0);
const ODLOZ: &str = "Prawy przycisk lub Esc: odłóż";
const PUDELKO: (P, P) = ((12.0, 94.0), (228.0, 164.0));

#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum Narzedzie {
    Olowek,
    Gumka,
    Mlotek,
}
const NARZEDZIA: [(Narzedzie, &str); 3] = [(Narzedzie::Olowek, "Ołówek"), (Narzedzie::Gumka, "Gumka"), (Narzedzie::Mlotek, "Młotek")];

#[derive(Clone, Copy, PartialEq, Debug)]
enum Guzik {
    Narzedzie(usize),
    Kolor(usize),
    Zmaz,
    Zamknij,
}

/// Niewidzialne okno na wszystkich monitorach z kreskami, które dopiero powstają.
struct Plachta {
    o: Okienko,
    e: Prostokat,
    kreski: Vec<Kreska>,
    /// Przycisk jest wciśnięty.
    trwa: bool,
    ostatni: P,
    od_kreski: f32,
    bez_ruchu: f32,
    /// Gdzie ostatnio była mysz: sam komunikat o ruchu nie znaczy, że ktoś nią ruszył.
    mysz: P,
    /// Zwierzak już skomentował to rysowanie.
    zagadal: bool,
}

pub(super) struct Przybornik {
    pub o: Okienko,
    pub rog: P,
    dpi: f32,
    wybrane: Option<Narzedzie>,
    kolor: usize,
    nad: Option<Guzik>,
    /// Mysz jest nad pudełkiem.
    najechane: bool,
    /// Jak bardzo narzędzie wystaje z pudełka.
    wysuw: [f32; 3],
    plachta: Option<Plachta>,
    /// Kursor narzędzia i młotek w chwili uderzenia.
    kursory: [HCURSOR; 2],
    uderza: f32,
    /// Początek przeciągania: kursor, róg i czy już ruszył.
    ciagnie: Option<(P, P, bool)>,
    /// Podpowiedź przy kursorze i ile sekund narzędzie jest w ręku.
    wskazowka: Option<(Okienko, Pixmap)>,
    w_reku: f32,
    ekrany: Vec<Prostokat>,
    widok: Option<(Option<Narzedzie>, usize, Option<Guzik>, [u8; 3], bool, u32, bool)>,
}
impl Drop for Przybornik {
    fn drop(&mut self) {
        self.zwolnij_kursory();
    }
}
impl Przybornik {
    fn nowy(rog: P, dpi: f32, ekrany: &[Prostokat]) -> Option<Self> {
        let o = Okienko::nowe(w!("ZwierzakDodatek"), w!("Przybornik")).ok()?;
        let mut b = Self::z_oknem(o, rog, dpi);
        b.ekrany = ekrany.to_vec();
        Some(b)
    }
    fn z_oknem(o: Okienko, rog: P, dpi: f32) -> Self {
        Przybornik { o, rog, dpi, wybrane: None, kolor: 1, nad: None, najechane: false, wysuw: [0.0; 3], plachta: None, kursory: Default::default(), uderza: 0.0, ciagnie: None, wskazowka: None, w_reku: 0.0, ekrany: vec![], widok: None }
    }
    fn zwolnij_kursory(&mut self) {
        for k in std::mem::take(&mut self.kursory).into_iter().filter(|k| !k.is_invalid()) {
            let _ = unsafe { DestroyCursor(k) };
        }
    }
    pub fn na_wierzch(&self) {
        if let Some(p) = &self.plachta {
            p.o.na_wierzch();
        }
        self.o.na_wierzch();
    }
    fn uzywany(&self) -> bool {
        self.wybrane.is_some()
    }
    pub fn rusza_sie(&self) -> bool {
        self.uzywany() || self.ciagnie.is_some() || (0..3).any(|i| (self.wysuw[i] - self.cel_wysuwu(i)).abs() > 0.01)
    }
    fn cel_wysuwu(&self, i: usize) -> f32 {
        if self.wybrane == Some(NARZEDZIA[i].0) { 1.0 } else if self.nad == Some(Guzik::Narzedzie(i)) { 0.4 } else { 0.0 }
    }

    // ---------- Pudełko ----------
    fn guziki(&self) -> impl Iterator<Item = (Guzik, P, P)> + use<> {
        // Gumce kolory są niepotrzebne, za to tu szuka się czyszczenia całego ekranu.
        let gumka = self.wybrane == Some(Narzedzie::Gumka);
        std::iter::once((Guzik::Zamknij, (225.0, 97.0), (13.0, 13.0)))
            .chain((0..3).map(|i| (Guzik::Narzedzie(i), (48.0 + 72.0 * i as f32, 78.0), (34.0, 46.0))))
            .chain((0..KREDKI.len()).filter(move |_| !gumka).map(|i| (Guzik::Kolor(i), (45.0 + 30.0 * i as f32, 144.0), (15.0, 16.0))))
            .chain(gumka.then_some((Guzik::Zmaz, (120.0, 144.0), (92.0, 13.0))))
    }
    /// Punkt względem okna, w pikselach.
    fn trafiony(&self, p: P) -> Option<Guzik> {
        let p = (p.0 / self.dpi, p.1 / self.dpi);
        self.guziki().find(|(_, s, r)| (p.0 - s.0).abs() <= r.0 && (p.1 - s.1).abs() <= r.1).map(|g| g.0)
    }
    fn obraz(&self) -> Pixmap {
        let d = self.dpi;
        let (w, h) = ((OKNO.0 * d).ceil() as u32, (OKNO.1 * d).ceil() as u32);
        let mut pm = Pixmap::new(w, h).unwrap();
        let t = tiny_skia::Transform::from_scale(d, d);
        let mut p = Plotno::nowe(&mut pm, t);
        for (i, (n, _)) in NARZEDZIA.iter().enumerate() {
            p.grupa(|p| {
                p.przesun(48.0 + 72.0 * i as f32, 50.0 - 13.0 * self.wysuw[i]);
                p.obroc([-5.0, 4.0, 6.0][i], 0.0, 60.0);
                p.skaluj(1.12, 1.12, 0.0, 0.0);
                rysuj_narzedzie(p, *n, KREDKI[self.kolor]);
            });
        }
        let ((x0, y0), (x1, y1)) = PUDELKO;
        let (sx, sy) = ((x0 + x1) / 2.0, (y0 + y1) / 2.0);
        p.wypelnij(&prostokat(sx, sy, (x1 - x0) / 2.0, (y1 - y0) / 2.0, 15.0), 0xFFD25E);
        p.przytnij(&prostokat(sx, sy, (x1 - x0) / 2.0, (y1 - y0) / 2.0, 15.0), |p| {
            p.wypelnij(&prostokat(sx, y0 + 2.0, 130.0, 6.0, 1.0), 0xF2B632);
            p.wypelnij(&prostokat(sx, y1 - 1.0, 130.0, 4.0, 1.0), 0xF2B632);
        });
        let gumka = self.wybrane == Some(Narzedzie::Gumka);
        let tlo = if gumka && self.nad == Some(Guzik::Zmaz) { 0xFFFFFF } else { 0xFFF8E4 };
        p.wypelnij(&prostokat(120.0, 144.0, 97.0, 14.0, 14.0), tlo);
        for (i, k) in KREDKI.iter().enumerate().filter(|_| !gumka) {
            let (x, nad) = (45.0 + 30.0 * i as f32, self.nad == Some(Guzik::Kolor(i)));
            if i == self.kolor {
                p.obrysuj(&elipsa(x, 144.0, 11.2, 11.2).unwrap(), 2.2, *k);
            }
            let r = if i == self.kolor { 7.6 } else if nad { 10.0 } else { 8.6 };
            p.elipsa(x, 144.0, r, r, *k);
            p.elipsa(x - r * 0.3, 144.0 - r * 0.35, r * 0.28, r * 0.2, alfa(0xFFFFFF, 0.5));
        }
        let mut pm = naklejka(&pm, 2.2 * d);
        let pisz = |pm: &mut Pixmap, tekst: &'static str, r: f32, (x, y): P, k: u32| dymek::napis(pm, crate::jezyk::t(tekst), r * d, (x * d, y * d), k);
        for (i, (n, nazwa)) in NARZEDZIA.iter().enumerate() {
            let x = 48.0 + 72.0 * i as f32;
            if self.wybrane == Some(*n) {
                Plotno::nowe(&mut pm, t).wypelnij(&prostokat(x, 115.0, 33.0, 10.0, 10.0), 0x14261D);
            }
            pisz(&mut pm, nazwa, 13.5, (x, 115.0), if self.wybrane == Some(*n) { 0xFFFFFF } else { 0x14261D });
        }
        if gumka {
            pisz(&mut pm, "Zmaż wszystkie rysunki", 13.5, (120.0, 144.0), 0x14261D);
        }
        if self.uzywany() {
            Plotno::nowe(&mut pm, t).wypelnij(&prostokat(120.0, 14.0, 104.0, 12.5, 12.5), alfa(0x14261D, 0.86));
            pisz(&mut pm, ODLOZ, 13.5, (120.0, 14.0), 0xFFFFFF);
        } else if self.najechane || self.ciagnie.is_some() {
            naklejka_przycisk(&mut pm, (225.0 * d, 97.0 * d), 8.0 * d * if self.nad == Some(Guzik::Zamknij) { 1.2 } else { 1.0 }, true);
        }
        pm
    }
    fn pokaz(&mut self) {
        let w = Some((self.wybrane, self.kolor, self.nad, self.wysuw.map(|w| (w * 40.0) as u8), self.ciagnie.is_some() || self.najechane, self.dpi.to_bits(), crate::jezyk::en()));
        if self.widok != w || !self.o.widoczne {
            self.widok = w;
            let pm = self.obraz();
            self.o.pokaz(&pm, self.rog.0, self.rog.1, 1.0);
        }
    }

    // ---------- Narzędzie w ręku ----------
    fn wez(&mut self, n: Option<Narzedzie>, ekrany: &[Prostokat]) {
        self.wybrane = n;
        self.zwolnij_kursory();
        let Some(n) = n else {
            (self.plachta, self.wskazowka) = (None, None);
            return;
        };
        self.kursory = [false, true].map(|bije| kursor_narzedzia(n, KREDKI[self.kolor], self.dpi, bije));
        if self.plachta.is_none() {
            let e = ekrany.iter().copied().reduce(|a, b| Prostokat { x0: a.x0.min(b.x0), y0: a.y0.min(b.y0), x1: a.x1.max(b.x1), y1: a.y1.max(b.y1) });
            self.plachta = e.and_then(|e| {
                let o = Okienko::nowe(w!("ZwierzakDodatek"), w!("Kartka")).ok()?;
                Some(Plachta { o, e, kreski: vec![], trwa: false, ostatni: (0.0, 0.0), od_kreski: 0.0, bez_ruchu: 0.0, mysz: (0.0, 0.0), zagadal: false })
            });
        }
        if let Some(p) = &mut self.plachta {
            p.pokaz(self.dpi);
        }
    }
    /// Dopóki ktoś nie wie, jak odłożyć narzędzie, napis idzie za kursorem.
    fn wskaz(&mut self, k: P, dt: f32) {
        self.w_reku += dt;
        let rysuje = self.plachta.as_ref().is_none_or(|p| p.trwa || !p.kreski.is_empty());
        if rysuje || self.w_reku > 6.0 || self.nad.is_some() {
            if let Some((o, _)) = &mut self.wskazowka {
                o.ukryj();
            }
            return;
        }
        let d = self.dpi;
        if self.wskazowka.is_none() {
            let Ok(o) = Okienko::nowe(w!("ZwierzakDodatek"), w!("Podpowiedź")) else { return };
            o.na_wylot(true);
            let mut pm = Pixmap::new((210.0 * d) as u32, (26.0 * d) as u32).unwrap();
            Plotno::nowe(&mut pm, tiny_skia::Transform::from_scale(d, d)).wypelnij(&prostokat(105.0, 13.0, 104.0, 12.5, 12.5), alfa(0x14261D, 0.86));
            dymek::napis(&mut pm, t(ODLOZ), 13.5 * d, (105.0 * d, 13.0 * d), 0xFFFFFF);
            self.wskazowka = Some((o, pm));
        }
        let Some((o, pm)) = &mut self.wskazowka else { return };
        let e = self.ekrany.iter().find(|e| e.zawiera(k)).copied().unwrap_or(Prostokat { x0: k.0 - 1e4, y0: k.1 - 1e4, x1: k.0 + 1e4, y1: k.1 + 1e4 });
        let p = ((k.0 + 20.0 * d).min(e.x1 - 212.0 * d), if k.1 + 84.0 * d > e.y1 { k.1 - 40.0 * d } else { k.1 + 56.0 * d });
        if o.widoczne { o.przesun(p.0 as i32, p.1 as i32) } else { o.pokaz(pm, p.0, p.1, 1.0) }
    }
    fn kursor(&self) -> HCURSOR {
        self.kursory[(self.uderza > 0.0) as usize]
    }
}
impl Plachta {
    fn fragment(&self, a: P, b: P, dpi: f32) -> (Pixmap, P) {
        let (w, h) = (self.e.x1 - self.e.x0, self.e.y1 - self.e.y0);
        let a = (a.0.floor().clamp(0.0, w - 1.0), a.1.floor().clamp(0.0, h - 1.0));
        let b = (b.0.ceil().clamp(a.0 + 1.0, w), b.1.ceil().clamp(a.1 + 1.0, h));
        let mut pm = Pixmap::new((b.0 - a.0) as u32, (b.1 - a.1) as u32).unwrap();
        // Niewidoczne dla oka, ale przez zupełnie puste miejsce mysz przeleciałaby do pulpitu.
        pm.fill(kolor(0x000000, 1.0 / 255.0));
        let (ox, oy) = (self.e.x0 + a.0, self.e.y0 + a.1);
        let m = KREDKA * dpi * 2.0;
        let w_polu = self.kreski.iter().filter(|k| {
            let (c, d) = rysunek::ramka(std::slice::from_ref(k));
            c.0 - m < ox + b.0 - a.0 && d.0 + m > ox && c.1 - m < oy + b.1 - a.1 && d.1 + m > oy
        });
        rysunek::kredka(&mut pm, w_polu.map(|k| (k.p.as_slice(), k.kolor)), tiny_skia::Transform::from_translate(-ox, -oy), KREDKA * dpi, 0);
        (pm, a)
    }
    fn pokaz(&mut self, dpi: f32) {
        if !self.o.widoczne {
            let (pm, _) = self.fragment((0.0, 0.0), (self.e.x1 - self.e.x0, self.e.y1 - self.e.y0), dpi);
            self.o.pokaz(&pm, self.e.x0, self.e.y0, 1.0);
        }
    }
    /// Odrysowuje okolicę podanych punktów ekranu.
    fn popraw(&mut self, p: &[P], dpi: f32) {
        let (a, b) = rysunek::ramka(&[Kreska { p: p.to_vec(), kolor: 0 }]);
        let m = KREDKA * dpi * 1.5;
        let (pm, a) = self.fragment((a.0 - self.e.x0 - m, a.1 - self.e.y0 - m), (b.0 - self.e.x0 + m, b.1 - self.e.y0 + m), dpi);
        self.o.popraw(&pm, a.0 as i32, a.1 as i32);
    }
    fn zacznij_kreske(&mut self, k: P, kolor: u32, dpi: f32) {
        self.kreski.push(Kreska { p: vec![k], kolor });
        self.popraw(&[k], dpi);
    }
    fn przeciagnij_kreske(&mut self, k: P, dpi: f32) {
        let k = (k.0.clamp(self.e.x0, self.e.x1 - 1.0), k.1.clamp(self.e.y0, self.e.y1 - 1.0));
        if let Some(kr) = self.kreski.last_mut()
            && rysunek::dopisz(&mut kr.p, k, dpi)
        {
            let koniec = kr.p[kr.p.len().saturating_sub(5)..].to_vec();
            self.popraw(&koniec, dpi);
        }
    }
    /// Oddaje kreski i czyści po nich płachtę.
    fn zabierz(&mut self, dpi: f32) -> Vec<Kreska> {
        let v = std::mem::take(&mut self.kreski);
        for k in &v {
            self.popraw(&k.p, dpi);
        }
        v
    }
}

/// Narzędzie pionowo, czubkiem w (0, 0), około 24×58.
pub(super) fn rysuj_narzedzie(p: &mut Plotno, n: Narzedzie, k: u32) {
    match n {
        Narzedzie::Olowek => {
            p.wypelnij(&wielokat(&[(0.0, 0.0), (6.6, 14.0), (-6.6, 14.0)]), 0xF6D9A8);
            p.wypelnij(&wielokat(&[(0.0, 0.0), (2.9, 6.0), (-2.9, 6.0)]), k);
            p.wypelnij(&wielokat(&[(-6.6, 13.5), (6.6, 13.5), (6.6, 58.0), (-6.6, 58.0)]), k);
            p.wypelnij(&wielokat(&[(-6.6, 13.5), (-2.4, 13.5), (-2.4, 58.0), (-6.6, 58.0)]), jasniej(k, 0.32));
            p.wypelnij(&wielokat(&[(3.2, 13.5), (6.6, 13.5), (6.6, 58.0), (3.2, 58.0)]), ciemniej(k, 0.16));
        }
        Narzedzie::Gumka => {
            p.wypelnij(&prostokat(0.0, 14.0, 13.0, 14.0, 7.0), 0xF78FA7);
            p.wypelnij(&prostokat(-6.5, 11.0, 2.4, 7.0, 2.4), 0xFFC2CF);
            p.wypelnij(&prostokat(0.0, 40.0, 13.6, 20.0, 3.0), 0x3D7BD9);
            p.wypelnij(&prostokat(0.0, 27.5, 13.6, 2.6, 0.5), 0xFFFFFF);
            p.wypelnij(&prostokat(9.4, 41.0, 3.6, 17.0, 2.0), 0x2E63B4);
        }
        Narzedzie::Mlotek => {
            p.wypelnij(&prostokat(0.0, 34.0, 3.9, 26.0, 3.0), 0xC98A4B);
            p.wypelnij(&prostokat(-1.8, 34.0, 1.2, 24.0, 1.0), 0xE3AC72);
            p.wypelnij(&wielokat(&[(-19.0, 1.0), (-6.0, 1.0), (9.0, 1.0), (9.0, 15.0), (-7.0, 15.0), (-19.0, 5.5)]), 0x77838F);
            p.wypelnij(&prostokat(13.0, 8.0, 6.0, 9.0, 2.6), 0x5E6974);
            p.wypelnij(&prostokat(-1.0, 4.2, 8.5, 1.5, 1.5), 0xAEB8C2);
        }
    }
}
/// Czubek ołówka, środek gumki i obuch młotka są dokładnie pod palcem.
fn kursor_narzedzia(n: Narzedzie, k: u32, dpi: f32, bije: bool) -> HCURSOR {
    let (pm, czubek) = obraz_kursora(n, k, dpi, bije);
    HCURSOR(ikona_z(&pm, Some((czubek * dpi) as u32)).0)
}
fn obraz_kursora(n: Narzedzie, k: u32, dpi: f32, bije: bool) -> (Pixmap, f32) {
    let bok = (56.0 * dpi).ceil() as u32;
    let mut pm = Pixmap::new(bok, bok).unwrap();
    let mut p = Plotno::nowe(&mut pm, tiny_skia::Transform::from_scale(dpi, dpi));
    let czubek = match n {
        Narzedzie::Olowek => {
            p.przesun(3.0, 3.0);
            p.obroc(-45.0, 0.0, 0.0);
            p.skaluj(0.8, 0.8, 0.0, 0.0);
            3.0
        }
        Narzedzie::Gumka => {
            p.obrysuj(&elipsa(20.0, 20.0, GUMKA - 1.0, GUMKA - 1.0).unwrap(), 1.6, 0x14261D);
            p.przesun(20.0, 20.0);
            p.obroc(-40.0, 0.0, 0.0);
            p.skaluj(0.62, 0.62, 0.0, 0.0);
            p.przesun(0.0, -8.0);
            20.0
        }
        Narzedzie::Mlotek => {
            // Trzonek obraca się w dłoni: z góry w dół, prosto na cel.
            p.przesun(44.0, 44.0);
            p.obroc(if bije { -58.0 } else { -14.0 }, 0.0, 0.0);
            p.skaluj(0.72, 0.72, 0.0, 0.0);
            p.przesun(0.0, -52.0);
            16.0
        }
    };
    rysuj_narzedzie(&mut p, n, k);
    (naklejka(&pm, 1.4 * dpi), czubek)
}

/// Okienko jednego gotowego rysunku.
pub(super) struct Kartka {
    pub id: u32,
    pub o: Okienko,
    /// Po zmianie któregoś z nich trzeba narysować od nowa; samo przesunięcie tylko przesuwa okno.
    stan: Option<(u32, usize, u32, u8, u32, u32)>,
    /// Lewy górny róg względem środka rysunku.
    rog: P,
    /// Skala, w której powstał: kreski nie grubieją, gdy zwierzak jest na innym monitorze.
    dpi: f32,
}
impl Zwierz {
    pub(super) fn pokaz_rysunki(&mut self, pelny: bool) {
        let rysunki = &self.z.malowanie.rysunki;
        self.kartki.retain(|k| !pelny && rysunki.iter().any(|r| r.id == k.id));
        if pelny {
            return;
        }
        for r in rysunki {
            let nr = self.kartki.iter().position(|k| k.id == r.id).or_else(|| {
                let o = Okienko::nowe(w!("ZwierzakDodatek"), w!("Rysunek")).ok()?;
                o.na_wylot(self.pod_narzedziem || self.na_wylot);
                self.kartki.push(Kartka { id: r.id, o, stan: None, rog: (0.0, 0.0), dpi: self.kreda });
                Some(self.kartki.len() - 1)
            });
            let Some(k) = nr.map(|i| &mut self.kartki[i]) else { continue };
            let stan = Some((r.wariant(), r.gryzy.len(), r.obrot.to_bits(), (r.krycie * 255.0) as u8, r.zmiana, r.rozpad.map_or(0, |r| r.1.to_bits())));
            if k.stan != stan || !k.o.widoczne {
                k.stan = stan;
                let (pm, (x, y)) = r.klatka(KREDKA * k.dpi);
                k.rog = (x - r.x, y - r.y);
                k.o.pokaz(&pm, x, y, r.krycie);
            } else {
                k.o.przesun((r.x + k.rog.0).round() as i32, (r.y + k.rog.1).round() as i32);
            }
        }
        // Zwierzak w środku siedzi za kreskami domku.
        let nad = self.z.nad_glowa();
        if nad != std::mem::replace(&mut self.nad, nad) {
            match self.kartki.iter().find(|k| Some(k.id) == nad) {
                Some(k) => k.o.na_wierzch(),
                None => self.zw.na_wierzch(),
            }
            self.dym.na_wierzch();
        }
    }
    pub(super) fn rysunek_pod(&self, h: HWND) -> Option<u32> {
        self.kartki.iter().find(|k| k.o.h == h).map(|k| k.id)
    }
}

/// Środek pudełka liczony bez skali.
fn srodek(rog: P) -> P {
    (rog.0 + 0.5 * OKNO.0, rog.1 + 0.5 * OKNO.1)
}
fn na_ekranie(p: P, e: Prostokat, dpi: f32) -> P {
    (p.0.clamp(e.x0, (e.x1 - OKNO.0 * dpi).max(e.x0)).round(), p.1.clamp(e.y0, (e.y1 - OKNO.1 * dpi).max(e.y0)).round())
}

impl App {
    fn silniki(&mut self) -> impl Iterator<Item = &mut Silnik> {
        [Some(&mut self.p.z), self.drugi.as_mut().map(|d| &mut d.z)].into_iter().flatten()
    }
    /// Zwierzak stojący najbliżej punktu.
    fn blizszy(&mut self, p: P) -> &mut Silnik {
        self.silniki().min_by(|a, b| (a.x - p.0).hypot(a.y - p.1).total_cmp(&(b.x - p.0).hypot(b.y - p.1))).unwrap()
    }
    /// Miejsce obok domku, chyba że ktoś już go przestawił.
    fn miejsce_przybornika(&self) -> P {
        let (d, dpi) = (self.p.z.domek, self.przybornik.as_ref().map_or(self.p.dpi, |b| b.dpi));
        let p = self.pamiec.przybornik.unwrap_or_else(|| {
            // Na lewo od domku z bałwanem, a gdy tuż obok mieszka drugi zwierzak, to na lewo od niego.
            let x = self.p.miejsce_domku().0;
            let x = self.drugi.as_ref().map(|d| d.miejsce_domku().0).filter(|b| (x - (OKNO.0 + 260.0) * dpi..x).contains(b)).unwrap_or(x);
            (x - (OKNO.0 + 8.0) * dpi, d.1 - (OKNO.1 + 2.0) * dpi)
        });
        na_ekranie(p, self.ekran_przybornika(), dpi)
    }
    /// Nie zależy od skali: inaczej przy dwóch monitorach o różnej skali pudełko skakałoby między nimi bez końca.
    fn ekran_przybornika(&self) -> Prostokat {
        self.p.z.ekran_przy(self.pamiec.przybornik.map_or(self.p.z.domek, srodek))
    }
    pub(super) fn rysuj_na_pulpicie(&mut self) {
        if !self.p.z.ust.przybornik {
            self.zmien(false, |u| u.przybornik = true);
        }
        self.krok_przybornika(0.0);
        self.wez_narzedzie(Some(Narzedzie::Olowek));
    }
    fn wez_narzedzie(&mut self, n: Option<Narzedzie>) {
        // Esc w połowie ścierania: płachta zaraz zniknie, a to, co starte, trzeba jeszcze policzyć.
        if let Some(b) = &mut self.przybornik
            && b.wybrane == Some(Narzedzie::Gumka)
            && b.plachta.as_mut().is_some_and(|p| std::mem::take(&mut p.trwa))
        {
            let dpi = b.dpi;
            self.starte(dpi);
        }
        self.oddaj_kreski();
        if n == Some(Narzedzie::Olowek) {
            pismo::rozgrzej();
        }
        let ekrany = self.ekrany.clone();
        let Some(b) = &mut self.przybornik else { return };
        b.wez(n, &ekrany);
        b.w_reku = 0.0;
        for z in self.silniki() {
            z.zostaw_kursor();
            z.malowanie.w_reku = matches!(n, Some(Narzedzie::Gumka | Narzedzie::Mlotek));
        }
        for p in [Some(&mut self.p), self.drugi.as_mut()].into_iter().flatten() {
            p.pod_narzedziem(n.is_some());
        }
        self.uloz_okna();
    }
    pub(super) fn rysuje(&self) -> bool {
        self.przybornik.as_ref().is_some_and(|b| b.uzywany())
    }
    /// Ktoś sam odłożył narzędzie, więc wie, jak to się robi.
    fn odloz(&mut self) {
        self.pamiec.odlozone = self.pamiec.odlozone.saturating_add(1);
        self.wez_narzedzie(None);
    }
    /// Kreski z płachty stają się rysunkami, które zwierzak może obejrzeć.
    fn oddaj_kreski(&mut self) {
        let Some((v, dpi)) = self.przybornik.as_mut().and_then(|b| Some((b.plachta.as_ref()?.kreski.clone(), b.dpi))) else { return };
        for z in self.silniki() {
            z.malowanie.kartka = false;
        }
        if v.is_empty() {
            return;
        }
        let mut razem = v.clone();
        let mut stare = self.p.z.zabierz_ruszone(&v, 26.0 * dpi);
        let ile_p = stare.len();
        stare.extend(self.drugi.iter_mut().flat_map(|d| d.z.zabierz_ruszone(&v, 26.0 * dpi)));
        razem.extend(stare.iter().flat_map(|r| r.na_ekranie()));
        // Najpierw to, co da się przeczytać, a dopiero z reszty rysunki.
        for (kreski, slowo) in pismo::wyjmij_slowa(&mut razem, dpi) {
            let (a, b) = rysunek::ramka(&kreski);
            self.blizszy(((a.0 + b.0) / 2.0, b.1)).dodaj_napis(kreski, slowo);
        }
        let mut gotowe = self.p.z.malowanie.rozpoznaj(&razem, dpi);
        rysunek::oddaj_resztki(&mut gotowe, &razem, &stare.iter().flat_map(|r| r.na_ekranie()).collect::<Vec<_>>());
        self.p.z.rozdaj_rysunki(self.drugi.as_mut().map(|d| &mut d.z), gotowe, &stare, ile_p);
        self.uzgodnij_kreski();
        // Najpierw gotowe rysunki, potem znikają kreski z płachty: nic nie mruga.
        let pelny = self.pelny_ekran;
        for p in [Some(&mut self.p), self.drugi.as_mut()].into_iter().flatten() {
            p.pokaz_rysunki(pelny);
        }
        self.uloz_okna();
        if let Some(p) = self.przybornik.as_mut().and_then(|b| b.plachta.as_mut()) {
            p.zabierz(dpi);
        }
    }
    /// Kreska przy jednym zwierzaku zatrzymuje też drugiego.
    fn uzgodnij_kreski(&mut self) {
        let w = (self.p.z.malowanie.wersja, self.drugi.as_ref().map(|d| d.z.malowanie.wersja));
        if std::mem::replace(&mut self.wersja_kresek, w) == w {
            return;
        }
        if let Some(d) = &mut self.drugi {
            d.z.przeszkody.obce.clone_from(&self.p.z.malowanie.rysunki);
            self.p.z.przeszkody.obce.clone_from(&d.z.malowanie.rysunki);
            // Z własnej woli wszedł tam tylko właściciel.
            d.z.przeszkody.obce.iter_mut().chain(&mut self.p.z.przeszkody.obce).for_each(|r| r.swoj = false);
        } else {
            self.p.z.przeszkody.obce.clear();
        }
        for z in self.silniki() {
            z.kreski_zmienione();
        }
    }
    pub(super) fn krok_przybornika(&mut self, dt: f32) {
        if !self.p.z.ust.przybornik || self.pelny_ekran {
            // Gra na cały ekran w połowie rysowania: narzędzie najpierw wraca do pudełka.
            if self.rysuje() {
                self.wez_narzedzie(None);
            }
            self.przybornik = None;
        } else if self.przybornik.is_none() {
            self.przybornik = Przybornik::nowy(self.miejsce_przybornika(), self.p.dpi, &self.ekrany);
        }
        // Odłączony monitor, inna rozdzielczość albo skala: pudełko wraca na widoczny ekran.
        if let Some(b) = &self.przybornik {
            let e = self.ekran_przybornika();
            let dpi = dpi_w(((e.x0 + e.x1) / 2.0, (e.y0 + e.y1) / 2.0));
            if b.dpi != dpi || b.ekrany != self.ekrany {
                if b.uzywany() {
                    self.wez_narzedzie(None);
                }
                let ekrany = self.ekrany.clone();
                self.przybornik.iter_mut().for_each(|b| (b.dpi, b.ekrany) = (dpi, ekrany.clone()));
                let rog = self.miejsce_przybornika();
                self.przybornik.iter_mut().for_each(|b| (b.rog, b.widok) = (rog, None));
            }
        }
        let (uzywany, kreda) = (self.rysuje(), self.przybornik.as_ref().map(|b| b.dpi));
        for p in [Some(&mut self.p), self.drugi.as_mut()].into_iter().flatten() {
            p.pod_narzedziem(uzywany);
            p.kreda = kreda.unwrap_or(p.kreda);
        }
        self.uzgodnij_kreski();
        let esc = unsafe { GetAsyncKeyState(VK_ESCAPE.0 as i32) } < 0;
        let (k, uczy) = (super::kursor(), self.pamiec.odlozone < 2);
        let Some(b) = &mut self.przybornik else { return };
        let dpi = b.dpi;
        // Najechane tylko wtedy, gdy mysz naprawdę jest nad pudełkiem, a nie nad oknem, które je zasłania.
        let q = (k.0 - b.rog.0, k.1 - b.rog.1);
        let nad_nim = q.0 >= 0.0 && q.0 < OKNO.0 * dpi && q.1 >= 0.3 * OKNO.1 * dpi && q.1 < OKNO.1 * dpi;
        b.najechane = nad_nim && (unsafe { WindowFromPoint(POINT { x: k.0 as i32, y: k.1 as i32 }) } == b.o.h || polecenia::mysz().is_some());
        let nad = b.trafiony(q).filter(|_| b.najechane);
        b.nad = nad;
        for i in 0..3 {
            let cel = b.cel_wysuwu(i);
            b.wysuw[i] += (cel - b.wysuw[i]) * (1.0 - (-14.0 * dt).exp());
            if (b.wysuw[i] - cel).abs() < 0.01 {
                b.wysuw[i] = cel;
            }
        }
        b.pokaz();
        if b.uzywany() && uczy {
            b.wskaz(k, dt);
        }
        if b.uderza > 0.0 {
            b.uderza -= dt;
            if b.uderza <= 0.0 && nad.is_none() {
                unsafe { SetCursor(Some(b.kursor())) };
            }
        }
        let Some(p) = &mut b.plachta else { return };
        p.pokaz(dpi);
        p.bez_ruchu += dt;
        p.od_kreski += dt;
        let (kartka, gotowe, dosc) = (!p.kreski.is_empty(), !p.kreski.is_empty() && !p.trwa && p.od_kreski > PRZERWA, p.bez_ruchu > BEZ_RUCHU);
        for z in self.silniki() {
            z.malowanie.kartka = kartka;
            z.zostaw_kursor();
        }
        if esc {
            self.odloz();
        } else if dosc {
            self.wez_narzedzie(None);
        } else if gotowe {
            self.oddaj_kreski();
        }
    }

    /// Komunikaty myszy nad pudełkiem i płachtą; `None`, gdy to inne okno.
    pub(super) fn mysz_przybornika(&mut self, h: HWND, m: u32, wp: WPARAM) -> Option<()> {
        let k = super::kursor();
        let b = self.przybornik.as_mut()?;
        if b.o.h == h {
            match m {
                WM_LBUTTONDOWN => {
                    unsafe { SetCapture(h) };
                    b.ciagnie = Some((k, b.rog, false));
                }
                WM_MOUSEMOVE => {
                    if let Some((start, skad, ruszony)) = b.ciagnie {
                        let d = (k.0 - start.0, k.1 - start.1);
                        if ruszony || d.0.hypot(d.1) > 6.0 {
                            b.ciagnie = Some((start, skad, true));
                            b.rog = (skad.0 + d.0, skad.1 + d.1);
                            self.pamiec.przybornik = Some(b.rog);
                            let rog = self.miejsce_przybornika();
                            if let Some(b) = &mut self.przybornik {
                                b.rog = rog;
                                b.o.przesun(rog.0 as i32, rog.1 as i32);
                            }
                        }
                    }
                }
                WM_LBUTTONUP => {
                    let _ = unsafe { ReleaseCapture() };
                    let (ruszony, co, wybrane) = (b.ciagnie.take().is_some_and(|c| c.2), b.trafiony((k.0 - b.rog.0, k.1 - b.rog.1)), b.wybrane);
                    if ruszony {
                        self.pamiec.przybornik = Some(b.rog);
                        self.zapisz_pamiec();
                        return Some(());
                    }
                    match co {
                        // Drugie kliknięcie odkłada narzędzie do pudełka.
                        Some(Guzik::Narzedzie(i)) => self.wez_narzedzie(Some(NARZEDZIA[i].0).filter(|n| wybrane != Some(*n))),
                        Some(Guzik::Kolor(i)) => {
                            b.kolor = i;
                            self.wez_narzedzie(Some(Narzedzie::Olowek));
                        }
                        Some(Guzik::Zmaz) => {
                            self.zmaz_wszystko();
                            self.wez_narzedzie(None);
                        }
                        Some(Guzik::Zamknij) if wybrane.is_none() => {
                            self.zmien(false, |u| u.przybornik = false);
                            self.p.z.mow(t("Przybornik schowany. Wróci, gdy klikniesz mnie prawym przyciskiem i wybierzesz „Narysuj coś”."));
                        }
                        _ => {}
                    }
                }
                WM_SETCURSOR => {
                    let ksztalt = if b.trafiony((k.0 - b.rog.0, k.1 - b.rog.1)).is_some() { IDC_HAND } else { IDC_SIZEALL };
                    unsafe { SetCursor(LoadCursorW(None, ksztalt).ok()) };
                }
                WM_CAPTURECHANGED => b.ciagnie = None,
                _ => return None,
            }
            return Some(());
        }
        let (n, dpi, kolor, kursor) = (b.wybrane, b.dpi, KREDKI[b.kolor], b.kursor());
        let p = b.plachta.as_mut().filter(|p| p.o.h == h)?;
        if std::mem::replace(&mut p.mysz, k) != k || matches!(m, WM_LBUTTONDOWN | WM_LBUTTONUP) {
            p.bez_ruchu = 0.0;
        }
        // Przycisk puszczony poza naszą wiedzą, np. gdy ekran się zablokował: kreska kończy się tutaj.
        let lewy = polecenia::mysz().map_or(wp.0 & 1 != 0, |m| m.1);
        let m = if m == WM_MOUSEMOVE && p.trwa && !lewy { WM_CAPTURECHANGED } else { m };
        match m {
            WM_LBUTTONDOWN => {
                unsafe { SetCapture(h) };
                (p.trwa, p.ostatni) = (true, k);
                match n {
                    Some(Narzedzie::Olowek) => {
                        p.zacznij_kreske(k, kolor, dpi);
                        // Komentuje dopiero wtedy, gdy jest już na co patrzeć.
                        if p.kreski.len() > 1 && !std::mem::replace(&mut p.zagadal, true) {
                            self.blizszy(k).zacznij_rysowac();
                        }
                    }
                    Some(Narzedzie::Gumka) => self.zetrzyj(k, k, dpi),
                    _ => self.uderz(k, dpi),
                }
            }
            WM_MOUSEMOVE if p.trwa => {
                let od = std::mem::replace(&mut p.ostatni, k);
                match n {
                    Some(Narzedzie::Olowek) => p.przeciagnij_kreske(k, dpi),
                    Some(Narzedzie::Gumka) => self.zetrzyj(od, k, dpi),
                    _ => {}
                }
            }
            WM_LBUTTONUP | WM_CAPTURECHANGED => {
                let trwalo = std::mem::replace(&mut p.trwa, false);
                p.od_kreski = 0.0;
                if m == WM_LBUTTONUP {
                    let _ = unsafe { ReleaseCapture() };
                }
                if trwalo && n == Some(Narzedzie::Gumka) {
                    self.starte(dpi);
                }
            }
            WM_SETCURSOR => { unsafe { SetCursor(Some(kursor)) }; }
            WM_RBUTTONUP => self.odloz(),
            _ => {}
        }
        Some(())
    }
    pub(super) fn zmaz_wszystko(&mut self) {
        for z in self.silniki().filter(|z| !z.malowanie.rysunki.is_empty()) {
            let uwieziony = z.w_pulapce();
            z.malowanie.zmaz(None);
            // Uwolniony ucieszy się sam.
            if !uwieziony {
                z.rysunek_zmazany();
            }
        }
    }
    fn zetrzyj(&mut self, a: P, b: P, dpi: f32) {
        for z in self.silniki() {
            // Kreska ma swoją grubość: znika wszystko, co wchodzi w kółko, a nie dopiero jej środek.
            z.malowanie.wymaz(a, b, (GUMKA + KREDKA / 2.0) * dpi);
        }
    }
    fn starte(&mut self, dpi: f32) {
        for z in self.silniki() {
            if z.po_gumce(dpi) && !z.w_pulapce() {
                z.rysunek_zmazany();
            }
        }
        self.uzgodnij_kreski();
    }
    fn uderz(&mut self, k: P, dpi: f32) {
        if let Some(b) = &mut self.przybornik {
            b.uderza = 0.13;
            unsafe { SetCursor(Some(b.kursor())) };
        }
        // Najpierw kreska pod obuchem, potem zwierzak, a na końcu rysunek, w którego środek trafił.
        let rysunek = |a: &mut App, blisko: bool| {
            a.silniki().enumerate().flat_map(|(i, z)| z.malowanie.rysunki.iter().filter(|r| r.stoi()).map(move |r| (i, r.id, if blisko { r.odleglosc(k) } else if (r.x - k.0).abs() < r.pol.0 && (r.y - k.1).abs() < r.pol.1 { r.pol.0 } else { f32::MAX })).collect::<Vec<_>>())
                .filter(|r| r.2 < if blisko { 24.0 * dpi } else { f32::MAX }).min_by(|a, b| a.2.total_cmp(&b.2))
        };
        let zwierzak = |a: &mut App| a.silniki().position(|z| (k.0 - z.x).abs() < 46.0 * z.s && k.1 < z.y && k.1 > z.y - 150.0 * z.s && !z.w_domku() && !z.ust.ukryty);
        let cel = rysunek(self, true);
        let cel = if cel.is_none() && let Some(i) = zwierzak(self) {
            return self.silniki().nth(i).unwrap().stukniety();
        } else {
            cel.or_else(|| rysunek(self, false))
        };
        let Some((i, id, _)) = cel else { return self.blizszy(k).sluch.dodaj("tup") };
        self.silniki().nth(i).unwrap().malowanie.rozbij(id, k);
        let z = self.blizszy(k);
        z.sluch.dodaj("rozpad_balwana");
        // Uwolniony ma ważniejsze rzeczy do powiedzenia niż świadek.
        z.widzial_rozbicie();
        self.uzgodnij_kreski();
    }
    /// „To jest…”: zapamiętuje na zawsze, dla obu zwierzaków.
    pub(super) fn naucz_rysunku(&mut self, drugi: bool, id: u32, co: usize) {
        let Some(l) = self.wez(drugi).z.malowanie.naucz(id, co) else { return };
        if let Some(d) = &mut self.drugi {
            (if drugi { &mut self.p.z } else { &mut d.z }).malowanie.dopisz_swoj(&l);
        }
        let plik = std::fs::OpenOptions::new().create(true).append(true).open(ustawienia::folder().join(PLIK_RYSUNKOW));
        let zapisany = plik.and_then(|mut f| std::io::Write::write_all(&mut f, format!("{l}\n").as_bytes()));
        self.wez(drugi).z.obejrzyj();
        // Nazwany domkiem przestaje być więzieniem, ale najpierw odpowiedź.
        self.uzgodnij_kreski();
        let z = &mut self.wez(drugi).z;
        z.bez_podziekowan();
        z.mow_teraz(match zapisany {
            Ok(_) => tf("Aha, czyli to „{1}”! Następnym razem poznam.", &[&crate::jezyk::z_przedimkiem(RZECZY[co].1)]),
            Err(e) => tf("Nie mogę zapisać rysunku: {1}", &[&e]),
        });
    }
}
pub(super) const PLIK_RYSUNKOW: &str = "rysunki.txt";

#[cfg(test)]
mod testy {
    use super::*;
    /// Lewy monitor 100%, prawy 150%: raz ustawione pudełko zostaje na swoim ekranie.
    #[test]
    fn nie_skacze_miedzy_monitorami() {
        let e = [Prostokat { x0: -1920.0, y0: 0.0, x1: 0.0, y1: 1040.0 }, Prostokat { x0: 0.0, y0: 0.0, x1: 2560.0, y1: 1400.0 }];
        let ktory = |p: P| (srodek(p).0 >= 0.0) as usize;
        for x in (-2100..2700).step_by(7) {
            let p = (x as f32, 700.0);
            for dpi in [1.0, 1.25, 1.5, 2.0] {
                let q = na_ekranie(p, e[ktory(p)], dpi);
                assert_eq!((ktory(q), na_ekranie(q, e[ktory(q)], dpi)), (ktory(p), q), "{x} {dpi}");
            }
        }
    }
    fn pudelko(dpi: f32) -> Przybornik {
        // Klasa okien programu istnieje dopiero po jego starcie.
        Przybornik::z_oknem(Okienko::nowe(w!("Static"), w!("Przybornik")).unwrap(), (0.0, 0.0), dpi)
    }
    #[test]
    fn kazdy_guzik_da_sie_trafic_i_lezy_na_pudelku() {
        for dpi in [1.0, 1.5] {
            let mut b = pudelko(dpi);
            for n in [None, Some(Narzedzie::Gumka)] {
                b.wybrane = n;
                let pm = b.obraz();
                for (g, s, _) in b.guziki().filter(|g| g.0 != Guzik::Zamknij) {
                    assert_eq!(b.trafiony((s.0 * dpi, s.1 * dpi)), Some(g));
                    assert!(pm.pixel((s.0 * dpi) as u32, (s.1 * dpi) as u32).unwrap().alpha() > 200, "{g:?}");
                }
            }
        }
    }
    #[test]
    fn plachta_lapie_mysz_i_czysci_sie_po_kreskach() {
        let o = Okienko::nowe(w!("Static"), w!("Kartka")).unwrap();
        let mut p = Plachta { o, e: Prostokat { x0: -100.0, y0: 0.0, x1: 700.0, y1: 400.0 }, kreski: vec![], trwa: false, ostatni: (0.0, 0.0), od_kreski: 0.0, bez_ruchu: 0.0, mysz: (0.0, 0.0), zagadal: false };
        let cala = |p: &Plachta| p.fragment((0.0, 0.0), (800.0, 400.0), 1.0).0;
        let pusta = cala(&p);
        assert!(pusta.pixels().iter().all(|q| q.alpha() == 1));
        p.zacznij_kreske((-50.0, 100.0), KREDKI[1], 1.0);
        for i in 0..60 {
            p.przeciagnij_kreske((-50.0 + 5.0 * i as f32, 100.0 + i as f32), 1.0);
        }
        assert!(p.kreski[0].p.len() == 60 && cala(&p).data() != pusta.data());
        assert_eq!(p.zabierz(1.0).len(), 1);
        assert!(cala(&p).data() == pusta.data());
    }
    /// Pudełko w różnych stanach i kursory na jasnym i ciemnym tle, z `JEZYK=en` po angielsku: `WYJSCIE=folder cargo test podglad_przybornika -- --ignored`.
    #[test]
    #[ignore]
    fn podglad_przybornika() {
        crate::jezyk::ustaw(&std::env::var("JEZYK").unwrap_or("pl".into()));
        let d = 2.0;
        let mut tlo = Pixmap::new(1520, 860).unwrap();
        tlo.fill(kolor(0xDCE6EA, 1.0));
        Plotno::nowe(&mut tlo, tiny_skia::Transform::identity()).wypelnij(&prostokat(1140.0, 430.0, 380.0, 430.0, 0.0), 0x23303C);
        let mut b = pudelko(d);
        for i in 0..4 {
            (b.wybrane, b.nad) = (NARZEDZIA.get(i).map(|n| n.0), (i == 3).then_some(Guzik::Kolor(2)));
            b.kolor = [1, 4, 3, 5][i];
            b.wysuw = [0, 1, 2].map(|j| b.cel_wysuwu(j));
            let pm = b.obraz();
            tlo.draw_pixmap(20 + 500 * (i as i32 % 3), 20 + 360 * (i as i32 / 3), pm.as_ref(), &Default::default(), Default::default(), None);
        }
        for (i, (n, bije)) in [(Narzedzie::Olowek, false), (Narzedzie::Gumka, false), (Narzedzie::Mlotek, false), (Narzedzie::Mlotek, true)].into_iter().enumerate() {
            let pm = obraz_kursora(n, KREDKI[1], d, bije).0;
            for x in [560, 1040] {
                tlo.draw_pixmap(x + 118 * i as i32 - if x > 1000 { 0 } else { 40 }, 480 + if x > 1000 { 160 } else { 0 }, pm.as_ref(), &Default::default(), Default::default(), None);
            }
        }
        tlo.save_png(format!("{}/przybornik.png", std::env::var("WYJSCIE").unwrap())).unwrap();
    }
}

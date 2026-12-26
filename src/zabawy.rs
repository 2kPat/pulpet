//! Zabawy ze zwierzakiem i przyjaźń. Moduł jest częścią silnika (widzi jego prywatne pola);
//! gdy nic nie trwa, w klatce kosztuje tylko sprawdzenie jednego `Option`.
use super::*;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Argument polecenia `Zabawa`.
pub const CHOWANY: usize = 0;
pub const KUBKI: usize = 1;
pub const PREZENT: usize = 2;
pub const CHOINKA: usize = 3;
pub const OBRAZEK: usize = 4;
pub const KONIEC: usize = 9;

/// Serduszka uzbierane z jednym gatunkiem; nigdy nie spadają.
#[derive(Default, Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Przyjazn {
    pub punkty: u32,
    dzis: u32,
    dzien: u32,
    /// W ilu różnych dniach był na ekranie, kiedy ostatnio i które takie święto już obchodził.
    pub dni: u32,
    ostatnio: u32,
    uczczone: u32,
    pub glaski: u32,
    pub smakolyki: u32,
    pub zabawy: u32,
}
/// Tyle wspólnych dni to okazja; potem co rok.
const SWIETA: [u32; 8] = [3, 7, 14, 30, 50, 100, 200, 365];
/// Najwyższy poziom ze wszystkich gatunków: od niego zależy, co jest w szafie.
pub fn najlepszy(p: &BTreeMap<String, Przyjazn>) -> u32 {
    p.values().map(Przyjazn::poziom).max().unwrap_or(1)
}
/// Serduszka i wspomnienia należą do gatunku, więc oba zwierzaki mają te same; wszystko tylko rośnie, więc liczy się większy wynik.
pub fn zrownaj(a: &mut BTreeMap<String, Przyjazn>, b: &mut BTreeMap<String, Przyjazn>) {
    for (gatunek, p) in b.iter().filter(|p| *p.1 != Przyjazn::default()) {
        let q = a.entry(gatunek.clone()).or_default();
        if p.punkty > q.punkty {
            (q.punkty, q.dzis, q.dzien) = (p.punkty, p.dzis, p.dzien);
        }
        for (q, p) in [(&mut q.dni, p.dni), (&mut q.ostatnio, p.ostatnio), (&mut q.uczczone, p.uczczone), (&mut q.glaski, p.glaski), (&mut q.smakolyki, p.smakolyki), (&mut q.zabawy, p.zabawy)] {
            *q = p.max(*q);
        }
        // Data z przyszłości to ślad po źle ustawionym zegarze.
        q.ostatnio = q.ostatnio.min(dzis());
    }
    b.clone_from(a);
}
/// Najwyżej tyle punktów dziennie: dziesiąty poziom po miesiącu zabaw.
const LIMIT_DNIA: u32 = 30;
/// Od ilu punktów zaczyna się poziom 1..=10.
fn prog(poziom: u32) -> u32 {
    10 * poziom * (poziom - 1)
}
impl Przyjazn {
    pub fn poziom(&self) -> u32 {
        (2..=10).rev().find(|n| self.punkty >= prog(*n)).unwrap_or(1)
    }
    /// Ile drogi do następnego poziomu, 0..1.
    pub fn postep(&self) -> f32 {
        let n = self.poziom();
        if n == 10 { 1.0 } else { (self.punkty - prog(n)) as f32 / (prog(n + 1) - prog(n)) as f32 }
    }
    /// Zero na najwyższym poziomie.
    pub fn do_nastepnego(&self) -> u32 {
        let n = self.poziom();
        if n == 10 { 0 } else { prog(n + 1) - self.punkty }
    }
    /// Okazja, której jeszcze nie obchodzili.
    fn okazja(&self) -> Option<u32> {
        let ile = if self.dni >= 365 { self.dni / 365 * 365 } else { SWIETA.into_iter().rfind(|d| *d <= self.dni)? };
        (ile > self.uczczone).then_some(ile)
    }
    /// Zwraca nowy poziom, jeśli właśnie awansowali.
    fn dodaj(&mut self, ile: u32, dzien: u32) -> Option<u32> {
        if self.dzien != dzien {
            (self.dzien, self.dzis) = (dzien, 0);
        }
        let (ile, przed) = (ile.min(LIMIT_DNIA.saturating_sub(self.dzis)), self.poziom());
        self.dzis += ile;
        self.punkty += ile;
        (self.poziom() > przed).then(|| self.poziom())
    }
}

/// Dzisiejsza data jako rrrrmmdd.
pub fn dzis() -> u32 {
    let t = unsafe { windows::Win32::System::SystemInformation::GetLocalTime() };
    t.wYear as u32 * 10000 + t.wMonth as u32 * 100 + t.wDay as u32
}
/// Od 1 grudnia do Trzech Króli.
pub fn swieta(dzien: u32) -> bool {
    matches!(dzien % 10000, 1201..=1231 | 101..=106)
}

/// Ok. 1 h 45 min: wielokrotność okresu dla prędkości do trzech miejsc po przecinku.
const OBIEG: f32 = 2000.0 * std::f32::consts::PI;

pub struct Zabawy {
    pub(super) gra: Option<Gra>,
    /// Kiedy (według `poza.czas`) zwierzak znów sam coś zaproponuje i kiedy głaskanie znów się liczy.
    nastepna: f32,
    prezent: f32,
    po_glaskaniu: f32,
    /// Układ lampek na choince i kiedy się zmienił.
    lampki: (usize, f32),
    /// Dzisiejsza data jako rrrrmmdd.
    pub dzien: u32,
    pub przyjazn: BTreeMap<String, Przyjazn>,
    awans: Option<u32>,
    /// Przyjaźń sprzed nagród: szafa ma już nowe rzeczy, tylko nikt o nich nie wie.
    pub pelna_szafa: bool,
}
impl Default for Zabawy {
    fn default() -> Self {
        Zabawy { gra: None, nastepna: 600.0, prezent: 900.0, po_glaskaniu: 0.0, lampki: (0, -9.0), dzien: 0, przyjazn: BTreeMap::new(), awans: None, pelna_szafa: false }
    }
}

impl Zabawy {
    pub(super) fn zapamietaj(&mut self, gatunek: &str, co: impl FnOnce(&mut Przyjazn)) {
        co(self.przyjazn.entry(gatunek.into()).or_default());
    }
}

pub(super) enum Gra {
    Chowany(Chowany),
    Kubki(Kubki),
    Prezent(Paczka),
    /// Poprawianie bombki; liczy sekundy od dojścia do choinki.
    Bombka(f32),
    Obrazek(wyciaga::Wyciaganie),
    ZaIkona(skrytki::ZaIkona),
}

/// 0..1 z łagodnym początkiem i końcem, gdy t idzie od a do b.
pub(super) fn plynnie(t: f32, a: f32, b: f32) -> f32 {
    let x = ((t - a) / (b - a)).clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

impl Silnik {
    pub fn zabawa_trwa(&self) -> bool {
        self.zabawy.gra.is_some()
    }
    /// Zabawa z menu albo z okna; `KONIEC` przerywa tę, która trwa.
    pub fn zabawa(&mut self, ktora: usize) {
        if ktora == KONIEC {
            if self.zabawa_trwa() {
                self.zacznij(Stan::Siedzi, 3.0);
            }
        } else if self.uwaga(1.0) {
            if ktora != OBRAZEK {
                self.zagraj(ktora);
            } else if !self.wyciagnij_obrazek() {
                self.mow(crate::jezyk::t("Dziś za krawędzią ekranu pusto."));
            }
        }
    }
    fn zagraj(&mut self, ktora: usize) {
        if ktora == CHOINKA && !(self.choinka() && self.ma_domek()) {
            return;
        }
        // Z narysowanego kółka nie ma dokąd uciec i się schować.
        if ktora == CHOWANY && self.w_pulapce() {
            return self.powiedz_o_rysunku("prosi");
        }
        self.zabawy.nastepna = self.poza.czas + los(900.0, 2100.0);
        self.wyjdz_z_domku();
        self.rzecz = None;
        self.w_pysku = None;
        self.przerwij_zabawe();
        let gra = match ktora {
            KUBKI => {
                self.rzeknij("kubki_start");
                Gra::Kubki(Kubki { etap: Kub::Podchodzi, t: 0.0, miejsca: if fastrand::bool() { [0, 1, 2] } else { [2, 0, 1] }, zamiana: (0, 1), zostalo: 0, runda: 0, wybrany: 0, sam: false, nad: [0.0; 3] })
            }
            CHOINKA => Gra::Bombka(0.0),
            PREZENT => {
                self.zabawy.prezent = self.poza.czas + los(2400.0, 5400.0);
                self.rzeknij("prezent");
                Gra::Prezent(Paczka { etap: Pak::Wyciaga, t: 0.0, cel: (self.x, self.y), kolor: fastrand::usize(..PAPIERY.len()), co: self.srodek_paczki(), nad: 0.0 })
            }
            _ => {
                // Po równo: za ikoną pulpitu, za paskiem zadań albo za oknem lub brzegiem ekranu.
                let gdzie = fastrand::u8(..3);
                let (pulpit, szuka_paska) = (gdzie == 0, gdzie == 1);
                if gdzie == 2 {
                    self.rzeknij("chowany_start");
                }
                Gra::Chowany(Chowany { pulpit, szuka_paska, pasek: vec![], przenosi: false, ikona: None, k: self.kryjowka(&[]), etap: Etap::Zakrywa, t: 0.0, razem: 0.0, gleb: 0.0, wyglada: false, zmiana: 0.0, okna: 0.0, zasieg: (90.0, 150.0) })
            }
        };
        self.zacznij(Stan::Zabawa, f32::MAX);
        self.zabawy.gra = Some(gra);
    }
    /// Woła to każda zmiana zajęcia: podniesienie, polecenie z menu, głaskanie.
    pub(super) fn przerwij_zabawe(&mut self) {
        if self.zabawy.gra.take().is_some() {
            self.zza_krawedzi();
            self.v = (0.0, 0.0);
        }
    }
    /// Tekst ogólny, o ile taka sekcja istnieje.
    pub(super) fn rzeknij(&mut self, sekcja: &str) {
        let t = self.ogolne(sekcja, "");
        if !t.is_empty() {
            self.mow(t);
        }
    }
    /// Sam z siebie: święto po awansie albo propozycja zabawy. Zwraca, czy coś zaczął.
    pub(super) fn sam_sie_bawi(&mut self, kursor_zywy: bool) -> bool {
        if let Some(n) = self.zabawy.awans.take() {
            self.zacznij(Stan::Trik(Trik::Podskoki), 1.8);
            for i in 0..12 {
                self.znak(if i % 3 == 0 { Znak::Gwiazdka } else { Znak::Serce }, los(50.0, 190.0), los(20.0, 110.0));
            }
            let t = self.ogolne("przyjazn", "");
            if !t.is_empty() {
                self.mow(crate::jezyk::tf("{1} (poziom {2})", &[&t, &n]));
            }
            // Szafa jest wspólna, więc nagroda przychodzi raz, z pierwszym, kto dojdzie tak wysoko.
            if self.zabawy.przyjazn.iter().all(|(g, p)| g == self.g.id || p.poziom() < n) && let Some(r) = crate::ubranka::nagroda(n) {
                self.mow(crate::jezyk::tf("Mam coś dla ciebie! W szafie czeka nowa rzecz: {1}.", &[&crate::jezyk::t(r.nazwa)]));
            }
            return true;
        }
        // Świętuje, gdy ktoś to zobaczy.
        if !self.ust.cisza && !self.ust.ukryty && kursor_zywy {
            if std::mem::take(&mut self.zabawy.pelna_szafa) {
                self.serca();
                self.mow(crate::jezyk::t("Mam coś dla ciebie! W szafie czekają nowe rzeczy w nagrodę za naszą przyjaźń."));
                return true;
            }
            if self.swietuj() {
                return true;
            }
        }
        if self.ust.cisza || self.ust.ukryty || !self.ust.sztuczki || !kursor_zywy {
            return false;
        }
        if self.zabawy.dzien / 100 % 100 == 12 && self.poza.czas > self.zabawy.prezent {
            self.zagraj(PREZENT);
            return true;
        }
        if self.poza.czas < self.zabawy.nastepna {
            return false;
        }
        let ile = if self.choinka() && self.ma_domek() { 4 } else { 2 };
        self.zagraj([CHOWANY, KUBKI, CHOINKA, CHOINKA][fastrand::usize(..ile)]);
        true
    }
    /// Nowy dzień razem na ekranie; wołane co parę sekund.
    pub fn licz_dzien(&mut self) {
        let dzis = self.zabawy.dzien;
        let ostatnio = self.zabawy.przyjazn.get(self.g.id).map_or(0, |p| p.ostatnio);
        if dzis < ostatnio {
            // Zegar był ustawiony w przyszłość; bez tego licznik stałby do tamtego dnia.
            self.zabawy.zapamietaj(self.g.id, |p| p.ostatnio = dzis);
        } else if dzis > ostatnio && !self.ust.ukryty {
            self.zabawy.pelna_szafa |= najlepszy(&self.zabawy.przyjazn) >= 2 && self.zabawy.przyjazn.values().all(|p| p.dni == 0);
            self.zabawy.zapamietaj(self.g.id, |p| (p.dni, p.ostatnio) = (p.dni + 1, dzis));
        }
    }
    /// „Jesteśmy razem już 30 dni!”
    fn swietuj(&mut self) -> bool {
        let Some(p) = self.zabawy.przyjazn.get_mut(self.g.id) else { return false };
        let Some(ile) = p.okazja() else { return false };
        p.uczczone = ile;
        self.zacznij(Stan::Trik(Trik::Podskoki), 1.8);
        for i in 0..14 {
            self.znak(if i % 2 == 0 { Znak::Gwiazdka } else { Znak::Serce }, los(40.0, 200.0), los(15.0, 110.0));
        }
        let ile = ile.to_string();
        let t = match self.wypowiedz_z_charakterem("razem") {
            Some(t) => t.replace("{ile}", &ile),
            None => self.ogolne("razem", &ile),
        };
        self.mow(t);
        true
    }
    /// Czasem wraca do tego, co razem robili.
    pub(super) fn wspomnij(&mut self) -> bool {
        let Some(p) = self.zabawy.przyjazn.get(self.g.id) else { return false };
        let co: Vec<_> = [("wspomina_glaski", p.glaski, 20), ("wspomina_smakolyki", p.smakolyki, 10), ("wspomina_zabawy", p.zabawy, 10), ("wspomina_dni", p.dni, 5)].into_iter().filter(|(_, ile, od)| ile >= od).collect();
        let Some((sekcja, ile, _)) = fastrand::choice(co) else { return false };
        let t = self.ogolne(sekcja, &ile.to_string());
        self.mow(t);
        true
    }
    /// Głaskanie, karmienie i zabawa zbliżają; głaskanie liczy się raz na pół minuty.
    pub(super) fn zaprzyjaznij(&mut self, ile: u32) {
        // Wspólna zabawa poprawia humor bardziej niż głask.
        if ile > 1 {
            self.udobruchaj(0.5);
        }
        // Trójki to jedzenie i aportowanie; te liczą się osobno.
        if ile != 1 && ile != 3 {
            self.zabawy.zapamietaj(self.g.id, |p| p.zabawy += 1);
        }
        if ile == 1 {
            if self.poza.czas < self.zabawy.po_glaskaniu {
                return;
            }
            self.zabawy.po_glaskaniu = self.poza.czas + 30.0;
        }
        let dzien = self.zabawy.dzien;
        if let Some(n) = self.zabawy.przyjazn.entry(self.g.id.into()).or_default().dodaj(ile, dzien) {
            self.zabawy.awans = Some(n);
        }
    }

    /// Wciśnięcie myszy na zwierzaku. Zwraca true, gdy należało do zabawy, a nie do głaskania i podnoszenia.
    pub fn klik_zabawy(&mut self, k: P) -> bool {
        self.kursor = k;
        self.sluch.uslysz();
        let na = self.na_plotnie(k);
        match &mut self.zabawy.gra {
            Some(Gra::Chowany(g)) if matches!(g.etap, Etap::Chowa | Etap::Siedzi) => {
                (g.etap, g.t) = (Etap::Wyskakuje(Koniec::Znaleziony), 0.0);
                self.dymek = None;
                self.kolejka.retain(|k| k.1);
                self.rzeknij("chowany_znaleziony");
                self.zaprzyjaznij(4);
                true
            }
            Some(Gra::Kubki(g)) => {
                let pod = trafiony_kubek(g, na);
                if let (Kub::Czeka, Some(i)) = (g.etap, pod) {
                    (g.etap, g.t, g.wybrany) = (Kub::Odkrywa, 0.0, i);
                    let sekcja = if i == 0 { "kubki_dobrze" } else { "kubki_zle" };
                    self.dymek = None;
                    self.rzeknij(sekcja);
                    self.sluch.dodaj(if i == 0 { "sukces" } else { "ojej" });
                }
                // Klik w kubek w trakcie mieszania nic nie psuje.
                pod.is_some()
            }
            Some(Gra::Prezent(g)) if na_paczce(na, self.przod) => {
                if g.etap != Pak::Otwiera {
                    (g.etap, g.t) = (Pak::Otwiera, 0.0);
                    self.zaprzyjaznij(2);
                    self.sluch.dodaj("prezent");
                }
                true
            }
            _ => false,
        }
    }

    /// Jeden krok zabawy; zwraca prędkość, z jaką zwierzak chce iść.
    pub(super) fn krok_zabawy(&mut self, dt: f32, sw: &mut dyn Swiat, c: &mut Cele) -> P {
        let Some(mut gra) = self.zabawy.gra.take() else {
            self.zacznij(Stan::Siedzi, 2.0);
            return (0.0, 0.0);
        };
        if let Gra::Chowany(g) = &mut gra && g.t > 2.6 && let Some(i) = g.ikona.take() {
            self.uklad = Uklad::default();
            gra = Gra::ZaIkona(i);
        }
        let v = match &mut gra {
            Gra::Chowany(g) => self.krok_chowanego(g, dt, sw, c),
            Gra::Kubki(g) => self.krok_kubkow(g, dt, c),
            Gra::Prezent(g) => self.krok_prezentu(g, dt, c),
            Gra::Bombka(t) => self.krok_choinki(t, dt, c),
            Gra::Obrazek(g) => self.krok_wyciagania(g, dt, c),
            Gra::ZaIkona(g) => {
                self.krok_za_ikona(g, dt, sw, c);
                (0.0, 0.0)
            }
        };
        if self.stan == Stan::Zabawa {
            self.zabawy.gra = Some(gra);
        }
        v
    }
    /// Punkt ekranu na płótnie zwierzaka.
    fn na_plotnie(&self, k: P) -> P {
        ((k.0 - self.x) / self.s + OS, (k.1 - self.y) / self.s + ZIEMIA)
    }
    /// Bieg do celu; na miejscu zwraca None.
    pub(super) fn biegnij(&mut self, cel: P, c: &mut Cele) -> Option<P> {
        let cel = if self.ust.grawitacja && !self.postac().lata() {
            let Some(cel) = self.biegnie_po_ziemi(cel, c) else { return Some((0.0, 0.0)) };
            cel
        } else {
            cel
        };
        let (d, s) = (odl((self.x, self.y), cel), self.s);
        let v = 330.0 * self.g.tempo.max(0.75) * (s / 0.625).clamp(0.7, 1.6);
        // Długie hamowanie: przy krótszym rozpęd wyniósłby go za cel, nawet za krawędź ekranu.
        let k = (d / (90.0 * s)).min(1.0) * v / d.max(0.01);
        c.patrz = (0.5, 0.0);
        c.radosc = 0.45;
        c.leci = (self.postac().lata() && d > 48.0 * s) as u8 as f32;
        (d > 5.0 * s + 2.0).then_some(((cel.0 - self.x) * k, (cel.1 - self.y) * k))
    }
}

// ---------- Chowany ----------
/// Krawędź, za którą można zniknąć. Wszystko w pikselach ekranu.
#[derive(Clone, Debug)]
struct Kryjowka {
    /// Gdzie stanąć tuż przed kryjówką i w którą stronę się wsuwa.
    przed: P,
    n: P,
    /// Tu zwierzaka nie widać.
    zaslona: Prostokat,
    okno: Option<(isize, Prostokat)>,
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum Koniec {
    Znaleziony,
    /// Nikt go nie znalazł: wychodzi dumny.
    Dumny,
    /// Ktoś zabrał albo przesunął okno, za którym siedział.
    Odkryty,
}
#[derive(Clone, Copy, PartialEq, Debug)]
enum Etap {
    Zakrywa,
    Biegnie,
    Chowa,
    Siedzi,
    Wyskakuje(Koniec),
}
pub(super) struct Chowany {
    /// Pyta jeszcze, czy na pulpicie są ikony, za którymi da się schować.
    pub(super) pulpit: bool,
    /// Pyta jeszcze o ikony na pasku zadań; potem miejsca tuż nad nimi.
    pub(super) szuka_paska: bool,
    pasek: Vec<P>,
    /// Daje nura, żeby wyjrzeć nad inną ikoną.
    przenosi: bool,
    ikona: Option<skrytki::ZaIkona>,
    k: Kryjowka,
    etap: Etap,
    t: f32,
    razem: f32,
    /// Jak głęboko siedzi za krawędzią, w jednostkach rysunku.
    gleb: f32,
    wyglada: bool,
    zmiana: f32,
    okna: f32,
    /// Jak daleko od osi sięga ogon i jak wysoko nad ziemią czubek głowy.
    zasieg: P,
}
/// Bok zwierzaka stojącego przed pionową krawędzią: tyle miejsca od osi, żeby nic za nią nie wystawało.
const PRZED_BOKIEM: f32 = 100.0;

impl Silnik {
    fn kryjowka(&self, okna: &[Okno]) -> Kryjowka {
        const DALEKO: f32 = 1e6;
        let (s, e) = (self.s, self.ekran_przy((self.x, self.y)));
        let wszedzie = Prostokat { x0: -DALEKO, y0: -DALEKO, x1: DALEKO, y1: DALEKO };
        let x = (self.x + los(-600.0, 600.0) * s).clamp(e.x0 + 100.0 * s, (e.x1 - 100.0 * s).max(e.x0 + 100.0 * s));
        // Pionowa krawędź `x`, za którą zwierzak wsuwa się w stronę `n`.
        let bok = |x: f32, n: f32, (y0, y1): (f32, f32), zaslona, okno| {
            let y = (self.y + los(-150.0, 150.0) * s).clamp(y0, y1.max(y0));
            Kryjowka { przed: (x - n * PRZED_BOKIEM * s, y), n: (n, 0.0), zaslona, okno }
        };
        let pion = (e.y0 + 165.0 * s, e.y1 - 2.0);
        let mut v = vec![
            Kryjowka { przed: (x, e.y1 - 1.0), n: (0.0, 1.0), zaslona: Prostokat { y0: e.y1, ..wszedzie }, okno: None },
            bok(e.x0, -1.0, pion, Prostokat { x1: e.x0, ..wszedzie }, None),
            bok(e.x1, 1.0, pion, Prostokat { x0: e.x1, ..wszedzie }, None),
        ];
        // Tylko okno z samego wierzchu: głębsze mogłoby być czymś zasłonięte.
        if let Some(o) = okna.first().filter(|o| !o.powiekszone && e.zawiera(((o.r.x0 + o.r.x1) / 2.0, o.r.y0 + 1.0))) {
            let (r, okno) = (o.r, Some((o.id, o.r)));
            let (a, b) = (r.x0.max(e.x0) + 80.0 * s, r.x1.min(e.x1) - 80.0 * s);
            if r.y0 - e.y0 > 160.0 * s && r.y1 - r.y0 > 150.0 * s && b > a {
                let gora = Kryjowka { przed: (los(a, b), r.y0 - 1.0), n: (0.0, 1.0), zaslona: r, okno };
                v.extend([gora.clone(), gora]);
            }
            let pion = (r.y0.max(e.y0) + 165.0 * s, r.y1.min(e.y1) - 16.0 * s);
            if pion.1 > pion.0 && r.x1 - r.x0 > 200.0 * s {
                if r.x0 - e.x0 > 200.0 * s {
                    v.push(bok(r.x0, 1.0, pion, r, okno));
                }
                if e.x1 - r.x1 > 200.0 * s {
                    v.push(bok(r.x1, -1.0, pion, r, okno));
                }
            }
        }
        v.swap_remove(fastrand::usize(..v.len()))
    }
    /// Miejsca nad ikonami paska na dole tego ekranu, na którym stoi.
    fn nad_paskiem(&self, ikony: Vec<Prostokat>) -> Vec<P> {
        let (s, e) = (self.s, self.ekran_przy((self.x, self.y)));
        ikony.into_iter().filter(|r| (e.y1 - 2.0..e.y1 + 100.0).contains(&r.y0)).map(|r| ((r.x0 + r.x1) / 2.0, e.y1 - 1.0)).filter(|p| p.0 > e.x0 + 100.0 * s && p.0 < e.x1 - 100.0 * s).collect()
    }
    /// Inna ikona niż ta, za którą siedzi teraz.
    fn za_paskiem(&self, miejsca: &[P], teraz: f32) -> Kryjowka {
        let inne: Vec<P> = miejsca.iter().copied().filter(|p| (p.0 - teraz).abs() > 30.0 * self.s).collect();
        let przed = fastrand::choice(inne).unwrap_or(miejsca[0]);
        Kryjowka { przed, n: (0.0, 1.0), zaslona: Prostokat { x0: -1e6, y0: przed.1 + 1.0, x1: 1e6, y1: 1e6 }, okno: None }
    }
    /// Mierzy rysunek raz na zabawę, bo każdy gatunek ma inne uszy, rogi i ogon.
    fn zmierz(&self) -> P {
        let skala = 0.5;
        let z = Poza { stroj: self.ust.stroj, ..Default::default() };
        let pm = obraz_z(skala, MARG, |p| rysuj(p, self.postac(), &z));
        let w = pm.width() as usize;
        let (mut lewy, mut gora) = (w, pm.height() as usize);
        for (i, _) in pm.pixels().iter().enumerate().filter(|(_, q)| q.alpha() > 90) {
            (lewy, gora) = (lewy.min(i % w), gora.min(i / w));
        }
        (OS + MARG[0] - lewy as f32 / skala, ZIEMIA + MARG[1] - gora as f32 / skala)
    }

    fn krok_chowanego(&mut self, g: &mut Chowany, dt: f32, sw: &mut dyn Swiat, c: &mut Cele) -> P {
        let s = self.s;
        g.t += dt;
        let pionowo = g.k.n.1 > 0.0;
        // Uszy albo ogon, oczy wystające zza krawędzi i całkiem schowany.
        let (ogon, czubek) = g.zasieg;
        let glowa = srodek_glowy(self.postac(), &Poza::default());
        let (wystaje, oczy, caly) = if pionowo {
            (czubek - 27.0, ZIEMIA - glowa.1 - 24.0, czubek + 14.0)
        } else {
            (PRZED_BOKIEM + ogon - 30.0, PRZED_BOKIEM + 12.0, PRZED_BOKIEM + ogon.max(90.0) + 14.0)
        };
        // Kryjówka bywa przy samej krawędzi, więc wyskakując, od razu wraca cały na ekran.
        let mut powrot = (0.0, 0.0);
        match g.etap {
            Etap::Zakrywa => {
                if g.pulpit && let Some(ikony) = if g.t < 1.0 { sw.skrytki(true) } else { Some(vec![]) } {
                    g.pulpit = false;
                    g.ikona = self.skrytka(ikony);
                    if g.ikona.is_none() {
                        self.rzeknij("chowany_start");
                    } else if teksty::sekcja(self.g.kwestie, "za_ikonka").is_empty() {
                        self.rzeknij("za_ikonka");
                    } else {
                        self.powiedz("za_ikonka");
                    }
                }
                if g.szuka_paska && let Some(ikony) = if g.t < 1.0 { sw.pasek() } else { Some(vec![]) } {
                    g.szuka_paska = false;
                    g.pasek = self.nad_paskiem(ikony);
                    self.rzeknij(if g.pasek.is_empty() { "chowany_start" } else { "za_paskiem" });
                }
                // Zakrywa oczy, buja się w rytm liczenia, na koniec zerka.
                (c.slupek, c.patrz) = (1.0, (0.2, 0.2));
                c.zakrywa = (0.12..1.75).contains(&g.t) as u8 as f32;
                self.uklad = Uklad { sy: 1.0 - 0.06 * plynnie(g.t, 0.0, 0.1) * (1.0 - plynnie(g.t, 0.1, 0.3)), obrot: (g.t * 5.0).sin() * 4.0 * c.zakrywa, ..Default::default() };
                if g.t > 2.0 && g.ikona.is_none() {
                    self.uklad = Uklad::default();
                    g.zasieg = self.zmierz();
                    g.k = if g.pasek.is_empty() { self.kryjowka(&sw.okna()) } else { self.za_paskiem(&g.pasek, self.x) };
                    (g.etap, g.t) = (Etap::Biegnie, 0.0);
                }
            }
            Etap::Biegnie => match self.biegnij(g.k.przed, c).filter(|_| g.t < 9.0) {
                Some(v) => return v,
                None => {
                    (self.x, self.y) = g.k.przed;
                    self.v = (0.0, 0.0);
                    if !pionowo {
                        self.kier = g.k.n.0;
                    }
                    (g.etap, g.t) = (Etap::Chowa, 0.0);
                }
            },
            Etap::Chowa => {
                // Przysiad, hop i już go nie ma; po chwili jest za zupełnie inną krawędzią.
                self.uklad = Uklad { sy: 1.0 - 0.16 * plynnie(g.t, 0.0, 0.12) * (1.0 - plynnie(g.t, 0.12, 0.22)), lot: 22.0 * (plynnie(g.t, 0.12, 0.45) * PI).sin(), ..Default::default() };
                g.gleb = caly * plynnie(g.t, 0.18, 0.5);
                c.radosc = 1.0;
                // Dymek nad kryjówką zdradziłby, gdzie jest.
                self.dymek = None;
                if g.t > 1.1 {
                    if !g.pasek.is_empty() {
                        g.k = self.za_paskiem(&g.pasek, g.k.przed.0);
                    } else if fastrand::f32() < 0.7 {
                        g.k = self.kryjowka(&sw.okna());
                    }
                    let boczna = g.k.n.0;
                    if boczna != 0.0 {
                        (self.kier, self.przod) = (boczna, boczna);
                    }
                    self.uklad = Uklad::default();
                    // Głębokość liczona dla nowej krawędzi, bo poprzednia mogła mieć inny kierunek.
                    g.gleb = 400.0;
                    (g.etap, g.t, g.zmiana) = (Etap::Siedzi, 0.0, los(3.0, 6.0));
                }
            }
            Etap::Siedzi => {
                g.razem += dt;
                g.zmiana -= dt;
                g.okna -= dt;
                g.gleb = g.gleb.min(caly);
                let blisko = odl(self.kursor, (self.x - g.k.n.0 * g.gleb * s, self.y - 60.0 * s)) < 150.0 * s && self.v_kursora.0.hypot(self.v_kursora.1) > 60.0;
                if g.zmiana <= 0.0 || (g.wyglada && blisko) {
                    g.wyglada = !g.wyglada && !blisko;
                    g.zmiana = if g.wyglada { los(1.6, 2.8) } else { los(3.0, 7.0) };
                    g.przenosi = !g.wyglada && !blisko && g.pasek.len() > 1 && fastrand::f32() < 0.6;
                    if !g.wyglada && !blisko && self.dymek.is_none() && fastrand::f32() < 0.45 {
                        self.rzeknij("chowany_szuka");
                    }
                }
                // Przy bocznej krawędzi wygląda pyszczkiem, a chowa się tyłem na zewnątrz; obraca się, gdy go nie widać.
                let strona = if pionowo { self.kier } else if g.wyglada { -g.k.n.0 } else { g.k.n.0 };
                let mut cel = if g.wyglada { oczy } else { wystaje };
                if strona != self.kier {
                    cel = caly;
                    if g.gleb > caly - 5.0 {
                        (self.kier, self.przod) = (strona, strona);
                    }
                }
                if g.przenosi {
                    cel = caly;
                    if g.gleb > caly - 5.0 {
                        g.przenosi = false;
                        g.k = self.za_paskiem(&g.pasek, g.k.przed.0);
                    }
                }
                let tempo = if cel > g.gleb { 15.0 } else { 6.0 };
                dojdz(&mut g.gleb, cel, tempo, dt);
                // Chichot: całe uszy albo ogon drżą przez chwilę.
                let chichot = plynnie((g.t * 0.37).fract(), 0.80, 0.85) * (g.t * 42.0).sin();
                self.uklad.obrot = 2.2 * chichot + if g.wyglada && !pionowo { 9.0 * self.kier } else { 0.0 };
                c.patrz = if g.wyglada { (((g.t * 2.2).sin() * 1.4).clamp(-1.0, 1.0), -0.2) } else { (0.3, 0.3) };
                c.radosc = (!g.wyglada) as u8 as f32;
                if g.okna <= 0.0 {
                    g.okna = 0.2;
                    if let Some((id, r)) = g.k.okno {
                        // Zakryte innym oknem też już nie jest kryjówką.
                        let ruszone = self.widoczne_okna(sw).into_iter().find(|o| o.id == id).is_none_or(|o| odl((o.r.x0, o.r.y0), (r.x0, r.y0)) > 3.0 || (o.r.x1 - r.x1).abs() > 3.0);
                        if ruszone {
                            (g.etap, g.t) = (Etap::Wyskakuje(Koniec::Odkryty), 0.0);
                        }
                    }
                }
                if g.razem > 40.0 {
                    (g.etap, g.t) = (Etap::Wyskakuje(Koniec::Dumny), 0.0);
                }
            }
            Etap::Wyskakuje(jak) => {
                let k = plynnie(g.t, 0.0, 0.38);
                dojdz(&mut g.gleb, 0.0, 13.0, dt);
                self.uklad = Uklad { lot: 34.0 * (k * PI).sin(), sy: 1.0 + 0.10 * (k * PI).sin(), ..Default::default() };
                c.radosc = 1.0;
                let cel = self.w_ekranie(g.k.przed);
                powrot = ((cel.0 - g.k.przed.0) * k, (cel.1 - g.k.przed.1) * k);
                if g.t > 0.42 {
                    (self.x, self.y) = cel;
                    self.koniec_chowanego(jak);
                }
            }
        }
        if !matches!(g.etap, Etap::Zakrywa | Etap::Biegnie) && self.stan == Stan::Zabawa {
            (self.x, self.y) = (g.k.przed.0 + g.k.n.0 * g.gleb * s + powrot.0, g.k.przed.1 + g.k.n.1 * g.gleb * s + powrot.1);
            self.v = (0.0, 0.0);
        }
        (0.0, 0.0)
    }
    pub(super) fn koniec_chowanego(&mut self, jak: Koniec) {
        self.uklad = Uklad::default();
        match jak {
            Koniec::Znaleziony => {
                self.zacznij(Stan::Trik(Trik::Popisowa), self.postac().sztuczka().1);
                self.poza.radosc = 1.0;
            }
            Koniec::Dumny => {
                self.zacznij(Stan::Trik(Trik::Popisowa), self.postac().sztuczka().1);
                self.rzeknij("chowany_wygral");
            }
            Koniec::Odkryty => self.zacznij(Stan::Trik(Trik::Podskoki), 1.0),
        }
        if jak != Koniec::Odkryty {
            for x in [60.0, 95.0, 130.0, 165.0] {
                self.znak(Znak::Gwiazdka, x, 50.0);
                self.znak(Znak::Serce, x + 12.0, 70.0);
            }
        }
    }
}

// ---------- Trzy kubki ----------
#[derive(Clone, Copy, PartialEq, Debug)]
enum Kub {
    Podchodzi,
    Wjazd,
    Pokaz,
    Miesza,
    Czeka,
    Odkrywa,
    Zjazd,
}
pub(super) struct Kubki {
    etap: Kub,
    t: f32,
    /// Na którym miejscu od lewej stoi każdy kubek. Smakołyk jest zawsze pod kubkiem 0.
    miejsca: [usize; 3],
    zamiana: (usize, usize),
    zostalo: u32,
    runda: usize,
    wybrany: usize,
    /// Nikt nie wybierał, więc zwierzak częstuje się sam.
    sam: bool,
    /// Uniesienie kubków pod kursorem.
    nad: [f32; 3],
}
/// Czas jednej zamiany i liczba zamian w kolejnych rundach.
const RUNDY: [(f32, u32); 3] = [(0.50, 4), (0.36, 6), (0.26, 9)];
const PODLOGA_KUBKOW: f32 = 222.0;
const ROZSTAW: f32 = 74.0;

/// Środek podstawy kubka na płótnie.
fn miejsce_kubka(g: &Kubki, i: usize) -> P {
    let x = |m: usize| OS + (m as f32 - 1.0) * ROZSTAW;
    let (a, b) = g.zamiana;
    let stoi = (x(g.miejsca[i]), PODLOGA_KUBKOW);
    if g.etap != Kub::Miesza || (i != a && i != b) {
        return stoi;
    }
    let k = plynnie(g.t, 0.0, RUNDY[g.runda].0);
    let drugi = if i == a { b } else { a };
    // Jeden jedzie z przodu, drugi z tyłu.
    (lerp(stoi.0, x(g.miejsca[drugi]), k), stoi.1 + (k * PI).sin() * if i == a { 13.0 } else { -15.0 })
}
fn trafiony_kubek(g: &Kubki, (x, y): P) -> Option<usize> {
    (0..3).find(|i| {
        let q = miejsce_kubka(g, *i);
        (x - q.0).abs() < 34.0 && (q.1 - 66.0..q.1 + 8.0).contains(&y)
    })
}

impl Silnik {
    fn krok_kubkow(&mut self, g: &mut Kubki, dt: f32, c: &mut Cele) -> P {
        let s = self.s;
        g.t += dt;
        let na = |g: &mut Kubki, etap| (g.etap, g.t) = (etap, 0.0);
        c.siad = 1.0;
        // Zwierzak zerka na kubek ze smakołykiem; w szybszych rundach już tego nie zdradza.
        let ku = |x: f32| ((x - OS) / 80.0 * self.kier, 0.9);
        c.patrz = if g.runda == 0 || g.etap != Kub::Miesza { ku(miejsce_kubka(g, 0).0) } else { ((g.t * 9.0).sin() * 0.7, 0.9) };
        let pod = if g.etap == Kub::Czeka { trafiony_kubek(g, self.na_plotnie(self.kursor)) } else { None };
        for i in 0..3 {
            dojdz(&mut g.nad[i], (pod == Some(i)) as u8 as f32, 16.0, dt);
        }
        match g.etap {
            Kub::Podchodzi => {
                // Kubki muszą się zmieścić na ekranie po obu stronach.
                let e = self.ekran_przy((self.x, self.y));
                let (b, d) = (130.0 * s, 30.0 * s);
                let cel = (self.x.clamp(e.x0 + b, (e.x1 - b).max(e.x0 + b)), self.na_ziemi((self.x, self.y)).1.clamp(e.y0 + 165.0 * s, (e.y1 - d).max(e.y0 + 165.0 * s)));
                match self.biegnij(cel, c).filter(|_| g.t < 6.0) {
                    Some(v) => {
                        c.siad = 0.0;
                        return v;
                    }
                    None => {
                        c.leci = 0.0;
                        na(g, Kub::Wjazd);
                    }
                }
            }
            Kub::Wjazd if g.t > 0.75 => na(g, Kub::Pokaz),
            Kub::Pokaz if g.t > 1.65 => {
                g.zostalo = RUNDY[g.runda].1;
                g.zamiana = losowa_para();
                na(g, Kub::Miesza);
            }
            Kub::Miesza => {
                c.radosc = 0.45;
                self.uklad.obrot = (self.poza.czas * 9.0).sin() * 2.0;
                if g.t > RUNDY[g.runda].0 + 0.05 {
                    let (a, b) = g.zamiana;
                    g.miejsca.swap(a, b);
                    g.zostalo -= 1;
                    g.zamiana = losowa_para();
                    g.t = 0.0;
                    if g.zostalo == 0 {
                        self.uklad = Uklad::default();
                        na(g, Kub::Czeka);
                    }
                }
            }
            Kub::Czeka => {
                c.patrz = self.patrz_na(self.kursor);
                if let Some(i) = pod {
                    c.patrz = ku(miejsce_kubka(g, i).0);
                }
                if g.t > 25.0 {
                    (g.sam, g.wybrany) = (true, 0);
                    na(g, Kub::Odkrywa);
                }
            }
            Kub::Odkrywa => {
                let trafiony = g.wybrany == 0;
                if trafiony && g.t > 0.3 {
                    // Smakołyk leci do pyszczka, potem mlaskanie.
                    c.radosc = 1.0;
                    c.pysk = if g.t < 0.85 { 0.9 } else { (g.t * 12.0).sin() * 0.5 + 0.4 };
                    self.uklad.lot = 9.0 * plynnie(g.t, 0.85, 0.9) * (g.t * 11.0).sin().abs() * (1.0 - plynnie(g.t, 1.6, 1.8));
                } else if !trafiony {
                    c.patrz = ku(miejsce_kubka(g, if g.t < 0.75 { g.wybrany } else { 0 }).0);
                    self.uklad.obrot = 3.0 * plynnie(g.t, 0.3, 0.4) * (1.0 - plynnie(g.t, 1.0, 1.2)) * (g.t * 24.0).sin();
                }
                if trafiony && !g.sam && g.t - dt <= 0.3 && g.t > 0.3 {
                    self.zaprzyjaznij(2);
                    for x in [60.0, 110.0, 160.0] {
                        self.znak(Znak::Gwiazdka, x, 55.0);
                    }
                }
                if g.t > 2.3 {
                    self.uklad = Uklad::default();
                    g.runda += (trafiony && !g.sam) as usize;
                    if g.sam || g.runda == RUNDY.len() {
                        na(g, Kub::Zjazd);
                    } else {
                        na(g, Kub::Pokaz);
                    }
                }
            }
            Kub::Zjazd if g.t > 0.4 => {
                if g.sam {
                    self.zacznij(Stan::Siedzi, 3.0);
                    self.powiedz("jedzenie");
                } else {
                    // Cały turniej wygrany: jedyny moment na przesadę.
                    self.zacznij(Stan::Trik(Trik::Popisowa), self.postac().sztuczka().1);
                    self.poza.radosc = 1.0;
                    for i in 0..14 {
                        self.znak(if i % 2 == 0 { Znak::Gwiazdka } else { Znak::Serce }, los(30.0, 210.0), los(10.0, 120.0));
                    }
                }
            }
            _ => {}
        }
        (0.0, 0.0)
    }

    fn rysuj_kubki(&self, p: &mut Plotno, g: &Kubki) {
        if g.etap == Kub::Podchodzi {
            return;
        }
        let t = g.t;
        let unies = |i: usize| match g.etap {
            Kub::Pokaz if i == 0 => plynnie(t, 0.15, 0.42) * (1.0 - plynnie(t, 1.2, 1.5)),
            // Klik: najpierw lekkie przyduszenie, potem w górę.
            Kub::Odkrywa => {
                let start = if i == g.wybrany { 0.05 } else if i == 0 { 0.8 } else { 9.0 };
                plynnie(t, start, start + 0.24) * (1.0 - plynnie(t, 1.95, 2.2))
            }
            _ => 0.0,
        };
        // Wjeżdżają i znikają po kolei, z małym przestrzeleniem.
        let skala = |i: usize| {
            let m = g.miejsca[i] as f32 * 0.1;
            match g.etap {
                Kub::Wjazd => {
                    let k = ((t - m) / 0.34).clamp(0.0, 1.0);
                    1.0 - (1.0 - k).powi(3) * (k * 7.0).cos()
                }
                Kub::Zjazd => 1.0 - plynnie(t, m, m + 0.18),
                _ => 1.0,
            }
        };
        let mut kolej = [0, 1, 2];
        kolej.sort_by(|a, b| miejsce_kubka(g, *a).1.total_cmp(&miejsce_kubka(g, *b).1));
        for i in kolej {
            let (x, y) = miejsce_kubka(g, i);
            let (u, sk) = (unies(i), skala(i));
            if sk < 0.02 {
                continue;
            }
            let zjadany = if g.etap == Kub::Odkrywa && g.wybrany == 0 { plynnie(t, 0.42, 0.85) } else { 0.0 };
            if i == 0 && u > 0.05 && zjadany < 1.0 {
                let m = miejsce_pyska(self.postac(), &self.poza);
                let cel = (OS + (m.0 - OS) * self.przod, m.1);
                let q = lerp_p((x, y - 18.0), cel, zjadany);
                p.grupa(|p| {
                    p.przesun(q.0, q.1 - 26.0 * (zjadany * PI).sin());
                    // Słoneczko oddziela smakołyk od futra w podobnym kolorze.
                    let blask = u * (1.0 - plynnie(zjadany, 0.0, 0.5));
                    if blask > 0.02 {
                        p.grupa(|p| {
                            p.obroc(self.poza.czas * 25.0, 0.0, 0.0);
                            p.wypelnij(&gwiazda(0.0, 0.0, 27.0 * blask, 12, 0.82), 0x7A63C4);
                        });
                    }
                    let r = 0.78 * (1.0 - 0.55 * zjadany);
                    p.skaluj(r, r, 0.0, 0.0);
                    rzeczy::mala(p, self.je()[0], self.poza.czas);
                });
            }
            let ucisk = if g.etap == Kub::Odkrywa && i == g.wybrany { 0.10 * plynnie(t, 0.0, 0.03) * (1.0 - plynnie(t, 0.05, 0.12)) } else { 0.0 };
            p.grupa(|p| {
                p.przesun(x + 15.0 * u, y - 31.0 * u - 4.0 * g.nad[i]);
                p.obroc(27.0 * u + g.nad[i] * (self.poza.czas * 14.0).sin() * 3.0, 24.0, 0.0);
                p.skaluj(sk * (1.0 + ucisk), sk * (1.0 - ucisk), 0.0, 0.0);
                kubek(p);
            });
        }
    }
}
fn losowa_para() -> (usize, usize) {
    let a = fastrand::usize(..3);
    (a, (a + fastrand::usize(1..3)) % 3)
}
/// Kubek do góry dnem; (0,0) = środek podstawy.
fn kubek(p: &mut Plotno) {
    const C: u32 = 0xF25353;
    let bok = |y: f32| 20.0 + 7.0 * (y + 56.0) / 56.0;
    let ksztalt = plama(&[(-17., -58.), (0., -60.), (17., -58.), (21., -54.), (24., -28.), (27.5, -3.), (25., 0.5), (0., 3.), (-25., 0.5), (-27.5, -3.), (-24., -28.), (-21., -54.)]);
    p.obrysuj(&ksztalt, 3.0, alfa(ciemniej(C, 0.75), 0.35));
    p.wypelnij(&ksztalt, C);
    p.przytnij(&ksztalt, |p| {
        let pas = |a: f32, b: f32| plama(&[(-bok(a) - 4.0, a), (0.0, a + 3.5), (bok(a) + 4.0, a), (bok(b) + 4.0, b), (0.0, b + 3.5), (-bok(b) - 4.0, b)]);
        p.wypelnij(&pas(-41.0, -18.0), 0xFFF3DC);
        // Światło z lewej i cień z prawej robią walec.
        p.plama(&[(9., -62.), (34., -62.), (34., 6.), (15., 6.)], alfa(ciemniej(C, 0.8), 0.20));
        p.plama(&[(-16., -57.), (-11., -57.), (-15., 0.), (-22., 0.)], alfa(0xFFFFFF, 0.35));
        p.linia(&[(-29., -3.), (0., 0.5), (29., -3.)], 5.5, ciemniej(C, 0.22));
    });
    p.wypelnij(&gwiazda(0.0, -27.0, 8.5, 5, 0.48), 0xFFB52E);
}
fn gwiazda(x: f32, y: f32, r: f32, ramion: usize, wciecie: f32) -> tiny_skia::Path {
    let punkty: Vec<P> = (0..ramion * 2)
        .map(|i| {
            let (k, r) = (i as f32 * PI / ramion as f32 - PI / 2.0, if i % 2 == 0 { r } else { r * wciecie });
            (x + k.cos() * r, y + k.sin() * r)
        })
        .collect();
    wielokat(&punkty)
}

// ---------- Prezent ----------
#[derive(Clone, Copy, PartialEq, Debug)]
enum Pak {
    Wyciaga,
    Niesie,
    Czeka,
    Otwiera,
}
#[derive(Clone, Copy, PartialEq, Debug)]
enum Srodek {
    Rzecz(Rzecz, Option<Zabawa>),
    Zart,
    Ciekawostka,
    Gwiazdki,
}
pub(super) struct Paczka {
    etap: Pak,
    t: f32,
    cel: P,
    kolor: usize,
    co: Srodek,
    nad: f32,
}
/// Papier i wstążka.
const PAPIERY: [(u32, u32); 4] = [(0xE8483F, 0xFFE3A0), (0x2E8B6F, 0xF25353), (0x3D7DCA, 0xFFF3DC), (0x7A63C4, 0xFFC93C)];
/// Paczka stoi przed zwierzakiem, w tę stronę, w którą patrzy.
const PRZED_LAPKI: f32 = 76.0;

fn na_paczce((x, y): P, przod: f32) -> bool {
    (x - OS - PRZED_LAPKI * przod).abs() < 36.0 && (145.0..225.0).contains(&y)
}

impl Silnik {
    fn srodek_paczki(&self) -> Srodek {
        let smakolyk = *fastrand::choice(self.je()).unwrap();
        let zabawka = self.g.zabawki.iter().filter(|(_, z)| matches!(z, Zabawa::Aport | Zabawa::Turla | Zabawa::Kradnie)).nth(fastrand::usize(..3));
        match fastrand::u8(..5) {
            0 => Srodek::Zart,
            1 => Srodek::Ciekawostka,
            2 => Srodek::Gwiazdki,
            3 => zabawka.map_or(Srodek::Rzecz(Rzecz::Pilka, Some(Zabawa::Turla)), |(r, z)| Srodek::Rzecz(*r, Some(*z))),
            _ => Srodek::Rzecz(smakolyk, None),
        }
    }
    fn krok_prezentu(&mut self, g: &mut Paczka, dt: f32, c: &mut Cele) -> P {
        let s = self.s;
        g.t += dt;
        let na = |g: &mut Paczka, etap| (g.etap, g.t) = (etap, 0.0);
        let pod = na_paczce(self.na_plotnie(self.kursor), self.przod);
        dojdz(&mut g.nad, (pod && g.etap != Pak::Otwiera) as u8 as f32, 16.0, dt);
        c.radosc = 0.45;
        match g.etap {
            Pak::Wyciaga => {
                // Zamach: przykuca, potem wyskakuje z paczką zza pleców.
                self.kier = self.ku(self.kursor.0, self.kier);
                self.uklad.sy = 1.0 - 0.09 * plynnie(g.t, 0.0, 0.14) * (1.0 - plynnie(g.t, 0.14, 0.3));
                if g.t > 0.9 {
                    self.uklad = Uklad::default();
                    // Kilka kroków w stronę kursora; paczka ma zostać na ekranie.
                    let e = self.ekran_przy((self.x, self.y));
                    let b = (PRZED_LAPKI + 40.0) * s;
                    let (dx, dy) = (self.kursor.0 - self.kier * 150.0 * s - self.x, self.kursor.1 + 60.0 * s - self.y);
                    let k = (300.0 * s / dx.hypot(dy).max(1.0)).min(1.0);
                    let cel = self.na_ziemi(self.w_ekranie((self.x + dx * k, self.y + dy * k)));
                    g.cel = (cel.0.clamp(e.x0 + b, (e.x1 - b).max(e.x0 + b)), cel.1);
                    na(g, Pak::Niesie);
                }
            }
            Pak::Niesie => {
                if let Some(v) = self.biegnij(g.cel, c).filter(|_| g.t < 3.5) {
                    // Pcha ostrożnie i po ziemi, także ptaki.
                    (c.leci, c.patrz) = (0.0, (0.7, 0.5));
                    return (v.0 * 0.6, v.1 * 0.6);
                }
                na(g, Pak::Czeka);
            }
            Pak::Czeka => {
                c.siad = 1.0;
                // Zerka to na paczkę, to na kursor.
                c.patrz = if g.t % 3.0 < 1.4 { (0.8, 0.7) } else { self.patrz_na(self.kursor) };
                c.radosc = if pod { 0.8 } else { 0.3 };
                if g.t > 50.0 {
                    na(g, Pak::Otwiera);
                }
            }
            Pak::Otwiera => {
                (c.siad, c.patrz) = (1.0, (0.8, 0.5));
                c.radosc = plynnie(g.t, 0.4, 0.8);
                let teraz = |kiedy: f32| g.t >= kiedy && g.t - dt < kiedy;
                if teraz(0.62) {
                    self.dymek = None;
                    self.kolejka.retain(|k| k.1);
                    match g.co {
                        Srodek::Zart => self.zart(),
                        Srodek::Ciekawostka => self.ciekawostka(),
                        _ => self.rzeknij("prezent_otwarty"),
                    }
                    for _ in 0..6 {
                        self.znak(Znak::Gwiazdka, OS + PRZED_LAPKI * self.przod + los(-24.0, 24.0), los(150.0, 175.0));
                    }
                }
                if g.co == Srodek::Gwiazdki && (0.7..3.2).contains(&g.t) && self.czastki.len() < 40 && fastrand::f32() < dt * 28.0 {
                    self.czastki.push(Czastka { znak: Znak::Gwiazdka, x: los(-40.0, 260.0), y: los(-60.0, 20.0), vx: los(-8.0, 8.0), vy: los(90.0, 150.0), zycie: 1.0 });
                }
                if g.co == Srodek::Gwiazdki {
                    self.uklad.lot = 14.0 * plynnie(g.t, 0.8, 0.9) * (1.0 - plynnie(g.t, 2.9, 3.0)) * (g.t * 8.0).sin().abs();
                }
                if g.t > if matches!(g.co, Srodek::Rzecz(..)) { 1.9 } else { 3.4 } {
                    self.uklad = Uklad::default();
                    if let Srodek::Rzecz(r, zabawa) = g.co {
                        // Dalej to już zwykły smakołyk albo zabawka: spada na ziemię i zwierzak się nią zajmuje.
                        self.rzecz = Some(NaEkranie { r, zabawa, x: self.x + (PRZED_LAPKI + 24.0) * self.kier * s, y: self.y, z: 70.0 * s, v: (0.0, 0.0, 60.0), obrot: 0.0, w_rece: false, skala: 1.0, wiek: 0.0, kopniecia: 0, pocisk: None, rozprysk: 0.0 });
                        self.zacznij(Stan::Idzie { cel: (self.x, self.y), bieg: true, po: Po::Rzecz }, 15.0);
                    } else {
                        self.zacznij(Stan::Siedzi, 5.0);
                        self.poza.radosc = 1.0;
                    }
                }
            }
        }
        (0.0, 0.0)
    }

    fn rysuj_prezent(&self, p: &mut Plotno, g: &Paczka, przed: bool) {
        let (t, czas) = (g.t, self.poza.czas);
        let mut m = (OS + PRZED_LAPKI * self.przod, 217.0);
        let (mut skala, mut obrot, mut sy) = (1.0 + 0.05 * g.nad, 0.0, 1.0);
        let otwarcie = if g.etap == Pak::Otwiera { t } else { 0.0 };
        match g.etap {
            Pak::Wyciaga => {
                let k = plynnie(t, 0.14, 0.62);
                // Zza pleców nad głową i na ziemię; pierwszą połowę drogi zasłania zwierzak.
                if (k < 0.45) == przed || k <= 0.0 {
                    return;
                }
                m = (lerp(OS - 25.0 * self.przod, m.0, k), lerp(185.0, m.1, k) - 105.0 * (k * PI).sin());
                skala = 0.35 + 0.65 * k;
                obrot = -200.0 * (1.0 - k) * self.przod;
                sy = 1.0 - 0.16 * plynnie(t, 0.6, 0.66) * (1.0 - plynnie(t, 0.66, 0.85));
            }
            _ if !przed => return,
            Pak::Niesie => obrot = (czas * 15.0).sin() * 2.5,
            Pak::Czeka => {
                // Co chwilę coś w środku puka.
                let puk = t % 2.6;
                let k = plynnie(puk, 1.6, 1.7) * (1.0 - plynnie(puk, 2.1, 2.3));
                obrot = (puk * 34.0).sin() * 5.0 * k + g.nad * (czas * 12.0).sin() * 3.0;
                m.1 -= 5.0 * k * (puk * 17.0).sin().abs();
            }
            Pak::Otwiera => {
                sy = 1.0 - 0.14 * plynnie(t, 0.0, 0.06) * (1.0 - plynnie(t, 0.06, 0.2)) + 0.1 * plynnie(t, 0.4, 0.48) * (1.0 - plynnie(t, 0.48, 0.7));
                let koniec = if matches!(g.co, Srodek::Rzecz(..)) { 1.65 } else { 3.1 };
                skala *= 1.0 - plynnie(t, koniec, koniec + 0.22);
            }
        }
        // Zawartość wyskakuje z pudełka i chwilę wisi nad nim; rysowana przed pudełkiem byłaby z wierzchu.
        let wyskok = plynnie(otwarcie, 0.5, 0.95);
        let zawartosc = |p: &mut Plotno| {
            if wyskok <= 0.0 {
                return;
            }
            p.przesun(m.0 + 24.0 * wyskok * self.przod, m.1 - 20.0 - 58.0 * wyskok - 5.0 * (wyskok * PI).sin() + 2.0 * (czas * 5.0).sin());
            let r = 0.3 + 0.75 * wyskok;
            match g.co {
                Srodek::Rzecz(r_, _) => {
                    p.skaluj(r, r, 0.0, 0.0);
                    rzeczy::mala(p, r_, czas);
                }
                Srodek::Gwiazdki => p.wypelnij(&gwiazda(0.0, 0.0, 21.0 * r * (1.0 - plynnie(otwarcie, 2.9, 3.2)), 5, 0.5), 0xFFC93C),
                _ => {
                    let k = r * (1.0 - plynnie(otwarcie, 3.1, 3.3));
                    p.skaluj(k, k, 0.0, 0.0);
                    liscik(p, g.co == Srodek::Zart);
                }
            }
        };
        p.grupa(zawartosc);
        if skala > 0.02 {
            p.grupa(|p| {
                p.przesun(m.0, m.1);
                p.obroc(obrot, 0.0, -20.0);
                p.skaluj(skala * (2.0 - sy), skala * sy, 0.0, 0.0);
                paczka(p, PAPIERY[g.kolor], otwarcie, self.przod.signum());
            });
        }
    }
}
/// Zwinięta karteczka z żartem (uśmiech) albo ciekawostką (żarówka).
fn liscik(p: &mut Plotno, zart: bool) {
    p.obroc(-7.0, 0.0, 0.0);
    let kartka = plama(&[(-19., -15.), (0., -16.), (19., -15.), (20., 0.), (19., 15.), (0., 16.), (-19., 15.), (-20., 0.)]);
    p.wypelnij(&kartka, 0xFFF8E8);
    p.obrysuj(&kartka, 1.6, alfa(CIEMNY, 0.18));
    if zart {
        p.elipsa(-7.0, -4.0, 2.4, 3.2, CIEMNY);
        p.elipsa(7.0, -4.0, 2.4, 3.2, CIEMNY);
        p.linia(&[(-9., 4.), (0., 9.), (9., 4.)], 2.6, CIEMNY);
    } else {
        p.elipsa(0.0, -3.5, 8.0, 8.0, 0xFFC93C);
        p.linia(&[(-3., 7.), (3., 7.)], 3.0, 0x8A94A6);
        p.linia(&[(-2.5, -3.), (0., 0.), (2.5, -3.)], 1.6, 0xB9770E);
    }
}
/// Pudełko z kokardą; (0,0) = środek podstawy. `t` liczy sekundy od rozwiązania wstążki.
fn paczka(p: &mut Plotno, (papier, wstazka): (u32, u32), t: f32, strona: f32) {
    let rog = |x0: f32, y0: f32, x1: f32, y1: f32| plama(&[(x0 + 2.0, y0), (0.0, y0 - 0.5), (x1 - 2.0, y0), (x1, y0 + 2.0), (x1, y1 - 2.0), (x1 - 2.0, y1), (0.0, y1 + 0.8), (x0 + 2.0, y1), (x0, y1 - 2.0), (x0, y0 + 2.0)]);
    let otwarte = plynnie(t, 0.42, 0.5);
    let pudlo = rog(-25.0, -37.0, 25.0, 0.0);
    p.wypelnij(&pudlo, papier);
    p.przytnij(&pudlo, |p| {
        for (i, x) in [-17.0, -8.5, 8.5, 17.0, -17.0, -8.5, 8.5, 17.0].into_iter().enumerate() {
            p.elipsa(x, if i < 4 { -24.0 } else { -10.0 } + (i % 2) as f32 * 7.0, 2.1, 2.1, alfa(0xFFFFFF, 0.55));
        }
        p.plama(&[(12., -40.), (30., -40.), (30., 4.), (16., 4.)], alfa(ciemniej(papier, 0.8), 0.22));
        p.wypelnij(&wielokat(&[(-4.5, -40.0), (4.5, -40.0), (4.5, 4.0), (-4.5, 4.0)]), wstazka);
        // Cień pod wieczkiem, a po otwarciu ciemne wnętrze.
        p.wypelnij(&wielokat(&[(-30.0, -40.0), (30.0, -40.0), (30.0, -33.0), (-30.0, -33.0)]), alfa(ciemniej(papier, 0.7), 0.35 + 0.5 * otwarte));
    });
    // Wieczko odskakuje w bok, obraca się i znika.
    let lot = plynnie(t, 0.42, 1.0);
    if lot >= 1.0 {
        return;
    }
    p.przesun(strona * 34.0 * lot, -34.0 - 62.0 * (lot * PI * 0.62).sin());
    p.obroc(strona * 95.0 * lot, 0.0, 0.0);
    let k = 1.0 - plynnie(lot, 0.7, 1.0);
    p.skaluj(k, k, 0.0, 0.0);
    let wieko = rog(-28.5, -10.0, 28.5, 1.0);
    p.wypelnij(&wieko, jasniej(papier, 0.12));
    p.przytnij(&wieko, |p| {
        p.wypelnij(&wielokat(&[(-5.0, -14.0), (5.0, -14.0), (5.0, 4.0), (-5.0, 4.0)]), wstazka);
        p.plama(&[(16., -14.), (34., -14.), (34., 6.), (19., 6.)], alfa(ciemniej(papier, 0.8), 0.18));
    });
    // Kokarda: pętelki się kurczą, a końce opadają.
    let wezel = 1.0 - plynnie(t, 0.08, 0.36);
    let cien = ciemniej(wstazka, 0.18);
    for x in [-1.0, 1.0] {
        p.grupa(|p| {
            p.przesun(0.0, -11.0);
            p.skaluj(x, 1.0, 0.0, 0.0);
            let opad = 1.0 - wezel;
            p.linia(&[(1.0, 0.0), (10.0 + 6.0 * opad, 1.0 + 3.0 * opad), (17.0 + 9.0 * opad, 6.0 + 10.0 * opad)], 5.0, cien);
            if wezel > 0.03 {
                p.skaluj(wezel, wezel, 0.0, 0.0);
                p.obroc(-18.0 * opad, 0.0, 0.0);
                p.plama(&[(0., 0.), (6., -11.), (17., -15.), (23., -8.), (18., -1.), (8., 1.)], wstazka);
                p.plama(&[(5., -2.), (10., -8.), (16., -10.), (17., -6.), (12., -3.)], cien);
            }
        });
    }
    if wezel > 0.03 {
        p.elipsa(0.0, -11.5, 5.2 * wezel, 4.8 * wezel, jasniej(wstazka, 0.1));
    }
}

// ---------- Choinka przy domku ----------
/// Środek choinki na płótnie domku i miejsce, które zajmuje na lewo od bałwana.
const X_CHOINKI: f32 = -140.0;
const MIEJSCE_CHOINKI: f32 = 98.0;

impl Silnik {
    /// Stoi w święta, także gdy śnieg nie pada wcale.
    pub fn choinka(&self) -> bool {
        self.ust.snieg && swieta(self.zabawy.dzien)
    }
    /// Lewy margines okna domku: bałwan, a w święta także choinka.
    pub fn lewy_domku(&self) -> f32 {
        MARG_DOMKU[0] + if self.choinka() { MIEJSCE_CHOINKI } else { 0.0 }
    }
    pub(super) fn choinka_w_ruchu(&self) -> bool {
        self.choinka() && (self.poza.czas - self.zabawy.lampki.1 < 1.0 || matches!(self.zabawy.gra, Some(Gra::Bombka(t)) if t > 0.0))
    }
    /// Zegar animacji. `f32` po kilku dniach gubiłby klatki, więc cofa się o pełny obieg, w którym każdy sinus wraca w to samo miejsce.
    pub(crate) fn tyknij(&mut self, dt: f32) {
        self.poza.czas += dt;
        if self.poza.czas > OBIEG {
            let g = &mut self.zabawy;
            for t in [&mut self.poza.czas, &mut g.nastepna, &mut g.prezent, &mut g.po_glaskaniu, &mut g.lampki.1] {
                *t -= OBIEG;
            }
        }
    }
    fn przelacz_lampki(&mut self) {
        self.zabawy.lampki = ((self.zabawy.lampki.0 + 1) % 4, self.poza.czas);
    }
    /// Klik w okno domku; true, gdy trafił w choinkę.
    pub fn klik_choinki(&mut self, k: P) -> bool {
        let trafiona = self.choinka() && k.0 < self.domek.0 + (X_CHOINKI + 54.0 - OS) * self.s * 1.6;
        if trafiona {
            self.przelacz_lampki();
            self.sluch.dodaj("dzwoneczki");
        }
        trafiona
    }
    /// Z której strony podejść: z lewej (-1), chyba że tam kończy się ekran.
    fn strona_choinki(&self) -> (f32, f32) {
        let x = self.domek.0 + (X_CHOINKI - OS) * self.s * 1.6;
        (x, if x - 200.0 * self.s > self.ekran_przy(self.domek).x0 { -1.0 } else { 1.0 })
    }
    fn krok_choinki(&mut self, t: &mut f32, dt: f32, c: &mut Cele) -> P {
        if !(self.choinka() && self.ma_domek()) {
            self.zacznij(Stan::Siedzi, 2.0);
            return (0.0, 0.0);
        }
        let (x, strona) = self.strona_choinki();
        if *t <= 0.0
            && let Some(v) = self.biegnij(self.w_ekranie((x + strona * 142.0 * self.s, self.domek.1 + 4.0)), c).filter(|_| self.t < 12.0)
        {
            return v;
        }
        *t += dt;
        let t = *t;
        self.kier = -strona;
        (c.patrz, c.radosc) = ((0.7, -0.6), 0.3);
        // Wspina się na łapki i ostrożnie trąca bombkę, aż zawiśnie prosto.
        let praca = plynnie(t, 0.5, 0.8) * (1.0 - plynnie(t, 2.5, 2.8));
        c.slupek = (praca > 0.5) as u8 as f32;
        // Ptak sięga bombki, podfruwając.
        c.leci = if self.postac().lata() { 0.55 * praca } else { 0.0 };
        c.lapki = (0.0, praca * (0.86 + 0.14 * (t * 9.0).sin()));
        self.uklad.obrot = 3.0 * praca * (t * 4.5).sin();
        if t >= 2.6 && t - dt < 2.6 {
            self.przelacz_lampki();
            self.rzeknij("choinka");
        }
        if t > 2.8 {
            c.radosc = 1.0;
            c.siad = 1.0;
        }
        if t > 4.6 {
            self.uklad = Uklad::default();
            self.zacznij(Stan::Siedzi, 4.0);
        }
        (0.0, 0.0)
    }
    pub(super) fn rysuj_choinke(&self, p: &mut Plotno) {
        if !self.choinka() {
            return;
        }
        let (uklad, od) = (self.zabawy.lampki.0, self.poza.czas - self.zabawy.lampki.1);
        let strona = self.strona_choinki().1;
        // Krzywo wisząca bombka uspokaja się w trakcie poprawiania.
        let bombka = match self.zabawy.gra {
            Some(Gra::Bombka(t)) if t > 0.0 => (strona, (t * 7.0).sin() * 30.0 * plynnie(t, 0.0, 0.3) * (1.0 - plynnie(t, 1.6, 2.6))),
            _ => (strona, 0.0),
        };
        p.grupa(|p| {
            p.przesun(X_CHOINKI, 213.0);
            p.obroc(5.0 * (-od * 5.0).exp() * (od * 21.0).sin(), 0.0, 0.0);
            choinka(p, self.poza.czas, uklad, od, bombka, self.zima);
        });
    }
}
/// Choinka; (0,0) = środek podstawy. `od` = sekundy od zmiany lampek, bombka = (strona, wychylenie).
fn choinka(p: &mut Plotno, czas: f32, uklad: usize, od: f32, (strona, wychylenie): (f32, f32), snieg: bool) {
    const ZIELEN: u32 = 0x2E8B6F;
    p.plama(&[(-5., -26.), (5., -26.), (6., -8.), (-6., -8.)], 0x7A4B2E);
    let donica = plama(&[(-16., -17.), (0., -16.), (16., -17.), (17., -13.), (13., 1.), (0., 2.5), (-13., 1.), (-17., -13.)]);
    p.wypelnij(&donica, 0xC9563C);
    p.przytnij(&donica, |p| {
        p.plama(&[(5., -20.), (20., -20.), (20., 5.), (6., 5.)], alfa(0x5A1F14, 0.2));
        p.linia(&[(-20., -12.5), (0., -11.), (20., -12.5)], 4.0, 0xFFF3DC);
    });
    // Trzy piętra: (czubek, dół, połowa szerokości).
    const PIETRA: [(f32, f32, f32); 3] = [(-90.0, -24.0, 46.0), (-122.0, -61.0, 36.0), (-150.0, -95.0, 25.0)];
    for (i, (g, d, w)) in PIETRA.into_iter().enumerate() {
        let pietro = plama(&[(0., g), (w * 0.2, lerp(g, d, 0.32)), (w * 0.56, lerp(g, d, 0.68)), (w, d - 2.0), (w * 0.86, d + 3.0), (w * 0.5, d + 0.5), (w * 0.28, d + 6.0), (0., d + 3.0), (-w * 0.28, d + 6.0), (-w * 0.5, d + 0.5), (-w * 0.86, d + 3.0), (-w, d - 2.0), (-w * 0.56, lerp(g, d, 0.68)), (-w * 0.2, lerp(g, d, 0.32))]);
        p.wypelnij(&pietro, pion(g, jasniej(ZIELEN, 0.10 + 0.05 * i as f32), d + 6.0, ciemniej(ZIELEN, 0.16)));
        p.przytnij(&pietro, |p| {
            p.plama(&[(w * 0.25, g), (w + 8.0, g), (w + 8.0, d + 8.0), (w * 0.5, d + 8.0)], alfa(0x0E3B2E, 0.16));
            // Śnieg na końcach gałęzi.
            for x in [-1.0, 1.0].into_iter().filter(|_| snieg) {
                p.plama(&[(x * w * 0.62, d - 12.0), (x * w * 0.84, d - 8.0), (x * (w + 3.0), d - 2.0), (x * w * 0.9, d - 1.0), (x * w * 0.74, d - 5.5)], 0xF4FAFF);
            }
        });
    }
    let bombka = |p: &mut Plotno, x: f32, y: f32, r: f32, kolor: u32| {
        p.elipsa(x, y, r, r, pion(y - r, jasniej(kolor, 0.12), y + r, ciemniej(kolor, 0.18)));
        p.elipsa(x - r * 0.35, y - r * 0.38, r * 0.26, r * 0.2, alfa(0xFFFFFF, 0.8));
        p.elipsa(x, y - r - 0.6, 1.7, 1.4, 0xE0A526);
    };
    for (x, y, r, k) in [(-21.0, -30.0, 5.0, 0xF25353), (12.0, -27.0, 5.4, 0x3D7DCA), (-9.0, -69.0, 4.8, 0xFFC93C), (6.0, -101.0, 4.4, 0xF25353), (-strona * 30.0, -53.0, 5.0, 0x7A63C4)] {
        bombka(p, x, y, r, k);
    }
    p.grupa(|p| {
        p.obroc(wychylenie, strona * 30.0, -62.0);
        p.linia(&[(strona * 30.0, -63.0), (strona * 30.0, -58.0)], 1.0, 0xE0A526);
        bombka(p, strona * 30.0, -53.0, 5.4, 0xF25353);
    });
    // Lampki: sznur na każdym piętrze, zapalane po kolei od dołu.
    const KOLORY: [&[u32]; 4] = [&[0xFFD76B], &[0xFF6B6B, 0xFFD76B, 0x6FE3C1, 0xFF9FD0], &[0xFFD76B, 0xFF6B6B], &[0xBFE6FF, 0xFFFFFF]];
    let mut nr = 0;
    for (rzad, (w, y, ile)) in [(31.0, -41.0, 5), (23.0, -77.0, 4), (14.0, -110.0, 3)].into_iter().enumerate() {
        let sznur = |k: f32| (lerp(-w, w, k), y + 12.0 * (k * PI).sin() - 3.0 * k);
        p.linia(&std::array::from_fn::<P, 7, _>(|i| sznur(i as f32 / 6.0)), 1.3, 0x14523F);
        for i in 0..ile {
            let (x, y) = sznur((i as f32 + 0.5) / ile as f32);
            let n = nr as f32;
            let swieci = match uklad {
                0 => 0.86 + 0.14 * (czas * 1.6 + n).sin(),
                1 => if ((czas / 0.7) as usize + nr).is_multiple_of(2) { 1.0 } else { 0.18 },
                2 => (0.5 + 0.5 * (czas * 3.2 - rzad as f32 * 1.7 - i as f32 * 0.35).sin()).powi(2),
                _ => (0.5 + 0.5 * (czas * (1.1 + (n * 0.37).fract()) + n * 2.4).sin()).powi(2),
            } * plynnie(od, 0.05 + n * 0.035, 0.17 + n * 0.035);
            let kolor = KOLORY[uklad][nr % KOLORY[uklad].len()];
            p.elipsa(x, y, 6.5, 6.5, alfa(kolor, 0.34 * swieci));
            p.elipsa(x, y, 3.0, 3.4, miks(0x3F6A5C, kolor, swieci));
            p.elipsa(x - 0.7, y - 0.9, 1.1, 1.1, alfa(0xFFFFFF, 0.85 * swieci));
            nr += 1;
        }
    }
    let g = gwiazda(0.0, -152.0, 11.0, 5, 0.5);
    p.wypelnij(&g, 0xFFC93C);
    p.obrysuj(&g, 1.2, 0xE0A526);
}

// ---------- Rysowanie ----------
/// Miniatura do okna ustawień; (0,0) = środek podłogi, wysokość ok. 150.
pub fn obrazek(p: &mut Plotno, ktora: usize, smakolyk: Rzecz) {
    match ktora {
        KUBKI => {
            for (x, uniesiony) in [(-50.0, false), (50.0, false), (0.0, true)] {
                p.grupa(|p| {
                    if uniesiony {
                        p.grupa(|p| {
                            p.przesun(0.0, -25.0);
                            rzeczy::mala(p, smakolyk, 0.4);
                        });
                        p.przesun(x + 6.0, -62.0);
                        p.obroc(16.0, 0.0, 0.0);
                    } else {
                        p.przesun(x, 0.0);
                    }
                    p.skaluj(0.92, 0.92, 0.0, 0.0);
                    kubek(p);
                });
            }
        }
        CHOINKA => {
            p.skaluj(0.92, 0.92, 0.0, 0.0);
            choinka(p, 0.4, 1, 9.0, (1.0, 0.0), true);
        }
        OBRAZEK => odbitka(p),
        _ => {
            p.skaluj(1.9, 1.9, 0.0, 0.0);
            paczka(p, PAPIERY[2], 0.0, 1.0);
        }
    }
}
/// Zdjęcie w białej ramce: słońce nad górkami i serduszko.
fn odbitka(p: &mut Plotno) {
    p.obroc(-6.0, 0.0, 0.0);
    let r = |x: f32, y0: f32, y1: f32| wielokat(&[(-x, y0), (x, y0), (x, y1), (-x, y1)]);
    p.wypelnij(&r(66.0, -128.0, 0.0), 0xFFFFFF);
    p.obrysuj(&r(66.0, -128.0, 0.0), 2.0, alfa(CIEMNY, 0.16));
    let zdjecie = r(57.0, -119.0, -25.0);
    p.wypelnij(&zdjecie, pion(-119.0, 0x8CCBF0, -25.0, 0xDDF1FB));
    p.przytnij(&zdjecie, |p| {
        p.elipsa(26.0, -93.0, 13.0, 13.0, 0xFFC93C);
        p.elipsa(-30.0, -18.0, 56.0, 40.0, 0x6CC08B);
        p.elipsa(38.0, -14.0, 50.0, 34.0, 0x43A878);
    });
    serce(p, -24.0, -72.0, 15.0, 0xF25353);
}
impl Silnik {
    /// Cienie rekwizytów, poza białą obwódką naklejki.
    pub(super) fn cienie_zabawy(&self, pm: &mut Pixmap) {
        let mut cien = |x: f32, y: f32, r: f32| {
            Plotno::nowe(pm, Transform::from_row(self.s, 0.0, 0.0, self.s, MARG[0] * self.s, MARG[1] * self.s)).elipsa(x, y, r, 5.5, alfa(0x14261D, 0.18));
        };
        match &self.zabawy.gra {
            Some(Gra::Kubki(g)) if !matches!(g.etap, Kub::Podchodzi | Kub::Wjazd | Kub::Zjazd) => {
                for i in 0..3 {
                    let (x, y) = miejsce_kubka(g, i);
                    cien(x + 2.0, y + 1.5, 33.0);
                }
            }
            Some(Gra::Prezent(g)) if matches!(g.etap, Pak::Niesie | Pak::Czeka) => cien(OS + PRZED_LAPKI * self.przod + 2.0, 217.5, 32.0),
            _ => {}
        }
    }
    /// Rekwizyty zabawy za zwierzakiem albo przed nim.
    pub(super) fn rysuj_zabawe(&self, p: &mut Plotno, przed: bool) {
        match &self.zabawy.gra {
            Some(Gra::Kubki(g)) if przed => self.rysuj_kubki(p, g),
            Some(Gra::Prezent(g)) => self.rysuj_prezent(p, g, przed),
            _ => {}
        }
    }
    /// Ściera to, co jest za krawędzią kryjówki. `k` = gotowa klatka zwierzaka.
    pub(super) fn zaslon(&self, k: &mut Pixmap) {
        let zaslona = match &self.zabawy.gra {
            Some(Gra::Chowany(g)) if !matches!(g.etap, Etap::Zakrywa | Etap::Biegnie) => Some(g.k.zaslona),
            Some(Gra::Obrazek(g)) => self.za_krawedzia(g),
            Some(Gra::ZaIkona(g)) => return self.za_ikone(g, k, self.s * self.glebia()),
            _ => None,
        };
        let Some(r) = zaslona else { return };
        let (w, h) = (k.width() as i32, k.height() as i32);
        let lg = ((self.x - (OS + MARG[0]) * self.s).round(), (self.y - (ZIEMIA + MARG[1]) * self.s).round());
        let na = |v: f32, bok: i32| (v.clamp(-1e5, 1e5) as i32).clamp(0, bok) as usize;
        let (x0, x1) = (na(r.x0 - lg.0, w), na(r.x1 - lg.0, w));
        let puste = tiny_skia::PremultipliedColorU8::TRANSPARENT;
        for y in na(r.y0 - lg.1, h)..na(r.y1 - lg.1, h) {
            k.pixels_mut()[y * w as usize..][x0..x1.max(x0)].fill(puste);
        }
    }
}

#[cfg(test)]
mod testy {
    use super::super::testy::{Atrapa, EKRANY, przez, silnik};
    use super::*;

    fn etap(z: &Silnik) -> Option<Etap> {
        match &z.zabawy.gra {
            Some(Gra::Chowany(g)) => Some(g.etap),
            _ => None,
        }
    }
    /// Ile pikseli zwierzaka widać.
    fn widac(z: &Silnik) -> usize {
        z.klatka().pixels().iter().filter(|q| q.alpha() > 200).count()
    }
    /// Za paskiem zadań: wystaje tylko nad jego krawędzią i wygląda nad różnymi ikonami, a kliknięty daje się znaleźć.
    #[test]
    fn chowa_sie_za_paskiem_zadan() {
        let e = EKRANY[0];
        let ikony = [700.0, 760.0, 1100.0].map(|x| Prostokat { x0: x, y0: e.y1 + 4.0, x1: x + 44.0, y1: e.y1 + 44.0 });
        let (mut bylo, mut miejsca) = (0, std::collections::BTreeSet::new());
        for ziarno in 0..24 {
            let (mut z, mut sw) = (silnik(), Atrapa::default());
            sw.pasek = ikony.to_vec();
            z.ekrany = EKRANY.to_vec();
            fastrand::seed(ziarno);
            przez(&mut z, &mut sw, 0.1, (900.0, 500.0));
            z.zabawa(CHOWANY);
            if !matches!(&z.zabawy.gra, Some(Gra::Chowany(g)) if g.szuka_paska) {
                continue;
            }
            bylo += 1;
            for i in 0..34 * 30 {
                przez(&mut z, &mut sw, 1.0 / 30.0, (100.0, 100.0));
                if etap(&z) == Some(Etap::Siedzi) {
                    miejsca.insert(z.x as i32);
                    if i % 40 != 0 {
                        continue;
                    }
                    // Pod krawędzią paska nie ma ani piksela.
                    let k = z.klatka();
                    let dol = (e.y1 - (z.y - (ZIEMIA + MARG[1]) * z.s).round()).max(0.0) as usize * k.width() as usize;
                    assert!(k.pixels().iter().skip(dol).all(|q| q.alpha() == 0));
                }
            }
            let y = e.y1 - 6.0;
            assert!(z.klik_zabawy((z.x, y)) && z.dymek.is_some());
            przez(&mut z, &mut sw, 0.8, (100.0, 100.0));
            assert!(!z.zabawa_trwa() && z.y <= e.y1);
        }
        assert!(bylo > 4 && miejsca.iter().eq(&[722, 782, 1122]), "{bylo} {miejsca:?}");
    }
    /// Gdy kryjówkę zakryje inne okno, wyskakuje, zamiast siedzieć za czymś, czego nie widać.
    #[test]
    fn wychodzi_zza_zakrytego_okna() {
        let mut za_oknem = 0;
        for ziarno in 0..40 {
            let (mut z, mut sw) = (silnik(), Atrapa::default());
            fastrand::seed(ziarno);
            przez(&mut z, &mut sw, 0.1, (900.0, 500.0));
            z.zabawa(CHOWANY);
            for _ in 0..200 {
                przez(&mut z, &mut sw, 0.1, (100.0, 100.0));
                if etap(&z) == Some(Etap::Siedzi) {
                    break;
                }
            }
            if etap(&z) != Some(Etap::Siedzi) || !matches!(&z.zabawy.gra, Some(Gra::Chowany(g)) if g.k.okno.is_some()) {
                continue;
            }
            za_oknem += 1;
            sw.nad = vec![Okno { id: 9, r: EKRANY[0], powiekszone: true, aktywne: true }];
            przez(&mut z, &mut sw, 1.0, (100.0, 100.0));
            assert!(!z.zabawa_trwa(), "ziarno {ziarno}: dalej się chowa");
        }
        assert!(za_oknem > 5, "za oknem był {za_oknem} razy");
    }
    #[test]
    fn chowany_znaleziony_przerwany_i_do_konca() {
        for ziarno in 0..12 {
            let (mut z, mut sw) = (silnik(), Atrapa::default());
            fastrand::seed(ziarno);
            przez(&mut z, &mut sw, 0.1, (900.0, 500.0));
            let caly = widac(&z);
            let do_kryjowki = |z: &mut Silnik, sw: &mut Atrapa| {
                z.zabawa(CHOWANY);
                for _ in 0..200 {
                    przez(z, sw, 0.1, (100.0, 100.0));
                    if etap(z) == Some(Etap::Siedzi) {
                        break;
                    }
                }
                przez(z, sw, 1.5, (100.0, 100.0));
                assert_eq!(etap(z), Some(Etap::Siedzi));
            };
            do_kryjowki(&mut z, &mut sw);
            let teraz = widac(&z);
            assert!(teraz > caly / 60 && teraz < caly / 3, "ziarno {ziarno}: wystaje {teraz} z {caly}");
            // Znaleziony: od razu mówi, a po chwili stoi cały na ekranie.
            assert!(z.klik_zabawy((z.x, z.y)));
            assert!(z.dymek.is_some());
            przez(&mut z, &mut sw, 0.6, (100.0, 100.0));
            assert!(!z.zabawa_trwa() && z.w_ekranie((z.x, z.y)) == (z.x, z.y), "został na {:?}", (z.x, z.y));
            assert_eq!(z.zabawy.przyjazn["pies"].punkty, 4);
            // Przerwany poleceniem jest na ekranie, a rysunek dojeżdża za nim, zamiast przeskoczyć.
            do_kryjowki(&mut z, &mut sw);
            let widac = |z: &Silnik| (z.x + (z.uklad.dx + z.reszta.dx) * z.s, z.y - (z.uklad.lot + z.reszta.lot) * z.s);
            let przed = widac(&z);
            z.zabawa(KONIEC);
            assert!(!z.zabawa_trwa() && z.w_ekranie((z.x, z.y)) == (z.x, z.y));
            przez(&mut z, &mut sw, 1.0 / 60.0, (100.0, 100.0));
            assert!(odl(przed, widac(&z)) < 40.0 * z.s, "ziarno {ziarno}: {przed:?} -> {:?}", widac(&z));
            // Tak samo inna zabawa wybrana z menu, gdy siedzi w kryjówce.
            do_kryjowki(&mut z, &mut sw);
            z.zabawa(PREZENT);
            assert!(z.w_ekranie((z.x, z.y)) == (z.x, z.y));
            z.zabawa(KONIEC);
            // Nikt nie szuka: sam wychodzi.
            do_kryjowki(&mut z, &mut sw);
            przez(&mut z, &mut sw, 41.0, (100.0, 100.0));
            assert!(!z.zabawa_trwa());
        }
    }
    #[test]
    fn kubki_wygrana_pudlo_i_przerwanie() {
        let (mut z, mut sw) = (silnik(), Atrapa::default());
        let daleko = (100.0, 100.0);
        przez(&mut z, &mut sw, 0.1, daleko);
        let kubki = |z: &Silnik| match &z.zabawy.gra {
            Some(Gra::Kubki(g)) => Some((g.etap, g.runda, [0, 1].map(|i| miejsce_kubka(g, i)))),
            _ => None,
        };
        let czekaj_na_wybor = |z: &mut Silnik, sw: &mut Atrapa| {
            (0..150).find(|_| {
                przez(z, sw, 0.1, daleko);
                kubki(z).is_some_and(|k| k.0 == Kub::Czeka)
            });
            let [dobry, zly] = kubki(z).unwrap().2.map(|q| (z.x + (q.0 - OS) * z.s, z.y + (q.1 - 30.0 - ZIEMIA) * z.s));
            (dobry, zly)
        };
        z.zabawa(KUBKI);
        // Pudło nie przesuwa rundy, trzy trafienia kończą turniej.
        let (_, zly) = czekaj_na_wybor(&mut z, &mut sw);
        assert!(z.klik_zabawy(zly));
        assert_eq!((kubki(&z).unwrap().0, z.zabawy.przyjazn.get("pies")), (Kub::Odkrywa, None));
        for runda in 0..3 {
            let (dobry, _) = czekaj_na_wybor(&mut z, &mut sw);
            assert_eq!(kubki(&z).unwrap().1, runda);
            assert!(z.klik_zabawy(dobry));
            przez(&mut z, &mut sw, 0.5, daleko);
        }
        przez(&mut z, &mut sw, 3.0, daleko);
        assert!(!z.zabawa_trwa());
        assert_eq!(z.zabawy.przyjazn["pies"].punkty, 6);
        // Bez wyboru częstuje się sam; w dowolnej chwili można go podnieść.
        z.zabawa(KUBKI);
        czekaj_na_wybor(&mut z, &mut sw);
        przez(&mut z, &mut sw, 29.0, daleko);
        assert!(!z.zabawa_trwa());
        z.zabawa(KUBKI);
        przez(&mut z, &mut sw, 3.0, daleko);
        assert!(!z.klik_zabawy((z.x, z.y - 110.0 * z.s)), "klik w głowę ma głaskać");
        z.chwyc();
        assert!(!z.zabawa_trwa() && z.trzymany());
    }
    #[test]
    fn prezent_otwarty_sam_i_przerwany() {
        let (mut z, mut sw) = (silnik(), Atrapa::default());
        let daleko = (100.0, 100.0);
        przez(&mut z, &mut sw, 0.1, daleko);
        let otworz = |z: &mut Silnik, sw: &mut Atrapa, co: Srodek| {
            z.zabawa(PREZENT);
            if let Some(Gra::Prezent(g)) = &mut z.zabawy.gra {
                g.co = co;
            }
            przez(z, sw, 6.0, daleko);
            assert!(!z.klik_zabawy((z.x, z.y - 90.0 * z.s)), "klik w zwierzaka ma głaskać");
            assert!(z.klik_zabawy((z.x + PRZED_LAPKI * z.kier * z.s, z.y - 15.0 * z.s)));
            z.dymek = None;
            przez(z, sw, 1.0, daleko);
            assert!(z.dymek.is_some());
            przez(z, sw, 3.0, daleko);
            assert!(!z.zabawa_trwa());
        };
        for co in [Srodek::Zart, Srodek::Ciekawostka, Srodek::Gwiazdki] {
            otworz(&mut z, &mut sw, co);
        }
        let smakolyk = z.g.jedzenie[0];
        otworz(&mut z, &mut sw, Srodek::Rzecz(smakolyk, None));
        assert!(z.rzecz.is_some() || matches!(z.stan, Stan::Je(_)), "smakołyk miał zostać na ekranie");
        assert_eq!(z.zabawy.przyjazn["pies"].punkty, 8);
        // Nieklikany otwiera się sam, a podniesienie zwierzaka go zabiera.
        z.zabawa(PREZENT);
        przez(&mut z, &mut sw, 62.0, daleko);
        assert!(!z.zabawa_trwa());
        z.zabawa(PREZENT);
        przez(&mut z, &mut sw, 1.5, daleko);
        z.chwyc();
        assert!(!z.zabawa_trwa() && z.trzymany());
        // Sam przynosi tylko w grudniu i nie w ciszy.
        z.pusc();
        (z.zabawy.prezent, z.zabawy.nastepna) = (0.0, f32::MAX);
        z.zabawy.dzien = 20270110;
        assert!(!z.sam_sie_bawi(true));
        z.zabawy.dzien = 20261224;
        z.ust.cisza = true;
        assert!(!z.sam_sie_bawi(true));
        z.ust.cisza = false;
        assert!(z.sam_sie_bawi(true) && matches!(z.zabawy.gra, Some(Gra::Prezent(_))));
    }
    #[test]
    fn zegar_zawija_sie_bez_przeskoku() {
        let mut z = silnik();
        (z.poza.czas, z.zabawy.nastepna) = (OBIEG - 0.01, OBIEG + 100.0);
        let machnal = |z: &Silnik| (z.poza.czas * 16.0).sin();
        let przed = machnal(&z);
        z.tyknij(0.02);
        assert!(z.poza.czas < 1.0 && (z.zabawy.nastepna - z.poza.czas - 99.99).abs() < 0.01);
        assert!((machnal(&z) - przed).abs() < 0.35, "{przed} -> {}", machnal(&z));
    }
    #[test]
    fn choinka_stoi_w_swieta_i_ma_lampki() {
        let (mut z, mut sw) = (silnik(), Atrapa::default());
        let daleko = (100.0, 100.0);
        for (dzien, stoi) in [(20261130, false), (20261201, true), (20270106, true), (20270107, false)] {
            z.zabawy.dzien = dzien;
            assert_eq!(z.choinka(), stoi, "{dzien}");
        }
        z.zabawy.dzien = 20261224;
        przez(&mut z, &mut sw, 0.1, daleko);
        // Bez śniegu znika bałwan i czapa na dachu, a choinka zostaje.
        let bialych = |z: &Silnik| z.klatka_domku().pixels().iter().filter(|p| p.alpha() == 255 && p.red() > 225 && p.green() > 235).count();
        z.zima = true;
        let ze_sniegiem = bialych(&z);
        z.zima = false;
        assert!(z.choinka() && bialych(&z) * 3 < ze_sniegiem, "{} {ze_sniegiem}", bialych(&z));
        let x = z.strona_choinki().0;
        assert!(z.klik_choinki((x, z.domek.1 - 50.0)) && z.zabawy.lampki.0 == 1);
        assert!(!z.klik_choinki(z.domek));
        // Poprawiona bombka zmienia lampki; podniesiony zwierzak zostawia choinkę w spokoju.
        z.zabawa(CHOINKA);
        przez(&mut z, &mut sw, 17.0, daleko);
        assert!(!z.zabawa_trwa() && z.zabawy.lampki.0 == 2);
        z.zabawa(CHOINKA);
        przez(&mut z, &mut sw, 0.5, daleko);
        z.chwyc();
        assert!(!z.zabawa_trwa() && z.trzymany());
        z.pusc();
        z.ust.snieg = false;
        z.zabawa(CHOINKA);
        assert!(!z.zabawa_trwa());
    }
    #[test]
    fn przyjazn_rosnie_z_limitem() {
        let mut p = Przyjazn::default();
        assert_eq!(p.poziom(), 1);
        assert_eq!(p.dodaj(19, 20261223), None);
        assert_eq!(p.dodaj(1, 20261223), Some(2));
        p.dodaj(500, 20261223);
        assert_eq!(p.punkty, LIMIT_DNIA);
        let dni = (1..).find(|d| p.dodaj(500, *d) == Some(10)).unwrap();
        assert_eq!((dni, p.poziom(), p.postep()), (29, 10, 1.0));
        // Awans świętuje przy najbliższej okazji, a inny gatunek ma własne serduszka.
        let (mut z, mut sw) = (silnik(), Atrapa::default());
        z.zaprzyjaznij(20);
        przez(&mut z, &mut sw, 4.0, (900.0, 500.0));
        assert!(z.zabawy.awans.is_none());
        assert!(z.dymek.as_ref().is_none_or(|d| d.tekst.ends_with("(poziom 2)")));
        assert!(!z.zabawy.przyjazn.contains_key("kot"));
    }
    #[test]
    fn zegar_z_przyszlosci_nie_zatrzymuje_dni() {
        let mut z = silnik();
        let dni = |z: &Silnik| z.zabawy.przyjazn["pies"].dni;
        for (dzien, ile) in [(20261230, 1), (20261230, 1), (20270102, 2), (20360101, 3), (20270103, 3), (20270104, 4)] {
            z.zabawy.dzien = dzien;
            z.licz_dzien();
            assert_eq!(dni(&z), ile, "{dzien}");
        }
        // Przy dwóch zwierzakach drugi pamięta tę samą datę z przyszłości.
        let przyszly = || BTreeMap::from([("pies".to_string(), Przyjazn { dni: 3, ostatnio: 20990101, ..Default::default() })]);
        let (mut a, mut b) = (przyszly(), przyszly());
        zrownaj(&mut a, &mut b);
        assert!(a["pies"].ostatnio == dzis() && a == b);
    }
    #[test]
    fn dawni_przyjaciele_dowiaduja_sie_o_szafie() {
        for (punkty, mowi) in [(130, true), (0, false)] {
            let mut z = silnik();
            z.zabawy.zapamietaj("pies", |p| p.punkty = punkty);
            z.zabawy.dzien = 20261225;
            z.licz_dzien();
            assert!(!z.sam_sie_bawi(false), "nikt nie patrzy");
            assert_eq!(z.zabawy.pelna_szafa, mowi);
            assert_eq!(z.sam_sie_bawi(true), mowi);
            assert!(!z.zabawy.pelna_szafa && !z.sam_sie_bawi(true), "mówi raz");
        }
    }
    #[test]
    fn serduszka_nie_gina_gdy_drugi_zmieni_gatunek() {
        let serca = |s: &[(&str, u32)]| s.iter().map(|(g, punkty)| (g.to_string(), Przyjazn { punkty: *punkty, ..Default::default() })).collect::<BTreeMap<_, _>>();
        let (mut a, mut b) = (serca(&[("pies", 40), ("kot", 5)]), serca(&[("pies", 10), ("kot", 70), ("lis", 1)]));
        zrownaj(&mut a, &mut b);
        assert_eq!((&a, &b), (&serca(&[("pies", 40), ("kot", 70), ("lis", 1)]), &a));
    }
}

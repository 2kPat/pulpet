//! Zwierzak i rysunki użytkownika: podchodzi, zgaduje, co to, i się tym bawi. Moduł jest częścią silnika (widzi jego prywatne pola).
use super::{uczucia::Ikonka, zabawy::plynnie, *};
use crate::{
    ptak::gorka,
    rysunek::{self, Kreska, RZECZY, Robi, Rysunek, Wzorce},
};

/// Więcej rysunków naraz tylko by przeszkadzało; najstarszy znika.
const NAJWIECEJ: usize = 16;

/// Na takie słowo odpowiada tym samym.
const POWITANIA: [&str; 10] = ["hej", "hejka", "cześć", "czesc", "siema", "siemka", "witaj", "elo", "hi", "hello"];

pub struct Malowanie {
    pub rysunki: Vec<Rysunek>,
    /// Ktoś właśnie rysuje: siedzi i patrzy na ołówek.
    pub kartka: bool,
    /// Ktoś trzyma gumkę albo młotek, więc nie trzeba o nie prosić.
    pub w_reku: bool,
    /// Rośnie, gdy kresek przybyło, ubyło albo zmieniły miejsce.
    pub wersja: u32,
    /// Rysunki, których jeszcze nie oglądał.
    kolejka: Vec<u32>,
    nr: u32,
    gra: Option<Gra>,
    /// Powstają przy pierwszym rysunku.
    wzorce: Option<Wzorce>,
    /// Rysunki, których użytkownik nauczył sam, w formacie `dane/rysunki.txt`.
    pub swoje: String,
    /// W małym domku zwierzak maleje.
    skala: f32,
    /// Ile sekund do powrotu do rysunku z własnej woli.
    za: f32,
    /// To samo dla toru i ile razy już go pokonał: za każdym razem ma na niego mniejszą ochotę.
    tor_za: f32,
    torow: usize,
    /// Ile razy z rzędu coś mu przerwało ten sam tor.
    przerwane: (u32, u8),
}
impl Default for Malowanie {
    fn default() -> Self {
        Malowanie { rysunki: vec![], kartka: false, w_reku: false, wersja: 0, kolejka: vec![], nr: 0, gra: None, wzorce: None, swoje: String::new(), skala: 1.0, za: 0.0, tor_za: 0.0, torow: 0, przerwane: (0, 0) }
    }
}
impl Malowanie {
    /// Przez tyle sekund sam z siebie do rysunków nie wraca.
    pub(super) fn odpocznij(&mut self, sekund: f32) {
        self.za = sekund;
    }
    /// Siedzi w tym rysunku albo właśnie się nim zajmuje.
    pub(super) fn bawi_sie(&self, id: u32) -> bool {
        self.gra.as_ref().is_some_and(|g| g.id == id)
    }
    pub(super) fn skala(&self) -> f32 {
        self.skala
    }
    /// Przerwany tor: wróci na niego, gdy skończy to, co mu przerwało. Po trzech razach już tylko z własnej woli.
    pub(super) fn wroc_na_tor(&mut self, ids: &[u32]) {
        self.przerwane = (self.wersja, if self.przerwane.0 == self.wersja { self.przerwane.1 + 1 } else { 1 });
        if self.przerwane.1 > 3 {
            return self.po_torze(ids);
        }
        if let Some(id) = ids.iter().find(|i| self.rysunki.iter().any(|r| r.id == **i && !r.znika)) && !self.kolejka.contains(id) {
            self.kolejka.push(*id);
        }
    }
    #[cfg(test)]
    pub(super) fn kolejka_pusta(&self) -> bool {
        self.kolejka.is_empty()
    }
    #[cfg(test)]
    pub(super) fn kolejka_czysc(&mut self) {
        self.kolejka.clear();
    }
    /// Zna już ten tor; wróci na niego sam za 3, 10, a potem co 30 minut.
    pub(super) fn po_torze(&mut self, ids: &[u32]) {
        self.rysunki.iter_mut().filter(|r| ids.contains(&r.id)).for_each(|r| r.ogladany = true);
        self.tor_za = [180.0, 600.0, 1800.0][self.torow.min(2)] * los(0.8, 1.2);
        (self.torow, self.przerwane.1) = (self.torow + 1, 0);
    }
    pub fn rozpoznaj(&mut self, kreski: &[Kreska], dpi: f32) -> Vec<(Vec<Kreska>, Option<usize>)> {
        rysunek::podziel(self.wzorce(), kreski, dpi)
    }
    fn wzorce(&mut self) -> &Wzorce {
        let swoje = &self.swoje;
        self.wzorce.get_or_insert_with(|| {
            let mut w = Wzorce::wczytaj(&rysunek::WBUDOWANE);
            w.doczytaj(swoje);
            w
        })
    }
    /// „To jest…”: od teraz pozna taki rysunek sam. Zwraca wiersz do zapamiętania na dysku.
    pub fn naucz(&mut self, id: u32, co: usize) -> Option<String> {
        let r = self.rysunki.iter_mut().find(|r| r.id == id)?;
        (r.co, r.ogladany, r.napis, r.nazwany) = (Some(co), false, None, true);
        // Nazwany domkiem przestaje być więzieniem.
        self.wersja += 1;
        if let Some(w) = &mut self.wzorce {
            w.dodaj(co, &r.kreski);
        }
        let l = rysunek::zapisz_wiersz(co, &r.kreski);
        self.swoje.push_str(&l);
        self.swoje.push('\n');
        self.kolejka.push(id);
        Some(l)
    }
    /// Rysunek, którego nauczono drugiego zwierzaka.
    pub fn dopisz_swoj(&mut self, wiersz: &str) {
        self.swoje.push_str(wiersz);
        self.swoje.push('\n');
        self.wzorce = None;
    }
    pub fn rozbij(&mut self, id: u32, p: P) {
        if let Some(r) = self.rysunki.iter_mut().find(|r| r.id == id && r.stoi()) {
            r.rozpad = Some(((p.0 - r.x, p.1 - r.y), 0.0));
            self.wersja += 1;
        }
    }
    pub fn wymaz(&mut self, a: P, b: P, r: f32) -> bool {
        self.rysunki.iter_mut().filter(|q| q.stoi()).fold(false, |z, q| q.wymaz(a, b, r) | z)
    }
    fn ruszone(&mut self, nowe: &[Kreska], luz: f32) -> Vec<Rysunek> {
        let (a, b) = rysunek::ramka(nowe);
        let blisko = |r: &Rysunek, p: P| (p.0 - r.x).abs() < r.pol.0 + luz && (p.1 - r.y).abs() < r.pol.1 + luz;
        let v: Vec<Rysunek> = self.rysunki.extract_if(.., |r| {
            let w_srodku = |a: P, b: P| (r.x - r.pol.0 <= a.0 && r.x + r.pol.0 >= b.0 && r.y - r.pol.1 <= a.1 && r.y + r.pol.1 >= b.1) || (r.x - r.pol.0 >= a.0 && r.x + r.pol.0 <= b.0 && r.y - r.pol.1 >= a.1 && r.y + r.pol.1 <= b.1);
            r.stoi() && r.gryzy.is_empty() && r.obrot == 0.0 && (w_srodku(a, b) || nowe.iter().any(|k| k.p.iter().any(|p| blisko(r, *p) && r.odleglosc(*p) < luz)))
        }).collect();
        self.wersja += !v.is_empty() as u32;
        v
    }
    pub fn zmaz(&mut self, id: Option<u32>) {
        self.wersja += 1;
        self.rysunki.iter_mut().filter(|r| id.is_none_or(|i| r.id == i)).for_each(|r| r.znika = true);
    }
    pub(super) fn auto_nad_glowa(&self) -> Option<u32> {
        self.gra.as_ref().filter(|g| g.robi == Some(Robi::Jedzie) && g.etap < 2).map(|g| g.id)
    }
}

/// Jedna zabawa z rysunkiem.
struct Gra {
    id: u32,
    robi: Option<Robi>,
    etap: usize,
    /// Sekundy od początku etapu.
    t: f32,
    /// Skąd zaczął etap.
    od: P,
    /// Po czym skacze: ziemia, a potem stopnie albo wierzch. Przy jedzeniu kolejne gryzy względem środka rysunku.
    droga: Vec<P>,
    /// Gdzie rysunek stał, zanim się pod nim ugiął.
    y0: f32,
    v: f32,
    skala: f32,
    promien: f32,
}

/// Tyle sekund przykuca, zanim się odbije.
pub(super) const ZAMACH: f32 = 0.16;

impl Silnik {
    /// Auto i kraty klatki mają być narysowane nad zwierzakiem, bo ten siedzi w środku. W domku wygląda przez drzwi, więc kreski są za nim.
    pub fn nad_glowa(&self) -> Option<u32> {
        self.krata().or_else(|| self.malowanie.auto_nad_glowa())
    }
    // ---------- Nowe rysunki ----------
    pub fn zacznij_rysowac(&mut self) {
        self.zostaw_kursor();
        if matches!(self.stan, Stan::Stoi | Stan::Siedzi | Stan::Idzie { po: Po::Nic, .. } | Stan::Trik(_) | Stan::Spi | Stan::Smutny) && self.uwaga(1.0) {
            self.zacznij(Stan::Siedzi, 1.0);
            self.powiedz_o_rysunku("rysuje");
        }
    }
    /// Gumka skończyła: resztki znikają, a to, co zostało, może być teraz czymś innym. true, gdy jakiś rysunek zniknął cały.
    pub fn po_gumce(&mut self, dpi: f32) -> bool {
        let m = &mut self.malowanie;
        let bylo = m.rysunki.len();
        m.rysunki.retain(|r| !r.kreski.is_empty());
        m.wersja += 1;
        let zniknal = m.rysunki.len() < bylo;
        let starte: Vec<u32> = m.rysunki.iter().filter(|r| r.stoi() && r.zmiana != r.zmiana_sprawdzona).map(|r| r.id).collect();
        // Bawi się tym, co właśnie zmienia kształt: najpierw schodzi.
        if self.malowanie.gra.as_ref().is_some_and(|g| starte.contains(&g.id)) {
            self.zacznij(Stan::Siedzi, 1.0);
        }
        for id in starte {
            let Some(nr) = self.malowanie.rysunki.iter().position(|r| r.id == id) else { continue };
            let mut r = self.malowanie.rysunki.remove(nr);
            r.przelicz();
            r.zmiana_sprawdzona = r.zmiana;
            // Z nadgryzionego gumką słowa nie robi się rysunek.
            r.co = if r.napis.take().is_some() { None } else { rysunek::co_to(self.malowanie.wzorce(), &r.kreski, dpi).0 };
            r.nazwany = false;
            self.malowanie.rysunki.insert(nr, r);
        }
        zniknal
    }
    /// Zabiera rysunki, do których ktoś właśnie coś dorysował: rozpoznawane są od nowa jako całość.
    pub fn zabierz_ruszone(&mut self, nowe: &[Kreska], luz: f32) -> Vec<Rysunek> {
        let v = self.malowanie.ruszone(nowe, luz);
        if self.malowanie.gra.as_ref().is_some_and(|g| self.rysunek(g.id).is_none()) {
            self.zacznij(Stan::Siedzi, 1.0);
        }
        v
    }
    pub fn dodaj_napis(&mut self, kreski: Vec<Kreska>, slowo: String) {
        self.dodaj(vec![Rysunek { napis: Some(slowo), ..Rysunek::nowy(0, kreski, None) }]);
    }
    /// Rysunek z dorysowanym serduszkiem albo drzwiami jest dalej tym, czym był: `stare` to rysunki, które weszły w jego skład.
    pub fn dodaj_dorysowany(&mut self, kreski: Vec<Kreska>, co: Option<usize>, stare: &[Rysunek]) {
        let mut r = Rysunek::nowy(0, kreski, co);
        let ten_sam = |s: &&Rysunek| s.pol.0 > 0.6 * r.pol.0 && s.pol.1 > 0.6 * r.pol.1 && (s.x - r.x).abs() < r.pol.0 && (s.y - r.y).abs() < r.pol.1;
        if let Some(s) = stare.iter().find(ten_sam) {
            // Domek z pudełka może powstać, więzienie z klatki też, ale nie tort, bo ktoś mu ozdobił mieszkanie.
            let zostaje = s.nazwany || s.swoj && !r.robi().is_some_and(|x| x == Robi::Wchodzi) && co.is_none_or(|c| RZECZY[c].0 != "klatka");
            (r.co, r.nazwany, r.swoj) = (if zostaje { s.co } else { co }, s.nazwany, s.swoj && s.u_siebie());
            // Dziura po gumce też zostaje.
            (r.zmiana, r.zmiana_sprawdzona) = (s.zmiana, s.zmiana_sprawdzona);
        }
        self.dodaj(vec![r]);
    }
    pub fn dodaj_rysunki(&mut self, nowe: Vec<(Vec<Kreska>, Option<usize>)>) {
        self.dodaj(nowe.into_iter().map(|(kreski, co)| Rysunek::nowy(0, kreski, co)).collect());
    }
    fn dodaj(&mut self, nowe: Vec<Rysunek>) {
        let m = &mut self.malowanie;
        m.kartka = false;
        m.wersja += 1;
        m.torow = 0;
        for r in nowe {
            m.nr += 1;
            m.rysunki.push(Rysunek { id: m.nr, ..r });
            m.kolejka.push(m.nr);
        }
        let nadmiar = m.rysunki.len().saturating_sub(NAJWIECEJ);
        m.rysunki[..nadmiar].iter_mut().for_each(|r| r.znika = true);
        self.obejrzyj();
    }
    /// Rysunki, którymi zajmie się drugi zwierzak.
    pub fn oddaj_rysunki(&mut self, ids: &[u32]) -> Vec<Rysunek> {
        let m = &mut self.malowanie;
        let v: Vec<_> = m.rysunki.extract_if(.., |r| ids.contains(&r.id)).collect();
        if !v.is_empty() {
            m.wersja += 1;
            m.kolejka.retain(|k| !ids.contains(k));
            if m.gra.as_ref().is_some_and(|g| ids.contains(&g.id)) || matches!(self.stan, Stan::Idzie { po: Po::Rysunek(id), .. } if ids.contains(&id)) {
                self.zacznij(Stan::Siedzi, 1.0);
            }
        }
        v
    }
    pub fn przyjmij_rysunki(&mut self, v: Vec<Rysunek>) {
        self.dodaj(v);
    }
    /// Kliknięty rysunek: chodź tu i pobaw się nim.
    pub fn klik_rysunku(&mut self, id: u32) {
        if self.w_pulapce() {
            return self.powiedz_o_rysunku("prosi");
        }
        self.malowanie.kolejka.insert(0, id);
        self.obejrzyj();
    }
    /// Rusza do następnego rysunku od razu, o ile nikt go nie trzyma i się nie obraził.
    pub fn obejrzyj(&mut self) {
        if !self.trzymany() && !self.malowanie.kolejka.is_empty() && self.uwaga(1.0) {
            // Do tego, do którego właśnie szedł, wróci później.
            if let Stan::Idzie { po: Po::Rysunek(id), .. } = self.stan
                && !self.malowanie.kolejka.contains(&id)
            {
                self.malowanie.kolejka.push(id);
            }
            self.wyjdz_z_domku();
            self.nastepny_rysunek();
        }
    }
    /// Ktoś przeciąga rysunek; jeśli zwierzak się nim bawił, to przestaje.
    pub fn przesun_rysunek(&mut self, id: u32, p: P) {
        if self.malowanie.gra.as_ref().is_some_and(|g| g.id == id) {
            self.zacznij(Stan::Siedzi, 2.0);
        }
        if self.tor.as_ref().is_some_and(|t| t.ma(id)) {
            self.zacznij(Stan::Laduje, 0.8);
        }
        let Some(r) = self.malowanie.rysunki.iter().find(|r| r.id == id) else { return };
        let (ramka, mut d) = (((r.x - r.pol.0, r.y - r.pol.1), (r.x + r.pol.0, r.y + r.pol.1)), (p.0 - r.x, p.1 - r.y));
        // Rysunku ze zwierzakiem w środku nie da się wywieźć poza ekran.
        if self.jedzie_z(ramka) {
            let q = self.w_ekranie((self.x + d.0, self.y + d.1));
            d = (q.0 - self.x, q.1 - self.y);
        }
        self.wez_ze_soba(ramka, d);
        if let Some(r) = self.malowanie.rysunki.iter_mut().find(|r| r.id == id) {
            (r.x, r.y) = (r.x + d.0, r.y + d.1);
        }
    }
    pub fn rysunek_zmazany(&mut self) {
        self.powiedz_o_rysunku("zmazane");
    }
    pub(super) fn powiedz_o_rysunku(&mut self, sekcja: &str) {
        let lista = teksty::sekcja(self.g.rysunki, sekcja);
        if let Some(t) = teksty::losuj(&mut self.worki, &format!("{}/rysunki/{sekcja}", self.g.id), &lista) {
            self.powiedz_zaraz(t.into());
        }
    }
    /// Komentarz ma sens tylko teraz, więc zastępuje zwykłe gadanie, ale nie przypomnienie.
    pub(super) fn powiedz_zaraz(&mut self, t: String) {
        self.dymek.take_if(|d| !d.wazny && !d.czeka());
        self.mow(t);
    }

    fn rysunek(&self, id: u32) -> Option<&Rysunek> {
        self.malowanie.rysunki.iter().find(|r| r.id == id && r.stoi())
    }
    pub(super) fn nastepny_rysunek(&mut self) -> bool {
        while !self.malowanie.kolejka.is_empty() {
            let id = self.malowanie.kolejka.remove(0);
            if self.rysunek(id).is_some() && self.rusz_na_tor(id) {
                let t = self.tor.take();
                self.malowanie.kolejka.retain(|k| t.as_ref().is_none_or(|t| !t.ma(*k)));
                self.tor = t;
                return true;
            }
            if let Some(cel) = self.rysunek(id).map(|r| self.przed_rysunkiem(r)) {
                self.zacznij(Stan::Idzie { cel, bieg: odl(cel, (self.x, self.y)) > 260.0 * self.s, po: Po::Rysunek(id) }, 25.0);
                return true;
            }
        }
        false
    }
    /// Czasem sam wraca do domku albo na półkę, którą ktoś mu narysował.
    pub(super) fn wroc_do_rysunku(&mut self) -> bool {
        if self.ust.cisza || self.ust.ukryty || self.zly() || fastrand::f32() > 0.35 {
            return false;
        }
        let wraca = |r: &&Rysunek| r.ogladany && r.stoi() && matches!(r.robi(), Some(Robi::Wchodzi | Robi::Wskakuje | Robi::Wspina | Robi::Spi | Robi::Chowa | Robi::Jedzie));
        // Na tor przeszkód też ma ochotę wracać, czasem zamiast do domku; półka z toru to nie osobna zabawka.
        let tor = self.znany_tor();
        let ids: Vec<u32> = if self.malowanie.za > 0.0 { vec![] } else { self.malowanie.rysunki.iter().filter(wraca).map(|r| r.id).filter(|id| !tor.contains(id)).collect() };
        let tor = tor.first().copied().filter(|_| self.malowanie.tor_za <= 0.0 && (ids.is_empty() || fastrand::bool()));
        let Some(id) = tor.or_else(|| fastrand::choice(ids)) else { return false };
        self.malowanie.kolejka.push(id);
        self.nastepny_rysunek()
    }

    /// Miejsce obok rysunku od strony, z której zwierzak przychodzi, chyba że tam kończy się ekran. Druga wartość: w którą stronę patrzy.
    fn obok(&self, r: &Rysunek, odstep: f32, y: f32) -> (P, f32) {
        let n = if self.x < r.x { -1.0 } else { 1.0 };
        let gdzie = |n: f32| (r.x + n * (r.pol.0 + odstep), y);
        let miesci = (self.w_ekranie(gdzie(n)).0 - gdzie(n).0).abs() < 2.0;
        let n = if miesci { n } else { -n };
        (gdzie(n), -n)
    }
    fn przed_rysunkiem(&self, r: &Rysunek) -> P {
        let (s, dol) = (self.s, r.y + r.pol.1);
        match r.robi() {
            Some(Robi::Wchodzi | Robi::Jedzie) => (r.x, dol + 14.0 * s),
            Some(Robi::Wskakuje | Robi::Spi | Robi::Wspina) => {
                let szczyt = self.stopnie(r).last().map_or(dol, |p| p.1);
                let (mut p, _) = self.obok(r, 48.0 * s, dol.max(szczyt + 70.0 * s));
                // Na schody wchodzi od najniższego stopnia.
                if let (Some(Robi::Wspina), [a, .., b]) = (r.robi(), &self.stopnie(r)[..]) {
                    p.0 = r.x - (b.0 - a.0).signum() * (r.pol.0 + 48.0 * s);
                }
                p
            }
            Some(Robi::Zjada) => {
                // Pyszczek na wysokości środka rysunku, tuż przy jego brzegu.
                let m = miejsce_pyska(self.postac(), &Poza { typ: self.poza.typ, ..Default::default() });
                self.obok(r, (m.0 + 22.0 - OS) * s, r.y + (ZIEMIA - m.1 - 8.0) * s).0
            }
            Some(Robi::Chowa) => (r.x + 0.3 * r.pol.0, dol),
            // Słowa nie wolno zasłonić ani kawałkiem ogona.
            _ => self.obok(r, if r.napis.is_some() { 92.0 } else { 64.0 } * s, dol).0,
        }
    }
    /// Miejsca, na których staje, na ekranie: jedno na półce i chmurce, po kolei coraz wyższe na schodach.
    fn stopnie(&self, r: &Rysunek) -> Vec<P> {
        let (p, h) = (r.pol.0, r.pol.1 * 2.0);
        let na = |x: f32, pol: f32| r.wierzch(x - pol, x + pol).map(|y| (r.x + x, r.y + y));
        match r.robi() {
            Some(Robi::Wspina) => {
                let mut v: Vec<P> = [-0.8, -0.4, 0.0, 0.4, 0.8].iter().filter_map(|k| na(k * p, 0.12 * p)).collect();
                if v.first().zip(v.last()).is_some_and(|(a, b)| a.1 < b.1) {
                    v.reverse();
                }
                v
            }
            // Chmurka i łóżko są miękkie: trochę się w nie zapada.
            Some(Robi::Wskakuje) if r.co.is_some_and(|c| RZECZY[c].0 == "chmura") => na(0.0, 0.35 * p).map(|q| (q.0, q.1 + 0.14 * h)).into_iter().collect(),
            Some(Robi::Wskakuje) if r.co.is_some_and(|c| RZECZY[c].0 == "krzeslo") => {
                // Oparcie jest z tej strony, z której rysunek sięga wyżej.
                let bok = |n: f32| r.wierzch((n * 0.65 - 0.35) * p, (n * 0.65 + 0.35) * p).unwrap_or(f32::MAX);
                let n = if bok(-1.0) > bok(1.0) + 4.0 { -1.0 } else if bok(1.0) > bok(-1.0) + 4.0 { 1.0 } else { 0.0 };
                na(n * 0.35 * p, 0.3 * p).into_iter().collect()
            }
            _ => na(0.0, 0.4 * p).into_iter().collect(),
        }
    }

    pub(super) fn przy_rysunku(&mut self, id: u32) {
        // Do rysunku wysuniętego poza ekran nie wchodzi, bo sam by zniknął.
        let Some(r) = self.rysunek(id).filter(|r| self.ekrany.iter().any(|e| e.zawiera((r.x, r.y)))) else { return self.zacznij(Stan::Stoi, 1.0) };
        let (robi, co, y0, pierwszy, napis) = (r.robi(), r.co, r.y, !r.ogladany, r.napis.clone());
        let (bok, stroma) = (r.x - self.x, r.pol.1 > r.pol.0);
        let mut g = Gra { id, robi, etap: 0, t: 0.0, od: (self.x, self.y), droga: vec![], y0, v: 0.0, skala: 1.0, promien: 0.0 };
        match robi {
            Some(Robi::Wskakuje | Robi::Wspina | Robi::Spi) => {
                let v = self.stopnie(r);
                let e = self.ekran_przy((r.x, r.y));
                // Tuż pod górną krawędzią ekranu nie zmieści się na wierzchu, więc siada pod spodem.
                if v.last().is_none_or(|p| p.1 < e.y0 + 140.0 * self.s) {
                    g.robi = Some(Robi::Chowa);
                } else {
                    g.droga = std::iter::once(g.od).chain(v).collect();
                }
            }
            Some(Robi::Zjada) => {
                // Gryzy idą kolumnami od strony zwierzaka, a w każdej od góry do dołu i z powrotem.
                let (w, h) = r.pol;
                let (kol, rz) = if w > h { (4, (4.0 * h / w).ceil().max(1.0) as i32) } else { ((4.0 * w / h).ceil().max(1.0) as i32, 4) };
                let n = if self.x < r.x { 1.0 } else { -1.0 };
                for i in 0..kol {
                    for j in 0..rz {
                        let j = if i % 2 == 0 { j } else { rz - 1 - j };
                        g.droga.push((n * w * ((2 * i + 1) as f32 / kol as f32 - 1.0), h * ((2 * j + 1) as f32 / rz as f32 - 1.0)));
                    }
                }
                g.promien = (w / kol as f32).hypot(h / rz as f32) * 1.12;
            }
            _ => {}
        }
        match robi {
            Some(Robi::Kocha) => self.serca(),
            Some(Robi::Kreci) => self.ikonka(Ikonka::Spirala),
            Some(Robi::Boi) => self.ikonka(Ikonka::Wykrzyknik),
            None => self.ikonka(Ikonka::Pytajnik),
            _ => {}
        }
        let t = match co {
            None => napis.clone().and_then(|n| {
                let t = teksty::losuj(&mut self.worki, &format!("{}/rysunki/napis", self.g.id), &teksty::sekcja(self.g.rysunki, "napis"))?;
                Some(t.replace("{co}", &n))
            }),
            // Stroma kreska to nie półka, tylko płot.
            Some(c) if RZECZY[c].0 == "podest" && stroma => None,
            Some(c) if pierwszy => teksty::sekcja(self.g.rysunki, "rysunek").into_iter().filter_map(|l| l.split_once(':')).find(|l| l.0 == RZECZY[c].0).map(|l| l.1.trim().to_string()),
            Some(c) => Some(self.ogolne("rysunek_znowu", "").replace("{co}", &crate::jezyk::z_przedimkiem(RZECZY[c].1))),
        };
        self.malowanie.rysunki.iter_mut().filter(|r| r.id == id).for_each(|r| (r.ogladany, r.zywy, r.swoj) = (true, 4.0, true));
        self.malowanie.za = los(70.0, 200.0);
        if bok.abs() > 12.0 * self.s {
            self.kier = bok.signum();
        }
        self.zacznij(Stan::Rysunek, 90.0);
        self.v = (0.0, 0.0);
        self.malowanie.gra = Some(g);
        match t {
            _ if napis.is_some_and(|n| POWITANIA.contains(&n.to_lowercase().trim_matches(|c: char| !c.is_alphanumeric()))) => self.powiedz("powitanie"),
            Some(t) => self.powiedz_zaraz(t),
            None => self.powiedz_o_rysunku(if co.is_some() { "sciana" } else { "nie_wiem" }),
        }
        if pierwszy {
            self.zaprzyjaznij(2);
        }
    }
    fn ikonka(&mut self, i: Ikonka) {
        let (g, bok) = (srodek_glowy(self.postac(), &self.poza), self.kier);
        self.czastki.retain(|k| !k.znak.nastroj());
        self.czastki.push(Czastka { znak: Znak::Ikonka(i), x: (g.0 + 70.0 * bok).clamp(-50.0, 290.0), y: (g.1 - 42.0).max(-40.0), vx: 2.5 * bok, vy: -5.0, zycie: 1.0 });
    }
    /// Zwierzak zajął się czymś innym: rysunek prostuje się i wraca na swoją wysokość.
    pub(super) fn przerwij_rysunek(&mut self) {
        // Auto i piłka mogły odjechać: drugi zwierzak musi wiedzieć dokąd.
        self.malowanie.wersja += self.malowanie.gra.is_some() as u32;
        if let Some(g) = self.malowanie.gra.take()
            && let Some(r) = self.malowanie.rysunki.iter_mut().find(|r| r.id == g.id)
        {
            if matches!(g.robi, Some(Robi::Jedzie | Robi::Wskakuje | Robi::Wspina | Robi::Spi)) {
                (r.y, r.obrot) = (g.y0, 0.0);
            }
            r.utrwal_obrot();
        }
    }

    // ---------- Krok czasu ----------
    pub(super) fn krok_rysunkow(&mut self, dt: f32) {
        let (x, y) = (self.x, self.y - 50.0 * self.s);
        let m = &mut self.malowanie;
        m.za -= dt;
        m.tor_za -= dt;
        let gra = m.gra.as_ref().map(|g| g.id);
        for r in &mut m.rysunki {
            // Wyszedł, więc następnym razem w środku nie musi już być z własnej woli.
            r.swoj &= gra == Some(r.id) || (x - r.x).abs() < r.pol.0 && (y - r.y).abs() < r.pol.1;
            r.wiek += dt;
            r.zywy = (r.zywy - dt).max(0.0);
            if r.znika {
                r.krycie -= dt / 0.3;
            }
            if let Some((_, t)) = &mut r.rozpad {
                *t += dt;
                r.krycie = ((rysunek::ROZPAD - *t) / (0.45 * rysunek::ROZPAD)).min(1.0);
            }
        }
        let bylo = m.rysunki.len();
        m.rysunki.retain(|r| r.krycie > 0.0);
        m.wersja += (m.rysunki.len() < bylo) as u32;
        // Płynnie maleje i rośnie, także gdy ktoś go nagle wyciągnie z domku.
        let (cel, stara) = (m.gra.as_ref().map_or(1.0, |g| g.skala), m.skala);
        dojdz(&mut m.skala, cel, 7.0, dt);
        if (m.skala - cel).abs() < 0.004 {
            m.skala = cel;
        }
        self.s *= m.skala / stara;
    }

    /// Zamach, skok łukiem i przeciągnięcie w locie; true, gdy wylądował.
    pub(super) fn skok(&mut self, od: P, na: P, t: f32, dl: f32) -> bool {
        self.skok_lukiem(od, na, t, dl, 34.0 * self.s + 0.3 * (na.1 - od.1).abs())
    }
    pub(super) fn skok_lukiem(&mut self, od: P, na: P, t: f32, dl: f32, luk: f32) -> bool {
        let k = ((t - ZAMACH) / dl).clamp(0.0, 1.0);
        (self.x, self.y) = (lerp(od.0, na.0, k), lerp(od.1, na.1, k) - luk * 4.0 * k * (1.0 - k));
        if (na.0 - od.0).abs() > 6.0 {
            self.kier = (na.0 - od.0).signum();
        }
        let sy = 1.0 - 0.16 * gorka(t, 0.0, ZAMACH * 1.3) + 0.1 * (k * PI).sin();
        self.uklad = Uklad { sy, sx: 1.0 / sy, obrot: -9.0 * self.kier * (k * TAU).sin(), ..Default::default() };
        k >= 1.0
    }

    pub(super) fn krok_rysunku(&mut self, dt: f32, c: &mut Cele) -> P {
        let nr = self.malowanie.gra.as_ref().and_then(|g| self.malowanie.rysunki.iter().position(|r| r.id == g.id && r.stoi()));
        let (Some(nr), Some(mut g)) = (nr, self.malowanie.gra.take()) else {
            // Ktoś rozbił albo zmazał mu to spod łapek: spada.
            self.zacznij(Stan::Laduje, 0.8);
            self.v = (0.0, 0.0);
            return (0.0, 0.0);
        };
        let mut r = self.malowanie.rysunki.remove(nr);
        g.t += dt;
        let v = self.zabawa_z_rysunkiem(&mut g, &mut r, dt, c);
        self.malowanie.rysunki.insert(nr, r);
        let Some(v) = v else {
            // Stan mógł się już zmienić (uciekł, zasnął); sam koniec zabawy to chwila radości.
            self.malowanie.gra = Some(g);
            if self.stan == Stan::Rysunek {
                self.zacznij(Stan::Siedzi, 1.4);
                self.poza.radosc = 1.0;
            } else {
                self.przerwij_rysunek();
            }
            return (0.0, 0.0);
        };
        self.malowanie.gra = Some(g);
        v
    }

    /// Prędkość, do której dąży; `None` kończy zabawę.
    fn zabawa_z_rysunkiem(&mut self, g: &mut Gra, r: &mut Rysunek, dt: f32, c: &mut Cele) -> Option<P> {
        const STOI: Option<P> = Some((0.0, 0.0));
        let (t, dol) = (g.t, r.y + r.pol.1);
        // `s` bez pomniejszenia w domku, więc tempo nie zależy od wielkości rysunku.
        let s = self.s / self.malowanie.skala;
        let dalej = |g: &mut Gra, od: P| (g.etap, g.t, g.od) = (g.etap + 1, 0.0, od);
        let na_rysunek = {
            let d = (r.x - self.x, r.y - (self.y - 100.0 * self.s));
            let l = d.0.hypot(d.1).max(1.0);
            (d.0 / l * self.kier, d.1 / l)
        };
        // Lekkie ugięcie pod ciężarem po lądowaniu.
        let ugiecie = |t: f32| (-6.0 * t).exp() * (15.0 * t).cos();
        match g.robi {
            Some(robi @ (Robi::Wchodzi | Robi::Jedzie)) => match g.etap {
                0 => {
                    let miesci = (r.pol.0 * 1.3 / (150.0 * s)).min(r.pol.1 * 1.25 / (185.0 * s));
                    g.skala = miesci.clamp(0.3, 1.0);
                    let k = plynnie(t, 0.0, 0.8);
                    let p = lerp_p(g.od, (r.x, dol - 3.0), k);
                    self.przebieraj(odl(p, (self.x, self.y)));
                    (self.x, self.y) = p;
                    c.ruch = 0.9 * (1.0 - k);
                    if t > 0.85 {
                        dalej(g, p);
                    }
                    STOI
                }
                1 if robi == Robi::Jedzie => {
                    let e = self.ekran_przy((r.x, r.y));
                    if g.v == 0.0 {
                        self.kier = if e.x1 - r.x > r.x - e.x0 { 1.0 } else { -1.0 };
                    }
                    let miejsce = if self.kier > 0.0 { e.x1 - r.x - r.pol.0 } else { r.x - r.pol.0 - e.x0 };
                    // Rusza powoli, a przed krawędzią ekranu hamuje.
                    let cel = if t < 0.6 { 0.1 } else if t > 5.5 { 0.0 } else { (260.0 * s).min(miejsce.max(0.0) * 1.6) };
                    dojdz(&mut g.v, cel, 2.2, dt);
                    let dx = g.v * dt * self.kier;
                    let drga = (g.v / (260.0 * s)).max(0.25);
                    (r.x, self.x) = (r.x + dx, self.x + dx);
                    r.y = g.y0 - 2.6 * s * drga * (t * 21.0).sin().abs();
                    r.obrot = 1.6 * drga * (t * 10.0).sin();
                    self.y = r.y + r.pol.1 - 3.0;
                    (c.siad, c.radosc, c.patrz) = (1.0, 0.8, (0.7, 0.0));
                    if fastrand::f32() < dt * 5.0 {
                        self.znak(Znak::Para, if self.kier > 0.0 { 20.0 } else { 220.0 }, 205.0);
                    }
                    if t > 6.4 || t > 1.5 && miejsce < 6.0 {
                        (r.y, r.obrot) = (g.y0, 0.0);
                        dalej(g, (self.x, self.y));
                    }
                    STOI
                }
                1 => {
                    (self.x, self.y) = (r.x, dol - 3.0);
                    // Najpierw się rozgląda po nowym domku, śpioch zaraz potem zasypia.
                    let spi = self.charakter().spioch > 1.05 && t > 6.0 && self.dymek.is_none();
                    (c.siad, c.sen, c.radosc) = (!spi as u8 as f32, spi as u8 as f32, (t < 3.5) as u8 as f32);
                    if t > 3.5 && !spi {
                        c.patrz = ((t * 0.9).sin(), -0.3);
                    }
                    if spi && fastrand::f32() < dt * 0.7 {
                        self.znak(Znak::Zet, OS + 68.0 * self.kier, 118.0);
                    }
                    if t > 18.0 && !self.malowanie.kartka {
                        dalej(g, (self.x, self.y));
                    }
                    STOI
                }
                _ => {
                    g.skala = 1.0;
                    let k = plynnie(t, 0.0, 0.7);
                    let p = lerp_p(g.od, self.w_ekranie((r.x, dol + 16.0 * s)), k);
                    self.przebieraj(odl(p, (self.x, self.y)));
                    (self.x, self.y) = p;
                    c.ruch = 0.9 * (1.0 - k);
                    (t < 0.75).then_some((0.0, 0.0))
                }
            },
            Some(robi @ (Robi::Wskakuje | Robi::Wspina | Robi::Spi)) => {
                let n = g.droga.len() - 1;
                c.radosc = 0.6;
                if g.etap < n {
                    let (a, b) = (g.droga[g.etap], g.droga[g.etap + 1]);
                    if self.skok(a, b, t, if robi == Robi::Wspina { 0.3 } else { 0.46 }) {
                        dalej(g, b);
                    }
                } else if g.etap == n {
                    let u = ugiecie(t);
                    // Rysunek ugina się razem z nim.
                    r.y = g.y0 + 6.0 * s * u;
                    (self.x, self.y) = (g.droga[n].0, g.droga[n].1 + 6.0 * s * u);
                    self.uklad = Uklad { sy: 1.0 - 0.13 * u, sx: 1.0 + 0.1 * u, ..Default::default() };
                    let spi = robi == Robi::Spi && t > 1.2;
                    (c.siad, c.sen, c.radosc) = (!spi as u8 as f32, spi as u8 as f32, (t < 3.0) as u8 as f32);
                    if spi && fastrand::f32() < dt * 0.7 {
                        self.znak(Znak::Zet, OS + 68.0 * self.kier, 118.0);
                    }
                    if t > if robi == Robi::Spi { 22.0 } else { 13.0 } && !self.malowanie.kartka {
                        r.y = g.y0;
                        dalej(g, g.droga[n]);
                    }
                } else {
                    // Zeskakuje z tej strony, w którą patrzy, na wysokość, z której przyszedł.
                    let na = self.w_ekranie((r.x + self.kier * (r.pol.0 + 50.0 * s), g.droga[0].1));
                    if g.v == 0.0 {
                        g.v = na.0;
                    }
                    if self.skok(g.od, (g.v, na.1), t, 0.5) {
                        return None;
                    }
                }
                STOI
            }
            Some(Robi::Zjada) => {
                const KES: f32 = 0.42;
                c.pysk = (t * 15.0).sin() * 0.5 + 0.45;
                c.patrz = (0.6, na_rysunek.1.clamp(-0.6, 1.0));
                self.uklad.obrot = (7.0 + 3.0 * (t * 15.0).sin()) * (t * 4.0).min(1.0) * self.kier;
                let ile = ((t / KES) as usize).min(g.droga.len());
                while r.gryzy.len() < ile {
                    let p = g.droga[r.gryzy.len()];
                    r.gryzy.push((p, g.promien));
                    self.sluch.przy_okazji("chrupanie");
                    let m = miejsce_pyska(self.postac(), &self.poza);
                    for k in (0..3).filter_map(|_| fastrand::choice(&r.kreski)) {
                        self.znak(Znak::Okruch(k.kolor), OS + (m.0 + 20.0 - OS) * self.kier, m.1 + 16.0);
                    }
                }
                let Some(kes) = g.droga.get(ile) else {
                    // Nie zostaje po nim nawet kropka.
                    (r.znika, r.krycie) = (true, 0.0);
                    self.foch = 0.0;
                    if self.zly() {
                        self.udobruchaj(1.0);
                    }
                    self.serca();
                    return None;
                };
                let m = miejsce_pyska(self.postac(), &self.poza);
                let x = self.w_ekranie((r.x + kes.0 - self.kier * ((m.0 + 8.0 - OS) * s + g.promien * 0.6), self.y)).0;
                // Tylko do przodu: cofając się, odwracałby się od jedzenia.
                Some((((x - self.x) * self.kier).max(0.0) * self.kier * 5.0, 0.0))
            }
            Some(Robi::Toczy) => {
                let e = self.ekran_przy((r.x, r.y));
                let pr = r.pol.0.max(8.0);
                if g.etap % 2 == 0 {
                    // Od krawędzi ekranu kopie w drugą stronę, więc najpierw piłkę obchodzi.
                    if g.v == 0.0 {
                        let strona = if self.x < r.x { 1.0 } else { -1.0 };
                        let miejsce = if strona > 0.0 { e.x1 - r.x } else { r.x - e.x0 } - pr;
                        g.v = if miejsce < 180.0 * s { -strona } else { strona };
                    }
                    let cel = (r.x - g.v * (pr + 46.0 * s), g.od.1);
                    if (cel.0 - self.x).abs() > 16.0 * s && t < 4.0 {
                        g.t = t.min(3.9);
                        g.promien = 0.0;
                        c.ruch = 1.0;
                        // Obchodząc, przeskakuje nad piłką.
                        let nad = (self.x - r.x).abs() < pr + 34.0 * s;
                        self.uklad.lot = lerp(self.uklad.lot, if nad { (r.pol.1 * 2.0 / s).min(90.0) } else { 0.0 }, 0.2);
                        return Some(((cel.0 - self.x).signum() * 230.0 * s * self.g.tempo.max(0.6), 0.0));
                    }
                    // `promien` liczy tu czas samego kopnięcia: cofa się, a potem uderza.
                    g.promien += dt;
                    self.kier = g.v;
                    self.v = (0.0, 0.0);
                    let k = g.promien / 0.42;
                    self.uklad = Uklad { dx: self.kier * (18.0 * gorka(k, 0.55, 1.25) - 10.0 * gorka(k, 0.0, 0.6)), obrot: self.kier * 12.0 * gorka(k, 0.5, 1.2), ..Default::default() };
                    if k >= 0.8 {
                        g.v *= 460.0 * s;
                        self.sluch.przy_okazji("gumka");
                        dalej(g, g.od);
                    }
                    return STOI;
                }
                r.x += g.v * dt;
                r.obrot += g.v * dt / pr * 57.3;
                g.v *= (-0.9 * dt).exp();
                if r.x < e.x0 + pr && g.v < 0.0 || r.x > e.x1 - pr && g.v > 0.0 {
                    g.v *= -0.6;
                }
                c.radosc = 0.7;
                if g.v.abs() < 45.0 * s || t > 3.2 {
                    if g.etap >= 5 {
                        return None;
                    }
                    dalej(g, g.od);
                    g.v = 0.0;
                    return STOI;
                }
                let za = r.x - g.v.signum() * (pr + 60.0 * s) - self.x;
                Some(((za * 3.0).clamp(-300.0 * s, 300.0 * s) * self.g.tempo.max(0.6), 0.0))
            }
            Some(Robi::Odlatuje) => {
                if g.etap == 0 {
                    self.uklad = uklad_triku(Trik::Podskoki, (t / 1.2).min(1.0));
                    c.radosc = 0.9;
                    c.patrz = na_rysunek;
                    if t > 0.75 {
                        dalej(g, (r.x, r.y));
                    }
                    return STOI;
                }
                dojdz(&mut g.v, 150.0 * s, 1.1, dt);
                r.y -= g.v * dt;
                r.x = g.od.0 + 16.0 * s * (t * 1.7).sin() * (t / 1.5).min(1.0);
                r.obrot = 5.0 * (t * 1.7).cos() * (t / 1.5).min(1.0);
                c.patrz = na_rysunek;
                (c.siad, c.radosc) = ((t > 1.0) as u8 as f32, (t < 1.5) as u8 as f32);
                if r.y + r.pol.1 + 12.0 < self.ekran_przy((self.x, self.y)).y0 {
                    (r.znika, r.krycie) = (true, 0.0);
                    return None;
                }
                STOI
            }
            Some(Robi::Chowa) => {
                (c.siad, c.radosc) = (1.0, 0.7 * (t < 4.0) as u8 as f32);
                c.patrz = if t > 1.0 && t < 2.6 { (0.2, -1.0) } else { c.patrz };
                self.poza.mrug = if t > 5.0 { 0.4 } else { self.poza.mrug };
                (t < 14.0).then_some((0.0, 0.0))
            }
            Some(Robi::Biegnie) => {
                let d = r.strona_strzalki();
                c.patrz = (0.8, d.1);
                self.uklad.sy = 1.0 - 0.12 * gorka(t, 0.35, 1.1);
                if d.0 != 0.0 {
                    self.kier = d.0;
                }
                if t < 0.9 {
                    return STOI;
                }
                let cel = self.w_ekranie((self.x + d.0 * 900.0 * s, self.y + d.1 * 700.0 * s));
                self.zacznij(Stan::Idzie { cel, bieg: true, po: Po::Nic }, 8.0);
                None
            }
            Some(Robi::Cieszy) => {
                if t < 1.5 {
                    self.uklad = uklad_triku(Trik::Podskoki, t / 1.5);
                }
                (c.siad, c.radosc, c.patrz) = ((t > 1.6) as u8 as f32, 1.0, na_rysunek);
                (t < 4.0).then_some((0.0, 0.0))
            }
            Some(Robi::Podziwia) => {
                (c.siad, c.patrz, c.radosc) = (1.0, na_rysunek, (t > 1.2) as u8 as f32 * 0.8);
                if fastrand::f32() < dt * 1.2 {
                    self.znak(Znak::Gwiazdka, los(60.0, 190.0), 45.0);
                }
                (t < 6.0).then_some((0.0, 0.0))
            }
            Some(Robi::Kocha) => {
                self.uklad.obrot = 5.0 * (t * 3.2).sin();
                c.radosc = 1.0;
                if (t - dt) < 2.0 && t >= 2.0 {
                    self.serca();
                    self.foch = 0.0;
                    if self.zly() {
                        self.udobruchaj(1.0);
                    }
                }
                (t < 4.5).then_some((0.0, 0.0))
            }
            Some(Robi::Tanczy) => {
                self.uklad = uklad_triku(Trik::Taniec, (t / 2.4).fract());
                c.radosc = 1.0;
                if fastrand::f32() < dt * 3.0 {
                    self.znak(Znak::Nuta, los(60.0, 180.0), 60.0);
                }
                (t < 4.8).then_some((0.0, 0.0))
            }
            Some(Robi::Ziewa) => {
                (c.siad, c.patrz) = (1.0, na_rysunek);
                let k = gorka(t, 1.3, 3.0);
                (c.pysk, self.poza.mrug) = (k, k.max(self.poza.mrug));
                if t < 3.4 {
                    return STOI;
                }
                self.zacznij(Stan::Spi, los(12.0, 20.0));
                None
            }
            Some(Robi::Kreci) => {
                let k = (t * 1.5).min(1.0) * ((4.6 - t) * 1.2).clamp(0.0, 1.0);
                self.uklad.obrot = 11.0 * k * (t * 5.0).sin();
                self.uklad.dx = 8.0 * k * (t * 5.0).cos();
                c.patrz = ((t * 6.0).cos(), (t * 6.0).sin());
                (t < 4.6).then_some((0.0, 0.0))
            }
            Some(Robi::Boi) => {
                self.uklad = Uklad { dx: 2.4 * (t * 46.0).sin(), sy: 0.93, sx: 1.04, ..Default::default() };
                (c.smutek, c.patrz) = (0.7, na_rysunek);
                if t < 1.7 {
                    return STOI;
                }
                let cel = self.w_ekranie((self.x + if self.x < r.x { -1.0 } else { 1.0 } * 420.0 * s, self.y));
                self.zacznij(Stan::Idzie { cel, bieg: true, po: Po::Nic }, 5.0);
                None
            }
            None => {
                // Przekrzywia łebek raz w jedną, raz w drugą stronę.
                self.uklad.obrot = 8.0 * (t * 1.9).sin();
                c.patrz = na_rysunek;
                (t < 4.2).then_some((0.0, 0.0))
            }
        }
    }
}

#[cfg(test)]
mod testy {
    use super::super::testy::*;
    use super::*;

    /// Prosty rysunek danej rzeczy: 200×160 px wokół `s`.
    fn narysuj(z: &mut Silnik, co: &str, s: P) -> u32 {
        let k = |p: &[P]| Kreska { p: p.iter().map(|q| (s.0 + q.0, s.1 + q.1)).collect(), kolor: 0xE5484D };
        let ksztalt = match co {
            "podest" => vec![k(&[(-100.0, 0.0), (0.0, 3.0), (100.0, 0.0)])],
            "schody" => vec![k(&[(-100.0, 80.0), (-60.0, 80.0), (-60.0, 40.0), (-20.0, 40.0), (-20.0, 0.0), (20.0, 0.0), (20.0, -40.0), (100.0, -40.0)])],
            "krzeslo" => vec![k(&[(-60.0, -80.0), (-60.0, 80.0)]), k(&[(-60.0, 10.0), (60.0, 10.0), (60.0, 80.0)])],
            "strzalka" => vec![k(&[(-100.0, 0.0), (100.0, 0.0)]), k(&[(60.0, -40.0), (100.0, 0.0), (60.0, 40.0)])],
            _ => vec![k(&[(-100.0, -20.0), (0.0, -80.0), (100.0, -20.0), (100.0, 80.0), (-100.0, 80.0), (-100.0, -20.0)])],
        };
        z.dodaj_rysunki(vec![(ksztalt, RZECZY.iter().position(|r| r.0 == co))]);
        z.malowanie.nr
    }

    #[test]
    fn kazdy_rysunek_ma_zabawe_ktora_sie_konczy() {
        for (co, _, robi) in RZECZY {
            for skad in [300.0, 1500.0] {
                let (mut z, mut sw) = (silnik(), Atrapa::default());
                (z.x, z.y) = (skad, 1000.0);
                let s0 = z.s;
                let id = narysuj(&mut z, co, (900.0, 600.0));
                assert!(matches!(z.stan, Stan::Idzie { po: Po::Rysunek(_), .. }), "{co}: {:?}", z.stan);
                let (mut bawil, mut mowil, mut min_s) = (0.0, None, s0);
                for _ in 0..80 * 60 {
                    przez(&mut z, &mut sw, 1.0 / 60.0, (100.0, 100.0));
                    if z.stan == Stan::Rysunek {
                        bawil += 1.0 / 60.0;
                        mowil = mowil.or(z.dymek.as_ref().map(|d| d.tekst.clone()));
                        min_s = z.s.min(min_s);
                    } else if bawil > 0.0 {
                        break;
                    }
                }
                assert!(bawil > 0.8 && bawil < 40.0, "{co}: {bawil}");
                assert!(mowil.is_some(), "{co} bez słowa");
                assert_eq!(z.rysunek(id).is_none(), matches!(robi, Robi::Zjada | Robi::Odlatuje), "{co}");
                assert_eq!(min_s < s0 * 0.98, matches!(robi, Robi::Wchodzi | Robi::Jedzie), "{co}: {min_s} {s0}");
                przez(&mut z, &mut sw, 1.5, (100.0, 100.0));
                assert!((z.s - s0).abs() < 0.001 || z.stan == Stan::Rysunek, "{co}: nie urósł z powrotem");
                if let Some(r) = z.rysunek(id).filter(|_| robi != Robi::Toczy && robi != Robi::Jedzie) {
                    assert!((r.y, r.obrot) == (600.0, 0.0) || co == "podest" || co == "schody", "{co}: {} {}", r.y, r.obrot);
                }
            }
        }
    }
    #[test]
    fn siada_na_kresce_i_wchodzi_na_gore_schodow() {
        for (co, na) in [("podest", (900.0, 600.0)), ("schody", (980.0, 560.0)), ("krzeslo", (921.0, 610.0))] {
            let (mut z, mut sw) = (silnik(), Atrapa::default());
            narysuj(&mut z, co, (900.0, 600.0));
            let mut byl = false;
            for _ in 0..30 * 60 {
                przez(&mut z, &mut sw, 1.0 / 60.0, (100.0, 100.0));
                byl |= z.stan == Stan::Rysunek && z.poza.siad > 0.9 && odl((z.x, z.y), na) < 14.0;
            }
            assert!(byl, "{co}: {:?} {:?}", (z.x, z.y), z.stan);
        }
    }
    #[test]
    fn przerwany_wraca_do_swojej_wielkosci() {
        let (mut z, mut sw) = (silnik(), Atrapa::default());
        let s0 = z.s;
        narysuj(&mut z, "domek", (900.0, 600.0));
        for _ in 0..30 * 60 {
            przez(&mut z, &mut sw, 1.0 / 60.0, (100.0, 100.0));
            if z.malowanie.gra.as_ref().is_some_and(|g| g.etap == 1 && g.t > 1.0) {
                break;
            }
        }
        assert!(z.s < s0 * 0.9);
        // Zmiana ustawień w tym czasie nie powiększa go w domku.
        z.ustaw_skale(1.0);
        assert!(z.s < s0 * 0.9);
        z.chwyc();
        assert!(z.nad_glowa().is_none());
        przez(&mut z, &mut sw, 1.5, (900.0, 500.0));
        assert!((z.s - s0).abs() < 0.001, "{} {s0}", z.s);
    }
    #[test]
    fn oglada_wszystkie_po_kolei_i_uczy_sie() {
        let (mut z, mut sw) = (silnik(), Atrapa::default());
        let a = narysuj(&mut z, "serce", (500.0, 700.0));
        let b = narysuj(&mut z, "gwiazda", (1200.0, 700.0));
        let c = narysuj(&mut z, "", (900.0, 700.0));
        przez(&mut z, &mut sw, 60.0, (100.0, 100.0));
        assert!([a, b, c].iter().all(|i| z.rysunek(*i).unwrap().ogladany));
        let l = z.malowanie.naucz(c, 0).unwrap();
        assert!(l.starts_with("domek ") && z.malowanie.swoje.contains(&l));
        let kreski: Vec<_> = z.rysunek(c).unwrap().kreski.iter().map(|k| Kreska { p: k.p.iter().map(|p| (p.0 * 1.5 + 300.0, p.1 * 1.5 + 300.0)).collect(), kolor: 1 }).collect();
        assert_eq!(z.malowanie.rozpoznaj(&kreski, 1.0)[0].1, Some(0));
        z.malowanie.zmaz(None);
        przez(&mut z, &mut sw, 1.0, (100.0, 100.0));
        assert!(z.malowanie.rysunki.is_empty());
    }
    #[test]
    fn podczas_rysowania_siedzi_i_nie_rusza_kursora() {
        let (mut z, mut sw) = (silnik(), Atrapa::default());
        z.zacznij_rysowac();
        z.malowanie.kartka = true;
        for i in 0..90 * 60 {
            przez(&mut z, &mut sw, 1.0 / 60.0, (700.0 + (i % 300) as f32, 500.0));
            assert!(matches!(z.stan, Stan::Siedzi | Stan::Czuje(_) | Stan::Smutny | Stan::Ignoruje | Stan::Trik(Trik::Odruch)), "{:?}", z.stan);
        }
        for _ in 0..NAJWIECEJ + 4 {
            narysuj(&mut z, "serce", (600.0, 500.0));
        }
        przez(&mut z, &mut sw, 1.0, (100.0, 100.0));
        assert_eq!(z.malowanie.rysunki.len(), NAJWIECEJ);
    }
}

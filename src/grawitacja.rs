//! Grawitacja (opcja, domyślnie wyłączona): chodzi po dole ekranu, po górnych krawędziach okien i po narysowanych kreskach.
//! Wyżej wskakuje, a gdy zabraknie podłogi, chwilę wisi w powietrzu, patrzy na nas i spada. Kto ma skrzydła, opada powoli.
//! Spadanie zatrzymuje to, co akurat robił; po wylądowaniu robi to dalej.
use super::*;
#[path = "skoki.rs"]
mod skoki;
#[path = "ugiecie.rs"]
mod ugiecie;

/// Przyspieszenie i największa prędkość, w jednostkach rysunku.
const G: f32 = 3000.0;
const NAJSZYBCIEJ: f32 = 2600.0;
/// Tak szybko powietrze hamuje lot w bok.
const OPOR: f32 = 0.7;
const LOT_PTAKA: f32 = 300.0;
const ZAWIS: f32 = 0.55;
/// O tyle może stać obok podłogi i dalej na niej stoi.
const LUZ: f32 = 8.0;
/// Z takiej odległości skacze na to, co jest wyżej albo niżej.
const SUS: f32 = 150.0;
/// Najszersza przerwa między oknami i największa różnica wysokości, które przeskoczy.
const PRZERWA: f32 = 440.0;
const STOPIEN: f32 = 300.0;

#[derive(Clone, Copy, PartialEq)]
enum Etap {
    /// Jeszcze nie zauważył, że nie ma na czym stać.
    Zawis,
    Leci,
    /// Rozpłaszcza się; liczba to siła uderzenia.
    Plask(f32),
    /// Nie doskoczył i trzyma się krawędzi okna.
    Dynda { id: isize, kier: f32, wciaga: bool },
}
struct Spadek {
    etap: Etap,
    t: f32,
    v: P,
    /// Najwyższy punkt lotu.
    szczyt: f32,
    /// Podłogi powyżej tej wysokości przepuszcza, bo właśnie z nich zeskoczył.
    pod: f32,
    /// Zszedł z krawędzi, więc na dole trochę mu głupio.
    gapa: bool,
    /// Bok okna, w który trafi, bo skoczył za blisko.
    bok: Option<skoki::Bok>,
}
#[derive(Default)]
pub(super) struct Grawitacja {
    okna: Vec<Okno>,
    do_spisu: f32,
    /// Okno, na którym stoi: jedzie razem z nim.
    pub(super) na: Option<(isize, Prostokat)>,
    /// W poprzedniej klatce miał na czym stać.
    stal: bool,
    spadek: Option<Spadek>,
    /// Skok do celu: skąd, dokąd i od ilu sekund.
    pub(super) skok: Option<(P, P, f32)>,
    /// Skok z okna na okno, razem z przygotowaniem.
    sus: Option<skoki::Sus>,
    /// Sekcja tekstów na chwilę, gdy się pozbiera po skoku.
    po_skoku: Option<&'static str>,
    /// Numer dymka z ostatnią kwestią o skoku.
    dymek: u32,
    /// Za ile sekund znowu może opowiadać o zwykłych skokach.
    do_opowiesci: f32,
    /// Za ile sekund odezwie się ten, kogo trzymamy wysoko.
    do_slowa: f32,
    /// Okno, na które przefruwa ten, kto lata.
    przelot: Option<(isize, Prostokat)>,
    ugiecie: Option<ugiecie::Ugiecie>,
    /// Lewy przycisk myszki jest wciśnięty.
    pub(super) wcisniety: bool,
    #[cfg(test)]
    los_na_probe: Option<skoki::Los>,
    /// Ile razy skakał, idąc do tego samego celu.
    pub(super) skokow: u32,
    dt: f32,
    /// Biegnie w trakcie zabawy, więc też może spaść.
    biegnie: bool,
    /// Okno pod łapkami właśnie się przesunęło.
    jedzie: bool,
}

impl Silnik {
    /// Spada, wisi nad przepaścią albo zbiera się z ziemi.
    pub(super) fn spada(&self) -> bool {
        self.graw.spadek.is_some()
    }
    /// Trzeba rysować każdą klatkę, nawet gdy śpi.
    pub(super) fn w_ruchu_przez_ciezar(&mut self) -> bool {
        std::mem::take(&mut self.graw.jedzie) || self.spada()
    }
    /// Ma ciężar: nie dotyczy tego, kto właśnie leci na skrzydłach albo czegoś się trzyma.
    fn ma_ciezar(&self) -> bool {
        self.ust.grawitacja
            && !self.w_locie
            && match self.stan {
                Stan::Trzymany | Stan::ZNieba { .. } | Stan::WDomku | Stan::TrzymaKursor { .. } | Stan::Ciagnie { .. } | Stan::Wciska { .. } => false,
                Stan::Rysunek | Stan::Tor | Stan::Pulapka | Stan::Toczy { .. } | Stan::Odsnieza { .. } => false,
                // Kogo posadzono w wybranym miejscu, ten tam zostaje, chyba że zniknie okno pod nim.
                Stan::Oglada => !self.seans.na_miejscu || self.graw.na.is_some(),
                // Wisi na kursorze, do którego się tuli.
                Stan::Czuje(uczucia::Uczucie::Przytula) => false,
                // Za kryjówką i przy choince stoi tam, gdzie trzeba, a nie na podłodze.
                Stan::Zabawa => self.graw.biegnie || matches!(self.zabawy.gra, Some(zabawy::Gra::Kubki(_) | zabawy::Gra::Prezent(_))),
                _ => true,
            }
    }
    /// Najbliższa podłoga pod punktem i okno, którego to krawędź.
    fn podloga_od(&self, p: P, pod: f32) -> (f32, Option<isize>) {
        let (e, s) = (self.ekran_przy(p), self.s);
        let od = (p.1 - LUZ * s).max(pod);
        let mut w = (e.y1 - 2.0, None);
        for (i, o) in self.graw.okna.iter().enumerate() {
            let (r, y) = (o.r, o.r.y0);
            // Krawędź musi być widać w tym miejscu, a nad nią musi się zmieścić zwierzak; tyle samo miejsca zostawia `w_ekranie`.
            let widac = || !self.graw.okna[..i].iter().any(|n| n.r.zawiera((p.0.clamp(r.x0, (r.x1 - 1.0).max(r.x0)), y + 4.0)));
            if !o.powiekszone && (r.x0 - 6.0 * s..=r.x1 + 6.0 * s).contains(&p.0) && y >= od && y < w.0 - 20.0 * s && y >= e.y0 + 150.0 * s && widac() {
                w = (y, Some(o.id));
            }
        }
        for y in self.stojace().filter_map(|r| r.polka(p.0, 6.0 * s, od, 40.0 * s)) {
            if y < w.0 {
                w = (y, None);
            }
        }
        w
    }
    /// Ten sam punkt, ale na ziemi.
    pub(super) fn na_ziemi(&self, p: P) -> P {
        (p.0, if self.ust.grawitacja { self.podloga_od(p, f32::MIN).0 } else { p.1 })
    }
    /// Czy w `x` jest ta sama podłoga co pod rzeczą: przy krawędzi okna obok bywa już przepaść.
    pub(super) fn obok_na_tym_samym(&self, x: f32, p: P) -> bool {
        (self.na_ziemi((x, p.1)).1 - self.na_ziemi(p).1).abs() < 40.0 * self.s
    }
    /// Na samym dole ekranu: tam spotykają się dwa zwierzaki.
    pub(super) fn na_dole(&self, p: P) -> P {
        (p.0, if self.ust.grawitacja { self.ekran_przy(p).y1 - 2.0 } else { p.1 })
    }
    /// Lewy i prawy koniec widocznej krawędzi, na której stoi, i okno, które ją tam zasłania. `None`: krawędź naprawdę się kończy.
    fn widoczny(&self) -> Option<[(f32, Option<isize>); 2]> {
        let (id, r) = self.graw.na?;
        let nr = self.graw.okna.iter().position(|o| o.id == id)?;
        let mut w = [(r.x0, None), (r.x1, None)];
        for o in self.graw.okna[..nr].iter().filter(|o| (o.r.y0..o.r.y1).contains(&(r.y0 + 4.0))) {
            if o.r.x0 > self.x && o.r.x0 < w[1].0 {
                w[1] = (o.r.x0, Some(o.id));
            } else if o.r.x1 <= self.x && o.r.x1 > w[0].0 {
                w[0] = (o.r.x1, Some(o.id));
            }
        }
        Some(w)
    }
    /// Skąd się odbić i gdzie wylądować, żeby dostać się na sąsiednie okno, idąc w stronę `ku`. `None`: za daleko, za wysoko albo nie tędy.
    fn przerwa(&self, id: isize, ku: f32) -> Option<(P, P)> {
        let (tu, r) = self.graw.na.filter(|n| n.0 != id)?;
        let [lewy, prawy] = self.widoczny()?.map(|w| w.0);
        let (s, q) = (self.s, self.graw.okna.iter().find(|o| o.id == id)?.r);
        let brzeg = 20.0 * s;
        // Tamto stoi obok, zasłania dalszą część tej krawędzi albo wystaje spod niej. Nad tym, po czym chodzi, wystarczy zwykły skok w górę.
        let (skad, dokad) = if ku > prawy { (prawy - brzeg, q.x0.max(prawy) + 2.0 * brzeg) } else if ku < lewy { (lewy + brzeg, q.x1.min(lewy) - 2.0 * brzeg) } else { return None };
        let na = |x: f32, r: Prostokat, id| (r.x0..r.x1).contains(&x) && self.podloga_od((x, r.y0), f32::MIN).1 == Some(id);
        ((dokad - skad).abs() - 60.0 * s < (PRZERWA * s).max(200.0) && (q.y0 - r.y0).abs() < (STOPIEN * s).max(150.0) && na(skad, r, tu) && na(dokad, q, id)).then_some(((skad, r.y0), (dokad, q.y0)))
    }
    /// Dokąd się przejść: dalej po tym samym, na któreś okno albo za krawędź, w przepaść.
    pub(super) fn cel_na_ziemi(&self) -> P {
        let (s, e) = (self.s, self.ekran_przy((self.x, self.y)));
        let okna: Vec<_> = self.graw.okna.iter().filter(|o| o.r.x1 - o.r.x0 > 140.0 * s && e.zawiera(((o.r.x0 + o.r.x1) / 2.0, o.r.y0))).collect();
        // Kto stoi na oknie, najchętniej przeskakuje na sąsiednie. Nie musi przy tym chodzić po całym ekranie.
        let obok: Vec<_> = self.graw.okna.iter().flat_map(|o| [f32::MIN, f32::MAX].map(|ku| self.przerwa(o.id, ku).filter(|p| self.w_ekranie(p.1) == p.1))).flatten().collect();
        if fastrand::f32() < 0.75 && let Some((_, p)) = fastrand::choice(&obok) {
            return *p;
        }
        // Na dalsze musiałby najpierw zejść na dół.
        let daleko = if self.postac().lata() { 0.45 } else if self.graw.na.is_some() { 0.1 } else { 0.3 };
        if self.ust.caly_ekran && fastrand::f32() < daleko && let Some(o) = fastrand::choice(okna) {
            let x = los(o.r.x0 + 40.0 * s, o.r.x1 - 40.0 * s);
            let (y, id) = self.podloga_od((x, o.r.y0), f32::MIN);
            if id == Some(o.id) {
                return self.w_ekranie((x, y));
            }
        }
        // Ptak czasem wzbija się w powietrze, a potem spokojnie opada.
        if self.ust.caly_ekran && self.postac().lata() && fastrand::f32() < 0.2 {
            return self.w_ekranie((self.x + los(-600.0, 600.0), los(e.y0 + 0.2 * (e.y1 - e.y0), self.y.max(e.y0 + 0.4 * (e.y1 - e.y0)))));
        }
        let x = self.x + los(-420.0, 420.0);
        let x = match self.widoczny() {
            Some([lewy, prawy]) => {
                // Z obu stron za wysokie okna: zeskakuje, zamiast siedzieć między nimi bez końca.
                if lewy.1.is_some() && prawy.1.is_some() && obok.is_empty() && fastrand::f32() < 0.2 {
                    return self.w_ekranie((self.x, e.y1));
                }
                // W przepaść schodzi rzadko, tylko tam, gdzie okno naprawdę się kończy i nie ma dokąd skoczyć.
                let kresy: Vec<_> = [(lewy, -70.0), (prawy, 70.0)].into_iter().filter(|(k, _)| k.1.is_none() && obok.is_empty()).map(|(k, d)| k.0 + d * s).collect();
                let w_dol = fastrand::choice(kresy).filter(|_| fastrand::f32() < 0.12);
                w_dol.unwrap_or(x.clamp(lewy.0 + 25.0 * s, (prawy.0 - 25.0 * s).max(lewy.0 + 25.0 * s)))
            }
            None if fastrand::f32() < 0.7 => x,
            None => los(e.x0, e.x1),
        };
        self.na_ziemi(self.w_ekranie((x.clamp(e.x0, e.x1), self.y)))
    }

    /// Miejsca na oknach w pobliżu, na które można uciec w berku. `obok`: tyle miejsca z boku potrzebuje ten, kto goni.
    pub(super) fn ucieczki(&self, obok: f32) -> Vec<P> {
        let (s, e) = (self.s, self.ekran_przy((self.x, self.y)));
        let brzeg = obok.max(80.0 * s) + 30.0 * s;
        let na = |o: &Okno| {
            let p = (los(o.r.x0 + brzeg, o.r.x1 - brzeg), o.r.y0);
            let blisko = (p.0 - self.x).abs() < 900.0 * s && (p.1 - self.y).abs() < 1200.0 * s;
            (blisko && e.zawiera(p) && self.w_ekranie(p) == p && self.podloga_od(p, f32::MIN).1 == Some(o.id)).then_some(p)
        };
        self.graw.okna.iter().filter(|o| self.ust.grawitacja && o.r.x1 - o.r.x0 > 2.0 * brzeg + 40.0 * s).filter_map(na).collect()
    }

    pub(super) fn w_powietrzu(&self) -> bool {
        self.ust.grawitacja && (self.graw.skok.is_some() || self.spada() || self.w_locie)
    }
    pub(super) fn na_jakims_oknie(&self) -> bool {
        self.graw.na.is_some()
    }

    // ---------- Droga ----------
    /// Idąc trzyma się podłogi, a wyżej i niżej skacze. `None`: właśnie skacze, więc nie idzie. `dokladnie`: cel może być w powietrzu.
    pub(super) fn po_ziemi(&mut self, cel: P, dokladnie: bool, c: &mut Cele) -> Option<P> {
        let s = self.s;
        let cel = if dokladnie { cel } else { self.na_ziemi(cel) };
        if self.szykuje_sie(c) {
            return None;
        }
        if let Some((od, na, t)) = self.graw.skok {
            // Za uciekającym celem skręca płynnie, bez przeskoku. Nad przerwą między oknami leci prosto na krawędź.
            let (dalej, cel) = (cel, if self.graw.sus.is_some() { na } else { cel });
            let k = (900.0 * s * self.graw.dt / odl(na, cel).max(0.01)).min(1.0);
            let cel = (lerp(na.0, cel.0, k), lerp(na.1, cel.1, k));
            let t = t + self.graw.dt;
            self.v = (0.0, 0.0);
            c.radosc = if self.zly() { 0.0 } else { 0.5 };
            let koniec = if self.graw.sus.is_some() { self.leci_na_sasiednie(od, cel, t) } else { self.skok(od, cel, t, (0.28 + 0.0011 * odl(od, cel) / s).min(1.3)) };
            if !koniec {
                self.graw.skok = Some((od, cel, t));
                return None;
            }
            (self.graw.skok, self.uklad) = (None, Uklad::default());
            (self.x, self.y) = cel;
            // Skok po coś, co wisi w powietrzu, nie kończy się na oknie pod spodem.
            if let (y, Some(id)) = self.podloga_od(cel, f32::MIN) && y - cel.1 <= LUZ * s {
                self.ugnij(id, 0.2);
            }
            self.doskoczyl();
            if self.spada() {
                return None;
            }
            return Some(dalej);
        }
        let (dx, dy) = (cel.0 - self.x, cel.1 - self.y);
        // Szedł po ziemi, ale cel uciekł na inne okno albo wyżej.
        if self.trzeba_podfrunac(cel) && dx.abs() <= SUS * s {
            (self.w_locie, self.graw.na) = (true, None);
            return Some(cel);
        }
        // Na okno obok przeskakuje z krawędzi na krawędź.
        if let Some((id, (skad, dokad))) = self.podloga_od(cel, f32::MIN).1.filter(|_| !dokladnie).and_then(|id| Some((id, self.przerwa(id, cel.0)?))) {
            if (skad.0 - self.x).abs() > 6.0 * s && (skad.0 - self.x) * (dokad.0 - skad.0) > 0.0 {
                // Do krawędzi podchodzi bez zwalniania.
                return Some((skad.0 + 30.0 * s * (dokad.0 - skad.0).signum(), self.y));
            }
            self.na_sasiednie(id, (skad, dokad));
            return None;
        }
        if let Some(w) = self.widoczny() {
            let kier = dx.signum();
            let (kres, czym) = w[(kier > 0.0) as usize];
            // Do tego, co wisi tuż obok i wyżej, skacze prosto.
            let tuz = dx.abs() <= SUS * s && dy < -12.0 * s;
            if let Some(id) = czym && !tuz && (cel.0 - kres) * kier > 0.0 {
                return self.do_zaslony(id, cel, (kres, kier));
            }
        }
        if dy.abs() < 12.0 * s {
            return Some(cel);
        }
        let pod_celem = self.podloga_od((cel.0, self.y), f32::MIN).0;
        if dx.abs() > SUS * s {
            return Some((cel.0, self.y));
        }
        // Do celu niżej nie trzeba skakać, gdy po drodze kończy się podłoga: idzie trochę dalej i spada.
        if dy > 0.0 && (pod_celem - self.y).abs() > LUZ * s && let Some((_, r)) = self.graw.na {
            let bok = cel.0 - (r.x0 + r.x1) / 2.0;
            return Some((cel.0 + 40.0 * s * bok.signum(), self.y));
        }
        // Na monitor pod spodem nie da się spaść, bo dół tego ekranu jest podłogą.
        if dy > 0.0 && self.ekran_przy(cel) == self.ekran_przy((self.x, self.y)) {
            self.zeskocz(dx);
        } else {
            (self.graw.skok, self.graw.na) = (Some(((self.x, self.y), cel, 0.0)), None);
            self.sluch.przy_okazji("skok");
        }
        self.liczy_skoki();
        None
    }
    /// Dalszą część krawędzi zasłania inne okno: to stopień, a gdy jest za wysokie, ściana.
    fn do_zaslony(&mut self, id: isize, cel: P, (kres, kier): (f32, f32)) -> Option<P> {
        let s = self.s;
        // Po to, co leży niżej, nie ma po co się wspinać.
        let nizej = cel.1 - self.y > LUZ * s;
        let sus = self.przerwa(id, cel.0).filter(|_| !nizej);
        if (kres - self.x) * kier > 27.0 * s {
            return Some((kres + 30.0 * s * kier, self.y));
        }
        if let Some(p) = sus {
            self.na_sasiednie(id, p);
        } else if !nizej && matches!(self.stan, Stan::Idzie { po: Po::Nic, .. }) {
            self.v = (0.0, 0.0);
            self.zacznij(Stan::Siedzi, los(2.0, 5.0));
        } else {
            self.zeskocz((cel.0 - self.x).clamp(-150.0 * s, 150.0 * s));
            self.liczy_skoki();
        }
        None
    }
    /// Ktoś wyjął na wierzch inne okno i zasłonił krawędź pod łapkami: wskakuje na nie, jeśli nie jest za wysokie.
    fn na_zaslone(&mut self) -> bool {
        let (s, x, y) = (self.s, self.x, self.y);
        if !self.graw.stal || self.graw.na.is_none() || !matches!(self.stan, Stan::Stoi | Stan::Siedzi | Stan::Idzie { po: Po::Nic, .. }) {
            return false;
        }
        let Some(o) = self.graw.okna.iter().find(|o| o.r.zawiera((x, y + 4.0))) else { return false };
        let (id, r) = (o.id, o.r);
        let cel = (x.clamp(r.x0 + 40.0 * s, (r.x1 - 40.0 * s).max(r.x0 + 40.0 * s)), r.y0);
        if self.graw.na.is_some_and(|n| n.0 == id) || y - r.y0 > (STOPIEN * s).max(150.0) || self.podloga_od(cel, f32::MIN).1 != Some(id) {
            return false;
        }
        self.zacznij(Stan::Idzie { cel, bieg: true, po: Po::Nic }, 4.0);
        true
    }
    /// Kto skacze i skacze, a nie dochodzi, odpuszcza.
    fn liczy_skoki(&mut self) {
        // Pościg w berku ma własny koniec.
        self.graw.skokow += !matches!(self.stan, Stan::Idzie { po: Po::Para, .. }) as u32;
        if self.graw.skokow > 6 && matches!(self.stan, Stan::Idzie { .. }) {
            self.v = (0.0, 0.0);
            self.zacznij(Stan::Siedzi, los(4.0, 7.0));
        }
    }
    /// Pod łapkami ma powietrze, więc nie rzuca cienia.
    pub(super) fn nad_ziemia(&self) -> bool {
        self.graw.skok.is_some_and(|s| s.2 > 0.16) || self.graw.spadek.as_ref().is_some_and(|f| !matches!(f.etap, Etap::Plask(_)))
    }
    /// Hop przed krawędź i w dół.
    fn zeskocz(&mut self, dx: f32) {
        let s = self.s;
        self.graw.spadek = Some(Spadek { etap: Etap::Leci, t: 0.0, v: (dx * 1.6, -520.0 * s), szczyt: self.y, pod: self.y + LUZ * s + 1.0, gapa: false, bok: None });
        self.sluch.przy_okazji("skok");
    }
    /// Za kropką lasera biega po ziemi i do niej podskakuje.
    pub(super) fn za_kropka(&mut self, cel: P) -> P {
        let (s, dy) = (self.s, cel.1 - self.y);
        if (cel.0 - self.x).abs() < 70.0 * s {
            if dy < -50.0 * s {
                let v = (2.0 * G * s * (-dy).min(320.0 * s)).sqrt();
                self.graw.spadek = Some(Spadek { etap: Etap::Leci, t: 0.0, v: (self.v.0 * 0.4, -v), szczyt: self.y, pod: f32::MIN, gapa: false, bok: None });
            } else if dy > 60.0 * s && self.graw.na.is_some() {
                self.zeskocz(cel.0 - self.x);
            }
        }
        (cel.0, self.y)
    }
    /// Biegnie do celu w trakcie zabawy; `None` jak w `po_ziemi`.
    pub(super) fn biegnie_po_ziemi(&mut self, cel: P, c: &mut Cele) -> Option<P> {
        self.graw.biegnie = true;
        self.po_ziemi(cel, true, c)
    }
    /// Prędkość w dół tego, kto ucieka z kursorem: obaj lecą na ziemię.
    pub(super) fn ciezar(&self, vy: f32, dt: f32) -> f32 {
        if self.podloga_od((self.x, self.y), f32::MIN).0 - self.y < 2.0 { 0.0 } else { (vy.max(0.0) + G * 0.5 * self.s * dt).min(900.0 * self.s) }
    }
    /// Nie ma nic pod łapkami, więc tylko wisi na tym, co trzyma.
    pub(super) fn wisi_na_czyms(&self) -> bool {
        self.ust.grawitacja && !self.postac().lata() && self.podloga_od((self.x, self.y), f32::MIN).0 - self.y > 24.0 * self.s
    }
    /// Puszczony z ręki leci tak, jak nim rzucono.
    pub(super) fn rzucony(&mut self) {
        self.graw.do_spisu = 0.0;
        self.graw.spadek = Some(Spadek { etap: Etap::Leci, t: 0.0, v: self.v, szczyt: self.y, pod: f32::MIN, gapa: false, bok: None });
    }
    /// Wysokość, na której leżałaby rzecz upuszczona w tym miejscu.
    pub(super) fn ziemia_rzeczy(&self) -> Option<f32> {
        let r = self.rzecz.as_ref().filter(|_| self.ust.grawitacja && !matches!(self.stan, Stan::Toczy { .. } | Stan::Miejsce(_)))?;
        let nad = if r.r.duza() { 0.0 } else if r.r == Rzecz::Sniezka { 19.0 * r.skala * self.s } else { 14.0 * self.s };
        Some(self.podloga_od((r.x, r.y + nad), f32::MIN).0 - nad)
    }

    // ---------- Spadanie ----------
    /// `Some`, gdy zamiast robić swoje, właśnie spada.
    pub(super) fn krok_grawitacji(&mut self, dt: f32, sw: &mut dyn Swiat) -> Option<Cele> {
        self.graw.dt = dt;
        self.krok_ugiecia(dt, sw);
        let ciezar = self.ma_ciezar();
        self.graw.biegnie = false;
        if !self.ust.grawitacja {
            if self.graw.spadek.take().is_some() || self.graw.stal {
                // Zaczęte ugięcie okna musi się dokończyć.
                let ugiecie = self.graw.ugiecie.take();
                (self.uklad, self.graw) = (Uklad::default(), Grawitacja { ugiecie, ..Default::default() });
            }
            return None;
        }
        self.graw.do_spisu -= dt;
        self.graw.do_opowiesci -= dt;
        if self.graw.do_spisu <= 0.0 && self.stan != Stan::WDomku && (ciezar || self.stan != Stan::Oglada) {
            self.graw.do_spisu = 0.3;
            self.graw.okna = sw.okna();
        }
        self.krok_przelotu(sw);
        if !ciezar {
            (self.graw.na, self.graw.stal) = (None, false);
            if self.graw.spadek.take().is_some() {
                self.uklad = Uklad::default();
            }
            return None;
        }
        if self.graw.spadek.is_some() {
            return self.leci_w_dol(dt, sw);
        }
        self.jedz_z_oknem(sw);
        self.pilnuj_okna(sw);
        if self.graw.spadek.is_some() {
            return self.leci_w_dol(dt, sw);
        }
        if self.graw.skok.is_some() || self.przeszkody.przeskok.is_some() {
            return None;
        }
        let (y, id) = self.podloga_od((self.x, self.y), f32::MIN);
        // Kubki potrzebują miejsca przed łapkami, więc przy samym dole ekranu stoi z nimi trochę wyżej.
        let kubki = self.stan == Stan::Zabawa && matches!(self.zabawy.gra, Some(zabawy::Gra::Kubki(_)));
        if y - self.y <= if kubki { 40.0 } else { LUZ } * self.s {
            if !kubki {
                dojdz(&mut self.y, y, 30.0, dt);
            }
            let r = id.and_then(|id| self.graw.okna.iter().find(|o| o.id == id));
            (self.graw.na, self.graw.stal) = (r.map(|o| (o.id, o.r)), true);
            return None;
        }
        if self.na_zaslone() {
            return None;
        }
        // Zsunął się albo ktoś zabrał mu okno spod łapek. Kto wisiał na czymś w powietrzu, spada od razu.
        // Nad niskim progiem nie ma się czego bać.
        let zawis = std::mem::take(&mut self.graw.stal) && y - self.y > 45.0 * self.s && !self.postac().lata() && self.stan != Stan::Laduje;
        let gapa = zawis && matches!(self.stan, Stan::Idzie { po: Po::Nic, .. });
        let v = if self.stan == Stan::Laduje { self.v } else { (0.0, 0.0) };
        self.graw.na = None;
        self.graw.spadek = Some(Spadek { etap: if zawis { Etap::Zawis } else { Etap::Leci }, t: 0.0, v, szczyt: self.y, pod: f32::MIN, gapa, bok: None });
        self.leci_w_dol(dt, sw)
    }
    fn jedz_z_oknem(&mut self, sw: &mut dyn Swiat) {
        let Some((id, r)) = self.graw.na else { return };
        let teraz = sw.okno(id);
        let nr = self.graw.okna.iter().position(|o| o.id == id);
        match (teraz, nr) {
            // Przerzucone na drugi koniec ekranu wyślizguje mu się spod łapek.
            (Some(o), Some(nr)) if !o.powiekszone && odl((o.r.x0, o.r.y0), (r.x0, r.y0)) < 400.0 => {
                if o.r != r {
                    // Rozciągane z lewej strony nie wozi go na boki.
                    let ten_sam = ((o.r.x1 - o.r.x0) - (r.x1 - r.x0)).abs() < 2.0;
                    self.x += if ten_sam { o.r.x0 - r.x0 } else { 0.0 };
                    self.y += o.r.y0 - r.y0;
                    (self.graw.okna[nr].r, self.graw.na) = (o.r, Some((id, o.r)));
                    self.graw.jedzie = true;
                }
            }
            (_, Some(nr)) => {
                self.graw.okna.remove(nr);
                // Bez okna pod łapkami nie ma też skąd skoczyć.
                (self.graw.do_spisu, self.graw.na, self.graw.sus) = (0.0, None, None);
            }
            _ => {}
        }
    }
    fn leci_w_dol(&mut self, dt: f32, sw: &mut dyn Swiat) -> Option<Cele> {
        let mut f = self.graw.spadek.take()?;
        let (s, lata) = (self.s, self.postac().lata());
        // To, co robił, czeka. Tylko za laserem skacze bez przerwy, więc zegar zabawy idzie dalej.
        if self.stan != Stan::Laser {
            self.t = (self.t - dt).max(0.0);
        }
        f.t += dt;
        let mut c = Cele { patrz: self.patrz_na(self.kursor), ..Default::default() };
        match f.etap {
            Etap::Zawis => {
                if self.podloga_od((self.x, self.y), f32::MIN).0 - self.y <= LUZ * s {
                    self.uklad = Uklad::default();
                    return None;
                }
                // Jeszcze kawałek przebiera łapkami, patrzy w dół, potem na nas.
                let k = f.t / ZAWIS;
                if f.gapa {
                    self.x += self.kier * 70.0 * s * dt * (1.0 - k).max(0.0) * 2.0;
                }
                c.ruch = if k < 0.4 { 1.0 } else { 0.0 };
                c.patrz = if k < 0.55 { (0.3, 1.0) } else { (0.0, -0.15) };
                c.pysk = if k < 0.55 { 0.0 } else { 0.6 };
                self.uklad = Uklad { lot: 3.0 * (f.t * 20.0).sin() * k, obrot: 9.0 * self.kier * crate::ptak::gorka(k, 0.05, 0.6), ..Default::default() };
                self.v = (0.0, 0.0);
                if f.t >= ZAWIS {
                    (f.etap, f.t) = (Etap::Leci, 0.0);
                    let daleko = self.podloga_od((self.x, self.y), f32::MIN).0 - self.y > 300.0 * s;
                    if daleko && self.dymek.is_none() && self.bez_odzywki() && !self.ust.cisza && !self.para && fastrand::f32() < 0.35 {
                        self.powiedz("spada");
                    }
                }
            }
            Etap::Leci => {
                if lata {
                    // Upuszczony najpierw łapie wiatr w skrzydła i chwilę wisi w miejscu.
                    let cel_v = if self.stan == Stan::Laduje && f.t < 0.9 { -70.0 } else { LOT_PTAKA };
                    dojdz(&mut f.v.1, cel_v * s, 5.0, dt);
                    f.v.0 *= (-1.5 * dt).exp();
                    c.leci = 1.0;
                } else {
                    f.v.1 = (f.v.1 + G * s * dt).min(NAJSZYBCIEJ * s);
                    f.v.0 *= (-OPOR * dt).exp();
                    (c.wisi, c.pysk) = (1.0, if f.v.1 > 0.0 { 1.0 } else { 0.4 });
                }
                let b = 55.0 * s;
                let x = self.x + f.v.0 * dt;
                let e = self.ekran_przy((self.x, self.y));
                let y = self.y.clamp(e.y0 + 1.0, e.y1 - 1.0);
                // Na styku monitorów nie ma ściany.
                if [-b, b].iter().all(|d| self.ekrany.iter().any(|q| q.zawiera((x + d, y)))) {
                    self.x = x;
                } else {
                    // Odbija się od brzegu ekranu, a kto wystawał za brzeg, bo się tam chował, wsuwa się z powrotem.
                    let w = self.w_ekranie((x, y)).0;
                    if (w - x) * f.v.0 < 0.0 {
                        f.v.0 *= -0.4;
                    }
                    dojdz(&mut self.x, w, 14.0, dt);
                }
                self.w_bok_okna(&mut f);
                let (ziemia, id) = self.podloga_od((self.x, self.y), f.pod);
                self.y += f.v.1 * dt;
                // Rzucony w górę odbija się od sufitu.
                if f.v.1 < 0.0 && self.y < e.y0 + 150.0 * s {
                    (self.y, f.v.1) = ((e.y0 + 150.0 * s).min(self.y - f.v.1 * dt), 0.0);
                }
                f.szczyt = f.szczyt.min(self.y);
                let k = f.v.1 / (NAJSZYBCIEJ * s);
                let sy = 1.0 + 0.16 * k.max(0.0);
                self.uklad = if lata { Uklad::default() } else { Uklad { sy, sx: 1.0 / sy, obrot: (f.v.0 / s * 0.02).clamp(-22.0, 22.0), ..Default::default() } };
                if f.v.1 > 0.0 && self.y >= ziemia {
                    self.y = ziemia;
                    let r = id.and_then(|id| self.graw.okna.iter().find(|o| o.id == id));
                    (self.graw.na, self.graw.stal) = (r.map(|o| (o.id, o.r)), true);
                    if lata {
                        return self.wstaje(f);
                    }
                    let wysoko = ziemia - f.szczyt;
                    if wysoko > 260.0 * s {
                        self.pyl();
                        self.sluch.dodaj("gumka");
                    } else {
                        self.sluch.przy_okazji("tup");
                    }
                    let sila = (0.12 + wysoko / (1400.0 * s)).min(0.5);
                    if let Some(id) = id {
                        self.ugnij(id, sila);
                    }
                    (f.etap, f.t) = (Etap::Plask(sila), 0.0);
                }
            }
            Etap::Dynda { id, kier, wciaga } => {
                if !self.dynda(&mut f, (id, kier, wciaga), &mut c, sw) {
                    return None;
                }
            }
            Etap::Plask(sila) => {
                self.jedz_z_oknem(sw);
                let k = sila * (-f.t * 7.0).exp() * (f.t * 22.0).sin();
                self.uklad = Uklad { sx: 1.0 + k, sy: 1.0 - k, ..Default::default() };
                self.poza.mrug = self.poza.mrug.max(if sila > 0.3 && f.t < 0.25 { 1.0 } else { 0.0 });
                if f.t > 0.14 + 0.8 * sila {
                    return self.wstaje(f);
                }
            }
        }
        // Biegł w trakcie zabawy, a w tej klatce nikt o to nie zapyta.
        (self.graw.spadek, self.graw.biegnie) = (Some(f), true);
        Some(c)
    }
    fn wstaje(&mut self, f: Spadek) -> Option<Cele> {
        (self.uklad, self.v) = (Uklad::default(), (0.0, 0.0));
        if self.po_skoku() {
            return None;
        }
        let wysokosc = (self.y - f.szczyt) / self.s;
        let wysoko = wysokosc > 260.0;
        let z_reki = self.stan == Stan::Laduje;
        // Przybywającego z nieba czeka powitanie.
        let przybywa = self.przybywa();
        match self.stan {
            Stan::Laduje => {
                self.zacznij(Stan::Stoi, 1.0);
                self.po_ladowaniu();
            }
            Stan::Spi if wysoko => self.zacznij(Stan::Siedzi, 3.0),
            // Jak w filmiku: udaje, że tak miało być, tylko się czerwieni.
            _ if f.gapa && wysoko && !self.para && fastrand::f32() < 0.6 => {
                self.zawstydz();
                return None;
            }
            _ => {}
        }
        if !przybywa && !self.para {
            self.po_upadku(wysokosc, z_reki);
        }
        None
    }
}

#[cfg(test)]
mod testy {
    use super::super::testy::*;
    use super::*;
    use crate::rysunek::Kreska;

    #[derive(Default)]
    pub(super) struct Biurko {
        pub(super) okna: Vec<Okno>,
        kursor: Option<P>,
    }
    impl Swiat for Biurko {
        fn okna(&mut self) -> Vec<Okno> {
            self.okna.clone()
        }
        fn ustaw_okno(&mut self, id: isize, x: f32, y: f32) {
            for o in self.okna.iter_mut().filter(|o| o.id == id) {
                o.r = Prostokat { x0: x, y0: y, x1: x + o.r.x1 - o.r.x0, y1: y + o.r.y1 - o.r.y0 };
            }
        }
        fn minimalizuj(&mut self, id: isize) {
            self.okna.retain(|o| o.id != id);
        }
        fn ikony(&mut self) -> Vec<Ikona> {
            vec![]
        }
        fn ustaw_ikone(&mut self, _: usize, _: P) {}
        fn ustaw_kursor(&mut self, p: P) {
            self.kursor = Some(p);
        }
    }
    pub(super) const DOL: f32 = 1030.0;
    pub(super) fn okno(id: isize, x0: f32, y0: f32, x1: f32) -> Okno {
        Okno { id, r: Prostokat { x0, y0, x1, y1: y0 + 400.0 }, powiekszone: false, aktywne: false }
    }
    /// Zwierzak stoi na środku okna 600–1100, którego góra jest na wysokości 500.
    pub(super) fn na_oknie(gatunek: &str) -> (Silnik, Biurko) {
        let mut z = silnik();
        z.ust.gatunek = gatunek.into();
        z.g = gatunki::znajdz(gatunek).unwrap();
        (z.ust.grawitacja, z.ekrany, z.x, z.y) = (true, EKRANY.to_vec(), 850.0, 500.0);
        z.zacznij(Stan::Siedzi, 1e6);
        let mut b = Biurko { okna: vec![okno(1, 600.0, 500.0, 1100.0)], kursor: None };
        krok(&mut z, &mut b, (100.0, 100.0), false);
        (z, b)
    }
    pub(super) fn krok(z: &mut Silnik, b: &mut Biurko, kursor: P, lewy: bool) {
        z.krok(&Wejscie { dt: 1.0 / 60.0, kursor, lewy, bezczynny: 0.0, ekrany: EKRANY.to_vec() }, b);
    }
    pub(super) fn przez(z: &mut Silnik, b: &mut Biurko, sekund: f32) {
        for _ in 0..(sekund * 60.0) as u32 {
            krok(z, b, (100.0, 100.0), false);
        }
    }

    #[test]
    fn domyslnie_wylaczona_nic_nie_zmienia() {
        let (mut z, mut b) = na_oknie("pies");
        assert!(!Ustawienia::default().grawitacja);
        z.ust.grawitacja = false;
        b.okna.clear();
        (z.x, z.y) = (850.0, 500.0);
        przez(&mut z, &mut b, 3.0);
        assert_eq!((z.x, z.y), (850.0, 500.0));
    }
    #[test]
    fn wylaczona_w_locie_zatrzymuje_go_prosto() {
        let (mut z, mut b) = na_oknie("pies");
        b.okna.clear();
        przez(&mut z, &mut b, 0.8);
        assert!(z.spada() && z.uklad.sy > 1.0);
        z.ust.grawitacja = false;
        let y = z.y;
        przez(&mut z, &mut b, 1.0);
        assert!(z.uklad.sy == 1.0 && z.y == y);
    }
    #[test]
    fn schodzi_z_krawedzi_wisi_i_spada() {
        for gatunek in ["pies", "slon", "mysz"] {
            let (mut z, mut b) = na_oknie(gatunek);
            z.zacznij(Stan::Idzie { cel: (1300.0, DOL), bieg: true, po: Po::Nic }, 20.0);
            let (mut wisial, mut najszybciej) = (0.0, 0.0f32);
            for _ in 0..900 {
                let y = z.y;
                krok(&mut z, &mut b, (100.0, 100.0), false);
                assert!(z.y >= y - 0.5, "{gatunek}: w górę");
                if matches!(&z.graw.spadek, Some(Spadek { etap: Etap::Zawis, .. })) {
                    assert!(z.x > 1100.0 && z.y == 500.0);
                    wisial += 1.0 / 60.0;
                }
                najszybciej = najszybciej.max(z.y - y);
                if z.y == DOL && !z.spada() {
                    break;
                }
            }
            assert!((0.45..0.7).contains(&wisial), "{gatunek}: wisiał {wisial}");
            assert!(najszybciej > 8.0 && (z.y - DOL).abs() < 1.0 && !z.spada(), "{gatunek}: {najszybciej} {}", z.y);
        }
    }
    #[test]
    fn jedzie_z_oknem_a_zamkniete_zabiera_mu_podloge() {
        let (mut z, mut b) = na_oknie("pies");
        for i in 1..=60 {
            b.ustaw_okno(1, 600.0 + 3.0 * i as f32, 500.0 - i as f32);
            krok(&mut z, &mut b, (100.0, 100.0), false);
        }
        assert!((z.x - 1030.0).abs() < 1.0 && (z.y - 440.0).abs() < 1.0, "{:?}", (z.x, z.y));
        b.minimalizuj(1);
        przez(&mut z, &mut b, 3.0);
        assert!((z.y - DOL).abs() < 1.0 && !z.spada());
        // Zasłonięte i powiększone okno też nie jest podłogą.
        for drugie in [okno(2, 500.0, 300.0, 1200.0), Okno { powiekszone: true, ..okno(1, 600.0, 500.0, 1100.0) }] {
            let (mut z, mut b) = na_oknie("pies");
            b.okna = if drugie.powiekszone { vec![drugie] } else { vec![drugie, okno(1, 600.0, 500.0, 1100.0)] };
            przez(&mut z, &mut b, 3.0);
            assert!((z.y - DOL).abs() < 1.0, "{}", z.y);
        }
    }
    #[test]
    fn wskakuje_na_okno_i_z_niego_zeskakuje() {
        let (mut z, mut b) = na_oknie("pies");
        z.zacznij(Stan::Idzie { cel: (800.0, DOL), bieg: false, po: Po::Nic }, 14.0);
        przez(&mut z, &mut b, 4.0);
        assert!((z.y - DOL).abs() < 1.0, "nie zeskoczył: {}", z.y);
        z.zacznij(Stan::Idzie { cel: (900.0, 500.0), bieg: false, po: Po::Nic }, 14.0);
        let mut na_gorze = false;
        for _ in 0..300 {
            krok(&mut z, &mut b, (100.0, 100.0), false);
            na_gorze |= (z.y - 500.0).abs() < 12.0 && z.graw.na.is_some();
        }
        assert!(na_gorze, "nie wskoczył: {:?}", (z.x, z.y));
    }
    /// Ile razy w 10 minut sam przeskakuje między dwoma oknami obok siebie, ile razy ląduje na samym dole i po ilu sekundach pierwszy przeskok.
    /// Z dołu wraca od razu na okno, jakby ktoś go tam odłożył.
    fn przeskoki(id: &str, caly_ekran: bool, ziarno: u64) -> (u32, u32, f32) {
        let (mut z, mut b) = na_oknie(id);
        // Za myszką i do domku schodzi celowo, a tu liczą się same spacery.
        (z.ust.caly_ekran, z.ust.lapie_kursor, z.ust.domek) = (caly_ekran, false, false);
        b.okna.push(okno(2, 1230.0, 480.0, 1700.0));
        z.zacznij(Stan::Siedzi, 3.0);
        fastrand::seed(ziarno);
        let (mut na, mut ile, mut spadl, mut pierwszy) = (1, 0, 0, 600.0f32);
        let (mut skad, mut spadal) = (std::collections::BTreeMap::<String, u32>::new(), false);
        for i in 0..600 * 60 {
            krok(&mut z, &mut b, (100.0 + (i / 600 % 2) as f32, 100.0), false);
            if z.graw.spadek.is_some() && !spadal {
                *skad.entry(format!("{:?} {:?}", z.graw.po_skoku, z.stan).split(['(', '{']).take(2).collect::<String>() + if matches!(z.stan, Stan::Idzie { po: Po::Nic, .. }) { "spacer" } else { "" }).or_default() += 1;
            }
            spadal = z.graw.spadek.is_some();
            if z.y > DOL - 1.0 && !z.spada() {
                (z.x, z.y, na, spadl) = (850.0, 500.0, 1, spadl + 1);
                z.zacznij(Stan::Siedzi, 3.0);
            }
            if let Some((id, _)) = z.graw.na && id != na && z.graw.skok.is_none() {
                (na, ile) = (id, ile + 1);
                pierwszy = pierwszy.min(i as f32 / 60.0);
            }
        }
        if std::env::var_os("SKAD").is_some() {
            eprintln!("  {skad:?}");
        }
        (ile, spadl, pierwszy)
    }
    #[test]
    fn ganiaja_sie_po_oknach() {
        let (mut na_oknach, mut zlapani) = (0, 0);
        for ziarno in 0..18 {
            // Co trzeci raz okna są daleko i w połowie zasłonięte, a co trzeci raz ucieka ptak.
            let mut z = ["pies", if ziarno % 3 == 1 { "papuga" } else { "kot" }].map(|g| na_oknie(g).0);
            let mut b = Biurko { okna: vec![okno(1, 300.0, 560.0, 800.0), okno(2, 900.0, 480.0, 1400.0)], kursor: None };
            if ziarno % 3 == 2 {
                b.okna = vec![okno(3, 1300.0, 200.0, 1900.0), okno(2, 1000.0, 520.0, 1900.0)];
            }
            for (z, x) in z.iter_mut().zip([600.0, 1000.0]) {
                (z.x, z.y) = (x, DOL);
                z.zacznij(Stan::Stoi, 1.0);
            }
            fastrand::seed(ziarno);
            let mut p = para::Para::nowa(0.5);
            p.popros(1);
            let (mut trwala, mut obaj, mut zmian, mut stany) = (false, 0, 0, [Stan::Stoi; 2]);
            for _ in 0..70 * 60 {
                for z in &mut z {
                    krok(z, &mut b, (60.0, 60.0), false);
                }
                let [k, l] = &mut z;
                p.krok([k, l], 1.0 / 60.0);
                trwala |= p.trwa();
                // Nie drga: stan nie przeskakuje co klatkę.
                let teraz = z.each_ref().map(|z| z.stan);
                zmian += (0..2).filter(|i| std::mem::discriminant(&teraz[*i]) != std::mem::discriminant(&stany[*i])).count();
                stany = teraz;
                obaj += z.iter().all(|z| z.graw.na.is_some()) as u32;
                if trwala && !p.trwa() {
                    break;
                }
            }
            assert!(trwala && !p.trwa(), "ziarno {ziarno}: berek nie ma końca, {:?}", z.each_ref().map(|z| (z.x, z.y, z.stan)));
            assert!(zmian < 60, "ziarno {ziarno}: drga, {zmian} zmian");
            na_oknach += (obaj > 0) as u32;
            zlapani += (odl((z[0].x, z[0].y), (z[1].x, z[1].y)) < 260.0) as u32;
        }
        assert!(na_oknach >= 9 && zlapani >= 15, "na oknach {na_oknach}, złapani {zlapani} z 18");
    }
    #[test]
    fn woli_przeskoczyc_niz_spasc() {
        // Także wtedy, gdy nie chodzi po całym ekranie.
        for c in [true, false] {
            let w: Vec<_> = (0..4).map(|n| przeskoki(["kot", "pies"][n as usize % 2], c, n)).collect();
            let (ile, spadl) = (w.iter().map(|w| w.0).sum::<u32>(), w.iter().map(|w| w.1).sum::<u32>());
            assert!(ile >= 35 && spadl <= ile / 3 && w.iter().map(|w| w.2).sum::<f32>() < 400.0, "cały ekran {c}: przeskoki {ile}, na dół {spadl}");
        }
    }
    #[test]
    fn okno_na_oknie_to_stopien_albo_sciana() {
        // Niskie: wchodzi na nie i schodzi po drugiej stronie na to samo okno. Za wysokie: nie wchodzi w nie i nie spada.
        for (y0, stopien) in [(380.0, true), (130.0, false)] {
            let (mut z, mut b) = na_oknie("pies");
            z.graw.los_na_probe = Some(skoki::Los::Trafi);
            b.okna = vec![okno(2, 950.0, y0, 1250.0), okno(1, 600.0, 500.0, 1700.0)];
            przez(&mut z, &mut b, 0.5);
            z.zacznij(Stan::Idzie { cel: (1500.0, 500.0), bieg: false, po: Po::Nic }, 20.0);
            let (mut najnizej, mut na_drugim) = (0.0f32, false);
            for _ in 0..if stopien { 12 } else { 4 } * 60 {
                krok(&mut z, &mut b, (100.0, 100.0), false);
                najnizej = najnizej.max(z.y);
                na_drugim |= z.graw.na.is_some_and(|n| n.0 == 2);
                if (z.x - 1500.0).abs() < 20.0 {
                    break;
                }
            }
            assert!(najnizej < 515.0 && na_drugim == stopien, "{y0}: {:?} najniżej {najnizej}, na drugim {na_drugim}", (z.x, z.y));
            assert!(if stopien { z.x > 1450.0 } else { (900.0..950.0).contains(&z.x) }, "{y0}: stoi nie tam, gdzie trzeba: {:?}", (z.x, z.y));
        }
    }
    #[test]
    fn za_wysokie_okno_omija_dolem() {
        // Do domku na dole zeskakuje przed oknem od razu, a nie zawisa zdziwiony w jego środku.
        let (mut z, mut b) = na_oknie("pies");
        b.okna = vec![okno(2, 950.0, 130.0, 1250.0), okno(1, 600.0, 500.0, 1700.0)];
        przez(&mut z, &mut b, 0.5);
        z.zacznij(Stan::Idzie { cel: (1700.0, 1024.0), bieg: false, po: Po::Domek }, 20.0);
        let mut zawis = false;
        for _ in 0..6 * 60 {
            krok(&mut z, &mut b, (100.0, 100.0), false);
            zawis |= z.graw.spadek.as_ref().is_some_and(|f| matches!(f.etap, Etap::Zawis));
        }
        assert!(!zawis && (z.y - DOL).abs() < 1.0, "zawis {zawis} {:?}", (z.x, z.y));
    }
    #[test]
    fn spomiedzy_dwoch_wysokich_okien_zeskakuje() {
        for n in 0..8 {
            fastrand::seed(n);
            let (mut z, mut b) = na_oknie(if n % 2 == 0 { "pies" } else { "slon" });
            (z.ust.caly_ekran, z.ust.pytania) = (false, false);
            b.okna = vec![okno(2, 300.0, 130.0, 700.0), okno(3, 1000.0, 130.0, 1400.0), okno(1, 500.0, 500.0, 1200.0)];
            z.zacznij(Stan::Siedzi, 1.0);
            let zszedl = (0..5 * 60 * 60).any(|_| {
                krok(&mut z, &mut b, (100.0, 100.0), false);
                z.y > 900.0
            });
            assert!(zszedl, "{n}: {:?}", (z.x, z.y));
        }
    }
    #[test]
    fn ptak_laduje_na_oknie_nad_soba() {
        for (n, x) in [850.0, 620.0, 1300.0, 300.0].into_iter().enumerate() {
            for id in ["papuga", "sowa"] {
                fastrand::seed(n as u64);
                let (mut z, mut b) = na_oknie(id);
                (z.x, z.y, z.graw.na) = (x, DOL, None);
                b.okna[0] = okno(1, 600.0, 500.0, 1100.0);
                z.zacznij(Stan::Idzie { cel: (850.0, 500.0), bieg: false, po: Po::Nic }, 20.0);
                let wyladowal = (0..20 * 60).any(|_| {
                    krok(&mut z, &mut b, (100.0, 100.0), false);
                    z.graw.na.is_some_and(|n| n.0 == 1) && !z.w_locie && (z.y - 500.0).abs() < 1.0
                });
                assert!(wyladowal, "{id} {x}: {:?}", (z.x, z.y));
            }
        }
    }
    #[test]
    fn okno_pod_sufitem_nie_zawiesza_go_w_powietrzu() {
        // Góry okien w całym paśmie tuż pod sufitem, do samego brzegu ekranu.
        for y0 in (60..120).step_by(4) {
            let (mut z, mut b) = na_oknie("pies");
            b.okna[0] = okno(1, 0.0, 250.0, 1900.0);
            z.y = 250.0;
            przez(&mut z, &mut b, 0.5);
            z.zacznij(Stan::Siedzi, 5.0);
            b.okna.insert(0, okno(2, 500.0, y0 as f32, 1920.0));
            przez(&mut z, &mut b, 6.0);
            let podloga = z.podloga_od((z.x, z.y), f32::MIN).0;
            assert!(z.w_powietrzu() || (z.y - podloga).abs() < 14.0, "góra {y0}: wisi {:?} nad {podloga}", (z.x, z.y));
        }
    }
    #[test]
    fn wyjete_na_wierzch_okno_nie_zrzuca() {
        let (mut z, mut b) = na_oknie("pies");
        przez(&mut z, &mut b, 0.5);
        z.zacznij(Stan::Siedzi, 1e6);
        b.okna.insert(0, okno(2, 700.0, 350.0, 1300.0));
        let mut najnizej = 0.0f32;
        for _ in 0..3 * 60 {
            krok(&mut z, &mut b, (100.0, 100.0), false);
            najnizej = najnizej.max(z.y);
        }
        assert!(najnizej < 515.0 && z.graw.na.is_some_and(|n| n.0 == 2), "{:?} {najnizej}", (z.x, z.y));
    }
    #[test]
    #[ignore]
    fn ile_przeskokow() {
        for id in ["pies", "kot", "slon", "papuga"] {
            for c in [true, false] {
                let w: Vec<_> = (0..12).map(|n| przeskoki(id, c, n)).collect();
                let n = w.len() as f32;
                eprintln!("{id} cały ekran {c}: przeskoki {:.1}, na dół {:.1}, pierwszy po {:.0} s", w.iter().map(|w| w.0).sum::<u32>() as f32 / n, w.iter().map(|w| w.1).sum::<u32>() as f32 / n, w.iter().map(|w| w.2).sum::<f32>() / n);
            }
        }
    }
    #[test]
    fn przeskakuje_z_okna_na_okno_obok() {
        // Obok, wyżej, niżej i po lewej: ani razu nie schodzi na dół.
        for (x0, y0, x1) in [(1230.0, 500.0, 1700.0), (1200.0, 380.0, 1600.0), (1150.0, 640.0, 1600.0), (100.0, 450.0, 480.0)] {
            let (mut z, mut b) = na_oknie("pies");
            b.okna.push(okno(2, x0, y0, x1));
            przez(&mut z, &mut b, 0.5);
            let cel = ((x0 + x1) / 2.0, y0);
            z.zacznij(Stan::Idzie { cel, bieg: false, po: Po::Nic }, 14.0);
            let mut najnizej = 0.0f32;
            for _ in 0..720 {
                krok(&mut z, &mut b, (100.0, 100.0), false);
                najnizej = najnizej.max(z.y);
                if z.graw.na.is_some_and(|n| n.0 == 2) && (z.x - cel.0).abs() < 20.0 {
                    break;
                }
            }
            assert!(z.graw.na.is_some_and(|n| n.0 == 2) && najnizej <= y0.max(500.0) + 12.0, "{x0}: {:?} {najnizej}", (z.x, z.y));
        }
        // Za szeroka przerwa: schodzi i spada.
        let (mut z, mut b) = na_oknie("pies");
        b.okna.push(okno(2, 1650.0, 500.0, 1900.0));
        przez(&mut z, &mut b, 0.5);
        assert!(z.przerwa(2, f32::MAX).is_none() && z.przerwa(1, f32::MAX).is_none());
    }
    #[test]
    fn rzucony_leci_lukiem_i_laduje_na_oknie() {
        let (mut z, mut b) = na_oknie("pies");
        z.chwyc();
        for i in 0..40 {
            krok(&mut z, &mut b, (300.0 + 4.0 * i as f32, 300.0), true);
        }
        for i in 0..6 {
            krok(&mut z, &mut b, (460.0 + 14.0 * i as f32, 300.0 - 14.0 * i as f32), true);
        }
        let (start, mut szczyt) = (z.y, f32::MAX);
        for _ in 0..240 {
            krok(&mut z, &mut b, (540.0, 220.0), false);
            szczyt = szczyt.min(z.y);
        }
        assert!(szczyt < start - 20.0, "nie poleciał w górę");
        assert!((z.y - 500.0).abs() < 1.0 && z.x > 600.0 && z.stan != Stan::Laduje, "{:?} {:?}", (z.x, z.y), z.stan);
    }
    #[test]
    fn ptak_opada_powoli() {
        let (mut z, mut b) = na_oknie("papuga");
        b.okna.clear();
        let mut najszybciej = 0.0f32;
        for _ in 0..400 {
            let y = z.y;
            krok(&mut z, &mut b, (100.0, 100.0), false);
            najszybciej = najszybciej.max(z.y - y);
        }
        assert!(najszybciej < 5.0 && (z.y - DOL).abs() < 1.0, "{najszybciej} {}", z.y);
    }
    #[test]
    fn stoi_na_kresce_a_obok_sciany_spada() {
        let (mut z, _) = na_oknie("pies");
        z.graw.okna.clear();
        z.dodaj_rysunki(vec![(vec![Kreska { p: vec![(700.0, 800.0), (1000.0, 800.0)], kolor: 0 }], None)]);
        assert!((z.podloga_od((850.0, 500.0), f32::MIN).0 - 800.0).abs() < 1.0);
        assert_eq!(z.podloga_od((1100.0, 500.0), f32::MIN).0, DOL);
        z.malowanie.rysunki.clear();
        z.dodaj_rysunki(vec![(vec![Kreska { p: vec![(850.0, 600.0), (850.0, 1000.0)], kolor: 0 }], None)]);
        assert_eq!(z.podloga_od((850.0, 800.0), f32::MIN), (DOL, None), "zaczepia się o ścianę");
        assert!((z.podloga_od((850.0, 400.0), f32::MIN).0 - 600.0).abs() < 4.0, "nie staje na jej czubku");
    }
    #[test]
    fn jedzenie_spada_i_zjada_je_na_dole() {
        let (mut z, mut b) = na_oknie("pies");
        z.kursor = (300.0, 400.0);
        z.daj(z.g.jedzenie[0], None);
        for _ in 0..30 {
            krok(&mut z, &mut b, (300.0, 400.0), false);
        }
        z.rzuc();
        let mut jadl = false;
        for _ in 0..900 {
            krok(&mut z, &mut b, (300.0, 400.0), false);
            jadl |= matches!(z.stan, Stan::Je(_));
            if matches!(z.stan, Stan::Je(_)) {
                assert!((z.y - DOL).abs() < 14.0, "je w powietrzu: {}", z.y);
            }
        }
        assert!(jadl);
    }
    #[test]
    fn kradnie_kursor_z_gory_i_spada_z_nim() {
        let (mut z, mut b) = na_oknie("pies");
        let kursor = (900.0, 200.0);
        z.zacznij(Stan::Idzie { cel: kursor, bieg: true, po: Po::Kursor }, 7.0);
        let (mut mysz, mut zlapal) = (kursor, false);
        for _ in 0..360 {
            krok(&mut z, &mut b, mysz, false);
            mysz = b.kursor.take().unwrap_or(mysz);
            zlapal |= matches!(z.stan, Stan::TrzymaKursor { .. });
        }
        assert!(zlapal && mysz.1 > 380.0, "{zlapal} {mysz:?}");
    }
    /// Żadna zabawa nie zostawia go w powietrzu ani nie wynosi pod sufit, także gdy w trakcie zniknie okno.
    #[test]
    fn w_zabawie_tez_ma_ciezar() {
        for co in [zabawy::CHOWANY, zabawy::PREZENT, zabawy::KUBKI] {
            for n in 0..24u64 {
                fastrand::seed(n);
                let (mut z, mut b) = na_oknie(["pies", "slon", "mysz", "zolw"][n as usize % 4]);
                // Co trzeci zaczyna na samym dole, na pasku zadań.
                let dol = n % 3 == 1;
                (z.x, z.y) = (los(620.0, 1080.0), if dol { DOL } else { 500.0 });
                let sufit = if dol && co != zabawy::CHOWANY { DOL - 90.0 * z.s } else { 500.0 - 330.0 * z.s };
                let kursor = (los(100.0, 1800.0), los(100.0, 1000.0));
                z.kursor = kursor;
                z.zabawa(co);
                let mut wisi = 0;
                for i in 0..60 * 20 {
                    if i == 420 && n % 2 == 0 {
                        b.okna.clear();
                    }
                    krok(&mut z, &mut b, kursor, false);
                    assert!(z.y > sufit || z.stan != Stan::Zabawa, "{co} {n}: za wysoko, {}", z.y);
                    let nad = z.podloga_od((z.x, z.y), f32::MIN).0 - z.y;
                    let w_powietrzu = z.stan != Stan::Zabawa || co != zabawy::CHOWANY;
                    wisi = if w_powietrzu && nad > 41.0 * z.s && !z.spada() && z.graw.skok.is_none() { wisi + 1 } else { 0 };
                    assert!(wisi < 4, "{co} {n} klatka {i}: stoi {nad} nad ziemią, {:?}", z.stan);
                }
            }
        }
    }
    #[test]
    fn laser_nad_glowa_kiedys_sie_konczy() {
        let (mut z, mut b) = na_oknie("pies");
        z.kursor = (850.0, 200.0);
        z.daj(Rzecz::Laser, Some(Zabawa::Kropka));
        for _ in 0..60 * 20 {
            krok(&mut z, &mut b, (850.0, 200.0), false);
        }
        assert!(z.stan != Stan::Laser);
    }
    #[test]
    fn schodzi_na_monitor_pod_spodem() {
        let ekrany = vec![Prostokat { x0: 0.0, y0: 0.0, x1: 1920.0, y1: 1030.0 }, Prostokat { x0: 0.0, y0: 1080.0, x1: 1920.0, y1: 2110.0 }];
        for (skad, dokad) in [(1028.0, 2108.0), (2108.0, 1028.0)] {
            let (mut z, mut b) = na_oknie("pies");
            b.okna.clear();
            (z.ekrany, z.x, z.y) = (ekrany.clone(), 900.0, skad);
            z.zacznij(Stan::Idzie { cel: (1200.0, dokad), bieg: true, po: Po::Nic }, 14.0);
            for _ in 0..60 * 8 {
                z.krok(&Wejscie { dt: 1.0 / 60.0, kursor: (100.0, 100.0), lewy: false, bezczynny: 0.0, ekrany: ekrany.clone() }, &mut b);
                if !matches!(z.stan, Stan::Idzie { .. }) {
                    break;
                }
            }
            assert!((z.y - dokad).abs() < 2.0, "{:?}", (z.x, z.y));
        }
    }
    /// Okno zwężone do zera nie wywraca programu.
    #[test]
    fn okno_bez_szerokosci() {
        let (mut z, mut b) = na_oknie("pies");
        z.x = 601.0;
        b.okna.insert(0, okno(9, 1300.0, 700.0, 1500.0));
        przez(&mut z, &mut b, 0.5);
        b.okna[1].r.x1 = 600.0;
        przez(&mut z, &mut b, 0.5);
    }
    /// Klatki do obejrzenia: `KLATKI=<folder> SCENA=krawedz|kursor|rzut|okno|ciagnie|papuga cargo test klatki_grawitacji -- --ignored`.
    #[test]
    #[ignore]
    fn klatki_grawitacji() {
        use crate::plotno::kolor;
        use tiny_skia::{PixmapPaint, Rect, Transform};
        let (gdzie, scena) = (std::env::var("KLATKI").unwrap(), std::env::var("SCENA").unwrap());
        let gatunek = std::env::var("GATUNEK").unwrap_or("pies".into());
        let (mut z, mut b) = na_oknie(if scena == "papuga" { "papuga" } else { &gatunek });
        b.okna.push(okno(2, 1230.0, 640.0, 1700.0));
        z.ust.gadanie_min = 0;
        let mut mysz = (300.0, 700.0);
        match &*scena {
            "krawedz" => z.zacznij(Stan::Idzie { cel: (1185.0, DOL), bieg: false, po: Po::Nic }, 20.0),
            "kursor" => (z.zacznij(Stan::Idzie { cel: mysz, bieg: true, po: Po::Kursor }, 7.0), mysz = (980.0, 250.0)).1,
            "rzut" => z.chwyc(),
            "zly" | "wisi" | "wciaga" | "odsun" | "rozbieg" | "przysiad" => {
                z.graw.los_na_probe = Some(match &*scena {
                    "zly" => skoki::Los::ZaKrotko,
                    "wisi" => skoki::Los::Brzeg(false),
                    "wciaga" => skoki::Los::Brzeg(true),
                    _ => skoki::Los::Trafi,
                });
                b.okna[1].r = Prostokat { x0: 1300.0, y0: 560.0, x1: 1750.0, y1: 960.0 };
                z.ust.gadanie_min = 5;
                fastrand::seed(std::env::var("ZIARNO").map_or(1, |i| i.parse().unwrap()));
                z.zacznij(Stan::Idzie { cel: (1550.0, 560.0), bieg: false, po: Po::Nic }, 20.0);
                z.x = 1000.0;
            }
            // Skacze z ziemi na okno, a ono się pod nim ugina.
            "ugina" => {
                (z.x, z.y) = (1200.0, DOL);
                b.okna[0].r = Prostokat { x0: 1250.0, y0: 700.0, x1: 1700.0, y1: 980.0 };
                b.okna.truncate(1);
                z.zacznij(Stan::Idzie { cel: (1420.0, 700.0), bieg: false, po: Po::Nic }, 20.0);
            }
            "trzymany" => {
                b.okna.clear();
                z.ust.gadanie_min = 5;
                z.chwyc();
            }
            "obok" => z.zacznij(Stan::Idzie { cel: (1500.0, 640.0), bieg: false, po: Po::Nic }, 20.0),
            "ciagnie" => z.zacznij(Stan::Idzie { cel: z.gdzie_stanac(1230.0, 660.0, 1.0, false), bieg: true, po: Po::Ciagnij(Ciagane::Okno(2, (1230.0, 640.0)), -160.0, false) }, 20.0),
            _ => {}
        }
        for n in 0..std::env::var("ILE").map_or(150, |i| i.parse().unwrap()) {
            for i in 0..2 {
                let k = (n * 2 + i) as f32 / 60.0;
                let mut lewy = false;
                match &*scena {
                    "trzymany" => (lewy, mysz) = (k < 4.0, (700.0, 200.0)),
                    "odsun" if z.graw.skok.is_some() || b.okna[1].r.x0 > 1301.0 => {
                        let x = (b.okna[1].r.x0 + 30.0).min(1500.0);
                        b.ustaw_okno(2, x, 560.0);
                    }
                    "rzut" => (lewy, mysz) = (k < 1.0, (500.0 + 420.0 * k * k, 420.0 - 260.0 * k * k)),
                    "okno" | "papuga" if k > 1.5 => b.minimalizuj(1),
                    "okno" => b.ustaw_okno(1, 600.0 - 90.0 * k, 500.0 - 60.0 * k),
                    _ => {}
                }
                krok(&mut z, &mut b, mysz, lewy);
                mysz = b.kursor.take().unwrap_or(mysz);
            }
            // `KADR=x,y`: wycinek 900×800 w pełnej wielkości, z dymkiem.
            let kadr = std::env::var("KADR").ok().map(|k| k.split_once(',').map(|(x, y)| (x.parse::<f32>().unwrap(), y.parse::<f32>().unwrap())).unwrap());
            let mut pm = if kadr.is_some() { Pixmap::new(900, 800) } else { Pixmap::new(960, 540) }.unwrap();
            pm.fill(kolor(0x9CC4DE, 1.0));
            let t = kadr.map_or(Transform::from_scale(0.5, 0.5), |k| Transform::from_translate(-k.0, -k.1));
            let mut pole = |r: Prostokat, barwa: u32| {
                let mut p = tiny_skia::Paint::default();
                p.set_color(kolor(barwa, 1.0));
                pm.fill_rect(Rect::from_ltrb(r.x0, r.y0, r.x1, r.y1).unwrap(), &p, t, None);
            };
            for o in b.okna.iter().rev() {
                pole(o.r, 0xFFFFFF);
                pole(Prostokat { y1: o.r.y0 + 34.0, ..o.r }, 0xDCE4EC);
            }
            pole(Prostokat { x0: 0.0, y0: 1032.0, x1: 1920.0, y1: 1080.0 }, 0xE8EEF5);
            pole(Prostokat { x0: mysz.0, y0: mysz.1, x1: mysz.0 + 14.0, y1: mysz.1 + 22.0 }, 0x222222);
            pm.draw_pixmap(0, 0, z.klatka().as_ref(), &PixmapPaint { quality: tiny_skia::FilterQuality::Bilinear, ..Default::default() }, t.pre_translate(z.x - (OS + MARG[0]) * z.s, z.y - (ZIEMIA + MARG[1]) * z.s), None);
            if let (Some(d), Some(k)) = (&z.dymek, kadr) {
                let (g, e) = ((z.x + 10.0 * z.s, z.y - (z.czubek() + 5.0) * z.s), z.miejsce_dymka());
                let w = crate::dymek::rysuj(&d.tekst, 1.0, 0.5, None);
                let (w, h) = (w.width() as f32, w.height() as f32);
                let (x, dol) = crate::dymek::miejsce((w, h), g, None, &e, 1.0);
                let b = crate::dymek::rysuj(&d.tekst, 1.0, (g.0 - x) / w, None);
                pm.draw_pixmap(0, 0, b.as_ref(), &PixmapPaint { opacity: (d.wiek / 0.16).min(d.zostalo / 0.2).clamp(0.0, 1.0), ..Default::default() }, Transform::from_translate((x - k.0).round(), (dol - h - k.1).round()), None);
            }
            pm.save_png(format!("{gdzie}/{n:03}.png")).unwrap();
        }
    }
    /// Długie życie: nigdy nie stoi w powietrzu, nie ucieka z ekranu i nie zawiesza się w spadaniu.
    #[test]
    fn nigdy_nie_stoi_w_powietrzu() {
        for (n, g) in gatunki::gotowe().enumerate().step_by(4) {
            let (mut z, mut b) = na_oknie(g.id);
            fastrand::seed(n as u64);
            b.okna = vec![okno(1, 600.0, 500.0, 1100.0), okno(2, 1200.0, 700.0, 1500.0), okno(3, -1500.0, 400.0, -700.0)];
            z.zacznij(Stan::Siedzi, 1.0);
            let (mut wisi, mut leci, mut mysz) = (0.0f32, 0.0f32, (400.0, 400.0));
            for i in 0..60 * 400 {
                if i % 2400 == 0 {
                    let o = fastrand::usize(..b.okna.len());
                    let (id, x) = (b.okna[o].id, los(100.0, 1200.0));
                    b.ustaw_okno(id, x, los(200.0, 800.0));
                }
                krok(&mut z, &mut b, mysz, false);
                mysz = b.kursor.take().unwrap_or((400.0 + 300.0 * (i as f32 * 0.004).sin(), 500.0 + 300.0 * (i as f32 * 0.0021).cos()));
                let nad = z.podloga_od((z.x, z.y), f32::MIN).0 - z.y;
                let skacze = z.graw.skok.is_some() || z.spada() || !z.ma_ciezar() || z.przeszkody.przeskok.is_some();
                wisi = if nad > 12.0 && !skacze { wisi + 1.0 } else { 0.0 };
                leci = if z.spada() { leci + 1.0 } else { 0.0 };
                assert!(wisi < 3.0, "{} krok {i}: stoi {nad} nad ziemią, {:?}", g.id, z.stan);
                assert!(leci < 60.0 * 6.0, "{} krok {i}: spada bez końca, {:?}", g.id, (z.x, z.y));
                assert!(z.ekrany.iter().any(|e| z.x > e.x0 && z.x < e.x1 && z.y > e.y0 && z.y <= e.y1), "{} krok {i}: poza ekranem {:?} {:?}", g.id, (z.x, z.y), z.stan);
            }
        }
    }
}

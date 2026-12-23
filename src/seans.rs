//! Wspólne oglądanie filmów i słuchanie muzyki. Co gra, mówi `media.rs`; tu jest tylko to, co robi zwierzak.
//! Część silnika, jak `zabawy.rs`: gdy nic nie gra, kosztuje kilka porównań na krok.
use super::*;
use crate::{
    media::{Co, Gra, Rytm},
    tyl::{self, Je},
};

/// Ile sekund przerwy znaczy koniec: przy filmie to może być pauza, między piosenkami jest krótka cisza.
fn cierpliwosc(co: Co) -> f32 {
    if co == Co::Film { 14.0 } else { 5.0 }
}
/// Kubełek i popcorn pojawiają się obok zwierzaka, trochę wyżej niż jego głowa; tyle spada kubełek.
const WYSOKO: f32 = 150.0;
/// Kiedy kubełek jest już na ziemi.
const KUBELEK: f32 = 1.35;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Etap {
    Kubelek,
    Sypie,
    Oglada,
    /// Film stanął albo się skończył: odwraca się do nas.
    Czeka,
}
#[derive(Clone, Copy, PartialEq, Debug)]
enum Gest {
    Nic,
    Kes,
    Rzut,
    Zerka,
    Smiech,
    Strach,
    Przechyl,
}
/// Ziarno w locie: skąd, z jaką prędkością i jak długo leci.
struct Lot {
    p: P,
    v: P,
    t: f32,
    czas: f32,
    obrot: f32,
    cel: Cel,
}
#[derive(Clone, Copy, PartialEq)]
enum Cel {
    /// Pyka w powietrzu, wisi mgnienie i wpada do kubełka.
    Kubelek,
    /// Podskakuje w kubełku, potrącone.
    Podskok,
    Pyszczek,
}
const CIAZENIE: f32 = 820.0;
/// Ile sekund ziarno wisi, zanim zacznie spadać.
const WISI: f32 = 0.16;
impl Lot {
    fn nowy(p: P, cel: P, czas: f32, dokad: Cel) -> Self {
        Lot { p, v: ((cel.0 - p.0) / czas, (cel.1 - p.1) / czas - CIAZENIE * czas / 2.0), t: 0.0, czas, obrot: los(0.0, TAU), cel: dokad }
    }
    /// Z powietrza prosto do kubełka.
    fn z_gory() -> Self {
        let (p, cel) = ((tyl::KUBEK_X + los(-17.0, 17.0), los(-12.0, 16.0)), (tyl::KUBEK_X + los(-11.0, 11.0), tyl::BRZEG.1 + 7.0));
        let czas = (2.0 * (cel.1 - p.1) / CIAZENIE).sqrt();
        Lot { t: -WISI, ..Lot::nowy(p, cel, czas, Cel::Kubelek) }
    }
    fn podskok() -> Self {
        let y = tyl::BRZEG.1 + 5.0;
        Lot::nowy((tyl::KUBEK_X + los(-9.0, 9.0), y), (tyl::KUBEK_X + los(-12.0, 12.0), y), los(0.34, 0.46), Cel::Podskok)
    }
    fn gdzie(&self) -> P {
        let t = self.t.max(0.0);
        (self.p.0 + self.v.0 * t, self.p.1 + self.v.1 * t + CIAZENIE * t * t / 2.0)
    }
}
struct Film {
    etap: Etap,
    t: f32,
    od_poczatku: f32,
    /// Wielkość kubełka: rośnie przy pojawieniu, maleje, gdy zwierzak kończy.
    kubek: f32,
    pelny: f32,
    /// Drgnięcie od wpadającego ziarna, 1..0.
    drga: f32,
    /// Z której strony stoi kubełek: -1 = z lewej.
    strona: f32,
    loty: Vec<Lot>,
    do_ziarna: f32,
    gest: Gest,
    ostatni: Gest,
    /// Ten kęs bierze prosto pyszczkiem, nie łapką.
    pyskiem: bool,
    tg: f32,
    do_gestu: f32,
}

#[derive(Default)]
pub struct Seans {
    /// Co gra i w jakim rytmie; ustawia `okna.rs`.
    pub gra: Option<Gra>,
    pub rytm: Option<Rytm>,
    /// Co robimy razem, po odsianiu krótkich przerw.
    co: Option<Co>,
    /// Na prośbę właściciela, także gdy niczego nie wykryto.
    reczny: Option<Co>,
    /// To właściciel kazał zostawić w spokoju.
    pomin: Option<Gra>,
    /// Od kiedy nie słychać tego, co robimy razem.
    brak: f32,
    /// Na prośbę właściciela, ale potem naprawdę coś zagrało.
    bylo: bool,
    /// Od kiedy w piosence nie ma rytmu: podcastu słucha, ale przy nim nie tańczy.
    bez_rytmu: f32,
    nowe: f32,
    proby: u8,
    /// Siada tam, gdzie go postawiono.
    na_miejscu: bool,
    film: Option<Film>,
    od_zerkniecia: f32,
    /// 0 = przodem do nas, 1 = tyłem.
    odwrot: f32,
    /// Ile uderzeń minęło; całkowita wartość = uderzenie.
    takt: f32,
    tempo: f32,
    sila: f32,
    sluchawki: f32,
    /// Ile sekund jeszcze tańczy i ile potem odpoczywa.
    tanczy: f32,
    odpoczywa: f32,
    styl: u8,
    glowa: (f32, f32, f32),
    merda: f32,
    do_napisu: f32,
    /// Numer dymka z przyśpiewką, takt pierwszego słowa i liczba słów.
    spiew: Option<(u32, f32, usize)>,
    tytul: String,
    od_tytulu: f32,
}
impl Seans {
    pub fn co(&self) -> Option<Co> {
        self.co
    }
    pub fn reczny(&self) -> Option<Co> {
        self.reczny
    }
}

/// Bez dopisków w nawiasach i nie dłużej niż mieści dymek.
fn ladny_tytul(t: &str) -> String {
    let (mut wynik, mut glebia) = (String::new(), 0);
    for c in t.chars() {
        match c {
            '(' | '[' | '{' => glebia += 1,
            ')' | ']' | '}' => glebia -= 1,
            _ if glebia <= 0 => wynik.push(c),
            _ => {}
        }
    }
    // „Zespół - Utwór | Gatunek | Wytwórnia”: zostaje człon z zespołem i utworem.
    let t = wynik.split(" | ").find(|x| x.contains(" - ")).unwrap_or(&wynik).split_whitespace().collect::<Vec<_>>().join(" ");
    if t.chars().count() > 46 { format!("{}…", t.chars().take(45).collect::<String>().trim_end()) } else { t }
}
/// Łagodne przejście 0..1 między `a` i `b`.
fn faza(a: f32, b: f32, t: f32) -> f32 {
    let x = ((t - a) / (b - a)).clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

/// Po tylu sekundach bez rytmu to raczej podcast.
const PODCAST: f32 = 30.0;
/// Jeszcze nie tańczył do tej muzyki.
const NOWY: u8 = u8::MAX;

impl Seans {
    /// Zaczyna się film albo muzyka.
    fn od_nowa(&mut self) {
        (self.proby, self.na_miejscu, self.tytul) = (0, false, String::new());
        (self.tanczy, self.odpoczywa, self.do_napisu, self.tempo, self.styl) = (los(25.0, 45.0), 0.0, 7.0, 1.5, NOWY);
        (self.brak, self.nowe, self.bylo, self.bez_rytmu) = (0.0, 0.0, false, 0.0);
    }
}

impl Silnik {
    /// „Obejrzyj ze mną film” i „Posłuchaj ze mną muzyki”; drugie wywołanie kończy.
    pub fn razem(&mut self, co: Co) {
        self.od_uwagi = 0.0;
        let s = &mut self.seans;
        if s.co == Some(co) || s.reczny == Some(co) {
            self.daj_spokoj();
        } else {
            (s.reczny, s.pomin, s.co) = (Some(co), None, Some(co));
            s.od_nowa();
            self.foch = 0.0;
            self.wyjdz_z_domku();
            self.zacznij(Stan::Stoi, 0.1);
        }
    }
    /// Koniec wspólnego oglądania i słuchania, dopóki nie zacznie się coś nowego.
    pub(super) fn daj_spokoj(&mut self) {
        let s = &mut self.seans;
        (s.reczny, s.co, s.pomin) = (None, None, s.gra.clone());
    }
    /// Ktoś przestawił go ręką, więc ogląda z tego miejsca.
    pub(super) fn postawiony(&mut self) {
        self.seans.na_miejscu = true;
    }
    pub(super) fn razem_z_nami(&self, bezczynny: f32) -> bool {
        match self.seans.co {
            Some(Co::Film) => true,
            Some(Co::Muzyka) => bezczynny < 1800.0,
            None => false,
        }
    }

    pub(super) fn krok_seansu(&mut self, dt: f32, sw: &mut dyn Swiat) {
        let s = &mut self.seans;
        if s.gra.is_none() && s.co.is_none() && s.film.is_none() && s.sila < 0.01 && s.sluchawki <= 0.0 {
            s.brak += dt;
            if s.brak > 300.0 {
                s.pomin = None;
            }
            return;
        }
        // „Zostaw” i „Śpij” obowiązują do następnego filmu, a przy piosenkach na całą listę; pauza ich nie odwołuje.
        if let (Some(p), Some(g)) = (&s.pomin, &s.gra) && (p.co != g.co || p.co == Co::Film && p.tytul != g.tytul) {
            s.pomin = None;
        }
        let slychac = s.gra.as_ref().filter(|_| s.pomin.is_none()).map(|g| g.co);
        let przed = s.co;
        // Co robimy razem; krótka przerwa niczego nie kończy.
        let jest = if s.reczny.is_some() { slychac == s.co } else { s.gra.is_some() };
        (s.brak, s.bylo) = (if jest { 0.0 } else { s.brak + dt }, s.bylo || jest);
        s.nowe = if slychac.is_some() && slychac != s.co { s.nowe + dt } else { 0.0 };
        // Reklama w środku listy piosenek nie przerywa tańca.
        if s.reczny.is_none() && s.nowe > if s.co == Some(Co::Muzyka) { 12.0 } else { 1.2 } {
            s.co = slychac;
        }
        // Na prośbę ogląda i słucha także to, czego nie wykryto, ale nie całą noc.
        if s.co.is_some_and(|c| s.brak > if s.reczny.is_some() && !s.bylo { 3.0 * 3600.0 } else { cierpliwosc(c) }) {
            (s.co, s.reczny) = (None, None);
        }
        if s.co != przed {
            s.od_nowa();
        }
        s.od_zerkniecia += dt;

        // Zegar rytmu biegnie równo, a wykryte uderzenia tylko go korygują.
        let slucha = s.co == Some(Co::Muzyka);
        s.bez_rytmu = if s.reczny.is_none() && s.gra.is_some() && s.rytm.is_none() { s.bez_rytmu + dt } else { 0.0 };
        dojdz(&mut s.sila, if !slucha || s.bez_rytmu > PODCAST { 0.0 } else if s.rytm.is_some() { 1.0 } else { 0.55 }, 2.5, dt);
        // Gdy perkusja milknie, trzyma ostatnie tempo.
        if let Some(r) = s.rytm {
            dojdz(&mut s.tempo, r.tempo, 3.0, dt);
        }
        s.takt += dt * s.tempo;
        if let Some(r) = s.rytm {
            let blad = (r.faza - s.takt.fract() + 0.5).rem_euclid(1.0) - 0.5;
            s.takt += blad * (5.0 * dt).min(1.0);
        }
        if s.takt > 6400.0 && s.spiew.is_none() {
            s.takt -= 6400.0;
        }
        s.sluchawki = (s.sluchawki + if slucha { dt / 0.6 } else { -dt / 0.35 }).clamp(0.0, 1.0);
        if s.spiew.is_some_and(|(nr, ..)| self.dymek.as_ref().is_none_or(|d| d.nr != nr)) {
            s.spiew = None;
        }

        // Kubełek znika, gdy zwierzak zajmie się czymś innym.
        if self.stan != Stan::Oglada && let Some(f) = &mut s.film {
            f.kubek -= dt / 0.22;
            f.loty.clear();
            if f.kubek <= 0.0 {
                s.film = None;
            }
        }

        let wolny = matches!(self.stan, Stan::Stoi | Stan::Siedzi | Stan::Smutny | Stan::Spi | Stan::WDomku | Stan::Idzie { po: Po::Nic, .. } | Stan::Tanczy(_)) && self.rzecz.is_none() && self.foch <= 0.0;
        match s.co {
            Some(Co::Film) if wolny => self.idz_na_film(sw),
            Some(Co::Muzyka) if wolny && !self.byl_nieobecny && s.sluchawki >= 1.0 && s.odpoczywa <= 0.0 && s.bez_rytmu <= PODCAST && !matches!(self.stan, Stan::Tanczy(_)) => {
                self.wyjdz_z_domku();
                self.zatancz();
            }
            Some(Co::Muzyka) if !self.byl_nieobecny && (self.stan == Stan::Spi || self.stan == Stan::WDomku && s.sluchawki < 0.1) => {
                self.wyjdz_z_domku();
                self.zacznij(Stan::Siedzi, 1.0);
            }
            _ => {}
        }
        if slucha {
            self.krok_napisow(dt);
        }
    }

    // ---------- Film ----------
    /// Podchodzi pod okno z filmem i siada w rogu, żeby nie zasłaniać środka.
    fn idz_na_film(&mut self, sw: &mut dyn Swiat) {
        self.wyjdz_z_domku();
        let okno = self.seans.gra.as_ref().map(|g| g.okno).filter(|o| *o != 0);
        let r = okno.filter(|_| !self.seans.na_miejscu && self.seans.proby < 2).and_then(|id| sw.okna().into_iter().find(|o| o.id == id)).map(|o| o.r);
        self.seans.proby += 1;
        if let Some(r) = r {
            let x = |u: f32| lerp(r.x0, r.x1, u);
            let cel = self.w_ekranie((if (x(0.2) - self.x).abs() < (x(0.8) - self.x).abs() { x(0.2) } else { x(0.8) }, r.y1 - 8.0 * self.s));
            if odl(cel, (self.x, self.y)) > 60.0 * self.s {
                return self.zacznij(Stan::Idzie { cel, bieg: true, po: Po::Film }, 12.0);
            }
        }
        self.siadaj_do_filmu();
    }
    pub(super) fn siadaj_do_filmu(&mut self) {
        // Popcorn stoi z lewej, chyba że tam kończy się ekran.
        let strona = if self.x - self.ekran_przy((self.x, self.y)).x0 < 112.0 * self.s { 1.0 } else { -1.0 };
        self.v = (0.0, 0.0);
        self.zacznij(Stan::Oglada, f32::MAX);
        self.seans.film = Some(Film {
            etap: Etap::Kubelek,
            t: 0.0,
            od_poczatku: 0.0,
            kubek: 0.0,
            pelny: 0.0,
            drga: 0.0,
            strona,
            loty: vec![],
            do_ziarna: 0.0,
            gest: Gest::Nic,
            ostatni: Gest::Nic,
            pyskiem: false,
            tg: 0.0,
            do_gestu: 1.5,
        });
    }
    /// Głaskanie w trakcie filmu: ogląda się na nas i wraca do oglądania.
    pub(super) fn poglaskany_na_filmie(&mut self) -> bool {
        let Some(f) = self.seans.film.as_mut().filter(|_| self.stan == Stan::Oglada) else { return false };
        if f.etap == Etap::Oglada && f.gest != Gest::Zerka {
            (f.gest, f.tg) = (Gest::Zerka, 0.0);
        }
        for _ in 0..3 {
            self.znak(Znak::Serce, los(80.0, 150.0), 50.0);
        }
        self.zaprzyjaznij(1);
        true
    }

    pub(super) fn krok_ogladania(&mut self, dt: f32, c: &mut Cele) {
        c.siad = 1.0;
        let czas = self.poza.czas;
        c.patrz = ((czas * 0.45).sin() * 0.55, 0.0);
        let (co, brak, reczny) = (self.seans.co, self.seans.brak, self.seans.reczny.is_some());
        let je = self.postac().je_popcorn();
        let os = |x: f32, strona: f32| OS + strona * (x - OS);
        let Some(f) = &mut self.seans.film else { return self.zacznij(Stan::Stoi, 1.0) };
        self.kier = f.strona;
        f.t += dt;
        f.od_poczatku += dt;
        let koniec = co != Some(Co::Film);
        let stop = koniec || !reczny && brak > 1.5;
        let (mut znaki, mut mowi) = (vec![], None);

        // Ziarna w locie.
        let mut wpadly = 0;
        f.loty.retain_mut(|l| {
            l.t += dt;
            wpadly += (l.t >= l.czas && l.cel == Cel::Kubelek) as u32;
            l.t < l.czas
        });
        f.pelny = (f.pelny + wpadly as f32 / 26.0).min(1.0);
        f.drga *= (-11.0 * dt).exp();
        if wpadly > 0 {
            f.drga = 1.0;
            // W pełniejszym kubełku ziarna odbijają się od siebie.
            if fastrand::f32() < 0.75 * f.pelny {
                f.loty.push(Lot::podskok());
            }
        }

        match f.etap {
            Etap::Kubelek => {
                if f.kubek == 0.0 {
                    znaki.extend([(Znak::Gwiazdka, os(tyl::KUBEK_X - 34.0, f.strona), 24.0), (Znak::Gwiazdka, os(tyl::KUBEK_X + 34.0, f.strona), 16.0)]);
                }
                f.kubek = 1.0;
                // Zadziera głowę i śledzi go wzrokiem aż na ziemię.
                c.patrz.0 = 1.0;
                let k = faza(0.4, KUBELEK, f.t);
                self.seans.glowa = (2.0 * k, lerp(-5.0, 2.0, k), lerp(-3.0, 5.0, k));
                if f.t > KUBELEK + 0.3 {
                    (f.etap, f.t, f.do_ziarna) = (Etap::Sypie, 0.0, 0.0);
                }
            }
            Etap::Sypie => {
                f.do_ziarna -= dt;
                let leci = f.loty.iter().filter(|l| l.cel == Cel::Kubelek).count();
                if f.do_ziarna <= 0.0 && f.pelny + leci as f32 / 26.0 < 0.99 {
                    // Jak w garnku: najpierw pyka po jednym, potem sypie się coraz gęściej.
                    f.do_ziarna = lerp(0.34, 0.06, faza(0.0, 1.3, f.t)) * los(0.7, 1.3);
                    f.loty.push(Lot::z_gory());
                }
                c.patrz.0 = 1.0;
                self.seans.glowa = (2.0, 2.0 + 2.5 * f.drga, 5.0);
                if f.pelny >= 0.99 || f.t > 6.0 {
                    // Dymek zasłoniłby spadający popcorn, więc odzywa się dopiero teraz.
                    if f.od_poczatku < 9.0 {
                        mowi = Some("film_start");
                    }
                    (f.etap, f.t, f.do_gestu) = (Etap::Oglada, 0.0, 0.5);
                }
            }
            Etap::Czeka => {
                c.radosc = koniec as u8 as f32;
                if !stop {
                    (f.etap, f.t, f.gest) = (Etap::Oglada, 0.0, Gest::Nic);
                } else if koniec && f.t > 0.5 {
                    let dlugo = f.od_poczatku > 60.0;
                    self.zacznij(Stan::Trik(Trik::Przeciaganie), 1.8);
                    if dlugo {
                        let t = self.ogolne("film_koniec", "");
                        self.mow(t);
                    }
                    return;
                }
            }
            Etap::Oglada => {
                f.tg += dt;
                if f.gest == Gest::Nic {
                    f.do_gestu -= dt;
                    if f.pelny < 0.35 {
                        // Dosypuje się, zanim zobaczy dno.
                        (f.etap, f.t, f.do_ziarna) = (Etap::Sypie, 0.0, 0.0);
                    } else if f.do_gestu <= 0.0 {
                        let pierwszy = f.ostatni == Gest::Nic;
                        // Najczęściej chrupie, a między dwoma kęsami jest najwyżej jeden inny gest.
                        let g = match fastrand::u8(..100) {
                            _ if !matches!(f.ostatni, Gest::Kes | Gest::Rzut) => Gest::Kes,
                            0..48 => Gest::Kes,
                            48..62 if f.ostatni != Gest::Rzut => Gest::Rzut,
                            62..71 => Gest::Zerka,
                            71..82 => Gest::Smiech,
                            82..88 => Gest::Strach,
                            88.. => Gest::Przechyl,
                            _ => Gest::Kes,
                        };
                        (f.gest, f.ostatni, f.tg) = (g, g, 0.0);
                        f.pyskiem = je == Je::Pysk || je == Je::Rozne && !pierwszy && fastrand::u8(..5) == 0;
                    }
                }
                let t = f.tg;
                let mut dl = 1.0;
                match f.gest {
                    Gest::Nic => {}
                    Gest::Kes if f.pyskiem => {
                        // Nurkuje, skubie dwa razy, prostuje się i chrupie.
                        dl = 3.1;
                        let skub = 0.14 * ((t - 0.45) * 13.0).sin().max(0.0) * (t > 0.45 && t < 1.1) as u8 as f32;
                        self.poza.schyla = faza(0.0, 0.42, t) * (1.0 - faza(1.1, 1.5, t)) - skub;
                        c.pysk = if t > 1.3 && t < 2.9 { 0.5 + 0.5 * (t * 15.0).sin() } else { 0.0 };
                    }
                    Gest::Kes => {
                        dl = 3.6;
                        // Sięga, grzebie w popcornie, niesie do pyszczka i chrupie.
                        let grzebie = 0.09 * ((t - 0.5) * 17.0).sin() * (t > 0.5 && t < 0.9) as u8 as f32;
                        self.poza.siega = (faza(0.0, 0.5, t) * (1.0 - faza(1.75, 2.0, t)) - grzebie, faza(0.9, 1.4, t) * (1.0 - faza(1.75, 2.2, t)));
                        for chwila in [0.55, 0.72, 0.88] {
                            if t >= chwila && t - dt < chwila {
                                f.drga = 1.0;
                                f.loty.push(Lot::podskok());
                            }
                        }
                        // Patrzy na kubełek, a potem głowa wychodzi łapce naprzeciw.
                        let (k, m) = (faza(0.0, 0.4, t) * (1.0 - faza(0.9, 1.2, t)), faza(1.1, 1.4, t) * (1.0 - faza(1.8, 2.2, t)));
                        self.seans.glowa = (3.0 * m, 2.0 * k + 5.0 * m, 5.0 * k + 6.0 * m);
                        c.pysk = if t > 1.4 && t < 3.3 { 0.5 + 0.5 * (t * 15.0).sin() } else { 0.0 };
                    }
                    Gest::Rzut => {
                        dl = 2.6;
                        let k = 0.75 * faza(0.0, 0.3, t) * (1.0 - faza(0.38, 0.6, t));
                        if f.pyskiem { self.poza.schyla = k } else { self.poza.siega.0 = k }
                        if t >= 0.4 && t - dt < 0.4 {
                            f.loty.push(Lot::nowy((tyl::BRZEG.0 + 8.0, tyl::BRZEG.1 - 6.0), (112.0, 84.0), 0.95, Cel::Pyszczek));
                        }
                        // Zadziera głowę, łapie i chrupie.
                        self.seans.glowa.1 = -5.0 * faza(0.6, 0.9, t) * (1.0 - faza(1.35, 1.5, t));
                        c.pysk = if t > 1.4 && t < 2.4 { 0.5 + 0.5 * (t * 15.0).sin() } else { 0.0 };
                        c.radosc = (t > 1.4) as u8 as f32;
                    }
                    Gest::Zerka => {
                        dl = 2.4;
                        // Pogłaskany w połowie innego gestu ląduje i odkłada łapkę.
                        self.uklad = Uklad::default();
                        dojdz(&mut self.poza.siega.0, 0.0, 14.0, dt);
                        dojdz(&mut self.poza.siega.1, 0.0, 14.0, dt);
                        dojdz(&mut self.poza.schyla, 0.0, 14.0, dt);
                        c.radosc = (t > 0.9) as u8 as f32;
                        c.patrz = (0.0, 0.1);
                        if t >= 0.4 && t - dt < 0.4 && self.seans.od_zerkniecia > 150.0 {
                            self.seans.od_zerkniecia = 0.0;
                            mowi = Some("film_zerka");
                        }
                    }
                    Gest::Smiech => {
                        dl = 1.9;
                        let k = faza(0.0, 0.2, t) * (1.0 - faza(1.4, 1.9, t));
                        let h = (t * 17.0).sin();
                        self.uklad = Uklad { sy: 1.0 + 0.045 * h * k, sx: 1.0 - 0.03 * h * k, ..Default::default() };
                        self.seans.glowa = (0.0, 4.0 * h * k, 4.0 * (t * 5.0).sin() * k);
                        c.radosc = 1.0;
                    }
                    Gest::Strach => {
                        dl = 2.0;
                        // Podskok, a potem kuli się i drży.
                        let skok = ((t - 0.05) / 0.3).clamp(0.0, 1.0);
                        let kuli = faza(0.3, 0.45, t) * (1.0 - faza(1.4, 1.9, t));
                        self.uklad = Uklad { lot: 22.0 * (skok * PI).sin(), dx: 1.3 * (t * 55.0).sin() * kuli, sy: 1.0 - 0.07 * kuli, ..Default::default() };
                        self.seans.glowa.1 = 9.0 * kuli;
                    }
                    Gest::Przechyl => {
                        dl = 2.2;
                        self.seans.glowa.2 = 13.0 * faza(0.0, 0.35, t) * (1.0 - faza(1.7, 2.1, t));
                    }
                }
                if f.gest != Gest::Nic && t > dl {
                    if matches!(f.gest, Gest::Kes | Gest::Rzut) {
                        f.pelny -= if f.gest == Gest::Kes { 0.1 } else { 0.03 };
                    }
                    f.gest = Gest::Nic;
                    f.do_gestu = los(0.8, 3.0);
                }
                if stop && f.gest == Gest::Nic {
                    (f.etap, f.t) = (Etap::Czeka, 0.0);
                }
            }
        }
        // Kubełek i popcorn doczekają końca, nawet gdy film stanął w połowie.
        if koniec && f.etap != Etap::Oglada && f.etap != Etap::Czeka {
            (f.etap, f.t) = (Etap::Czeka, 0.0);
        }
        for (z, x, y) in znaki {
            self.znak(z, x, y);
        }
        if let Some(sekcja) = mowi {
            let t = self.ogolne(sekcja, "");
            self.mow(t);
        }
    }

    // ---------- Muzyka ----------
    /// Następny krok taneczny, zawsze inny niż poprzedni.
    fn zatancz(&mut self) {
        let wlasny = self.postac().ruch_tanca(0.0, &mut Poza::default()).is_some();
        let przed = self.seans.styl;
        let styl = loop {
            // Zaczyna od własnego tańca gatunku i wraca do niego co drugi, trzeci krok.
            let n = if wlasny && (przed == NOWY || fastrand::f32() < 0.75) { 7 } else { fastrand::u8(..7) };
            if n != przed {
                break n;
            }
        };
        self.seans.styl = styl;
        let taktow = if matches!(styl, 5 | 7) { 16.0 } else { 8.0 };
        self.zacznij(Stan::Tanczy(styl), taktow / self.seans.tempo.max(0.8));
    }
    /// Przy muzyce zwykle dalej tańczy; false = teraz robi coś innego.
    pub(super) fn dalej_tanczy(&mut self) -> bool {
        let s = &mut self.seans;
        if s.co != Some(Co::Muzyka) || s.sluchawki < 1.0 || s.odpoczywa > 0.0 || s.bez_rytmu > PODCAST {
            return false;
        }
        if s.tanczy <= 0.0 {
            // Chwila przerwy: łazi po ekranie w słuchawkach i tylko kiwa głową.
            (s.tanczy, s.odpoczywa) = (los(30.0, 60.0), los(6.0, 14.0));
            return false;
        }
        self.zatancz();
        true
    }
    pub(super) fn krok_tanca(&mut self, styl: u8, dt: f32, c: &mut Cele) {
        let k = self.postac();
        let s = &mut self.seans;
        s.tanczy -= dt;
        if s.co != Some(Co::Muzyka) {
            return self.zacznij(Stan::Siedzi, 2.0);
        }
        let m = s.sila;
        // Poza dochodzi do celu z małym opóźnieniem, więc ruch zaczyna się odrobinę przed uderzeniem.
        let b = s.takt + 0.05 * s.tempo;
        let (bum, bok) = (bum(b), na_boki(b));
        let mut u = Uklad::default();
        c.patrz = (0.1, 0.0);
        match styl {
            0 => {
                c.siad = 1.0;
                s.glowa = (0.0, 8.0 * bum * m, 3.0 * bok * m);
                s.merda = 14.0 * bok * m;
                u.sy = 1.0 - 0.02 * bum * m;
            }
            1 => {
                (c.siad, c.radosc) = (1.0, 1.0);
                (u.obrot, u.dx) = (5.5 * bok * m, 4.0 * bok * m);
                s.glowa = (2.0 * bok * m, 0.0, 8.0 * bok * m);
                s.merda = -20.0 * bok * m;
            }
            2 => {
                c.radosc = 0.6;
                u.lot = 17.0 * (1.0 - bum) * m;
                (u.sx, u.sy) = (1.0 + 0.06 * bum * bum * m, 1.0 - 0.07 * bum * bum * m);
                s.glowa = (0.0, 3.0 * bum * m, 0.0);
                s.merda = 22.0 * bok * m;
            }
            3 => {
                // Dwa kroki w prawo, dwa w lewo.
                let f = b * PI / 2.0;
                u.dx = 17.0 * f.sin() * m;
                (u.lot, u.obrot) = (5.0 * (1.0 - bum) * m, 4.0 * f.cos() * m);
                (c.ruch, c.radosc) = (0.8 * m, 0.0);
                self.poza.krok = (b * 0.5).rem_euclid(1.0);
                s.glowa = (0.0, 2.0 * bum * m, -5.0 * f.cos() * m);
                s.merda = 16.0 * bok * m;
            }
            4 => {
                (c.slupek, c.radosc) = (1.0, 1.0);
                c.lapki = (0.5 + 0.5 * bok * m, 0.5 - 0.5 * bok * m);
                (u.obrot, u.lot) = (3.5 * bok * m, 4.0 * (1.0 - bum) * m);
                s.glowa = (0.0, 2.0 * bum * m, 6.0 * bok * m);
                s.merda = 14.0 * bok * m;
            }
            5 => {
                // Wczuwa się: oczy zamknięte, wolne kołysanie co dwa uderzenia.
                let f = (b * PI / 2.0).sin();
                (c.siad, c.mrug) = (1.0, 1.0);
                (u.obrot, u.dx) = (4.0 * f * m, 5.0 * f * m);
                s.glowa = (3.0 * f * m, 2.0 * bum * m, 9.0 * f * m);
                s.merda = 9.0 * f * m;
            }
            6 => {
                // Obraca się z podskokiem co dwa uderzenia.
                self.kier = if (b / 2.0).rem_euclid(2.0) < 1.0 { 1.0 } else { -1.0 };
                (u.lot, c.radosc) = (11.0 * (1.0 - bum) * m, 0.6);
                s.glowa = (0.0, 4.0 * bum * m, 3.0 * bok * m);
                s.merda = 18.0 * bok * m;
            }
            _ => {
                let mut z = Poza { czas: self.poza.czas, ..Default::default() };
                if let Some(w) = k.ruch_tanca(b, &mut z) {
                    u = w;
                    u.dx *= self.przod.signum();
                    u.obrot *= self.przod.signum();
                }
                if z.krok > 0.0 {
                    self.poza.krok = z.krok;
                }
                (s.glowa, s.merda) = (z.glowa, z.merda);
                *c = Cele { siad: z.siad, sen: z.sen, ruch: z.ruch, radosc: z.radosc, zlosc: z.zlosc, pysk: z.pysk, patrz: z.patrz, slupek: z.slupek, lapki: z.lapki, mrug: z.mrug, ..Default::default() };
            }
        }
        self.uklad = u;
        if fastrand::f32() < dt * 0.9 {
            self.znak(Znak::Nuta, if fastrand::bool() { los(30.0, 55.0) } else { los(185.0, 210.0) }, 55.0);
        }
    }

    /// Tytuł nowej piosenki, a potem co jakiś czas własna przyśpiewka: same napisy, bez głosu.
    fn krok_napisow(&mut self, dt: f32) {
        let s = &mut self.seans;
        s.odpoczywa -= dt;
        s.od_tytulu += dt;
        s.do_napisu -= dt;
        if !self.ust.napisy || s.sluchawki < 1.0 || s.bez_rytmu > PODCAST || self.stan == Stan::WDomku || self.dymek.is_some() {
            return;
        }
        let tytul = match &s.gra {
            // Reklama między piosenkami nie jest nową piosenką.
            Some(g) if g.co == Co::Film => s.tytul.clone(),
            Some(g) => ladny_tytul(&g.tytul),
            None => String::new(),
        };
        if tytul != s.tytul {
            // Przeskakiwanie po piosenkach: odzywa się dopiero przy tej, która została.
            if s.od_tytulu > 2.5 {
                (s.tytul, s.do_napisu) = (tytul.clone(), s.do_napisu.max(9.0));
                if !tytul.is_empty() {
                    let t = self.ogolne("muzyka_start", "").replace("{tytul}", &tytul);
                    self.mow(t);
                }
            }
            return;
        }
        s.od_tytulu = 0.0;
        if s.do_napisu > 0.0 || self.foch > 0.0 {
            return;
        }
        s.do_napisu = los(20.0, 42.0);
        let przed = self.nr_dymka;
        self.powiedz("spiew");
        if self.nr_dymka == przed {
            return;
        }
        let (takt, tempo) = (self.seans.takt.ceil() + 1.0, self.seans.tempo.max(0.8));
        let Some(d) = &mut self.dymek else { return };
        let slow = d.tekst.split_whitespace().count();
        d.zostalo = (slow as f32 + 4.0) / tempo;
        self.seans.spiew = Some((d.nr, takt, slow));
    }
    /// Przyśpiewka na ekranie: ile słów już wybrzmiało. `None` = zwykły dymek.
    pub fn wybrzmialo(&self) -> Option<usize> {
        let (_, takt, slow) = self.seans.spiew?;
        Some(((self.seans.takt - takt).floor() + 1.0).clamp(0.0, slow as f32) as usize)
    }

    /// Obrót do ekranu, słuchawki i ruch głowy; woła `krok_pozy`.
    pub(super) fn poza_seansu(&mut self, dt: f32) {
        let s = &mut self.seans;
        let tylem = self.stan == Stan::Oglada && s.film.as_ref().is_some_and(|f| f.etap != Etap::Czeka && !(f.gest == Gest::Zerka && f.tg < 2.0));
        s.odwrot += (tylem as u8 as f32 - s.odwrot).clamp(-4.5 * dt, 4.5 * dt);
        let z = &mut self.poza;
        z.tyl = (s.odwrot > 0.5) as u8 as f32;
        z.sluchawki = faza(0.0, 1.0, s.sluchawki);
        if self.stan != Stan::Oglada {
            dojdz(&mut z.siega.0, 0.0, 14.0, dt);
            dojdz(&mut z.siega.1, 0.0, 14.0, dt);
            dojdz(&mut z.schyla, 0.0, 14.0, dt);
        }
        // Poza tańcem też kiwa się do muzyki.
        if s.sila > 0.01 && !matches!(self.stan, Stan::Tanczy(_)) {
            let m = s.sila * match self.stan {
                Stan::Stoi | Stan::Siedzi => 1.0,
                Stan::Idzie { .. } => 0.5,
                _ => 0.0,
            };
            let b = s.takt + 0.05 * s.tempo;
            s.glowa = (0.0, 8.0 * bum(b) * m, 6.0 * na_boki(b) * m);
            s.merda = 14.0 * na_boki(b) * m;
        }
        for (q, cel) in [(&mut z.glowa.0, s.glowa.0), (&mut z.glowa.1, s.glowa.1), (&mut z.glowa.2, s.glowa.2), (&mut z.merda, s.merda)] {
            dojdz(q, cel, 20.0, dt);
        }
        (s.glowa, s.merda) = ((0.0, 0.0, 0.0), 0.0);
    }
    /// O ile zwęża się w połowie obrotu.
    pub(super) fn zwrot(&self) -> f32 {
        (self.seans.odwrot * PI).cos().abs().max(0.35)
    }

    pub(super) fn os_kubelka(&self) -> f32 {
        OS + self.seans.film.as_ref().map_or(1.0, |f| f.strona) * (tyl::KUBEK_X + 2.0 - OS)
    }
    pub(super) fn rysuj_seans(&self, p: &mut Plotno, przed: bool) {
        let Some(f) = &self.seans.film else { return };
        p.grupa(|p| {
            p.skaluj(f.strona, 1.0, OS, 0.0);
            // Wnętrze jest za zwierzakiem, ścianka przed nim: łapka, pyszczek i ziarna trafiają do środka.
            if !przed {
                self.kubelek(p, f, |p| tyl::kubelek_wnetrze(p, f.pelny));
            }
            for l in &f.loty {
                // Spadające do pyszczka znika za głową, reszta leci z przodu.
                let za = l.cel == Cel::Pyszczek && l.t > l.czas * 0.5;
                if za != przed {
                    let (x, y) = l.gdzie();
                    // Pyknięcie: rośnie trochę ponad miarę i wraca.
                    let k = if l.cel == Cel::Kubelek { ((l.t + WISI) / WISI).clamp(0.0, 1.0) } else { 1.0 };
                    tyl::ziarno(p, x, y, 6.8 * k * (1.0 + 0.5 * (k * PI).sin()), l.obrot + l.t.max(0.0) * 6.0);
                }
            }
            if przed {
                self.kubelek(p, f, tyl::kubelek_przod);
            }
        });
    }
    /// Układ kubełka: pojawia się w powietrzu, kołysze, spada prosto na ziemię i się ugina.
    fn kubelek(&self, p: &mut Plotno, f: &Film, rysuj: impl Fn(&mut Plotno)) {
        const X: f32 = tyl::KUBEK_X;
        p.grupa(|p| {
            let t = if f.etap == Etap::Kubelek { f.t } else { 9.0 };
            let k = ((t - 0.45) / (KUBELEK - 0.45)).clamp(0.0, 1.0);
            let po = t - KUBELEK;
            let odbicie = if po > 0.0 { 7.0 * (po / 0.2 * PI).sin().max(0.0) * (po < 0.2) as u8 as f32 } else { 0.0 };
            p.przesun(0.0, -WYSOKO * (1.0 - k * k) - odbicie);
            let ugina = 0.035 * f.drga + if po > 0.0 { 0.17 * (-9.0 * po).exp() * (po * 24.0).cos() } else { 0.0 };
            p.skaluj(1.0 + ugina, 1.0 - ugina, X, 209.0);
            p.obroc((t * 7.0).sin() * 8.0 * (1.0 - k), X, 185.0);
            let w = f.kubek * if t < 0.3 { faza(0.0, 0.2, t) * (1.0 + 0.2 * (t / 0.3 * PI).sin()) } else { 1.0 };
            p.skaluj(w, w, X, if t < 1.0 { 185.0 } else { 209.0 });
            rysuj(p);
        });
    }
    pub(super) fn cien_kubelka(&self) -> f32 {
        self.seans.film.as_ref().map_or(0.0, |f| if f.etap == Etap::Kubelek { faza(0.6, KUBELEK, f.t) } else { f.kubek.max(0.0) })
    }
    /// Między gestami wystarczy mniej klatek.
    pub(super) fn tempo_seansu(&self) -> f32 {
        if self.seans.film.as_ref().is_some_and(|f| f.etap == Etap::Oglada && f.gest == Gest::Nic && f.tg > 0.4 && f.loty.is_empty()) { 0.05 } else { 0.025 }
    }
}

#[cfg(test)]
mod testy {
    use super::super::testy::*;
    use super::*;
    fn gra(co: Co, tytul: &str) -> Option<Gra> {
        Some(Gra { co, tytul: tytul.into(), wykonawca: String::new(), okno: 0 })
    }

    #[test]
    fn oglada_je_popcorn_i_konczy() {
        let (mut z, mut sw) = (silnik(), Atrapa::default());
        z.seans.gra = gra(Co::Film, "Film o psach");
        przez(&mut z, &mut sw, 3.0, (0.0, 0.0));
        assert_eq!(z.stan, Stan::Oglada);
        przez(&mut z, &mut sw, 5.0, (0.0, 0.0));
        assert!(z.poza.tyl > 0.5 && z.seans.film.as_ref().unwrap().pelny > 0.5);
        // Krótka przerwa to pauza, a długa to koniec.
        z.seans.gra = None;
        przez(&mut z, &mut sw, 9.0, (0.0, 0.0));
        assert!(z.stan == Stan::Oglada && z.poza.tyl < 0.5);
        przez(&mut z, &mut sw, 9.0, (0.0, 0.0));
        assert!(z.stan != Stan::Oglada && z.seans.film.is_none());
    }
    /// Popcorn spada obok głowy, a łapka sięga po niego co kilka, najwyżej kilkanaście sekund.
    #[test]
    fn popcorn_spada_obok_a_lapka_po_niego_siega() {
        let (mut z, mut sw) = (silnik(), Atrapa::default());
        z.seans.gra = gra(Co::Film, "Film");
        let (mut kesy, mut przerwa, mut najdluzsza, mut w_gorze, mut spadlo) = (0, 0.0f32, 0.0f32, false, 0);
        for i in 0..150 * 60 {
            przez(&mut z, &mut sw, 1.0 / 60.0, (0.0, 0.0));
            let Some(f) = &z.seans.film else { continue };
            assert_eq!(f.strona, -1.0);
            for l in f.loty.iter().filter(|l| l.cel == Cel::Kubelek) {
                assert!((l.gdzie().0 - tyl::KUBEK_X).abs() < 20.0);
                spadlo += 1;
            }
            let siega = z.poza.siega.1 > 0.5;
            kesy += (siega && !w_gorze) as u32;
            przerwa = if siega { 0.0 } else { przerwa + 1.0 / 60.0 };
            if i > 15 * 60 {
                najdluzsza = najdluzsza.max(przerwa);
            }
            w_gorze = siega;
        }
        assert!(spadlo > 100 && (9..=26).contains(&kesy) && najdluzsza < 20.0, "{spadlo} {kesy} {najdluzsza}");
        // Przy lewym brzegu ekranu kubełek by się nie zmieścił, więc staje z prawej.
        z.x = -1920.0 + 60.0 * z.s;
        z.siadaj_do_filmu();
        assert_eq!(z.seans.film.as_ref().unwrap().strona, 1.0);
    }
    #[test]
    fn tanczy_w_rytm_i_nuci() {
        let (mut z, mut sw) = (silnik(), Atrapa::default());
        z.seans.gra = gra(Co::Muzyka, "Piosenka (Official Video)");
        let mut style = std::collections::HashSet::new();
        let (mut napis, mut faza) = (0, 0.0f32);
        for _ in 0..90 * 60 {
            faza = (faza + 2.0 / 60.0).fract();
            z.seans.rytm = Some(Rytm { tempo: 2.0, faza });
            przez(&mut z, &mut sw, 1.0 / 60.0, (0.0, 0.0));
            if let Stan::Tanczy(n) = z.stan {
                style.insert(n);
            }
            napis = napis.max(z.wybrzmialo().unwrap_or(0));
        }
        assert!(style.len() >= 4, "{style:?}");
        assert!(napis >= 2, "nie nuci");
        let blad = (z.seans.takt.fract() - faza + 0.5).rem_euclid(1.0) - 0.5;
        assert!(blad.abs() < 0.08, "{blad}");
        z.seans.gra = None;
        z.seans.rytm = None;
        przez(&mut z, &mut sw, 8.0, (0.0, 0.0));
        assert!(z.poza.sluchawki == 0.0 && !matches!(z.stan, Stan::Tanczy(_)));
    }
    #[test]
    fn na_prosbe_tanczy_a_potem_daje_spokoj() {
        let (mut z, mut sw) = (silnik(), Atrapa::default());
        // Niczego nie wykryto, a i tak się rusza.
        z.razem(Co::Muzyka);
        przez(&mut z, &mut sw, 6.0, (0.0, 0.0));
        assert!(matches!(z.stan, Stan::Tanczy(_)) && z.seans.takt > 4.0, "{:?} {}", z.stan, z.seans.takt);
        // „Śpij” działa także wtedy, gdy gra muzyka, i przetrzymuje pauzę.
        z.seans.gra = gra(Co::Muzyka, "Piosenka");
        z.spij();
        przez(&mut z, &mut sw, 5.0, (0.0, 0.0));
        z.seans.gra = None;
        przez(&mut z, &mut sw, 2.0, (0.0, 0.0));
        z.seans.gra = gra(Co::Muzyka, "Piosenka");
        przez(&mut z, &mut sw, 5.0, (0.0, 0.0));
        assert!(z.stan == Stan::Spi && z.seans.co.is_none());
        // Następna piosenka z listy też go nie budzi, dopiero po dłuższej ciszy.
        z.seans.gra = gra(Co::Muzyka, "Następna");
        przez(&mut z, &mut sw, 5.0, (0.0, 0.0));
        assert!(z.seans.co.is_none());
        z.seans.gra = None;
        przez(&mut z, &mut sw, 301.0, (0.0, 0.0));
        z.seans.gra = gra(Co::Muzyka, "Wieczorem");
        przez(&mut z, &mut sw, 5.0, (0.0, 0.0));
        assert!(z.seans.co == Some(Co::Muzyka));
        // Krótka reklama nie zamienia tańca na popcorn, a prawdziwy film tak.
        let tytul = z.seans.tytul.clone();
        z.seans.gra = gra(Co::Film, "Reklama");
        przez(&mut z, &mut sw, 8.0, (0.0, 0.0));
        assert!(z.seans.co == Some(Co::Muzyka) && z.seans.tytul == tytul);
        przez(&mut z, &mut sw, 8.0, (0.0, 0.0));
        assert!(z.seans.co == Some(Co::Film));
    }
    /// Koncert wykryty jako film: rytmu nikt nie mierzy, a na prośbę i tak tańczy.
    #[test]
    fn na_prosbe_tanczy_takze_przy_filmie() {
        let (mut z, mut sw) = (silnik(), Atrapa::default());
        z.seans.gra = gra(Co::Film, "Koncert");
        z.razem(Co::Muzyka);
        przez(&mut z, &mut sw, 45.0, (0.0, 0.0));
        assert!(z.seans.sila > 0.4 && z.seans.co == Some(Co::Muzyka));
    }
    #[test]
    fn film_na_prosbe_konczy_sie_z_filmem() {
        let (mut z, mut sw) = (silnik(), Atrapa::default());
        z.razem(Co::Film);
        przez(&mut z, &mut sw, 20.0, (0.0, 0.0));
        assert_eq!(z.stan, Stan::Oglada);
        z.seans.gra = gra(Co::Film, "Film");
        przez(&mut z, &mut sw, 3.0, (0.0, 0.0));
        z.seans.gra = None;
        przez(&mut z, &mut sw, 20.0, (0.0, 0.0));
        assert!(z.seans.reczny.is_none() && z.stan != Stan::Oglada);
    }
    #[test]
    fn bez_nikogo_przy_komputerze_idzie_spac() {
        let (mut z, mut sw) = (silnik(), Atrapa::default());
        z.seans.gra = gra(Co::Muzyka, "Lista na całą noc");
        let mut tanczyl = 0;
        for i in 0..240 * 60 {
            z.seans.rytm = Some(Rytm { tempo: 2.0, faza: (i as f32 / 30.0).fract() });
            z.krok(&Wejscie { dt: 1.0 / 60.0, kursor: (0.0, 0.0), lewy: false, bezczynny: 3000.0, ekrany: EKRANY.to_vec() }, &mut sw);
            tanczyl += (i > 150 * 60 && matches!(z.stan, Stan::Tanczy(_))) as u32;
        }
        assert!(tanczyl == 0 && matches!(z.stan, Stan::Spi | Stan::WDomku), "{tanczyl} {:?}", z.stan);
    }
    #[test]
    fn piosenka_budzi_go_choc_nikt_nie_rusza_mysza() {
        let (mut z, mut sw) = (silnik(), Atrapa::default());
        let mut krok = |z: &mut Silnik, sek: u32| {
            for _ in 0..sek * 60 {
                z.krok(&Wejscie { dt: 1.0 / 60.0, kursor: (0.0, 0.0), lewy: false, bezczynny: 400.0, ekrany: EKRANY.to_vec() }, &mut sw);
            }
        };
        krok(&mut z, 40);
        assert!(z.byl_nieobecny);
        z.seans.gra = gra(Co::Muzyka, "Piosenka");
        krok(&mut z, 15);
        assert!(!z.byl_nieobecny && matches!(z.stan, Stan::Tanczy(_)), "{:?}", z.stan);
    }
    #[test]
    fn przy_podcascie_nie_tanczy() {
        let (mut z, mut sw) = (silnik(), Atrapa::default());
        z.seans.gra = gra(Co::Muzyka, "Rozmowa o psach");
        przez(&mut z, &mut sw, 60.0, (0.0, 0.0));
        assert!(!matches!(z.stan, Stan::Tanczy(_)) && z.poza.sluchawki > 0.9);
    }
    #[test]
    fn tytul_bez_dopiskow() {
        assert_eq!(ladny_tytul("Zespół - Utwór (Official Video) [4K]"), "Zespół - Utwór");
        assert_eq!(ladny_tytul("Zespół - Utwór | Pop | Wytwórnia"), "Zespół - Utwór");
        assert_eq!(ladny_tytul(&"a".repeat(80)).chars().count(), 46);
    }
}

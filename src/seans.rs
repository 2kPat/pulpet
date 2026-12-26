//! Wspólne oglądanie filmów i słuchanie muzyki. Co gra, mówi `media.rs`; tu jest tylko to, co robi zwierzak.
//! Część silnika, jak `zabawy.rs`: gdy nic nie gra, kosztuje kilka porównań na krok.
use super::*;
use crate::{
    media::{Co, Gra, Rytm},
    slowa::{self, Slowa},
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
    /// Pusty kubek: trzepie nim do góry dnem, czasem wypada ostatnie ziarno.
    Trzepie,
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
    /// Ostatnie ziarno, wytrzepane z kubka.
    Ziemia,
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
/// O ile dalej odstawia wytrzepany kubek.
const ODSTAWIA: f32 = 34.0;
/// Kiedy wypada ostatnie ziarno i kiedy zwierzak je podnosi.
const WYPADA: f32 = 3.05;
const PODNOSI: f32 = 4.75;
/// Tu ląduje.
const OKRUCH: P = (186.0, 202.0);
/// Kubek w czasie trzepania: przesunięcie i obrót w stopniach.
fn trzepanie(t: f32) -> (f32, f32, f32) {
    let odstawia = faza(3.55, 4.1, t);
    let gora = faza(0.75, 1.3, t) * (1.0 - odstawia);
    let seria = |a: f32, b: f32, sila: f32| if t > a && t < b { sila * ((t - a) / (b - a) * PI).sin() * ((t - a) * TAU * 5.0).sin() } else { 0.0 };
    let w = seria(1.4, 2.2, 9.0) + seria(2.55, 3.4, 14.0);
    (ODSTAWIA * odstawia - 2.0 * gora, -86.0 * gora - w, 168.0 * gora + w)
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
    /// Już próbował wytrzepać resztki; teraz czeka na nową porcję.
    wytrzepany: bool,
    wypadnie: bool,
    /// O ile dalej stoi odstawiony kubek.
    dalej: f32,
    /// Ile sekund leży na ziemi ostatnie ziarno.
    okruch: Option<f32>,
    /// Patrzy na nas przez ramię.
    do_nas: bool,
    gada: bool,
    /// Mówi o smutnym filmie, więc i mina jest smutna.
    smutno: bool,
    /// Tyle sekund czeka na odpowiedź na swoje pytanie.
    pyta: f32,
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

/// O tyle przed śpiewem są zwykle wpisane czasy w bazie słów (zmierzone na 13 piosenkach).
const ZA_WCZESNIE: f32 = 0.2;

#[derive(Default)]
pub struct Seans {
    /// Co gra i w jakim rytmie; ustawia `okna.rs`.
    pub gra: Option<Gra>,
    pub rytm: Option<Rytm>,
    /// Prawdziwe słowa tej piosenki i jej sekunda; też ustawia `okna.rs`.
    pub slowa: Option<Slowa>,
    pub sekunda: Option<f32>,
    /// Gdy słuchają dwa zwierzaki: 0 śpiewa linijki parzyste, 1 nieparzyste.
    pub glos: Option<usize>,
    /// Sam nic nie mówi o tym, co ogląda; robi to za niego ktoś inny.
    pub bez_uwag: bool,
    /// Ogląda mecz, a do piosenki tylko zakłada słuchawki i pokazuje jej prawdziwe słowa; niczego o niej nie mówi.
    pub podspiewuje: bool,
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
    pub(super) na_miejscu: bool,
    film: Option<Film>,
    od_zerkniecia: f32,
    /// Co było słychać ostatnio, także w czasie pauzy.
    ostatnia: Option<Gra>,
    /// 0 = przodem do nas, 1 = tyłem.
    odwrot: f32,
    obejrzy: f32,
    /// Ile uderzeń minęło; całkowita wartość = uderzenie.
    takt: f32,
    tempo: f32,
    sila: f32,
    sluchawki: f32,
    /// Ile sekund jeszcze tańczy i ile potem odpoczywa.
    tanczy: f32,
    odpoczywa: f32,
    styl: u8,
    pub(super) glowa: (f32, f32, f32),
    pub(super) merda: f32,
    do_napisu: f32,
    /// Numer dymka z przyśpiewką, takt pierwszego słowa i liczba słów.
    spiew: Option<(u32, f32, usize)>,
    tytul: String,
    od_tytulu: f32,
    /// Ta sama sekunda bez drobnych cofnięć zegara.
    gdzie: f32,
    /// Ile słów bieżącej linijki już wybrzmiało i czy jeszcze trwa śpiew.
    linijka: (usize, bool),
    /// Ktoś kliknął dymek ze słowami: do końca tej piosenki ich nie pokazuje.
    /// Tytuł, przy którym ktoś zamknął dymek ze słowami.
    bez_slow: String,
    /// Leci coś smutnego i za ile sekund sprawdzić to jeszcze raz.
    smutna: bool,
    do_oceny: f32,
    /// Ile napisów było przy tej piosence.
    napisow: u8,
}
impl Seans {
    pub fn co(&self) -> Option<Co> {
        self.co
    }
    pub fn reczny(&self) -> Option<Co> {
        self.reczny
    }
    fn slucha(&self) -> bool {
        self.co == Some(Co::Muzyka) || self.podspiewuje && self.gra.as_ref().is_some_and(|g| g.co == Co::Muzyka)
    }
    /// Słuchawki założone na prośbę grają też wtedy, gdy żadnej muzyki jeszcze nie wykryto.
    fn ucichlo(&self) -> bool {
        self.gra.is_none() && (self.reczny.is_none() || self.bylo)
    }
}

/// Od tego numeru w górę są dymki z linijkami piosenki; zwykłe nigdy tu nie dojdą.
const SLOWA: u32 = 1 << 31;
/// Tyle sekund po ostatniej linijce znika dymek.
const GASNIE: f32 = 0.4;
impl Dymek {
    /// Linijka prawdziwej piosenki, a nie odzywka zwierzaka.
    pub fn slowa(&self) -> bool {
        self.nr >= SLOWA
    }
}

/// Bez dopisków w nawiasach i nie dłużej niż mieści dymek.
fn ladny_tytul(t: &str) -> String {
    // „(Intro)” bez nawiasów byłoby puste, a po tytule poznajemy zamknięty dymek.
    let wynik = Some(slowa::bez_nawiasow(t)).filter(|w| !w.trim().is_empty()).unwrap_or_else(|| t.into());
    // „Zespół - Utwór | Gatunek | Wytwórnia”: zostaje człon z zespołem i utworem.
    let t = wynik.split(" | ").find(|x| x.contains(" - ")).unwrap_or(&wynik).split_whitespace().collect::<Vec<_>>().join(" ");
    if t.chars().count() > 46 { format!("{}…", t.chars().take(45).collect::<String>().trim_end()) } else { t }
}
/// O czym jest film, sądząc po tytule: sekcje w `dane/komentarze`. Pasuje początek wyrazu; spacja na końcu = cały wyraz.
const TEMATY: [(&str, &[&str]); 11] = [
    ("film_jedzenie", &["przepis", "gotow", "gotuj", "kuchni", "kuchar", "pizz", "ciast", "tort", "kotlet", "obiad", "burger", "jedzeni", "jem ", "zjad", "smak", "recipe", "cooking", "cook ", "baking", "food", "mukbang", "chef"]),
    ("film_straszny", &["horror", "straszn", "najstraszn", "strach", "duch ", "duchy", "zombie", "creepy", "scary", "ghost", "haunted", "nawiedz", "potwor", "potwór", "backrooms"]),
    ("film_bajka", &["bajk", "baśń", "basn", "kreskówk", "kreskowk", "animacj", "cartoon", "dla dzieci", "fairy", "animated", "pixar", "disney"]),
    ("film_gry", &["gameplay", "minecraft", "roblox", "fortnite", "let s play", "zagrajmy", "speedrun", "gta ", "cs2 ", "valorant", "league of", "gra ", "gry ", "gram ", "gramy", "gaming", "game ", "games "]),
    ("film_sport", &["mecz", "gol ", "gole ", "piłk", "liga ", "football", "soccer", "nba ", "koszyk", "siatk", "tenis", "skoki narc", "olimp", "trening", "workout", "highlights", "ufc ", "boks", "bieg "]),
    ("film_auta", &["samoch", "auto ", "auta ", "aut ", "motocyk", "drift", "formula 1", "f1 ", "rajd", "wyścig", "silnik", "bmw ", "audi ", "porsche", "ferrari", "car ", "cars ", "tir "]),
    ("film_zwierzeta", &["zwierz", "pies ", "psa ", "psy ", "psów", "piesek", "pieski", "szczenia", "kot ", "kota ", "koty ", "kotów", "kotek", "kotki", "kocia", "koń ", "konie ", "ptak", "animal", "dog ", "dogs ", "puppy", "puppies", "cat ", "cats ", "kitten", "wildlife", "zoo "]),
    ("film_podroze", &["podróż", "podroz", "wakacj", "wyjazd", "zwiedza", "lecę", "travel", "trip ", "tour ", "wycieczk", "vanlife", "w górach", "japoni", "wyspa", "hotel"]),
    ("film_smutny", &["smutn", "najsmutn", "wzrusz", "melodramat", "łzy", "sad story", "sad movie", "sad scene", "sad ending", "saddest", "heartbreaking", "emotional scene", "emotional movie", "tearjerker"]),
    ("film_nauka", &["jak dział", "dlaczego", "nauk", "kosmos", "fizyk", "chemi", "histori", "matemat", "eksperyment", "planet", "science", "explained", "documentary", "dokument", "how to", "poradnik", "tutorial", "jak zrobić", "space "]),
    ("film_smieszny", &["śmieszn", "najśmieszn", "smieszn", "najsmieszn", "kabaret", "komedi", "stand up", "standup", "funny", "comedy", "fails", "żart", "zart", "prank", "memy", "memes", "try not to laugh"]),
];
/// Znane filmy i seriale według nastroju: sekcje jak w `TEMATY`, po linii na film, a w niej różne zapisy tytułu.
static FILMY: &str = include_str!("../dane/filmy.txt");
/// Dopiski, po których odcięciu zostaje sam tytuł filmu.
const DOPISKI: [&str; 24] = ["cały", "caly", "film", "lektor", "pl", "hd", "netflix", "hbo", "disney", "dubbing", "napisy", "polski", "po", "polsku", "online", "full", "movie", "oficjalny", "zwiastun", "trailer", "official", "cda", "premiera", "odc"];
/// „Titanic (1997) cały film lektor PL” → „titanic” i 1997.
fn goly_tytul(t: &str) -> (String, Option<u16>) {
    let rok = |s: &str| s.parse::<u16>().ok().filter(|r| (1920..2040).contains(r));
    let t = crate::media::slowa(t);
    (t.split_whitespace().filter(|s| rok(s).is_none() && !DOPISKI.contains(s)).collect::<Vec<_>>().join(" "), t.split_whitespace().find_map(rok))
}
fn temat(tytul: &str) -> Option<&'static str> {
    let (t, (goly, rok)) = (crate::media::slowa(tytul), goly_tytul(tytul));
    // „Halloween 2025” to impreza, a nie film z 1978 roku.
    let ten = |f: &str| !goly.is_empty() && { let f = goly_tytul(f); f.0 == goly && (rok.is_none() || f.1.is_none() || rok == f.1) };
    let znany = [("smutny", "film_smutny"), ("straszny", "film_straszny"), ("smieszny", "film_smieszny")]
        .into_iter()
        .find(|(s, _)| teksty::sekcja(FILMY, s).iter().flat_map(|l| l.split(" | ")).any(|f| t.contains(&crate::media::slowa(f)) || ten(f)));
    znany.map(|z| z.1).or_else(|| TEMATY.iter().find(|x| zaczyna(tytul, x.1)).map(|x| x.0))
}
const SWIETA: [&str; 12] = ["christmas", "xmas", "świąt", "świet", "święt", "kolęd", "koled", "jingle", "santa", "mikołaj", "snowman", "pastorał"];
fn zaczyna(tytul: &str, wyrazy: &[&str]) -> bool {
    let t = crate::media::slowa(tytul);
    wyrazy.iter().any(|w| t.contains(&format!(" {w}")))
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
        (self.smutna, self.do_oceny) = (false, 0.0);
    }
}

impl Silnik {
    /// „Obejrzyj ze mną film” i „Posłuchaj ze mną muzyki”; drugie wywołanie kończy.
    pub fn razem(&mut self, co: Co) {
        self.pokaz = None;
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
    /// Biegnie w to miejsce i ogląda stąd, z popcornem.
    pub fn ogladaj_tutaj(&mut self, cel: P) {
        self.pokaz = None;
        let s = &mut self.seans;
        (s.reczny, s.pomin, s.co) = (Some(Co::Film), None, Some(Co::Film));
        s.od_nowa();
        s.na_miejscu = true;
        self.zacznij(Stan::Idzie { cel, bieg: true, po: Po::Film }, 12.0);
    }
    /// Usiadł gdzie indziej, niż miał.
    pub fn siedzi_daleko(&self, cel: P) -> bool {
        self.stan == Stan::Oglada && odl((self.x, self.y), cel) > 60.0 * self.s
    }
    /// Reakcja na to, co ogląda: radość, przestrach albo spojrzenie na nas, gdy coś mówi. Kubka w łapkach nie upuszcza.
    pub fn kibicuj(&mut self, nastroj: Option<bool>) {
        if let Some(f) = self.seans.film.as_mut().filter(|f| f.etap == Etap::Oglada && f.gest != Gest::Trzepie) {
            let gest = nastroj.map_or(Gest::Zerka, |dobrze| if dobrze { Gest::Smiech } else { Gest::Strach });
            (f.gest, f.ostatni, f.tg, f.gada) = (gest, Gest::Nic, 0.0, nastroj.is_none());
        }
        if nastroj == Some(true) {
            self.serca();
        }
    }
    /// Koniec wspólnego oglądania i słuchania, dopóki nie zacznie się coś nowego.
    pub(super) fn daj_spokoj(&mut self) {
        let s = &mut self.seans;
        (s.reczny, s.co, s.pomin) = (None, None, s.gra.clone().or_else(|| s.ostatnia.clone()));
    }
    /// Przerwa na coś ważniejszego: to samo zacznie się potem od nowa.
    pub(super) fn odloz_seans(&mut self) {
        (self.seans.reczny, self.seans.co) = (None, None);
        self.seans.od_nowa();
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
        if s.gra.is_some() && s.gra != s.ostatnia {
            s.ostatnia = s.gra.clone();
        }
        if s.gra.is_none() && s.co.is_none() && s.film.is_none() && s.sila < 0.01 && s.sluchawki <= 0.0 {
            s.brak += dt;
            if s.brak > 300.0 {
                (s.pomin, s.ostatnia) = (None, None);
            }
            return;
        }
        // „Zostaw” i „Śpij” obowiązują do następnego filmu, a przy piosenkach na całą listę; pauza ich nie odwołuje.
        if let (Some(p), Some(g)) = (&s.pomin, &s.gra) && (p.co != g.co || p.co == Co::Film) && p.tytul != g.tytul {
            s.pomin = None;
        }
        let slychac = s.gra.as_ref().filter(|_| s.pomin.is_none()).map(|g| g.co);
        let przed = s.co;
        // Co robimy razem; krótka przerwa niczego nie kończy.
        let jest = if s.reczny.is_some() { slychac == s.co } else { s.gra.is_some() };
        (s.brak, s.bylo) = (if jest { 0.0 } else { s.brak + dt }, s.bylo || jest);
        s.nowe = if slychac.is_some() && slychac != s.co { s.nowe + dt } else { 0.0 };
        // Reklama w środku listy piosenek nie przerywa tańca.
        // Kto właśnie oprowadza, do filmu i tańca wraca po ostatnim kroku.
        if s.reczny.is_none() && self.pokaz.is_none() && s.nowe > if s.co == Some(Co::Muzyka) { 12.0 } else { 1.2 } {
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
        let slucha = s.slucha();
        s.bez_rytmu = if s.reczny.is_none() && s.gra.is_some() && s.rytm.is_none() { s.bez_rytmu + dt } else { 0.0 };
        dojdz(&mut s.sila, if !slucha || s.bez_rytmu > PODCAST { 0.0 } else if s.rytm.is_some() { 1.0 } else { 0.55 }, 2.5, dt);
        // Gdy perkusja milknie, trzyma ostatnie tempo.
        if let Some(r) = s.rytm {
            dojdz(&mut s.tempo, r.tempo, 3.0, dt);
        }
        s.takt += dt * s.tempo;
        // Pauza niczego nie zmienia: dalej jest przy tej samej piosence.
        s.do_oceny -= dt;
        let ocen = s.do_oceny <= 0.0 && s.gra.is_some();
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
        // Muzyka ucichła albo zdjął słuchawki, więc nie nuci dalej sam.
        if s.spiew.is_some() && (!slucha || s.ucichlo()) && let Some(d) = &mut self.dymek {
            d.zostalo = d.zostalo.min(GASNIE);
        }
        if ocen {
            self.ocen_piosenke();
        }
        let s = &mut self.seans;

        // Kubełek znika, gdy zwierzak zajmie się czymś innym.
        if self.stan != Stan::Oglada && let Some(f) = &mut s.film {
            f.kubek -= dt / 0.22;
            f.loty.clear();
            if f.kubek <= 0.0 {
                s.film = None;
            }
        }

        let zly = self.ust.emocje && self.gniew > 0.0;
        let wolny = matches!(self.stan, Stan::Stoi | Stan::Siedzi | Stan::Smutny | Stan::Spi | Stan::WDomku | Stan::Idzie { po: Po::Nic, .. } | Stan::Tanczy(_)) && self.rzecz.is_none() && self.foch <= 0.0
            // Z pytaniem nad głową nie ucieka spod myszki.
            && !self.dymek.as_ref().is_some_and(|d| d.pyta);
        match s.co {
            Some(Co::Film) if wolny => self.idz_na_film(sw),
            Some(Co::Muzyka) if wolny && !zly && !self.byl_nieobecny && s.sluchawki >= 1.0 && s.odpoczywa <= 0.0 && s.bez_rytmu <= PODCAST && !matches!(self.stan, Stan::Tanczy(_)) => {
                self.wyjdz_z_domku();
                self.zatancz();
            }
            Some(Co::Muzyka) if !self.byl_nieobecny && (self.stan == Stan::Spi || self.stan == Stan::WDomku && s.sluchawki < 0.1) => {
                self.wyjdz_z_domku();
                self.zacznij(Stan::Siedzi, 1.0);
            }
            _ => {}
        }
        if slucha && !self.seans.podspiewuje {
            self.krok_napisow(dt);
        } else if slucha && self.seans.sluchawki >= 1.0 && self.bez_odzywki() {
            self.krok_slow();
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
            // We dwóch siadają w dwóch rogach: kto idzie drugi, bierze wolny, a gdy ruszają razem, każdy ten po swojej stronie.
            let lewy = match (self.rog_drugiego, self.partner) {
                (Some(zajety), _) => zajety > x(0.5),
                (_, Some(p)) => self.x < p.0,
                _ => (x(0.2) - self.x).abs() < (x(0.8) - self.x).abs(),
            };
            let cel = self.na_ziemi(self.w_ekranie((if lewy { x(0.2) } else { x(0.8) }, r.y1 - 8.0 * self.s)));
            if odl(cel, (self.x, self.y)) > 60.0 * self.s {
                return self.zacznij(Stan::Idzie { cel, bieg: true, po: Po::Film }, 12.0);
            }
        }
        self.siadaj_do_filmu();
    }
    pub(super) fn siadaj_do_filmu(&mut self) {
        // Popcorn stoi z lewej, chyba że tam kończy się ekran.
        let strona = if self.x - self.ekran_przy((self.x, self.y)).x0 < (tyl::KUBEK_X + ODSTAWIA + 24.0 - OS) * self.s { 1.0 } else { -1.0 };
        self.v = (0.0, 0.0);
        self.zacznij(Stan::Oglada, f32::MAX);
        self.seans.film = Some(Film {
            etap: Etap::Kubelek,
            t: 0.0,
            od_poczatku: 0.0,
            kubek: 0.0,
            pelny: 0.0,
            drga: 0.0,
            wytrzepany: false,
            wypadnie: false,
            dalej: 0.0,
            okruch: None,
            do_nas: false,
            gada: false,
            smutno: false,
            pyta: 0.0,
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
        if f.etap == Etap::Oglada && !matches!(f.gest, Gest::Zerka | Gest::Trzepie) {
            (f.gest, f.tg, f.gada) = (Gest::Zerka, 0.0, false);
        }
        // Głaskanie zaraz po pytaniu znaczy „tak”.
        // Ta sama ręka, która wywołała pytanie, jeszcze na nie nie odpowiada.
        let tak = f.pyta > 0.0 && f.pyta < 7.5;
        if tak {
            f.pyta = 0.0;
        }
        self.serca();
        self.zaprzyjaznij(1);
        if tak {
            let t = self.ogolne("film_tak", "");
            self.mow(t);
        }
        true
    }

    pub(super) fn krok_ogladania(&mut self, dt: f32, c: &mut Cele) {
        c.siad = 1.0;
        let czas = self.poza.czas;
        c.patrz = ((czas * 0.45).sin() * 0.55, 0.0);
        let (co, brak, reczny) = (self.seans.co, self.seans.brak, self.seans.reczny.is_some());
        let je = self.postac().je_popcorn();
        let os = |x: f32, strona: f32| OS + strona * (x - OS);
        // Tytuł sprawdza tylko wtedy, gdy zaraz wybierze następny gest.
        let wybiera = self.seans.film.as_ref().is_some_and(|f| f.etap == Etap::Oglada && f.gest == Gest::Nic && f.do_gestu <= dt);
        let nastroj = if wybiera { self.nastroj_filmu() } else { None };
        let Some(f) = &mut self.seans.film else { return self.zacznij(Stan::Stoi, 1.0) };
        self.kier = f.strona;
        f.t += dt;
        f.od_poczatku += dt;
        f.pyta -= dt;
        f.do_nas = false;
        (self.poza.niesie, self.poza.chwyt.0) = (false, 0.0);
        if let Some(o) = &mut f.okruch {
            *o += dt;
        }
        let koniec = co != Some(Co::Film);
        let stop = koniec || !reczny && brak > 1.5;
        let (mut znaki, mut mowi) = (vec![], None);
        // Koniec w trakcie trzepania: odstawia kubek od razu i nie szuka już resztek.
        if stop && f.gest == Gest::Trzepie {
            f.wypadnie = false;
            if f.tg > 1.3 && f.tg < 3.55 {
                f.tg = 3.55;
            }
            if f.tg < 0.7 || f.tg > 4.5 {
                (f.gest, f.okruch, f.do_gestu) = (Gest::Nic, None, 1.0);
                f.dalej = if f.tg > 4.5 { ODSTAWIA } else { 0.0 };
            }
        }

        // Ziarna w locie.
        let mut wpadly = 0;
        f.loty.retain_mut(|l| {
            l.t += dt;
            wpadly += (l.t >= l.czas && l.cel == Cel::Kubelek) as u32;
            if l.t >= l.czas && l.cel == Cel::Ziemia {
                f.okruch = Some(0.0);
            }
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
                // Odstawiony kubek podskakuje na swoje miejsce.
                f.dalej = (f.dalej - ODSTAWIA / 0.35 * dt).max(0.0);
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
                    // We dwóch odzywa się tylko ten z lewej.
                    if f.od_poczatku < 9.0 && self.rog_drugiego.is_none_or(|x| self.x <= x) {
                        mowi = Some("film_start");
                    }
                    (f.etap, f.t, f.do_gestu, f.wytrzepany) = (Etap::Oglada, 0.0, 0.5, false);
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
                    let pusty = f.pelny < 0.04;
                    if f.do_gestu <= 0.0 && pusty && f.wytrzepany {
                        (f.etap, f.t, f.do_ziarna) = (Etap::Sypie, 0.0, 0.3);
                    } else if f.do_gestu <= 0.0 {
                        let pierwszy = f.ostatni == Gest::Nic;
                        // Najczęściej chrupie, a między dwoma kęsami jest najwyżej jeden inny gest.
                        let g = match fastrand::u8(..100) {
                            _ if pusty => Gest::Trzepie,
                            _ if !matches!(f.ostatni, Gest::Kes | Gest::Rzut) => Gest::Kes,
                            0..48 => Gest::Kes,
                            48..62 if f.ostatni != Gest::Rzut => Gest::Rzut,
                            62..71 => Gest::Zerka,
                            // Na smutnym się nie śmieje, na śmiesznym nie boi, a na strasznym boi się dużo częściej.
                            71..88 if nastroj == Some("film_smutny") => Gest::Przechyl,
                            71..88 if nastroj == Some("film_smieszny") => Gest::Smiech,
                            71.. if nastroj == Some("film_straszny") => Gest::Strach,
                            71..82 => Gest::Smiech,
                            82..88 => Gest::Strach,
                            88.. => Gest::Przechyl,
                            _ => Gest::Kes,
                        };
                        (f.gest, f.ostatni, f.tg, f.gada) = (g, g, 0.0, false);
                        f.wypadnie = fastrand::u8(..10) < 6;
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
                        dl = if f.gada { 4.4 } else { 2.2 };
                        f.do_nas = t < dl - 0.3;
                        // Pogłaskany w połowie innego gestu ląduje i odkłada łapkę.
                        self.uklad = Uklad::default();
                        dojdz(&mut self.poza.siega.0, 0.0, 14.0, dt);
                        dojdz(&mut self.poza.siega.1, 0.0, 14.0, dt);
                        dojdz(&mut self.poza.schyla, 0.0, 14.0, dt);
                        let smutno = f.smutno && f.gada;
                        c.radosc = (t > dl - 1.3 && !smutno) as u8 as f32;
                        c.smutek = smutno as u8 as f32;
                        c.patrz = (0.0, 0.1);
                        c.pysk = if f.gada && t > 0.5 && t < 2.8 { 0.3 + 0.3 * (t * 19.0).sin() } else { 0.0 };
                        if t >= 0.4 && t - dt < 0.4 && self.seans.od_zerkniecia > 150.0 {
                            self.seans.od_zerkniecia = 0.0;
                            f.gada = true;
                            let pyta = fastrand::u8(..5) < 2;
                            f.pyta = if pyta { 10.0 } else { 0.0 };
                            mowi = Some(if pyta { "film_pytanie" } else { "film_zerka" });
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
                    // Niżej, bo sięga po więcej niż jedną rzecz.
                    Gest::Trzepie => {}
                    Gest::Przechyl => {
                        dl = 2.2;
                        self.seans.glowa.2 = 13.0 * faza(0.0, 0.35, t) * (1.0 - faza(1.7, 2.1, t));
                    }
                }
                if f.gest == Gest::Trzepie {
                    dl = if f.wypadnie { 7.2 } else { 8.8 };
                    let (dx, dy, _) = trzepanie(t);
                    let (gora, trzesie) = (-dy / 86.0, dy + 86.0 * faza(0.75, 1.3, t) * (1.0 - faza(3.55, 4.1, t)));
                    // Najpierw zagląda do środka, a po trzepaniu sprawdza jeszcze raz.
                    let zaglada = faza(0.0, 0.3, t) * (1.0 - faza(0.6, 0.9, t)) + if f.wypadnie { 0.0 } else { faza(4.3, 4.7, t) * (1.0 - faza(5.3, 5.6, t)) };
                    self.seans.glowa = (7.0 * zaglada, 6.0 * zaglada + 0.35 * trzesie, 10.0 * zaglada - 5.0 * gora.clamp(0.0, 1.0));
                    c.patrz.0 = 1.0;
                    // Trąba i język łapią stojący kubek za brzeg, łapka z boku.
                    let brzeg = if matches!(je, Je::Traba | Je::Jezyk) { 15.0 * (1.0 - gora.clamp(0.0, 1.0)) } else { 0.0 };
                    let kubek = (tyl::KUBEK_X - 16.0 + 0.6 * brzeg + dx, 183.0 - brzeg + dy);
                    let pyszczek = (146.0, 118.0);
                    let (podnosi, je_je) = (faza(4.15, 4.55, t), faza(PODNOSI, PODNOSI + 0.5, t));
                    if je == Je::Pysk {
                        // Trzyma kubek w zębach, a po ziarno schyla się do ziemi.
                        let mut s = faza(0.35, 0.7, t) * (1.0 - 0.8 * faza(0.75, 1.3, t));
                        s = lerp(s, 1.0, faza(3.55, 4.1, t)) * (1.0 - faza(4.1, 4.4, t));
                        if f.wypadnie {
                            s = s.max(1.2 * podnosi * (1.0 - je_je));
                            self.seans.glowa.1 += 14.0 * podnosi * (1.0 - je_je);
                        }
                        self.poza.schyla = s;
                    } else if f.wypadnie {
                        let cel = lerp_p(lerp_p(kubek, (OKRUCH.0 + 1.0, OKRUCH.1 - 5.0), podnosi), pyszczek, je_je);
                        self.poza.chwyt = (faza(0.3, 0.7, t) * (1.0 - faza(5.4, 5.8, t)), cel);
                        self.poza.niesie = t > PODNOSI && t < 5.4;
                    } else {
                        self.poza.chwyt = (faza(0.3, 0.7, t) * (1.0 - faza(4.1, 4.5, t)), kubek);
                    }
                    let chwila = |a: f32| t >= a && t - dt < a;
                    if chwila(4.1) {
                        f.drga = 1.5;
                    }
                    if f.wypadnie {
                        if chwila(WYPADA) {
                            let p = (tyl::KUBEK_X + 3.0, 122.0);
                            f.loty.push(Lot::nowy(p, OKRUCH, (2.0 * (OKRUCH.1 - p.1) / CIAZENIE).sqrt(), Cel::Ziemia));
                        }
                        if chwila(PODNOSI) {
                            f.okruch = None;
                        }
                        c.pysk = if t > 5.25 && t < 6.8 { 0.5 + 0.5 * (t * 15.0).sin() } else { 0.0 };
                        c.radosc = (t > 5.25) as u8 as f32;
                    } else {
                        // Nic nie wypadło: ogląda się na nas ze smutną miną.
                        f.do_nas = t > 5.6 && t < dl - 0.3;
                        c.smutek = f.do_nas as u8 as f32;
                        c.pysk = if t > 6.1 && t < 7.6 { 0.25 + 0.25 * (t * 17.0).sin() } else { 0.0 };
                        if chwila(6.0) && self.seans.od_zerkniecia > 60.0 {
                            self.seans.od_zerkniecia = 0.0;
                            mowi = Some("film_pusto");
                        }
                    }
                }
                if f.gest != Gest::Nic && t > dl {
                    if matches!(f.gest, Gest::Kes | Gest::Rzut) {
                        f.pelny = (f.pelny - if f.gest == Gest::Kes { 0.04 } else { 0.015 }).max(0.0);
                    }
                    f.do_gestu = los(0.8, 3.0);
                    if f.gest == Gest::Trzepie {
                        (f.wytrzepany, f.dalej, f.do_gestu) = (true, ODSTAWIA, los(2.5, 5.5));
                    }
                    f.gest = Gest::Nic;
                }
                if stop && f.gest == Gest::Nic {
                    (f.etap, f.t) = (Etap::Czeka, 0.0);
                }
            }
        }
        // Kubełek i popcorn doczekają końca, nawet gdy film stanął w połowie.
        if koniec && f.etap != Etap::Oglada && f.etap != Etap::Czeka && (f.etap != Etap::Kubelek || f.t > KUBELEK) {
            (f.etap, f.t) = (Etap::Czeka, 0.0);
        }
        for (z, x, y) in znaki {
            self.znak(z, x, y);
        }
        // Gdy czeka ważne przypomnienie, uwagi o filmie byłyby spóźnione.
        if let Some(sekcja) = mowi.filter(|_| !self.seans.bez_uwag && self.kolejka.is_empty() && !self.dymek.as_ref().is_some_and(|d| d.wazny)) {
            let t = if sekcja == "film_zerka" { self.o_filmie() } else { self.ogolne(sekcja, "") };
            self.mow(t);
            let smutno = sekcja == "film_zerka" && self.nastroj_filmu() == Some("film_smutny");
            if let Some(f) = &mut self.seans.film {
                f.smutno = smutno;
            }
        } else if mowi.is_some() && let Some(f) = &mut self.seans.film {
            f.pyta = 0.0;
        }
    }

    /// Zdanie z `dane/komentarze` tego gatunku; `None`, gdy nie ma tam nic pasującego.
    fn komentarz(&mut self, sekcja: &str) -> Option<String> {
        let tytul = self.seans.tytul.clone();
        let mut lista = teksty::sekcja(self.g.komentarze, sekcja);
        lista.retain(|t| !tytul.is_empty() || !t.contains("{tytul}"));
        teksty::losuj(&mut self.worki, &format!("{}/{sekcja}{}", self.g.id, lista.len()), &lista).map(|t| t.replace("{tytul}", &tytul))
    }
    fn nastroj_filmu(&self) -> Option<&'static str> {
        self.seans.gra.as_ref().and_then(|g| temat(&g.tytul))
    }
    /// Uwaga po swojemu: raz o tym, co leci, raz o filmach w ogóle, a czasem taka, jaką powiedziałby każdy.
    fn o_filmie(&mut self) -> String {
        let temat = self.nastroj_filmu().filter(|_| fastrand::u8(..4) > 0);
        let swoje = if fastrand::u8(..6) == 0 { None } else { temat.and_then(|t| self.komentarz(t)).or_else(|| self.komentarz("film")) };
        swoje.unwrap_or_else(|| self.ogolne("film_zerka", ""))
    }
    /// Sprawdza, czy to, co leci, jest smutne. Gdy słowa dojdą później i to zmienią, od razu zmienia też taniec.
    fn ocen_piosenke(&mut self) {
        let s = &mut self.seans;
        s.do_oceny = 1.5;
        // Podcast o samotności to nie smutna piosenka.
        let muzyka = s.bez_rytmu <= PODCAST || s.slowa.is_some();
        let smutna = muzyka && s.gra.as_ref().is_some_and(|g| g.co == Co::Muzyka && slowa::smutna(g, s.slowa.as_ref(), if s.rytm.is_some() { s.tempo } else { 0.0 }));
        if std::mem::replace(&mut s.smutna, smutna) != smutna && matches!(self.stan, Stan::Tanczy(_)) {
            self.zatancz();
        }
    }
    /// Słucha smutnej piosenki: nie skacze, nie psoci i nie cieszy się bez powodu.
    pub(super) fn przy_smutnej(&self) -> bool {
        self.seans.smutna && self.seans.co == Some(Co::Muzyka) && self.seans.sluchawki > 0.0
    }
    fn o_piosence(&mut self) -> Option<String> {
        if self.seans.smutna {
            return if fastrand::bool() { self.komentarz("piosenka_smutna") } else { Some(self.ogolne("piosenka_smutna", "")) };
        }
        let s = &self.seans;
        let (rytm, tempo) = (s.rytm.is_some() && fastrand::bool(), s.tempo);
        let sekcja = match () {
            _ if zaczyna(&s.tytul, &SWIETA) && fastrand::bool() => "piosenka_swieta",
            _ if rytm && tempo > 2.1 => "piosenka_szybka",
            _ if rytm && tempo < 1.45 => "piosenka_wolna",
            _ => "piosenka",
        };
        self.komentarz(sekcja)
    }

    // ---------- Muzyka ----------
    /// Następny krok taneczny, zawsze inny niż poprzedni.
    fn zatancz(&mut self) {
        let wlasny = self.postac().ruch_tanca(0.0, &mut Poza::default()).is_some();
        let (smutna, wolna) = (self.seans.smutna, self.seans.rytm.is_some() && self.seans.tempo < 1.45);
        let przed = self.seans.styl;
        let styl = loop {
            if smutna || wolna {
                // Do smutnej się nie skacze, do wolnej też nie.
                let n = if smutna { fastrand::u8(8..11) } else { [0, 1, 3, 5][fastrand::usize(..4)] };
                if n != przed {
                    break n;
                }
                continue;
            }
            // Zaczyna od własnego tańca gatunku i wraca do niego co drugi, trzeci krok.
            let n = if wlasny && (przed == NOWY || fastrand::f32() < 0.75) { 7 } else { fastrand::u8(..7) };
            if n != przed {
                break n;
            }
        };
        self.seans.styl = styl;
        let taktow = if matches!(styl, 5 | 7..) { 16.0 } else { 8.0 };
        self.zacznij(Stan::Tanczy(styl), taktow / self.seans.tempo.max(0.8));
    }
    /// Przy muzyce zwykle dalej tańczy; false = teraz robi coś innego.
    pub(super) fn dalej_tanczy(&mut self) -> bool {
        if self.zly() {
            return false;
        }
        // Poproszony o taniec nie zdąży pójść spać, zanim założy słuchawki.
        if self.seans.reczny == Some(Co::Muzyka) && self.seans.co == Some(Co::Muzyka) && self.seans.sluchawki < 1.0 {
            self.zacznij(Stan::Stoi, 0.3);
            return true;
        }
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
            8..=10 => {
                // Smutna: siedzi i kołysze się raz na cztery uderzenia, bez podskoków.
                let f = (b * PI / 4.0).sin();
                (c.siad, c.smutek) = (1.0, 0.6);
                u.sy = 1.0 + 0.012 * (b * PI / 4.0).cos() * m;
                s.merda = 4.0 * f * m;
                (c.patrz, c.mrug, u.obrot, s.glowa) = match styl {
                    // Głowa zwieszona, wzrok w podłogę.
                    8 => ((0.1, 0.9), 0.0, 2.0 * f * m, (2.0 * f * m, 7.0, 5.0 * f * m)),
                    // Zamyka oczy i przechyla głowę.
                    9 => ((0.0, 0.3), 1.0, 2.5 * f * m, (2.0 * f * m, 3.0, 9.0 + 4.0 * f * m)),
                    // Patrzy gdzieś w dal.
                    _ => ((0.8, -0.6), 0.0, 1.5 * f * m, (1.5 * f * m, -1.0, -5.0 + 3.0 * f * m)),
                };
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
        if fastrand::f32() < dt * if styl >= 8 { 0.35 } else { 0.9 } {
            self.znak(Znak::Nuta, if fastrand::bool() { los(30.0, 55.0) } else { los(185.0, 210.0) }, 55.0);
        }
    }

    /// Tytuł nowej piosenki, a potem jej słowa albo co jakiś czas własna przyśpiewka: same napisy, bez głosu.
    fn krok_napisow(&mut self, dt: f32) {
        let zajety = !self.bez_odzywki();
        let s = &mut self.seans;
        s.odpoczywa -= dt;
        s.od_tytulu += dt;
        s.do_napisu -= dt;
        if !self.ust.napisy || s.sluchawki < 1.0 || s.bez_rytmu > PODCAST && s.slowa.is_none() || self.stan == Stan::WDomku || zajety {
            return;
        }
        let tytul = match &s.gra {
            // Reklama między piosenkami nie jest nową piosenką.
            Some(g) if g.co == Co::Film => s.tytul.clone(),
            Some(g) => ladny_tytul(&g.tytul),
            // Pauza też nie.
            None => s.tytul.clone(),
        };
        if tytul != s.tytul {
            // Przeskakiwanie po piosenkach: odzywa się dopiero przy tej, która została.
            if s.od_tytulu > 2.5 {
                // We dwóch zapowiada tylko pierwszy, a drugi ze swoją uwagą czeka na swoją kolej.
                let drugi = s.glos == Some(1);
                (s.tytul, s.do_napisu, s.napisow) = (tytul.clone(), s.do_napisu.max(if drugi { 18.0 } else { 9.0 }), 0);
                if s.bez_slow != tytul {
                    s.bez_slow.clear();
                }
                if !tytul.is_empty() && !drugi {
                    self.ocen_piosenke();
                    let t = self.ogolne(if self.seans.smutna { "muzyka_start_smutna" } else { "muzyka_start" }, "").replace("{tytul}", &tytul);
                    self.mow(t);
                }
            }
            return;
        }
        s.od_tytulu = 0.0;
        if s.slowa.is_some() || self.dymek.is_some() {
            return self.krok_slow();
        }
        if s.do_napisu > 0.0 || self.foch > 0.0 {
            return;
        }
        if s.ucichlo() {
            return;
        }
        s.do_napisu = los(20.0, 42.0);
        s.napisow = s.napisow.wrapping_add(1);
        // Najpierw mówi, co o niej myśli, potem śpiewa, a czasem znowu coś wtrąci.
        if s.napisow % 4 == 1 && let Some(t) = self.o_piosence() {
            self.mow(t);
            return;
        }
        let przed = self.nr_dymka;
        if self.seans.smutna {
            let t = self.ogolne("spiew_smutny", "");
            self.mow(t);
        } else {
            self.powiedz("spiew");
        }
        if self.nr_dymka == przed {
            return;
        }
        let (takt, tempo) = (self.seans.takt.ceil() + 1.0, self.seans.tempo.max(0.8));
        let Some(d) = &mut self.dymek else { return };
        let slow = d.tekst.split_whitespace().count();
        d.zostalo = (slow as f32 + 4.0) / tempo;
        self.seans.spiew = Some((d.nr, takt, slow));
    }
    /// Kolejna linijka wchodzi w ten sam dymek, więc nic nie miga; dymek, którego nikt nie odświeża, sam gaśnie.
    fn krok_slow(&mut self) {
        let s = &mut self.seans;
        if s.gra.is_none() {
            // Pauza: linijka stoi, dopóki nie zdejmie słuchawek.
            s.linijka.1 = false;
            if let Some(d) = &mut self.dymek {
                d.zostalo = GASNIE;
            }
            return;
        }
        let (Some(l), Some(t)) = (&s.slowa, s.sekunda) else { return };
        // Odtwarzacze poprawiają zegar o ułamki sekundy; słowa nie mogą się przez to cofać.
        if !(0.0..0.7).contains(&(s.gdzie - t)) {
            s.gdzie = t;
        }
        if !s.bez_slow.is_empty() && s.bez_slow == s.tytul || self.foch > 0.0 || matches!(self.stan, Stan::Spi | Stan::Zabawa) {
            return;
        }
        s.linijka.1 = false;
        let gdzie = s.gdzie - ZA_WCZESNIE + s.gra.as_ref().and_then(|g| self.ust.poprawki_slow.get(&slowa::znak(g))).unwrap_or(&0.0);
        let Some((i, ile, spiewa)) = slowa::chwila(l, gdzie).filter(|c| s.glos.is_none_or(|g| c.0 % 2 == g)) else {
            // We wstępie albo w długiej przerwie raz mówi, co o tej piosence myśli.
            let cisza = l.iter().find(|x| x.od > s.gdzie).map_or(f32::MAX, |x| x.od - s.gdzie);
            if !s.podspiewuje && s.napisow == 0 && s.do_napisu <= 0.0 && cisza > 8.0 {
                s.napisow = 1;
                if let Some(t) = self.o_piosence() {
                    self.mow(t);
                }
            }
            return;
        };
        s.linijka = (ile, spiewa);
        // Po słowach nie odzywa się od razu.
        s.do_napisu = s.do_napisu.max(9.0);
        let nr = SLOWA + i as u32;
        let d = self.dymek.get_or_insert_with(|| Dymek { tekst: String::new(), zostalo: GASNIE, wiek: 0.0, nr: 0, wazny: false, ..Default::default() });
        if d.nr != nr {
            (d.nr, d.tekst, d.karta) = (nr, l[i].tekst.clone(), None);
        }
        d.zostalo = GASNIE;
    }
    /// Żadna odzywka nie zajmuje dymka; linijka piosenki ustępuje każdej.
    pub fn bez_odzywki(&self) -> bool {
        self.dymek.as_ref().is_none_or(|d| d.slowa())
    }
    /// Kliknięty dymek znika; `true` = były w nim słowa piosenki.
    pub fn zamknij_dymek(&mut self) -> bool {
        let slowa = self.dymek.take().is_some_and(|d| d.slowa());
        if slowa {
            self.bez_slow();
        }
        slowa
    }
    /// Do końca tej piosenki nie pokazuje jej słów.
    pub fn bez_slow(&mut self) {
        self.seans.bez_slow.clone_from(&self.seans.tytul);
        self.dymek.take_if(|d| d.slowa());
    }
    /// Czyich słów szukać; `true` = wolno zapytać bazę. Tylko piosenki, i dopiero gdy słychać ich rytm: podcast go nie ma.
    pub fn szuka_slow(&self) -> Option<(&Gra, bool)> {
        let (s, u) = (&self.seans, &self.ust);
        let g = s.gra.as_ref().filter(|g| g.co == Co::Muzyka && !g.tytul.is_empty())?;
        (u.napisy && u.slowa && !u.cisza && !u.ukryty && s.co == Some(Co::Muzyka) && !self.byl_nieobecny).then_some((g, s.rytm.is_some()))
    }
    /// Ktoś go odprawił, więc nie szuka też słów: przy filmie tylko do niego, przy piosenkach do wszystkich.
    pub fn odprawiony(&self, tytul: &str) -> bool {
        self.seans.pomin.as_ref().is_some_and(|p| p.co == Co::Muzyka || p.tytul == tytul)
    }
    /// Gdy jeden nie może śpiewać, drugi bierze wszystkie linijki.
    pub fn moze_spiewac(&self) -> bool {
        let s = &self.seans;
        s.slucha() && s.sluchawki >= 1.0 && self.foch <= 0.0 && !matches!(self.stan, Stan::Spi | Stan::Zabawa | Stan::WDomku)
    }
    /// Czy przy `n` wybrzmiałych słowach rusza pyszczkiem.
    pub(super) fn spiewa(&self, n: usize, d: &Dymek) -> bool {
        if d.slowa() { self.seans.linijka.1 } else { n > 0 && n < d.tekst.split_whitespace().count() }
    }
    /// Piosenka na ekranie: ile słów już wybrzmiało. `None` = zwykły dymek.
    pub fn wybrzmialo(&self) -> Option<usize> {
        if self.dymek.as_ref().is_some_and(|d| d.slowa()) {
            return Some(self.seans.linijka.0);
        }
        let (_, takt, slow) = self.seans.spiew.filter(|(nr, ..)| self.dymek.as_ref().is_some_and(|d| d.nr == *nr))?;
        Some(((self.seans.takt - takt).floor() + 1.0).clamp(0.0, slow as f32) as usize)
    }

    /// Obrót do ekranu, słuchawki i ruch głowy; woła `krok_pozy`.
    pub(super) fn poza_seansu(&mut self, dt: f32) {
        let (teskni, zerka) = self.odwrocony();
        let s = &mut self.seans;
        let tylem = teskni || self.stan == Stan::Oglada && s.film.as_ref().is_some_and(|f| f.etap != Etap::Czeka);
        let do_nas = zerka || tylem && s.film.as_ref().is_some_and(|f| f.etap == Etap::Oglada && f.do_nas);
        s.obejrzy += (do_nas as u8 as f32 - s.obejrzy).clamp(-4.0 * dt, 4.0 * dt);
        s.odwrot += (tylem as u8 as f32 - s.odwrot).clamp(-4.5 * dt, 4.5 * dt);
        let z = &mut self.poza;
        z.tyl = (s.odwrot > 0.5) as u8 as f32;
        z.obejrzy = faza(0.0, 1.0, s.obejrzy);
        z.sluchawki = faza(0.0, 1.0, s.sluchawki);
        if self.stan != Stan::Oglada {
            dojdz(&mut z.siega.0, 0.0, 14.0, dt);
            dojdz(&mut z.siega.1, 0.0, 14.0, dt);
            dojdz(&mut z.schyla, 0.0, 14.0, dt);
            (z.niesie, z.chwyt.0) = (false, 0.0);
        }
        // Poza tańcem też kiwa się do muzyki.
        let kiwa = match self.stan {
            Stan::Tanczy(_) | Stan::Czuje(_) => None,
            Stan::Stoi | Stan::Siedzi => Some(1.0),
            Stan::Idzie { .. } => Some(0.5),
            // Sięganie po popcorn ma własne ruchy głowy.
            Stan::Oglada if s.podspiewuje => s.film.as_ref().filter(|f| f.etap == Etap::Oglada && f.gest == Gest::Nic).map(|_| 0.8),
            _ => Some(0.0),
        };
        if let Some(kiwa) = kiwa.filter(|_| s.sila > 0.01) {
            let m = s.sila * kiwa;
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
        OS + self.seans.film.as_ref().map_or(1.0, |f| f.strona) * (tyl::KUBEK_X + 2.0 + self.kubek_gdzie().0 - OS)
    }
    fn kubek_gdzie(&self) -> (f32, f32, f32) {
        self.seans.film.as_ref().map_or((0.0, 0.0, 0.0), |f| if f.gest == Gest::Trzepie { trzepanie(f.tg) } else { (f.dalej, -12.0 * (f.dalej / ODSTAWIA * PI).sin(), 0.0) })
    }
    pub(super) fn rysuj_seans(&self, p: &mut Plotno, przed: bool) {
        let Some(f) = &self.seans.film else { return };
        p.grupa(|p| {
            p.skaluj(f.strona, 1.0, OS, 0.0);
            // Wnętrze jest za zwierzakiem, ścianka przed nim: łapka, pyszczek i ziarna trafiają do środka.
            // Trzymany w górze trąbą jest cały przed uchem, a gdy głowa sięga za niego na ziemię, cały z tyłu.
            let (je, t) = (self.postac().je_popcorn(), if f.gest == Gest::Trzepie { f.tg } else { 0.0 });
            let (wnetrze, scianka) = (je == Je::Traba && t > 0.9 && t < 3.9, !(je == Je::Pysk && t > 4.1 && f.wypadnie));
            if przed == wnetrze {
                self.kubelek(p, f, |p| tyl::kubelek_wnetrze(p, f.pelny));
            }
            if !przed && !scianka {
                self.kubelek(p, f, tyl::kubelek_przod);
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
            if let Some(o) = f.okruch.filter(|_| przed) {
                let hop = 10.0 * (o / 0.26 * PI).sin().max(0.0) * (o < 0.26) as u8 as f32;
                tyl::ziarno(p, OKRUCH.0, OKRUCH.1 - hop, 7.5, 0.5 + 3.0 * o.min(0.26));
            }
            if przed && scianka {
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
            let (dx, dy, obrot) = self.kubek_gdzie();
            p.przesun(dx, dy);
            p.obroc(obrot, X, 185.0);
            let ugina = 0.035 * f.drga + if po > 0.0 { 0.17 * (-9.0 * po).exp() * (po * 24.0).cos() } else { 0.0 };
            p.skaluj(1.0 + ugina, 1.0 - ugina, X, 209.0);
            p.obroc((t * 7.0).sin() * 8.0 * (1.0 - k), X, 185.0);
            let w = f.kubek * if t < 0.3 { faza(0.0, 0.2, t) * (1.0 + 0.2 * (t / 0.3 * PI).sin()) } else { 1.0 };
            p.skaluj(w, w, X, if t < 1.0 { 185.0 } else { 209.0 });
            rysuj(p);
        });
    }
    pub(super) fn cien_kubelka(&self) -> f32 {
        self.seans.film.as_ref().map_or(0.0, |f| if f.etap == Etap::Kubelek { faza(0.6, KUBELEK, f.t) } else { f.kubek.max(0.0) * (1.0 + self.kubek_gdzie().1.min(0.0) / 150.0) })
    }
    /// Co robi przy filmie, do podglądu w `examples/przeglad.rs`.
    pub fn gest_seansu(&self) -> String {
        self.seans.film.as_ref().map_or(String::new(), |f| format!("{:?}{}", f.gest, if f.gest == Gest::Trzepie { f.wypadnie } else { f.gada }))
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
    #[test]
    fn we_dwoch_tytul_zapowiada_tylko_pierwszy() {
        for (glos, mowi) in [(None, true), (Some(0), true), (Some(1), false)] {
            let (mut z, mut sw) = (silnik(), Atrapa::default());
            (z.seans.gra, z.seans.glos) = (gra(Co::Muzyka, "Hej sokoły"), glos);
            let mut byl = false;
            for _ in 0..80 {
                przez(&mut z, &mut sw, 0.1, (0.0, 0.0));
                byl |= z.dymek.as_ref().is_some_and(|d| d.tekst.contains("Hej sokoły"));
            }
            assert!(byl == mowi && z.moze_spiewac(), "{glos:?}");
            z.foch = 5.0;
            assert!(!z.moze_spiewac());
        }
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
            // Co piąty kęs bierze pyszczkiem, a nie łapką.
            let siega = z.poza.siega.1 > 0.5 || z.poza.schyla > 0.7;
            kesy += (siega && !w_gorze) as u32;
            // Przy pustym kubku trzepie i czeka na nową porcję, a nie sięga.
            przerwa = if siega || f.pelny < 0.04 || f.etap != Etap::Oglada { 0.0 } else { przerwa + 1.0 / 60.0 };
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
    /// Kubek się opróżnia, zwierzak nim trzepie, zjada ziarno albo ogląda się na nas, a potem dostaje nową porcję.
    #[test]
    fn pusty_kubek_trzepie_i_dostaje_nowy() {
        for id in ["pies", "papuga", "slon", "zaba", "kucyk"] {
            let (mut z, mut sw) = (silnik(), Atrapa::default());
            z.g = gatunki::znajdz(id).unwrap();
            z.seans.gra = gra(Co::Film, "Film");
            let (mut wypadlo, mut nic, mut porcje, mut bylo, mut obejrzal) = (0, 0, 0, Gest::Nic, false);
            let mut pusty = true;
            for _ in 0..70 * 60 * 30 {
                przez(&mut z, &mut sw, 1.0 / 30.0, (0.0, 0.0));
                let Some(f) = &z.seans.film else { continue };
                assert!((0.0..=1.0).contains(&f.pelny));
                if f.gest == Gest::Trzepie && bylo != Gest::Trzepie {
                    assert!(f.pelny < 0.04, "{id} trzepie pełnym kubkiem");
                    if f.wypadnie { wypadlo += 1 } else { nic += 1 }
                }
                obejrzal |= f.gest == Gest::Trzepie && !f.wypadnie && z.poza.obejrzy > 0.9 && z.poza.tyl > 0.5;
                porcje += (pusty && f.pelny > 0.9) as u32;
                pusty = if f.pelny > 0.9 { false } else { pusty || f.pelny < 0.04 };
                bylo = f.gest;
                // Zjedzone ziarno nie zostaje na ziemi.
                assert!(f.gest == Gest::Trzepie || f.okruch.is_none(), "{id}");
            }
            assert!(wypadlo > 1 && nic > 1 && obejrzal && porcje > 4, "{id}: {wypadlo} {nic} {obejrzal} {porcje}");
        }
    }
    /// Uniesiony i odstawiony kubek nie wychodzi poza płótno u żadnego gatunku, z obu stron.
    #[test]
    fn film_i_trzepanie_mieszcza_sie_na_plotnie() {
        let gatunki: Vec<_> = gatunki::gotowe().collect();
        let zle = std::sync::Mutex::new(vec![]);
        std::thread::scope(|w| {
            for czesc in gatunki.chunks(gatunki.len().div_ceil(4)) {
                let zle = &zle;
                w.spawn(move || {
                    for g in czesc {
                        for (x, wypadnie, stroj) in [(600.0, true, Stroj::default()), (600.0, false, Stroj::NAJWIEKSZY), (60.0, true, Stroj::PELNY)] {
                            let (mut z, mut sw) = (silnik(), Atrapa::default());
                            (z.g, z.x, z.ust.stroj) = (g, x, stroj);
                            z.seans.gra = gra(Co::Film, "Film");
                            przez(&mut z, &mut sw, 7.0, (900.0, 0.0));
                            let f = z.seans.film.as_mut().unwrap();
                            (f.etap, f.gest, f.tg, f.wypadnie, f.pelny) = (Etap::Oglada, Gest::Trzepie, 0.0, wypadnie, 0.0);
                            for i in 0..60 {
                                przez(&mut z, &mut sw, 0.17, (900.0, 0.0));
                                let pm = z.klatka();
                                let (w, h) = (pm.width() as usize, pm.height() as usize);
                                let pelny = |x: usize, y: usize| pm.pixels()[y * w + x].alpha() > 90;
                                if (0..h).any(|y| pelny(0, y) || pelny(w - 1, y)) || (0..w).any(|x| pelny(x, 0) || pelny(x, h - 1)) {
                                    zle.lock().unwrap().push(format!("{} x={x} klatka {i}", g.id));
                                    break;
                                }
                            }
                        }
                    }
                });
            }
        });
        let zle = zle.into_inner().unwrap();
        assert!(zle.is_empty(), "ucięte: {}", zle.join(", "));
    }
    #[test]
    fn glaskanie_po_pytaniu_znaczy_tak() {
        let (mut z, mut sw) = (silnik(), Atrapa::default());
        z.seans.gra = gra(Co::Film, "Film");
        for _ in 0..180 * 60 * 30 {
            przez(&mut z, &mut sw, 1.0 / 30.0, (0.0, 0.0));
            if z.seans.film.as_ref().is_some_and(|f| f.pyta > 0.0 && f.tg > 3.2) {
                break;
            }
        }
        assert!(z.seans.film.as_ref().unwrap().pyta > 0.0, "ani razu nie zapytał");
        z.poglaskany_na_filmie();
        assert!(z.seans.film.as_ref().unwrap().pyta <= 0.0);
        let tak = teksty::sekcja(OGOLNE, "film_tak");
        assert!(z.dymek.as_ref().is_some_and(|d| tak.contains(&d.tekst.as_str())) || z.kolejka.iter().any(|k| tak.contains(&k.0.as_str())));
    }
    /// Polecenie w połowie trzepania kończy je szybko, a wydane w czasie pauzy obowiązuje po niej.
    #[test]
    fn koniec_filmu_dziala_od_razu_i_w_pauzie() {
        for od in [0.3, 1.0, 2.0, 5.0] {
            let (mut z, mut sw) = (silnik(), Atrapa::default());
            z.seans.gra = gra(Co::Film, "Film");
            przez(&mut z, &mut sw, 9.0, (0.0, 0.0));
            let f = z.seans.film.as_mut().unwrap();
            (f.etap, f.gest, f.tg, f.wypadnie, f.pelny) = (Etap::Oglada, Gest::Trzepie, od, true, 0.0);
            z.daj_spokoj();
            przez(&mut z, &mut sw, 3.0, (0.0, 0.0));
            assert!(z.seans.film.as_ref().is_none_or(|f| f.gest != Gest::Trzepie), "dalej trzepie od {od}");
        }
        let (mut z, mut sw) = (silnik(), Atrapa::default());
        z.seans.gra = gra(Co::Film, "Film");
        przez(&mut z, &mut sw, 9.0, (0.0, 0.0));
        z.seans.gra = None;
        przez(&mut z, &mut sw, 1.0, (0.0, 0.0));
        z.daj_spokoj();
        przez(&mut z, &mut sw, 6.0, (0.0, 0.0));
        z.seans.gra = gra(Co::Film, "Film");
        przez(&mut z, &mut sw, 6.0, (0.0, 0.0));
        assert!(z.seans.co().is_none() && z.stan != Stan::Oglada, "wrócił do filmu mimo „Skończ oglądać”");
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
    /// Smutna piosenka: smutna mina i żadnego skakania; po niej wesoła znowu go rozrusza.
    #[test]
    fn przy_smutnej_nie_skacze() {
        let linijki = |t: &str| Some(Slowa::new(slowa::czytaj(&(0..9).map(|i| format!("[00:{:02}.00]{t}\n", 10 + 5 * i)).collect::<String>()).unwrap()));
        let smutne = linijki("Zostaję tu bez ciebie i płaczę samotnie");
        let wesole = linijki("Tańczymy razem i świeci nam słońce");
        let g = |wykonawca: &str, tytul: &str| Gra { co: Co::Muzyka, tytul: tytul.into(), wykonawca: wykonawca.into(), okno: 0 };
        for (gra, slowa, tempo, ma_byc) in [
            (g("", "Kubek"), &smutne, 2.2, true),
            (g("", "Kubek"), &wesole, 1.2, false),
            (g("", "Kubek"), &None, 1.2, false),
            (g("", "Smutny kubek"), &None, 1.5, true),
            (g("", "Smutny kubek"), &None, 2.2, false),
            (g("", "Smutny kubek"), &wesole, 1.5, false),
            (g("", "You're Not Alone"), &None, 1.5, false),
            (g("", "Big Girls Don't Cry"), &None, 1.5, false),
            (g("", "No Kettle, No Cry"), &None, 1.2, false),
            (g("", "Kubek"), &linijki("Nie płacz i nie żegnaj mnie, będzie dobrze"), 1.2, false),
            // Wolna, ale o niczym smutnym, i jedno smutne słowo w kółko.
            (g("", "Kubek"), &linijki("Idziemy drogą przez zielony las"), 1.2, false),
            (g("", "Kubek"), &linijki("Nikt tu nie płacze, idziemy przez las"), 1.2, false),
            (g("Rihanna", "Stay"), &None, 0.0, true),
            (g("Jakiś Kanał", "Rihanna - Stay ft. Mikky Ekko (Official Video)"), &None, 0.0, true),
            (g("Ktoś inny", "Stay"), &None, 0.0, false),
            (g("Rihanna", "Umbrella"), &None, 0.0, false),
            (g("Hey", "Hey - Muka"), &None, 0.0, false),
        ] {
            assert_eq!(slowa::smutna(&gra, slowa.as_ref(), tempo), ma_byc, "{gra:?} {tempo}");
        }
        for g in crate::gatunki::gotowe() {
            let (mut z, mut sw) = (silnik(), Atrapa::default());
            z.g = g;
            z.seans.gra = gra(Co::Muzyka, "Kubek");
            z.seans.slowa = smutne.clone();
            let (mut faza, mut tanczyl, mut smutny, mut skok) = (0.0f32, 0, 0, 0.0f32);
            for i in 0..110 * 60 {
                faza = (faza + 1.5 / 60.0).fract();
                z.seans.rytm = Some(Rytm { tempo: 1.5, faza });
                przez(&mut z, &mut sw, 1.0 / 60.0, (0.0, 0.0));
                if i > 20 * 60 && let Stan::Tanczy(n) = z.stan {
                    tanczyl += 1;
                    smutny += (n >= 8 && z.poza.smutek > 0.3) as u32;
                    skok = skok.max(z.uklad.lot);
                }
                // W przerwach od tańca też nie robi salt.
                assert!(i < 20 * 60 || !matches!(z.stan, Stan::Trik(_) | Stan::Zabawa), "{}: {:?}", g.id, z.stan);
            }
            assert!(tanczyl > 300 && smutny * 10 > tanczyl * 9 && skok < 1.0, "{}: {smutny} z {tanczyl}, skok {skok}", g.id);
        }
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
    fn poznaje_temat_filmu_po_tytule() {
        for (t, ma_byc) in [
            ("Śmieszne koty i psy 2026", Some("film_zwierzeta")),
            ("Najlepszy KOTLET schabowy, przepis babci", Some("film_jedzenie")),
            ("Dlaczego niebo jest niebieskie?", Some("film_nauka")),
            ("Minecraft, odc. 12: budujemy zamek", Some("film_gry")),
            ("Automat do kawy", None),
            ("Hachiko: a Dog's Story (2009) Lektor PL", Some("film_smutny")),
            ("SHREK 2 cały film", Some("film_smieszny")),
            ("Titanic cały film lektor PL", Some("film_smutny")),
            ("Titanic: jak zatonął największy statek", None),
            ("Lśnienie (1980) HD", Some("film_straszny")),
            ("Kiler", Some("film_smieszny")),
            ("Najsmutniejsza scena w historii kina", Some("film_smutny")),
            ("Najśmieszniejsze wpadki", Some("film_smieszny")),
            ("Mój sad po przymrozkach", None),
            ("TOP 30 Rock Songs", None),
            ("Titanic - Netflix", Some("film_smutny")),
            ("Halloween 2025", None),
            ("Midsommar - zwiastun", Some("film_straszny")),
            ("Najbardziej wzruszające chwile", Some("film_smutny")),
            ("", None),
        ] {
            assert_eq!(temat(t), ma_byc, "{t}");
        }
        assert!(zaczyna("Kolęda na dobranoc", &SWIETA) && !zaczyna("Lato", &SWIETA));
        // Sekcje w plikach to dokładnie te, które umie wybrać kod.
        for g in crate::gatunki::gotowe() {
            for (s, _) in TEMATY {
                assert_eq!(teksty::sekcja(g.komentarze, s).is_empty(), teksty::sekcja(g.komentarze, "film").is_empty(), "{} [{s}]", g.id);
            }
        }
    }
    /// Zmyślona piosenka: śpiew od 20 s, po trzeciej linijce długa przerwa, a potem jeszcze jedna zwrotka.
    const PIOSENKA: &str = "[00:20.00] zielony kubek stoi na stole\n[00:23.00] a w kubku mieszka mały wiatr\n[00:26.00] hej\n[00:28.00]\n[00:45.00] dmucha w firanki całą noc\n[00:48.00] i nuci, że już pora spać\n";
    /// Gra od sekundy `od` do `do_`; w każdej klatce woła `co`.
    fn spiewaj(z: &mut Silnik, sw: &mut Atrapa, od: f32, do_: f32, mut co: impl FnMut(&Silnik, f32)) {
        for i in 0..((do_ - od) * 60.0) as u32 {
            let t = od + i as f32 / 60.0;
            z.seans.gra = gra(Co::Muzyka, "Kubek");
            z.seans.rytm = Some(Rytm { tempo: 2.0, faza: (t * 2.0).fract() });
            (z.seans.slowa, z.seans.sekunda) = (Some(Slowa::new(slowa::czytaj(PIOSENKA).unwrap())), Some(t + ZA_WCZESNIE));
            przez(z, sw, 1.0 / 60.0, (0.0, 0.0));
            co(z, t);
        }
    }
    fn widac(z: &Silnik) -> &str {
        z.dymek.as_ref().map_or("", |d| &d.tekst)
    }
    #[test]
    fn nutka_gasnie_razem_z_muzyka() {
        let (mut z, mut sw) = (silnik(), Atrapa::default());
        for i in 0..60 * 60 {
            z.seans.gra = gra(Co::Muzyka, "Kubek");
            z.seans.rytm = Some(Rytm { tempo: 2.0, faza: (i as f32 / 30.0).fract() });
            z.seans.do_napisu = z.seans.do_napisu.min(0.2);
            przez(&mut z, &mut sw, 1.0 / 60.0, (0.0, 0.0));
            if z.wybrzmialo().is_some_and(|n| n > 0) {
                break;
            }
        }
        assert!(z.wybrzmialo().is_some(), "nuci");
        let nucil = z.nr_dymka;
        (z.seans.gra, z.seans.rytm) = (None, None);
        przez(&mut z, &mut sw, 1.0, (0.0, 0.0));
        assert!(z.dymek.as_ref().is_none_or(|d| d.nr != nucil), "nuci bez muzyki");
        // Ani nie zaczyna nucić, zanim zdejmie słuchawki.
        for _ in 0..240 {
            z.seans.do_napisu = 0.0;
            przez(&mut z, &mut sw, 1.0 / 60.0, (0.0, 0.0));
            assert_eq!(z.wybrzmialo(), None);
        }
        // Zwykła odzywka już nigdy nie wygląda jak piosenka, ani od razu, ani gdy zdejmie słuchawki.
        for _ in 0..5 {
            z.mow_teraz("Miła ręka.".into());
            assert_eq!(z.wybrzmialo(), None);
            przez(&mut z, &mut sw, 3.0, (0.0, 0.0));
        }
    }
    #[test]
    fn spiewa_prawdziwe_slowa() {
        let (mut z, mut sw) = (silnik(), Atrapa::default());
        z.ust.gadanie_min = 0;
        // Najpierw tytuł, potem cisza do pierwszej linijki, bez własnych przyśpiewek.
        spiewaj(&mut z, &mut sw, 0.0, 19.65, |z, t| assert!(z.dymek.as_ref().is_none_or(|d| !d.slowa() && t < 13.0), "{t}: {}", widac(z)));
        let (nr, mut wiek, mut ile, mut pysk, mut widziane) = (z.nr_dymka, -1.0, 0, 0.0f32, vec![]);
        spiewaj(&mut z, &mut sw, 19.65, 27.0, |z, t| {
            let Some(d) = &z.dymek else { return assert!(t < 19.75, "mrugnął w {t}") };
            // Ten sam dymek z nowym tekstem: nie pojawia się od nowa i nie gaśnie.
            assert!(d.slowa() && d.wiek > wiek && d.zostalo > 0.3, "{t}: {} {} {wiek} {}", d.tekst, d.wiek, d.zostalo);
            wiek = d.wiek;
            let n = z.wybrzmialo().unwrap();
            if widziane.last() == Some(&d.tekst) {
                assert!(n >= ile);
            } else {
                assert_eq!(n, 0);
                widziane.push(d.tekst.clone());
            }
            (ile, pysk) = (n, pysk.max(z.poza.pysk));
        });
        assert!(widziane.len() == 3 && pysk > 0.3 && z.nr_dymka == nr, "{widziane:?} {pysk}");
        // Długa przerwa bez dymka, a po niej dalszy ciąg.
        spiewaj(&mut z, &mut sw, 30.0, 44.65, |z, t| assert!(z.dymek.is_none() || t < 30.5, "{t}: {}", widac(z)));
        spiewaj(&mut z, &mut sw, 45.0, 46.0, |z, t| assert!(widac(z).starts_with("dmucha") || t < 45.05));
        // Przewinięcie w tył i drobne cofnięcie zegara.
        spiewaj(&mut z, &mut sw, 21.0, 22.5, |z, _| assert!(widac(z).starts_with("zielony")));
        let n = z.wybrzmialo();
        spiewaj(&mut z, &mut sw, 22.2, 22.4, |z, _| assert_eq!(z.wybrzmialo(), n));
    }
    #[test]
    fn odzywki_i_przypomnienia_przed_slowami() {
        let (mut z, mut sw) = (silnik(), Atrapa::default());
        z.ust.gadanie_min = 0;
        spiewaj(&mut z, &mut sw, 0.0, 20.5, |_, _| ());
        assert!(widac(&z).starts_with("zielony") && z.bez_odzywki());
        // Linijka dopiero się pojawiła, a i tak ustępuje od razu, bez kolejki.
        z.mow("Hej!");
        assert!(widac(&z) == "Hej!" && z.kolejka.is_empty() && !z.bez_odzywki() && z.wybrzmialo().is_none());
        z.przypomnij("Woda!".into());
        spiewaj(&mut z, &mut sw, 20.5, 26.8, |z, _| assert!(matches!(widac(z), "Hej!" | "Woda!" | "hej"), "{}", widac(z)));
        z.przypomnij("Oczy!".into());
        assert!(widac(&z) == "Oczy!");
        spiewaj(&mut z, &mut sw, 45.0, 50.0, |_, _| ());
        assert!(widac(&z).starts_with("i nuci"));
        // Kliknięcie zamyka słowa do końca piosenki; wracają przy następnej.
        assert!(z.zamknij_dymek());
        spiewaj(&mut z, &mut sw, 20.0, 27.0, |z, _| assert!(z.dymek.is_none()));
        z.seans.od_nowa();
        spiewaj(&mut z, &mut sw, 10.0, 27.0, |z, _| assert!(!z.dymek.as_ref().is_some_and(|d| d.slowa()), "po pauzie wróciły"));
        (z.seans.tytul, z.seans.bez_slow) = ("Poprzednia".into(), "Poprzednia".into());
        z.dymek = None;
        spiewaj(&mut z, &mut sw, 10.0, 21.0, |_, _| ());
        assert!(widac(&z).starts_with("zielony"));
    }
    /// We wstępie zdąży powiedzieć, co o piosence myśli; tuż przed śpiewem już nie zaczyna.
    #[test]
    fn opinia_tylko_w_dlugiej_przerwie() {
        for (od, ma_byc) in [(5.0, 1), (15.0, 0)] {
            let (mut z, mut sw) = (silnik(), Atrapa::default());
            z.ust.gadanie_min = 0;
            spiewaj(&mut z, &mut sw, 0.0, 5.0, |_, _| ());
            (z.dymek, z.seans.do_napisu) = (None, 0.0);
            spiewaj(&mut z, &mut sw, od, od + 0.2, |_, _| ());
            assert_eq!(z.seans.napisow, ma_byc, "{od}");
        }
    }
    /// W meczu siedzi z popcornem w słuchawkach: słowa ustępują każdej odzywce i wracają po niej.
    #[test]
    fn podspiewuje_przy_ogladaniu() {
        let (mut z, mut sw) = (silnik(), Atrapa::default());
        (z.seans.podspiewuje, z.seans.bez_uwag) = (true, true);
        z.ogladaj_tutaj((900.0, 1000.0));
        przez(&mut z, &mut sw, 12.0, (0.0, 0.0));
        assert!(z.stan == Stan::Oglada && z.dymek.is_none() && z.poza.sluchawki == 0.0);
        spiewaj(&mut z, &mut sw, 0.0, 19.0, |z, t| assert!(z.dymek.is_none(), "{t}: {}", widac(z)));
        assert!(z.stan == Stan::Oglada && z.poza.sluchawki > 0.9 && z.moze_spiewac());
        spiewaj(&mut z, &mut sw, 19.0, 21.0, |_, _| ());
        assert!(widac(&z).starts_with("zielony") && z.bez_odzywki());
        z.mow_teraz("Rada".into());
        spiewaj(&mut z, &mut sw, 21.0, 23.0, |z, _| assert!(widac(z) == "Rada" && !z.bez_odzywki()));
        spiewaj(&mut z, &mut sw, 23.0, 25.5, |_, _| ());
        assert!(widac(&z).starts_with("a w kubku") && z.stan == Stan::Oglada, "{}", widac(&z));
        // Koniec piosenki: zdejmuje słuchawki i dalej ogląda.
        (z.seans.gra, z.seans.slowa) = (None, None);
        przez(&mut z, &mut sw, 2.0, (0.0, 0.0));
        assert!(z.dymek.is_none() && z.poza.sluchawki < 0.1 && z.stan == Stan::Oglada);
    }
    #[test]
    fn w_pauzie_slowa_stoja() {
        let (mut z, mut sw) = (silnik(), Atrapa::default());
        z.ust.gadanie_min = 0;
        spiewaj(&mut z, &mut sw, 0.0, 21.5, |_, _| ());
        let n = z.wybrzmialo();
        assert!(n.is_some());
        let pauza = |z: &mut Silnik| (z.seans.gra, z.seans.rytm, z.seans.slowa, z.seans.sekunda) = (None, None, None, None);
        pauza(&mut z);
        for _ in 0..4 * 60 {
            przez(&mut z, &mut sw, 1.0 / 60.0, (0.0, 0.0));
            assert!(widac(&z).starts_with("zielony") && z.wybrzmialo() == n && !z.seans.linijka.1);
        }
        // Wznowiona od razu śpiewa dalej, a po dłuższej pauzie zdejmuje słuchawki i dymek znika.
        spiewaj(&mut z, &mut sw, 21.5, 22.6, |z, _| assert!(widac(z).starts_with("zielony")));
        assert!(z.wybrzmialo() > n);
        pauza(&mut z);
        przez(&mut z, &mut sw, 7.0, (0.0, 0.0));
        assert!(z.dymek.is_none() && z.seans.co.is_none());
    }
    /// Tylko piosenka, tylko z rytmem i tylko przy włączonym przełączniku.
    #[test]
    fn o_slowa_pyta_tylko_dla_piosenki() {
        let (mut z, mut sw) = (silnik(), Atrapa::default());
        assert!(z.ust.slowa && z.szuka_slow().is_none());
        spiewaj(&mut z, &mut sw, 0.0, 5.0, |_, _| ());
        assert!(z.szuka_slow().is_some_and(|(g, wolno)| g.tytul == "Kubek" && wolno));
        z.ust.ukryty = true;
        assert!(z.szuka_slow().is_none(), "schowany nie pyta");
        z.ust.ukryty = false;
        // Bez rytmu to może być audycja: słowa już znane pokazuje, ale nie pyta.
        z.seans.rytm = None;
        assert!(z.szuka_slow().is_some_and(|x| !x.1));
        z.seans.rytm = Some(Rytm { tempo: 2.0, faza: 0.0 });
        type Zmiana = fn(&mut Silnik);
        let zmiany: [Zmiana; 7] = [
            |z| z.ust.slowa = false,
            |z| z.ust.napisy = false,
            |z| z.seans.gra = gra(Co::Film, "Film"),
            |z| z.seans.gra = gra(Co::Muzyka, ""),
            |z| z.seans.gra = None,
            |z| z.seans.co = None,
            |z| z.byl_nieobecny = true,
        ];
        for (i, f) in zmiany.into_iter().enumerate() {
            spiewaj(&mut z, &mut sw, 5.0, 8.0, |_, _| ());
            assert!(z.szuka_slow().is_some());
            let ust = z.ust.clone();
            f(&mut z);
            assert!(z.szuka_slow().is_none(), "{i}");
            (z.ust, z.byl_nieobecny) = (ust, false);
        }
    }
    #[test]
    fn tytul_bez_dopiskow() {
        assert_eq!(ladny_tytul("Zespół - Utwór (Official Video) [4K]"), "Zespół - Utwór");
        assert_eq!(ladny_tytul("Zespół - Utwór | Pop | Wytwórnia"), "Zespół - Utwór");
        assert_eq!(ladny_tytul("(Intro)"), "(Intro)");
        assert_eq!(ladny_tytul(&"a".repeat(80)).chars().count(), 46);
    }
}

//! League of Legends: zwierzak ogląda mecz z rogu ekranu i mówi, jaki przedmiot albo kartę sam by wziął.
//!
//! Wie tylko to, co gra sama udostępnia na tym komputerze (Live Client Data API), a nazwy kart czyta z obrazu.
//! Nie zagląda do pamięci gry, niczego w niej nie klika i nie rusza myszą. Procentów wygranych nie pokazuje nigdy, bo Riot na to nie pozwala; z bazy zostaje wybór i ocena S, A, B albo C.
pub mod dane;
pub mod karty;
mod linie;
pub mod rady;
mod sklep;

use crate::{
    aktualizacje::{lokalnie, zapisz_lokalnie},
    silnik::Silnik,
    teksty,
};
use dane::Baza;
use karty::Znaczek;
use rady::{Droga, QUESTY, Rada, Sytuacja};
use serde::Deserialize;
use std::{
    fs,
    sync::{
        Mutex,
        atomic::{AtomicU8, Ordering::Relaxed},
    },
    thread::sleep,
    time::{Duration, Instant},
};
use windows::Win32::{
    Foundation::HWND,
    System::Threading::{GetCurrentThread, SetThreadPriority, THREAD_PRIORITY_LOWEST},
    UI::WindowsAndMessaging::FindWindowW,
};
use windows::core::{HSTRING, PCWSTR, w};

macro_rules! kwestie {
    ($($id:literal)*) => {
        /// Id gatunku, kwestie po polsku i po angielsku. Tablica, bo tłumaczenie szuka pliku po adresie, a ten musi być jeden.
        static KWESTIE: &[(&str, &str, &str)] = &[$(($id, include_str!(concat!("kwestie/", $id, ".txt")), include_str!(concat!("en/kwestie/", $id, ".txt")))),*];
    };
}
fn kwestie(id: &str) -> &'static str {
    KWESTIE.iter().find(|k| k.0 == id).map_or("", |k| k.1)
}
/// Polskie pliki ligi z angielskimi odpowiednikami.
pub fn po_angielsku() -> impl Iterator<Item = (&'static str, &'static str)> {
    KWESTIE.iter().map(|k| (k.1, k.2)).chain([(OGOLNE, include_str!("en/ogolne.txt"))])
}
kwestie!("aksolotl" "alpaka" "bobr" "chomik" "dino" "fenek" "foka" "hipopotam" "jednorozec" "jez" "kaczka" "kangur" "kapibara" "koala" "kot" "krokodyl" "krolik"
    "krowka" "kucyk" "kurczak" "lampart" "lemur" "leniwiec" "lew" "lis" "malpka" "misio" "mysz" "nosorozec" "owieczka" "panda" "pandka" "papuga" "pies" "pingwin"
    "renifer" "slon" "smok" "sowa" "surykatka" "swinka" "szop" "tygrys" "wiewiorka" "wydra" "zaba" "zebra" "zolw" "zyrafa");
static OGOLNE: &str = include_str!("ogolne.txt");

/// Zdanie w stylu tego zwierzaka, a gdy sekcja jest wspólna, takie, jakie powiedziałby każdy.
pub fn tekst(z: &mut Silnik, id: &str, sekcja: &str) -> String {
    let swoje = teksty::sekcja(kwestie(id), sekcja);
    let (kto, lista) = if swoje.is_empty() { ("ogolne", teksty::sekcja(OGOLNE, sekcja)) } else { (id, swoje) };
    teksty::losuj(&mut z.worki, &format!("liga/{kto}/{sekcja}"), &lista).unwrap_or_default().to_string()
}

/// Karta, którą zwierzak by wziął, i gdzie leży.
#[derive(Clone, PartialEq, Debug, Default)]
pub struct Wybor {
    pub karta: (String, &'static str),
    /// Wszystkie nazwy i oceny od lewej do prawej; karta bez danych nie ma litery.
    pub oceny: Vec<(String, Option<char>)>,
    /// Linia gracza, pod którą są te oceny, np. „AP”.
    pub pod: Option<String>,
}
/// Ocena karty na tle wszystkich kart tej postaci.
fn litera(wszystkie: &std::collections::HashMap<u32, f32>, ta: f32) -> char {
    let lepsze = wszystkie.values().filter(|o| **o > ta).count() as f32 / wszystkie.len() as f32;
    match lepsze {
        ..0.1 => 'S',
        ..0.35 => 'A',
        ..0.7 => 'B',
        _ => 'C',
    }
}
/// Nowina z meczu; co i kiedy powiedzieć, decyduje `widz.rs`.
#[derive(Clone, PartialEq, Debug)]
pub enum Wiesc {
    /// Otworzył się program ligi.
    Klient,
    Konto { poziom: u32, ranga: Option<String>, wysoka: bool },
    /// Pierwsza odpowiedź gry.
    Start,
    Cel { postac: String, przedmioty: Vec<String> },
    Zabojstwo { pierwsza: bool, dobrze_idzie: bool },
    Seria(u32),
    CalaDruzyna,
    Smierc,
    Przedmiot { postac: String, rada: Rada, drogi: Vec<Droga> },
    /// Kupił gotowy przedmiot.
    Zakup { przedmiot: String },
    /// Kupił część czegoś innego, niż radził zwierzak; `cel` to nowy kierunek.
    Zmiana { przedmiot: String, cel: String },
    Koniec(bool),
}

const OGLADA: u8 = 1;
const RADZI: u8 = 2;
const SKLEP: u8 = 4;
static CHCE: AtomicU8 = AtomicU8::new(0);
/// Co kupić teraz, na pytanie gracza.
#[derive(Clone, Default, PartialEq, Debug)]
pub enum Teraz {
    #[default]
    Licze,
    Wylaczone,
    /// Nieznana postać, mapa bez danych albo brak internetu.
    BezDanych,
    Pelny,
    /// Rada i drogi do wyboru; pierwsza droga to ta z rady.
    Rada(Rada, Vec<Droga>),
}
/// Listy zakupów gotowe jeszcze przed grą; pierwsza to typ zwierzaka.
#[derive(Clone, PartialEq, Debug)]
pub struct Lista {
    pub postac: String,
    pub listy: Vec<Zakupy>,
    /// Te same listy naprawdę są już w sklepie gry.
    pub w_sklepie: bool,
}
/// Przedmioty w kolejności kupowania.
#[derive(Clone, PartialEq, Debug)]
pub struct Zakupy {
    pub tytul: String,
    pub opis: String,
    pub rzeczy: Vec<rady::Pozycja>,
}
/// Chwila meczu. Ładowanie i karty to stan, a nie nowina: zwierzak mógł akurat zniknąć, bo ktoś wyszedł z gry na pulpit.
pub struct Chwila {
    /// Okno trwającego meczu; 0 = nie ma.
    pub okno: isize,
    pub laduje: bool,
    /// Wybór kart, który wisi na ekranie.
    pub karty: Option<Wybor>,
    /// Litery do położenia na tych kartach.
    pub litery: Vec<Znaczek>,
    /// W poczekalni i na ekranie ładowania.
    pub lista: Option<Lista>,
    pub wiesci: Vec<Wiesc>,
    teraz: Teraz,
    /// Droga wskazana kliknięciem: miejsce listy w `rady::zestawy` i cel.
    wybrana: Option<(Option<usize>, u32)>,
}
impl Chwila {
    const fn nowa(okno: isize) -> Self {
        Chwila { okno, laduje: false, karty: None, litery: vec![], lista: None, wiesci: vec![], teraz: Teraz::Licze, wybrana: None }
    }
}
static WSPOLNE: Mutex<Chwila> = Mutex::new(Chwila::nowa(0));
pub fn teraz() -> Teraz {
    WSPOLNE.lock().map(|w| w.teraz.clone()).unwrap_or_default()
}
/// Gracz wskazał drogę, klikając zwierzaka.
pub fn wybierz_droge(droga: (Option<usize>, u32)) {
    zmien(|w| w.wybrana = Some(droga));
}

pub fn ustaw(oglada: bool, radzi: bool, sklep: bool) {
    CHCE.store(oglada as u8 * OGLADA | radzi as u8 * RADZI | sklep as u8 * SKLEP, Relaxed);
}
/// Stan meczu i nowiny od ostatniego pytania.
pub fn nowiny() -> Chwila {
    WSPOLNE.lock().map_or(Chwila::nowa(0), |mut w| Chwila { okno: w.okno, laduje: w.laduje, karty: w.karty.clone(), litery: w.litery.clone(), lista: w.lista.clone(), wiesci: std::mem::take(&mut w.wiesci), ..Chwila::nowa(0) })
}
fn zmien(co: impl FnOnce(&mut Chwila)) {
    if let Ok(mut w) = WSPOLNE.lock() {
        co(&mut w);
    }
}
fn powiedz(co: Wiesc) {
    zmien(|w| w.wiesci.push(co));
}

/// Port, pod którym odpowiada mecz. W budowie do prób można wskazać udawaną grę.
fn port() -> u16 {
    if cfg!(debug_assertions) { std::env::var("PULPET_LIGA_PORT").ok().and_then(|p| p.parse().ok()).unwrap_or(2999) } else { 2999 }
}
fn klasa_gry() -> HSTRING {
    let probna = if cfg!(debug_assertions) { std::env::var("PULPET_LIGA_KLASA").ok() } else { None };
    HSTRING::from(probna.unwrap_or("RiotWindowClass".into()))
}
/// Program ligi ma naraz kilkanaście okien o tej nazwie, więc liczy się tylko to, czy jest jakiekolwiek.
fn klient_otwarty() -> bool {
    let probny = cfg!(debug_assertions) && std::env::var_os("PULPET_LIGA_KLIENT").is_some();
    probny || okno(&HSTRING::from("RCLIENT"), w!("League of Legends")).is_some()
}
/// Otwarty jest sam program ligi, bez meczu. Patrzy tylko, czy takie okno istnieje, więc wolno o to pytać także bez zgody na oglądanie.
pub fn w_poczekalni() -> bool {
    klient_otwarty() && okno(&klasa_gry(), PCWSTR::null()).is_none()
}
fn okno(klasa: &HSTRING, tytul: PCWSTR) -> Option<HWND> {
    unsafe { FindWindowW(klasa, tytul) }.ok().filter(|h| !h.is_invalid())
}

// ---------- To, co mówi gra ----------
#[derive(Deserialize, Default, Clone)]
#[serde(default, rename_all = "camelCase")]
pub struct Mecz {
    active_player: Ja,
    all_players: Vec<Gracz>,
    events: Zdarzenia,
    game_data: Gra,
}
#[derive(Deserialize, Default, Clone)]
#[serde(default, rename_all = "camelCase")]
struct Ja {
    current_gold: f32,
    summoner_name: String,
    riot_id: String,
}
#[derive(Deserialize, Default, Clone)]
#[serde(default, rename_all = "camelCase")]
struct Gracz {
    champion_name: String,
    raw_champion_name: String,
    is_dead: bool,
    items: Vec<Mam>,
    scores: Wynik,
    summoner_name: String,
    riot_id: String,
    riot_id_game_name: String,
    team: String,
}
#[derive(Deserialize, Default, Clone)]
#[serde(default)]
struct Mam {
    #[serde(rename = "itemID")]
    nr: u32,
    count: u32,
    slot: u32,
}
#[derive(Deserialize, Default, Clone, Copy)]
#[serde(default)]
struct Wynik {
    kills: u32,
    deaths: u32,
    assists: u32,
}
#[derive(Deserialize, Default, Clone)]
#[serde(default, rename_all = "camelCase")]
struct Gra {
    game_time: f32,
    map_number: u32,
}
#[derive(Deserialize, Default, Clone)]
#[serde(default)]
struct Zdarzenia {
    #[serde(rename = "Events")]
    lista: Vec<Zdarzenie>,
}
#[derive(Deserialize, Default, Clone)]
#[serde(default, rename_all = "PascalCase")]
struct Zdarzenie {
    #[serde(rename = "EventID")]
    nr: i64,
    event_name: String,
    killer_name: String,
    kill_streak: u32,
    recipient: String,
    acing_team: String,
    result: String,
}
impl Mecz {
    fn ja(&self) -> Option<&Gracz> {
        let a = &self.active_player;
        self.all_players.iter().find(|g| !a.riot_id.is_empty() && g.riot_id == a.riot_id || !a.summoner_name.is_empty() && g.summoner_name == a.summoner_name)
    }
}
impl Gracz {
    /// `game_character_displayname_DrMundo` → `drmundo`.
    fn id(&self) -> String {
        self.raw_champion_name.rsplit('_').next().unwrap_or_default().to_lowercase()
    }
    fn to_on(&self, imie: &str) -> bool {
        !imie.is_empty() && [&self.riot_id_game_name, &self.riot_id, &self.summoner_name].iter().any(|n| *n == imie)
    }
}

/// Howling Abyss: tylko tu są karty z ARAM: Mayhem.
const OTCHLAN: u32 = 12;
/// Tyle sekund od początku stoi się jeszcze w sklepie.
const POCZATEK: f32 = 90.0;

/// Pamięta poprzednią chwilę meczu i z różnicy robi nowiny.
#[derive(Default)]
pub struct Sedzia {
    byl: Option<(Wynik, bool)>,
    zdarzenie: i64,
    pub koniec: bool,
    /// Ostatnia rada i kiedy padła, w sekundach meczu.
    rada: Option<(Rada, f32)>,
    /// Przedmiot, o którym już było „stać cię na cały”.
    ogloszony: u32,
    wstal: f32,
    pub postac: String,
    pub nr_postaci: u32,
    pub teraz: Teraz,
    /// Teraz może wisieć wybór kart: na początku, po śmierci i chwilę po powrocie.
    pub czas_kart: bool,
    /// Plan na mecz już padł albo jest na niego za późno.
    po_planie: bool,
    /// Plecak z poprzedniego spojrzenia.
    plecak: Option<Vec<u32>>,
    /// Trwające zakupy: drogi, które były do wyboru przed nimi, co przybyło i kiedy ostatnio.
    /// Na końcu to, co kupione dokładnie tak, jak radziła pierwsza karta w chwili zakupu.
    zakupy: Option<(Vec<Droga>, Vec<u32>, f32, Vec<u32>)>,
    /// Dokąd zmierza gracz, gdy kupuje po swojemu.
    cel: Option<u32>,
    /// Lista, którą poszedł gracz; bez niej wybiera zwierzak.
    droga: Option<usize>,
    /// Lista z tej drogi; pod nią ocenia karty.
    pub linia: Option<rady::Zestaw>,
    /// Cel wskazany przez gracza, a nie wyliczony.
    wprost: Option<u32>,
    /// Wybór kliknięciem widać już w dymku, więc rada o nim nic nie mówi.
    po_cichu: bool,
    /// Przedmioty, które już pochwalił.
    pochwalone: Vec<u32>,
    /// Numery kart z ostatniego wyboru i questy, które mogły z niego wyjść.
    oferta: Vec<u32>,
    questy: rady::Questy,
    /// Złoto z poprzedniego spojrzenia: po nim widać, czy rzecz jest kupiona, czy podarowana.
    zloto: f32,
    sprzedane: Vec<u32>,
}
impl Sedzia {
    /// Karty, które właśnie wiszą do wyboru. Następny wybór zapomina questy z poprzedniego, chyba że gracz już któryś robi.
    pub fn widac_karty(&mut self, nry: &[u32]) {
        // Kursor zasłania nazwę karty, więc mniej tych samych kart to wciąż ten sam wybór.
        if nry.iter().all(|k| self.oferta.contains(k)) {
            return;
        }
        self.oferta = nry.to_vec();
        for (q, z) in QUESTY.iter().zip(&mut self.questy).filter(|(_, z)| **z != Some(true)) {
            let jest = q.karty.iter().any(|k| nry.contains(k)).then_some(false);
            if jest > *z {
                // Doszła nowa droga, więc rada pada jeszcze raz.
                self.rada = None;
            }
            *z = jest;
        }
    }
    /// Gracz poszedł tą drogą, więc rady idą za nim.
    fn idz(&mut self, (droga, cel): (Option<usize>, u32)) {
        self.droga = droga.or(self.droga);
        (self.cel, self.wprost) = (Some(cel), Some(cel));
    }
    /// Czy lista wskazana przed meczem jest dla tej postaci: tuż przed startem można się jeszcze zamienić.
    fn pasuje(&self, (lista, rzecz): (Option<usize>, u32), m: &Mecz, baza: Option<&Baza>) -> bool {
        let (None, Some(nr), Some(b), Some(ja)) = (&self.byl, lista, baza, m.ja()) else { return true };
        rady::zestawy(b, &ja.id(), m.game_data.map_number).get(nr).is_some_and(|z| z.rzeczy.first() == Some(&rzecz))
    }
    /// Droga wskazana kliknięciem, także jeszcze na ekranie ładowania.
    pub fn wskaz(&mut self, droga: (Option<usize>, u32)) {
        // Kliknięcie jest późniejsze niż zakupy, o których jeszcze nie zdążył pomyśleć.
        self.zakupy = None;
        self.idz(droga);
        self.po_cichu = self.byl.is_some();
    }
    /// Trzy pierwsze cele, raz na początku; dane mogą dojść chwilę po starcie.
    fn zaplanuj(&mut self, m: &Mecz, ja: &Gracz, baza: Option<&Baza>, w: &mut Vec<Wiesc>) {
        let Some(b) = baza.filter(|_| !std::mem::replace(&mut self.po_planie, baza.is_some())) else { return };
        let przedmioty = if m.game_data.game_time < POCZATEK { rady::plan(b, &sytuacja(m, ja, None)) } else { vec![] };
        if !przedmioty.is_empty() {
            w.push(Wiesc::Cel { postac: self.postac.clone(), przedmioty });
        }
    }
    pub fn krok(&mut self, m: &Mecz, baza: Option<&Baza>) -> Vec<Wiesc> {
        let mut w = vec![];
        let Some(ja) = m.ja() else { return w };
        let t = m.game_data.game_time;
        // Dane mogły dojść dopiero w środku meczu.
        self.nr_postaci = baza.and_then(|b| b.postacie.get(&ja.id())).map_or(self.nr_postaci, |p| p.nr);
        let nowe: Vec<_> = m.events.lista.iter().filter(|z| z.nr > self.zdarzenie || self.byl.is_none() && z.nr == 0).collect();
        let ostatnie = m.events.lista.iter().map(|z| z.nr).max().unwrap_or(0);
        let Some((przed, martwy)) = self.byl.replace((ja.scores, ja.is_dead)) else {
            // Pierwsze spojrzenie na mecz: to, co było wcześniej, już nie jest nowiną.
            self.zdarzenie = ostatnie;
            (self.postac, self.wstal) = (ja.champion_name.clone(), -99.0);
            w.push(Wiesc::Start);
            self.zaplanuj(m, ja, baza, &mut w);
            self.obejrzyj_zakupy(m, ja, baza, &mut w);
            self.doradz(m, ja, baza, t < POCZATEK || ja.is_dead, false, &mut w);
            self.czas_kart = m.game_data.map_number == OTCHLAN && (t < POCZATEK + 60.0 || ja.is_dead);
            return w;
        };
        self.zdarzenie = ostatnie;
        self.zaplanuj(m, ja, baza, &mut w);
        if martwy && !ja.is_dead {
            self.wstal = t;
        }
        let seria = nowe.iter().filter(|z| z.event_name == "Multikill" && ja.to_on(&z.killer_name)).map(|z| z.kill_streak).max().filter(|ile| *ile >= 3);
        let k = ja.scores;
        if let Some(ile) = seria {
            w.push(Wiesc::Seria(ile));
        } else if k.kills > przed.kills {
            w.push(Wiesc::Zabojstwo {
                pierwsza: nowe.iter().any(|z| z.event_name == "FirstBlood" && ja.to_on(&z.recipient)),
                dobrze_idzie: k.kills + k.assists >= 8 && k.kills + k.assists >= 4 * k.deaths.max(1),
            });
        }
        if nowe.iter().any(|z| z.event_name == "Ace" && z.acing_team == ja.team) {
            w.push(Wiesc::CalaDruzyna);
        }
        let zginal = ja.is_dead && !martwy;
        if zginal {
            w.push(Wiesc::Smierc);
        }
        self.obejrzyj_zakupy(m, ja, baza, &mut w);
        self.doradz(m, ja, baza, t < POCZATEK || ja.is_dead, zginal, &mut w);
        self.czas_kart = m.game_data.map_number == OTCHLAN && (t < POCZATEK + 60.0 || ja.is_dead || t - self.wstal < 12.0);
        if !self.koniec && let Some(z) = nowe.iter().find(|z| z.event_name == "GameEnd") {
            self.koniec = true;
            w.push(Wiesc::Koniec(z.result == "Win"));
        }
        w
    }
    /// Zakupy komentuje raz, gdy gracz skończy klikać w sklepie.
    fn obejrzyj_zakupy(&mut self, m: &Mecz, ja: &Gracz, baza: Option<&Baza>, w: &mut Vec<Wiesc>) {
        let wydane = std::mem::replace(&mut self.zloto, m.active_player.current_gold) - m.active_player.current_gold;
        let Some(b) = baza else {
            // Kupionego przy wyłączonych radach nie komentuje po ich włączeniu.
            (self.plecak, self.zakupy) = (None, None);
            return;
        };
        let (t, mut s) = (m.game_data.game_time, Sytuacja { droga: self.droga, questy: self.questy, ..sytuacja(m, ja, None) });
        let mam = rady::ze_sklepu(b, &s);
        let Some(mut stare) = self.plecak.replace(mam.clone()) else { return };
        let mut nowe = mam.clone();
        nowe.retain(|i| stare.iter().position(|s| s == i).map(|p| stare.swap_remove(p)).is_none());
        // Gotowa rzecz, która zniknęła za część ceny, jest sprzedana. Cofnięty zakup oddaje całe złoto albo części, a ulepszona siedzi w nowej.
        self.sprzedane.retain(|i| !nowe.contains(i));
        let gotowe: Vec<_> = stare.iter().copied().filter(|i| b.rzeczy.get(i).is_some_and(|r| r.gotowa() || r.buty())).filter(|i| !nowe.iter().any(|n| rady::zawiera(b, *n, *i))).collect();
        // Ta sama chwila mogła zmieścić i zakup, więc jego cena wraca do rachunku.
        if rady::koszt(b, &nowe, &mut stare.clone()) as f32 - wydane < 0.85 * gotowe.iter().map(|i| b.rzeczy[i].cena as f32).sum::<f32>() {
            self.sprzedane.extend(gotowe);
        }
        s.sprzedane.clone_from(&self.sprzedane);
        // Część, która wróciła po cofnięciu złożonego przedmiotu, to nie zakup.
        nowe.retain(|i| !stare.iter().any(|s| rady::zawiera(b, *s, *i)));
        // Część, za którą nie ubyło złota, to prezent za kartę z questem: teraz wiadomo, że gracz ją ma.
        let cena = |i: &u32| b.rzeczy.get(i).map_or(0, |r| r.cena);
        let koszt = rady::koszt(b, &nowe, &mut stare) - stare.iter().map(|i| cena(i) * 7 / 10).sum::<i32>();
        for (nr, q) in QUESTY.iter().enumerate().filter(|(nr, _)| self.questy[*nr] == Some(false)).collect::<Vec<_>>() {
            if let Some(dar) = q.dar.filter(|d| nowe.contains(d) && wydane < (koszt - cena(d) / 2) as f32) {
                self.questy[nr] = Some(true);
                nowe.retain(|i| *i != dar);
                self.dalej_w_quescie(q, &mam);
            }
        }
        if !nowe.is_empty() && !self.po_cichu {
            let drogi = if let Teraz::Rada(_, d) = &self.teraz { d.clone() } else { vec![] };
            let z = self.zakupy.get_or_insert((drogi.clone(), vec![], t, vec![]));
            z.3.extend(drogi.first().map(|d| d.teraz.nr).filter(|i| nowe.contains(i)));
            z.1.extend(nowe);
            z.2 = t;
        }
        let Some((drogi, nowe, _, po_kolei)) = self.zakupy.take_if(|z| t - z.2 > 1.5) else { return };
        // Kupione, więc następna rada nie musi czekać.
        if let Some(r) = &mut self.rada {
            r.1 = f32::MIN;
        }
        // Mikstury i oddane zakupy się nie liczą; z reszty najdroższy.
        let mut nowe: Vec<_> = nowe.into_iter().filter(|i| mam.contains(i)).filter_map(|i| Some((i, b.rzeczy.get(&i)?))).filter(|(_, r)| !r.tag("Consumable") && !r.tag("Trinket")).collect();
        nowe.sort_by_key(|(_, r)| -r.cena);
        let Some(&(nr, r)) = nowe.first() else { return };
        let (caly, dotad) = (r.gotowa() || r.buty(), drogi.first().map_or(0, |d| d.cel));
        // Cofnięta sprzedaż oddaje rzecz, o której już mówił.
        if caly && !self.pochwalone.contains(&nr) {
            self.pochwalone.push(nr);
            w.push(Wiesc::Zakup { przedmiot: r.nazwa.clone() });
        }
        // Buty są w każdej drodze, więc żadnej nie wskazują. Część drogi wybranej wcześniej niczego nie zmienia.
        let idzie = nowe.iter().filter(|(i, r)| !r.tag("Boots") && !po_kolei.contains(i)).find_map(|(i, r)| {
            let zostaje = self.droga.is_some() && rady::zawiera(b, dotad, *i);
            let gdzie = if zostaje { Some((self.droga, dotad)) } else { rady::wybral(b, &drogi, &mam, *i) };
            gdzie.map(|g| (g, *r))
        });
        // Kto kupił cały przedmiot z pierwszej karty, zostaje przy jej liście, a nie przy tej, do której później pasuje nazwa.
        if caly && po_kolei.contains(&nr) && self.droga.is_none() && let Some(d) = drogi.first() {
            self.droga = d.nr;
        }
        match idzie {
            Some(((_, cel), _)) if cel == dotad => {}
            Some(((droga, cel), czesc)) => {
                // Dalsza rzecz z tej samej drogi zmienia tylko kolejność.
                self.idz((droga.filter(|_| droga != drogi[0].nr), cel));
                if !caly {
                    w.push(Wiesc::Zmiana { przedmiot: czesc.nazwa.clone(), cel: b.rzeczy[&cel].nazwa.clone() });
                }
            }
            // Buty nic nie znaczą, a część z którejś karty to za mało, żeby porzucić to, co już zaczęte.
            None if r.tag("Boots") || po_kolei.contains(&nr) || drogi.iter().any(|d| rady::zawiera(b, d.cel, nr)) => {}
            None if caly => self.droga = rady::lepsza_lista(b, &s, nr).or(self.droga),
            None => {
                if let Some(nowy) = rady::w_strone(b, &s, nr, dotad) {
                    (self.cel, self.droga) = (Some(nowy.nr), rady::lepsza_lista(b, &s, nowy.nr).or(self.droga));
                    w.push(Wiesc::Zmiana { przedmiot: r.nazwa.clone(), cel: nowy.cel });
                }
            }
        }
        // Kto kupuje to, co radziła karta z questem, ten go robi. Nie przy nagrodzie za kilka rzeczy: jedną z nich kupuje się i bez questa, a drugiej gra by wtedy nie sprzedała. Po jednej rzeczy z questa pora na następną.
        let cel = self.cel.unwrap_or(dotad);
        let robi = drogi.iter().any(|d| d.jaka == "quest?" && d.cel == cel) && nowe.iter().any(|(i, _)| *i == cel || rady::zawiera(b, cel, *i));
        for (i, q) in QUESTY.iter().enumerate() {
            // Dwóch takich rzeczy naraz sklep bez questa nie sprzeda.
            let dwie = q.nagroda.is_some() && q.rzeczy.iter().filter(|r| mam.contains(r)).count() > 1;
            if (dwie || robi && q.nagroda.is_none() && q.rzeczy.contains(&cel)) && q.dar.is_none() && self.questy[i].is_some() {
                self.questy[i] = Some(true);
            }
            if self.questy[i] == Some(true) && q.rzeczy.contains(&nr) {
                self.dalej_w_quescie(q, &mam);
            }
        }
    }
    fn dalej_w_quescie(&mut self, q: &rady::Quest, mam: &[u32]) {
        if let Some(brak) = q.rzeczy.iter().find(|i| !mam.contains(i)) {
            self.idz((None, *brak));
        }
    }
    /// W sklepie mówi od razu i drugi raz dopiero, gdy rada się zmieni. Poza sklepem tylko wtedy, gdy uzbiera się na cały przedmiot.
    fn doradz(&mut self, m: &Mecz, ja: &Gracz, baza: Option<&Baza>, w_sklepie: bool, od_nowa: bool, w: &mut Vec<Wiesc>) {
        let t = m.game_data.game_time;
        let po_cichu = std::mem::take(&mut self.po_cichu);
        let Some(b) = baza else { return };
        let cel = self.cel.take().or(if let Teraz::Rada(r, _) = &self.teraz { Some(r.nr) } else { None });
        let s = Sytuacja { droga: self.droga, wprost: cel.is_some() && cel == self.wprost, questy: self.questy, sprzedane: self.sprzedane.clone(), ..sytuacja(m, ja, cel) };
        self.linia = self.droga.and_then(|i| rady::zestawy(b, &s.postac, s.mapa).into_iter().nth(i));
        let Some(rada) = rady::przedmiot(b, &s) else {
            self.teraz = if rady::pelny(b, &s) { Teraz::Pelny } else { Teraz::BezDanych };
            return;
        };
        let drogi = rady::drogi(b, &s, &rada);
        self.teraz = Teraz::Rada(rada.clone(), drogi.clone());
        if po_cichu {
            if rada.caly {
                self.ogloszony = rada.nr;
            }
            self.rada = Some((rada, t));
            return;
        }
        // W ARAM-ie żywy nie kupi, więc nie ma o czym mówić.
        let powrot = rada.caly && rada.nr != self.ogloszony && m.game_data.map_number != OTCHLAN;
        let inna = self.rada.as_ref().is_none_or(|(r, kiedy)| (r.nr, &r.kup) != (rada.nr, &rada.kup) && t - kiedy > 6.0);
        // Bez złota na cokolwiek mówi tylko raz, zaraz po śmierci.
        // Póki trwają zakupy, nowa rada czeka na ich koniec.
        if w_sklepie && od_nowa || self.zakupy.is_none() && (w_sklepie && inna && rada.kup.is_some() || powrot) {
            if rada.caly {
                self.ogloszony = rada.nr;
            }
            self.rada = Some((rada.clone(), t));
            w.push(Wiesc::Przedmiot { postac: self.postac.clone(), rada, drogi });
        }
    }
}
fn sytuacja(m: &Mecz, ja: &Gracz, cel: Option<u32>) -> Sytuacja {
    Sytuacja {
        postac: ja.id(),
        mapa: m.game_data.map_number,
        zloto: m.active_player.current_gold as i32,
        mam: ja.items.iter().flat_map(|i| std::iter::repeat_n(i.nr, i.count.max(1) as usize)).collect(),
        // Siódme miejsce jest na totem albo ciastko dla poro.
        wolne: 6usize.saturating_sub(ja.items.iter().filter(|i| i.slot < 6).count()),
        cel,
        droga: None,
        wprost: false,
        questy: Default::default(),
        sprzedane: vec![],
        wrogowie: m.all_players.iter().filter(|g| g.team != ja.team).map(Gracz::id).collect(),
    }
}

/// Najlepsza z kart na ekranie, dla linii gracza, jeśli już ją wybrał; karta nieznana u tej postaci dostaje średnią z innych.
pub fn wybierz(b: &Baza, nr: u32, linia: Option<&rady::Zestaw>, na_ekranie: &[karty::Widoczna]) -> Option<Wybor> {
    let swoje = b.karty.get(&nr)?;
    let zmiana = linia.and_then(|z| linie::zmiana(b, nr, &z.rzeczy));
    let ta = |k: u32| Some(swoje.get(&k).or_else(|| b.karty_ogolnie.get(&k))? + zmiana.as_ref().map_or(0.0, |z| z(k)));
    let oceny = &swoje.keys().filter_map(|k| Some((*k, ta(*k)?))).collect();
    let ocena = |i: usize| ta(b.nazwy_kart[i].nr);
    let najlepsza = na_ekranie.iter().filter_map(|(i, gdzie)| Some((ocena(*i)?, i, gdzie))).max_by(|a, b| a.0.total_cmp(&b.0))?;
    let oceny = na_ekranie.iter().map(|(i, _)| (b.nazwy_kart[*i].nazwa.clone(), ocena(*i).map(|o| litera(oceny, o)))).collect();
    let pod = linia.filter(|z| zmiana.is_some() && z.styl != "Mix" && !(z.styl == "AD" && linie::styl(&b.rzeczy, z.rzeczy.iter().map(|i| (*i, 1.0))).is_some_and(|s| linie::ap(&s) > 0.4))).map(|z| rady::nazwa(z.styl, None).0);
    Some(Wybor { karta: (b.nazwy_kart[*najlepsza.1].nazwa.clone(), najlepsza.2), oceny, pod })
}
/// Czy karty zmieniły się tak, że trzeba odezwać się od nowa; `dlugo` to ile sekund odczyt jest taki sam.
fn inne_karty(widzi: &[karty::Widoczna], teraz: &[karty::Widoczna], dlugo: f32, mowi: &Option<Wybor>, wybor: &Option<Wybor>) -> bool {
    let karta = |w: &Option<Wybor>| w.as_ref().map(|w| w.karta.clone());
    let same_znane = teraz.iter().all(|k| widzi.contains(k));
    // Komplet kart mówi sam za siebie; gdy jednej brakuje, upewnia się, że naprawdę jej nie odczyta. Zasłoniętej myszą daje więcej czasu.
    // Te same karty, a odpowiedź inna: gracz zmienił linię zakupem albo kliknięciem tuż przed kartami.
    teraz == widzi && wybor != mowi || teraz != widzi && (teraz.len() == karty::ile_lezy(teraz) || dlugo >= if same_znane { 5.0 } else { 2.0 }) && !(same_znane && karta(mowi) == karta(wybor))
}

// ---------- Konto: poziom i ranga ----------
/// Wartość z pliku ustawień Riotu, np. `locale: "en_US"`.
fn z_instalacji(klucz: &str) -> Option<String> {
    let plik = format!("{}\\Riot Games\\Metadata\\league_of_legends.live\\league_of_legends.live.product_settings.yaml", std::env::var("ProgramData").ok()?);
    let t = fs::read_to_string(plik).ok()?;
    let l = t.lines().map(str::trim).find_map(|l| l.strip_prefix(klucz)?.strip_prefix(": "))?;
    Some(l.trim_matches('"').to_string())
}
fn jezyk() -> String {
    z_instalacji("locale").filter(|j| j.len() == 5 && j.is_ascii()).unwrap_or("en_US".into())
}
/// Program ligi zostawia obok siebie klucz do rozmowy na tym komputerze, ważny do zamknięcia. Trafia tylko z powrotem do niego.
fn dostep() -> Option<(u16, String)> {
    let probny = if cfg!(debug_assertions) { std::env::var("PULPET_LIGA_KLIENT").ok() } else { None };
    let plik = probny.or_else(|| Some(format!("{}/lockfile", z_instalacji("product_install_full_path")?)))?;
    let klucz = fs::read_to_string(plik).ok()?;
    let mut czesci = klucz.split(':').skip(2);
    let (port, haslo) = (czesci.next()?.parse().ok()?, czesci.next()?);
    Some((port, format!("Authorization: Basic {}\r\n", base64(format!("riot:{haslo}").as_bytes()))))
}
fn klient(sciezka: &str) -> Option<Vec<u8>> {
    let (port, naglowek) = dostep()?;
    lokalnie(port, sciezka, &naglowek).ok()
}
/// Numer postaci wybranej w poczekalni; `None` = nie trwa wybór albo jeszcze żadnej nie ma.
fn wybrana_postac() -> Option<u32> {
    serde_json::from_slice::<u32>(&klient("/lol-champ-select/v1/current-champion")?).ok().filter(|nr| *nr > 0)
}
/// Mapa, na której odbędzie się mecz.
fn mapa_meczu() -> Option<u32> {
    #[derive(Deserialize, Default)]
    #[serde(default)]
    struct Mapa {
        id: u32,
    }
    #[derive(Deserialize)]
    struct Przebieg {
        map: Mapa,
    }
    serde_json::from_slice::<Przebieg>(&klient("/lol-gameflow/v1/session")?).ok().map(|p| p.map.id).filter(|m| *m > 0)
}
fn lista(b: &Baza, nr: u32, mapa: u32) -> Option<Lista> {
    let (id, p) = b.postacie.iter().find(|p| p.1.nr == nr)?;
    let zakupy = |(tytul, opis), v: &[u32]| Zakupy { tytul, opis, rzeczy: v.iter().map(|i| rady::pozycja(b, *i, b.rzeczy[i].cena, false)).collect() };
    let mut listy: Vec<_> = rady::zestawy(b, id, mapa).iter().map(|z| zakupy(rady::nazwa(z.styl, z.inna(b)), &z.rzeczy)).collect();
    if listy.is_empty() {
        listy.push(zakupy(Default::default(), &rady::lista(b, id, mapa)));
    }
    (listy[0].rzeczy.len() > 2).then(|| Lista { postac: p.nazwa.clone(), listy, w_sklepie: false })
}
fn konto() -> Option<Wiesc> {
    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct Przywolywacz {
        summoner_level: u32,
    }
    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct Rangi {
        queue_map: std::collections::HashMap<String, Ranga>,
    }
    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase", default)]
    #[derive(Default)]
    struct Ranga {
        tier: String,
        division: String,
        league_points: i32,
    }
    let poziom = serde_json::from_slice::<Przywolywacz>(&klient("/lol-summoner/v1/current-summoner")?).ok()?.summoner_level;
    let rangi = serde_json::from_slice::<Rangi>(&klient("/lol-ranked/v1/current-ranked-stats")?).ok()?.queue_map;
    let r = ["RANKED_SOLO_5x5", "RANKED_FLEX_SR"].iter().filter_map(|k| rangi.get(*k)).find(|r| !matches!(r.tier.as_str(), "" | "NONE" | "UNRANKED"));
    let (ranga, wysoka) = r.map_or((None, false), |r| {
        let nazwa = r.tier[..1].to_uppercase() + &r.tier[1..].to_lowercase();
        let bez_dywizji = matches!(r.tier.as_str(), "MASTER" | "GRANDMASTER" | "CHALLENGER");
        let dywizja = if bez_dywizji { String::new() } else { format!(" {}", r.division) };
        (Some(format!("{nazwa}{dywizja}, {} LP", r.league_points)), bez_dywizji || r.tier == "DIAMOND")
    });
    Some(Wiesc::Konto { poziom, ranga, wysoka })
}
fn base64(b: &[u8]) -> String {
    const Z: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut s = String::new();
    for k in b.chunks(3) {
        let n = k.iter().fold(0u32, |n, x| n << 8 | *x as u32) << (8 * (3 - k.len()));
        for i in 0..4 {
            s.push(if i <= k.len() { Z[(n >> (18 - 6 * i) & 63) as usize] as char } else { '=' });
        }
    }
    s
}

// ---------- Wątek w tle ----------
/// Otwarty program ligi i to, co już wiadomo o koncie.
struct Klient {
    kiedy: Instant,
    proby: u8,
    konto: Option<Wiesc>,
    /// Postać z poczekalni.
    wybrana: Option<u32>,
    baza: Option<Baza>,
    /// Zestawy, które mają trafić do sklepu, ile zostało prób i co program ligi miał przy poprzednim spojrzeniu.
    sklep: Option<(sklep::Zestawy, u8, serde_json::Value)>,
    /// Czy przy poprzednim spojrzeniu wolno było pisać do sklepu.
    pisze: bool,
    /// Kiedy znowu wolno pobierać dane, których brakuje.
    pobierz: Instant,
    pobiera: Option<std::thread::JoinHandle<Option<Baza>>>,
    /// Lista na najbliższy mecz i kiedy ostatnio była aktualna.
    lista: Option<(Lista, Instant)>,
}
impl Klient {
    fn nowy() -> Self {
        let teraz = Instant::now();
        Klient { kiedy: teraz, proby: 0, konto: None, wybrana: None, baza: None, sklep: None, pisze: false, pobierz: teraz, pobiera: None, lista: None }
    }
    /// W poczekalni układa listę zakupów, i od nowa po każdej zmianie postaci.
    fn poczekalnia(&mut self, sklep: bool) {
        let postac = wybrana_postac();
        // Włączone albo wyłączone w trakcie wyboru: układa od nowa, a niedokończony zapis przepada.
        if std::mem::replace(&mut self.pisze, sklep) != sklep {
            (self.wybrana, self.sklep) = (None, None);
        }
        if let (Some(_), Some(l)) = (postac, &mut self.lista) {
            l.1 = Instant::now();
        }
        if self.pobiera.as_ref().is_some_and(|p| p.is_finished()) {
            self.baza = self.pobiera.take().and_then(|p| p.join().ok()).flatten();
            // Teraz jest z czego ułożyć listę dla postaci, która już czeka.
            self.wybrana = None;
        }
        if postac == self.wybrana && (postac.is_none() || self.baza.is_some()) {
            return self.do_sklepu();
        }
        (self.wybrana, self.sklep) = (postac, None);
        if postac.is_some() && self.baza.is_none() && Instant::now() >= self.pobierz {
            self.pobierz = Instant::now() + Duration::from_secs(180);
            // Na wolnym łączu to potrwa, a mecz może ruszyć w każdej chwili.
            self.pobiera = Some(std::thread::spawn(|| {
                najnizszy_priorytet();
                let _ = dane::odswiez(&jezyk());
                dane::wczytaj()
            }));
        }
        let znana = postac.and_then(|_| mapa_meczu());
        if znana.is_none() {
            // Bez odpowiedzi o mapie lista jest na próbę, a przy następnym spojrzeniu pyta znowu.
            self.wybrana = None;
        }
        let mapa = znana.unwrap_or(OTCHLAN);
        let nowa = postac.zip(self.baza.as_ref()).and_then(|(nr, b)| lista(b, nr, mapa));
        if sklep && znana.is_some() {
            self.sklep = postac.zip(self.baza.as_ref()).and_then(|(nr, b)| sklep::Zestawy::nowe(b, nr, mapa)).map(|z| (z, 5, serde_json::Value::Null));
        }
        if postac.is_some() {
            self.lista = nowa.clone().map(|l| (l, Instant::now()));
        }
        zmien(|w| w.lista = nowa);
        self.do_sklepu();
    }
    /// Dopisuje zestawy i przy następnym spojrzeniu sprawdza, czy tam są: inny program mógł w tej samej chwili zapisać swoje.
    fn do_sklepu(&mut self) {
        let Some((z, proby, bylo)) = &mut self.sklep else { return };
        let gotowe = (|| {
            // Jeden klucz na całość: po zmianie konta program ligi ma już inny, więc zapis nie trafi do kogoś innego.
            let (port, naglowek) = dostep()?;
            let wez = |s: &str| serde_json::from_slice::<serde_json::Value>(&lokalnie(port, s, &naglowek).ok()?).ok();
            let polka = format!("/lol-item-sets/v1/item-sets/{}/sets", wez("/lol-summoner/v1/current-summoner")?["summonerId"].as_u64()?);
            let zapisane = wez(&polka)?;
            if z.sa_w(&zapisane) {
                return Some(true);
            }
            // Inne programy też piszą zaraz po wyborze postaci, więc czeka, aż przez jedno spojrzenie nic się nie zmieni.
            if *proby > 0 && bylo["itemSets"] == zapisane["itemSets"] {
                let _ = zapisz_lokalnie(port, &polka, &naglowek, z.dopisz_do(zapisane)?.to_string().as_bytes());
            } else {
                *bylo = zapisane;
            }
            Some(false)
        })();
        if gotowe == Some(true) {
            if let Some((l, _)) = &mut self.lista {
                l.w_sklepie = true;
                let l = l.clone();
                zmien(|w| w.lista = Some(l));
            }
            self.sklep = None;
        } else if *proby == 0 {
            self.sklep = None;
        } else {
            *proby -= 1;
        }
    }
    /// Program ligi potrzebuje chwili, zanim zna konto; po meczu też liczy punkty.
    fn zapytaj_znowu(&mut self) {
        (self.kiedy, self.proby) = (Instant::now() + Duration::from_secs(12), 6);
    }
    fn krok(&mut self) {
        if self.proby == 0 || Instant::now() < self.kiedy {
            return;
        }
        (self.kiedy, self.proby) = (Instant::now() + Duration::from_secs(15), self.proby - 1);
        if let Some(nowe) = konto() {
            self.proby = 0;
            if self.konto.as_ref() != Some(&nowe) {
                powiedz(nowe.clone());
                self.konto = Some(nowe);
            }
        }
    }
}
/// Bez gry zagląda co kilka sekund, czy się zaczęła; w walce pyta grę co dwie sekundy, a ekran czyta tylko wtedy, gdy mogą być na nim karty.
pub fn pilnuj() {
    let _ = std::thread::Builder::new().name("liga".into()).spawn(|| {
        najnizszy_priorytet();
        let mut klient: Option<Klient> = None;
        loop {
            sleep(Duration::from_secs(3));
            let chce = CHCE.load(Relaxed);
            if chce & RADZI == 0 {
                zmien(|w| w.lista = None);
            }
            if chce == 0 {
                klient = None;
                continue;
            }
            if let Some(gra) = okno(&klasa_gry(), PCWSTR::null()) {
                // Lista z poczekalni, z której nie wyszła gra, nic nie znaczy dla następnej.
                let (baza, lista) = klient.as_mut().map_or((None, None), |k| (k.baza.take(), k.lista.take().filter(|l| l.1.elapsed().as_secs() < 240)));
                mecz(gra, baza, lista.map(|l| l.0));
                ustaw_okno(0);
                // Po meczu ranga mogła się zmienić.
                if let Some(k) = &mut klient {
                    (k.wybrana, k.sklep) = (None, None);
                    k.zapytaj_znowu();
                }
                continue;
            }
            if !klient_otwarty() {
                if klient.take().is_some() {
                    zmien(|w| w.lista = None);
                }
            } else if let Some(k) = &mut klient {
                k.krok();
                if chce & RADZI != 0 {
                    k.poczekalnia(chce & SKLEP != 0);
                } else {
                    (k.wybrana, k.sklep) = (None, None);
                }
            } else {
                powiedz(Wiesc::Klient);
                let mut k = Klient::nowy();
                k.zapytaj_znowu();
                klient = Some(k);
            }
        }
    });
}
fn ustaw_okno(h: isize) {
    zmien(|w| {
        let mut wiesci = std::mem::take(&mut w.wiesci);
        // Rady z poprzedniego meczu nic już nie znaczą.
        wiesci.retain(|w| h == 0 && matches!(w, Wiesc::Koniec(_)));
        *w = Chwila { wiesci, ..Chwila::nowa(h) };
    });
}
fn najnizszy_priorytet() {
    // Gra ma zawsze pierwszeństwo.
    let _ = unsafe { SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_LOWEST) };
}

/// Jeden mecz od ekranu ładowania do zamknięcia okna gry.
fn mecz(gra: HWND, mut baza: Option<Baza>, lista: Option<Lista>) {
    ustaw_okno(gra.0 as isize);
    zmien(|w| w.lista = lista);
    let jezyk = jezyk();
    let mut pobiera: Option<std::thread::JoinHandle<Option<Baza>>> = None;
    let (mut pobierz, mut odpowiada) = (Instant::now(), false);
    let mut sedzia = Sedzia::default();
    let mut oczy: Option<(windows::Media::Ocr::OcrEngine, karty::Katalog)> = None;
    // Karty, o których już mówił; ostatni odczyt i od kiedy jest taki sam; od kiedy nic nie widać.
    let (mut widzi, mut odczyt, mut od, mut brak): (Vec<karty::Widoczna>, Vec<karty::Widoczna>, Instant, Option<Instant>) = (vec![], vec![], Instant::now(), None);
    let mut litery: Vec<(Znaczek, u8)> = vec![];
    let mut mowi: Option<Wybor> = None;
    let mut pas = 0;
    let mut pytaj = Instant::now();
    while okno(&klasa_gry(), PCWSTR::null()) == Some(gra) {
        let chce = CHCE.load(Relaxed);
        if chce == 0 {
            break;
        }
        if Instant::now() >= pytaj {
            pytaj = Instant::now() + Duration::from_secs(2);
            let odpowiedz = lokalnie(port(), "/liveclientdata/allgamedata", "").ok();
            odpowiada |= odpowiedz.is_some();
            // Gra jeszcze ani razu nie odpowiedziała, czyli trwa ekran ładowania.
            zmien(|w| {
                w.laduje = !odpowiada;
                w.lista.take_if(|_| odpowiada);
            });
            if let Some(m) = odpowiedz.and_then(|b| serde_json::from_slice::<Mecz>(&b).ok()) {
                let mut wybrana = None;
                zmien(|w| wybrana = w.wybrana.take_if(|_| m.ja().is_some()));
                if let Some(d) = wybrana.filter(|d| sedzia.pasuje(*d, &m, baza.as_ref())) {
                    sedzia.wskaz(d);
                }
                for w in sedzia.krok(&m, baza.as_ref().filter(|_| chce & RADZI != 0)) {
                    if chce & OGLADA != 0 || matches!(w, Wiesc::Przedmiot { .. } | Wiesc::Cel { .. }) {
                        powiedz(w);
                    }
                }
            }
            let teraz = match () {
                _ if chce & RADZI == 0 => Teraz::Wylaczone,
                _ if baza.is_some() => sedzia.teraz.clone(),
                // Pobieranie trwa albo zaraz ruszy.
                _ if pobiera.is_some() || Instant::now() >= pobierz => Teraz::Licze,
                _ => Teraz::BezDanych,
            };
            zmien(|w| w.teraz = teraz);
        }
        // Na ekranie ładowania jest dość czasu na pobranie danych; bez internetu próbuje co kilka minut.
        if chce & RADZI != 0 && baza.is_none() {
            if pobiera.as_ref().is_some_and(|p| p.is_finished()) {
                baza = pobiera.take().and_then(|p| p.join().ok()).flatten();
            } else if pobiera.is_none() && Instant::now() >= pobierz {
                pobierz = Instant::now() + Duration::from_secs(180);
                let jezyk = jezyk.clone();
                pobiera = Some(std::thread::spawn(move || {
                    najnizszy_priorytet();
                    let _ = dane::odswiez(&jezyk);
                    dane::wczytaj()
                }));
            }
        }
        if chce & RADZI == 0 || sedzia.koniec {
            widzi.clear();
            zmien(|w| w.karty = None);
        }
        if let Some(b) = baza.as_ref().filter(|_| chce & RADZI != 0 && !sedzia.koniec && (sedzia.czas_kart || !widzi.is_empty()) && karty::widac(gra)) {
            if oczy.is_none() {
                let znane = |nr: u32| b.karty.get(&sedzia.nr_postaci).is_some_and(|k| k.contains_key(&nr));
                oczy = karty::oczy(&jezyk).map(|o| (o, karty::Katalog::nowy(&b.nazwy_kart, znane)));
            }
            let obraz = oczy.as_ref().and_then(|_| karty::zdjecie(gra, pas)).filter(karty::moze_sa);
            if obraz.is_none() {
                // Kart już nie ma, więc litery nie mogą wisieć nad walką.
                litery.clear();
            }
            let (mut znaczki, mut teraz) = (vec![], vec![]);
            if let (Some((o, k)), Some(obraz)) = (&oczy, &obraz) {
                let v = karty::wybor(&karty::czytaj(obraz, o).unwrap_or_default(), k, obraz);
                // Tło jest, a nazw nie widać: następnym razem patrzy trochę wyżej albo niżej.
                pas += v.is_empty() as usize;
                znaczki = karty::znaczki(obraz, &v);
                teraz = v.into_iter().map(|k| k.0).collect();
            }
            let wybor = wybierz(b, sedzia.nr_postaci, sedzia.linia.as_ref(), &teraz);
            for (z, o) in znaczki.iter_mut().zip(wybor.iter().flat_map(|w| &w.oceny)) {
                z.litera = o.1;
            }
            karty::odswiez(&mut litery, znaczki);
            if teraz.is_empty() {
                odczyt.clear();
                if brak.get_or_insert_with(Instant::now).elapsed().as_secs_f32() > 0.9 && !widzi.is_empty() {
                    widzi.clear();
                    zmien(|w| w.karty = None);
                }
            } else {
                brak = None;
                sedzia.widac_karty(&teraz.iter().map(|k| b.nazwy_kart[k.0].nr).collect::<Vec<_>>());
                if teraz != odczyt {
                    (od, odczyt) = (Instant::now(), teraz.clone());
                }
                if inne_karty(&widzi, &teraz, od.elapsed().as_secs_f32(), &mowi, &wybor) {
                    mowi.clone_from(&wybor);
                    zmien(|w| w.karty = wybor);
                    widzi = teraz;
                }
            }
        } else {
            litery.clear();
        }
        let widoczne = litery.iter().map(|l| l.0.clone()).collect();
        zmien(|w| w.litery = widoczne);
        // Przy kartach patrzy częściej, żeby litera znikła razem z kartą.
        sleep(Duration::from_millis(if litery.is_empty() && widzi.is_empty() { 1000 } else { 350 }));
    }
}

#[cfg(test)]
#[path = "testy.rs"]
mod testy;

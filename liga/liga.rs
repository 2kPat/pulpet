//! League of Legends: zwierzak ogląda mecz z rogu ekranu i mówi, jaki przedmiot albo kartę sam by wziął.
//!
//! Wie tylko to, co gra sama udostępnia na tym komputerze (Live Client Data API), a nazwy kart czyta z obrazu.
//! Nie zagląda do pamięci gry, niczego w niej nie klika i nie rusza myszą. Procentów wygranych nie pokazuje nigdy, bo Riot na to nie pozwala; z bazy zostaje wybór i ocena S, A, B albo C.
pub mod dane;
pub mod karty;
pub mod rady;
mod sklep;

use crate::{
    aktualizacje::{lokalnie, zapisz_lokalnie},
    silnik::Silnik,
    teksty,
};
use dane::Baza;
use karty::Znaczek;
use rady::{Rada, Sytuacja};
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
        fn kwestie(id: &str) -> &'static str {
            match id { $($id => include_str!(concat!("kwestie/", $id, ".txt")),)* _ => "" }
        }
        #[cfg(test)]
        const Z_TEKSTAMI: &[&str] = &[$($id),*];
    };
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

/// Karta, którą zwierzak by wziął, i druga w kolejce; przy każdej, gdzie leży.
#[derive(Clone, PartialEq, Debug, Default)]
pub struct Wybor {
    pub postac: String,
    pub karta: (String, &'static str),
    pub druga: Option<(String, &'static str)>,
    /// Oceny od lewej do prawej; karta bez danych nie ma litery.
    pub oceny: Vec<(&'static str, Option<char>)>,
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
    Przedmiot { postac: String, rada: Rada },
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
    Rada(Rada),
}
/// Przedmioty w kolejności kupowania, gotowe jeszcze przed grą.
#[derive(Clone, PartialEq, Debug)]
pub struct Lista {
    pub postac: String,
    pub rzeczy: Vec<String>,
    /// Style zestawów, które naprawdę są już w sklepie gry.
    pub w_sklepie: Vec<String>,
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
}
impl Chwila {
    const fn nowa(okno: isize) -> Self {
        Chwila { okno, laduje: false, karty: None, litery: vec![], lista: None, wiesci: vec![], teraz: Teraz::Licze }
    }
}
static WSPOLNE: Mutex<Chwila> = Mutex::new(Chwila::nowa(0));
pub fn teraz() -> Teraz {
    WSPOLNE.lock().map(|w| w.teraz.clone()).unwrap_or_default()
}

pub fn ustaw(oglada: bool, radzi: bool, sklep: bool) {
    CHCE.store(oglada as u8 * OGLADA | radzi as u8 * RADZI | sklep as u8 * SKLEP, Relaxed);
}
/// Stan meczu i nowiny od ostatniego pytania.
pub fn nowiny() -> Chwila {
    WSPOLNE.lock().map_or(Chwila::nowa(0), |mut w| Chwila { okno: w.okno, laduje: w.laduje, karty: w.karty.clone(), litery: w.litery.clone(), lista: w.lista.clone(), wiesci: std::mem::take(&mut w.wiesci), teraz: Teraz::Licze })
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
    /// Trwające zakupy: do czego zwierzak radził dążyć przed nimi, co przybyło i kiedy ostatnio.
    zakupy: Option<(u32, Vec<u32>, f32)>,
    /// Dokąd zmierza gracz, gdy kupuje po swojemu.
    cel: Option<u32>,
    /// Przedmioty, które już pochwalił.
    pochwalone: Vec<u32>,
}
impl Sedzia {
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
        let Some(b) = baza else {
            // Kupionego przy wyłączonych radach nie komentuje po ich włączeniu.
            (self.plecak, self.zakupy) = (None, None);
            return;
        };
        let (t, s) = (m.game_data.game_time, sytuacja(m, ja, None));
        let mam = rady::ze_sklepu(b, &s);
        let Some(mut stare) = self.plecak.replace(mam.clone()) else { return };
        let mut nowe = mam.clone();
        nowe.retain(|i| stare.iter().position(|s| s == i).map(|p| stare.swap_remove(p)).is_none());
        // Część, która wróciła po cofnięciu złożonego przedmiotu, to nie zakup.
        nowe.retain(|i| !stare.iter().any(|s| rady::zawiera(b, *s, *i)));
        if !nowe.is_empty() {
            let dotad = if let Teraz::Rada(r) = &self.teraz { r.nr } else { 0 };
            let z = self.zakupy.get_or_insert((dotad, vec![], t));
            z.1.extend(nowe);
            z.2 = t;
        }
        let Some((dotad, nowe, _)) = self.zakupy.take_if(|z| t - z.2 > 1.5) else { return };
        // Kupione, więc następna rada nie musi czekać.
        if let Some(r) = &mut self.rada {
            r.1 = f32::MIN;
        }
        // Mikstury i oddane zakupy się nie liczą; z reszty najdroższy.
        let co = nowe.into_iter().filter(|i| mam.contains(i)).filter_map(|i| Some((i, b.rzeczy.get(&i)?))).filter(|(_, r)| !r.tag("Consumable") && !r.tag("Trinket")).max_by_key(|(_, r)| r.cena);
        let Some((nr, r)) = co else { return };
        if r.gotowa() || r.buty() {
            // Cofnięta sprzedaż oddaje rzecz, o której już mówił.
            if !self.pochwalone.contains(&nr) {
                self.pochwalone.push(nr);
                w.push(Wiesc::Zakup { przedmiot: r.nazwa.clone() });
            }
        } else if !rady::zawiera(b, dotad, nr) && let Some(nowy) = rady::w_strone(b, &s, nr, dotad) {
            self.cel = Some(nowy.nr);
            w.push(Wiesc::Zmiana { przedmiot: r.nazwa.clone(), cel: nowy.cel });
        }
    }
    /// W sklepie mówi od razu i drugi raz dopiero, gdy rada się zmieni. Poza sklepem tylko wtedy, gdy uzbiera się na cały przedmiot.
    fn doradz(&mut self, m: &Mecz, ja: &Gracz, baza: Option<&Baza>, w_sklepie: bool, od_nowa: bool, w: &mut Vec<Wiesc>) {
        let t = m.game_data.game_time;
        let cel = self.cel.take().or(if let Teraz::Rada(r) = &self.teraz { Some(r.nr) } else { None });
        let Some(b) = baza else { return };
        let s = sytuacja(m, ja, cel);
        let Some(rada) = rady::przedmiot(b, &s) else {
            self.teraz = if rady::pelny(b, &s) { Teraz::Pelny } else { Teraz::BezDanych };
            return;
        };
        self.teraz = Teraz::Rada(rada.clone());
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
            w.push(Wiesc::Przedmiot { postac: self.postac.clone(), rada });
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
        wrogowie: m.all_players.iter().filter(|g| g.team != ja.team).map(Gracz::id).collect(),
    }
}

/// Najlepsza i druga z kart na ekranie; karta nieznana u tej postaci dostaje średnią z innych.
pub fn wybierz(b: &Baza, nr: u32, postac: &str, na_ekranie: &[karty::Widoczna]) -> Option<Wybor> {
    let oceny = b.karty.get(&nr)?;
    let ocena = |i: usize| oceny.get(&b.nazwy_kart[i].nr).or_else(|| b.karty_ogolnie.get(&b.nazwy_kart[i].nr)).copied();
    let mut v: Vec<_> = na_ekranie.iter().filter_map(|(i, gdzie)| Some((ocena(*i)?, (b.nazwy_kart[*i].nazwa.clone(), *gdzie)))).collect();
    v.sort_by(|a, b| b.0.total_cmp(&a.0));
    let litery = na_ekranie.iter().map(|(i, gdzie)| (*gdzie, ocena(*i).map(|o| litera(oceny, o)))).collect();
    Some(Wybor { postac: postac.into(), karta: v.first()?.1.clone(), druga: v.get(1).map(|k| k.1.clone()), oceny: litery })
}
/// Czy karty zmieniły się tak, że trzeba odezwać się od nowa; `dlugo` to ile sekund odczyt jest taki sam.
fn inne_karty(widzi: &[karty::Widoczna], teraz: &[karty::Widoczna], dlugo: f32, mowi: &Option<Wybor>, wybor: &Option<Wybor>) -> bool {
    let karta = |w: &Option<Wybor>| w.as_ref().map(|w| w.karta.clone());
    let same_znane = teraz.iter().all(|k| widzi.contains(k));
    // Trzy karty mówią same za siebie; gdy widać dwie, upewnia się, że trzeciej naprawdę nie odczyta. Zasłoniętej myszą daje więcej czasu.
    teraz != widzi && (teraz.len() == 3 || dlugo >= if same_znane { 5.0 } else { 2.0 }) && !(same_znane && karta(mowi) == karta(wybor))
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
    let rzeczy: Vec<String> = rady::lista(b, id, mapa).iter().map(|i| b.rzeczy[i].nazwa.clone()).collect();
    (rzeczy.len() > 2).then(|| Lista { postac: p.nazwa.clone(), rzeczy, w_sklepie: vec![] })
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
                l.w_sklepie.clone_from(&z.style);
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
            // Program ligi ma naraz kilkanaście okien o tej nazwie, więc liczy się tylko to, czy jest jakiekolwiek.
            let probny = cfg!(debug_assertions) && std::env::var_os("PULPET_LIGA_KLIENT").is_some();
            if !probny && okno(&HSTRING::from("RCLIENT"), w!("League of Legends")).is_none() {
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
                let v = karty::wybor(&karty::czytaj(obraz, o).unwrap_or_default(), k, obraz.w);
                // Tło jest, a nazw nie widać: następnym razem patrzy trochę wyżej albo niżej.
                pas += v.is_empty() as usize;
                znaczki = karty::znaczki(obraz, &v);
                teraz = v.into_iter().map(|k| k.0).collect();
            }
            let wybor = wybierz(b, sedzia.nr_postaci, &sedzia.postac, &teraz);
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

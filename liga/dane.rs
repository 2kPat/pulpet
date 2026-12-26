//! Dane do podpowiedzi, pobierane w całości raz na dobę, więc nikt nie widzi, kim się gra.
//! Karty i przedmioty: AramHex (github.com/czgreat/aramhex-data, CC BY-NC 4.0). Nazwy: Data Dragon i CommunityDragon.
use super::linie;
use crate::{
    aktualizacje::{Blad, pobierz, skrot},
    jezyk::{t, tf},
    ustawienia,
};
use serde::{Deserialize, de::DeserializeOwned};
use std::{
    collections::{BTreeMap, BTreeSet, HashMap},
    fs,
    path::PathBuf,
    sync::Mutex,
    time::{Duration, SystemTime},
};

const BAZA: &str = "https://raw.githubusercontent.com/czgreat/aramhex-data/main/";
const NAZWY: &str = "https://raw.communitydragon.org/latest/plugins/rcp-be-lol-game-data/global";
const RIOT: &str = "https://ddragon.leagueoflegends.com";
const LICZBY: [&str; 4] = ["heroes.json", "hero_augments.json", "core_builds.json", "hero_item_recommendations.json"];
/// Zapisywany na końcu: język nazw i łatka. Jest = reszta plików też jest.
const GOTOWE: &str = "gotowe.txt";
/// Arkusz z obrazkami, po którym widać, że pobrano też resztę.
const PIERWSZY: u8 = 0;
/// Tyle średnich gier dokładamy każdemu wynikowi, żeby kilka szczęśliwych meczów nie wygrywało z tysiącami.
const OSTROZNIE: f32 = 300.0;

fn folder() -> PathBuf {
    ustawienia::folder().join("liga")
}
/// Łatka, z której są dane, do pokazania w oknie.
pub fn latka() -> Option<String> {
    // Z „16.24.1” dwie pierwsze liczby, bo tak łatkę nazywa gra.
    Some(fs::read_to_string(folder().join(GOTOWE)).ok()?.split_once(' ')?.1.split('.').take(2).collect::<Vec<_>>().join("."))
}

#[derive(Deserialize)]
struct Spis {
    path: String,
    patch: String,
    files: HashMap<String, Plik>,
}
#[derive(Deserialize)]
struct Plik {
    sha256: String,
}

/// Pobiera wszystko, gdy dane są starsze niż doba albo w innym języku. Przy błędzie zostają poprzednie.
pub fn odswiez(jezyk: &str) -> Result<(), Blad> {
    let znak = folder().join(GOTOWE);
    let swieze = fs::metadata(&znak).and_then(|m| m.modified()).is_ok_and(|t| t.elapsed().is_ok_and(|t| t < Duration::from_secs(20 * 3600)));
    let ostatnio = fs::read_to_string(&znak).unwrap_or_default();
    // Starsza wersja programu nie pobierała obrazków.
    if swieze && ostatnio.starts_with(&format!("{jezyk} ")) && folder().join(arkusz(PIERWSZY)).exists() {
        return Ok(());
    }
    let wez = |adres: &str| pobierz(adres, 16 << 20, Duration::from_secs(40));
    let spis: Spis = czytaj(&wez(&format!("{BAZA}latest.json"))?)?;
    let mut pliki = vec![];
    for n in LICZBY {
        let b = wez(&format!("{BAZA}{}/{n}", spis.path))?;
        if spis.files.get(n).is_none_or(|p| !p.sha256.eq_ignore_ascii_case(&skrot(&b))) {
            return Err(Blad::Inny("Baza kart właśnie się zmienia."));
        }
        pliki.push((n.to_string(), b));
    }
    let wersje: Vec<String> = czytaj(&wez(&format!("{RIOT}/api/versions.json"))?)?;
    let w = wersje.iter().find(|w| w.starts_with(&format!("{}.", spis.patch))).or(wersje.first()).ok_or(Blad::Inny("Brak wersji."))?;
    pliki.push(("champion.json".into(), wez(&format!("{RIOT}/cdn/{w}/data/en_US/champion.json"))?));
    let przedmioty = wez(&format!("{RIOT}/cdn/{w}/data/en_US/item.json"))?;
    // Obrazki wszystkich przedmiotów naraz, raz na łatkę. Bez nich zostają podpowiedzi samym tekstem.
    let arkusze: BTreeSet<u8> = czytaj::<Paczka<Przedmiot>>(&przedmioty)?.data.values().filter_map(|p| Some(p.image.as_ref()?.ikona()?.arkusz)).collect();
    let (mut stare, mut siec) = (vec![], true);
    for n in arkusze {
        if ostatnio.ends_with(&format!(" {w}")) && folder().join(arkusz(n)).exists() {
            continue;
        }
        // Gdy sieć zawodzi, nie czeka na każdy z osobna, bo rady są ważniejsze niż obrazki.
        let b = if siec { wez(&format!("{RIOT}/cdn/{w}/img/sprite/{}", arkusz(n))) } else { Err(Blad::Siec) };
        siec = !matches!(b, Err(Blad::Siec));
        match b {
            Ok(b) if tiny_skia::Pixmap::decode_png(&b).is_ok() => pliki.push((arkusz(n), b)),
            // W arkuszu z poprzedniej łatki na tych samych miejscach leżą inne przedmioty.
            _ => stare.push(arkusz(n)),
        }
    }
    pliki.push(("item.json".into(), przedmioty));
    pliki.push(("nazwy-przedmiotow.json".into(), wez(&format!("{RIOT}/cdn/{w}/data/{jezyk}/item.json"))?));
    let maly = if jezyk == "en_US" { "default".into() } else { jezyk.to_lowercase() };
    pliki.push(("nazwy-kart.json".into(), wez(&format!("{NAZWY}/{maly}/v1/cherry-augments.json"))?));
    let zapis = || {
        fs::create_dir_all(folder())?;
        for n in &stare {
            let _ = fs::remove_file(folder().join(n));
        }
        for (n, b) in &pliki {
            fs::write(folder().join(n), b)?;
        }
        fs::write(&znak, format!("{jezyk} {w}"))
    };
    zapis().map_err(|_| Blad::Inny("Nie da się zapisać danych."))
}
fn czytaj<T: DeserializeOwned>(b: &[u8]) -> Result<T, Blad> {
    serde_json::from_slice(b).map_err(|_| Blad::Inny("Niezrozumiała odpowiedź."))
}

fn arkusz(n: u8) -> String {
    format!("item{n}.png")
}
/// Gdzie w arkuszu Riotu leży obrazek przedmiotu.
#[derive(Clone, PartialEq, Debug)]
pub struct Ikona {
    arkusz: u8,
    x: u32,
    y: u32,
}
impl Ikona {
    /// Bok obrazka w pikselach.
    const BOK: u32 = 48;
    pub fn wczytaj(&self) -> Option<tiny_skia::Pixmap> {
        // Dymek z listami ma ponad dwadzieścia ikonek z tych samych paru arkuszy, a rozpakowanie jednego trwa.
        static ARKUSZE: Mutex<BTreeMap<u8, (Option<SystemTime>, tiny_skia::Pixmap)>> = Mutex::new(BTreeMap::new());
        let plik = folder().join(arkusz(self.arkusz));
        let z = fs::metadata(&plik).ok()?.modified().ok();
        let mut arkusze = ARKUSZE.lock().ok()?;
        if arkusze.get(&self.arkusz).is_none_or(|a| a.0 != z) {
            arkusze.insert(self.arkusz, (z, tiny_skia::Pixmap::decode_png(&fs::read(&plik).ok()?).ok()?));
        }
        self.z_arkusza(&arkusze[&self.arkusz].1)
    }
    fn z_arkusza(&self, arkusz: &tiny_skia::Pixmap) -> Option<tiny_skia::Pixmap> {
        arkusz.clone_rect(tiny_skia::IntRect::from_xywh(self.x.try_into().ok()?, self.y.try_into().ok()?, Self::BOK, Self::BOK)?)
    }
    pub fn wytnij(&self, png: &[u8]) -> Option<tiny_skia::Pixmap> {
        self.z_arkusza(&tiny_skia::Pixmap::decode_png(png).ok()?)
    }
}

pub struct Rzecz {
    pub nazwa: String,
    /// Dwie najważniejsze rzeczy, które daje, zwykłymi słowami.
    pub daje: Vec<&'static str>,
    pub ikona: Option<Ikona>,
    pub cena: i32,
    /// Dopłata za złożenie; dla najprostszych rzeczy cała cena.
    pub baza: i32,
    pub z: Vec<u32>,
    /// Można z niej złożyć coś większego.
    pub do_czegos: bool,
    pub tagi: Vec<String>,
    /// Osłabia leczenie.
    pub rany: bool,
    /// Przebija stałą liczbę pancerza.
    pub zabojcza: bool,
    /// Wzmacnia leczenie i tarcze.
    pub leczy: bool,
    /// Umiejętności, których nie wolno mieć podwójnie.
    pub jedyne: Vec<String>,
    mapy: Vec<u32>,
}
impl Rzecz {
    /// „moc umiejętności i mana”.
    pub fn opis(&self) -> String {
        match self.daje[..] {
            [a, b] => tf("{1} i {2}", &[&t(a), &t(b)]),
            _ => self.daje.first().map_or(String::new(), |a| t(a).into()),
        }
    }
    pub fn tag(&self, t: &str) -> bool {
        self.tagi.iter().any(|x| x == t)
    }
    pub fn buty(&self) -> bool {
        self.tag("Boots") && self.cena > 400
    }
    pub fn gotowa(&self) -> bool {
        !self.do_czegos && self.cena >= 2000
    }
}
pub struct Postac {
    pub nr: u32,
    pub nazwa: String,
    pub klasy: Vec<String>,
    pub magia: bool,
}
pub struct Karta {
    pub nr: u32,
    pub nazwa: String,
}
#[derive(Default)]
pub struct Baza {
    /// O ile częściej wygrywa się tą postacią z tą kartą; zostaje w środku, nikomu tego nie pokazujemy.
    pub karty: HashMap<u32, HashMap<u32, f32>>,
    /// To samo średnio dla wszystkich postaci, gdy o tej jednej nic nie wiadomo.
    pub karty_ogolnie: HashMap<u32, f32>,
    /// Co zwykle kupuje postać i w jakim stylu lepiej działa karta.
    pub style_postaci: HashMap<u32, linie::Styl>,
    pub style_kart: HashMap<u32, linie::Styl>,
    /// Trójki przedmiotów, od których zaczyna się budowanie, i ich ocena.
    pub rdzenie: HashMap<u32, Vec<(Vec<u32>, f32)>>,
    /// Przedmiot, ocena i jaka część graczy go kupuje.
    pub polecane: HashMap<u32, Vec<(u32, f32, f32)>>,
    pub rzeczy: HashMap<u32, Rzecz>,
    pub postacie: HashMap<String, Postac>,
    pub nazwy_kart: Vec<Karta>,
    /// Przedmiot, który sam się zmienił w grze, i ten ze sklepu: Muramana to dalej Manamune.
    pub przemiany: HashMap<u32, u32>,
}

#[derive(Deserialize)]
struct Licznik {
    games: f32,
    wins: f32,
}
impl Licznik {
    fn ocena(&self, srednia: f32) -> f32 {
        (self.wins + srednia * OSTROZNIE) / (self.games + OSTROZNIE)
    }
}
#[derive(Deserialize)]
struct Rdzen {
    items: Vec<String>,
    #[serde(flatten)]
    ile: Licznik,
}
#[derive(Deserialize)]
struct Paczka<T> {
    data: HashMap<String, T>,
}
#[derive(Deserialize)]
struct Przedmiot {
    name: String,
    #[serde(default)]
    description: String,
    #[serde(default)]
    from: Vec<String>,
    #[serde(default)]
    into: Vec<String>,
    gold: Zloto,
    tags: Vec<String>,
    maps: HashMap<u32, bool>,
    #[serde(default, rename = "specialRecipe")]
    przed: Option<u32>,
    image: Option<Obrazek>,
}
#[derive(Deserialize)]
pub struct Obrazek {
    sprite: String,
    x: u32,
    y: u32,
}
impl Obrazek {
    pub fn ikona(&self) -> Option<Ikona> {
        // Nazwa pliku jest z sieci, więc liczy się tylko numer.
        Some(Ikona { arkusz: self.sprite.strip_prefix("item")?.strip_suffix(".png")?.parse().ok()?, x: self.x, y: self.y })
    }
}
#[derive(Deserialize)]
struct Zloto {
    base: i32,
    total: i32,
    purchasable: bool,
}
#[derive(Deserialize)]
struct Bohater {
    key: String,
    name: String,
    info: Info,
    tags: Vec<String>,
}
#[derive(Deserialize)]
struct Info {
    attack: u32,
    magic: u32,
}
#[derive(Deserialize)]
struct Nazwa {
    id: u32,
    #[serde(rename = "nameTRA")]
    nazwa: String,
}

/// Gra pozwala mieć tylko jeden przedmiot z każdą z tych umiejętności…
const JEDYNE: [&str; 6] = ["Manaflow", "Annul", "Spellblade", "Lifeline", "Immolate", "Cleave"];
/// …tylko jeden złożony z Executioner's Calling…
const CZESCI: [&str; 1] = ["3123"];
/// …i tylko jeden z każdej grupy przebijających: Last Whisper i to, co z nim nie idzie w parze, potem Blighting Jewel.
const GRUPY: [(&str, &[u32]); 2] = [("Fatality", &[3035, 3036, 3033, 6694, 3071, 3302]), ("Blight", &[4630, 3135, 3137, 8010, 3302])];
/// W danych Riotu mają po równo obu obrażeń albo na odwrót niż w grze.
const MAGICZNE: [&str; 6] = ["seraphine", "gwen", "shyvana", "leona", "rell", "alistar"];
const FIZYCZNE: [&str; 2] = ["belveth", "qiyana"];
/// Te buty nie mają w danych znacznika butów.
const GUNMETAL: &str = "3172";

/// Statystyki z opisu przedmiotu i to, jak nazwać je komuś, kto dopiero zaczyna grać.
const STATYSTYKI: [(&str, &str); 19] = [
    ("Ability Power", "moc umiejętności"),
    ("Attack Damage", "siła ataku"),
    ("Health Regen", "powrót zdrowia"),
    ("Health", "zdrowie"),
    ("Ability Haste", "częstsze umiejętności"),
    ("Cooldown Reduction", "częstsze umiejętności"),
    ("Armor Penetration", "przebijanie pancerza"),
    ("Lethality", "przebijanie pancerza"),
    ("Armor", "pancerz"),
    ("Magic Resist", "ochrona przed magią"),
    ("Magic Penetration", "przebijanie ochrony przed magią"),
    ("Move Speed", "szybszy bieg"),
    ("Attack Speed", "szybsze ataki"),
    ("Critical Strike Chance", "ciosy krytyczne"),
    ("Mana Regen", "powrót many"),
    ("Mana", "mana"),
    ("Heal and Shield Power", "lepsze leczenie i tarcze"),
    ("Life Steal", "leczenie atakami"),
    ("Omnivamp", "leczenie obrażeniami"),
];
/// Pierwsze dwie statystyki, bo Riot zaczyna od najważniejszych.
fn co_daje(p: &Przedmiot) -> Vec<&'static str> {
    let statystyki = p.description.split_once("<stats>").and_then(|s| s.1.split_once("</stats>")).map_or("", |s| s.0);
    let mut v = vec![];
    for linia in statystyki.split("<br>") {
        // „<attention>40</attention> Ability Power” albo „Base Mana Regen” za liczbą.
        let nazwa = linia.rsplit('>').find(|k| !k.trim().is_empty()).unwrap_or_default().trim().trim_start_matches("Base ");
        if let Some(s) = STATYSTYKI.iter().find(|s| nazwa.starts_with(s.0)) && !v.contains(&s.1) {
            v.push(s.1);
        }
    }
    if p.description.contains("Wounds") {
        // Po to się go kupuje, a w statystykach tego nie ma.
        v.insert(v.len().min(1), "osłabianie leczenia");
    }
    if v.is_empty() && p.tags.iter().any(|t| t == "Boots") {
        v.push("szybszy bieg");
    }
    v.truncate(2);
    v
}

pub fn wczytaj() -> Option<Baza> {
    let wez = |n: &str| fs::read(folder().join(n)).ok();
    let b = zbuduj(&wez);
    if b.is_none() {
        // Uszkodzone albo w nowym układzie: następnym razem pobierze od nowa.
        let _ = fs::remove_file(folder().join(GOTOWE));
    }
    b
}
pub fn zbuduj(wez: &dyn Fn(&str) -> Option<Vec<u8>>) -> Option<Baza> {
    fn plik<T: DeserializeOwned>(b: Option<Vec<u8>>) -> Option<T> {
        serde_json::from_slice(&b?).ok()
    }
    let bohaterowie: HashMap<u32, Licznik> = plik(wez("heroes.json"))?;
    let srednia = |k: &u32| bohaterowie.get(k).map_or(0.5, |b| b.wins / b.games.max(1.0));
    let karty: HashMap<u32, HashMap<u32, Licznik>> = plik(wez("hero_augments.json"))?;
    let rdzenie: HashMap<u32, Vec<Rdzen>> = plik(wez("core_builds.json"))?;
    let polecane: HashMap<u32, HashMap<u32, Licznik>> = plik(wez("hero_item_recommendations.json"))?;
    let postacie: Paczka<Bohater> = plik(wez("champion.json"))?;
    let przedmioty: Paczka<Przedmiot> = plik(wez("item.json"))?;
    let nazwy: Paczka<serde_json::Value> = plik(wez("nazwy-przedmiotow.json"))?;
    let nazwy_kart: Vec<Nazwa> = plik(wez("nazwy-kart.json"))?;
    let w_sklepie = |i: &String| przedmioty.data.get(i).is_some_and(|p| p.gold.purchasable);
    let zlozone: std::collections::HashSet<String> = przedmioty.data.iter().filter(|(_, p)| p.into.iter().any(w_sklepie)).map(|(i, _)| i.clone()).collect();
    let przemiany = przedmioty.data.iter().filter(|(_, p)| !p.gold.purchasable).filter_map(|(i, p)| Some((i.parse().ok()?, p.przed?))).collect();
    let gry: HashMap<(u32, u32), f32> = karty.iter().flat_map(|(k, v)| v.iter().map(|(a, l)| ((*k, *a), l.games))).collect();
    let karty: HashMap<u32, HashMap<u32, f32>> = karty.into_iter().map(|(k, v)| (k, v.into_iter().map(|(a, l)| (a, l.ocena(srednia(&k)) - srednia(&k))).collect())).collect();
    let mut suma: HashMap<u32, (f32, f32)> = HashMap::new();
    for (nr, o) in karty.values().flatten() {
        let s = suma.entry(*nr).or_default();
        *s = (s.0 + o, s.1 + 1.0);
    }
    let nr = |v: &[String]| v.iter().filter_map(|x| x.parse().ok()).collect::<Vec<u32>>();
    let mut b = Baza {
        karty,
        karty_ogolnie: suma.into_iter().map(|(nr, s)| (nr, s.0 / s.1)).collect(),
        rdzenie: rdzenie.into_iter().map(|(k, v)| (k, v.iter().map(|r| (nr(&r.items), r.ile.ocena(srednia(&k)))).collect())).collect(),
        polecane: polecane
            .into_iter()
            .map(|(k, v)| {
                let gier = bohaterowie.get(&k).map_or(1.0, |b| b.games.max(1.0));
                (k, v.into_iter().map(|(i, l)| (i, l.ocena(srednia(&k)), l.games / gier)).collect())
            })
            .collect(),
        postacie: postacie
            .data
            .into_iter()
            .filter_map(|(id, b)| {
                let id = id.to_lowercase();
                let remis = b.info.magic == b.info.attack && b.tags.first().is_some_and(|t| t == "Mage");
                let magia = MAGICZNE.contains(&id.as_str()) || !FIZYCZNE.contains(&id.as_str()) && (b.info.magic > b.info.attack || remis);
                Some((id, Postac { nr: b.key.parse().ok()?, nazwa: b.name, magia, klasy: b.tags }))
            })
            .collect(),
        rzeczy: przedmioty
            .data
            .into_iter()
            .filter(|(_, p)| p.gold.purchasable)
            .filter_map(|(id, mut p)| {
                let numer: u32 = id.parse().ok()?;
                if id == GUNMETAL {
                    p.tags.push("Boots".into());
                }
                let mut jedyne: Vec<_> = JEDYNE.iter().filter(|j| p.description.contains(&format!("<passive>{j}</passive>"))).map(|j| j.to_string()).collect();
                jedyne.extend(p.from.iter().filter(|c| CZESCI.contains(&c.as_str())).cloned());
                jedyne.extend(GRUPY.iter().filter(|g| g.1.contains(&(numer % 10_000))).map(|g| g.0.to_string()));
                let r = Rzecz {
                    daje: co_daje(&p),
                    ikona: p.image.as_ref().and_then(Obrazek::ikona),
                    nazwa: nazwy.data.get(&id).and_then(|n| n["name"].as_str()).unwrap_or(&p.name).to_string(),
                    cena: p.gold.total,
                    baza: p.gold.base,
                    z: nr(&p.from),
                    do_czegos: zlozone.contains(&id),
                    rany: p.description.contains("Wounds"),
                    zabojcza: p.description.contains("Lethality"),
                    leczy: p.description.contains("Heal and Shield Power"),
                    tagi: p.tags,
                    jedyne,
                    mapy: p.maps.into_iter().filter(|m| m.1).map(|m| m.0).collect(),
                };
                Some((numer, r))
            })
            .collect(),
        nazwy_kart: nazwy_kart.into_iter().map(|n| Karta { nr: n.id, nazwa: n.nazwa }).collect(),
        przemiany,
        ..Default::default()
    };
    b.style_postaci = b.polecane.iter().filter_map(|(k, v)| Some((*k, linie::styl(&b.rzeczy, v.iter().map(|p| (p.0, p.2)))?))).collect();
    b.style_kart = b.karty_ogolnie.keys().map(|nr| (*nr, linie::pociag(&b.style_postaci.iter().filter_map(|(k, s)| Some((*s, *b.karty.get(k)?.get(nr)?, gry[&(*k, *nr)]))).collect::<Vec<_>>()))).collect();
    Some(b)
}
impl Baza {
    /// Ten sam przedmiot w sklepie na tej mapie; Arena ma własne numery.
    pub fn na_mapie(&self, nr: u32, mapa: u32) -> Option<u32> {
        [nr, 220_000 + nr].into_iter().find(|n| self.rzeczy.get(n).is_some_and(|r| r.mapy.contains(&mapa)))
    }
}

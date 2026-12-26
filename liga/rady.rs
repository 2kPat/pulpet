//! Co zwierzak kupiłby teraz na miejscu gracza. Czyste liczenie, bez sieci i ekranu.
use super::dane::{Baza, Ikona, Postac, Rzecz};
use crate::jezyk::{t, tf};

#[derive(Clone)]
pub struct Sytuacja {
    /// Identyfikator postaci małymi literami, np. `drmundo`.
    pub postac: String,
    pub mapa: u32,
    pub zloto: i32,
    pub mam: Vec<u32>,
    /// Wolne miejsca w plecaku.
    pub wolne: usize,
    /// Do czego dążył poprzednio, żeby nie zmieniać zdania w połowie zakupów.
    pub cel: Option<u32>,
    /// Lista, którą idzie gracz: miejsce w `zestawy`. Bez niej wybiera zwierzak.
    pub droga: Option<usize>,
    /// Gracz sam wskazał `cel`, więc liczy się on, nawet gdy nic z niego jeszcze nie ma.
    pub wprost: bool,
    pub questy: Questy,
    /// Gotowe rzeczy, które gracz sprzedał; nie radzi kupować ich drugi raz, a po butach żadnych innych.
    pub sprzedane: Vec<u32>,
    pub wrogowie: Vec<String>,
}
/// Karta z ARAM: Mayhem, której quest każe mieć konkretne przedmioty.
pub struct Quest {
    pub karty: &'static [u32],
    pub rzeczy: &'static [u32],
    /// Część, którą gra daje za darmo zaraz po wyborze tej karty.
    pub dar: Option<u32>,
    /// Przedmiot, w który gra zamienia zebrane rzeczy.
    pub nagroda: Option<u32>,
}
/// Z opisów kart w danych gry: Ze Stali Niech Będzie Twe Serce, Wiedźmi Kapelusz Woogleta, Upadek Icathii i Ultra Hydra.
pub const QUESTY: [Quest; 4] = [
    Quest { karty: &[1152], rzeczy: &[3084], dar: None, nagroda: None },
    Quest { karty: &[1156], rzeczy: &[3089, 3157], dar: Some(1058), nagroda: Some(228002) },
    Quest { karty: &[1361, 393], rzeczy: &[3068, 6664], dar: Some(6660), nagroda: Some(223069) },
    Quest { karty: &[2141], rzeczy: &[3748, 3074, 6698], dar: None, nagroda: Some(226668) },
];
/// Które z `QUESTY` gracz może mieć. Gra nie mówi programom, którą kartę wybrano: `false` = była do wyboru, `true` = widać po plecaku, że ją ma.
pub type Questy = [Option<bool>; QUESTY.len()];
/// Przedmiot do pokazania w dymku.
#[derive(Clone, PartialEq, Debug)]
pub struct Pozycja {
    pub nr: u32,
    pub nazwa: String,
    pub daje: String,
    pub ikona: Option<Ikona>,
    pub zloto: i32,
    /// Tyle złota jeszcze brakuje, a nie tyle trzeba teraz zapłacić.
    pub brakuje: bool,
}
pub fn pozycja(b: &Baza, nr: u32, zloto: i32, brakuje: bool) -> Pozycja {
    let r = &b.rzeczy[&nr];
    Pozycja { nr, nazwa: r.nazwa.clone(), daje: r.opis(), ikona: r.ikona.clone(), zloto, brakuje }
}
#[derive(Clone, PartialEq, Debug)]
pub struct Rada {
    /// Do czego dąży.
    pub cel: String,
    pub nr: u32,
    /// Na co już wystarcza złota: cały cel albo jego część.
    pub kup: Option<String>,
    pub caly: bool,
    pub brakuje: i32,
    /// Nie ma go gdzie włożyć: żadna rzecz z plecaka nie jest jego częścią.
    pub brak_miejsca: bool,
    /// Sekcja tekstów z powodem, np. `magia`.
    pub powod: Option<&'static str>,
    /// Co kupuje teraz, a gdy na nic nie starcza, na co zbiera.
    pub teraz: Pozycja,
    /// W co to przerobi.
    pub potem: Option<Pozycja>,
    /// Inny dobry zakup za to samo złoto, żeby było z czego wybrać.
    pub albo: Option<Pozycja>,
}

/// Postacie, które same dużo się leczą albo leczą innych.
const LECZA: [&str; 26] = [
    "aatrox", "belveth", "briar", "drmundo", "fiddlesticks", "gwen", "illaoi", "kayn", "milio", "nami", "nilah", "olaf", "renataglasc", "renata", "samira", "sona", "soraka", "swain",
    "sylas", "taric", "trundle", "vladimir", "volibear", "warwick", "yuumi", "zac",
];
/// Przebijają część pancerza albo odporności; stałe przebicie na tankach prawie nie działa.
const NA_TANKI: [u32; 8] = [3036, 3033, 6694, 3071, 3302, 3135, 3137, 8010];
/// Cassiopeia nie nosi butów.
const BOSA: u32 = 69;

/// Dolicza koszt brakujących części; `pula` to rzeczy z plecaka, każda liczy się raz.
fn rozbij(b: &Baza, nr: u32, pula: &mut Vec<u32>, brak: &mut Vec<(u32, i32)>) -> i32 {
    if let Some(i) = pula.iter().position(|m| *m == nr) {
        pula.swap_remove(i);
        return 0;
    }
    let Some(r) = b.rzeczy.get(&nr) else { return 0 };
    let ile = r.baza + r.z.iter().map(|z| rozbij(b, *z, pula, brak)).sum::<i32>();
    brak.push((nr, ile));
    ile
}
/// Ile kosztują `nowe` złożone z części leżących w `pula`; zostaje w niej to, co się nie przydało.
pub fn koszt(b: &Baza, nowe: &[u32], pula: &mut Vec<u32>) -> i32 {
    nowe.iter().map(|i| rozbij(b, *i, pula, &mut vec![])).sum()
}
/// Moc umiejętności po jednej stronie, siła ataku po drugiej; rzeczy z obojgiem i bez obojga pasują wszędzie.
fn strona(b: &Baza, nr: u32) -> i32 {
    b.rzeczy.get(&nr).map_or(0, |r| r.tag("SpellDamage") as i32 - r.tag("Damage") as i32)
}
/// Czy `nr` wzmacnia akurat to, czego reszta plecaka nie używa.
fn obca(b: &Baza, nr: u32, mam: &[u32]) -> bool {
    strona(b, nr) * mam.iter().map(|m| strona(b, *m)).sum::<i32>() < 0
}
/// Plecak po oddaniu części na ten przedmiot.
#[cfg(test)]
pub fn powod(b: &Baza, nr: u32, wrogowie: &[String]) -> Option<&'static str> {
    Wrogowie::nowi(b, wrogowie).powod(b, nr)
}
#[cfg(test)]
pub fn po_zakupie(b: &Baza, nr: u32, mam: &[u32]) -> Vec<u32> {
    let mut pula = mam.to_vec();
    rozbij(b, nr, &mut pula, &mut vec![]);
    pula
}
/// Jaka część ceny już jest w plecaku.
fn zaczete(b: &Baza, nr: u32, mam: &[u32]) -> f32 {
    let cena = b.rzeczy.get(&nr).map_or(1, |r| r.cena.max(1));
    1.0 - rozbij(b, nr, &mut mam.to_vec(), &mut vec![]) as f32 / cena as f32
}

struct Wrogowie {
    magia: usize,
    fizyczni: usize,
    lecza: usize,
    twardzi: usize,
}
impl Wrogowie {
    fn nowi(b: &Baza, kto: &[String]) -> Self {
        let p: Vec<&Postac> = kto.iter().filter_map(|k| b.postacie.get(k)).collect();
        let magia = p.iter().filter(|p| p.magia).count();
        Wrogowie {
            magia,
            fizyczni: p.len() - magia,
            lecza: kto.iter().filter(|k| LECZA.contains(&k.as_str())).count(),
            twardzi: p.iter().filter(|p| p.klasy.first().is_some_and(|k| k == "Tank")).count(),
        }
    }
    /// Dlaczego ten przedmiot pasuje akurat przeciwko nim.
    fn powod(&self, b: &Baza, nr: u32) -> Option<&'static str> {
        let r = b.rzeczy.get(&nr)?;
        match () {
            _ if r.rany && self.lecza >= 2 => Some("leczenie"),
            _ if (r.tag("SpellBlock") || r.tag("MagicResist")) && self.magia >= 3 => Some("magia"),
            _ if r.tag("Armor") && self.fizyczni >= 4 => Some("fizyczne"),
            _ if NA_TANKI.contains(&(nr % 10_000)) && self.twardzi >= 2 => Some("pancerz"),
            _ => None,
        }
    }
}
fn buty(p: &Postac, w: &Wrogowie) -> u32 {
    // Jhin nie korzysta z prędkości ataku, a Ezreal i Qiyana wolą częściej używać umiejętności.
    match p.nr {
        202 => return 3009,
        81 | 246 => return 3158,
        // Miss Fortune i Kog'Maw grają tu na moc umiejętności.
        21 | 96 => return 3020,
        _ => {}
    }
    match p.klasy.first().map_or("", |k| k.as_str()) {
        "Tank" | "Fighter" => if w.magia >= w.fizyczni { 3111 } else { 3047 },
        "Mage" => 3020,
        "Marksman" | "Assassin" if p.magia => 3020,
        "Marksman" => 3006,
        _ => 3158,
    }
}
/// Rdzeń, który już się składa, a na początku ten z najlepszą oceną.
fn rdzen(b: &Baza, p: &Postac, s: &Sytuacja) -> Vec<u32> {
    let zestawy = b.rdzenie.get(&p.nr).into_iter().flatten().map(|(v, ocena)| {
        let v: Vec<u32> = v.iter().filter_map(|i| b.na_mapie(*i, s.mapa)).collect();
        // Pojedynczy Long Sword pasuje do wszystkiego, więc liczy się dopiero większy kawałek.
        let juz: f32 = v.iter().map(|i| zaczete(b, *i, &s.mam)).filter(|z| *z > 0.35).sum();
        (juz + ocena, v)
    });
    zestawy.max_by(|a, b| a.0.total_cmp(&b.0)).map_or(vec![], |z| z.1)
}
/// Trzy pierwsze cele na początek meczu.
pub fn plan(b: &Baza, s: &Sytuacja) -> Vec<String> {
    let Some(p) = b.postacie.get(&s.postac) else { return vec![] };
    rdzen(b, p, s).iter().filter_map(|i| Some(b.rzeczy.get(i)?.nazwa.clone())).collect()
}

/// Cały plecak w kolejności kupowania, zanim jeszcze wiadomo, kto jest po drugiej stronie.
pub fn lista(b: &Baza, postac: &str, mapa: u32) -> Vec<u32> {
    let mut s = Sytuacja { postac: postac.into(), mapa, zloto: i32::MAX, mam: vec![], wolne: 6, cel: None, droga: None, wprost: false, questy: Default::default(), sprzedane: vec![], wrogowie: vec![] };
    while s.wolne > 0 && let Some(r) = przedmiot(b, &s) {
        s.mam.push(r.nr);
        s.wolne -= 1;
    }
    s.mam
}

/// Sposoby grania, które gracze nazywają tak samo w każdym języku.
pub(super) const STYLE: [(&str, fn(u32, &Rzecz) -> bool); 7] = [
    ("AP", |_, r| r.tag("SpellDamage") && !r.tag("Damage") && !r.leczy),
    ("On-Hit", |nr, _| [3124, 3153, 6672, 3302, 3091, 3115].contains(&(nr % 10_000))),
    ("Crit", |_, r| r.tag("CriticalStrike")),
    ("Lethality", |_, r| r.zabojcza),
    ("Bruiser", |_, r| r.tag("Damage") && r.tag("Health")),
    ("Support", |_, r| r.leczy),
    ("Tank", |_, r| (r.tag("Armor") || r.tag("SpellBlock") || r.tag("Health")) && !r.tag("Damage") && !r.tag("SpellDamage") && !r.tag("AttackSpeed") && !r.leczy),
];
/// Zestaw do sklepu: styl, a gdy w tym stylu jest ich kilka, także rzecz, od której się różni.
pub struct Zestaw {
    pub styl: &'static str,
    pub inaczej: Option<u32>,
    pub rzeczy: Vec<u32>,
}
impl Zestaw {
    pub fn inna<'a>(&self, b: &'a Baza) -> Option<&'a str> {
        self.inaczej.map(|i| b.rzeczy[&i].nazwa.as_str())
    }
}
/// Nazwa drogi i to samo zwykłymi słowami, dla kogoś, kto nie zna nazw stylów. `inna` = rzecz, którą ta lista różni się od głównej w tym samym stylu.
pub fn nazwa(jaka: &str, inna: Option<&str>) -> (String, String) {
    let (tytul, opis) = match jaka {
        "AP" => ("AP", "moc umiejętności"),
        "On-Hit" => ("On-Hit", "szybkie ataki"),
        "Crit" => ("Crit", "ciosy krytyczne"),
        "Lethality" => ("Lethality", "przebijanie pancerza"),
        "Bruiser" => ("Bruiser", "siła i zdrowie"),
        "Support" => ("Support", "leczenie i tarcze"),
        "Tank" => ("Tank", "wytrzymałość"),
        "AD" => ("AD", "siła ataku"),
        "leczenie" => ("Oni się leczą", "osłabia leczenie"),
        "magia" => ("Dużo magii", "chroni przed nią"),
        "fizyczne" => ("Dużo ciosów", "daje pancerz"),
        "pancerz" => ("Mają tanki", "przebija pancerz"),
        "kolejnosc" => ("Inny początek", "ta sama lista"),
        "quest" => ("Quest z karty", "tego wymaga"),
        "quest?" => ("Quest z karty", "jeśli ją masz"),
        _ => ("Mix", "po trochu"),
    };
    inna.map_or((t(tytul).into(), t(opis).into()), |i| (tf("{1} inaczej", &[&t(tytul)]), i.into()))
}
/// Zestawy do sklepu; pierwszy to lista, którą zwierzak sam by wybrał.
pub fn zestawy(b: &Baza, postac: &str, mapa: u32) -> Vec<Zestaw> {
    let glowna = lista(b, postac, mapa);
    let (Some(p), 6) = (b.postacie.get(postac), glowna.len()) else { return vec![] };
    let w = |v: &[u32], s: usize| v.iter().filter(|i| !b.rzeczy[i].buty() && STYLE[s].1(**i, &b.rzeczy[i])).count();
    let styl = |v: &[u32]| (0..STYLE.len()).rev().max_by_key(|s| w(v, *s)).filter(|s| w(v, *s) * 2 >= v.len());
    let ad = |v: &[u32]| v.iter().filter(|i| b.rzeczy[i].tag("Damage")).count() * 2 >= v.len();
    let nazwa = |s: Option<usize>, v: &[u32]| s.map_or(if ad(v) { "AD" } else { "Mix" }, |s| STYLE[s].0);
    let swoj = styl(&glowna);
    let but = b.na_mapie(buty(p, &Wrogowie::nowi(b, &[])), mapa).filter(|_| p.nr != BOSA && mapa != 30);
    let czeste: Vec<(u32, f32, f32)> = b.polecane.get(&p.nr).into_iter().flatten().filter_map(|(i, ocena, czesto)| Some((b.na_mapie(*i, mapa)?, *ocena, *czesto))).filter(|k| b.rzeczy[&k.0].gotowa()).collect();
    let wejdzie = |z: &[u32], i: u32| z.len() < 5 && !z.contains(&i) && !z.iter().any(|m| b.rzeczy[m].jedyne.iter().any(|j| b.rzeczy[&i].jedyne.contains(j)));
    let dokoncz = |mut z: Vec<u32>, s: Option<usize>, podobny: &[u32]| {
        // Brakujące miejsca zajmuje to, co na tej postaci i tak się sprawdza, najpierw z zestawu w tym samym stylu.
        for i in podobny.iter().chain(&glowna).filter(|i| b.rzeczy[i].gotowa()) {
            if wejdzie(&z, *i) && !obca(b, *i, &z) {
                z.push(*i);
            }
        }
        // Buty pod styl, a nie pod klasę postaci: moc umiejętności albo prędkość ataku.
        let but = match (nazwa(s, &z), but.map(|b| b % 10_000)) {
            ("AP", Some(3006)) => b.na_mapie(3020, mapa),
            ("On-Hit" | "Crit", Some(3020)) => b.na_mapie(3006, mapa),
            _ => but,
        };
        if let Some(but) = but {
            z.insert(1, but);
        }
        z
    };
    let mut inne: Vec<(f32, Zestaw)> = (0..STYLE.len())
        .filter(|s| Some(*s) != swoj)
        .filter_map(|s| {
            let mut v: Vec<_> = czeste.iter().filter(|k| k.2 > 0.01 && STYLE[s].1(k.0, &b.rzeczy[&k.0])).collect();
            // Styl istnieje, gdy gracze naprawdę kupują w nim trzy różne rzeczy.
            v.sort_by(|a, b| b.2.total_cmp(&a.2));
            let popularny = v.get(2)?.2;
            // Najpierw to, co kupuje wielu, potem to, co najlepiej działa.
            v[3..].sort_by(|a, b| b.1.total_cmp(&a.1));
            let mut z: Vec<u32> = vec![];
            for k in v {
                if wejdzie(&z, k.0) {
                    z.push(k.0);
                }
            }
            let rzeczy = dokoncz(z, Some(s), &[]);
            (popularny > 0.03 && rzeczy.len() >= 5 && w(&rzeczy, s) >= 3).then_some((popularny, Zestaw { styl: STYLE[s].0, inaczej: None, rzeczy }))
        })
        .collect();
    inne.sort_by(|a, b| b.0.total_cmp(&a.0));
    let mut v: Vec<_> = std::iter::once(Zestaw { styl: nazwa(swoj, &glowna), inaczej: None, rzeczy: glowna.clone() }).chain(inne.into_iter().take(3).map(|k| k.1)).collect();
    // Postać z jednym stylem też ma w czym wybierać: częste początki z rzeczą, której nie ma w żadnym zestawie.
    for (rdzen, _) in b.rdzenie.get(&p.nr).into_iter().flatten() {
        let Some(rdzen) = rdzen.iter().map(|i| b.na_mapie(*i, mapa).filter(|i| b.rzeczy[i].gotowa())).collect::<Option<Vec<_>>>() else { continue };
        // Dwóch rzeczy z tą samą wyjątkową umiejętnością gra nie sprzeda.
        if rdzen.iter().enumerate().any(|(n, i)| rdzen[..n].iter().any(|m| b.rzeczy[m].jedyne.iter().any(|j| b.rzeczy[i].jedyne.contains(j)))) {
            continue;
        }
        if v.len() < 3 && let Some(nowa) = rdzen.iter().find(|i| !v.iter().any(|z| z.rzeczy.contains(i))).copied() {
            let s = styl(&rdzen);
            let styl = nazwa(s, &rdzen);
            let podobny = v.iter().find(|z| z.styl == styl).map_or(vec![], |z| z.rzeczy.clone());
            let rzeczy = dokoncz(rdzen, s, &podobny);
            if rzeczy.len() >= 5 {
                v.push(Zestaw { styl, inaczej: Some(nowa), rzeczy });
            }
        }
    }
    // Na niektórych wszyscy kupują to samo, np. Mundo. Druga i trzecia droga powstaje wtedy z rzeczy, które też się na nim sprawdzają.
    let srednio = czeste.iter().map(|k| k.1 * k.2).sum::<f32>() / czeste.iter().map(|k| k.2).sum::<f32>().max(f32::EPSILON);
    let nadaje = |k: &&(u32, f32, f32)| {
        let r = &b.rzeczy[&k.0];
        // Wojownik na siłę ataku nie ma jednego stylu, ale rzeczy tanka to już nie jego droga.
        k.2 > 0.02 && k.1 > srednio - 0.06 && !r.buty() && !obca(b, k.0, &glowna) && (swoj.is_some() || !ad(&glowna) || r.tag("Damage"))
    };
    // Odpowiedź na tanki albo leczenie nie jest dobrym początkiem.
    let na_potem = |i: u32| NA_TANKI.contains(&(i % 10_000)) || b.rzeczy[&i].rany;
    let mut popularne: Vec<_> = czeste.iter().filter(nadaje).collect();
    popularne.sort_by(|a, b| na_potem(a.0).cmp(&na_potem(b.0)).then(b.2.total_cmp(&a.2)));
    let mut w_stylu: Vec<_> = popularne.iter().filter(|k| swoj.is_none_or(|s| STYLE[s].1(k.0, &b.rzeczy[&k.0]))).copied().collect();
    w_stylu.sort_by(|a, b| na_potem(a.0).cmp(&na_potem(b.0)).then(b.1.total_cmp(&a.1)));
    while v.len() < 3 {
        // Zaczyna się jak główna lista, bo np. Heartsteel musi rosnąć od początku meczu.
        let nowe = |skad: &[&(u32, f32, f32)]| {
            let mut z = vec![glowna[0]];
            for k in skad {
                if z.len() < 4 && wejdzie(&z, k.0) && !v.iter().any(|x| x.rzeczy.contains(&k.0)) {
                    z.push(k.0);
                }
            }
            z
        };
        // Gdy w stylu nic już nie zostało, bierze to, co gracze i tak najczęściej kupują.
        let nowe = Some(nowe(&w_stylu)).filter(|z| z.len() > 2).unwrap_or_else(|| nowe(&popularne));
        // Jedna inna rzecz to jeszcze nie inna droga.
        let (Some(pierwsza), true) = (nowe.get(1).copied(), nowe.len() > 2) else { break };
        let rzeczy = dokoncz(nowe, swoj, &glowna);
        if rzeczy.len() < 5 {
            break;
        }
        v.push(Zestaw { styl: nazwa(styl(&rzeczy), &rzeczy), inaczej: Some(pierwsza), rzeczy });
    }
    v
}
/// Rzeczy na szczególnych przeciwników: sekcja z powodem i do trzech najlepszych przedmiotów spoza `mam`, pasujących do stylu.
/// Na końcu, pod nazwą `zamiast`, dobre na każdego.
pub fn na_okazje(b: &Baza, postac: &str, mapa: u32, styl: &str, mam: &[u32]) -> Vec<(&'static str, Vec<u32>)> {
    let Some(p) = b.postacie.get(postac) else { return vec![] };
    let pasuje = |r: &Rzecz| match styl {
        "AP" => !r.tag("Damage"),
        "Tank" | "Support" | "Mix" => true,
        _ => !r.tag("SpellDamage") || r.tag("Damage"),
    };
    let wszyscy = Wrogowie { magia: 5, fizyczni: 5, lecza: 5, twardzi: 5 };
    let mut v: Vec<_> = b.polecane.get(&p.nr).into_iter().flatten().filter_map(|(i, ocena, czesto)| Some((b.na_mapie(*i, mapa)?, *ocena, *czesto))).filter(|k| k.2 > 0.01 && !mam.contains(&k.0) && b.rzeczy[&k.0].gotowa() && pasuje(&b.rzeczy[&k.0])).collect();
    v.sort_by(|a, b| b.1.total_cmp(&a.1));
    let grupa = |powod| v.iter().map(|k| k.0).filter(|i| wszyscy.powod(b, *i) == Some(powod)).take(3).collect::<Vec<_>>();
    let w_stylu = |i: u32| STYLE.iter().find(|s| s.0 == styl).is_none_or(|s| s.1(i, &b.rzeczy[&i]));
    let zamiast = v.iter().filter(|k| k.2 > 0.04 && w_stylu(k.0) && wszyscy.powod(b, k.0).is_none()).map(|k| k.0).take(4).collect();
    ["leczenie", "magia", "fizyczne", "pancerz"].map(|k| (k, grupa(k))).into_iter().chain([("zamiast", zamiast)]).filter(|g| !g.1.is_empty()).collect()
}
/// Najczęściej noszone buty spoza `mam`.
pub fn inne_buty(b: &Baza, postac: &str, mapa: u32, mam: &[u32]) -> Vec<u32> {
    let nr = b.postacie.get(postac).map_or(0, |p| p.nr);
    let mut v: Vec<_> = b.polecane.get(&nr).into_iter().flatten().filter_map(|(i, _, czesto)| Some((b.na_mapie(*i, mapa)?, *czesto))).filter(|k| k.1 > 0.03 && b.rzeczy[&k.0].buty() && !mam.contains(&k.0)).collect();
    v.sort_by(|a, b| b.1.total_cmp(&a.1));
    v.into_iter().map(|k| k.0).take(2).collect()
}
/// Pierwsze zakupy w drodze do `cel`, póki starcza złota.
pub fn na_start(b: &Baza, postac: &str, mapa: u32, cel: u32, zloto: i32) -> Vec<u32> {
    let mut s = Sytuacja { postac: postac.into(), mapa, zloto, mam: vec![], wolne: 6, cel: None, droga: None, wprost: false, questy: Default::default(), sprzedane: vec![], wrogowie: vec![] };
    let w = Wrogowie::nowi(b, &[]);
    while let Some(p) = Some(do_celu(b, &s, &w, cel)).filter(|r| r.kup.is_some()).map(|r| r.teraz) {
        s.mam.push(p.nr);
        s.wolne -= 1;
        s.zloto -= p.zloto;
    }
    s.mam
}

/// Rzeczy z plecaka pod numerami ze sklepu.
pub fn ze_sklepu(b: &Baza, s: &Sytuacja) -> Vec<u32> {
    let zwykly = |m: &u32| {
        let m = *b.przemiany.get(m).unwrap_or(m);
        // Tryby specjalne mają te same rzeczy pod numerem z przedrostkiem, np. 773031.
        Some(m % 10_000).filter(|n| s.mapa != 30 && m > 10_000 && b.na_mapie(*n, s.mapa) == Some(*n)).unwrap_or(m)
    };
    s.mam.iter().map(zwykly).collect()
}
/// Czy `czesc` wchodzi w skład `nr`, także przez inną część.
pub fn zawiera(b: &Baza, nr: u32, czesc: u32) -> bool {
    b.rzeczy.get(&nr).is_some_and(|r| r.z.iter().any(|z| *z == czesc || zawiera(b, *z, czesc)))
}
/// Co gracz pewnie składa, skoro kupił `czesc` spoza rady: najczęściej kupowany na tej postaci przedmiot z tą częścią.
/// Nie zmienia zdania, gdy `dotad` jest już złożony w większej części.
pub fn w_strone(b: &Baza, s: &Sytuacja, czesc: u32, dotad: u32) -> Option<Rada> {
    let p = b.postacie.get(&s.postac)?;
    let mam = ze_sklepu(b, s);
    let mut v: Vec<(u32, f32)> = b.polecane.get(&p.nr)?.iter().filter_map(|(i, _, czesto)| Some((b.na_mapie(*i, s.mapa)?, *czesto))).filter(|k| zawiera(b, k.0, czesc)).collect();
    v.sort_by(|a, b| b.1.total_cmp(&a.1));
    v.into_iter().filter(|k| zaczete(b, k.0, &mam) >= zaczete(b, dotad, &mam)).find_map(|(i, _)| przedmiot(b, &Sytuacja { cel: Some(i), ..s.clone() }).filter(|r| r.nr == i))
}

/// Sześć gotowych przedmiotów, licząc buty: nie ma już czego kupować.
pub fn pelny(b: &Baza, s: &Sytuacja) -> bool {
    ze_sklepu(b, s).iter().filter_map(|m| b.rzeczy.get(m)).filter(|r| r.gotowa() || r.buty()).count() >= 6
}
pub fn przedmiot(b: &Baza, s: &Sytuacja) -> Option<Rada> {
    let mut r = rada(b, s, None)?;
    if r.albo.is_none() && !r.brak_miejsca {
        let stac = r.kup.is_some();
        let inna = rada(b, &Sytuacja { cel: None, ..s.clone() }, Some(r.nr));
        r.albo = inna.filter(|i| !i.brak_miejsca && (i.kup.is_some() || !stac)).map(|i| i.teraz).filter(|t| t.nr != r.teraz.nr && !zawiera(b, r.teraz.nr, t.nr));
    }
    Some(r)
}
/// `bez` = przedmiot, którego nie bierze pod uwagę.
fn rada(b: &Baza, s: &Sytuacja, bez: Option<u32>) -> Option<Rada> {
    let p = b.postacie.get(&s.postac)?;
    if pelny(b, s) {
        return None;
    }
    let s = &Sytuacja { postac: s.postac.clone(), wrogowie: s.wrogowie.clone(), sprzedane: s.sprzedane.clone(), mam: ze_sklepu(b, s), ..*s };
    let w = Wrogowie::nowi(b, &s.wrogowie);
    let moje: Vec<_> = s.mam.iter().filter_map(|m| b.rzeczy.get(m)).collect();
    let (gotowe, ma_buty) = (moje.iter().filter(|r| r.gotowa()).count(), moje.iter().any(|r| r.buty()));
    let miesci = |i: u32| miesci(b, s, i);
    let wolny = |i: &u32| Some(*i) != bez && wolny(b, s, *i);
    let wybrana = s.droga.and_then(|i| zestawy(b, &s.postac, s.mapa).into_iter().nth(i)).map(|z| z.rzeczy);
    let but = match buty(p, &w) {
        // Osłona przed przeciwnikami jest ważniejsza niż buty z listy.
        oslona @ (3111 | 3047) => oslona,
        zwykle => wybrana.iter().flatten().copied().find(|i| b.rzeczy[i].buty()).unwrap_or(zwykle),
    };
    let brak: Vec<u32> = wybrana.map(|mut v| { v.retain(|i| !b.rzeczy[i].buty()); v }).unwrap_or_else(|| rdzen(b, p, s)).into_iter().filter(wolny).collect();
    let but = b.na_mapie(but, s.mapa).filter(|i| wolny(i) && !ma_buty && gotowe >= 1 && p.nr != BOSA && s.mapa != 30 && miesci(*i));
    // Najpierw kończy to, co zaczęte, potem buty, potem reszta po kolei.
    let trzymany = s.cel.filter(|i| wolny(i) && (zaczete(b, *i, &s.mam) > 0.1 || s.wprost && miesci(*i)));
    let zaczety = trzymany.or_else(|| brak.iter().copied().find(|i| zaczete(b, *i, &s.mam) > 0.35));
    let cel = zaczety.or(but).or_else(|| brak.iter().copied().find(|i| miesci(*i))).or_else(|| {
        let dobre = b.polecane.get(&p.nr)?.iter().filter_map(|(i, ocena, czesto)| {
            let nr = b.na_mapie(*i, s.mapa)?;
            let powod = w.powod(b, nr);
            // Rzadki przedmiot ma sens tylko wtedy, gdy odpowiada na tych przeciwników.
            let wolno = *czesto > match powod {
                Some("leczenie") => 0.01,
                Some(_) => 0.03,
                None => 0.04,
            };
            let plus = if powod.is_some() { 0.025 } else { 0.0 } + 0.05 * zaczete(b, nr, &s.mam);
            // Przy pełnym plecaku pierwszeństwo ma to, co da się złożyć z jego zawartości.
            (wolno && wolny(&nr)).then_some((ocena + plus + miesci(nr) as u8 as f32 - 0.5 * obca(b, nr, &s.mam) as u8 as f32, nr))
        });
        dobre.max_by(|a, b| a.0.total_cmp(&b.0)).map(|d| d.1)
    })?;
    Some(do_celu(b, s, &w, cel))
}
/// To, co zostanie w plecaku po złożeniu przedmiotu z posiadanych części.
fn reszta(b: &Baza, s: &Sytuacja, nr: u32) -> Vec<u32> {
    let mut pula = s.mam.clone();
    // Same części: drugi taki sam przedmiot nie zwalnia miejsca po pierwszym.
    for z in b.rzeczy.get(&nr).into_iter().flat_map(|r| &r.z) {
        rozbij(b, *z, &mut pula, &mut vec![]);
    }
    pula
}
fn miesci(b: &Baza, s: &Sytuacja, nr: u32) -> bool {
    s.wolne > 0 || reszta(b, s, nr).len() < s.mam.len()
}
/// Gra nie sprzeda drugiego przedmiotu z tą samą wyjątkową umiejętnością, chyba że pierwszy jest jego częścią.
fn wolny(b: &Baza, s: &Sytuacja, nr: u32) -> bool {
    let zostaje = reszta(b, s, nr);
    // Quest każe mieć naraz rzeczy, które zwykle się wykluczają, a potem zamienia je w nagrodę.
    let razem = |m: &u32| QUESTY.iter().zip(s.questy).any(|(q, z)| (z == Some(true) || z.is_some() && s.wprost && s.cel == Some(nr)) && q.rzeczy.contains(&nr) && q.rzeczy.contains(m));
    let oddane = QUESTY.iter().any(|q| q.rzeczy.contains(&nr) && q.nagroda.is_some_and(|n| s.mam.contains(&n)));
    let ma = |j: &String| zostaje.iter().filter(|m| !razem(m)).filter_map(|m| b.rzeczy.get(m)).any(|r| r.jedyne.contains(j));
    !oddane && !s.mam.contains(&nr) && b.rzeczy.get(&nr).is_some_and(|r| !r.jedyne.iter().any(ma) && !s.sprzedane.iter().any(|m| *m == nr || r.buty() && b.rzeczy[m].buty()))
}
/// Czy tego przedmiotu wymaga quest z karty, i czy na pewno.
fn z_questa(s: &Sytuacja, nr: u32) -> Option<bool> {
    QUESTY.iter().zip(s.questy).filter(|(q, _)| q.rzeczy.contains(&nr)).filter_map(|(_, z)| z).max()
}
/// Co kupić teraz w drodze do `cel`; plecak już pod numerami ze sklepu.
fn do_celu(b: &Baza, s: &Sytuacja, w: &Wrogowie, cel: u32) -> Rada {
    let miesci = |i: u32| miesci(b, s, i);
    let mut brak = vec![];
    let ile = rozbij(b, cel, &mut s.mam.clone(), &mut brak);
    // Kupowana osobno część zabiera z plecaka wszystko, co do niej pasuje, a nie tylko to, co zostało po innych.
    for (nr, cena) in &mut brak {
        let (r, mut pula) = (&b.rzeczy[nr], s.mam.clone());
        *cena = r.baza + r.z.iter().map(|z| rozbij(b, *z, &mut pula, &mut vec![])).sum::<i32>();
    }
    let brak_miejsca = !miesci(cel);
    let caly = ile <= s.zloto && !brak_miejsca;
    // Najdroższa część, na którą wystarcza, inna niż `procz` i nie taka, która w niej siedzi.
    let czesc = |procz: Option<u32>| brak.iter().filter(|c| c.1 <= s.zloto && c.0 != cel && miesci(c.0) && procz.is_none_or(|p| c.0 != p && !zawiera(b, p, c.0))).max_by_key(|c| c.1).copied();
    let kup = if caly { Some((cel, ile)) } else { czesc(None) };
    let albo = kup.filter(|_| !caly).and_then(|k| czesc(Some(k.0)));
    let brakuje = (ile - s.zloto).max(0);
    let teraz = match kup {
        Some((nr, cena)) => pozycja(b, nr, cena, false),
        None if brak_miejsca => pozycja(b, cel, ile, false),
        None => pozycja(b, cel, brakuje, true),
    };
    Rada {
        cel: b.rzeczy[&cel].nazwa.clone(),
        nr: cel,
        kup: kup.map(|k| b.rzeczy[&k.0].nazwa.clone()),
        caly,
        brakuje,
        brak_miejsca,
        powod: if z_questa(s, cel) == Some(true) { Some("quest") } else { w.powod(b, cel) },
        potem: (teraz.nr != cel).then(|| pozycja(b, cel, brakuje, true)),
        albo: albo.map(|(nr, cena)| pozycja(b, nr, cena, false)),
        teraz,
    }
}

/// Jedna z dróg do wyboru: sposób grania albo odpowiedź na przeciwników.
#[derive(Clone, PartialEq, Debug)]
pub struct Droga {
    /// Miejsce tej listy w `zestawy`; odpowiedź na przeciwników nie zmienia listy.
    pub nr: Option<usize>,
    /// Gotowy przedmiot, do którego dąży.
    pub cel: u32,
    /// Styl, np. „AP”, albo sekcja z powodem, np. `pancerz`; razem z `inna` daje nazwę.
    pub jaka: &'static str,
    pub inna: Option<String>,
    pub teraz: Pozycja,
    /// Dokąd to prowadzi, od najbliższego.
    pub potem: Vec<Pozycja>,
}
/// Tyle dróg mieści się w dymku.
const DROG: usize = 3;
/// Drogi, którymi da się pójść z tym plecakiem i złotem, zaczynając od `moja`, czyli rady zwierzaka. Każda zaczyna się od innego zakupu.
pub fn drogi(b: &Baza, s: &Sytuacja, moja: &Rada) -> Vec<Droga> {
    let s = &Sytuacja { mam: ze_sklepu(b, s), ..s.clone() };
    let w = Wrogowie::nowi(b, &s.wrogowie);
    let zestawy = zestawy(b, &s.postac, s.mapa);
    let gotowe: Vec<u32> = s.mam.iter().copied().filter(|m| b.rzeczy.get(m).is_some_and(|r| r.gotowa())).collect();
    let ma_buty = s.mam.iter().any(|m| b.rzeczy.get(m).is_some_and(|r| r.buty()));
    // Styl, w którym nic jeszcze nie ma, przestaje być wyborem, gdy plecak poszedł już gdzie indziej.
    let zgodny = |z: &&Zestaw| gotowe.iter().filter(|m| z.rzeczy.contains(m)).count() * 2 >= gotowe.len();
    let dalej = |z: &Zestaw| z.rzeczy.iter().copied().filter(|i| wolny(b, s, *i) && !(ma_buty && b.rzeczy[i].buty())).collect::<Vec<_>>();
    let znajdz = |f: &dyn Fn(&Zestaw) -> bool| zestawy.iter().position(|z| zgodny(&z) && f(z));
    let moj = s.droga.filter(|i| *i < zestawy.len()).or_else(|| znajdz(&|z| z.rzeczy.contains(&moja.nr))).or_else(|| znajdz(&|_| true));
    let (styl, plan) = moj.map_or(("Mix", vec![]), |i| (zestawy[i].styl, dalej(&zestawy[i])));
    let droga = |nr: Option<usize>, jaka, r: &Rada, teraz: &Pozycja, plan: &[u32]| {
        let potem = std::iter::once(r.nr).chain(plan.iter().copied().filter(|i| *i != r.nr)).filter(|i| *i != teraz.nr);
        let inna = nr.filter(|_| !matches!(jaka, "kolejnosc" | "quest" | "quest?")).and_then(|i| zestawy[i].inna(b)).map(String::from);
        Droga { nr, cel: r.nr, jaka, inna, teraz: teraz.clone(), potem: potem.take(3).map(|i| pozycja(b, i, if i == r.nr { r.brakuje } else { b.rzeczy[&i].cena }, i == r.nr)).collect() }
    };
    let quest = |pewny: bool| if pewny { "quest" } else { "quest?" };
    let moja_jaka = z_questa(s, moja.nr).filter(|pewny| *pewny || s.wprost && s.cel == Some(moja.nr)).map_or(styl, quest);
    let mut v = vec![droga(moj, moja_jaka, moja, &moja.teraz, &plan)];
    // Tylko karta z questem może radzić rzeczy, które bez niego się wykluczają.
    let z_questem = Sytuacja { questy: s.questy.map(|q| q.map(|_| true)), ..s.clone() };
    let z_kart: Vec<_> = QUESTY.iter().zip(s.questy).filter(|(q, _)| !q.rzeczy.contains(&moja.nr)).filter_map(|(q, z)| {
        let brak: Vec<u32> = q.rzeczy.iter().copied().filter(|i| wolny(b, &z_questem, *i)).collect();
        Some((quest(z?), brak.iter().chain(&plan).copied().collect::<Vec<_>>(), brak))
    }).collect();
    let okazje = na_okazje(b, &s.postac, s.mapa, styl, &s.mam).into_iter().filter_map(|(powod, mut v)| {
        // Rzecz może odpowiadać na kilka powodów, a ten z nazwy musi być prawdziwy przy tych przeciwnikach.
        v.retain(|i| w.powod(b, *i) == Some(powod));
        (moja.powod != Some(powod) && !v.is_empty()).then_some((None, powod, v, &plan[..]))
    });
    let style: Vec<_> = zestawy.iter().enumerate().filter(|(i, z)| Some(*i) != moj && zgodny(z)).map(|(i, z)| (i, z.styl, dalej(z))).collect();
    let mut kolejka: Vec<_> = okazje.chain(style.iter().map(|(i, styl, v)| (Some(*i), *styl, v.clone(), &v[..]))).collect();
    if gotowe.is_empty() {
        // Z pustym plecakiem wybiera się styl, potem ważniejsi są przeciwnicy, a na końcu ten sam styl z innymi rzeczami.
        kolejka.sort_by_key(|k| k.0.map_or(1, |i| if zestawy[i].inaczej.is_some() { 2 } else { 0 }));
    }
    if moja_jaka == styl {
        // Ten sam zestaw w innej kolejności to najmniejsza różnica, więc idzie na koniec.
        kolejka.push((moj, "kolejnosc", plan.clone(), &plan));
    } else {
        // Quest nie zasłania zwykłej listy gracza.
        kolejka.insert(0, (moj, styl, plan.clone(), &plan));
    }
    kolejka.splice(..0, z_kart.iter().map(|(jaka, dalej, brak)| (None, *jaka, brak.clone(), &dalej[..])));
    for (nr, jaka, mut cele, dalej) in kolejka {
        let z_karty = jaka.starts_with("quest");
        let s = if z_karty { &z_questem } else { s };
        // Buty są prawie wszędzie takie same, więc po nich nie widać, że to inna droga.
        cele.sort_by_key(|i| b.rzeczy[i].buty());
        let Some(cel) = cele.into_iter().find(|i| wolny(b, s, *i) && !v.iter().any(|d| d.cel == *i)) else { continue };
        let r = do_celu(b, s, &w, cel);
        let nowy = |p: &&Pozycja| !v.iter().any(|d| d.teraz.nr == p.nr);
        // Ta sama część w dwóch drogach to żaden wybór, więc druga zaczyna się od innej. Quest trzeba pokazać mimo to.
        if let Some(teraz) = Some(&r.teraz).filter(nowy).or(r.albo.as_ref().filter(nowy)).or(Some(&r.teraz).filter(|_| z_karty)) && v.len() < DROG && !r.brak_miejsca && (r.kup.is_some() || moja.kup.is_none() || z_karty) {
            let nowa = droga(nr, jaka, &r, teraz, dalej);
            v.push(nowa);
        }
    }
    v
}
/// Którą z dróg poszedł gracz, skoro ma już `mam`, a w nim nowe `nr`: jej lista i cel. Najpierw ta, która dokładnie to radziła, potem ta, której to jest częścią.
/// Nie zmienia zdania, gdy cel pierwszej drogi już przed tym zakupem był złożony w większej części, chyba że to dokładnie zakup z innej karty i pierwszej się nie przyda.
pub fn wybral(b: &Baza, drogi: &[Droga], mam: &[u32], nr: u32) -> Option<(Option<usize>, u32)> {
    let przed: Vec<u32> = mam.iter().copied().filter(|m| *m != nr).collect();
    let dotad = zaczete(b, drogi.first()?.cel, &przed);
    let czesc = |cel: u32| cel == nr || zawiera(b, cel, nr);
    let wprost = drogi.iter().find(|d| d.teraz.nr == nr);
    if let Some(d) = wprost.filter(|_| !czesc(drogi[0].cel)) {
        return Some((d.nr, d.cel));
    }
    let krok = wprost.or_else(|| drogi.iter().find(|d| czesc(d.cel))).map(|d| (d.nr, d.cel));
    krok.or_else(|| drogi.iter().find_map(|d| Some((d.nr, d.potem.iter().find(|p| czesc(p.nr))?.nr)))).filter(|d| zaczete(b, d.1, mam) >= dotad)
}
/// Lista, do której plecak razem z `cel` pasuje lepiej niż do obecnej.
pub fn lepsza_lista(b: &Baza, s: &Sytuacja, cel: u32) -> Option<usize> {
    let mam = ze_sklepu(b, s);
    let ile: Vec<_> = zestawy(b, &s.postac, s.mapa).iter().map(|z| z.rzeczy.iter().filter(|i| **i == cel || mam.contains(i)).count()).collect();
    let naj = (0..ile.len()).rev().max_by_key(|i| ile[*i])?;
    (ile[naj] > ile[s.droga.filter(|i| *i < ile.len()).unwrap_or(0)]).then_some(naj)
}

//! Prawdziwe słowa piosenek z otwartej bazy LRCLIB (https://lrclib.net), linijka po linijce z czasem.
//! Do bazy idą tylko tytuł i wykonawca. Słowa zostają w pamięci programu, na dysk nic nie trafia.
use crate::{
    aktualizacje::{Blad, pobierz},
    dymek,
    media::{self, Gra, slowa as wyrazy},
};
use serde::Deserialize;
use std::{
    collections::{BTreeSet, VecDeque},
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};

/// Linijka tekstu i jej czasy w sekundach od początku piosenki.
#[derive(Debug, PartialEq)]
pub struct Linijka {
    pub tekst: String,
    /// Początek śpiewu; `wejscie` = chwilę wcześniej, żeby zdążyć przeczytać.
    pub od: f32,
    wejscie: f32,
    /// Przez tyle sekund kolejne słowa się podświetlają.
    spiew: f32,
    /// Wtedy dymek znika albo wchodzi następna linijka.
    koniec: f32,
}
pub type Slowa = Arc<Vec<Linijka>>;

/// Która linijka jest w sekundzie `t`, ile jej słów już wybrzmiało i czy jeszcze trwa śpiew. `None` = przerwa.
pub fn chwila(l: &[Linijka], t: f32) -> Option<(usize, usize, bool)> {
    let i = l.partition_point(|x| x.wejscie <= t).checked_sub(1)?;
    let x = l.get(i).filter(|x| t < x.koniec)?;
    if t < x.od {
        return Some((i, 0, false));
    }
    // Dłuższe słowo trwa dłużej: podświetlenie idzie po literach, a nie po słowach.
    let litera = (t - x.od) / x.spiew * (x.tekst.chars().count() + 1) as f32;
    Some((i, x.tekst.chars().take(litera as usize).filter(|c| *c == ' ').count() + 1, t < x.od + x.spiew))
}
/// Po tym poznaje piosenkę w ustawieniach; tytułów tam nie ma.
pub fn znak(g: &Gra) -> u64 {
    format!("{}|{}", proste(&g.tytul), proste(&g.wykonawca)).bytes().fold(0xcbf2_9ce4_8422_2325, |h, b| (h ^ b as u64).wrapping_mul(0x100_0000_01b3))
}

// ---------- Tekst z czasami (LRC) ----------
/// Tyle przed śpiewem pokazuje linijkę, jeśli poprzednia już wybrzmiała.
const WSTEP: f32 = 0.3;
/// Dłuższych linijek nikt nie śpiewa, a dymek zasłoniłby pół ekranu.
const ZNAKOW: usize = 120;
/// Najwięcej linijek w jednej piosence.
const LINIJEK: usize = 1000;

/// „mm:ss.xx” w sekundach.
fn czas(s: &str) -> Option<f32> {
    let (m, s) = s.trim().split_once(':')?;
    let s = s.replace(':', ".");
    // Samo `parse` przyjęłoby też „-1”, „1e9” i „inf”.
    if !m.bytes().all(|b| b.is_ascii_digit()) || !s.bytes().all(|b| b.is_ascii_digit() || b == b'.') {
        return None;
    }
    let (m, s) = (m.parse::<u16>().ok()?, s.parse::<f32>().ok()?);
    (m < 600 && s < 60.0).then_some(m as f32 * 60.0 + s)
}
/// Tekst z sieci może zawierać wszystko: zostaje to, co umie narysować dymek. `None` = obce pismo.
fn czysta(l: &str) -> Option<String> {
    let mut t = String::new();
    let mut reszta = l;
    // Czasy pojedynczych słów: <00:12.34>.
    while let Some((przed, (_, po))) = reszta.split_once('<').and_then(|(a, b)| Some((a, b.split_once('>')?))) {
        t.push_str(przed);
        reszta = po;
    }
    t.push_str(reszta);
    if t.chars().any(|c| c.is_alphabetic() && !dymek::zna(c)) {
        return None;
    }
    let t: String = t.chars().map(|c| if c.is_control() { ' ' } else { c }).filter(|c| *c == ' ' || dymek::zna(*c)).collect();
    let t = t.split_whitespace().collect::<Vec<_>>().join(" ");
    // Same kreski i nutki to znak przerwy.
    if !t.contains(char::is_alphanumeric) {
        return Some(String::new());
    }
    Some(if t.chars().count() > ZNAKOW { format!("{}…", t.chars().take(ZNAKOW - 1).collect::<String>().trim_end()) } else { t })
}
/// Linijki z czasami po kolei; pusta to znak przerwy.
type Surowe = Vec<(f32, String)>;
#[cfg(test)]
pub fn czytaj(lrc: &str) -> Option<Vec<Linijka>> {
    linijki(lrc).map(|l| uloz(&l))
}
/// `None`, gdy nie ma czego pokazać albo pisma nie ma w naszej czcionce.
fn linijki(lrc: &str) -> Option<Surowe> {
    let (mut l, mut przesun, mut obce) = (vec![], 0.0, 0);
    for wiersz in lrc.lines() {
        let (mut czasy, mut r) = (vec![], wiersz.trim_start_matches('\u{feff}').trim());
        while let Some((tag, po)) = r.strip_prefix('[').and_then(|x| x.split_once(']')) {
            if let Some(t) = czas(tag) {
                czasy.push(t);
            } else if let Some(o) = tag.trim().strip_prefix("offset:").and_then(|o| o.trim().parse::<i32>().ok()).filter(|o| (-10_000..=10_000).contains(o)) {
                // Dodatni znaczy: słowa mają być wcześniej.
                przesun = o as f32 / 1000.0;
            } else {
                break;
            }
            r = po.trim_start();
        }
        if czasy.is_empty() {
            continue;
        }
        if l.len() + czasy.len() > LINIJEK {
            return None;
        }
        let tekst = czysta(r).unwrap_or_else(|| {
            obce += 1;
            // Zostaje do porównania: tłumaczenie o tej samej porze ma przegrać z oryginałem, choć go nie pokażemy.
            "\0".into()
        });
        l.extend(czasy.into_iter().map(|t| (t, tekst.clone())));
    }
    l.sort_by(|a, b| a.0.total_cmp(&b.0));
    // Dwie linijki naraz to oryginał i tłumaczenie.
    l.dedup_by(|b, a| b.0 - a.0 < 0.05 && !a.1.is_empty());
    for x in &mut l {
        x.0 -= przesun;
        if x.1 == "\0" {
            x.1.clear();
        }
    }
    let pelne = l.iter().filter(|x| !x.1.is_empty()).count();
    (pelne > 3 && pelne > obce).then_some(l)
}
/// Początki słów, po których poznać smutną i wesołą piosenkę; spacja na końcu = całe słowo.
const SMUTNE: &str = include_str!("../dane/smutne.txt");
/// Znane smutne piosenki, wierszami „wykonawca: tytuł, tytuł”.
const ZNANE: &str = include_str!("../dane/smutne_piosenki.txt");
/// Czy piosenka brzmi smutno: najpierw znane i tytuł, potem słowa. `tempo` w uderzeniach na sekundę, 0 = nie wiadomo.
/// shortcut: liczy słowa po polsku i angielsku; gdy piosenki nie ma w bazie słów, zostają tytuł i spis znanych.
pub fn smutna(g: &Gra, slowa: Option<&Slowa>, tempo: f32) -> bool {
    // „don't” to jedno słowo.
    let wyrazy = |t: &str| proste(&t.replace(['\'', '’'], "")).split(|c: char| !c.is_alphanumeric()).filter(|s| !s.is_empty()).map(String::from).collect::<Vec<_>>();
    let same = |t: &str| format!(" {} ", wyrazy(t).join(" "));
    let (tytul, calosc) = (same(&g.tytul), same(&format!("{} {}", g.wykonawca, g.tytul)));
    let znana = ZNANE.lines().filter_map(|l| l.split_once(": ")).any(|(w, t)| {
        // Tytuł bywa też nazwą wykonawcy albo zwykłym słowem, więc liczy się dopiero to, co zostaje bez wykonawcy.
        calosc.contains(&format!(" {w} ")) && t.split(", ").any(|t| tytul.replacen(&format!(" {w} "), " ", 1).contains(&format!(" {t} ")))
    });
    if znana {
        return true;
    }
    let mut listy = SMUTNE.lines().map(|l| l.split(',').collect::<Vec<_>>());
    let (smutne, wesole, w_tytule, pociesza) = (listy.next().unwrap(), listy.next().unwrap(), listy.next().unwrap(), listy.next().unwrap());
    let trafia = |s: &str, lista: &[&str]| lista.iter().any(|p| p.strip_suffix(' ').map_or(s.starts_with(p), |p| s == p));
    // „Nie płacz” i „no cry” pocieszają, a nie smucą.
    let smuci = |v: &[String], lista: &[&str]| -> Vec<String> {
        (0..v.len()).filter(|i| trafia(&v[*i], lista) && !(*i > 0 && ["nie", "no", "not", "dont", "never", "nigdy", "wont", "bez"].contains(&v[i - 1].as_str()))).map(|i| v[i].clone()).collect()
    };
    let szybka = tempo >= 1.9;
    let w_tytule = !szybka && !pociesza.iter().any(|p| tytul.contains(&format!(" {p} "))) && !smuci(&wyrazy(&g.tytul), &w_tytule).is_empty();
    let Some(l) = slowa else { return w_tytule };
    let (mut s, mut w, mut razem) = (vec![], 0, 0);
    for x in l.iter() {
        let v = wyrazy(&x.tekst);
        s.extend(smuci(&v, &smutne));
        w += v.iter().filter(|q| trafia(q, &wesole)).count();
        razem += v.len();
    }
    let przewaga = s.len() as f32 - w as f32;
    s.sort();
    s.dedup();
    // Jedno smutne słowo powtarzane w refrenie to za mało.
    if s.len() < 2 {
        return w_tytule && przewaga >= 0.0;
    }
    // Do smutnych słów też się tańczy, więc przy szybkiej muszą być bardzo wyraźne, a po smutnym tytule wystarczy, że przeważają.
    przewaga * 100.0 > razem as f32 * if szybka { 2.0 } else if w_tytule { 0.0 } else { 0.6 }
}
fn sylaby(t: &str) -> usize {
    let (p, mut byla) = (proste(t), false);
    let s = p.chars().filter(|c| !std::mem::replace(&mut byla, "aeiouy".contains(*c)) && byla).count();
    // Cyrylica i greka.
    s.max(t.chars().count() / 4)
}
/// Dobiera, jak długo trwa śpiew i kiedy linijka wchodzi i znika. Wagi zmierzone na kilkunastu piosenkach.
fn uloz(l: &[(f32, String)]) -> Vec<Linijka> {
    let mut wynik: Vec<Linijka> = vec![];
    for (i, (od, tekst)) in l.iter().enumerate().filter(|x| !x.1.1.is_empty()) {
        // Przed długą przerwą słowa nie rozciągają się na całą przerwę.
        let spiew = l.get(i + 1).map_or(f32::MAX, |n| 0.9 * (n.0 - od)).min(0.6 + 0.3 * sylaby(tekst) as f32).max(0.05);
        let mut wejscie = od - WSTEP;
        if let Some(p) = wynik.last_mut() {
            wejscie = wejscie.max((p.od + p.spiew).min(*od));
            // Po krótkiej przerwie następna linijka wchodzi w ten sam dymek, bez mrugnięcia.
            p.koniec = if *od < p.od + p.spiew + 4.0 { wejscie } else { p.koniec };
        }
        wynik.push(Linijka { tekst: tekst.clone(), od: *od, wejscie, spiew, koniec: od + spiew + 1.2 });
    }
    wynik
}

// ---------- Wiele wersji tej samej piosenki ----------
fn srodek(mut v: Vec<f32>) -> f32 {
    v.sort_by(f32::total_cmp);
    if v.is_empty() { 0.0 } else { (v[v.len() / 2] + v[(v.len() - 1) / 2]) / 2.0 }
}
/// Czasy wystukują ludzie i każdy myli się inaczej, więc każda linijka dostaje środek ze wszystkich wersji.
/// `wersje`: różnica długości i linijki, od najbliższej; z niej jest tekst. Kiedy zaczyna się śpiew, mówią tylko wersje
/// o prawie tej samej długości: teledysk bywa przesunięty względem płyty o sekundę.
fn uzgodnij(wersje: &[(f32, Surowe)]) -> Option<Surowe> {
    let (o_ile, baza) = wersje.first()?;
    let prog = (o_ile + 0.01).max(1.0);
    let czyste = |l: &Surowe| l.iter().map(|x| proste(&x.1).trim().to_string()).collect::<Vec<_>>();
    let teksty = czyste(baza);
    let mut znane: Vec<(f32, Vec<Option<f32>>)> = vec![];
    for (o_ile, w) in wersje {
        let slowa = czyste(w);
        let roznice: Vec<Option<f32>> = (baza.iter().zip(&teksty))
            .map(|((t, _), b)| w.iter().zip(&slowa).filter(|(_, s)| !b.is_empty() && *s == b).map(|(x, _)| x.0 - t).min_by(|a, b| a.abs().total_cmp(&b.abs())).filter(|r| r.abs() < 4.0))
            .collect();
        // Inny tekst albo ta sama wersja wrzucona drugi raz.
        if roznice.iter().flatten().count() * 2 >= teksty.iter().filter(|t| !t.is_empty()).count() && !znane.iter().any(|z| z.1 == roznice) {
            znane.push((*o_ile, roznice));
        }
    }
    let przesuniecia: Vec<f32> = znane.iter().map(|z| srodek(z.1.iter().flatten().copied().collect())).collect();
    let calosc = srodek(znane.iter().zip(&przesuniecia).filter(|(z, _)| z.0 <= prog).map(|(_, p)| *p).collect());
    let mut wynik: Surowe = vec![];
    for (i, (t, tekst)) in baza.iter().enumerate() {
        let odchylki = znane.iter().zip(&przesuniecia).filter_map(|(z, p)| Some(z.1[i]? - p).filter(|r| r.abs() < 0.8)).collect();
        let t = t + calosc + srodek(odchylki);
        wynik.push((wynik.last().map_or(t, |p| t.max(p.0 + 0.05)), tekst.clone()));
    }
    Some(wynik)
}

// ---------- Kto śpiewa i co ----------
/// Dopiski, które nie należą do tytułu ani nazwy kanału.
const DOPISKI: [&str; 38] = [
    "", "official", "oficjalny", "oficjalne", "oficjalna", "video", "videoclip", "music", "audio", "lyric", "lyrics", "hd", "hq", "4k", "uhd", "1080p", "720p", "teledysk", "tekst", "napisy", "clip", "klip", "wideo", "mv",
    "visualizer", "visualiser", "remaster", "remastered", "version", "wersja", "edit", "radio", "mono", "stereo", "topic", "vevo", "channel", "kanał",
];
/// Nagranie z takim dopiskiem ma inne czasy niż to bez niego.
const WERSJE: [&str; 20] = [
    "live", "żywo", "koncert", "concert", "remix", "mix", "acoustic", "akustycznie", "karaoke", "instrumental", "cover", "nightcore", "slowed", "sped", "speed", "reverb", "8d", "mashup", "demo", "unplugged",
];
fn wersje(t: &str) -> BTreeSet<&'static str> {
    let t = wyrazy(t);
    WERSJE.into_iter().filter(|w| t.contains(&format!(" {w} "))).collect()
}
/// Bez dopisków w nawiasach.
pub fn bez_nawiasow(t: &str) -> String {
    let (mut wynik, mut glebia) = (String::new(), 0);
    for c in t.chars() {
        match c {
            '(' | '[' | '{' => glebia += 1,
            ')' | ']' | '}' => glebia -= 1,
            _ if glebia <= 0 => wynik.push(c),
            _ => {}
        }
    }
    wynik
}
fn rok(x: &str) -> bool {
    x.len() == 4 && x.bytes().all(|b| b.is_ascii_digit())
}
/// Bez „feat. ktoś”, cudzysłowów i dopisków na końcu.
fn obetnij(t: &str) -> String {
    let mut s: Vec<(&str, String)> = t.split_whitespace().map(|x| (x, wyrazy(x).trim().to_string())).collect();
    if let Some(i) = s.iter().skip(1).position(|x| matches!(x.1.as_str(), "feat" | "ft" | "featuring" | "prod")) {
        s.truncate(i + 1);
    }
    let dopisek = |x: Option<&(&str, String)>| x.is_some_and(|x| DOPISKI.contains(&x.1.as_str()) || x.1.ends_with("vevo"));
    // Jedno słowo zostaje: są piosenki „Radio” i „Video”.
    while s.len() > 1 && (dopisek(s.last()) || s.last().is_some_and(|x| rok(&x.1)) && dopisek(s.get(s.len() - 2))) {
        s.pop();
    }
    s.iter().map(|x| x.0).collect::<Vec<_>>().join(" ").trim_matches(|c: char| "\"„”“'’‘,;".contains(c)).to_string()
}
/// Człony rozdzielone kreską: zwykle wykonawca i tytuł.
fn czlony(t: &str) -> Vec<String> {
    let goly = bez_nawiasow(t);
    let t = if goly.trim().is_empty() { t.replace(['(', ')', '[', ']', '{', '}'], " ") } else { goly };
    // „Zespół - Utwór | Gatunek | Wytwórnia”.
    let t = t.split(" | ").find(|x| x.contains(" - ")).or(t.split(" | ").next()).unwrap_or_default().replace(['–', '—'], "-");
    t.split(" - ").map(obetnij).filter(|x| !wyrazy(x).trim().is_empty()).collect()
}

/// Bez ogonków i kropek nad literami: w bazie i na YouTubie różnie z nimi bywa.
fn proste(s: &str) -> String {
    let z = |c| match c {
        'ą' | 'á' | 'à' | 'â' | 'ä' | 'ã' | 'å' => 'a',
        'ć' | 'ç' | 'č' => 'c',
        'ę' | 'é' | 'è' | 'ê' | 'ë' => 'e',
        'í' | 'ì' | 'î' | 'ï' => 'i',
        'ł' => 'l',
        'ń' | 'ñ' => 'n',
        'ó' | 'ö' | 'ô' | 'ò' | 'õ' | 'ø' => 'o',
        'ś' | 'š' => 's',
        'ú' | 'ù' | 'û' | 'ü' => 'u',
        'ź' | 'ż' | 'ž' => 'z',
        c => c,
    };
    wyrazy(s).chars().map(z).collect()
}
fn zbior(s: &str) -> BTreeSet<&str> {
    s.split_whitespace().collect()
}
fn sklejone(a: &str, b: &str) -> bool {
    a.split_whitespace().eq(b.split_whitespace()) || a.replace(' ', "") == b.replace(' ', "")
}
/// „Zespół” to też „Zespół, Gość”.
fn ten_wykonawca(a: &str, b: &str) -> bool {
    let (a, b) = (proste(a), proste(b));
    let (x, y) = (zbior(&a), zbior(&b));
    !x.is_empty() && !y.is_empty() && (x.is_subset(&y) || y.is_subset(&x) || sklejone(&a, &b))
}
/// Tytuł musi się zgadzać prawie w całości: „One” to nie „One More Time”, a „część 1” to nie „część 2”.
fn ten_tytul(a: &str, b: &str) -> bool {
    let (a, b) = (proste(a), proste(b));
    let (x, y) = (zbior(&a), zbior(&b));
    let liczba = |x: &&str| x.bytes().any(|c| c.is_ascii_digit());
    !x.is_empty() && (sklejone(&a, &b) || x.intersection(&y).count() * 8 >= (x.len() + y.len()) * 3 && !x.symmetric_difference(&y).any(liczba))
}

/// Z tytułu filmu: „Utwór live at…”, „Utwór in the Live Lounge”, „Utwór cover by…”, „Utwór slowed”, „Utwór live”.
/// W odtwarzaczach muzyki takie słowa bywają częścią tytułu.
fn bez_dopisku_filmu(t: &str) -> String {
    let s: Vec<(&str, String)> = t.split_whitespace().map(|x| (x, wyrazy(x).trim().to_string())).collect();
    let w = |i: usize| s.get(i).map_or("", |x| x.1.as_str());
    let ile = (1..s.len()).find(|&i| w(i) == "live" && matches!(w(i + 1), "at" | "from" | "on" | "in") && !w(i + 2).is_empty() || matches!((w(i), w(i + 1), w(i + 2)), ("live" | "cover", "", _) | ("in", "the", "live") | ("cover", "by", _) | ("sped" | "speed", "up", _) | ("slowed" | "nightcore", _, _)));
    s[..ile.unwrap_or(s.len())].iter().map(|x| x.0).collect::<Vec<_>>().join(" ")
}
/// Kto śpiewa to naprawdę: „(Zespół cover)”, „[cover Zespół]”; „cover by Kasia” mówi tylko, kto śpiewa teraz.
fn czyj_cover(tytul: &str) -> Option<String> {
    tytul.split(['(', '[']).skip(1).filter_map(|x| x.split([')', ']']).next()).find_map(|x| {
        let v: Vec<&str> = x.split_whitespace().collect();
        let cover = |x: &&str| wyrazy(x).trim() == "cover";
        let reszta = if v.last().is_some_and(cover) { &v[..v.len() - 1] } else if v.first().is_some_and(cover) { &v[1..] } else { return None };
        let zwykle = ["by", "of", "live", "acoustic", "official", "piano", "guitar", "vocal", "my", "full", "band", "rock", "metal", "violin", "drum", "drums", "ukulele", "female", "male", "song", "version"];
        let zwykle = |x: &str| zwykle.contains(&x) || DOPISKI.contains(&x) || WERSJE.contains(&x);
        (!reszta.is_empty() && !zwykle(wyrazy(reszta[0]).trim())).then(|| reszta.join(" "))
    })
}
/// Kogo i o co pytać: najwyżej dwa domysły (wykonawca, tytuł), a przy filmie z uciętym tytułem trzy; lepszy pierwszy.
fn domysly(tytul: &str, wykonawca: &str, film: bool) -> Vec<(String, String)> {
    let (kto, cale) = (czlony(wykonawca).into_iter().next().unwrap_or_default(), czlony(tytul));
    if !film {
        return pary(&cale, &kto);
    }
    let krotkie: Vec<String> = cale.iter().map(|x| bez_dopisku_filmu(x)).collect();
    // „Utwór (Zespół cover)” i „Utwór - Zespół cover” na kanale kogoś, kto to śpiewa.
    let mut d = match (krotkie.as_slice(), czyj_cover(tytul)) {
        ([co], Some(czyj)) => std::iter::once((czyj, co.clone())).chain(pary(&krotkie, &kto)).collect(),
        ([co, czyj], _) if wyrazy(&cale[1]).ends_with(" cover ") && !ten_wykonawca(co, &kto) => vec![(czyj.clone(), co.clone()), (co.clone(), czyj.clone())],
        _ => pary(&krotkie, &kto),
    };
    // „Long Live” i „Run for Cover” to całe tytuły, więc przed uciętym pyta o taki, jaki jest.
    if krotkie != cale && let Some(c) = pary(&cale, &kto).into_iter().next() {
        let sam_koniec = cale.iter().zip(&krotkie).any(|(a, b)| a != b && [" live ", " cover "].iter().any(|x| wyrazy(a).ends_with(x)));
        d.insert(if sam_koniec { 0 } else { d.len().min(1) }, c);
        d.truncate(3);
    }
    d
}
fn pary(c: &[String], kto: &str) -> Vec<(String, String)> {
    let kanal = |t: &String| (!kto.is_empty()).then(|| (kto.to_string(), t.clone()));
    match (c.first(), c.get(1)) {
        (Some(a), Some(b)) => {
            if ten_wykonawca(a, kto) {
                return vec![(a.clone(), b.clone())];
            }
            if ten_wykonawca(b, kto) {
                return vec![(b.clone(), a.clone())];
            }
            // Spotify: „Utwór - Remastered 2011”, „Utwór - 2019 Mix”, „Utwór - Live at…”.
            let dopisek = wyrazy(b).split_whitespace().next().is_some_and(|x| DOPISKI.contains(&x) || WERSJE.contains(&x) || rok(x));
            let mut d = vec![(a.clone(), b.clone())];
            d.extend(kanal(a));
            if dopisek {
                d.reverse();
            }
            d
        }
        (Some(a), None) => kanal(a).into_iter().collect(),
        _ => vec![],
    }
}

// ---------- Baza ----------
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Wpis {
    track_name: Option<String>,
    artist_name: Option<String>,
    duration: Option<f32>,
    synced_lyrics: Option<String>,
}
/// O tyle sekund wolno się różnić nagraniom. Teledysk ze wstępem jest dłuższy i słowa rozjechałyby się z muzyką.
const ROZNICA: f32 = 2.0;
/// Film z YouTube miewa wstęp albo jest coverem. Gdy nie ma słów do tej długości, lepsze takie niż żadne; przesunięcie poprawia się w oknie.
/// shortcut: przesunięcia nie zgaduje; potrzebne byłoby dopasowanie do głosu.
const ROZNICA_FILMU: f32 = 30.0;
/// Na żywo i w coverze śpiewa się te same słowa w podobnym tempie, a w zwolnionym nagraniu już nie.
const TE_SAME_SLOWA: [&str; 9] = ["live", "żywo", "koncert", "concert", "acoustic", "akustycznie", "cover", "demo", "unplugged"];
/// Słowa tej piosenki, uzgodnione z nagrań o zbliżonej długości. `luzno`: także z innego nagrania niż to, które gra.
fn wybierz(wpisy: &[Wpis], (kto, co): &(String, String), k: &Klucz, luzno: bool) -> Option<Vec<Linijka>> {
    let o_ile = |w: &Wpis| w.duration.map_or(f32::MAX, |d| (d - k.dlugosc).abs());
    let liczace = |mut w: BTreeSet<&'static str>| {
        w.retain(|x| !luzno || !TE_SAME_SLOWA.contains(x));
        w
    };
    let moja_wersja = liczace(&wersje(&k.tytul) - &wersje(kto));
    if luzno && !moja_wersja.is_empty() {
        return None;
    }
    let pasuje = |w: &Wpis| {
        let (Some(t), Some(a)) = (&w.track_name, &w.artist_name) else { return false };
        let c = czlony(t);
        let tytul = |x: &str| c.first().is_some_and(|p| ten_tytul(x, p)) || ten_tytul(x, &c.join(" "));
        // Bywa też odwrotnie: „Utwór - Zespół”.
        // Słowo z nazwy zespołu („Mix”, „Live”) nie mówi nic o wersji.
        o_ile(w) <= if luzno { ROZNICA_FILMU } else { ROZNICA } && liczace(wersje(t)) == moja_wersja && (ten_wykonawca(kto, a) && tytul(co) || ten_wykonawca(co, a) && tytul(kto))
    };
    let mut dobre: Vec<_> = wpisy.iter().filter(|w| pasuje(w)).collect();
    // „Kora” to najpierw Kora, a dopiero potem „Inni niż Kora”.
    let obcy = |w: &Wpis| !w.artist_name.as_ref().is_some_and(|a| proste(a).starts_with(&proste(kto)));
    dobre.sort_by(|a, b| obcy(a).cmp(&obcy(b)).then(o_ile(a).total_cmp(&o_ile(b))));
    // Słowa po końcu nagrania znaczą, że to jednak inne nagranie.
    let mut wersje: Vec<_> = dobre.into_iter().filter_map(|w| Some((w.duration? - k.dlugosc, linijki(w.synced_lyrics.as_deref()?)?))).filter(|w| w.1.iter().rfind(|x| !x.1.is_empty()).is_some_and(|x| x.0 < k.dlugosc + 1.0)).collect();
    // Czasy uzgadnia się tylko między nagraniami tej samej długości.
    if luzno && let Some(d) = wersje.first().map(|w| w.0) {
        wersje.retain(|w| (w.0 - d).abs() <= ROZNICA);
    }
    wersje.iter_mut().for_each(|w| w.0 = w.0.abs());
    // Prowadzi tekst, z którym zgadza się najwięcej innych: pojedyncze tłumaczenie przegrywa z oryginałem.
    let teksty: Vec<BTreeSet<String>> = wersje.iter().map(|w| w.1.iter().filter(|x| !x.1.is_empty()).map(|x| proste(&x.1)).collect()).collect();
    let zgodne = |i: usize| teksty.iter().filter(|t| t.intersection(&teksty[i]).count() * 2 >= teksty[i].len().max(t.len())).count();
    if let Some(i) = (0..wersje.len()).rev().max_by_key(|i| zgodne(*i)) {
        wersje[..=i].rotate_right(1);
    }
    uzgodnij(&wersje).map(|l| uloz(&l))
}
fn zakoduj(s: &str) -> String {
    s.chars().take(100).collect::<String>().bytes().map(|b| if b.is_ascii_alphanumeric() { (b as char).to_string() } else { format!("%{b:02X}") }).collect()
}
/// Pyta po kolei, aż trafi. `None` = w połowie zmieniła się piosenka albo ktoś wyłączył szukanie.
fn szukaj(k: &Klucz, pobierz: impl Fn(&str) -> Result<Vec<u8>, Blad>, aktualne: impl Fn() -> bool) -> Option<Result<Option<Vec<Linijka>>, Blad>> {
    let domysly = domysly(&k.tytul, &k.wykonawca, k.film);
    let mut pytania: Vec<_> = domysly.iter().map(|d| (d, format!("artist_name={}&track_name={}", zakoduj(&d.0), zakoduj(&d.1)))).collect();
    // Na koniec bez zgadywania, co jest tytułem.
    pytania.extend(domysly.first().map(|d| (d, format!("q={}", zakoduj(&format!("{} {}", d.0, d.1))))));
    let mut podobne = None;
    for (d, p) in pytania {
        if !aktualne() {
            return None;
        }
        match pobierz(&format!("https://lrclib.net/api/search?{p}")) {
            // Niezrozumiała odpowiedź to też brak słów.
            Ok(b) => {
                let wpisy: Vec<Wpis> = serde_json::from_slice(&b).unwrap_or_default();
                if let Some(l) = wybierz(&wpisy, d, k, false) {
                    return Some(Ok(Some(l)));
                }
                if k.film && podobne.is_none() && !media::o_piosence(&k.tytul) {
                    podobne = wybierz(&wpisy, d, k, true);
                }
            }
            Err(Blad::Kod(404)) => {}
            // Znalezione już słowa są lepsze niż czekanie, aż sieć wróci.
            Err(e) => return Some(if podobne.is_some() { Ok(podobne) } else { Err(e) }),
        }
    }
    Some(Ok(podobne))
}

// ---------- Kiedy pytać ----------
#[derive(Clone, Debug)]
struct Klucz {
    tytul: String,
    wykonawca: String,
    dlugosc: f32,
    /// Z YouTube: długość filmu to nie zawsze długość piosenki.
    film: bool,
}
impl Klucz {
    /// Przeglądarka poprawia długość o ułamki sekundy; to wciąż ta sama piosenka.
    fn ten(&self, k: &Klucz) -> bool {
        self.film == k.film && self.tytul == k.tytul && self.wykonawca == k.wykonawca && (self.dlugosc - k.dlugosc).abs() < 1.5
    }
}
/// Tyle musi grać, zanim o nią zapytamy: przeskakiwanie po liście niczego nie wysyła.
const GRA: Duration = Duration::from_secs(3);
/// Bez sieci albo na prośbę serwera tyle nie pytamy o nic.
const PRZERWA: Duration = Duration::from_secs(60);
const PAMIETA: usize = 20;
struct Stan {
    teraz: Option<(Klucz, Instant)>,
    /// Ostatnie odpowiedzi, także puste, żeby o nic nie pytać dwa razy.
    pamiec: VecDeque<(Klucz, Option<Slowa>)>,
    pyta: bool,
    nie_przed: Option<Instant>,
}
static STAN: Mutex<Stan> = Mutex::new(Stan::nowy());
impl Stan {
    const fn nowy() -> Self {
        Stan { teraz: None, pamiec: VecDeque::new(), pyta: false, nie_przed: None }
    }
    /// Słowa, jeśli już są, albo piosenka, o którą trzeba teraz zapytać.
    fn krok(&mut self, co: Option<(Klucz, bool)>, teraz: Instant) -> (Option<Slowa>, Option<Klucz>) {
        let Some((k, pytaj)) = co else {
            self.teraz = None;
            return (None, None);
        };
        let od = match &self.teraz {
            Some((t, od)) if t.ten(&k) => *od,
            _ => self.teraz.insert((k.clone(), teraz)).1,
        };
        // Karta wróciła z tła i dopiero teraz widać, że to YouTube: znalezione słowa zostają.
        let bez_filmu = Klucz { film: false, ..k.clone() };
        if let Some(p) = self.pamiec.iter().find(|p| p.0.ten(&k) || p.1.is_some() && p.0.ten(&bez_filmu)) {
            return (p.1.clone(), None);
        }
        if !pytaj || self.pyta || teraz.duration_since(od) < GRA || self.nie_przed.is_some_and(|t| teraz < t) {
            return (None, None);
        }
        self.pyta = true;
        (None, Some(k))
    }
    fn odpowiedz(&mut self, k: Klucz, wynik: Option<Result<Option<Vec<Linijka>>, Blad>>, teraz: Instant) {
        self.pyta = false;
        // Odmowa, która sama nie minie, znaczy tyle co brak słów.
        let wynik = wynik.map(|w| if matches!(w, Err(Blad::Kod(400..=428 | 430..=499))) { Ok(None) } else { w });
        match wynik {
            Some(Ok(l)) => {
                self.pamiec.push_back((k, l.map(Arc::new)));
                if self.pamiec.len() > PAMIETA {
                    self.pamiec.pop_front();
                }
            }
            Some(Err(_)) => self.nie_przed = Some(teraz + PRZERWA),
            None => {}
        }
    }
}

/// To samo, a gdy nic nie gra na pewno, pyta o `film`, który dopiero może być piosenką: jeśli baza zna jego słowa, to nią jest.
pub fn dla_filmu(co: Option<(&Gra, bool)>, film: Option<Gra>) -> (Option<Slowa>, Option<f32>) {
    let Some(g) = film.filter(|_| co.is_none()) else { return dla(co) };
    if dla(Some((&g, true))).0.is_some() {
        media::to_piosenka(&g);
    }
    (None, None)
}
/// Słowa tej piosenki i sekunda, w której teraz jest. `None` = niczego nie szukamy; `bool` = wolno już zapytać.
/// Wywoływane co klatkę; w sieci pyta osobny wątek, najwyżej raz na piosenkę.
pub fn dla(co: Option<(&Gra, bool)>) -> (Option<Slowa>, Option<f32>) {
    let zegar = media::zegar();
    // Reklama jest krótsza, a składanka i audycja dłuższa niż piosenka. Bez długości nie da się sprawdzić trafienia.
    let co = co.zip(zegar).filter(|(_, z)| (60.0..600.0).contains(&z.dlugosc));
    let co = co.map(|((g, pytaj), z)| (Klucz { tytul: g.tytul.clone(), wykonawca: g.wykonawca.clone(), dlugosc: z.dlugosc, film: media::z_youtube() }, pytaj));
    let Ok(mut s) = STAN.lock() else { return (None, None) };
    let (wynik, pytanie) = s.krok(co, Instant::now());
    drop(s);
    if let Some(k) = pytanie {
        let (dla_watku, do_oddania) = (k.clone(), k);
        let oddaj = |k, wynik| {
            if let Ok(mut s) = STAN.lock() {
                s.odpowiedz(k, wynik, Instant::now());
            }
        };
        let watek = std::thread::Builder::new().name("slowa".into()).spawn(move || {
            let k = dla_watku;
            let aktualne = || {
                // Baza prosi o odstęp między pytaniami. Sprawdza dopiero po nim, żeby wyłączenie działało od razu.
                std::thread::sleep(Duration::from_millis(300));
                STAN.lock().is_ok_and(|s| s.teraz.as_ref().is_some_and(|t| t.0.ten(&k)))
            };
            let wynik = szukaj(&k, z_bazy, aktualne);
            oddaj(k, wynik);
        });
        if watek.is_err() {
            oddaj(do_oddania, Some(Err(Blad::Siec)));
        }
    }
    (wynik, zegar.map(|z| z.teraz()))
}
/// Dwadzieścia wyników po kilkadziesiąt kilobajtów; więcej niż 4 MB to nie jest odpowiedź tej bazy.
fn z_bazy(adres: &str) -> Result<Vec<u8>, Blad> {
    pobierz(adres, 4 << 20, Duration::from_secs(10))
}

#[cfg(test)]
mod testy {
    use super::*;
    use std::cell::RefCell;

    fn l(lrc: &str) -> Vec<Linijka> {
        czytaj(lrc).unwrap()
    }
    fn blisko(a: f32, b: f32) -> bool {
        (a - b).abs() < 0.011
    }
    const ZMYSLONE: &str = "[ar: Ktoś]\n[ti: Coś]\n[00:10.00] Zielony kubek stoi na stole\n[00:14.00] a w kubku mieszka mały wiatr\n[00:18.50]\n[00:20.00] dmucha w firanki całą noc\n[00:23.00] i nuci, że już pora spać\n[01:10.00][00:40.00] la la, kubku mój\n[00:44.00]\n";

    #[test]
    fn czyta_lrc() {
        let l = l(ZMYSLONE);
        assert_eq!(l.len(), 6);
        assert!(l.windows(2).all(|w| w[0].od < w[1].od && w[0].koniec <= w[1].od + 0.001));
        // Ta sama linijka w dwóch miejscach.
        assert!(l[4].tekst == l[5].tekst && blisko(l[4].od, 40.0) && blisko(l[5].od, 70.0));
        // Krótka przerwa: linijka czeka w dymku na następną. Długa: dymek znika.
        assert!(blisko(l[1].koniec, 19.7) && l[3].koniec < 30.0);
        let c = |t| chwila(&l, t);
        assert_eq!((c(5.0), c(35.0), c(300.0)), (None, None, None));
        // Wchodzi chwilę przed śpiewem, jeszcze bez podświetlenia.
        assert_eq!((c(9.6), c(9.8), c(10.0), c(12.5), c(13.6)), (None, Some((0, 0, false)), Some((0, 1, true)), Some((0, 4, true)), Some((0, 5, false))));
        // Krótkie słowa mijają szybciej niż długie.
        assert!((c(14.1).unwrap().1, c(14.3).unwrap().1) == (1, 2) && l[1].spiew < 4.0);
        // Śpiew skończony, linijka jeszcze widoczna.
        assert_eq!(c(19.0), Some((1, 6, false)));
    }
    #[test]
    fn czyta_dziwne_lrc() {
        // Przesunięcie: dodatnie znaczy wcześniej.
        let p = l(&format!("[offset:+500]\n{ZMYSLONE}"));
        assert!(blisko(p[0].od, 9.5) && blisko(p[4].od, 39.5));
        assert!(blisko(l(&format!("[offset: -1000]\n{ZMYSLONE}"))[0].od, 11.0) && blisko(l(&format!("[offset:x9]\n{ZMYSLONE}"))[0].od, 10.0));
        // Zły czas, brak nawiasu, zwykły tekst i same nutki nie psują reszty.
        let s = l(&format!("[99999999:00.00] a\n[-1:00.0] b\n[00:61.00] c\n[00:nan] d\n[00:1e1] e\n[00:05.00\n]]]][[[\nbez czasu\n[] f\n[:] g\n[00:06.00] ♪ ♫\n{ZMYSLONE}"));
        assert_eq!(s.len(), 6);
        // Znaki sterujące, odwracanie kierunku, czasy słów i linijka bez końca.
        let s = l(&format!("[00:01.00] <00:01.00>raz\u{202e}\u{7} <00:01.50>dwa\t<b>trzy</b>\r\n[00:02.00] {}\n{ZMYSLONE}", "x".repeat(9000)));
        assert_eq!(s[0].tekst, "raz dwa trzy");
        assert_eq!(s[1].tekst.chars().count(), ZNAKOW);
        // Oryginał i tłumaczenie o tej samej porze.
        assert_eq!(l("[00:01.00] raz\n[00:01.00] one\n[00:02.00] dwa\n[00:03.00] trzy\n[00:04.00] cztery").len(), 4);
        // Pisma, którego nie ma w czcionce, nie pokazuje wcale; pustych i za dużych też.
        for zle in ["", "[00:01.00]", "\u{0}\u{1}", "sam tekst\nbez czasów", "[00:01.00] שלום\n[00:02.00] 안녕\n[00:03.00] こんにちは\n[00:04.00] مرحبا\n[00:05.00] raz\n[00:06.00] dwa\n[00:07.00] trzy\n[00:08.00] cztery", &"[00:01.00]a\n".repeat(5000), &"[00:01.00]".repeat(100_000)] {
            assert!(czytaj(zle).is_none());
        }
    }
    /// Losowe śmieci i poucinane kawałki nigdy nie wywracają programu.
    #[test]
    fn smieci_nie_wywracaja() {
        fastrand::seed(5);
        let z: Vec<char> = "[]:.<>0123456789 ąż\n\r\u{202e}♪offset-+(){}|–\"’漢".chars().collect();
        for _ in 0..20_000 {
            let t: String = (0..fastrand::usize(..60)).map(|_| fastrand::choice(&z).unwrap()).collect();
            if let Some(l) = czytaj(&t) {
                (0..200).for_each(|i| assert!(chwila(&l, i as f32).is_none_or(|c| c.0 < l.len())));
            }
            let d = domysly(&t, &t.chars().rev().collect::<String>(), t.len() % 2 == 0);
            assert!(d.len() <= 3);
            d.iter().for_each(|d| drop((zakoduj(&d.0), ten_tytul(&d.0, &d.1), ten_wykonawca(&d.0, &d.1))));
        }
    }

    #[test]
    fn czysci_tytuly() {
        for (tytul, kanal, kto, co) in [
            ("Utwór", "Zespół", "Zespół", "Utwór"),
            ("Zespół - Utwór (Official Video) [4K]", "Zespół", "Zespół", "Utwór"),
            ("Zespół – Utwór | Official Music Video", "Wytwórnia Płyt", "Zespół", "Utwór"),
            ("Zespół — Utwór Official Video HD", "ZespółVEVO", "Zespół", "Utwór"),
            ("Utwór", "Zespół - Topic", "Zespół", "Utwór"),
            ("Dwa Słowa - Utwór (Lyrics)", "DwaSłowaVEVO", "Dwa Słowa", "Utwór"),
            ("Zespół - Utwór feat. Gość", "Zespół", "Zespół", "Utwór"),
            ("Zespół ft. Gość - Utwór (prod. Ktoś)", "Wytwórnia", "Zespół", "Utwór"),
            ("Utwór (feat. Gość)", "Zespół", "Zespół", "Utwór"),
            // Odwrotna kolejność: zdradza ją nazwa kanału.
            ("Utwór - Zespół", "Zespół Official", "Zespół", "Utwór"),
            ("Utwór - Remastered 2011", "Zespół", "Zespół", "Utwór"),
            ("Utwór - 2011 Remaster", "Zespół", "Zespół", "Utwór"),
            ("Utwór - Live at Stodoła", "Zespół", "Zespół", "Utwór"),
            ("1979 - Remastered 2012", "Zespół", "Zespół", "1979"),
            ("Zespół - Utwór | Pop | Wytwórnia", "Wytwórnia", "Zespół", "Utwór"),
            ("Zespół - „Utwór” [Teledysk]", "Zespół", "Zespół", "Utwór"),
            ("Zespół - Radio", "Zespół", "Zespół", "Radio"),
            ("A-ha - Utwór", "a-ha", "A-ha", "Utwór"),
            ("(Intro)", "Zespół", "Zespół", "Intro"),
            ("ZESPÓŁ - UTWÓR - TELEDYSK", "x", "ZESPÓŁ", "UTWÓR"),
            ("The World We Live In", "Zespół", "Zespół", "The World We Live In"),
            ("Utwór (Cover Version)", "Zespół", "Zespół", "Utwór"),
        ] {
            assert_eq!(domysly(tytul, kanal, false).first(), Some(&(kto.to_string(), co.to_string())), "{tytul} / {kanal}");
        }
        for (tytul, kanal, kto, co) in [
            ("Zespół - Utwór in the Live Lounge", "RadioVEVO", "Zespół", "Utwór"),
            ("Zespół - Utwór live at Stodoła 2019", "Klub", "Zespół", "Utwór"),
            ("Zespół - Utwór | cover by Kasia", "Kasia", "Zespół", "Utwór"),
            ("Utwór (Zespół cover)", "Kasia", "Zespół", "Utwór"),
            ("Utwór [Cover Zespół]", "Kasia", "Zespół", "Utwór"),
            ("Utwór (acoustic cover)", "Kasia", "Kasia", "Utwór"),
            ("Live in Peace", "Zespół", "Zespół", "Live in Peace"),
            ("Zespół - Live in Peace", "Zespół", "Zespół", "Live in Peace"),
            ("Zespół - Long Live", "ZespółVEVO", "Zespół", "Long Live"),
            ("Zespół - Run for Cover", "Zespół", "Zespół", "Run for Cover"),
            ("Zespół - Run for Cover", "Wytwórnia", "Zespół", "Run for Cover"),
            ("Zespół - The World We Live In", "Wytwórnia", "Zespół", "The World We Live In"),
            ("Utwór (Violin Cover)", "Kasia", "Kasia", "Utwór"),
            ("Zespół - Utwór slowed + reverb", "ktoś", "Zespół", "Utwór"),
        ] {
            assert_eq!(domysly(tytul, kanal, true).first(), Some(&(kto.to_string(), co.to_string())), "{tytul} / {kanal}");
        }
        for (tytul, kanal) in [("Zespół - Utwór live", "Klub"), ("Zespół - Utwór live", "Zespół"), ("Utwór - Zespół cover", "Kasia"), ("Zespół - Utwór cover", "Kasia")] {
            let d = domysly(tytul, kanal, true);
            assert!(d.len() <= 3 && d.contains(&("Zespół".to_string(), "Utwór".to_string())), "{tytul}: {d:?}");
        }
        // Bez wykonawcy albo tytułu nie ma o co pytać.
        for (tytul, kanal) in [("Utwór", ""), ("", "Zespół"), ("[]", "()"), ("♪", "♪")] {
            assert!(domysly(tytul, kanal, false).is_empty(), "{tytul} / {kanal}");
        }
    }

    fn wpis(kto: &str, co: &str, dlugosc: f32, pierwsza: &str) -> serde_json::Value {
        serde_json::json!({ "id": 1, "trackName": co, "artistName": kto, "duration": dlugosc, "instrumental": false, "plainLyrics": null, "syncedLyrics": format!("[00:01.00] {pierwsza}\n{ZMYSLONE}") })
    }
    fn klucz(tytul: &str, wykonawca: &str, dlugosc: f32) -> Klucz {
        Klucz { tytul: tytul.into(), wykonawca: wykonawca.into(), dlugosc, film: false }
    }
    #[test]
    fn trudne_dopasowania() {
        // Zmyślone linijki z pustym znacznikiem na końcu albo z tłumaczeniem o tej samej porze.
        let lrc = |l: &[&str], koniec: f32| (0..8).flat_map(|i| l.iter().map(move |t| format!("[00:{:02}.00] {t} {i}\n", i * 5 + 3))).collect::<String>() + &format!("[00:{koniec:05.2}]\n");
        let w = |kto: &str, co: &str, d: f32, t: String| serde_json::json!({ "trackName": co, "artistName": kto, "duration": d, "syncedLyrics": t });
        let (a, b) = (lrc(&["kubek stoi"], 59.0), lrc(&["talerz lezy"], 41.0));
        for (tytul, kto, baza, ma_byc) in [
            ("Czajniki Mix - Kubek (Official Video)", "Czajniki Mix", vec![w("Czajniki Mix", "Kubek", 50.0, b.clone())], Some("talerz lezy 0")),
            ("Kubek", "Czajniki", vec![w("Czajniki", "Kubek", 50.0, a.clone())], Some("kubek stoi 0")),
            ("Kubek", "Czajniki", vec![w("Czajniki", "Kubek", 50.1, b.clone()), w("Czajniki", "Kubek", 50.4, a.clone()), w("Czajniki", "Kubek", 50.5, a.clone())], Some("kubek stoi 0")),
            ("Kubek", "Czajniki", vec![w("Inni niz Czajniki", "Kubek", 50.0, b.clone()), w("Czajniki", "Kubek", 50.4, a.clone())], Some("kubek stoi 0")),
            // Ucięty tekst nie wygrywa z pełnym.
            ("Kubek", "Czajniki", vec![w("Czajniki", "Kubek", 50.0, a.clone() + "[00:44.00] dzbanek\n[00:46.00] spodek\n"), w("Czajniki", "Kubek", 50.4, a.lines().skip(1).take(4).collect::<Vec<_>>().join("\n"))], Some("kubek stoi 0")),
            ("Ballada o wielkim kubku cz 1", "Czajniki", vec![w("Czajniki", "Ballada o wielkim kubku cz 2", 50.0, a.clone())], None),
        ] {
            let k = klucz(tytul, kto, 50.0);
            let l = domysly(tytul, kto, false).iter().find_map(|d| wybierz(&serde_json::from_value::<Vec<Wpis>>(serde_json::Value::Array(baza.clone())).unwrap(), d, &k, false));
            assert_eq!(l.as_ref().map(|l| l[0].tekst.as_str()), ma_byc, "{tytul}");
        }
        // Obcego pisma nie pokażemy, ale jego tłumaczenia tym bardziej.
        let l = linijki(&(lrc(&["кружка", "tlumaczenie"], 41.0) + "[00:43.00] la\n[00:44.00] la la\n"));
        assert!(l.is_none_or(|l| l.iter().all(|x| !x.1.contains("tlum"))));
    }
    /// Pyta udawaną bazę; zwraca pierwszą linijkę trafienia i zadane pytania.
    fn pytaj(k: &Klucz, baza: &serde_json::Value) -> (Option<String>, Vec<String>) {
        let pytania = RefCell::new(vec![]);
        let w = szukaj(k, |a| { pytania.borrow_mut().push(a.to_string()); Ok(baza.to_string().into_bytes()) }, || true);
        (w.unwrap().unwrap().map(|l| l[0].tekst.clone()), pytania.into_inner())
    }
    #[test]
    fn wybiera_po_dlugosci() {
        let baza = serde_json::json!([
            wpis("Zespół", "Utwór", 230.0, "za długie"),
            wpis("Zespół", "Utwór", 201.6, "dalsze"),
            wpis("Zespol, Gość", "UTWÓR (Remastered)", 200.4, "najbliższe"),
            wpis("Zespół", "Utwór (Live)", 200.0, "koncert"),
            wpis("Zespół", "Utwór o czymś innym", 200.0, "inny tytuł"),
            wpis("Ktoś inny", "Utwór", 200.0, "inny wykonawca"),
            { "trackName": "Utwór", "artistName": "Zespół", "duration": 200.0, "syncedLyrics": null },
            { "trackName": null, "artistName": null, "duration": null },
        ]);
        let pytaj = |t: &str, w: &str, d| pytaj(&klucz(t, w, d), &baza);
        assert_eq!(pytaj("Utwór", "Zespół", 200.2).0.as_deref(), Some("najbliższe"));
        assert_eq!(pytaj("Zespół - Utwór (Official Video)", "Wytwórnia", 202.5).0.as_deref(), Some("dalsze"));
        assert_eq!(pytaj("Utwór - Live at Stodoła", "Zespół", 200.0).0.as_deref(), Some("koncert"));
        assert_eq!(pytaj("Utwór - Zespół", "Składanki", 200.5).0.as_deref(), Some("najbliższe"));
        // Teledysk dłuższy o wstęp: lepiej nic niż słowa nie w porę.
        for d in [195.0, 206.0, 226.0] {
            let (w, pytania) = pytaj("Utwór", "Zespół", d);
            assert!(w.is_none() && pytania.len() == 2, "{d}: {pytania:?}");
        }
        // Najwyżej trzy pytania, a w nich tylko tytuł i wykonawca.
        let (_, p) = pytaj("Kapela & Spółka - Nieznane (Official Video)", "Kanał", 200.0);
        assert_eq!(p.len(), 3);
        assert_eq!(p[0], "https://lrclib.net/api/search?artist_name=Kapela%20%26%20Sp%C3%B3%C5%82ka&track_name=Nieznane");
    }
    #[test]
    fn film_moze_miec_inna_dlugosc() {
        let baza = serde_json::json!([
            wpis("Zespół", "Utwór", 200.0, "płyta"),
            wpis("Zespół", "Utwór", 226.0, "bliżej"),
            wpis("Zespół", "Utwór (Slowed)", 230.0, "zwolnione"),
            wpis("Ktoś inny", "Utwór", 230.0, "inny wykonawca"),
        ]);
        let pytaj = |t: &str, w: &str, dlugosc, film| pytaj(&Klucz { film, ..klucz(t, w, dlugosc) }, &baza).0;
        assert_eq!(pytaj("Zespół - Utwór (Official Video)", "Zespół", 230.0, true).as_deref(), Some("bliżej"));
        assert_eq!(pytaj("Zespół - Utwór (Official Video)", "Zespół", 230.0, false), None);
        assert_eq!(pytaj("Utwór (Zespół cover)", "Kasia", 190.0, true).as_deref(), Some("płyta"));
        assert_eq!(pytaj("Zespół - Utwór in the Live Lounge", "Radio", 210.0, true).as_deref(), Some("płyta"));
        // Zwolnione potrzebuje słów ze zwolnionego, a za krótkie nagranie to inna wersja.
        assert_eq!(pytaj("Zespół - Utwór slowed", "Ktoś", 215.0, true), None);
        assert_eq!(pytaj("Zespół - Utwór slowed", "Ktoś", 230.5, true).as_deref(), Some("zwolnione"));
        assert_eq!(pytaj("Zespół - Utwór", "Zespół", 150.0, true), None);
        assert_eq!(pytaj("Zespół - Utwór live", "Zespół", 215.0, true).as_deref(), Some("bliżej"));
        assert_eq!(pytaj("Zespół - Utwór (making of)", "Zespół", 215.0, true), None);
        assert_eq!(pytaj("Zespół - Zwiastun gry", "Gry", 200.0, true), None);
    }
    /// Pięć osób stukało z różnym refleksem, a jedna wersja jest z płyty, na której śpiew zaczyna się wcześniej.
    #[test]
    fn uzgadnia_wersje() {
        let slowa = ["raz", "dwa", "raz", "trzy", "cztery", "pięć"];
        let w = |dl: f32, od: f32, bledy: [f32; 6]| (dl, (0..6).map(|i| (10.0 + 4.0 * i as f32 + od + bledy[i], slowa[i].to_string())).collect::<Surowe>());
        let wersje = [
            w(0.1, 0.0, [0.6, 0.0, 0.1, -0.1, 0.0, 0.0]),
            w(0.4, 0.1, [0.0, 0.0, 0.0, 0.1, -0.6, 0.0]),
            w(0.4, 0.1, [0.0, 0.0, 0.0, 0.1, -0.6, 0.0]),
            w(0.9, -0.1, [0.0, 0.1, 0.0, 0.0, 0.0, 0.2]),
            w(1.8, -1.0, [0.0; 6]),
            (1.9, vec![(3.0, "coś innego".to_string()); 6]),
        ];
        let l = uzgodnij(&wersje).unwrap();
        assert!(l.iter().enumerate().all(|(i, x)| (x.0 - 10.0 - 4.0 * i as f32).abs() < 0.15 && x.1 == slowa[i]), "{l:?}");
        // Jedna wersja zostaje, jaka była; bez żadnej nie ma nic.
        assert!(uzgodnij(&wersje[..1]).unwrap() == wersje[0].1 && uzgodnij(&[]).is_none());
    }
    #[test]
    fn przerywa_i_znosi_bledy() {
        let k = klucz("Utwór", "Zespół", 200.0);
        let ile = RefCell::new(0);
        let licz = |w: Result<Vec<u8>, Blad>| { *ile.borrow_mut() += 1; w };
        // Wyłączone, zanim poszło pierwsze pytanie i po pierwszym.
        assert!(szukaj(&k, |_| licz(Ok(vec![])), || false).is_none() && *ile.borrow() == 0);
        assert!(szukaj(&k, |_| licz(Ok(vec![])), || *ile.borrow() == 0).is_none() && *ile.borrow() == 1);
        // Brak sieci i „za dużo pytań” kończą od razu, 404 i bzdury znaczą „nie ma”.
        for b in [Blad::Siec, Blad::Kod(429), Blad::Kod(503)] {
            *ile.borrow_mut() = 0;
            assert!(szukaj(&k, |_| licz(Err(b)), || true).unwrap().is_err() && *ile.borrow() == 1);
        }
        assert_eq!(szukaj(&k, |_| Err(Blad::Kod(404)), || true), Some(Ok(None)));
        for b in ["", "<html>", "{}", "[1]", "[{\"trackName\":7}]", "\u{0}"] {
            assert_eq!(szukaj(&k, |_| Ok(b.into()), || true), Some(Ok(None)), "{b}");
        }
    }

    #[test]
    fn stala_odmowa_to_brak_slow_a_chwilowa_przerwa() {
        for (kod, czeka) in [(400, false), (403, false), (429, true), (500, true)] {
            let mut s = Stan::nowy();
            s.odpowiedz(klucz("A", "Z", 200.0), Some(Err(Blad::Kod(kod))), Instant::now());
            assert_eq!((s.nie_przed.is_some(), s.pamiec.len()), (czeka, !czeka as usize), "{kod}");
        }
    }
    #[test]
    fn pyta_raz_i_dopiero_po_trzech_sekundach() {
        let (mut s, t0) = (Stan::nowy(), Instant::now());
        let t = |x: f32| t0 + Duration::from_secs_f32(x);
        let (a, b) = (klucz("A", "Z", 200.0), klucz("B", "Z", 200.0));
        let krok = |s: &mut Stan, k: &Klucz, x| s.krok(Some((k.clone(), true)), t(x)).1.is_some();
        assert!(!krok(&mut s, &a, 0.0) && !krok(&mut s, &a, 2.9));
        // Przeskoczenie na inną piosenkę liczy od nowa.
        assert!(!krok(&mut s, &b, 3.0) && !krok(&mut s, &b, 5.9) && krok(&mut s, &b, 6.1));
        // Drugie pytanie nie idzie, dopóki trwa pierwsze, ani po odpowiedzi „nie ma”.
        assert!(!krok(&mut s, &b, 7.0));
        s.odpowiedz(b.clone(), Some(Ok(None)), t(8.0));
        assert!(!krok(&mut s, &b, 60.0) && !krok(&mut s, &klucz("B", "Z", 200.4), 61.0));
        // Bez sieci: minuta przerwy, także dla innych piosenek.
        assert!(!krok(&mut s, &a, 70.0) && krok(&mut s, &a, 74.0));
        s.odpowiedz(a.clone(), Some(Err(Blad::Siec)), t(75.0));
        assert!(!krok(&mut s, &a, 130.0) && krok(&mut s, &a, 136.0));
        s.odpowiedz(a.clone(), Some(Ok(Some(l(ZMYSLONE)))), t(137.0));
        assert_eq!(s.krok(Some((a.clone(), true)), t(138.0)).0.unwrap().len(), 6);
        // Pamięta ostatnie dwadzieścia.
        for i in 0..PAMIETA {
            s.odpowiedz(klucz(&i.to_string(), "Z", 200.0), Some(Ok(None)), t(140.0));
        }
        assert!(s.pamiec.len() == PAMIETA && s.krok(Some((a, true)), t(141.0)).0.is_none());
    }
    /// Wyłączone, film albo jeszcze niepewna piosenka: czas mija, a pytania nie ma.
    #[test]
    fn wylaczone_nie_pyta() {
        let (mut s, t) = (Stan::nowy(), Instant::now());
        for i in 0..600 {
            assert!(s.krok(None, t + Duration::from_secs(i)).1.is_none());
            assert!(s.krok(Some((klucz("A", "Z", 200.0), false)), t + Duration::from_secs(i)).1.is_none());
        }
        assert!(!s.pyta && s.pamiec.is_empty());
    }

    /// Linijki krótkie i długie, także jedno słowo bez spacji, mają dymek tej samej szerokości.
    #[test]
    fn dymek_nie_szarpie() {
        for dpi in [1.0, 1.25, 1.5, 2.0] {
            let szer = |t: &str| dymek::rysuj_slowa(t, dpi, 0.5, Some(1)).width();
            for t in ["o", "dmucha w firanki całą noc i nuci, że już pora spać", &"x".repeat(ZNAKOW), &"W i ".repeat(30)] {
                assert_eq!(szer(t), szer("hej hej"), "{dpi} {t}");
            }
        }
    }
    /// Plik ustawień sprzed tej funkcji: słowa są włączone; wyłączone zostają wyłączone.
    #[test]
    fn starsze_ustawienia_maja_slowa() {
        let u = |j: &str| serde_json::from_str::<crate::ustawienia::Ustawienia>(j).unwrap();
        assert!(u(r#"{"gatunek":"kot","napisy":false}"#).slowa && !u(r#"{"slowa":false}"#).slowa);
    }

    /// Prawdziwa baza; ręcznie: `cargo test --lib -- --ignored prawdziwa_baza --nocapture`. Wypisuje tylko liczby.
    #[test]
    #[ignore]
    fn prawdziwa_baza() {
        for (tytul, kanal, dlugosc) in [
            ("Bohemian Rhapsody - Remastered 2011", "Queen", 354.3),
            ("ABBA - Dancing Queen (Official Music Video)", "AbbaVEVO", 231.0),
            ("a-ha - Take On Me (Official Video) [4K]", "a-ha", 225.5),
            ("Małomiasteczkowy", "Dawid Podsiadło", 203.6),
            ("Perfect - Autobiografia", "Polskie przeboje", 277.0),
            ("Rolling in the Deep", "Adele - Topic", 228.4),
            ("Smells Like Teen Spirit", "Nirvana", 301.9),
            ("The Weeknd - Blinding Lights (Official Audio)", "TheWeekndVEVO", 202.0),
            ("Jolka, Jolka pamiętasz - Budka Suflera", "Muzyka lat 80", 394.0),
            ("Never Gonna Give You Up", "Rick Astley", 213.6),
            ("Uptown Funk (feat. Bruno Mars)", "Mark Ronson", 269.7),
            ("sanah - Szampan", "sanah", 200.0),
            ("Olivia Dean - Love Me Not in the Live Lounge", "BBCRadio1VEVO", 197.8),
            ("Duvet - bôa (lyrics)", "cassie", 203.0),
            ("bôa - Duvet slowed + reverb", "ktoś", 240.0),
            ("Lana Del Rey - Brooklyn Baby (Official Audio)", "Lana Del Rey", 352.0),
            ("Zombie (The Cranberries cover)", "Kasia śpiewa", 300.0),
            ("Queen - Bohemian Rhapsody (Official Video Remastered)", "Queen Official", 360.0),
            // Te mają nie trafić: zła długość i coś, czego nie ma.
            ("Gothic Remake - Nowe wieści", "Gry", 200.0),
            ("Mecz Polska - Holandia, skrót", "Sport", 400.0),
            ("Bohemian Rhapsody", "Queen", 480.0),
            ("Qwxz Zmyślony Utwór Testowy", "Nieistniejący Zespół Qwxz", 200.0),
        ] {
            let ile = std::cell::Cell::new(0);
            let w = szukaj(&Klucz { film: tytul != "Bohemian Rhapsody", ..klucz(tytul, kanal, dlugosc) }, |a| { ile.set(ile.get() + 1); std::thread::sleep(Duration::from_millis(300)); z_bazy(a) }, || true).unwrap();
            let opis = match &w {
                Ok(Some(l)) => format!("trafiono, linijek {}, od {:.1} s do {:.1} s", l.len(), l[0].od, l[l.len() - 1].od),
                Ok(None) => "nie trafiono".into(),
                Err(e) => format!("błąd {e:?}"),
            };
            println!("{tytul} / {kanal}: {opis}, pytań {}", ile.get());
        }
    }
}

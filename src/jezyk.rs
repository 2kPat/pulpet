//! Język programu. Polski tekst jest zarazem kluczem, a angielski wchodzi w jego miejsce tuż przed pokazaniem.
use crate::{gatunki, teksty};
use std::{
    collections::HashMap,
    fmt::Display,
    sync::{
        LazyLock,
        atomic::{AtomicBool, Ordering::Relaxed},
    },
};

static EN: AtomicBool = AtomicBool::new(false);
/// Linie `polski<tab>angielski`: napisy okna, menu i nazwy.
static NAPISY: LazyLock<HashMap<&str, &str>> = LazyLock::new(|| include_str!("../dane/en/napisy.txt").lines().filter_map(|l| l.split_once('\t')).collect());
/// Całe pliki kwestii: adres polskiego i jego angielski odpowiednik.
static PLIKI: LazyLock<HashMap<usize, &'static str>> = LazyLock::new(|| {
    let wspolne = [
        (teksty::ZARTY, include_str!("../dane/en/zarty.txt")),
        (teksty::OGOLNE, include_str!("../dane/en/ogolne.txt")),
        (teksty::RASY, include_str!("../dane/en/rasy.txt")),
        (teksty::USPOSOBIENIA, include_str!("../dane/en/usposobienia.txt")),
    ];
    let gatunkow = gatunki::WSZYSTKIE.iter().zip(gatunki::PO_ANGIELSKU).flat_map(|(g, en)| [g.ciekawostki, g.kwestie, g.komentarze, g.rysunki, g.pary].into_iter().zip(*en));
    let pliki = wspolne.into_iter().chain(gatunkow);
    #[cfg(feature = "liga")]
    let pliki = pliki.chain(crate::liga::po_angielsku());
    pliki.map(|(pl, en)| (pl.as_ptr() as usize, en)).collect()
});

#[cfg(test)]
thread_local!(static W_TESCIE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) });

pub fn en() -> bool {
    // Testy biegną obok siebie, więc każdy ma swój język.
    #[cfg(test)]
    return W_TESCIE.get();
    #[cfg(not(test))]
    EN.load(Relaxed)
}
/// „pl”, „en” albo pusty: taki, jaki ma Windows.
pub fn ustaw(kod: &str) {
    let polski = || unsafe { windows::Win32::Globalization::GetUserDefaultUILanguage() } & 0x3ff == 0x15;
    let en = match kod { "pl" => false, "en" => true, _ => !polski() };
    EN.store(en, Relaxed);
    #[cfg(test)]
    W_TESCIE.set(en);
}
/// Napis w wybranym języku; bez tłumaczenia zostaje polski.
pub fn t(pl: &'static str) -> &'static str {
    if en() { NAPISY.get(pl).copied().unwrap_or(pl) } else { pl }
}
/// To samo z liczbami i nazwami w miejscu `{1}`, `{2}`…
pub fn tf(pl: &'static str, co: &[&dyn Display]) -> String {
    co.iter().enumerate().fold(t(pl).to_string(), |s, (i, x)| s.replace(&format!("{{{}}}", i + 1), &x.to_string()))
}
/// Nazwa w środku angielskiego zdania: „a house”, „an apple”, ale „ice cream” i „the sun”. Po polsku bez zmian.
pub fn z_przedimkiem(pl: &'static str) -> String {
    let s = t(pl);
    if !en() || s.starts_with("the ") || s == "ice cream" {
        s.into()
    } else {
        format!("{} {s}", if s.starts_with(['a', 'e', 'i', 'o', 'u']) { "an" } else { "a" })
    }
}
/// Jedno miejsce po przecinku, a po angielsku po kropce.
pub fn ulamek(x: f32) -> String {
    let s = format!("{x:.1}");
    if en() { s } else { s.replace('.', ",") }
}
/// Ten sam napis w obu językach, do rozpoznania go po zmianie w trakcie.
pub fn w_obu(pl: &'static str) -> [&'static str; 2] {
    [pl, NAPISY.get(pl).copied().unwrap_or(pl)]
}
/// Plik kwestii w wybranym języku.
pub fn plik(pl: &'static str) -> &'static str {
    if en() { PLIKI.get(&(pl.as_ptr() as usize)).copied().unwrap_or(pl) } else { pl }
}

#[cfg(test)]
mod testy {
    use super::*;
    #[test]
    fn angielskie_pliki_maja_te_same_sekcje() {
        let sekcje = |t: &'static str| {
            let mut v = vec![(String::new(), 0)];
            for l in t.lines().map(str::trim).filter(|l| !l.is_empty()) {
                match l.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
                    Some(s) => v.push((s.into(), 0)),
                    None => v.last_mut().unwrap().1 += 1,
                }
            }
            v
        };
        let mut pary = vec![(teksty::ZARTY, 1), (teksty::OGOLNE, 1), (teksty::RASY, 1), (teksty::USPOSOBIENIA, 1)];
        pary.extend(gatunki::WSZYSTKIE.iter().flat_map(|g| [g.ciekawostki, g.kwestie, g.komentarze, g.rysunki, g.pary].map(|t| (t, 1))));
        assert!(PLIKI.len() >= pary.len(), "{} {}", PLIKI.len(), pary.len());
        for (pl, _) in pary {
            ustaw("en");
            let en = plik(pl);
            assert!(en != pl && sekcje(en) == sekcje(pl), "{}", &pl[..60.min(pl.len())]);
            ustaw("pl");
            assert_eq!(plik(pl).as_ptr(), pl.as_ptr());
        }
    }
    #[test]
    fn slownik_jest_caly() {
        ustaw("en");
        let (mut klucze, mut brak) = (std::collections::HashSet::new(), vec![]);
        for l in include_str!("../dane/en/napisy.txt").lines() {
            let (pl, en) = l.split_once('\t').unwrap_or_else(|| panic!("bez tabulatora: {l}"));
            assert!(!pl.is_empty() && !en.trim().is_empty() && !en.contains(['\t', '„']) && klucze.insert(pl), "{l}");
            assert!((1..9).all(|i| { let w = format!("{{{i}}}"); pl.contains(&w) == en.contains(&w) }), "{l}");
        }
        brak.extend(crate::rzeczy::RZECZY.iter().map(|r| r.nazwa()).chain(crate::rysunek::RZECZY.iter().map(|r| r.1)).chain(crate::silnik::para::SCENY).filter(|n| !klucze.contains(n)));
        // Obok zwykłych rzeczy, jak śnieżka, której nie ma na liście.
        assert!(brak.is_empty() && klucze.contains(crate::rzeczy::Rzecz::Sniezka.nazwa()), "{brak:?}");
        assert_eq!(["jabłko", "domek", "lody", "słońce", "parasol"].map(z_przedimkiem), ["an apple", "a house", "ice cream", "the sun", "an umbrella"]);
        assert_eq!((ulamek(3.5), t("nie ma takiego")), ("3.5".into(), "nie ma takiego"));
        ustaw("pl");
        assert_eq!((ulamek(3.5), z_przedimkiem("jabłko")), ("3,5".into(), "jabłko".into()));
    }
    #[test]
    fn wstawia_po_numerach() {
        assert_eq!(tf("{2} z {1}", &[&10, &"trzy"]), "trzy z 10");
        // Rozpoznanie po końcówce w obu językach, gdy zmienił się w trakcie.
        assert!(w_obu("Piesek") == ["Piesek", "Puppy"] && w_obu("{1} inaczej").iter().all(|w| w.starts_with("{1}")));
    }
}

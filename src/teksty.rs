//! Losowanie tekstów bez powtórek: worek na każdą listę, pamiętany między uruchomieniami.
use std::collections::HashMap;

pub type Worki = HashMap<String, Vec<u16>>;

pub static ZARTY: &str = include_str!("../dane/zarty.txt");
pub static OGOLNE: &str = include_str!("../dane/ogolne.txt");
/// Kwestie jednej rasy, sekcje `[gatunek/Odmiana]`.
pub static RASY: &str = include_str!("../dane/rasy.txt");
pub static USPOSOBIENIA: &str = include_str!("../dane/usposobienia.txt");

/// Linie z sekcji `[nazwa]`; dla pustej nazwy wszystkie linie pliku.
pub fn sekcja(tekst: &'static str, nazwa: &str) -> Vec<&'static str> {
    let mut w_srodku = nazwa.is_empty();
    let mut wynik = vec![];
    for l in crate::jezyk::plik(tekst).lines().map(str::trim).filter(|l| !l.is_empty()) {
        if let Some(s) = l.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
            w_srodku = s == nazwa;
        } else if w_srodku {
            wynik.push(l);
        }
    }
    wynik
}

/// Każdy tekst z listy pada raz, zanim którykolwiek się powtórzy.
pub fn losuj(worki: &mut Worki, klucz: &str, lista: &[&'static str]) -> Option<&'static str> {
    if lista.is_empty() {
        return None;
    }
    let worek = worki.entry(klucz.to_string()).or_default();
    worek.retain(|&i| (i as usize) < lista.len());
    if worek.is_empty() {
        worek.extend(0..lista.len() as u16);
        fastrand::shuffle(worek);
    }
    worek.pop().map(|i| lista[i as usize])
}

#[cfg(test)]
mod testy {
    use super::*;
    #[test]
    fn nie_powtarza_przed_wyczerpaniem() {
        let lista = ["a", "b", "c", "d"];
        let mut w = Worki::new();
        for _ in 0..3 {
            let mut runda: Vec<_> = (0..4).map(|_| losuj(&mut w, "k", &lista).unwrap()).collect();
            runda.sort();
            assert_eq!(runda, lista);
        }
        // Skrócona lista po aktualizacji nie może wyjść poza zakres.
        losuj(&mut w, "k", &lista);
        assert!(losuj(&mut w, "k", &lista[..1]).is_some());
    }
    #[test]
    fn czyta_sekcje() {
        assert_eq!(sekcja("[a]\nx\n\n[b]\ny\nz", "b"), ["y", "z"]);
        assert_eq!(sekcja("x\ny", ""), ["x", "y"]);
    }
}

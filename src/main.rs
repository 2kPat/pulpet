#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
//! Bez argumentów: wypuszcza zwierzaka i otwiera jego okno.
//! `--zwierzak` tylko zwierzak, `--okno` tylko okno, `--przejmij` zastępuje działającą starszą wersję,
//! `--wersja` wypisuje numer (tak aktualizacja sprawdza, czy pobrany program działa).
use zwierzak::{aktualizacje, okna, panel};

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let jest = |s: &str| a.iter().any(|x| x == s);
    if jest("--wersja") {
        println!("{}", aktualizacje::WERSJA);
    } else if jest("--zwierzak") {
        if let Err(e) = okna::uruchom(jest("--przejmij")) {
            eprintln!("Zwierzak nie wystartował: {e}");
        }
    } else {
        if !jest("--okno") && !okna::dziala() {
            let _ = std::env::current_exe().and_then(|e| std::process::Command::new(e).arg("--zwierzak").spawn());
        }
        // Drugie okno nadpisywałoby ustawienia pierwszego; `--poz` ma tylko okno, które zastępuje samo siebie.
        if !jest("--poz") && panel::pokaz_otwarte() {
            return;
        }
        panel::uruchom();
    }
}

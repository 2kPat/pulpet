//! Ustawienia zapisywane przez okno i czytane przez zwierzaka. Pliki leżą obok programu, w `PulPet-dane`.
use crate::szkielet::Stroj;
use serde::{Deserialize, Serialize};
use std::{fs, path::PathBuf};

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Ustawienia {
    pub gatunek: String,
    /// Imię nadane przez właściciela; puste = nazwa gatunku.
    pub imie: String,
    /// Wybrana odmiana (rasa, kolor) dla każdego gatunku z osobna.
    pub odmiany: std::collections::BTreeMap<String, usize>,
    pub stroj: Stroj,
    /// Wysokość płótna na ekranie w punktach (przed skalowaniem Windows).
    pub rozmiar: u32,
    /// Co ile minut sam zagaduje; 0 = cisza.
    pub gadanie_min: u32,
    pub ciekawostki: bool,
    pub zarty: bool,
    pub lapie_kursor: bool,
    pub rusza_okna: bool,
    pub rusza_ikony: bool,
    /// false = trzyma się dolnej krawędzi ekranu.
    pub caly_ekran: bool,
    pub na_pelnym_ekranie: bool,
    pub domek: bool,
    /// Zimą: płatki na ekranie, bałwan przy domku i zabawy na śniegu.
    pub snieg: bool,
    /// Zwierzak wydaje dźwięki; głośność 0..100.
    pub dzwieki: bool,
    pub glosnosc: u32,
    /// Sam sprawdza i pobiera nowe wersje.
    pub aktualizacje: bool,
    /// Siedzi cicho i nie rozrabia.
    pub cisza: bool,
    /// Schowany sam zwierzak; domek zostaje.
    pub ukryty: bool,
    /// Śnieg zbiera się na dole ekranu i na oknach.
    pub zbiera_snieg: bool,
    /// Zaczepia, obraża się i smuci, gdy długo nikt się nim nie zajmuje.
    pub emocje: bool,
    /// Sam robi sztuczki.
    pub sztuczki: bool,
    /// Przypomnienia co tyle minut; 0 = wyłączone.
    pub woda_min: u32,
    pub oczy_min: u32,
    pub ruch_min: u32,
    /// Ostrzega o pełnym dysku, słabej baterii i zapchanej pamięci.
    pub czuwa: bool,
    /// Ogląda z nami filmy i słucha muzyki, gdy je wykryje.
    pub oglada: bool,
    pub slucha: bool,
    /// Przyśpiewki i tytuły piosenek w dymku.
    pub napisy: bool,
    pub przypomnienia: Vec<Przypomnienie>,
}

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct Przypomnienie {
    /// Sekundy od 1970 (UTC); służą też za identyfikator.
    pub kiedy: u64,
    pub tekst: String,
}

pub const ROZMIARY: [(&str, u32); 3] = [("Mały", 110), ("Średni", 150), ("Duży", 220)];

impl Default for Ustawienia {
    fn default() -> Self {
        Ustawienia {
            gatunek: "pies".into(),
            imie: String::new(),
            odmiany: Default::default(),
            stroj: Stroj::default(),
            rozmiar: 150,
            gadanie_min: 4,
            ciekawostki: true,
            zarty: true,
            lapie_kursor: true,
            rusza_okna: true,
            rusza_ikony: true,
            caly_ekran: true,
            na_pelnym_ekranie: false,
            domek: true,
            dzwieki: true,
            glosnosc: 40,
            aktualizacje: true,
            snieg: true,
            cisza: false,
            ukryty: false,
            zbiera_snieg: true,
            emocje: true,
            sztuczki: true,
            woda_min: 0,
            oczy_min: 0,
            ruch_min: 0,
            czuwa: true,
            oglada: true,
            slucha: true,
            napisy: true,
            przypomnienia: vec![],
        }
    }
}

pub fn folder() -> PathBuf {
    let exe = std::env::current_exe().unwrap_or_default();
    exe.parent().map(PathBuf::from).unwrap_or_default().join("PulPet-dane")
}
/// Czyta plik JSON z folderu danych; brak albo uszkodzony plik daje wartości domyślne.
pub fn wczytaj<T: Default + for<'a> Deserialize<'a>>(nazwa: &str) -> T {
    let plik = folder().join(nazwa);
    let Ok(b) = fs::read(&plik) else { return T::default() };
    serde_json::from_slice(&b).unwrap_or_else(|_| {
        // Zaraz zostanie nadpisany; kopia pozwala go odzyskać.
        let _ = fs::copy(&plik, plik.with_extension("uszkodzony"));
        T::default()
    })
}
/// Zapis przez plik tymczasowy, żeby druga strona nigdy nie zobaczyła połowy pliku.
pub fn zapisz<T: Serialize>(nazwa: &str, co: &T) -> std::io::Result<()> {
    fs::create_dir_all(folder())?;
    let tmp = folder().join(format!("{nazwa}.{}.tmp", std::process::id()));
    let mut f = fs::File::create(&tmp)?;
    std::io::Write::write_all(&mut f, &serde_json::to_vec_pretty(co)?)?;
    f.sync_all()?;
    drop(f);
    fs::rename(tmp, folder().join(nazwa))
}
pub const PLIK: &str = "ustawienia.json";
impl Ustawienia {
    /// Numer odmiany obecnego gatunku.
    pub fn odmiana(&self) -> usize {
        self.odmiany.get(&self.gatunek).copied().unwrap_or(0)
    }
    pub fn wczytaj() -> Self {
        let mut u: Self = wczytaj(PLIK);
        // Plik da się poprawić ręcznie, a rozmiar spoza zakresu wywracałby program.
        u.rozmiar = u.rozmiar.clamp(60, 400);
        u
    }
    pub fn zapisz(&self) -> std::io::Result<()> {
        zapisz(PLIK, self)
    }
}

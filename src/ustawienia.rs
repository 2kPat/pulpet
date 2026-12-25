//! Ustawienia zapisywane przez okno i czytane przez zwierzaka. Pliki leżą obok programu, w `PulPet-dane`.
use crate::szkielet::Stroj;
use serde::{Deserialize, Serialize};
use std::{fs, path::{Path, PathBuf}, sync::Mutex};

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Ustawienia {
    pub gatunek: String,
    /// Imię nadane przez właściciela; puste = nazwa gatunku.
    pub imie: String,
    /// „pl”, „en” albo pusty: taki jak w Windows.
    pub jezyk: String,
    /// Wybrana odmiana (rasa, kolor) dla każdego gatunku z osobna.
    pub odmiany: std::collections::BTreeMap<String, usize>,
    /// Strój zwierzaka, który jest teraz na ekranie.
    pub stroj: Stroj,
    /// Stroje pozostałych, każdy gatunek pamięta swój; zamienia je `wybierz`.
    pub stroje: std::collections::BTreeMap<String, Stroj>,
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
    /// Psoci też wtedy, gdy na ekranie jest gra albo film.
    pub psoci_w_grze: bool,
    /// Siada w rogu gry na cały ekran i ogląda. Włącza się dopiero, gdy ktoś się na to zgodzi.
    pub oglada_gry: bool,
    /// Ogląda mecz League of Legends z rogu ekranu i mówi, co sam by kupił i wybrał.
    #[cfg(feature = "liga")]
    pub liga_oglada: bool,
    #[cfg(feature = "liga")]
    pub liga_radzi: bool,
    /// Ocena S, A, B albo C narysowana na karcie.
    #[cfg(feature = "liga")]
    pub liga_litery: bool,
    /// Dopisuje zestawy do sklepu w grze.
    #[cfg(feature = "liga")]
    pub liga_sklep: bool,
    /// Pokazuje w meczu słowa piosenek.
    #[cfg(feature = "liga")]
    pub liga_spiewa: bool,
    pub domek: bool,
    /// Pudełko z ołówkiem, gumką i młotkiem na pulpicie.
    pub przybornik: bool,
    /// Zimą: płatki na ekranie, bałwan przy domku i zabawy na śniegu.
    pub snieg: bool,
    /// Sam bawi się na śniegu: lepi, toczy kule, rzuca, odśnieża. Śnieżka od właściciela działa zawsze.
    pub zabawy_na_sniegu: bool,
    /// Ile śniegu pada: numer z `OPADY`.
    pub opad: usize,
    /// Zwierzak wydaje dźwięki; głośność 0..100.
    pub dzwieki: bool,
    pub glosnosc: u32,
    /// Milknie, gdy inny program gra albo ktoś w nim mówi.
    pub ustepuje: bool,
    /// Sam sprawdza i pobiera nowe wersje.
    pub aktualizacje: bool,
    /// Psoci dwa razy częściej.
    pub rozrabia: bool,
    /// Siedzi cicho i nie rozrabia.
    pub cisza: bool,
    /// Schowany sam zwierzak; domek zostaje.
    pub ukryty: bool,
    /// Śnieg zbiera się na dole ekranu i na oknach.
    pub zbiera_snieg: bool,
    /// Zaczepia, obraża się i smuci, gdy długo nikt się nim nie zajmuje.
    pub emocje: bool,
    /// Pyta czasem o coś, na co odpowiada się „Tak” albo „Nie”.
    pub pytania: bool,
    /// Czasem pyta, co znaczy słowo z ekranu. Domyślnie wyłączone, bo zagląda w to, co ktoś ma na ekranie.
    pub czyta: bool,
    /// Sam robi sztuczki.
    pub sztuczki: bool,
    /// Wyciąga zza krawędzi ekranu śmieszne obrazki.
    pub obrazki: bool,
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
    /// Zamiast przyśpiewek prawdziwe słowa z bazy LRCLIB; wysyła do niej tytuł i wykonawcę.
    pub slowa: bool,
    /// O ile sekund wcześniej pokazywać słowa danej piosenki; klucz to `slowa::znak`, więc tytułów tu nie ma.
    pub poprawki_slow: std::collections::BTreeMap<u64, f32>,
    pub przypomnienia: Vec<Przypomnienie>,
    /// Drugi zwierzak na ekranie; `None` = jest jeden.
    pub drugi: Option<Drugi>,
}

/// Wygląd drugiego zwierzaka. Resztę ustawień dzieli z pierwszym.
#[derive(Clone, PartialEq, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Drugi {
    pub gatunek: String,
    pub imie: String,
    pub odmiany: std::collections::BTreeMap<String, usize>,
    pub stroj: Stroj,
    pub stroje: std::collections::BTreeMap<String, Stroj>,
}

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct Przypomnienie {
    /// Sekundy od 1970 (UTC); służą też za identyfikator.
    pub kiedy: u64,
    pub tekst: String,
}

/// Jednym kliknięciem ustawia wszystko, co decyduje, jak bardzo zwierzak przeszkadza. Dźwięki, śnieg i zgody zostają, jak były.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Tryb {
    Spokojny,
    Normalny,
    Rozrabiaka,
}
impl Tryb {
    pub const WSZYSTKIE: [Tryb; 3] = [Tryb::Spokojny, Tryb::Normalny, Tryb::Rozrabiaka];
    pub fn ustaw(self, u: &mut Ustawienia) {
        let psoci = self != Tryb::Spokojny;
        for p in [&mut u.lapie_kursor, &mut u.rusza_okna, &mut u.rusza_ikony, &mut u.sztuczki, &mut u.obrazki, &mut u.pytania] {
            *p = psoci;
        }
        u.gadanie_min = match self {
            Tryb::Spokojny => 30,
            Tryb::Normalny => 4,
            Tryb::Rozrabiaka => 2,
        };
        (u.rozrabia, u.cisza) = (self == Tryb::Rozrabiaka, false);
    }
}

/// Gęstość płatków i tempo, w jakim śnieg się zbiera.
pub const OPADY: [(&str, f32); 4] = [("Wcale", 0.0), ("Mało", 0.4), ("Średnio", 1.0), ("Dużo", 2.5)];
pub const ROZMIARY: [(&str, u32); 3] = [("Mały", 110), ("Średni", 150), ("Duży", 220)];

impl Ustawienia {
    pub fn gestosc_opadu(&self) -> f32 {
        OPADY.get(self.opad).map_or(1.0, |o| o.1)
    }
    /// `None` = ustawione po swojemu.
    pub fn tryb(&self) -> Option<Tryb> {
        Tryb::WSZYSTKIE.into_iter().find(|t| {
            let mut u = self.clone();
            t.ustaw(&mut u);
            // Chwilowa cisza nie zmienia trybu.
            u.cisza = self.cisza;
            u == *self
        })
    }
    /// „Wcale” wyłącza cały śnieg: także leżący, bałwana i śnieżki, nie tylko płatki.
    pub fn sniezy(&self) -> bool {
        self.snieg && self.gestosc_opadu() > 0.0
    }
}
impl Default for Ustawienia {
    fn default() -> Self {
        Ustawienia {
            gatunek: "pies".into(),
            imie: String::new(),
            jezyk: String::new(),
            odmiany: Default::default(),
            stroj: Stroj::default(),
            stroje: Default::default(),
            rozmiar: 150,
            gadanie_min: 4,
            ciekawostki: true,
            zarty: true,
            lapie_kursor: true,
            rusza_okna: true,
            rusza_ikony: true,
            caly_ekran: true,
            na_pelnym_ekranie: false,
            psoci_w_grze: false,
            oglada_gry: false,
            #[cfg(feature = "liga")]
            // Czyta obraz gry i dane konta z programu ligi, więc każdy włącza to sam.
            liga_oglada: false,
            #[cfg(feature = "liga")]
            liga_radzi: true,
            #[cfg(feature = "liga")]
            liga_litery: true,
            #[cfg(feature = "liga")]
            // Zapisuje coś na koncie gracza, więc bez pytania się nie włącza.
            liga_sklep: false,
            #[cfg(feature = "liga")]
            liga_spiewa: true,
            domek: true,
            przybornik: false,
            dzwieki: true,
            glosnosc: 40,
            ustepuje: true,
            aktualizacje: true,
            snieg: true,
            opad: 2,
            rozrabia: false,
            cisza: false,
            ukryty: false,
            zbiera_snieg: true,
            zabawy_na_sniegu: true,
            emocje: true,
            pytania: true,
            czyta: false,
            sztuczki: true,
            obrazki: true,
            woda_min: 0,
            oczy_min: 0,
            ruch_min: 0,
            czuwa: true,
            oglada: true,
            slucha: true,
            napisy: true,
            slowa: true,
            poprawki_slow: Default::default(),
            przypomnienia: vec![],
            drugi: None,
        }
    }
}

pub fn folder() -> PathBuf {
    let exe = std::env::current_exe().unwrap_or_default();
    exe.parent().map(PathBuf::from).unwrap_or_default().join("PulPet-dane")
}
/// Czyta plik JSON z folderu danych; brak albo uszkodzony plik daje wartości domyślne.
pub fn wczytaj<T: Default + for<'a> Deserialize<'a>>(nazwa: &str) -> T {
    sprobuj(&folder().join(nazwa)).unwrap_or_else(|| {
        niepewny(nazwa);
        T::default()
    })
}
/// Pliku nie dało się odczytać, choć jest; przed pierwszym zapisem trzeba zrobić kopię.
static NIEPEWNE: Mutex<Vec<String>> = Mutex::new(vec![]);
fn niepewny(nazwa: &str) {
    NIEPEWNE.lock().unwrap().push(nazwa.into());
}
/// None = plik jest, ale przez sekundę trzymał go inny program (antywirus, kopia zapasowa).
fn sprobuj<T: Default + for<'a> Deserialize<'a>>(plik: &Path) -> Option<T> {
    for _ in 0..20 {
        match fs::read(plik) {
            Ok(b) => {
                return Some(serde_json::from_slice(&b).unwrap_or_else(|_| {
                    // Zaraz zostanie nadpisany; kopia pozwala go odzyskać.
                    let _ = fs::copy(plik, plik.with_extension("uszkodzony"));
                    T::default()
                }));
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Some(T::default()),
            Err(_) => std::thread::sleep(std::time::Duration::from_millis(50)),
        }
    }
    None
}
/// Zapis przez plik tymczasowy, żeby druga strona nigdy nie zobaczyła połowy pliku.
pub fn zapisz<T: Serialize>(nazwa: &str, co: &T) -> std::io::Result<()> {
    fs::create_dir_all(folder())?;
    let tmp = folder().join(format!("{nazwa}.{}.tmp", std::process::id()));
    let mut f = fs::File::create(&tmp)?;
    std::io::Write::write_all(&mut f, &serde_json::to_vec_pretty(co)?)?;
    f.sync_all()?;
    drop(f);
    let plik = folder().join(nazwa);
    let mut niepewne = NIEPEWNE.lock().unwrap();
    if niepewne.iter().any(|n| n == nazwa) {
        if plik.exists() {
            fs::copy(&plik, plik.with_extension("uszkodzony"))?;
        }
        // Tylko raz: następny zapis nadpisałby dobrą kopię.
        niepewne.retain(|n| n != nazwa);
    }
    fs::rename(tmp, plik)
}
pub const PLIK: &str = "ustawienia.json";
impl Ustawienia {
    /// Numer odmiany obecnego gatunku.
    pub fn odmiana(&self) -> usize {
        self.odmiany.get(&self.gatunek).copied().unwrap_or(0)
    }
    /// Zmienia gatunek; stary odkłada swój strój, nowy zakłada ten, w którym był ostatnio.
    pub fn wybierz(&mut self, id: &str) {
        if self.gatunek == id {
            return;
        }
        let nowy = self.stroje.remove(id).unwrap_or_default();
        let stary = std::mem::replace(&mut self.gatunek, id.into());
        self.stroje.insert(stary, std::mem::replace(&mut self.stroj, nowy));
        self.imie.clear();
    }
    /// Ustawienia oczami drugiego zwierzaka: jego wygląd, a reszta wspólna.
    pub fn dla_drugiego(&self) -> Option<Self> {
        let d = self.drugi.clone()?;
        Some(Ustawienia { gatunek: d.gatunek, imie: d.imie, odmiany: d.odmiany, stroj: d.stroj, stroje: d.stroje, ..self.clone() })
    }
    /// Zmiana zrobiona pierwszemu albo drugiemu: wygląd zostaje przy nim, reszta dotyczy obu.
    pub fn zmien(&mut self, drugiemu: bool, f: impl FnOnce(&mut Self)) {
        let Some(mut u) = self.dla_drugiego().filter(|_| drugiemu) else {
            let byl = self.gatunek.clone();
            f(self);
            if self.gatunek != byl && let Some(d) = self.dla_drugiego() {
                self.inny_kolor_niz(&d);
            }
            return;
        };
        let byl = u.gatunek.clone();
        f(&mut u);
        if u.gatunek != byl {
            u.inny_kolor_niz(self);
        }
        let mam = std::mem::take(self);
        let d = Drugi { gatunek: u.gatunek, imie: u.imie, odmiany: u.odmiany, stroj: u.stroj, stroje: u.stroje };
        *self = Ustawienia { drugi: u.drugi.map(|_| d), gatunek: mam.gatunek, imie: mam.imie, odmiany: mam.odmiany, stroj: mam.stroj, stroje: mam.stroje, przypomnienia: u.przypomnienia, ..u };
    }
    /// Dwa takie same zwierzaki różnią się chociaż kolorem.
    fn inny_kolor_niz(&mut self, o: &Self) {
        if self.gatunek == o.gatunek && self.odmiana() == o.odmiana() {
            let ile = crate::gatunki::znajdz(&self.gatunek).map_or(1, |g| g.odmiany.len());
            self.odmiany.insert(self.gatunek.clone(), (o.odmiana() + 1) % ile);
        }
    }
    /// Zaprasza drugiego zwierzaka albo zmienia go na innego.
    pub fn zapros(&mut self, id: &str) {
        if self.drugi.is_some() {
            return self.zmien(true, |u| u.wybierz(id));
        }
        let mut odmiany = self.odmiany.clone();
        if id == self.gatunek {
            // Dwa takie same zwierzaki różnią się chociaż kolorem.
            let ile = crate::gatunki::znajdz(id).map_or(1, |g| g.odmiany.len());
            odmiany.insert(id.into(), (self.odmiana() + 1) % ile);
        }
        self.drugi = Some(Drugi { gatunek: id.into(), odmiany, stroj: if id == self.gatunek { Stroj::default() } else { self.stroj(id) }, stroje: self.stroje.clone(), ..Default::default() });
    }
    pub fn stroj(&self, id: &str) -> Stroj {
        if id == self.gatunek { self.stroj } else { self.stroje.get(id).copied().unwrap_or_default() }
    }
    pub fn wczytaj() -> Self {
        Self::sprobuj().unwrap_or_else(|| {
            niepewny(PLIK);
            Self::default()
        })
    }
    pub fn sprobuj() -> Option<Self> {
        let mut u: Self = sprobuj(&folder().join(PLIK))?;
        // Plik da się poprawić ręcznie, a rozmiar spoza zakresu wywracałby program.
        u.rozmiar = u.rozmiar.clamp(60, 400);
        Some(u)
    }
    pub fn zapisz(&self) -> std::io::Result<()> {
        zapisz(PLIK, self)
    }
}

#[cfg(test)]
mod testy {
    use super::*;

    #[test]
    fn tryby_ustawiaja_i_rozpoznaja_sie() {
        let mut u = Ustawienia { glosnosc: 15, czyta: true, snieg: false, ..Default::default() };
        assert_eq!(u.tryb(), Some(Tryb::Normalny), "tak jest po zainstalowaniu");
        for t in Tryb::WSZYSTKIE {
            (u.cisza, u.gadanie_min) = (true, 7);
            assert_eq!(u.tryb(), None);
            t.ustaw(&mut u);
            assert!(!u.cisza);
            u.cisza = true;
            assert_eq!((u.tryb(), u.glosnosc, u.czyta, u.snieg), (Some(t), 15, true, false));
            assert_eq!(u.lapie_kursor || u.rusza_okna || u.rusza_ikony, t != Tryb::Spokojny);
        }
        u.rusza_ikony = false;
        assert_eq!(u.tryb(), None);
    }
    #[test]
    fn wcale_wylacza_caly_snieg() {
        let mut u = Ustawienia::default();
        assert!(u.sniezy());
        u.opad = 0;
        assert!(!u.sniezy());
        (u.opad, u.snieg) = (2, false);
        assert!(!u.sniezy());
    }
    #[test]
    fn kopia_nieprzeczytanego_pliku_zostaje() {
        let nazwa = "proba-kopii.json";
        zapisz(nazwa, &"dobre").unwrap();
        niepewny(nazwa);
        zapisz(nazwa, &"domyślne").unwrap();
        zapisz(nazwa, &"domyślne 2").unwrap();
        assert_eq!(fs::read_to_string(folder().join("proba-kopii.uszkodzony")).unwrap(), "\"dobre\"");
    }
    #[test]
    fn drugi_ma_swoj_wyglad_a_reszta_jest_wspolna() {
        let mut u = Ustawienia { imie: "Reks".into(), ..Default::default() };
        u.zapros("kot");
        u.zmien(true, |u| {
            (u.imie, u.stroj.czapka, u.snieg) = ("Mruczek".into(), true, false);
            u.odmiany.insert("kot".into(), 2);
        });
        let d = u.dla_drugiego().unwrap();
        assert_eq!((u.gatunek.as_str(), u.imie.as_str(), u.stroj.czapka, u.snieg), ("pies", "Reks", false, false));
        assert_eq!((d.gatunek.as_str(), d.imie.as_str(), d.stroj.czapka, d.snieg, d.odmiana()), ("kot", "Mruczek", true, false, 2));
        u.zapros("lis");
        u.zapros("kot");
        assert!(u.dla_drugiego().unwrap().stroj.czapka, "pamięta strój po zmianie gatunku");
        u.zmien(true, |u| u.drugi = None);
        assert!(u.drugi.is_none() && u.gatunek == "pies" && u.imie == "Reks");
        // Dwa takie same mają różne kolory: przy zaproszeniu i przy zmianie gatunku któregokolwiek.
        let rozne = |u: &Ustawienia| assert_ne!((&u.gatunek, u.odmiana()), (&u.dla_drugiego().unwrap().gatunek, u.dla_drugiego().unwrap().odmiana()));
        u.zapros("pies");
        rozne(&u);
        let mut u = Ustawienia::default();
        u.zapros("kot");
        u.zapros("pies");
        rozne(&u);
        u.zapros("kot");
        u.zmien(false, |u| u.wybierz("kot"));
        rozne(&u);
    }
    #[test]
    fn kazdy_gatunek_pamieta_swoj_stroj() {
        let mut u = Ustawienia { stroj: Stroj { czapka: true, ..Default::default() }, ..Default::default() };
        let psa = u.stroj;
        u.wybierz("kot");
        assert!(u.stroj == Stroj::default() && u.stroj("pies") == psa);
        u.stroj = Stroj { okulary: true, ..Default::default() };
        u.wybierz("kot");
        assert!(u.stroj.okulary, "ponowny wybór tego samego nie rozbiera");
        u.wybierz("pies");
        assert!(u.stroj == psa && u.stroj("kot").okulary);
    }
}

//! Ustawienia zapisywane przez okno i czytane przez zwierzaka. Pliki leżą w `%LOCALAPPDATA%\PulPet`, a w wersji przenośnej obok programu, w `PulPet-dane`.
use crate::szkielet::Stroj;
use serde::{Deserialize, Serialize};
use std::{fs, io, path::{Path, PathBuf}, sync::{Mutex, OnceLock, atomic::{AtomicBool, Ordering::Relaxed}}, time::{Duration, SystemTime}};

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
    /// Chodzi po oknach i pasku zadań, a bez podłogi spada.
    pub grawitacja: bool,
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
            grawitacja: false,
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

/// Folder w AppData; ustawia go tylko sam program, więc testy i podglądy nie ruszą prawdziwych danych.
static W_APPDATA: OnceLock<PathBuf> = OnceLock::new();
/// AppData to tylko prywatna kopia innej aplikacji: niczego tam nie przenosi, bo poza nią nikt by tego nie zobaczył.
static PRYWATNE: AtomicBool = AtomicBool::new(false);
pub const STAN: &str = "stan.json";
/// Taki plik w `PulPet-dane` zostawia dane obok programu, na przykład na pendrivie.
const PRZENOSNY: &str = "przenosny.txt";
/// Znak w starym folderze: wszystko z niego jest już w AppData i można go usunąć.
const PRZENIESIONE: &str = "przeniesione.txt";
/// Dane innej kopii programu, odłożone przed nadpisaniem.
const ODLOZONE: &str = "poprzednie-";

/// Program z pendrive'a: dane trzyma obok siebie i niczego nie dopisuje do Windows.
pub fn przenosny() -> bool {
    obok().join(PRZENOSNY).exists()
}
/// Od teraz dane są w AppData. Gdy nie da się tam pisać, zostają obok programu.
pub fn uzyj_appdata() {
    // Próbna kopia dostaje własne miejsce.
    let zmienna = if std::env::var_os("ZWIERZAK_PROBA").is_some() { "ZWIERZAK_DANE" } else { "LOCALAPPDATA" };
    let Some(appdata) = std::env::var_os(zmienna).map(PathBuf::from).filter(|f| f.is_absolute()) else { return };
    let f = appdata.join("PulPet");
    if przenosny() {
        return;
    }
    let znak = f.join(format!("miejsce-{}.tmp", std::process::id()));
    if fs::create_dir_all(&f).and_then(|_| fs::write(&znak, "")).is_err() {
        return;
    }
    // Program ze Sklepu i wszystko, co uruchomi, pisze naprawdę w `Packages`, choć widzi zwykłą ścieżkę.
    let paczki = fs::read_dir(appdata.join("Packages")).into_iter().flatten().flatten();
    let prywatne = !crate::autostart::mozliwy() || paczki.into_iter().any(|p| p.path().join(r"LocalCache\Local\PulPet").join(znak.file_name().unwrap()).exists());
    let _ = fs::remove_file(znak);
    PRYWATNE.store(prywatne, Relaxed);
    let _ = W_APPDATA.set(f);
}
fn obok() -> PathBuf {
    let exe = std::env::current_exe().unwrap_or_default();
    exe.parent().map(PathBuf::from).unwrap_or_default().join("PulPet-dane")
}
pub fn folder() -> PathBuf {
    miejsce(obok(), W_APPDATA.get())
}
/// Czy dane leżą w folderze obok programu, a nie w AppData.
pub fn obok_programu() -> bool {
    folder() == obok()
}
fn ma_dane(f: &Path) -> bool {
    [PLIK, STAN].iter().any(|n| f.join(n).exists())
}
/// Dopóki działa jeszcze poprzednia wersja, dane są obok programu; po przeprowadzce okno samo zagląda już do AppData.
fn miejsce(obok: PathBuf, nowe: Option<&PathBuf>) -> PathBuf {
    match nowe {
        Some(n) if !obok.join(PRZENOSNY).exists() && (n.join(STAN).exists() || obok.join(PRZENIESIONE).exists() || !ma_dane(&obok)) => n.clone(),
        _ => obok,
    }
}
/// Gdzie czekają na siebie dwa starty naraz: tam, gdzie dane będą, a nie tam, gdzie jeszcze są.
pub fn folder_startu() -> PathBuf {
    W_APPDATA.get().cloned().unwrap_or_else(obok)
}
/// Przeprowadzka z `PulPet-dane` do AppData.
pub fn przenies() {
    let Some(nowe) = W_APPDATA.get().filter(|_| !PRYWATNE.load(Relaxed)) else { return };
    // Program pobrany na nowo gdzie indziej bierze dane tego, który startuje z Windowsem, i niczego mu nie zabiera.
    // Próbna kopia nie sięga do prawdziwego autostartu.
    let inny = || crate::autostart::program().filter(|_| std::env::var_os("ZWIERZAK_PROBA").is_none()).and_then(|p| Some(p.parent()?.join("PulPet-dane"))).filter(|f| ma_dane(f) && !f.join(PRZENOSNY).exists() && !nowe.join(STAN).exists());
    let wynik = if ma_dane(&obok()) { przenies_dane(&obok(), nowe, true) } else { inny().map_or(Ok(()), |f| {
        przenies_dane(&f, nowe, false)?;
        // Od teraz z Windowsem startuje ten program, inaczej jutro wróciłby zwierzak ze starego folderu.
        crate::autostart::ustaw(true).map_err(io::Error::other)
    }) };
    if let Err(e) = wynik {
        eprintln!("Dane zostają obok programu: {e}");
    }
}
fn zmieniony(f: &Path) -> Option<SystemTime> {
    fs::metadata(f).ok()?.modified().ok()
}
fn czytelny(f: &Path) -> bool {
    fs::read(f).is_ok_and(|b| serde_json::from_slice::<serde_json::Value>(&b).is_ok())
}
fn przenies_dane(stare: &Path, nowe: &Path, zabierz: bool) -> io::Result<()> {
    let znak = stare.join(PRZENIESIONE);
    // Plik zajęty przez chwilę, na przykład przez antywirusa, to nie to samo co uszkodzony.
    if nowe.join(STAN).exists() {
        crate::aktualizacje::uparcie(|| fs::read(nowe.join(STAN)).map(|_| ()))?;
    }
    let (stary, nowy) = (zmieniony(&stare.join(STAN)), zmieniony(&nowe.join(STAN)).filter(|_| czytelny(&nowe.join(STAN))));
    // Obie kopie mają dane: wygrywa zwierzak, który ostatnio był na ekranie. Zegary plików bywają niedokładne o dwie sekundy.
    let po_co = match (stary, nowy) {
        // Brak albo uszkodzony stan: oryginał, jeśli jeszcze jest, przenosi się od nowa, choćby miał już znak.
        (_, None) => true,
        (None, Some(_)) => false,
        (Some(s), Some(n)) => s > n + Duration::from_secs(2),
    };
    if !po_co || stare.join(PRZENOSNY).exists() {
        return Ok(());
    }
    fs::create_dir_all(nowe)?;
    if nowe.join(STAN).exists() {
        let sekunda = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).map_or(0, |d| d.as_secs());
        kopiuj(nowe, &nowe.join(format!("{ODLOZONE}{sekunda}")), |n| n != "liga")?;
    }
    kopiuj(stare, nowe, |n| n != PLIK && n != STAN)?;
    // Stan na samym końcu: dopiero on mówi, że przeprowadzka się udała, a przerwana zacznie się od nowa.
    let ostatnie = [PLIK, STAN].into_iter().filter(|n| stare.join(n).exists());
    let tmp = |n: &str| nowe.join(format!("{n}.przenoszony.tmp"));
    ostatnie.clone().try_for_each(|n| skopiuj(&stare.join(n), &tmp(n)))?;
    ostatnie.clone().try_for_each(|n| fs::rename(tmp(n), nowe.join(n)))?;
    if zabierz { fs::write(znak, format!("PulPet: {}\r\n", nowe.display())) } else { Ok(()) }
}
/// Kopia trafia na dysk od razu, żeby nagły brak prądu nie zostawił pustych plików. Data zostaje taka jak w oryginale.
fn skopiuj(z: &Path, na: &Path) -> io::Result<()> {
    // Kopia pliku „tylko do odczytu” też byłaby tylko do odczytu.
    let odblokuj = || {
        if let Ok(mut p) = fs::metadata(na).map(|m| m.permissions()) && p.readonly() {
            #[allow(clippy::permissions_set_readonly_false)]
            p.set_readonly(false);
            let _ = fs::set_permissions(na, p);
        }
    };
    odblokuj();
    fs::copy(z, na)?;
    odblokuj();
    fs::File::options().write(true).open(na)?.sync_all()
}
/// Pliki i foldery, które robi PulPet; w jego folderze może też leżeć coś cudzego.
fn nasze(nazwa: &str) -> bool {
    ["ustawienia.", "stan.", "rysunki.", "miejsce-", ODLOZONE].iter().any(|p| nazwa.starts_with(p)) || ["naklejki", "liga"].contains(&nazwa) || na_miejscu(nazwa)
}
/// Blokady i program przed podmianą należą do miejsca, w którym leżą.
fn na_miejscu(nazwa: &str) -> bool {
    nazwa.ends_with(".blokada") || nazwa.ends_with("PulPet-stary.exe") || nazwa == "PulPet-nowy.exe"
}
fn kopiuj(z: &Path, na: &Path, ktore: impl Fn(&str) -> bool) -> io::Result<()> {
    for p in fs::read_dir(z)? {
        let p = p?;
        let nazwa = p.file_name().to_string_lossy().into_owned();
        if nasze(&nazwa) && !na_miejscu(&nazwa) && !nazwa.starts_with(ODLOZONE) && !nazwa.ends_with(".tmp") && ktore(&nazwa) {
            fs::create_dir_all(na)?;
            kopiuj_calosc(&p.path(), &na.join(nazwa))?;
        }
    }
    Ok(())
}
fn kopiuj_calosc(z: &Path, na: &Path) -> io::Result<()> {
    if !z.is_dir() {
        return skopiuj(z, na);
    }
    fs::create_dir_all(na)?;
    fs::read_dir(z)?.try_for_each(|p| {
        let p = p?;
        kopiuj_calosc(&p.path(), &na.join(p.file_name()))
    })
}
/// Usuwa z folderu to, co należy do PulPeta, i zwraca pierwszy błąd. Zaczyna od programów: tego z otwartego okna
/// nie da się usunąć i bez `mimo_bledow` reszta wtedy zostaje.
fn oproznij(f: &Path, mimo_bledow: bool) -> io::Result<()> {
    let mut lista: Vec<_> = fs::read_dir(f)?.flatten().filter(|p| nasze(&p.file_name().to_string_lossy())).map(|p| p.path()).collect();
    lista.sort_by_key(|p| p.extension().is_none_or(|e| e != "exe"));
    let mut wynik = Ok(());
    for p in lista {
        let w = crate::aktualizacje::uparcie(|| if p.is_dir() { fs::remove_dir_all(&p) } else { fs::remove_file(&p) });
        if w.is_err() && !mimo_bledow {
            return w;
        }
        wynik = wynik.and(w);
    }
    wynik
}
/// Minutę po starcie starej wersji już nie ma, więc przeniesiony folder obok programu może zniknąć.
/// Zwraca, czy przy okazji zmieniły się ustawienia.
pub fn posprzataj() -> bool {
    W_APPDATA.get().filter(|_| !PRYWATNE.load(Relaxed)).is_some_and(|nowe| posprzataj_folder(&obok(), nowe))
}
fn posprzataj_folder(stare: &Path, nowe: &Path) -> bool {
    let znak = stare.join(PRZENIESIONE);
    // Oryginał znika dopiero wtedy, gdy kopia na pewno da się odczytać i jest co najmniej tak samo świeża.
    let cala = czytelny(&nowe.join(STAN)) && zmieniony(&stare.join(STAN)) <= zmieniony(&nowe.join(STAN));
    if !znak.exists() || !cala || stare.join(PRZENOSNY).exists() {
        return false;
    }
    // Otwarte okno starej wersji mogło jeszcze przed chwilą zapisać ustawienia albo naklejkę.
    let (plik, tmp) = (stare.join(PLIK), nowe.join(format!("{PLIK}.przenoszony.tmp")));
    let zmienione = czytelny(&plik) && zmieniony(&plik) > zmieniony(&nowe.join(PLIK));
    if zmienione && skopiuj(&plik, &tmp).and_then(|_| fs::rename(&tmp, nowe.join(PLIK))).is_err() {
        return false;
    }
    for p in fs::read_dir(stare.join("naklejki")).into_iter().flatten().flatten() {
        let cel = nowe.join("naklejki").join(p.file_name());
        if !cel.exists() && kopiuj_calosc(&p.path(), &cel).is_err() {
            return zmienione;
        }
    }
    // Znak znika ostatni, żeby przerwane sprzątanie dokończył następny start.
    if oproznij(stare, false).is_ok() && fs::remove_file(znak).is_ok() {
        let _ = fs::remove_dir(stare);
    }
    zmienione
}
/// Usuwa wszystko, co PulPet o kimś pamięta. Zwierzak musi być już wyłączony, bo inaczej zapisałby się od nowa.
pub fn usun_wszystko() -> io::Result<()> {
    let foldery = W_APPDATA.get().cloned().into_iter().chain([obok()]).filter(|f| f.is_dir());
    foldery.fold(Ok(()), |w, f| w.and(usun_z(&f)))
}
fn usun_z(f: &Path) -> io::Result<()> {
    let wynik = oproznij(f, true);
    let _ = fs::remove_file(f.join(PRZENIESIONE));
    // Cudze pliki i `przenosny.txt` zostają, a wtedy zostaje też folder.
    let _ = fs::remove_dir(f);
    wynik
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

    /// Stary folder z danymi i puste miejsce w AppData.
    fn przeprowadzka(nazwa: &str) -> (PathBuf, PathBuf, PathBuf) {
        let f = std::env::temp_dir().join(format!("zwierzak-test-{}-{nazwa}", std::process::id()));
        let (stare, nowe) = (f.join("PulPet-dane"), f.join("AppData"));
        fs::create_dir_all(stare.join("naklejki")).unwrap();
        let tylko_odczyt = stare.join("naklejki/kot-1.png");
        fs::write(&tylko_odczyt, "png").unwrap();
        let mut p = fs::metadata(&tylko_odczyt).unwrap().permissions();
        p.set_readonly(true);
        fs::set_permissions(tylko_odczyt, p).unwrap();
        for (n, co) in [(PLIK, "\"u1\""), (STAN, "\"s1\""), ("naklejki/pies-1.png", "png"), ("start.blokada", ""), ("PulPet-stary.exe", "exe")] {
            fs::write(stare.join(n), co).unwrap();
        }
        (f, stare, nowe)
    }
    fn tresc(f: &Path, n: &str) -> String {
        fs::read_to_string(f.join(n)).unwrap_or_default().replace('"', "")
    }
    fn postarz(f: &Path, sekundy: u64) {
        fs::File::options().write(true).open(f).unwrap().set_modified(SystemTime::now() - Duration::from_secs(sekundy)).unwrap();
    }
    #[test]
    fn dane_przenosza_sie_raz_i_w_calosci() {
        let (f, stare, nowe) = przeprowadzka("raz");
        assert_eq!(miejsce(stare.clone(), None), stare, "testy i podglądy nie ruszają AppData");
        // Przed przeprowadzką, choć okno zdążyło już założyć folder w AppData, liczą się stare dane.
        fs::create_dir_all(&nowe).unwrap();
        fs::write(nowe.join(PLIK), "domyślne").unwrap();
        assert_eq!(miejsce(stare.clone(), Some(&nowe)), stare);
        przenies_dane(&stare, &nowe, true).unwrap();
        assert_eq!(miejsce(stare.clone(), Some(&nowe)), nowe);
        assert_eq!([PLIK, STAN, "naklejki/pies-1.png"].map(|n| tresc(&nowe, n)), ["u1", "s1", "png"]);
        assert!(!nowe.join("PulPet-stary.exe").exists() && !nowe.join("start.blokada").exists());
        // Następny start niczego już nie cofa.
        fs::write(nowe.join(STAN), "\"s2\"").unwrap();
        postarz(&stare.join(STAN), 60);
        przenies_dane(&stare, &nowe, true).unwrap();
        assert_eq!(tresc(&nowe, STAN), "s2");
        // Naklejka i ustawienia zapisane w ostatniej chwili przez stare okno nie giną, a cudzy plik zostaje, gdzie był.
        fs::write(stare.join("naklejki/lis-1.png"), "png2").unwrap();
        fs::write(stare.join("notatki.txt"), "moje").unwrap();
        fs::write(stare.join(PLIK), "\"u2\"").unwrap();
        postarz(&nowe.join(PLIK), 30);
        assert!(posprzataj_folder(&stare, &nowe) && tresc(&nowe, PLIK) == "u2");
        assert!(tresc(&nowe, "naklejki/lis-1.png") == "png2" && tresc(&stare, "notatki.txt") == "moje" && !ma_dane(&stare));
        assert_eq!(miejsce(stare, Some(&nowe)), nowe);
        fs::remove_dir_all(f).unwrap();
    }
    #[test]
    fn z_dwoch_kopii_wygrywa_ostatnio_uzywana() {
        let (f, stare, nowe) = przeprowadzka("dwie-kopie");
        fs::create_dir_all(&nowe).unwrap();
        fs::write(nowe.join(STAN), "\"inna\"").unwrap();
        fs::write(nowe.join("rysunki.txt"), "dom").unwrap();
        postarz(&stare.join(STAN), 9000);
        przenies_dane(&stare, &nowe, true).unwrap();
        assert!(!posprzataj_folder(&stare, &nowe));
        assert_eq!((tresc(&nowe, STAN), tresc(&stare, STAN)), ("inna".into(), "s1".into()), "nieprzeniesionych nie wolno usunąć");
        // Teraz to stara kopia była ostatnio na ekranie, nawet jeśli raz już się przeniosła. Tamte dane zostają odłożone.
        postarz(&nowe.join(STAN), 9900);
        fs::write(stare.join(PRZENIESIONE), "").unwrap();
        posprzataj_folder(&stare, &nowe);
        przenies_dane(&stare, &nowe, true).unwrap();
        let odlozone = fs::read_dir(&nowe).unwrap().flatten().find(|p| p.file_name().to_string_lossy().starts_with(ODLOZONE)).unwrap().path();
        assert_eq!([tresc(&nowe, STAN), tresc(&odlozone, STAN), tresc(&odlozone, "rysunki.txt")], ["s1", "inna", "dom"]);
        fs::remove_dir_all(f).unwrap();
    }
    #[test]
    fn uszkodzona_kopia_nie_zabiera_oryginalu() {
        let (f, stare, nowe) = przeprowadzka("prad");
        przenies_dane(&stare, &nowe, true).unwrap();
        fs::write(nowe.join(STAN), "").unwrap();
        posprzataj_folder(&stare, &nowe);
        assert_eq!(tresc(&stare, STAN), "s1");
        // Następny start bierze dane z oryginału, zanim zdąży zapisać się nowy, pusty zwierzak.
        przenies_dane(&stare, &nowe, true).unwrap();
        assert_eq!(tresc(&nowe, STAN), "s1");
        fs::remove_dir_all(f).unwrap();
    }
    #[test]
    fn wersja_przenosna_zostaje_obok_programu() {
        let (f, stare, nowe) = przeprowadzka("pendrive");
        fs::write(stare.join(PRZENOSNY), "").unwrap();
        przenies_dane(&stare, &nowe, true).unwrap();
        posprzataj_folder(&stare, &nowe);
        assert!(!nowe.exists() && tresc(&stare, STAN) == "s1");
        assert_eq!(miejsce(stare.clone(), Some(&nowe)), stare);
        fs::write(stare.join("notatki.txt"), "moje").unwrap();
        // Jeden zajęty plik nie zatrzymuje usuwania reszty.
        use std::os::windows::fs::OpenOptionsExt;
        let zajety = fs::File::options().read(true).share_mode(1).open(stare.join("PulPet-stary.exe")).unwrap();
        assert!(usun_z(&stare).is_err() && !ma_dane(&stare));
        drop(zajety);
        usun_z(&stare).unwrap();
        let zostalo: Vec<_> = fs::read_dir(&stare).unwrap().flatten().map(|p| p.file_name().into_string().unwrap()).collect();
        assert_eq!(zostalo, ["notatki.txt", PRZENOSNY]);
        fs::remove_dir_all(f).unwrap();
    }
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

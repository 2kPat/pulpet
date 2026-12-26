//! Automatyczne aktualizacje z wydań na GitHubie: sprawdzenie, pobranie, kontrola skrótu i podmiana pliku programu.
//! Działający zwierzak i jego okno same zauważają nowy plik i przesiadają się na niego.
use crate::{
    jezyk::{t, tf, w_obu},
    ustawienia::{self, Ustawienia},
};
use serde::Deserialize;
use std::{
    ffi::c_void,
    fs::{self, File},
    io::{self, Read, Write},
    path::{Path, PathBuf},
    process::{Command, Stdio},
    ptr::null_mut,
    thread::sleep,
    time::{Duration, Instant},
};
use windows::{
    Win32::{Networking::WinHttp::*, Security::Cryptography::*},
    core::{HSTRING, PCWSTR, w},
};

/// Repozytorium z wydaniami; puste = aktualizacje wyłączone.
const WLASCICIEL: &str = "2kPat";
const REPOZYTORIUM: &str = "pulpet";
/// Nazwa programu w każdym wydaniu.
const PLIK: &str = "PulPet.exe";
pub const WERSJA: &str = env!("CARGO_PKG_VERSION");

const ROBOCZE: &str = "PulPet-aktualizacja";
const NOWY: &str = "PulPet-nowy.exe";
const STARY: &str = "PulPet-stary.exe";
/// Więcej niż to nie jest naszym programem.
const LIMIT: usize = 200 << 20;
/// Po tym zdaniu `pilnuj` poznaje, że trzeba spróbować wcześniej.
const BRAK_SIECI: &str = "Brak internetu albo GitHub nie odpowiada.";
/// Na bardzo wolnym łączu program pobiera się długo, ale nie bez końca.
const CZAS: Duration = Duration::from_secs(3600);

pub fn dostepne() -> bool {
    !WLASCICIEL.is_empty() && !REPOZYTORIUM.is_empty()
}

/// Wątek zwierzaka: minutę po starcie, potem raz na dobę; po nieudanej próbie (np. brak sieci) za godzinę.
pub fn pilnuj() {
    std::thread::spawn(|| {
        sleep(Duration::from_secs(60));
        // Poprzednia wersja już się zakończyła; jeśli nie, zniknie przy następnym starcie.
        if ustawienia::posprzataj() {
            crate::polecenia::wyslij(crate::polecenia::Polecenie::Przeladuj, 0);
        }
        for p in fs::read_dir(robocze()).into_iter().flatten().flatten().filter(|p| p.file_name().to_string_lossy().ends_with(STARY)) {
            let _ = fs::remove_file(p.path());
        }
        usun_puste(&robocze());
        while dostepne() {
            let brak_sieci = Ustawienia::wczytaj().aktualizacje && sprawdz(|_| ()).is_err_and(|e| w_obu(BRAK_SIECI).contains(&e.as_str()));
            sleep(Duration::from_secs(if brak_sieci { 3600 } else { 24 * 3600 }));
        }
    });
}

/// Szuka nowszej wersji i ją instaluje. `Some(wersja)`, gdy program został podmieniony; błąd to zdanie dla człowieka.
pub fn sprawdz(mow: impl Fn(String)) -> Result<Option<String>, String> {
    let m = Miejsce {
        api: format!("https://api.github.com/repos/{WLASCICIEL}/{REPOZYTORIUM}/releases/latest"),
        pliki: format!("https://github.com/{WLASCICIEL}/{REPOZYTORIUM}/releases/download/"),
        exe: std::env::current_exe().map_err(|e| tf("Nie wiadomo, gdzie leży program: {1}", &[&e]))?,
        dane: robocze(),
        blokada: ustawienia::folder().join("aktualizacja.blokada"),
    };
    let wynik = zaktualizuj(&m, WERSJA, uruchamia_sie, mow);
    usun_puste(&m.dane);
    wynik
}
/// Folder obok programu jest potrzebny tylko na czas aktualizacji; z plikami w środku nie da się go usunąć.
fn usun_puste(f: &Path) {
    if f.ends_with(ROBOCZE) {
        let _ = fs::remove_dir(f);
    }
}

/// Gdzie leży pobrany i poprzedni program. Działającego nie da się przenieść na inny dysk, wtedy folder jest obok niego.
fn robocze() -> PathBuf {
    let (dane, exe) = (ustawienia::folder(), std::env::current_exe().unwrap_or_default());
    // Prawdziwe ścieżki, bo folder z danymi może być przekierowany na inny dysk.
    let dysk = |p: &Path| fs::canonicalize(p).ok().and_then(|p| Some(p.components().next()?.as_os_str().to_owned()));
    if dysk(&dane) == dysk(&exe) { dane } else { exe.with_file_name(ROBOCZE) }
}

struct Miejsce {
    api: String,
    /// Początek adresu, spod którego wolno pobrać program.
    pliki: String,
    exe: PathBuf,
    dane: PathBuf,
    blokada: PathBuf,
}

fn zaktualizuj(m: &Miejsce, moja: &str, proba: fn(&Path, &str) -> bool, mow: impl Fn(String)) -> Result<Option<String>, String> {
    let zapis = |e: io::Error| tf("Nie da się zapisać nowej wersji: {1}", &[&e]);
    fs::create_dir_all(&m.dane).map_err(zapis)?;
    fs::create_dir_all(m.blokada.parent().unwrap_or(&m.dane)).map_err(zapis)?;
    // Zwierzak i jego okno to dwa procesy; aktualizuje naraz tylko jeden.
    let blokada = File::create(&m.blokada).map_err(zapis)?;
    if blokada.try_lock().is_err() {
        return Err(t("Aktualizacja już trwa.").into());
    }
    mow(t("Sprawdzam, czy jest nowa wersja…").into());
    let Some((wersja, plik)) = najnowsze(&pobierz(&m.api, 4 << 20, CZAS)?, moja)? else { return Ok(None) };
    // Program mógł już zostać podmieniony, a działa jeszcze poprzedni.
    if fs::read(&m.exe).is_ok_and(|b| skrot(&b) == plik.skrot()) {
        return Ok(None);
    }
    if !plik.browser_download_url.starts_with(&m.pliki) {
        return Err(t("Nowe wydanie prowadzi pod obcy adres, zostaje obecna wersja.").into());
    }
    mow(tf("Pobieram wersję {1}…", &[&wersja]));
    let bajty = pobierz(&plik.browser_download_url, LIMIT, CZAS)?;
    if bajty.len() as u64 != plik.size || skrot(&bajty) != plik.skrot() || !to_program(&bajty) {
        return Err(t("Pobrany plik jest uszkodzony, zostaje obecna wersja.").into());
    }
    let nowy = m.dane.join(NOWY);
    // Drugi proces mógł w tym czasie posprzątać pusty folder.
    fs::create_dir_all(&m.dane).map_err(zapis)?;
    let wynik = zapisz(&nowy, &bajty).map_err(zapis).and_then(|_| {
        if !proba(&nowy, &wersja) {
            return Err(t("Nowa wersja nie uruchamia się na tym komputerze, zostaje obecna.").into());
        }
        podmien(&m.exe, &nowy, &wolne_miejsce(&m.dane)).map_err(|e| tf("Nie da się podmienić programu: {1}", &[&e]))
    });
    if wynik.is_err() {
        let _ = fs::remove_file(&nowy);
    }
    wynik.map(|_| Some(wersja))
}

#[derive(Deserialize)]
struct Wydanie {
    tag_name: String,
    assets: Vec<Plik>,
}
#[derive(Deserialize)]
struct Plik {
    name: String,
    size: u64,
    browser_download_url: String,
    /// „sha256:…”, liczy go sam GitHub.
    digest: Option<String>,
}
impl Plik {
    fn skrot(&self) -> String {
        self.digest.as_deref().and_then(|d| d.strip_prefix("sha256:")).unwrap_or("brak").to_ascii_lowercase()
    }
}

/// Wersja i plik z odpowiedzi GitHuba, jeśli są nowsze niż `moja`.
fn najnowsze(json: &[u8], moja: &str) -> Result<Option<(String, Plik)>, String> {
    let w: Wydanie = serde_json::from_slice(json).map_err(|_| t("Niezrozumiała odpowiedź GitHuba."))?;
    if !nowsza(&w.tag_name, moja) {
        return Ok(None);
    }
    let plik = w.assets.into_iter().find(|p| p.name == PLIK).ok_or(t("W nowym wydaniu nie ma jeszcze programu. Spróbuj później."))?;
    Ok(Some((w.tag_name.trim_start_matches('v').to_owned(), plik)))
}

/// Czy `a` jest nowsze niż `b`; zapis inny niż X.Y.Z (np. „1.2.0-beta”) nigdy nie jest nowszy.
pub fn nowsza(a: &str, b: &str) -> bool {
    let liczby = |s: &str| -> Option<[u32; 3]> {
        let v: Vec<u32> = s.trim_start_matches('v').split('.').map(|x| x.parse().ok()).collect::<Option<_>>()?;
        v.try_into().ok()
    };
    matches!((liczby(a), liczby(b)), (Some(a), Some(b)) if a > b)
}

pub(crate) fn skrot(bajty: &[u8]) -> String {
    let mut s = [0u8; 32];
    let ok = unsafe { BCryptHash(BCRYPT_SHA256_ALG_HANDLE, None, bajty, &mut s) }.is_ok();
    if ok { s.iter().map(|b| format!("{b:02x}")).collect() } else { String::new() }
}

/// Nagłówek programu Windows na procesory x64.
fn to_program(b: &[u8]) -> bool {
    let pe = b.get(0x3C..0x40).map_or(0, |p| u32::from_le_bytes(p.try_into().unwrap()) as usize);
    b.starts_with(b"MZ") && b.get(pe..pe.saturating_add(6)) == Some(b"PE\0\0\x64\x86")
}

/// Bajty trafiają na dysk przed podmianą, żeby nagły brak prądu nie zostawił pustego programu.
fn zapisz(plik: &Path, bajty: &[u8]) -> io::Result<()> {
    let mut f = File::create(plik)?;
    f.write_all(bajty)?;
    f.sync_all()
}

/// Pobrany program musi się tu uruchomić i podać swoją wersję, zanim zastąpi działający.
fn uruchamia_sie(exe: &Path, wersja: &str) -> bool {
    let proces = Command::new(exe).arg("--wersja").stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn();
    let Ok(mut p) = proces else { return false };
    // Antywirus potrafi długo oglądać nieznany plik.
    for _ in 0..600 {
        if let Ok(Some(_)) = p.try_wait() {
            let mut tekst = String::new();
            return p.stdout.take().is_some_and(|mut o| o.read_to_string(&mut tekst).is_ok()) && tekst.trim() == wersja;
        }
        sleep(Duration::from_millis(100));
    }
    let _ = p.kill();
    false
}

/// Poprzedni program może wciąż działać (zminimalizowane okno), a wtedy nie da się go usunąć.
fn wolne_miejsce(dane: &Path) -> PathBuf {
    (0..).map(|i| dane.join(if i == 0 { STARY.into() } else { format!("{i}-{STARY}") })).find(|p| !p.exists() || fs::remove_file(p).is_ok()).unwrap()
}

/// Działającego programu nie da się nadpisać, ale można zmienić mu nazwę. Gdy nowy nie wejdzie, stary wraca.
fn podmien(exe: &Path, nowy: &Path, stary: &Path) -> io::Result<()> {
    // Najpierw pewność, że antywirus puścił nowy plik: chwila bez programu ma trwać milisekundy, nie sekundy.
    let obok = exe.with_extension("nowy");
    uparcie(|| fs::rename(nowy, &obok))?;
    uparcie(|| fs::rename(exe, stary)).inspect_err(|_| drop(fs::remove_file(&obok)))?;
    uparcie(|| fs::rename(&obok, exe)).inspect_err(|_| {
        if uparcie(|| fs::rename(stary, exe)).is_err() {
            let _ = fs::copy(stary, exe);
        }
    })
}
/// Antywirus i indeksowanie trzymają świeży plik przez chwilę.
pub(crate) fn uparcie(f: impl Fn() -> io::Result<()>) -> io::Result<()> {
    for _ in 0..15 {
        if f().is_ok() {
            return Ok(());
        }
        sleep(Duration::from_millis(200));
    }
    f()
}

struct Uchwyt(*mut c_void);
impl Drop for Uchwyt {
    fn drop(&mut self) {
        let _ = unsafe { WinHttpCloseHandle(self.0) };
    }
}

/// Dlaczego nic nie przyszło.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Blad {
    Siec,
    /// Serwer odpowiedział czymś innym niż 200.
    Kod(u32),
    Inny(&'static str),
}
/// Przy aktualizacji: zdanie dla człowieka.
impl From<Blad> for String {
    fn from(b: Blad) -> String {
        match b {
            Blad::Siec => t(BRAK_SIECI).into(),
            Blad::Kod(403 | 429) => t("GitHub prosi o przerwę. Spróbuj za godzinę.").into(),
            Blad::Kod(404) => t("Nie ma jeszcze żadnego wydania.").into(),
            Blad::Kod(kod) => tf("GitHub odpowiedział błędem {1}. Spróbuj później.", &[&kod]),
            Blad::Inny(co) => t(co).into(),
        }
    }
}

/// GET przez WinHTTP: systemowe certyfikaty i proxy, przekierowania tylko w obrębie HTTPS.
/// `limit` bajtów i `czas` na całość chronią przed serwerem, który sypie bez końca.
pub fn pobierz(adres: &str, limit: usize, czas: Duration) -> Result<Vec<u8>, Blad> {
    let (port, tls, reszta) = match (adres.strip_prefix("https://"), adres.strip_prefix("http://")) {
        (Some(r), _) => (443, WINHTTP_FLAG_SECURE, r),
        (_, Some(r)) if cfg!(test) => (r.split(['/', ':']).nth(1).and_then(|p| p.parse().ok()).unwrap_or(80), WINHTTP_OPEN_REQUEST_FLAGS(0), r),
        _ => return Err(Blad::Inny("Adres bez szyfrowania.")),
    };
    let (serwer, sciezka) = reszta.split_at(reszta.find('/').unwrap_or(reszta.len()));
    zapytaj((serwer.split(':').next().unwrap_or_default(), port, tls), sciezka, None, None, limit, czas)
}
/// Pyta program działający na tym komputerze. Ma własny certyfikat, którego Windows nie zna, więc wyjątek dotyczy tylko 127.0.0.1.
#[cfg(feature = "liga")]
pub fn lokalnie(port: u16, sciezka: &str, naglowek: &str) -> Result<Vec<u8>, Blad> {
    zapytaj(("127.0.0.1", port, WINHTTP_FLAG_SECURE), sciezka, Some(naglowek), None, 8 << 20, Duration::from_secs(3))
}
/// Zapisuje `tresc` (JSON) w programie na tym komputerze.
#[cfg(feature = "liga")]
pub fn zapisz_lokalnie(port: u16, sciezka: &str, naglowek: &str, tresc: &[u8]) -> Result<(), Blad> {
    let naglowek = format!("{naglowek}Content-Type: application/json\r\n");
    zapytaj(("127.0.0.1", port, WINHTTP_FLAG_SECURE), sciezka, Some(&naglowek), Some(tresc), 1 << 20, Duration::from_secs(5)).map(|_| ())
}
/// `lokalnie`: dodatkowy nagłówek i zgoda na własny certyfikat.
fn zapytaj((serwer, port, tls): (&str, u16, WINHTTP_OPEN_REQUEST_FLAGS), sciezka: &str, lokalnie: Option<&str>, tresc: Option<&[u8]>, limit: usize, czas: Duration) -> Result<Vec<u8>, Blad> {
    let (siec, start) = (|_| Blad::Siec, Instant::now());
    let serwer = HSTRING::from(serwer);
    let proxy = if lokalnie.is_some() { WINHTTP_ACCESS_TYPE_NO_PROXY } else { WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY };
    unsafe {
        let ms = |s: u64| (czas.as_secs().min(s) * 1000) as i32;
        let sesja = Uchwyt(WinHttpOpen(&HSTRING::from(format!("PulPet/{WERSJA}")), proxy, PCWSTR::null(), PCWSTR::null(), 0));
        let _ = WinHttpSetTimeouts(sesja.0, ms(15), ms(15), ms(15), ms(30));
        let polaczenie = Uchwyt(WinHttpConnect(sesja.0, &serwer, port, 0));
        let z = Uchwyt(WinHttpOpenRequest(polaczenie.0, if tresc.is_some() { w!("PUT") } else { w!("GET") }, &HSTRING::from(sciezka), PCWSTR::null(), PCWSTR::null(), std::ptr::null(), tls));
        let naglowek = lokalnie.filter(|n| !n.is_empty()).map(|n| n.encode_utf16().collect::<Vec<u16>>());
        if lokalnie.is_some() {
            let zgoda = SECURITY_FLAG_IGNORE_UNKNOWN_CA | SECURITY_FLAG_IGNORE_CERT_CN_INVALID | SECURITY_FLAG_IGNORE_CERT_DATE_INVALID | SECURITY_FLAG_IGNORE_CERT_WRONG_USAGE;
            WinHttpSetOption(Some(z.0), WINHTTP_OPTION_SECURITY_FLAGS, Some(&zgoda.to_ne_bytes())).map_err(siec)?;
            // Przekierowanie wyniosłoby zgodę i nagłówek poza ten program.
            WinHttpSetOption(Some(z.0), WINHTTP_OPTION_REDIRECT_POLICY, Some(&WINHTTP_OPTION_REDIRECT_POLICY_NEVER.to_ne_bytes())).map_err(siec)?;
        }
        let ile_tresci = tresc.map_or(0, |t| t.len() as u32);
        WinHttpSendRequest(z.0, naglowek.as_deref(), tresc.map(|t| t.as_ptr() as *const _), ile_tresci, ile_tresci, 0).map_err(siec)?;
        WinHttpReceiveResponse(z.0, null_mut()).map_err(siec)?;
        let (mut kod, mut ile) = (0u32, 4u32);
        WinHttpQueryHeaders(z.0, WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER, PCWSTR::null(), Some(&raw mut kod as _), &mut ile, null_mut()).map_err(siec)?;
        // Zapis potwierdza też „utworzono” i „bez treści”.
        if kod != 200 && !(tresc.is_some() && (200..300).contains(&kod)) {
            return Err(Blad::Kod(kod));
        }
        let mut wynik = vec![];
        let mut kawalek = vec![0u8; 64 << 10];
        loop {
            WinHttpQueryDataAvailable(z.0, &mut ile).map_err(siec)?;
            if ile == 0 {
                return Ok(wynik);
            }
            // Bierze tylko to, co już przyszło; o cały kawałek czekałby bez końca.
            WinHttpReadData(z.0, kawalek.as_mut_ptr() as _, ile.min(kawalek.len() as u32), &mut ile).map_err(siec)?;
            wynik.extend_from_slice(&kawalek[..ile as usize]);
            if wynik.len() > limit {
                return Err(Blad::Inny("Odpowiedź jest podejrzanie duża."));
            }
            if start.elapsed() > czas {
                return Err(Blad::Siec);
            }
        }
    }
}

#[cfg(test)]
mod testy {
    use super::*;
    use std::net::TcpListener;

    #[test]
    fn porownuje_wersje() {
        assert!(nowsza("v1.10.0", "1.9.9") && nowsza("2.0.0", "1.99.99"));
        for (a, b) in [("v1.0.0", "1.0.0"), ("0.9.9", "1.0.0"), ("v1.1.0-beta", "1.0.0"), ("v2", "1.0.0"), ("", "1.0.0"), ("1.0.0", "")] {
            assert!(!nowsza(a, b), "{a} {b}");
        }
        assert!(nowsza("9999.0.0", WERSJA));
    }

    #[test]
    fn liczy_skrot() {
        assert_eq!(skrot(b"abc"), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
    }

    fn program(koniec: &str) -> Vec<u8> {
        let mut b = vec![0u8; 0x80];
        b[..2].copy_from_slice(b"MZ");
        b[0x3C] = 0x40;
        b[0x40..0x46].copy_from_slice(b"PE\0\0\x64\x86");
        b.extend(koniec.as_bytes());
        b
    }

    /// Serwer na dwa pytania: odpowiedź API i plik; `uciety` zrywa połączenie w połowie pliku.
    fn serwer(tag: &str, skrot: &str, plik: Vec<u8>, uciety: bool) -> String {
        let s = TcpListener::bind("127.0.0.1:0").unwrap();
        let adres = format!("http://{}", s.local_addr().unwrap());
        let json = format!(
            r#"{{"tag_name":"{tag}","draft":false,"body":"Nowości","assets":[
                {{"name":"PulPet.exe.sha256","size":1,"browser_download_url":"{adres}/x","digest":null}},
                {{"name":"PulPet.exe","size":{},"browser_download_url":"{adres}/plik","digest":"sha256:{skrot}"}}]}}"#,
            plik.len()
        );
        std::thread::spawn(move || {
            for p in s.incoming() {
                let mut p = p.unwrap();
                let mut b = [0u8; 2048];
                let n = p.read(&mut b).unwrap();
                let (co, ile) = if b[..n].starts_with(b"GET /plik") { (&plik[..], if uciety { plik.len() / 2 } else { plik.len() }) } else { (json.as_bytes(), json.len()) };
                let _ = write!(p, "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", co.len()).and_then(|_| p.write_all(&co[..ile]));
            }
        });
        adres
    }

    /// Cała droga w folderze tymczasowym; zwraca wynik i to, co zostało na miejscu programu.
    fn proba(nazwa: &str, tag: &str, skrot_z_sieci: Option<&str>, uciety: bool, rusza: bool) -> (Result<Option<String>, String>, String) {
        let f = std::env::temp_dir().join(format!("zwierzak-test-{}-{nazwa}", std::process::id()));
        fs::create_dir_all(&f).unwrap();
        let nowy = program("nowy");
        let adres = serwer(tag, skrot_z_sieci.unwrap_or(&skrot(&nowy)), nowy, uciety);
        let m = Miejsce { api: format!("{adres}/api"), pliki: format!("{adres}/plik"), exe: f.join("PulPet.exe"), dane: f.join("PulPet-dane"), blokada: f.join("aktualizacja.blokada") };
        fs::write(&m.exe, program("stary")).unwrap();
        let wynik = zaktualizuj(&m, "1.0.0", if rusza { |_, w| w == "1.2.0" } else { |_, _| false }, |_| ());
        let zostalo = String::from_utf8_lossy(&fs::read(&m.exe).unwrap()[0x80..]).into_owned();
        assert!(!m.dane.join(NOWY).exists());
        assert_eq!(m.dane.join(STARY).exists(), matches!(wynik, Ok(Some(_))));
        // Druga próba po udanej podmianie niczego już nie rusza, choć działa jeszcze stary program.
        if wynik.is_ok() {
            assert_eq!(zaktualizuj(&m, "1.0.0", |_, _| panic!(), |_| ()), Ok(None));
        }
        fs::remove_dir_all(&f).unwrap();
        (wynik, zostalo)
    }

    #[test]
    fn podmienia_program() {
        assert_eq!(proba("dobra", "v1.2.0", None, false, true), (Ok(Some("1.2.0".into())), "nowy".into()));
    }
    #[test]
    fn nieudana_zostawia_stary() {
        let zly = "0".repeat(64);
        for (nazwa, skrot, uciety, rusza) in [("skrot", Some(&*zly), false, true), ("uciety", None, true, true), ("nie-rusza", None, false, false)] {
            let (wynik, zostalo) = proba(nazwa, "v1.2.0", skrot, uciety, rusza);
            assert!(wynik.is_err(), "{nazwa}");
            assert_eq!(zostalo, "stary", "{nazwa}");
        }
    }
    #[test]
    fn stary_wraca_gdy_nowy_nie_wejdzie() {
        let f = std::env::temp_dir().join(format!("zwierzak-test-{}-powrot", std::process::id()));
        fs::create_dir_all(&f).unwrap();
        fs::write(f.join("a.exe"), "stary").unwrap();
        assert!(podmien(&f.join("a.exe"), &f.join("nie-ma.exe"), &f.join("b.exe")).is_err());
        assert_eq!(fs::read(f.join("a.exe")).unwrap(), b"stary");
        fs::remove_dir_all(&f).unwrap();
    }
    #[test]
    fn starsza_w_sieci_i_brak_sieci() {
        assert!(najnowsze(br#"{"tag_name":"v0.9.0","assets":[]}"#, "1.0.0").unwrap().is_none());
        assert!(najnowsze(b"<html>", "1.0.0").is_err());
        assert_eq!(pobierz("http://127.0.0.1:9/", 10, CZAS), Err(Blad::Siec));
    }
    /// Serwer, który wysyła po jednym bajcie, nie zatrzyma wątku na zawsze.
    #[test]
    fn pobieranie_ma_koniec() {
        let s = TcpListener::bind("127.0.0.1:0").unwrap();
        let adres = format!("http://{}/", s.local_addr().unwrap());
        std::thread::spawn(move || {
            let mut p = s.accept().unwrap().0;
            let _ = p.read(&mut [0u8; 2048]);
            let _ = write!(p, "HTTP/1.1 200 OK\r\nContent-Length: 1000\r\n\r\n");
            while p.write_all(b"x").is_ok() {
                sleep(Duration::from_millis(100));
            }
        });
        let start = Instant::now();
        assert_eq!(pobierz(&adres, 5000, Duration::from_secs(1)), Err(Blad::Siec));
        // Cała odpowiedź trwałaby 100 s; zapas jest na komputer zajęty resztą testów.
        assert!(start.elapsed().as_secs() < 30);
    }
}

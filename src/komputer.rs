//! Co męczy komputer: obciążenie programów, karty i dysku, odświeżanie ekranu, zasilanie i gry.
//! Wszystko bez uprawnień administratora i bez otwierania cudzych procesów. Nazwy programów zostają w pamięci: nie trafiają do plików ani do sieci.
use crate::media;
use std::{
    collections::HashMap,
    ffi::c_void,
    sync::{Mutex, atomic::{AtomicI32, AtomicU32, Ordering::Relaxed}},
    time::{Duration, Instant},
};
use windows::{
    Wdk::System::SystemInformation::{NtQuerySystemInformation, SYSTEM_INFORMATION_CLASS},
    Win32::{
        Foundation::{HWND, LPARAM, STATUS_INFO_LENGTH_MISMATCH, UNICODE_STRING, WPARAM},
        Graphics::{Dwm::{DWMWA_CLOAKED, DwmGetWindowAttribute}, Gdi::*},
        Storage::FileSystem::{GetFileVersionInfoSizeW, GetFileVersionInfoW, QueryDosDeviceW, VerQueryValueW},
        System::{Com::{COINIT_MULTITHREADED, CoInitializeEx}, Performance::*, Power::*, Registry::*, SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX}},
        UI::WindowsAndMessaging::*,
    },
    core::{BOOL, HSTRING, PCWSTR, PWSTR, w},
};

/// Próbna kopia widzi tylko programy testowe i udawany ekran, więc nie może zamknąć ani przestawić niczego prawdziwego.
pub fn proba() -> bool {
    std::env::var_os("ZWIERZAK_PROBA").is_some()
}

// ---------- Obciążenie ----------
/// Jeden program ze wszystkimi swoimi procesami.
#[derive(Clone, Default, Debug)]
pub struct Program {
    /// Nazwa pliku małymi literami.
    pub exe: String,
    pub pidy: Vec<u32>,
    /// Procent całego procesora i karty.
    pub procesor: f32,
    pub karta: f32,
    pub pamiec_gb: f32,
    /// Odczyt i zapis w MB na sekundę.
    pub dysk: f32,
}
#[derive(Clone, Default, Debug)]
pub struct Pomiar {
    pub procesor: f32,
    /// None = Windows nie podaje obciążenia tej karty.
    pub karta: Option<f32>,
    /// Przez jaką część czasu był zajęty dysk z Windowsem. Kopiowanie na pendrive nie spowalnia całego komputera.
    pub dysk: Option<f32>,
    /// Zajęte i razem, w GB.
    pub pamiec: (f32, f32),
    pub programy: Vec<Program>,
}
struct Proces {
    exe: String,
    /// Czas procesora w setkach nanosekund i przesłane bajty od startu.
    czas: i64,
    bajty: i64,
    pamiec: i64,
    /// Numer procesu, który go uruchomił.
    rodzic: u32,
    start: i64,
}

/// Procesy z jednego zapytania do Windows; żadnego nie trzeba otwierać.
fn procesy() -> HashMap<u32, Proces> {
    let mut b: Vec<u64> = vec![0; 1 << 17];
    loop {
        let mut n = 0;
        let s = unsafe { NtQuerySystemInformation(SYSTEM_INFORMATION_CLASS(5), b.as_mut_ptr() as *mut c_void, b.len() as u32 * 8, &mut n) };
        if s == STATUS_INFO_LENGTH_MISMATCH {
            b = vec![0; n as usize / 8 + (1 << 13)];
        } else if s.is_err() {
            return HashMap::new();
        } else {
            break;
        }
    }
    let mut wynik = HashMap::new();
    let mut p = b.as_ptr() as *const u8;
    // Pola SYSTEM_PROCESS_INFORMATION, których nagłówki Windows nie nazywają; układ ten sam od Windows 7, tylko 64 bity.
    loop {
        let liczba = |o: usize| unsafe { *(p.add(o) as *const i64) };
        let (nastepny, nazwa) = unsafe { (*(p as *const u32), &*(p.add(56) as *const UNICODE_STRING)) };
        let exe = if nazwa.Buffer.is_null() { String::new() } else { String::from_utf16_lossy(unsafe { std::slice::from_raw_parts(nazwa.Buffer.0, nazwa.Length as usize / 2) }).to_lowercase() };
        wynik.insert(liczba(80) as u32, Proces { exe, czas: liczba(40) + liczba(48), bajty: liczba(232) + liczba(240), pamiec: liczba(8), rodzic: liczba(88) as u32, start: liczba(32) });
        if nastepny == 0 {
            return wynik;
        }
        p = unsafe { p.add(nastepny as usize) };
    }
}

/// Liczniki Windows: karta graficzna i dysk.
struct Liczniki {
    pytanie: PDH_HQUERY,
    karta: PDH_HCOUNTER,
    dysk: PDH_HCOUNTER,
}
impl Liczniki {
    fn nowe() -> Option<Self> {
        let mut l = Liczniki { pytanie: Default::default(), karta: Default::default(), dysk: Default::default() };
        unsafe {
            if PdhOpenQueryW(None, 0, &mut l.pytanie) != 0 {
                return None;
            }
            // Brak któregoś licznika to nie błąd: potem po prostu nie poda liczby.
            PdhAddEnglishCounterW(l.pytanie, w!(r"\GPU Engine(*engtype_3D)\Utilization Percentage"), 0, &mut l.karta);
            PdhAddEnglishCounterW(l.pytanie, w!(r"\PhysicalDisk(*)\% Idle Time"), 0, &mut l.dysk);
            PdhCollectQueryData(l.pytanie);
        }
        Some(l)
    }
    /// Licznik z gwiazdką: nazwa i wartość każdej pozycji.
    fn wszystkie(licznik: PDH_HCOUNTER) -> Vec<(String, f32)> {
        let (mut n, mut ile) = (0, 0);
        unsafe {
            PdhGetFormattedCounterArrayW(licznik, PDH_FMT_DOUBLE, &mut n, &mut ile, None);
            let mut b = vec![0u64; n as usize / 8 + 1];
            let p = b.as_mut_ptr() as *mut PDH_FMT_COUNTERVALUE_ITEM_W;
            if n == 0 || PdhGetFormattedCounterArrayW(licznik, PDH_FMT_DOUBLE, &mut n, &mut ile, Some(p)) != 0 {
                return vec![];
            }
            std::slice::from_raw_parts(p, ile as usize).iter().filter(|i| i.FmtValue.CStatus <= PDH_CSTATUS_NEW_DATA).filter_map(|i| Some((i.szName.to_string().ok()?, i.FmtValue.Anonymous.doubleValue as f32))).collect()
        }
    }
}
impl Drop for Liczniki {
    fn drop(&mut self) {
        unsafe { PdhCloseQuery(self.pytanie) };
    }
}
/// Pozycje licznika to „0 C: D:”, „1 E:” i „_Total”; średnia ze wszystkich ukryłaby jeden zapchany dysk obok wolnego.
fn zajety_dysk(bezczynne: &[(String, f32)], litera: &str) -> Option<f32> {
    bezczynne.iter().find(|d| d.0.split(' ').any(|l| l.eq_ignore_ascii_case(litera))).map(|d| (100.0 - d.1).clamp(0.0, 100.0))
}
/// Z „pid_12_luid_0x0_0xAB_phys_0_eng_0_engtype_3D” proces i silnik.
fn silnik_karty(nazwa: &str, ile: f32) -> Option<(u32, String, f32)> {
    let (pid, silnik) = nazwa.strip_prefix("pid_")?.split_once('_')?;
    Some((pid.parse().ok()?, silnik.into(), ile))
}

/// Porównuje dwa odczyty, więc pierwszy `zmierz` pokazuje średnią od `nowy`.
pub struct Miernik {
    liczniki: Option<Liczniki>,
    przed: (Instant, HashMap<u32, Proces>),
}
impl Miernik {
    pub fn nowy() -> Self {
        Miernik { liczniki: Liczniki::nowe(), przed: (Instant::now(), procesy()) }
    }
    pub fn zmierz(&mut self) -> Pomiar {
        let po = (Instant::now(), procesy());
        if let Some(l) = &self.liczniki {
            unsafe { PdhCollectQueryData(l.pytanie) };
        }
        let mut m = MEMORYSTATUSEX { dwLength: size_of::<MEMORYSTATUSEX>() as u32, ..Default::default() };
        let _ = unsafe { GlobalMemoryStatusEx(&mut m) };
        let wszystkie = |co: fn(&Liczniki) -> PDH_HCOUNTER| self.liczniki.as_ref().map_or(vec![], |l| Liczniki::wszystkie(co(l)));
        let karta: Vec<_> = wszystkie(|l| l.karta).into_iter().filter_map(|(n, ile)| silnik_karty(&n, ile)).collect();
        let rdzenie = std::thread::available_parallelism().map_or(1, |n| n.get());
        let mut p = policz(&self.przed.1, &po.1, (po.0 - self.przed.0).as_secs_f32(), rdzenie, &karta);
        p.dysk = zajety_dysk(&wszystkie(|l| l.dysk), &std::env::var("SystemDrive").unwrap_or("C:".into()));
        p.pamiec = ((m.ullTotalPhys - m.ullAvailPhys) as f32 / GB, m.ullTotalPhys as f32 / GB);
        if proba() {
            // Udawany laptop z 8 GB, w którym resztę zajmuje program testowy.
            p.pamiec = (5.0 + p.programy.iter().filter(|p| p.exe.contains(UDAWANY)).map(|p| p.pamiec_gb).sum::<f32>(), 8.0);
        }
        self.przed = po;
        p
    }
}
const GB: f32 = (1u64 << 30) as f32;
const UDAWANY: &str = "udawany";

/// Strony w oknach Teams, Outlooka i wielu innych programów pokazuje osobny proces; liczy się temu, kto go uruchomił.
fn czyj(pid: u32, procesy: &HashMap<u32, Proces>) -> Option<&Proces> {
    let mut p = procesy.get(&pid)?;
    // Rodzic młodszy od dziecka to ktoś inny pod starym numerem; każdy krok idzie do starszego, więc pętla się kończy.
    while p.exe == "msedgewebview2.exe"
        && let Some(r) = procesy.get(&p.rodzic).filter(|r| r.start < p.start)
    {
        p = r;
    }
    Some(p)
}
fn policz(przed: &HashMap<u32, Proces>, po: &HashMap<u32, Proces>, sekund: f32, rdzenie: usize, karta: &[(u32, String, f32)]) -> Pomiar {
    let caly = sekund.max(0.001) * 1e7 * rdzenie as f32;
    let mut programy: HashMap<&str, Program> = HashMap::new();
    let mut bezczynny = 0.0;
    for (pid, p) in po {
        // Numer procesu wraca do obiegu; inna nazwa pod tym samym numerem to już ktoś inny.
        let d = przed.get(pid).filter(|d| d.exe == p.exe);
        let procesor = d.map_or(0.0, |d| (p.czas - d.czas).max(0) as f32 / caly * 100.0);
        if *pid == 0 {
            bezczynny = procesor;
            continue;
        }
        let exe = czyj(*pid, po).map_or(&p.exe, |c| &c.exe);
        let q = programy.entry(exe).or_insert_with(|| Program { exe: exe.clone(), ..Default::default() });
        q.pidy.push(*pid);
        q.procesor += procesor;
        q.pamiec_gb += p.pamiec as f32 / GB;
        q.dysk += d.map_or(0.0, |d| (p.bajty - d.bajty).max(0) as f32 / 1e6 / sekund.max(0.001));
    }
    // Karta ma kilka silników pracujących naraz; tak jak Menedżer zadań liczy się najbardziej zajęty.
    let mut silniki: HashMap<&str, f32> = HashMap::new();
    for (pid, silnik, ile) in karta {
        *silniki.entry(silnik).or_default() += ile;
        if let Some(q) = czyj(*pid, po).and_then(|p| programy.get_mut(p.exe.as_str())) {
            q.karta = (q.karta + ile).min(100.0);
        }
    }
    Pomiar {
        procesor: (100.0 - bezczynny).clamp(0.0, 100.0),
        karta: silniki.into_values().reduce(f32::max).map(|k| k.min(100.0)),
        programy: programy.into_values().collect(),
        ..Default::default()
    }
}

// ---------- Programy, które wolno zaproponować do zamknięcia ----------
#[derive(Clone, Debug)]
pub struct Kandydat {
    pub program: Program,
    /// Ścieżka w zapisie jądra, np. `\Device\HarddiskVolume3\…`.
    pub sciezka: String,
    /// Ktoś właśnie w nim pracuje.
    pub na_wierzchu: bool,
}
/// Nazwa pliku programu bez otwierania jego procesu.
pub fn sciezka(pid: u32) -> Option<String> {
    #[repr(C)]
    struct Zapytanie {
        pid: usize,
        nazwa: UNICODE_STRING,
    }
    let mut b = [0u16; 1024];
    let mut z = Zapytanie { pid: pid as usize, nazwa: UNICODE_STRING { Length: 0, MaximumLength: size_of_val(&b) as u16, Buffer: PWSTR(b.as_mut_ptr()) } };
    let s = unsafe { NtQuerySystemInformation(SYSTEM_INFORMATION_CLASS(88), &mut z as *mut _ as *mut c_void, size_of::<Zapytanie>() as u32, std::ptr::null_mut()) };
    let ile = z.nazwa.Length as usize / 2;
    (s.is_ok() && ile > 0).then(|| String::from_utf16_lossy(&b[..ile]))
}
pub fn plik(sciezka: &str) -> String {
    sciezka.rsplit('\\').next().unwrap_or_default().to_lowercase()
}
/// Bez dysku: `\Device\HarddiskVolume3\Gry\a.exe` i `D:\Gry\a.exe` to `\gry\a.exe`.
fn bez_dysku(sciezka: &str) -> String {
    let s = sciezka.to_lowercase();
    if s.starts_with(r"\device\") { s.splitn(4, '\\').nth(3).map_or(String::new(), |r| format!("\\{r}")) } else { s.split_once(':').map_or(s.clone(), |x| x.1.into()) }
}
/// Zapory, antywirusy, ochrony gier, programy bez pytania o zapis i te, którym przerwanie szkodzi.
const NIGDY: &[&str] = &[
    "vanguard", "vgtray", "anticheat", "anti-cheat", "battleye", "beservice", "faceit", "riot", "leagueclient", "antivirus", "security", "sechealth", "defender", "firewall", "avast", "avg", "eset", "egui", "kaspersky", "norton", "bitdefender", "malwarebytes", "mbam", "mcafee", "avira",
    "terminal", "powershell", "pwsh", "cmd.exe", "wezterm", "alacritty", "mintty", "putty", "obs64", "obs32", "setup", "install", "update", "vmware", "virtualbox", "vmconnect", "backup", "veracrypt", "explorer.exe", "pulpet",
    "anydesk", "teamviewer", "rustdesk", "parsec", "msrdc", "streamlabs", "bandicam", "camtasia", "sharex", "handbrake", "media encoder", "blender", "ffmpeg", "keepass", "1password", "bitwarden", "onedrive", "dropbox", "googledrivefs", "qemu", "bluestacks", "hd-player", "docker",
    "conemu", "tabby", "hyper.exe", "mobaxterm", "warp.exe", "python", "node.exe", "java.exe", "javaw", "code.exe", "code - insiders", "vscodium", "windsurf", "cursor.exe", "devenv", "idea64", "pycharm", "webstorm", "phpstorm", "rider64", "clion", "claude", "sync",
];
fn wolno_zamknac(sciezka: &str, gry: &[String]) -> bool {
    let s = bez_dysku(sciezka);
    let (plik, folder) = (plik(&s), s.rsplit_once('\\').map_or("", |x| x.0));
    // Z folderów liczą się tylko dwa najbliższe, a „update” w nazwie folderu nic nie znaczy.
    let blisko: Vec<&str> = folder.rsplit('\\').take(2).collect();
    !s.starts_with(r"\windows\") && !to_gra(&s, gry) && !NIGDY.iter().any(|n| plik.contains(n) || !matches!(*n, "update" | "install" | "setup") && blisko.iter().any(|f| f.contains(n)))
}
/// Zwykłe okna programów: uchwyt, proces i czy widać je na tym pulpicie.
fn okna() -> Vec<(HWND, u32, bool)> {
    unsafe extern "system" fn zbierz(h: HWND, l: LPARAM) -> BOOL {
        unsafe {
            let styl = WINDOW_EX_STYLE(GetWindowLongPtrW(h, GWL_EXSTYLE) as u32);
            let mut klasa = [0u16; 32];
            let n = GetClassNameW(h, &mut klasa) as usize;
            // Windows przypisuje konsolę programowi, który w niej pracuje, a krzyżyk ubija go bez pytania.
            if String::from_utf16_lossy(&klasa[..n]) == "ConsoleWindowClass" {
                return true.into();
            }
            if IsWindowVisible(h).as_bool() && GetWindowTextLengthW(h) > 0 && GetWindow(h, GW_OWNER).is_err() && !styl.contains(WS_EX_TOOLWINDOW) {
                let (mut pid, mut ukryte) = (0, 0u32);
                GetWindowThreadProcessId(h, Some(&mut pid));
                let _ = DwmGetWindowAttribute(h, DWMWA_CLOAKED, &mut ukryte as *mut _ as *mut c_void, 4);
                (*(l.0 as *mut Vec<(HWND, u32, bool)>)).push((h, pid, ukryte == 0));
            }
        }
        true.into()
    }
    let mut v = vec![];
    let _ = unsafe { EnumWindows(Some(zbierz), LPARAM(&mut v as *mut _ as isize)) };
    v
}
/// Okno, w którym ktoś teraz pracuje, i jego proces.
fn aktywne(okna: &[(HWND, u32, bool)]) -> (HWND, u32) {
    let (h, ja, mut pid) = (unsafe { GetForegroundWindow() }, sciezka(std::process::id()), 0);
    let nasze = |pid| sciezka(pid) == ja;
    unsafe { GetWindowThreadProcessId(h, Some(&mut pid)) };
    // Kliknięcie w zwierzaka albo jego okno zabiera pierwszeństwo programowi, w którym ktoś pracuje; ten jest zaraz pod spodem.
    if nasze(pid) { okna.iter().find(|o| o.2 && !nasze(o.1)).map_or((h, pid), |o| (o.0, o.1)) } else { (h, pid) }
}
/// Ktoś siedzi w tym programie.
pub fn w_uzyciu(cel: &str) -> bool {
    sciezka(aktywne(&okna()).1).is_some_and(|s| s == cel)
}
/// Programy z oknem, które da się zamknąć krzyżykiem. Bez tych, które właśnie grają albo słuchają mikrofonu.
pub fn do_zamkniecia(p: &Pomiar) -> Vec<Kandydat> {
    let (gry, zajete, okna) = (znane_gry(), z_dzwiekiem(), okna());
    let (aktywne, mut wynik) = (aktywne(&okna).0, Vec::<Kandydat>::new());
    for (h, pid, widac) in okna {
        if let Some(k) = wynik.iter_mut().find(|k| k.program.pidy.contains(&pid)) {
            k.na_wierzchu |= h == aktywne;
            continue;
        }
        let Some(program) = p.programy.iter().find(|q| q.pidy.contains(&pid)) else { continue };
        if !widac || pid == std::process::id() || program.pidy.iter().any(|p| zajete.contains(p)) || proba() && !program.exe.contains(UDAWANY) {
            continue;
        }
        // Okno procesu, który tylko pokazuje strony, nie prowadzi do właściwego programu.
        if let Some(sciezka) = sciezka(pid).filter(|s| plik(s) == program.exe && wolno_zamknac(s, &gry)) {
            wynik.push(Kandydat { program: program.clone(), sciezka, na_wierzchu: h == aktywne });
        }
    }
    wynik
}
/// Procesy, które grają albo słuchają mikrofonu, razem z tymi, które je uruchomiły: dźwięk rozmowy bywa w osobnym procesie.
fn z_dzwiekiem() -> Vec<u32> {
    let pidy = media::uzywa_dzwieku();
    if pidy.is_empty() { pidy } else { z_rodzicami(pidy, &procesy()) }
}
fn z_rodzicami(pidy: Vec<u32>, procesy: &HashMap<u32, Proces>) -> Vec<u32> {
    pidy.into_iter().flat_map(|p| std::iter::successors(Some(p), |p| procesy.get(p).map(|q| q.rodzic).filter(|r| *r != 0)).take(5)).collect()
}
pub fn slychac(cel: &str) -> bool {
    z_dzwiekiem().into_iter().any(|p| sciezka(p).is_some_and(|s| s == cel))
}
pub fn przegladarka(sciezka: &str) -> bool {
    media::PRZEGLADARKI.contains(&plik(sciezka).as_str())
}
fn okna_programu(cel: &str) -> Vec<HWND> {
    okna().into_iter().filter(|(_, pid, _)| sciezka(*pid).is_some_and(|s| s == cel)).map(|o| o.0).collect()
}
pub fn ma_okno(sciezka: &str) -> bool {
    !okna_programu(sciezka).is_empty()
}
#[derive(PartialEq)]
pub enum Krzyzyk {
    Wcisniety,
    /// Wszystkie okna czekają na odpowiedź we własnym pytaniu.
    CzekaNaCzlowieka,
    /// Program ma wyższe uprawnienia niż zwierzak.
    Odmowa,
}
/// To samo co krzyżyk: program sam pyta o zapis i sam decyduje.
pub fn zamknij(sciezka: &str) -> Krzyzyk {
    if proba() && !plik(sciezka).contains(UDAWANY) {
        return Krzyzyk::Odmowa;
    }
    let okna = okna_programu(sciezka);
    let wolne: Vec<_> = okna.iter().filter(|h| unsafe { windows::Win32::UI::Input::KeyboardAndMouse::IsWindowEnabled(**h) }.as_bool()).collect();
    if wolne.is_empty() {
        return Krzyzyk::CzekaNaCzlowieka;
    }
    // Bez skrótu przy pierwszym udanym: krzyżyk dostaje każde okno.
    let udane = wolne.into_iter().filter(|h| unsafe { PostMessageW(Some(**h), WM_CLOSE, WPARAM(0), LPARAM(0)) }.is_ok()).count();
    if udane > 0 { Krzyzyk::Wcisniety } else { Krzyzyk::Odmowa }
}
/// `\Device\HarddiskVolume3\a.exe` to dla reszty Windows `C:\a.exe`.
fn z_dyskiem(sciezka: &str) -> Option<String> {
    ('A'..='Z').find_map(|d| {
        let mut b = [0u16; 512];
        let n = unsafe { QueryDosDeviceW(&HSTRING::from(format!("{d}:")), Some(&mut b)) } as usize;
        let urzadzenie = String::from_utf16_lossy(&b[..n]);
        let urzadzenie = urzadzenie.split('\0').next().filter(|u| !u.is_empty())?;
        Some(format!("{d}:{}", sciezka.strip_prefix(urzadzenie).filter(|r| r.starts_with('\\'))?))
    })
}
/// Edytory znaczą niezapisany plik gwiazdką albo kropką przy tytule okna.
pub fn niezapisane(sciezka: &str) -> bool {
    // Tytuł karty w przeglądarce wymyśla strona, nie program.
    !przegladarka(sciezka)
        && okna_programu(sciezka).into_iter().any(|h| {
            let mut b = [0u16; 512];
            let n = unsafe { GetWindowTextW(h, &mut b) } as usize;
            znak_niezapisania(&String::from_utf16_lossy(&b[..n]))
        })
}
fn znak_niezapisania(tytul: &str) -> bool {
    let t = tytul.trim().to_lowercase();
    // Sama kropka „•” na początku to w Discordzie nieprzeczytana wiadomość.
    t.starts_with(['*', '●']) || t.ends_with('*') || ["* - ", "* – ", "* — ", " • - ", "[*]", "(unsaved)", "niezapisan"].iter().any(|z| t.contains(z))
}
/// Nazwa, pod którą zna go człowiek, np. „Google Chrome”; bez opisu w pliku sama nazwa pliku.
pub fn nazwa(sciezka: &str) -> String {
    let z_pliku = || unsafe {
        let p = HSTRING::from(z_dyskiem(sciezka)?);
        let n = GetFileVersionInfoSizeW(&p, None);
        let mut b = vec![0u8; n as usize];
        GetFileVersionInfoW(&p, None, n, b.as_mut_ptr() as *mut c_void).ok()?;
        let (mut w, mut ile) = (std::ptr::null_mut(), 0);
        VerQueryValueW(b.as_ptr() as *const c_void, w!(r"\VarFileInfo\Translation"), &mut w, &mut ile).as_bool().then_some(())?;
        let jezyk = (ile >= 4).then(|| (*(w as *const u16), *(w as *const u16).add(1)))?;
        let pole = HSTRING::from(format!(r"\StringFileInfo\{:04x}{:04x}\FileDescription", jezyk.0, jezyk.1));
        VerQueryValueW(b.as_ptr() as *const c_void, &pole, &mut w, &mut ile).as_bool().then_some(())?;
        PCWSTR(w as *const u16).to_string().ok()
    };
    let t = z_pliku().map(|t| t.trim().to_string()).filter(|t| (2..=32).contains(&t.chars().count()));
    t.unwrap_or_else(|| plik(sciezka).trim_end_matches(".exe").into())
}

// ---------- Gry ----------
/// Gry, które rozpoznał sam Windows (Game Bar), bez liter dysków.
pub fn znane_gry() -> Vec<String> {
    let mut v = vec![];
    unsafe {
        let mut k = HKEY::default();
        if RegOpenKeyExW(HKEY_CURRENT_USER, w!(r"System\GameConfigStore\Children"), None, KEY_READ, &mut k).is_err() {
            return v;
        }
        let mut b = [0u16; 128];
        for i in 0.. {
            let mut n = b.len() as u32;
            if RegEnumKeyExW(k, i, Some(PWSTR(b.as_mut_ptr())), &mut n, None, None, None, None).is_err() {
                break;
            }
            let (mut s, mut n) = ([0u16; 1024], 2048);
            if RegGetValueW(k, PCWSTR(b.as_ptr()), w!("MatchedExeFullPath"), RRF_RT_REG_SZ, None, Some(s.as_mut_ptr() as *mut c_void), Some(&mut n)).is_ok() {
                v.push(bez_dysku(String::from_utf16_lossy(&s[..n as usize / 2]).trim_end_matches('\0')));
            }
        }
        let _ = RegCloseKey(k);
    }
    v
}
/// Leży tam, gdzie sklepy z grami trzymają gry, albo zna ją Windows.
pub fn to_gra(sciezka: &str, znane: &[String]) -> bool {
    let s = bez_dysku(sciezka);
    // Okno logowania i poczekalnia to jeszcze nie gra.
    if s.contains(r"\riot client\") || s.contains("leagueclient") {
        return false;
    }
    znane.contains(&s) || [r"\steamapps\common\", r"\xboxgames\", r"\gog galaxy\games\", r"\gog games\", r"\ea games\", r"\origin games\", r"\ubisoft game launcher\games\", r"\riot games\", r"\roblox\versions\"].iter().any(|f| s.contains(f)) || s.contains(r"\epic games\") && !s.contains(r"\launcher\") || proba() && s.contains("udawana_gra")
}

// ---------- Ekran, zasilanie i start ----------
#[derive(Clone, PartialEq, Debug)]
pub struct Ekran {
    urzadzenie: HSTRING,
    pub teraz: u32,
    /// Najwyższe odświeżanie przy tej samej rozdzielczości.
    pub umie: u32,
}
pub fn ekrany() -> Vec<Ekran> {
    if proba() {
        return vec![Ekran { urzadzenie: HSTRING::from("udawany"), teraz: 60, umie: 165 }];
    }
    let mut v = vec![];
    for i in 0.. {
        let mut d = DISPLAY_DEVICEW { cb: size_of::<DISPLAY_DEVICEW>() as u32, ..Default::default() };
        if !unsafe { EnumDisplayDevicesW(None, i, &mut d, 0) }.as_bool() {
            break;
        }
        let nazwa = PCWSTR(d.DeviceName.as_ptr());
        let tryb = |nr| {
            let mut m = DEVMODEW { dmSize: size_of::<DEVMODEW>() as u16, ..Default::default() };
            unsafe { EnumDisplaySettingsW(nazwa, nr, &mut m) }.as_bool().then_some(m)
        };
        let Some(t) = tryb(ENUM_CURRENT_SETTINGS).filter(|_| d.StateFlags.contains(DISPLAY_DEVICE_ATTACHED_TO_DESKTOP)) else { continue };
        let umie = (0..).map_while(|n| tryb(ENUM_DISPLAY_SETTINGS_MODE(n))).filter(|m| (m.dmPelsWidth, m.dmPelsHeight, m.dmBitsPerPel) == (t.dmPelsWidth, t.dmPelsHeight, t.dmBitsPerPel)).map(|m| m.dmDisplayFrequency).max().unwrap_or(0);
        v.push(Ekran { urzadzenie: HSTRING::from_wide(unsafe { nazwa.as_wide() }), teraz: t.dmDisplayFrequency, umie });
    }
    v
}
/// Wyższe odświeżanie na próbę. Bez `zostaw` ekran wraca do tego, co ma zapisane Windows, także gdy program się wyłączy.
pub struct ProbaEkranu(pub Ekran);
impl ProbaEkranu {
    pub fn nowa(e: Ekran) -> Option<Self> {
        // CDS_FULLSCREEN = zmiana tymczasowa: Windows sam ją cofa, gdy program zniknie.
        ustaw_ekran(&e, CDS_FULLSCREEN).then_some(ProbaEkranu(e))
    }
    /// `true` = Windows zapamiętał nowe odświeżanie.
    pub fn zostaw(self) -> bool {
        // Nieudany zapis cofa próbę przy zwolnieniu, więc ekran i Windows zawsze mówią to samo.
        let ok = ustaw_ekran(&self.0, CDS_UPDATEREGISTRY);
        if ok {
            std::mem::forget(self);
        }
        ok
    }
}
impl Drop for ProbaEkranu {
    fn drop(&mut self) {
        if !proba() {
            unsafe { ChangeDisplaySettingsExW(&self.0.urzadzenie, None, None, CDS_TYPE(0), None) };
        }
    }
}
fn ustaw_ekran(e: &Ekran, jak: CDS_TYPE) -> bool {
    if proba() {
        return true;
    }
    let mut m = DEVMODEW { dmSize: size_of::<DEVMODEW>() as u16, ..Default::default() };
    unsafe {
        if !EnumDisplaySettingsW(&e.urzadzenie, ENUM_CURRENT_SETTINGS, &mut m).as_bool() {
            return false;
        }
        m.dmDisplayFrequency = e.umie;
        m.dmFields = DM_PELSWIDTH | DM_PELSHEIGHT | DM_BITSPERPEL | DM_DISPLAYFREQUENCY;
        [CDS_TEST, jak].into_iter().all(|f| ChangeDisplaySettingsExW(&e.urzadzenie, Some(&m), None, f, None) == DISP_CHANGE_SUCCESSFUL)
    }
}

/// Tryb zasilania nastawiony na oszczędzanie.
pub fn oszczedza_prad() -> bool {
    static TRYB: AtomicI32 = AtomicI32::new(-1);
    unsafe extern "system" fn wiesc(m: EFFECTIVE_POWER_MODE, _: *const c_void) {
        TRYB.store(m.0, Relaxed);
    }
    TRYB.store(-1, Relaxed);
    let mut h = std::ptr::null_mut();
    unsafe {
        if PowerRegisterForEffectivePowerModeNotifications(EFFECTIVE_POWER_MODE_V1, Some(wiesc), None, &mut h).is_err() {
            return false;
        }
        for _ in 0..20 {
            if TRYB.load(Relaxed) >= 0 {
                break;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        let _ = PowerUnregisterFromEffectivePowerModeNotifications(h);
    }
    [EffectivePowerModeBatterySaver.0, EffectivePowerModeBetterBattery.0].contains(&TRYB.load(Relaxed))
}

/// Ile programów (poza PulPetem) włącza się razem z Windowsem.
pub fn na_starcie() -> usize {
    let nazwy = |skad: HKEY, klucz: PCWSTR, z_danymi: bool| unsafe {
        let (mut k, mut v) = (HKEY::default(), vec![]);
        if RegOpenKeyExW(skad, klucz, None, KEY_READ | KEY_WOW64_64KEY, &mut k).is_err() {
            return v;
        }
        for i in 0.. {
            let (mut n, mut d) = ([0u16; 512], [0u8; 16]);
            let (mut ile, mut bajtow) = (n.len() as u32, d.len() as u32);
            let r = RegEnumValueW(k, i, Some(PWSTR(n.as_mut_ptr())), &mut ile, None, None, z_danymi.then_some(d.as_mut_ptr()), z_danymi.then_some(&mut bajtow as *mut u32));
            if r.is_err() {
                break;
            }
            v.push((String::from_utf16_lossy(&n[..ile as usize]).to_lowercase(), d[0]));
        }
        let _ = RegCloseKey(k);
        v
    };
    let run = w!(r"Software\Microsoft\Windows\CurrentVersion\Run");
    let zgody = w!(r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run");
    [(HKEY_CURRENT_USER, run, zgody), (HKEY_LOCAL_MACHINE, run, zgody), (HKEY_LOCAL_MACHINE, w!(r"Software\WOW6432Node\Microsoft\Windows\CurrentVersion\Run"), w!(r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run32"))]
        .into_iter()
        .map(|(skad, wpisy, zgody)| {
            let zgody = nazwy(skad, zgody, true);
            // Nieparzysty pierwszy bajt = wyłączony w Menedżerze zadań.
            nazwy(skad, wpisy, false).iter().filter(|w| w.0 != "pulpet" && zgody.iter().find(|z| z.0 == w.0).is_none_or(|z| z.1 & 1 == 0)).count()
        })
        .sum()
}
/// Strona Ustawień Windows; zmienia w niej człowiek, nie my.
pub fn otworz_ustawienia(strona: &str) {
    if !proba() {
        unsafe { windows::Win32::UI::Shell::ShellExecuteW(None, w!("open"), &HSTRING::from(strona), None, None, SW_SHOWNORMAL) };
    }
}

// ---------- Rzadki pomiar w tle ----------
/// Ostatni pomiar i programy, które można by zamknąć, gdy jest ciężko.
#[derive(Clone, Default)]
pub struct Puls {
    pub nr: u32,
    pub pomiar: Pomiar,
    pub kandydaci: Vec<Kandydat>,
}
static PULS: Mutex<Option<Puls>> = Mutex::new(None);
/// Co tyle sekund jeden pomiar; 0 = wcale.
static CO_ILE: AtomicU32 = AtomicU32::new(0);

pub fn puls(co_ile: u32) -> Option<Puls> {
    CO_ILE.store(co_ile, Relaxed);
    PULS.lock().ok()?.clone().filter(|_| co_ile > 0)
}
pub fn pilnuj() {
    let _ = std::thread::Builder::new().name("komputer".into()).spawn(|| {
        let _ = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
        let (mut m, mut nr) = (None::<Miernik>, 0);
        loop {
            std::thread::sleep(Duration::from_secs(if proba() { 1 } else { 5 }));
            let co_ile = CO_ILE.load(Relaxed);
            let chce = co_ile > 0;
            if chce && !proba() && m.as_ref().is_some_and(|m| m.przed.0.elapsed().as_secs_f32() < co_ile as f32 - 1.0) {
                continue;
            }
            let nowy = m.as_mut().filter(|_| chce).map(|m| {
                let pomiar = m.zmierz();
                nr += 1;
                Puls { nr, kandydaci: if pomiar.ciezko() { do_zamkniecia(&pomiar) } else { vec![] }, pomiar }
            });
            m = if chce { m.or_else(|| Some(Miernik::nowy())) } else { None };
            if let Ok(mut p) = PULS.lock() {
                *p = nowy;
            }
        }
    });
}

// ---------- Kiedy jest ciężko ----------
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Czego {
    Pamieci,
    Procesora,
    Karty,
    Dysku,
}
use Czego::*;
impl Pomiar {
    /// Ile z tego jest zajęte, w procentach.
    pub fn zajete(&self, co: Czego) -> f32 {
        match co {
            Pamieci => self.pamiec.0 / self.pamiec.1.max(0.1) * 100.0,
            Procesora => self.procesor,
            Karty => self.karta.unwrap_or(0.0),
            Dysku => self.dysk.unwrap_or(0.0),
        }
    }
    /// Od tego progu człowiek zaczyna to czuć.
    pub fn brakuje(&self, co: Czego) -> bool {
        // Przy dużej pamięci 85% to wciąż mnóstwo wolnego miejsca.
        self.zajete(co) >= if co == Procesora { 70.0 } else { 85.0 } && (co != Pamieci || self.pamiec.1 - self.pamiec.0 < 4.0)
    }
    pub fn ciezko(&self) -> bool {
        [Pamieci, Procesora, Karty, Dysku].into_iter().any(|c| self.brakuje(c))
    }
}
impl Pomiar {
    /// Od ilu program naprawdę się liczy.
    fn warto(&self, co: Czego) -> f32 {
        match co {
            Pamieci => (self.pamiec.1 * 0.08).clamp(0.7, 2.0),
            Procesora | Karty => 15.0,
            // Wolny dysk zapycha już parę megabajtów na sekundę, więc liczy się udział w całym ruchu.
            Dysku => (self.programy.iter().map(|p| p.dysk).sum::<f32>() * 0.3).max(0.5),
        }
    }
}
impl Program {
    fn bierze(&self, co: Czego) -> f32 {
        match co {
            Pamieci => self.pamiec_gb,
            Procesora => self.procesor,
            Karty => self.karta,
            Dysku => self.dysk,
        }
    }
    pub fn ile(&self, co: Czego) -> String {
        match co {
            Pamieci => format!("{} GB", crate::jezyk::ulamek(self.pamiec_gb)),
            Dysku => crate::jezyk::tf("{1} MB na sekundę", &[&format!("{:.0}", self.dysk.max(1.0))]),
            _ => format!("{:.0}%", self.bierze(co)),
        }
    }
    /// To samo ze słowem, o co chodzi: „6,0 GB pamięci”.
    pub fn ile_czego(&self, co: Czego) -> String {
        let wzor = match co {
            Pamieci => "{1} pamięci",
            Procesora => "{1} procesora",
            Karty => "{1} karty graficznej",
            Dysku => "{1} na dysku",
        };
        crate::jezyk::tf(wzor, &[&self.ile(co)])
    }
}
/// Najwyżej dwa programy, których zamknięcie naprawdę coś zwolni, i czego jest przez nie za mało.
pub fn kogo_zamknac(p: &Pomiar, kandydaci: &[Kandydat]) -> Vec<(Kandydat, Czego)> {
    let mut v: Vec<(Kandydat, Czego)> = vec![];
    for co in [Pamieci, Procesora, Karty, Dysku].into_iter().filter(|c| p.brakuje(*c)) {
        // Przeglądarki, w której ktoś teraz siedzi, nie proponuje: wystarczy zamknąć zbędne karty i mówi o tym `winny`.
        let chetni = kandydaci.iter().filter(|k| k.program.bierze(co) >= p.warto(co) && !(k.na_wierzchu && przegladarka(&k.sciezka)) && !v.iter().any(|x| x.0.sciezka == k.sciezka));
        // Ten, w którym ktoś teraz pracuje, dopiero gdy nie ma innego.
        if let Some(k) = chetni.max_by(|a, b| b.na_wierzchu.cmp(&a.na_wierzchu).then(a.program.bierze(co).total_cmp(&b.program.bierze(co)))) {
            v.push((k.clone(), co));
        }
    }
    v.truncate(2);
    v
}

/// Dlaczego o największego nie pyta, tylko o nim mówi.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Czemu {
    Karty,
    Dzwiek,
    Windows,
    Zostaw,
    /// Nikt nie bierze dużo, ale razem jest ciasno.
    Wiele,
    /// Męczył w czasie gry, a teraz ktoś z niego korzysta.
    PoGrze,
}
#[derive(Clone, Debug)]
pub struct Winny {
    pub nazwa: String,
    pub ile: String,
    pub czemu: Czemu,
}
/// Czego brakuje i kto bierze tego najwięcej, jeśli to nie ten, o którego i tak zapyta.
fn niezapytani<'a>(p: &'a Pomiar, pytam: &[(Kandydat, Czego)]) -> Vec<(Czego, &'a Program)> {
    let mut v: Vec<(Czego, &Program)> = vec![];
    for co in [Pamieci, Procesora, Karty, Dysku].into_iter().filter(|c| p.brakuje(*c)) {
        // Ścisk w pamięci to skutek, a nie program.
        let licza_sie = p.programy.iter().filter(|q| q.exe != "memory compression" && (!proba() || q.exe.contains("udawan")));
        let kto = licza_sie.filter(|q| q.bierze(co) >= p.warto(co)).max_by(|a, b| a.bierze(co).total_cmp(&b.bierze(co)));
        v.extend(kto.filter(|k| !pytam.iter().any(|x| x.0.program.exe == k.exe) && !v.iter().any(|x| x.1.exe == k.exe)).map(|k| (co, k)));
    }
    v
}
/// Najwięksi, których nie zaproponuje do zamknięcia; bez nich „w porządku” byłoby nieprawdą.
pub fn winni(p: &Pomiar, pytam: &[(Kandydat, Czego)]) -> Vec<Winny> {
    let mut v: Vec<Winny> = niezapytani(p, pytam).into_iter().map(|(co, kto)| winny(co, kto)).collect();
    // Windows to wiele procesów, ale mówi o nim raz.
    v.dedup_by(|b, a| a.nazwa == b.nazwa);
    v.truncate(2);
    if v.is_empty() && pytam.is_empty() && p.ciezko() { vec![Winny { nazwa: String::new(), ile: String::new(), czemu: Czemu::Wiele }] } else { v }
}
fn winny(co: Czego, kto: &Program) -> Winny {
    let s = kto.pidy.iter().find_map(|pid| sciezka(*pid).filter(|s| plik(s) == kto.exe));
    let czemu = match &s {
        _ if ["system", "registry", "secure system"].contains(&kto.exe.as_str()) => Czemu::Windows,
        // W wierszu poleceń działa zwykle czyjś skrypt.
        Some(s) if bez_dysku(s).starts_with(r"\windows\") && !["cmd.exe", "powershell.exe"].contains(&kto.exe.as_str()) => Czemu::Windows,
        // Dysku nie męczą otwarte strony, tylko raczej pobieranie.
        Some(s) if przegladarka(s) && co != Dysku => Czemu::Karty,
        _ if z_dzwiekiem().iter().any(|pid| kto.pidy.contains(pid)) => Czemu::Dzwiek,
        _ => Czemu::Zostaw,
    };
    let nazwa = if czemu == Czemu::Windows { "Windows".into() } else { s.map_or_else(|| kto.exe.trim_end_matches(".exe").into(), |s| nazwa(&s)) };
    Winny { nazwa, ile: kto.ile_czego(co), czemu }
}

#[cfg(test)]
mod testy {
    use super::*;
    fn proces(exe: &str, czas: i64, pamiec: i64) -> Proces {
        Proces { exe: exe.into(), czas, bajty: 0, pamiec, rodzic: 0, start: 0 }
    }
    fn kandydat(exe: &str, pamiec_gb: f32, procesor: f32, na_wierzchu: bool) -> Kandydat {
        Kandydat { program: Program { exe: exe.into(), pamiec_gb, procesor, ..Default::default() }, sciezka: format!(r"\Device\HarddiskVolume3\{exe}"), na_wierzchu }
    }
    #[test]
    fn liczy_obciazenie_z_dwoch_odczytow() {
        // Dwie sekundy na czterech rdzeniach to 8e7 jednostek; bezczynność zabrała połowę, a program „a” jedną czwartą.
        let przed = HashMap::from([(0, proces("", 0, 0)), (5, proces("a.exe", 100, 0)), (6, proces("a.exe", 0, 0)), (7, proces("stary.exe", 9, 0))]);
        let po = HashMap::from([(0, proces("", 40_000_000, 0)), (5, proces("a.exe", 10_000_100, 1 << 30)), (6, proces("a.exe", 10_000_000, 1 << 29)), (7, proces("nowy.exe", 70_000_000, 0))]);
        let karta = [("pid_5_luid_0x0_0xAB_phys_0_eng_0_engtype_3D", 30.0), ("pid_7_luid_0x0_0xAB_phys_0_eng_0_engtype_3D", 40.0), ("pid_5_luid_0x0_0xAB_phys_0_eng_1_engtype_3D", 20.0)].map(|(n, i)| silnik_karty(n, i).unwrap());
        let p = policz(&przed, &po, 2.0, 4, &karta);
        let a = p.programy.iter().find(|q| q.exe == "a.exe").unwrap();
        assert!((p.procesor - 50.0).abs() < 0.1 && (a.procesor - 25.0).abs() < 0.1 && (a.pamiec_gb - 1.5).abs() < 0.01, "{p:?}");
        assert_eq!((p.karta, a.karta), (Some(70.0), 50.0));
        // Pod starym numerem jest już inny program, więc jego czasu nie znamy.
        assert_eq!(p.programy.iter().find(|q| q.exe == "nowy.exe").unwrap().procesor, 0.0);
    }
    #[test]
    fn nie_rusza_systemu_ochrony_i_gier() {
        let gry = vec![bez_dysku(r"D:\Gry\Moja\gra.exe")];
        for zle in [
            r"Windows\explorer.exe", r"Windows\System32\cmd.exe", r"Program Files\Riot Vanguard\vgtray.exe", r"Program Files\Windows Defender\MsMpEng.exe", r"Program Files\EasyAntiCheat\x.exe",
            r"Program Files\WindowsApps\Microsoft.WindowsTerminal_1.2\WindowsTerminal.exe", r"Users\x\Downloads\ProgramSetup.exe", r"Gry\Moja\gra.exe", r"SteamLibrary\steamapps\common\Gra\g.exe",
            r"Riot Games\Riot Client\RiotClientServices.exe", r"Program Files\obs-studio\bin\64bit\obs64.exe", r"Users\x\Desktop\PulPet.exe",
            r"Riot Games\League of Legends\Game\League of Legends.exe", r"Riot Games\VALORANT\live\ShooterGame\Binaries\Win64\VALORANT-Win64-Shipping.exe", r"GOG Games\Gra\g.exe", r"Program Files\Java\bin\javaw.exe",
            r"Users\x\AppData\Local\Programs\Microsoft VS Code\Code.exe", r"Program Files\KeePassXC\KeePassXC.exe", r"Program Files\Python312\python.exe", r"Program Files (x86)\TeamViewer\TeamViewer.exe",
        ] {
            assert!(!wolno_zamknac(&format!(r"\Device\HarddiskVolume3\{zle}"), &gry), "{zle}");
        }
        for dobre in [r"Program Files\Google\Chrome\Application\chrome.exe", r"Users\x\AppData\Local\Discord\app-1.0.9\Discord.exe", r"Program Files\Adobe\Photoshop\Photoshop.exe", r"Program Files\WindowsApps\SpotifyAB.SpotifyMusic_1\Spotify.exe"] {
            assert!(wolno_zamknac(&format!(r"\Device\HarddiskVolume3\{dobre}"), &gry), "{dobre}");
        }
        for lobby in [r"C:\Riot Games\League of Legends\LeagueClientUx.exe", r"C:\Riot Games\Riot Client\RiotClientServices.exe"] {
            assert!(!to_gra(lobby, &gry) && !wolno_zamknac(lobby, &gry), "{lobby}");
        }
        assert!(to_gra(r"\Device\HarddiskVolume5\Gry\Moja\gra.exe", &gry) && !to_gra(r"C:\Program Files\Epic Games\Launcher\Portal\EpicGamesLauncher.exe", &gry));
    }
    #[test]
    fn rozmowa_w_osobnym_procesie_tez_sie_liczy() {
        let proces = |rodzic| Proces { rodzic, ..proces("a.exe", 0, 0) };
        // Drugi raz ten sam numer to pętla po starym, dawno zamkniętym rodzicu.
        let p = HashMap::from([(10, proces(4)), (20, proces(10)), (30, proces(31)), (31, proces(30))]);
        assert_eq!(z_rodzicami(vec![20], &p), [20, 10, 4]);
        assert_eq!(z_rodzicami(vec![30], &p).len(), 5);
        assert!(z_rodzicami(vec![], &p).is_empty());
    }
    #[test]
    fn proponuje_tylko_to_co_cos_zwolni() {
        let k = [kandydat("duzy.exe", 6.0, 2.0, true), kandydat("sredni.exe", 2.0, 40.0, false), kandydat("maly.exe", 0.2, 1.0, false)];
        let p = |pamiec, procesor| Pomiar { pamiec: (pamiec, 16.0), procesor, ..Default::default() };
        let kto = |p: &Pomiar| kogo_zamknac(p, &k).into_iter().map(|(k, c)| (k.program.exe, c)).collect::<Vec<_>>();
        assert!(kto(&p(8.0, 30.0)).is_empty(), "gdy nic nie brakuje, nie pyta");
        // Najpierw ten, w którym nikt nie pracuje, a drugi raz o to samo nie pyta.
        assert_eq!(kto(&p(15.0, 90.0)), [("sredni.exe".into(), Pamieci)]);
        let sam = kogo_zamknac(&p(15.0, 30.0), &k[..1]);
        assert_eq!(sam[0].0.program.ile(Pamieci), "6,0 GB");
        assert!(kogo_zamknac(&p(15.9, 99.0), &k[2..]).is_empty(), "mały nic nie da");
    }
    #[test]
    fn duza_pamiec_nie_alarmuje_za_wczesnie() {
        let brak = |zajete, razem| Pomiar { pamiec: (zajete, razem), ..Default::default() }.brakuje(Pamieci);
        assert!(brak(7.0, 8.0) && brak(14.0, 16.0) && brak(61.0, 64.0));
        assert!(!brak(6.0, 8.0) && !brak(55.0, 64.0) && !brak(28.0, 32.0 + 0.1));
    }
    #[test]
    fn zapchany_dysk_nie_chowa_sie_za_wolnym() {
        let d = [("0 D:".to_string(), 99.0), ("1 C: E:".to_string(), 2.0), ("_Total".to_string(), 50.0)];
        assert_eq!((zajety_dysk(&d, "C:"), zajety_dysk(&d, "F:")), (Some(98.0), None));
        // Trzy megabajty na sekundę wystarczą, gdy to prawie cały ruch na zapchanym dysku.
        let mut k = kandydat("wolny.exe", 0.1, 0.0, false);
        k.program.dysk = 3.0;
        let p = Pomiar { pamiec: (4.0, 16.0), dysk: Some(98.0), programy: vec![k.program.clone(), Program { exe: "inny.exe".into(), dysk: 1.0, ..Default::default() }], ..Default::default() };
        assert_eq!(kogo_zamknac(&p, &[k])[0].1, Dysku);
    }
    #[test]
    fn strony_licza_sie_programowi_ktory_je_pokazuje() {
        let p = |exe, gb: i64, rodzic, start| Proces { rodzic, start, ..proces(exe, 0, gb << 30) };
        let po = HashMap::from([(1, p("teams.exe", 1, 0, 10)), (2, p("msedgewebview2.exe", 1, 1, 20)), (3, p("msedgewebview2.exe", 2, 2, 30)), (4, p("nowy.exe", 1, 0, 90)), (5, p("msedgewebview2.exe", 1, 4, 50))]);
        let w = policz(&HashMap::new(), &po, 1.0, 1, &[(3, "x".into(), 30.0)]);
        let ile = |exe: &str| w.programy.iter().find(|q| q.exe == exe).map(|q| (q.pamiec_gb, q.karta, q.pidy.len()));
        assert_eq!(ile("teams.exe"), Some((4.0, 30.0, 3)));
        // Pod numerem rodzica jest już ktoś młodszy.
        assert_eq!((ile("nowy.exe"), ile("msedgewebview2.exe")), (Some((1.0, 0.0, 1)), Some((1.0, 0.0, 1))));
    }
    #[test]
    fn mowi_o_najwiekszym_gdy_o_niego_nie_pyta() {
        let k = [kandydat("chrome.exe", 6.0, 0.0, true), kandydat("sredni.exe", 2.0, 0.0, false)];
        let p = |v: &[&Kandydat]| Pomiar { pamiec: (15.0, 16.0), programy: v.iter().map(|k| k.program.clone()).collect(), ..Default::default() };
        // Pyta o program w tle, ale nie udaje, że to on bierze najwięcej.
        let duzo = p(&[&k[0], &k[1]]);
        let pytam = kogo_zamknac(&duzo, &k);
        assert_eq!(pytam.iter().map(|x| x.0.program.exe.as_str()).collect::<Vec<_>>(), ["sredni.exe"]);
        let kogo = |p: &Pomiar, pytam: &[_]| niezapytani(p, pytam).into_iter().map(|x| x.1.exe.clone()).collect::<Vec<_>>();
        assert_eq!(kogo(&duzo, &pytam), ["chrome.exe"]);
        // Przeglądarki, w której ktoś siedzi, nie zamyka nawet, gdy jest jedyna.
        assert!(kogo_zamknac(&p(&[&k[0]]), &k[..1]).is_empty());
        assert!(winni(&p(&[&k[1]]), &pytam).is_empty(), "o największego już pyta");
        assert_eq!(winni(&p(&[]), &[])[0].czemu, Czemu::Wiele, "same drobiazgi");
        // Pamięć zajmują drobiazgi, ale procesor ma jednego winnego i to jego trzeba nazwać.
        let oba = Pomiar { procesor: 95.0, programy: vec![Program { exe: "antywirus.exe".into(), procesor: 60.0, ..Default::default() }], ..p(&[]) };
        assert_eq!((kogo(&oba, &[]), winni(&oba, &[]).len()), (vec!["antywirus.exe".to_string()], 1));
        let windows = Pomiar { procesor: 95.0, programy: vec![Program { exe: "registry".into(), pamiec_gb: 5.0, ..Default::default() }, Program { exe: "system".into(), procesor: 60.0, ..Default::default() }], ..p(&[]) };
        assert_eq!((kogo(&windows, &[]).len(), winni(&windows, &[]).len()), (2, 1), "o Windowsie mówi raz");
        let ogromny = Pomiar { pamiec: (62.0, 64.0), ..duzo.clone() };
        assert_eq!(kogo_zamknac(&ogromny, &k).len(), 1, "dwa gigabajty liczą się i w dużym komputerze");
        assert!(winni(&Pomiar { pamiec: (4.0, 16.0), ..duzo }, &[]).is_empty(), "niczego nie brakuje");
    }
    #[test]
    fn poznaje_niezapisany_plik() {
        for t in ["*Bez tytułu — Notatnik", "● main.rs - projekt - Visual Studio Code", "plakat.psd @ 100% (RGB/8) *", "praca.docx* - Edytor", "notes.txt • - Sublime Text", "scena.blend (Unsaved) - Blender"] {
            assert!(znak_niezapisania(t), "{t}");
        }
        for t in ["• Discord | #ogólny", "Notatnik", "plakat.psd @ 100% (RGB/8)", "Muzyka • Odtwarzacz", ""] {
            assert!(!znak_niezapisania(t), "{t}");
        }
    }
    #[test]
    fn czyta_nazwe_z_pliku_programu() {
        let mut b = [0u16; 512];
        let n = unsafe { QueryDosDeviceW(w!("C:"), Some(&mut b)) } as usize;
        let c = String::from_utf16_lossy(&b[..n]).split('\0').next().unwrap().to_string();
        let t = nazwa(&format!(r"{c}\Windows\explorer.exe"));
        assert!(t != "explorer" && t.contains(' '), "{t}");
    }
    /// Na prawdziwym Windowsie, samym odczytem i bez nazw: `cargo test --lib odczyt_na_zywo -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn odczyt_na_zywo() {
        let _ = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
        let t = Instant::now();
        let mut m = Miernik::nowy();
        println!("start {:?}", t.elapsed());
        std::thread::sleep(Duration::from_secs(2));
        let t = Instant::now();
        let p = m.zmierz();
        println!("pomiar {:?}: procesor {:.0}%, karta {:?}, dysk {:?}, pamięć {:?}, programów {}", t.elapsed(), p.procesor, p.karta, p.dysk, p.pamiec, p.programy.len());
        let t = Instant::now();
        let k = do_zamkniecia(&p);
        println!("do zamknięcia {} w {:?}, z ładną nazwą {}", k.len(), t.elapsed(), k.iter().filter(|k| nazwa(&k.sciezka).to_lowercase() != k.program.exe.trim_end_matches(".exe")).count());
        // Udaje brak wszystkiego naraz, żeby sprawdzić, czy zawsze ktoś jest nazwany.
        let ciasno = Pomiar { pamiec: (p.pamiec.1 - 1.0, p.pamiec.1), ..p.clone() };
        println!("winny przy ciasnej pamięci: {:?}", winni(&ciasno, &kogo_zamknac(&ciasno, &k)).iter().map(|w| (w.czemu, w.ile.clone(), !w.nazwa.is_empty())).collect::<Vec<_>>());
        println!("ekrany {:?}, oszczędza {}, na starcie {}, gier {}", ekrany().iter().map(|e| (e.teraz, e.umie)).collect::<Vec<_>>(), oszczedza_prad(), na_starcie(), znane_gry().len());
        assert!(p.programy.len() > 10 && p.pamiec.1 > 1.0 && (0.0..=100.0).contains(&p.procesor));
    }
}

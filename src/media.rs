//! Co gra w komputerze: film, stream albo piosenka, jaki ma tytuł i gdzie są uderzenia rytmu.
//! Wszystko dzieje się w pamięci tego komputera: dźwięk i obraz nie są nagrywane i nigdzie nie wychodzą.
//! Tytuł i wykonawcę piosenki wysyła do bazy LRCLIB tylko `slowa.rs`, gdy włączone są „Prawdziwe słowa piosenek”.
//! Z filmów pyta tak wyłącznie o te z YouTube, których tytuł wygląda na piosenkę (`domysl`).
use std::{
    collections::VecDeque,
    sync::{
        Mutex,
        atomic::{AtomicBool, AtomicU8, Ordering::Relaxed},
    },
    time::{Duration, Instant, SystemTime},
};
use windows::{
    Media::{
        Control::{
            GlobalSystemMediaTransportControlsSession as Sesja, GlobalSystemMediaTransportControlsSessionManager as Menedzer,
            GlobalSystemMediaTransportControlsSessionPlaybackStatus as Status,
        },
        MediaPlaybackType,
    },
    Win32::{
        Foundation::{CloseHandle, HWND, LPARAM, POINT, RECT},
        Graphics::Gdi::{
            BI_RGB, BITMAPINFO, BITMAPINFOHEADER, CreateCompatibleDC, CreateDIBSection, DIB_RGB_COLORS, DeleteDC, DeleteObject, GetDC, HALFTONE, ReleaseDC, SRCCOPY,
            SelectObject, SetStretchBltMode, StretchBlt,
        },
        Media::Audio::{Endpoints::IAudioMeterInformation, *},
        System::{
            SystemInformation::GetTickCount,
            Com::{CLSCTX_ALL, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx, CoTaskMemFree},
            Threading::{OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW},
        },
        UI::{Input::KeyboardAndMouse::{GetLastInputInfo, LASTINPUTINFO}, WindowsAndMessaging::*},
    },
    core::{BOOL, Interface, PWSTR},
};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Co {
    Film,
    Muzyka,
}
#[derive(Clone, PartialEq, Debug)]
pub struct Gra {
    pub co: Co,
    /// Puste, gdy program go nie podaje (np. stream na Discordzie).
    pub tytul: String,
    pub wykonawca: String,
    /// Okno, w którym to widać; 0 = nie wiadomo.
    pub okno: isize,
}
/// Tempo i faza uderzeń w tej chwili.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Rytm {
    /// Uderzenia na sekundę.
    pub tempo: f32,
    /// 0 = właśnie jest uderzenie, 0.5 = w połowie drogi do następnego.
    pub faza: f32,
}

#[derive(Clone, Copy)]
struct Puls {
    uderzenie: Instant,
    okres: f32,
}
impl Puls {
    /// Powyżej 150 na minutę liczy co drugie uderzenie i trzyma się wciąż tych samych, inaczej bujanie co chwilę zmieniałoby stronę.
    fn nowy(mut uderzenie: Instant, mut okres: f32, dawny: Option<Puls>) -> Puls {
        if okres < 0.4 {
            if let Some(d) = dawny {
                let faza = uderzenie.saturating_duration_since(d.uderzenie).as_secs_f32() / okres;
                if faza.round() as i32 % 2 == 1 {
                    uderzenie -= Duration::from_secs_f32(okres);
                }
            }
            okres *= 2.0;
        }
        Puls { uderzenie, okres }
    }
}
/// Gdzie jest piosenka. Windows podaje miejsce tylko przy starcie, pauzie i przewinięciu, a między nimi liczy je zegar.
#[derive(Clone, Copy, Debug)]
pub struct Zegar {
    sekunda: f32,
    kiedy: Instant,
    tempo: f32,
    /// Długość nagrania w sekundach.
    pub dlugosc: f32,
}
impl Zegar {
    pub fn teraz(&self) -> f32 {
        self.sekunda + self.kiedy.elapsed().as_secs_f32() * self.tempo
    }
}
/// Miejsce podane `temu` sekund temu, przeliczone na teraz. `None`, gdy program podaje coś, czemu nie można wierzyć.
fn miejsce(sekunda: f32, temu: f32, tempo: f32, dlugosc: f32) -> Option<f32> {
    let t = sekunda + temu.max(0.0) * tempo;
    (temu > -2.0 && (0.0..=4.0).contains(&tempo) && (0.0..=dlugosc + 2.0).contains(&t)).then_some(t)
}
static ZEGAR: Mutex<Option<Zegar>> = Mutex::new(None);
/// Zegar tego, co podaje `teraz`; w czasie pauzy `None`.
pub fn zegar() -> Option<Zegar> {
    *ZEGAR.lock().ok()?
}
static TERAZ: Mutex<(Option<Gra>, Option<Puls>)> = Mutex::new((None, None));
/// Kiedy wątek ostatnio sprawdził, co gra. Zawieszona przeglądarka potrafi zatrzymać go na długo.
static OBIEG: Mutex<Option<Instant>> = Mutex::new(None);
/// Co nas obchodzi: bit 0 filmy, bit 1 muzyka. Przy zerze wątek tylko śpi.
static CHCE: AtomicU8 = AtomicU8::new(0);
/// Kiedy ostatnio było słychać inny program; liczy się tylko, gdy ktoś o to pyta.
static INNI: Mutex<Option<Instant>> = Mutex::new(None);
static CISZA: AtomicBool = AtomicBool::new(false);
/// Czy to na pewno piosenka: tylko wtedy jej tytuł może pójść do bazy słów.
static TO_PIOSENKA: AtomicBool = AtomicBool::new(false);
/// To, co gra, jest filmem z YouTube.
static Z_YOUTUBE: AtomicBool = AtomicBool::new(false);
/// Film „Ktoś - Coś” z YouTube, o którym jeszcze nie wiadomo, czy to piosenka. Rozstrzyga rytm albo to, że baza zna jej słowa.
static DOMYSL: Mutex<Option<Gra>> = Mutex::new(None);
/// Tytuł i kanał, które baza rozpoznała jako piosenkę.
static ZNANA: Mutex<Option<(String, String)>> = Mutex::new(None);
pub fn z_youtube() -> bool {
    Z_YOUTUBE.load(Relaxed)
}
pub fn domysl() -> Option<Gra> {
    DOMYSL.lock().ok()?.clone()
}
pub fn to_piosenka(g: &Gra) {
    if let Ok(mut z) = ZNANA.lock() {
        *z = Some((g.tytul.clone(), g.wykonawca.clone()));
    }
}
pub fn piosenka() -> bool {
    TO_PIOSENKA.load(Relaxed)
}
pub fn pilnuj_ciszy(tak: bool) {
    CISZA.store(tak, Relaxed);
}
/// Czy inny program gra albo ktoś w nim mówi. Krótka przerwa między zdaniami to jeszcze nie koniec rozmowy.
pub fn ktos_gra() -> bool {
    INNI.lock().ok().and_then(|t| *t).is_some_and(|t| t.elapsed().as_secs() < 6)
}

/// Co teraz gra. Przy okazji mówi wątkowi, czego szukać.
pub fn teraz(filmy: bool, muzyka: bool) -> Option<Gra> {
    CHCE.store(filmy as u8 | (muzyka as u8) << 1, Relaxed);
    if OBIEG.lock().ok()?.is_none_or(|t| t.elapsed().as_secs() > 8) {
        return None;
    }
    let g = TERAZ.lock().ok()?.0.clone()?;
    (if g.co == Co::Film { filmy } else { muzyka }).then_some(g)
}
pub fn rytm() -> Option<Rytm> {
    let p = TERAZ.lock().ok()?.1?;
    Some(Rytm { tempo: 1.0 / p.okres, faza: (p.uderzenie.elapsed().as_secs_f32() / p.okres).fract() })
}

// ---------- Film czy piosenka? ----------
#[derive(Clone, Copy, PartialEq, Debug)]
enum Werdykt {
    Muzyka,
    Film,
    /// Tytuł pasuje do obu: rozstrzyga to, czy słychać równy rytm.
    Rytm,
    Pomin,
}
const PIOSENKA: [&str; 29] = [
    "official video", "official hd video", "music video", "lyric", "lyrics", "audio", "visualizer", "visualiser", "teledysk", "tekst",
    "feat", "ft", "prod", "remix", "acoustic", "karaoke", "cover", "soundtrack", "ost", "mv", "nightcore", "slowed", "sped up", "bass boosted", "playlist", "mix", "lofi", "lo fi", "piosenka",
];
const NIE_PIOSENKA: [&str; 26] = [
    "reaction", "reakcja", "podcast", "gameplay", "odc", "odcinek", "episode", "trailer", "teaser", "zwiastun", "review", "recenzja", "tutorial", "poradnik", "how to", "vlog", "shorts", "let s play",
    "wywiad", "interview", "explained", "speedrun", "highlights", "short film", "full movie", "cały film",
];
/// Same małe litery i cyfry, wyrazy oddzielone jedną spacją, spacja na obu końcach.
pub fn slowa(s: &str) -> String {
    let t: String = s.to_lowercase().chars().map(|c| if c.is_alphanumeric() { c } else { ' ' }).collect();
    format!(" {} ", t.split_whitespace().collect::<Vec<_>>().join(" "))
}
/// „Zespół - Utwór (making of)” to film o piosence, a nie ona sama.
pub fn o_piosence(tytul: &str) -> bool {
    let t = slowa(tytul);
    ["making of", "behind the scenes", "lesson", "lekcja", "parodia", "parody", "how to play", "jak zagrać", "tabs", "chords", "akordy", "za kulisami", "analiza"].iter().any(|x| t.contains(&format!(" {x} ")))
}
/// Serwis z muzyką albo kanał wytwórni. Reszta (własne nagranie, podcast w przeglądarce) musi dopiero pokazać wyraźny rytm, zanim zapytamy o jej słowa.
fn wydana(program: &str, wykonawca: &str) -> bool {
    let (p, w) = (program.to_lowercase(), slowa(wykonawca));
    ["spotify", "tidal", "deezer", "applemusic", "youtube-music", "youtubemusic", "ytmdesktop", "soundcloud"].iter().any(|x| p.contains(x)) || w.ends_with(" topic ") || w.trim_end().ends_with("vevo")
}
/// Oficjalne nagranie: tu wystarczy zwykły rytm, byle własny, a nie poprzedniej piosenki.
fn oficjalna(tytul: &str) -> bool {
    let t = slowa(tytul);
    [" official video ", " official music video ", " official hd video ", " official audio ", " official lyric video ", " oficjalny teledysk "].iter().any(|x| t.contains(x))
}
fn rozpoznaj(program: &str, tytul: &str, wykonawca: &str, album: &str, sekundy: f32) -> Werdykt {
    let p = program.to_lowercase();
    let ma = |l: &[&str]| l.iter().any(|x| p.contains(x));
    if ma(&["riot", "steam", "epicgames", "battle.net", "xbox"]) {
        return Werdykt::Pomin;
    }
    let (t, w) = (slowa(tytul), slowa(wykonawca));
    let jest = |l: &[&str]| l.iter().any(|x| t.contains(&format!(" {x} ")));
    // Podcast: mowa miewa swój rytm, więc poznaje go po tytule i długości.
    if ma(&["spotify"]) && (sekundy > 1200.0 || jest(&NIE_PIOSENKA)) {
        return Werdykt::Pomin;
    }
    if ma(&["spotify", "tidal", "deezer", "itunes", "applemusic", "foobar", "winamp", "aimp", "musicbee", "youtube-music", "youtubemusic", "ytmdesktop", "zunemusic", "soundcloud"]) {
        return Werdykt::Muzyka;
    }
    if t.trim().is_empty() || jest(&NIE_PIOSENKA) {
        return Werdykt::Film;
    }
    if !album.trim().is_empty() || w.ends_with(" topic ") || w.trim_end().ends_with("vevo") || jest(&PIOSENKA) {
        return Werdykt::Muzyka;
    }
    let Some(kto) = [" - ", " – ", " — "].iter().find_map(|k| tytul.split_once(k)).map(|x| slowa(x.0)) else { return Werdykt::Film };
    match (60.0..600.0).contains(&sekundy) {
        true if !w.trim().is_empty() && (kto.contains(&w) || w.contains(&kto)) => Werdykt::Muzyka,
        true => Werdykt::Rytm,
        false => Werdykt::Film,
    }
}

// ---------- Rytm ----------
/// Pomiary głośności na sekundę, tyle samo przy każdej częstotliwości karty (od 8 do 192 kHz).
const NA_S: f32 = 94.0;
/// Ile pomiarów pamięta: około ośmiu sekund.
const PAMIEC: usize = 768;
#[derive(Default)]
struct Rytmista {
    hz: f32,
    /// Próbki na jeden pomiar.
    skok: usize,
    dol: [f32; 2],
    suma: [f32; 2],
    n: usize,
    przed: [f32; 2],
    /// Średnia głośność z ostatnich sekund: dzięki niej ciche granie liczy się tak samo jak głośne.
    poziom: [f32; 2],
    /// Ile pomiarów temu ostatnio było cokolwiek słychać.
    cisza: usize,
    /// O ile przybyło głośności w każdym pomiarze; najstarszy z przodu.
    skoki: VecDeque<f32>,
    /// Okres uderzeń w pomiarach; 0 = jeszcze nieznany.
    okres: f32,
    inny: (f32, u8),
    pewnosc: f32,
}
impl Rytmista {
    fn nowy(hz: f32) -> Self {
        Rytmista { hz, skok: ((hz / NA_S).round() as usize).max(1), ..Default::default() }
    }
    fn probka(&mut self, x: f32) {
        // Dwa filtry dolnoprzepustowe z rzędu zostawiają stopę i bas.
        let k = 1.0 - (-std::f32::consts::TAU * 150.0 / self.hz).exp();
        self.dol[0] += (x - self.dol[0]) * k;
        self.dol[1] += (self.dol[0] - self.dol[1]) * k;
        self.suma[0] += self.dol[1] * self.dol[1];
        self.suma[1] += x * x;
        self.n += 1;
        if self.n < self.skok {
            return;
        }
        let mut przybylo = 0.0;
        for (i, waga) in [1.0, 0.5].into_iter().enumerate() {
            let e = self.suma[i] / self.skok as f32;
            self.poziom[i] += (e - self.poziom[i]) * if self.skoki.len() < 60 { 0.1 } else { 0.004 };
            let g = (1.0 + 6.0 * e / self.poziom[i].max(1e-9)).ln();
            przybylo += waga * (g - self.przed[i]).max(0.0);
            self.przed[i] = g;
        }
        self.cisza = if self.suma[1] / self.skok as f32 > 1e-9 { 0 } else { self.cisza + 1 };
        (self.suma, self.n) = ([0.0; 2], 0);
        self.skoki.push_back(przybylo);
        if self.skoki.len() > PAMIEC {
            self.skoki.pop_front();
        }
    }
    /// Szuka okresu, przy którym głośność skacze najrówniej. Zwraca, ile sekund temu było uderzenie i co ile są.
    fn znajdz(&mut self) -> Option<(f32, f32)> {
        let n = self.skoki.len();
        if n < PAMIEC * 2 / 3 {
            return None;
        }
        let srednia = self.skoki.iter().sum::<f32>() / n as f32;
        let s: Vec<f32> = self.skoki.iter().map(|x| x - srednia).collect();
        let na_s = self.hz / self.skok as f32;
        let ile = |l: usize| if l >= n { 0.0 } else { s[l..].iter().zip(&s).map(|(a, b)| a * b).sum::<f32>() / (n - l) as f32 };
        let zero = ile(0);
        if zero < 1e-5 {
            self.pewnosc = 0.0;
            return None;
        }
        let (od, do_) = ((na_s * 60.0 / 176.0) as usize, (na_s * 60.0 / 66.0) as usize);
        let a: Vec<f32> = (0..=do_ * 4 + 2).map(|l| if l + 1 < od { 0.0 } else { ile(l) / zero }).collect();
        // Zgadzać się muszą też wielokrotności okresu: bez czwartej synkopy udawałyby tempo wolniejsze o jedną trzecią.
        // Wagi dobrane na przebiegach głośności prawdziwych piosenek (100, 128 i 174 na minutę). Tempo bliskie 120 wygrywa z dwa razy szybszym i wolniejszym.
        let ocena = |l: usize| {
            let bpm = na_s * 60.0 / l as f32;
            let kolo = |i: usize, r: usize| a[i * l - r..=i * l + r].iter().copied().fold(f32::MIN, f32::max);
            (a[l] + kolo(2, 1) + 0.5 * kolo(3, 1) + kolo(4, 2), (-0.5 * (bpm / 120.0).log2().powi(2)).exp())
        };
        let l = (od..=do_).max_by(|x, y| { let ((a, b), (c, d)) = (ocena(*x), ocena(*y)); (a * b).total_cmp(&(c * d)) })?;
        let (p, q, r) = (a[l - 1], a[l], a[l + 1]);
        let nowy = l as f32 + if (p - 2.0 * q + r).abs() > 1e-6 { (0.5 * (p - r) / (p - 2.0 * q + r)).clamp(-0.5, 0.5) } else { 0.0 };
        self.pewnosc += (a[l].max(ocena(l).0 / 3.5).max(0.0) - self.pewnosc) * 0.4;
        // Jeden dziwny takt nie zmienia tempa; trzy zgodne pomiary tak.
        if self.okres == 0.0 || (nowy / self.okres - 1.0).abs() < 0.04 {
            self.okres = if self.okres == 0.0 { nowy } else { self.okres + (nowy - self.okres) * 0.35 };
            self.inny.1 = 0;
        } else if (nowy / self.inny.0.max(1.0) - 1.0).abs() < 0.04 {
            self.inny.1 += 1;
            if self.inny.1 >= 3 {
                (self.okres, self.inny.1) = (nowy, 0);
            }
        } else {
            self.inny = (nowy, 1);
        }
        let t = self.okres;
        let suma = |f: usize| (0..).map(|i| f as f32 + i as f32 * t).take_while(|x| *x < n as f32 - 1.0).map(|x| s[n - 1 - x.round() as usize] * (1.0 - 0.6 * x / n as f32)).sum::<f32>();
        let f = (0..t as usize).max_by(|x, y| suma(*x).total_cmp(&suma(*y)))?;
        Some((f as f32 / na_s, t / na_s))
    }
}

/// Wszystkie włączone wyjścia dźwięku. Słuchawki dla graczy mają dwa: na grę i na rozmowy, a muzyka nie zawsze gra na domyślnym.
fn wyjscia() -> windows::core::Result<Vec<IMMDevice>> {
    urzadzenia(eRender)
}
fn urzadzenia(kierunek: EDataFlow) -> windows::core::Result<Vec<IMMDevice>> {
    unsafe {
        let e: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
        let l = e.EnumAudioEndpoints(kierunek, DEVICE_STATE_ACTIVE)?;
        (0..l.GetCount()?).map(|i| l.Item(i)).collect()
    }
}
/// Podsłuch tego, co idzie na głośniki.
struct Glosniki {
    klient: IAudioClient,
    dane: IAudioCaptureClient,
    kanaly: usize,
    /// Próbki to liczby zmiennoprzecinkowe, a nie 16-bitowe całkowite.
    zmienne: bool,
    r: Rytmista,
    ostatnie: Instant,
}
impl Glosniki {
    fn otworz() -> windows::core::Result<Self> {
        unsafe {
            let glosno = |d: &IMMDevice| d.Activate::<IAudioMeterInformation>(CLSCTX_ALL, None).and_then(|m| m.GetPeakValue()).unwrap_or(0.0);
            let najglosniejsze = wyjscia()?.into_iter().map(|d| (glosno(&d), d)).max_by(|a, b| a.0.total_cmp(&b.0)).filter(|x| x.0 > 0.0);
            let klient: IAudioClient = najglosniejsze.ok_or_else(windows::core::Error::empty)?.1.Activate(CLSCTX_ALL, None)?;
            let f = klient.GetMixFormat()?;
            let w = *f;
            let wynik = klient.Initialize(AUDCLNT_SHAREMODE_SHARED, AUDCLNT_STREAMFLAGS_LOOPBACK, 10_000_000, 0, f, None);
            CoTaskMemFree(Some(f as *const _));
            wynik?;
            let dane = klient.GetService()?;
            klient.Start()?;
            Ok(Glosniki { klient, dane, kanaly: w.nChannels.max(1) as usize, zmienne: w.wBitsPerSample == 32, r: Rytmista::nowy(w.nSamplesPerSec as f32), ostatnie: Instant::now() })
        }
    }
    /// Zabiera nowe próbki. Błąd = zmieniono słuchawki albo wyłączono kartę.
    fn slucha(&mut self) -> windows::core::Result<()> {
        unsafe {
            while self.dane.GetNextPacketSize()? > 0 {
                let (mut p, mut n, mut flagi) = (std::ptr::null_mut(), 0, 0);
                self.dane.GetBuffer(&mut p, &mut n, &mut flagi, None, None)?;
                let ile = n as usize * self.kanaly;
                let cisza = flagi & AUDCLNT_BUFFERFLAGS_SILENT.0 as u32 != 0 || p.is_null();
                for i in (0..ile).step_by(self.kanaly) {
                    let x = (0..self.kanaly.min(2)).map(|k| if cisza { 0.0 } else if self.zmienne { *(p as *const f32).add(i + k) } else { *(p as *const i16).add(i + k) as f32 / 32768.0 }).sum::<f32>();
                    self.r.probka(x * 0.5);
                }
                self.dane.ReleaseBuffer(n)?;
                self.ostatnie = Instant::now();
            }
        }
        Ok(())
    }
}
impl Drop for Glosniki {
    fn drop(&mut self) {
        let _ = unsafe { self.klient.Stop() };
    }
}

// ---------- Programy bez tytułu: Discord i odtwarzacze filmów ----------
fn nazwa_programu(pid: u32) -> Option<String> {
    unsafe {
        let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
        let (mut b, mut n) = ([0u16; 512], 512);
        let ok = QueryFullProcessImageNameW(h, PROCESS_NAME_WIN32, PWSTR(b.as_mut_ptr()), &mut n).is_ok();
        let _ = CloseHandle(h);
        ok.then(|| String::from_utf16_lossy(&b[..n as usize]).rsplit('\\').next().unwrap_or_default().to_lowercase())
    }
}
/// Każdy program z otwartym dźwiękiem: numer procesu i sesja.
fn sesje(kierunek: EDataFlow, mut co: impl FnMut(u32, &IAudioSessionControl2)) -> windows::core::Result<()> {
    unsafe {
        for d in urzadzenia(kierunek)? {
            // Jedno wadliwe wyjście nie zasłania pozostałych.
            let mut kazda = || {
                let l = d.Activate::<IAudioSessionManager2>(CLSCTX_ALL, None)?.GetSessionEnumerator()?;
                for i in 0..l.GetCount()? {
                    let s = l.GetSession(i)?;
                    if s.GetState()? == AudioSessionStateActive {
                        let s: IAudioSessionControl2 = s.cast()?;
                        co(s.GetProcessId()?, &s);
                    }
                }
                windows::core::Result::Ok(())
            };
            let _ = kazda();
        }
        Ok(())
    }
}
/// Programy, które właśnie wydają dźwięk.
fn slychac() -> windows::core::Result<Vec<String>> {
    let mut wynik = vec![];
    sesje(eRender, |pid, _| wynik.extend(nazwa_programu(pid)))?;
    Ok(wynik)
}
/// Procesy, które właśnie grają albo słuchają mikrofonu.
pub fn uzywa_dzwieku() -> Vec<u32> {
    let mut wynik = vec![];
    for kierunek in [eRender, eCapture] {
        let _ = sesje(kierunek, |pid, _| wynik.push(pid));
    }
    wynik
}
/// Czy słychać cokolwiek poza nami i dźwiękami Windows (te mają numer 0).
fn slychac_innych() -> bool {
    let mut tak = false;
    let _ = sesje(eRender, |pid, s| {
        tak |= pid != 0 && pid != std::process::id() && s.cast::<IAudioMeterInformation>().and_then(|m| unsafe { m.GetPeakValue() }).is_ok_and(|g| g > 0.004);
    });
    tak
}
pub const PRZEGLADARKI: [&str; 7] = ["brave.exe", "chrome.exe", "msedge.exe", "firefox.exe", "opera.exe", "vivaldi.exe", "zen.exe"];
const ODTWARZACZE: [&str; 7] = ["vlc.exe", "mpv.exe", "mpc-hc64.exe", "mpc-hc.exe", "mpc-be64.exe", "potplayermini64.exe", "kodi.exe"];
/// Okno z tytułem filmu na pasku, a jak takiego nie ma, najwyższe okno przeglądarki; bez tytułu: Discord albo odtwarzacz.
fn okno_filmu(tytul: &str) -> isize {
    struct Szukane {
        tytul: String,
        pewne: isize,
        moze: isize,
    }
    unsafe extern "system" fn szukaj(h: HWND, l: LPARAM) -> BOOL {
        unsafe {
            let s = &mut *(l.0 as *mut Szukane);
            let mut r = RECT::default();
            if !IsWindowVisible(h).as_bool() || IsIconic(h).as_bool() || GetWindowRect(h, &mut r).is_err() || r.right - r.left < 300 || r.bottom - r.top < 200 {
                return true.into();
            }
            let mut b = [0u16; 300];
            let n = GetWindowTextW(h, &mut b) as usize;
            if s.tytul.len() > 4 && slowa(&String::from_utf16_lossy(&b[..n])).contains(&s.tytul) {
                s.pewne = h.0 as isize;
                return false.into();
            }
            if s.moze == 0 && n > 0 {
                let mut pid = 0;
                GetWindowThreadProcessId(h, Some(&mut pid));
                let pasuje = nazwa_programu(pid).is_some_and(|p| if s.tytul.trim().is_empty() { p.starts_with("discord") || ODTWARZACZE.contains(&p.as_str()) } else { PRZEGLADARKI.contains(&p.as_str()) });
                if pasuje {
                    s.moze = h.0 as isize;
                }
            }
        }
        true.into()
    }
    let mut s = Szukane { tytul: slowa(tytul), pewne: 0, moze: 0 };
    let _ = unsafe { EnumWindows(Some(szukaj), LPARAM(&mut s as *mut _ as isize)) };
    if s.pewne != 0 { s.pewne } else { s.moze }
}
const MINI: (usize, usize) = (32, 18);
const ZASLONIETY: i16 = -1;
/// Widoczne okno Discorda zmniejszone do 32×18 punktów; wystarczy, żeby poznać, czy coś się w nim rusza. `ZASLONIETY` = leży na nim inne okno.
/// `Err` = właściciel właśnie klika albo przewija w Discordzie, więc ruch nic nie znaczy.
fn miniatura_discorda() -> Result<Vec<i16>, ()> {
    unsafe extern "system" fn szukaj(h: HWND, l: LPARAM) -> BOOL {
        unsafe {
            let (mut r, mut pid) = (RECT::default(), 0);
            if !IsWindowVisible(h).as_bool() || IsIconic(h).as_bool() || GetWindowRect(h, &mut r).is_err() || r.right - r.left < 480 || r.bottom - r.top < 300 {
                return true.into();
            }
            GetWindowThreadProcessId(h, Some(&mut pid));
            let srodek = POINT { x: (r.left + r.right) / 2, y: (r.top + r.bottom) * 2 / 5 + (r.top / 5) };
            if GetAncestor(WindowFromPoint(srodek), GA_ROOT) == h && nazwa_programu(pid).is_some_and(|n| n.starts_with("discord")) {
                *(l.0 as *mut Option<(HWND, RECT)>) = Some((h, r));
                return false.into();
            }
        }
        true.into()
    }
    let mut okno: Option<(HWND, RECT)> = None;
    unsafe {
        let _ = EnumWindows(Some(szukaj), LPARAM(&mut okno as *mut _ as isize));
        let Some((h, r)) = okno else { return Ok(vec![]) };
        let nalezy = |p: POINT| GetAncestor(WindowFromPoint(p), GA_ROOT) == h;
        let (mut mysz, mut ruch) = (POINT::default(), LASTINPUTINFO { cbSize: size_of::<LASTINPUTINFO>() as u32, dwTime: 0 });
        let _ = (GetCursorPos(&mut mysz), GetLastInputInfo(&mut ruch));
        if GetTickCount().wrapping_sub(ruch.dwTime) < 1500 && (GetForegroundWindow() == h || nalezy(mysz)) {
            return Err(());
        }
        // Co czwarty punkt w obie strony wystarczy, żeby wiedzieć, gdzie Discord jest zasłonięty.
        let widac: Vec<bool> = (0..5 * 8).map(|i| nalezy(POINT { x: r.left + (r.right - r.left) * (2 * (i % 8) + 1) / 16, y: r.top + (r.bottom - r.top) * (2 * (i / 8) + 1) / 10 })).collect();
        let ekran = GetDC(None);
        let dc = CreateCompatibleDC(Some(ekran));
        let b = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER { biSize: size_of::<BITMAPINFOHEADER>() as u32, biWidth: MINI.0 as i32, biHeight: -(MINI.1 as i32), biPlanes: 1, biBitCount: 32, biCompression: BI_RGB.0, ..Default::default() },
            ..Default::default()
        };
        let mut p = std::ptr::null_mut();
        let bmp = CreateDIBSection(Some(ekran), &b, DIB_RGB_COLORS, &mut p, None, 0);
        let wynik = bmp.map(|bmp| {
            let stare = SelectObject(dc, bmp.into());
            SetStretchBltMode(dc, HALFTONE);
            let _ = StretchBlt(dc, 0, 0, MINI.0 as i32, MINI.1 as i32, Some(ekran), r.left, r.top, r.right - r.left, r.bottom - r.top, SRCCOPY);
            let v = std::slice::from_raw_parts(p as *const u8, MINI.0 * MINI.1 * 4).chunks(4).enumerate().map(|(i, c)| if widac[i / MINI.0 * 5 / MINI.1 * 8 + i % MINI.0 / 4] { (c[0] as i16 + c[1] as i16 * 2 + c[2] as i16) / 4 } else { ZASLONIETY }).collect();
            SelectObject(dc, stare);
            let _ = DeleteObject(bmp.into());
            v
        });
        let _ = DeleteDC(dc);
        ReleaseDC(None, ekran);
        Ok(wynik.unwrap_or_default())
    }
}
/// Stream to ruszający się obraz: czat i kółka mówiących osób zmieniają tylko drobną część okna.
fn rusza_sie(a: &[i16], b: &[i16]) -> bool {
    let widac: Vec<_> = a.iter().zip(b).filter(|(x, y)| **x != ZASLONIETY && **y != ZASLONIETY).collect();
    a.len() == b.len() && widac.len() * 5 > a.len() * 2 && widac.iter().filter(|(x, y)| x.abs_diff(**y) > 3).count() * 100 > widac.len() * 18
}
#[derive(Default)]
struct Discord {
    mini: Vec<i16>,
    /// Rośnie, gdy obraz się rusza, maleje, gdy stoi; ogląda od 4 w górę.
    punkty: i32,
    oglada: bool,
}
impl Discord {
    fn sprawdz(&mut self, slychac: bool) -> bool {
        self.obraz(if slychac { miniatura_discorda() } else { Ok(vec![]) });
        self.oglada
    }
    fn obraz(&mut self, nowy: Result<Vec<i16>, ()>) {
        match nowy {
            Ok(nowa) => {
                // Pierwszy obraz po przerwie nie ma z czym się porównać, więc niczego nie zmienia.
                if !self.mini.is_empty() || nowa.is_empty() {
                    self.licz(rusza_sie(&self.mini, &nowa));
                }
                self.mini = nowa;
            }
            // Po przewinięciu porównuje dopiero dwa następne obrazy.
            Err(()) => self.mini.clear(),
        }
    }
    fn licz(&mut self, ruch: bool) {
        self.punkty = (self.punkty + if ruch { 1 } else { -1 }).clamp(0, 8);
        self.oglada = if self.oglada { self.punkty > 0 } else { self.punkty >= 5 };
    }
}

// ---------- Wątek ----------
/// Czy któreś okno pokazuje ten film na YouTube: Windows podaje sam tytuł, bez strony. W pasku okna jest „Tytuł - YouTube - Brave”.
/// `Some(false)`: widać okno z tym tytułem, ale z innej strony; `None`: nie widać żadnego.
fn w_oknie_youtube(tytul: &str) -> Option<bool> {
    unsafe extern "system" fn zbierz(h: HWND, l: LPARAM) -> BOOL {
        let mut b = [0u16; 512];
        unsafe {
            let n = if IsWindowVisible(h).as_bool() { GetWindowTextW(h, &mut b) as usize } else { 0 };
            if n > 0 {
                (*(l.0 as *mut Vec<String>)).push(String::from_utf16_lossy(&b[..n]));
            }
        }
        true.into()
    }
    let mut okna: Vec<String> = vec![];
    let _ = unsafe { EnumWindows(Some(zbierz), LPARAM(&mut okna as *mut _ as isize)) };
    let znane: Vec<bool> = okna.iter().filter_map(|o| to_okno_youtube(o, tytul)).collect();
    (!znane.is_empty()).then(|| znane.contains(&true))
}
/// Pasek musi się zaczynać tytułem (przed nim bywa tylko liczba powiadomień), a zaraz po nim ma być „ - YouTube”.
fn to_okno_youtube(okno: &str, tytul: &str) -> Option<bool> {
    let (o, t) = (slowa(okno), slowa(tytul));
    let (przed, po) = o.split_once(&t).filter(|_| !t.trim().is_empty())?;
    przed.trim().bytes().all(|b| b.is_ascii_digit()).then(|| okno.contains(" - YouTube") && po.starts_with("youtube "))
}
/// Pamięta, że to film z YouTube, także gdy karta jest w tle.
#[derive(Default)]
struct YouTube {
    tytul: String,
    jest: bool,
    /// Widać okno, które to potwierdza. Do tego czasu pasek okna może temu zaprzeczyć, bo zmienia się później niż tytuł.
    pewne: bool,
    /// Kiedy skończy się ten film: następny, który rusza zaraz po nim, też jest z YouTube.
    koniec: Option<Instant>,
}
impl YouTube {
    fn krok(&mut self, tytul: &str, zostalo: Option<f32>, teraz: Instant, w_oknie: impl Fn(&str) -> Option<bool>) -> bool {
        if self.tytul != tytul {
            let zaraz_po = self.koniec.take().is_some_and(|k| teraz + Duration::from_secs(3) >= k && teraz <= k + Duration::from_secs(12));
            (self.jest, self.pewne, self.tytul) = (self.jest && zaraz_po, false, tytul.into());
        }
        if !self.pewne {
            match w_oknie(tytul) {
                Some(jest) => (self.jest, self.pewne) = (jest, jest),
                None => {}
            }
        }
        // Tuż po końcu zegar bywa już pusty, a następny film jeszcze się nie zgłosił.
        if let Some(z) = zostalo.filter(|z| (0.0..36000.0).contains(z)) {
            self.koniec = Some(teraz + Duration::from_secs_f32(z));
        }
        self.jest
    }
}
fn przegladarka(program: &str) -> bool {
    let p = program.to_lowercase();
    // Firefox podaje zamiast nazwy ciąg znaków, a „msedge” bywa też małym odtwarzaczem Windows.
    ["brave", "chrome", "msedge", "firefox", "opera", "vivaldi", "zen", "308046b0af4a39cb"].iter().any(|x| p.contains(x)) && !p.contains("youtube")
}
fn opis(s: &Sesja) -> windows::core::Result<(String, String, String, String, f32)> {
    let (m, t) = (s.TryGetMediaPropertiesAsync()?.join()?, s.GetTimelineProperties()?);
    Ok((s.SourceAppUserModelId()?.to_string_lossy(), m.Title()?.to_string_lossy(), m.Artist()?.to_string_lossy(), m.AlbumTitle()?.to_string_lossy(), (t.EndTime()?.duration - t.StartTime()?.duration) as f32 / 1e7))
}
fn zegar_sesji(s: &Sesja) -> Option<Zegar> {
    let t = s.GetTimelineProperties().ok()?;
    let (poczatek, sek) = (t.StartTime().ok()?.duration, |x: i64| x as f32 / 1e7);
    let temu = match SystemTime::now().duration_since(SystemTime::try_from(t.LastUpdatedTime().ok()?).ok()?) {
        Ok(d) => d.as_secs_f32(),
        Err(e) => -e.duration().as_secs_f32(),
    };
    let tempo = s.GetPlaybackInfo().and_then(|i| i.PlaybackRate()?.Value()).unwrap_or(1.0) as f32;
    let dlugosc = sek(t.EndTime().ok()?.duration - poczatek);
    let sekunda = miejsce(sek(t.Position().ok()?.duration - poczatek), temu, tempo, dlugosc)?;
    Some(Zegar { sekunda, kiedy: Instant::now(), tempo, dlugosc })
}
/// Pierwsza grająca sesja, której nie pomijamy; ta wskazana przez Windows ma pierwszeństwo.
/// Spotify zgłasza „gra” także wtedy, gdy gra na telefonie, więc liczy się tylko, kiedy słychać je tutaj.
/// Co gra, z której sesji i czy to na pewno wydana piosenka.
fn gra(m: &Menedzer) -> Option<(Werdykt, Gra, (Sesja, bool, bool))> {
    let mut zegar = None;
    let sesje = m.GetCurrentSession().into_iter().chain(m.GetSessions().into_iter().flatten());
    let gra = sesje.filter(|s| s.GetPlaybackInfo().and_then(|i| i.PlaybackStatus()).is_ok_and(|x| x == Status::Playing)).find_map(|s| {
        let (program, tytul, wykonawca, album, sek) = opis(&s).ok()?;
        // Odtwarzacz z Windows 11 puszcza jedno i drugie, ale sam mówi, co to jest.
        let wideo = program.to_lowercase().contains("zunemusic") && s.GetPlaybackInfo().and_then(|i| i.PlaybackType()?.Value()).is_ok_and(|t| t == MediaPlaybackType::Video);
        let w = if wideo { Werdykt::Film } else { rozpoznaj(&program, &tytul, &wykonawca, &album, sek) };
        if program.to_lowercase().contains("spotify") && !slychac().is_ok_and(|l| l.iter().any(|p| p.starts_with("spotify"))) {
            return None;
        }
        zegar = zegar_sesji(&s);
        let pewna = wydana(&program, &wykonawca);
        let wykonawca = wykonawca.trim_end_matches(" - Topic").to_string();
        (w != Werdykt::Pomin).then_some((w, Gra { co: if w == Werdykt::Film { Co::Film } else { Co::Muzyka }, tytul, wykonawca, okno: 0 }, (s, pewna, przegladarka(&program))))
    });
    if let Ok(mut z) = ZEGAR.lock() {
        *z = zegar.filter(|_| gra.is_some());
    }
    gra
}

/// Do prób: co zgłasza Windows i które programy słychać (bez wypisywania tytułów).
#[doc(hidden)]
pub fn podglad() -> Vec<String> {
    let _ = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
    let mut l = slychac().unwrap_or_default();
    if let Ok(m) = Menedzer::RequestAsync().and_then(|o| o.join()) {
        l.extend(m.GetSessions().into_iter().flatten().filter_map(|s| {
            let (program, tytul, wykonawca, album, sek) = opis(&s).ok()?;
            let gra = s.GetPlaybackInfo().and_then(|i| i.PlaybackStatus()).is_ok_and(|x| x == Status::Playing);
            Some(format!("{program} gra={gra} {:?} tytuł {} zn. {sek:.0} s", rozpoznaj(&program, &tytul, &wykonawca, &album, sek), tytul.chars().count()))
        }));
    }
    l
}

/// Pilnuje w tle przez cały czas działania zwierzaka.
pub fn pilnuj() {
    let _ = std::thread::Builder::new().name("media".into()).spawn(|| {
        let _ = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
        let mut m: Option<Menedzer> = None;
        let mut glosniki: Option<Glosniki> = None;
        let mut discord = Discord::default();
        let (mut kontrola, mut liczenie, mut innych, mut zegarek) = (Instant::now(), Instant::now(), Instant::now(), Instant::now());
        // Kto puszcza piosenkę, do której idą słowa.
        let mut sesja: Option<Sesja> = None;
        // Który tytuł rozstrzygamy ze słuchu i od kiedy.
        let mut nieznany: Option<(String, Instant, Option<Co>)> = None;
        let mut wynik: Option<Gra> = None;
        let mut youtube = YouTube::default();
        // Tytuł i wykonawca, od których początku słucha rytmu.
        let mut slyszany = (String::new(), String::new());
        loop {
            std::thread::sleep(Duration::from_millis(if glosniki.is_some() { 40 } else { 1000 }));
            if CISZA.load(Relaxed) && innych.elapsed().as_millis() > 950 {
                innych = Instant::now();
                if slychac_innych() && let Ok(mut t) = INNI.lock() {
                    *t = Some(innych);
                }
            }
            let chce = CHCE.load(Relaxed);
            if chce == 0 {
                (glosniki, m, sesja, wynik) = (None, None, None, None);
                if let Ok(mut d) = DOMYSL.lock() {
                    *d = None;
                }
                if let Ok(mut t) = TERAZ.lock() {
                    *t = (None, None);
                }
                continue;
            }
            if let Some(g) = &mut glosniki {
                if g.slucha().is_err() || g.ostatnie.elapsed().as_secs() > 4 || g.r.cisza > 400 {
                    // Także po przełączeniu na słuchawki: szuka wyjścia, które naprawdę gra.
                    glosniki = None;
                } else if liczenie.elapsed().as_millis() > 450 {
                    liczenie = Instant::now();
                    let puls = g.r.znajdz();
                    // Sama mowa dochodzi do 0,16.
                    if g.r.pewnosc > 0.22 {
                        TO_PIOSENKA.store(true, Relaxed);
                    }
                    if let Ok(mut t) = TERAZ.lock() {
                        // Szum ma pewność do 0,07. Raz złapany rytm zostaje też w spokojniejszym fragmencie.
                        let puls = puls.filter(|_| g.r.pewnosc > if t.1.is_some() { 0.07 } else { 0.1 });
                        t.1 = puls.map(|(temu, okres)| Puls::nowy(Instant::now() - Duration::from_secs_f32(temu), okres, t.1));
                    }
                }
            }
            // Pauzę i przewinięcie widać w słowach po ćwierć sekundy; inna długość to już inna piosenka.
            let zmiana = zegarek.elapsed().as_millis() > 240 && sesja.as_ref().is_some_and(|s| {
                zegarek = Instant::now();
                let nowy = zegar_sesji(s).filter(|_| s.GetPlaybackInfo().and_then(|i| i.PlaybackStatus()).is_ok_and(|x| x == Status::Playing));
                let Ok(mut z) = ZEGAR.lock() else { return false };
                let ta = match (nowy, *z) {
                    (Some(n), Some(z)) => (n.dlugosc - z.dlugosc).abs() < 1.5,
                    (n, z) => n.is_none() && z.is_none(),
                };
                if ta {
                    *z = nowy;
                }
                !ta
            });
            if !zmiana && kontrola.elapsed().as_millis() < 950 {
                continue;
            }
            kontrola = Instant::now();
            if let Ok(mut t) = OBIEG.lock() {
                *t = Some(kontrola);
            }
            // Po awarii usługi multimediów trzeba zapytać od nowa.
            if m.as_ref().is_none_or(|m| m.GetSessions().is_err()) {
                m = Menedzer::RequestAsync().and_then(|o| o.join()).ok();
            }
            let (mut nowy, nowa) = m.as_ref().and_then(gra).map_or((None, None), |(w, g, s)| (Some((w, g)), Some(s)));
            // Spotify, które odezwało się na chwilę, nie kasuje pamięci o filmie w tle.
            if let Some((_, g)) = &nowy
                && nowa.as_ref().is_some_and(|n| n.2)
            {
                let zostalo = ZEGAR.lock().ok().and_then(|z| *z).map(|z| (z.dlugosc - z.teraz()) / z.tempo.max(0.25));
                Z_YOUTUBE.store(youtube.krok(&g.tytul, zostalo, kontrola, w_oknie_youtube), Relaxed);
            } else {
                Z_YOUTUBE.store(false, Relaxed);
            }
            // Rytm poprzedniej piosenki nic nie mówi o nagraniu, które gra po niej.
            let od_nowa = nowy.as_ref().is_some_and(|n| n.1.tytul != slyszany.0 || n.1.wykonawca != slyszany.1) && {
                let g = &nowy.as_ref().unwrap().1;
                slyszany = (g.tytul.clone(), g.wykonawca.clone());
                let pewna = nowa.as_ref().is_some_and(|n| n.1);
                TO_PIOSENKA.store(pewna || oficjalna(&slyszany.0), Relaxed);
                !pewna
            };
            sesja = nowa.map(|n| n.0).filter(|_| nowy.as_ref().is_some_and(|n| n.1.co == Co::Muzyka));
            let mut domysl = None;
            if let Some((Werdykt::Rytm, g)) = &mut nowy {
                if nieznany.as_ref().is_none_or(|n| n.0 != g.tytul) {
                    nieznany = Some((g.tytul.clone(), Instant::now(), None));
                }
                let n = nieznany.as_mut().unwrap();
                if n.2.is_none() && n.1.elapsed().as_secs() >= 9 {
                    n.2 = Some(if glosniki.as_ref().is_some_and(|x| x.r.pewnosc > 0.22) { Co::Muzyka } else { Co::Film });
                }
                if n.2 != Some(Co::Muzyka) && ZNANA.lock().is_ok_and(|z| z.as_ref().is_some_and(|z| z.0 == g.tytul && z.1 == g.wykonawca)) {
                    n.2 = Some(Co::Muzyka);
                    TO_PIOSENKA.store(true, Relaxed);
                }
                // Także gdy rozstrzygnął już rytm: zwierzak przejmuje piosenkę po chwili, a zaczęte szukanie ma się nie urwać.
                if chce & 2 != 0 && z_youtube() && !o_piosence(&g.tytul) {
                    domysl = Some(g.clone());
                }
                match n.2 {
                    Some(co) => g.co = co,
                    // Jeszcze słucha.
                    None => wynik = None,
                }
            }
            if let Ok(mut d) = DOMYSL.lock()
                && *d != domysl
            {
                *d = domysl;
            }
            let nasluch = nowy.as_ref().is_some_and(|(w, g)| *w == Werdykt::Rytm && nieznany.as_ref().is_some_and(|n| n.2.is_none()) || g.co == Co::Muzyka && chce & 2 != 0);
            let czeka = nowy.as_ref().is_some_and(|(w, _)| *w == Werdykt::Rytm) && nieznany.as_ref().is_some_and(|n| n.2.is_none());
            // Tańczymy tylko do tego, co słychać tutaj.
            let slychac_tu = glosniki.as_ref().is_some_and(|x| x.r.cisza < 400 && !x.r.skoki.is_empty());
            let mut g = nowy.filter(|(_, g)| !czeka && (g.co == Co::Film || slychac_tu)).map(|x| x.1);
            // Discord i odtwarzacze nie mówią Windows, co grają, więc poznajemy je po dźwięku i obrazie.
            if chce & 1 != 0 && g.as_ref().is_none_or(|g| g.co == Co::Muzyka) {
                let programy = slychac().unwrap_or_default();
                let film = programy.iter().any(|p| ODTWARZACZE.contains(&p.as_str()));
                if discord.sprawdz(programy.iter().any(|p| p.starts_with("discord"))) || film {
                    g = Some(Gra { co: Co::Film, tytul: String::new(), wykonawca: String::new(), okno: 0 });
                }
            }
            if let Some(g) = g.as_mut().filter(|g| g.co == Co::Film) {
                g.okno = okno_filmu(&g.tytul);
            }
            if nasluch && glosniki.is_none() {
                glosniki = Glosniki::otworz().ok();
            } else if !nasluch {
                glosniki = None;
            }
            if od_nowa && let Some(x) = &mut glosniki {
                x.r = Rytmista::nowy(x.r.hz);
            }
            if g != wynik || glosniki.is_none() || od_nowa {
                if let Ok(mut t) = TERAZ.lock() {
                    t.0.clone_from(&g);
                    if glosniki.is_none() || od_nowa {
                        t.1 = None;
                    }
                }
                wynik = g;
            }
        }
    });
}

#[cfg(test)]
mod testy {
    use super::*;

    /// Reszta czeka z pytaniem o słowa na własny rytm.
    #[test]
    fn tylko_wydana_muzyka_nie_musi_czekac_na_rytm() {
        for (p, w, t, jest) in [("Spotify.exe", "Zespół", "", true), ("chrome", "Zespół - Topic", "", true), ("chrome", "ZespółVEVO", "", true), ("chrome", "Zespół", "Zespół - Utwór (Official Video)", true), ("zunemusic", "Zespół", "Audio z zebrania", false), ("zunemusic", "", "", false), ("chrome", "Jakiś kanał", "Mój tekst na urodziny", false)] {
            assert_eq!(wydana(p, w) || oficjalna(t), jest, "{p} {w}");
        }
    }
    #[test]
    fn poznaje_film_z_youtube() {
        for (okno, tytul, jest) in [
            ("Zespół - Utwór (Official Video) - YouTube - Brave", "Zespół - Utwór (Official Video)", Some(true)),
            ("(3) Zespół  -  Utwór - YouTube — Mozilla Firefox", "Zespół - Utwór", Some(true)),
            ("Jak wgrać film na YouTube - Forum - Brave", "Zespół - Utwór", None),
            // Wyszukiwarka z tym samym tytułem to nie film, a „YouTube” w tytule to nie strona.
            ("Zespół - Utwór - Szukaj w Google - Chrome", "Zespół - Utwór", Some(false)),
            ("Zespół - Utwór youtube - Szukaj w Google - Chrome", "Zespół - Utwór", Some(false)),
            ("Zespół - Utwór - pobierz z YouTube - Chrome", "Zespół - Utwór", Some(false)),
            ("Zespół - Utwór (Official Audio) - YouTube - Brave", "Audio", None),
            ("YouTube i ja - Vimeo - Chrome", "YouTube i ja", Some(false)),
            ("YouTube - Brave", "", None),
        ] {
            assert_eq!(to_okno_youtube(okno, tytul), jest, "{okno}");
        }
        let (t, mut y) = (Instant::now(), YouTube::default());
        let po = |s: u64| t + Duration::from_secs(s);
        assert!(!y.krok("A", Some(200.0), t, |_| None) && y.krok("A", Some(199.0), po(1), |_| Some(true)));
        // Karta poszła w tło; następny film rusza sam, a potem ktoś włącza coś innego w połowie.
        assert!(y.krok("A", Some(1.0), po(199), |_| None) && y.krok("A", Some(-1.0), po(201), |_| None) && y.krok("B", Some(180.0), po(205), |_| None));
        assert!(!y.krok("C", Some(100.0), po(240), |_| None));
        // Zaraz po filmie z YouTube ktoś otworzył nagranie na innej stronie.
        assert!(y.krok("D", Some(5.0), po(250), |_| Some(true)) && !y.krok("Ania - urodziny", Some(60.0), po(256), |_| Some(false)));
        // Pasek okna spóźnił się o sekundę.
        assert!(y.krok("E", Some(5.0), po(300), |_| Some(true)) && y.krok("Ania - święta", Some(60.0), po(306), |_| None) && !y.krok("Ania - święta", Some(59.0), po(307), |_| Some(false)));
    }
    #[test]
    fn odroznia_piosenke_od_filmu() {
        use Werdykt::*;
        for (program, tytul, kto, album, sek, ma_byc) in [
            ("Spotify.exe", "Cokolwiek", "Ktoś", "", 0.0, Muzyka),
            ("Spotify.exe", "O psach, odcinek 12", "Ktoś", "Audycja", 900.0, Pomin),
            ("Spotify.exe", "Długa rozmowa", "Ktoś", "Audycja", 3600.0, Pomin),
            ("com.riotgames.RiotGames.RiotClient", "", "", "", 0.0, Pomin),
            ("Brave", "Zespół - Utwór (Official Video)", "Zespół", "", 200.0, Muzyka),
            ("Brave", "Utwór", "Zespół - Topic", "", 200.0, Muzyka),
            ("Chrome", "Zespół - Utwór", "ZespółVEVO", "", 200.0, Muzyka),
            ("Chrome", "Zespół - Utwór", "Zespół", "", 200.0, Muzyka),
            ("Chrome", "Zespół - Utwór", "Inny kanał", "", 200.0, Rytm),
            ("Chrome", "Zespół - Utwór REAKCJA", "Zespół", "", 200.0, Film),
            ("MSEdge", "Jak zrobić budę dla psa", "Majster", "", 700.0, Film),
            ("firefox", "Mój pies i jego dzień", "Kanał", "", 300.0, Film),
            ("Brave", "Koncert - cały występ", "Inny", "", 5400.0, Film),
            ("Brave", "Utwór", "Zespół", "Płyta", 200.0, Muzyka),
            ("Brave", "", "", "", 0.0, Film),
            // „Jak”, „part” i „stream” bywają też w tytułach piosenek.
            ("Brave", "Zespół - Jak coś tam (Official Video)", "Wytwórnia", "", 200.0, Muzyka),
            ("Brave", "Utwór, Part 2", "Zespół", "Płyta", 200.0, Muzyka),
            ("Brave", "Zespół - Stream", "Inny", "", 200.0, Rytm),
            // Samo „official” mają też filmy.
            ("Brave", "Królik 4K - Official Studio Short Film", "Studio", "", 634.0, Film),
            ("Brave", "Gra - Official Launch", "Studio", "", 700.0, Film),
        ] {
            assert_eq!(rozpoznaj(program, tytul, kto, album, sek), ma_byc, "{program} {tytul} {kto}");
        }
    }

    #[test]
    fn miejsce_w_piosence() {
        // Od startu Windows milczy, a piosenka gra dalej.
        assert_eq!(miejsce(10.0, 25.0, 1.0, 200.0), Some(35.0));
        // Szybsze odtwarzanie i buforowanie (stoi, choć „gra”).
        assert_eq!((miejsce(10.0, 20.0, 1.5, 200.0), miejsce(10.0, 20.0, 0.0, 200.0)), (Some(40.0), Some(10.0)));
        // Program nigdy nie podał miejsca (rok 1601), zegar systemu się cofnął, piosenka dawno się skończyła.
        for (sekunda, temu, tempo) in [(0.0, 1.3e10, 1.0), (10.0, -60.0, 1.0), (190.0, 60.0, 1.0), (10.0, 1.0, f32::NAN), (-5.0, 0.0, 1.0)] {
            assert_eq!(miejsce(sekunda, temu, tempo, 200.0), None, "{sekunda} {temu} {tempo}");
        }
        let z = |sekunda, tempo| Zegar { sekunda, kiedy: Instant::now() - Duration::from_secs(7), tempo, dlugosc: 200.0 }.teraz();
        assert!((z(30.0, 1.0) - 37.0).abs() < 0.2 && (z(30.0, 0.0) - 30.0).abs() < 0.001);
    }
    /// Cała droga z wątkiem i prawdziwą bazą; ręcznie: `cargo test --lib -- --ignored slowa_w_tle --nocapture`. Wypisuje tylko liczby.
    #[test]
    #[ignore]
    fn slowa_w_tle() {
        let g = Gra { co: Co::Muzyka, tytul: "Never Gonna Give You Up".into(), wykonawca: "Rick Astley".into(), okno: 0 };
        *ZEGAR.lock().unwrap() = Some(Zegar { sekunda: 20.0, kiedy: Instant::now(), tempo: 1.0, dlugosc: 213.6 });
        let start = Instant::now();
        let czekaj = |co: Option<(&Gra, bool)>, sek| {
            let t = Instant::now();
            while t.elapsed().as_secs() < sek {
                if let (Some(l), Some(t)) = crate::slowa::dla(co) {
                    return Some((l.len(), t));
                }
                std::thread::sleep(Duration::from_millis(15));
            }
            None
        };
        // Wyłączone albo jeszcze bez rytmu: nic nie przychodzi, choć piosenka gra.
        assert!(czekaj(None, 5).is_none() && czekaj(Some((&g, false)), 5).is_none());
        let (ile, t) = czekaj(Some((&g, true)), 15).expect("brak słów");
        println!("linijek {ile}, sekunda {t:.1}, po {:.1} s", start.elapsed().as_secs_f32());
        assert!((t - 20.0 - start.elapsed().as_secs_f32()).abs() < 0.5);
    }

    /// Stopa na każde uderzenie, talerz w połowie i szum w tle.
    fn utwor(bpm: f32, sek: f32, mut na: impl FnMut(f32)) {
        fastrand::seed(7);
        let hz = 48000.0;
        for i in 0..(sek * hz) as usize {
            let t = i as f32 / hz;
            let u = t * bpm / 60.0;
            let (w, pol) = (u.fract() * 60.0 / bpm, (u + 0.5).fract() * 60.0 / bpm);
            let stopa = (-w * 18.0).exp() * (std::f32::consts::TAU * 60.0 * w).sin() * 0.6;
            na(stopa + (-pol * 60.0).exp() * (fastrand::f32() - 0.5) * 0.3 + (fastrand::f32() - 0.5) * 0.04);
        }
    }
    #[test]
    fn znajduje_tempo_i_uderzenia() {
        for bpm in [78.0, 96.0, 124.0, 150.0] {
            let mut r = Rytmista::nowy(48000.0);
            // Bardzo cicho, jak przy suwaku głośności prawie na zerze.
            utwor(bpm, 10.0, |x| r.probka(x * 0.003));
            let (temu, okres) = r.znajdz().unwrap();
            // Szybki utwór wolno liczyć co drugie uderzenie: tak samo kiwa głową człowiek.
            let krotnosc = if bpm > 140.0 { (okres * bpm / 60.0).round() } else { 1.0 };
            assert!((1.0..=2.0).contains(&krotnosc) && (60.0 / okres / bpm * krotnosc - 1.0).abs() < 0.025, "{bpm} → {}", 60.0 / okres);
            // Po 10 s ostatnie uderzenie było tyle temu:
            let co_ile = 60.0 / bpm;
            let naprawde = (10.0 * bpm / 60.0f32).fract() * co_ile;
            let blad = (temu - naprawde + co_ile / 2.0).rem_euclid(co_ile) - co_ile / 2.0;
            assert!(blad.abs() < 0.05 && r.pewnosc > 0.1, "{bpm}: błąd {blad} pewność {}", r.pewnosc);
        }
        // Synkopy: stopa na 1, 2 i pół, i 4, werbel na 2 i 4. W prawdziwej piosence z takim rytmem wychodziło kiedyś 116.
        let mut r = Rytmista::nowy(48000.0);
        for i in 0..480_000 {
            let t = (i as f32 / 48000.0 * 87.0 / 60.0) % 4.0;
            let w = |b: f32| if t >= b { (t - b) * 60.0 / 87.0 } else { 9.0 };
            let stopa: f32 = [0.0, 1.5, 3.0].map(|b| (-w(b) * 18.0).exp() * (std::f32::consts::TAU * 60.0 * w(b)).sin()).iter().sum();
            let werbel = (-w(1.0) * 40.0).exp() + (-w(3.0) * 40.0).exp();
            r.probka(stopa * 0.5 + werbel * (fastrand::f32() - 0.5) * 0.5);
        }
        let bpm = 60.0 / r.znajdz().unwrap().1;
        assert!((bpm / 87.0 - 1.0).abs() < 0.03 || (bpm / 174.0 - 1.0).abs() < 0.03, "synkopy: {bpm}");
        let mut r = Rytmista::nowy(48000.0);
        for _ in 0..480_000 {
            r.probka((fastrand::f32() - 0.5) * 0.2);
        }
        r.znajdz();
        assert!(r.pewnosc < 0.07, "szum to nie rytm: {}", r.pewnosc);
    }

    /// Słuchawki w trybie rozmowy mają 8–16 kHz, a „jakość studyjna” 96–192 kHz.
    #[test]
    fn kazda_czestotliwosc_karty() {
        for hz in [8000.0f32, 16000.0, 44100.0, 96000.0, 192000.0] {
            let mut r = Rytmista::nowy(hz);
            for i in 0..(hz * 8.0) as usize {
                let w = (i as f32 / hz * 2.0).fract() / 2.0;
                r.probka((-w * 18.0).exp() * (std::f32::consts::TAU * 60.0 * w).sin());
            }
            let okres = r.znajdz().expect("tempo znane po 8 s").1;
            assert!((okres - 0.5).abs() < 0.02, "{hz}: {okres}");
        }
    }
    #[test]
    fn szybki_utwor_nie_zmienia_strony() {
        let t = Instant::now();
        let a = Puls::nowy(t, 0.35, None);
        // Następny pomiar wskazuje sąsiednie uderzenie, a zostajemy przy dawnych.
        let b = Puls::nowy(t + Duration::from_secs_f32(1.05), 0.35, Some(a));
        assert!((b.okres - 0.7).abs() < 0.001 && (b.uderzenie - t).as_secs_f32() - 0.7 < 0.001);
    }
    #[test]
    fn stream_to_ruszajacy_sie_obraz() {
        let a = vec![40i16; 576];
        let mut czat = a.clone();
        czat[500..540].fill(90);
        assert!(!rusza_sie(&a, &czat) && rusza_sie(&a, &vec![60; 576]) && !rusza_sie(&[], &a));
        // Okno innego programu na Discordzie: jego ruch się nie liczy.
        let (mut p, mut q) = (a.clone(), a.clone());
        p[..200].fill(ZASLONIETY);
        q[..200].fill(90);
        assert!(!rusza_sie(&p, &q));
        let mut d = Discord::default();
        for (ruch, ile, oglada) in [(true, 4, false), (true, 1, true), (false, 4, true), (false, 4, false)] {
            (0..ile).for_each(|_| d.licz(ruch));
            assert_eq!(d.oglada, oglada);
        }
        // Pisanie na czacie co chwilę przerywa pomiar, a stream trwa dalej.
        let mut d = Discord { mini: vec![], punkty: 8, oglada: true };
        for i in 0..60 {
            d.obraz(if i % 3 == 2 { Err(()) } else { Ok(vec![40 + i % 3 * 20; 576]) });
        }
        assert!(d.oglada);
    }
}

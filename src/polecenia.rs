//! Okno ustawień i zwierzak to dwa procesy; okno wysyła polecenia komunikatem Windows.
use windows::Win32::{
    Foundation::{LPARAM, WPARAM},
    UI::WindowsAndMessaging::{FindWindowW, PostMessageW, WM_APP},
};
use windows::core::{HSTRING, PCWSTR};
use std::sync::OnceLock;
use std::sync::atomic::{AtomicIsize, AtomicUsize, Ordering::Relaxed};

/// Nazwa klasy okna zwierzaka. Próbna kopia (nazwa w ZWIERZAK_PROBA) ma inną, żeby testy nie ruszały tej używanej na co dzień.
pub fn klasa() -> PCWSTR {
    static K: OnceLock<HSTRING> = OnceLock::new();
    PCWSTR(K.get_or_init(|| std::env::var("ZWIERZAK_PROBA").map_or("ZwierzakNaEkranie".into(), |n| format!("ZwierzakProbny{n}").into())).as_ptr())
}
pub const WM_POLECENIE: u32 = WM_APP + 1;
/// Dodane do numeru polecenia kieruje je do drugiego zwierzaka.
pub const DRUGIEMU: usize = 0x100;
/// Udawana mysz próbnej kopii: `wParam` 0/1/2 = brak/puszczona/wciśnięta, `lParam` = położenie. Testy nie ruszają wtedy prawdziwego kursora.
pub const WM_MYSZ: u32 = WM_APP + 3;
static MYSZ: AtomicIsize = AtomicIsize::new(0);
static WCISNIETA: AtomicUsize = AtomicUsize::new(0);
pub fn ustaw_mysz(w: usize, p: isize) {
    if std::env::var_os("ZWIERZAK_PROBA").is_some() {
        MYSZ.store(p, Relaxed);
        WCISNIETA.store(w, Relaxed);
    }
}
/// Położenie i stan lewego przycisku udawanej myszy; `None` = prawdziwa mysz.
pub fn mysz() -> Option<((f32, f32), bool)> {
    let (w, p) = (WCISNIETA.load(Relaxed), MYSZ.load(Relaxed));
    (w > 0).then_some(((p as i16 as f32, (p >> 16) as i16 as f32), w == 2))
}
pub fn przesun_mysz((x, y): (f32, f32)) {
    MYSZ.store((x as i16 as u16 as isize) | (y as i16 as isize) << 16, Relaxed);
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(usize)]
pub enum Polecenie {
    /// Wczytaj ustawienia od nowa (po każdej zmianie w oknie).
    Przeladuj = 1,
    Ciekawostka,
    Zart,
    Sztuczka,
    Zabawka,
    Zawolaj,
    Spij,
    PrzesunOkno,
    ZminimalizujOkno,
    PrzesunIkone,
    IkonyNaMiejsce,
    StanKomputera,
    Zakoncz,
    /// Argument = numer jedzenia z listy gatunku.
    Nakarm,
    /// Podaj picie w naczyniu gatunku.
    Napoj,
    DoDomku,
    /// Argument = minuty.
    /// Liczba minut.
    Minutnik,
    /// Śnieżka do rzucania i lepienie bałwana (tylko zimą, gdy włączony śnieg).
    Sniezka,
    Balwan,
    /// Toczenie kuli po zebranym śniegu.
    Kula,
    /// Naturalny odruch gatunku.
    Odruch,
    /// Posprzątać śnieg z całego ekranu.
    Odsniez,
    /// Poprawia humor złemu zwierzakowi.
    Przepros,
    /// Wyłącza minutnik kończący się w podanej sekundzie.
    StopMinutnika,
    /// Argument = numer zabawy z `silnik::zabawy`.
    Zabawa,
    /// Życzenia noworoczne i fajerwerki.
    Fajerwerki,
    /// Wspólne oglądanie i słuchanie; drugie wywołanie kończy.
    Film,
    Muzyka,
    /// Wspólna zabawa dwóch zwierzaków; argument = numer z `para::SCENY`.
    Para,
    /// Otwiera kartkę do rysowania po ekranie.
    Rysuj,
    /// Zmazuje wszystkie rysunki.
    Zmaz,
    /// Literuje słowo, które widać obok niego.
    Czytaj,
    /// Słowa piosenki, która teraz gra, idą nie w porę; argument: 0 = cofnij poprawkę, 1 = spóźniają się, 2 = spieszą się.
    Slowa,
    /// Sprawdza, co męczy komputer, i pyta, czy pomóc.
    Przewietrz,
    /// Pierwsze kroki jeszcze raz.
    Oprowadz,
    /// Tak mają stać wszystkie ikony na pulpicie.
    ZapamietajIkony,
}
impl Polecenie {
    pub fn z_liczby(n: usize) -> Option<Self> {
        use Polecenie::*;
        [Przeladuj, Ciekawostka, Zart, Sztuczka, Zabawka, Zawolaj, Spij, PrzesunOkno, ZminimalizujOkno, PrzesunIkone, IkonyNaMiejsce, StanKomputera, Zakoncz, Nakarm, Napoj, DoDomku, Minutnik, Sniezka, Balwan, Kula, Odruch, Odsniez, Zabawa, Fajerwerki, Film, Muzyka, Para, Przepros, StopMinutnika, Rysuj, Zmaz, Czytaj, Slowa, Przewietrz, Oprowadz, ZapamietajIkony]
            .into_iter()
            .find(|p| *p as usize == n)
    }
}

pub fn zwierzak_dziala() -> bool {
    unsafe { FindWindowW(klasa(), None).is_ok() }
}
/// Zwraca false, gdy zwierzaka nie ma na ekranie.
pub fn wyslij(p: Polecenie, arg: usize) -> bool {
    wyslij_do(false, p, arg)
}
pub fn wyslij_do(drugiemu: bool, p: Polecenie, arg: usize) -> bool {
    let kod = p as usize | if drugiemu { DRUGIEMU } else { 0 };
    unsafe {
        FindWindowW(klasa(), None)
            .and_then(|h| PostMessageW(Some(h), WM_POLECENIE, WPARAM(kod), LPARAM(arg as isize)))
            .is_ok()
    }
}

//! Zwierzak na ekranie: przezroczyste okna zawsze na wierzchu, menu, ikona w zasobniku i pętla czasu.
use crate::{
    aktualizacje, dymek, gatunki, media,
    opad::Opad,
    pokrywa::{self, Rodzaj, Warstwa},
    plotno::*,
    polecenia::{self, klasa, Polecenie, WM_POLECENIE},
    pulpit::{self, Pulpit},
    rzeczy::Zabawa,
    silnik::{MARG, Prostokat, Silnik, Swiat, Wejscie},
    szkielet::{OS, Poza, naklejka_przycisk, rysuj},
    teksty::Worki,
    ustawienia::{self, OPADY, Przypomnienie, ROZMIARY, Ustawienia},
};
use crate::silnik::zabawy;
use serde::{Deserialize, Serialize};
use std::{
    sync::atomic::{AtomicBool, Ordering::Relaxed},
    cell::RefCell,
    ffi::c_void,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};
use tiny_skia::Pixmap;
use windows::{
    Win32::{
        Foundation::*,
        Graphics::Gdi::*,
        System::{
            Com::{COINIT_APARTMENTTHREADED, CoInitializeEx},
            LibraryLoader::GetModuleHandleW,
            Shutdown::LockWorkStation,
            SystemInformation::GetLocalTime,
        },
        UI::{
            HiDpi::{DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, GetDpiForMonitor, MDT_EFFECTIVE_DPI, SetProcessDpiAwarenessContext},
            Input::KeyboardAndMouse::{GetAsyncKeyState, GetLastInputInfo, LASTINPUTINFO, ReleaseCapture, SetCapture, VK_LBUTTON, VK_RBUTTON},
            Shell::*,
            WindowsAndMessaging::*,
        },
    },
    core::{HSTRING, PCWSTR, w},
};

const WM_ZASOBNIK: u32 = WM_APP + 2;
const PLIK_STANU: &str = "stan.json";

/// To, co zwierzak pamięta między uruchomieniami i przekazuje swojej nowszej wersji.
#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
struct Pamiec {
    miejsce: Option<P>,
    domek: Option<P>,
    worki: Worki,
    odhaczone: Vec<u64>,
    /// Koniec odliczania (sekundy UTC) i na ile minut było nastawione.
    minutniki: Vec<(u64, u32)>,
    ruszone_ikony: Vec<(Vec<u8>, i32, i32)>,
    swieta_dnia: u16,
    domek_zwiniety: bool,
    /// Ostatnio uruchomiona wersja; po aktualizacji zwierzak się nią pochwali.
    wersja: String,
    /// Serduszka dla każdego gatunku; czyta je też okno ustawień.
    przyjazn: std::collections::BTreeMap<String, zabawy::Przyjazn>,
}

fn teraz() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

/// Jedno okno z przezroczystością co do piksela.
pub struct Okienko {
    pub h: HWND,
    dc: HDC,
    bmp: HBITMAP,
    bity: *mut u8,
    w: i32,
    wys: i32,
    x: i32,
    y: i32,
    widoczne: bool,
}
impl Okienko {
    pub fn nowe(klasa: PCWSTR, tytul: PCWSTR) -> windows::core::Result<Self> {
        unsafe {
            let styl = WS_EX_LAYERED | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE;
            let h = CreateWindowExW(styl, klasa, tytul, WS_POPUP, 0, 0, 1, 1, None, None, None, None)?;
            Ok(Okienko { h, dc: CreateCompatibleDC(None), bmp: HBITMAP::default(), bity: std::ptr::null_mut(), w: 0, wys: 0, x: 0, y: 0, widoczne: false })
        }
    }
    pub fn pokaz(&mut self, pm: &Pixmap, x: f32, y: f32, krycie: f32) {
        // Nowe okno wskoczyłoby nad otwarte menu.
        if !self.widoczne && MENU.load(Relaxed) {
            return;
        }
        let (w, h) = (pm.width() as i32, pm.height() as i32);
        unsafe {
            if (w, h) != (self.w, self.wys) {
                let info = BITMAPINFO {
                    bmiHeader: BITMAPINFOHEADER {
                        biSize: size_of::<BITMAPINFOHEADER>() as u32,
                        biWidth: w,
                        biHeight: -h,
                        biPlanes: 1,
                        biBitCount: 32,
                        ..Default::default()
                    },
                    ..Default::default()
                };
                let mut bity: *mut c_void = std::ptr::null_mut();
                let Ok(nowa) = CreateDIBSection(Some(self.dc), &info, DIB_RGB_COLORS, &mut bity, None, 0) else { return };
                SelectObject(self.dc, nowa.into());
                let _ = DeleteObject(self.bmp.into());
                (self.bmp, self.bity, self.w, self.wys) = (nowa, bity as *mut u8, w, h);
            }
            let cel = std::slice::from_raw_parts_mut(self.bity, (w * h * 4) as usize);
            for (c, z) in cel.chunks_exact_mut(4).zip(pm.data().chunks_exact(4)) {
                c.copy_from_slice(&[z[2], z[1], z[0], z[3]]);
            }
            (self.x, self.y) = (x.round() as i32, y.round() as i32);
            let mieszanie = BLENDFUNCTION { BlendOp: AC_SRC_OVER as u8, BlendFlags: 0, SourceConstantAlpha: (krycie * 255.0) as u8, AlphaFormat: AC_SRC_ALPHA as u8 };
            let _ = UpdateLayeredWindow(
                self.h,
                None,
                Some(&POINT { x: self.x, y: self.y }),
                Some(&SIZE { cx: w, cy: h }),
                Some(self.dc),
                Some(&POINT::default()),
                COLORREF(0),
                Some(&mieszanie),
                ULW_ALPHA,
            );
            if !self.widoczne {
                self.widoczne = true;
                let _ = ShowWindow(self.h, SW_SHOWNOACTIVATE);
            }
        }
    }
    pub fn ukryj(&mut self) {
        if self.widoczne {
            self.widoczne = false;
            let _ = unsafe { ShowWindow(self.h, SW_HIDE) };
        }
    }
    fn przesun(&mut self, x: i32, y: i32) {
        if (x, y) != (self.x, self.y) {
            (self.x, self.y) = (x, y);
            let _ = unsafe { SetWindowPos(self.h, None, x, y, 0, 0, SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE) };
        }
    }
    fn na_wierzch(&self) {
        // Otwarte menu ma zostać nad zwierzakiem i dymkiem.
        if self.widoczne && !MENU.load(Relaxed) {
            let _ = unsafe { SetWindowPos(self.h, Some(HWND_TOPMOST), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE) };
        }
    }
}

impl Drop for Okienko {
    fn drop(&mut self) {
        unsafe {
            let _ = DestroyWindow(self.h);
            let _ = DeleteDC(self.dc);
            let _ = DeleteObject(self.bmp.into());
        }
    }
}

/// Okienko z zebranym śniegiem; `id` wskazuje warstwę w silniku.
struct Pokrywa {
    id: isize,
    o: Okienko,
    ramka: RECT,
    do_rysowania: f32,
}

#[derive(Clone, Copy, PartialEq)]
enum Chwyt {
    /// Gotowy bałwan użytkownika: przeciągnięty jedzie, kliknięty się rozsypuje.
    Budowla { nr: usize, start: P, skad: P, ruszony: bool },
    Zwierzak { start: P, kiedy: Instant },
    Domek { start: P, domek: P, ruszony: bool },
    Rzecz,
}

struct App {
    z: Silnik,
    opad: Option<Opad>,
    pokrywy: Vec<Pokrywa>,
    /// Okienka kul i bałwanów użytkownika, w kolejności `z.budowle`.
    budowle: Vec<Okienko>,
    czas_budowli: f32,
    podpowiedz_kuli: bool,
    czas_pokryw: f32,
    zw: Okienko,
    dom: Okienko,
    rz: Okienko,
    dym: Okienko,
    /// Obrazek zza krawędzi ekranu i to, co ostatnio pokazywał.
    ob: Option<Okienko>,
    ob_widok: Option<(usize, i32, i32)>,
    /// Numer dymka i ile słów przyśpiewki już wybrzmiało.
    dym_nr: (u32, Option<usize>),
    dym_obraz: Option<Pixmap>,
    /// Wysokość rysunku i to, dla kogo ją zmierzono: gatunek, odmiana, strój.
    czubek: (Option<(&'static str, usize, crate::szkielet::Stroj)>, f32),
    pulpit: Pulpit,
    pamiec: Pamiec,
    ostatnio: Instant,
    dom_kiedy: f32,
    co2s: f32,
    dpi: f32,
    ekrany: Vec<Prostokat>,
    pelny_ekran: bool,
    chwyt: Option<Chwyt>,
    ostatni_ruch: P,
    aktywny_s: [f32; 3],
    ostrzezenia: [Option<Instant>; 4],
    exe: Option<SystemTime>,
    /// Kiedy wystartowała nowsza wersja, która ma przejąć zwierzaka.
    przekazany: Option<Instant>,
    wolny_zegar: bool,
    ikona: HICON,
}

thread_local! {
    static APP: RefCell<Option<App>> = const { RefCell::new(None) };
}
/// Windows potrafi wywołać procedurę okna w środku naszej pracy; wtedy po prostu pomijamy.
fn z_app<R>(f: impl FnOnce(&mut App) -> R) -> Option<R> {
    APP.with(|a| a.try_borrow_mut().ok()?.as_mut().map(f))
}

pub fn uruchom(przejmij: bool) -> windows::core::Result<()> {
    unsafe {
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        // Dwa szybkie kliknięcia w program to nadal jeden zwierzak: drugi start czeka, aż pierwszy będzie na ekranie.
        let _ = std::fs::create_dir_all(ustawienia::folder());
        let start = std::fs::File::create(ustawienia::folder().join("start.blokada")).ok().filter(|f| f.lock().is_ok());
        let stary = FindWindowW(klasa(), None).ok();
        if stary.is_some() && !przejmij {
            return Ok(());
        }
        let kursor = LoadCursorW(None, IDC_HAND)?;
        let modul = GetModuleHandleW(None)?.into();
        for k in [klasa(), w!("ZwierzakDodatek")] {
            RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(procedura), hInstance: modul, hCursor: kursor, lpszClassName: k, ..Default::default() });
        }
        let mut ust = Ustawienia::wczytaj();
        // Świeżo włączony zawsze się pokazuje.
        if ust.ukryty && !przejmij {
            ust.ukryty = false;
            let _ = ust.zapisz();
        }
        let pierwszy_raz = !ustawienia::folder().join(PLIK_STANU).exists();
        let mut pamiec: Pamiec = ustawienia::wczytaj(PLIK_STANU);
        let ekrany = ekrany();
        let glowny = ekrany.iter().copied().find(|e| e.zawiera((1.0, 1.0))).unwrap_or(ekrany[0]);
        let widac = |p: &P| ekrany.iter().any(|e| e.zawiera((p.0, p.1 - 1.0)));
        let miejsce = pamiec.miejsce.filter(widac).unwrap_or(((glowny.x0 + glowny.x1) / 2.0, glowny.y1 - 120.0));
        let domek = pamiec.domek.filter(widac).unwrap_or((glowny.x1 - 170.0, glowny.y1 - 6.0));
        let dpi = dpi_w(miejsce);
        let mut z = Silnik::nowy(ust, std::mem::take(&mut pamiec.worki), dpi, miejsce, domek);
        z.zwin_domek(pamiec.domek_zwiniety);
        z.zabawy.przyjazn = std::mem::take(&mut pamiec.przyjazn);
        if stary.is_none() {
            z.powiedz("powitanie");
            if pierwszy_raz {
                z.mow("Kliknij mnie prawym przyciskiem, a pokażę, co umiem.");
            }
        }
        let mut app = App {
            zw: Okienko::nowe(klasa(), w!("Zwierzak"))?,
            dom: Okienko::nowe(w!("ZwierzakDodatek"), w!("Domek"))?,
            rz: Okienko::nowe(w!("ZwierzakDodatek"), w!("Rzecz"))?,
            dym: Okienko::nowe(w!("ZwierzakDodatek"), w!("Dymek"))?,
            ob: None,
            ob_widok: None,
            z,
            opad: None,
            pokrywy: vec![],
            budowle: vec![],
            czas_budowli: 0.0,
            podpowiedz_kuli: false,
            czas_pokryw: 0.0,
            dym_nr: (0, None),
            czubek: (None, 0.0),
            dym_obraz: None,
            pulpit: Pulpit::nowy(std::mem::take(&mut pamiec.ruszone_ikony)),
            pamiec,
            ostatnio: Instant::now(),
            dom_kiedy: 0.0,
            co2s: 0.0,
            dpi,
            ekrany,
            pelny_ekran: false,
            chwyt: None,
            ostatni_ruch: (0.0, 0.0),
            aktywny_s: [0.0; 3],
            ostrzezenia: [None; 4],
            exe: czas_exe(),
            przekazany: None,
            wolny_zegar: false,
            ikona: HICON::default(),
        };
        app.ustaw_ikone(NIM_ADD);
        app.krok(0.016);
        let glowne = app.zw.h;
        APP.with(|a| *a.borrow_mut() = Some(app));
        drop(start);
        // Dopiero gdy nowa wersja jest już na ekranie, stara znika; zwierzak nie mrugnie.
        if let Some(s) = stary {
            let _ = PostMessageW(Some(s), WM_POLECENIE, WPARAM(Polecenie::Zakoncz as usize), LPARAM(0));
        }
        aktualizacje::pilnuj();
        media::pilnuj();
        SetTimer(Some(glowne), 1, 15, None);
        let mut m = MSG::default();
        while GetMessageW(&mut m, None, 0, 0).as_bool() {
            let _ = TranslateMessage(&m);
            DispatchMessageW(&m);
        }
        // Sprzątanie tutaj, a nie po wyjściu z main: karta graficzna nie pozwala zwalniać okna śniegu przy zamykaniu procesu.
        drop(APP.with(|a| a.borrow_mut().take()));
    }
    Ok(())
}

pub fn ekrany() -> Vec<Prostokat> {
    unsafe extern "system" fn dodaj(m: HMONITOR, _: HDC, _: *mut RECT, l: LPARAM) -> windows::core::BOOL {
        unsafe {
            let mut i = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
            if GetMonitorInfoW(m, &mut i).as_bool() {
                let r = i.rcWork;
                (*(l.0 as *mut Vec<Prostokat>)).push(Prostokat { x0: r.left as f32, y0: r.top as f32, x1: r.right as f32, y1: r.bottom as f32 });
            }
        }
        true.into()
    }
    let mut v: Vec<Prostokat> = vec![];
    let _ = unsafe { EnumDisplayMonitors(None, None, Some(dodaj), LPARAM(&mut v as *mut _ as isize)) };
    if v.is_empty() {
        v.push(Prostokat { x0: 0.0, y0: 0.0, x1: 1280.0, y1: 720.0 });
    }
    v
}
fn dpi_w((x, y): P) -> f32 {
    let (mut a, mut b) = (96, 96);
    unsafe {
        let m = MonitorFromPoint(POINT { x: x as i32, y: y as i32 }, MONITOR_DEFAULTTONEAREST);
        let _ = GetDpiForMonitor(m, MDT_EFFECTIVE_DPI, &mut a, &mut b);
    }
    a as f32 / 96.0
}
fn kursor() -> P {
    if let Some((p, _)) = polecenia::mysz() {
        return p;
    }
    let mut p = POINT::default();
    let _ = unsafe { GetCursorPos(&mut p) };
    (p.x as f32, p.y as f32)
}
fn czas_exe() -> Option<SystemTime> {
    std::fs::metadata(std::env::current_exe().ok()?).ok()?.modified().ok()
}
fn uruchom_siebie(argumenty: &[&str]) -> bool {
    std::env::current_exe().and_then(|e| std::process::Command::new(e).args(argumenty).spawn()).is_ok()
}

/// Rozmiar i środki dwóch przycisków nad domkiem, w pikselach okna domku.
const PASEK: f32 = 34.0;

impl App {
    fn krok(&mut self, dt: f32) {
        let mut li = LASTINPUTINFO { cbSize: size_of::<LASTINPUTINFO>() as u32, ..Default::default() };
        // Udawana mysz to też ktoś przy komputerze.
        let bezczynny = if polecenia::mysz().is_some() { 0.0 } else { unsafe {
            let _ = GetLastInputInfo(&mut li);
            windows::Win32::System::SystemInformation::GetTickCount().wrapping_sub(li.dwTime) as f32 / 1000.0
        } };
        let lewy = polecenia::mysz().map_or_else(|| unsafe { GetAsyncKeyState(if GetSystemMetrics(SM_SWAPBUTTON) != 0 { VK_RBUTTON } else { VK_LBUTTON }.0 as i32) } < 0, |m| m.1);
        let we = Wejscie { dt, kursor: kursor(), lewy, bezczynny, ekrany: self.ekrany.clone() };
        self.krok_chwytu(&we);
        // Schowany albo w trybie ciszy niczego nie szuka, chyba że ktoś go poprosił.
        let (u, r) = (&self.z.ust, self.z.seans.reczny());
        let moze = !u.cisza && !u.ukryty && !self.pelny_ekran;
        self.z.seans.gra = media::teraz(moze && u.oglada || r == Some(media::Co::Film), moze && u.slucha || r == Some(media::Co::Muzyka));
        self.z.seans.rytm = media::rytm();
        // Po aktualizacji najpierw o tym mówi (`pilnuj`), dopiero potem pyta.
        let slowa = crate::slowa::dla(self.z.szuka_slow().filter(|_| !self.pelny_ekran && self.pamiec.wersja == aktualizacje::WERSJA).map(|(g, rytm)| (g, rytm && media::piosenka())));
        (self.z.seans.slowa, self.z.seans.sekunda) = slowa;
        if self.pelny_ekran {
            self.z.tempo_klatek = 0.25;
        } else {
            if MENU.load(Relaxed) {
                self.z.zostaw_kursor();
            }
            self.z.krok(&we, &mut self.pulpit);
        }
        let u = &self.z.ust;
        // Gdy od dwóch minut nikogo nie ma przy komputerze, jest cicho; nie budzi w nocy.
        media::pilnuj_ciszy(u.dzwieki && u.ustepuje);
        let slychac = u.dzwieki && !(u.ustepuje && media::ktos_gra()) && !u.cisza && !u.ukryty && !self.pelny_ekran && bezczynny < 120.0;
        for d in self.z.sluch.graj.drain(..).filter(|_| slychac) {
            crate::dzwieki::zagraj(d, self.z.g.id, u.glosnosc);
        }

        self.krok_sniegu();
        self.krok_pokryw(dt);
        self.krok_budowli(dt);
        self.co2s += dt;
        if self.co2s > 2.0 {
            let d = self.co2s;
            self.co2s = 0.0;
            self.co_dwie_sekundy(d.min(5.0), bezczynny);
        }
        if self.pelny_ekran || !self.z.ust.domek {
            self.dom.ukryj();
        } else {
            self.dom_kiedy -= dt;
            if self.dom_kiedy <= 0.0 || !self.dom.widoczne || self.z.domek_w_ruchu() {
                self.dom_kiedy = if self.z.w_domku() { 0.05 } else { 0.12 };
                self.rysuj_domek(we.kursor);
            }
        }
        self.krok_obrazka();
        if self.z.ust.ukryty || self.pelny_ekran {
            for o in [&mut self.zw, &mut self.rz, &mut self.dym] {
                o.ukryj();
            }
            return;
        }
        let s = self.z.s;
        // Rzecz na ekranie (gdy zwierzak w niej siedzi, rysuje ją razem ze sobą).
        match &self.z.rzecz {
            Some(r) if !self.z.w_rzeczy() => {
                let pm = r.klatka(s);
                let (dx, dy) = if r.r.duza() { (110.0, ZIEMIA) } else { (r.polowa(), r.polowa()) };
                self.rz.pokaz(&pm, r.x - dx * s, r.y - r.z - dy * s, 1.0);
                // Laser nie może zabierać kliknięć temu, co jest pod kursorem.
                let mut styl = unsafe { GetWindowLongPtrW(self.rz.h, GWL_EXSTYLE) };
                let bylo = styl;
                styl = if r.zabawa == Some(Zabawa::Kropka) { styl | WS_EX_TRANSPARENT.0 as isize } else { styl & !(WS_EX_TRANSPARENT.0 as isize) };
                if styl != bylo {
                    unsafe { SetWindowLongPtrW(self.rz.h, GWL_EXSTYLE, styl) };
                }
            }
            _ => self.rz.ukryj(),
        }
        if self.z.w_domku() {
            self.zw.ukryj();
        } else {
            let pm = self.z.klatka();
            self.zw.pokaz(&pm, self.z.x - (OS + MARG[0]) * s, self.z.y - (ZIEMIA + MARG[1]) * s, 1.0);
        }
        self.krok_dymka();
    }

    /// Śnieg pada, gdy jest zima, opcja jest włączona i nic nie zajmuje całego ekranu.
    fn krok_sniegu(&mut self) {
        let pada = self.z.zima && self.z.ust.gestosc_opadu() > 0.0 && !self.pelny_ekran && (!self.z.ust.ukryty || self.z.ust.domek);
        if let Some(o) = &mut self.opad {
            o.pokaz(pada);
        }
        if self.z.ust.gestosc_opadu() <= 0.0 {
            self.opad = None;
        }
    }

    fn krok_budowli(&mut self, dt: f32) {
        let ile = if self.pelny_ekran { 0 } else { self.z.budowle.len() };
        while self.budowle.len() < ile {
            let Ok(o) = Okienko::nowe(w!("ZwierzakDodatek"), w!("Balwan")) else { return };
            self.budowle.push(o);
        }
        self.budowle.truncate(ile);
        self.czas_budowli += dt;
        // Stojące kule nic nie robią; gotowy bałwan macha patykiem, więc wystarczy kilka klatek na sekundę.
        let czas = self.czas_budowli > 0.12;
        for (o, b) in self.budowle.iter_mut().zip(&self.z.budowle) {
            if b.w_ruchu() || !o.widoczne || czas && (b.gotowy() || self.czas_budowli > 1.0) {
                let (pm, (dx, dy)) = b.klatka(self.z.s);
                o.pokaz(&pm, b.x - dx, b.y - dy, 1.0);
            }
        }
        if self.czas_budowli > 1.0 || czas && self.z.budowle.iter().any(|b| b.gotowy()) {
            self.czas_budowli = 0.0;
        }
    }

    /// Zebrany śnieg: jedzie z oknami, rośnie, a po potrząśnięciu spada.
    fn krok_pokryw(&mut self, dt: f32) {
        if !self.z.zima || !self.z.ust.zbiera_snieg || self.pelny_ekran {
            self.pokrywy.clear();
            self.z.pokrywy.clear();
            return;
        }
        for p in &mut self.pokrywy {
            let Some(w) = self.z.pokrywy.iter_mut().find(|w| w.id == p.id) else { continue };
            if w.rodzaj == Rodzaj::Dol || w.spada() {
                continue;
            }
            let mut r = RECT::default();
            let h = HWND(p.id as *mut c_void);
            let jest = unsafe { GetWindowRect(h, &mut r).is_ok() && IsWindowVisible(h).as_bool() && !IsIconic(h).as_bool() };
            if !jest || (r.right - r.left, r.bottom - r.top) != (p.ramka.right - p.ramka.left, p.ramka.bottom - p.ramka.top) {
                w.zrzuc();
                continue;
            }
            let (dx, dy) = (r.left - p.ramka.left, r.top - p.ramka.top);
            p.ramka = r;
            w.przesun(dx as f32, dy as f32, dt);
            p.o.przesun(p.o.x + dx, p.o.y + dy);
        }
        self.czas_pokryw += dt;
        if self.czas_pokryw > 0.5 {
            let minelo = std::mem::take(&mut self.czas_pokryw);
            self.odswiez_pokrywy(minelo);
        }
        let mut spadly = vec![];
        for w in &mut self.z.pokrywy {
            if !w.krok_spadania(dt) {
                spadly.push((w.id, w.x0, w.x1));
            }
        }
        for (id, x0, x1) in spadly {
            self.z.pokrywy.retain(|w| w.id != id);
            pokrywa::dosyp_na_dole(&mut self.z.pokrywy, x0, x1);
        }
        self.pokrywy.retain(|p| self.z.pokrywy.iter().any(|w| w.id == p.id));
        for p in &mut self.pokrywy {
            let Some(w) = self.z.pokrywy.iter_mut().find(|w| w.id == p.id) else { continue };
            p.do_rysowania -= dt;
            if w.zmiana && (p.do_rysowania <= 0.0 || w.spada()) {
                w.zmiana = false;
                p.do_rysowania = 0.07;
                let (pm, (x, y)) = w.rysuj();
                p.o.pokaz(&pm, x, y, 1.0);
            }
        }
    }
    /// Dwa razy na sekundę: nowe i zamknięte okna, przyrost śniegu i kolejność warstw.
    fn odswiez_pokrywy(&mut self, minelo: f32) {
        let mut maja_byc: Vec<(Warstwa, RECT)> = vec![];
        let okna = self.pulpit.okna();
        for (i, e) in self.ekrany.iter().enumerate() {
            // Na powiększonym oknie śniegu jest mniej, żeby było widać jego dolny pasek.
            let nisko = okna.iter().any(|o| o.powiekszone && e.zawiera(((o.r.x0 + o.r.x1) / 2.0, (o.r.y0 + o.r.y1) / 2.0)));
            if let Some(w) = self.z.pokrywy.iter_mut().find(|w| w.id == -1 - i as isize) {
                w.niech_bedzie_nisko(nisko);
            }
            maja_byc.push((Warstwa::nowa(-1 - i as isize, Rodzaj::Dol, e.x0, e.x1, e.y1, self.dpi), RECT::default()));
        }
        // Pięć okien z wierzchu wystarczy; głębszych i tak nie widać.
        for o in okna.into_iter().filter(|o| o.r.x1 - o.r.x0 > 300.0).take(5) {
            let mut ramka = RECT::default();
            let _ = unsafe { GetWindowRect(HWND(o.id as *mut c_void), &mut ramka) };
            let przy_gorze = self.ekrany.iter().any(|e| o.r.y0 < e.y0 + 16.0 * self.dpi && o.r.y0 > e.y0 - 40.0 && o.r.x0 < e.x1 && o.r.x1 > e.x0);
            let (rodzaj, zapas) = if o.powiekszone || przy_gorze { (Rodzaj::Nawis, 0.0) } else { (Rodzaj::Okno, 5.0 * self.dpi) };
            maja_byc.push((Warstwa::nowa(o.id, rodzaj, o.r.x0 + zapas, o.r.x1 - zapas, o.r.y0 + if rodzaj == Rodzaj::Okno { 1.0 } else { 0.0 }, self.dpi), ramka));
        }
        let czysto = self.z.czysto();
        for w in &mut self.z.pokrywy {
            match maja_byc.iter().find(|(n, _)| n.id == w.id) {
                // Pasek zadań albo monitor się zmienił: śnieg na dole zaczyna od nowa.
                Some((n, _)) if w.rodzaj == Rodzaj::Dol && (n.x0, n.x1, n.y) != (w.x0, w.x1, w.y) => w.id = 0,
                None if w.rodzaj == Rodzaj::Dol => w.id = 0,
                None => w.zrzuc(),
                _ => {}
            }
            if !czysto {
                w.rosnij(minelo * self.z.ust.gestosc_opadu());
            }
        }
        self.z.pokrywy.retain(|w| w.id != 0);
        for (w, ramka) in maja_byc {
            if !self.z.pokrywy.iter().any(|q| q.id == w.id) {
                let Ok(o) = Okienko::nowe(w!("ZwierzakDodatek"), w!("Snieg")) else { continue };
                unsafe {
                    if w.rodzaj != Rodzaj::Dol {
                        let _ = SetWindowPos(o.h, Some(HWND_NOTOPMOST), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE);
                    }
                    if w.rodzaj == Rodzaj::Nawis {
                        SetWindowLongPtrW(o.h, GWL_EXSTYLE, GetWindowLongPtrW(o.h, GWL_EXSTYLE) | WS_EX_TRANSPARENT.0 as isize);
                    }
                }
                self.pokrywy.retain(|p| p.id != w.id);
                self.pokrywy.push(Pokrywa { id: w.id, o, ramka, do_rysowania: 0.0 });
                self.z.pokrywy.push(w);
            }
        }
        // Śnieg leży tuż nad swoim oknem, więc inne okna go normalnie zasłaniają.
        for p in self.pokrywy.iter().filter(|p| p.id > 0 && p.o.widoczne) {
            unsafe {
                let nad = GetWindow(HWND(p.id as *mut c_void), GW_HWNDPREV).ok();
                if nad != Some(p.o.h) {
                    let _ = SetWindowPos(p.o.h, Some(nad.unwrap_or(HWND_TOP)), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE);
                }
            }
        }
    }

    fn miejsce_domku(&self) -> P {
        let s = self.z.s * 1.6;
        (self.z.domek.0 - (OS + self.z.lewy_domku()) * s, self.z.domek.1 - ZIEMIA * s - PASEK * self.dpi)
    }
    /// Środki przycisków „–” i „×” względem okna domku oraz ich promień.
    fn przyciski(&self) -> ([P; 2], f32) {
        let (s, d) = (self.z.s * 1.6, self.dpi);
        let y = PASEK * d * 0.55 + 26.0 * s;
        let x = (172.0 + self.z.lewy_domku()) * s;
        ([(x, y), (x + 27.0 * d, y + 3.0 * d)], 11.0 * d)
    }
    fn rysuj_domek(&mut self, kursor: P) {
        let dom = self.z.klatka_domku();
        let pasek = PASEK * self.dpi;
        let ([a, b], r) = self.przyciski();
        let szer = (dom.width() as f32).max(b.0 + r * 1.6);
        let mut pm = Pixmap::new(szer as u32, dom.height() + pasek as u32).unwrap();
        pm.draw_pixmap(0, pasek as i32, dom.as_ref(), &Default::default(), Default::default(), None);
        let m = self.miejsce_domku();
        let k = (kursor.0 - m.0, kursor.1 - m.1);
        for (i, q) in [a, b].into_iter().enumerate().filter(|_| !self.z.zwiniety) {
            let r = r * (1.0 - self.z.zwiniecie());
            let blisko = (q.0 - k.0).hypot(q.1 - k.1) < r * 1.3;
            naklejka_przycisk(&mut pm, q, r * if blisko { 1.2 } else { 1.0 }, i == 1);
        }
        self.dom.pokaz(&pm, m.0, m.1, 1.0);
    }

    /// Odrysowuje obrazek tylko wtedy, gdy się rusza albo zmienia się klatka; po schowaniu zwalnia okienko.
    fn krok_obrazka(&mut self) {
        let widok = self.z.widok_obrazka();
        if widok == self.ob_widok && self.ob.as_ref().is_none_or(|o| o.widoczne) {
            return;
        }
        self.ob_widok = widok;
        let Some((pm, (x, y))) = self.z.klatka_obrazka() else {
            // Dymek wraca na środek, więc ogonek celuje od nowa.
            (self.ob, self.dym_obraz) = (None, None);
            return;
        };
        let nowe = self.ob.is_none();
        if nowe {
            self.ob = Okienko::nowe(w!("ZwierzakDodatek"), w!("Obrazek")).ok();
        }
        if let Some(o) = &mut self.ob {
            o.pokaz(&pm, x, y, 1.0);
        }
        if nowe {
            self.zw.na_wierzch();
            self.dym.na_wierzch();
        }
    }

    fn krok_dymka(&mut self) {
        let Some(d) = &self.z.dymek else {
            self.dym_obraz = None;
            return self.dym.ukryj();
        };
        // Ogonek celuje w czubek głowy; dymek mieści się w całości na ekranie zwierzaka.
        let s = self.z.s;
        let kto = Some((self.z.g.id, self.z.ust.odmiana(), self.z.ust.stroj));
        if self.czubek.0 != kto {
            self.czubek = (kto, self.z.czubek());
        }
        // Kilka punktów zapasu na oddech i krok.
        let glowa = if self.z.w_domku() { (self.z.domek.0, self.z.domek.1 - 175.0 * s * 1.6) } else { (self.z.x + 10.0 * s, self.z.y - (self.czubek.1 + 5.0) * s) };
        // Najbliższy, bo w chowanego zwierzak siedzi za krawędzią ekranu.
        let e = self.z.miejsce_dymka();
        let nr = (d.nr, self.z.wybrzmialo());
        if self.dym_nr != nr || self.dym_obraz.is_none() {
            self.dym_nr = nr;
            let rysuj = if d.slowa() { dymek::rysuj_slowa } else { dymek::rysuj };
            let proba = rysuj(&d.tekst, self.dpi, 0.5, nr.1);
            let w = proba.width() as f32;
            let x = (glowa.0 - w / 2.0).clamp(e.x0 + 4.0, (e.x1 - w - 4.0).max(e.x0 + 4.0));
            let ogonek = (glowa.0 - x) / w;
            self.dym_obraz = Some(if (ogonek - 0.5).abs() < 0.02 { proba } else { rysuj(&d.tekst, self.dpi, ogonek, nr.1) });
        }
        let pm = self.dym_obraz.as_ref().unwrap();
        let (w, h) = (pm.width() as f32, pm.height() as f32);
        let x = (glowa.0 - w / 2.0).clamp(e.x0 + 4.0, (e.x1 - w - 4.0).max(e.x0 + 4.0));
        let wejscie = (d.wiek / 0.16).min(1.0);
        let krycie = wejscie.min(d.zostalo / 0.2).clamp(0.0, 1.0);
        let y = (glowa.1 - h + (1.0 - wejscie) * 8.0).max(e.y0 + 2.0);
        self.dym.pokaz(pm, x, y, krycie);
    }

    fn krok_chwytu(&mut self, we: &Wejscie) {
        match self.chwyt {
            Some(Chwyt::Zwierzak { start, kiedy }) => {
                let d = (we.kursor.0 - start.0).hypot(we.kursor.1 - start.1);
                if !we.lewy {
                    self.chwyt = None;
                } else if !self.z.trzymany() && (d > 6.0 || kiedy.elapsed() > Duration::from_millis(260)) {
                    self.z.chwyc();
                }
            }
            Some(Chwyt::Domek { start, domek, ruszony }) if we.lewy => {
                let (dx, dy) = (we.kursor.0 - start.0, we.kursor.1 - start.1);
                if ruszony || dx.hypot(dy) > 6.0 {
                    self.chwyt = Some(Chwyt::Domek { start, domek, ruszony: true });
                    let cel = (domek.0 + dx, domek.1 + dy);
                    let e = self.ekrany.iter().copied().find(|e| e.zawiera(we.kursor)).unwrap_or(self.ekrany[0]);
                    let m = 75.0 * self.z.s * 1.6;
                    self.z.domek = (cel.0.clamp(e.x0 + m, e.x1 - m), cel.1.clamp(e.y0 + m * 2.0, e.y1 - 2.0));
                    self.dom_kiedy = 0.0;
                }
            }
            Some(Chwyt::Budowla { nr, start, skad, ruszony }) if we.lewy => {
                let (dx, dy) = (we.kursor.0 - start.0, we.kursor.1 - start.1);
                if (ruszony || dx.hypot(dy) > 6.0) && let Some(b) = self.z.budowle.get_mut(nr) {
                    (b.x, b.y) = (skad.0 + dx, skad.1 + dy);
                    self.chwyt = Some(Chwyt::Budowla { nr, start, skad, ruszony: true });
                    self.czas_budowli = 2.0;
                }
            }
            // Okienko, z którego zaczął się rzut, mogło w międzyczasie zniknąć razem ze śniegiem.
            Some(Chwyt::Rzecz) if !we.lewy => {
                self.chwyt = None;
                self.z.rzuc();
            }
            _ => {}
        }
        self.ostatni_ruch = we.kursor;
    }

    // ---------- Rzadsze sprawy ----------
    fn co_dwie_sekundy(&mut self, dt: f32, bezczynny: f32) {
        self.ekrany = ekrany();
        let d = self.z.domek;
        if !self.ekrany.iter().any(|e| e.zawiera((d.0, d.1 - 1.0))) {
            let e = self.ekrany.iter().copied().find(|e| e.zawiera((1.0, 1.0))).unwrap_or(self.ekrany[0]);
            self.z.domek = (e.x1 - 170.0, e.y1 - 6.0);
        }
        self.z.wroc_na_ekran();
        let dpi = dpi_w((self.z.x, self.z.y));
        if dpi != self.dpi {
            self.dpi = dpi;
            self.dym_obraz = None;
        }
        self.z.ustaw_skale(dpi);
        self.z.zabawy.dzien = zabawy::dzis();
        // Od razu na dysk: okno ustawień pokazuje serduszka z tego pliku.
        if self.z.zabawy.przyjazn != self.pamiec.przyjazn {
            self.zapisz_pamiec();
        }
        self.z.zima = self.z.ust.snieg && matches!(unsafe { GetLocalTime() }.wMonth, 12 | 1 | 2);
        self.pelny_ekran = !self.z.ust.na_pelnym_ekranie
            && unsafe { SHQueryUserNotificationState() }.is_ok_and(|s| s == QUNS_RUNNING_D3D_FULL_SCREEN || s == QUNS_PRESENTATION_MODE || s == QUNS_BUSY);
        if self.pelny_ekran {
            self.z.przestan();
        }
        let gestosc = self.z.ust.gestosc_opadu();
        if self.z.zima && gestosc > 0.0 && self.opad.as_ref().is_none_or(|o| !o.aktualny(&self.ekrany, gestosc)) {
            self.opad = Opad::nowy(w!("ZwierzakDodatek"), &self.ekrany, self.dpi, gestosc).ok();
        }
        for o in [Some(&self.dom), self.ob.as_ref(), Some(&self.rz), Some(&self.zw), Some(&self.dym)].into_iter().flatten() {
            o.na_wierzch();
        }
        self.pilnuj(dt, bezczynny);
        self.sprawdz_nowa_wersje();
        if !self.przekazany() && fastrand::u8(..8) == 0 {
            self.zapisz_pamiec();
        }
    }

    fn pilnuj(&mut self, dt: f32, bezczynny: f32) {
        let czas = teraz();
        let mut gotowe = vec![];
        self.pamiec.minutniki.retain(|&(k, min)| if k <= czas { gotowe.push(min); false } else { true });
        for min in gotowe {
            let t = self.z.ogolne("minutnik", "");
            self.glosno(format!("{t} ({min} min)"));
        }
        let nowe: Vec<Przypomnienie> = self.z.ust.przypomnienia.iter().filter(|p| p.kiedy <= czas && !self.pamiec.odhaczone.contains(&p.kiedy)).cloned().collect();
        for p in nowe {
            self.pamiec.odhaczone.push(p.kiedy);
            let t = self.z.ogolne("przypomnienie", "");
            self.glosno(format!("{t} {}", p.tekst));
        }
        self.pamiec.odhaczone.retain(|k| self.z.ust.przypomnienia.iter().any(|p| p.kiedy == *k));
        if self.z.ust.cisza || self.z.ust.ukryty || self.pelny_ekran || bezczynny > 180.0 {
            return;
        }
        if self.pamiec.wersja != aktualizacje::WERSJA {
            let nowsza = aktualizacje::nowsza(aktualizacje::WERSJA, &self.pamiec.wersja);
            let stara_bez_slow = aktualizacje::nowsza("1.3.0", &self.pamiec.wersja);
            self.pamiec.wersja = aktualizacje::WERSJA.into();
            if nowsza {
                // Od 1.3.0 tytuły piosenek wychodzą do sieci, więc mówi o tym raz i wprost.
                let slowa = stara_bez_slow && self.z.ust.slowa && self.z.ust.napisy && self.z.ust.slucha;
                let t = self.z.ogolne(if slowa { "nowe_slowa" } else { "aktualizacja" }, "");
                // Ważna wiadomość czeka na powrót człowieka i nic jej nie zasłoni.
                return if slowa { self.z.przypomnij(t) } else { self.z.mow(t) };
            }
        }
        let u = &self.z.ust;
        for (i, (co, min)) in [("woda", u.woda_min), ("oczy", u.oczy_min), ("ruch", u.ruch_min)].into_iter().enumerate() {
            self.aktywny_s[i] += dt;
            if min > 0 && self.aktywny_s[i] > min as f32 * 60.0 {
                self.aktywny_s[i] = 0.0;
                let t = self.z.ogolne(co, "");
                self.z.mow(t);
                return;
            }
        }
        if !self.z.ust.czuwa || !self.z.bez_odzywki() {
            return;
        }
        let s = pulpit::stan();
        let godz = unsafe { GetLocalTime() };
        let alarmy = [
            (s.dysk_gb < 10, "dysk", format!("{} GB", s.dysk_gb)),
            (s.bateria.is_some_and(|(b, prad)| b < 20 && !prad), "bateria", format!("{}%", s.bateria.map_or(0, |b| b.0))),
            (s.pamiec > 92, "ram", format!("{}%", s.pamiec)),
            (godz.wHour < 4 || (godz.wHour == 23 && godz.wMinute > 30), "noc", String::new()),
        ];
        for (i, (jest, co, ile)) in alarmy.into_iter().enumerate() {
            // Każde ostrzeżenie najwyżej raz na dwie godziny.
            if jest && self.ostrzezenia[i].is_none_or(|t| t.elapsed().as_secs() > 7200) {
                self.ostrzezenia[i] = Some(Instant::now());
                let t = self.z.ogolne(co, &ile);
                return self.z.mow(t);
            }
        }
        let sylwester = godz.wMonth == 12 && godz.wDay == 31 && godz.wHour >= 20 || godz.wMonth == 1 && godz.wDay == 1;
        // O północy od razu, a poza nią raz w sylwestrowy wieczór i raz w Nowy Rok.
        if sylwester && self.pamiec.swieta_dnia != godz.wDay && (godz.wHour == 0 || fastrand::u8(..60) == 0) {
            self.pamiec.swieta_dnia = godz.wDay;
            return self.z.fajerwerki();
        }
        if godz.wMonth == 12 && (20..=26).contains(&godz.wDay) && self.pamiec.swieta_dnia != godz.wDay && fastrand::u8(..60) == 0 {
            self.pamiec.swieta_dnia = godz.wDay;
            let t = self.z.ogolne("swieta", "");
            self.z.mow(t);
        }
    }
    /// Ważna wiadomość: pokazuje się nawet, gdy zwierzak był schowany.
    fn glosno(&mut self, t: String) {
        self.pokaz_zwierzaka();
        self.z.zawolaj();
        self.z.przypomnij(t);
        let _ = unsafe { windows::Win32::System::Diagnostics::Debug::MessageBeep(MB_ICONASTERISK) };
    }

    fn zapisz_pamiec(&mut self) {
        self.pamiec.miejsce = Some((self.z.x, self.z.y));
        self.pamiec.domek = Some(self.z.domek);
        self.pamiec.domek_zwiniety = self.z.zwiniety;
        self.pamiec.worki.clone_from(&self.z.worki);
        self.pamiec.przyjazn.clone_from(&self.z.zabawy.przyjazn);
        self.pamiec.ruszone_ikony.clone_from(&self.pulpit.ruszone);
        let _ = ustawienia::zapisz(PLIK_STANU, &self.pamiec);
    }

    /// Podmiana programu w locie: nowa wersja startuje obok, przejmuje pamięć i dopiero wtedy ta się kończy.
    fn sprawdz_nowa_wersje(&mut self) {
        let Some(nowy) = czas_exe() else { return };
        let zapisany = nowy.elapsed().is_ok_and(|d| d.as_secs() >= 1);
        if Some(nowy) != self.exe && zapisany && self.chwyt.is_none() {
            self.exe = Some(nowy);
            self.zapisz_pamiec();
            self.przekazany = uruchom_siebie(&["--zwierzak", "--przejmij"]).then(Instant::now);
        }
    }
    /// Nowa wersja ma 15 s na przejęcie; jeśli padła, ta znów wszystko zapisuje.
    fn przekazany(&self) -> bool {
        self.przekazany.is_some_and(|t| t.elapsed().as_secs() < 15)
    }

    fn ustaw_ikone(&mut self, co: NOTIFY_ICON_MESSAGE) {
        let k = self.z.postac();
        let mut pm = Pixmap::new(32, 32).unwrap();
        let mut p = Plotno::nowe(&mut pm, tiny_skia::Transform::from_scale(0.21, 0.21));
        p.przesun(-55.0, -30.0);
        rysuj(&mut p, k, &Poza::default());
        let pm = naklejka(&pm, 1.0);
        let bgra: Vec<u8> = pm.pixels().iter().flat_map(|q| { let c = q.demultiply(); [c.blue(), c.green(), c.red(), c.alpha()] }).collect();
        unsafe {
            let kolor = CreateBitmap(32, 32, 1, 32, Some(bgra.as_ptr() as *const c_void));
            let maska = CreateBitmap(32, 32, 1, 1, Some([0u8; 128].as_ptr() as *const c_void));
            let ikona = CreateIconIndirect(&ICONINFO { fIcon: true.into(), hbmMask: maska, hbmColor: kolor, ..Default::default() }).unwrap_or_default();
            let _ = DeleteObject(kolor.into());
            let _ = DeleteObject(maska.into());
            let mut n = NOTIFYICONDATAW {
                cbSize: size_of::<NOTIFYICONDATAW>() as u32,
                hWnd: self.zw.h,
                uID: 1,
                uFlags: NIF_ICON | NIF_TIP | NIF_MESSAGE,
                uCallbackMessage: WM_ZASOBNIK,
                hIcon: ikona,
                ..Default::default()
            };
            let nazwa: Vec<u16> = format!("PulPet: {}", self.z.g.nazwa).encode_utf16().take(60).collect();
            let mut tip = [0u16; 128];
            tip[..nazwa.len()].copy_from_slice(&nazwa);
            n.szTip = tip;
            let _ = Shell_NotifyIconW(co, &n);
            let _ = DestroyIcon(std::mem::replace(&mut self.ikona, ikona));
        }
    }

    fn wykonaj(&mut self, p: Polecenie, arg: usize) {
        use Polecenie::*;
        self.z.sluch.uslysz();
        if !matches!(p, Przeladuj | Zakoncz | IkonyNaMiejsce) {
            self.pokaz_zwierzaka();
        }
        match p {
            Przeladuj => {
                let stary = (self.z.g.id, self.z.ust.odmiana());
                // Plik chwilowo zajęty: zostają dotychczasowe.
                let Some(u) = Ustawienia::sprobuj() else { return };
                self.z.przeladuj(u, self.dpi);
                self.co2s = 9.0;
                if stary != (self.z.g.id, self.z.ust.odmiana()) {
                    self.ustaw_ikone(NIM_MODIFY);
                }
                self.dom_kiedy = 0.0;
            }
            Ciekawostka => self.z.ciekawostka(),
            Zart => self.z.zart(),
            Sztuczka if arg == 0 => self.z.popis(),
            Sztuczka => self.z.inna_sztuczka(),
            Zabawka => {
                let (r, z) = self.z.g.zabawki[arg.min(self.z.g.zabawki.len() - 1)];
                self.z.daj(r, Some(z));
            }
            Nakarm => {
                let r = self.z.g.jedzenie[arg.min(self.z.g.jedzenie.len() - 1)];
                self.z.daj(r, None);
            }
            Napoj => self.z.daj(self.z.g.picie, None),
            Zawolaj => self.z.zawolaj(),
            DoDomku => self.z.do_domku(),
            Spij => self.z.spij(),
            PrzesunOkno => {
                if !self.z.przeciagnij_okno(&mut self.pulpit, false) {
                    self.z.mow("Nie widzę okna, które dam radę ruszyć. Powiększonych na cały ekran nie uciągnę.");
                }
            }
            ZminimalizujOkno => {
                if !self.z.zminimalizuj_okno(&mut self.pulpit, false) {
                    self.z.mow("Tu nie ma już czego zwijać.");
                }
            }
            PrzesunIkone => {
                if !self.z.przeciagnij_ikone(&mut self.pulpit) {
                    self.z.mow("Nie widzę żadnej ikony na pulpicie albo Windows sam je układa.");
                }
            }
            IkonyNaMiejsce => {
                let n = self.pulpit.ikony_na_miejsce();
                self.z.mow(if n > 0 { "Gotowe, ikony są tam, gdzie były." } else { "Wszystkie ikony są na swoich miejscach." });
            }
            StanKomputera => {
                let s = pulpit::stan();
                let b = s.bateria.map_or(String::new(), |(b, prad)| format!(" Bateria: {b}%{}.", if prad { ", ładuje się" } else { "" }));
                self.z.mow(format!("Na dysku C zostało {} GB ({}%). Pamięć zajęta w {}%.{b} Komputer działa od {} godz. {} min.", s.dysk_gb, s.dysk_procent, s.pamiec, s.godziny, s.minuty));
            }
            Minutnik => {
                self.pamiec.minutniki.push((teraz() + arg as u64 * 60, arg as u32));
                self.z.mow(format!("Odliczam {arg} min. Dam znać!"));
            }
            StopMinutnika => {
                self.pamiec.minutniki.retain(|m| m.0 != arg as u64);
                self.z.mow("Dobrze, już nie odliczam.");
            }
            Sniezka => self.z.sniezka(),
            Odsniez => {
                if !self.z.odsniez(true) {
                    self.z.mow("Tu już jest czyściutko!");
                }
            }
            Balwan => self.z.ulep_balwana(),
            Odruch => self.z.odruch(),
            Przepros => self.z.przepros(),
            Kula => {
                if !self.z.tocz_kule() {
                    self.z.mow(if self.z.ust.gestosc_opadu() > 0.0 { "Za mało śniegu na kulę. Daj mu chwilę napadać." } else { "Nie pada, więc nie mam z czego zrobić kuli." });
                }
            }
            Zabawa => self.z.zabawa(arg),
            Fajerwerki => self.z.fajerwerki(),
            Film => self.z.razem(media::Co::Film),
            Muzyka => self.z.razem(media::Co::Muzyka),
            Zakoncz => unsafe {
                if !self.przekazany() {
                    self.zapisz_pamiec();
                }
                let n = NOTIFYICONDATAW { cbSize: size_of::<NOTIFYICONDATAW>() as u32, hWnd: self.zw.h, uID: 1, ..Default::default() };
                let _ = Shell_NotifyIconW(NIM_DELETE, &n);
                PostQuitMessage(0);
            },
        }
    }
    /// Zmiana ustawień z menu trafia do pliku, żeby okno i zwierzak widziały to samo.
    /// Zwraca, czy był schowany.
    fn pokaz_zwierzaka(&mut self) -> bool {
        let byl = self.z.ust.ukryty;
        if byl {
            self.zmien(|u| u.ukryty = false);
        }
        byl
    }
    fn zmien(&mut self, f: impl FnOnce(&mut Ustawienia)) {
        let mut u = self.z.ust.clone();
        f(&mut u);
        if let Err(e) = u.zapisz() {
            return self.z.mow(format!("Nie mogę zapisać ustawień: {e}"));
        }
        self.wykonaj(Polecenie::Przeladuj, 0);
    }
}

// ---------- Menu ----------
/// Pozycja menu to po prostu czynność; numer w Windows = miejsce na liście.
enum Co {
    P(Polecenie, usize),
    Zmien(Box<dyn FnOnce(&mut Ustawienia)>),
    Okno,
    /// Okienko z własnym czasem.
    Minutnik,
    Otworz(&'static str),
    Naklejka,
    Kosz,
    Zablokuj,
}
struct Menu(HMENU);
/// Czy menu jest teraz otwarte.
static MENU: AtomicBool = AtomicBool::new(false);
impl Menu {
    fn nowe() -> Self {
        Menu(unsafe { CreatePopupMenu() }.unwrap_or_default())
    }
    fn dodaj(&self, lista: &mut Vec<Co>, tekst: &str, zaznaczone: bool, co: Co) {
        lista.push(co);
        let f = if zaznaczone { MF_STRING | MF_CHECKED } else { MF_STRING };
        let _ = unsafe { AppendMenuW(self.0, f, lista.len(), &HSTRING::from(tekst)) };
    }
    fn pod(&self, tekst: &str, m: Menu) {
        let _ = unsafe { AppendMenuW(self.0, MF_POPUP, m.0.0 as usize, &HSTRING::from(tekst)) };
    }
    /// Nieaktywny wiersz, tylko do czytania.
    fn napis(&self, tekst: &str) {
        let _ = unsafe { AppendMenuW(self.0, MF_STRING | MF_GRAYED, 0, &HSTRING::from(tekst)) };
    }
    fn kreska(&self) {
        let _ = unsafe { AppendMenuW(self.0, MF_SEPARATOR, 0, None) };
    }
}
fn duza_litera(s: &str) -> String {
    let mut c = s.chars();
    c.next().map_or(String::new(), |p| p.to_uppercase().collect::<String>() + c.as_str())
}

fn menu(h: HWND) {
    let mut l: Vec<Co> = vec![];
    let Some(m) = z_app(|a| {
        let (g, u) = (a.z.g, a.z.ust.clone());
        let m = Menu::nowe();
        if u.emocje {
            m.napis(&format!("{}: {}", if u.imie.trim().is_empty() { g.nazwa } else { u.imie.trim() }, a.z.humor()));
            m.kreska();
        }
        if a.z.zly() {
            m.dodaj(&mut l, "Jest zły. Przeproś!", false, Co::P(Polecenie::Przepros, 0));
            m.kreska();
        }
        let jedz = Menu::nowe();
        for (i, r) in g.jedzenie.iter().enumerate() {
            jedz.dodaj(&mut l, &duza_litera(r.nazwa()), false, Co::P(Polecenie::Nakarm, i));
        }
        jedz.dodaj(&mut l, &format!("Picie: {}", g.picie.nazwa()), false, Co::P(Polecenie::Napoj, 0));
        m.pod("Nakarm i napój", jedz);
        for (i, (r, _)) in g.zabawki.iter().enumerate() {
            m.dodaj(&mut l, &format!("Zabawka: {}", r.nazwa()), false, Co::P(Polecenie::Zabawka, i));
        }
        if a.z.zima {
            m.dodaj(&mut l, "Rzuć śnieżką", false, Co::P(Polecenie::Sniezka, 0));
            m.dodaj(&mut l, "Ulep bałwana", false, Co::P(Polecenie::Balwan, 0));
            m.dodaj(&mut l, "Potocz kulę śniegu", false, Co::P(Polecenie::Kula, 0));
            m.dodaj(&mut l, "Posprzątaj śnieg z ekranu", false, Co::P(Polecenie::Odsniez, 0));
            m.dodaj(&mut l, "Puść fajerwerki", false, Co::P(Polecenie::Fajerwerki, 0));
            let pada = Menu::nowe();
            for (i, (nazwa, _)) in OPADY.iter().enumerate() {
                pada.dodaj(&mut l, nazwa, u.opad == i, Co::Zmien(Box::new(move |u| u.opad = i)));
            }
            m.pod("Ile śniegu pada", pada);
        }
        let zab = Menu::nowe();
        if a.z.zabawa_trwa() {
            zab.dodaj(&mut l, "Skończ zabawę", false, Co::P(Polecenie::Zabawa, zabawy::KONIEC));
            zab.kreska();
        }
        zab.dodaj(&mut l, "Zabawa w chowanego", false, Co::P(Polecenie::Zabawa, zabawy::CHOWANY));
        zab.dodaj(&mut l, "Trzy kubki", false, Co::P(Polecenie::Zabawa, zabawy::KUBKI));
        zab.dodaj(&mut l, "Prezent", false, Co::P(Polecenie::Zabawa, zabawy::PREZENT));
        zab.dodaj(&mut l, "Pokaż obrazek", false, Co::P(Polecenie::Zabawa, zabawy::OBRAZEK));
        if a.z.choinka() {
            zab.dodaj(&mut l, "Ubieranie choinki", false, Co::P(Polecenie::Zabawa, zabawy::CHOINKA));
        }
        m.pod("Zabawy", zab);
        let co = a.z.seans.co();
        m.dodaj(&mut l, if co == Some(media::Co::Film) { "Skończ oglądać" } else { "Obejrzyj ze mną film" }, false, Co::P(Polecenie::Film, 0));
        m.dodaj(&mut l, if co == Some(media::Co::Muzyka) { "Zdejmij słuchawki" } else { "Posłuchaj ze mną muzyki" }, false, Co::P(Polecenie::Muzyka, 0));
        if let Some(g) = a.z.seans.gra.as_ref().filter(|_| a.z.seans.slowa.is_some()) {
            let (znak, ile) = (crate::slowa::znak(g), u.poprawki_slow.get(&crate::slowa::znak(g)).copied().unwrap_or(0.0));
            let sl = Menu::nowe();
            for (nazwa, o) in [("Trochę się spóźniają", 0.25), ("Bardzo się spóźniają", 1.0), ("Trochę się spieszą", -0.25), ("Bardzo się spieszą", -1.0)] {
                sl.dodaj(&mut l, nazwa, false, Co::Zmien(Box::new(move |u| { u.poprawki_slow.insert(znak, (ile + o).clamp(-10.0, 10.0)); })));
            }
            if ile != 0.0 {
                sl.dodaj(&mut l, &format!("Cofnij poprawkę ({ile:+} s)").replace('.', ","), false, Co::Zmien(Box::new(move |u| { u.poprawki_slow.remove(&znak); })));
            }
            m.pod("Słowa piosenki", sl);
        }
        m.dodaj(&mut l, &format!("Sztuczka: {}", a.z.postac().sztuczka().0.to_lowercase()), false, Co::P(Polecenie::Sztuczka, 0));
        m.dodaj(&mut l, &format!("Odruch: {}", a.z.postac().odruch().0.to_lowercase()), false, Co::P(Polecenie::Odruch, 0));
        m.dodaj(&mut l, "Inna sztuczka", false, Co::P(Polecenie::Sztuczka, 1));
        m.kreska();
        m.dodaj(&mut l, "Powiedz ciekawostkę", false, Co::P(Polecenie::Ciekawostka, 0));
        m.dodaj(&mut l, "Opowiedz żart", false, Co::P(Polecenie::Zart, 0));
        m.dodaj(&mut l, "Chodź tu", false, Co::P(Polecenie::Zawolaj, 0));
        m.dodaj(&mut l, &format!("Do siebie ({})", a.z.postac().domek()), false, Co::P(Polecenie::DoDomku, 0));
        m.kreska();
        let ub = Menu::nowe();
        for (i, (miejsce, rzeczy)) in crate::ubranka::MIEJSCA.iter().enumerate() {
            // Miejsce z jedną rzeczą nie potrzebuje osobnego podmenu.
            let pod = (rzeczy.len() > 1).then(Menu::nowe);
            for (nr, r) in rzeczy.iter().enumerate() {
                pod.as_ref().unwrap_or(&ub).dodaj(&mut l, r.nazwa, u.stroj.ma(i).is_some_and(|(ma, _)| ma == nr), Co::Zmien(Box::new(move |u| u.stroj.przelacz(i, nr))));
            }
            if let Some(pod) = pod {
                ub.pod(miejsce, pod);
            }
        }
        ub.kreska();
        ub.dodaj(&mut l, "Zapisz jako naklejkę", false, Co::Naklejka);
        ub.dodaj(&mut l, "Losowy strój", false, Co::Zmien(Box::new(|u| u.stroj = crate::szkielet::Stroj::losowy())));
        ub.dodaj(&mut l, "Zdejmij wszystko", false, Co::Zmien(Box::new(|u| u.stroj = Default::default())));
        m.pod("Ubranka", ub);
        let gat = Menu::nowe();
        for g2 in gatunki::gotowe() {
            gat.dodaj(&mut l, g2.nazwa, g2.id == g.id, Co::Zmien(Box::new(move |u| u.wybierz(g2.id))));
        }
        m.pod("Zwierzak", gat);
        if g.odmiany.len() > 1 {
            let odm = Menu::nowe();
            for (i, (nazwa, _)) in g.odmiany.iter().enumerate() {
                odm.dodaj(&mut l, nazwa, i == u.odmiana(), Co::Zmien(Box::new(move |u| { u.odmiany.insert(g.id.into(), i); })));
            }
            m.pod("Odmiana", odm);
        }
        let roz = Menu::nowe();
        for (nazwa, r) in ROZMIARY {
            roz.dodaj(&mut l, nazwa, u.rozmiar == r, Co::Zmien(Box::new(move |u| u.rozmiar = r)));
        }
        m.pod("Rozmiar", roz);
        let psoty = Menu::nowe();
        psoty.dodaj(&mut l, "Przeciągnij okno", false, Co::P(Polecenie::PrzesunOkno, 0));
        psoty.dodaj(&mut l, "Zminimalizuj okno", false, Co::P(Polecenie::ZminimalizujOkno, 0));
        psoty.dodaj(&mut l, "Przesuń ikonę na pulpicie", false, Co::P(Polecenie::PrzesunIkone, 0));
        psoty.dodaj(&mut l, "Odłóż ikony na miejsce", false, Co::P(Polecenie::IkonyNaMiejsce, 0));
        m.pod("Okna i ikony", psoty);
        let min = Menu::nowe();
        for ile in [5usize, 10, 25, 50] {
            min.dodaj(&mut l, &format!("{ile} min"), false, Co::P(Polecenie::Minutnik, ile));
        }
        min.dodaj(&mut l, "Własny czas…", false, Co::Minutnik);
        if !a.pamiec.minutniki.is_empty() {
            min.kreska();
        }
        for &(koniec, ile) in &a.pamiec.minutniki {
            let zostalo = koniec.saturating_sub(teraz()).div_ceil(60);
            min.dodaj(&mut l, &format!("Wyłącz {ile} min (zostało {zostalo})"), false, Co::P(Polecenie::StopMinutnika, koniec as usize));
        }
        m.pod("Minutnik", min);
        let pom = Menu::nowe();
        pom.dodaj(&mut l, "Wytnij fragment ekranu", false, Co::Otworz("ms-screenclip:"));
        pom.dodaj(&mut l, "Kalkulator", false, Co::Otworz("calc.exe"));
        pom.dodaj(&mut l, "Folder Pobrane", false, Co::Otworz("shell:Downloads"));
        pom.dodaj(&mut l, "Jak się ma komputer?", false, Co::P(Polecenie::StanKomputera, 0));
        pom.dodaj(&mut l, "Opróżnij kosz…", false, Co::Kosz);
        pom.dodaj(&mut l, "Zablokuj komputer", false, Co::Zablokuj);
        m.pod("Pomoc przy komputerze", pom);
        let z = Menu::nowe();
        type Opcja = fn(&mut Ustawienia) -> &mut bool;
        let opcje: [(&str, Opcja); 18] = [
            ("Łapie kursor", |u| &mut u.lapie_kursor),
            ("Rusza oknami", |u| &mut u.rusza_okna),
            ("Rusza ikonami", |u| &mut u.rusza_ikony),
            ("Robi sztuczki sam z siebie", |u| &mut u.sztuczki),
            ("Wyciąga śmieszne obrazki", |u| &mut u.obrazki),
            ("Śnieg i zimowe zabawy", |u| &mut u.snieg),
            ("Śnieg zbiera się na oknach", |u| &mut u.zbiera_snieg),
            ("Ma humory", |u| &mut u.emocje),
            ("Mówi ciekawostki", |u| &mut u.ciekawostki),
            ("Opowiada żarty", |u| &mut u.zarty),
            ("Ogląda ze mną filmy", |u| &mut u.oglada),
            ("Słucha ze mną muzyki", |u| &mut u.slucha),
            ("Napisy przy piosenkach", |u| &mut u.napisy),
            ("Prawdziwe słowa piosenek", |u| &mut u.slowa),
            ("Milknie, gdy inny program gra", |u| &mut u.ustepuje),
            ("Chodzi po całym ekranie", |u| &mut u.caly_ekran),
            ("Pokazuje się na pełnym ekranie", |u| &mut u.na_pelnym_ekranie),
            ("Pilnuje dysku, baterii i pamięci", |u| &mut u.czuwa),
        ];
        for (nazwa, pole) in opcje {
            z.dodaj(&mut l, nazwa, *pole(&mut u.clone()), Co::Zmien(Box::new(move |u| { let p = pole(u); *p = !*p; })));
        }
        m.pod("Zachowanie", z);
        m.kreska();
        m.dodaj(&mut l, "Dźwięki", u.dzwieki, Co::Zmien(Box::new(|u| u.dzwieki = !u.dzwieki)));
        m.dodaj(&mut l, "Cisza i spokój", u.cisza, Co::Zmien(Box::new(|u| u.cisza = !u.cisza)));
        m.dodaj(&mut l, "Domek na ekranie", u.domek, Co::Zmien(Box::new(|u| u.domek = !u.domek)));
        m.dodaj(&mut l, "Schowaj zwierzaka", u.ukryty, Co::Zmien(Box::new(|u| u.ukryty = !u.ukryty)));
        m.dodaj(&mut l, "Okno zwierzaka…", false, Co::Okno);
        m.dodaj(&mut l, "Zakończ", false, Co::P(Polecenie::Zakoncz, 0));
        a.z.poczekaj();
        m
    }) else { return };
    let (x, y) = kursor();
    // Menu ma własną pętlę komunikatów, dlatego aplikacja nie może być wtedy pożyczona.
    let nr = unsafe {
        let _ = SetForegroundWindow(h);
        MENU.store(true, Relaxed);
        let nr = TrackPopupMenu(m.0, TPM_RETURNCMD | TPM_NONOTIFY, x as i32, y as i32, None, h, None).0 as usize;
        MENU.store(false, Relaxed);
        let _ = DestroyMenu(m.0);
        nr
    };
    if nr == 0 || nr > l.len() {
        return;
    }
    match l.swap_remove(nr - 1) {
        Co::P(p, arg) => { z_app(|a| a.wykonaj(p, arg)); }
        Co::Zmien(f) => { z_app(|a| a.zmien(f)); }
        Co::Okno => { uruchom_siebie(&["--okno"]); }
        Co::Minutnik => { uruchom_siebie(&["--minutnik"]); }
        Co::Otworz(co) => otworz(co),
        Co::Naklejka => {
            z_app(|a| {
                let t = match crate::pamiatka::zapisz(&a.z.ust) {
                    Ok(_) => "Naklejka gotowa! Wyślij ją komuś miłemu.".into(),
                    Err(e) => format!("Nie udało się zapisać naklejki: {e}"),
                };
                a.z.mow(t);
            });
        }
        // Windows sam pyta o potwierdzenie, a my nie czekamy na odpowiedź.
        Co::Kosz => { std::thread::spawn(|| unsafe { SHEmptyRecycleBinW(None, None, 0) }); }
        Co::Zablokuj => { let _ = unsafe { LockWorkStation() }; }
    }
}
fn otworz(co: &str) {
    unsafe { ShellExecuteW(None, w!("open"), &HSTRING::from(co), None, None, SW_SHOWNORMAL) };
}

/// Pasek zadań powstał od nowa (restart Eksploratora, start Windows) i zgubił ikonę.
static PASEK_WSTAL: std::sync::LazyLock<u32> = std::sync::LazyLock::new(|| unsafe { RegisterWindowMessageW(w!("TaskbarCreated")) });

unsafe extern "system" fn procedura(h: HWND, m: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match m {
        WM_TIMER => {
            z_app(|a| {
                let dt = a.ostatnio.elapsed().as_secs_f32();
                // Schowany albo pod grą na cały ekran nie ma czego animować.
                let spokoj = a.pelny_ekran || a.z.ust.ukryty && a.pokrywy.is_empty() && a.budowle.is_empty();
                let tempo = if spokoj { 0.25 } else { a.z.tempo_klatek };
                if dt >= tempo - 0.004 {
                    a.ostatnio = Instant::now();
                    a.krok(dt);
                    // Gdy nic się nie rusza, procesor też może spać. Tylko przy zmianie, bo ustawienie liczy czas od nowa.
                    if a.wolny_zegar != (tempo > 0.2) {
                        a.wolny_zegar = !a.wolny_zegar;
                        unsafe { SetTimer(Some(h), 1, if a.wolny_zegar { 250 } else { 15 }, None) };
                    }
                }
            });
        }
        polecenia::WM_MYSZ => polecenia::ustaw_mysz(wp.0, lp.0),
        WM_POLECENIE => {
            if let Some(p) = Polecenie::z_liczby(wp.0) {
                z_app(|a| a.wykonaj(p, lp.0 as usize));
            }
        }
        WM_ZASOBNIK => match lp.0 as u32 {
            WM_LBUTTONUP => {
                if z_app(|a| a.pokaz_zwierzaka()) == Some(false) {
                    uruchom_siebie(&["--okno"]);
                }
            }
            WM_RBUTTONUP => menu(h),
            _ => {}
        },
        WM_LBUTTONDOWN => {
            let k = kursor();
            z_app(|a| {
                unsafe { SetCapture(h) };
                a.chwyt = if h == a.zw.h && (a.z.nie_odda() || a.z.klik_zabawy(k)) {
                    None
                } else if h == a.zw.h {
                    Some(Chwyt::Zwierzak { start: k, kiedy: Instant::now() })
                } else if h == a.dom.h {
                    Some(Chwyt::Domek { start: k, domek: a.z.domek, ruszony: false })
                } else if a.ob.as_ref().is_some_and(|o| o.h == h) {
                    a.z.klik_obrazka();
                    None
                } else if h == a.rz.h {
                    a.z.podnies_rzecz();
                    Some(Chwyt::Rzecz)
                } else if a.pokrywy.iter().any(|p| p.o.h == h) {
                    // Garść zebranego śniegu: przytrzymaj, zamachnij się i puść.
                    if a.z.ust.ukryty {
                        return;
                    }
                    let s = a.z.s;
                    a.z.kop(k, 24.0 * s);
                    a.z.sniezka();
                    if !std::mem::replace(&mut a.podpowiedz_kuli, true) {
                        a.z.mow("Tocz kulę po śniegu, a urośnie. Puść spokojnie, żeby ją odłożyć, albo zamachnij się i rzuć!");
                    }
                    Some(Chwyt::Rzecz)
                } else if let Some(nr) = a.budowle.iter().position(|o| o.h == h) {
                    let Some(b) = a.z.budowle.get(nr) else { return };
                    if b.gotowy() {
                        Some(Chwyt::Budowla { nr, start: k, skad: (b.x, b.y), ruszony: false })
                    } else {
                        a.z.chwyc_kule(nr);
                        Some(Chwyt::Rzecz)
                    }
                } else {
                    // Kliknięty dymek znika.
                    a.z.zamknij_dymek();
                    None
                };
            });
        }
        // Mysz zabrał ktoś inny (UAC, blokada ekranu), więc puszczenie już nie przyjdzie.
        WM_CAPTURECHANGED => {
            z_app(|a| if matches!(a.chwyt, Some(Chwyt::Domek { .. } | Chwyt::Budowla { .. })) { a.chwyt = None });
        }
        WM_LBUTTONUP => {
            let k = kursor();
            z_app(|a| {
                let _ = unsafe { ReleaseCapture() };
                match a.chwyt.take() {
                    Some(Chwyt::Zwierzak { .. }) if a.z.trzymany() => a.z.pusc(),
                    Some(Chwyt::Zwierzak { .. }) => a.z.poglaszcz(),
                    Some(Chwyt::Domek { ruszony: false, .. }) => {
                        let (m, (p, r)) = (a.miejsce_domku(), a.przyciski());
                        let trafiony = p.iter().position(|q| (q.0 + m.0 - k.0).hypot(q.1 + m.1 - k.1) < r * 1.4);
                        match trafiony {
                            _ if a.z.zwiniety => a.z.zwin_domek(false),
                            Some(0) => a.z.zwin_domek(true),
                            Some(_) => {
                                a.zmien(|u| u.domek = false);
                                a.z.mow("Domek schowany. Wróci, gdy klikniesz mnie prawym przyciskiem i zaznaczysz „Domek na ekranie”.");
                            }
                            None if a.z.klik_choinki(k) => {}
                            // Kliknięty bałwan się rozsypuje, a kliknięty kopczyk zaprasza do lepienia nowego.
                            None if a.z.zima && k.0 < m.0 + (a.z.lewy_domku() - 12.0) * a.z.s * 1.6 => {
                                if !a.z.rozwal_balwana() && a.z.balwan < 0.3 {
                                    a.wykonaj(Polecenie::Balwan, 0);
                                }
                            }
                            // Schowany zwierzak wychodzi na kliknięcie swojego domku.
                            None if a.z.ust.ukryty => {
                                a.pokaz_zwierzaka();
                                a.z.klik_domku();
                            }
                            None => a.z.klik_domku(),
                        }
                    }
                    Some(Chwyt::Domek { .. }) => a.zapisz_pamiec(),
                    Some(Chwyt::Rzecz) => a.z.rzuc(),
                    Some(Chwyt::Budowla { nr, ruszony: false, .. }) => a.z.rozwal_budowle(nr),
                    Some(Chwyt::Budowla { .. }) => {}
                    None => {}
                }
            });
        }
        WM_MOUSEMOVE => {
            let k = kursor();
            z_app(|a| {
                let d = (k.0 - a.ostatni_ruch.0).hypot(k.1 - a.ostatni_ruch.1);
                a.ostatni_ruch = k;
                if h == a.zw.h && a.chwyt.is_none() && d < 80.0 {
                    a.z.glaszcze(d);
                }
            });
        }
        WM_RBUTTONUP => menu(h),
        WM_MOUSEACTIVATE => return LRESULT(MA_NOACTIVATE as isize),
        WM_QUERYENDSESSION => {
            z_app(|a| a.zapisz_pamiec());
            return LRESULT(1);
        }
        m if m == *PASEK_WSTAL => { z_app(|a| if h == a.zw.h { a.ustaw_ikone(NIM_ADD) }); }
        _ => return unsafe { DefWindowProcW(h, m, wp, lp) },
    }
    LRESULT(0)
}

pub fn dziala() -> bool {
    polecenia::zwierzak_dziala()
}

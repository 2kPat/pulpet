//! Ręce zwierzaka w Windows: cudze okna, ikony pulpitu, kursor i stan komputera.
use crate::{
    plotno::P,
    silnik::{Ikona, Okno, Prostokat, Skrytka, Swiat},
};
use std::{collections::HashMap, ffi::c_void, sync::atomic::{AtomicBool, Ordering::Relaxed}, thread::JoinHandle, time::{Duration, Instant}};
use windows::{
    Win32::{
        Foundation::{HWND, LPARAM, POINT, RECT, SIZE},
        Graphics::{
            Dwm::{DWMWA_CLOAKED, DWMWA_EXTENDED_FRAME_BOUNDS, DwmGetWindowAttribute},
            Gdi::*,
        },
        Storage::FileSystem::GetDiskFreeSpaceExW,
        System::{
            Com::{CLSCTX_INPROC_SERVER, CLSCTX_LOCAL_SERVER, COINIT_APARTMENTTHREADED, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx, CoTaskMemFree, CoUninitialize, IServiceProvider},
            Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS},
            SystemServices::SFGAO_LINK,
            SystemInformation::{GetTickCount64, GlobalMemoryStatusEx, MEMORYSTATUSEX},
            Threading::GetCurrentProcessId,
            Variant::VARIANT,
        },
        UI::{
            Accessibility::{CUIAutomation, IUIAutomation, TreeScope_Descendants, UIA_BoundingRectanglePropertyId, UIA_ClassNamePropertyId},
            Shell::{
                Common::ITEMIDLIST, IFolderView, IFolderView2, ILGetSize, IShellBrowser, IShellItem, IShellItemImageFactory, IShellWindows, SID_STopLevelBrowser,
                SIGDN_DESKTOPABSOLUTEPARSING, SIIGBF_RESIZETOFIT, SVGIO_ALLVIEW, SVSI_POSITIONITEM, SWC_DESKTOP, SWFO_NEEDDISPATCH, ShellWindows,
            },
            WindowsAndMessaging::*,
        },
    },
    core::{BOOL, Interface, w},
};

#[derive(Default)]
pub struct Pulpit {
    /// O ile widoczna krawędź okna różni się od tej, którą rozumie SetWindowPos.
    ramki: HashMap<isize, (i32, i32)>,
    /// Ikony, które stoją przez zwierzaka gdzie indziej.
    pub ruszone: Vec<Ruszona>,
    /// To samo z wersji do 1.7: identyfikator powłoki i pierwotne miejsce.
    pub stare: Vec<(Vec<u8>, i32, i32)>,
    /// Gdzie mają stać ikony, dla każdego zestawu monitorów osobno. Dopisuje to, co ktoś przełożył ręką, a nie zwierzak ani Windows.
    pub zapamietane: Vec<([i32; 4], Uklad)>,
    /// Pulpit przy ostatnim spojrzeniu: co od tamtej pory zmieniło miejsce, to ktoś przełożył.
    widziane: Option<Uklad>,
    /// Monitory i Eksplorator, przy których `widziane` coś znaczy; po ich zmianie Windows sam przestawia ikony.
    klucz: ([i32; 4], isize),
    spojrzy: Option<Instant>,
    patrzy: Option<JoinHandle<Option<Uklad>>>,
    /// Cały pulpit tuż przed ruszeniem ikony i kiedy zwierzak ostatnio ją przesunął.
    przed: Option<(Uklad, Instant)>,
    /// Ile razy coś przestawił od ostatniego sprzątania.
    pub psoty: u8,
    widok: Option<IFolderView>,
    ikony: Vec<Pidl>,
    /// Trwa gra, w której samo ruszanie myszą uchodzi za oszustwo.
    pub nie_rusza_myszy: bool,
    /// Lewy przycisk: czy jest wciśnięty i czy właśnie poszedł w dół, gdziekolwiek na ekranie.
    lewy: bool,
    klik: bool,
    /// Odczyt ikon w tle: od kiedy, czy z obrazkami i co wyszło (ikony i zmierzone przesunięcie obrazka).
    czyta: Option<(Instant, bool, JoinHandle<(Vec<Skrytka>, (i32, i32))>)>,
    przesuniecie: (i32, i32),
    pasek: Option<(Instant, JoinHandle<Vec<Prostokat>>)>,
}

pub type Miejsce = (i32, i32);
/// Nazwa ikony i gdzie stoi.
pub type Uklad = Vec<(String, Miejsce)>;

#[derive(Clone, PartialEq, Debug, serde::Serialize, serde::Deserialize)]
pub struct Ruszona {
    kto: String,
    bylo: Miejsce,
    jest: Miejsce,
    /// Ktoś nie chciał jej odkładać: zwierzak już o nią nie pyta, ale na prośbę dalej ją odłoży.
    #[serde(default)]
    zostaje: bool,
    /// Przy jakich monitorach to było; przy innych te same liczby znaczą inne miejsce.
    #[serde(default)]
    ekran: [i32; 4],
}
/// Porównuje pulpit sprzed ruszenia ikony i po nim. Windows wyrównuje ikony do siatki i zajęte miejsce zwalnia, spychając sąsiadkę,
/// więc zapamiętać trzeba każdą, która zmieniła miejsce, a nie tylko tę ciągniętą.
fn dopisz_ruszone(ruszone: &mut Vec<Ruszona>, przed: &Uklad, po: &Uklad, ekran: [i32; 4]) -> bool {
    let mut cos = false;
    for (kto, jest) in po {
        let Some((_, bylo)) = przed.iter().find(|p| p.0 == *kto && p.1 != *jest) else { continue };
        cos = true;
        match ruszone.iter_mut().find(|r| r.kto == *kto) {
            Some(r) => {
                // W międzyczasie ktoś przełożył ją sam i tam jest teraz jej miejsce.
                if r.jest != *bylo || r.ekran != ekran {
                    r.bylo = *bylo;
                }
                (r.jest, r.zostaje, r.ekran) = (*jest, false, ekran);
            }
            None => ruszone.push(Ruszona { kto: kto.clone(), bylo: *bylo, jest: *jest, zostaje: false, ekran }),
        }
    }
    ruszone.retain(|r| r.bylo != r.jest);
    cos
}
/// Gdzie ma stanąć każda ikona: ruszone przez zwierzaka tam, gdzie były, a przełożone potem ręką i cała reszta tam, gdzie są.
/// Gdy na dawnym miejscu stoi już coś innego, zamieniają się, bo Windows zepchnąłby to byle gdzie.
fn docelowy(ruszone: &[Ruszona], teraz: &Uklad) -> Uklad {
    let mut cel = teraz.clone();
    for (n, r) in ruszone.iter().enumerate() {
        // Gdy dwie stały kiedyś w tym samym miejscu, wraca tam ta ruszona wcześniej, a druga zostaje.
        let zajete = ruszone[..n].iter().any(|q| q.bylo == r.bylo && teraz.contains(&(q.kto.clone(), q.jest)));
        if !zajete && let Some(i) = teraz.iter().position(|t| t.0 == r.kto && t.1 == r.jest) {
            cel[i].1 = r.bylo;
        }
    }
    let wraca: Vec<_> = (0..cel.len()).filter(|i| cel[*i].1 != teraz[*i].1).collect();
    for r in wraca {
        // Ikony leżące teraz jedna na drugiej nie mają się na co zamienić, dlatego obie pętle mają koniec.
        for _ in 0..cel.len() {
            let Some(zajmuje) = (0..cel.len()).find(|i| cel[*i].1 == cel[r].1 && cel[*i].1 == teraz[*i].1) else { break };
            // Wolne po powracającej, a jeśli wraca tam ktoś inny, to po nim, i tak do skutku.
            let mut wolne = teraz[r].1;
            for _ in 0..cel.len() {
                let Some(n) = (0..cel.len()).find(|i| *i != zajmuje && cel[*i].1 == wolne) else { break };
                if teraz[n].1 == wolne {
                    break;
                }
                wolne = teraz[n].1;
            }
            cel[zajmuje].1 = wolne;
        }
    }
    cel
}

/// Ile da się przesunąć ikonę w lewo i w prawo, zanim wjedzie na inną.
fn wolne_obok((x, y): P, wszystkie: &[P], (dx, dy): P) -> (f32, f32) {
    let odstepy = wszystkie.iter().filter(|i| (i.1 - y).abs() < dy).map(|i| i.0 - x);
    let po = |strona: f32| odstepy.clone().map(|d| d * strona).filter(|d| *d > 1.0).fold(f32::MAX, f32::min) - dx;
    (po(-1.0), po(1.0))
}

struct Pidl(*mut ITEMIDLIST);
impl Drop for Pidl {
    fn drop(&mut self) {
        unsafe { CoTaskMemFree(Some(self.0 as *const c_void)) }
    }
}
impl Pidl {
    fn bajty(&self) -> Vec<u8> {
        unsafe { std::slice::from_raw_parts(self.0 as *const u8, ILGetSize(Some(self.0)) as usize).to_vec() }
    }
}

fn hwnd(id: isize) -> HWND {
    HWND(id as *mut c_void)
}
pub fn klasa(h: HWND) -> String {
    let mut b = [0u16; 64];
    let n = unsafe { GetClassNameW(h, &mut b) };
    String::from_utf16_lossy(&b[..n.max(0) as usize])
}

/// Windows trzyma niewidzialne okna wielkości ekranu, które udają widoczne, a płachta do rysowania jest nasza.
pub fn cudze_i_widoczne(h: HWND) -> bool {
    let (mut ukryte, mut pid) = (0u32, 0);
    unsafe {
        let _ = DwmGetWindowAttribute(h, DWMWA_CLOAKED, &mut ukryte as *mut _ as *mut c_void, 4);
        GetWindowThreadProcessId(h, Some(&mut pid));
        ukryte == 0 && pid != GetCurrentProcessId()
    }
}

impl Swiat for Pulpit {
    /// Zwykłe, widoczne okna od najwyższego.
    fn okna(&mut self) -> Vec<Okno> {
        unsafe extern "system" fn zbierz(h: HWND, l: LPARAM) -> BOOL {
            unsafe { (*(l.0 as *mut Vec<HWND>)).push(h) };
            true.into()
        }
        let mut wszystkie: Vec<HWND> = vec![];
        let mut wynik = vec![];
        self.ramki.clear();
        unsafe {
            let _ = EnumWindows(Some(zbierz), LPARAM(&mut wszystkie as *mut _ as isize));
            let aktywne = GetForegroundWindow();
            for h in wszystkie {
                let styl = WINDOW_EX_STYLE(GetWindowLongPtrW(h, GWL_EXSTYLE) as u32);
                let mut pid = 0;
                GetWindowThreadProcessId(h, Some(&mut pid));
                if !IsWindowVisible(h).as_bool()
                    || IsIconic(h).as_bool()
                    || GetWindowTextLengthW(h) == 0
                    || styl.contains(WS_EX_TOOLWINDOW)
                    || styl.contains(WS_EX_NOACTIVATE)
                    // Nakładki, przez które przelatują kliknięcia, niczego nie zasłaniają.
                    || styl.contains(WS_EX_TRANSPARENT)
                    || pid == GetCurrentProcessId()
                    || matches!(klasa(h).as_str(), "Progman" | "WorkerW" | "Shell_TrayWnd")
                {
                    continue;
                }
                let mut ukryte = 0u32;
                let _ = DwmGetWindowAttribute(h, DWMWA_CLOAKED, &mut ukryte as *mut _ as *mut c_void, 4);
                let (mut w, mut r) = (RECT::default(), RECT::default());
                if ukryte != 0
                    || GetWindowRect(h, &mut w).is_err()
                    || DwmGetWindowAttribute(h, DWMWA_EXTENDED_FRAME_BOUNDS, &mut r as *mut _ as *mut c_void, 16).is_err()
                    || r.right - r.left < 160
                    || r.bottom - r.top < 120
                {
                    continue;
                }
                self.ramki.insert(h.0 as isize, (r.left - w.left, r.top - w.top));
                wynik.push(Okno {
                    id: h.0 as isize,
                    r: Prostokat { x0: r.left as f32, y0: r.top as f32, x1: r.right as f32, y1: r.bottom as f32 },
                    powiekszone: IsZoomed(h).as_bool(),
                    aktywne: h == aktywne,
                });
            }
        }
        wynik
    }
    fn okno(&mut self, id: isize) -> Option<Okno> {
        let (h, mut r) = (hwnd(id), RECT::default());
        unsafe {
            if !IsWindowVisible(h).as_bool() || IsIconic(h).as_bool() || DwmGetWindowAttribute(h, DWMWA_EXTENDED_FRAME_BOUNDS, &mut r as *mut _ as *mut c_void, 16).is_err() {
                return None;
            }
            let r = Prostokat { x0: r.left as f32, y0: r.top as f32, x1: r.right as f32, y1: r.bottom as f32 };
            Some(Okno { id, r, powiekszone: IsZoomed(h).as_bool(), aktywne: h == GetForegroundWindow() })
        }
    }
    fn ustaw_okno(&mut self, id: isize, x: f32, y: f32) {
        // Okna, którego nie było w ostatnim spisie, też nie wolno przesunąć o szerokość niewidocznej ramki.
        let (dx, dy) = self.ramki.get(&id).copied().unwrap_or_else(|| {
            let (mut r, mut w) = (RECT::default(), RECT::default());
            let zna = unsafe { GetWindowRect(hwnd(id), &mut w).is_ok() && DwmGetWindowAttribute(hwnd(id), DWMWA_EXTENDED_FRAME_BOUNDS, &mut r as *mut _ as *mut c_void, 16).is_ok() };
            if zna { (r.left - w.left, r.top - w.top) } else { (0, 0) }
        });
        let f = SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE | SWP_ASYNCWINDOWPOS;
        let _ = unsafe { SetWindowPos(hwnd(id), None, x as i32 - dx, y as i32 - dy, 0, 0, f) };
    }
    fn minimalizuj(&mut self, id: isize) {
        let _ = unsafe { ShowWindowAsync(hwnd(id), SW_MINIMIZE) };
    }
    /// Ikony pulpitu, których akurat nic nie zasłania.
    fn ikony(&mut self) -> Vec<Ikona> {
        // Drugi zwierzak właśnie którąś ciągnie, a numery ikon są wspólne.
        if self.przed.as_ref().is_some_and(|p| p.1.elapsed().as_secs_f32() < 1.0) {
            return vec![];
        }
        self.rozlicz();
        self.ikony.clear();
        self.wczytaj_ikony().unwrap_or_default()
    }
    /// Dwie wycieczki ikon wystarczą; następne dopiero, gdy ktoś posprząta albo powie, że może tak zostać.
    fn dosc_ikon(&self) -> bool {
        self.psoty >= DOSC_PSOT
    }
    fn ustaw_ikone(&mut self, id: usize, (x, y): P) {
        let (Some(w), Some(_)) = (&self.widok, self.ikony.get(id)) else { return };
        unsafe {
            // Bez zapisanych miejsc nie dałoby się posprzątać.
            match &mut self.przed {
                Some(p) => p.1 = Instant::now(),
                None => {
                    let Ok(u) = uklad(w) else { return };
                    let u: Uklad = u.into_iter().map(|(kto, _, m)| (kto, m)).collect();
                    self.przed = Some((u.clone(), Instant::now()));
                    // Ostatnia chwila, żeby odróżnić cudze zmiany od własnych. Odczyt w toku mógłby trafić w połowę ciągnięcia.
                    self.patrzy = None;
                    if self.widziane.is_some() && !EKRAN_DRGNAL.load(Relaxed) && self.klucz == klucz_pulpitu() {
                        self.naucz(u);
                    }
                }
            }
            let (Some(w), Some(p)) = (&self.widok, self.ikony.get(id)) else { return };
            let (ox, oy) = poczatek_pulpitu();
            let cel = POINT { x: x as i32 - ox - IKONA, y: y as i32 - oy - IKONA };
            let _ = w.SelectAndPositionItems(1, &(p.0 as *const ITEMIDLIST), Some(&cel), SVSI_POSITIONITEM.0 as u32);
        }
    }
    /// Eksplorator odpowiada czasem długo, więc czyta go osobny wątek; zawieszonego nie pyta drugi raz.
    fn skrytki(&mut self, z_obrazkami: bool) -> Option<Vec<Skrytka>> {
        if self.czyta.as_ref().is_some_and(|c| !c.2.is_finished()) {
            return None;
        }
        match self.czyta.take() {
            // Dawno porzucona odpowiedź mówiłaby o ikonach, które mogły się już przesunąć.
            Some((kiedy, z, w)) if z == z_obrazkami && kiedy.elapsed().as_secs() < 5 => {
                let (ikony, o) = w.join().ok()?;
                self.przesuniecie = o;
                Some(ikony)
            }
            _ => {
                self.czyta = Some((Instant::now(), z_obrazkami, std::thread::spawn({ let o = self.przesuniecie; move || czytaj_skrytki(z_obrazkami, o) })));
                None
            }
        }
    }
    fn pasek(&mut self) -> Option<Vec<Prostokat>> {
        if self.pasek.as_ref().is_some_and(|p| !p.1.is_finished()) {
            return None;
        }
        match self.pasek.take() {
            Some((kiedy, w)) if kiedy.elapsed().as_secs() < 5 => Some(w.join().unwrap_or_default()),
            _ => {
                self.pasek = Some((Instant::now(), std::thread::spawn(|| unsafe { ikony_paska() })));
                None
            }
        }
    }
    fn widac_pulpit(&mut self, (x, y): P) -> Option<bool> {
        unsafe {
            let h = GetAncestor(WindowFromPoint(POINT { x: x as i32, y: y as i32 }), GA_ROOT);
            let mut pid = 0;
            GetWindowThreadProcessId(h, Some(&mut pid));
            (pid != GetCurrentProcessId()).then(|| matches!(klasa(h).as_str(), "Progman" | "WorkerW"))
        }
    }
    fn klik(&mut self) -> bool {
        self.klik
    }
    fn ustaw_kursor(&mut self, (x, y): P) {
        if self.nie_rusza_myszy {
            return;
        }
        if crate::polecenia::mysz().is_some() {
            return crate::polecenia::przesun_mysz((x, y));
        }
        let _ = unsafe { SetCursorPos(x as i32, y as i32) };
    }
}

pub const DOSC_PSOT: u8 = 2;
/// Od rogu ikony do jej środka.
const IKONA: i32 = 36;

/// Prostokąt wszystkich monitorów razem.
fn monitory() -> [i32; 4] {
    unsafe { [SM_XVIRTUALSCREEN, SM_YVIRTUALSCREEN, SM_CXVIRTUALSCREEN, SM_CYVIRTUALSCREEN].map(|m| GetSystemMetrics(m)) }
}
fn poczatek_pulpitu() -> (i32, i32) {
    unsafe { (GetSystemMetrics(SM_XVIRTUALSCREEN), GetSystemMetrics(SM_YVIRTUALSCREEN)) }
}

/// Wszystkie ikony pulpitu, także zasłonięte.
fn uklad(w: &IFolderView) -> windows::core::Result<Vec<(String, Pidl, Miejsce)>> {
    unsafe {
        let nazwy: IFolderView2 = w.cast()?;
        (0..w.ItemCount(SVGIO_ALLVIEW)?)
            .map(|i| {
                let p = Pidl(w.Item(i)?);
                let m = w.GetItemPosition(p.0)?;
                let n = nazwy.GetItem::<IShellItem>(i)?.GetDisplayName(SIGDN_DESKTOPABSOLUTEPARSING)?;
                let kto = String::from_utf16_lossy(n.as_wide());
                CoTaskMemFree(Some(n.0 as *const c_void));
                Ok((kto, p, (m.x, m.y)))
            })
            .collect()
    }
}

/// Gdzie na pasku zadań stoją ikony programów; pyta tylko o ich miejsce, nie o nazwy.
unsafe fn ikony_paska() -> Vec<Prostokat> {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        let mut paski: Vec<HWND> = FindWindowW(w!("Shell_TrayWnd"), None).into_iter().collect();
        let mut h = None;
        while let Ok(n) = FindWindowExW(None, h, w!("Shell_SecondaryTrayWnd"), None) {
            paski.push(n);
            h = Some(n);
        }
        let mut v = vec![];
        for h in paski.into_iter().filter(|h| IsWindowVisible(*h).as_bool()) {
            let na = |r: RECT| Prostokat { x0: r.left as f32, y0: r.top as f32, x1: r.right as f32, y1: r.bottom as f32 };
            let ikony = || -> windows::core::Result<Vec<Prostokat>> {
                let u: IUIAutomation = CoCreateInstance(&CUIAutomation, None, CLSCTX_INPROC_SERVER)?;
                let guziki = u.CreatePropertyCondition(UIA_ClassNamePropertyId, &VARIANT::from("Taskbar.TaskListButtonAutomationPeer"))?;
                let pamiec = u.CreateCacheRequest()?;
                pamiec.AddProperty(UIA_BoundingRectanglePropertyId)?;
                let v = u.ElementFromHandle(h)?.FindAllBuildCache(TreeScope_Descendants, &guziki, &pamiec)?;
                (0..v.Length()?).map(|i| Ok(na(v.GetElement(i)?.CachedBoundingRectangle()?))).collect()
            };
            let ikony = ikony().unwrap_or_default();
            let mut r = RECT::default();
            // shortcut: pasek z Windows 10 nie zna tych guzików, więc zwierzak wygląda tam w trzech stałych miejscach.
            if ikony.is_empty() && GetWindowRect(h, &mut r).is_ok() {
                let (r, bok) = (na(r), 24.0);
                v.extend([0.3, 0.5, 0.7].map(|k| { let x = r.x0 + (r.x1 - r.x0) * k; Prostokat { x0: x - bok, x1: x + bok, ..r } }));
            }
            v.extend(ikony.into_iter().filter(|r| r.x1 > r.x0));
        }
        v
    }
}
/// Miejsca wszystkich ikon pulpitu, także zasłoniętych, a z obrazkami: osiem wylosowanych razem z kształtem.
/// `o` to przesunięcie obrazka względem miejsca, które podaje powłoka; zależy od rozmiaru ikon, więc mierzy się je przy obrazkach.
/// Pusto, gdy ikony są ukryte albo pulpit nie odpowiada.
fn czytaj_skrytki(z_obrazkami: bool, o: (i32, i32)) -> (Vec<Skrytka>, (i32, i32)) {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let w = skrytki_z_pulpitu(z_obrazkami, o).unwrap_or_default();
        CoUninitialize();
        w
    }
}
unsafe fn skrytki_z_pulpitu(z_obrazkami: bool, mut o: (i32, i32)) -> windows::core::Result<(Vec<Skrytka>, (i32, i32))> {
    unsafe {
        let okna: IShellWindows = CoCreateInstance(&ShellWindows, None, CLSCTX_LOCAL_SERVER)?;
        let mut h = 0;
        let pulpit = okna.FindWindowSW(&VARIANT::from(0i32), &VARIANT::default(), SWC_DESKTOP, &mut h, SWFO_NEEDDISPATCH)?;
        let przegladarka: IShellBrowser = pulpit.cast::<IServiceProvider>()?.QueryService(&SID_STopLevelBrowser)?;
        let widok = przegladarka.QueryActiveShellView()?;
        let lista = FindWindowExW(Some(widok.GetWindow()?), None, w!("SysListView32"), None)?;
        if !IsWindowVisible(lista).as_bool() {
            return Ok(Default::default());
        }
        let w: IFolderView2 = widok.cast()?;
        let (mut tryb, mut bok) = (Default::default(), 0);
        w.GetViewModeAndIconSize(&mut tryb, &mut bok)?;
        let (ox, oy) = poczatek_pulpitu();
        let mut miejsca = vec![];
        for i in 0..w.ItemCount(SVGIO_ALLVIEW)? {
            let m = w.GetItemPosition(Pidl(w.Item(i)?).0)?;
            miejsca.push((m.x, m.y));
        }
        let mut maski = vec![vec![]; miejsca.len()];
        if z_obrazkami {
            let mut kolej: Vec<usize> = (0..miejsca.len()).collect();
            fastrand::shuffle(&mut kolej);
            let dc = GetDC(Some(lista));
            let probki: Vec<_> = kolej.into_iter().take(8).filter_map(|i| Some((i, obrazek(&w, i as i32, bok)?, spod_okien(dc, miejsca[i], bok)?))).collect();
            ReleaseDC(Some(lista), dc);
            let blad = |p: &(usize, Vec<u8>, Vec<u8>), o: (i32, i32)| {
                let pelne = (0..bok * bok).filter(|q| p.1[(q * 4 + 3) as usize] > 250);
                let (mut suma, mut ile) = (0, 1);
                for q in pelne {
                    let e = ((q / bok + ZAPAS + o.1) * (bok + 2 * ZAPAS) + q % bok + ZAPAS + o.0) * 4;
                    suma += (0..3).map(|c| p.1[(q * 4 + c) as usize].abs_diff(p.2[(e + c) as usize]) as i32).sum::<i32>();
                    ile += 3;
                }
                suma / ile
            };
            // Wszystkie ikony leżą tak samo, więc wygrywa przesunięcie najlepsze dla wszystkich naraz.
            let kandydaci = (-ZAPAS..=ZAPAS).flat_map(|y| (-ZAPAS..=ZAPAS).map(move |x| (x, y)));
            if !probki.is_empty() {
                o = kandydaci.min_by_key(|o| probki.iter().map(|p| blad(p, *o)).sum::<i32>()).unwrap_or(o);
            }
            for p in &probki {
                // Obrazek, którego na pulpicie nie widać w tym miejscu, wyciąłby zwierzaka źle.
                if blad(p, o) < 45 {
                    maski[p.0] = p.1.chunks_exact(4).map(|q| q[3]).collect();
                }
            }
        }
        let skrytka = |(m, maska): ((i32, i32), Vec<u8>)| {
            let (x, y) = ((m.0 + ox + o.0) as f32, (m.1 + oy + o.1) as f32);
            Skrytka { r: Prostokat { x0: x, y0: y, x1: x + bok as f32, y1: y + bok as f32 }, maska }
        };
        Ok((miejsca.into_iter().zip(maski).map(skrytka).collect(), o))
    }
}
/// O tyle pikseli w każdą stronę szuka obrazka ikony wokół miejsca, które podaje powłoka.
const ZAPAS: i32 = 12;

unsafe fn piksele(dc: HDC, bmp: HBITMAP, (w, h): (i32, i32)) -> Option<Vec<u8>> {
    unsafe {
        let mut px = vec![0u8; (w * h * 4) as usize];
        let mut info = BITMAPINFO { bmiHeader: BITMAPINFOHEADER { biSize: size_of::<BITMAPINFOHEADER>() as u32, biWidth: w, biHeight: -h, biPlanes: 1, biBitCount: 32, biCompression: BI_RGB.0, ..Default::default() }, ..Default::default() };
        (GetDIBits(dc, bmp, 0, h as u32, Some(px.as_mut_ptr().cast()), &mut info, DIB_RGB_COLORS) == h).then_some(px)
    }
}
/// Obrazek ikony z przezroczystością. Nic, gdy nie jest kwadratem, jak miniatura zdjęcia.
unsafe fn obrazek(w: &IFolderView2, i: i32, bok: i32) -> Option<Vec<u8>> {
    unsafe {
        let bmp = w.GetItem::<IShellItemImageFactory>(i).ok()?.GetImage(SIZE { cx: bok, cy: bok }, SIIGBF_RESIZETOFIT).ok()?;
        let mut b = BITMAP::default();
        GetObjectW(bmp.into(), size_of::<BITMAP>() as i32, Some(&mut b as *mut _ as *mut c_void));
        let dc = GetDC(None);
        let px = if (b.bmWidth, b.bmHeight, b.bmBitsPixel) == (bok, bok, 32) { piksele(dc, bmp, (bok, bok)) } else { None };
        ReleaseDC(None, dc);
        let _ = DeleteObject(bmp.into());
        let mut px = px?;
        // Strzałki skrótu nie ma na obrazku, a leży w lewym dolnym rogu ikony.
        if w.GetItem::<IShellItem>(i).and_then(|s| s.GetAttributes(SFGAO_LINK)).is_ok_and(|a| a.contains(SFGAO_LINK)) {
            for q in (0..bok * bok).filter(|q| q % bok < bok / 3 && q / bok >= bok - bok / 3) {
                let a = &mut px[(q * 4 + 3) as usize];
                // 250, a nie 255: przy porównaniu z pulpitem te piksele się nie liczą.
                *a = (*a).max(250);
            }
        }
        Some(px)
    }
}
/// Kawałek pulpitu z ikoną; Windows pamięta go także wtedy, gdy leżą na nim okna.
unsafe fn spod_okien(pulpit: HDC, (x, y): (i32, i32), bok: i32) -> Option<Vec<u8>> {
    unsafe {
        let n = bok + 2 * ZAPAS;
        let (dc, bmp) = (CreateCompatibleDC(Some(pulpit)), CreateCompatibleBitmap(pulpit, n, n));
        let stara = SelectObject(dc, bmp.into());
        let ok = BitBlt(dc, 0, 0, n, n, Some(pulpit), x - ZAPAS, y - ZAPAS, SRCCOPY).is_ok();
        SelectObject(dc, stara);
        let px = if ok { piksele(dc, bmp, (n, n)) } else { None };
        let _ = DeleteDC(dc);
        let _ = DeleteObject(bmp.into());
        px
    }
}

impl Pulpit {
    /// Stan lewego przycisku, raz na klatkę; `stukniety`: ktoś zdążył go wcisnąć i puścić od poprzedniej.
    pub fn mysz(&mut self, lewy: bool, stukniety: bool) {
        self.klik = !std::mem::replace(&mut self.lewy, lewy) && (lewy || stukniety);
    }
    pub fn nowy(ruszone: Vec<Ruszona>, stare: Vec<(Vec<u8>, i32, i32)>, zapamietane: Vec<([i32; 4], Uklad)>, psoty: u8) -> Self {
        Pulpit { psoty, ruszone, stare, zapamietane, ..Default::default() }
    }
    /// Zwierzak puścił ikonę: zapamiętuje wszystko, co przez to zmieniło miejsce. `true` = coś doszło i trzeba to zapisać.
    pub fn rozlicz(&mut self) -> bool {
        let Some((przed, kiedy)) = &self.przed else { return false };
        // Eksplorator potrzebuje chwili, żeby wyrównać ikony do siatki.
        if kiedy.elapsed().as_secs_f32() < 0.3 {
            return false;
        }
        let Some(Ok(po)) = self.widok.as_ref().map(uklad) else {
            // Gdy pulpit akurat nie odpowiada, spróbuje za chwilę, ale po minucie to już nie jest skutek zwierzaka.
            self.przed.take_if(|p| p.1.elapsed().as_secs() > 60);
            return false;
        };
        let cos = dopisz_ruszone(&mut self.ruszone, przed, &po.into_iter().map(|(kto, _, m)| (kto, m)).collect(), monitory());
        self.przed = None;
        self.psoty += cos as u8;
        cos
    }
    /// Bez czekania na następną okazję: zaraz będą odkładane albo program się zamyka.
    pub fn rozlicz_teraz(&mut self) {
        if let Some((_, kiedy)) = &self.przed {
            std::thread::sleep(std::time::Duration::from_millis(320).saturating_sub(kiedy.elapsed()));
            self.rozlicz();
        }
    }
    /// Czy któraś z ikon, o które warto zapytać, dalej stoi tam, gdzie ją zostawił.
    pub fn jest_co_odlozyc(&mut self) -> bool {
        let _ = self.wczytaj_ikony();
        let Some(Ok(teraz)) = self.widok.as_ref().map(uklad) else { return false };
        let ekran = monitory();
        self.ruszone.iter().any(|r| !r.zostaje && r.ekran == ekran && teraz.iter().any(|t| t.0 == r.kto && t.2 == r.jest))
    }
    /// „Nie, nie odkładaj”: o te już nie pyta, ale dawne miejsca dalej pamięta.
    pub fn nie_pytaj(&mut self) {
        self.psoty = 0;
        self.ruszone.iter_mut().for_each(|r| r.zostaje = true);
    }
    /// Co dwie minuty zagląda w tle na pulpit i zapamiętuje, co ktoś poprzekładał. `true` = jest co zapisać.
    /// W czasie gry (`zajety`) pulpitu nie czyta, ale dalej uważa na zmiany ekranu.
    pub fn pilnuj_ukladu(&mut self, zajety: bool) -> bool {
        let klucz = klucz_pulpitu();
        if EKRAN_DRGNAL.swap(false, Relaxed) || klucz != self.klucz {
            self.klucz = klucz;
            self.ekran_sie_zmienil();
        }
        if zajety {
            self.patrzy = None;
        }
        if zajety || self.przed.is_some() {
            return false;
        }
        if let Some(p) = self.patrzy.take_if(|p| p.is_finished()) {
            return p.join().ok().flatten().is_some_and(|u| self.naucz(u));
        }
        if self.patrzy.is_none() && self.spojrzy.is_none_or(|s| s <= Instant::now()) {
            self.spojrzy = Some(Instant::now() + CO_ILE_PATRZY);
            self.patrzy = Some(std::thread::spawn(czytaj_uklad));
        }
        false
    }
    /// Windows po zmianie ekranu sam przestawia ikony i potrzebuje na to chwili. Tego, co wtedy zrobi, nikt nie przełożył ręką.
    fn ekran_sie_zmienil(&mut self) {
        (self.widziane, self.patrzy, self.spojrzy) = (None, None, Some(Instant::now() + Duration::from_secs(30)));
    }
    /// Ostatnie spojrzenie przed zamknięciem, bo po starcie nie będzie już z czym porównać.
    pub fn spojrz_teraz(&mut self) {
        if !EKRAN_DRGNAL.load(Relaxed) && self.widziane.is_some() && self.klucz == klucz_pulpitu() && let Some(u) = self.ulozenie().filter(|_| !self.windows_uklada()) {
            self.naucz(u);
        }
    }
    /// Porównuje pulpit z ostatnim spojrzeniem i dopisuje cudze zmiany. `true` = coś doszło.
    fn naucz(&mut self, teraz: Uklad) -> bool {
        let ekran = self.klucz.0;
        let widziane = self.widziane.replace(teraz.clone());
        let Some((_, z)) = self.zapamietane.iter_mut().find(|z| z.0 == ekran) else {
            // Pierwszy raz przy tych monitorach: tak jak stoi, tylko bez tego, co zwierzak zdążył poprzestawiać.
            let moje: Vec<_> = self.ruszone.iter().filter(|r| r.ekran == ekran).cloned().collect();
            self.zapamietane.push((ekran, docelowy(&moje, &teraz)));
            return true;
        };
        let przed = z.clone();
        let moja = |kto: &str, m: Miejsce| self.ruszone.iter().find(|r| r.kto == kto && r.jest == m && r.ekran == ekran);
        let przelozone: Vec<_> = teraz.iter().filter(|t| moja(&t.0, t.1).is_none() && widziane.iter().flatten().any(|w| w.0 == t.0 && w.1 != t.1)).cloned().collect();
        // Tyle naraz przestawia raczej Windows (skalowanie, rozmiar ikon, inny ekran) niż człowiek; taki porządek zapisuje przycisk.
        if przelozone.len() > 3 && przelozone.len() * 2 > teraz.len() {
            return false;
        }
        let dawne: Vec<_> = przelozone.iter().filter_map(|(kto, m)| z.iter_mut().find(|z| z.0 == *kto).map(|z| (*m, std::mem::replace(&mut z.1, *m)))).collect();
        // Gdy ktoś położył swoją w dziurze po innej, tamta dostaje w zamian miejsce, które się przez to zwolniło.
        for i in 0..z.len() {
            let (kto, m) = &z[i];
            if przelozone.iter().any(|p| p.0 == *kto) || !przelozone.iter().any(|p| p.1 == *m) || teraz.contains(&z[i]) || !teraz.iter().any(|t| t.0 == *kto) {
                continue;
            }
            let wolne = dawne.iter().filter(|d| d.0 == *m).chain(&dawne).map(|d| d.1).find(|w| !z.iter().any(|z| z.1 == *w));
            if let Some(w) = wolne {
                z[i].1 = w;
            }
        }
        for (kto, m) in &teraz {
            let m = moja(kto, *m).map_or(*m, |r| r.bylo);
            // Nowa ikona nie zabiera miejsca tej, która ma tam wrócić; przy odkładaniu trafi obok.
            if !z.iter().any(|z| z.0 == *kto || z.1 == m && teraz.iter().any(|t| t.0 == z.0)) {
                z.push((kto.clone(), m));
            }
        }
        // Przełożone ręką nie są już niczyją psotą.
        self.ruszone.retain(|r| r.ekran != ekran || !przelozone.iter().any(|p| p.0 == r.kto));
        // Skasowana ikona trzyma swoje miejsce tylko, dopóki nie stanie tam inna.
        let zajete: Vec<_> = z.iter().filter(|z| teraz.iter().any(|t| t.0 == z.0)).map(|z| z.1).collect();
        z.retain(|z| teraz.iter().any(|t| t.0 == z.0) || !zajete.contains(&z.1));
        *z != przed
    }
    fn wczytaj_ikony(&mut self) -> windows::core::Result<Vec<Ikona>> {
        unsafe {
            if self.widok.is_none() {
                let okna: IShellWindows = CoCreateInstance(&ShellWindows, None, CLSCTX_LOCAL_SERVER)?;
                let mut h = 0;
                let pulpit = okna.FindWindowSW(&VARIANT::from(0i32), &VARIANT::default(), SWC_DESKTOP, &mut h, SWFO_NEEDDISPATCH)?;
                let przegladarka: IShellBrowser = pulpit.cast::<IServiceProvider>()?.QueryService(&SID_STopLevelBrowser)?;
                self.widok = Some(przegladarka.QueryActiveShellView()?.cast()?);
            }
            let w = self.widok.clone().unwrap();
            let Ok(ile) = w.ItemCount(SVGIO_ALLVIEW) else {
                // Eksplorator się zrestartował; następnym razem połączy się od nowa.
                (self.widok, self.przed) = (None, None);
                return Ok(vec![]);
            };
            // Windows i tak cofnąłby ikonę.
            if self.windows_uklada() {
                return Ok(vec![]);
            }
            let (ox, oy) = poczatek_pulpitu();
            let (mut wynik, mut wszystkie) = (vec![], vec![]);
            for i in 0..ile {
                let p = Pidl(w.Item(i)?);
                let m = w.GetItemPosition(p.0)?;
                let srodek = POINT { x: m.x + ox + IKONA, y: m.y + oy + IKONA };
                let nad = GetAncestor(WindowFromPoint(srodek), GA_ROOT);
                // Próbna kopia widzi też zasłonięte ikony, żeby test nie musiał zwijać cudzych okien.
                let proba = cfg!(debug_assertions) && std::env::var_os("ZWIERZAK_PROBA").is_some();
                if proba || matches!(klasa(nad).as_str(), "Progman" | "WorkerW") {
                    wynik.push(Ikona { id: self.ikony.len(), srodek: (srodek.x as f32, srodek.y as f32), wolne: (0.0, 0.0) });
                    self.ikony.push(p);
                }
                wszystkie.push((srodek.x as f32, srodek.y as f32));
            }
            let mut odstep = POINT::default();
            w.GetSpacing(&mut odstep)?;
            for i in &mut wynik {
                i.wolne = wolne_obok(i.srodek, &wszystkie, (odstep.x as f32, odstep.y as f32));
            }
            Ok(wynik)
        }
    }
    /// Odkłada ikony tam, gdzie były; bez `wszystkie` pomija te, które ktoś pozwolił zostawić.
    /// Zwraca, ile ich wróciło i ile się nie udało, a ta druga liczba obejmuje też ruszone przy innych monitorach.
    pub fn ikony_na_miejsce(&mut self, wszystkie: bool) -> (usize, usize) {
        let ile = self.odloz_swoje(wszystkie);
        (self.patrzy, self.widziane) = (None, self.ulozenie());
        ile
    }
    /// Zapis całego układu wie więcej niż pamięć samej psoty: na dawnym miejscu mogło już stanąć coś położonego ręką.
    fn wedlug_zapisu(&mut self, ekran: [i32; 4]) {
        let Some((_, zapis)) = self.zapamietane.iter().find(|z| z.0 == ekran) else { return };
        for r in self.ruszone.iter_mut().filter(|r| r.ekran == ekran) {
            r.bylo = zapis.iter().find(|z| z.0 == r.kto).map_or(r.bylo, |z| z.1);
        }
    }
    fn odloz_swoje(&mut self, wszystkie: bool) -> (usize, usize) {
        self.rozlicz_teraz();
        self.psoty = 0;
        // „Tak” cofa same psoty, więc to, co ktoś przed chwilą przełożył ręką, ma zostać. „Odłóż ikony” cofa i to.
        if !wszystkie {
            self.spojrz_teraz();
        }
        self.wedlug_zapisu(monitory());
        let _ = self.wczytaj_ikony();
        // Po restarcie Eksploratora pierwsze wywołanie tylko zrywa stare połączenie.
        if self.widok.is_none() {
            let _ = self.wczytaj_ikony();
        }
        let Some(w) = &self.widok else { return (0, self.ruszone.len()) };
        let Ok(teraz) = uklad(w) else { return (0, self.ruszone.len()) };
        let ekran = monitory();
        // Stare wpisy nie mówią, gdzie zwierzak ikonę zostawił, więc cofa je tylko na wyraźną prośbę.
        if wszystkie {
            // Plik zmieniony między ruszeniami ma dwa takie wpisy i liczy się najstarszy.
            for (b, x, y) in std::mem::take(&mut self.stare) {
                if let Some((kto, _, m)) = teraz.iter().find(|(kto, p, _)| p.bajty() == b && !self.ruszone.iter().any(|r| r.kto == *kto)) {
                    self.ruszone.push(Ruszona { kto: kto.clone(), bylo: (x, y), jest: *m, zostaje: false, ekran });
                }
            }
        }
        let (moje, reszta): (Vec<_>, Vec<_>) = std::mem::take(&mut self.ruszone).into_iter().partition(|r| r.ekran == ekran && (wszystkie || !r.zostaje));
        let inny_ekran = reszta.iter().filter(|r| r.ekran != ekran && (wszystkie || !r.zostaje)).count();
        let cel = docelowy(&moje, &teraz.iter().map(|(kto, _, m)| (kto.clone(), *m)).collect());
        let ile = teraz.iter().filter(|(kto, _, m)| cel.iter().any(|c| c.0 == *kto && c.1 != *m)).count();
        let zle = ustaw(w, &cel, ile);
        // Uparte zostają na liście, żeby dało się spróbować jeszcze raz. Przełożone ręką z niej wypadają.
        self.ruszone = reszta;
        if zle > 0 && let Ok(koniec) = uklad(w) {
            for mut r in moje {
                let bylo = teraz.iter().any(|t| t.0 == r.kto && t.2 == r.jest);
                if bylo && let Some((_, _, m)) = koniec.iter().find(|k| k.0 == r.kto && !blisko(k.2, r.bylo)) {
                    r.jest = *m;
                    self.ruszone.push(r);
                }
            }
        }
        (ile - zle.min(ile), zle + inny_ekran)
    }
    /// Zapamiętuje, gdzie stoi każda ikona; zwraca ich liczbę, 0 = pulpit nie odpowiada.
    pub fn zapamietaj_ulozenie(&mut self) -> usize {
        self.rozlicz_teraz();
        let Some(teraz) = self.ulozenie() else { return 0 };
        let ekran = monitory();
        self.odlozone(ekran);
        self.zapamietane.retain(|z| z.0 != ekran);
        (self.patrzy, self.widziane) = (None, Some(teraz.clone()));
        let ile = teraz.len();
        self.zapamietane.push((ekran, teraz));
        ile
    }
    /// Odkłada wszystko, także to, co przestawił Windows: ile ikon wróciło i ile się nie udało.
    pub fn odloz_wszystko(&mut self) -> (usize, usize) {
        self.rozlicz_teraz();
        let ekran = monitory();
        if self.ulozenie().is_none() || !self.zapamietane.iter().any(|z| z.0 == ekran) {
            return self.ikony_na_miejsce(true);
        }
        // Psoty sprzed czasów, gdy pamiętał cały układ, trafiają do niego dopiero tutaj.
        if let (false, Some(Ok(teraz)), Some(z)) = (self.stare.is_empty(), self.widok.as_ref().map(uklad), self.zapamietane.iter_mut().find(|z| z.0 == ekran)) {
            for (b, x, y) in self.stare.drain(..).rev() {
                if let Some(z) = teraz.iter().find(|t| t.1.bajty() == b).and_then(|t| z.1.iter_mut().find(|z| z.0 == t.0)) {
                    z.1 = (x, y);
                }
            }
        }
        self.uloz_jak_zapamietane().unwrap_or_default()
    }
    /// Ustawia cały pulpit jak zapamiętany. `None` = przy tych monitorach nic nie zapamiętano.
    fn uloz_jak_zapamietane(&mut self) -> Option<(usize, usize)> {
        self.rozlicz_teraz();
        let ekran = monitory();
        let zapamietane = self.zapamietane.iter().find(|z| z.0 == ekran)?.1.clone();
        let Some(teraz) = self.ulozenie() else { return Some((0, zapamietane.len())) };
        let cel = jak_zapamietane(&zapamietane, &teraz);
        let ile = cel.iter().zip(&teraz).filter(|(c, t)| !blisko(c.1, t.1)).count();
        let zle = ustaw(self.widok.as_ref()?, &cel, ile);
        if zle == 0 {
            self.odlozone(ekran);
        }
        (self.patrzy, self.widziane) = (None, self.ulozenie());
        Some((ile - zle.min(ile), zle))
    }
    pub fn windows_uklada(&self) -> bool {
        self.widok.as_ref().is_some_and(autorozmieszczanie)
    }
    fn ulozenie(&mut self) -> Option<Uklad> {
        // Po restarcie Eksploratora pierwsze wywołanie tylko zrywa stare połączenie.
        for _ in 0..2 {
            let _ = self.wczytaj_ikony();
            if let Some(Ok(u)) = self.widok.as_ref().map(uklad) {
                return Some(u.into_iter().map(|(kto, _, m)| (kto, m)).collect()).filter(|u: &Uklad| !u.is_empty());
            }
        }
        None
    }
    /// Przy tych monitorach nie ma już czego odkładać. Dawne wpisy nie znają monitora, a pulpit właśnie dostał nowy porządek.
    fn odlozone(&mut self, ekran: [i32; 4]) {
        self.psoty = 0;
        self.stare.clear();
        self.ruszone.retain(|r| r.ekran != ekran);
    }
}
/// Windows sam układa ikony i cofa każdą zmianę.
fn autorozmieszczanie(w: &IFolderView) -> bool {
    // S_OK = włączone, S_FALSE = wyłączone, a oba uchodzą za powodzenie.
    unsafe { (Interface::vtable(w).GetAutoArrange)(Interface::as_raw(w)) }.0 == 0
}
/// Windows zgłosił zmianę ekranu albo pobudkę. Monitor potrafi zniknąć i wrócić, zanim ktokolwiek spojrzy.
pub static EKRAN_DRGNAL: AtomicBool = AtomicBool::new(false);
const CO_ILE_PATRZY: Duration = Duration::from_secs(120);
fn klucz_pulpitu() -> ([i32; 4], isize) {
    (monitory(), unsafe { GetShellWindow() }.0 as isize)
}
/// Do osobnego wątku, bo Eksplorator potrafi odpowiadać długo.
fn czytaj_uklad() -> Option<Uklad> {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
    }
    let mut p = Pulpit::default();
    let u = p.ulozenie().filter(|_| !p.windows_uklada());
    drop(p);
    unsafe { CoUninitialize() };
    u
}
/// Zapamiętane ikony na swoje miejsca, a nowe tam, gdzie są, chyba że stoją komuś w drodze.
fn jak_zapamietane(zapamietane: &Uklad, teraz: &Uklad) -> Uklad {
    // Dwie zapamiętane w jednym miejscu: zostaje ta, która już tam stoi, inaczej zamieniałyby się przy każdym kliknięciu.
    let stoi = |m: Miejsce| teraz.iter().any(|t| t.1 == m && zapamietane.contains(t));
    let ruszone: Vec<_> = teraz
        .iter()
        .filter_map(|(kto, m)| zapamietane.iter().find(|z| z.0 == *kto && z.1 != *m && !stoi(z.1)).map(|z| Ruszona { kto: kto.clone(), bylo: z.1, jest: *m, zostaje: false, ekran: [0; 4] }))
        .collect();
    docelowy(&ruszone, teraz)
}
/// Ustawia ikony według `cel`; zwraca, ile się nie udało (`ile`, gdy pulpit nie odpowiada).
fn ustaw(w: &IFolderView, cel: &Uklad, ile: usize) -> usize {
    let mut zle = ile;
    if autorozmieszczanie(w) {
        return zle;
    }
    // Dwie ikony na zamienionych miejscach spychają się nawzajem, więc jedno przejście nie wystarcza.
    for _ in 0..8 {
        let Ok(teraz) = uklad(w) else { break };
        let do_ruszenia: Vec<_> = teraz.iter().filter_map(|(kto, p, m)| cel.iter().find(|c| c.0 == *kto && !blisko(c.1, *m)).map(|c| (p.0 as *const ITEMIDLIST, POINT { x: c.1.0, y: c.1.1 }))).collect();
        zle = do_ruszenia.len();
        if zle == 0 {
            break;
        }
        let (p, m): (Vec<_>, Vec<_>) = do_ruszenia.into_iter().unzip();
        let _ = unsafe { w.SelectAndPositionItems(p.len() as u32, p.as_ptr(), Some(m.as_ptr()), SVSI_POSITIONITEM.0 as u32) };
    }
    zle
}
/// Ikona ustawiona kiedyś bez siatki stanie teraz o kilka pikseli dalej.
fn blisko(a: Miejsce, b: Miejsce) -> bool {
    (a.0 - b.0).abs() <= 12 && (a.1 - b.1).abs() <= 12
}

#[cfg(test)]
mod testy {
    use super::*;
    /// Pokazuje, gdzie na prawdziwym pasku zadań stoją ikony.
    #[test]
    #[ignore = "pyta prawdziwy pasek zadań"]
    fn ikony_na_pasku() {
        let t = Instant::now();
        let v = std::thread::spawn(|| unsafe { super::ikony_paska() }).join().unwrap();
        println!("{} ikon w {} ms: {:?}", v.len(), t.elapsed().as_millis(), v.iter().map(|r| (r.x0 as i32, r.y0 as i32, r.x1 as i32, r.y1 as i32)).collect::<Vec<_>>());
    }
    /// Pulpit z siatką: ikona postawiona na zajętym miejscu spycha sąsiadkę na pierwsze wolne.
    fn postaw(u: &mut Uklad, kto: &str, m: Miejsce) {
        if let Some(n) = u.iter().position(|i| i.1 == m && i.0 != kto) {
            let wolne = (0..).map(|k| (0, k)).find(|w| !u.iter().any(|i| i.1 == *w)).unwrap();
            u[n].1 = wolne;
        }
        u.iter_mut().find(|i| i.0 == kto).unwrap().1 = m;
    }
    #[test]
    fn ciagnie_tylko_po_wolnym() {
        let i = [(100.0, 50.0), (212.0, 50.0), (660.0, 60.0), (300.0, 300.0)];
        assert_eq!(wolne_obok(i[1], &i, (112.0, 91.0)), (0.0, 336.0));
        assert!(wolne_obok(i[3], &i, (112.0, 91.0)).0 > 1e6);
    }
    #[test]
    fn pamieta_takze_zepchniete_i_szanuje_przelozone_reka() {
        let start: Uklad = ["a", "b", "c", "d"].iter().enumerate().map(|(i, n)| (n.to_string(), (0, i as i32))).collect();
        let (mut u, mut ruszone) = (start.clone(), vec![]);
        for (kto, m) in [("a", (0, 1)), ("c", (5, 5)), ("a", (0, 3))] {
            let przed = u.clone();
            postaw(&mut u, kto, m);
            assert!(dopisz_ruszone(&mut ruszone, &przed, &u, [0; 4]));
        }
        assert!(u.iter().filter(|i| !start.contains(i)).count() == 4 && ruszone.len() == 4, "{u:?} {ruszone:?}");
        assert_eq!(docelowy(&ruszone, &u), start);
        // Ktoś sam przełożył „c”: tam już zostaje, a reszta wraca.
        postaw(&mut u, "c", (7, 7));
        let cel = docelowy(&ruszone, &u);
        assert!(cel.iter().all(|c| if c.0 == "c" { c.1 == (7, 7) } else { start.contains(c) }), "{cel:?}");
        // Coś stanęło na miejscu powracającej: zamieniają się, a nikt nie trafia na zajęte.
        let mut nowe = u.clone();
        let puste = start.iter().map(|i| i.1).find(|m| !nowe.iter().any(|i| i.1 == *m)).unwrap();
        nowe.push(("e".into(), puste));
        let cel = docelowy(&ruszone, &nowe);
        for i in 0..cel.len() {
            assert!(cel[i + 1..].iter().all(|c| c.1 != cel[i].1), "{cel:?}");
        }
        assert!(["a", "b", "d"].iter().all(|k| cel.iter().any(|c| c.0 == *k && start.contains(c))), "{cel:?}");
        // Gdy zwierzak ruszy ją jeszcze raz, wróci tam, gdzie położył ją człowiek.
        let przed = u.clone();
        postaw(&mut u, "c", (9, 9));
        dopisz_ruszone(&mut ruszone, &przed, &u, [0; 4]);
        assert!(docelowy(&ruszone, &u).contains(&("c".into(), (7, 7))));
    }
    #[test]
    fn uklada_caly_pulpit_jak_zapamietany() {
        let u = |v: &[(&str, Miejsce)]| -> Uklad { v.iter().map(|(k, m)| (k.to_string(), *m)).collect() };
        let zapamietane = u(&[("a", (0, 0)), ("b", (0, 1)), ("c", (0, 2)), ("usunieta", (0, 3))]);
        // Zamienione, zepchnięta dalej i nowa ikona na cudzym miejscu.
        let teraz = u(&[("b", (0, 0)), ("a", (0, 1)), ("nowa", (0, 2)), ("c", (5, 5)), ("inna", (7, 7))]);
        let cel = jak_zapamietane(&zapamietane, &teraz);
        assert_eq!(cel, u(&[("b", (0, 1)), ("a", (0, 0)), ("nowa", (5, 5)), ("c", (0, 2)), ("inna", (7, 7))]));
        assert_eq!(jak_zapamietane(&zapamietane, &cel), cel);
        // Dwie zapamiętane w jednym miejscu nie zamieniają się przy każdym kliknięciu.
        let (dwie, stoja) = (u(&[("a", (1, 1)), ("b", (1, 1))]), u(&[("a", (1, 1)), ("b", (2, 2))]));
        assert_eq!(jak_zapamietane(&dwie, &stoja), stoja);
        // Leżące jedna na drugiej też się kończą, a ta z zapisu wraca.
        let cel = jak_zapamietane(&u(&[("c", (3, 3))]), &u(&[("h", (3, 3)), ("d", (3, 3)), ("c", (7, 7))]));
        assert!(cel.contains(&("c".into(), (3, 3))), "{cel:?}");
        fastrand::seed(7);
        for _ in 0..20_000 {
            let losowy = |ile: usize| -> Uklad { (0..ile).map(|i| (i.to_string(), (fastrand::i32(0..5), 0))).collect() };
            let (z, t) = (losowy(5), losowy(7));
            assert_eq!(jak_zapamietane(&z, &t).len(), t.len());
        }
    }
    #[test]
    fn uczy_sie_tylko_cudzych_zmian() {
        let u = |v: &[(&str, Miejsce)]| -> Uklad { v.iter().map(|(k, m)| (k.to_string(), *m)).collect() };
        let e = [0; 4];
        let mut p = Pulpit { ruszone: vec![Ruszona { kto: "a".into(), bylo: (0, 0), jest: (9, 9), zostaje: false, ekran: e }], ..Default::default() };
        let gdzie = |p: &Pulpit, k: &str| p.zapamietane[0].1.iter().find(|z| z.0 == k).map(|z| z.1);
        // Pierwszy raz: cały pulpit, a ikona ruszona przez zwierzaka tam, gdzie stała.
        assert!(p.naucz(u(&[("a", (9, 9)), ("b", (0, 1)), ("c", (0, 2))])));
        assert_eq!((gdzie(&p, "a"), gdzie(&p, "b")), (Some((0, 0)), Some((0, 1))));
        assert!(!p.naucz(u(&[("a", (9, 9)), ("b", (0, 1)), ("c", (0, 2))])));
        // Zwierzak ciągnie „b”, a ktoś przekłada „c” i dokłada nową.
        p.ruszone.push(Ruszona { kto: "b".into(), bylo: (0, 1), jest: (8, 8), zostaje: false, ekran: e });
        assert!(p.naucz(u(&[("a", (9, 9)), ("b", (8, 8)), ("c", (3, 3)), ("d", (4, 4))])));
        assert_eq!(["a", "b", "c", "d"].map(|k| gdzie(&p, k)), [Some((0, 0)), Some((0, 1)), Some((3, 3)), Some((4, 4))]);
        // Zmieniły się monitory i Windows rozrzucił wszystko: niczego z tego nie uznaje za ludzkie.
        p.ekran_sie_zmienil();
        assert!(!p.naucz(u(&[("a", (7, 1)), ("b", (7, 2)), ("c", (7, 3)), ("d", (7, 4))])));
        assert_eq!(gdzie(&p, "c"), Some((3, 3)));
        // Ktoś sam przełożył ikonę, którą wcześniej ruszył zwierzak.
        assert!(p.naucz(u(&[("a", (5, 5)), ("b", (7, 2)), ("c", (7, 3)), ("d", (7, 4))])));
        assert_eq!(gdzie(&p, "a"), Some((5, 5)));
        // „Nie, nie odkładaj” niczego w zapisie nie zmienia, a skasowana ikona oddaje swoje miejsce następnej.
        assert!(p.ruszone.iter().all(|r| r.kto != "a"), "przełożona ręką nie jest już psotą");
        p.nie_pytaj();
        assert!(!p.naucz(u(&[("a", (5, 5)), ("b", (7, 2)), ("c", (7, 3)), ("d", (7, 4))])));
        assert_eq!((gdzie(&p, "a"), gdzie(&p, "b")), (Some((5, 5)), Some((0, 1))));
        assert!(p.naucz(u(&[("a", (5, 5)), ("b", (6, 6)), ("c", (7, 3)), ("d", (7, 4))])));
        assert!(p.naucz(u(&[("a", (5, 5)), ("b", (6, 6)), ("c", (7, 3)), ("e", (4, 4))])));
        assert_eq!((gdzie(&p, "d"), gdzie(&p, "e")), (None, Some((4, 4))));
        // „c” ma w zapisie (3, 3); nowy plik, który tam spadł, nie zabiera jej miejsca.
        assert!(!p.naucz(u(&[("a", (5, 5)), ("b", (6, 6)), ("c", (7, 3)), ("e", (4, 4)), ("nowa", (3, 3))])));
        assert!(jak_zapamietane(&p.zapamietane[0].1, p.widziane.as_ref().unwrap()).contains(&("c".into(), (3, 3))));
        // Zwierzak wynosi „a”, a ktoś kładzie „b” na jej miejscu: „b” zostaje, „a” wraca tam, gdzie stała „b”.
        let mut q = Pulpit::default();
        q.naucz(u(&[("a", (0, 0)), ("b", (1, 1)), ("c", (2, 2))]));
        q.ruszone.push(Ruszona { kto: "a".into(), bylo: (0, 0), jest: (9, 9), zostaje: false, ekran: e });
        assert!(q.naucz(u(&[("a", (9, 9)), ("b", (0, 0)), ("c", (2, 2))])));
        assert_eq!(jak_zapamietane(&q.zapamietane[0].1, q.widziane.as_ref().unwrap()), u(&[("a", (1, 1)), ("b", (0, 0)), ("c", (2, 2))]));
        // „Tak” odkłada ją dokładnie tam, gdzie „Odłóż ikony”.
        q.wedlug_zapisu(e);
        assert_eq!(docelowy(&q.ruszone, q.widziane.as_ref().unwrap()), u(&[("a", (1, 1)), ("b", (0, 0)), ("c", (2, 2))]));
        // Zwykła zamiana ręką zostaje zamianą.
        assert!(q.naucz(u(&[("a", (9, 9)), ("b", (2, 2)), ("c", (0, 0))])));
        assert_eq!((gdzie(&q, "a"), gdzie(&q, "b"), gdzie(&q, "c")), (Some((1, 1)), Some((2, 2)), Some((0, 0))));
        // Ponad połowa naraz to raczej Windows niż ręka.
        assert!(!p.naucz(u(&[("a", (15, 5)), ("b", (16, 6)), ("c", (17, 3)), ("e", (14, 4)), ("nowa", (13, 3))])));
        assert_eq!(gdzie(&p, "a"), Some((5, 5)));
    }
    #[test]
    fn zgoda_zostaje_i_dwie_nie_wracaja_w_jedno_miejsce() {
        let mut u: Uklad = vec![("a".into(), (0, 0)), ("b".into(), (0, 1))];
        let mut ruszone = vec![];
        let rusz = |u: &mut Uklad, ruszone: &mut Vec<Ruszona>, kto: &str, m: Miejsce| {
            let przed = u.clone();
            postaw(u, kto, m);
            dopisz_ruszone(ruszone, &przed, u, [0; 4]);
        };
        rusz(&mut u, &mut ruszone, "a", (5, 5));
        // Nowy plik wpada w lukę po „a” i jego też zwierzak rusza.
        u.push(("n".into(), (0, 0)));
        rusz(&mut u, &mut ruszone, "n", (6, 6));
        let cel = docelowy(&ruszone, &u);
        assert!(cel.contains(&("a".into(), (0, 0))) && cel.contains(&("n".into(), (6, 6))), "{cel:?}");
        // „Nie”: na razie zostaje, ale jej miejscem jest dalej (0, 0), a po następnej psocie zwierzak znowu zapyta.
        ruszone.iter_mut().for_each(|r| r.zostaje = true);
        rusz(&mut u, &mut ruszone, "a", (9, 9));
        let a = ruszone.iter().find(|r| r.kto == "a").unwrap();
        assert!(a.bylo == (0, 0) && !a.zostaje, "{a:?}");
    }
}

// ---------- Stan komputera ----------
pub struct Stan {
    pub dysk_gb: u64,
    pub dysk_procent: u64,
    pub pamiec: u32,
    /// Procent i czy podłączony do prądu; None = komputer bez baterii.
    pub bateria: Option<(u8, bool)>,
    pub godziny: u64,
    pub minuty: u64,
}
pub fn stan() -> Stan {
    let (mut wolne, mut razem) = (0u64, 1u64);
    let mut m = MEMORYSTATUSEX { dwLength: size_of::<MEMORYSTATUSEX>() as u32, ..Default::default() };
    let mut b = SYSTEM_POWER_STATUS::default();
    let min = unsafe {
        let _ = GetDiskFreeSpaceExW(w!("C:\\"), Some(&mut wolne), Some(&mut razem), None);
        let _ = GlobalMemoryStatusEx(&mut m);
        let _ = GetSystemPowerStatus(&mut b);
        GetTickCount64() / 60_000
    };
    Stan {
        dysk_gb: wolne >> 30,
        dysk_procent: wolne * 100 / razem.max(1),
        pamiec: m.dwMemoryLoad,
        bateria: (b.BatteryFlag & 128 == 0 && b.BatteryLifePercent <= 100).then_some((b.BatteryLifePercent, b.ACLineStatus == 1)),
        godziny: min / 60,
        minuty: min % 60,
    }
}

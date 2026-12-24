//! Ręce zwierzaka w Windows: cudze okna, ikony pulpitu, kursor i stan komputera.
use crate::{
    plotno::P,
    silnik::{Ikona, Okno, Prostokat, Swiat},
};
use std::{collections::HashMap, ffi::c_void};
use windows::{
    Win32::{
        Foundation::{HWND, LPARAM, POINT, RECT},
        Graphics::Dwm::{DWMWA_CLOAKED, DWMWA_EXTENDED_FRAME_BOUNDS, DwmGetWindowAttribute},
        Storage::FileSystem::GetDiskFreeSpaceExW,
        System::{
            Com::{CLSCTX_LOCAL_SERVER, CoCreateInstance, CoTaskMemFree, IServiceProvider},
            Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS},
            SystemInformation::{GetTickCount64, GlobalMemoryStatusEx, MEMORYSTATUSEX},
            Threading::GetCurrentProcessId,
            Variant::VARIANT,
        },
        UI::{
            Shell::{
                Common::ITEMIDLIST, IFolderView, ILGetSize, IShellBrowser, IShellWindows, SID_STopLevelBrowser,
                SVGIO_ALLVIEW, SVSI_POSITIONITEM, SWC_DESKTOP, SWFO_NEEDDISPATCH, ShellWindows,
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
    /// Pierwotne miejsca ruszonych ikon: identyfikator powłoki i położenie.
    pub ruszone: Vec<(Vec<u8>, i32, i32)>,
    widok: Option<IFolderView>,
    ikony: Vec<Pidl>,
    /// Trwa gra, w której samo ruszanie myszą uchodzi za oszustwo.
    pub nie_rusza_myszy: bool,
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
    fn ustaw_okno(&mut self, id: isize, x: f32, y: f32) {
        let (dx, dy) = self.ramki.get(&id).copied().unwrap_or_default();
        let f = SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE | SWP_ASYNCWINDOWPOS;
        let _ = unsafe { SetWindowPos(hwnd(id), None, x as i32 - dx, y as i32 - dy, 0, 0, f) };
    }
    fn minimalizuj(&mut self, id: isize) {
        let _ = unsafe { ShowWindowAsync(hwnd(id), SW_MINIMIZE) };
    }
    /// Ikony pulpitu, których akurat nic nie zasłania.
    fn ikony(&mut self) -> Vec<Ikona> {
        self.ikony.clear();
        self.wczytaj_ikony().unwrap_or_default()
    }
    fn ustaw_ikone(&mut self, id: usize, (x, y): P) {
        let (Some(w), Some(p)) = (&self.widok, self.ikony.get(id)) else { return };
        unsafe {
            // Bez zapisanego miejsca nie dałoby się jej odłożyć.
            let Ok(teraz) = w.GetItemPosition(p.0) else { return };
            let b = p.bajty();
            if !self.ruszone.iter().any(|(q, ..)| *q == b) {
                self.ruszone.push((b, teraz.x, teraz.y));
            }
            let (ox, oy) = poczatek_pulpitu();
            let cel = POINT { x: x as i32 - ox - IKONA, y: y as i32 - oy - IKONA };
            let _ = w.SelectAndPositionItems(1, &(p.0 as *const ITEMIDLIST), Some(&cel), SVSI_POSITIONITEM.0 as u32);
        }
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

/// Od rogu ikony do jej środka.
const IKONA: i32 = 36;

fn poczatek_pulpitu() -> (i32, i32) {
    unsafe { (GetSystemMetrics(SM_XVIRTUALSCREEN), GetSystemMetrics(SM_YVIRTUALSCREEN)) }
}

impl Pulpit {
    pub fn nowy(ruszone: Vec<(Vec<u8>, i32, i32)>) -> Self {
        Pulpit { ruszone, ..Default::default() }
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
                self.widok = None;
                return Ok(vec![]);
            };
            // S_OK = autorozmieszczanie włączone, Windows i tak cofnąłby ikonę.
            if w.GetAutoArrange().is_ok() && (Interface::vtable(&w).GetAutoArrange)(Interface::as_raw(&w)).0 == 0 {
                return Ok(vec![]);
            }
            let (ox, oy) = poczatek_pulpitu();
            let mut wynik = vec![];
            for i in 0..ile {
                let p = Pidl(w.Item(i)?);
                let m = w.GetItemPosition(p.0)?;
                let srodek = POINT { x: m.x + ox + IKONA, y: m.y + oy + IKONA };
                let nad = GetAncestor(WindowFromPoint(srodek), GA_ROOT);
                // Próbna kopia widzi też zasłonięte ikony, żeby test nie musiał zwijać cudzych okien.
                let proba = cfg!(debug_assertions) && std::env::var_os("ZWIERZAK_PROBA").is_some();
                if proba || matches!(klasa(nad).as_str(), "Progman" | "WorkerW") {
                    wynik.push(Ikona { id: self.ikony.len(), srodek: (srodek.x as f32, srodek.y as f32) });
                    self.ikony.push(p);
                }
            }
            Ok(wynik)
        }
    }
    /// Odkłada wszystkie ruszone ikony tam, gdzie były.
    pub fn ikony_na_miejsce(&mut self) -> usize {
        let _ = self.wczytaj_ikony();
        // Po restarcie Eksploratora pierwsze wywołanie tylko zrywa stare połączenie.
        if self.widok.is_none() {
            let _ = self.wczytaj_ikony();
        }
        let Some(w) = &self.widok else { return 0 };
        let mut ile = 0;
        // Od ostatniej: plik zmieniony między ruszeniami ma dwa wpisy i liczy się najstarszy.
        self.ruszone.reverse();
        self.ruszone.retain(|(b, x, y)| {
            let cel = POINT { x: *x, y: *y };
            let p = b.as_ptr() as *const ITEMIDLIST;
            let ok = unsafe { w.SelectAndPositionItems(1, &p, Some(&cel), SVSI_POSITIONITEM.0 as u32) }.is_ok();
            ile += ok as usize;
            !ok
        });
        self.ruszone.reverse();
        ile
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

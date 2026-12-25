//! Ręce zwierzaka w Windows: cudze okna, ikony pulpitu, kursor i stan komputera.
use crate::{
    plotno::P,
    silnik::{Ikona, Okno, Prostokat, Skrytka, Swiat},
};
use std::{collections::HashMap, ffi::c_void, thread::JoinHandle, time::Instant};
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

type Miejsce = (i32, i32);
/// Nazwa ikony i gdzie stoi.
type Uklad = Vec<(String, Miejsce)>;

#[derive(Clone, PartialEq, Debug, serde::Serialize, serde::Deserialize)]
pub struct Ruszona {
    kto: String,
    bylo: Miejsce,
    jest: Miejsce,
    /// Ktoś powiedział, że może tak zostać: zwierzak już o nią nie pyta, ale na prośbę dalej ją odłoży.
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
                // W międzyczasie ktoś przełożył ją sam albo zgodził się, żeby została, i tam jest teraz jej miejsce.
                if r.jest != *bylo || r.zostaje || r.ekran != ekran {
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
        while let Some(zajmuje) = (0..cel.len()).find(|i| cel[*i].1 == cel[r].1 && cel[*i].1 == teraz[*i].1) {
            // Wolne po powracającej, a jeśli wraca tam ktoś inny, to po nim, i tak do skutku.
            let mut wolne = teraz[r].1;
            while let Some(n) = (0..cel.len()).find(|i| *i != zajmuje && cel[*i].1 == wolne) {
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
        let (Some(w), Some(p)) = (&self.widok, self.ikony.get(id)) else { return };
        unsafe {
            // Bez zapisanych miejsc nie dałoby się posprzątać.
            match &mut self.przed {
                Some(p) => p.1 = Instant::now(),
                None => {
                    let Ok(u) = uklad(w) else { return };
                    self.przed = Some((u.into_iter().map(|(kto, _, m)| (kto, m)).collect(), Instant::now()));
                }
            }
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
    pub fn nowy(ruszone: Vec<Ruszona>, stare: Vec<(Vec<u8>, i32, i32)>, psoty: u8) -> Self {
        Pulpit { psoty, ruszone, stare, ..Default::default() }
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
    /// „Nie, niech tak zostanie”.
    pub fn niech_zostanie(&mut self) {
        self.psoty = 0;
        self.ruszone.iter_mut().for_each(|r| r.zostaje = true);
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
            // S_OK = autorozmieszczanie włączone, Windows i tak cofnąłby ikonę.
            if w.GetAutoArrange().is_ok() && (Interface::vtable(&w).GetAutoArrange)(Interface::as_raw(&w)).0 == 0 {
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
        self.rozlicz_teraz();
        self.psoty = 0;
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
        let mut zle = ile;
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
        // „Nie”: od teraz (5, 5) jest miejscem „a” i tam wróci po następnej psocie.
        ruszone.iter_mut().for_each(|r| r.zostaje = true);
        rusz(&mut u, &mut ruszone, "a", (9, 9));
        let a = ruszone.iter().find(|r| r.kto == "a").unwrap();
        assert!(a.bylo == (5, 5) && !a.zostaje, "{a:?}");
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

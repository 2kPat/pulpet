//! Zwierzak na ekranie: przezroczyste okna zawsze na wierzchu, menu, ikona w zasobniku i pętla czasu.
use crate::{
    aktualizacje, dymek, media,
    opad::{Karta, Opad},
    pokrywa::{self, Rodzaj, Warstwa},
    plotno::*,
    polecenia::{self, klasa, Polecenie, WM_POLECENIE},
    pulpit::{self, Pulpit},
    rzeczy::Zabawa,
    silnik::{MARG, Prostokat, Silnik, Swiat, Wejscie},
    szkielet::{OS, Poza, naklejka_przycisk, rysuj},
    teksty::Worki,
    ustawienia::{self, Przypomnienie, Ustawienia},
};
use crate::jezyk::{t, tf};
use crate::silnik::{para::{self, Para}, zabawy};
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
            Com::{COINIT_APARTMENTTHREADED, CoIncrementMTAUsage, CoInitializeEx},
            LibraryLoader::GetModuleHandleW,
            SystemInformation::GetLocalTime,
        },
        UI::{
            HiDpi::{DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, GetDpiForMonitor, MDT_EFFECTIVE_DPI, SetProcessDpiAwarenessContext},
            Input::KeyboardAndMouse::{GetAsyncKeyState, GetLastInputInfo, LASTINPUTINFO, ReleaseCapture, SetCapture, VK_ESCAPE, VK_LBUTTON, VK_RBUTTON},
            Shell::*,
            WindowsAndMessaging::*,
        },
    },
    core::{HSTRING, PCWSTR, w},
};

const WM_ZASOBNIK: u32 = WM_APP + 2;
const PLIK_STANU: &str = ustawienia::STAN;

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
    ruszone: Vec<crate::pulpit::Ruszona>,
    /// Gdzie mają stać ikony pulpitu, osobno dla każdego zestawu monitorów.
    ulozenia: Vec<([i32; 4], crate::pulpit::Uklad)>,
    /// Ile razy przestawił ikony, odkąd ktoś posprzątał albo pozwolił je zostawić.
    psoty: u8,
    /// Do kiedy (sekundy UTC) nie zadawać danego pytania.
    nie_pytaj: std::collections::BTreeMap<String, u64>,
    /// Ile razy z rzędu ktoś pominął daną propozycję.
    pominiete: std::collections::BTreeMap<String, u8>,
    /// O które rzeczy w lidze ma jeszcze zapytać (sekcje z tekstami).
    po_kolei: Vec<String>,
    swieta_dnia: u16,
    domek_zwiniety: bool,
    /// Ostatnio uruchomiona wersja; po aktualizacji zwierzak się nią pochwali.
    wersja: String,
    /// Miejsce drugiego zwierzaka, jego domek (i czy zwinięty) oraz to, co już mówił.
    drugi: Option<(P, P, bool)>,
    worki_drugiego: Worki,
    /// Jak bardzo lubią się pary, które już się poznały.
    relacje: std::collections::BTreeMap<String, f32>,
    /// Serduszka dla każdego gatunku; czyta je też okno ustawień.
    przyjazn: std::collections::BTreeMap<String, zabawy::Przyjazn>,
    /// Złość obu zwierzaków przy ostatnim zapisie i kiedy to było.
    gniew: (f32, f32),
    kiedy: u64,
    /// Gatunki, które już się przedstawiły.
    poznane: std::collections::BTreeSet<String>,
    /// Lewy górny róg przybornika do rysowania.
    przybornik: Option<P>,
    /// Ile razy ktoś sam odłożył narzędzie; dopóki się nie nauczy, podpowiedź idzie za kursorem.
    odlozone: u8,
}
impl Pamiec {
    /// Po nocy obaj zapominają o kłótni, a krótko po niej jeszcze się dąsają.
    fn zlosc(&self) -> (f32, f32) {
        let swieza = teraz().saturating_sub(self.kiedy) < 6 * 3600;
        let ile = |g: f32| if swieza && g > 0.0 { g.max(0.5) } else { 0.0 };
        (ile(self.gniew.0), ile(self.gniew.1))
    }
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
    /// Przycisk „Tak” albo „Nie” pod kursorem, gdy to dymek z pytaniem.
    /// Karta z drogą albo listą pod kursorem.
    #[cfg(feature = "liga")]
    fn ktora(&self, dpi: f32, k: &dymek::Karta) -> Option<usize> {
        let (x, y) = kursor();
        dymek::ktora(k, dpi, (x - self.x as f32, y - self.y as f32))
    }
    fn guzik(&self, k: P, dpi: f32, d: &crate::silnik::Dymek) -> Option<bool> {
        dymek::guzik((self.w as f32, self.wys as f32), dpi, (k.0 - self.x as f32, k.1 - self.y as f32), d.guziki())
    }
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
    /// Podmienia prostokąt w pokazanym już oknie; reszta zostaje, więc kreska nadąża za ręką także na dużym ekranie.
    fn popraw(&mut self, pm: &Pixmap, x: i32, y: i32) {
        let (w, h) = (pm.width() as i32, pm.height() as i32);
        if self.bity.is_null() || x < 0 || y < 0 || x + w > self.w || y + h > self.wys {
            return;
        }
        unsafe {
            for (i, z) in pm.data().chunks_exact(w as usize * 4).enumerate() {
                let cel = std::slice::from_raw_parts_mut(self.bity.add((((y + i as i32) * self.w + x) * 4) as usize), w as usize * 4);
                for (c, z) in cel.chunks_exact_mut(4).zip(z.chunks_exact(4)) {
                    c.copy_from_slice(&[z[2], z[1], z[0], z[3]]);
                }
            }
            let mieszanie = BLENDFUNCTION { BlendOp: AC_SRC_OVER as u8, BlendFlags: 0, SourceConstantAlpha: 255, AlphaFormat: AC_SRC_ALPHA as u8 };
            let _ = UpdateLayeredWindowIndirect(
                self.h,
                &UPDATELAYEREDWINDOWINFO {
                    cbSize: size_of::<UPDATELAYEREDWINDOWINFO>() as u32,
                    psize: &SIZE { cx: self.w, cy: self.wys },
                    hdcSrc: self.dc,
                    pptSrc: &POINT::default(),
                    pblend: &mieszanie,
                    dwFlags: ULW_ALPHA,
                    prcDirty: &RECT { left: x, top: y, right: x + w, bottom: y + h },
                    ..Default::default()
                },
            );
        }
    }
    fn przesun(&mut self, x: i32, y: i32) {
        if (x, y) != (self.x, self.y) {
            (self.x, self.y) = (x, y);
            let _ = unsafe { SetWindowPos(self.h, None, x, y, 0, 0, SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE) };
        }
    }
    /// Kliknięcia trafiają w to, co jest pod spodem.
    fn na_wylot(&self, tak: bool) {
        let (styl, t) = (unsafe { GetWindowLongPtrW(self.h, GWL_EXSTYLE) }, WS_EX_TRANSPARENT.0 as isize);
        unsafe { SetWindowLongPtrW(self.h, GWL_EXSTYLE, if tak { styl | t } else { styl & !t }) };
    }
    fn na_wierzch(&self) {
        // Otwarte menu ma zostać nad zwierzakiem i dymkiem. Ukryte okienka też się układa, bo dymek wyskoczyłby pod domkiem.
        if !MENU.load(Relaxed) {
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

#[cfg(feature = "liga")]
#[path = "../liga/widz.rs"]
mod widz;
#[cfg(all(test, feature = "liga"))]
pub use widz::{karta_listy, karta_rady, lista_zakupow, o_kartach, o_radzie, pytany as pytany_do_testu};
#[cfg(not(feature = "liga"))]
impl App {
    fn w_meczu(&self) -> bool {
        false
    }
    fn tempo_widza(&self) -> Option<f32> {
        None
    }
    fn spiewa_w_meczu(&self) -> bool {
        false
    }
    fn slowa_w_meczu(&mut self, _: &Option<media::Gra>, _: Option<media::Rytm>) -> bool {
        false
    }
}

#[path = "przybornik.rs"]
mod przybornik;
use przybornik::{Kartka, PLIK_RYSUNKOW, Przybornik};
#[path = "menu.rs"]
mod menu;
#[path = "pytania.rs"]
mod pytania;
#[path = "pomoc_komputera.rs"]
mod pomoc_komputera;
#[path = "gra.rs"]
mod gra;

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
    /// Rysunek użytkownika: przeciągnięty jedzie, kliknięty woła zwierzaka.
    Rysunek { id: u32, start: P, skad: P, ruszony: bool },
    Zwierzak { start: P, kiedy: Instant },
    Domek { start: P, domek: P, ruszony: bool },
    Rzecz,
    /// Odpowiedź liczy się przy puszczeniu na tym samym przycisku, więc można się jeszcze rozmyślić.
    Pytanie { nr: u32, guzik: Option<bool> },
}

/// Jeden zwierzak na ekranie i jego okienka.
struct Zwierz {
    z: Silnik,
    zw: Okienko,
    dom: Okienko,
    rz: Okienko,
    dym: Okienko,
    /// Obrazek zza krawędzi ekranu i to, co ostatnio pokazywał.
    ob: Option<Okienko>,
    ob_widok: Option<(usize, i32, i32)>,
    kartki: Vec<Kartka>,
    /// Skala przybornika, więc i grubość nowych kresek.
    kreda: f32,
    /// Rysunek pokazany nad zwierzakiem, bo ten siedzi w środku.
    nad: Option<u32>,
    /// Numer dymka, ile słów przyśpiewki już wybrzmiało i nad którym przyciskiem pytania stoi kursor.
    dym_nr: (u32, Option<usize>, Option<bool>),
    dym_obraz: Option<Pixmap>,
    /// Ogonek w ułamku szerokości dymka i o ile wyżej niż nad głową dymek stoi.
    dym_uklad: P,
    /// Wysokość rysunku i to, dla kogo ją zmierzono: gatunek, odmiana, strój.
    czubek: (Option<(&'static str, usize, crate::szkielet::Stroj)>, f32),
    dom_kiedy: f32,
    dpi: f32,
    /// Klikać można tylko samego zwierzaka, reszta okienek przepuszcza kliknięcia.
    na_wylot: bool,
    /// W grze: czy dymek oddaje jej kliknięcia.
    #[cfg(feature = "liga")]
    dym_na_wylot: bool,
    /// Ktoś trzyma narzędzie z przybornika.
    pod_narzedziem: bool,
    /// Nad głową wisi menu, więc dymek czeka.
    pod_menu: bool,
    /// Zwierzak siedzi za ikoną pulpitu.
    w_glebi: bool,
}
impl Zwierz {
    fn nowy(mut z: Silnik, klasa: PCWSTR, dpi: f32) -> windows::core::Result<Self> {
        z.malowanie.swoje = std::fs::read_to_string(ustawienia::folder().join(PLIK_RYSUNKOW)).unwrap_or_default();
        Ok(Zwierz {
            zw: Okienko::nowe(klasa, w!("Zwierzak"))?,
            dom: Okienko::nowe(w!("ZwierzakDodatek"), w!("Domek"))?,
            rz: Okienko::nowe(w!("ZwierzakDodatek"), w!("Rzecz"))?,
            dym: Okienko::nowe(w!("ZwierzakDodatek"), w!("Dymek"))?,
            ob: None,
            ob_widok: None,
            kartki: vec![],
            kreda: dpi,
            nad: None,
            dym_nr: (0, None, None),
            czubek: (None, 0.0),
            dym_obraz: None,
            dym_uklad: (0.5, 0.0),
            dom_kiedy: 0.0,
            dpi,
            na_wylot: false,
            #[cfg(feature = "liga")]
            dym_na_wylot: true,
            pod_narzedziem: false,
            pod_menu: false,
            w_glebi: false,
            z,
        })
    }
    fn na_wylot(&mut self) {
        self.na_wylot = true;
        for o in [&self.dom, &self.rz, &self.dym] {
            o.na_wylot(true);
        }
    }
    /// Z narzędziem w ręku rysuje się, ściera i uderza także po zwierzaku: widać go nad płachtą, ale mysz przez niego przelatuje.
    fn pod_narzedziem(&mut self, tak: bool) {
        if std::mem::replace(&mut self.pod_narzedziem, tak) != tak {
            self.zw.na_wylot(tak || self.w_glebi);
            for o in [&self.dym].into_iter().chain(self.ob.as_ref()).chain(self.kartki.iter().map(|k| &k.o)) {
                o.na_wylot(tak || self.na_wylot);
            }
        }
    }
    fn moje(&self, h: HWND) -> bool {
        [Some(&self.zw), Some(&self.dom), Some(&self.rz), Some(&self.dym), self.ob.as_ref()].into_iter().flatten().any(|o| o.h == h) || self.rysunek_pod(h).is_some()
    }
    /// `obok` to czubek głowy drugiego zwierzaka.
    fn pokaz(&mut self, dt: f32, kursor: P, pelny: bool, obok: Option<P>) {
        if pelny || !self.z.ust.domek {
            self.dom.ukryj();
        } else {
            self.dom_kiedy -= dt;
            if self.dom_kiedy <= 0.0 || !self.dom.widoczne || self.z.domek_w_ruchu() {
                self.dom_kiedy = if self.z.w_domku() { 0.05 } else { 0.12 };
                self.rysuj_domek(kursor);
            }
        }
        self.krok_obrazka();
        self.pokaz_rysunki(pelny);
        if self.z.ust.ukryty || pelny {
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
                styl = if self.na_wylot || r.zabawa == Some(Zabawa::Kropka) { styl | WS_EX_TRANSPARENT.0 as isize } else { styl & !(WS_EX_TRANSPARENT.0 as isize) };
                if styl != bylo {
                    unsafe { SetWindowLongPtrW(self.rz.h, GWL_EXSTYLE, styl) };
                }
            }
            _ => self.rz.ukryj(),
        }
        let krycie = self.z.krycie();
        if self.z.w_domku() || krycie == 0.0 {
            self.zw.ukryj();
        } else {
            let (pm, s) = (self.z.klatka(), s * self.z.glebia());
            self.zw.pokaz(&pm, self.z.x - (OS + MARG[0]) * s, self.z.y - (ZIEMIA + MARG[1]) * s, krycie);
        }
        // Schowany za ikoną oddaje kliknięcia pulpitowi, a sam zauważa je w silniku.
        let w_glebi = self.z.w_glebi();
        if std::mem::replace(&mut self.w_glebi, w_glebi) != w_glebi {
            self.zw.na_wylot(w_glebi || self.pod_narzedziem);
        }
        self.krok_dymka(obok);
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
            if let Some(o) = self.ob.as_ref().filter(|_| self.pod_narzedziem) {
                o.na_wylot(true);
            }
        }
        if let Some(o) = &mut self.ob {
            o.pokaz(&pm, x, y, 1.0);
        }
        if nowe {
            self.zw.na_wierzch();
            self.dym.na_wierzch();
        }
    }

    /// Czubek głowy, a gdy śpi w domku: dachu.
    fn glowa(&mut self) -> P {
        if let Some(p) = self.z.glos_z_glebi() {
            return p;
        }
        let s = self.z.s * self.z.glebia();
        let kto = Some((self.z.g.id, self.z.ust.odmiana(), self.z.ust.stroj));
        if self.czubek.0 != kto {
            self.czubek = (kto, self.z.czubek());
        }
        // Kilka punktów zapasu na oddech i krok.
        if self.z.w_domku() { (self.z.domek.0, self.z.domek.1 - 175.0 * s * 1.6) } else { (self.z.x + 10.0 * s, self.z.y - (self.czubek.1 + 5.0) * s) }
    }
    fn krok_dymka(&mut self, obok: Option<P>) {
        let glowa = self.glowa();
        let Some(d) = self.z.dymek.as_ref().filter(|_| !self.pod_menu) else {
            self.dym_obraz = None;
            return self.dym.ukryj();
        };
        // Ogonek celuje w czubek głowy; dymek mieści się w całości na ekranie zwierzaka.
        // Najbliższy, bo w chowanego zwierzak siedzi za krawędzią ekranu.
        let e = self.z.miejsce_dymka();
        let nr = (d.nr, d.litery.or_else(|| self.z.wybrzmialo()), self.dym.guzik(kursor(), self.dpi, d).filter(|_| d.pyta));
        if self.dym_nr != nr || self.dym_obraz.is_none() {
            self.dym_nr = nr;
            let rysuj = |ogonek: f32| match &d.karta {
                Some(k) => dymek::rysuj_karte(k, self.dpi, ogonek),
                None if d.pyta => dymek::rysuj_pytanie(&d.tekst, self.dpi, ogonek, nr.2, d.guziki()),
                None if !d.lista.is_empty() => dymek::lista::rysuj_liste(&d.tekst, &d.lista, self.dpi, ogonek),
                None if d.litery.is_some() => dymek::rysuj_litery(&d.tekst, self.dpi, ogonek, nr.1.unwrap_or(0)),
                None if d.slowa() => dymek::rysuj_slowa(&d.tekst, self.dpi, ogonek, nr.1),
                None => dymek::rysuj(&d.tekst, self.dpi, ogonek, nr.1),
            };
            let proba = rysuj(0.5);
            let w = proba.width() as f32;
            let (x, dol) = dymek::miejsce((w, proba.height() as f32), glowa, obok, &e, self.dpi);
            let ogonek = (glowa.0 - x) / w;
            self.dym_uklad = (ogonek, glowa.1 - dol);
            self.dym_obraz = Some(if (ogonek - 0.5).abs() < 0.02 { proba } else { rysuj(ogonek) });
        }
        let pm = self.dym_obraz.as_ref().unwrap();
        let (w, h) = (pm.width() as f32, pm.height() as f32);
        let x = (glowa.0 - w * self.dym_uklad.0).clamp(e.x0 + 4.0, (e.x1 - w - 4.0).max(e.x0 + 4.0));
        let wejscie = (d.wiek / 0.16).min(1.0);
        let krycie = wejscie.min(d.zostalo / 0.2).clamp(0.0, 1.0);
        let y = (glowa.1 - self.dym_uklad.1 - h + (1.0 - wejscie) * 8.0).max(e.y0 + 2.0);
        self.dym.pokaz(pm, x, y, krycie);
    }
}

struct App {
    p: Zwierz,
    drugi: Option<Zwierz>,
    para: Para,
    opad: Option<Opad>,
    karta: Option<std::thread::JoinHandle<Option<Karta>>>,
    /// Czy na tym monitorze coś na cały ekran zasłania pasek zadań; w kolejności `ekrany`.
    zakryte: Vec<bool>,
    pokrywy: Vec<Pokrywa>,
    /// Okienka kul i bałwanów użytkownika, w kolejności `p.z.budowle`.
    budowle: Vec<Okienko>,
    czas_budowli: f32,
    podpowiedz_kuli: bool,
    czas_pokryw: f32,
    pulpit: Pulpit,
    pytania: pytania::Pytania,
    nowosci: pytania::nowosci::Nowosci,
    /// Trwa „Przewietrz komputer”.
    pomoc: Option<pomoc_komputera::Pomoc>,
    gry: gra::Gry,
    /// Numer ostatniego pomiaru komputera i ile razy pod rząd był ciężki.
    sapie: (u32, u32),
    pamiec: Pamiec,
    ostatnio: Instant,
    co2s: f32,
    ekrany: Vec<Prostokat>,
    pelny_ekran: bool,
    /// Coś zajmuje cały ekran, nawet gdy zwierzak ma zgodę na nim zostać.
    caly_ekran: bool,
    chwyt: Option<Chwyt>,
    przybornik: Option<Przybornik>,
    /// Karteczka pod prawym przyciskiem.
    menu: Option<menu::Karteczka>,
    /// Przy jakiej wersji kresek oba zwierzaki ostatnio o nich wiedziały.
    wersja_kresek: (u32, Option<u32>),
    /// Chwyt dotyczy drugiego zwierzaka.
    chwyt_drugiego: bool,
    ostatni_ruch: P,
    aktywny_s: [f32; 3],
    ostrzezenia: [Option<Instant>; 4],
    exe: Option<SystemTime>,
    /// Kiedy wystartowała nowsza wersja, która ma przejąć zwierzaka.
    przekazany: Option<Instant>,
    /// Co ile milisekund budzi się zegar.
    zegar: u32,
    /// Program nasłuchuje teraz myszy, bo ktoś chyba pisze.
    nasluch: bool,
    ikona: HICON,
    #[cfg(feature = "liga")]
    widz: Option<widz::Widz>,
    /// Lista zakupów, która wisi nad zwierzakiem w poczekalni ligi, i numer jej dymka.
    #[cfg(feature = "liga")]
    lista: Option<(crate::liga::Lista, u32)>,
    /// Okno gry i lista wskazana w niej kliknięciem.
    #[cfg(feature = "liga")]
    wybrana_lista: (isize, usize),
    /// Mecz, w którym zwierzak pokazał już drogi do wyboru.
    #[cfg(feature = "liga")]
    pytal: isize,
    /// Listy z poczekalni i ta, którą kliknął gracz; czekają na mecz.
    #[cfg(feature = "liga")]
    z_poczekalni: Option<(Vec<crate::liga::Zakupy>, usize)>,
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
        // Wątki w tle czytają tekst i słuchają dźwięku; bez tego Windows zwalnia te moduły po końcu każdego wątku.
        let _ = CoIncrementMTAUsage();
        // Dwa szybkie kliknięcia w program to nadal jeden zwierzak: drugi start czeka, aż pierwszy będzie na ekranie.
        let _ = std::fs::create_dir_all(ustawienia::folder_startu());
        let start = std::fs::File::create(ustawienia::folder_startu().join("start.blokada")).ok().filter(|f| f.lock().is_ok());
        let stary = FindWindowW(klasa(), None).ok();
        if stary.is_some() && !przejmij {
            return Ok(());
        }
        ustawienia::przenies();
        let kursor = LoadCursorW(None, IDC_HAND)?;
        let modul = GetModuleHandleW(None)?.into();
        for k in [klasa(), w!("ZwierzakDodatek")] {
            RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(procedura), hInstance: modul, hCursor: kursor, lpszClassName: k, ..Default::default() });
        }
        let mut ust = Ustawienia::wczytaj();
        crate::jezyk::ustaw(&ust.jezyk);
        // Świeżo włączony zawsze się pokazuje.
        if ust.ukryty && !przejmij {
            ust.ukryty = false;
            let _ = ust.zapisz();
        }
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
            // Miejsce lądowania zależy od tego, czy przy domku stoi bałwan i choinka.
            (z.zima, z.zabawy.dzien) = (z.ust.sniezy() && crate::panel::zima(), zabawy::dzis());
            if z.ust.cisza || zajety(stan_ekranu()) {
                // W ciszy i nad grą wchodzi po cichu, a przedstawi się następnym razem.
                z.gniew = pamiec.zlosc().0;
            } else {
                z.nowy_dom = pamiec.poznane.is_empty();
                z.spadnij(0.3, !pamiec.poznane.insert(z.g.id.into()), pamiec.zlosc().0);
            }
        } else {
            z.gniew = pamiec.gniew.0;
        }
        let mut app = App {
            p: Zwierz::nowy(z, klasa(), dpi)?,
            drugi: None,
            para: Para::nowa(0.0),
            opad: None,
            karta: None,
            zakryte: vec![],
            pokrywy: vec![],
            budowle: vec![],
            czas_budowli: 0.0,
            podpowiedz_kuli: false,
            czas_pokryw: 0.0,
            pulpit: Pulpit::nowy(std::mem::take(&mut pamiec.ruszone), std::mem::take(&mut pamiec.ruszone_ikony), std::mem::take(&mut pamiec.ulozenia), pamiec.psoty),
            pytania: Default::default(),
            nowosci: Default::default(),
            pomoc: None,
            gry: Default::default(),
            sapie: (0, 0),
            pamiec,
            ostatnio: Instant::now(),
            co2s: 0.0,
            ekrany,
            pelny_ekran: false,
            caly_ekran: false,
            chwyt: None,
            przybornik: None,
            menu: None,
            wersja_kresek: Default::default(),
            chwyt_drugiego: false,
            ostatni_ruch: (0.0, 0.0),
            aktywny_s: [0.0; 3],
            ostrzezenia: [None; 4],
            exe: czas_exe(),
            przekazany: None,
            zegar: 15,
            nasluch: false,
            ikona: HICON::default(),
            #[cfg(feature = "liga")]
            widz: None,
            #[cfg(feature = "liga")]
            lista: None,
            #[cfg(feature = "liga")]
            wybrana_lista: (0, 0),
            #[cfg(feature = "liga")]
            pytal: 0,
            #[cfg(feature = "liga")]
            z_poczekalni: None,
        };
        app.dopasuj_drugiego(stary.is_none(), None);
        app.ustaw_ikone(NIM_ADD);
        app.krok(0.016);
        let glowne = app.p.zw.h;
        APP.with(|a| *a.borrow_mut() = Some(app));
        drop(start);
        // Dopiero gdy nowa wersja jest już na ekranie, stara znika; zwierzak nie mrugnie.
        if let Some(s) = stary {
            let _ = PostMessageW(Some(s), WM_POLECENIE, WPARAM(Polecenie::Zakoncz as usize), LPARAM(0));
        }
        aktualizacje::pilnuj();
        media::pilnuj();
        crate::komputer::pilnuj();
        #[cfg(feature = "liga")]
        crate::liga::pilnuj();
        SetTimer(Some(glowne), 1, 15, None);
        let mut m = MSG::default();
        while GetMessageW(&mut m, None, 0, 0).as_bool() {
            let _ = TranslateMessage(&m);
            DispatchMessageW(&m);
        }
        // Sprzątanie tutaj, a nie po wyjściu z main: karta graficzna nie pozwala zwalniać okna śniegu przy zamykaniu procesu.
        if let Some(mut app) = APP.with(|a| a.borrow_mut().take())
            && let Some(k) = app.karta.take()
        {
            // Zamykanie procesu w trakcie otwierania karty graficznej potrafi się zawiesić.
            let _ = k.join();
        }
    }
    Ok(())
}

fn stan_ekranu() -> QUERY_USER_NOTIFICATION_STATE {
    unsafe { SHQueryUserNotificationState() }.unwrap_or_default()
}
/// Gra, film albo prezentacja na cały ekran.
fn zajety(s: QUERY_USER_NOTIFICATION_STATE) -> bool {
    [QUNS_RUNNING_D3D_FULL_SCREEN, QUNS_PRESENTATION_MODE, QUNS_BUSY].contains(&s)
}
struct Monitor {
    h: HMONITOR,
    caly: RECT,
    /// Bez paska zadań.
    praca: Prostokat,
    zakryty: bool,
}
/// Windows zdejmuje pasek zadań z wierzchu, gdy na tym monitorze coś zajmuje cały ekran, także kiedy klikasz na innym.
fn zakryj(monitory: &mut [Monitor]) {
    unsafe extern "system" fn zbierz(h: HWND, l: LPARAM) -> windows::core::BOOL {
        unsafe { (*(l.0 as *mut Vec<HWND>)).push(h) };
        true.into()
    }
    let mut okna: Vec<HWND> = vec![];
    let _ = unsafe { EnumWindows(Some(zbierz), LPARAM(&mut okna as *mut _ as isize)) };
    let mut pelne: Vec<RECT> = vec![];
    // Od najwyższego: liczy się tylko to, co leży nad paskiem.
    for h in okna {
        let mut r = RECT::default();
        if unsafe { !IsWindowVisible(h).as_bool() || IsIconic(h).as_bool() || GetWindowRect(h, &mut r).is_err() } {
            continue;
        }
        let styl = unsafe { GetWindowLongPtrW(h, GWL_EXSTYLE) } as u32;
        if matches!(pulpit::klasa(h).as_str(), "Shell_TrayWnd" | "Shell_SecondaryTrayWnd") {
            if styl & WS_EX_TOPMOST.0 == 0
                && let Some(m) = monitory.iter_mut().find(|m| m.h == unsafe { MonitorFromWindow(h, MONITOR_DEFAULTTONEAREST) })
            {
                m.zakryty = pelne.iter().any(|p| zawiera(p, &m.caly));
            }
        } else if styl & WS_EX_TRANSPARENT.0 == 0 && monitory.iter().any(|m| zawiera(&r, &m.caly)) && pulpit::cudze_i_widoczne(h) {
            pelne.push(r);
        }
    }
}
fn zawiera(a: &RECT, b: &RECT) -> bool {
    a.left <= b.left && a.top <= b.top && a.right >= b.right && a.bottom >= b.bottom
}
pub fn ekrany() -> Vec<Prostokat> {
    monitory().iter().map(|m| m.praca).collect()
}
fn monitory() -> Vec<Monitor> {
    unsafe extern "system" fn dodaj(m: HMONITOR, _: HDC, _: *mut RECT, l: LPARAM) -> windows::core::BOOL {
        unsafe {
            let mut i = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
            if GetMonitorInfoW(m, &mut i).as_bool() {
                let r = i.rcWork;
                let praca = Prostokat { x0: r.left as f32, y0: r.top as f32, x1: r.right as f32, y1: r.bottom as f32 };
                (*(l.0 as *mut Vec<Monitor>)).push(Monitor { h: m, caly: i.rcMonitor, praca, zakryty: false });
            }
        }
        true.into()
    }
    let mut v: Vec<Monitor> = vec![];
    let _ = unsafe { EnumDisplayMonitors(None, None, Some(dodaj), LPARAM(&mut v as *mut _ as isize)) };
    if v.is_empty() {
        v.push(Monitor { h: HMONITOR::default(), caly: RECT { left: 0, top: 0, right: 1280, bottom: 720 }, praca: Prostokat { x0: 0.0, y0: 0.0, x1: 1280.0, y1: 720.0 }, zakryty: false });
    }
    zakryj(&mut v);
    v
}
/// Gra albo film bez ramki. Zmaksymalizowane okno ma ramkę, a przełącznik okien i menu Start to nie gra.
fn aktywne_na_calym_ekranie() -> bool {
    unsafe {
        let h = GetForegroundWindow();
        let (mut r, mut i) = (RECT::default(), MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() });
        let jest = GetWindowRect(h, &mut r).is_ok() && GetMonitorInfoW(MonitorFromWindow(h, MONITOR_DEFAULTTONEAREST), &mut i).as_bool();
        let m = i.rcMonitor;
        jest && r.left <= m.left && r.top <= m.top && r.right >= m.right && r.bottom >= m.bottom
            && GetWindowLongPtrW(h, GWL_STYLE) as u32 & WS_THICKFRAME.0 == 0
            && !matches!(pulpit::klasa(h).as_str(), "Progman" | "WorkerW" | "XamlExplorerHostIslandWindow" | "Windows.UI.Core.CoreWindow")
    }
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

/// W prawym rogu, a gdy stoi tam domek drugiego zwierzaka, to w lewym.
fn nowy_domek(e: Prostokat, sasiad: Option<P>, dpi: f32) -> P {
    let zajete = sasiad.is_some_and(|d| e.zawiera((d.0, d.1 - 1.0)) && d.0 > (e.x0 + e.x1) / 2.0);
    (if zajete { e.x0 + 260.0 * dpi } else { e.x1 - 170.0 }, e.y1 - 6.0)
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
        // Szybkie kliknięcie mieści się między klatkami, dlatego menu pyta też o to, co było od poprzedniej.
        let (lewy, klik, prawy, stukniety) = polecenia::mysz().map_or_else(|| {
            let p = menu::przyciski();
            (p[0] < 0, p != [0; 3], p[1] != 0, p[0] & 1 != 0)
        }, |m| (m.1, m.1, false, false));
        self.pulpit.mysz(lewy, stukniety);
        let we = Wejscie { dt, kursor: kursor(), lewy, bezczynny, ekrany: self.ekrany.clone() };
        self.krok_chwytu(&we);
        self.krok_przybornika(dt);
        self.krok_menu(dt, we.kursor, klik, prawy);
        // Od razu na dysk, bo po zaniku prądu nie byłoby czego odkładać.
        if ![Some(&self.p), self.drugi.as_ref()].into_iter().flatten().any(|p| p.z.ciagnie_ikone()) && self.pulpit.rozlicz() {
            self.zapisz_pamiec();
        }
        #[cfg(feature = "liga")]
        self.krok_ligi(dt, self.co2s == 0.0);
        self.krok_kibica(dt);
        self.krok_pomocy();
        // Schowany albo w trybie ciszy niczego nie szuka, chyba że ktoś go poprosił.
        let (u, pelny) = (self.p.z.ust.clone(), self.pelny_ekran);
        let moze = !u.cisza && !u.ukryty && !pelny;
        let chce = |z: &Silnik, co| moze && (if co == media::Co::Film { u.oglada } else { u.slucha }) || z.seans.reczny() == Some(co);
        let oba = |co| chce(&self.p.z, co) || self.drugi.as_ref().is_some_and(|d| chce(&d.z, co));
        let (gra, rytm) = (media::teraz(oba(media::Co::Film), oba(media::Co::Muzyka) || self.spiewa_w_meczu()), media::rytm());
        for z in [Some(&mut self.p.z), self.drugi.as_mut().map(|d| &mut d.z)].into_iter().flatten() {
            z.seans.gra = gra.clone().filter(|g| chce(z, g.co));
            z.seans.rytm = rytm;
        }
        if !self.slowa_w_meczu(&gra, rytm) {
            self.napisy();
        }
        for z in [Some(&mut self.p.z), self.drugi.as_mut().map(|d| &mut d.z)].into_iter().flatten() {
            if pelny {
                z.wyprostuj(&mut self.pulpit);
                z.tempo_klatek = 0.25;
            } else {
                if MENU.load(Relaxed) {
                    z.zostaw_kursor();
                }
                z.krok(&we, &mut self.pulpit);
            }
        }
        let ruszona = RUSZONA.swap(false, Relaxed);
        let mut nasluch = false;
        for z in [Some(&mut self.p.z), self.drugi.as_mut().map(|d| &mut d.z)].into_iter().flatten() {
            if ruszona {
                z.ruszona_mysz();
            }
            nasluch |= !pelny && z.podejrzewa_pisanie();
        }
        if std::mem::replace(&mut self.nasluch, nasluch) != nasluch {
            nasluchuj_myszy(self.p.zw.h, nasluch);
        }
        if let Some(d) = self.drugi.as_mut().filter(|_| !pelny) {
            self.para.krok([&mut self.p.z, &mut d.z], dt);
        }
        // Gdy od dwóch minut nikogo nie ma przy komputerze, jest cicho; nie budzi w nocy.
        media::pilnuj_ciszy(u.dzwieki && u.ustepuje);
        let slychac = u.dzwieki && !(u.ustepuje && media::ktos_gra()) && !u.cisza && !u.ukryty && !pelny && bezczynny < 120.0;
        for z in [Some(&mut self.p.z), self.drugi.as_mut().map(|d| &mut d.z)].into_iter().flatten() {
            for d in z.sluch.graj.drain(..).filter(|_| slychac) {
                crate::dzwieki::zagraj(d, z.g.id, u.glosnosc);
            }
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
        let mut obok = None;
        if let Some(d) = &mut self.drugi {
            obok = (!d.z.w_domku()).then(|| d.glowa());
            let pierwszy = (!self.p.z.w_domku()).then(|| self.p.glowa());
            d.pokaz(dt, we.kursor, self.pelny_ekran, pierwszy);
        }
        self.p.pokaz(dt, we.kursor, self.pelny_ekran, obok);
    }

    /// Śnieg pada, gdy jest zima, opcja jest włączona i nic nie zajmuje całego ekranu.
    fn krok_sniegu(&mut self) {
        let gestosc = self.p.z.ust.gestosc_opadu();
        if gestosc > 0.0 && self.karta.as_ref().is_some_and(|k| k.is_finished()) {
            let karta = self.karta.take().and_then(|k| k.join().ok()).flatten();
            self.opad = karta.and_then(|k| Opad::nowy(k, w!("ZwierzakDodatek"), &self.ekrany, self.p.dpi, gestosc).ok());
            if let Some(o) = &mut self.opad {
                o.omin(&self.zakryte);
            }
        }
        let pada = self.p.z.zima && self.p.z.ust.gestosc_opadu() > 0.0 && !self.pelny_ekran && (!self.p.z.ust.ukryty || self.p.z.ust.domek);
        if let Some(o) = &mut self.opad {
            o.pokaz(pada);
        }
        if gestosc <= 0.0 {
            (self.opad, self.karta) = (None, None);
        }
    }

    fn krok_budowli(&mut self, dt: f32) {
        let ile = if self.pelny_ekran { 0 } else { self.p.z.budowle.len() };
        while self.budowle.len() < ile {
            let Ok(o) = Okienko::nowe(w!("ZwierzakDodatek"), w!("Balwan")) else { return };
            self.budowle.push(o);
        }
        self.budowle.truncate(ile);
        self.czas_budowli += dt;
        // Stojące kule nic nie robią; gotowy bałwan macha patykiem, więc wystarczy kilka klatek na sekundę.
        let czas = self.czas_budowli > 0.12;
        for (o, b) in self.budowle.iter_mut().zip(&self.p.z.budowle) {
            if b.w_ruchu() || !o.widoczne || czas && (b.gotowy() || self.czas_budowli > 1.0) {
                let (pm, (dx, dy)) = b.klatka(self.p.z.s);
                o.pokaz(&pm, b.x - dx, b.y - dy, 1.0);
            }
        }
        if self.czas_budowli > 1.0 || czas && self.p.z.budowle.iter().any(|b| b.gotowy()) {
            self.czas_budowli = 0.0;
        }
    }

    /// Zebrany śnieg: jedzie z oknami, rośnie, a po potrząśnięciu spada.
    fn krok_pokryw(&mut self, dt: f32) {
        if !self.p.z.zima || !self.p.z.ust.zbiera_snieg || self.pelny_ekran {
            self.pokrywy.clear();
            self.p.z.pokrywy.clear();
            return;
        }
        for p in &mut self.pokrywy {
            let Some(w) = self.p.z.pokrywy.iter_mut().find(|w| w.id == p.id) else { continue };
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
        for w in &mut self.p.z.pokrywy {
            if !w.krok_spadania(dt) {
                spadly.push((w.id, w.x0, w.x1));
            }
        }
        for (id, x0, x1) in spadly {
            self.p.z.pokrywy.retain(|w| w.id != id);
            pokrywa::dosyp_na_dole(&mut self.p.z.pokrywy, x0, x1);
        }
        self.pokrywy.retain(|p| self.p.z.pokrywy.iter().any(|w| w.id == p.id));
        for p in &mut self.pokrywy {
            let Some(w) = self.p.z.pokrywy.iter_mut().find(|w| w.id == p.id) else { continue };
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
        // Na monitorze z filmem albo grą na cały ekran śnieg nie leży.
        let film = |x: f32, y: f32| self.ekrany.iter().zip(&self.zakryte).any(|(e, z)| *z && e.zawiera((x, y)));
        for (i, e) in self.ekrany.iter().enumerate().filter(|(_, e)| !film(e.x0, e.y0)) {
            // Na powiększonym oknie śniegu jest mniej, żeby było widać jego dolny pasek.
            let nisko = okna.iter().any(|o| o.powiekszone && e.zawiera(((o.r.x0 + o.r.x1) / 2.0, (o.r.y0 + o.r.y1) / 2.0)));
            if let Some(w) = self.p.z.pokrywy.iter_mut().find(|w| w.id == -1 - i as isize) {
                w.niech_bedzie_nisko(nisko);
            }
            maja_byc.push((Warstwa::nowa(-1 - i as isize, Rodzaj::Dol, e.x0, e.x1, e.y1, self.p.dpi), RECT::default()));
        }
        // Pięć okien z wierzchu wystarczy; głębszych i tak nie widać.
        for (i, o) in okna.iter().enumerate().filter(|(_, o)| o.r.x1 - o.r.x0 > 300.0 && !film((o.r.x0 + o.r.x1) / 2.0, (o.r.y0 + o.r.y1) / 2.0)).take(5) {
            let mut ramka = RECT::default();
            let _ = unsafe { GetWindowRect(HWND(o.id as *mut c_void), &mut ramka) };
            let przy_gorze = self.ekrany.iter().any(|e| o.r.y0 < e.y0 + 16.0 * self.p.dpi && o.r.y0 > e.y0 - 40.0 && o.r.x0 < e.x1 && o.r.x1 > e.x0);
            let (rodzaj, zapas) = if o.powiekszone || przy_gorze { (Rodzaj::Nawis, 0.0) } else { (Rodzaj::Okno, 5.0 * self.p.dpi) };
            let mut w = Warstwa::nowa(o.id, rodzaj, o.r.x0 + zapas, o.r.x1 - zapas, o.r.y0 + if rodzaj == Rodzaj::Okno { 1.0 } else { 0.0 }, self.p.dpi);
            w.zaslonieta = !self.p.z.widac(&okna, i);
            maja_byc.push((w, ramka));
        }
        let czysto = self.p.z.czysto();
        for w in &mut self.p.z.pokrywy {
            match maja_byc.iter().find(|(n, _)| n.id == w.id) {
                // Pasek zadań albo monitor się zmienił: śnieg na dole zaczyna od nowa.
                Some((n, _)) if w.rodzaj == Rodzaj::Dol && (n.x0, n.x1, n.y) != (w.x0, w.x1, w.y) => w.id = 0,
                None if w.rodzaj == Rodzaj::Dol => w.id = 0,
                None => w.zrzuc(),
                Some((n, _)) => w.zaslonieta = n.zaslonieta,
            }
            if !czysto {
                w.rosnij(minelo * self.p.z.ust.gestosc_opadu());
            }
        }
        self.p.z.pokrywy.retain(|w| w.id != 0);
        for (w, ramka) in maja_byc {
            if !self.p.z.pokrywy.iter().any(|q| q.id == w.id) {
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
                self.p.z.pokrywy.push(w);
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

    /// Słowa piosenki: gdy słuchają obaj, śpiewają na zmianę, linijka jeden, linijka drugi.
    fn napisy(&mut self) {
        let (p, d) = (&mut self.p.z, self.drugi.as_mut().map(|d| &mut d.z));
        // Po aktualizacji najpierw o tym mówi (`pilnuj`), dopiero potem pyta.
        let wolno = !self.pelny_ekran && self.pamiec.wersja == aktualizacje::WERSJA;
        let co = p.szuka_slow().or(d.as_ref().and_then(|d| d.szuka_slow()));
        // Film z YouTube, który dopiero może być piosenką: jeśli baza zna jego słowa, to nią jest.
        let u = &p.ust;
        let domysl = media::domysl().filter(|g| wolno && co.is_none() && !p.odprawiony(&g.tytul) && u.slucha && u.napisy && u.slowa && !u.cisza && !u.ukryty);
        let slowa = crate::slowa::dla_filmu(co.filter(|_| wolno).map(|(g, rytm)| (g, media::z_youtube() || rytm && media::piosenka())), domysl);
        let razem = p.moze_spiewac() && d.as_ref().is_some_and(|d| d.moze_spiewac());
        for (i, z) in [Some(p), d].into_iter().flatten().enumerate() {
            (z.seans.slowa, z.seans.sekunda) = slowa.clone();
            z.seans.glos = razem.then_some(i);
        }
    }

    /// Zaprasza, zmienia albo żegna drugiego zwierzaka, tak jak mówią ustawienia.
    /// `stara` to para sprzed zmiany ustawień.
    fn dopasuj_drugiego(&mut self, wita: bool, stara: Option<String>) {
        let Some(u) = self.p.z.ust.dla_drugiego() else {
            if self.drugi.is_some() {
                self.zapisz_pamiec();
                if let Some(d) = &mut self.drugi {
                    d.z.wyprostuj(&mut self.pulpit);
                }
                (self.drugi, self.chwyt) = (None, None);
                self.p.z.zostan_sam();
            }
            return;
        };
        if let Some(d) = &mut self.drugi {
            d.z.przeladuj(u, d.dpi);
        } else {
            let widac = |p: P| self.ekrany.iter().any(|e| e.zawiera((p.0, p.1 - 1.0)));
            let e = self.ekrany.iter().copied().find(|e| e.zawiera((self.p.z.x, self.p.z.y - 1.0))).unwrap_or(self.ekrany[0]);
            let domek = nowy_domek(e, Some(self.p.z.domek), self.p.dpi);
            let (miejsce, domek, zwiniety) = self.pamiec.drugi.filter(|d| widac(d.0) && widac(d.1)).unwrap_or(((domek.0, e.y1 - 120.0), domek, false));
            let dpi = dpi_w(miejsce);
            let mut z = Silnik::nowy(u, std::mem::take(&mut self.pamiec.worki_drugiego), dpi, miejsce, domek);
            z.zwin_domek(zwiniety);
            z.zima = self.p.z.zima;
            z.zabawy.przyjazn.clone_from(&self.p.z.zabawy.przyjazn);
            z.zabawy.dzien = zabawy::dzis();
            if wita && !z.ust.cisza && !zajety(stan_ekranu()) {
                let id = z.g.id.into();
                z.spadnij(1.4, !self.pamiec.poznane.insert(id), self.pamiec.zlosc().1);
            } else {
                z.gniew = self.pamiec.gniew.1;
            }
            self.drugi = Zwierz::nowy(z, w!("ZwierzakDodatek"), dpi).ok();
        }
        if let Some((k, a, b)) = self.klucz_pary().filter(|n| stara.as_ref() != Some(&n.0)) {
            self.para = Para::nowa(self.pamiec.relacje.get(&k).copied().unwrap_or_else(|| para::na_poczatek(a, b)));
        }
    }
    fn klucz_pary(&self) -> Option<(String, &'static str, &'static str)> {
        let (a, b) = (self.p.z.g.id, self.drugi.as_ref()?.z.g.id);
        Some((Para::klucz(a, b), a, b))
    }
    /// Zmiana gatunku to nowa para, więc relacja tej starej musi być zapisana wcześniej.
    fn zapamietaj_pare(&mut self) -> Option<String> {
        let (k, ..) = self.klucz_pary()?;
        self.pamiec.relacje.insert(k.clone(), self.para.relacja);
        Some(k)
    }
    fn drugiego(&self, h: HWND) -> bool {
        self.drugi.as_ref().is_some_and(|d| d.moje(h))
    }
    fn wez(&mut self, drugi: bool) -> &mut Zwierz {
        match &mut self.drugi {
            Some(d) if drugi => d,
            _ => &mut self.p,
        }
    }
    fn tempo(&self) -> f32 {
        // Ciągnięty domek, bałwan albo rysunek nadąża za ręką także wtedy, gdy zwierzak śpi.
        if self.menu.is_some() || self.chwyt.is_some() || self.przybornik.as_ref().is_some_and(|b| b.rusza_sie()) {
            return 0.016;
        }
        self.drugi.as_ref().map_or(f32::MAX, |d| d.z.tempo_klatek).min(self.p.z.tempo_klatek)
    }

    fn krok_chwytu(&mut self, we: &Wejscie) {
        let kto = match &mut self.drugi {
            Some(d) if self.chwyt_drugiego => d,
            _ => &mut self.p,
        };
        match self.chwyt {
            Some(Chwyt::Zwierzak { start, kiedy }) => {
                let d = (we.kursor.0 - start.0).hypot(we.kursor.1 - start.1);
                if !we.lewy {
                    self.chwyt = None;
                } else if !kto.z.trzymany() && (d > 6.0 || kiedy.elapsed() > Duration::from_millis(260)) {
                    kto.z.chwyc();
                }
            }
            Some(Chwyt::Domek { start, domek, ruszony }) if we.lewy => {
                let (dx, dy) = (we.kursor.0 - start.0, we.kursor.1 - start.1);
                if ruszony || dx.hypot(dy) > 6.0 {
                    self.chwyt = Some(Chwyt::Domek { start, domek, ruszony: true });
                    let cel = (domek.0 + dx, domek.1 + dy);
                    // Kursor nad paskiem zadań dalej należy do swojego monitora.
                    let e = kto.z.ekran_przy(we.kursor);
                    let m = 75.0 * kto.z.s * 1.6;
                    kto.z.domek = (cel.0.clamp(e.x0 + m, e.x1 - m), cel.1.clamp(e.y0 + m * 2.0, e.y1 - 2.0));
                    // Samo okno: rysowanie domku od nowa przy każdym ruchu zacinało.
                    let m = kto.miejsce_domku();
                    let m = (m.0.round() as i32, m.1.round() as i32);
                    if m != (kto.dom.x, kto.dom.y) {
                        kto.dom.przesun(m.0, m.1);
                        kto.dom_kiedy = kto.dom_kiedy.max(0.1);
                    }
                }
            }
            Some(Chwyt::Budowla { nr, start, skad, ruszony }) if we.lewy => {
                let (dx, dy) = (we.kursor.0 - start.0, we.kursor.1 - start.1);
                if (ruszony || dx.hypot(dy) > 6.0) && let Some(b) = self.p.z.budowle.get_mut(nr) {
                    (b.x, b.y) = (skad.0 + dx, skad.1 + dy);
                    self.chwyt = Some(Chwyt::Budowla { nr, start, skad, ruszony: true });
                    self.czas_budowli = 2.0;
                }
            }
            Some(Chwyt::Rysunek { id, start, skad, ruszony }) if we.lewy => {
                let (dx, dy) = (we.kursor.0 - start.0, we.kursor.1 - start.1);
                if ruszony || dx.hypot(dy) > 6.0 {
                    kto.z.przesun_rysunek(id, (skad.0 + dx, skad.1 + dy));
                    self.chwyt = Some(Chwyt::Rysunek { id, start, skad, ruszony: true });
                }
            }
            // Pytanie zniknęło pod wciśniętym przyciskiem.
            Some(Chwyt::Pytanie { nr, .. }) if kto.z.dymek.as_ref().is_none_or(|d| d.nr != nr) => self.chwyt = None,
            // Okienko, z którego zaczął się rzut, mogło w międzyczasie zniknąć razem ze śniegiem.
            Some(Chwyt::Rzecz) if !we.lewy => {
                self.chwyt = None;
                kto.z.rzuc();
            }
            _ => {}
        }
        self.ostatni_ruch = we.kursor;
    }

    // ---------- Rzadsze sprawy ----------
    fn co_dwie_sekundy(&mut self, dt: f32, bezczynny: f32) {
        let monitory = monitory();
        self.ekrany = monitory.iter().map(|m| m.praca).collect();
        self.zakryte = monitory.iter().map(|m| m.zakryty).collect();
        let zima = self.p.z.ust.sniezy() && crate::panel::zima();
        let mut sasiad = self.drugi.as_ref().map(|d| d.z.domek);
        for p in [Some(&mut self.p), self.drugi.as_mut()].into_iter().flatten() {
            let d = p.z.domek;
            if !self.ekrany.iter().any(|e| e.zawiera((d.0, d.1 - 1.0))) {
                let e = self.ekrany.iter().copied().find(|e| e.zawiera((1.0, 1.0))).unwrap_or(self.ekrany[0]);
                p.z.domek = nowy_domek(e, sasiad, p.dpi);
            }
            sasiad = Some(p.z.domek);
            p.z.wroc_na_ekran();
            let dpi = dpi_w((p.z.x, p.z.y));
            if dpi != p.dpi {
                p.dpi = dpi;
                p.dym_obraz = None;
            }
            p.z.ustaw_skale(dpi);
            p.z.zabawy.dzien = zabawy::dzis();
            p.z.licz_dzien();
            p.z.ustaw_zime(zima);
        }
        // Szafa jest wspólna, więc o nowych rzeczach mówi tylko jeden.
        if let Some(d) = &mut self.drugi {
            d.z.zabawy.pelna_szafa &= !self.p.z.zabawy.pelna_szafa;
        }
        // Od razu na dysk: okno ustawień pokazuje serduszka z tego pliku.
        if self.przyjaznie() != self.pamiec.przyjazn {
            self.zapisz_pamiec();
        }
        if self.pulpit.pilnuj_ukladu(self.pelny_ekran) {
            self.zapisz_pamiec();
        }
        let stan = stan_ekranu();
        let zajety = zajety(stan);
        // Na ukrytym pulpicie z próbami Windows zawsze zgłasza pełny ekran.
        self.caly_ekran = zajety && !self.rysuje() && !crate::komputer::proba();
        // Program, który w League of Legends sam rusza myszą, wygląda jak oszustwo, więc przy tej grze nigdy jej nie dotyka.
        let liga = unsafe { FindWindowW(w!("RiotWindowClass"), None) }.is_ok();
        self.pulpit.nie_rusza_myszy = liga;
        for z in [Some(&mut self.p.z), self.drugi.as_mut().map(|d| &mut d.z)].into_iter().flatten() {
            z.grzeczny = liga || zajety && !z.ust.psoci_w_grze;
            if z.grzeczny {
                z.zostaw_kursor();
            }
        }
        // Płachta do rysowania też zajmuje cały ekran, ale to nie gra. Gra włączona z ołówkiem w ręku musi jednak dostać mysz.
        self.sprawdz_gre(dt, liga);
        self.pelny_ekran = self.w_meczu() || self.gry.oglada() || zajety && !self.p.z.ust.na_pelnym_ekranie && (!self.rysuje() || stan != QUNS_BUSY || aktywne_na_calym_ekranie());
        if self.pelny_ekran {
            self.porzuc_pomoc();
            self.p.z.przestan();
            if let Some(d) = &mut self.drugi {
                d.z.przestan();
            }
        }
        let gestosc = self.p.z.ust.gestosc_opadu();
        if self.p.z.zima && gestosc > 0.0 && self.opad.as_ref().is_none_or(|o| !o.aktualny(&self.ekrany, gestosc)) {
            self.karta.get_or_insert_with(Karta::w_tle);
        } else if let Some(o) = &mut self.opad {
            o.omin(&self.zakryte);
        }
        self.uloz_okna();
        #[cfg(feature = "liga")]
        for o in self.widz.iter().flat_map(|w| w.okienka()) {
            o.na_wierzch();
        }
        for o in self.gry.okienka() {
            o.na_wierzch();
        }
        self.pilnuj(dt, bezczynny);
        self.czuwaj(bezczynny);
        self.krok_pytan(dt, bezczynny);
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
            let t = self.p.z.ogolne("minutnik", "");
            self.glosno(format!("{t} ({min} min)"));
        }
        let nowe: Vec<Przypomnienie> = self.p.z.ust.przypomnienia.iter().filter(|p| p.kiedy <= czas && !self.pamiec.odhaczone.contains(&p.kiedy)).cloned().collect();
        for p in nowe {
            self.pamiec.odhaczone.push(p.kiedy);
            let t = self.p.z.ogolne("przypomnienie", "");
            self.glosno(format!("{t} {}", p.tekst));
        }
        self.pamiec.odhaczone.retain(|k| self.p.z.ust.przypomnienia.iter().any(|p| p.kiedy == *k));
        if self.p.z.ust.cisza || self.p.z.ust.ukryty || self.pelny_ekran || bezczynny > 180.0 || self.p.z.przybywa() {
            return;
        }
        if self.pamiec.wersja != aktualizacje::WERSJA {
            let nowsza = aktualizacje::nowsza(aktualizacje::WERSJA, &self.pamiec.wersja);
            let stara_bez_slow = aktualizacje::nowsza("1.3.0", &self.pamiec.wersja);
            let stara = std::mem::replace(&mut self.pamiec.wersja, aktualizacje::WERSJA.into());
            if nowsza {
                // Od 1.3.0 tytuły piosenek wychodzą do sieci, więc mówi o tym raz i wprost.
                let slowa = stara_bez_slow && self.p.z.ust.slowa && self.p.z.ust.napisy && self.p.z.ust.slucha;
                let (rysunki, lyzwy) = (aktualizacje::nowsza("1.6.0", &stara), aktualizacje::nowsza("1.7.0", &stara));
                let t = self.p.z.ogolne(if slowa { "nowe_slowa" } else if rysunki { "nowe_rysunki" } else if lyzwy { "nowe_lyzwy" } else { "aktualizacja" }, "");
                // Ważna wiadomość czeka na powrót człowieka i nic jej nie zasłoni.
                return if slowa || lyzwy { self.p.z.przypomnij(t) } else { self.p.z.mow(t) };
            }
        }
        let u = &self.p.z.ust;
        for (i, (co, min)) in [("woda", u.woda_min), ("oczy", u.oczy_min), ("ruch", u.ruch_min)].into_iter().enumerate() {
            // Czas liczy się od włączenia, a nie od rana.
            self.aktywny_s[i] = if min > 0 { self.aktywny_s[i] + dt } else { 0.0 };
            if min > 0 && self.aktywny_s[i] > min as f32 * 60.0 {
                self.aktywny_s[i] = 0.0;
                let t = self.p.z.ogolne(co, "");
                self.p.z.mow(t);
                return;
            }
        }
        if !self.p.z.ust.czuwa || !self.p.z.bez_odzywki() {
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
                let t = self.p.z.ogolne(co, &ile);
                return self.p.z.mow(t);
            }
        }
        let sylwester = godz.wMonth == 12 && godz.wDay == 31 && godz.wHour >= 20 || godz.wMonth == 1 && godz.wDay == 1;
        // O północy od razu, a poza nią raz w sylwestrowy wieczór i raz w Nowy Rok.
        if sylwester && self.pamiec.swieta_dnia != godz.wDay && (godz.wHour == 0 || fastrand::u8(..60) == 0) {
            self.pamiec.swieta_dnia = godz.wDay;
            return self.p.z.fajerwerki();
        }
        if godz.wMonth == 12 && (20..=26).contains(&godz.wDay) && self.pamiec.swieta_dnia != godz.wDay && fastrand::u8(..60) == 0 {
            self.pamiec.swieta_dnia = godz.wDay;
            let t = self.p.z.ogolne("swieta", "");
            self.p.z.mow(t);
        }
    }
    /// Ważna wiadomość: pokazuje się nawet, gdy zwierzak był schowany.
    fn glosno(&mut self, t: String) {
        self.pokaz_zwierzaka();
        self.p.z.zawolaj();
        self.p.z.przypomnij(t);
        let _ = unsafe { windows::Win32::System::Diagnostics::Debug::MessageBeep(MB_ICONASTERISK) };
    }

    /// Serduszka obu zwierzaków razem.
    fn przyjaznie(&mut self) -> std::collections::BTreeMap<String, zabawy::Przyjazn> {
        let p = &mut self.p.z.zabawy.przyjazn;
        if let Some(d) = &mut self.drugi {
            zabawy::zrownaj(p, &mut d.z.zabawy.przyjazn);
        }
        p.clone()
    }
    fn zapisz_pamiec(&mut self) {
        if let Some(d) = &self.drugi {
            self.pamiec.drugi = Some((d.z.miejsce(), d.z.domek, d.z.zwiniety));
            self.pamiec.worki_drugiego.clone_from(&d.z.worki);
            self.pamiec.gniew.1 = d.z.gniew;
        }
        self.zapamietaj_pare();
        self.pamiec.miejsce = Some(self.p.z.miejsce());
        (self.pamiec.gniew.0, self.pamiec.kiedy) = (self.p.z.gniew, teraz());
        self.pamiec.domek = Some(self.p.z.domek);
        self.pamiec.domek_zwiniety = self.p.z.zwiniety;
        self.pamiec.worki.clone_from(&self.p.z.worki);
        self.pamiec.przyjazn = self.przyjaznie();
        self.pulpit.rozlicz();
        self.pamiec.ruszone.clone_from(&self.pulpit.ruszone);
        self.pamiec.ruszone_ikony.clone_from(&self.pulpit.stare);
        self.pamiec.ulozenia.clone_from(&self.pulpit.zapamietane);
        self.pamiec.psoty = self.pulpit.psoty;
        let _ = ustawienia::zapisz(PLIK_STANU, &self.pamiec);
    }

    /// Podmiana programu w locie: nowa wersja startuje obok, przejmuje pamięć i dopiero wtedy ta się kończy.
    /// Od spodu: domki i rysunki, przybornik z płachtą, a nad nimi zwierzaki i dymki.
    fn uloz_okna(&self) {
        let oba = || [self.drugi.as_ref(), Some(&self.p)].into_iter().flatten();
        for p in oba() {
            for o in std::iter::once(&p.dom).chain(p.kartki.iter().filter(|k| Some(k.id) != p.nad).map(|k| &k.o)).chain(p.ob.as_ref()).chain([&p.rz]) {
                o.na_wierzch();
            }
        }
        if let Some(b) = &self.przybornik {
            b.na_wierzch();
        }
        for p in oba() {
            for o in std::iter::once(&p.zw).chain(p.kartki.iter().filter(|k| Some(k.id) == p.nad).map(|k| &k.o)).chain([&p.dym]) {
                o.na_wierzch();
            }
        }
    }
    fn sprawdz_nowa_wersje(&mut self) {
        let Some(nowy) = czas_exe() else { return };
        let zapisany = nowy.elapsed().is_ok_and(|d| d.as_secs() >= 1);
        if Some(nowy) != self.exe && zapisany && self.chwyt.is_none() && !self.rysuje() && self.menu.is_none() && self.pomoc.is_none() && !self.nowosci.konczy() {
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
        let k = self.p.z.postac();
        let mut pm = Pixmap::new(32, 32).unwrap();
        let mut p = Plotno::nowe(&mut pm, tiny_skia::Transform::from_scale(0.21, 0.21));
        p.przesun(-55.0, -30.0);
        rysuj(&mut p, k, &Poza::default());
        let pm = naklejka(&pm, 1.0);
        let ikona = ikona_z(&pm, None);
        unsafe {
            let mut n = NOTIFYICONDATAW {
                cbSize: size_of::<NOTIFYICONDATAW>() as u32,
                hWnd: self.p.zw.h,
                uID: 1,
                uFlags: NIF_ICON | NIF_TIP | NIF_MESSAGE,
                uCallbackMessage: WM_ZASOBNIK,
                hIcon: ikona,
                ..Default::default()
            };
            let nazwa: Vec<u16> = format!("PulPet: {}", t(self.p.z.g.nazwa)).encode_utf16().take(60).collect();
            let mut tip = [0u16; 128];
            tip[..nazwa.len()].copy_from_slice(&nazwa);
            n.szTip = tip;
            let _ = Shell_NotifyIconW(co, &n);
            let _ = DestroyIcon(std::mem::replace(&mut self.ikona, ikona));
        }
    }

    fn wykonaj(&mut self, drugi: bool, p: Polecenie, arg: usize) {
        use Polecenie::*;
        self.zamknij_menu();
        if !matches!(p, Przeladuj | Zakoncz | IkonyNaMiejsce | ZapamietajIkony) {
            self.pokaz_zwierzaka();
        }
        // Zebrany śnieg należy do pierwszego.
        let kto = match &mut self.drugi {
            Some(d) if drugi && !matches!(p, Kula | Odsniez | Sniezka | Przeladuj) => d,
            _ => &mut self.p,
        };
        kto.z.sluch.uslysz();
        match p {
            Przeladuj => {
                let stary = (kto.z.g.id, kto.z.ust.odmiana(), crate::jezyk::en());
                // Plik chwilowo zajęty: zostają dotychczasowe.
                let Some(u) = Ustawienia::sprobuj() else { return };
                crate::jezyk::ustaw(&u.jezyk);
                let para = self.zapamietaj_pare();
                // Kto właśnie sam wyłączył śnieg, nie chce zaraz słyszeć, że by się przydał.
                if self.p.z.ust.sniezy() && !u.sniezy() {
                    self.nie_wlaczaj_sniegu();
                }
                self.p.z.przeladuj(u, self.p.dpi);
                #[cfg(feature = "liga")]
                self.oddaj_widza();
                self.oddaj_kibica();
                self.co2s = 9.0;
                if stary != (self.p.z.g.id, self.p.z.ust.odmiana(), crate::jezyk::en()) {
                    self.ustaw_ikone(NIM_MODIFY);
                }
                self.p.dom_kiedy = 0.0;
                self.dopasuj_drugiego(true, para);
            }
            Ciekawostka => kto.z.ciekawostka(),
            Zart => kto.z.zart(),
            Sztuczka if arg == 0 => kto.z.popis(),
            Sztuczka => kto.z.inna_sztuczka(),
            Zabawka => {
                let (r, z) = kto.z.g.zabawki[arg.min(kto.z.g.zabawki.len() - 1)];
                kto.z.daj(r, Some(z));
            }
            Nakarm => {
                let r = kto.z.je()[arg.min(kto.z.je().len() - 1)];
                kto.z.daj(r, None);
            }
            Napoj => kto.z.daj(kto.z.g.picie, None),
            Zawolaj => kto.z.zawolaj(),
            DoDomku => kto.z.do_domku(),
            Spij => kto.z.spij(),
            PrzesunOkno => {
                if !kto.z.przeciagnij_okno(&mut self.pulpit, false) {
                    kto.z.mow(t("Nie widzę okna, które dam radę ruszyć. Powiększonych na cały ekran nie uciągnę."));
                }
            }
            ZminimalizujOkno => {
                if !kto.z.zminimalizuj_okno(&mut self.pulpit, false) {
                    kto.z.mow(t("Tu nie ma już czego zwijać."));
                }
            }
            PrzesunIkone => {
                if !kto.z.przeciagnij_ikone(&mut self.pulpit) {
                    kto.z.mow(t("Nie widzę ikony, którą da się przesunąć, nie rozpychając innych."));
                }
            }
            IkonyNaMiejsce => {
                [Some(&mut self.p), self.drugi.as_mut()].into_iter().flatten().for_each(|p| p.z.zostaw_ikone());
                // Na pytanie „odłożyć?” cofa tylko to, o co pytał; z menu cały pulpit.
                let co = match if arg == 0 { self.pulpit.odloz_wszystko() } else { self.pulpit.ikony_na_miejsce(false) } {
                    (0, 0) => t("Wszystkie ikony są na swoich miejscach.").into(),
                    (_, 0) => t("Gotowe! Ikony są tam, gdzie były.").into(),
                    _ if self.pulpit.windows_uklada() => t("Windows sam układa teraz ikony. Żeby stały po Twojemu, kliknij prawym na pulpicie, wybierz „Widok” i wyłącz autorozmieszczanie.").into(),
                    (0, zle) => tf("Nie dam rady odłożyć teraz ikon: {1}. Jeśli zmieniły się monitory, spróbuj po powrocie do starych.", &[&zle]),
                    (n, zle) => tf("Na swoje miejsca wróciło ikon: {1}. Uparło się i zostało: {2}. Spróbuj jeszcze raz za chwilę.", &[&n, &zle]),
                };
                self.wez(drugi).z.mow(co);
                self.zapisz_pamiec();
            }
            ZapamietajIkony => {
                [Some(&mut self.p), self.drugi.as_mut()].into_iter().flatten().for_each(|p| p.z.zostaw_ikone());
                let co = match self.pulpit.zapamietaj_ulozenie() {
                    0 => t("Nie widzę teraz pulpitu. Spróbuj jeszcze raz za chwilę.").into(),
                    n => tf("Zapamiętane! Ikon: {1}. Gdy się rozjadą, kliknij mnie prawym i wybierz „Odłóż ikony”.", &[&n]),
                };
                self.wez(drugi).z.mow(co);
                self.zapisz_pamiec();
            }
            Przewietrz => self.przewietrz(),
            StanKomputera => {
                let s = pulpit::stan();
                let b = s.bateria.map_or(String::new(), |(b, prad)| tf(if prad { " Bateria: {1}%, ładuje się." } else { " Bateria: {1}%." }, &[&b]));
                kto.z.mow(tf("Na dysku C zostało {1} GB ({2}%). Pamięć zajęta w {3}%.{4} Komputer działa od {5} godz. {6} min.", &[&s.dysk_gb, &s.dysk_procent, &s.pamiec, &b, &s.godziny, &s.minuty]));
            }
            Minutnik => {
                self.pamiec.minutniki.push((teraz() + arg as u64 * 60, arg as u32));
                kto.z.mow(tf("Odliczam {1} min. Dam znać!", &[&arg]));
                // Okno pokazuje minutniki z tego pliku.
                self.zapisz_pamiec();
            }
            StopMinutnika => {
                self.pamiec.minutniki.retain(|m| m.0 != arg as u64);
                kto.z.mow(t("Dobrze, już nie odliczam."));
                self.zapisz_pamiec();
            }
            Sniezka => kto.z.sniezka(),
            Odsniez => {
                if !kto.z.odsniez(true) {
                    kto.z.mow(t("Tu już jest czyściutko!"));
                }
            }
            Balwan => kto.z.ulep_balwana(),
            Odruch => kto.z.odruch(),
            Przepros => kto.z.przepros(),
            Kula => {
                if !kto.z.tocz_kule() {
                    kto.z.mow(t("Za mało śniegu na kulę. Daj mu chwilę napadać."));
                }
            }
            Zabawa => kto.z.zabawa(arg),
            Fajerwerki => kto.z.fajerwerki(),
            Film => kto.z.razem(media::Co::Film),
            Muzyka => kto.z.razem(media::Co::Muzyka),
            Para => self.para.popros(arg),
            Rysuj => self.rysuj_na_pulpicie(),
            Zmaz => self.zmaz_wszystko(),
            Czytaj => self.poczytaj(true),
            Oprowadz => {
                let z = &mut self.p.z;
                if z.grzeczny { z.mow(t("Teraz siedzę cicho przy grze. Kliknij jeszcze raz, jak skończymy!")) } else { z.oprowadz() }
            }
            Slowa => {
                let Some(znak) = kto.z.seans.gra.as_ref().filter(|_| kto.z.seans.slowa.is_some()).map(crate::slowa::znak) else {
                    return kto.z.mow(t("Teraz nie pokazuję słów żadnej piosenki, więc nie mam czego poprawić."));
                };
                self.zmien(drugi, |u| {
                    let ile = u.poprawki_slow.remove(&znak).unwrap_or(0.0) + if arg == 2 { -0.25 } else { 0.25 };
                    if arg != 0 && ile != 0.0 {
                        u.poprawki_slow.insert(znak, ile.clamp(-10.0, 10.0));
                    }
                });
            }
            // Kliknięte w menu albo w oknie (1), a nie polecenie od nowszej wersji (0).
            Zakoncz if arg == 1 && self.pozegnaj() => {}
            Zakoncz => unsafe {
                for z in [Some(&mut self.p.z), self.drugi.as_mut().map(|d| &mut d.z)].into_iter().flatten() {
                    z.wyprostuj(&mut self.pulpit);
                }
                if !self.przekazany() {
                    self.pulpit.rozlicz_teraz();
                    self.pulpit.spojrz_teraz();
                    self.zapisz_pamiec();
                }
                let n = NOTIFYICONDATAW { cbSize: size_of::<NOTIFYICONDATAW>() as u32, hWnd: self.p.zw.h, uID: 1, ..Default::default() };
                let _ = Shell_NotifyIconW(NIM_DELETE, &n);
                PostQuitMessage(0);
            },
        }
    }
    /// Zmiana ustawień z menu trafia do pliku, żeby okno i zwierzak widziały to samo.
    /// Zwraca, czy był schowany.
    fn pokaz_zwierzaka(&mut self) -> bool {
        let byl = self.p.z.ust.ukryty;
        if byl {
            self.zmien(false, |u| u.ukryty = false);
        }
        byl
    }
    fn zmien(&mut self, drugi: bool, f: impl FnOnce(&mut Ustawienia)) {
        self.zmienione(drugi, f);
    }
    /// To samo; `false`, gdy nie dało się zapisać i zwierzak właśnie o tym mówi.
    fn zmienione(&mut self, drugi: bool, f: impl FnOnce(&mut Ustawienia)) -> bool {
        let mut u = self.p.z.ust.clone();
        u.zmien(drugi, f);
        if let Err(e) = u.zapisz() {
            self.p.z.mow(tf("Nie mogę zapisać ustawień: {1}", &[&e]));
            return false;
        }
        self.wykonaj(false, Polecenie::Przeladuj, 0);
        true
    }
}

// ---------- Menu ----------
/// Pozycja menu to po prostu czynność; numer w Windows = miejsce na liście.
/// Ikona, a z podanym czubkiem kursor: `czubek` to odległość od lewego i górnego brzegu.
fn ikona_z(pm: &Pixmap, czubek: Option<u32>) -> HICON {
    let (w, h) = (pm.width() as i32, pm.height() as i32);
    let bgra: Vec<u8> = pm.pixels().iter().flat_map(|q| { let c = q.demultiply(); [c.blue(), c.green(), c.red(), c.alpha()] }).collect();
    let zera = vec![0u8; (w as usize).div_ceil(16) * 2 * h as usize];
    let c = czubek.unwrap_or(0);
    unsafe {
        let kolor = CreateBitmap(w, h, 1, 32, Some(bgra.as_ptr() as *const c_void));
        let maska = CreateBitmap(w, h, 1, 1, Some(zera.as_ptr() as *const c_void));
        let ikona = CreateIconIndirect(&ICONINFO { fIcon: czubek.is_none().into(), xHotspot: c, yHotspot: c, hbmMask: maska, hbmColor: kolor }).unwrap_or_default();
        let _ = DeleteObject(kolor.into());
        let _ = DeleteObject(maska.into());
        ikona
    }
}

enum Co {
    P(Polecenie, usize),
    /// „To jest…” z menu rysunku.
    ToJest(u32, usize),
    Zmaz(u32),
    BezPrzybornika,
    Zmien(fn(&mut Ustawienia)),
    Okno,
}
struct Menu(HMENU);
/// Czy jakieś menu, systemowe albo karteczka, jest teraz otwarte.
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
    fn kreska(&self) {
        let _ = unsafe { AppendMenuW(self.0, MF_SEPARATOR, 0, None) };
    }
}
/// Prawy klik: rysunek i przybornik mają krótkie menu systemowe, a zwierzak własną karteczkę z `menu.rs`.
fn menu(h: HWND) {
    let mut l: Vec<Co> = vec![];
    let Some((d, Some(m))) = z_app(|a| {
        let d = a.drugiego(h);
        a.wez(d).z.poczekaj();
        if a.przybornik.as_ref().is_some_and(|b| b.o.h == h) {
            let m = Menu::nowe();
            m.dodaj(&mut l, t("Zmaż wszystkie rysunki"), false, Co::P(Polecenie::Zmaz, 0));
            m.dodaj(&mut l, t("Schowaj przybornik"), false, Co::BezPrzybornika);
            a.zamknij_menu();
            return (d, Some(m));
        }
        if let Some(id) = a.wez(d).rysunek_pod(h) {
            let (m, to) = (Menu::nowe(), Menu::nowe());
            let jest = a.wez(d).z.malowanie.rysunki.iter().find(|r| r.id == id).and_then(|r| r.co);
            for (i, r) in crate::rysunek::RZECZY.iter().enumerate() {
                to.dodaj(&mut l, &crate::jezyk::z_przedimkiem(r.1), jest == Some(i), Co::ToJest(id, i));
            }
            m.pod(t("To jest…"), to);
            m.dodaj(&mut l, t("Zmaż ten rysunek"), false, Co::Zmaz(id));
            m.dodaj(&mut l, t("Zmaż wszystkie rysunki"), false, Co::P(Polecenie::Zmaz, 0));
            m.kreska();
            m.dodaj(&mut l, t("Rysuj dalej"), false, Co::P(Polecenie::Rysuj, 0));
            a.zamknij_menu();
            return (d, Some(m));
        }
        a.otworz_menu(d, h);
        (d, None)
    }) else { return };
    wybierz(h, d, m, l);
}
/// Ikona przy zegarze.
fn menu_zasobnika(h: HWND) {
    let mut l: Vec<Co> = vec![];
    let Some(m) = z_app(|a| {
        a.zamknij_menu();
        let (m, u) = (Menu::nowe(), &a.p.z.ust);
        m.dodaj(&mut l, t(if u.ukryty { "Pokaż zwierzaka" } else { "Schowaj zwierzaka" }), false, Co::Zmien(|u| u.ukryty = !u.ukryty));
        m.dodaj(&mut l, t("Okno zwierzaka…"), false, Co::Okno);
        m.dodaj(&mut l, t("Cisza i spokój"), u.cisza, Co::Zmien(|u| u.cisza = !u.cisza));
        m.kreska();
        m.dodaj(&mut l, t("Zakończ"), false, Co::P(Polecenie::Zakoncz, 1));
        m
    }) else { return };
    wybierz(h, false, m, l);
}
/// Pokazuje systemowe menu przy kursorze i robi to, co ktoś w nim wybrał.
fn wybierz(h: HWND, d: bool, m: Menu, mut l: Vec<Co>) {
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
        Co::P(p, arg) => { z_app(|a| a.wykonaj(d, p, arg)); }
        Co::ToJest(id, co) => { z_app(|a| a.naucz_rysunku(d, id, co)); }
        Co::BezPrzybornika => { z_app(|a| a.zmien(false, |u| u.przybornik = false)); }
        Co::Zmaz(id) => { z_app(|a| { let z = &mut a.wez(d).z; z.malowanie.zmaz(Some(id)); z.rysunek_zmazany(); }); }
        Co::Zmien(f) => { z_app(|a| a.zmien(d, f)); }
        Co::Okno => { uruchom_siebie(&["--okno"]); }
    }
}

/// Pasek zadań powstał od nowa (restart Eksploratora, start Windows) i zgubił ikonę.
static PASEK_WSTAL: std::sync::LazyLock<u32> = std::sync::LazyLock::new(|| unsafe { RegisterWindowMessageW(w!("TaskbarCreated")) });

/// Mysz dała znak: ruch, przycisk albo kółko.
static RUSZONA: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
/// Windows mówi tylko, kiedy ostatnio ktoś użył myszy albo klawiatury, bez rozróżnienia. Gdy to wygląda na pisanie, program przez chwilę
/// nasłuchuje samej myszy. Klawiatury nie nasłuchuje nigdy.
fn nasluchuj_myszy(okno: HWND, tak: bool) {
    use windows::Win32::UI::Input::{RAWINPUTDEVICE, RIDEV_INPUTSINK, RIDEV_REMOVE, RegisterRawInputDevices};
    let r = RAWINPUTDEVICE { usUsagePage: 1, usUsage: 2, dwFlags: if tak { RIDEV_INPUTSINK } else { RIDEV_REMOVE }, hwndTarget: if tak { okno } else { HWND::default() } };
    let _ = unsafe { RegisterRawInputDevices(&[r], size_of::<RAWINPUTDEVICE>() as u32) };
}

unsafe extern "system" fn procedura(h: HWND, m: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    #[cfg(feature = "liga")]
    if (m == WM_LBUTTONDOWN || m == WM_RBUTTONUP) && z_app(|a| a.klik_widza(h, m == WM_LBUTTONDOWN)) == Some(true) {
        return LRESULT(0);
    }
    #[cfg(feature = "liga")]
    if m == WM_LBUTTONDOWN && z_app(|a| a.klik_listy(h)) == Some(true) {
        return LRESULT(0);
    }
    if matches!(m, WM_LBUTTONDOWN | WM_LBUTTONUP | WM_MOUSEMOVE | WM_RBUTTONUP | WM_SETCURSOR | WM_CAPTURECHANGED) && z_app(|a| a.mysz_przybornika(h, m, wp)).flatten().is_some() {
        return LRESULT((m == WM_SETCURSOR) as isize);
    }
    if matches!(m, WM_LBUTTONDOWN | WM_LBUTTONUP | WM_RBUTTONUP | WM_SETCURSOR | WM_CAPTURECHANGED | WM_HOTKEY) && z_app(|a| a.mysz_menu(h, m)).flatten().is_some() {
        return LRESULT((m == WM_SETCURSOR) as isize);
    }
    match m {
        WM_TIMER => {
            z_app(|a| {
                let dt = a.ostatnio.elapsed().as_secs_f32();
                // Schowany albo pod grą na cały ekran nie ma czego animować.
                let spokoj = a.pelny_ekran || a.p.z.ust.ukryty && a.pokrywy.is_empty() && a.budowle.is_empty() && !a.rysuje() && a.menu.is_none();
                let tempo = a.tempo_widza().or(a.gry.tempo()).unwrap_or(if spokoj { 0.25 } else { a.tempo() });
                if dt >= tempo - 0.004 {
                    a.ostatnio = Instant::now();
                    a.krok(dt);
                    // Gdy nic się nie rusza, procesor też może spać. Tylko przy zmianie, bo ustawienie liczy czas od nowa.
                    let zegar = if tempo > 0.2 { 250 } else if tempo >= 0.05 && (a.w_meczu() || a.gry.oglada()) { 50 } else { 15 };
                    if std::mem::replace(&mut a.zegar, zegar) != zegar {
                        unsafe { SetTimer(Some(h), 1, zegar, None) };
                    }
                }
            });
        }
        WM_INPUT => {
            RUSZONA.store(true, Relaxed);
            // Windows sprząta po takim komunikacie dopiero tutaj.
            return unsafe { DefWindowProcW(h, m, wp, lp) };
        }
        polecenia::WM_MYSZ => polecenia::ustaw_mysz(wp.0, lp.0),
        WM_POLECENIE => {
            if let Some(p) = Polecenie::z_liczby(wp.0 & !polecenia::DRUGIEMU) {
                z_app(|a| a.wykonaj(wp.0 & polecenia::DRUGIEMU != 0, p, lp.0 as usize));
            }
        }
        // Menedżer zadań albo instalator prosi okno o zamknięcie. Domyślnie znikłoby tylko ono, a domek i dymek zostałyby zamrożone.
        WM_CLOSE => {
            z_app(|a| a.wykonaj(false, Polecenie::Zakoncz, 0));
        }
        WM_ZASOBNIK => match lp.0 as u32 {
            WM_LBUTTONUP => {
                if z_app(|a| a.pokaz_zwierzaka()) == Some(false) {
                    uruchom_siebie(&["--okno"]);
                }
            }
            WM_RBUTTONUP => menu_zasobnika(h),
            _ => {}
        },
        WM_LBUTTONDOWN => {
            let k = kursor();
            z_app(|a| {
                unsafe { SetCapture(h) };
                a.chwyt_drugiego = a.drugiego(h);
                let kto = a.wez(a.chwyt_drugiego);
                a.chwyt = if h == kto.zw.h && (kto.z.nie_odda() || kto.z.klik_zabawy(k)) {
                    None
                } else if h == kto.zw.h {
                    Some(Chwyt::Zwierzak { start: k, kiedy: Instant::now() })
                } else if h == kto.dom.h {
                    Some(Chwyt::Domek { start: k, domek: kto.z.domek, ruszony: false })
                } else if kto.ob.as_ref().is_some_and(|o| o.h == h) {
                    kto.z.klik_obrazka();
                    None
                } else if let Some((id, r)) = kto.rysunek_pod(h).and_then(|id| Some((id, kto.z.malowanie.rysunki.iter().find(|r| r.id == id)?))) {
                    Some(Chwyt::Rysunek { id, start: k, skad: (r.x, r.y), ruszony: false })
                } else if h == kto.rz.h {
                    kto.z.podnies_rzecz();
                    Some(Chwyt::Rzecz)
                } else if a.pokrywy.iter().any(|p| p.o.h == h) {
                    // Garść zebranego śniegu: przytrzymaj, zamachnij się i puść.
                    if a.p.z.ust.ukryty {
                        return;
                    }
                    let s = a.p.z.s;
                    a.p.z.kop(k, 24.0 * s);
                    a.p.z.sniezka();
                    if !std::mem::replace(&mut a.podpowiedz_kuli, true) {
                        a.p.z.mow(t("Tocz kulę po śniegu, a urośnie. Puść spokojnie, żeby ją odłożyć, albo zamachnij się i rzuć!"));
                    }
                    Some(Chwyt::Rzecz)
                } else if let Some(nr) = a.budowle.iter().position(|o| o.h == h) {
                    let Some(b) = a.p.z.budowle.get(nr) else { return };
                    if b.gotowy() {
                        Some(Chwyt::Budowla { nr, start: k, skad: (b.x, b.y), ruszony: false })
                    } else {
                        a.p.z.chwyc_kule(nr);
                        Some(Chwyt::Rzecz)
                    }
                } else if h == a.p.dym.h && a.za_wczesny_klik() {
                    None
                } else if h == a.p.dym.h && let Some(d) = a.p.z.dymek.as_ref().filter(|d| d.pyta) {
                    Some(Chwyt::Pytanie { nr: d.nr, guzik: a.p.dym.guzik(k, a.p.dpi, d) })
                } else {
                    // Kliknięty dymek znika, a słowa piosenki milkną u obu: co druga linijka nie miałaby sensu.
                    let d = a.chwyt_drugiego;
                    if a.wez(d).z.zamknij_dymek() {
                        a.wez(!d).z.bez_slow();
                    }
                    None
                };
            });
        }
        // Mysz zabrał ktoś inny (UAC, blokada ekranu), więc puszczenie już nie przyjdzie.
        WM_CAPTURECHANGED => {
            z_app(|a| if matches!(a.chwyt, Some(Chwyt::Domek { .. } | Chwyt::Budowla { .. } | Chwyt::Rysunek { .. } | Chwyt::Pytanie { .. })) { a.chwyt = None });
        }
        WM_LBUTTONUP => {
            let k = kursor();
            z_app(|a| {
                let _ = unsafe { ReleaseCapture() };
                let (chwyt, d) = (a.chwyt.take(), a.chwyt_drugiego);
                let dalej = matches!(chwyt, Some(Chwyt::Zwierzak { .. })) && !d && !a.p.z.trzymany() && a.dalej_w_pomocy();
                let kto = a.wez(d);
                match chwyt {
                    Some(Chwyt::Zwierzak { .. }) if kto.z.trzymany() => kto.z.pusc(),
                    // Kliknięty w locie spokojnie doleci na ziemię.
                    Some(Chwyt::Zwierzak { .. }) if kto.z.przybywa() => {}
                    Some(Chwyt::Zwierzak { .. }) if dalej => {}
                    Some(Chwyt::Zwierzak { .. }) => {
                        kto.z.poglaszcz();
                        a.para.poglaskany(d as usize);
                    }
                    Some(Chwyt::Domek { ruszony: false, .. }) => {
                        let (m, (p, r)) = (kto.miejsce_domku(), kto.przyciski());
                        let trafiony = p.iter().position(|q| (q.0 + m.0 - k.0).hypot(q.1 + m.1 - k.1) < r * 1.4);
                        match trafiony {
                            _ if kto.z.zwiniety => kto.z.zwin_domek(false),
                            Some(0) => kto.z.zwin_domek(true),
                            Some(_) => {
                                a.zmien(false, |u| u.domek = false);
                                a.wez(d).z.mow(t("Domek schowany. Wróci, gdy klikniesz mnie prawym przyciskiem i wybierzesz „Pokaż domek”."));
                            }
                            None if kto.z.klik_choinki(k) => {}
                            // Kliknięty bałwan się rozsypuje, a kliknięty kopczyk zaprasza do lepienia nowego.
                            None if kto.z.zima && k.0 < m.0 + (kto.z.lewy_domku() - 12.0) * kto.z.s * 1.6 => {
                                if !kto.z.rozwal_balwana() && kto.z.balwan < 0.3 {
                                    a.wykonaj(d, Polecenie::Balwan, 0);
                                }
                            }
                            // Schowany zwierzak wychodzi na kliknięcie swojego domku.
                            None if kto.z.ust.ukryty => {
                                a.pokaz_zwierzaka();
                                a.wez(d).z.klik_domku();
                            }
                            None => kto.z.klik_domku(),
                        }
                    }
                    Some(Chwyt::Domek { .. }) => a.zapisz_pamiec(),
                    Some(Chwyt::Rzecz) => kto.z.rzuc(),
                    Some(Chwyt::Budowla { nr, ruszony: false, .. }) => a.p.z.rozwal_budowle(nr),
                    Some(Chwyt::Rysunek { id, ruszony: false, .. }) => kto.z.klik_rysunku(id),
                    // W nowym miejscu kreska może kogoś zamknąć albo wypuścić.
                    Some(Chwyt::Rysunek { .. }) => kto.z.malowanie.wersja += 1,
                    Some(Chwyt::Budowla { .. }) => {}
                    Some(Chwyt::Pytanie { nr, guzik }) => {
                        if a.p.z.dymek.as_ref().is_some_and(|d| d.nr == nr && a.p.dym.guzik(k, a.p.dpi, d) == guzik) {
                            a.klik_pytania(k);
                        }
                    }
                    None => {}
                }
            });
        }
        WM_MOUSEMOVE => {
            let k = kursor();
            z_app(|a| {
                let d = (k.0 - a.ostatni_ruch.0).hypot(k.1 - a.ostatni_ruch.1);
                a.ostatni_ruch = k;
                if matches!(a.chwyt, Some(Chwyt::Domek { .. })) {
                    a.krok_chwytu(&Wejscie { dt: 0.0, kursor: k, lewy: wp.0 & 1 != 0, bezczynny: 0.0, ekrany: vec![] });
                }
                let wolne = a.chwyt.is_none();
                let kto = a.wez(a.drugiego(h));
                if h == kto.zw.h && d < 80.0 && wolne && !kto.z.przybywa() {
                    kto.z.glaszcze(d);
                }
            });
        }
        WM_RBUTTONUP => menu(h),
        WM_MOUSEACTIVATE => return LRESULT(MA_NOACTIVATE as isize),
        WM_DISPLAYCHANGE | WM_POWERBROADCAST => {
            if m == WM_DISPLAYCHANGE || [PBT_APMRESUMEAUTOMATIC, PBT_APMRESUMESUSPEND].contains(&(wp.0 as u32)) {
                crate::pulpit::EKRAN_DRGNAL.store(true, Relaxed);
            }
            return unsafe { DefWindowProcW(h, m, wp, lp) };
        }
        WM_QUERYENDSESSION => {
            z_app(|a| {
                // Pamięć należy już do nowej wersji.
                if !a.przekazany() {
                    a.pulpit.rozlicz_teraz();
                    a.zapisz_pamiec();
                }
            });
            return LRESULT(1);
        }
        m if m == *PASEK_WSTAL => { z_app(|a| if h == a.p.zw.h { a.ustaw_ikone(NIM_ADD) }); }
        _ => return unsafe { DefWindowProcW(h, m, wp, lp) },
    }
    LRESULT(0)
}

pub fn dziala() -> bool {
    polecenia::zwierzak_dziala()
}

#[cfg(test)]
mod testy {
    use super::*;
    #[test]
    fn domki_nie_staja_jeden_na_drugim() {
        let e = Prostokat { x0: 0.0, y0: 0.0, x1: 1920.0, y1: 1032.0 };
        // Odłączony monitor: drugi domek został poza ekranem, a pierwszy właśnie stanął w rogu.
        let a = nowy_domek(e, Some((2500.0, 1026.0)), 1.0);
        let b = nowy_domek(e, Some(a), 1.0);
        assert_eq!((a, b), ((1750.0, 1026.0), (260.0, 1026.0)));
        assert_eq!(nowy_domek(e, None, 1.0), a);
    }
    /// Na prawdziwym Windowsie: ruch myszy o zero pikseli widać tylko podczas nasłuchu, a naciśnięcia klawisza nie widać nigdy.
    #[test]
    #[ignore]
    fn slyszy_sama_mysz() {
        use windows::Win32::UI::Input::KeyboardAndMouse::*;
        let k = w!("ZwierzakProbaMyszy");
        let o = unsafe {
            let modul = GetModuleHandleW(None).unwrap().into();
            RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(procedura), hInstance: modul, lpszClassName: k, ..Default::default() });
            CreateWindowExW(Default::default(), k, None, Default::default(), 0, 0, 0, 0, None, None, Some(modul), None).unwrap()
        };
        let po = |i: INPUT| unsafe {
            RUSZONA.store(false, Relaxed);
            SendInput(&[i], size_of::<INPUT>() as i32);
            let (t, mut m) = (Instant::now(), MSG::default());
            while t.elapsed().as_millis() < 200 {
                while PeekMessageW(&mut m, None, 0, 0, PM_REMOVE).as_bool() {
                    DispatchMessageW(&m);
                }
                std::thread::sleep(std::time::Duration::from_millis(5));
            }
            RUSZONA.load(Relaxed)
        };
        let mysz = INPUT { r#type: INPUT_MOUSE, Anonymous: INPUT_0 { mi: MOUSEINPUT { dwFlags: MOUSEEVENTF_MOVE, ..Default::default() } } };
        // Klawisz bez znaczenia: samo puszczenie F24.
        let klawisz = INPUT { r#type: INPUT_KEYBOARD, Anonymous: INPUT_0 { ki: KEYBDINPUT { wVk: VK_F24, dwFlags: KEYEVENTF_KEYUP, ..Default::default() } } };
        let bez = po(mysz);
        nasluchuj_myszy(o, true);
        let (z, kl) = (po(mysz), po(klawisz));
        nasluchuj_myszy(o, false);
        println!("bez nasłuchu {bez}, z nasłuchem {z}, klawisz {kl}, po wyłączeniu {}", po(mysz));
        assert!(!bez && z);
    }
}

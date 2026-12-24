//! Inne gry na (prawie) cały ekran: siada w lewym dolnym rogu z popcornem i czasem coś powie. Moduł jest częścią `okna.rs`.
//! O grze wie tylko tyle, że jej okno jest na wierzchu: nie czyta jej obrazu ani pamięci, a wszystkie kliknięcia przechodzą do gry.
use super::*;
use crate::{
    komputer,
    silnik::{Ikona, Okno},
};

/// Niczego nie widzi i niczego nie dotyka.
struct Nic;
impl Swiat for Nic {
    fn okna(&mut self) -> Vec<Okno> {
        vec![]
    }
    fn ustaw_okno(&mut self, _: isize, _: f32, _: f32) {}
    fn minimalizuj(&mut self, _: isize) {}
    fn ikony(&mut self) -> Vec<Ikona> {
        vec![]
    }
    fn ustaw_ikone(&mut self, _: usize, _: P) {}
    fn ustaw_kursor(&mut self, _: P) {}
}

struct Kibic {
    kto: Zwierz,
    okno: isize,
    ekran: Prostokat,
    do_slowa: f32,
}
#[derive(Default)]
pub(super) struct Gry {
    kibic: Option<Kibic>,
    /// Ostatnio sprawdzone okno i czy to gra; pliku programu nie trzeba czytać co dwie sekundy.
    znane: (isize, bool),
    /// Okno gry, która trwa, i ile sekund już w nią ktoś gra.
    trwa: Option<(isize, f32)>,
    /// Skończyła się gra na tyle długa, że warto zapytać, czy oglądać następne.
    po_grze: bool,
    /// W tej grze już wspomniał, że coś w tle zajmuje komputer.
    wspomnial: bool,
    koniec: Option<Instant>,
}
impl Gry {
    pub fn oglada(&self) -> bool {
        self.kibic.is_some()
    }
    pub fn tempo(&self) -> Option<f32> {
        let k = self.kibic.as_ref()?;
        // Procesor jest potrzebny grze: szybciej rysuje tylko wchodzenie i pojawianie się dymka.
        let spokoj = k.kto.z.tempo_klatek >= 0.05 && k.kto.z.dymek.as_ref().is_none_or(|d| d.wiek > 0.3 && d.zostalo > 0.3);
        Some(if spokoj { 0.1 } else { 0.05 })
    }
    pub fn okienka(&self) -> impl Iterator<Item = &Okienko> {
        self.kibic.iter().flat_map(|k| [&k.kto.zw, &k.kto.rz, &k.kto.dym])
    }
    /// Pytanie o pomoc już padło; o tej samej grze nie wspomina drugi raz.
    pub fn zapomnij(&mut self) {
        self.wspomnial = false;
    }
    pub fn po_grze(&mut self) -> bool {
        std::mem::take(&mut self.po_grze)
    }
}

/// Wnętrze okna, jeśli zajmuje prawie cały monitor.
fn prawie_caly_ekran(h: HWND) -> Option<Prostokat> {
    unsafe {
        let (mut r, mut p, mut i) = (RECT::default(), POINT::default(), MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() });
        if IsIconic(h).as_bool() || GetClientRect(h, &mut r).is_err() || !ClientToScreen(h, &mut p).as_bool() || !GetMonitorInfoW(MonitorFromWindow(h, MONITOR_DEFAULTTONEAREST), &mut i).as_bool() {
            return None;
        }
        let m = i.rcMonitor;
        zajmuje((r.right, r.bottom), (m.right - m.left, m.bottom - m.top)).then_some(Prostokat { x0: p.x as f32, y0: p.y as f32, x1: (p.x + r.right) as f32, y1: (p.y + r.bottom) as f32 })
    }
}
fn zajmuje(okno: (i32, i32), monitor: (i32, i32)) -> bool {
    okno.0 as f32 * okno.1 as f32 >= 0.85 * monitor.0 as f32 * monitor.1 as f32
}
/// Róg gry nie jest zasłonięty innym oknem, np. gdy ktoś klika coś na drugim monitorze.
fn widac_rog(h: HWND, e: &Prostokat) -> bool {
    let y = e.y1 - (300.0 * dpi_w((e.x0 + 10.0, e.y0 + 10.0))).min((e.y1 - e.y0) / 2.0);
    unsafe { GetForegroundWindow() == h || WindowFromPoint(POINT { x: e.x0 as i32 + 60, y: y as i32 }) == h }
}
fn miejsce(e: &Prostokat, s: f32) -> P {
    (e.x0 + 95.0 * s, e.y1 - 2.0)
}

impl Kibic {
    fn nowy(z: &Silnik, okno: isize, ekran: Prostokat) -> Option<Self> {
        let dpi = dpi_w((ekran.x0 + 10.0, ekran.y1 - 10.0));
        let mut u = z.ust.clone();
        (u.lapie_kursor, u.rusza_okna, u.rusza_ikony, u.sztuczki, u.obrazki, u.ciekawostki, u.zarty) = (false, false, false, false, false, false, false);
        (u.emocje, u.slucha, u.oglada, u.napisy, u.slowa, u.domek, u.snieg, u.dzwieki) = (false, false, true, false, false, false, false, false);
        (u.gadanie_min, u.rozmiar) = (0, u.rozmiar.min(120));
        let mut s = Silnik::nowy(u, z.worki.clone(), dpi, (ekran.x0 + 10.0, ekran.y1 - 2.0), (ekran.x0, ekran.y1));
        (s.seans.bez_uwag, s.seans.podspiewuje) = (true, true);
        s.ogladaj_tutaj(miejsce(&ekran, s.s));
        let mut kto = Zwierz::nowy(s, w!("ZwierzakDodatek"), dpi).ok()?;
        kto.na_wylot();
        // Tu nie ma o co pytać ani czego radzić, więc i zwierzak nie zabiera kliknięć.
        kto.zw.na_wylot(true);
        Some(Kibic { kto, okno, ekran, do_slowa: 9.0 })
    }
    fn mow(&mut self, sekcja: &str) {
        let t = self.kto.z.ogolne(sekcja, "");
        self.kto.z.mow_teraz(t);
        self.kto.z.kibicuj(None);
        self.do_slowa = 60.0 * (8 + fastrand::u32(..8)) as f32;
    }
}

impl App {
    /// Co dwie sekundy: czy na wierzchu jest gra i czy zwierzak ma przy niej siedzieć.
    pub(super) fn sprawdz_gre(&mut self, dt: f32, liga: bool) {
        let h = unsafe { GetForegroundWindow() };
        if self.gry.znane.0 != h.0 as isize {
            let mut pid = 0;
            unsafe { GetWindowThreadProcessId(h, Some(&mut pid)) };
            let gra = komputer::sciezka(pid).is_some_and(|s| komputer::to_gra(&s, &komputer::znane_gry()));
            self.gry.znane = (h.0 as isize, gra);
        }
        // Przy League of Legends siada kto inny i ma własne ustawienia.
        // Gra na wyłączność mogłaby się zwinąć, gdy coś wejdzie nad nią.
        let wolno = !liga && stan_ekranu() != QUNS_RUNNING_D3D_FULL_SCREEN;
        let gra = prawie_caly_ekran(h).filter(|_| self.gry.znane.1 && wolno);
        match (&mut self.gry.trwa, gra) {
            (Some((okno, czas)), Some(_)) if *okno == h.0 as isize => *czas += dt,
            (_, Some(_)) => (self.gry.trwa, self.gry.wspomnial) = (Some((h.0 as isize, 0.0)), false),
            // Przełączenie na inne okno to jeszcze nie koniec gry.
            (Some((okno, czas)), None) if !unsafe { IsWindow(Some(HWND(*okno as *mut c_void))) }.as_bool() => {
                self.gry.po_grze = *czas > if std::env::var_os("ZWIERZAK_PROBA").is_some() { 3.0 } else { 300.0 };
                (self.gry.trwa, self.gry.koniec) = (None, Some(Instant::now()));
            }
            _ => {}
        }
        let u = &self.p.z.ust;
        let moze = u.oglada_gry && !u.ukryty && !u.cisza && wolno;
        if let Some(k) = &self.gry.kibic {
            let okno = HWND(k.okno as *mut c_void);
            let zostaje = moze && prawie_caly_ekran(okno).is_some_and(|e| (e.x0, e.y0, e.x1, e.y1) == (k.ekran.x0, k.ekran.y0, k.ekran.x1, k.ekran.y1) && widac_rog(okno, &e));
            if !zostaje {
                self.oddaj_kibica();
            }
        }
        if let (None, Some(e)) = (&self.gry.kibic, gra.filter(|_| moze)) {
            self.gry.kibic = Kibic::nowy(&self.p.z, h.0 as isize, e);
        }
    }
    /// Także po zmianie ustawień: gdy gra znów jest z przodu, siada już w nowym stroju.
    pub(super) fn oddaj_kibica(&mut self) {
        if let Some(mut k) = self.gry.kibic.take() {
            // Pamięta, co już opowiedział.
            self.p.z.worki = std::mem::take(&mut k.kto.z.worki);
        }
    }
    pub(super) fn krok_kibica(&mut self, dt: f32) {
        let Some(k) = &mut self.gry.kibic else { return };
        let we = Wejscie { dt, kursor: (-9999.0, -9999.0), lewy: false, bezczynny: 0.0, ekrany: vec![k.ekran] };
        k.kto.z.krok(&we, &mut Nic);
        k.kto.z.sluch.graj.clear();
        k.do_slowa -= dt;
        if k.do_slowa <= 0.0 && k.kto.z.bez_odzywki() {
            // Pierwsze słowo pada, gdy już siedzi.
            let nowy = self.gry.trwa.is_none_or(|t| t.1 < 30.0);
            k.mow(if nowy { "gra_start" } else { "gra_kibic" });
        }
        let cel = miejsce(&k.ekran, k.kto.z.s);
        if k.kto.z.siedzi_daleko(cel) {
            k.kto.z.ogladaj_tutaj(cel);
        }
        k.kto.pokaz(dt, we.kursor, false, None);
    }
    /// Coś w tle zajmuje komputer w czasie gry: mówi o tym raz, bez przycisków, a pomoc proponuje dopiero po grze.
    pub(super) fn ciezko_w_grze(&mut self, jest: bool) {
        if jest && !std::mem::replace(&mut self.gry.wspomnial, true) && let Some(k) = &mut self.gry.kibic {
            k.mow("gra_ciezko");
        }
    }
    /// Gra skończyła się przed chwilą, a w jej czasie coś w tle przeszkadzało.
    pub(super) fn sapal_w_grze(&self) -> bool {
        self.gry.wspomnial && self.gry.trwa.is_none() && self.gry.koniec.is_some_and(|k| k.elapsed().as_secs() < 600)
    }
}

#[cfg(test)]
mod testy {
    use super::zajmuje;
    #[test]
    fn prawie_caly_ekran_to_nie_male_okno() {
        assert!(zajmuje((1920, 1080), (1920, 1080)) && zajmuje((1920, 1009), (1920, 1080)));
        assert!(!zajmuje((1600, 900), (1920, 1080)) && !zajmuje((0, 0), (1920, 1080)));
    }
}

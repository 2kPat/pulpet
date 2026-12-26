//! Okno wyboru zwierzaka i ustawień.
//!
//! Album z naklejkami: po lewej kolekcja, po prawej na stałe wybrany zwierzak przy swoim domku i wszystko, co się w nim zmienia.
//! Jasny niebieski, granatowy tekst, a żółty oznacza tylko jedno: wybrane albo najważniejsze.
use crate::{
    aktualizacje::{self, WERSJA},
    charakter::charakter,
    usposobienie::Typ,
    autostart,
    jezyk::{self, t, tf},
    gatunki::{self, Gatunek},
    plotno::*,
    polecenia::{self, Polecenie},
    rzeczy::{self, Rzecz},
    szkielet::*,
    ubranka::*,
    ustawienia::{self, Tryb, OPADY, Przypomnienie, ROZMIARY, Ustawienia},
};
use eframe::egui::{
    self, Align, Align2, Color32, CursorIcon, FontData, FontDefinitions, FontFamily, FontId, Frame, Galley, Id, Layout, Pos2, Rect,
    Response, Role, Sense, Stroke, StrokeKind, TextureHandle, Ui, UiBuilder, Vec2, ViewportCommand, WidgetInfo, emath::easing, pos2, vec2,
};
use std::{
    collections::HashMap,
    f32::consts::PI,
    hash::{DefaultHasher, Hash, Hasher},
    path::PathBuf,
    process::Command,
    sync::{Arc, Mutex},
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};
use tiny_skia::{Pixmap, PixmapPaint, Transform};

#[path = "panel_zabawy.rs"]
mod zabawy;

const TLO: Color32 = Color32::from_rgb(0xD6, 0xE7, 0xF3);
const BIALY: Color32 = Color32::WHITE;
const TUSZ: Color32 = Color32::from_rgb(0x1C, 0x2B, 0x45);
const CICHY: Color32 = Color32::from_rgb(0x4B, 0x5F, 0x7A);
const LINIA: Color32 = Color32::from_rgb(0xA6, 0xC1, 0xD6);
const ZOLTY: Color32 = Color32::from_rgb(0xFF, 0xCB, 0x3D);
const JASNY_ZOLTY: Color32 = Color32::from_rgb(0xFF, 0xF0, 0xC2);
const ZOLTY_CIEN: Color32 = Color32::from_rgb(0xD9, 0x97, 0x1A);
/// Kafelki ras i ubranek na białej stronie.
const KAFEL: Color32 = Color32::from_rgb(0xED, 0xF4, 0xFA);
/// Wyłączony przełącznik i obwódka pól: widać je na każdym tle.
const STAL: Color32 = Color32::from_rgb(0x5F, 0x84, 0xA1);
const NIEBO: Color32 = Color32::from_rgb(0x7F, 0xBC, 0xE6);
/// Zaokrąglenie przycisków i pól.
const ROG: f32 = 10.0;
/// Grubość klawisza: tyle zapada się przycisk po naciśnięciu.
const KLAWISZ: f32 = 3.0;

const KARTY: [&str; 4] = ["Zwierzaki", "Zabawy", "Zachowanie", "Pomocnik"];
/// Filtr listy; w tej kolejności zwierzaki stoją też w siatce.
const GRUPY: [(&str, &[&str]); 7] = [
    ("Domowe", &["pies", "kot", "krolik", "chomik", "swinka", "mysz", "papuga"]),
    ("Zagroda", &["kucyk", "krowka", "owieczka", "alpaka", "kaczka", "kurczak"]),
    ("Las", &["lis", "wiewiorka", "jez", "sowa", "szop", "bobr", "zaba"]),
    ("Sawanna", &["slon", "zyrafa", "zebra", "lew", "lampart", "hipopotam", "nosorozec", "surykatka", "krokodyl", "fenek"]),
    ("Dżungla i busz", &["pandka", "panda", "tygrys", "malpka", "lemur", "leniwiec", "koala", "kangur", "kapibara"]),
    ("Woda i lód", &["pingwin", "foka", "misio", "renifer", "wydra", "zolw", "aksolotl"]),
    ("Bajka", &["smok", "jednorozec", "dino"]),
];
const MARGINES: f32 = 32.0;
/// Szerokość prawej strony, z wybranym zwierzakiem.
const PRAWA: f32 = 392.0;
/// W oknie niższym niż `NISKO` prawa strona jest szersza, żeby ubranka mieściły się bez przewijania.
const PRAWA_NISKA: f32 = 492.0;
const NISKO: f32 = 890.0;
/// Wysokość paska z zakładkami.
const GORA: f32 = 76.0;
/// Czas przelotu zwierzaka z kolekcji na prawą stronę.
const PRZELOT: f64 = 0.28;
/// Ile sekund widać wiadomość w dymku.
const KOMUNIKAT: f64 = 6.0;
/// Podłoga na płótnie zwierzaka (z obwódką) jako część boku.
const STOPA: f32 = 212.0 / BOK;

pub fn uruchom() {
    if let Err(e) = eframe::run_native("PulPet", opcje(), Box::new(|cc| Ok(Box::new(Okno::nowe(cc, Lacze::PRAWDZIWE))))) {
        use windows::Win32::UI::WindowsAndMessaging::{MB_ICONERROR, MessageBoxW};
        let tekst = windows::core::HSTRING::from(tf("Nie udało się otworzyć okna: {1}", &[&e]));
        unsafe { MessageBoxW(None, &tekst, windows::core::w!("PulPet"), MB_ICONERROR) };
    }
}

/// Liczba stojąca `ktora` miejsc za przełącznikiem `nazwa`.
fn arg(nazwa: &str, ktora: usize) -> Option<f32> {
    let a: Vec<String> = std::env::args().collect();
    a.get(a.iter().position(|x| x == nazwa)? + ktora)?.parse().ok()
}

pub fn opcje() -> eframe::NativeOptions {
    let (rozmiar, srodek) = na_srodku(obszar_roboczy());
    let rozmiar = arg("--rozmiar", 1).zip(arg("--rozmiar", 2)).unwrap_or(rozmiar);
    let poz = arg("--poz", 1).zip(arg("--poz", 2)).unwrap_or(srodek);
    let u = Ustawienia::wczytaj();
    let viewport = egui::ViewportBuilder::default()
        .with_title("PulPet")
        .with_inner_size(rozmiar)
        .with_min_inner_size([1160f32.min(rozmiar.0), 640f32.min(rozmiar.1)])
        .with_maximize_button(false)
        .with_icon(ikona(postac(&u, wybrany(&u))))
        .with_active(!std::env::args().any(|a| a == "--w-tle"))
        .with_position(poz);
    eframe::NativeOptions { viewport, ..Default::default() }
}

/// Obszar głównego ekranu nad paskiem zadań, w punktach.
fn obszar_roboczy() -> [f32; 4] {
    use windows::Win32::{Foundation::RECT, UI::{HiDpi::GetDpiForSystem, WindowsAndMessaging::*}};
    let mut r = RECT { right: 1920, bottom: 1032, ..Default::default() };
    let k = unsafe {
        let _ = SystemParametersInfoW(SPI_GETWORKAREA, 0, Some(&raw mut r as _), Default::default());
        96.0 / GetDpiForSystem() as f32
    };
    [r.left, r.top, r.right, r.bottom].map(|v| v as f32 * k)
}
/// Rozmiar i miejsce okna na środku obszaru; na małym ekranie okno maleje, żeby zmieścić się w całości.
fn na_srodku([x, y, x1, y1]: [f32; 4]) -> ((f32, f32), (f32, f32)) {
    const BELKA: f32 = 34.0;
    let (szer, wys) = (1200f32.min(x1 - x - 16.0), 920f32.min(y1 - y - BELKA - 8.0));
    ((szer, wys), (x + (x1 - x - szer) / 2.0, y + (y1 - y - BELKA - wys) / 2.0))
}

fn wybrany(u: &Ustawienia) -> &'static Gatunek {
    gatunki::znajdz(&u.gatunek).unwrap_or(&gatunki::WSZYSTKIE[0])
}

/// Numer wybranej odmiany; plik mógł zapamiętać taką, której już nie ma.
fn odmiana(u: &Ustawienia, g: &Gatunek) -> usize {
    u.odmiany.get(g.id).copied().unwrap_or(0).min(g.odmiany.len() - 1)
}
/// Wyciąga na wierzch już otwarte okno.
pub fn pokaz_otwarte() -> bool {
    use windows::{Win32::UI::WindowsAndMessaging::*, core::w};
    // Klasa okien biblioteki winit.
    unsafe { FindWindowW(w!("Window Class"), w!("PulPet")) }.is_ok_and(|h| unsafe {
        let _ = ShowWindow(h, SW_RESTORE);
        let _ = SetForegroundWindow(h);
        true
    })
}

fn nazwa(u: &Ustawienia) -> String {
    if u.imie.trim().is_empty() { t(wybrany(u).nazwa).into() } else { u.imie.trim().into() }
}
/// Zdanie dalej w środku innego: z małej litery.
fn male(s: &str) -> String {
    let mut z = s.chars();
    z.next().into_iter().flat_map(char::to_lowercase).chain(z).collect()
}
fn typ(u: &Ustawienia, g: &Gatunek, nr: usize) -> Typ {
    if u.emocje { charakter(g.id, g.odmiany[nr].0).typ } else { Typ::Zwykly }
}
fn postac(u: &Ustawienia, g: &'static Gatunek) -> &'static dyn Postac {
    g.odmiany[odmiana(u, g)].1
}

/// Połączenie ze zwierzakiem; próby podstawiają własne, żeby nie ruszać pulpitu.
pub struct Lacze {
    pub dziala: fn() -> bool,
    /// Pierwszy argument: czy to do drugiego zwierzaka.
    pub wyslij: fn(bool, Polecenie, usize) -> bool,
}
impl Lacze {
    const PRAWDZIWE: Lacze = Lacze { dziala: polecenia::zwierzak_dziala, wyslij: polecenia::wyslij_do };
}

type Rozkaz = (Polecenie, usize);

pub struct Okno {
    lacze: Lacze,
    pub karta: usize,
    /// Wybrana grupa z `GRUPY`; None to wszystkie.
    grupa: Option<usize>,
    pokaz_wybranego: bool,
    /// Ustawienia oczami zwierzaka, którego właśnie ustawiamy.
    pub u: Ustawienia,
    zapisane: Ustawienia,
    /// Ustawiamy drugiego; wygląd pierwszego czeka wtedy w `pierwszy`.
    ktory: bool,
    pierwszy: Ustawienia,
    plik_czas: Option<SystemTime>,
    exe: PathBuf,
    exe_czas: Option<SystemTime>,
    stan_czas: Option<SystemTime>,
    pub stan: zabawy::Stan,
    sprawdzono: Instant,
    dziala: bool,
    wypuszczono: Option<Instant>,
    komunikat: Option<(String, f64)>,
    /// Kliknięto „Usuń dane” i okno czeka na potwierdzenie.
    usuwa: bool,
    /// Usuwanie w toku; zwraca, co poszło nie tak.
    usuwanie: Option<std::thread::JoinHandle<String>>,
    /// None, gdy z tego miejsca nie da się tego ustawić.
    pub autostart: Option<bool>,
    /// Co słychać w sprawie aktualizacji i czy sprawdzanie jeszcze trwa.
    aktualizacja: Arc<Mutex<(String, bool)>>,
    bez_ruchu: bool,

    tekstury: HashMap<u64, (u64, TextureHandle)>,
    duzy: Option<TextureHandle>,
    duzy_klucz: u64,
    duzy_kiedy: f64,
    poza: Poza,
    skok_od: f64,
    /// Podskok przycisku „Wypuść na ekran”, gdy bez zwierzaka nic się nie stanie.
    zacheta_od: f64,
    radosc_do: f64,
    zuje_do: f64,
    mrugnie: f64,
    przelot: Option<(Rect, f64)>,
    kasek: Option<(TextureHandle, Rect, f64)>,
    /// Strój z rzeczą, nad którą jest kursor; widać go tylko na podglądzie.
    przymiarka: Option<Stroj>,
    /// Rzecz właśnie zdjęta kliknięciem: nie przymierza się, dopóki kursor z niej nie zjedzie.
    zdjeta: Option<(usize, usize)>,

    /// Ile miejsca zajęły ostatnio ustawienia pod zwierzakiem; resztę dostaje obrazek.
    wys_dolu: f32,
    /// Ubranko, którego kolory widać nad szafą.
    ostatnie: (usize, usize),

    nowe_tekst: String,
    nowe_kiedy: [String; 2],
    odlicz: String,
    nowe_o_godzinie: bool,
}

impl Okno {
    pub fn nowe(cc: &eframe::CreationContext, lacze: Lacze) -> Self {
        styl(&cc.egui_ctx);
        if let Some(w) = cc.winit_window() {
            pomaluj_belke(u64::from(w.id()));
            // Na małym ekranie całość jest trochę mniejsza, zamiast ucinać napisy.
            let r = w.inner_size().to_logical::<f32>(w.scale_factor());
            let skala = (r.width / 1160.0).min(r.height / 640.0);
            if skala < 0.99 {
                cc.egui_ctx.set_zoom_factor(skala);
            }
        }
        let u = Ustawienia::wczytaj();
        jezyk::ustaw(&u.jezyk);
        let exe = std::env::current_exe().unwrap_or_default();
        Okno {
            karta: arg("--karta", 1).map_or(0, |k| (k as usize).min(KARTY.len() - 1)),
            grupa: None,
            pokaz_wybranego: true,
            zapisane: u.clone(),
            ktory: false,
            pierwszy: u.clone(),
            u,
            plik_czas: czas_pliku(&plik_ustawien()),
            exe_czas: czas_pliku(&exe),
            stan_czas: None,
            stan: ustawienia::wczytaj("stan.json"),
            exe,
            sprawdzono: Instant::now(),
            dziala: (lacze.dziala)(),
            lacze,
            wypuszczono: None,
            komunikat: None,
            usuwa: false,
            usuwanie: None,
            autostart: autostart::mozliwy().then(autostart::wlaczony),
            aktualizacja: Default::default(),
            bez_ruchu: ruch_wylaczony(),
            tekstury: HashMap::new(),
            duzy: None,
            duzy_klucz: 0,
            duzy_kiedy: 0.0,
            poza: Poza::default(),
            skok_od: -9.0,
            zacheta_od: -9.0,
            radosc_do: 0.0,
            zuje_do: 0.0,
            mrugnie: 2.0,
            przelot: None,
            kasek: None,
            przymiarka: None,
            zdjeta: None,
            wys_dolu: 600.0,
            ostatnie: (0, 0),
            nowe_tekst: String::new(),
            nowe_kiedy: ["15".into(), String::new()],
            odlicz: String::new(),
            nowe_o_godzinie: false,
        }
    }
}

impl eframe::App for Okno {
    fn clear_color(&self, _: &egui::Visuals) -> [f32; 4] {
        TLO.to_normalized_gamma_f32()
    }

    /// Działa też przy zminimalizowanym oknie.
    fn logic(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        ctx.request_repaint_after(Duration::from_secs(2));
        if self.usuwanie.as_ref().is_some_and(|w| w.is_finished()) && let Some(Ok(blad)) = self.usuwanie.take().map(|w| w.join()) {
            self.powiedz(ctx.time(), blad);
        }
        if self.usuwanie.is_some() {
            return;
        }
        let co_ile = if self.wypuszczono.is_some() { 200 } else { 2000 };
        if self.sprawdzono.elapsed() < Duration::from_millis(co_ile) {
            return;
        }
        self.sprawdzono = Instant::now();
        self.dziala = (self.lacze.dziala)();
        if self.dziala || self.wypuszczono.is_some_and(|w| w.elapsed() > Duration::from_secs(6)) {
            self.wypuszczono = None;
        }
        // Ten sam plik zapisuje też zwierzak (menu pod prawym przyciskiem, odhaczone przypomnienia).
        let czas = czas_pliku(&plik_ustawien());
        if czas != self.plik_czas && self.u == self.zapisane && let Some(u) = Ustawienia::sprobuj() {
            self.plik_czas = czas;
            jezyk::ustaw(&u.jezyk);
            self.pokaz(u, self.ktory);
        }
        // Na start z Windowsem można się też zgodzić w dymku.
        self.autostart = autostart::mozliwy().then(autostart::wlaczony);
        self.odswiez_przyjazn();
        let zajety = ctx.text_edit_focused() || !self.nowe_tekst.is_empty();
        if !zajety && jest_nowa_wersja(&self.exe, self.exe_czas) {
            self.przejdz_na_nowa_wersje(ctx);
        }
    }

    fn ui(&mut self, ui: &mut Ui, _: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        let t = ctx.time();
        let okno = ui.max_rect();
        let aktywne = ctx.input(|i| i.focused || i.pointer.has_pointer());
        ui.painter().rect_filled(okno, 0.0, TLO);
        let lewa = okno.with_max_x(okno.right() - if okno.height() < NISKO { PRAWA_NISKA } else { PRAWA });
        self.zakladki(ui, Rect::from_min_max(lewa.min + vec2(MARGINES, 18.0), pos2(lewa.right() - MARGINES, lewa.top() + GORA - 14.0)));
        // Pasek przewijania mieści się w prawym marginesie.
        let tresc = Rect::from_min_max(lewa.min + vec2(MARGINES - 8.0, GORA), lewa.max - vec2(6.0, 0.0));
        if self.karta == 0 {
            self.karta_zwierzaki(ui, tresc);
        } else {
            ui.scope_builder(UiBuilder::new().max_rect(tresc), |ui| {
                egui::ScrollArea::vertical().id_salt(self.karta).auto_shrink(false).show(ui, |ui| {
                    Frame::NONE.inner_margin(egui::Margin { left: 8, right: MARGINES as i8 - 6, top: 12, bottom: 24 }).show(ui, |ui| {
                        let gora = ui.cursor().top();
                        if !self.dziala {
                            let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 40.0), Sense::hover());
                            ui.painter().rect_filled(r, ROG, JASNY_ZOLTY);
                            let tekst = jezyk::t("Zabawy i przyciski zadziałają, gdy wypuścisz zwierzaka na ekran.");
                            ui.painter().text(r.left_center() + vec2(14.0, 0.0), Align2::LEFT_CENTER, tekst, czcionka(14.5, false), TUSZ);
                            ui.add_space(12.0);
                        }
                        match self.karta {
                            1 => self.karta_zabawy(ui, tresc.height() - 36.0 - (ui.cursor().top() - gora)),
                            2 => self.karta_zachowanie(ui),
                            _ => self.karta_pomocnik(ui),
                        }
                    });
                });
            });
        }
        self.prawa_strona(ui, okno.with_min_x(lewa.right()), aktywne);

        // Jedno miejsce zapisu: po puszczeniu myszy i po wyjściu z pola tekstowego.
        if self.u != self.zapisane && !ctx.input(|i| i.pointer.any_down()) && !ctx.text_edit_focused() {
            self.zapisz(t);
        }
        if self.przelot.is_some() || self.kasek.is_some() || t - self.skok_od.max(self.zacheta_od) < SKOK {
            ctx.request_repaint();
        } else if aktywne || self.poza.sen < 1.0 {
            ctx.request_repaint_after(Duration::from_millis(33));
        }
    }

    fn on_exit(&mut self, _: Option<&eframe::glow::Context>) {
        if let Some(w) = self.usuwanie.take() {
            let _ = w.join();
        }
        if self.u != self.zapisane {
            self.zapisz(0.0);
        }
    }
}

// ---------- Zachowanie okna ----------
impl Okno {
    fn zapisz(&mut self, t: f64) {
        if self.usuwanie.is_some() {
            return;
        }
        self.u.imie = self.u.imie.trim().to_owned();
        self.zapisane = self.u.clone();
        if let Err(e) = self.calosc().zapisz() {
            self.powiedz(t, tf("Nie udało się zapisać: {1}", &[&e]));
        }
        self.plik_czas = czas_pliku(&plik_ustawien());
        self.dziala = (self.lacze.wyslij)(false, Polecenie::Przeladuj, 0);
    }

    /// Ustawienia obu zwierzaków, tak jak leżą w pliku.
    fn calosc(&self) -> Ustawienia {
        let mut c = if self.ktory { self.pierwszy.clone() } else { return self.u.clone() };
        c.zmien(true, |u| *u = self.u.clone());
        c
    }
    fn pokaz(&mut self, calosc: Ustawienia, drugi: bool) {
        let d = calosc.dla_drugiego().filter(|_| drugi);
        self.ktory = d.is_some();
        self.u = d.unwrap_or_else(|| calosc.clone());
        self.zapisane = self.u.clone();
        self.pierwszy = calosc;
    }
    /// Przełącza na pierwszego albo drugiego zwierzaka; `zmiana` zaprasza go albo żegna.
    pub fn przelacz(&mut self, t: f64, drugi: bool, zmiana: impl FnOnce(&mut Ustawienia)) {
        let mut c = self.calosc();
        zmiana(&mut c);
        self.pokaz(c, drugi);
        self.zapisz(t);
        self.pokaz_wybranego = true;
        self.radosc_do = t + 1.0;
    }

    fn kaz(&mut self, t: f64, (p, ile): Rozkaz) {
        self.dziala = (self.lacze.wyslij)(self.ktory, p, ile);
        if self.dziala {
            self.ucieszy_sie(t);
        }
    }

    fn powiedz(&mut self, t: f64, co: String) {
        self.komunikat = Some((co, t + KOMUNIKAT));
    }

    fn ucieszy_sie(&mut self, t: f64) {
        self.radosc_do = t + 1.3;
        if !self.bez_ruchu {
            self.skok_od = t;
        }
    }

    fn wypusc(&mut self, t: f64) {
        if self.usuwanie.is_some() {
            return;
        }
        match Command::new(&self.exe).arg("--zwierzak").spawn() {
            Ok(_) => {
                self.wypuszczono = Some(Instant::now());
                self.ucieszy_sie(t);
            }
            Err(e) => self.powiedz(t, tf("Nie udało się uruchomić: {1}", &[&e])),
        }
    }

    fn przejdz_na_nowa_wersje(&mut self, ctx: &egui::Context) {
        let (rect, wewn, mini, focus) = ctx.input(|i| {
            let v = i.viewport();
            (v.outer_rect, v.inner_rect, v.minimized, i.focused)
        });
        // Zminimalizowane okno nie zna swojego miejsca; podmieni się po przywróceniu.
        let (Some(r), Some(w), false) = (rect, wewn, mini == Some(true)) else { return };
        let z = ctx.zoom_factor();
        let mut nowe = Command::new(&self.exe);
        nowe.args(["--okno", "--poz", &(r.min.x * z).to_string(), &(r.min.y * z).to_string()]);
        nowe.args(["--rozmiar", &(w.width() * z).to_string(), &(w.height() * z).to_string(), "--karta", &self.karta.to_string()]);
        if !focus {
            nowe.arg("--w-tle");
        }
        if nowe.spawn().is_ok() {
            ctx.send_viewport_cmd(ViewportCommand::Close);
        }
    }

    fn wybierz(&mut self, ctx: &egui::Context, g: &'static Gatunek, nr: usize, skad: Rect) {
        self.u.wybierz(g.id);
        // Dwa takie same różnią się chociaż kolorem.
        let inny = if self.ktory { Some(self.pierwszy.clone()) } else { self.u.dla_drugiego() };
        let nr = if inny.is_some_and(|i| i.gatunek == g.id && odmiana(&i, g) == nr) { (nr + 1) % g.odmiany.len() } else { nr };
        if nr != odmiana(&self.u, g) {
            self.u.odmiany.insert(g.id.into(), nr);
        }
        self.radosc_do = ctx.time() + 1.4;
        self.przelot = (!self.bez_ruchu).then_some((skad, ctx.time()));
        ctx.send_viewport_cmd(ViewportCommand::Icon(Some(Arc::new(ikona(g.odmiany[nr].1)))));
    }

    /// Obrazek z pamięci; rysuje od nowa tylko wtedy, gdy zmieni się wariant albo rozmiar.
    fn tekstura(&mut self, ctx: &egui::Context, klucz: impl Hash, wariant: impl Hash, px: u32, rysunek: impl FnOnce() -> Pixmap) -> TextureHandle {
        let (k, w) = (skrot(klucz), skrot((wariant, px)));
        match self.tekstury.get_mut(&k) {
            Some((stary, tex)) if *stary == w => tex.clone(),
            Some((stary, tex)) => {
                *stary = w;
                tex.set(na_egui(&rysunek()), Default::default());
                tex.clone()
            }
            None => {
                let tex = ctx.load_texture("naklejka", na_egui(&rysunek()), Default::default());
                self.tekstury.insert(k, (w, tex.clone()));
                tex
            }
        }
    }
}

// ---------- Prawa strona: wybrany zwierzak ----------
impl Okno {
    fn prawa_strona(&mut self, ui: &mut Ui, r: Rect, aktywne: bool) {
        let ctx = ui.ctx().clone();
        let t = ctx.time();
        ui.painter().rect_filled(r, 0.0, BIALY);
        let scena = r.with_max_y(r.top() + (r.height() - self.wys_dolu).clamp(140.0, 340.0).round());
        ui.scope_builder(UiBuilder::new().max_rect(r.with_min_y(scena.bottom())), |ui| {
            // Na białym tle przyciski są niebieskie, po lewej odwrotnie.
            ui.visuals_mut().extreme_bg_color = TLO;
            let o = egui::ScrollArea::vertical().id_salt("prawa").auto_shrink(false).show(ui, |ui| {
                Frame::NONE.inner_margin(egui::Margin { left: 24, right: 24, top: 6, bottom: 16 }).show(ui, |ui| {
                    self.imie(ui);
                    self.przyciski_akcji(ui, t);
                    self.rasy(ui);
                    self.szafa(ui, t);
                    self.rozmiar(ui);
                });
            });
            if o.content_size.y != self.wys_dolu {
                self.wys_dolu = o.content_size.y;
                ctx.request_repaint();
            }
        });
        self.scena(ui, scena, t);
        self.duzy_zwierzak(ui, scena, aktywne);
        self.kto(ui, scena, t);
        self.dymek(ui, scena, t);
    }

    /// „Piesek i Kotek to rywale”; sam jeden nie ma z kim.
    fn opis_pary(&self) -> Option<String> {
        let c = self.calosc();
        let d = c.dla_drugiego()?;
        let k = crate::silnik::para::Para::klucz(&c.gatunek, &d.gatunek);
        let r = self.stan.relacje.get(&k).copied().unwrap_or_else(|| crate::relacje::poczatkowa(&c.gatunek, &d.gatunek));
        Some(tf("{1} i {2} to {3}", &[&nazwa(&c), &nazwa(&d), &t(crate::relacje::wiez(r).nazwa())]))
    }
    /// Nad domkiem: drugi zwierzak do zaproszenia albo przełącznik między nimi.
    fn kto(&mut self, ui: &mut Ui, scena: Rect, t: f64) {
        let lewy = scena.min + vec2(16.0, 12.0);
        if self.u.drugi.is_none() {
            let r = Rect::from_min_size(lewy, vec2(152.0, 36.0));
            if ui.scope_builder(UiBuilder::new().max_rect(r), |ui| guzik_szer(ui, jezyk::t("Zaproś drugiego"), false, r.width(), r.height())).inner.on_hover_text(jezyk::t("Dwa zwierzaki naraz: rozmawiają, bawią się i dzielą jedzeniem")).clicked() {
                self.przelacz(t, true, |u| u.zapros(crate::relacje::towarzysz(&u.gatunek)));
            }
            return;
        }
        let c = self.calosc();
        let Some(d) = c.dla_drugiego() else { return };
        const SZER: f32 = 106.0;
        let r = Rect::from_min_size(lewy, vec2(2.0 * SZER + 6.0, 40.0));
        let mut nowy = None;
        ui.scope_builder(UiBuilder::new().max_rect(r), |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                for (drugi, u) in [(false, &c), (true, &d)] {
                    let (cale, mut n) = (nazwa(u), nazwa(u));
                    while napis(ui, &n, 15.0, true, TUSZ, f32::INFINITY).size().x > SZER - 18.0 {
                        n = n.trim_end_matches('…').chars().take(n.chars().count().saturating_sub(2)).collect::<String>() + "…";
                    }
                    let s = ui.push_id(drugi, |ui| segment(ui, &n, self.ktory == drugi, SZER)).inner;
                    if (if n == cale { s } else { s.on_hover_text(cale) }).clicked() && self.ktory != drugi {
                        nowy = Some(drugi);
                    }
                }
            });
        });
        if let Some(drugi) = nowy {
            self.przelacz(t, drugi, |_| {});
        }
    }

    /// Wiadomości mówi zwierzak; scena się nie przewija, więc zawsze je widać.
    fn dymek(&mut self, ui: &Ui, scena: Rect, t: f64) {
        self.komunikat.take_if(|k| k.1 < t);
        let Some((tekst, kiedy)) = &self.komunikat else { return };
        let e = if self.bez_ruchu { 1.0 } else { easing::cubic_out(((t - kiedy + KOMUNIKAT) / 0.15).clamp(0.0, 1.0) as f32) };
        if e < 1.0 {
            ui.ctx().request_repaint();
        }
        let p = ui.painter().with_clip_rect(scena);
        let g = napis(ui, tekst, 14.5, false, TUSZ, scena.width() * 0.46 - 28.0);
        let r = Rect::from_min_size(scena.min + vec2(16.0, 16.0 + 8.0 * (1.0 - e)), g.size() + vec2(28.0, 20.0));
        let (biel, y) = (BIALY.gamma_multiply(e), r.bottom() - 18.0);
        p.rect_filled(r.translate(vec2(0.0, 2.0)), 12.0, Color32::from_black_alpha((34.0 * e) as u8));
        p.rect_filled(r, 12.0, biel);
        p.add(egui::Shape::convex_polygon(vec![pos2(r.right() - 1.0, y - 7.0), pos2(r.right() + 13.0, y + 6.0), pos2(r.right() - 1.0, y + 7.0)], biel, Stroke::NONE));
        p.galley(r.min + vec2(14.0, 10.0), g, TUSZ);
    }

    /// Niebo, pagórek i domek; przód zlewa się z białą stroną, więc zimą zwierzak stoi na śniegu.
    fn scena(&mut self, ui: &Ui, r: Rect, t: f64) {
        let (ctx, ppp) = (ui.ctx().clone(), ui.pixels_per_point());
        let p = ui.painter().with_clip_rect(r);
        let snieg = self.u.sniezy() && zima();
        p.rect_filled(r, 0.0, NIEBO);
        let (dal, blisko) = if snieg { (0xDDEEF9, 0xFFFFFF) } else { (0x9CCB7C, 0xB9DC94) };
        let [dal, blisko] = [dal, blisko].map(|k: u32| Color32::from_rgb((k >> 16) as u8, (k >> 8) as u8, k as u8));
        p.add(egui::Shape::ellipse_filled(pos2(r.left() + r.width() * 0.2, r.bottom() + 20.0), vec2(r.width() * 0.62, r.height() * 0.42), dal));
        if snieg && !self.bez_ruchu {
            for i in 0..(26.0 * self.u.gestosc_opadu()) as usize {
                let los = |n: u64| (skrot((i, n)) % 1000) as f32 / 1000.0;
                let y = (los(1) + t as f32 * (0.03 + los(2) * 0.05)).fract();
                let x = los(3) + (t as f32 * 0.6 + los(4) * 6.0).sin() * 0.012;
                p.circle_filled(r.lerp_inside(vec2(x, y)), 1.2 + los(5) * 1.8, BIALY);
            }
        }
        let g = wybrany(&self.u);
        let (nr, k) = (odmiana(&self.u, g), postac(&self.u, g));
        // Domek stoi dalej niż zwierzak; płótno ma zapas z lewej i z góry.
        let bok = (r.height() * 1.25).min(330.0).round();
        let px = (bok * ppp).round() as u32;
        let tex = self.tekstura(&ctx, "domek", (g.id, nr, snieg), px, || {
            let s = px as f32 / 320.0;
            let mut pm = Pixmap::new(px, px).unwrap();
            rysuj_domek(&mut Plotno::nowe(&mut pm, Transform::from_row(s, 0.0, 0.0, s, 50.0 * s, 90.0 * s)), k, 0.4, None);
            if snieg {
                let puste = crate::snieg::szczyty(&pm);
                crate::snieg::czapa(&mut pm, s, &puste);
            }
            naklejka(&pm, 2.0 * ppp)
        });
        let podloga = r.bottom() - r.height() * 0.17;
        let na = Rect::from_min_size(pos2(r.left() + r.width() * 0.29 - bok / 2.0, podloga - bok * 300.0 / 320.0), Vec2::splat(bok));
        p.image(tex.id(), na, Rect::from_min_max(Pos2::ZERO, pos2(1.0, 1.0)), BIALY);
        p.add(egui::Shape::ellipse_filled(pos2(r.left() + r.width() * 0.62, r.bottom() + 26.0), vec2(r.width() * 0.8, r.height() * 0.17 + 26.0), blisko));
        if !snieg {
            p.rect_filled(r.with_min_y(r.bottom() - 6.0), 0.0, blisko);
        }
    }

    fn imie(&mut self, ui: &mut Ui) {
        let g = wybrany(&self.u);
        // Długie imię maleje, aż zmieści się w całości.
        let (miejsce, _) = ui.allocate_exact_size(vec2(ui.available_width(), 46.0), Sense::hover());
        let gatunek = t(g.nazwa);
        let pokazane = if self.u.imie.is_empty() { gatunek } else { &self.u.imie };
        let szer_30 = ui.painter().layout_no_wrap(pokazane.to_owned(), pismo(30.0), TUSZ).size().x;
        let rozm = (30.0 * (miejsce.width() - 6.0) / szer_30).clamp(14.0, 30.0).floor();
        let pole = egui::TextEdit::singleline(&mut self.u.imie)
            .id(Id::unique("imie"))
            .font(pismo(rozm))
            .frame(Frame::NONE)
            .margin(0.0)
            .char_limit(30)
            .align(Align2::LEFT_CENTER)
            .min_size(miejsce.size())
            .desired_width(miejsce.width());
        let p = ui.put(miejsce, pole).accessible_name(t("Imię zwierzaka"));
        if self.u.imie.is_empty() {
            ui.painter().text(miejsce.left_center(), Align2::LEFT_CENTER, gatunek, pismo(rozm), if p.has_focus() { LINIA } else { TUSZ });
        }
        if p.has_focus() || p.hovered() {
            let kolor = if p.has_focus() { TUSZ } else { LINIA };
            ui.painter().hline(miejsce.left()..=miejsce.left() + (szer_30 * rozm / 30.0).max(40.0), miejsce.bottom() - 2.0, Stroke::new(2.0, kolor));
        }

        let ch = charakter(g.id, g.odmiany[odmiana(&self.u, g)].0);
        let zycie = if self.u.emocje { format!("{}: {}", t(ch.typ.nazwa()), male(t(ch.opis))) } else { t(ch.opis).into() };
        let (opis, kolor) = if p.has_focus() {
            (t("Enter zapisuje imię").into(), CICHY)
        } else if p.hovered() {
            (t("Kliknij, żeby nadać imię").into(), TUSZ)
        } else if let Some(o) = self.opis_pary() {
            (o, CICHY)
        } else if self.u.imie.is_empty() {
            (zycie, CICHY)
        } else {
            (format!("{gatunek}. {zycie}"), CICHY)
        };
        let opis = napis(ui, &opis, 14.5, false, kolor, miejsce.width());
        let (r, _) = ui.allocate_exact_size(vec2(miejsce.width(), opis.size().y.max(20.0)), Sense::hover());
        ui.painter().galley(r.min, opis, kolor);
        let para = self.u.drugi.is_some() || self.ktory;
        let (r, _) = ui.allocate_exact_size(vec2(miejsce.width(), if self.dziala || para { 32.0 } else { 27.0 }), Sense::hover());
        self.serduszka(ui, if para { r.left_top() } else { r.left_center() - vec2(0.0, 7.5) }, 15.0);
        if para {
            // Pod „to rywale” serduszka wyglądałyby na ich wspólne. Obok nie ma miejsca przez przycisk.
            let n = napis(ui, t("przyjaźń z tobą"), 13.0, false, CICHY, f32::INFINITY);
            ui.painter().galley(r.left_top() + vec2(0.0, 17.0), n, CICHY);
        }
        if self.ktory {
            let tu = r.with_min_x(r.right() - 142.0);
            if ui.scope_builder(UiBuilder::new().max_rect(tu), |ui| guzik_szer(ui, t("Pożegnaj"), false, tu.width(), tu.height())).inner.clicked() {
                self.przelacz(ui.ctx().time(), false, |u| u.drugi = None);
            }
        } else if self.dziala {
            let tu = r.with_min_x(r.right() - 142.0);
            if ui.scope_builder(UiBuilder::new().max_rect(tu), |ui| guzik_szer(ui, t("Zabierz z ekranu"), false, tu.width(), tu.height())).inner.clicked() {
                (self.lacze.wyslij)(false, Polecenie::Zakoncz, 1);
                // Widoczny najpierw zapyta, czy na pewno.
                if !self.u.ukryty {
                    self.powiedz(ui.ctx().time(), t("Jeśli zwierzak pyta, czy na pewno, kliknij u niego „Tak” albo ten przycisk jeszcze raz.").into());
                }
            }
        }
        ui.add_space(8.0);
    }

    fn przyciski_akcji(&mut self, ui: &mut Ui, t: f64) {
        let g = wybrany(&self.u);
        let szer = ui.available_width();
        if !self.dziala {
            let czeka = self.wypuszczono.is_some();
            let napis = if czeka { jezyk::t("Już biegnie…") } else { jezyk::t("Wypuść na ekran") };
            let w_gore = egui::emath::TSTransform::from_translation(vec2(0.0, -10.0 * skok((t - self.zacheta_od) as f32).0));
            let r = ui.with_visual_transform(w_gore, |ui| ui.add_enabled_ui(!czeka, |ui| guzik_szer(ui, napis, true, szer, 50.0)).inner);
            if r.inner.clicked() {
                self.wypusc(t);
            }
            return;
        }
        let kaf = vec2((szer - 4.0 * 8.0) / 5.0, 68.0);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            self.wybor(ui, jezyk::t("Nakarm"), kaf, g.je(odmiana(&self.u, g)).iter().copied(), Polecenie::Nakarm);
            self.wybor(ui, jezyk::t("Napój"), kaf, [g.picie].into_iter(), Polecenie::Napoj);
            self.wybor(ui, jezyk::t("Zabawka"), kaf, g.zabawki.iter().map(|z| z.0), Polecenie::Zabawka);
            let ppp = ui.pixels_per_point();
            let px = (36.0 * ppp).round() as u32;
            let gwiazda = self.tekstura(ui.ctx(), "gwiazda", 0, px, || obrazek(px, 60.0, 1.5 * ppp, |p| {
                let punkty: Vec<P> = (0..10).map(|i| {
                    let (kat, r) = (i as f32 * PI / 5.0 - PI / 2.0, if i % 2 == 0 { 25.0 } else { 12.5 });
                    (30.0 + r * kat.cos(), 32.0 + r * kat.sin())
                }).collect();
                p.obrysuj(&wielokat(&punkty), 5.0, 0xFFC22E);
                p.wypelnij(&wielokat(&punkty), 0xFFC22E);
            }));
            if kafel(ui, &gwiazda, jezyk::t("Sztuczka"), kaf).on_hover_text(jezyk::t(postac(&self.u, g).sztuczka().0)).clicked() {
                self.kaz(t, (Polecenie::Sztuczka, 0));
            }
            let dymek = self.tekstura(ui.ctx(), "dymek", 0, px, || obrazek(px, 60.0, 1.5 * ppp, |p| {
                p.wypelnij(&wielokat(&[(16.0, 38.0), (12.0, 55.0), (32.0, 44.0)]), 0x4B93D8);
                p.elipsa(30.0, 27.0, 25.0, 19.0, 0x4B93D8);
                for x in [19.0, 30.0, 41.0] {
                    p.elipsa(x, 27.0, 3.4, 3.4, 0xFFFFFF);
                }
            }));
            if kafel(ui, &dymek, jezyk::t("Zagadaj"), kaf).on_hover_text(jezyk::t("Powie żart albo ciekawostkę")).clicked() {
                self.kaz(t, (if fastrand::bool() { Polecenie::Zart } else { Polecenie::Ciekawostka }, 0));
            }
        });
    }

    /// Jedna rzecz działa od razu, kilka rozwija listę z obrazkami.
    fn wybor(&mut self, ui: &mut Ui, nazwa: &str, kaf: Vec2, rzeczy: impl ExactSizeIterator<Item = Rzecz>, p: Polecenie) {
        let (ctx, ppp) = (ui.ctx().clone(), ui.pixels_per_point());
        let t = ctx.time();
        let kilka = rzeczy.len() > 1;
        let rzeczy: Vec<Rzecz> = rzeczy.collect();
        let px = (44.0 * ppp).round() as u32;
        let obraz = |okno: &mut Self, rzecz: Rzecz| okno.tekstura(&ctx, ("rzecz", rzecz as u8), 0, px, || obrazek_rzeczy(rzecz, px, ppp));
        // Kropka lasera jest za mała na ikonę.
        let tex = obraz(self, *rzeczy.iter().find(|r| **r != Rzecz::Laser).unwrap_or(&rzeczy[0]));
        let r = kafel(ui, &tex, nazwa, kaf);
        let mut wybrana = None;
        if kilka {
            egui::Popup::menu(&r).gap(6.0).show(|ui| {
                for (i, rzecz) in rzeczy.iter().enumerate() {
                    let n = napis(ui, &duza_litera(jezyk::t(rzecz.nazwa())), 15.5, false, TUSZ, f32::INFINITY);
                    let (rect, w) = ui.allocate_exact_size(vec2(210.0, 52.0), Sense::click());
                    w.widget_info(|| WidgetInfo::labeled(Role::MenuItem, true, jezyk::t(rzecz.nazwa())));
                    if w.hovered() || w.has_focus() {
                        ui.painter().rect_filled(rect, ROG, TLO);
                    }
                    let tex = obraz(self, *rzecz);
                    let na = Rect::from_center_size(rect.left_center() + vec2(34.0, 0.0), Vec2::splat(44.0));
                    postaw(ui, &tex, na, (0.0, 1.0, 1.0));
                    ui.painter().galley(rect.left_center() + vec2(68.0, -n.size().y / 2.0), n, TUSZ);
                    if w.on_hover_cursor(CursorIcon::PointingHand).clicked() {
                        wybrana = Some((i, na));
                    }
                }
            });
        } else {
            if r.clicked() {
                wybrana = Some((0, Rect::from_center_size(r.rect.center(), Vec2::splat(44.0))));
            }
            r.on_hover_text(duza_litera(jezyk::t(rzeczy[0].nazwa())));
        }
        if let Some((i, skad)) = wybrana {
            self.kaz(t, (p, i));
            // Jedzenie i picie leci do pyszczka.
            if self.dziala && p != Polecenie::Zabawka && !self.bez_ruchu {
                self.kasek = Some((obraz(self, rzeczy[i]), skad, t));
            }
        }
    }

    /// Rasy i kolory wybranego gatunku.
    fn rasy(&mut self, ui: &mut Ui) {
        const ODSTEP: f32 = 8.0;
        let g = wybrany(&self.u);
        if g.odmiany.len() < 2 {
            return;
        }
        let (ctx, ppp) = (ui.ctx().clone(), ui.pixels_per_point());
        let teraz = odmiana(&self.u, g);
        let naglowek = tytul(ui, t("Rasa i kolor"));
        let mut pokazana = teraz;
        let kol = if ui.available_width() > PRAWA { 8 } else { 5 };
        let kom = vec2((ui.available_width() - (kol - 1) as f32 * ODSTEP) / kol as f32, if kol == 8 { 48.0 } else { 58.0 });
        let bok = kom.y + 12.0;
        let px = (bok * ppp).round() as u32;
        let lg = ui.cursor().min;
        for (nr, (nazwa, k)) in g.odmiany.iter().enumerate() {
            let pole = Rect::from_min_size(lg + vec2((nr % kol) as f32, (nr / kol) as f32) * (kom + Vec2::splat(ODSTEP)), kom);
            let na = plotno_na(pole.center().x, pole.bottom() - 5.0, bok);
            ui.painter().rect_filled(pole, ROG + 2.0, KAFEL);
            let w = miniatura(ui, Id::unique(("odmiana", g.id, nr)), pole, t(nazwa), 0.0, nr == teraz, Role::RadioButton, |ui, nad, skok| {
                let tex = self.maly_zwierzak(&ctx, ("odmiana", nr), g.id, *k, (Stroj::default(), typ(&self.u, g, nr)), (nad, nr == teraz), px);
                postaw(ui, &tex, na, skok);
            });
            if w.hovered() || w.has_focus() {
                pokazana = nr;
            }
            if w.clicked() && nr != teraz {
                self.wybierz(&ctx, g, nr, na);
            }
        }
        let nazwa = uciety(ui, t(g.odmiany[pokazana].0), 14.5, false, naglowek.width());
        ui.painter().galley(naglowek.right_center() - vec2(nazwa.size().x, nazwa.size().y / 2.0), nazwa, TUSZ);
        ui.allocate_space(vec2(1.0, g.odmiany.len().div_ceil(kol) as f32 * (kom.y + ODSTEP) - ODSTEP));
    }

    /// Wszystkie ubranka naraz: najechanie przymierza, kliknięcie zakłada albo zdejmuje.
    fn szafa(&mut self, ui: &mut Ui, t: f64) {
        const ODSTEP: f32 = 6.0;
        let (ctx, ppp) = (ui.ctx().clone(), ui.pixels_per_point());
        let poziom = crate::silnik::zabawy::najlepszy(&self.stan.przyjazn);
        let naglowek = tytul(ui, jezyk::t("Ubranka"));
        let kolumny = if ui.available_width() > PRAWA { 9 } else { 7 };
        let kom = Vec2::splat(((ui.available_width() - ODSTEP * (kolumny - 1) as f32) / kolumny as f32).floor());
        let px = ((kom.x - 6.0) * ppp).round() as u32;
        let lg = ui.cursor().min;
        let mut ile = 0usize;
        let mut nad = None;
        for (m, (_, rzeczy)) in MIEJSCA.iter().enumerate() {
            for (i, rzecz) in rzeczy.iter().enumerate() {
                let pole = Rect::from_min_size(lg + vec2((ile % kolumny) as f32, (ile / kolumny) as f32) * (kom + Vec2::splat(ODSTEP)), kom);
                ile += 1;
                ui.painter().rect_filled(pole, ROG + 2.0, KAFEL);
                let kolor = self.u.stroj.ma(m).filter(|(r, _)| *r == i).map(|(_, k)| k);
                let na = Rect::from_center_size(pole.center(), Vec2::splat(kom.x - 6.0));
                // Co już ma na sobie, zawsze da się zdjąć.
                let zamkniete = rzecz.od > poziom && kolor.is_none();
                let r = miniatura(ui, Id::unique(("ubranko", m, i)), pole, jezyk::t(rzecz.nazwa), 0.0, kolor.is_some(), Role::CheckBox, |ui, _, skok| {
                    let tex = self.tekstura(&ctx, ("ubranko", m, i), kolor, px, || ubranko(m, i, kolor.unwrap_or(0), px, 1.6 * ppp));
                    if zamkniete {
                        // Nagroda, która jeszcze czeka: blada, z serduszkiem i poziomem w rogu.
                        ui.painter().image(tex.id(), na, Rect::from_min_max(Pos2::ZERO, pos2(1.0, 1.0)), BIALY.gamma_multiply(0.38));
                        self.serce_z_poziomem(ui, pole.right_bottom() - Vec2::splat(kom.x * 0.44 - 8.0), rzecz.od);
                    } else {
                        postaw(ui, &tex, na, (skok.0 * 0.4, skok.1, skok.2));
                    }
                });
                if r.clicked() && zamkniete {
                    self.powiedz(t, tf("{1}: to nagroda za {2}. poziom przyjaźni. Głaszcz mnie, karm i baw się ze mną!", &[&jezyk::t(rzecz.nazwa), &rzecz.od]));
                } else if r.clicked() {
                    self.u.stroj.przelacz(m, i);
                    self.zdjeta = kolor.map(|_| (m, i));
                    self.ostatnie = (m, i);
                    self.radosc_do = t + 0.8;
                } else if !r.hovered() {
                    self.zdjeta = self.zdjeta.filter(|z| *z != (m, i));
                } else if kolor.is_none() && self.zdjeta != Some((m, i)) {
                    let mut s = self.u.stroj;
                    s.zaloz(m, i, 0);
                    self.przymiarka = Some(s);
                }
                if r.hovered() || r.has_focus() {
                    nad = Some((m, i));
                }
            }
        }
        self.kolory(ui, naglowek, nad);
        ui.allocate_space(vec2(1.0, ile.div_ceil(kolumny) as f32 * (kom.y + ODSTEP) - ODSTEP));
        ui.add_space(10.0);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            let szer = (ui.available_width() - 16.0) / 3.0;
            if guzik_szer(ui, jezyk::t("Losuj strój"), false, szer, 38.0).clicked() {
                self.u.stroj = Stroj::losowy(poziom);
                self.ucieszy_sie(t);
            }
            ui.add_enabled_ui(self.u.stroj != Stroj::default(), |ui| {
                if guzik_szer(ui, jezyk::t("Zdejmij"), false, szer, 38.0).clicked() {
                    self.u.stroj = Stroj::default();
                }
            });
            if guzik_szer(ui, jezyk::t("Zrób naklejkę"), false, szer, 38.0).on_hover_text(jezyk::t("Zapisze zwierzaka jako obrazek z przezroczystym tłem")).clicked() {
                let co = match crate::pamiatka::zapisz(&self.u) {
                    Ok(_) => jezyk::t("Naklejka gotowa, folder z nią już się otwiera.").into(),
                    Err(e) => tf("Nie udało się zapisać naklejki: {1}", &[&e]),
                };
                self.powiedz(t, co);
            }
        });
    }

    /// Nazwa ubranka pod kursorem i jego kolory, jeśli jest na zwierzaku. Bez kursora: kolory ostatnio klikniętego,
    /// a gdy już go nie ma na sobie, pierwszego, które da się przemalować.
    fn kolory(&mut self, ui: &mut Ui, r: Rect, nad: Option<(usize, usize)>) {
        let stroj = self.u.stroj;
        let na_sobie = |m: usize| stroj.ma(m).filter(|(i, _)| MIEJSCA[m].1[*i].kolory.len() > 1).map(|(i, k)| (m, i, k));
        let (om, oi) = nad.unwrap_or(self.ostatnie);
        if nad.is_some() && na_sobie(om).is_none_or(|x| x.1 != oi) {
            let rzecz = &MIEJSCA[om].1[oi];
            let zamknieta = rzecz.od > crate::silnik::zabawy::najlepszy(&self.stan.przyjazn);
            let nazwa = if zamknieta { tf("{1}, od {2}. poziomu", &[&t(rzecz.nazwa), &rzecz.od]) } else { t(rzecz.nazwa).into() };
            let nazwa = uciety(ui, &nazwa, 14.5, false, r.width());
            ui.painter().galley(r.right_center() - vec2(nazwa.size().x, nazwa.size().y / 2.0), nazwa, TUSZ);
            return;
        }
        let Some((m, i, teraz)) = na_sobie(om).filter(|x| x.1 == oi).or_else(|| (0..MIEJSCA.len()).find_map(na_sobie)) else { return };
        let rzecz = &MIEJSCA[m].1[i];
        let x = r.right() - rzecz.kolory.len() as f32 * 26.0;
        for (n, barwa) in rzecz.kolory.iter().enumerate() {
            let kw = Rect::from_center_size(pos2(x + 15.0 + n as f32 * 26.0, r.center().y), Vec2::splat(26.0));
            let r = ui.interact(kw, Id::unique(("kolor", m, i, n)), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
            r.widget_info(|| WidgetInfo::selected(Role::RadioButton, true, n == teraz, tf("{1}, kolor {2}", &[&t(rzecz.nazwa), &(n + 1)])));
            let [_, cr, cg, cb] = barwa.to_be_bytes();
            ui.painter().circle(kw.center(), 8.5, Color32::from_rgb(cr, cg, cb), Stroke::new(1.0, LINIA));
            if n == teraz || r.hovered() || r.has_focus() {
                ui.painter().circle_stroke(kw.center(), 11.5, Stroke::new(2.0, if n == teraz { TUSZ } else { LINIA }));
            }
            if r.clicked() {
                self.u.stroj.zaloz(m, i, n);
            }
        }
        let nazwa = uciety(ui, t(rzecz.nazwa), 14.5, false, x - r.left() - 8.0);
        ui.painter().galley(pos2(x - 8.0 - nazwa.size().x, r.center().y - nazwa.size().y / 2.0), nazwa, TUSZ);
    }

    fn rozmiar(&mut self, ui: &mut Ui) {
        ui.add_space(14.0);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 6.0;
            let (r, _) = ui.allocate_exact_size(vec2(82.0, 40.0), Sense::hover());
            ui.painter().text(r.left_center(), Align2::LEFT_CENTER, t("Rozmiar"), czcionka(15.5, true), TUSZ);
            let szer = (ui.available_width() - 12.0) / 3.0;
            for (nazwa, ile) in ROZMIARY {
                if segment(ui, t(nazwa), self.u.rozmiar == ile, szer).clicked() {
                    self.u.rozmiar = ile;
                }
            }
        });
    }

    fn zakladki(&mut self, ui: &mut Ui, r: Rect) {
        let c = ui.ctx().clone();
        let mut x = r.left();
        for (i, nazwa) in KARTY.iter().enumerate() {
            let (nazwa, teraz) = (t(nazwa), i == self.karta);
            let g = napis(ui, nazwa, 21.0, true, TUSZ, f32::INFINITY);
            let pole = Rect::from_min_max(pos2(x, r.top()), pos2(x + g.size().x, r.bottom()));
            x += g.size().x + 34.0;
            let w = ui.interact(pole.expand2(vec2(12.0, 0.0)), Id::unique(("karta", i)), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
            w.widget_info(|| WidgetInfo::selected(Role::Tab, true, teraz, nazwa));
            if teraz {
                // Pociągnięcie zakreślaczem przejeżdża na nową zakładkę.
                let czas = if self.bez_ruchu { 0.0 } else { 0.18 };
                let a = c.animate_value_with_time(Id::unique("zl"), pole.left(), czas);
                let b = c.animate_value_with_time(Id::unique("zp"), pole.right(), czas);
                ui.painter().rect_filled(Rect::from_min_max(pos2(a - 5.0, pole.center().y + 2.0), pos2(b + 5.0, pole.center().y + 14.0)), 3.0, ZOLTY);
            }
            let kolor = if teraz || w.hovered() { TUSZ } else { CICHY };
            ui.painter().galley_with_override_text_color(pole.left_center() - vec2(0.0, g.size().y / 2.0), g, kolor);
            obwodka(ui, &w, pole.expand2(vec2(5.0, -4.0)));
            if w.clicked() {
                self.karta = i;
                self.usuwa = false;
            }
        }
    }

    fn duzy_zwierzak(&mut self, ui: &mut Ui, ramka: Rect, aktywne: bool) {
        let ctx = ui.ctx().clone();
        let (t, ppp) = (ctx.time(), ctx.pixels_per_point());
        let g = wybrany(&self.u);
        let bok = (ramka.height() * 1.08).min(310.0);
        let px = (bok * ppp).round();
        let cel = plotno_na(ramka.left() + ramka.width() * 0.65, ramka.bottom() - 16.0, px / ppp);
        let ramka = Rect::from_center_size(cel.center() + vec2(0.0, bok * 0.08), vec2(bok * 0.62, bok * 0.7));

        let r = ui.interact(ramka, Id::unique("duzy"), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
        r.widget_info(|| WidgetInfo::labeled(Role::Button, true, tf("Pogłaszcz: {1}", &[&jezyk::t(g.nazwa)])));
        obwodka(ui, &r, ramka);
        if r.clicked() {
            self.ucieszy_sie(t);
        }

        let k = postac(&self.u, g);
        let stroj = self.przymiarka.take().unwrap_or(self.u.stroj);
        let klucz = skrot((g.id, odmiana(&self.u, g), stroj, px as u32));
        if self.duzy.is_none() || klucz != self.duzy_klucz || ((aktywne || self.poza.sen < 1.0) && t - self.duzy_kiedy > 0.031) {
            self.ozyw(&ctx, cel, t, aktywne);
            self.poza.stroj = stroj;
            self.poza.typ = typ(&self.u, g, odmiana(&self.u, g));
            self.duzy_klucz = klucz;
            let pm = obrazek(px as u32, BOK, 2.6 * ppp, |p| rysuj(p, k, &self.poza));
            match &mut self.duzy {
                Some(tex) => tex.set(na_egui(&pm), Default::default()),
                None => self.duzy = Some(ctx.load_texture("duzy", na_egui(&pm), Default::default())),
            }
        }

        let (mut rect, mut skok) = (cel, skok((t - self.skok_od) as f32));
        if let Some((skad, od)) = self.przelot {
            let e = ((t - od) / PRZELOT) as f32;
            if e < 1.0 {
                (rect, skok) = (w_locie(skad, cel, e), (0.0, 1.0, 1.0));
            } else {
                // Lądowanie: od razu końcówka skoku, czyli samo przysiadnięcie.
                self.przelot = None;
                self.skok_od = t - LADOWANIE as f64;
            }
        }
        if let Some(tex) = &self.duzy {
            // Cień na śniegu, mniejszy w trakcie skoku.
            let s = 1.0 - skok.0 * 0.35;
            ui.painter().add(egui::Shape::ellipse_filled(pos2(cel.center().x - bok * 0.03, ramka.bottom().max(cel.top() + bok * STOPA) - 3.0), vec2(bok * 0.27, bok * 0.035) * s, Color32::from_rgba_unmultiplied(0x3A, 0x6A, 0x96, 60)));
            postaw(ui, tex, rect, skok);
        }
        if let Some((tex, skad, od)) = &self.kasek {
            let e = ((t - od) / PRZELOT) as f32;
            let (x, y) = miejsce_pyska(k, &self.poza);
            let pysk = Rect::from_center_size(cel.lerp_inside(vec2(x, y) / BOK), Vec2::splat(skad.width() * 0.5));
            postaw(ui, tex, w_locie(*skad, pysk, e.min(1.0)), (0.0, 1.0, 1.0));
            if e >= 1.0 {
                self.kasek = None;
                self.zuje_do = t + 1.1;
            }
        }
    }

    /// Mruganie, wzrok za kursorem i emocje; wszystko dochodzi do celu płynnie.
    fn ozyw(&mut self, ctx: &egui::Context, cel: Rect, t: f64, aktywne: bool) {
        let dt = (t - self.duzy_kiedy).clamp(0.0, 0.1) as f32;
        self.duzy_kiedy = t;
        let ku = |v: &mut f32, c: f32, szybko: f32| {
            *v = lerp(*v, c, 1.0 - (-dt * szybko).exp());
            if (*v - c).abs() < 0.01 {
                *v = c;
            }
        };
        let wzrok = match ctx.pointer_latest_pos() {
            Some(p) => ((p - cel.lerp_inside(vec2(0.58, 0.45))) / 260.0).clamp(Vec2::splat(-1.0), Vec2::splat(1.0)),
            None => vec2((t * 0.5).sin() as f32 * 0.5, 0.1),
        };
        let z = &mut self.poza;
        z.czas = if self.bez_ruchu { 0.4 } else { t as f32 };
        ku(&mut z.patrz.0, wzrok.x, 10.0);
        ku(&mut z.patrz.1, wzrok.y, 10.0);
        ku(&mut z.radosc, if t < self.radosc_do && t >= self.zuje_do { 1.0 } else { 0.0 }, 18.0);
        // Nieużywane okno: zwierzak zasypia i nic się nie rysuje.
        ku(&mut z.sen, if aktywne || self.bez_ruchu { 0.0 } else { 1.0 }, 9.0);
        z.pysk = if t < self.zuje_do { (t * 11.0).sin().abs() as f32 * 0.7 } else { 0.0 };
        if t > self.mrugnie + 0.16 {
            self.mrugnie = t + fastrand::f64() * 3.5 + 1.8;
        }
        z.mrug = (1.0 - ((t - self.mrugnie - 0.08).abs() / 0.08) as f32).max(0.0);
    }
}

// ---------- Zakładki ----------
impl Okno {
    /// Kolekcja: naklejki bez ramek, wybrana leży na żółtym.
    fn karta_zwierzaki(&mut self, ui: &mut Ui, tresc: Rect) {
        const ODSTEP: f32 = 10.0;
        const PODPIS: f32 = 26.0;
        let r = Rect::from_min_max(tresc.min + vec2(8.0, 0.0), tresc.max - vec2(MARGINES - 6.0, 0.0));
        let ctx = ui.ctx().clone();
        let (t, ppp, szer) = (ctx.time(), ctx.pixels_per_point(), r.width());
        let siatka = tresc.with_min_y(self.filtr(ui, r) + 6.0);

        let teraz = wybrany(&self.u).id;
        let kolumny = ((szer + ODSTEP) / (112.0 + ODSTEP)).floor().max(4.0);
        let szer_kom = (szer - ODSTEP * (kolumny - 1.0)) / kolumny;
        let kolumny = kolumny as usize;
        let kom = vec2(szer_kom, (szer_kom * 0.88).clamp(92.0, 124.0).floor());
        let rzad = kom.y + PODPIS + ODSTEP;
        // Skok co 4 punkty: przy rozciąganiu okna nie rysujemy wszystkich od nowa w każdej klatce.
        let bok = ((kom.y * 1.26).min(kom.x * 1.2) / 4.0).round() * 4.0;
        let px = (bok * ppp).round() as u32;
        let ids = GRUPY.iter().enumerate().filter(|(i, _)| self.grupa.is_none_or(|g| g == *i)).flat_map(|(_, g)| g.1);
        let widoczne: Vec<&'static Gatunek> = ids.filter_map(|id| gatunki::gotowe().find(|g| g.id == *id)).collect();
        ui.scope_builder(UiBuilder::new().max_rect(siatka), |ui| {
            egui::ScrollArea::vertical().id_salt(("siatka", self.grupa)).auto_shrink(false).show(ui, |ui| {
                let lg = ui.cursor().min + vec2(8.0, 14.0);
                for (i, g) in widoczne.iter().enumerate() {
                    let pole = Rect::from_min_size(lg + vec2((i % kolumny) as f32 * (kom.x + ODSTEP), (i / kolumny) as f32 * rzad), kom);
                    if self.pokaz_wybranego && g.id == teraz {
                        ui.scroll_to_rect(pole.expand(PODPIS), Some(Align::Center));
                    }
                    if !ui.is_rect_visible(pole.expand(PODPIS)) {
                        // Poza widokiem zostaje samo miejsce, dostępne z klawiatury.
                        ui.interact(pole, Id::unique(("gatunek", g.id)), Sense::click()).widget_info(|| WidgetInfo::selected(Role::RadioButton, true, g.id == teraz, jezyk::t(g.nazwa)));
                        continue;
                    }
                    let na = plotno_na(pole.center().x, pole.bottom() - 2.0, bok);
                    let (nr, k) = (odmiana(&self.u, g), postac(&self.u, g));
                    let r = miniatura(ui, Id::unique(("gatunek", g.id)), pole, jezyk::t(g.nazwa), PODPIS, g.id == teraz, Role::RadioButton, |ui, nad, skok| {
                        let tex = self.maly_zwierzak(&ctx, ("gatunek", g.id), nr, k, (self.u.stroj(g.id), typ(&self.u, g, nr)), (nad, g.id == teraz), px);
                        postaw(ui, &tex, na, skok);
                    });
                    if r.gained_focus() {
                        ui.scroll_to_rect(pole.expand(PODPIS), None);
                    }
                    if r.clicked() {
                        if g.id == teraz {
                            self.ucieszy_sie(t);
                        } else {
                            self.wybierz(&ctx, g, nr, na);
                        }
                    }
                }
                ui.allocate_space(vec2(szer, 24.0 + widoczne.len().div_ceil(kolumny) as f32 * rzad));
            });
        });
        self.pokaz_wybranego = false;
    }

    /// Skąd zwierzak pochodzi; w wąskim oknie zawija się. Zwraca dolną krawędź.
    fn filtr(&mut self, ui: &mut Ui, r: Rect) -> f32 {
        let (mut x, mut y) = (r.left(), r.top() + 4.0);
        for i in std::iter::once(None).chain((0..GRUPY.len()).map(Some)) {
            let nazwa = i.map_or(t("Wszystkie"), |i| t(GRUPY[i].0));
            let teraz = i == self.grupa;
            let szer = napis(ui, nazwa, 15.0, true, TUSZ, f32::INFINITY).size().x;
            if x + szer > r.right() {
                (x, y) = (r.left(), y + 32.0);
            }
            let pole = Rect::from_min_size(pos2(x, y), vec2(szer, 28.0));
            x += szer + 12.0;
            let w = ui.interact(pole.expand2(vec2(6.0, 4.0)), Id::unique(("grupa", i)), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
            w.widget_info(|| WidgetInfo::selected(Role::RadioButton, true, teraz, nazwa));
            ui.painter().text(pole.left_center(), Align2::LEFT_CENTER, nazwa, czcionka(15.0, teraz), if teraz || w.hovered() { TUSZ } else { CICHY });
            if teraz {
                ui.painter().hline(pole.x_range(), pole.bottom() - 1.0, Stroke::new(2.0, TUSZ));
            }
            obwodka(ui, &w, pole);
            if w.clicked() {
                self.grupa = i;
            }
        }
        y + 28.0
    }

    /// Najechany się cieszy, wybrany oddycha i macha ogonem, reszta stoi, żeby nie obciążać procesora.
    fn maly_zwierzak(&mut self, ctx: &egui::Context, klucz: impl Hash, wariant: impl Hash, k: &dyn Postac, (stroj, typ): (Stroj, Typ), (nad, wybrany): (bool, bool), px: u32) -> TextureHandle {
        let zywy = !self.bez_ruchu && (nad || (wybrany && ctx.input(|i| i.focused || i.pointer.has_pointer())));
        let t = ctx.time();
        let klatka = if zywy { (t * 30.0) as u64 } else { 0 };
        let z = Poza { czas: if zywy { t as f32 } else { 0.4 }, patrz: (-0.2, 0.1), radosc: (zywy && nad) as u8 as f32, stroj, typ, ..Default::default() };
        self.tekstura(ctx, klucz, (wariant, stroj, typ, klatka, nad), px, || obrazek(px, BOK, 1.8 * ctx.pixels_per_point(), |p| rysuj(p, k, &z)))
    }

    /// Trzy tryby jednym kliknięciem; szczegóły są niżej.
    fn tryby(&mut self, ui: &mut Ui) {
        let (ctx, teraz) = (ui.ctx().clone(), self.u.tryb());
        let g = wybrany(&self.u);
        let nr = odmiana(&self.u, g);
        let szer = ((ui.available_width() - 24.0) / 3.0).floor();
        let lista = Tryb::WSZYSTKIE.map(|r| match r {
            Tryb::Spokojny => (r, t("Spokojny"), t("Nie rusza myszki, okien ani ikon i rzadko się odzywa."), Typ::Leniuch),
            Tryb::Normalny => (r, t("Normalny"), t("Zagaduje co parę minut i czasem coś spsoci."), Typ::Wesolek),
            Tryb::Rozrabiaka => (r, t("Rozrabiaka"), t("Psoci dużo częściej i gada co chwilę."), Typ::Lobuz),
        });
        let opisy = lista.map(|(_, _, o, _)| napis(ui, o, 14.0, false, TUSZ, szer - 28.0));
        const BOK_Z: f32 = 104.0;
        let wys = BOK_Z + 36.0 + opisy.iter().map(|o| o.size().y).fold(0.0, f32::max) + 14.0;
        let lg = ui.cursor().min;
        for (i, ((r, nazwa, _, typ), opis)) in lista.into_iter().zip(opisy).enumerate() {
            let karta = Rect::from_min_size(lg + vec2(i as f32 * (szer + 12.0), 0.0), vec2(szer, wys));
            ui.painter().rect_filled(karta, ROG + 2.0, BIALY);
            let odp = miniatura(ui, Id::unique(("tryb", i)), karta, nazwa, 0.0, teraz == Some(r), Role::RadioButton, |ui, nad, skok| {
                let tex = self.maly_zwierzak(&ctx, ("tryb", i), (g.id, nr), postac(&self.u, g), (self.u.stroj, typ), (nad, false), (BOK_Z * ctx.pixels_per_point()).round() as u32);
                postaw(ui, &tex, Rect::from_min_size(pos2(karta.center().x - BOK_Z / 2.0, karta.top() + 2.0), Vec2::splat(BOK_Z)), skok);
            });
            ui.painter().text(pos2(karta.left() + 14.0, karta.top() + BOK_Z + 18.0), Align2::LEFT_CENTER, nazwa, czcionka(16.5, true), TUSZ);
            ui.painter().galley(pos2(karta.left() + 14.0, karta.top() + BOK_Z + 34.0), opis, TUSZ);
            if odp.clicked() {
                r.ustaw(&mut self.u);
            }
        }
        ui.allocate_space(vec2(1.0, wys));
        ui.add_space(4.0);
        let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 30.0), Sense::hover());
        let uwaga = if teraz.is_some() { t("Szczegóły zmienisz niżej.") } else { t("Teraz masz własne ustawienia. Wybór trybu je zmieni.") };
        ui.painter().galley(r.left_center() - vec2(0.0, 9.0), napis(ui, uwaga, 14.0, false, CICHY, r.width() - 190.0), CICHY);
        if self.dziala && odnosnik(ui, r.right_center(), t("Oprowadź mnie od nowa")).clicked() {
            if self.u.cisza || self.u.ukryty {
                self.powiedz(ctx.time(), t("Mam teraz siedzieć cicho. Wyłącz ciszę albo pokaż mnie na ekranie, a chętnie oprowadzę!").into());
                return;
            }
            self.kaz(ctx.time(), (Polecenie::Oprowadz, 0));
        }
    }
    fn karta_zachowanie(&mut self, ui: &mut Ui) {
        use Polecenie::*;
        grupa(ui, t("Tryb"), true, |ui| self.tryby(ui));
        let k = postac(&self.u, wybrany(&self.u));
        let popis = tf("Popisuje się sam z siebie, najchętniej: {1}.", &[&t(k.sztuczka().0).to_lowercase()]);
        let domek = tf("Stoi na ekranie ({1}). Bez niego śpi, gdzie popadnie.", &[&t(k.domek())]);
        let (u, d) = (&mut self.u, self.dziala);
        let mut co = None;
        grupa(ui, t("Gada"), false, |ui| {
            minuty(ui, &mut u.gadanie_min, 4, &[1, 2, 3, 4, 5, 10, 15, 20, 30, 45, 60], t("Zagaduje"), t("Co jakiś czas sam odzywa się w dymku. Gdy długo piszesz, spyta o czym. Nie widzi, jakie to klawisze."));
            wiersz(ui, d, &mut co, &mut u.ciekawostki, t("Ciekawostki"), t("Opowiada prawdziwe rzeczy o swoim gatunku."), &[(t("Powiedz jedną"), Ciekawostka, 0)]);
            wiersz(ui, d, &mut co, &mut u.zarty, t("Żarty"), t("Czasem rzuci sucharem."), &[(t("Opowiedz"), Zart, 0)]);
            wiersz(ui, d, &mut co, &mut u.pytania, t("Pytania"), t("Czasem coś proponuje: zabawę, przerwę albo włączenie czegoś nowego. Odpowiadasz w dymku „Tak” albo „Nie”."), &[]);
            wiersz(ui, d, &mut co, &mut u.czyta, t("Czyta słowa z ekranu"), t("Czasem zauważa słowo przy kursorze i pyta, co znaczy. Robi to na tym komputerze, niczego nie zapisuje ani nie wysyła."), &[(t("Zapytaj o jedno"), Czytaj, 0)]);
            suwak(ui, &mut u.dzwieki, &mut u.glosnosc, t("Dźwięki"), t("Odzywa się głównie wtedy, gdy się nim zajmujesz."));
            ui.add_enabled_ui(u.dzwieki, |ui| wiersz(ui, d, &mut co, &mut u.ustepuje, t("Milknie, gdy coś gra"), t("Nie wydaje dźwięków, gdy słychać film, muzykę albo rozmowę w innym programie."), &[]));
        });
        grupa(ui, t("Bawi się"), false, |ui| {
            wiersz(ui, d, &mut co, &mut u.sztuczki, t("Sztuczki"), &popis, &[(t("Pokaż popis"), Sztuczka, 0), (t("Pokaż odruch"), Odruch, 0), (t("Pokaż inną"), Sztuczka, 1)]);
            wiersz(ui, d, &mut co, &mut u.obrazki, t("Śmieszne obrazki"), t("Czasem wyciąga coś zza krawędzi ekranu i mówi, co o tym myśli."), &[(t("Pokaż jeden"), Zabawa, crate::silnik::zabawy::OBRAZEK)]);
            let zimowe: &[_] = &[(t("Puść fajerwerki"), Fajerwerki, 0), (t("Rzuć śnieżką"), Sniezka, 0), (t("Ulep bałwana"), Balwan, 0), (t("Potocz kulę"), Kula, 0), (t("Posprzątaj śnieg"), Odsniez, 0)];
            // Fajerwerki nie potrzebują śniegu.
            let zimowe = &zimowe[..if !u.snieg || !zima() { 0 } else if u.sniezy() { 5 } else { 1 }];
            wiersz(ui, d, &mut co, &mut u.snieg, t("Śnieg"), t("Od grudnia do lutego pada śnieg, a obok domku stoi bałwan."), zimowe);
            if u.snieg {
                ile_sniegu(ui, &mut u.opad);
            }
            ui.add_enabled_ui(u.sniezy(), |ui| wiersz(ui, d, &mut co, &mut u.zabawy_na_sniegu, t("Zabawy na śniegu"), t("Sam z siebie lepi bałwana, toczy kule, łapie płatki i odśnieża."), &[]));
            ui.add_enabled_ui(u.sniezy(), |ui| wiersz(ui, d, &mut co, &mut u.zbiera_snieg, t("Śnieg się zbiera"), t("Leży na dole ekranu i na oknach. Potrząśnij oknem, a spadnie; kliknij śnieg i przytrzymaj, a rzucisz śnieżką."), &[]));
            wiersz(ui, d, &mut co, &mut u.emocje, t("Humory"), t("Każda rasa ma swój charakter: minę, chód i odzywki. Cieszy się, tęskni i złości, a zły humor poprawia głask, jedzenie i zabawa."), &[]);
        });
        grupa(ui, t("Razem"), false, |ui| {
            wiersz(ui, d, &mut co, &mut u.oglada, t("Filmy"), t("Gdy oglądasz YouTube, film albo stream na Discordzie, siada przed ekranem z popcornem. W Discordzie sprawdza tylko, czy obraz się rusza; niczego nie zapisuje. Drugie kliknięcie przycisku kończy."), &[(t("Obejrzyj ze mną"), Film, 0)]);
            #[cfg(feature = "liga")]
            let gry = t("Siada w rogu gry na cały ekran, ogląda i czasem coś powie. Kliknięcia przechodzą do gry. Na słabszym komputerze może zabrać trochę płynności. Liga ma własny przełącznik.");
            #[cfg(not(feature = "liga"))]
            let gry = t("Siada w rogu gry na cały ekran, ogląda i czasem coś powie. Kliknięcia przechodzą do gry. Na słabszym komputerze może zabrać trochę płynności.");
            wiersz(ui, d, &mut co, &mut u.oglada_gry, t("Gry"), gry, &[]);
            wiersz(ui, d, &mut co, &mut u.slucha, t("Muzyka"), t("Gdy leci piosenka, zakłada słuchawki i tańczy w jej rytm. Dźwięk nie jest nagrywany i nie wychodzi z komputera. Drugie kliknięcie przycisku kończy."), &[(t("Posłuchaj ze mną"), Muzyka, 0)]);
            wiersz(ui, d, &mut co, &mut u.napisy, t("Napisy przy piosenkach"), t("Pokazuje tytuł i słowa albo własne przyśpiewki w dymku, bez głosu."), &[]);
            ui.add_enabled_ui(u.napisy, |ui| wiersz(ui, d, &mut co, &mut u.slowa, t("Prawdziwe słowa piosenek"), t("Szuka tekstu w internetowej bazie LRCLIB. Wysyła do niej tytuł i wykonawcę, także z YouTube, gdy tytuł filmu wygląda na piosenkę. Gdy słowa idą nie w porę, popraw je w trakcie piosenki, nawet kilka razy."), &[(t("Spóźniają się"), Slowa, 1), (t("Spieszą się"), Slowa, 2), (t("Cofnij poprawkę"), Slowa, 0)]));
        });
        grupa(ui, t("Psoci"), false, |ui| {
            wiersz(ui, d, &mut co, &mut u.lapie_kursor, t("Łapie kursor"), t("Potrafi złapać strzałkę myszy i chwilę jej nie oddać."), &[]);
            wiersz(ui, d, &mut co, &mut u.rusza_okna, t("Rusza oknami"), t("Czasem przeciągnie albo zwinie otwarte okno."), &[(t("Przeciągnij"), PrzesunOkno, 0), (t("Zminimalizuj"), ZminimalizujOkno, 0)]);
            wiersz(ui, d, &mut co, &mut u.rusza_ikony, t("Rusza ikonami"), t("Przestawia ikony na pulpicie. Pamięta, gdzie stały, i odkłada wszystkie jednym kliknięciem, także przestawione przez Windows. Twoje zmiany zapamiętuje sam, a po dużych porządkach kliknij „Zapamiętaj układ”."), &[(t("Przesuń jedną"), PrzesunIkone, 0), (t("Odłóż na miejsce"), IkonyNaMiejsce, 0), (t("Zapamiętaj układ"), ZapamietajIkony, 0)]);
            ui.add_enabled_ui(u.lapie_kursor || u.rusza_okna || u.rusza_ikony, |ui| wiersz(ui, d, &mut co, &mut u.rozrabia, t("Psoci częściej"), t("Tak jak w trybie „Rozrabiaka”."), &[]));
            wiersz(ui, d, &mut co, &mut u.psoci_w_grze, t("Psoci też w czasie gry"), t("Gdy wyłączone, przy grze i filmie na pełnym ekranie nie wyciąga obrazków, nie łapie kursora i nie rusza oknami. W League of Legends myszy nie dotyka nigdy."), &[]);
        });
        grupa(ui, t("Mieszka"), false, |ui| {
            wiersz(ui, d, &mut co, &mut u.ukryty, t("Schowany"), t("Znika z ekranu, a jego domek zostaje."), &[]);
            wiersz(ui, d, &mut co, &mut u.cisza, t("Cisza i spokój"), t("Siedzi albo śpi, nie zagaduje i nie psoci."), &[]);
            wiersz(ui, d, &mut co, &mut u.domek, t("Domek na ekranie"), &domek, &[(t("Idź do siebie"), DoDomku, 0), (t("Idź spać"), Spij, 0)]);
            wiersz(ui, d, &mut co, &mut u.caly_ekran, t("Chodzi po całym ekranie"), t("Wyłącz, a zostanie przy dolnej krawędzi."), &[(t("Zawołaj"), Zawolaj, 0)]);
            wiersz(ui, d, &mut co, &mut u.grawitacja, t("Grawitacja"), t("Chodzi po pasku zadań i po oknach, przeskakuje z jednego na drugie, a gdy podłoga się skończy, spada. Zabawki i jedzenie też."), &[]);
            wiersz(ui, d, &mut co, &mut u.na_pelnym_ekranie, t("Pokazuj na pełnym ekranie"), t("Gdy wyłączone, znika na czas filmu albo gry i sam wraca."), &[]);
        });
        grupa(ui, t("Program"), false, |ui| {
            self.wybor_jezyka(ui);
            self.start_z_windowsem(ui);
            if aktualizacje::dostepne() {
                self.aktualizacje(ui);
            }
            self.dane(ui);
        });
        if let Some(r) = co {
            self.kaz(ui.ctx().time(), r);
        }
    }

    /// Pusty wybór to język Windows. Nazwy języków stoją we własnym języku, żeby każdy trafił na swój.
    fn wybor_jezyka(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 6.0;
            let (r, _) = ui.allocate_exact_size(vec2(ui.available_width() - 3.0 * (104.0 + 6.0), 44.0), Sense::hover());
            ui.painter().text(r.left_center() + vec2(60.0, 0.0), Align2::LEFT_CENTER, t("Język"), czcionka(16.0, false), TUSZ);
            for (kod, nazwa) in [("", t("Systemowy")), ("pl", "Polski"), ("en", "English")] {
                if segment(ui, nazwa, self.u.jezyk == kod, 104.0).clicked() {
                    self.u.jezyk = kod.into();
                    jezyk::ustaw(kod);
                }
            }
        });
        ui.add_space(8.0);
    }

    fn start_z_windowsem(&mut self, ui: &mut Ui) {
        let mut wl = self.autostart == Some(true);
        let opis = if self.autostart.is_some() { t("Zwierzak sam wyjdzie na ekran po włączeniu komputera.") } else { t("Otwórz program dwuklikiem z folderu, żeby to włączyć.") };
        if ui.add_enabled_ui(self.autostart.is_some(), |ui| przelacznik(ui, &mut wl, t("Uruchamiaj z Windowsem"), opis, ui.available_width())).inner {
            if let Err(e) = autostart::ustaw(wl) {
                self.powiedz(ui.ctx().time(), tf("Windows nie pozwolił tego zmienić: {1}", &[&e.message()]));
            }
            self.autostart = Some(autostart::wlaczony());
        }
        ui.add_space(4.0);
    }

    fn dane(&mut self, ui: &mut Ui) {
        let trwa = self.usuwanie.is_some();
        let przyciski = if self.usuwa { [t("Usuń i wyłącz PulPeta"), t("Zostaw")] } else { [t("Otwórz folder"), t("Usuń dane")] };
        let opis = if trwa {
            t("Usuwam…")
        } else if self.usuwa {
            t("Na pewno? Zwierzak zapomni przyjaźń, stroje, ustawienia, przypomnienia, nauczone rysunki i układ ikon. Znikną też zapisane naklejki. Sam program zostanie. Tego nie da się cofnąć.")
        } else if ustawienia::obok_programu() {
            t("Ustawienia i pamięć zwierzaka są w folderze obok programu.")
        } else {
            t("Ustawienia i pamięć zwierzaka są tylko na tym komputerze.")
        };
        // Zwierzak w drodze na ekran zapisałby się od nowa, a przerwana aktualizacja zostawiłaby bałagan.
        let mozna = !trwa && self.wypuszczono.is_none() && !self.aktualizacja.lock().unwrap().1;
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 10.0;
            let szer: f32 = przyciski.iter().map(|p| napis(ui, p, 15.0, false, TUSZ, f32::INFINITY).size().x + 38.0).sum();
            let g = napis(ui, opis, 14.0, false, CICHY, ui.available_width() - szer - 60.0);
            let (r, _) = ui.allocate_exact_size(vec2(ui.available_width() - szer, (g.size().y + 24.0).max(52.0)), Sense::hover());
            let gora = r.center().y - (g.size().y + 22.0) / 2.0;
            ui.painter().text(pos2(r.left() + 60.0, gora), Align2::LEFT_TOP, t("Dane PulPeta"), czcionka(16.0, false), TUSZ);
            ui.painter().galley(pos2(r.left() + 60.0, gora + 22.0), g, CICHY);
            let pierwszy = ui.add_enabled_ui(!self.usuwa || mozna, |ui| guzik(ui, przyciski[0], false)).inner.clicked();
            let drugi = ui.add_enabled_ui(self.usuwa || mozna, |ui| guzik(ui, przyciski[1], false)).inner.clicked();
            match (self.usuwa, pierwszy, drugi) {
                (false, true, _) => {
                    let _ = Command::new("explorer").arg(ustawienia::folder()).spawn();
                }
                (true, true, _) => self.usun_dane(ui.ctx()),
                (_, _, true) => self.usuwa = !self.usuwa,
                _ => {}
            }
        });
        ui.add_space(4.0);
    }
    /// W tle, bo zwierzak zapisuje się przy wyłączaniu i trzeba na niego poczekać. Po udanym usunięciu kończy też okno.
    fn usun_dane(&mut self, ctx: &egui::Context) {
        self.usuwa = false;
        let (wyslij, dziala, autostart, ctx) = (self.lacze.wyslij, self.lacze.dziala, self.autostart == Some(true), ctx.clone());
        self.usuwanie = Some(std::thread::spawn(move || {
            wyslij(false, Polecenie::Zakoncz, 0);
            let start = Instant::now();
            while dziala() && start.elapsed() < Duration::from_secs(6) {
                std::thread::sleep(Duration::from_millis(100));
            }
            // Okno zwierzaka znika chwilę przed końcem programu.
            std::thread::sleep(Duration::from_millis(500));
            let blad = if dziala() {
                t("Zwierzak nie chce się wyłączyć. Spróbuj jeszcze raz za chwilę.").into()
            } else if let Err(e) = ustawienia::usun_wszystko() {
                tf("Nie wszystko dało się usunąć: {1}", &[&e])
            } else {
                if autostart {
                    let _ = autostart::ustaw(false);
                }
                // Zwykłe zamknięcie okna zapisałoby ustawienia od nowa.
                std::process::exit(0)
            };
            ctx.request_repaint();
            blad
        }));
    }

    fn aktualizacje(&mut self, ui: &mut Ui) {
        let (wiesc, trwa) = self.aktualizacja.lock().unwrap().clone();
        let opis = if wiesc.is_empty() { tf("Teraz jest wersja {1}. Nowe pobiera z GitHuba, najwyżej raz dziennie.", &[&WERSJA]) } else { wiesc };
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 10.0;
            let guzik_szer = napis(ui, t("Sprawdź teraz"), 15.0, false, TUSZ, f32::INFINITY).size().x + 38.0;
            przelacznik(ui, &mut self.u.aktualizacje, t("Aktualizuj automatycznie"), &opis, ui.available_width() - guzik_szer);
            if ui.add_enabled_ui(!trwa && self.usuwanie.is_none(), |ui| guzik(ui, t("Sprawdź teraz"), false)).inner.clicked() {
                let (stan, ctx) = (self.aktualizacja.clone(), ui.ctx().clone());
                let mow = move |co: String, trwa| {
                    *stan.lock().unwrap() = (co, trwa);
                    ctx.request_repaint();
                };
                mow(t("Sprawdzam, czy jest nowa wersja…").into(), true);
                std::thread::spawn(move || {
                    let wynik = match aktualizacje::sprawdz(|co| mow(co, true)) {
                        Ok(None) => tf("To najnowsza wersja: {1}.", &[&WERSJA]),
                        Ok(Some(w)) => tf("Wersja {1} już jest. Za chwilę wszystko samo się przełączy.", &[&w]),
                        Err(e) => e,
                    };
                    mow(wynik, false);
                });
            }
        });
        ui.add_space(4.0);
    }

    fn karta_pomocnik(&mut self, ui: &mut Ui) {
        let t = ui.ctx().time();
        let mut co = None;
        grupa(ui, jezyk::t("Pilnuje"), true, |ui| {
            let u = &mut self.u;
            minuty(ui, &mut u.woda_min, 60, &[15, 30, 45, 60, 90, 120, 180], jezyk::t("Woda"), jezyk::t("Przypomni, żeby się napić."));
            minuty(ui, &mut u.oczy_min, 20, &[10, 15, 20, 30, 45, 60], jezyk::t("Oczy"), jezyk::t("Zasada 20-20-20: co 20 minut przez 20 sekund popatrz w dal."));
            minuty(ui, &mut u.ruch_min, 45, &[20, 30, 45, 60, 90, 120], jezyk::t("Ruch"), jezyk::t("Przypomni, żeby wstać i się przeciągnąć."));
            wiersz(ui, self.dziala, &mut co, &mut u.czuwa, jezyk::t("Komputer"), jezyk::t("Ostrzeże, gdy kończy się miejsce na dysku, bateria albo pamięć. Zapyta, czy pomóc, gdy komputer długo ciężko pracuje."), &[(jezyk::t("Przewietrz"), Polecenie::Przewietrz, 0), (jezyk::t("Jak się ma?"), Polecenie::StanKomputera, 0)]);
        });
        #[cfg(feature = "liga")]
        self.liga(ui);
        grupa(ui, jezyk::t("Zapamięta"), false, |ui| self.wlasne_przypomnienia(ui, t));
        grupa(ui, jezyk::t("Odliczy"), false, |ui| {
            ui.add_space(4.0);
            ui.add_enabled_ui(self.dziala, |ui| {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 10.0;
                    for ile in [5, 10, 25, 50] {
                        if guzik(ui, &format!("{ile} min"), false).clicked() {
                            co = Some((Polecenie::Minutnik, ile));
                        }
                    }
                });
                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 10.0;
                    if let Some(ile) = wlasny_czas(ui, &mut self.odlicz) {
                        co = Some((Polecenie::Minutnik, ile));
                    } else if !self.odlicz.is_empty() && za_ile(false, &self.odlicz, 0).is_none() {
                        ui.label(egui::RichText::new(jezyk::t("Wpisz od 1 do 1440 minut")).size(14.0));
                    }
                });
            });
            ui.add_space(8.0);
            for &(koniec, ile) in &self.stan.minutniki {
                let Some(zostalo) = koniec.checked_sub(teraz()) else { continue };
                let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 34.0), Sense::hover());
                let n = napis(ui, &tf("{1} min, zostało {2}", &[&ile, &zostalo.div_ceil(60)]), 15.0, false, TUSZ, f32::INFINITY);
                ui.painter().galley(rect.left_center() - vec2(0.0, n.size().y / 2.0), n, TUSZ);
                if odnosnik(&mut ui.new_child(UiBuilder::new().id_salt(koniec).max_rect(rect)), rect.right_center(), jezyk::t("Wyłącz")).clicked() {
                    co = Some((Polecenie::StopMinutnika, koniec as usize));
                }
            }
        });
        grupa(ui, jezyk::t("Pod ręką"), false, |ui| {
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = Vec2::splat(10.0);
                for (nazwa, program, co) in [(jezyk::t("Wytnij fragment ekranu"), "explorer", "ms-screenclip:"), (jezyk::t("Kalkulator"), "calc", ""), (jezyk::t("Folder Pobrane"), "explorer", "shell:Downloads")] {
                    if guzik(ui, nazwa, false).clicked() && let Err(e) = Command::new(program).args((!co.is_empty()).then_some(co)).spawn() {
                        self.powiedz(t, tf("Nie udało się otworzyć: {1}", &[&e]));
                    }
                }
                if guzik(ui, jezyk::t("Opróżnij kosz…"), false).clicked() {
                    // Windows sam pyta o potwierdzenie, a okno nie czeka na odpowiedź.
                    std::thread::spawn(|| unsafe { windows::Win32::UI::Shell::SHEmptyRecycleBinW(None, None, 0) });
                }
                if guzik(ui, jezyk::t("Zablokuj komputer"), false).clicked() {
                    let _ = unsafe { windows::Win32::System::Shutdown::LockWorkStation() };
                }
            });
        });
        if let Some(r) = co {
            self.kaz(t, r);
            if let ((Polecenie::Minutnik, ile), true) = (r, self.dziala) {
                self.powiedz(t, tf("Odlicza {1} min", &[&ile]));
            }
            // Znika od razu, zanim zwierzak zapisze swój plik.
            if let (Polecenie::StopMinutnika, koniec) = r {
                self.stan.minutniki.retain(|m| m.0 != koniec as u64);
            }
        }
    }

    #[cfg(feature = "liga")]
    fn liga(&mut self, ui: &mut Ui) {
        let (u, d) = (&mut self.u, self.dziala);
        grupa(ui, t("Liga"), false, |ui| {
            wiersz(ui, d, &mut None, &mut u.liga_oglada, t("Ogląda ze mną ligę"), t("W czasie meczu League of Legends siada z popcornem w lewym dolnym rogu gry i kibicuje. Zna też poziom i rangę z otwartego programu ligi; te dane nie opuszczają komputera. Gra musi być w trybie Borderless."), &[]);
            ui.add_enabled_ui(u.liga_oglada, |ui| wiersz(ui, d, &mut None, &mut u.liga_radzi, t("Mówi, co by kupił i wybrał"), t("Przed grą pokazuje listę przedmiotów na Twoją postać, a kliknięty w grze mówi, jaki teraz. Patrzy, co kupujesz, i dopasowuje do tego plan. Odzywa się też po śmierci i przy wyborze kart w ARAM: Mayhem. Nazwy kart czyta z obrazu gry i niczego nie zapisuje."), &[]));
            ui.add_enabled_ui(u.liga_oglada && u.liga_radzi, |ui| wiersz(ui, d, &mut None, &mut u.liga_sklep, t("Listy w sklepie gry"), t("Po wyborze postaci dopisuje do sklepu zestawy „PulPet”, np. AP i On-Hit. Program ligi zapisuje je na Twoim koncie obok innych zestawów, a tych zwierzak nie rusza."), &[]));
            ui.add_enabled_ui(u.liga_oglada && u.liga_radzi, |ui| wiersz(ui, d, &mut None, &mut u.liga_litery, t("Litery na kartach"), t("Na każdej karcie rysuje ocenę S, A, B albo C dla Twojej postaci. Riot zabrania pokazywać procenty wygranych kart, a o literach nie pisze. Jeśli wolisz nie ryzykować, wyłącz je."), &[]));
            ui.add_enabled_ui(u.liga_oglada, |ui| wiersz(ui, d, &mut None, &mut u.liga_spiewa, t("Śpiewa w czasie gry"), t("Gdy leci piosenka, zakłada słuchawki i pokazuje jej słowa, ale rady mają pierwszeństwo. Potrzebuje włączonych słów piosenek na karcie Zachowanie."), &[]));
            let dane = crate::liga::dane::latka().map_or(t("Dane pobiorą się przy pierwszym meczu").into(), |l| tf("Dane z gier ARAM, łatka {1}", &[&l]));
            drobne(ui, &tf("{1}. Źródło: github.com/czgreat/aramhex-data (CC BY-NC 4.0). PulPet nie jest produktem Riot Games i Riot go nie sprawdzał ani nie poleca.", &[&dane]));
        });
    }

    fn wlasne_przypomnienia(&mut self, ui: &mut Ui, t: f64) {
        ui.add_space(4.0);
        let szer = ui.available_width();
        let mut dodaj = false;
        let ktore = self.nowe_o_godzinie as usize;
        let za = za_ile(self.nowe_o_godzinie, &self.nowe_kiedy[ktore], sekunda_dnia());
        let tekst = pole(ui, "tekst", &mut self.nowe_tekst, jezyk::t("O czym? Np. wyjąć pranie"), szer, 120, jezyk::t("O czym przypomnieć"));
        ui.add_space(10.0);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            for (i, n) in [jezyk::t("Za ile minut"), jezyk::t("O godzinie")].iter().enumerate() {
                if segment(ui, n, i == ktore, 122.0).clicked() {
                    self.nowe_o_godzinie = i == 1;
                }
                ui.add_space(6.0);
            }
            ui.add_space(6.0);
            let kiedy = pole(ui, ("kiedy", ktore), &mut self.nowe_kiedy[ktore], ["15", "14:30"][ktore], 84.0, 5, [jezyk::t("Za ile minut"), jezyk::t("O której godzinie")][ktore]);
            ui.add_space(10.0);
            ui.add_enabled_ui(za.is_some() && !self.nowe_tekst.trim().is_empty(), |ui| {
                let enter = (tekst.lost_focus() || kiedy.lost_focus()) && ui.input(|i| i.key_pressed(egui::Key::Enter));
                dodaj = guzik(ui, jezyk::t("Zapamiętaj"), true).clicked() || (enter && ui.is_enabled());
            });
            if za.is_none() && !self.nowe_kiedy[ktore].is_empty() {
                ui.add_space(14.0);
                ui.label(egui::RichText::new([jezyk::t("Wpisz od 1 do 1440 minut"), jezyk::t("Wpisz godzinę, np. 14:30")][ktore]).size(14.0));
            }
        });
        if let (true, Some(za)) = (dodaj, za) {
            let mut kiedy = teraz() + za;
            while self.u.przypomnienia.iter().any(|p| p.kiedy == kiedy) {
                kiedy += 1;
            }
            self.u.przypomnienia.push(Przypomnienie { kiedy, tekst: self.nowe_tekst.trim().to_owned() });
            self.u.przypomnienia.sort_by_key(|p| p.kiedy);
            self.nowe_tekst.clear();
            self.ucieszy_sie(t);
        }
        ui.add_space(8.0);
        let (s, d) = (teraz(), sekunda_dnia());
        let mut usun = None;
        for p in &self.u.przypomnienia {
            let kiedy = napis(ui, &opis_czasu(p.kiedy, s, d), 15.0, true, TUSZ, f32::INFINITY);
            let wciecie = kiedy.size().x.max(52.0) + 14.0;
            let mut j = egui::text::LayoutJob::simple(p.tekst.clone(), czcionka(15.0, false), TUSZ, szer - 80.0 - wciecie);
            j.wrap.max_rows = 2;
            let co = ui.painter().layout_job(j);
            let (rect, r) = ui.allocate_exact_size(vec2(szer, (co.size().y + 14.0).max(34.0)), Sense::hover());
            if co.elided {
                r.on_hover_text(&p.tekst);
            }
            let x = rect.left() + wciecie;
            ui.painter().galley(pos2(rect.left(), rect.center().y - kiedy.size().y / 2.0), kiedy, TUSZ);
            ui.painter().galley(pos2(x, rect.center().y - co.size().y / 2.0), co, TUSZ);
            if odnosnik(&mut ui.new_child(UiBuilder::new().id_salt(p.kiedy).max_rect(rect)), rect.right_center(), jezyk::t("Usuń")).clicked() {
                usun = Some(p.kiedy);
            }
        }
        if let Some(k) = usun {
            self.u.przypomnienia.retain(|p| p.kiedy != k);
        }
    }
}

// ---------- Klocki interfejsu ----------
fn czcionka(rozm: f32, gruba: bool) -> FontId {
    FontId::new(rozm, if gruba { FontFamily::Name("gruba".into()) } else { FontFamily::Proportional })
}
/// Odręczne pismo z podpisów w albumie.
fn pismo(rozm: f32) -> FontId {
    FontId::new(rozm, FontFamily::Name("pismo".into()))
}
fn napis(ui: &Ui, tekst: &str, rozm: f32, gruby: bool, kolor: Color32, szer: f32) -> Arc<Galley> {
    ui.painter().layout(tekst.to_owned(), czcionka(rozm, gruby), kolor, szer)
}
/// Jeden wiersz, na końcu wielokropek, gdy się nie mieści.
fn uciety(ui: &Ui, tekst: &str, rozm: f32, gruby: bool, szer: f32) -> Arc<Galley> {
    let mut j = egui::text::LayoutJob::simple_singleline(tekst.to_owned(), czcionka(rozm, gruby), TUSZ);
    j.wrap = egui::text::TextWrapping::truncate_at_width(szer);
    ui.painter().layout_job(j)
}
fn duza_litera(s: &str) -> String {
    let mut z = s.chars();
    z.next().map_or(String::new(), |p| p.to_uppercase().chain(z).collect())
}
/// Widoczne zaznaczenie przy chodzeniu klawiszem Tab.
fn obwodka(ui: &Ui, r: &Response, rect: Rect) {
    if r.has_focus() {
        ui.painter().rect_stroke(rect.expand(2.0), ROG + 2.0, Stroke::new(2.0, TUSZ), StrokeKind::Outside);
    }
}

/// Naklejka, pod nią `podpis` punktów na nazwę (0 = bez nazwy); `rysuj` dostaje: czy żyje pod kursorem i podskok.
fn miniatura(ui: &Ui, id: Id, pole: Rect, nazwa: &str, podpis: f32, wybrane: bool, rola: Role, rysuj: impl FnOnce(&Ui, bool, Skok)) -> Response {
    let calosc = pole.with_max_y(pole.bottom() + podpis);
    let r = ui.interact(calosc, id, Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
    r.widget_info(|| WidgetInfo::selected(rola, ui.is_enabled(), wybrane, nazwa));
    let c = ui.ctx();
    let t = c.time();
    let nad = r.hovered() || r.has_focus();
    let od = c.data_mut(|d| {
        let (od, bylo) = d.get_temp_mut_or(id, (-9.0, false));
        if nad && !*bylo {
            *od = t;
        }
        *bylo = nad;
        *od
    });
    if t - od < SKOK {
        c.request_repaint();
    }
    let s = if r.is_pointer_button_down_on() {
        (0.0, 1.04, 0.93)
    } else if ruch_w_stylu(ui) {
        skok((t - od) as f32)
    } else {
        (0.0, 1.0, 1.0)
    };
    if wybrane || nad {
        ui.painter().rect_filled(calosc, ROG + 2.0, if wybrane { ZOLTY } else { ui.visuals().extreme_bg_color });
    }
    rysuj(ui, nad, s);
    if podpis > 0.0 {
        // Dłuższa nazwa najpierw maleje, dopiero potem dostaje wielokropek.
        let miejsce = pole.width() - 6.0;
        let rozm = (14.5 * miejsce / napis(ui, nazwa, 14.5, wybrane, TUSZ, f32::INFINITY).size().x).clamp(12.5, 14.5);
        let g = uciety(ui, nazwa, rozm, wybrane, miejsce);
        ui.painter().galley(pos2(pole.center().x - g.size().x / 2.0, pole.bottom() + (podpis - g.size().y) / 2.0 - 1.0), g, TUSZ);
    }
    obwodka(ui, &r, calosc);
    r
}

/// Podskok: (wysokość 0..1, rozciągnięcie w poziomie i w pionie).
type Skok = (f32, f32, f32);
const SKOK: f64 = 0.4;
const LADOWANIE: f32 = 0.28;
const SKOK_PT: f32 = 26.0;
fn skok(t: f32) -> Skok {
    if !(0.0..SKOK as f32).contains(&t) {
        return (0.0, 1.0, 1.0);
    }
    let (lot, sy) = if t < 0.05 {
        (0.0, 1.0 - 0.08 * t / 0.05)
    } else if t < LADOWANIE {
        let p = (t - 0.05) / (LADOWANIE - 0.05);
        (4.0 * p * (1.0 - p), 1.04)
    } else {
        (0.0, 1.0 - 0.09 * ((t - LADOWANIE) / (SKOK as f32 - LADOWANIE) * PI).sin())
    };
    (lot, 2.0 - sy, sy)
}

/// Kwadratowe płótno zwierzaka, którego podłoga leży na wysokości `y`.
fn plotno_na(x: f32, y: f32, bok: f32) -> Rect {
    Rect::from_min_size(pos2(x - bok / 2.0, y - bok * STOPA), Vec2::splat(bok))
}
fn w_locie(a: Rect, b: Rect, e: f32) -> Rect {
    let g = easing::cubic_out(e);
    let r = Rect::from_min_max(a.min.lerp(b.min, g), a.max.lerp(b.max, g));
    r.translate(vec2(0.0, -40.0 * (e * PI).sin()))
}
fn postaw(ui: &Ui, tex: &TextureHandle, na: Rect, (lot, sx, sy): Skok) {
    let stopy = pos2(na.center().x, na.top() + na.height() * STOPA);
    let mut r = Rect::from_min_max(stopy + (na.min - stopy) * vec2(sx, sy), stopy + (na.max - stopy) * vec2(sx, sy));
    r = r.translate(vec2(0.0, -lot * SKOK_PT));
    if (lot, sx, sy) == (0.0, 1.0, 1.0) {
        // Piksel w piksel, żeby stojąca naklejka była ostra.
        let k = ui.pixels_per_point();
        r = Rect::from_min_size(((r.min.to_vec2() * k).round() / k).to_pos2(), r.size());
    }
    let calosc = Rect::from_min_max(Pos2::ZERO, pos2(1.0, 1.0));
    // Czarna kopia pod spodem to cień naklejki; im wyżej leci, tym dalej pada.
    ui.painter().image(tex.id(), r.translate(vec2(0.0, 1.5 + lot * 5.0)), calosc, Color32::from_black_alpha(34));
    ui.painter().image(tex.id(), r, calosc, Color32::WHITE);
}

fn guzik(ui: &mut Ui, tekst: &str, pelny: bool) -> Response {
    let szer = napis(ui, tekst, 15.0, pelny, TUSZ, f32::INFINITY).size().x + 28.0;
    guzik_szer(ui, tekst, pelny, szer, 40.0)
}
fn guzik_szer(ui: &mut Ui, tekst: &str, pelny: bool, szer: f32, wys: f32) -> Response {
    let g = napis(ui, tekst, if wys > 44.0 { 17.0 } else { 15.0 }, pelny, TUSZ, f32::INFINITY);
    let (rect, r) = ui.allocate_exact_size(vec2(szer, wys), Sense::click());
    r.widget_info(|| WidgetInfo::labeled(Role::Button, ui.is_enabled(), tekst));
    let r = r.on_hover_cursor(CursorIcon::PointingHand);
    let srodek = klawisz(ui, &r, rect, pelny);
    ui.painter().galley(srodek - g.size() / 2.0, g, TUSZ);
    r
}
/// Przycisk z obrazkiem i podpisem.
fn kafel(ui: &mut Ui, tex: &TextureHandle, nazwa: &str, rozm: Vec2) -> Response {
    let (rect, r) = ui.allocate_exact_size(rozm, Sense::click());
    r.widget_info(|| WidgetInfo::labeled(Role::Button, ui.is_enabled(), nazwa));
    let r = r.on_hover_cursor(CursorIcon::PointingHand);
    let s = klawisz(ui, &r, rect, false);
    let na = Rect::from_center_size(s - vec2(0.0, 9.0), Vec2::splat(38.0));
    ui.painter().image(tex.id(), na, Rect::from_min_max(Pos2::ZERO, pos2(1.0, 1.0)), BIALY);
    ui.painter().text(s + vec2(0.0, 21.0), Align2::CENTER_CENTER, nazwa, czcionka(13.0, false), TUSZ);
    r
}
fn segment(ui: &mut Ui, tekst: &str, wybrany: bool, szer: f32) -> Response {
    let g = napis(ui, tekst, 15.0, wybrany, TUSZ, f32::INFINITY);
    let (rect, r) = ui.allocate_exact_size(vec2(szer, 40.0), Sense::click());
    r.widget_info(|| WidgetInfo::selected(Role::RadioButton, ui.is_enabled(), wybrany, tekst));
    let r = r.on_hover_cursor(CursorIcon::PointingHand);
    let srodek = if wybrany {
        // Wciśnięty na stałe; pełny żółty zostaje dla głównego przycisku.
        let wcisniety = rect.with_min_y(rect.top() + KLAWISZ);
        ui.painter().rect(wcisniety, ROG, JASNY_ZOLTY, Stroke::new(2.0, TUSZ), StrokeKind::Inside);
        obwodka(ui, &r, rect);
        wcisniety.center()
    } else {
        klawisz(ui, &r, rect, false)
    };
    ui.painter().galley(srodek - g.size() / 2.0, g, TUSZ);
    r
}
/// Klawisz z grubą krawędzią, który zapada się pod palcem. Zwraca środek wierzchu.
fn klawisz(ui: &Ui, r: &Response, rect: Rect, pelny: bool) -> Pos2 {
    let n = ui.ctx().animate_bool_with_time(r.id.with("n"), r.hovered(), 0.1);
    let zwykly = ui.visuals().extreme_bg_color;
    let (lico, spod) = if pelny { (ZOLTY.lerp_to_gamma(BIALY, n * 0.3), ZOLTY_CIEN) } else { (zwykly.lerp_to_gamma(JASNY_ZOLTY, n), LINIA) };
    let w = if r.is_pointer_button_down_on() { KLAWISZ } else { 0.0 };
    ui.painter().rect_filled(rect.with_min_y(rect.top() + KLAWISZ), ROG, spod);
    let wierzch = Rect::from_min_max(rect.min + vec2(0.0, w), rect.max - vec2(0.0, KLAWISZ - w));
    ui.painter().rect_filled(wierzch, ROG, lico);
    obwodka(ui, r, rect);
    wierzch.center()
}
/// Nagłówek działu po prawej; zwraca miejsce obok niego.
fn tytul(ui: &mut Ui, tekst: &str) -> Rect {
    ui.add_space(12.0);
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 30.0), Sense::hover());
    let t = ui.painter().text(r.left_center(), Align2::LEFT_CENTER, tekst, czcionka(15.5, true), TUSZ);
    ui.add_space(2.0);
    r.with_min_x(t.right() + 14.0)
}

/// Napis do kliknięcia, wyrównany do prawej.
fn odnosnik(ui: &mut Ui, prawy_srodek: Pos2, tekst: &str) -> Response {
    let g = napis(ui, tekst, 15.0, false, TUSZ, f32::INFINITY);
    let rect = Rect::from_min_size(prawy_srodek - vec2(g.size().x, 15.0), vec2(g.size().x, 30.0));
    let r = ui.interact(rect, ui.scope_id().with(tekst), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
    r.widget_info(|| WidgetInfo::labeled(Role::Button, true, tekst));
    let lg = rect.left_center() - vec2(0.0, g.size().y / 2.0);
    if r.hovered() {
        ui.painter().hline(rect.x_range(), lg.y + g.size().y + 1.0, Stroke::new(1.0, TUSZ));
    }
    ui.painter().galley(lg, g, TUSZ);
    obwodka(ui, &r, rect);
    r
}

/// Tytuł w lewej kolumnie, treść obok.
fn grupa(ui: &mut Ui, tytul: &str, pierwsza: bool, tresc: impl FnOnce(&mut Ui)) {
    let r = ui.available_rect_before_wrap();
    if !pierwsza {
        ui.painter().hline(r.x_range(), r.top(), Stroke::new(1.0, LINIA));
        ui.add_space(16.0);
    }
    let lg = ui.cursor().min;
    ui.painter().text(lg + vec2(0.0, 5.0), Align2::LEFT_TOP, tytul, czcionka(18.0, true), TUSZ);
    ui.scope_builder(UiBuilder::new().max_rect(Rect::from_min_max(lg + vec2(122.0, 0.0), r.max)), tresc);
    ui.add_space(10.0);
}

/// Przełącznik z opisem; klika się cały napis.
fn przelacznik(ui: &mut Ui, wl: &mut bool, nazwa: &str, opis: &str, szer: f32) -> bool {
    let n = napis(ui, nazwa, 16.0, false, TUSZ, szer - 60.0);
    let o = (!opis.is_empty()).then(|| napis(ui, opis, 14.0, false, CICHY, szer - 60.0));
    let wys = n.size().y + o.as_ref().map_or(0.0, |o| o.size().y + 2.0) + 14.0;
    let (rect, r) = ui.allocate_exact_size(vec2(szer, wys.max(42.0)), Sense::click());
    let r = r.on_hover_cursor(CursorIcon::PointingHand);
    if r.clicked() {
        *wl = !*wl;
    }
    r.widget_info(|| WidgetInfo::selected(Role::Switch, ui.is_enabled(), *wl, format!("{nazwa}. {opis}")));
    let tor = Rect::from_min_size(rect.min + vec2(0.0, if o.is_some() { 6.0 } else { rect.height() / 2.0 - 13.0 }), vec2(46.0, 26.0));
    let e = ui.ctx().animate_bool_with_time_and_easing(r.id, *wl, if ruch_w_stylu(ui) { 0.2 } else { 0.0 }, easing::back_out);
    let k = e.clamp(0.0, 1.0);
    ui.painter().rect(tor, 13.0, STAL.lerp_to_gamma(ZOLTY, k), Stroke::new(if r.hovered() { 2.0 } else { 0.0 }, TUSZ), StrokeKind::Outside);
    ui.painter().circle_filled(tor.left_center() + vec2(13.0 + 20.0 * e, 0.0), 9.0, BIALY.lerp_to_gamma(TUSZ, k));
    let y = if o.is_some() { rect.top() + 5.0 } else { rect.center().y - n.size().y / 2.0 };
    let ny = n.size().y;
    ui.painter().galley(pos2(tor.right() + 14.0, y), n, TUSZ);
    if let Some(o) = o {
        ui.painter().galley(pos2(tor.right() + 14.0, y + ny + 2.0), o, CICHY);
    }
    if r.has_focus() {
        ui.painter().rect_stroke(tor.expand(3.0), 16.0, Stroke::new(2.0, TUSZ), StrokeKind::Outside);
    }
    r.clicked()
}

#[cfg(feature = "liga")]
fn drobne(ui: &mut Ui, t: &str) {
    ui.add(egui::Label::new(egui::RichText::new(t).size(13.5)).wrap());
    ui.add_space(6.0);
}
/// Przełącznik, a po prawej to samo zachowanie „na już”.
fn wiersz(ui: &mut Ui, dziala: bool, co: &mut Option<Rozkaz>, wl: &mut bool, nazwa: &str, opis: &str, teraz: &[(&str, Polecenie, usize)]) {
    let guziki: f32 = teraz.iter().map(|(n, ..)| napis(ui, n, 15.0, false, TUSZ, f32::INFINITY).size().x + 38.0).sum();
    // Wiele przycisków idzie pod opis, żeby go nie ściskać.
    let pod = guziki > ui.available_width() * 0.5;
    let mut rzad = |ui: &mut Ui| {
        for (n, p, ile) in teraz {
            if guzik(ui, n, false).clicked() {
                *co = Some((*p, *ile));
            }
        }
    };
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 10.0;
        // Pusty kontener dołożyłby odstęp i poszerzył całą grupę.
        przelacznik(ui, wl, nazwa, opis, ui.available_width() - if pod { 0.0 } else { guziki });
        if !pod && !teraz.is_empty() {
            ui.add_enabled_ui(dziala, |ui| rzad(ui));
        }
    });
    if pod {
        Frame::NONE.inner_margin(egui::Margin { left: 60, ..Default::default() }).show(ui, |ui| {
            ui.add_enabled_ui(dziala, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = vec2(10.0, 8.0);
                    rzad(ui)
                })
            });
        });
        ui.add_space(6.0);
    }
    ui.add_space(4.0);
}

/// Przełącznik z „co ile minut”; wyłączony zapisuje zero.
fn minuty(ui: &mut Ui, v: &mut u32, domyslnie: u32, kroki: &[u32], nazwa: &str, opis: &str) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        let mut wl = *v > 0;
        if przelacznik(ui, &mut wl, nazwa, opis, ui.available_width() - 176.0) {
            *v = if wl { domyslnie } else { 0 };
        }
        if wl {
            let r = ui.min_rect();
            let tu = Rect::from_min_size(pos2(r.right(), r.center().y - 20.0), vec2(176.0, 40.0));
            ui.scope_builder(UiBuilder::new().max_rect(tu), |ui| krokowo(ui, v, kroki, nazwa));
        }
    });
    ui.add_space(4.0);
}

/// Przełącznik z głośnością w procentach.
fn suwak(ui: &mut Ui, wl: &mut bool, v: &mut u32, nazwa: &str, opis: &str) {
    use egui::{CornerRadius, RichText, Slider, style};
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        przelacznik(ui, wl, nazwa, opis, ui.available_width() - 176.0);
        if !*wl {
            return;
        }
        let s = ui.style_mut();
        (s.spacing.slider_width, s.spacing.slider_rail_height, s.spacing.interact_size.y) = (122.0, 6.0, 26.0);
        s.visuals.slider_trailing_fill = true;
        s.visuals.selection.bg_fill = ZOLTY;
        s.spacing.item_spacing.x = 8.0;
        for w in [&mut s.visuals.widgets.inactive, &mut s.visuals.widgets.hovered, &mut s.visuals.widgets.active] {
            (w.bg_fill, w.fg_stroke, w.corner_radius, w.expansion) = (LINIA, Stroke::new(3.0, TUSZ), CornerRadius::same(3), 0.0);
        }
        let r = ui.add(Slider::new(v, 5..=100).step_by(5.0).show_value(false).handle_shape(style::HandleShape::Circle));
        r.widget_info(|| WidgetInfo::slider(ui.is_enabled(), *v as f64, t("Głośność")));
        obwodka(ui, &r, r.rect);
        r.on_hover_cursor(CursorIcon::PointingHand).on_hover_text(t("Głośność"));
        let ile = RichText::new(format!("{v}%")).font(czcionka(15.5, true)).color(TUSZ);
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| ui.label(ile));
    });
    ui.add_space(4.0);
}

/// Ile płatków leci; od razu widać to na ekranie.
fn ile_sniegu(ui: &mut Ui, opad: &mut usize) {
    ui.horizontal(|ui| {
        ui.add_space(60.0);
        ui.label(egui::RichText::new(t("Ile pada")).size(15.0));
    });
    ui.add_space(4.0);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 6.0;
        ui.add_space(60.0);
        let szer = ((ui.available_width() - 18.0) / 4.0).min(110.0);
        for (i, (nazwa, _)) in OPADY.iter().enumerate() {
            if segment(ui, t(nazwa), *opad == i, szer).clicked() {
                *opad = i;
            }
        }
    });
    ui.add_space(10.0);
}
/// Minus, wartość, plus.
fn krokowo(ui: &mut Ui, v: &mut u32, kroki: &[u32], nazwa: &str) {
    ui.horizontal_centered(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        let mniej = kroki.iter().rev().find(|k| **k < *v).copied();
        let wiecej = kroki.iter().find(|k| **k > *v).copied();
        let mut guzik_kroku = |ui: &mut Ui, na: Option<u32>, plus: bool| {
            let nowa = ui.add_enabled_ui(na.is_some(), |ui| {
                let (rect, r) = ui.allocate_exact_size(Vec2::splat(40.0), Sense::click());
                r.widget_info(|| WidgetInfo::labeled(Role::Button, ui.is_enabled(), format!("{nazwa}: {}", if plus { t("rzadziej") } else { t("częściej") })));
                let r = r.on_hover_cursor(CursorIcon::PointingHand);
                let s = klawisz(ui, &r, rect, false);
                ui.painter().rect_filled(Rect::from_center_size(s, vec2(14.0, 2.5)), 1.0, TUSZ);
                if plus {
                    ui.painter().rect_filled(Rect::from_center_size(s, vec2(2.5, 14.0)), 1.0, TUSZ);
                }
                r.clicked().then_some(na).flatten()
            });
            if let Some(n) = nowa.inner {
                *v = n;
            }
        };
        guzik_kroku(ui, mniej, false);
        let (rect, _) = ui.allocate_exact_size(vec2(96.0, 40.0), Sense::hover());
        guzik_kroku(ui, wiecej, true);
        let opis = if *v == 0 { t("wcale").into() } else { tf("co {1} min", &[v]) };
        ui.painter().text(rect.center(), Align2::CENTER_CENTER, opis, czcionka(15.5, true), TUSZ);
    });
}

fn pole(ui: &mut Ui, id: impl Hash, tekst: &mut String, wzor: &str, szer: f32, limit: usize, nazwa: &str) -> Response {
    let r = ui
        .add(
            egui::TextEdit::singleline(tekst)
                .id(Id::unique(("pole", skrot(id))))
                .font(czcionka(15.5, false))
                .hint_text(egui::RichText::new(wzor).font(czcionka(15.5, false)).color(CICHY))
                .frame(Frame::NONE.fill(BIALY).corner_radius(ROG).inner_margin(egui::Margin::symmetric(14, 0)))
                .align(Align2::LEFT_CENTER)
                .min_size(vec2(szer, 40.0))
                .char_limit(limit)
                .desired_width(szer),
        )
        .accessible_name(nazwa);
    let ramka = if r.has_focus() { Stroke::new(2.0, TUSZ) } else { Stroke::new(1.0, STAL) };
    ui.painter().rect_stroke(r.rect, ROG, ramka, StrokeKind::Inside);
    r
}

// ---------- Rysunki ----------
/// Naklejka na płótnie o boku `jedn` jednostek, z obwódką podaną w pikselach.
fn obrazek(px: u32, jedn: f32, obwodka: f32, f: impl FnOnce(&mut Plotno)) -> Pixmap {
    let mut pm = Pixmap::new(px.max(1), px.max(1)).unwrap();
    f(&mut Plotno::nowe(&mut pm, Transform::from_scale(px as f32 / jedn, px as f32 / jedn)));
    naklejka(&pm, obwodka)
}
fn obrazek_rzeczy(r: Rzecz, px: u32, ppp: f32) -> Pixmap {
    obrazek(px, 60.0, 1.5 * ppp, |p| {
        p.przesun(30.0, 30.0);
        rzeczy::mala(p, r, 0.4);
    })
}
fn na_egui(pm: &Pixmap) -> egui::ColorImage {
    egui::ColorImage::from_rgba_premultiplied([pm.width() as usize, pm.height() as usize], pm.data())
}
fn ikona(k: &dyn Postac) -> egui::IconData {
    let pm = obrazek(64, 190.0, 1.5, |p| {
        p.przesun(-22.0, -34.0);
        rysuj(p, k, &Poza { czas: 0.4, ..Default::default() });
    });
    let rgba = pm.pixels().iter().map(|p| p.demultiply()).flat_map(|c| [c.red(), c.green(), c.blue(), c.alpha()]).collect();
    egui::IconData { rgba, width: 64, height: 64 }
}

/// Szary manekin bez głowy do wycinania ubranek z tułowia.
struct Manekin;
impl Postac for Manekin {
    fn futro(&self) -> u32 {
        0xBFC4C9
    }
    fn ogon(&self, _: &mut Plotno, _: &Poza) {}
    fn pyszczek(&self, _: &mut Plotno, _: &Poza) {}
    fn uklad_glowy(&self, _: &Poza) -> Uklad {
        Uklad { lot: 9999.0, ..Default::default() }
    }
}
/// Miniatura ubranka: samo ubranko albo to, czym różni się ubrany manekin od gołego.
fn ubranko(m: usize, i: usize, kolor: usize, px: u32, obwodka: f32) -> Pixmap {
    let mut stroj = Stroj::default();
    stroj.zaloz(m, i, kolor);
    // Buty i rękawiczki parami, bo na manekinie noga zasłania drugą sztukę.
    if m == LAPKI || m == STOPY {
        let sztuka = if m == LAPKI { Some(But::Rekawiczka) } else { Poza { stroj, ..Default::default() }.but(TYL_B) }.unwrap();
        return obrazek(px, 78.0, obwodka, |p| {
            sztuka.rysuj(p, (50.0, 42.0), true);
            sztuka.rysuj(p, (18.0, 46.0), false);
        });
    }
    let wytnij = |skala: f32| {
        let bok = (BOK * skala).ceil() as u32;
        let [golas, mut ubrany] = [Stroj::default(), stroj].map(|stroj| {
            let mut pm = Pixmap::new(bok, bok).unwrap();
            let z = Poza { czas: 0.4, stroj, ..Default::default() };
            let mut p = Plotno::nowe(&mut pm, Transform::from_scale(skala, skala));
            if m != PLECY && m != TULOW && m != NOGI {
                p.przesun(BOK / 2.0, BOK / 2.0);
            }
            if z.stroj.w_helmie() {
                pod_szyba(&mut p, |_| ());
            }
            match m {
                TULOW | NOGI => rysuj(&mut p, &Manekin, &z),
                OCZY if z.stroj.okulary => na_oczach(&mut p, Manekin.oczy(), &z),
                _ => ubierz(&mut p, &z, m),
            }
            pm
        });
        let (mut a, mut b) = ((bok, bok), (0, 0));
        for (n, (u, g)) in ubrany.pixels_mut().iter_mut().zip(golas.pixels()).enumerate() {
            let rozne = [(u.red(), g.red()), (u.green(), g.green()), (u.blue(), g.blue()), (u.alpha(), g.alpha())].iter().any(|(x, y)| x.abs_diff(*y) > 6);
            if rozne {
                let (x, y) = (n as u32 % bok, n as u32 / bok);
                (a, b) = ((a.0.min(x), a.1.min(y)), (b.0.max(x + 1), b.1.max(y + 1)));
            } else {
                *u = tiny_skia::PremultipliedColorU8::TRANSPARENT;
            }
        }
        (ubrany, a, b)
    };
    // Najpierw mierzymy, potem rysujemy w takiej skali, żeby wypełniło miniaturę; dwa razy większe, żeby zmniejszenie wygładziło wycięte brzegi.
    let (_, a, b) = wytnij(1.0);
    let miejsce = px as f32 - 2.0 * obwodka - 2.0;
    let skala = (miejsce / (b.0 - a.0).max(1) as f32).min(miejsce * 0.84 / (b.1 - a.1).max(1) as f32);
    let (pm, a, b) = wytnij(2.0 * skala);
    let mut wynik = Pixmap::new(px, px).unwrap();
    let x = (px as f32 - (a.0 + b.0) as f32 / 2.0) / 2.0;
    let y = px as f32 * 52.0 / 60.0 - b.1 as f32 / 2.0;
    let gladko = PixmapPaint { quality: tiny_skia::FilterQuality::Bilinear, ..Default::default() };
    wynik.draw_pixmap(0, 0, pm.as_ref(), &gladko, Transform::from_row(0.5, 0.0, 0.0, 0.5, x, y), None);
    naklejka(&wynik, obwodka)
}

// ---------- Drobiazgi ----------
fn skrot(x: impl Hash) -> u64 {
    let mut h = DefaultHasher::new();
    x.hash(&mut h);
    h.finish()
}
fn plik_ustawien() -> PathBuf {
    ustawienia::folder().join(ustawienia::PLIK)
}
fn czas_pliku(p: &std::path::Path) -> Option<SystemTime> {
    std::fs::metadata(p).and_then(|m| m.modified()).ok()
}
/// Podmieniony plik, którego od sekundy nikt nie dopisuje.
fn jest_nowa_wersja(exe: &std::path::Path, stary: Option<SystemTime>) -> bool {
    let nowy = czas_pliku(exe);
    nowy.is_some() && nowy != stary && nowy.and_then(|n| n.elapsed().ok()).is_some_and(|e| e > Duration::from_secs(1))
}
fn teraz() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs())
}
/// Która jest sekunda dnia na zegarze w Windows.
fn sekunda_dnia() -> u64 {
    let t = unsafe { windows::Win32::System::SystemInformation::GetLocalTime() };
    t.wHour as u64 * 3600 + t.wMinute as u64 * 60 + t.wSecond as u64
}
/// Pole na minuty i przycisk; Enter też zaczyna odliczanie.
fn wlasny_czas(ui: &mut Ui, tekst: &mut String) -> Option<usize> {
    let r = pole(ui, "odlicz", tekst, t("Ile?"), 76.0, 5, t("Ile minut odliczyć"));
    ui.label(egui::RichText::new("min").size(15.0));
    let ile = za_ile(false, tekst, 0).map(|s| s as usize / 60);
    let enter = r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
    let klik = ui.add_enabled_ui(ile.is_some(), |ui| guzik(ui, t("Odlicz"), true).clicked()).inner;
    if enter && ile.is_none() {
        r.request_focus();
    }
    r.on_hover_text(t("Od 1 do 1440 minut"));
    let ile = ile.filter(|_| klik || enter)?;
    tekst.clear();
    Some(ile)
}

/// Małe okienko „Własny czas” pod `--minutnik`.
struct Minutnik {
    ile: String,
    ustawione: bool,
    /// Nie ma kto odliczać: zwierzaka nie ma na ekranie.
    nie_ma: bool,
}
pub fn uruchom_minutnik() {
    let (_, (x, y)) = na_srodku(obszar_roboczy());
    let u = Ustawienia::wczytaj();
    jezyk::ustaw(&u.jezyk);
    let viewport = egui::ViewportBuilder::default()
        .with_title(t("Minutnik"))
        .with_inner_size([316.0, 128.0])
        .with_resizable(false)
        .with_maximize_button(false)
        .with_minimize_button(false)
        .with_always_on_top()
        .with_active(!std::env::args().any(|a| a == "--w-tle"))
        .with_icon(ikona(postac(&u, wybrany(&u))))
        .with_position((x, y));
    let opcje = eframe::NativeOptions { viewport, ..Default::default() };
    let _ = eframe::run_native("PulPet minutnik", opcje, Box::new(move |cc| {
        styl(&cc.egui_ctx);
        if let Some(w) = cc.winit_window() {
            pomaluj_belke(u64::from(w.id()));
            // Obok kursora, bo tam przed chwilą było menu, ale zawsze w całości na jego ekranie.
            // Położenie czytamy dopiero tu: wcześniej Windows podaje je w przeskalowanych punktach.
            let mut kursor = windows::Win32::Foundation::POINT::default();
            let _ = unsafe { windows::Win32::UI::WindowsAndMessaging::GetCursorPos(&mut kursor) };
            let mut r = w.outer_size();
            // Na ekranie z innym powiększeniem okno zmieni rozmiar.
            let cel = w.available_monitors().find(|m| {
                let (p, s) = (m.position(), m.size());
                (p.x..p.x + s.width as i32).contains(&kursor.x) && (p.y..p.y + s.height as i32).contains(&kursor.y)
            });
            let skala = cel.map_or(1.0, |m| m.scale_factor() / w.scale_factor());
            (r.width, r.height) = ((r.width as f64 * skala) as u32, (r.height as f64 * skala) as u32);
            let e = crate::okna::ekrany().into_iter().find(|e| e.zawiera((kursor.x as f32, kursor.y as f32)));
            if let (Some(e), Ok(mut p)) = (e, w.outer_position()) {
                let x = (kursor.x as f32 - r.width as f32 / 2.0).clamp(e.x0, (e.x1 - r.width as f32).max(e.x0));
                let y = (kursor.y as f32 - r.height as f32 / 2.0).clamp(e.y0, (e.y1 - r.height as f32).max(e.y0));
                (p.x, p.y) = (x as i32, y as i32);
                w.set_outer_position(p);
            }
        }
        Ok(Box::new(Minutnik { ile: String::new(), ustawione: false, nie_ma: false }))
    }));
}
impl eframe::App for Minutnik {
    fn clear_color(&self, _: &egui::Visuals) -> [f32; 4] {
        TLO.to_normalized_gamma_f32()
    }
    fn ui(&mut self, ui: &mut Ui, _: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
            ctx.send_viewport_cmd(ViewportCommand::Close);
        }
        Frame::NONE.fill(TLO).inner_margin(20.0).show(ui, |ui| {
            let zly_wpis = !self.ile.is_empty() && za_ile(false, &self.ile, 0).is_none();
            let napis = if self.nie_ma { t("Najpierw wypuść zwierzaka") } else if zly_wpis { t("Wpisz od 1 do 1440 minut") } else { t("Za ile minut dać znać?") };
            ui.label(egui::RichText::new(napis).font(czcionka(17.0, true)));
            ui.add_space(12.0);
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 10.0;
                let ile = wlasny_czas(ui, &mut self.ile);
                if !std::mem::replace(&mut self.ustawione, true) {
                    ctx.memory_mut(|m| m.request_focus(Id::unique(("pole", skrot("odlicz")))));
                }
                if let Some(ile) = ile {
                    self.nie_ma = !polecenia::wyslij(Polecenie::Minutnik, ile);
                    if !self.nie_ma {
                        ctx.send_viewport_cmd(ViewportCommand::Close);
                    }
                }
            });
        });
    }
}
/// Ile sekund zostało do wpisanej chwili; None, gdy wpis nie ma sensu.
// shortcut: w noc zmiany czasu godzina wypadnie o 60 minut obok, poprawić razem z biblioteką dat.
fn za_ile(o_godzinie: bool, tekst: &str, dzis: u64) -> Option<u64> {
    let tekst = tekst.trim();
    if !o_godzinie {
        return tekst.parse().ok().filter(|m| (1..=1440).contains(m)).map(|m: u64| m * 60);
    }
    let (g, m) = tekst.split_once([':', '.']).unwrap_or((tekst, "0"));
    let (g, m): (u64, u64) = (g.parse().ok()?, m.parse().ok()?);
    let cel = (g < 24 && m < 60).then_some(g * 3600 + m * 60)?;
    Some(if cel > dzis { cel - dzis } else { cel + 86400 - dzis })
}
fn opis_czasu(kiedy: u64, teraz: u64, dzis: u64) -> String {
    let Some(za) = kiedy.checked_sub(teraz) else { return t("minęło").into() };
    let s = dzis + za;
    let godz = format!("{:02}:{:02}", s % 86400 / 3600, s % 3600 / 60);
    match s / 86400 {
        0 => godz,
        1 => tf("jutro {1}", &[&godz]),
        n => tf("za {1} dni, {2}", &[&n, &godz]),
    }
}

pub(crate) fn zima() -> bool {
    matches!(unsafe { windows::Win32::System::SystemInformation::GetLocalTime() }.wMonth, 12 | 1 | 2)
}
pub(crate) fn ruch_wylaczony() -> bool {
    use windows::Win32::UI::WindowsAndMessaging::{SPI_GETCLIENTAREAANIMATION, SystemParametersInfoW};
    let mut wl = windows::core::BOOL(1);
    let ok = unsafe { SystemParametersInfoW(SPI_GETCLIENTAREAANIMATION, 0, Some(&raw mut wl as _), Default::default()) };
    ok.is_ok() && !wl.as_bool()
}
/// Wyłączone animacje Windows = zerowy czas animacji w stylu okna.
fn ruch_w_stylu(ui: &Ui) -> bool {
    ui.style().animation_time > 0.0
}

/// Belka systemowa w kolorze okna. Windows 10 tego nie umie i zostawia zwykłą.
fn pomaluj_belke(okno: u64) {
    use windows::Win32::{Foundation::HWND, Graphics::Dwm::*};
    let bgr = |k: Color32| u32::from_le_bytes([k.r(), k.g(), k.b(), 0]);
    for (co, wartosc) in [(DWMWA_USE_IMMERSIVE_DARK_MODE, 0), (DWMWA_CAPTION_COLOR, bgr(TLO)), (DWMWA_TEXT_COLOR, bgr(TUSZ)), (DWMWA_BORDER_COLOR, bgr(LINIA))] {
        let _ = unsafe { DwmSetWindowAttribute(HWND(okno as _), co, &raw const wartosc as _, 4) };
    }
}

fn styl(ctx: &egui::Context) {
    let mut f = FontDefinitions::empty();
    let gruba = &include_bytes!("../dane/czcionki/Rubik-Bold.ttf")[..];
    // Segoe Print jest w każdym Windows; gdyby zniknęło, imię dostanie Rubika.
    let odreczne = std::fs::read(r"C:\Windows\Fonts\segoeprb.ttf").map_or(FontData::from_static(gruba), FontData::from_owned);
    for (nazwa, rodzina, dane) in [
        ("rubik", FontFamily::Proportional, FontData::from_static(include_bytes!("../dane/czcionki/Rubik-Regular.ttf"))),
        ("rubik-gruba", FontFamily::Name("gruba".into()), FontData::from_static(gruba)),
        ("pismo", FontFamily::Name("pismo".into()), odreczne),
    ] {
        f.font_data.insert(nazwa.into(), Arc::new(dane));
        f.families.insert(rodzina, vec![nazwa.into()]);
    }
    f.families.insert(FontFamily::Monospace, vec!["rubik".into()]);
    ctx.set_fonts(f);
    ctx.set_theme(egui::Theme::Light);
    ctx.all_styles_mut(|s| {
        s.visuals.override_text_color = Some(TUSZ);
        s.visuals.panel_fill = TLO;
        s.visuals.window_fill = BIALY;
        s.visuals.extreme_bg_color = BIALY;
        s.visuals.window_stroke = Stroke::new(1.0, LINIA);
        s.visuals.menu_corner_radius = ROG.into();
        s.visuals.popup_shadow = egui::Shadow { offset: [0, 4], blur: 14, spread: 0, color: Color32::from_black_alpha(40) };
        s.visuals.selection.bg_fill = ZOLTY;
        s.visuals.selection.stroke = Stroke::new(1.0, TUSZ);
        s.visuals.text_cursor.stroke = Stroke::new(2.0, TUSZ);
        s.visuals.disabled_alpha = 0.5;
        s.spacing.item_spacing.y = 0.0;
        s.spacing.menu_margin = 6.0.into();
        if ruch_wylaczony() {
            s.animation_time = 0.0;
        }
    });
}

#[cfg(test)]
mod testy {
    use super::*;

    #[test]
    fn wszystko_z_okna_jest_w_slowniku() {
        let linie: Vec<_> = include_str!("../dane/en/napisy.txt").lines().map(|l| l.split_once('\t').unwrap()).collect();
        let slownik: HashMap<_, _> = linie.iter().copied().collect();
        assert_eq!(slownik.len(), linie.len(), "powtórzony wpis");
        let mut napisy: Vec<&str> = KARTY.to_vec();
        napisy.extend(GRUPY.map(|g| g.0).into_iter().chain(OPADY.map(|o| o.0)).chain(ROZMIARY.map(|r| r.0)).chain(crate::silnik::para::SCENY));
        napisy.extend(MIEJSCA.iter().flat_map(|m| m.1.iter().map(|r| r.nazwa)));
        napisy.extend(Typ::WSZYSTKIE.map(Typ::nazwa));
        napisy.extend([-1.0, 0.0, 0.4, 1.0].map(|r| crate::relacje::wiez(r).nazwa()));
        for g in gatunki::WSZYSTKIE {
            napisy.extend([g.nazwa, g.picie.nazwa(), charakter(g.id, "").opis]);
            napisy.extend(g.zabawki.iter().map(|z| z.0.nazwa()));
            for (nr, (nazwa, k)) in g.odmiany.iter().enumerate() {
                napisy.extend([*nazwa, charakter(g.id, nazwa).opis, k.sztuczka().0, k.domek()]);
                napisy.extend(g.je(nr).iter().map(|r| r.nazwa()));
            }
        }
        // Każde t("…") i tf("…") w plikach okna.
        for plik in [include_str!("panel.rs"), include_str!("panel_zabawy.rs"), include_str!("aktualizacje.rs")] {
            let kod = plik.split("#[cfg(test)]\nmod testy").next().unwrap();
            let ile = napisy.len();
            for (i, _) in kod.match_indices("t(\"").chain(kod.match_indices("tf(\"")) {
                if !kod[..i].ends_with(|z: char| z.is_alphanumeric() || z == '_') {
                    napisy.push(kod[i..].split('"').nth(1).unwrap());
                }
            }
            assert!(napisy.len() > ile + 5);
        }
        let mut brak: Vec<_> = napisy.into_iter().filter(|n| !slownik.contains_key(n)).collect();
        (brak.sort(), brak.dedup());
        assert!(brak.is_empty(), "bez tłumaczenia: {brak:#?}");
        for (pl, en) in linie {
            let wstawki = |s: &str| (1..=9).filter(|i| s.contains(&format!("{{{i}}}"))).collect::<Vec<_>>();
            assert!(!en.is_empty() && wstawki(pl) == wstawki(en), "{pl}");
        }
    }
    #[test]
    fn okno_miesci_sie_nad_paskiem_zadan() {
        // Full HD przy 100%, 125% i 150%, na końcu pasek zadań na górze.
        for o in [[0.0, 0.0, 1920.0, 1032.0], [0.0, 0.0, 1536.0, 816.0], [0.0, 0.0, 1280.0, 672.0], [0.0, 48.0, 1920.0, 1080.0]] {
            let ((szer, wys), (x, y)) = na_srodku(o);
            assert!(x >= o[0] && y >= o[1] && x + szer <= o[2] && y + 34.0 + wys <= o[3], "{o:?}");
        }
        assert_eq!(na_srodku([0.0, 0.0, 1920.0, 1032.0]).0, (1200.0, 920.0));
    }
    #[test]
    fn czas_przypomnienia() {
        let poludnie = 12 * 3600;
        assert_eq!(za_ile(false, " 15 ", poludnie), Some(900));
        assert_eq!(za_ile(false, "0", poludnie), None);
        assert_eq!(za_ile(true, "14:30", poludnie), Some(9000));
        assert_eq!(za_ile(true, "7", poludnie), Some(19 * 3600));
        assert_eq!(za_ile(true, "12.00", poludnie), Some(86400));
        assert_eq!(za_ile(true, "25:00", poludnie), None);
        assert_eq!(za_ile(true, "14:", poludnie), None);
        assert_eq!(opis_czasu(1000 + 9000, 1000, poludnie), "14:30");
        assert_eq!(opis_czasu(1000 + 19 * 3600, 1000, poludnie), "jutro 07:00");
        assert_eq!(opis_czasu(999, 1000, poludnie), "minęło");
        jezyk::ustaw("en");
        assert_eq!(opis_czasu(1000 + 19 * 3600, 1000, poludnie), "tomorrow 07:00");
    }

    #[test]
    fn kazdy_zwierzak_ma_grupe() {
        let mut a: Vec<_> = GRUPY.iter().flat_map(|g| g.1.iter().copied()).collect();
        let mut b: Vec<_> = gatunki::WSZYSTKIE.iter().map(|g| g.id).collect();
        (a.sort(), b.sort());
        assert_eq!(a, b);
    }

    #[test]
    fn kazde_ubranko_ma_miniature() {
        for (m, (_, rzeczy)) in MIEJSCA.iter().enumerate() {
            for (i, rzecz) in rzeczy.iter().enumerate() {
                let pm = ubranko(m, i, 0, 80, 2.0);
                let pelne = pm.pixels().iter().filter(|p| p.alpha() > 200).count();
                assert!(pelne > 600, "{} zajmuje tylko {pelne} pikseli", rzecz.nazwa);
            }
        }
    }
}

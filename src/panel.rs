//! Okno wyboru zwierzaka i ustawień.
//!
//! Ciemna zieleń, kremowy tekst, proste rogi i cienkie ramki; kolor wnoszą tylko zwierzaki.
//! Kremowe wypełnienie oznacza wybrane albo najważniejsze, gruba ramka: to jest teraz na ekranie.
use crate::{
    aktualizacje::{self, WERSJA},
    charakter::charakter,
    autostart,
    gatunki::{self, Gatunek},
    plotno::*,
    polecenia::{self, Polecenie},
    rzeczy::{self, Rzecz},
    szkielet::*,
    ubranka::*,
    ustawienia::{self, Przypomnienie, ROZMIARY, Ustawienia},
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

const TLO: Color32 = Color32::from_rgb(0x0F, 0x35, 0x2E);
const POLE: Color32 = Color32::from_rgb(0x09, 0x26, 0x20);
const POLE_NAD: Color32 = Color32::from_rgb(0x17, 0x4A, 0x40);
const KREM: Color32 = Color32::from_rgb(0xFC, 0xF1, 0xE1);
const CICHY: Color32 = Color32::from_rgb(0xAB, 0xB3, 0xA5);
const LINIA: Color32 = Color32::from_rgb(0x6F, 0x84, 0x79);

const KARTY: [&str; 5] = ["Zwierzaki", "Ubranka", "Zabawy", "Zachowanie", "Pomocnik"];
/// Gdzie na karcie leży pierwsza rzecz z każdego miejsca ciała (kolumna, rząd); dalsze idą w prawo i zawijają się.
const SZAFA: [(usize, usize); 8] = [(0, 0), (0, 2), (4, 2), (0, 3), (4, 3), (4, 1), (5, 1), (6, 1)];
fn w_szafie(m: usize, i: usize) -> (usize, usize) {
    let (k, w) = SZAFA[m];
    ((k + i) % 7, w + (k + i) / 7)
}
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
const MARGINES: f32 = 44.0;
const PODGLAD: f32 = 136.0;
/// Wysokość nagłówka z zakładkami.
const GORA: f32 = 224.0;
/// Czas przelotu zwierzaka z siatki do nagłówka.
const PRZELOT: f64 = 0.28;
/// Podłoga na płótnie zwierzaka (z obwódką) jako część boku.
const STOPA: f32 = 212.0 / BOK;

pub fn uruchom() {
    if let Err(e) = eframe::run_native("Zwierzak", opcje(), Box::new(|cc| Ok(Box::new(Okno::nowe(cc, Lacze::PRAWDZIWE))))) {
        use windows::Win32::UI::WindowsAndMessaging::{MB_ICONERROR, MessageBoxW};
        let tekst = windows::core::HSTRING::from(format!("Nie udało się otworzyć okna: {e}"));
        unsafe { MessageBoxW(None, &tekst, windows::core::w!("Zwierzak"), MB_ICONERROR) };
    }
}

/// Liczba stojąca `ktora` miejsc za przełącznikiem `nazwa`.
fn arg(nazwa: &str, ktora: usize) -> Option<f32> {
    let a: Vec<String> = std::env::args().collect();
    a.get(a.iter().position(|x| x == nazwa)? + ktora)?.parse().ok()
}

pub fn opcje() -> eframe::NativeOptions {
    let rozmiar = arg("--rozmiar", 1).zip(arg("--rozmiar", 2)).unwrap_or((980.0, 900.0));
    let poz = arg("--poz", 1).zip(arg("--poz", 2));
    let u = Ustawienia::wczytaj();
    let mut viewport = egui::ViewportBuilder::default()
        .with_title("Zwierzak")
        .with_inner_size(rozmiar)
        .with_min_inner_size([860.0, 600.0])
        .with_maximize_button(false)
        .with_icon(ikona(postac(&u, wybrany(&u))))
        .with_active(!std::env::args().any(|a| a == "--w-tle"));
    if let Some(p) = poz {
        viewport = viewport.with_position(p);
    }
    eframe::NativeOptions { viewport, centered: poz.is_none(), ..Default::default() }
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
    unsafe { FindWindowW(w!("Window Class"), w!("Zwierzak")) }.is_ok_and(|h| unsafe {
        let _ = ShowWindow(h, SW_RESTORE);
        let _ = SetForegroundWindow(h);
        true
    })
}

fn postac(u: &Ustawienia, g: &'static Gatunek) -> &'static dyn Postac {
    g.odmiany[odmiana(u, g)].1
}

/// Połączenie ze zwierzakiem; próby podstawiają własne, żeby nie ruszać pulpitu.
pub struct Lacze {
    pub dziala: fn() -> bool,
    pub wyslij: fn(Polecenie, usize) -> bool,
}
impl Lacze {
    const PRAWDZIWE: Lacze = Lacze { dziala: polecenia::zwierzak_dziala, wyslij: polecenia::wyslij };
}

type Rozkaz = (Polecenie, usize);

pub struct Okno {
    lacze: Lacze,
    pub karta: usize,
    /// Wybrana grupa z `GRUPY`; None to wszystkie.
    grupa: Option<usize>,
    pokaz_wybranego: bool,
    pub u: Ustawienia,
    zapisane: Ustawienia,
    plik_czas: Option<SystemTime>,
    exe: PathBuf,
    exe_czas: Option<SystemTime>,
    stan_czas: Option<SystemTime>,
    pub stan: zabawy::Stan,
    sprawdzono: Instant,
    dziala: bool,
    wypuszczono: Option<Instant>,
    komunikat: Option<(String, f64)>,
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
    radosc_do: f64,
    zuje_do: f64,
    mrugnie: f64,
    przelot: Option<(Rect, f64)>,
    kasek: Option<(TextureHandle, Rect, f64)>,
    /// Strój z rzeczą, nad którą jest kursor; widać go tylko na podglądzie.
    przymiarka: Option<Stroj>,
    /// Rzecz właśnie zdjęta kliknięciem: nie przymierza się, dopóki kursor z niej nie zjedzie.
    zdjeta: Option<(usize, usize)>,

    nowe_tekst: String,
    nowe_kiedy: [String; 2],
    nowe_o_godzinie: bool,
}

impl Okno {
    pub fn nowe(cc: &eframe::CreationContext, lacze: Lacze) -> Self {
        styl(&cc.egui_ctx);
        if let Some(w) = cc.winit_window() {
            pomaluj_belke(u64::from(w.id()));
        }
        let u = Ustawienia::wczytaj();
        let exe = std::env::current_exe().unwrap_or_default();
        Okno {
            karta: arg("--karta", 1).map_or(0, |k| (k as usize).min(KARTY.len() - 1)),
            grupa: None,
            pokaz_wybranego: true,
            zapisane: u.clone(),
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
            autostart: autostart::mozliwy().then(autostart::wlaczony),
            aktualizacja: Default::default(),
            bez_ruchu: ruch_wylaczony(),
            tekstury: HashMap::new(),
            duzy: None,
            duzy_klucz: 0,
            duzy_kiedy: 0.0,
            poza: Poza::default(),
            skok_od: -9.0,
            radosc_do: 0.0,
            zuje_do: 0.0,
            mrugnie: 2.0,
            przelot: None,
            kasek: None,
            przymiarka: None,
            zdjeta: None,
            nowe_tekst: String::new(),
            nowe_kiedy: ["15".into(), String::new()],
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
        if czas != self.plik_czas && self.u == self.zapisane {
            self.plik_czas = czas;
            self.u = Ustawienia::wczytaj();
            self.zapisane = self.u.clone();
        }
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

        let ramka = Rect::from_min_size(okno.min + vec2(MARGINES, 24.0), Vec2::splat(PODGLAD));
        ui.painter().rect_filled(ramka, 0.0, POLE);
        self.naglowek(ui, Rect::from_min_max(pos2(ramka.right() + 22.0, ramka.top()), pos2(okno.right() - MARGINES, ramka.bottom())));
        self.zakladki(ui, Rect::from_min_max(pos2(ramka.left(), okno.top() + 182.0), pos2(okno.right() - MARGINES, okno.top() + GORA)));
        // Pasek przewijania mieści się w prawym marginesie.
        let tresc = Rect::from_min_max(pos2(ramka.left() - 8.0, okno.top() + GORA), pos2(okno.right() - 8.0, okno.bottom()));
        if self.karta == 0 {
            self.karta_zwierzaki(ui, tresc);
        } else {
            ui.scope_builder(UiBuilder::new().max_rect(tresc), |ui| {
            egui::ScrollArea::vertical().id_salt(self.karta).auto_shrink(false).show(ui, |ui| {
                Frame::NONE.inner_margin(egui::Margin { left: 8, right: MARGINES as i8 - 8, top: 22, bottom: 24 }).show(ui, |ui| match self.karta {
                    1 => self.karta_ubranka(ui, tresc.height() - 46.0),
                    2 => self.karta_zabawy(ui, tresc.height() - 46.0),
                    3 => self.karta_zachowanie(ui),
                    _ => self.karta_pomocnik(ui),
                });
            });
            });
        }
        self.duzy_zwierzak(ui, ramka, aktywne);

        // Jedno miejsce zapisu: po puszczeniu myszy i po wyjściu z pola tekstowego.
        if self.u != self.zapisane && !ctx.input(|i| i.pointer.any_down()) && !ctx.text_edit_focused() {
            self.zapisz(t);
        }
        if self.przelot.is_some() || self.kasek.is_some() || t - self.skok_od < SKOK {
            ctx.request_repaint();
        } else if aktywne || self.poza.sen < 1.0 {
            ctx.request_repaint_after(Duration::from_millis(33));
        }
    }

    fn on_exit(&mut self, _: Option<&eframe::glow::Context>) {
        if self.u != self.zapisane {
            self.zapisz(0.0);
        }
    }
}

// ---------- Zachowanie okna ----------
impl Okno {
    fn zapisz(&mut self, t: f64) {
        self.u.imie = self.u.imie.trim().to_owned();
        self.zapisane = self.u.clone();
        if let Err(e) = self.u.zapisz() {
            self.powiedz(t, format!("Nie udało się zapisać: {e}"));
        }
        self.plik_czas = czas_pliku(&plik_ustawien());
        self.dziala = (self.lacze.wyslij)(Polecenie::Przeladuj, 0);
    }

    fn kaz(&mut self, t: f64, (p, ile): Rozkaz) {
        self.dziala = (self.lacze.wyslij)(p, ile);
        if self.dziala {
            self.ucieszy_sie(t);
        }
    }

    fn powiedz(&mut self, t: f64, co: String) {
        self.komunikat = Some((co, t + 6.0));
    }

    fn ucieszy_sie(&mut self, t: f64) {
        self.radosc_do = t + 1.3;
        if !self.bez_ruchu {
            self.skok_od = t;
        }
    }

    fn wypusc(&mut self, t: f64) {
        match Command::new(&self.exe).arg("--zwierzak").spawn() {
            Ok(_) => {
                self.wypuszczono = Some(Instant::now());
                self.ucieszy_sie(t);
            }
            Err(e) => self.powiedz(t, format!("Nie udało się uruchomić: {e}")),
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
        if self.u.gatunek != g.id {
            self.u.gatunek = g.id.into();
            self.u.imie.clear();
        }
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

// ---------- Nagłówek ----------
impl Okno {
    fn naglowek(&mut self, ui: &mut Ui, r: Rect) {
        let t = ui.ctx().time();
        let g = wybrany(&self.u);
        if self.dziala && odnosnik(ui, r.right_top() + vec2(0.0, 12.0), "Wyłącz zwierzaka").clicked() {
            (self.lacze.wyslij)(Polecenie::Zakoncz, 0);
            self.dziala = false;
        }

        self.serduszka(ui, r.right_top() + vec2(-133.0, 34.0), 12.0);

        // Długie imię maleje, aż zmieści się obok „Wyłącz zwierzaka”.
        let miejsce = Rect::from_min_size(r.min - vec2(0.0, 6.0), vec2(r.width() - 150.0, 58.0));
        let pokazane = if self.u.imie.is_empty() { g.nazwa } else { &self.u.imie };
        let szer_50 = ui.painter().layout_no_wrap(pokazane.to_owned(), szeryf(50.0), KREM).size().x;
        let rozm = (50.0 * (miejsce.width() - 6.0) / szer_50).clamp(20.0, 50.0).floor();
        let id = Id::unique("imie");
        let pole = egui::TextEdit::singleline(&mut self.u.imie)
            .id(id)
            .font(szeryf(rozm))
            .frame(Frame::NONE)
            .margin(0.0)
            .char_limit(30)
            .align(Align2::LEFT_BOTTOM)
            .min_size(miejsce.size())
            .desired_width(miejsce.width());
        let p = ui.put(miejsce, pole).accessible_name("Imię zwierzaka");
        if self.u.imie.is_empty() {
            let kolor = if p.has_focus() { LINIA } else { KREM };
            ui.painter().text(miejsce.left_bottom(), Align2::LEFT_BOTTOM, g.nazwa, szeryf(rozm), kolor);
        }
        if p.has_focus() || p.hovered() {
            let kolor = if p.has_focus() { KREM } else { LINIA };
            ui.painter().hline(r.left()..=r.left() + (szer_50 * rozm / 50.0).max(40.0), miejsce.bottom() + 2.0, Stroke::new(1.5, kolor));
        }

        if self.komunikat.as_ref().is_some_and(|k| k.1 < t) {
            self.komunikat = None;
        }
        let k = postac(&self.u, g);
        let zycie = format!("{}  ·  mieszka: {}", charakter(g.id, g.odmiany[odmiana(&self.u, g)].0).opis, k.domek());
        let (opis, kolor) = match &self.komunikat {
            Some((k, _)) => (k.clone(), KREM),
            None if p.has_focus() => ("Enter zapisuje imię".into(), CICHY),
            None if p.hovered() => ("Kliknij, żeby nadać imię".into(), KREM),
            None if self.u.imie.is_empty() => (zycie, CICHY),
            None => (format!("{}  ·  {zycie}", g.nazwa), CICHY),
        };
        let opis = napis(ui, &opis, 15.0, false, kolor, r.width());
        ui.painter().galley(pos2(r.left(), miejsce.bottom() + 9.0), opis, kolor);

        let rzad = Rect::from_min_max(pos2(r.left(), r.bottom() - 42.0), r.max);
        let mut ui = ui.new_child(UiBuilder::new().max_rect(rzad).layout(Layout::left_to_right(Align::Center)));
        ui.spacing_mut().item_spacing.x = 10.0;
        if self.dziala {
            self.przyciski_akcji(&mut ui, g, t);
        } else if self.wypuszczono.is_some() {
            ui.add_enabled_ui(false, |ui| guzik(ui, "Już biegnie…", true));
        } else {
            if guzik(&mut ui, "Wypuść na ekran", true).clicked() {
                self.wypusc(t);
            }
            ui.add_space(6.0);
            ui.label(egui::RichText::new("Teraz czeka tutaj, na ekranie nikogo nie ma.").size(15.0).color(CICHY));
        }
    }

    fn przyciski_akcji(&mut self, ui: &mut Ui, g: &'static Gatunek, t: f64) {
        self.wybor(ui, "Nakarm", true, g.jedzenie.iter().copied(), Polecenie::Nakarm);
        self.wybor(ui, "Napój", false, [g.picie].into_iter(), Polecenie::Napoj);
        self.wybor(ui, "Zabawka", false, g.zabawki.iter().map(|z| z.0), Polecenie::Zabawka);
        if guzik(ui, "Sztuczka", false).on_hover_text(postac(&self.u, g).sztuczka().0).clicked() {
            self.kaz(t, (Polecenie::Sztuczka, 0));
        }
        if guzik(ui, "Powiedz coś", false).on_hover_text("Żart albo ciekawostka").clicked() {
            self.kaz(t, (if fastrand::bool() { Polecenie::Zart } else { Polecenie::Ciekawostka }, 0));
        }
    }

    /// Jedna rzecz działa od razu, kilka rozwija listę z obrazkami.
    fn wybor(&mut self, ui: &mut Ui, nazwa: &str, pelny: bool, rzeczy: impl ExactSizeIterator<Item = Rzecz>, p: Polecenie) {
        let (ctx, ppp) = (ui.ctx().clone(), ui.pixels_per_point());
        let t = ctx.time();
        let kilka = rzeczy.len() > 1;
        let rzeczy: Vec<Rzecz> = rzeczy.collect();
        let r = guzik(ui, &format!("{nazwa}{}", if kilka { "    " } else { "" }), pelny);
        r.widget_info(|| WidgetInfo::labeled(Role::Button, true, nazwa));
        let px = (44.0 * ppp).round() as u32;
        let mut wybrana = None;
        if kilka {
            let (c, k) = (pos2(r.rect.right() - 20.0, r.rect.center().y), if pelny { TLO } else { KREM });
            let trojkat = vec![c + vec2(-5.0, -3.0), c + vec2(5.0, -3.0), c + vec2(0.0, 3.5)];
            ui.painter().add(egui::Shape::convex_polygon(trojkat, k, Stroke::NONE));
            egui::Popup::menu(&r).gap(6.0).show(|ui| {
                for (i, rzecz) in rzeczy.iter().enumerate() {
                    let n = napis(ui, &duza_litera(rzecz.nazwa()), 15.5, false, KREM, f32::INFINITY);
                    let (rect, w) = ui.allocate_exact_size(vec2(210.0, 52.0), Sense::click());
                    w.widget_info(|| WidgetInfo::labeled(Role::MenuItem, true, rzecz.nazwa()));
                    if w.hovered() || w.has_focus() {
                        ui.painter().rect_filled(rect, 0.0, POLE_NAD);
                    }
                    let tex = self.tekstura(ui.ctx(), ("rzecz", *rzecz as u8), 0, px, || obrazek_rzeczy(*rzecz, px, ppp));
                    let na = Rect::from_center_size(rect.left_center() + vec2(34.0, 0.0), Vec2::splat(44.0));
                    postaw(ui, &tex, na, (0.0, 1.0, 1.0));
                    ui.painter().galley(rect.left_center() + vec2(68.0, -n.size().y / 2.0), n, KREM);
                    if w.on_hover_cursor(CursorIcon::PointingHand).clicked() {
                        wybrana = Some((i, na));
                    }
                }
            });
        } else if r.clicked() {
            wybrana = Some((0, Rect::from_center_size(r.rect.center(), Vec2::splat(44.0))));
        }
        if let Some((i, skad)) = wybrana {
            self.kaz(t, (p, i));
            // Jedzenie i picie leci do pyszczka.
            if self.dziala && p != Polecenie::Zabawka && !self.bez_ruchu {
                let tex = self.tekstura(&ctx, ("rzecz", rzeczy[i] as u8), 0, px, || obrazek_rzeczy(rzeczy[i], px, ppp));
                self.kasek = Some((tex, skad, t));
            }
        }
    }

    fn zakladki(&mut self, ui: &mut Ui, r: Rect) {
        ui.painter().hline(r.x_range(), r.bottom() - 0.5, Stroke::new(1.0, LINIA));
        let c = ui.ctx().clone();
        let mut x = r.left();
        for (i, nazwa) in KARTY.iter().enumerate() {
            let teraz = i == self.karta;
            // Miejsce liczone zawsze dla pogrubienia, żeby zakładki nie skakały.
            let szer = napis(ui, nazwa, 17.0, true, KREM, f32::INFINITY).size().x;
            let pole = Rect::from_min_max(pos2(x, r.top()), pos2(x + szer, r.bottom()));
            x += szer + 36.0;
            let w = ui.interact(pole.expand2(vec2(12.0, 0.0)), Id::unique(("karta", i)), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
            w.widget_info(|| WidgetInfo::selected(Role::Tab, true, teraz, nazwa));
            ui.painter().text(pole.left_center() - vec2(0.0, 2.0), Align2::LEFT_CENTER, nazwa, czcionka(17.0, teraz), if teraz || w.hovered() { KREM } else { CICHY });
            obwodka(ui, &w, pole);
            if w.clicked() {
                self.karta = i;
            }
            if teraz {
                let czas = if self.bez_ruchu { 0.0 } else { 0.16 };
                let a = c.animate_value_with_time(Id::unique("zl"), pole.left(), czas);
                let b = c.animate_value_with_time(Id::unique("zp"), pole.right(), czas);
                ui.painter().hline(a..=b, r.bottom() - 1.5, Stroke::new(3.0, KREM));
            }
        }
        ui.painter().text(r.right_center() - vec2(0.0, 2.0), Align2::RIGHT_CENTER, format!("wersja {WERSJA}"), czcionka(14.0, false), CICHY);
    }

    fn duzy_zwierzak(&mut self, ui: &mut Ui, ramka: Rect, aktywne: bool) {
        let ctx = ui.ctx().clone();
        let (t, ppp) = (ctx.time(), ctx.pixels_per_point());
        let g = wybrany(&self.u);
        // Trochę większy od ramki: czapka i uszy wystają górą.
        let px = (PODGLAD * 1.24 * ppp).round();
        let cel = plotno_na(ramka.center().x - 1.0, ramka.bottom() - 9.0, px / ppp);

        let r = ui.interact(ramka, Id::unique("duzy"), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
        r.widget_info(|| WidgetInfo::labeled(Role::Button, true, format!("Pogłaszcz: {}", g.nazwa)));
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
    /// Filtr i siatka przewijają się osobno: odmiany i ustawienia wybranego zwierzaka są cały czas pod ręką.
    fn karta_zwierzaki(&mut self, ui: &mut Ui, tresc: Rect) {
        const KOLUMNY: usize = 7;
        const ODSTEP: f32 = 14.0;
        const PODPIS: f32 = 36.0;
        // Bez autostartu dochodzą dwa wiersze wyjaśnienia.
        let ustawienia = if self.autostart.is_some() { 84.0 } else { 112.0 };
        let r = Rect::from_min_max(tresc.min + vec2(8.0, 0.0), tresc.max - vec2(MARGINES - 8.0, 0.0));
        let (stopka, siatka) = (r.with_min_y(r.bottom() - ustawienia - 112.0), Rect::from_min_max(pos2(tresc.left(), r.top() + 48.0), pos2(tresc.right(), r.bottom() - ustawienia - 124.0)));
        let ctx = ui.ctx().clone();
        let (t, ppp, szer) = (ctx.time(), ctx.pixels_per_point(), r.width());
        self.filtr(ui, r.with_max_y(r.top() + 48.0));

        let teraz = wybrany(&self.u).id;
        let kom = vec2(
            (szer - ODSTEP * (KOLUMNY - 1) as f32) / KOLUMNY as f32,
            // Ucięty trzeci rząd podpowiada, że lista się przewija.
            (siatka.height() / 2.45 - PODPIS).clamp(92.0, 140.0).floor(),
        );
        // Skok co 4 punkty: przy rozciąganiu okna nie rysujemy wszystkich od nowa w każdej klatce.
        let bok = ((kom.y * 1.24).min(kom.x * 1.2) / 4.0).round() * 4.0;
        let px = (bok * ppp).round() as u32;
        let ids = GRUPY.iter().enumerate().filter(|(i, _)| self.grupa.is_none_or(|g| g == *i)).flat_map(|(_, g)| g.1);
        let widoczne: Vec<&'static Gatunek> = ids.filter_map(|id| gatunki::gotowe().find(|g| g.id == *id)).collect();
        ui.scope_builder(UiBuilder::new().max_rect(siatka), |ui| {
            egui::ScrollArea::vertical().id_salt(("siatka", self.grupa)).auto_shrink(false).show(ui, |ui| {
                let lg = ui.cursor().min + vec2(8.0, 14.0);
                for (i, g) in widoczne.iter().enumerate() {
                    let pole = Rect::from_min_size(lg + vec2((i % KOLUMNY) as f32 * (kom.x + ODSTEP), (i / KOLUMNY) as f32 * (kom.y + PODPIS)), kom);
                    if self.pokaz_wybranego && g.id == teraz {
                        ui.scroll_to_rect(pole.expand(PODPIS), Some(Align::Center));
                    }
                    if !ui.is_rect_visible(pole.expand(PODPIS)) {
                        // Poza widokiem zostaje samo miejsce, dostępne z klawiatury.
                        ui.interact(pole, Id::unique(("gatunek", g.id)), Sense::click()).widget_info(|| WidgetInfo::selected(Role::RadioButton, true, g.id == teraz, g.nazwa));
                        continue;
                    }
                    let na = plotno_na(pole.center().x, pole.bottom() - 6.0, bok);
                    let (nr, k) = (odmiana(&self.u, g), postac(&self.u, g));
                    let r = miniatura(ui, Id::unique(("gatunek", g.id)), pole, g.nazwa, g.id == teraz, Role::RadioButton, |ui, nad, skok| {
                        let tex = self.maly_zwierzak(&ctx, ("gatunek", g.id), nr, k, (nad, g.id == teraz), px);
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
                ui.allocate_space(vec2(szer, 14.0 + widoczne.len().div_ceil(KOLUMNY) as f32 * (kom.y + PODPIS)));
            });
        });
        self.pokaz_wybranego = false;
        ui.painter().hline(r.x_range(), siatka.bottom(), Stroke::new(1.0, POLE_NAD));
        self.rzad_odmian(ui, stopka, kom.x + ODSTEP);
        ui.scope_builder(UiBuilder::new().max_rect(stopka.with_min_y(stopka.top() + 106.0)), |ui| self.rzad_ustawien(ui, t));
    }

    /// Skąd zwierzak pochodzi; jedno kliknięcie skraca listę do jednej, dwóch linijek.
    fn filtr(&mut self, ui: &mut Ui, r: Rect) {
        let mut x = r.left();
        for i in std::iter::once(None).chain((0..GRUPY.len()).map(Some)) {
            let nazwa = i.map_or("Wszystkie", |i| GRUPY[i].0);
            let teraz = i == self.grupa;
            let szer = napis(ui, nazwa, 15.0, true, KREM, f32::INFINITY).size().x;
            let pole = Rect::from_min_size(pos2(x, r.top() + 12.0), vec2(szer, 28.0));
            x += szer + 26.0;
            let w = ui.interact(pole.expand2(vec2(10.0, 6.0)), Id::unique(("grupa", i)), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
            w.widget_info(|| WidgetInfo::selected(Role::RadioButton, true, teraz, nazwa));
            ui.painter().text(pole.left_center(), Align2::LEFT_CENTER, nazwa, czcionka(15.0, teraz), if teraz || w.hovered() { KREM } else { CICHY });
            obwodka(ui, &w, pole);
            if w.clicked() {
                self.grupa = i;
            }
        }
    }

    /// Rasy i kolory wybranego gatunku: nazwa w pierwszej kolumnie siatki, obok miniatury.
    fn rzad_odmian(&mut self, ui: &mut Ui, r: Rect, kolumna: f32) {
        const ODSTEP: f32 = 12.0;
        let g = wybrany(&self.u);
        if g.odmiany.len() < 2 {
            return;
        }
        let (ctx, ppp) = (ui.ctx().clone(), ui.pixels_per_point());
        let teraz = odmiana(&self.u, g);
        let mut pokazana = teraz;
        let miejsc = g.odmiany.len().max(7) as f32;
        let kom = vec2((r.width() - kolumna - ODSTEP * (miejsc - 1.0)) / miejsc, 62.0);
        let bok = 76.0;
        let px = (bok * ppp).round() as u32;
        for (nr, (nazwa, k)) in g.odmiany.iter().enumerate() {
            let pole = Rect::from_min_size(r.min + vec2(kolumna + nr as f32 * (kom.x + ODSTEP), 0.0), kom);
            let na = plotno_na(pole.center().x, pole.bottom() - 5.0, bok);
            let w = miniatura(ui, Id::unique(("odmiana", g.id, nr)), pole, nazwa, nr == teraz, Role::RadioButton, |ui, nad, skok| {
                let tex = self.maly_zwierzak(&ctx, ("odmiana", nr), g.id, *k, (nad, nr == teraz), px);
                postaw(ui, &tex, na, skok);
            });
            if w.hovered() || w.has_focus() {
                pokazana = nr;
            }
            if w.clicked() && nr != teraz {
                self.wybierz(&ctx, g, nr, na);
            }
        }
        // Pełna nazwa, bo pod miniaturą długa się nie mieści.
        ui.painter().text(r.min + vec2(0.0, 4.0), Align2::LEFT_TOP, "Odmiana", czcionka(14.5, false), CICHY);
        let nazwa = napis(ui, g.odmiany[pokazana].0, 14.5, true, KREM, kolumna - 6.0);
        ui.painter().galley(r.min + vec2(0.0, 26.0), nazwa, KREM);
    }

    /// Najechany się cieszy, wybrany oddycha i macha ogonem, reszta stoi, żeby nie obciążać procesora.
    fn maly_zwierzak(&mut self, ctx: &egui::Context, klucz: impl Hash, wariant: impl Hash, k: &dyn Postac, (nad, wybrany): (bool, bool), px: u32) -> TextureHandle {
        let zywy = !self.bez_ruchu && (nad || (wybrany && ctx.input(|i| i.focused || i.pointer.has_pointer())));
        let t = ctx.time();
        let klatka = if zywy { (t * 30.0) as u64 } else { 0 };
        let z = Poza { czas: if zywy { t as f32 } else { 0.4 }, patrz: (-0.2, 0.1), radosc: (zywy && nad) as u8 as f32, ..Default::default() };
        self.tekstura(ctx, klucz, (wariant, klatka, nad), px, || obrazek(px, BOK, 1.8 * ctx.pixels_per_point(), |p| rysuj(p, k, &z)))
    }

    fn rzad_ustawien(&mut self, ui: &mut Ui, t: f64) {
        let kolumna = |ui: &mut Ui, tytul: &str, szer: f32, tresc: &mut dyn FnMut(&mut Ui)| {
            ui.allocate_ui_with_layout(vec2(szer, 70.0), Layout::top_down(Align::LEFT), |ui| {
                ui.set_width(szer);
                ui.label(egui::RichText::new(tytul).size(14.5).color(CICHY));
                ui.add_space(9.0);
                tresc(ui);
            });
        };
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            let odstep = ((ui.available_width() - 255.0 - 238.0 - 256.0) / 2.0).max(8.0);
            kolumna(ui, "Rozmiar", 255.0, &mut |ui| {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 0.0;
                    for (nazwa, ile) in ROZMIARY {
                        if segment(ui, nazwa, self.u.rozmiar == ile, 85.0).clicked() {
                            self.u.rozmiar = ile;
                        }
                    }
                });
            });
            ui.add_space(odstep);
            kolumna(ui, "Zagaduje", 238.0, &mut |ui| {
                krokowo(ui, &mut self.u.gadanie_min, &[0, 1, 2, 3, 4, 5, 10, 15, 20, 30, 45, 60], "Jak często mówi");
            });
            ui.add_space(odstep);
            kolumna(ui, "Start", 256.0, &mut |ui| {
                let mut wl = self.autostart == Some(true);
                let zmiana = ui.add_enabled_ui(self.autostart.is_some(), |ui| przelacznik(ui, &mut wl, "Uruchamiaj z Windowsem", "", 256.0)).inner;
                if zmiana {
                    if let Err(e) = autostart::ustaw(wl) {
                        self.powiedz(t, format!("Windows nie pozwolił tego zmienić: {}", e.message()));
                    }
                    self.autostart = Some(autostart::wlaczony());
                }
                if self.autostart.is_none() {
                    ui.label(egui::RichText::new("Otwórz program dwuklikiem z folderu, żeby to włączyć").size(13.0).color(CICHY));
                }
            });
        });
    }

    fn karta_ubranka(&mut self, ui: &mut Ui, wys: f32) {
        const ODSTEP: f32 = 14.0;
        const TYTUL: f32 = 30.0;
        const RZEDY: f32 = 4.0;
        let ctx = ui.ctx().clone();
        let (t, ppp) = (ctx.time(), ctx.pixels_per_point());
        let (lg, szer) = (ui.cursor().min, ui.available_width());
        let kom = vec2((szer - 6.0 * ODSTEP) / 7.0, ((wys - 50.0) / RZEDY - TYTUL - 32.0).clamp(82.0, 150.0).floor());
        let rzad = kom.y + TYTUL + 32.0;
        // Z boku zostaje miejsce na próbki kolorów.
        let bok = ((kom.y * 0.9).min(kom.x - 34.0) / 4.0).round() * 4.0;
        let px = (bok * ppp).round() as u32;
        for (m, (tytul, rzeczy)) in MIEJSCA.iter().enumerate() {
            for (i, rzecz) in rzeczy.iter().enumerate() {
                let (k, w) = w_szafie(m, i);
                let pole = Rect::from_min_size(lg + vec2(k as f32 * (kom.x + ODSTEP), w as f32 * rzad + TYTUL), kom);
                if i == 0 {
                    ui.painter().text(pole.left_top() - vec2(0.0, 9.0), Align2::LEFT_BOTTOM, tytul, czcionka(14.5, false), CICHY);
                }
                let kolor = self.u.stroj.ma(m).filter(|(r, _)| *r == i).map(|(_, k)| k);
                let na = Rect::from_center_size(pole.center(), Vec2::splat(bok));
                let r = miniatura(ui, Id::unique(("ubranko", m, i)), pole, rzecz.nazwa, kolor.is_some(), Role::CheckBox, |ui, _, skok| {
                    let tex = self.tekstura(&ctx, ("ubranko", m, i), kolor, px, || ubranko(m, i, kolor.unwrap_or(0), px, 2.2 * ppp));
                    postaw(ui, &tex, na, skok);
                });
                if r.clicked() {
                    self.u.stroj.przelacz(m, i);
                    self.zdjeta = kolor.map(|_| (m, i));
                    self.radosc_do = t + 0.8;
                } else if !r.hovered() {
                    self.zdjeta = self.zdjeta.filter(|z| *z != (m, i));
                } else if kolor.is_none() && self.zdjeta != Some((m, i)) {
                    let mut s = self.u.stroj;
                    s.zaloz(m, i, 0);
                    self.przymiarka = Some(s);
                }
                let Some(teraz) = kolor.filter(|_| rzecz.kolory.len() > 1) else { continue };
                for (n, barwa) in rzecz.kolory.iter().enumerate() {
                    let kw = Rect::from_min_size(pole.right_top() + vec2(-21.0, 2.0 + n as f32 * 20.0), Vec2::splat(20.0));
                    let r = ui.interact(kw, Id::unique(("kolor", m, i, n)), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
                    r.widget_info(|| WidgetInfo::selected(Role::RadioButton, true, n == teraz, format!("{}, kolor {}", rzecz.nazwa, n + 1)));
                    let [_, cr, cg, cb] = barwa.to_be_bytes();
                    if n == teraz || r.hovered() {
                        ui.painter().rect_filled(kw.shrink(2.0), 0.0, KREM);
                    }
                    ui.painter().rect_filled(kw.shrink(4.0), 0.0, Color32::from_rgb(cr, cg, cb));
                    obwodka(ui, &r, kw);
                    if r.clicked() {
                        self.u.stroj.zaloz(m, i, n);
                    }
                }
            }
        }
        // Przymiarka i kliknięcie zmieniają podgląd, który w tej klatce już jest narysowany.
        if self.przymiarka.unwrap_or(self.u.stroj) != self.poza.stroj {
            ctx.request_repaint();
        }
        ui.allocate_space(vec2(szer, RZEDY * rzad));
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 10.0;
            if guzik(ui, "Zapisz jako naklejkę", false).clicked() {
                let co = match crate::pamiatka::zapisz(&self.u) {
                    Ok(_) => "Naklejka gotowa, folder z nią już się otwiera.".into(),
                    Err(e) => format!("Nie udało się zapisać naklejki: {e}"),
                };
                self.powiedz(t, co);
            }
            if guzik(ui, "Losowy strój", false).clicked() {
                self.u.stroj = Stroj::losowy();
                self.ucieszy_sie(t);
            }
            ui.add_enabled_ui(self.u.stroj != Stroj::default(), |ui| {
                if guzik(ui, "Zdejmij wszystko", false).clicked() {
                    self.u.stroj = Stroj::default();
                }
            });
        });
    }

    fn karta_zachowanie(&mut self, ui: &mut Ui) {
        use Polecenie::*;
        let k = postac(&self.u, wybrany(&self.u));
        let popis = format!("Popisuje się sam z siebie, najchętniej: {}.", k.sztuczka().0.to_lowercase());
        let domek = format!("Stoi na ekranie ({}). Bez niego śpi, gdzie popadnie.", k.domek());
        let (u, d) = (&mut self.u, self.dziala);
        let mut co = None;
        grupa(ui, "Gada", true, |ui| {
            minuty(ui, &mut u.gadanie_min, 4, &[1, 2, 3, 4, 5, 10, 15, 20, 30, 45, 60], "Zagaduje", "Co jakiś czas sam odzywa się w dymku.");
            wiersz(ui, d, &mut co, &mut u.ciekawostki, "Ciekawostki", "Opowiada prawdziwe rzeczy o swoim gatunku.", &[("Powiedz jedną", Ciekawostka, 0)]);
            wiersz(ui, d, &mut co, &mut u.zarty, "Żarty", "Czasem rzuci sucharem.", &[("Opowiedz", Zart, 0)]);
            suwak(ui, &mut u.dzwieki, &mut u.glosnosc, "Dźwięki", "Odzywa się głównie wtedy, gdy się nim zajmujesz.");
        });
        grupa(ui, "Bawi się", false, |ui| {
            wiersz(ui, d, &mut co, &mut u.sztuczki, "Sztuczki", &popis, &[("Pokaż popis", Sztuczka, 0), ("Pokaż odruch", Odruch, 0), ("Pokaż inną", Sztuczka, 1)]);
            let zima = matches!(unsafe { windows::Win32::System::SystemInformation::GetLocalTime() }.wMonth, 12 | 1 | 2);
            let zimowe: &[_] = if u.snieg && zima { &[("Rzuć śnieżką", Sniezka, 0), ("Ulep bałwana", Balwan, 0), ("Potocz kulę", Kula, 0), ("Posprzątaj śnieg", Odsniez, 0)] } else { &[] };
            wiersz(ui, d, &mut co, &mut u.snieg, "Śnieg i zimowe zabawy", "Od grudnia do lutego pada śnieg, a obok domku stoi bałwan.", zimowe);
            ui.add_enabled_ui(u.snieg, |ui| wiersz(ui, d, &mut co, &mut u.zbiera_snieg, "Śnieg się zbiera", "Leży na dole ekranu i na oknach. Potrząśnij oknem, a spadnie; kliknij śnieg i przytrzymaj, a rzucisz śnieżką.", &[]));
            wiersz(ui, d, &mut co, &mut u.emocje, "Humory", "Gdy długo nikt się nim nie zajmuje, smuci się, obraża albo zaczepia.", &[]);
        });
        grupa(ui, "Psoci", false, |ui| {
            wiersz(ui, d, &mut co, &mut u.lapie_kursor, "Łapie kursor", "Potrafi złapać strzałkę myszy i chwilę jej nie oddać.", &[]);
            wiersz(ui, d, &mut co, &mut u.rusza_okna, "Rusza oknami", "Czasem przeciągnie albo zwinie otwarte okno.", &[("Przeciągnij", PrzesunOkno, 0), ("Zminimalizuj", ZminimalizujOkno, 0)]);
            wiersz(ui, d, &mut co, &mut u.rusza_ikony, "Rusza ikonami", "Przestawia ikony na pulpicie. Zawsze da się je odłożyć.", &[("Przesuń jedną", PrzesunIkone, 0), ("Odłóż na miejsce", IkonyNaMiejsce, 0)]);
        });
        grupa(ui, "Mieszka", false, |ui| {
            wiersz(ui, d, &mut co, &mut u.ukryty, "Schowany", "Znika z ekranu, a jego domek zostaje.", &[]);
            wiersz(ui, d, &mut co, &mut u.cisza, "Cisza i spokój", "Siedzi albo śpi, nie zagaduje i nie psoci.", &[]);
            wiersz(ui, d, &mut co, &mut u.domek, "Domek na ekranie", &domek, &[("Idź do siebie", DoDomku, 0), ("Idź spać", Spij, 0)]);
            wiersz(ui, d, &mut co, &mut u.caly_ekran, "Chodzi po całym ekranie", "Wyłącz, a zostanie przy dolnej krawędzi.", &[("Zawołaj", Zawolaj, 0)]);
            wiersz(ui, d, &mut co, &mut u.chowaj_pelny_ekran, "Nie przeszkadza w filmie", "Chowa się, gdy coś działa na pełnym ekranie.", &[]);
        });
        if aktualizacje::dostepne() {
            grupa(ui, "Program", false, |ui| self.aktualizacje(ui));
        }
        if let Some(r) = co {
            self.kaz(ui.ctx().time(), r);
        }
    }

    fn aktualizacje(&mut self, ui: &mut Ui) {
        let (wiesc, trwa) = self.aktualizacja.lock().unwrap().clone();
        let opis = if wiesc.is_empty() { format!("Teraz jest wersja {WERSJA}. Nowe pobiera z GitHuba, najwyżej raz dziennie.") } else { wiesc };
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 10.0;
            let guzik_szer = napis(ui, "Sprawdź teraz", 15.5, false, KREM, f32::INFINITY).size().x + 42.0;
            przelacznik(ui, &mut self.u.aktualizacje, "Aktualizuj automatycznie", &opis, ui.available_width() - guzik_szer);
            if ui.add_enabled_ui(!trwa, |ui| guzik(ui, "Sprawdź teraz", false)).inner.clicked() {
                let (stan, ctx) = (self.aktualizacja.clone(), ui.ctx().clone());
                let mow = move |co: String, trwa| {
                    *stan.lock().unwrap() = (co, trwa);
                    ctx.request_repaint();
                };
                mow("Sprawdzam, czy jest nowa wersja…".into(), true);
                std::thread::spawn(move || {
                    let wynik = match aktualizacje::sprawdz(|co| mow(co, true)) {
                        Ok(None) => format!("To najnowsza wersja: {WERSJA}."),
                        Ok(Some(w)) => format!("Wersja {w} już jest. Za chwilę wszystko samo się przełączy."),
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
        grupa(ui, "Pilnuje", true, |ui| {
            let u = &mut self.u;
            minuty(ui, &mut u.woda_min, 60, &[15, 30, 45, 60, 90, 120, 180], "Woda", "Przypomni, żeby się napić.");
            minuty(ui, &mut u.oczy_min, 20, &[10, 15, 20, 30, 45, 60], "Oczy", "Zasada 20-20-20: co 20 minut przez 20 sekund popatrz w dal.");
            minuty(ui, &mut u.ruch_min, 45, &[20, 30, 45, 60, 90, 120], "Ruch", "Przypomni, żeby wstać i się przeciągnąć.");
            wiersz(ui, self.dziala, &mut co, &mut u.czuwa, "Komputer", "Ostrzeże, gdy kończy się miejsce na dysku, bateria albo pamięć.", &[("Jak się ma?", Polecenie::StanKomputera, 0)]);
        });
        grupa(ui, "Zapamięta", false, |ui| self.wlasne_przypomnienia(ui, t));
        grupa(ui, "Odliczy", false, |ui| {
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 10.0;
                ui.add_enabled_ui(self.dziala, |ui| {
                    for ile in [5, 10, 25, 50] {
                        if guzik(ui, &format!("{ile} min"), false).clicked() {
                            co = Some((Polecenie::Minutnik, ile));
                        }
                    }
                });
                if !self.dziala {
                    ui.label(egui::RichText::new("Ruszy, gdy zwierzak wyjdzie na ekran.").size(14.0).color(CICHY));
                }
            });
            ui.add_space(8.0);
        });
        grupa(ui, "Pod ręką", false, |ui| {
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = Vec2::splat(10.0);
                for (nazwa, program, co) in [("Wytnij fragment ekranu", "explorer", "ms-screenclip:"), ("Kalkulator", "calc", ""), ("Folder Pobrane", "explorer", "shell:Downloads")] {
                    if guzik(ui, nazwa, false).clicked() && let Err(e) = Command::new(program).args((!co.is_empty()).then_some(co)).spawn() {
                        self.powiedz(t, format!("Nie udało się otworzyć: {e}"));
                    }
                }
                if guzik(ui, "Opróżnij kosz…", false).clicked() {
                    // Windows sam pyta o potwierdzenie, a okno nie czeka na odpowiedź.
                    std::thread::spawn(|| unsafe { windows::Win32::UI::Shell::SHEmptyRecycleBinW(None, None, 0) });
                }
                if guzik(ui, "Zablokuj komputer", false).clicked() {
                    let _ = unsafe { windows::Win32::System::Shutdown::LockWorkStation() };
                }
            });
        });
        if let Some(r) = co {
            self.kaz(t, r);
            if let ((Polecenie::Minutnik, ile), true) = (r, self.dziala) {
                self.powiedz(t, format!("Odlicza {ile} minut"));
            }
        }
    }

    fn wlasne_przypomnienia(&mut self, ui: &mut Ui, t: f64) {
        ui.add_space(4.0);
        let szer = ui.available_width();
        let mut dodaj = false;
        let ktore = self.nowe_o_godzinie as usize;
        let za = za_ile(self.nowe_o_godzinie, &self.nowe_kiedy[ktore], sekunda_dnia());
        let tekst = pole(ui, "tekst", &mut self.nowe_tekst, "O czym? Np. wyjąć pranie", szer, 120, "O czym przypomnieć");
        ui.add_space(10.0);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            for (i, n) in ["Za ile minut", "O godzinie"].iter().enumerate() {
                if segment(ui, n, i == ktore, 126.0).clicked() {
                    self.nowe_o_godzinie = i == 1;
                }
            }
            ui.add_space(10.0);
            let kiedy = pole(ui, ("kiedy", ktore), &mut self.nowe_kiedy[ktore], ["15", "14:30"][ktore], 84.0, 5, ["Za ile minut", "O której godzinie"][ktore]);
            ui.add_space(10.0);
            ui.add_enabled_ui(za.is_some() && !self.nowe_tekst.trim().is_empty(), |ui| {
                let enter = (tekst.lost_focus() || kiedy.lost_focus()) && ui.input(|i| i.key_pressed(egui::Key::Enter));
                dodaj = guzik(ui, "Zapamiętaj", false).clicked() || (enter && ui.is_enabled());
            });
            if za.is_none() && !self.nowe_kiedy[ktore].is_empty() {
                ui.add_space(14.0);
                ui.label(egui::RichText::new(["Wpisz od 1 do 1440 minut", "Wpisz godzinę, np. 14:30"][ktore]).size(14.0));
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
            let (rect, _) = ui.allocate_exact_size(vec2(szer, 34.0), Sense::hover());
            let kiedy = napis(ui, &opis_czasu(p.kiedy, s, d), 15.0, true, KREM, f32::INFINITY);
            let x = rect.left() + kiedy.size().x.max(52.0) + 14.0;
            let co = uciety(ui, &p.tekst, 15.0, false, rect.right() - 80.0 - x);
            ui.painter().galley(pos2(rect.left(), rect.center().y - kiedy.size().y / 2.0), kiedy, KREM);
            ui.painter().galley(pos2(x, rect.center().y - co.size().y / 2.0), co, KREM);
            if odnosnik(&mut ui.new_child(UiBuilder::new().id_salt(p.kiedy).max_rect(rect)), rect.right_center(), "Usuń").clicked() {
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
fn szeryf(rozm: f32) -> FontId {
    FontId::new(rozm, FontFamily::Name("szeryf".into()))
}
fn napis(ui: &Ui, tekst: &str, rozm: f32, gruby: bool, kolor: Color32, szer: f32) -> Arc<Galley> {
    ui.painter().layout(tekst.to_owned(), czcionka(rozm, gruby), kolor, szer)
}
/// Jeden wiersz, na końcu wielokropek, gdy się nie mieści.
fn uciety(ui: &Ui, tekst: &str, rozm: f32, gruby: bool, szer: f32) -> Arc<Galley> {
    let mut j = egui::text::LayoutJob::simple_singleline(tekst.to_owned(), czcionka(rozm, gruby), KREM);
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
        ui.painter().rect_stroke(rect.expand(3.0), 0.0, Stroke::new(2.0, KREM), StrokeKind::Outside);
    }
}

/// Pole z obrazkiem i podpisem; `rysuj` dostaje: czy żyje pod kursorem i podskok.
fn miniatura(ui: &Ui, id: Id, pole: Rect, nazwa: &str, wybrane: bool, rola: Role, rysuj: impl FnOnce(&Ui, bool, Skok)) -> Response {
    let r = ui.interact(pole.with_max_y(pole.bottom() + 28.0), id, Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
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
    ui.painter().rect_filled(pole, 0.0, if nad { POLE_NAD } else { POLE });
    // Ramka pod zwierzakiem: uszy i czapka na nią zachodzą.
    if wybrane {
        ui.painter().rect_stroke(pole.expand(2.0), 0.0, Stroke::new(4.0, KREM), StrokeKind::Outside);
    }
    rysuj(ui, nad, s);
    ui.painter().galley(pole.left_bottom() + vec2(0.0, 9.0), uciety(ui, nazwa, if pole.width() < 130.0 { 13.5 } else { 14.5 }, wybrane, pole.width()), KREM);
    if r.has_focus() {
        ui.painter().rect_stroke(pole.expand(8.0), 0.0, Stroke::new(1.5, KREM), StrokeKind::Outside);
    }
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
    ui.painter().image(tex.id(), r, Rect::from_min_max(Pos2::ZERO, pos2(1.0, 1.0)), Color32::WHITE);
}

fn guzik(ui: &mut Ui, tekst: &str, pelny: bool) -> Response {
    let g = napis(ui, tekst, 15.5, pelny, if pelny { TLO } else { KREM }, f32::INFINITY);
    let (rect, r) = ui.allocate_exact_size(vec2(g.size().x + 32.0, 42.0), Sense::click());
    r.widget_info(|| WidgetInfo::labeled(Role::Button, ui.is_enabled(), tekst.trim()));
    let r = r.on_hover_cursor(CursorIcon::PointingHand);
    ramka_guzika(ui, &r, rect, pelny);
    let wcisk = if r.is_pointer_button_down_on() { 1.0 } else { 0.0 };
    ui.painter().galley(rect.center() - g.size() / 2.0 + vec2(0.0, wcisk), g, KREM);
    r
}
fn segment(ui: &mut Ui, tekst: &str, wybrany: bool, szer: f32) -> Response {
    let (rect, r) = ui.allocate_exact_size(vec2(szer, 42.0), Sense::click());
    r.widget_info(|| WidgetInfo::selected(Role::RadioButton, ui.is_enabled(), wybrany, tekst));
    let r = r.on_hover_cursor(CursorIcon::PointingHand);
    ramka_guzika(ui, &r, rect, wybrany);
    ui.painter().text(rect.center(), Align2::CENTER_CENTER, tekst, czcionka(15.5, wybrany), if wybrany { TLO } else { KREM });
    r
}
/// Kremowe wypełnienie albo cienka ramka, z reakcją na najechanie i wciśnięcie.
fn ramka_guzika(ui: &Ui, r: &Response, rect: Rect, pelny: bool) {
    let n = ui.ctx().animate_bool_with_time(r.id.with("n"), r.hovered(), 0.1);
    let tlo = match (pelny, r.is_pointer_button_down_on()) {
        (true, true) => KREM.lerp_to_gamma(TLO, 0.25),
        (true, false) => KREM.lerp_to_gamma(Color32::WHITE, n * 0.7),
        (false, true) => POLE,
        (false, false) => TLO.lerp_to_gamma(POLE_NAD, n),
    };
    ui.painter().rect(rect, 0.0, tlo, Stroke::new(1.0, if pelny { tlo } else { LINIA.lerp_to_gamma(KREM, n) }), StrokeKind::Inside);
    obwodka(ui, r, rect);
}

/// Przygaszony napis do kliknięcia, wyrównany do prawej.
fn odnosnik(ui: &mut Ui, prawy_srodek: Pos2, tekst: &str) -> Response {
    let g = napis(ui, tekst, 15.0, false, CICHY, f32::INFINITY);
    let rect = Rect::from_min_size(prawy_srodek - vec2(g.size().x, 15.0), vec2(g.size().x, 30.0));
    let r = ui.interact(rect, ui.scope_id().with(tekst), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
    r.widget_info(|| WidgetInfo::labeled(Role::Button, true, tekst));
    let lg = rect.left_center() - vec2(0.0, g.size().y / 2.0);
    if r.hovered() {
        ui.painter().hline(rect.x_range(), lg.y + g.size().y + 1.0, Stroke::new(1.0, KREM));
    }
    ui.painter().galley_with_override_text_color(lg, g, if r.hovered() { KREM } else { CICHY });
    obwodka(ui, &r, rect);
    r
}

/// Tytuł w lewej kolumnie, treść obok.
fn grupa(ui: &mut Ui, tytul: &str, pierwsza: bool, tresc: impl FnOnce(&mut Ui)) {
    let r = ui.available_rect_before_wrap();
    if !pierwsza {
        ui.painter().hline(r.x_range(), r.top(), Stroke::new(1.0, POLE_NAD));
        ui.add_space(14.0);
    }
    let lg = ui.cursor().min;
    ui.painter().text(lg + vec2(0.0, 5.0), Align2::LEFT_TOP, tytul, szeryf(20.0), KREM);
    ui.scope_builder(UiBuilder::new().max_rect(Rect::from_min_max(lg + vec2(134.0, 0.0), r.max)), tresc);
    ui.add_space(10.0);
}

/// Prostokątny przełącznik z opisem; klika się cały napis.
fn przelacznik(ui: &mut Ui, wl: &mut bool, nazwa: &str, opis: &str, szer: f32) -> bool {
    let n = napis(ui, nazwa, 16.0, false, KREM, szer - 64.0);
    let o = (!opis.is_empty()).then(|| napis(ui, opis, 14.0, false, CICHY, szer - 64.0));
    let wys = n.size().y + o.as_ref().map_or(0.0, |o| o.size().y + 2.0) + 14.0;
    let (rect, r) = ui.allocate_exact_size(vec2(szer, wys.max(42.0)), Sense::click());
    let r = r.on_hover_cursor(CursorIcon::PointingHand);
    if r.clicked() {
        *wl = !*wl;
    }
    r.widget_info(|| WidgetInfo::selected(Role::Switch, ui.is_enabled(), *wl, format!("{nazwa}. {opis}")));
    let tor = Rect::from_min_size(rect.min + vec2(0.0, if o.is_some() { 7.0 } else { rect.height() / 2.0 - 12.0 }), vec2(46.0, 24.0));
    let e = ui.ctx().animate_bool_with_time_and_easing(r.id, *wl, if ruch_w_stylu(ui) { 0.2 } else { 0.0 }, easing::back_out);
    let kolor = LINIA.lerp_to_gamma(KREM, if r.hovered() { 1.0 } else { e.clamp(0.0, 1.0) });
    ui.painter().rect_stroke(tor, 0.0, Stroke::new(2.0, kolor), StrokeKind::Inside);
    let galka = Rect::from_center_size(tor.left_center() + vec2(12.0 + 22.0 * e, 0.0), Vec2::splat(14.0));
    ui.painter().rect_filled(galka, 0.0, kolor);
    let y = if o.is_some() { rect.top() + 5.0 } else { rect.center().y - n.size().y / 2.0 };
    let ny = n.size().y;
    ui.painter().galley(pos2(tor.right() + 16.0, y), n, KREM);
    if let Some(o) = o {
        ui.painter().galley(pos2(tor.right() + 16.0, y + ny + 2.0), o, CICHY);
    }
    obwodka(ui, &r, tor);
    r.clicked()
}

/// Przełącznik, a po prawej to samo zachowanie „na już”.
fn wiersz(ui: &mut Ui, dziala: bool, co: &mut Option<Rozkaz>, wl: &mut bool, nazwa: &str, opis: &str, teraz: &[(&str, Polecenie, usize)]) {
    let guziki: f32 = teraz.iter().map(|(n, ..)| napis(ui, n, 15.5, false, KREM, f32::INFINITY).size().x + 42.0).sum();
    // Wiele przycisków idzie pod opis, żeby go nie ściskać.
    let pod = guziki > ui.available_width() * 0.6;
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
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 10.0;
            ui.add_space(62.0);
            ui.add_enabled_ui(dziala, |ui| rzad(ui));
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
        if przelacznik(ui, &mut wl, nazwa, opis, ui.available_width() - 238.0) {
            *v = if wl { domyslnie } else { 0 };
        }
        if wl {
            krokowo(ui, v, kroki, nazwa);
        }
    });
    ui.add_space(4.0);
}

/// Przełącznik z głośnością w procentach.
fn suwak(ui: &mut Ui, wl: &mut bool, v: &mut u32, nazwa: &str, opis: &str) {
    use egui::{CornerRadius, RichText, Slider, style};
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        przelacznik(ui, wl, nazwa, opis, ui.available_width() - 238.0);
        if !*wl {
            return;
        }
        let s = ui.style_mut();
        (s.spacing.slider_width, s.spacing.slider_rail_height, s.spacing.interact_size.y) = (180.0, 2.0, 42.0);
        s.spacing.item_spacing.x = 14.0;
        for w in [&mut s.visuals.widgets.inactive, &mut s.visuals.widgets.hovered, &mut s.visuals.widgets.active] {
            (w.bg_fill, w.fg_stroke, w.corner_radius, w.expansion) = (KREM, Stroke::new(2.0, KREM), CornerRadius::ZERO, 0.0);
        }
        let r = ui.add(Slider::new(v, 5..=100).step_by(5.0).show_value(false).handle_shape(style::HandleShape::Rect { aspect_ratio: 0.5 }));
        r.widget_info(|| WidgetInfo::slider(ui.is_enabled(), *v as f64, "Głośność"));
        obwodka(ui, &r, r.rect);
        r.on_hover_cursor(CursorIcon::PointingHand).on_hover_text("Głośność");
        let ile = RichText::new(format!("{v}%")).font(czcionka(15.5, true)).color(KREM);
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| ui.label(ile));
    });
    ui.add_space(4.0);
}

/// Minus, wartość, plus.
fn krokowo(ui: &mut Ui, v: &mut u32, kroki: &[u32], nazwa: &str) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        let mniej = kroki.iter().rev().find(|k| **k < *v).copied();
        let wiecej = kroki.iter().find(|k| **k > *v).copied();
        let mut guzik_kroku = |ui: &mut Ui, na: Option<u32>, plus: bool| {
            let nowa = ui.add_enabled_ui(na.is_some(), |ui| {
                let (rect, r) = ui.allocate_exact_size(Vec2::splat(42.0), Sense::click());
                r.widget_info(|| WidgetInfo::labeled(Role::Button, ui.is_enabled(), format!("{nazwa}: {}", if plus { "rzadziej" } else { "częściej" })));
                let r = r.on_hover_cursor(CursorIcon::PointingHand);
                ramka_guzika(ui, &r, rect, false);
                ui.painter().rect_filled(Rect::from_center_size(rect.center(), vec2(14.0, 2.0)), 0.0, KREM);
                if plus {
                    ui.painter().rect_filled(Rect::from_center_size(rect.center(), vec2(2.0, 14.0)), 0.0, KREM);
                }
                r.clicked().then_some(na).flatten()
            });
            if let Some(n) = nowa.inner {
                *v = n;
            }
        };
        guzik_kroku(ui, mniej, false);
        let (rect, _) = ui.allocate_exact_size(vec2(154.0, 42.0), Sense::hover());
        guzik_kroku(ui, wiecej, true);
        let opis = if *v == 0 { "wcale".into() } else { format!("co {v} min") };
        ui.painter().text(rect.center(), Align2::CENTER_CENTER, opis, czcionka(15.5, true), KREM);
    });
}

fn pole(ui: &mut Ui, id: impl Hash, tekst: &mut String, wzor: &str, szer: f32, limit: usize, nazwa: &str) -> Response {
    let r = ui
        .add(
            egui::TextEdit::singleline(tekst)
                .id(Id::unique(("pole", skrot(id))))
                .font(czcionka(15.5, false))
                .hint_text(egui::RichText::new(wzor).font(czcionka(15.5, false)).color(CICHY))
                .frame(Frame::NONE.fill(POLE).inner_margin(egui::Margin::symmetric(14, 0)))
                .align(Align2::LEFT_CENTER)
                .min_size(vec2(szer, 42.0))
                .char_limit(limit)
                .desired_width(szer),
        )
        .accessible_name(nazwa);
    let ramka = if r.has_focus() { Stroke::new(2.0, KREM) } else { Stroke::new(1.0, LINIA) };
    ui.painter().rect_stroke(r.rect, 0.0, ramka, StrokeKind::Inside);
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
    // Buty i rękawiczki parami, bo na manekinie noga zasłania drugą sztukę.
    if m == LAPKI || m == STOPY {
        let sztuka = if m == LAPKI { rekawiczka } else { kalosz };
        return obrazek(px, 78.0, obwodka, |p| {
            sztuka(p, (50.0, 42.0), true);
            sztuka(p, (18.0, 46.0), false);
        });
    }
    let mut stroj = Stroj::default();
    stroj.zaloz(m, i, kolor);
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
    let Some(za) = kiedy.checked_sub(teraz) else { return "minęło".into() };
    let s = dzis + za;
    let godz = format!("{:02}:{:02}", s % 86400 / 3600, s % 3600 / 60);
    match s / 86400 {
        0 => godz,
        1 => format!("jutro {godz}"),
        n => format!("za {n} dni, {godz}"),
    }
}

fn ruch_wylaczony() -> bool {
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
    for (co, wartosc) in [(DWMWA_USE_IMMERSIVE_DARK_MODE, 1), (DWMWA_CAPTION_COLOR, bgr(TLO)), (DWMWA_TEXT_COLOR, bgr(KREM)), (DWMWA_BORDER_COLOR, bgr(LINIA))] {
        let _ = unsafe { DwmSetWindowAttribute(HWND(okno as _), co, &raw const wartosc as _, 4) };
    }
}

fn styl(ctx: &egui::Context) {
    let mut f = FontDefinitions::empty();
    let gruba = &include_bytes!("../dane/czcionki/Rubik-Bold.ttf")[..];
    // Georgia jest w każdym Windows; gdyby zniknęła, nagłówek dostanie Rubika.
    let georgia = std::fs::read(r"C:\Windows\Fonts\georgiab.ttf").map_or(FontData::from_static(gruba), FontData::from_owned);
    for (nazwa, rodzina, dane) in [
        ("rubik", FontFamily::Proportional, FontData::from_static(include_bytes!("../dane/czcionki/Rubik-Regular.ttf"))),
        ("rubik-gruba", FontFamily::Name("gruba".into()), FontData::from_static(gruba)),
        ("szeryf", FontFamily::Name("szeryf".into()), georgia),
    ] {
        f.font_data.insert(nazwa.into(), Arc::new(dane));
        f.families.insert(rodzina, vec![nazwa.into()]);
    }
    f.families.insert(FontFamily::Monospace, vec!["rubik".into()]);
    ctx.set_fonts(f);
    ctx.set_theme(egui::Theme::Dark);
    ctx.all_styles_mut(|s| {
        s.visuals.override_text_color = Some(KREM);
        s.visuals.panel_fill = TLO;
        s.visuals.window_fill = TLO;
        s.visuals.window_stroke = Stroke::new(1.0, LINIA);
        s.visuals.menu_corner_radius = 0.0.into();
        s.visuals.popup_shadow = egui::Shadow::NONE;
        s.visuals.selection.bg_fill = POLE_NAD;
        s.visuals.selection.stroke = Stroke::new(1.0, KREM);
        s.visuals.text_cursor.stroke = Stroke::new(2.0, KREM);
        s.visuals.disabled_alpha = 0.45;
        s.spacing.item_spacing.y = 0.0;
        s.spacing.menu_margin = 0.0.into();
        if ruch_wylaczony() {
            s.animation_time = 0.0;
        }
    });
}

#[cfg(test)]
mod testy {
    use super::*;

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
        let mut zajete = std::collections::HashSet::new();
        for (m, (_, rzeczy)) in MIEJSCA.iter().enumerate() {
            for (i, rzecz) in rzeczy.iter().enumerate() {
                let pm = ubranko(m, i, 0, 80, 2.0);
                let pelne = pm.pixels().iter().filter(|p| p.alpha() > 200).count();
                assert!(pelne > 600, "{} zajmuje tylko {pelne} pikseli", rzecz.nazwa);
                assert!(zajete.insert(w_szafie(m, i)), "{} leży na innej rzeczy, popraw SZAFA", rzecz.nazwa);
            }
        }
    }
}

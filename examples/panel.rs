//! Okno ustawień do prób.
//!   panel                                  – zwykłe okno
//!   panel zrzut plik.png [klucz=wartość …] – jedna klatka do PNG; okno otwiera się poza ekranem i nie zabiera klawiatury
//! Klucze: karta=0..3, okno=860x600, imie=…, gatunek=…, stroj=1 (albo JSON), mysz=x,y, klik=x,y, czekaj=sekundy po kliknięciu,
//! ekran=1 (udaje, że zwierzak jest na ekranie, i wypisuje polecenia), przyp=1 (przykładowe przypomnienia), punkty=… (przyjaźń),
//! bezstartu=1 (autostart niedostępny), snieg=0 (jak latem), jezyk=pl|en (domyślnie pl), przewin=punkty w dół (lewa strona; prawa z mysz=x,y).
use eframe::egui::{self, Event, Modifiers, PointerButton, pos2};
use std::sync::mpsc;
use zwierzak::{
    jezyk,
    panel::{self, Lacze},
    polecenia::Polecenie,
    szkielet::Stroj,
    ustawienia::Przypomnienie,
};

struct Zrzut {
    okno: panel::Okno,
    plik: String,
    mysz: Option<egui::Pos2>,
    klik: Option<egui::Pos2>,
    czekaj: f64,
    przewin: f32,
    /// 0 rozgrzewka, 1 wciśnięte, 2 puszczone, 3 zrzut zamówiony.
    etap: u8,
    od: f64,
    odbior: Option<mpsc::Receiver<std::sync::Arc<egui::ColorImage>>>,
}
impl eframe::App for Zrzut {
    fn raw_input_hook(&mut self, _: &egui::Context, i: &mut egui::RawInput) {
        i.focused = true;
        i.events.retain(|e| !matches!(e, Event::PointerMoved(_) | Event::PointerGone | Event::WindowFocused(_)));
        i.events.push(Event::WindowFocused(true));
        if let Some(p) = self.klik.or(self.mysz) {
            i.events.push(Event::PointerMoved(p));
        }
        let t = i.time.unwrap_or(0.0);
        if self.przewin != 0.0 && t > 0.4 {
            let delta = egui::vec2(0.0, -std::mem::take(&mut self.przewin));
            i.events.push(Event::MouseWheel { unit: egui::MouseWheelUnit::Point, delta, phase: egui::TouchPhase::Move, source: egui::MouseWheelSource::Unknown, modifiers: Modifiers::NONE });
        }
        // Przewijanie dojeżdża płynnie, więc kliknięcie czeka, aż się skończy.
        if self.etap == 0 && t > 1.2 {
            self.etap = 1;
            if let Some(pos) = self.klik {
                i.events.push(Event::PointerButton { pos, button: PointerButton::Primary, pressed: true, modifiers: Modifiers::NONE });
            }
        } else if self.etap == 1 {
            self.etap = 2;
            self.od = t;
            if let Some(pos) = self.klik {
                i.events.push(Event::PointerButton { pos, button: PointerButton::Primary, pressed: false, modifiers: Modifiers::NONE });
            }
        }
    }
    fn logic(&mut self, ctx: &egui::Context, f: &mut eframe::Frame) {
        self.okno.logic(ctx, f);
    }
    fn ui(&mut self, ui: &mut egui::Ui, f: &mut eframe::Frame) {
        let start = std::time::Instant::now();
        self.okno.ui(ui, f);
        let ctx = ui.ctx().clone();
        ctx.request_repaint();
        if self.etap == 2 && ctx.time() - self.od >= self.czekaj {
            self.etap = 3;
            println!("klatka: {:.1} ms, skala {}", start.elapsed().as_secs_f64() * 1000.0, ctx.pixels_per_point());
            let (n, o) = mpsc::channel();
            self.odbior = Some(o);
            ctx.request_screenshot(move |obraz| drop(n.send(obraz)));
        }
        if let Some(Ok(o)) = self.odbior.as_ref().map(|o| o.try_recv()) {
            let mut pm = tiny_skia::Pixmap::new(o.width() as u32, o.height() as u32).unwrap();
            for (na, z) in pm.pixels_mut().iter_mut().zip(o.pixels()) {
                *na = tiny_skia::PremultipliedColorU8::from_rgba(z.r(), z.g(), z.b(), 255).unwrap();
            }
            pm.save_png(&self.plik).unwrap();
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
    }
}

/// Zrzuty nigdy nie rozmawiają z prawdziwym zwierzakiem, który może właśnie chodzić po pulpicie.
fn wypisz(drugiemu: bool, p: Polecenie, ile: usize) -> bool {
    println!("polecenie {p:?} {ile}{}", if drugiemu { " (drugi)" } else { "" });
    true
}
const UDAWANE: Lacze = Lacze { dziala: || true, wyslij: wypisz };
const NIEMA: Lacze = Lacze { dziala: || false, wyslij: |_, _, _| false };

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    match a.first().map(String::as_str) {
        Some("--zwierzak") => return println!("tu ruszyłby zwierzak"),
        Some("zrzut") => {}
        _ => return panel::uruchom(),
    }
    let plik = a[1].clone();
    let k = |nazwa: &str| a[2..].iter().find_map(|x| x.strip_prefix(nazwa)?.strip_prefix('=')).map(str::to_owned);
    let para = |nazwa: &str, znak| k(nazwa).and_then(|v| v.split_once(znak).map(|(x, y)| (x.parse::<f32>().unwrap(), y.parse::<f32>().unwrap())));
    let ekran = k("ekran").is_some();
    let mut opcje = panel::opcje();
    opcje.centered = false;
    opcje.viewport = opcje.viewport.with_position([-4000.0, -4000.0]).with_active(false).with_taskbar(false);
    if let Some((w, h)) = para("okno", 'x') {
        opcje.viewport = opcje.viewport.with_inner_size([w, h]);
    }
    let przewin = k("przewin").map_or(0.0, |v| v.parse().unwrap());
    let (mysz, klik) = (para("mysz", ',').map(|(x, y)| pos2(x, y)), para("klik", ',').map(|(x, y)| pos2(x, y)));
    let tworz = move |cc: &eframe::CreationContext| {
        let mut okno = panel::Okno::nowe(cc, if ekran { UDAWANE } else { NIEMA });
        okno.u.jezyk = k("jezyk").unwrap_or("pl".into());
        jezyk::ustaw(&okno.u.jezyk);
        okno.karta = k("karta").map_or(0, |v| v.parse().unwrap());
        okno.u.imie = k("imie").unwrap_or_default();
        okno.u.gatunek = k("gatunek").unwrap_or("pies".into());
        okno.u.stroj = k("stroj").map_or(Stroj::default(), |s| serde_json::from_str(&s).unwrap_or(Stroj::PELNY));
        if k("stroje").is_some() {
            for g in zwierzak::gatunki::WSZYSTKIE.iter().step_by(2) {
                okno.u.stroje.insert(g.id.into(), Stroj::losowy(10));
            }
        }
        okno.u.przypomnienia = vec![];
        okno.stan.przyjazn.entry(okno.u.gatunek.clone()).or_default().punkty = k("punkty").map_or(0, |v| v.parse().unwrap());
        okno.u.snieg = k("snieg").is_none();
        okno.u.opad = k("opad").map_or(okno.u.opad, |v| v.parse().unwrap());
        if k("bezstartu").is_some() {
            okno.autostart = None;
        }
        if k("przyp").is_some() {
            let teraz = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs();
            okno.u.przypomnienia = [(1500, "wyjąć pranie"), (40000, "zadzwonić do warsztatu w sprawie opon i zapytać, czy mają jeszcze zimowe w tym rozmiarze")]
                .map(|(za, t)| Przypomnienie { kiedy: teraz + za, tekst: t.into() })
                .into();
            (okno.u.woda_min, okno.u.oczy_min) = (60, 20);
        }
        // drugi=kot zaprasza drugiego, ktory=1 pokazuje jego ustawienia
        if let Some(d) = k("drugi") {
            okno.przelacz(0.0, k("ktory").is_some(), |u| {
                u.drugi = None;
                u.zapros(&d);
            });
        }
        let czekaj = k("czekaj").map_or(0.5, |v| v.parse().unwrap());
        Ok(Box::new(Zrzut { okno, plik, mysz: mysz.or((przewin != 0.0).then_some(pos2(60.0, 400.0))), klik, czekaj, przewin, etap: 0, od: 0.0, odbior: None }) as Box<dyn eframe::App>)
    };
    eframe::run_native("Zwierzak", opcje, Box::new(tworz)).unwrap();
}

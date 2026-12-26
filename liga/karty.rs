//! Rozpoznaje karty do wyboru na środku ekranu. Gra ich nie podaje, więc czyta ich nazwy tak jak człowiek: z obrazu.
//! Obraz zostaje w pamięci i od razu znika; niczego nie dotyka w grze.
use super::dane::Karta;
use crate::plotno::P;
use windows::{
    Globalization::Language,
    Graphics::Imaging::{BitmapPixelFormat, SoftwareBitmap},
    Media::Ocr::OcrEngine,
    Storage::Streams::DataWriter,
    Win32::{
        Foundation::{HWND, POINT, RECT},
        Graphics::Gdi::*,
        UI::WindowsAndMessaging::{GetClientRect, GetForegroundWindow, WindowFromPoint},
    },
    core::HSTRING,
};

#[derive(Default)]
pub struct Obraz {
    pub bgra: Vec<u8>,
    pub w: i32,
    pub h: i32,
    /// Lewy górny róg na ekranie.
    pub x: i32,
    pub y: i32,
}

/// Gdzie zaczyna się pas z nazwami kart, w ułamku wysokości okna. Zwykle pierwszy; pozostałe na wypadek innego układu gry.
/// Pas jest wąski, bo ozdobne ramki nad i pod nazwami mylą czytnik Windows.
pub const PASY: [f32; 3] = [0.30, 0.24, 0.37];
const WYS_PASA: f32 = 0.20;

/// Czy środek gry widać; gdy gracz przełączył się na inne okno, w tym miejscu jest coś innego.
pub fn widac(okno: HWND) -> bool {
    unsafe {
        let (mut r, mut p) = (RECT::default(), POINT::default());
        GetClientRect(okno, &mut r).is_ok() && ClientToScreen(okno, &mut p).as_bool() && (GetForegroundWindow() == okno || WindowFromPoint(POINT { x: p.x + r.right / 2, y: p.y + r.bottom / 2 }) == okno)
    }
}
/// Pas z nazwami kart na środku okna gry.
pub fn zdjecie(okno: HWND, pas: usize) -> Option<Obraz> {
    unsafe {
        let (mut r, mut p) = (RECT::default(), POINT::default());
        GetClientRect(okno, &mut r).ok()?;
        ClientToScreen(okno, &mut p).ok().ok()?;
        let (sz, wy) = (r.right, r.bottom);
        if sz < 640 || wy < 400 {
            return None;
        }
        // Karty rosną z wysokością okna, więc na szerokim monitorze zajmują mniejszą część.
        let w = (wy * 3 / 2).min(sz);
        let (x, y, h) = (p.x + (sz - w) / 2, p.y + (wy as f32 * PASY[pas % PASY.len()]) as i32, (wy as f32 * WYS_PASA) as i32);
        let ekran = GetDC(None);
        let dc = CreateCompatibleDC(Some(ekran));
        let info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER { biSize: size_of::<BITMAPINFOHEADER>() as u32, biWidth: w, biHeight: -h, biPlanes: 1, biBitCount: 32, ..Default::default() },
            ..Default::default()
        };
        let mut bity = std::ptr::null_mut();
        let obraz = CreateDIBSection(Some(ekran), &info, DIB_RGB_COLORS, &mut bity, None, 0).ok().and_then(|bmp| {
            let stare = SelectObject(dc, bmp.into());
            let udane = BitBlt(dc, 0, 0, w, h, Some(ekran), x, y, SRCCOPY).is_ok();
            let bgra = std::slice::from_raw_parts(bity as *const u8, (w * h * 4) as usize).to_vec();
            SelectObject(dc, stare);
            let _ = DeleteObject(bmp.into());
            udane.then_some(Obraz { bgra, w, h, x, y })
        });
        let _ = DeleteDC(dc);
        ReleaseDC(None, ekran);
        obraz
    }
}

/// Karty mają prawie czarne, zielonkawe tło; bez niego nie ma po co czytać.
pub fn moze_sa(o: &Obraz) -> bool {
    let (mut ciemne, mut razem) = (0, 0);
    for p in o.bgra.chunks_exact(4 * 7) {
        razem += 1;
        ciemne += (p[0] < 40 && p[1] < 36 && p[2] < 16 && p[1] >= p[2]) as u32;
    }
    ciemne * 100 > razem * 22
}

pub fn oczy(jezyk: &str) -> Option<OcrEngine> {
    let jezyk = Language::CreateLanguage(&HSTRING::from(jezyk.replace('_', "-"))).ok()?;
    OcrEngine::TryCreateFromLanguage(&jezyk).or_else(|_| OcrEngine::TryCreateFromUserProfileLanguages()).ok()
}

/// Kawałek tekstu w jednym rzędzie, bez dużych przerw w środku.
#[derive(Clone, Debug)]
pub struct Napis {
    x0: f32,
    x1: f32,
    y0: f32,
    y1: f32,
    tekst: String,
}
impl Napis {
    fn srodek(&self) -> f32 {
        (self.x0 + self.x1) / 2.0
    }
    fn wys(&self) -> f32 {
        self.y1 - self.y0
    }
}

pub fn czytaj(o: &Obraz, oczy: &OcrEngine) -> windows::core::Result<Vec<Napis>> {
    let zapis = DataWriter::new()?;
    zapis.WriteBytes(&o.bgra)?;
    let bmp = SoftwareBitmap::CreateCopyFromBuffer(&zapis.DetachBuffer()?, BitmapPixelFormat::Bgra8, o.w, o.h)?;
    let mut v = vec![];
    for l in oczy.RecognizeAsync(&bmp)?.join()?.Lines()? {
        for s in l.Words()? {
            let r = s.BoundingRect()?;
            v.push(Napis { x0: r.X, x1: r.X + r.Width, y0: r.Y, y1: r.Y + r.Height, tekst: s.Text()?.to_string_lossy() });
        }
    }
    Ok(sklej(v))
}
/// Nazwy kart leżą w jednym rzędzie, więc system czyta je jako jedno zdanie; tu dzielą się tam, gdzie jest duża przerwa.
fn sklej(mut slowa: Vec<Napis>) -> Vec<Napis> {
    slowa.sort_by(|a, b| a.x0.total_cmp(&b.x0));
    let mut v: Vec<Napis> = vec![];
    for s in slowa {
        let pasuje = |n: &&mut Napis| {
            let wys = n.wys().max(s.wys());
            s.x0 - n.x1 < wys * 1.1 && s.x0 > n.x0 && ((s.y0 + s.y1) - (n.y0 + n.y1)).abs() < wys
        };
        if let Some(n) = v.iter_mut().find(pasuje) {
            (n.x1, n.y0, n.y1) = (s.x1, n.y0.min(s.y0), n.y1.max(s.y1));
            n.tekst += " ";
            n.tekst += &s.tekst;
        } else {
            v.push(s);
        }
    }
    v
}

/// Same litery i cyfry; ogonki i kreski z ekranu bywają niedoczytane, więc nie liczą się wcale.
fn proste(s: &str) -> Vec<char> {
    let bez = |c| "ąćęłńóśźż".chars().zip("acelnoszz".chars()).find(|p| p.0 == c).map_or(c, |p| p.1);
    s.to_lowercase().chars().filter(|c| c.is_alphanumeric()).map(bez).collect()
}
/// 1 = to samo, 0 = nic wspólnego.
fn podobne(a: &[char], b: &[char]) -> f32 {
    let mut w: Vec<usize> = (0..=b.len()).collect();
    for (i, x) in a.iter().enumerate() {
        let mut skos = w[0];
        w[0] = i + 1;
        for (j, y) in b.iter().enumerate() {
            let n = (w[j] + 1).min(w[j + 1] + 1).min(skos + (x != y) as usize);
            skos = std::mem::replace(&mut w[j + 1], n);
        }
    }
    1.0 - w[b.len()] as f32 / a.len().max(b.len()).max(1) as f32
}

/// Katalog nazw przygotowany do porównywania.
pub struct Katalog(Vec<(Vec<char>, usize)>);
impl Katalog {
    /// `ma_dane` wybiera właściwą kartę, gdy dwa tryby mają karty o tej samej nazwie.
    pub fn nowy(karty: &[Karta], ma_dane: impl Fn(u32) -> bool) -> Self {
        let mut v: Vec<_> = karty.iter().enumerate().map(|(i, k)| (proste(&k.nazwa), i)).filter(|n| n.0.len() >= 3).collect();
        v.sort_by_key(|n| !ma_dane(karty[n.1].nr));
        Katalog(v)
    }
    fn znajdz(&self, tekst: &str) -> Option<usize> {
        let t = proste(tekst);
        // Krótką nazwę, np. „DOOM”, musi przeczytać dokładnie, bo jedna litera robi z niej co innego.
        let prog = if t.len() < 6 { 0.99 } else { 0.84 };
        let mut naj: Option<(f32, usize)> = None;
        for (n, i) in self.0.iter().filter(|n| n.0.len().abs_diff(t.len()) <= 4) {
            let p = podobne(&t, n);
            if p >= prog && naj.is_none_or(|m| p > m.0) {
                naj = Some((p, *i));
            }
        }
        // Ostatnie słowo bywa w drugim rzędzie, zasłonięte albo niedoczytane, a i tak pasuje tylko jedna nazwa.
        let mut pelne = self.0.iter().filter(|n| t.len() >= 10 && n.0.starts_with(&t));
        naj.map(|n| n.1).or_else(|| pelne.next().filter(|p| pelne.all(|n| n.0 == p.0)).map(|p| p.1))
    }
}

#[cfg(test)]
pub fn pojedyncza(napisy: &[Napis], katalog: &Katalog) -> Option<usize> {
    trafione(napisy, katalog).first().map(|t| t.karta)
}
/// Tytuł karty na ekranie; długi zajmuje dwa rzędy.
struct Tytul {
    srodek: f32,
    gora: f32,
    dol: f32,
    wys: f32,
    karta: usize,
}
fn trafione(napisy: &[Napis], katalog: &Katalog) -> Vec<Tytul> {
    let mut v = vec![];
    // Drugi rząd znalezionej nazwy sam bywa początkiem innej: „Transmutacja: Pryzmatyczne” i „Pryzmatyczne Jajo”.
    let mut zajete = vec![];
    for (i, n) in napisy.iter().enumerate() {
        let nizej = napisy.iter().enumerate().filter(|(_, m)| m.y0 > n.y0 + n.wys() * 0.5 && m.y0 < n.y1 + n.wys() && (m.srodek() - n.srodek()).abs() < n.wys());
        if let Some((j, karta)) = nizej.filter_map(|(j, m)| Some((j, katalog.znajdz(&format!("{} {}", n.tekst, m.tekst))?))).next() {
            zajete.extend([i, j]);
            v.push(Tytul { srodek: n.srodek(), gora: n.y0, dol: napisy[j].y0, wys: n.wys(), karta });
        }
    }
    for (_, n) in napisy.iter().enumerate().filter(|(i, _)| !zajete.contains(i)) {
        if let Some(karta) = katalog.znajdz(&n.tekst) {
            v.push(Tytul { srodek: n.srodek(), gora: n.y0, dol: n.y0, wys: n.wys(), karta });
        }
    }
    v
}

/// Karta na ekranie: jej miejsce w katalogu i to, gdzie leży.
pub type Widoczna = (usize, &'static str);
/// Zwykle leżą trzy, ale bywają cztery, np. w wydarzeniu z Jhinem.
const TRZY: [&str; 3] = ["z lewej", "środkowa", "z prawej"];
const CZTERY: [&str; 4] = ["z lewej", "druga od lewej", "druga od prawej", "z prawej"];
/// Ile kart leży na stole, skoro widać te.
pub fn ile_lezy(v: &[Widoczna]) -> usize {
    if v.iter().any(|k| CZTERY[1..3].contains(&k.1)) { 4 } else { 3 }
}
/// Rozstaw kart, odczytany ze środków tytułów `xs`: nazwy miejsc, odstęp między kartami i to, jak bardzo coś się nie zgadza.
/// Karty leżą równo wokół środka ekranu, więc widać z tego także to, której brakuje, bo zasłoniła ją mysz.
fn rozstaw(o: &Obraz, xs: &[f32]) -> (Vec<&'static str>, f32, f32) {
    // Odstęp to zwykle jedna trzecia wysokości gry.
    let zwykle = o.h as f32 / WYS_PASA * 0.33;
    let mut naj = (vec![], zwykle, f32::MAX);
    for miejsca in [&TRZY[..], &CZTERY[..]] {
        for wybor in (0u32..1 << miejsca.len()).filter(|m| m.count_ones() as usize == xs.len() && xs.len() > 1) {
            let nr: Vec<usize> = (0..miejsca.len()).filter(|i| wybor >> i & 1 == 1).collect();
            let odstep = (xs[xs.len() - 1] - xs[0]) / (nr[nr.len() - 1] - nr[0]) as f32;
            let obok = |(x, i): (&f32, &usize)| (x - o.w as f32 / 2.0 - (*i as f32 - (miejsca.len() - 1) as f32 / 2.0) * odstep).abs() / odstep;
            let blad = xs.iter().zip(&nr).map(obok).fold(0.0, f32::max) + (odstep / zwykle - 1.0).abs();
            if blad < naj.2 {
                naj = (nr.iter().map(|i| miejsca[*i]).collect(), odstep, blad);
            }
        }
    }
    naj
}
/// Karty od lewej do prawej i środki ich tytułów na zdjęciu. Mniej niż dwie to na pewno nie wybór kart.
pub fn wybor(napisy: &[Napis], katalog: &Katalog, o: &Obraz) -> Vec<(Widoczna, P)> {
    let trafione = trafione(napisy, katalog);
    // Nazwa może paść też w opisie, ale tylko tytuły stoją w jednym rzędzie i daleko od siebie.
    let rzad = |t: &Tytul| -> Vec<(P, usize)> {
        let obok = |q: &&Tytul| q.gora - t.dol < t.wys * 1.2 && t.gora - q.dol < t.wys * 1.2;
        let mut v: Vec<_> = trafione.iter().filter(obok).map(|q| ((q.srodek, (q.gora + q.dol + q.wys) / 2.0), q.karta)).collect();
        v.sort_by(|a, b| a.0.0.total_cmp(&b.0.0));
        v.dedup_by(|b, a| b.0.0 - a.0.0 < t.wys * 6.0);
        v
    };
    let v = trafione.iter().map(rzad).max_by_key(|v| v.len()).unwrap_or_default();
    let (miejsca, _, blad) = rozstaw(o, &v.iter().map(|k| k.0.0).collect::<Vec<_>>());
    // Cztery nazwy w nierównych odstępach to nie karty, tylko przypadkowe napisy.
    if v.len() == 4 && blad > 0.5 {
        return vec![];
    }
    v.into_iter().zip(miejsca).map(|((p, k), gdzie)| ((k, gdzie), p)).collect()
}

/// Litera przy dolnej ramce karty, w pikselach ekranu.
#[derive(Clone, PartialEq, Debug)]
pub struct Znaczek {
    pub gdzie: &'static str,
    /// `None` = o tej karcie nic nie wiadomo.
    pub litera: Option<char>,
    pub x: f32,
    pub y: f32,
    pub promien: f32,
    /// Kolor ramki tej karty.
    pub ramka: u32,
}
/// Znaczki kart bez liter. Ramka karty kończy się 0,77 odstępu między kartami pod jej tytułem, a zaraz niżej jest przycisk wymiany.
pub fn znaczki(o: &Obraz, v: &[(Widoczna, P)]) -> Vec<Znaczek> {
    if v.is_empty() {
        return vec![];
    }
    let odstep = rozstaw(o, &v.iter().map(|k| k.1.0).collect::<Vec<_>>()).1;
    // Długi tytuł ma dwa rzędy, więc wysokość bierze się ze środkowego.
    let mut wys: Vec<f32> = v.iter().map(|k| k.1.1).collect();
    wys.sort_by(f32::total_cmp);
    let y = o.y as f32 + wys[(wys.len() - 1) / 2] + 0.72 * odstep;
    v.iter().map(|((_, gdzie), p)| Znaczek { gdzie, litera: None, x: o.x as f32 + p.0, y, promien: 0.075 * odstep, ramka: ramka(o, *p, odstep) }).collect()
}
/// Średni kolor bocznych ramek karty na wysokości tytułu: srebrny, złoty albo pryzmatyczny.
fn ramka(o: &Obraz, (x, y): P, odstep: f32) -> u32 {
    let (mut suma, mut ile) = ([0u32; 3], 0);
    for bok in [-0.425, 0.425] {
        for i in 0..80 {
            let (px, py) = ((x + (bok + 0.0025 * (i % 8) as f32 - 0.009) * odstep) as i32, (y + (i / 8 - 5) as f32 * 0.012 * odstep) as i32);
            if (0..o.w).contains(&px) && (0..o.h).contains(&py) && let Some(k) = o.bgra.get(((py * o.w + px) * 4) as usize..).and_then(|b| b.first_chunk::<3>()) {
                (0..3).for_each(|i| suma[i] += k[i] as u32);
                ile += 1;
            }
        }
    }
    let k = suma.map(|s| s / ile.max(1));
    // Za ciemny kolor to tło, a nie ramka.
    if k.iter().sum::<u32>() < 180 { 0xB59A6A } else { k[2] << 16 | k[1] << 8 | k[0] }
}
/// Nowy odczyt poprawia litery na ekranie; przy każdej jest liczba odczytów, w których jej karty nie było widać, bo zasłoniła ją mysz.
pub fn odswiez(litery: &mut Vec<(Znaczek, u8)>, nowe: Vec<Znaczek>) {
    let nic = nowe.is_empty();
    litery.iter_mut().for_each(|l| l.1 += 1);
    for n in nowe {
        match litery.iter_mut().find(|l| l.0.gdzie == n.gdzie) {
            Some(l) => {
                // Czytnik co raz myli się o parę pikseli, a tytuł w dwóch rzędach przesuwa środek o pół rzędu; litera nie powinna drżeć.
                let stoi = (l.0.x - n.x).abs().max((l.0.y - n.y).abs()) < n.promien * 0.6;
                *l = (if stoi { Znaczek { litera: n.litera, ..l.0.clone() } } else { n }, 0);
            }
            None => litery.push((n, 0)),
        }
    }
    // Gdy nie widać żadnej, to raczej już po wyborze.
    let cierpliwosc = if nic { 2 } else { 4 };
    litery.retain(|l| l.1 < cierpliwosc);
}

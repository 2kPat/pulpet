//! Menu pod prawym przyciskiem: biała karteczka jak dymek, sześć rysunków do kliknięcia i małe wiersze pod nimi.
//! „Opcje” to jej druga strona: przełączniki, które klika się najczęściej.
//! Ma własne okienko, więc zwierzak pod nim żyje dalej, a inne programy nie tracą klawiatury. Moduł jest częścią `okna.rs`.
use super::{
    przybornik::{Narzedzie, rysuj_narzedzie},
    *,
};
use crate::{dymek::{CZCIONKA, GRUBA, Napis, OGONEK, uloz, wpisz}, rysunek::KREDKI, rzeczy::{self, Rzecz}, szkielet::{rysuj_domek, serce, srodek_glowy}};
use tiny_skia::{PixmapPaint, Transform};
use windows::Win32::UI::Input::KeyboardAndMouse::*;

const TUSZ: u32 = 0x14261D;
const SZARY: u32 = 0x5C6963;
const ZIELEN: u32 = 0x3FA66B;
/// Wymiary w punktach: kafelek, odstęp między nimi, brzeg karteczki, wiersz z imieniem i wiersz na dole.
const KAFEL: P = (94.0, 84.0);
const ODSTEP: f32 = 4.0;
/// Szerokość lewej kolumny przełączników i to, co w wierszu nie jest nazwą.
const LEWA: f32 = 133.0;
const BEZ_NAZWY: f32 = 45.0;
const NAZWA: f32 = 12.1;
const BRZEG: f32 = 10.0;
const GORA: f32 = 38.0;
const DOL: f32 = 40.0;
/// Guziki „Przewietrz komputer” i „Odłóż ikony” między kafelkami a dolnym wierszem.
const PASEK: f32 = 34.0;
const PRZEWIETRZ: f32 = 164.0;
const SZER: f32 = 2.0 * BRZEG + 3.0 * KAFEL.0 + 2.0 * ODSTEP;
const WYS: f32 = GORA + 2.0 * KAFEL.1 + ODSTEP + PASEK + DOL;
/// Bok rysunku na kafelku.
const RYSUNEK: f32 = 52.0;
/// Ile sekund karteczka rośnie i znika.
const WEJSCIE: f32 = 0.16;
const WYJSCIE: f32 = 0.10;
/// Tyle trwa zmiana strony; dopiero po `PEWNY` strona przyjmuje kliknięcia, żeby podwójny klik nic nie przełączył.
const STRONA: f32 = 0.18;
const PEWNY: f32 = 0.35;
/// Po tylu sekundach bez ruchu myszy nad karteczką znika sama.
const BEZ_MYSZY: f32 = 15.0;

/// Po jednej liczbie od 0 do 1 na guzik.
type Stany = [f32; 12];
#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum Guzik {
    Nakarm,
    Przepros,
    /// Numer zabawki gatunku.
    Baw(usize),
    Skoncz,
    Rysuj,
    Chowany,
    Sniezka,
    DoSiebie,
    ChodzTu,
    PokazDomek,
    Opcje,
    Przewietrz,
    OdlozIkony,
    Domek(bool),
    Cisza(bool),
    Schowaj,
    Pokaz,
    Zakoncz,
    /// Włączona i czy da się ją teraz przełączyć.
    Przelacz(Opcja, bool, bool),
    Wroc,
    Wszystkie,
}
use Guzik::*;
impl Guzik {
    fn nazwa(self) -> &'static str {
        match self {
            Nakarm => "Nakarm",
            Przepros => "Przeproś",
            Baw(_) => "Pobaw się",
            Skoncz => "Skończ",
            Rysuj => "Narysuj coś",
            Chowany => "Chowany",
            Sniezka => "Śnieżka",
            DoSiebie => "Do siebie",
            ChodzTu => "Chodź tu",
            PokazDomek => "Pokaż domek",
            Opcje => "Opcje",
            Przewietrz => "Przewietrz komputer",
            OdlozIkony => "Odłóż ikony",
            Domek(_) => "Domek",
            Cisza(_) => "Cisza",
            Schowaj => "Schowaj",
            Pokaz => "Pokaż",
            Zakoncz => "Zakończ",
            Przelacz(o, ..) => o.nazwa(),
            Wroc => "‹ Wróć",
            Wszystkie => "Wszystkie ustawienia",
        }
    }
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum Opcja {
    Snieg,
    ZabawyNaSniegu,
    Filmy,
    Muzyka,
    Dzwieki,
    Napisy,
    PelnyEkran,
    Obrazki,
    Kursor,
    Ikony,
    Okna,
    #[cfg(feature = "liga")]
    Liga,
    #[cfg(not(feature = "liga"))]
    Pytania,
}
impl Opcja {
    fn nazwa(self) -> &'static str {
        match self {
            Opcja::Snieg => "Śnieg",
            Opcja::ZabawyNaSniegu => "Zabawy na śniegu",
            Opcja::Filmy => "Ogląda filmy",
            Opcja::Muzyka => "Słucha muzyki",
            Opcja::Dzwieki => "Dźwięki",
            Opcja::Napisy => "Napisy piosenek",
            Opcja::PelnyEkran => "Na pełnym ekranie",
            Opcja::Obrazki => "Obrazki",
            Opcja::Kursor => "Łapie kursor",
            Opcja::Ikony => "Rusza ikonami",
            Opcja::Okna => "Rusza oknami",
            #[cfg(feature = "liga")]
            Opcja::Liga => "Ogląda ligę",
            #[cfg(not(feature = "liga"))]
            Opcja::Pytania => "Zadaje pytania",
        }
    }
    fn pole(self, u: &mut Ustawienia) -> &mut bool {
        match self {
            Opcja::Snieg => &mut u.snieg,
            Opcja::ZabawyNaSniegu => &mut u.zabawy_na_sniegu,
            Opcja::Filmy => &mut u.oglada,
            Opcja::Muzyka => &mut u.slucha,
            Opcja::Dzwieki => &mut u.dzwieki,
            Opcja::Napisy => &mut u.napisy,
            Opcja::PelnyEkran => &mut u.na_pelnym_ekranie,
            Opcja::Obrazki => &mut u.obrazki,
            Opcja::Kursor => &mut u.lapie_kursor,
            Opcja::Ikony => &mut u.rusza_ikony,
            Opcja::Okna => &mut u.rusza_okna,
            #[cfg(feature = "liga")]
            Opcja::Liga => &mut u.liga_oglada,
            #[cfg(not(feature = "liga"))]
            Opcja::Pytania => &mut u.pytania,
        }
    }
    fn ustaw(self, u: &mut Ustawienia, tak: bool) {
        *self.pole(u) = tak;
        // Przy opadzie „Wcale” sam przełącznik nic by nie zmienił.
        if self == Opcja::Snieg && tak && !u.sniezy() {
            u.opad = Ustawienia::default().opad;
        }
    }
}
/// Druga strona karteczki. Poza zimą zamiast śniegu są filmy i muzyka.
fn opcje(z: &Silnik, zima: bool) -> Vec<Guzik> {
    let pierwsze = if zima { [Opcja::Snieg, Opcja::ZabawyNaSniegu] } else { [Opcja::Filmy, Opcja::Muzyka] };
    #[cfg(feature = "liga")]
    let ostatnia = Opcja::Liga;
    #[cfg(not(feature = "liga"))]
    let ostatnia = Opcja::Pytania;
    let (mut u, sniezy) = (z.ust.clone(), z.ust.sniezy());
    pierwsze.into_iter().chain([Opcja::Dzwieki, Opcja::Napisy, Opcja::Obrazki, Opcja::PelnyEkran, Opcja::Kursor, Opcja::Ikony, Opcja::Okna, ostatnia]).map(|o| {
        let (wl, da_sie) = match o {
            Opcja::Snieg => (sniezy, true),
            // Bez śniegu nie ma się na czym bawić.
            Opcja::ZabawyNaSniegu => (sniezy && u.zabawy_na_sniegu, sniezy),
            _ => (*o.pole(&mut u), true),
        };
        Przelacz(o, wl, da_sie)
    }).chain([Wroc, Wszystkie]).collect()
}
/// Sześć kafelków, pasek z dwoma guzikami i mały wiersz. Kafelek ustępuje temu, co jest teraz ważniejsze.
fn guziki(z: &Silnik) -> Vec<Guzik> {
    // Kropka lasera jest za mała na rysunek, więc kot dostaje kłębek.
    let zabawka = z.g.zabawki.iter().position(|(r, _)| *r != Rzecz::Laser).unwrap_or(0);
    vec![
        if z.zly() { Przepros } else { Nakarm },
        if z.zabawa_trwa() { Skoncz } else { Baw(zabawka) },
        Rysuj,
        if z.zima { Sniezka } else { Chowany },
        if !z.ust.domek { PokazDomek } else if z.w_domku() { ChodzTu } else { DoSiebie },
        Opcje,
        Przewietrz,
        OdlozIkony,
        Domek(z.ust.domek),
        Cisza(z.ust.cisza),
        if z.ust.ukryty { Pokaz } else { Schowaj },
        Zakoncz,
    ]
}
/// Środek i połowy boków guzika, w punktach od rogu karteczki.
fn miejsce(opcje: bool, i: usize) -> (P, P) {
    if opcje {
        // Dłuższe nazwy stoją w szerszej, prawej kolumnie.
        let wys = (WYS - GORA - DOL) / 5.0;
        let (x, szer) = if i % 2 == 0 { (BRZEG, LEWA) } else { (BRZEG + LEWA, SZER - 2.0 * BRZEG - LEWA) };
        return match i {
            0..10 => ((x + szer / 2.0, GORA + wys * ((i / 2) as f32 + 0.5)), (szer / 2.0, wys / 2.0)),
            10 => ((BRZEG + 31.0, WYS - DOL / 2.0 + 1.0), (31.0, 15.0)),
            _ => ((SZER - BRZEG - 80.0, WYS - DOL / 2.0 + 1.0), (80.0, 15.0)),
        };
    }
    let (kol, rzad) = ((i % 3) as f32, (i / 3) as f32);
    if i < 6 {
        let (kx, ky) = KAFEL;
        return ((BRZEG + kx * (kol + 0.5) + ODSTEP * kol, GORA + ky * (rzad + 0.5) + ODSTEP * rzad), (kx / 2.0, ky / 2.0));
    }
    if i < 8 {
        // „Przewietrz komputer” to dłuższa nazwa.
        let (x, szer) = if i == 6 { (BRZEG, PRZEWIETRZ) } else { (BRZEG + PRZEWIETRZ + ODSTEP, SZER - 2.0 * BRZEG - PRZEWIETRZ - ODSTEP) };
        return ((x + szer / 2.0, WYS - DOL - PASEK / 2.0 + 2.0), (szer / 2.0, 15.0));
    }
    let szer = (SZER - 2.0 * BRZEG) / 4.0;
    ((BRZEG + szer * (i as f32 - 7.5), WYS - DOL / 2.0 + 1.0), (szer / 2.0, 15.0))
}
/// Lewy górny róg okienka `w`×`h`, położenie ogonka i czy karteczka wisi pod celem. `cel` to punkt nad głową i pod łapkami.
fn uloz_na_ekranie((w, h): P, cel: (P, P), e: &Prostokat) -> (P, f32, bool) {
    let (g, d) = cel;
    let pod = g.1 - h < e.y0 && d.1 + h <= e.y1;
    let y = if pod { d.1 } else { g.1 - h };
    let rog = (g.0 - w / 2.0).clamp(e.x0 + 4.0, (e.x1 - w - 4.0).max(e.x0 + 4.0)).round();
    ((rog, y.min(e.y1 - h).max(e.y0).round()), (g.0 - rog) / w, pod)
}

/// Wszystko, co widać na karteczce; zbierane raz, przy otwarciu.
struct Tresc {
    imie: String,
    humor: Option<&'static str>,
    opcje: bool,
    guziki: Vec<Guzik>,
    obrazki: Vec<Pixmap>,
    dpi: f32,
    ogonek: f32,
    pod: bool,
}
impl Tresc {
    fn nowa(z: &Silnik, dpi: f32) -> Self {
        let guziki = guziki(z);
        Tresc {
            imie: if z.ust.imie.trim().is_empty() { t(z.g.nazwa) } else { z.ust.imie.trim() }.into(),
            humor: z.ust.emocje.then(|| z.humor()),
            opcje: false,
            obrazki: guziki[..6].iter().map(|g| obrazek(*g, z, dpi)).collect(),
            guziki,
            dpi,
            ogonek: 0.5,
            pod: false,
        }
    }
    fn rozmiar(&self) -> P {
        ((SZER * self.dpi).round() + 8.0, ((WYS + OGONEK) * self.dpi).round() + 8.0)
    }
    /// Róg karteczki względem okienka; z ogonkiem na górze stoi niżej.
    fn rog(&self) -> P {
        (4.0, if self.pod { (OGONEK * self.dpi).round() + 5.0 } else { 3.0 })
    }
    /// Koniec ogonka, z niego karteczka wyrasta.
    fn czubek(&self) -> P {
        let (w, h) = self.rozmiar();
        let kat = 4.0 + 27.0 * self.dpi;
        ((w * self.ogonek).clamp(kat, w - kat), if self.pod { 5.0 } else { h - 5.0 })
    }
    /// Punkt względem okienka, w pikselach.
    fn trafiony(&self, p: P) -> Option<usize> {
        let (r, d) = (self.rog(), self.dpi);
        let p = ((p.0 - r.0) / d, (p.1 - r.1) / d);
        (0..self.guziki.len()).find(|i| {
            let (s, pol) = miejsce(self.opcje, *i);
            !matches!(self.guziki[*i], Przelacz(_, _, false)) && (p.0 - s.0).abs() <= pol.0 && (p.1 - s.1).abs() <= pol.1
        })
    }
    /// `uniesione`: jak bardzo każdy guzik jest pod kursorem, `wcisniety`: który jest pod palcem.
    /// `suwaki`: gdzie są gałki przełączników, `strona`: 1 = nowa strona już cała wjechała.
    fn maluj(&self, uniesione: &Stany, wcisniety: Option<usize>, suwaki: &Stany, strona: f32) -> Pixmap {
        let (dpi, r) = (self.dpi, self.rog());
        let (w, h) = self.rozmiar();
        let mut pm = crate::dymek::pusty(w, h, dpi, self.czubek().0 / w);
        if self.pod {
            let prosty = std::mem::replace(&mut pm, Pixmap::new(w as u32, h as u32).unwrap());
            pm.draw_pixmap(0, 0, prosty.as_ref(), &PixmapPaint::default(), Transform::from_row(1.0, 0.0, 0.0, -1.0, 0.0, h), None);
        }
        let mut kartka = std::mem::replace(&mut pm, Pixmap::new(w as u32, h as u32).unwrap());
        let na = |p: P| (r.0 + p.0 * dpi, r.1 + p.1 * dpi);
        let t = Transform::from_row(dpi, 0.0, 0.0, dpi, r.0, r.1);
        self.naglowek(&mut pm, na((SZER / 2.0, GORA / 2.0 + 2.0)));
        for (i, g) in self.guziki.iter().enumerate() {
            let ((x, y), (px, py)) = miejsce(self.opcje, i);
            let (u, wcis) = (uniesione[i], wcisniety == Some(i));
            let mut p = Plotno::nowe(&mut pm, t);
            if let Przelacz(o, _, da_sie) = *g {
                self.przelacznik(&mut pm, o, na((x, y)), (px, py), u, wcis, suwaki[i], da_sie);
                continue;
            }
            if i >= 6 {
                self.maly(&mut pm, *g, na((x, y)), px * 2.0 - 4.0, u, wcis);
                continue;
            }
            // Pod palcem kafelek siada i się spłaszcza, pod kursorem odrywa się od kartki.
            let (sx, sy, w_gore) = if wcis { (0.98f32, 0.94, 0.0) } else { (1.0, 1.0, 2.5 * u) };
            if !wcis {
                p.wypelnij(&prostokat(x, y + 1.0, px - 2.0, py - 1.0, 14.0), alfa(TUSZ, 0.16 * u));
            }
            p.wypelnij(&prostokat(x, y - w_gore + py * (1.0 - sy), px * sx, py * sy, 14.0), alfa(if wcis { 0xFFD968 } else { 0xFFEAB0 }, u));
            let o = &self.obrazki[i];
            let (bok, sr) = (o.width() as f32, na((x, y - if wcis { 7.0 } else { 10.0 + w_gore * 1.4 })));
            let (bx, by) = ((sr.0 - bok / 2.0).round(), (sr.1 - bok / 2.0).round());
            if wcis {
                let t = Transform::from_row(sx, 0.0, 0.0, sy, sr.0 - sx * bok / 2.0, sr.1 - sy * bok / 2.0);
                pm.draw_pixmap(0, 0, o.as_ref(), &PixmapPaint { quality: tiny_skia::FilterQuality::Bilinear, ..Default::default() }, t, None);
            } else {
                pm.draw_pixmap(bx as i32, by as i32, o.as_ref(), &PixmapPaint::default(), Transform::identity(), None);
            }
            let n = na_szerokosc(&CZCIONKA, crate::jezyk::t(g.nazwa()), 13.2 * dpi, (KAFEL.0 - 9.0) * dpi);
            let s = na((x, y + 29.0 - w_gore + if wcis { 1.5 } else { 0.0 }));
            wpisz(&mut pm, n.czcionka, &n.uklad, (s.0 - n.w / 2.0, s.1 - n.h / 2.0), |_| TUSZ);
        }
        // Druga strona wjeżdża z prawej, a pierwsza wraca z lewej.
        let k = 1.0 - (1.0 - strona).powi(3);
        let bok = if self.opcje { 16.0 } else { -16.0 } * dpi * (1.0 - k);
        kartka.draw_pixmap(bok.round() as i32, 0, pm.as_ref(), &PixmapPaint { opacity: k, ..Default::default() }, Transform::identity(), None);
        kartka
    }
    /// Nazwa po lewej, przełącznik po prawej.
    fn przelacznik(&self, pm: &mut Pixmap, o: Opcja, (cx, cy): P, (px, py): P, u: f32, wcis: bool, wl: f32, da_sie: bool) {
        let d = self.dpi;
        let mut p = Plotno::nowe(pm, Transform::from_row(d, 0.0, 0.0, d, cx, cy));
        p.wypelnij(&prostokat(0.0, 0.0, px - 2.0, py - 2.0, 11.0), alfa(if wcis { 0xFFD968 } else { 0xFFEAB0 }, u));
        let blady = if da_sie { 1.0 } else { 0.35 };
        let x = px - 20.0;
        p.wypelnij(&prostokat(x, 0.0, 13.0, 8.0, 8.0), alfa(miks(0x84928B, ZIELEN, wl), blady));
        // Pod palcem gałka się rozciąga.
        p.wypelnij(&prostokat(x + lerp(-5.0, 5.0, wl), 0.0, if wcis { 7.0 } else { 5.8 }, 5.8, 5.8), 0xFFFFFF);
        let n = na_szerokosc(&CZCIONKA, t(o.nazwa()), NAZWA * d, (2.0 * px - BEZ_NAZWY) * d);
        wpisz(pm, n.czcionka, &n.uklad, (cx - (px - 8.0) * d, cy - n.h / 2.0), |_| if da_sie { TUSZ } else { 0xA3AFA9 });
    }
    /// „Reksio · w świetnym humorze”; za długie imię dostaje wielokropek.
    fn naglowek(&self, pm: &mut Pixmap, (cx, cy): P) {
        let d = self.dpi;
        let (tytul, humor) = if self.opcje { (t("Opcje"), None) } else { (&*self.imie, self.humor) };
        let jest_humor = humor.is_some();
        let humor = uloz(&CZCIONKA, &humor.map_or(String::new(), |h| format!("· {}", t(h))), 14.0 * d, f32::MAX);
        let odstep = if jest_humor { 5.0 * d } else { 0.0 };
        let miejsce = (SZER - 28.0) * d - humor.w - odstep;
        let mut znaki: Vec<char> = tytul.chars().collect();
        let mut imie = uloz(&GRUBA, tytul, 16.0 * d, f32::MAX);
        let rozmiar = (16.0 * d * miejsce / imie.w.max(1.0)).clamp(13.0 * d, 16.0 * d);
        if rozmiar < 16.0 * d {
            imie = uloz(&GRUBA, tytul, rozmiar, f32::MAX);
        }
        while imie.w > miejsce && znaki.pop().is_some() {
            imie = uloz(&GRUBA, &format!("{}…", znaki.iter().collect::<String>().trim_end()), rozmiar, f32::MAX);
        }
        let x = cx - (imie.w + odstep + humor.w) / 2.0;
        // Mniejsze litery stoją na tej samej linii co większe.
        let linia = |n: &Napis| n.uklad.lines().and_then(|l| l.first()).map_or(0.0, |l| l.baseline_y);
        let y = cy - imie.h / 2.0;
        wpisz(pm, imie.czcionka, &imie.uklad, (x, y), |_| TUSZ);
        if jest_humor {
            wpisz(pm, humor.czcionka, &humor.uklad, (x + imie.w + odstep, y + (linia(&imie) - linia(&humor)).round()), |_| SZARY);
        }
    }
    /// Słowo z dolnego wiersza; to, co się włącza, ma przed sobą kółko, a włączone ma w nim ptaszka.
    fn maly(&self, pm: &mut Pixmap, g: Guzik, (cx, cy): P, szer: f32, u: f32, wcis: bool) {
        let d = self.dpi;
        let stan = if let Domek(w) | Cisza(w) = g { Some(w) } else { None };
        let kolko = if stan.is_some() { 16.0 * d } else { 0.0 };
        let n = na_szerokosc(&CZCIONKA, t(g.nazwa()), 13.0 * d, szer * d - kolko - 4.0 * d);
        let mut p = Plotno::nowe(pm, Transform::identity());
        p.wypelnij(&prostokat(cx, cy, szer * d / 2.0, 13.0 * d, 13.0 * d), alfa(if wcis { 0xFFD968 } else { 0xFFEAB0 }, if matches!(g, Przewietrz | OdlozIkony) { u.max(0.45) } else { u }));
        let (x, k) = (cx - (n.w + kolko) / 2.0, miks(if stan == Some(true) || matches!(g, Przewietrz | OdlozIkony) { TUSZ } else { SZARY }, TUSZ, u));
        if let Some(wl) = stan {
            p.przesun(x + 5.5 * d, cy);
            p.skaluj(d, d, 0.0, 0.0);
            if wl {
                p.elipsa(0.0, 0.0, 6.0, 6.0, TUSZ);
                p.linia(&[(-2.7, 0.2), (-0.8, 2.2), (2.8, -2.0)], 1.7, 0xFFFFFF);
            } else {
                p.obrysuj(&crate::plotno::elipsa(0.0, 0.0, 5.2, 5.2).unwrap(), 1.5, k);
            }
        }
        wpisz(pm, n.czcionka, &n.uklad, (x + kolko, cy - n.h / 2.0), |_| k);
    }
}
/// Za długi napis maleje, aż się zmieści.
fn na_szerokosc(czcionka: &'static fontdue::Font, tekst: &str, rozmiar: f32, max: f32) -> Napis {
    let n = uloz(czcionka, tekst, rozmiar, f32::MAX);
    if n.w <= max { n } else { uloz(czcionka, tekst, rozmiar * max / (n.w + 1.0), f32::MAX) }
}

// ---------- Rysunki na kafelkach ----------
fn obrazek(g: Guzik, z: &Silnik, dpi: f32) -> Pixmap {
    let k = z.postac();
    let poza = Poza { czas: 0.4, stroj: z.ust.stroj, patrz: (0.2, 0.1), typ: z.usposobienie(), ..Default::default() };
    let zwierzak = |p: &mut Plotno, z: &Poza| rysuj(p, k, z);
    naklejony(dpi, |p| match g {
        Nakarm => rzeczy::mala(p, z.je()[0], 0.4),
        Baw(i) => rzeczy::mala(p, z.g.zabawki[i].0, 0.4),
        Sniezka => rzeczy::mala(p, Rzecz::Sniezka, 0.4),
        Przepros => {
            serce(p, 0.0, 0.0, 26.0, 0xF25353);
            p.elipsa(-13.0, -13.0, 5.5, 4.0, alfa(0xFFFFFF, 0.55));
            p.obroc(-32.0, 3.0, 2.0);
            p.wypelnij(&prostokat(3.0, 2.0, 17.0, 6.5, 6.5), 0xF6D3A2);
            p.wypelnij(&prostokat(3.0, 2.0, 6.0, 6.5, 0.5), 0xE8B87E);
            for (x, y) in [(1.0, 0.0), (5.0, 0.0), (1.0, 4.0), (5.0, 4.0)] {
                p.elipsa(x, y, 0.9, 0.9, 0xB98650);
            }
        }
        Skoncz => {
            // Flaga na mecie.
            p.linia(&[(-20.0, -25.0), (-20.0, 28.0)], 4.5, 0xC98A4B);
            let flaga = prostokat(3.0, -10.0, 21.0, 15.0, 2.0);
            p.wypelnij(&flaga, 0xFFFFFF);
            p.przytnij(&flaga, |p| {
                for i in (0..12).filter(|i| (i % 4 + i / 4) % 2 == 0) {
                    p.wypelnij(&prostokat(-12.75 + 10.5 * (i % 4) as f32, -20.0 + 10.0 * (i / 4) as f32, 5.25, 5.0, 0.0), 0x33363D);
                }
            });
            p.obrysuj(&flaga, 1.6, 0x33363D);
        }
        Rysuj => {
            p.linia(&[(-30.0, 24.0), (-22.0, 14.0), (-17.0, 25.0), (-8.0, 15.0), (-6.0, 23.0)], 4.6, KREDKI[4]);
            p.przesun(-4.0, 22.0);
            p.obroc(-138.0, 0.0, 0.0);
            p.skaluj(1.15, 1.0, 0.0, 0.0);
            rysuj_narzedzie(p, Narzedzie::Olowek, KREDKI[4]);
        }
        Chowany => {
            // Sama głowa wygląda zza okna.
            let (x, y) = srodek_glowy(k, &poza);
            p.przytnij(&prostokat(0.0, -100.0, 62.0, 112.0, 0.0), |p| p.grupa(|p| {
                p.przesun(-x, -y);
                zwierzak(p, &poza);
            }));
            p.wypelnij(&prostokat(0.0, 26.0, 62.0, 15.0, 5.0), 0x4B93D8);
            for i in 0..3 {
                p.elipsa(48.0 - 13.0 * i as f32, 26.0, 4.0, 4.0, 0xFFFFFF);
            }
        }
        DoSiebie | PokazDomek => {
            p.przesun(-OS, -110.0);
            rysuj_domek(p, k, 0.4, None);
        }
        ChodzTu => {
            p.przesun(-OS, -110.0);
            zwierzak(p, &Poza { radosc: 1.0, ..poza });
        }
        // Zębatka.
        _ => {
            for i in 0..8 {
                p.grupa(|p| {
                    p.obroc(45.0 * i as f32, 0.0, 0.0);
                    p.wypelnij(&prostokat(0.0, -23.0, 6.0, 7.5, 2.5), 0x4B93D8);
                });
            }
            p.elipsa(0.0, 0.0, 22.5, 22.5, 0x4B93D8);
            p.elipsa(0.0, 0.0, 16.0, 16.0, 0x7DB6EA);
            p.elipsa(0.0, 0.0, 8.0, 8.0, 0xFFFFFF);
        }
    })
}
/// Rysuje dwa razy: najpierw mierzy, a potem wypełnia kwadrat, żeby ziarenko i buda były na kafelkach tak samo duże.
fn naklejony(dpi: f32, f: impl Fn(&mut Plotno)) -> Pixmap {
    const PROBA: u32 = 440;
    let pol = PROBA as f32 / 2.0;
    let mut proba = Pixmap::new(PROBA, PROBA).unwrap();
    f(&mut Plotno::nowe(&mut proba, Transform::from_translate(pol, pol)));
    let (mut a, mut b) = ((pol, pol), (pol, pol));
    for (i, _) in proba.pixels().iter().enumerate().filter(|(_, q)| q.alpha() > 40) {
        let (x, y) = ((i as u32 % PROBA) as f32, (i as u32 / PROBA) as f32);
        (a, b) = ((a.0.min(x), a.1.min(y)), (b.0.max(x + 1.0), b.1.max(y + 1.0)));
    }
    let bok = (RYSUNEK * dpi).round();
    let s = (bok - 4.0 * dpi) / (b.0 - a.0).max(b.1 - a.1).max(1.0);
    let mut pm = Pixmap::new(bok as u32, bok as u32).unwrap();
    let sr = ((a.0 + b.0) / 2.0 - pol, (a.1 + b.1) / 2.0 - pol);
    f(&mut Plotno::nowe(&mut pm, Transform::from_row(s, 0.0, 0.0, s, bok / 2.0 - sr.0 * s, bok / 2.0 - sr.1 * s)));
    naklejka(&pm, 1.5 * dpi)
}

// ---------- Okienko ----------
pub(super) struct Karteczka {
    pub o: Okienko,
    pub drugi: bool,
    t: Tresc,
    rog: P,
    nad: Option<usize>,
    wcisniety: Option<usize>,
    uniesione: Stany,
    suwaki: Stany,
    /// Sekundy od zmiany strony.
    od_zmiany: f32,
    /// 0 = nie ma jej, 1 = cała.
    otwarcie: f32,
    pub zamyka: bool,
    mysz: P,
    bez_myszy: f32,
    /// Program, który był z przodu, gdy karteczka już stała.
    z_przodu: Option<HWND>,
    do_siadu: f32,
    narysowane: Option<(Stany, Option<usize>, f32, Stany, f32)>,
}
impl Karteczka {
    fn nowa(t: Tresc, drugi: bool, cel: (P, P), e: &Prostokat) -> Option<Self> {
        let o = Okienko::nowe(w!("ZwierzakDodatek"), w!("Menu")).ok()?;
        let mut m = Karteczka { o, drugi, rog: (0.0, 0.0), t, nad: None, wcisniety: None, uniesione: [0.0; 12], suwaki: [0.0; 12], od_zmiany: 9.0, otwarcie: 0.0, zamyka: false, mysz: kursor(), bez_myszy: 0.0, z_przodu: None, do_siadu: 4.0, narysowane: None };
        (m.rog, m.t.ogonek, m.t.pod) = uloz_na_ekranie(m.t.rozmiar(), cel, e);
        // Karteczkę otwiera mysz, więc z klawiatury bierze tylko Esc. Strzałki i Enter należą do programu, w którym ktoś pisze.
        let _ = unsafe { RegisterHotKey(Some(m.o.h), 1, Default::default(), VK_ESCAPE.0 as u32) };
        Some(m)
    }
    /// Znika w ułamku sekundy, ale mysz i klawiaturę oddaje od razu.
    fn zamknij(&mut self) {
        if !std::mem::replace(&mut self.zamyka, true) {
            MENU.store(false, Relaxed);
            (self.nad, self.wcisniety) = (None, None);
            self.o.na_wylot(true);
            let _ = unsafe { UnregisterHotKey(Some(self.o.h), 1) };
        }
    }
    /// Zbiera przełączniki od nowa; nowa strona pokazuje je od razu na swoich miejscach.
    fn strona(&mut self, z: &Silnik, opcje: bool) {
        if std::mem::replace(&mut self.t.opcje, opcje) != opcje {
            self.od_zmiany = 0.0;
            (self.nad, self.uniesione) = (None, [0.0; 12]);
        }
        self.t.guziki = if opcje { self::opcje(z, crate::panel::zima()) } else { guziki(z) };
        if !opcje {
            self.t.obrazki = self.t.guziki[..6].iter().map(|g| obrazek(*g, z, self.t.dpi)).collect();
        }
        if self.od_zmiany == 0.0 {
            self.suwaki = std::array::from_fn(|i| self.cel_suwaka(i));
        }
    }
    fn cel_suwaka(&self, i: usize) -> f32 {
        matches!(self.t.guziki.get(i), Some(Przelacz(_, true, _))) as u8 as f32
    }
    fn pod_kursorem(&self, k: P) -> Option<usize> {
        if self.od_zmiany < PEWNY {
            return None;
        }
        self.t.trafiony((k.0 - self.rog.0, k.1 - self.rog.1))
    }
    fn zawiera(&self, k: P) -> bool {
        let (r, (w, h)) = (self.rog, self.t.rozmiar());
        (r.0..r.0 + w).contains(&k.0) && (r.1..r.1 + h).contains(&k.1)
    }
    /// Zwraca false, gdy już całkiem zniknęła.
    fn krok(&mut self, dt: f32) -> bool {
        self.otwarcie = (self.otwarcie + if self.zamyka { -dt / WYJSCIE } else { dt / WEJSCIE }).clamp(0.0, 1.0);
        self.od_zmiany += dt;
        for i in 0..12 {
            let cele = [(self.nad == Some(i)) as u8 as f32, self.cel_suwaka(i)];
            for (u, cel) in [&mut self.uniesione[i], &mut self.suwaki[i]].into_iter().zip(cele) {
                *u += (cel - *u) * (1.0 - (-32.0 * dt).exp());
                if (*u - cel).abs() < 0.02 {
                    *u = cel;
                }
            }
        }
        self.pokaz();
        !self.zamyka || self.otwarcie > 0.0
    }
    fn pokaz(&mut self) {
        let wcisniety = self.wcisniety.filter(|_| self.nad == self.wcisniety);
        let strona = if crate::panel::ruch_wylaczony() { 1.0 } else { (self.od_zmiany / STRONA).min(1.0) };
        let teraz = Some((self.uniesione, wcisniety, self.otwarcie, self.suwaki, strona));
        if self.narysowane != teraz {
            self.narysowane = teraz;
            let mut pm = self.t.maluj(&self.uniesione, wcisniety, &self.suwaki, strona);
            if self.otwarcie < 1.0 {
                pm = wyrasta(&pm, self.t.czubek(), self.otwarcie);
            }
            self.o.pokaz(&pm, self.rog.0, self.rog.1, (self.otwarcie * 2.5).min(1.0));
        }
    }
}
/// Karteczka w trakcie rośnięcia z końca ogonka, z łagodnym końcem.
fn wyrasta(pm: &Pixmap, (x, y): P, t: f32) -> Pixmap {
    let s = 0.55 + 0.45 * (1.0 - (1.0 - t).powi(3));
    let mut maly = Pixmap::new(pm.width(), pm.height()).unwrap();
    maly.draw_pixmap(0, 0, pm.as_ref(), &PixmapPaint { quality: tiny_skia::FilterQuality::Bilinear, ..Default::default() }, Transform::from_row(s, 0.0, 0.0, s, x * (1.0 - s), y * (1.0 - s)), None);
    maly
}

impl App {
    /// Prawy klik w okienko `h`. Drugi raz w tego samego zwierzaka zamyka.
    pub(super) fn otworz_menu(&mut self, d: bool, h: HWND) {
        if let Some(m) = self.menu.as_mut().filter(|m| !m.zamyka && m.drugi == d) {
            return m.zamknij();
        }
        self.zamknij_menu();
        self.p.z.pokazane(crate::silnik::oprowadza::Krok::Menu);
        // Otwarta w trakcie znikania rośnie od tego, ile jej jeszcze zostało.
        let skad = self.menu.as_ref().filter(|m| m.drugi == d).map_or(0.0, |m| m.otwarcie);
        let k = kursor();
        let kto = self.wez(d);
        let nad_glowa = h == kto.zw.h || h == kto.dym.h;
        let e = if nad_glowa { kto.z.miejsce_dymka() } else { kto.z.ekran_przy(k) };
        let dpi = dpi_w(((e.x0 + e.x1) / 2.0, (e.y0 + e.y1) / 2.0));
        let cel = if nad_glowa { (kto.glowa(), (kto.z.x, kto.z.y + 4.0 * dpi)) } else { (k, k) };
        let Some(mut m) = Karteczka::nowa(Tresc::nowa(&kto.z, dpi), d, cel, &e) else { return };
        m.otwarcie = if crate::panel::ruch_wylaczony() { 1.0 } else { skad.max(0.1) };
        m.pokaz();
        m.o.na_wierzch();
        MENU.store(true, Relaxed);
        // To, co wciśnięto do tej pory, karteczki nie zamyka.
        przyciski();
        self.menu = Some(m);
        // Przy schowanym zwierzaku zegar śpi, a karteczka ma ruszyć od razu.
        self.zegar = 15;
        unsafe { SetTimer(Some(self.p.zw.h), 1, 15, None) };
    }
    pub(super) fn zamknij_menu(&mut self) {
        if let Some(m) = &mut self.menu {
            m.zamknij();
        }
    }
    /// `klik`: ktoś wcisnął przycisk myszy, `prawy`: był to prawy.
    pub(super) fn krok_menu(&mut self, dt: f32, k: P, klik: bool, prawy: bool) {
        let pelny = self.pelny_ekran;
        let Some(mut m) = self.menu.take() else { return };
        if !m.zamyka {
            let ruch = std::mem::replace(&mut m.mysz, k) != k;
            // Wciśnięty kafelek gaśnie, gdy mysz z niego zjedzie, a inne się wtedy nie zapalają.
            m.nad = m.pod_kursorem(k).filter(|i| m.wcisniety.is_none_or(|w| w == *i));
            m.bez_myszy = if ruch && m.zawiera(k) { 0.0 } else { m.bez_myszy + dt };
            let z_przodu = unsafe { GetForegroundWindow() };
            let inny_program = m.otwarcie >= 1.0 && *m.z_przodu.get_or_insert(z_przodu) != z_przodu;
            // Prawy klik w zwierzaka przyjdzie jeszcze jako komunikat i zamknie ją `otworz_menu`.
            let w_zwierzaka = || prawy && {
                let h = unsafe { WindowFromPoint(POINT { x: k.0 as i32, y: k.1 as i32 }) };
                self.p.moje(h) || self.drugiego(h)
            };
            let obok = klik && !m.zawiera(k) && m.wcisniety.is_none() && !w_zwierzaka();
            // Klawisz mógł już zająć inny program, więc Esc sprawdzamy też tutaj.
            let esc = unsafe { GetAsyncKeyState(VK_ESCAPE.0 as i32) } < 0;
            if obok || esc || inny_program || m.bez_myszy > BEZ_MYSZY {
                m.zamknij();
            }
            m.do_siadu -= dt;
            let z = &mut self.wez(m.drugi).z;
            if m.do_siadu <= 0.0 {
                m.do_siadu = 4.0;
                z.poczekaj();
            }
            // To, co właśnie mówią, zaczeka pod karteczką. Także kolega: jego nowy dymek pokaże się dopiero po niej.
            for z in [Some(&mut self.p.z), self.drugi.as_mut().map(|d| &mut d.z)].into_iter().flatten() {
                if let Some(dymek) = z.dymek.as_mut().filter(|d| !d.slowa()) {
                    dymek.zostalo += dt;
                    // Pytanie wyjdzie spod karteczki jak nowe: drugi klik z rozpędu nie może w nie trafić.
                    if dymek.czeka() {
                        dymek.wiek = dymek.wiek.min(0.2);
                    }
                }
            }
        }
        if pelny {
            // Gra dostaje ekran od razu, bez pożegnania.
            m.zamknij();
        } else if m.krok(dt) {
            self.menu = Some(m);
        }
        let nad = self.menu.as_ref().filter(|m| !m.zamyka).map(|m| m.drugi);
        self.p.pod_menu = nad == Some(false);
        self.drugi.iter_mut().for_each(|d| d.pod_menu = nad == Some(true));
    }
    /// Komunikaty myszy i klawiatury nad karteczką; `None`, gdy to inne okno.
    pub(super) fn mysz_menu(&mut self, h: HWND, komunikat: u32) -> Option<()> {
        let k = kursor();
        let m = self.menu.as_mut().filter(|m| m.o.h == h)?;
        if m.zamyka {
            return Some(());
        }
        let mut wybrany = None;
        match komunikat {
            WM_LBUTTONDOWN => {
                unsafe { SetCapture(h) };
                m.wcisniety = m.pod_kursorem(k);
                m.nad = m.wcisniety;
            }
            // Puszczony obok to rozmyślenie się.
            WM_LBUTTONUP => {
                wybrany = m.wcisniety.take().filter(|i| m.pod_kursorem(k) == Some(*i));
                let _ = unsafe { ReleaseCapture() };
            }
            WM_CAPTURECHANGED => m.wcisniety = None,
            WM_RBUTTONUP => m.zamknij(),
            WM_SETCURSOR => {
                unsafe { SetCursor(LoadCursorW(None, if m.pod_kursorem(k).is_some() { IDC_HAND } else { IDC_ARROW }).ok()) };
            }
            WM_HOTKEY => m.zamknij(),
            _ => return None,
        }
        if let Some(i) = wybrany {
            let (g, d) = (m.t.guziki[i], m.drugi);
            m.bez_myszy = 0.0;
            // Przełączanie i zmiana strony zostawiają karteczkę otwartą.
            let zostaje = matches!(g, Opcje | Wroc | Przelacz(..));
            if !zostaje {
                m.zamknij();
            }
            // Zmiana ustawień zamyka menu, więc na ten czas karteczka jest odłożona na bok.
            let otwarta = if zostaje { self.menu.take() } else { None };
            self.zrob(d, g);
            if let Some(mut m) = otwarta {
                m.strona(&self.wez(d).z, g != Wroc);
                self.menu = Some(m);
            }
        }
        Some(())
    }
    fn zrob(&mut self, d: bool, g: Guzik) {
        match g {
            Nakarm => self.wykonaj(d, Polecenie::Nakarm, 0),
            Przepros => self.wykonaj(d, Polecenie::Przepros, 0),
            Baw(i) => self.wykonaj(d, Polecenie::Zabawka, i),
            Skoncz => self.wykonaj(d, Polecenie::Zabawa, zabawy::KONIEC),
            Rysuj => self.wykonaj(d, Polecenie::Rysuj, 0),
            Chowany => self.wykonaj(d, Polecenie::Zabawa, zabawy::CHOWANY),
            Sniezka => self.wykonaj(d, Polecenie::Sniezka, 0),
            DoSiebie => self.wykonaj(d, Polecenie::DoDomku, 0),
            ChodzTu => self.wykonaj(d, Polecenie::Zawolaj, 0),
            Przewietrz => self.wykonaj(d, Polecenie::Przewietrz, 0),
            OdlozIkony => self.wykonaj(d, Polecenie::IkonyNaMiejsce, 0),
            Wszystkie => { uruchom_siebie(&["--okno"]); }
            Opcje | Wroc => {}
            Przelacz(o, wl, _) => self.zmien(d, |u| o.ustaw(u, !wl)),
            PokazDomek | Domek(_) => self.zmien(d, |u| u.domek = !u.domek),
            Cisza(_) => self.zmien(d, |u| u.cisza = !u.cisza),
            Schowaj | Pokaz => self.zmien(d, |u| u.ukryty = !u.ukryty),
            Zakoncz => self.wykonaj(false, Polecenie::Zakoncz, 0),
        }
    }
}
/// Lewy, prawy i środkowy przycisk: ujemny jest wciśnięty, a niezerowy był wciśnięty od poprzedniego pytania.
pub(super) fn przyciski() -> [i16; 3] {
    let [l, p] = if unsafe { GetSystemMetrics(SM_SWAPBUTTON) } != 0 { [VK_RBUTTON, VK_LBUTTON] } else { [VK_LBUTTON, VK_RBUTTON] };
    [l, p, VK_MBUTTON].map(|k| unsafe { GetAsyncKeyState(k.0 as i32) })
}

#[cfg(test)]
mod testy {
    use super::*;
    const E: Prostokat = Prostokat { x0: -1366.0, y0: 0.0, x1: 0.0, y1: 720.0 };
    fn zwierz(id: &str) -> Silnik {
        let ust = Ustawienia { gatunek: id.into(), ..Default::default() };
        Silnik::nowy(ust, Default::default(), 1.0, (600.0, 600.0), (900.0, 700.0))
    }
    #[test]
    fn karteczka_cala_na_ekranie_z_kazdego_miejsca() {
        let mut t = Tresc::nowa(&zwierz("kot"), 1.0);
        for dpi in [1.0, 1.25, 1.5, 2.0] {
            t.dpi = dpi;
            let (w, h) = t.rozmiar();
            for x in (-1400..40).step_by(31) {
                for y in (-40..760).step_by(23) {
                    let (x, y) = (x as f32, y as f32);
                    let ((a, b), ogonek, pod) = uloz_na_ekranie((w, h), ((x, y), (x, y + 130.0 * dpi)), &E);
                    assert!(a >= E.x0 && b >= E.y0 && a + w <= E.x1 && b + h <= E.y1, "{x},{y} skala {dpi}: {a},{b}");
                    (t.ogonek, t.pod) = (ogonek, pod);
                    let c = t.czubek();
                    assert!(c.0 > 0.0 && c.0 < w && c.1 > 0.0 && c.1 < h);
                }
            }
        }
    }
    #[test]
    fn kazdy_guzik_da_sie_trafic() {
        let mut t = Tresc::nowa(&zwierz("pies"), 1.0);
        for (dpi, pod, strona) in [(1.0, false, false), (1.5, true, false), (2.0, false, true), (1.0, true, true)] {
            (t.dpi, t.pod, t.opcje) = (dpi, pod, strona);
            t.guziki = if strona { opcje(&zwierz("pies"), true) } else { guziki(&zwierz("pies")) };
            let r = t.rog();
            for i in 0..t.guziki.len() {
                let (s, pol) = miejsce(strona, i);
                for (x, y) in [(0.0, 0.0), (0.95, 0.9), (-0.95, -0.9)] {
                    assert_eq!(t.trafiony((r.0 + (s.0 + x * pol.0) * dpi, r.1 + (s.1 + y * pol.1) * dpi)), Some(i));
                }
                assert!(strona || i >= 6 || pol.0 >= 36.0 && pol.1 >= 36.0);
            }
            assert_eq!(t.trafiony((r.0 + SZER / 2.0 * dpi, r.1 + 5.0 * dpi)), None, "imię to nie guzik");
        }
    }
    #[test]
    fn kafelki_ustepuja_temu_co_wazniejsze() {
        let mut z = zwierz("kot");
        assert_eq!(guziki(&z), [Nakarm, Baw(1), Rysuj, Chowany, DoSiebie, Opcje, Przewietrz, OdlozIkony, Domek(true), Cisza(false), Schowaj, Zakoncz]);
        z.zima = true;
        (z.ust.domek, z.ust.cisza, z.ust.ukryty) = (false, true, true);
        assert_eq!(guziki(&z)[3..], [Sniezka, PokazDomek, Opcje, Przewietrz, OdlozIkony, Domek(false), Cisza(true), Pokaz, Zakoncz]);
        z.zdenerwuj();
        z.zabawa(zabawy::PREZENT);
        assert_eq!(guziki(&z)[..2], [Przepros, Skoncz]);
    }
    #[test]
    fn nazwy_opcji_mieszcza_sie_bez_zmniejszania() {
        for (i, g) in [true, false].into_iter().flat_map(|zima| opcje(&zwierz("pies"), zima).into_iter().take(10).enumerate()) {
            for jezyk in ["pl", "en"] {
                crate::jezyk::ustaw(jezyk);
                let (jest, wolne) = (uloz(&CZCIONKA, t(g.nazwa()), NAZWA, f32::MAX).w, 2.0 * miejsce(true, i).1.0 - BEZ_NAZWY);
                assert!(jest <= wolne, "{}: {jest} > {wolne}", t(g.nazwa()));
            }
        }
    }
    #[test]
    fn po_angielsku_wszystko_ma_nazwe_i_sie_miesci() {
        crate::jezyk::ustaw("en");
        let mut z = zwierz("kot");
        for g in [Nakarm, Przepros, Baw(0), Skoncz, Rysuj, Chowany, Sniezka, DoSiebie, ChodzTu, PokazDomek, Opcje, Przewietrz, OdlozIkony, Domek(true), Cisza(true), Schowaj, Pokaz, Zakoncz, Wroc, Wszystkie].into_iter().chain(opcje(&z, true)).chain(opcje(&z, false)) {
            assert_ne!(t(g.nazwa()), g.nazwa(), "brak wpisu");
            // Kafelek może napis trochę zmniejszyć, ale nie do nieczytelności.
            assert!(uloz(&CZCIONKA, t(g.nazwa()), 13.2, f32::MAX).w * 0.9 <= KAFEL.0 - 9.0 || matches!(g, Przewietrz | OdlozIkony | Wszystkie | Przelacz(..)), "{}", t(g.nazwa()));
        }
        z.ust.emocje = true;
        assert_ne!(t(z.humor()), z.humor());
    }
    #[test]
    fn kazda_opcja_przelacza_swoje_i_tylko_swoje() {
        for zima in [true, false] {
            let mut z = zwierz("kot");
            z.ust.opad = 0;
            assert_eq!(opcje(&z, true)[..2], [Przelacz(Opcja::Snieg, false, true), Przelacz(Opcja::ZabawyNaSniegu, false, false)]);
            Opcja::Snieg.ustaw(&mut z.ust, true);
            assert!(z.ust.sniezy());
            for i in 0..10 {
                let przed = opcje(&z, zima);
                let Przelacz(o, wl, true) = przed[i] else { panic!("{:?}", przed[i]) };
                o.ustaw(&mut z.ust, !wl);
                let po = opcje(&z, zima);
                assert_eq!(po[i], Przelacz(o, !wl, true));
                assert!((0..12).all(|j| j == i || po[j] == przed[j] || o == Opcja::Snieg && j == 1), "{o:?}");
                o.ustaw(&mut z.ust, wl);
            }
        }
    }
    /// Karteczki w różnych stanach (z `JEZYK=en` po angielsku): `WYJSCIE=folder cargo test podglad_menu -- --ignored`.
    #[test]
    #[ignore]
    fn podglad_menu() {
        let folder = std::env::var("WYJSCIE").unwrap();
        crate::jezyk::ustaw(&std::env::var("JEZYK").unwrap_or("pl".into()));
        for d in [1.0, 1.5, 2.0] {
            let mut stany = vec![];
            for (i, id) in ["pies", "kot", "pingwin", "slon", "jednorozec", "mysz"].into_iter().enumerate() {
                let mut z = zwierz(id);
                match i {
                    0 => z.ust.imie = "Reksio".into(),
                    1 => z.zdenerwuj(),
                    2 => z.zabawa(zabawy::PREZENT),
                    3 => (z.zima, z.ust.cisza) = (true, true),
                    4 => (z.ust.imie, z.ust.domek) = ("Księżniczka Brokatowa Pierwsza".into(), false),
                    _ => z.zima = true,
                }
                let mut t = Tresc::nowa(&z, d);
                (t.ogonek, t.pod) = ([0.5, 0.2, 0.7, 0.5, 0.95, 0.5][i], i == 3);
                let mut u = [0.0; 12];
                let wcis = match i { 1 => Some(4), _ => None };
                u[[0, 4, 1, 9, 5, 7][i]] = 1.0;
                if i == 0 { u[6] = 1.0 }
                stany.push(t.maluj(&u, wcis, &[0.0; 12], 1.0));
            }
            for (i, zima) in [(0, true), (1, true), (2, false)] {
                let mut z = zwierz("pies");
                z.ust.snieg = i != 1;
                let mut t = Tresc::nowa(&z, d);
                (t.opcje, t.guziki) = (true, opcje(&z, zima));
                let suwaki = std::array::from_fn(|i| matches!(t.guziki[i], Przelacz(_, true, _)) as u8 as f32);
                let mut u = [0.0; 12];
                u[[4, 11, 7][i]] = 1.0;
                stany.push(t.maluj(&u, (i == 2).then_some(7), &suwaki, 1.0));
            }
            let (w, h) = (stany[0].width() + 24, stany[0].height() + 24);
            let mut tlo = Pixmap::new(w * 3, h * 3).unwrap();
            tlo.fill(kolor(0x8FB7C9, 1.0));
            Plotno::nowe(&mut tlo, Transform::identity()).wypelnij(&prostokat(w as f32 * 2.5, h as f32, w as f32 / 2.0, h as f32, 0.0), 0x23303C);
            for (i, pm) in stany.iter().enumerate() {
                tlo.draw_pixmap((12 + w * (i as u32 % 3)) as i32, (12 + h * (i as u32 / 3)) as i32, pm.as_ref(), &Default::default(), Default::default(), None);
            }
            tlo.save_png(format!("{folder}/menu-{d}.png")).unwrap();
        }
        // Rysunki wszystkich gatunków, po pięć na każdy.
        let ile = crate::gatunki::gotowe().count() as u32;
        let mut tlo = Pixmap::new(5 * 5 * 60, ile.div_ceil(5) * 60).unwrap();
        tlo.fill(kolor(0xFFFFFF, 1.0));
        for (nr, g) in crate::gatunki::gotowe().enumerate() {
            let z = zwierz(g.id);
            for (i, g) in [Nakarm, guziki(&z)[1], Chowany, DoSiebie, ChodzTu].into_iter().enumerate() {
                tlo.draw_pixmap((nr % 5 * 300 + i * 58 + 4) as i32, (nr / 5 * 60 + 4) as i32, obrazek(g, &z, 1.0).as_ref(), &Default::default(), Default::default(), None);
            }
        }
        tlo.save_png(format!("{folder}/menu-gatunki.png")).unwrap();
    }
}

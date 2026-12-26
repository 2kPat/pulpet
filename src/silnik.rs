//! Zachowanie zwierzaka: co robi, dokąd idzie, jak się czuje. Nie zna Windows, świat widzi przez `Swiat`.
use crate::{
    gatunki::{self, Gatunek},
    plotno::*,
    rzeczy::{self, Rzecz, Zabawa},
    pokrywa::{self, Rodzaj, Warstwa},
    snieg,
    szkielet::*,
    ubranka::{ROLKI, STOPY},
    teksty::{self, OGOLNE, Worki, ZARTY},
    charakter::{Charakter, charakter},
    ustawienia::Ustawienia,
    usposobienie::Typ,
};
#[path = "zima.rs"]
mod zima;
#[path = "zabawy.rs"]
pub mod zabawy;
#[path = "para.rs"]
pub mod para;
#[path = "seans.rs"]
pub mod seans;
#[path = "wyciaga.rs"]
mod wyciaga;
#[path = "skrytki.rs"]
mod skrytki;
#[path = "maluje.rs"]
pub mod maluje;
#[path = "przeszkody.rs"]
pub mod przeszkody;
#[path = "tor.rs"]
mod tor;
#[path = "jazda.rs"]
mod jazda;
#[path = "niebo.rs"]
mod niebo;
#[path = "grawitacja.rs"]
mod grawitacja;
#[path = "literuje.rs"]
mod literuje;
#[path = "oprowadza.rs"]
pub mod oprowadza;
use std::f32::consts::{PI, TAU};
use tiny_skia::{Pixmap, PixmapPaint, Transform};

#[path = "sluch.rs"]
mod sluch;
#[path = "humor.rs"]
mod humor;
#[path = "uczucia.rs"]
mod uczucia;

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Prostokat {
    pub x0: f32,
    pub y0: f32,
    pub x1: f32,
    pub y1: f32,
}
impl Prostokat {
    pub fn zawiera(&self, (x, y): P) -> bool {
        x >= self.x0 && x < self.x1 && y >= self.y0 && y < self.y1
    }
}
#[derive(Clone, Debug)]
pub struct Okno {
    pub id: isize,
    pub r: Prostokat,
    pub powiekszone: bool,
    pub aktywne: bool,
}
#[derive(Clone, Debug)]
pub struct Ikona {
    pub id: usize,
    pub srodek: P,
    /// Ile wolnego miejsca ma po lewej i po prawej, zanim trafi na inną ikonę.
    pub wolne: (f32, f32),
}
/// Ikona pulpitu, za którą da się schować: miejsce jej obrazka na ekranie i jego nieprzezroczystość piksel po pikselu.
#[derive(Clone, Debug)]
pub struct Skrytka {
    pub r: Prostokat,
    /// Pusta, gdy kształtu nie znamy.
    pub maska: Vec<u8>,
}
/// Wszystko, co zwierzak może zrobić z komputerem.
pub trait Swiat {
    /// Od wierzchu do spodu.
    fn okna(&mut self) -> Vec<Okno>;
    /// Jedno okno; `None`, gdy znikło albo jest zwinięte.
    fn okno(&mut self, id: isize) -> Option<Okno> {
        self.okna().into_iter().find(|o| o.id == id)
    }
    fn ustaw_okno(&mut self, id: isize, x: f32, y: f32);
    fn minimalizuj(&mut self, id: isize);
    fn ikony(&mut self) -> Vec<Ikona>;
    fn ustaw_ikone(&mut self, id: usize, srodek: P);
    /// Poprzestawiał już tyle, że pora posprzątać.
    fn dosc_ikon(&self) -> bool {
        false
    }
    fn ustaw_kursor(&mut self, p: P);
    /// Wszystkie ikony pulpitu, także te pod oknami. Czyta w tle: `None` znaczy „zapytaj za chwilę”.
    fn skrytki(&mut self, _z_obrazkami: bool) -> Option<Vec<Skrytka>> {
        Some(vec![])
    }
    /// Ikony programów na pasku zadań. Też czyta w tle.
    fn pasek(&mut self) -> Option<Vec<Prostokat>> {
        Some(vec![])
    }
    /// Czy w tym punkcie widać pulpit, a nie jakieś okno. `None`: leży tam coś naszego, więc nie wiadomo.
    fn widac_pulpit(&mut self, _: P) -> Option<bool> {
        Some(true)
    }
    /// Lewy przycisk został właśnie wciśnięty, także poza zwierzakiem.
    fn klik(&mut self) -> bool {
        false
    }
}
/// Co widać w tej chwili.
pub struct Wejscie {
    pub dt: f32,
    pub kursor: P,
    pub lewy: bool,
    /// Sekundy bez myszy i klawiatury.
    pub bezczynny: f32,
    pub ekrany: Vec<Prostokat>,
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Trik {
    Popisowa,
    Salto,
    Kreciolek,
    Podskoki,
    Taniec,
    Przeciaganie,
    Fikolek,
    /// Naturalny odruch gatunku.
    Odruch,
}
#[derive(Clone, Copy, PartialEq, Debug)]
enum Ciagane {
    Okno(isize, P),
    Ikona(usize, P),
}
/// Po co idzie.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Po {
    Nic,
    Zaczepka,
    /// Przytulić się do kursora.
    Przytul,
    Rzecz,
    Oddaj,
    Schowaj(u8),
    Kursor,
    /// Co, o ile w bok i czy pcha łebkiem (inaczej ciągnie pyszczkiem).
    Ciagnij(Ciagane, f32, bool),
    Minimalizuj(isize),
    Domek,
    Balwan,
    /// Toczyć kulę w tę stronę.
    Kula(f32),
    /// Podziwiać bałwana stojącego w tym miejscu.
    Podziw(f32),
    /// Zrzucać śnieg, idąc w tę stronę.
    Odsniez(f32),
    Film,
    /// Do drugiego zwierzaka.
    Para,
    /// Do rysunku o tym numerze.
    Rysunek(u32),
    /// Na start narysowanego toru przeszkód.
    Tor,
}
#[derive(Clone, Copy, PartialEq, Debug)]
enum Stan {
    Stoi,
    Siedzi,
    /// Literuje słowo z ekranu.
    Czyta,
    Spi,
    Idzie { cel: P, bieg: bool, po: Po },
    Trik(Trik),
    Je(Rzecz),
    Miejsce(Rzecz),
    Laser,
    Trzymany,
    Laduje,
    /// Start programu: za ile sekund, gdzie wyląduje i gdzie jest góra ekranu; szczegóły w `niebo`.
    ZNieba { za: f32, cel: P, gora: f32 },
    TrzymaKursor { v: P, ostatni: P, opor: f32 },
    Ciagnie { co: Ciagane, kier: f32, droga: f32, razem: f32, pcha: bool },
    Wciska { id: isize, zrobione: bool },
    WDomku,
    /// Lepi bałwana obok domku.
    Lepi,
    /// Zamach i rzut śnieżką w stronę kursora.
    Rzuca { rzucona: bool },
    LapiePlatki,
    Tarza,
    /// Toczy kulę śnieżną, która rośnie.
    Toczy { kier: f32 },
    Odsnieza { kier: f32, styl: zima::Styl },
    Smutny,
    Zly,
    Ignoruje,
    /// Reszta uczuć: duma, wstyd, zawroty głowy…
    Czuje(uczucia::Uczucie),
    /// Szczegóły trzyma `zabawy.gra`.
    Zabawa,
    /// Szczegóły trzyma `seans.film`.
    Oglada,
    /// Numer kroku tanecznego.
    Tanczy(u8),
    /// Scena z drugim zwierzakiem; prowadzi ją `para`.
    Para(para::Gest),
    /// Bawi się rysunkiem; szczegóły trzyma `malowanie`.
    Rysunek,
    /// Skacze po narysowanym torze przeszkód.
    Tor,
    /// Zamknięty w narysowanym kółku; szczegóły trzyma `przeszkody`.
    Pulapka,
}

#[derive(Clone, Copy, PartialEq)]
enum Znak {
    Serce,
    Zet,
    Nuta,
    Okruch(u32),
    Para,
    Gwiazdka,
    Iskra(u32),
    Snieg,
    Platek,
    Ikonka(uczucia::Ikonka),
}
impl Znak {
    /// Ikonka nastroju wisi dłużej, żeby dało się ją zauważyć; błyski to tylko ozdoba.
    fn nastroj(self) -> bool {
        matches!(self, Znak::Ikonka(i) if i != uczucia::Ikonka::Blysk)
    }
}
struct Czastka {
    znak: Znak,
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    zycie: f32,
}

/// Jedzenie albo zabawka leżąca na ekranie.
pub struct NaEkranie {
    pub r: Rzecz,
    pub zabawa: Option<Zabawa>,
    pub x: f32,
    pub y: f32,
    pub z: f32,
    v: (f32, f32, f32),
    pub obrot: f32,
    /// Trzymana kursorem: jeszcze nierzucona.
    pub w_rece: bool,
    pub skala: f32,
    pub wiek: f32,
    kopniecia: u8,
    /// Lot śnieżki rzuconej przez zwierzaka: skąd, dokąd, ile sekund już leci.
    pocisk: Option<(P, P, f32)>,
    /// Rozbita śnieżka: 0..1, potem znika.
    rozprysk: f32,
}
impl NaEkranie {
    /// Połowa boku płótna w jednostkach rysunku.
    pub fn polowa(&self) -> f32 {
        if self.r == Rzecz::Sniezka { 32.0 * self.skala.max(0.6) } else { 32.0 }
    }
    pub fn klatka(&self, s: f32) -> Pixmap {
        if self.r == Rzecz::Sniezka {
            return naklejka(&pokrywa::kula(s, self.skala.max(0.6), self.obrot, self.rozprysk), (1.6 * s).max(1.0));
        }
        let bok = if self.r.duza() { BOK } else { 64.0 };
        let bok = ((bok * s).round() as u32).max(8);
        let mut pm = Pixmap::new(bok, bok).unwrap();
        let mut p = Plotno::nowe(&mut pm, Transform::from_scale(s, s));
        if self.r.duza() {
            p.skaluj(self.skala, self.skala, OS, ZIEMIA);
            rzeczy::duza_tyl(&mut p, self.r, self.wiek);
            rzeczy::duza_przod(&mut p, self.r, self.wiek);
        } else {
            p.przesun(32.0, 32.0);
            p.skaluj(self.skala, self.skala, 0.0, 22.0);
            p.obroc(self.obrot, 0.0, 0.0);
            rzeczy::mala(&mut p, self.r, self.wiek);
        }
        naklejka(&pm, (2.2 * s).max(1.2))
    }
}

#[derive(Default)]
pub struct Dymek {
    pub tekst: String,
    pub zostalo: f32,
    pub wiek: f32,
    pub nr: u32,
    /// Przypomnienie: czeka, aż ktoś wróci do komputera, i nic go nie zagaduje.
    pub wazny: bool,
    /// Przedmioty z obrazkami, pokazane zamiast samego tekstu.
    pub karta: Option<Box<crate::dymek::Karta>>,
    /// Pod pytaniem są przyciski „Tak” i „Nie”.
    pub pyta: bool,
    /// Zamiast „Tak” i „Nie” są „Zostaw” i „Zamknij”.
    pub pewnosc: bool,
    /// Inne napisy na przyciskach niż „Tak” i „Nie”.
    pub napisy: Option<crate::dymek::Napisy>,
    /// Co właśnie sprawdza przy komputerze i co z tego wyszło.
    pub lista: Vec<crate::dymek::lista::Wiersz>,
    /// Literowane słowo: tyle liter już widać.
    pub litery: Option<usize>,
}
/// Przyciski pod pytaniem, czy włączyć śnieg.
pub const WLACZ_SNIEG: crate::dymek::Napisy = ["Włącz śnieg", "Nie włączaj"];
impl Dymek {
    pub fn guziki(&self) -> crate::dymek::Napisy {
        self.napisy.unwrap_or(if self.pewnosc { crate::dymek::PEWNOSC } else { crate::dymek::TAK_NIE })
    }
    /// Ktoś ma to przeczytać albo kliknąć, więc zwierzak nie ucieka i nie zagaduje.
    pub fn czeka(&self) -> bool {
        self.pyta || !self.lista.is_empty()
    }
}
/// Tyle sekund wisi pytanie, zanim zwierzak machnie łapką.
const CZAS_NA_ODPOWIEDZ: f32 = 25.0;

pub struct Silnik {
    pub g: &'static Gatunek,
    pub ust: Ustawienia,
    pub worki: Worki,
    /// Piksele na jednostkę rysunku.
    pub s: f32,
    pub x: f32,
    pub y: f32,
    pub poza: Poza,
    pub rzecz: Option<NaEkranie>,
    pub dymek: Option<Dymek>,
    pub domek: P,
    /// Domek zwinięty do małej ikonki; zwierzak nie może wtedy do niego wejść.
    pub zwiniety: bool,
    zwiniecie: f32,
    /// Jest zima i śnieg jest włączony.
    pub zima: bool,
    /// Postęp lepienia bałwana 0..1.
    pub balwan: f32,
    /// Kule i bałwany postawione przez użytkownika.
    pub budowle: Vec<zima::Budowla>,
    pub malowanie: maluje::Malowanie,
    pub przeszkody: przeszkody::Przeszkody,
    /// Tor przeszkód, na który idzie albo po którym skacze.
    tor: Option<tor::Tor>,
    graw: grawitacja::Grawitacja,
    /// Rozpad bałwana przy domku 0..1; 0 = nie trwa.
    rozpad: f32,
    /// Ile razy z rzędu ktoś go rozwalił i ile sekund temu ostatnio.
    zburzenia: u8,
    od_zburzenia: f32,
    reakcja: f32,
    do_lepienia: bool,
    /// Ile sekund jeszcze sprząta śnieg z ekranu i jak długo potem nie przybywa.
    odsniezanie: f32,
    bez_sniegu: f32,
    pryzma: f32,
    /// Śnieg zebrany na dole ekranu i na oknach.
    pub pokrywy: Vec<Warstwa>,
    /// Dostał śnieżką i chce się odegrać.
    odwet: bool,
    /// Ile razy ostatnio oberwał; z czasem zapomina.
    trafienia: f32,
    /// 1 = bardzo zły, 0 = w dobrym humorze.
    pub gniew: f32,
    po_strachu: f32,
    /// Kwestia, którą powie zaraz po wylądowaniu.
    powitanie: Option<&'static str>,
    /// Pierwsze uruchomienie w życiu: po powitaniu podpowie, jak otworzyć menu.
    pub nowy_dom: bool,
    /// Trwa oprowadzanie po pierwszym uruchomieniu.
    pokaz: Option<oprowadza::Pokaz>,
    /// Ile sekund temu sam domagał się uwagi.
    po_zaczepce: f32,
    w_locie: bool,
    po_sniegu: f32,
    /// Po ilu sekundach narysować następną klatkę.
    pub tempo_klatek: f32,
    v: P,
    kier: f32,
    przod: f32,
    uklad: Uklad,
    /// Resztka poprzedniego układu: gaśnie w ułamku sekundy, więc żaden stan nie zaczyna się przeskokiem.
    reszta: Uklad,
    /// Układ z poprzedniej klatki i stan, w którym powstał.
    poprzedni: (Uklad, Stan),
    w_pysku: Option<Rzecz>,
    stan: Stan,
    t: f32,
    dl: f32,
    czastki: Vec<Czastka>,
    /// Ile sekund jeszcze strzelają fajerwerki.
    fajerwerki: f32,
    kolejka: Vec<(String, bool)>,
    /// Ostatnia wyprawa do okna to własny pomysł, a nie polecenie.
    psota: bool,
    nr_dymka: u32,
    ekrany: Vec<Prostokat>,
    kursor: P,
    v_kursora: P,
    kursor_stoi: f32,
    na_butach: jazda::NaButach,
    glaskanie: f32,
    chwyt: P,
    do_mrugniecia: f32,
    do_gadania: f32,
    od_uwagi: f32,
    foch: f32,
    /// Ile jeszcze sekund zachowuje się na opak.
    na_opak: f32,
    po_kursorze: f32,
    po_oknie: f32,
    po_ikonie: f32,
    czytane: literuje::Czytane,
    byl_nieobecny: bool,
    /// Dźwięki, które słychać przy tym, co robi.
    pub sluch: sluch::Sluch,
    pub zabawy: zabawy::Zabawy,
    pub seans: seans::Seans,
    uczucia: uczucia::Uczucia,
    /// Gdzie jest drugi zwierzak i czy trwa z nim scena.
    partner: Option<P>,
    /// Gdzie drugi już siedzi na filmie albo dokąd na niego idzie.
    rog_drugiego: Option<f32>,
    para: bool,
    /// Drugi właśnie do niego mówi: 0..1.
    slucha: f32,
    /// Drugi właśnie trzyma kursor, rusza oknem albo pokazuje obrazek.
    drugi_psoci: bool,
    /// Trwa gra albo film na pełnym ekranie: nie zabiera myszy, nie rusza oknami i nie wyciąga obrazków.
    pub grzeczny: bool,
    /// Zaraz wspólna scena, więc nie zaczyna niczego długiego.
    czeka_na_pare: bool,
    /// W co leci śnieżka; zwykle w kursor.
    cel_rzutu: Option<P>,
    pub obrazki: wyciaga::Obrazki,
}

/// Zapas wokół płótna [lewy, górny, prawy, dolny]: odbicie, skok i obrót nie mogą niczego uciąć.
pub const MARG: [f32; 4] = [76.0, 72.0, 72.0, 34.0];
/// Miejsce obok domku, po lewej.
pub const MARG_DOMKU: [f32; 4] = [100.0, 0.0, 0.0, 0.0];

/// Z jakiej wysokości spada puszczony, w jednostkach rysunku, i ile to trwa.
const SPADEK: f32 = 16.0;
const CZAS_SPADKU: f32 = 0.13;

/// Ile pikseli szarpania trzeba, żeby odebrać kursor.
const MOC_CHWYTU: f32 = 2600.0;
/// Jak często odzywa się zdaniem swojego usposobienia zamiast zdania gatunku.
const Z_CHARAKTEREM: f32 = 0.4;

fn los(a: f32, b: f32) -> f32 {
    a + (b - a) * fastrand::f32()
}
fn odl(a: P, b: P) -> f32 {
    (a.0 - b.0).hypot(a.1 - b.1)
}
fn dojdz(a: &mut f32, cel: f32, tempo: f32, dt: f32) {
    *a += (cel - *a) * (1.0 - (-tempo * dt).exp());
}

impl Silnik {
    pub fn nowy(ust: Ustawienia, worki: Worki, s_dpi: f32, miejsce: P, domek: P) -> Self {
        let g = gatunki::znajdz(&ust.gatunek).unwrap_or(&gatunki::WSZYSTKIE[0]);
        let mut z = Silnik {
            g,
            ust,
            worki,
            s: 1.0,
            x: miejsce.0,
            y: miejsce.1,
            poza: Poza::default(),
            rzecz: None,
            dymek: None,
            domek,
            zwiniety: false,
            zwiniecie: 0.0,
            zima: false,
            balwan: 1.0,
            budowle: vec![],
            malowanie: Default::default(),
            przeszkody: Default::default(),
            tor: None,
            graw: Default::default(),
            rozpad: 0.0,
            zburzenia: 0,
            od_zburzenia: 1e6,
            reakcja: 0.0,
            do_lepienia: false,
            odsniezanie: 0.0,
            bez_sniegu: 0.0,
            pryzma: 0.0,
            pokrywy: vec![],
            odwet: false,
            trafienia: 0.0,
            gniew: 0.0,
            po_strachu: 5.0,
            powitanie: None,
            nowy_dom: false,
            pokaz: None,
            po_zaczepce: 0.0,
            w_locie: false,
            po_sniegu: 25.0,
            tempo_klatek: 0.016,
            v: (0.0, 0.0),
            kier: 1.0,
            przod: 1.0,
            uklad: Uklad::default(),
            reszta: Uklad { sx: 0.0, sy: 0.0, ..Default::default() },
            poprzedni: (Uklad::default(), Stan::Stoi),
            w_pysku: None,
            stan: Stan::Stoi,
            t: 0.0,
            dl: 1.5,
            czastki: vec![],
            fajerwerki: 0.0,
            kolejka: vec![],
            psota: false,
            nr_dymka: 0,
            ekrany: vec![],
            kursor: miejsce,
            v_kursora: (0.0, 0.0),
            kursor_stoi: 0.0,
            na_butach: Default::default(),
            glaskanie: 0.0,
            chwyt: (0.0, 0.0),
            do_mrugniecia: 2.0,
            do_gadania: 45.0,
            od_uwagi: 0.0,
            foch: 0.0,
            na_opak: 0.0,
            po_kursorze: 40.0,
            po_oknie: 120.0,
            po_ikonie: los(600.0, 2400.0),
            czytane: Default::default(),
            byl_nieobecny: false,
            sluch: Default::default(),
            zabawy: Default::default(),
            seans: Default::default(),
            uczucia: Default::default(),
            partner: None,
            rog_drugiego: None,
            para: false,
            slucha: 0.0,
            drugi_psoci: false,
            grzeczny: false,
            czeka_na_pare: false,
            cel_rzutu: None,
            obrazki: Default::default(),
        };
        z.ustaw_skale(s_dpi);
        z
    }
    pub fn ustaw_skale(&mut self, dpi: f32) {
        self.s = self.ust.rozmiar as f32 / BOK * dpi * self.g.wielkosc * self.malowanie.skala();
    }
    /// Nowe ustawienia z okna; zmiana gatunku to przywitanie nowego zwierzaka.
    pub fn przeladuj(&mut self, ust: Ustawienia, dpi: f32) {
        let inny = ust.gatunek != self.ust.gatunek;
        let przebrany = ust.stroj != self.ust.stroj || ust.odmiana() != self.ust.odmiana();
        let na_czym = |s: &Stroj| s.do_jazdy().then_some(s.jakie[STOPY].0);
        let nowe_buty = na_czym(&ust.stroj).filter(|_| na_czym(&ust.stroj) != na_czym(&self.ust.stroj));
        let dosc_sniegu = self.ust.zabawy_na_sniegu && !ust.zabawy_na_sniegu;
        self.ust = ust;
        self.g = gatunki::znajdz(&self.ust.gatunek).unwrap_or(self.g);
        self.ustaw_skale(dpi);
        if inny {
            self.wyjdz_z_domku();
            self.rzecz = None;
            self.w_pysku = None;
            (self.foch, self.gniew, self.trafienia, self.odwet) = (0.0, 0.0, 0.0, false);
            self.od_uwagi = 0.0;
            self.nowy_w_pulapce();
            self.zacznij(Stan::Trik(Trik::Podskoki), 1.2);
            self.powiedz("powitanie");
        } else if przebrany && !self.w_domku() {
            self.zacznij(Stan::Trik(Trik::Kreciolek), 0.9);
            if let Some(b) = nowe_buty {
                let t = self.ogolne(if b == ROLKI { "rolki" } else { "lyzwy" }, "");
                self.mow(t);
                self.na_butach.nowe = true;
            }
        }
        if !self.ma_domek() && self.w_domku() {
            self.wyjdz_z_domku();
        }
        // Inne zabawy kończą się za chwilę same, a sprzątanie całego ekranu trwa kilka minut.
        if dosc_sniegu && std::mem::take(&mut self.odsniezanie) > 0.0 && matches!(self.stan, Stan::Odsnieza { .. } | Stan::Idzie { po: Po::Odsniez(_), .. }) {
            self.zacznij(Stan::Siedzi, 3.0);
        }
        if self.ust.cisza || self.ust.ukryty {
            self.odloz_obrazek();
        }
        if self.ust.ukryty {
            self.przestan();
        }
    }
    pub fn postac(&self) -> &'static dyn Postac {
        let o = self.g.odmiany;
        o[self.ust.odmiana().min(o.len() - 1)].1
    }
    pub fn charakter(&self) -> Charakter {
        let mut c = charakter(self.g.id, self.rasa());
        if self.ust.rozrabia {
            c.psota = (c.psota * 2.0).min(2.6);
        }
        c
    }
    /// Bez humorów wszystkie zwierzaki mają zwykłą minę.
    pub fn usposobienie(&self) -> Typ {
        if self.ust.emocje { self.charakter().typ } else { Typ::Zwykly }
    }
    fn wypowiedz_z_charakterem(&mut self, sekcja: &str) -> Option<&'static str> {
        let s = format!("{}/{sekcja}", self.usposobienie().id());
        teksty::losuj(&mut self.worki, &format!("usposobienia/{s}"), &teksty::sekcja(teksty::USPOSOBIENIA, &s))
    }
    fn rasa(&self) -> &'static str {
        let o = self.g.odmiany;
        o[self.ust.odmiana().min(o.len() - 1)].0
    }
    pub fn je(&self) -> &'static [Rzecz] {
        self.g.je(self.ust.odmiana())
    }
    /// Kwestia pasująca tylko do tej rasy; false, gdy żadnej nie ma.
    fn powiedz_po_swojemu(&mut self) -> bool {
        let sekcja = format!("{}/{}", self.g.id, self.rasa());
        let t = teksty::losuj(&mut self.worki, &format!("rasy/{sekcja}"), &teksty::sekcja(teksty::RASY, &sekcja));
        t.map(|t| self.mow(t)).is_some()
    }
    pub fn ma_domek(&self) -> bool {
        self.ust.domek && !self.zwiniety
    }
    /// Zwija albo rozwija sam domek; lokator wychodzi na zewnątrz.
    pub fn zwin_domek(&mut self, zwin: bool) {
        self.zwiniety = zwin;
        if zwin {
            self.wyjdz_z_domku();
        }
    }
    /// Domek jest w trakcie zwijania albo rozwijania.
    pub fn domek_w_ruchu(&self) -> bool {
        (self.zwiniecie - self.zwiniety as u8 as f32).abs() > 0.01 || self.rozpad > 0.0 || self.choinka_w_ruchu()
    }
    /// 0 = pełny domek, 1 = ikonka.
    pub fn zwiniecie(&self) -> f32 {
        self.zwiniecie
    }
    pub fn w_domku(&self) -> bool {
        self.stan == Stan::WDomku
    }
    /// Siedzi w dużej zabawce, więc rysuje ją razem ze sobą.
    pub fn w_rzeczy(&self) -> bool {
        matches!(self.stan, Stan::Miejsce(_))
    }
    /// Stoi grzecznie, gdy otwarte jest menu.
    pub fn poczekaj(&mut self) {
        if matches!(self.stan, Stan::Stoi | Stan::Siedzi | Stan::Idzie { po: Po::Nic | Po::Kursor, .. } | Stan::TrzymaKursor { .. }) {
            self.zacznij(Stan::Siedzi, 6.0);
        }
    }
    /// Dopóki menu jest otwarte, mysz należy do właściciela.
    pub fn zostaw_kursor(&mut self) {
        self.po_kursorze = self.po_kursorze.max(4.0);
        // Menu otwarto na jednym, a kursor może trzymać drugi.
        if matches!(self.stan, Stan::TrzymaKursor { .. } | Stan::Idzie { po: Po::Kursor, .. }) {
            self.zacznij(Stan::Siedzi, 2.0);
        }
    }
    /// Zły trzyma mysz: kliknięcie go nie podnosi ani nie głaszcze, tylko pomaga ją wyszarpać.
    pub fn nie_odda(&self) -> bool {
        self.zly() && matches!(self.stan, Stan::TrzymaKursor { .. })
    }
    pub fn trzymany(&self) -> bool {
        self.stan == Stan::Trzymany
    }
    fn zacznij(&mut self, s: Stan, dl: f32) {
        // Zgarniana kupka śniegu nie zostaje przy zwierzaku, gdy coś mu przerwie.
        self.pryzma = 0.0;
        if s != Stan::Zabawa {
            self.przerwij_zabawe();
        }
        if s != Stan::Rysunek {
            self.przerwij_rysunek();
        }
        if !matches!(s, Stan::Tor | Stan::Idzie { po: Po::Tor, .. }) && let Some(t) = self.tor.take() {
            self.malowanie.wroc_na_tor(t.ids());
        }
        (self.przeszkody.przeskok, self.przeszkody.skoki) = (None, (0, (f32::MAX, 0.0)));
        self.graw.bez_skoku();
        self.przerwij_figure();
        // Przerwane lepienie nie zostawia połowy bałwana.
        if self.stan == Stan::Lepi && s != Stan::Lepi {
            self.balwan = 1.0;
        }
        // Zawołany, zanim spadł, zjawia się od razu na ekranie.
        if matches!(self.stan, Stan::ZNieba { .. }) && !matches!(s, Stan::ZNieba { .. }) {
            (self.x, self.y) = self.w_ekranie((self.x, self.y));
        }
        self.stan = s;
        self.t = 0.0;
        self.dl = dl;
        self.uklad = Uklad::default();
        self.poza.trik = 0.0;
        self.poza.odruch = 0.0;
        self.w_locie = self.postac().lata() && matches!(s, Stan::Idzie { cel, bieg, .. } if {
            // W łyżwach i na rolkach woli jechać, więc leci tylko naprawdę daleko.
            let buty = self.ust.stroj.do_jazdy();
            bieg && !buty || odl((self.x, self.y), cel) > if buty { 600.0 } else { 230.0 } * self.s || self.trzeba_podfrunac(cel)
        });
    }
    /// Zostawia w spokoju okna, ikony i kursor.
    pub fn przestan(&mut self) {
        if matches!(self.stan, Stan::Idzie { .. } | Stan::TrzymaKursor { .. } | Stan::Ciagnie { .. } | Stan::Wciska { .. }) {
            self.zacznij(Stan::Siedzi, 3.0);
        }
        self.zza_ikony();
        self.zabierz_obrazek();
    }
    fn wyjdz_z_domku(&mut self) {
        if self.w_domku() {
            (self.x, self.y) = (self.domek.0, self.domek.1 + 4.0);
            self.zacznij(Stan::Stoi, 1.0);
        }
    }

    // ---------- Mówienie ----------
    pub fn mow(&mut self, tekst: impl Into<String>) {
        self.mow_tak(tekst.into(), false);
    }
    /// Zamiast tego, co właśnie mówi i co ma w kolejce.
    pub fn mow_teraz(&mut self, tekst: String) {
        self.kolejka.clear();
        self.dymek = None;
        self.mow(tekst);
    }
    /// Dymek, który wisi przez podany czas; zwraca swój numer. Przerwane przypomnienie wraca po nim.
    #[cfg(feature = "liga")]
    pub fn pokaz_dlugo(&mut self, tekst: String, sekund: f32) -> u32 {
        if let Some(d) = self.dymek.take_if(|d| d.wazny) {
            self.kolejka.insert(0, (d.tekst, true));
        }
        self.nr_dymka += 1;
        self.dymek = Some(Dymek { zostalo: sekund, wiek: 0.0, nr: self.nr_dymka, tekst, wazny: true, ..Default::default() });
        self.nr_dymka
    }
    /// Dymek pomocy przy komputerze; zwraca jego numer. Nie przerywa jedzenia ani filmu, a przerwane przypomnienie wraca po nim.
    pub fn pokaz_dymek(&mut self, d: Dymek) -> u32 {
        self.wyjdz_z_domku();
        self.poczekaj();
        if let Some(d) = self.dymek.take().filter(|d| d.wazny) {
            self.kolejka.insert(0, (d.tekst, true));
        }
        self.nr_dymka += 1;
        self.dymek = Some(Dymek { nr: self.nr_dymka, ..d });
        self.nr_dymka
    }
    pub fn przypomnij(&mut self, tekst: String) {
        self.mow_tak(tekst, true);
    }
    fn mow_tak(&mut self, tekst: String, wazny: bool) {
        let nazwa = if self.ust.imie.trim().is_empty() { crate::jezyk::t(self.g.nazwa) } else { self.ust.imie.trim() };
        let tekst = tekst.replace("{imie}", nazwa);
        if self.dymek.as_ref().is_some_and(|d| d.wiek < 1.2 && !d.slowa() || d.wazny || d.czeka()) {
            // Przypomnienia idą przodem i żadne nie przepada; zwykłe gadanie najwyżej trzy naprzód.
            let wazne = self.kolejka.iter().filter(|k| k.1).count();
            if wazny {
                self.kolejka.insert(wazne, (tekst, true));
            } else {
                self.kolejka.truncate(wazne + 2);
                self.kolejka.push((tekst, false));
            }
            return;
        }
        self.nr_dymka += 1;
        self.dymek = Some(Dymek { zostalo: 2.6 + tekst.chars().count() as f32 * 0.062, wiek: 0.0, nr: self.nr_dymka, tekst, wazny, ..Default::default() });
    }
    /// Kwestia gatunku z podanej sekcji.
    pub fn powiedz(&mut self, sekcja: &str) {
        let t = self.wypowiedz(sekcja);
        if !t.is_empty() {
            self.mow(t);
        }
    }
    /// Kwestia rasy, a gdy ta nic własnego na ten temat nie ma, całego gatunku.
    pub fn wypowiedz(&mut self, sekcja: &str) -> &'static str {
        if fastrand::f32() < Z_CHARAKTEREM && let Some(t) = self.wypowiedz_z_charakterem(sekcja) {
            return t;
        }
        let rasy = format!("{}/{}/{sekcja}", self.g.id, self.rasa());
        let swoje = teksty::sekcja(teksty::RASY, &rasy);
        if swoje.is_empty() {
            return teksty::losuj(&mut self.worki, &format!("{}/{sekcja}", self.g.id), &teksty::sekcja(self.g.kwestie, sekcja)).unwrap_or_default();
        }
        teksty::losuj(&mut self.worki, &format!("rasy/{rasy}"), &swoje).unwrap_or_default()
    }
    /// Mina po odpowiedzi na pytanie.
    pub fn odpowiedziano(&mut self, dobrze: bool) {
        self.od_uwagi = 0.0;
        if dobrze { self.zacznij(Stan::Trik(Trik::Podskoki), 1.3) } else { self.zacznij(Stan::Siedzi, 4.0) }
    }
    pub fn ogolne(&mut self, sekcja: &str, ile: &str) -> String {
        let lista = teksty::sekcja(OGOLNE, sekcja);
        teksty::losuj(&mut self.worki, &format!("ogolne/{sekcja}"), &lista).unwrap_or_default().replace("{ile}", ile)
    }
    pub fn ciekawostka(&mut self) {
        let lista = teksty::sekcja(self.g.ciekawostki, "");
        if let Some(t) = teksty::losuj(&mut self.worki, &format!("{}/ciekawostki", self.g.id), &lista) {
            self.mow(t);
        }
    }
    pub fn zart(&mut self) {
        if let Some(t) = teksty::losuj(&mut self.worki, "zarty", &teksty::sekcja(ZARTY, "")) {
            self.mow(t);
        }
    }

    // ---------- Polecenia użytkownika ----------
    /// Ktoś się nim zajął. Zwraca false, gdy jest obrażony i jeszcze nie wybaczył.
    fn uwaga(&mut self, sila: f32) -> bool {
        self.od_uwagi = 0.0;
        if self.foch > 0.0 {
            self.foch -= sila;
            if self.foch > 0.0 {
                self.wyjdz_z_domku();
                self.zacznij(Stan::Ignoruje, 5.0);
                self.powiedz("foch");
                return false;
            }
        }
        true
    }
    pub fn poglaszcz(&mut self) {
        if !self.uwaga(1.0) {
            return;
        }
        let zly = self.zly();
        self.udobruchaj(0.3);
        self.zabawy.zapamietaj(self.g.id, |p| p.glaski += 1);
        if self.poglaskany_na_filmie() || self.poglaskany_przy_obrazku() {
            return;
        }
        if !zly && self.dosc_glaskania() {
            return;
        }
        if !matches!(self.stan, Stan::Siedzi) || self.poza.radosc < 0.5 {
            self.wyjdz_z_domku();
            self.zacznij(Stan::Siedzi, 3.2);
            if !zly {
                self.poza.radosc = 1.0;
                self.powiedz("glaskanie");
            }
        }
        // Zły daje się głaskać, ale serduszka wracają dopiero z humorem.
        if !zly {
            self.serca();
        }
        self.dl = self.t + 2.6;
        self.zaprzyjaznij(1);
        self.pokazane(oprowadza::Krok::Glask);
    }
    pub fn daj(&mut self, r: Rzecz, zabawa: Option<Zabawa>) {
        self.wyjdz_z_domku();
        self.w_pysku = None;
        self.rzecz = Some(NaEkranie {
            r,
            zabawa,
            x: self.kursor.0,
            y: self.kursor.1,
            z: 0.0,
            v: (0.0, 0.0, 0.0),
            obrot: 0.0,
            w_rece: true,
            skala: 1.0,
            wiek: 0.0,
            kopniecia: 0,
            pocisk: None,
            rozprysk: 0.0,
        });
        self.od_uwagi = 0.0;
        self.zacznij(if zabawa == Some(Zabawa::Kropka) { Stan::Laser } else { Stan::Siedzi }, if zabawa == Some(Zabawa::Kropka) { 14.0 } else { 9.0 });
    }
    pub fn popis(&mut self) {
        if self.uwaga(1.0) {
            self.wyjdz_z_domku();
            self.zacznij(Stan::Trik(Trik::Popisowa), self.postac().sztuczka().1);
        }
    }
    /// Fajerwerki nad głową i życzenia noworoczne.
    pub fn fajerwerki(&mut self) {
        self.wyjdz_z_domku();
        self.fajerwerki = 4.0;
        self.zacznij(Stan::Trik(Trik::Podskoki), 1.3);
        let t = self.ogolne("nowy_rok", "");
        self.mow(t);
    }
    pub fn inna_sztuczka(&mut self) {
        if self.uwaga(1.0) {
            self.wyjdz_z_domku();
            self.losowa_sztuczka();
        }
    }
    /// Naturalny odruch: na polecenie, ze strachu albo z radości.
    pub fn odruch(&mut self) {
        self.po_strachu = los(20.0, 45.0);
        self.wyjdz_z_domku();
        self.zacznij(Stan::Trik(Trik::Odruch), self.postac().odruch().1);
    }
    fn losowa_sztuczka(&mut self) {
        let (t, dl) = [
            (Trik::Popisowa, self.postac().sztuczka().1),
            (Trik::Salto, 1.35),
            (Trik::Kreciolek, 1.1),
            (Trik::Podskoki, 1.5),
            (Trik::Taniec, 3.0),
            (Trik::Przeciaganie, 1.8),
            (Trik::Fikolek, 1.4),
            (Trik::Odruch, self.postac().odruch().1),
            (Trik::Odruch, self.postac().odruch().1),
        ][fastrand::usize(..9)];
        self.zacznij(Stan::Trik(t), dl);
    }
    pub fn zawolaj(&mut self) {
        if self.uwaga(1.0) {
            self.wyjdz_z_domku();
            let cel = self.obok_kresek((self.kursor.0 + 50.0 * self.s, self.kursor.1 + 60.0 * self.s));
            self.zacznij(Stan::Idzie { cel, bieg: true, po: Po::Zaczepka }, 12.0);
        }
    }
    /// Rzut śnieżką ręką użytkownika: najpierw trzyma ją kursor.
    pub fn sniezka(&mut self) {
        self.daj(Rzecz::Sniezka, Some(Zabawa::Turla));
    }
    pub fn ulep_balwana(&mut self) {
        // Ponowne kliknięcie nie zaczyna lepienia od nowa.
        if matches!(self.stan, Stan::Lepi | Stan::Idzie { po: Po::Balwan, .. }) {
            return;
        }
        if self.uwaga(1.0) {
            self.zwiniety = false;
            self.wyjdz_z_domku();
            if self.ma_domek() {
                let cel = (self.domek.0 - 243.0 * self.s * 1.6, self.domek.1 + 4.0);
                self.zacznij(Stan::Idzie { cel, bieg: true, po: Po::Balwan }, 25.0);
            } else {
                self.zacznij(Stan::Tarza, 3.4);
            }
        }
    }
    /// Zgarnia zebrany śnieg wokół punktu, jeśli punkt leży na śniegu.
    pub fn kop(&mut self, p: P, promien: f32) -> f32 {
        let zapas = 14.0 * self.s;
        self.pokrywy
            .iter_mut()
            .find(|w| !w.spada() && w.rodzaj != Rodzaj::Nawis && p.0 > w.x0 && p.0 < w.x1 && p.1 < w.y + 6.0 + promien && p.1 > w.y - w.grubosc(p.0) - zapas - promien)
            .map_or(0.0, |w| w.kop(p.0, promien))
    }
    /// Rzucona śnieżka w powietrzu.
    fn leci_sniezka(&self) -> Option<P> {
        self.rzecz.as_ref().filter(|r| r.r == Rzecz::Sniezka && !r.w_rece && r.zabawa.is_none() && r.pocisk.is_none() && r.rozprysk <= 0.0).map(|r| (r.x, r.y - r.z))
    }
    /// Dostał śnieżką lecącą od strony `skad`.
    fn oberwij(&mut self, skad: f32) {
        self.kier = if skad > self.x { 1.0 } else { -1.0 };
        for _ in 0..14 {
            self.znak(Znak::Snieg, los(90.0, 170.0), los(80.0, 140.0));
        }
        let (upor, cierpliwosc) = (self.charakter().upor, self.charakter().cierpliwosc());
        self.trafienia = (self.trafienia + 1.0).min(cierpliwosc as f32 + 3.0);
        let ponad = if self.ust.emocje { self.trafienia.ceil() as i32 - cierpliwosc } else { -1 };
        self.odwet = ponad < 2;
        let sekcja = if ponad < 0 && self.foch <= 0.0 {
            self.odruch();
            "oberwanie"
        } else {
            for x in [95.0, 165.0] {
                self.znak(Znak::Para, x, 62.0);
            }
            self.zdenerwuj();
            if self.odwet && self.foch <= 0.0 {
                self.zacznij(Stan::Zly, 2.6);
                "oberwanie_dosc"
            } else {
                self.odwet = false;
                self.foch = (self.foch + upor).clamp(1.5, 3.5);
                self.zacznij(Stan::Ignoruje, 14.0);
                "oberwanie_foch"
            }
        };
        if sekcja != "oberwanie" {
            // Złość od razu, a nie po wesołych zdaniach z poprzednich śnieżek; przypomnienia zostają.
            self.kolejka.retain(|k| k.1);
            self.dymek.take_if(|d| !d.wazny && !d.czeka());
        }
        let swoje = if sekcja == "oberwanie" && fastrand::bool() { self.wypowiedz_z_charakterem("sniezka") } else { None };
        let t = swoje.map(String::from).unwrap_or_else(|| self.ogolne(sekcja, ""));
        self.mow(t);
    }
    /// Idzie do zebranego śniegu i toczy kulę. Zwraca false, gdy śniegu jest za mało.
    pub fn tocz_kule(&mut self) -> bool {
        let s = self.s;
        let miejsca: Vec<(f32, f32, f32)> = self.pokrywy.iter().filter(|w| !w.zaslonieta && w.do_toczenia() && w.x1 - w.x0 > 620.0 * s).map(|w| (w.x0 + 80.0 * s, w.x1 - 80.0 * s, w.y)).collect();
        let Some(&(x0, x1, y)) = miejsca.iter().min_by(|a, b| {
            let d = |m: &(f32, f32, f32)| odl((self.x, self.y), (self.x.clamp(m.0, m.1), m.2)) * if fastrand::bool() { 1.0 } else { 0.4 };
            d(a).total_cmp(&d(b))
        }) else { return false };
        let start = self.x.clamp(x0, x1);
        let kier = if start < (x0 + x1) / 2.0 { 1.0 } else { -1.0 };
        self.wyjdz_z_domku();
        self.zacznij(Stan::Idzie { cel: (start, y - 1.0), bieg: true, po: Po::Kula(kier) }, 14.0);
        true
    }
    fn zimowa_zabawa(&mut self, kursor_zywy: bool) {
        self.po_sniegu = los(35.0, 90.0);
        let d = odl((self.x, self.y), self.kursor);
        let los1 = fastrand::f32();
        if los1 < 0.08 && self.pokrywy.iter().any(|w| w.rodzaj == Rodzaj::Dol && w.srednia() > 0.45) && self.odsniez(true) {
            return;
        }
        if los1 < 0.34 && self.odsniez(false) {
            return;
        }
        if los1 < 0.6 && self.tocz_kule() {
            return;
        }
        match fastrand::u8(..10) {
            0..=1 if self.ma_domek() => self.ulep_balwana(),
            2..=5 if kursor_zywy && self.rzecz.is_none() && (170.0 * self.s..1100.0).contains(&d) => self.zacznij(Stan::Rzuca { rzucona: false }, 1.6),
            6..=7 => self.zacznij(Stan::Tarza, 3.4),
            _ => self.zacznij(Stan::LapiePlatki, 5.5),
        }
    }
    pub fn spij(&mut self) {
        self.daj_spokoj();
        self.zacznij(Stan::Spi, 120.0);
    }
    pub fn do_domku(&mut self) {
        self.daj_spokoj();
        self.zwiniety = false;
        if self.ma_domek() && !self.w_domku() {
            self.powiedz("domek");
            self.idz_do_domku();
        }
    }
    fn idz_do_domku(&mut self) {
        self.zacznij(Stan::Idzie { cel: (self.domek.0, self.domek.1 + 4.0), bieg: false, po: Po::Domek }, 60.0);
    }
    /// Kliknięcie domku: zawoła albo wypuści zwierzaka.
    pub fn klik_domku(&mut self) {
        if self.w_domku() {
            if self.uwaga(1.0) {
                self.wyjdz_z_domku();
                self.powiedz("pobudka");
            }
        } else {
            self.do_domku();
        }
    }
    /// Czy okno naprawdę widać: cały pasek tytułu i co najmniej połowa reszty nie leży pod innym oknem.
    pub fn widac(&self, okna: &[Okno], i: usize) -> bool {
        let r = okna[i].r;
        let odkryte = |y: f32| {
            let punkty = (0..8).map(move |x| (r.x0 + (r.x1 - r.x0) * (x as f32 + 0.5) / 8.0, y)).filter(|p| self.ekrany.iter().any(|e| e.zawiera(*p)));
            punkty.map(|p| !okna[..i].iter().any(|n| n.r.zawiera(p))).collect::<Vec<_>>()
        };
        let pasek = odkryte(r.y0 + 18.0);
        let reszta: Vec<_> = (1..6).flat_map(|y| odkryte(r.y0 + (r.y1 - r.y0) * y as f32 / 6.0)).collect();
        !pasek.is_empty() && pasek.iter().all(|o| *o) && reszta.iter().filter(|o| **o).count() * 2 >= reszta.len()
    }
    pub(super) fn widoczne_okna(&self, sw: &mut dyn Swiat) -> Vec<Okno> {
        let okna = sw.okna();
        (0..okna.len()).filter(|i| self.widac(&okna, *i)).map(|i| okna[i].clone()).collect()
    }
    pub fn przeciagnij_okno(&mut self, sw: &mut dyn Swiat, samo: bool) -> bool {
        self.po_oknie = los(150.0, 420.0);
        self.psota = samo;
        // Sam z siebie nie rusza okna, w którym ktoś pracuje.
        let okna: Vec<_> = self.widoczne_okna(sw).into_iter().filter(|o| !o.powiekszone && !(samo && o.aktywne)).collect();
        let mozliwe = okna.iter().take(if samo { 4 } else { 1 }).filter_map(|o| {
            let e = self.ekran_przy(((o.r.x0 + o.r.x1) / 2.0, o.r.y0 + 20.0));
            // Ciągnie w stronę, gdzie jest więcej miejsca.
            let (lewo, prawo) = (o.r.x0 - e.x0, e.x1 - o.r.x1);
            let kier = if lewo > prawo { -1.0 } else { 1.0 };
            // `kier` = dokąd pojedzie okno.
            let (za, przed) = if kier > 0.0 { (lewo, prawo) } else { (prawo, lewo) };
            let pcha = self.woli_pchac() && za > 120.0 * self.s;
            let miejsce = przed - if pcha { 10.0 } else { 150.0 * self.s };
            (miejsce > 60.0).then(|| (o, kier, miejsce.min(los(200.0, 480.0)), pcha))
        });
        let mozliwe: Vec<_> = mozliwe.collect();
        let Some(&(o, kier, droga, pcha)) = fastrand::choice(&mozliwe) else { return false };
        // Ciągnąc, staje przed oknem i łapie zębami jego pasek tytułu; pchając, opiera łebek z tyłu.
        let krawedz = if (kier > 0.0) != pcha { o.r.x1 } else { o.r.x0 };
        let cel = self.gdzie_stanac(krawedz, o.r.y0 + 18.0, if pcha { kier } else { -kier }, pcha);
        let co = Ciagane::Okno(o.id, (o.r.x0, o.r.y0));
        self.zacznij(Stan::Idzie { cel, bieg: false, po: Po::Ciagnij(co, kier * droga, pcha) }, 25.0);
        true
    }
    /// Powolne siłacze częściej pchają, reszta raz tak, raz tak.
    fn woli_pchac(&self) -> bool {
        fastrand::f32() < if self.g.tempo < 0.75 { 0.75 } else { 0.45 }
    }
    /// Gdzie postawić łapki, żeby pyszczek (albo czoło) dotykał krawędzi na danej wysokości.
    fn gdzie_stanac(&self, krawedz: f32, wysokosc: f32, przodem: f32, pcha: bool) -> P {
        let m = miejsce_pyska(self.postac(), &Poza { typ: self.poza.typ, ..Default::default() });
        let zasieg = if pcha { 60.0 } else { m.0 - OS + 3.0 };
        (krawedz - przodem * zasieg * self.s, wysokosc + (ZIEMIA - m.1) * self.s)
    }
    pub fn zminimalizuj_okno(&mut self, sw: &mut dyn Swiat, samo: bool) -> bool {
        self.po_oknie = los(200.0, 500.0);
        self.psota = samo;
        let okna = self.widoczne_okna(sw);
        // Sam z siebie nie rusza okna, w którym ktoś pracuje.
        let Some(o) = okna.iter().find(|o| !samo || !o.aktywne) else { return false };
        let cel = (o.r.x1 - 150.0 * self.s, o.r.y0 + 95.0 * self.s);
        self.zacznij(Stan::Idzie { cel, bieg: true, po: Po::Minimalizuj(o.id) }, 20.0);
        true
    }
    pub fn przeciagnij_ikone(&mut self, sw: &mut dyn Swiat) -> bool {
        self.po_oknie = los(150.0, 420.0);
        // Zajętych miejsc nie tyka: Windows zepchnąłby stamtąd inne ikony.
        let drogi: Vec<_> = sw
            .ikony()
            .into_iter()
            .flat_map(|i| {
                let e = self.ekran_przy(i.srodek);
                let (lewo, prawo) = (i.srodek.0 - e.x0, e.x1 - i.srodek.0);
                [(-1.0, i.wolne.0.min(lewo - 60.0)), (1.0, i.wolne.1.min(prawo - 60.0))].map(|(kier, ile)| (i.id, i.srodek, lewo.min(prawo), kier, ile))
            })
            .filter(|d| d.4 >= 110.0)
            .collect();
        let Some((id, srodek, brzeg, kier, wolne)) = fastrand::choice(drogi) else { return false };
        let pcha = self.woli_pchac() && brzeg > 150.0 * self.s;
        let krawedz = srodek.0 + if pcha { -kier } else { kier } * 30.0;
        let cel = self.gdzie_stanac(krawedz, srodek.1, if pcha { kier } else { -kier }, pcha);
        self.zacznij(Stan::Idzie { cel, bieg: false, po: Po::Ciagnij(Ciagane::Ikona(id, srodek), kier * los(110.0, 260.0).min(wolne), pcha) }, 25.0);
        true
    }
    pub fn ciagnie_ikone(&self) -> bool {
        matches!(self.stan, Stan::Ciagnie { co: Ciagane::Ikona(..), .. })
    }
    /// Puszcza ikonę, którą właśnie ciągnie.
    pub fn zostaw_ikone(&mut self) {
        if self.ciagnie_ikone() {
            self.zacznij(Stan::Siedzi, 2.0);
        }
    }
    /// Pyta o coś; w dymku są przyciski „Tak” i „Nie”. Zwraca numer dymka.
    pub fn zapytaj(&mut self, tekst: String) -> u32 {
        self.wyjdz_z_domku();
        self.zacznij(Stan::Siedzi, CZAS_NA_ODPOWIEDZ);
        // Przyciski należą do nowego pytania, a nie do tego, co akurat wisi; przerwane przypomnienie wraca po nim.
        if let Some(d) = self.dymek.take().filter(|d| d.wazny && !d.czeka()) {
            self.kolejka.insert(0, (d.tekst, true));
        }
        self.mow(tekst);
        if let Some(d) = &mut self.dymek {
            (d.zostalo, d.pyta) = (CZAS_NA_ODPOWIEDZ, true);
        }
        self.nr_dymka
    }

    // ---------- Mysz na zwierzaku ----------
    pub fn chwyc(&mut self) {
        self.wyjdz_z_domku();
        self.od_uwagi = 0.0;
        self.chwyt = (0.0, 0.0);
        self.przeszkody.wyjety = self.przeszkody.pulapka.take().is_some();
        // Wrzucony ręką nie wchodzi z własnej woli.
        self.malowanie.rysunki.iter_mut().for_each(|r| r.swoj = false);
        self.zacznij(Stan::Trzymany, f32::MAX);
        let nr = self.nr_dymka;
        self.powiedz("podniesienie");
        // Dymka, który już wisiał, na przykład przypomnienia, lęk wysokości nie zastąpi.
        self.graw.podniesiony(if self.nr_dymka == nr { 0 } else { self.nr_dymka });
    }
    pub fn pusc(&mut self) {
        if self.trzymany() {
            let max = 1400.0;
            self.v = (self.v_kursora.0.clamp(-max, max) * 0.7, self.v_kursora.1.clamp(-max, max) * 0.7);
            // Wisiał nad ziemią, więc zanim siądzie na łapki, chwilę spada.
            if !self.ust.grawitacja {
                self.y += SPADEK * self.s;
                self.poprzedni.0.lot += SPADEK;
            }
            self.postawiony();
            self.zacznij(Stan::Laduje, 0.7);
            if self.ust.grawitacja {
                self.rzucony();
            }
        }
    }
    /// Ruch kursora nad zwierzakiem bez wciśniętego przycisku.
    pub fn glaszcze(&mut self, droga: f32) {
        // Porwany kursor leży na pyszczku, więc każde szarpnięcie liczyłoby się jako głask.
        if self.zabawa_trwa() || matches!(self.stan, Stan::TrzymaKursor { .. }) {
            return;
        }
        self.glaskanie += droga / self.s;
        if self.glaskanie > 260.0 {
            self.glaskanie = 0.0;
            self.poglaszcz();
        }
    }
    pub fn podnies_rzecz(&mut self) {
        if let Some(r) = &mut self.rzecz {
            r.w_rece = true;
            self.zacznij(Stan::Siedzi, 9.0);
        }
    }
    /// Puszczenie albo rzut: rzecz leci z prędkością kursora.
    pub fn rzuc(&mut self) {
        if self.postaw_kule() {
            return;
        }
        let v = self.v_kursora;
        let Some(r) = &mut self.rzecz else { return };
        r.w_rece = false;
        r.v = if r.r.duza() { (0.0, 0.0, 0.0) } else { (v.0.clamp(-1800.0, 1800.0), v.1.clamp(-1800.0, 1800.0), 220.0) };
        r.kopniecia = 0;
        // Mocno rzucona śnieżka leci jak pocisk; upuszczona zostaje do toczenia.
        if r.r == Rzecz::Sniezka && v.0.hypot(v.1) > 420.0 {
            self.od_uwagi = 0.0;
            r.v.2 = 60.0;
            r.zabawa = None;
            return self.zacznij(Stan::Siedzi, 2.0);
        }
        // Smakołyk przełamuje każdy foch, zabawka nie zawsze.
        let sila = if r.zabawa.is_none() { 4.0 } else { 3.0 };
        if self.uwaga(sila) {
            let cel = (r_xy(&self.rzecz)).unwrap();
            self.zacznij(Stan::Idzie { cel, bieg: true, po: Po::Rzecz }, 15.0);
        }
    }

    // ---------- Ekran ----------
    pub fn ekran_przy(&self, p: P) -> Prostokat {
        let do_ekranu = |e: &Prostokat| odl(p, (p.0.clamp(e.x0, e.x1), p.1.clamp(e.y0, e.y1)));
        self.ekrany.iter().copied().min_by(|a, b| do_ekranu(a).total_cmp(&do_ekranu(b))).unwrap_or(Prostokat { x0: 0.0, y0: 0.0, x1: 1280.0, y1: 720.0 })
    }
    /// Najbliższy punkt, w którym zwierzak cały mieści się na ekranie.
    fn w_ekranie(&self, p: P) -> P {
        let e = self.ekran_przy(p);
        let (b, g) = (55.0 * self.s, 150.0 * self.s);
        (p.0.clamp(e.x0 + b, (e.x1 - b).max(e.x0 + b)), p.1.clamp(e.y0 + g, (e.y1 - 2.0).max(e.y0 + g)))
    }
    /// Odłączony monitor: wraca na najbliższy widoczny ekran.
    pub fn wroc_na_ekran(&mut self) {
        let p = self.w_ekranie((self.x, self.y));
        // Kto dopiero spada z nieba, jest poza ekranem celowo.
        if !matches!(self.stan, Stan::Trzymany | Stan::ZNieba { .. }) && odl(p, (self.x, self.y)) > 260.0 * self.s {
            (self.x, self.y) = p;
        }
    }
    fn losowy_cel(&self) -> P {
        // Nie staje tak, żeby narysowana kreska przechodziła mu przez środek.
        let mut p = self.gdziekolwiek();
        for _ in 0..8 {
            match self.wolne_miejsce(p) {
                Some(w) => return w,
                None => p = self.gdziekolwiek(),
            }
        }
        p
    }
    fn gdziekolwiek(&self) -> P {
        if self.ust.grawitacja {
            return self.cel_na_ziemi();
        }
        let e = if self.ekrany.len() > 1 && fastrand::f32() < 0.12 { *fastrand::choice(&self.ekrany).unwrap() } else { self.ekran_przy((self.x, self.y)) };
        let y = if self.ust.caly_ekran { los(e.y0, e.y1) } else { e.y1 };
        // Raczej krótkie spacery niż ciągłe bieganie od ściany do ściany.
        let x = if fastrand::f32() < 0.7 { self.x + los(-420.0, 420.0) } else { los(e.x0, e.x1) };
        let y = if self.ust.caly_ekran { lerp(self.y, y, 0.55) } else { y };
        self.w_ekranie((x.clamp(e.x0, e.x1), y))
    }
    /// Trzy serduszka jedno po drugim nad głową.
    fn serca(&mut self) {
        for (i, x) in [102.0, 166.0, 134.0].into_iter().enumerate() {
            self.znak(Znak::Serce, x, 40.0);
            if let Some(c) = self.czastki.last_mut() {
                c.zycie += 0.16 * i as f32;
            }
        }
    }
    fn znak(&mut self, znak: Znak, x: f32, y: f32) {
        if self.czastki.len() < 40 {
            self.czastki.push(Czastka { znak, x: x + los(-6.0, 6.0), y: y + los(-6.0, 6.0), vx: los(-10.0, 10.0), vy: los(-46.0, -30.0), zycie: 1.0 });
        }
    }

    // ---------- Jeden krok czasu ----------
    pub fn krok(&mut self, we: &Wejscie, sw: &mut dyn Swiat) {
        let dt = we.dt.min(0.1);
        if self.ekrany != we.ekrany {
            self.zza_ikony();
            self.zabierz_obrazek();
            self.ekrany.clone_from(&we.ekrany);
            // Trasa mogła właśnie zniknąć z ekranu.
            if self.tor.is_some() {
                self.zacznij(Stan::Siedzi, 1.0);
            }
        }
        let ruch_kursora = odl(we.kursor, self.kursor);
        self.kursor_stoi = if ruch_kursora > 1.0 { 0.0 } else { self.kursor_stoi + dt };
        for (v, d) in [(&mut self.v_kursora.0, we.kursor.0 - self.kursor.0), (&mut self.v_kursora.1, we.kursor.1 - self.kursor.1)] {
            dojdz(v, d / dt.max(0.001), 14.0, dt);
        }
        self.kursor = we.kursor;
        self.t += dt;
        self.na_opak = (self.na_opak - dt).max(0.0);
        let typ = self.usposobienie();
        let typ = if self.na_opak > 0.0 { typ.na_opak() } else { typ };
        // Stara mina najpierw znika, dopiero potem pojawia się nowa.
        let zmiana = typ != self.poza.typ;
        self.poza.typ_znika = (self.poza.typ_znika + if zmiana { dt } else { -dt } / 0.25).clamp(0.0, 1.0);
        if zmiana && self.poza.typ_znika >= 1.0 {
            self.poza.typ = typ;
        }
        self.tyknij(dt);
        self.glaskanie = (self.glaskanie - 90.0 * dt).max(0.0);
        self.po_kursorze -= dt;
        self.po_sniegu -= dt;
        self.po_strachu -= dt;
        self.po_oknie -= dt;
        self.po_ikonie -= dt;

        dojdz(&mut self.zwiniecie, self.zwiniety as u8 as f32, 13.0, dt);
        self.krok_dymka(dt, we.bezczynny);
        self.krok_rzeczy(dt);
        self.krok_zimy(dt);
        self.krok_nastroju(dt, we);
        self.krok_humoru(dt);
        self.krok_uczuc(dt, we, sw);
        self.krok_seansu(dt, sw);
        self.krok_rysunkow(dt);
        self.krok_przeszkod(dt);
        self.krok_sladu(dt);
        // Kursor nagle śmignął tuż obok: odruch jak u prawdziwego zwierzaka.
        if self.po_strachu <= 0.0
            && !self.ust.cisza
            && self.ust.emocje
            && self.v_kursora.0.hypot(self.v_kursora.1) * self.charakter().plochliwy > 2600.0
            && odl(self.kursor, (self.x, self.y - 75.0 * self.s)) < 130.0 * self.s
            && matches!(self.stan, Stan::Stoi | Stan::Siedzi | Stan::Idzie { po: Po::Nic, .. })
        {
            self.odruch();
        }
        if self.przybywa() && !matches!(self.stan, Stan::ZNieba { .. } | Stan::Trzymany | Stan::Laduje) {
            self.przywitaj();
        }
        self.krok_pokazu(dt);
        let przed = (self.x, self.y);
        self.graw.wcisniety = we.lewy;
        let c = match self.krok_grawitacji(dt, sw) {
            Some(c) => c,
            None => self.krok_stanu(dt, we, sw),
        };
        self.wygladz_uklad(dt);
        self.pilnuj_kresek(przed, dt);
        self.krok_pozy(dt, c);
        self.krok_obrazka(dt);
        self.posluchaj(dt);
        if self.fajerwerki > 0.0 {
            let przed = self.fajerwerki;
            self.fajerwerki -= dt;
            // Wybuch co 0,3 s, każdy w innym kolorze.
            if (przed / 0.3).ceil() != (self.fajerwerki / 0.3).ceil() {
                // Po bokach, bo nad głową jest dymek.
                let (x, y, k) = (if fastrand::bool() { los(-18.0, 14.0) } else { los(226.0, 254.0) }, los(0.0, 90.0), fastrand::choice([0xF25353, 0xFFC93C, 0x43B88C, 0x4B93D8, 0xE67BC0]).unwrap());
                for i in 0..12 {
                    let (kat, v) = (i as f32 * TAU / 12.0, if i % 2 == 0 { 44.0 } else { 25.0 });
                    self.czastki.push(Czastka { znak: Znak::Iskra(k), x, y, vx: kat.cos() * v, vy: kat.sin() * v, zycie: 1.0 });
                }
            }
        }
        for k in &mut self.czastki {
            k.x += k.vx * dt;
            k.y += k.vy * dt;
            k.zycie -= dt / if k.znak.nastroj() { 2.3 } else { 1.3 };
            if matches!(k.znak, Znak::Okruch(_) | Znak::Snieg) {
                k.vy += 260.0 * dt;
            }
        }
        self.czastki.retain(|k| k.zycie > 0.0);
        self.tempo_klatek = match self.stan {
            Stan::Spi | Stan::WDomku if self.byl_nieobecny => 0.25,
            Stan::Spi | Stan::WDomku if self.czastki.is_empty() => 0.09,
            Stan::Pulapka if self.drzemie_w_pulapce() && self.kursor_stoi > 240.0 => 0.25,
            Stan::Pulapka if self.drzemie_w_pulapce() && self.czastki.is_empty() => 0.09,
            Stan::Stoi | Stan::Siedzi | Stan::Smutny | Stan::Ignoruje => 0.033,
            Stan::Oglada | Stan::Tanczy(_) => self.tempo_seansu(),
            Stan::Zabawa if self.pokazuje_obrazek() => 0.033,
            Stan::Zabawa => self.tempo_skrytki().unwrap_or(0.016),
            _ => 0.016,
        };
        if self.w_ruchu_przez_ciezar() || self.malowanie.rysunki.iter().any(|r| r.rozpad.is_some() || r.znika) {
            self.tempo_klatek = 0.016;
        }
    }

    /// Strona, po której leży `x`; tuż nad zwierzakiem zostaje `teraz`, bo inaczej obracałby się co klatkę.
    fn ku(&self, x: f32, teraz: f32) -> f32 {
        if (x - self.x).abs() < 40.0 * self.s { teraz } else { (x - self.x).signum() }
    }

    /// Różnica między ostatnim układem poprzedniego stanu a pierwszym nowego rozkłada się na kilka klatek.
    fn wygladz_uklad(&mut self, dt: f32) {
        let spada = self.spada();
        let (r, u, (przed, stan)) = (&mut self.reszta, self.uklad, self.poprzedni);
        let k = (-15.0 * dt).exp();
        for q in [&mut r.dx, &mut r.lot, &mut r.obrot, &mut r.sx, &mut r.sy] {
            *q *= k;
        }
        // Gdy spada, zegar stoi, więc `t` nie mówi, że to nowy stan.
        if self.t <= dt && !spada || stan != self.stan {
            r.dx += przed.dx - u.dx;
            r.lot += przed.lot - u.lot;
            // Pełny obrót to ta sama poza.
            r.obrot += (przed.obrot - u.obrot + 180.0).rem_euclid(360.0) - 180.0;
            r.sx += przed.sx - u.sx;
            r.sy += przed.sy - u.sy;
        }
        self.poprzedni = (u, self.stan);
    }

    fn krok_dymka(&mut self, dt: f32, bezczynny: f32) {
        if let Some(d) = &mut self.dymek {
            if d.wazny && bezczynny > 60.0 && d.wiek > 0.3 {
                return;
            }
            d.zostalo -= dt;
            d.wiek += dt;
            if d.zostalo <= 0.0 {
                self.dymek = None;
            }
        }
        // Najpierw niech skończy ten obok.
        if self.dymek.is_none() && self.slucha == 0.0 && !self.kolejka.is_empty() {
            let (t, wazny) = self.kolejka.remove(0);
            self.mow_tak(t, wazny);
        }
    }

    fn krok_rzeczy(&mut self, dt: f32) {
        let (kursor, s) = (self.kursor, self.s);
        let ekran = r_xy(&self.rzecz).map(|p| self.ekran_przy(p));
        if let Some(p) = self.leci_sniezka().filter(|_| self.zima)
            && self.sniezka_w_balwana(p)
            && let Some(r) = &mut self.rzecz
        {
            r.rozprysk = 0.01;
        }
        if let Some(p) = self.leci_sniezka().filter(|p| odl(*p, (self.x, self.y - 75.0 * s)) < (88.0 * s).max(48.0) && !matches!(self.stan, Stan::Trzymany | Stan::WDomku)) {
            if let Some(r) = &mut self.rzecz {
                r.rozprysk = 0.01;
            }
            self.oberwij(p.0);
        }
        let ziemia = self.ziemia_rzeczy();
        let Some((r, e)) = self.rzecz.as_mut().zip(ekran) else { return };
        r.wiek += dt;
        if r.rozprysk > 0.0 {
            r.rozprysk += dt / 0.45;
            if r.rozprysk >= 1.0 {
                self.rzecz = None;
            }
            return;
        }
        if let Some((a, b, t)) = &mut r.pocisk {
            *t += dt;
            let k = (*t / 0.55).min(1.0);
            let luk = odl(*a, *b) * 0.22 * 4.0 * k * (1.0 - k);
            (r.x, r.y, r.obrot) = (lerp(a.0, b.0, k), lerp(a.1, b.1, k) - luk, k * 400.0);
            if k >= 1.0 {
                r.rozprysk = 0.01;
            }
            return;
        }
        if r.w_rece || r.zabawa == Some(Zabawa::Kropka) {
            (r.x, r.y) = if r.r.duza() { (kursor.0, kursor.1 + 60.0 * s) } else { kursor };
        } else {
            r.x += r.v.0 * dt;
            if let Some(ziemia) = ziemia {
                // Spada, odbija się i zostaje na podłodze.
                if r.y < ziemia - 1.0 || r.v.1 < 0.0 {
                    r.v.1 += 2200.0 * s * dt;
                    r.y += r.v.1 * dt;
                    if r.y >= ziemia {
                        r.y = ziemia;
                        r.v.1 = if r.v.1 > 300.0 * s && !r.r.duza() { -0.42 * r.v.1 } else { 0.0 };
                        if r.r == Rzecz::Sniezka && r.zabawa.is_none() {
                            r.rozprysk = 0.01;
                        }
                    }
                } else {
                    r.v.1 = 0.0;
                }
            } else {
                r.y += r.v.1 * dt;
            }
            r.z = (r.z + r.v.2 * dt).max(0.0);
            r.v.2 -= 900.0 * dt;
            if r.z <= 0.0 && r.v.2 < 0.0 {
                r.v.2 = if r.v.2 < -90.0 { -r.v.2 * 0.5 } else { 0.0 };
            }
            let sniezka = r.r == Rzecz::Sniezka;
            let tarcie = (if sniezka { -0.8 * dt } else { -1.7 * dt }).exp();
            r.v.0 *= tarcie;
            r.v.1 *= tarcie;
            let m = 26.0 * s;
            // Na styku monitorów nie ma ściany.
            let wolne = [(-m, 0.0), (m, 0.0), (0.0, -m), (0.0, m)].iter().all(|d| self.ekrany.iter().any(|q| q.zawiera((r.x + d.0, r.y + d.1))));
            for (boczna, p, v, a, b) in [(true, &mut r.x, &mut r.v.0, e.x0 + m, e.x1 - m), (false, &mut r.y, &mut r.v.1, e.y0 + m, e.y1 - m)] {
                if !wolne && (boczna || ziemia.is_none()) && (*p < a || *p > b) {
                    *p = p.clamp(a, b.max(a));
                    if !sniezka || r.zabawa.is_some() {
                        *v = -*v * 0.7;
                    } else if boczna {
                        r.rozprysk = 0.01;
                    } else {
                        // Rzucona nisko ślizga się po dolnej krawędzi zamiast od razu pęknąć.
                        *v = 0.0;
                    }
                }
            }
            // Rzucona śnieżka rozbija się, gdy wytraci prędkość.
            if sniezka && r.zabawa.is_none() && r.v.0.hypot(r.v.1) < 260.0 {
                r.rozprysk = 0.01;
            }
            if r.zabawa.is_some() {
                r.obrot += r.v.0 * dt / (22.0 * s) * 57.3;
            }
        }
        // Zapomniana rzecz znika.
        if r.wiek > if r.r == Rzecz::Sniezka { 25.0 } else { 90.0 } {
            self.rzecz = None;
        }
    }

    fn krok_nastroju(&mut self, dt: f32, we: &Wejscie) {
        let zajety = !matches!(self.stan, Stan::Stoi | Stan::Siedzi | Stan::Idzie { po: Po::Nic, .. });
        // Nikogo nie ma: drzemka. Po powrocie przywitanie.
        let razem = self.razem_z_nami(we.bezczynny);
        if we.bezczynny > 240.0 && !razem {
            if !self.byl_nieobecny && !zajety {
                self.byl_nieobecny = true;
                if self.ma_domek() { self.idz_do_domku() } else { self.zacznij(Stan::Spi, 1e6) }
            }
            return;
        }
        if self.byl_nieobecny && we.bezczynny < 1.0 {
            self.byl_nieobecny = false;
            self.od_uwagi = 0.0;
            self.wyjdz_z_domku();
            self.zacznij(Stan::Trik(Trik::Przeciaganie), 1.8);
            self.powiedz("powitanie");
        }
        // Ktoś właśnie puścił film albo piosenkę, więc jednak jest, tylko nie rusza myszą.
        self.byl_nieobecny &= !razem;
        let ch = self.charakter();
        // Wspólny film to też wspólny czas.
        self.od_uwagi += if razem { 0.0 } else { dt * ch.pieszczoch };
        self.foch = (self.foch - dt / 60.0).max(0.0);
        if self.ust.cisza || self.ust.ukryty || zajety || self.oprowadza() {
            return;
        }
        // Kto rzadko zagaduje, rzadko też domaga się uwagi.
        let spokoj = match self.ust.gadanie_min {
            0 => 3600.0,
            m @ 10.. => m as f32 * 60.0,
            _ => 0.0,
        };
        self.po_zaczepce += dt;
        if self.ust.emocje && self.foch <= 0.0 && self.po_zaczepce > spokoj {
            // Im dłużej bez uwagi, tym mocniej: najpierw zaczepia, potem smutek albo złość, na końcu foch.
            let co_ile = dt / 40.0;
            if self.od_uwagi > 420.0 && fastrand::f32() < co_ile {
                self.po_zaczepce = 0.0;
                match fastrand::u8(..if self.od_uwagi > 1100.0 { 10 } else { 7 }) {
                    0..=2 => {
                        let cel = self.w_ekranie((self.kursor.0 + 70.0 * self.s, self.kursor.1 + 60.0 * self.s));
                        self.zacznij(Stan::Idzie { cel, bieg: true, po: Po::Zaczepka }, 15.0);
                        self.powiedz("nuda");
                    }
                    3..=5 => {
                        self.zacznij(Stan::Smutny, 14.0);
                        self.powiedz("smutek");
                    }
                    6 => {
                        self.zacznij(Stan::Zly, 6.0);
                        self.zdenerwuj();
                        self.powiedz("zlosc");
                    }
                    _ => {
                        self.foch = 3.0 * ch.upor;
                        self.powiedz("foch");
                        if self.ma_domek() { self.idz_do_domku() } else { self.zacznij(Stan::Ignoruje, 20.0) }
                    }
                }
                return;
            }
        }
        self.do_gadania -= dt;
        if self.do_gadania <= 0.0 {
            self.do_gadania = self.ust.gadanie_min.max(1) as f32 * 60.0 * los(0.7, 1.3) / ch.gadula;
            if self.ust.gadanie_min > 0 && self.foch <= 0.0 && self.bez_odzywki() {
                let na_opak = fastrand::f32() < 0.06;
                match (self.ust.ciekawostki, self.ust.zarty) {
                    _ if (na_opak || fastrand::f32() < 0.22) && let Some(t) = self.wypowiedz_z_charakterem(if na_opak { "wyjatek" } else { "nuda" }) => {
                        self.mow(t);
                        self.na_opak = if na_opak { 9.0 } else { 0.0 };
                    }
                    _ if fastrand::f32() < 0.08 && self.wspomnij() => {}
                    _ if fastrand::f32() < 0.25 && self.powiedz_po_swojemu() => {}
                    (true, true) if fastrand::f32() < 0.4 => self.zart(),
                    (true, _) => self.ciekawostka(),
                    (false, true) => self.zart(),
                    _ => return,
                }
                self.zacznij(Stan::Siedzi, 6.0);
            }
        }
    }

    /// Co dalej, gdy skończył poprzednie zajęcie.
    fn nastepne(&mut self, we: &Wejscie, sw: &mut dyn Swiat) {
        // Po trafieniu śnieżką albo rozwaleniu bałwana oddaje, jeśli jest do kogo rzucić.
        if std::mem::take(&mut self.odwet) && self.zima && self.rzecz.is_none() && odl((self.x, self.y), self.kursor) > 170.0 * self.s {
            return self.zacznij(Stan::Rzuca { rzucona: false }, 1.6);
        }
        if std::mem::take(&mut self.do_lepienia) && self.zima && self.ma_domek() {
            return self.ulep_balwana();
        }
        if self.wroc_do_pulapki() {
            return;
        }
        if self.odsniezanie > 0.0 {
            return self.koniec_odsniezania();
        }
        // Ktoś rysuje: siedzi i patrzy na kredkę.
        if self.malowanie.kartka {
            return self.zacznij(Stan::Siedzi, 1.0);
        }
        if self.nastepny_rysunek() || self.dalej_tanczy() {
            return;
        }
        // Zadane pytanie czeka na odpowiedź, a przyciski nie mogą uciekać spod kursora.
        if self.dymek.as_ref().is_some_and(Dymek::czeka) {
            return self.zacznij(Stan::Siedzi, 2.0);
        }
        // Czekając na drugiego siedzi dalej, a nie siada od nowa: inaczej radość nigdy by nie minęła.
        if self.czeka_na_pare && self.bez_odzywki() && self.stan == Stan::Siedzi {
            self.dl = self.t + 1.0;
            return;
        }
        if !self.bez_odzywki() || self.czeka_na_pare {
            return self.zacznij(Stan::Siedzi, 1.0);
        }
        // Między jednym kołysaniem a drugim przy smutnej piosence siedzi albo powoli gdzieś idzie.
        if self.przy_smutnej() && !self.zly() {
            return if fastrand::u8(..10) < 7 {
                self.zacznij(Stan::Siedzi, los(4.0, 8.0))
            } else {
                let cel = self.losowy_cel();
                self.zacznij(Stan::Idzie { cel, bieg: false, po: Po::Nic }, 14.0)
            };
        }
        let ch = self.charakter();
        let k = fastrand::f32();
        let kursor_zywy = (1.5..25.0).contains(&self.kursor_stoi) && !we.lewy;
        // Zły nie tańczy i nie robi sztuczek; chodzi nadąsany i poluje na kursor.
        if !self.zly() && (self.wroc_do_rysunku() || self.sam_sie_bawi(kursor_zywy) || self.sam_wyciagnie(kursor_zywy)) {
            return;
        }
        if self.ust.cisza || self.ust.ukryty {
            return if k < 0.5 { self.zacznij(Stan::Siedzi, los(8.0, 20.0)) } else { self.zacznij(Stan::Spi, los(60.0, 180.0)) };
        }
        if self.ust.lapie_kursor && !self.drugi_psoci && !self.grzeczny && self.po_kursorze <= 0.0 && kursor_zywy && k < if self.zly() { 0.7 } else { 0.35 * ch.psota } {
            self.po_kursorze = if self.zly() { los(40.0, 90.0) } else { los(80.0, 240.0) / ch.psota };
            return self.zacznij(Stan::Idzie { cel: self.kursor, bieg: true, po: Po::Kursor }, 7.0);
        }
        // Okna i ikony rusza tylko wtedy, gdy nikt akurat nie pisze i nie klika.
        if !self.drugi_psoci && !self.grzeczny && self.po_oknie <= 0.0 && we.bezczynny > 4.0 && k < 0.5 {
            let zrobil = match fastrand::u8(..10) {
                0..=4 if self.ust.rusza_okna => self.przeciagnij_okno(sw, true),
                5 if self.ust.rusza_okna => self.zminimalizuj_okno(sw, true),
                6..=9 if self.ust.rusza_ikony && self.po_ikonie <= 0.0 && !sw.dosc_ikon() => {
                    self.po_ikonie = los(1800.0, 5400.0);
                    self.przeciagnij_ikone(sw)
                }
                _ => false,
            };
            self.po_oknie /= ch.psota;
            if zrobil {
                return self.powiedz("okno");
            }
        }
        if self.zima && self.ust.zabawy_na_sniegu && !self.zly() && self.po_sniegu <= 0.0 && k > 0.4 {
            return self.zimowa_zabawa(kursor_zywy);
        }
        // Udziały zajęć zależą od charakteru: energiczny więcej biega i psoci, śpioch częściej drzemie.
        let udzialy = [0.46 * ch.energia, 0.20 / ch.energia, 0.14, if self.ust.sztuczki && !self.zly() { 0.11 * ch.energia } else { 0.0 }, 0.09 * ch.spioch];
        let mut k = fastrand::f32() * udzialy.iter().sum::<f32>();
        let co = udzialy.iter().position(|u| {
            k -= u;
            k < 0.0
        });
        match co {
            Some(0) => {
                let cel = self.losowy_cel();
                self.zacznij(Stan::Idzie { cel, bieg: fastrand::f32() < 0.18 * ch.energia, po: Po::Nic }, 14.0);
            }
            Some(1) => self.zacznij(Stan::Siedzi, los(4.0, 11.0) / ch.energia),
            Some(2) => self.zacznij(Stan::Stoi, los(1.5, 4.0)),
            Some(3) => self.losowa_sztuczka(),
            // Na drzemkę zwykle wraca do siebie, czasem pada tam, gdzie stoi.
            _ if self.ma_domek() && fastrand::f32() < 0.8 => self.idz_do_domku(),
            _ => self.zacznij(Stan::Spi, los(25.0, 70.0) * ch.spioch),
        }
    }

    fn krok_stanu(&mut self, dt: f32, we: &Wejscie, sw: &mut dyn Swiat) -> Cele {
        let mut c = Cele { patrz: self.patrz_na(self.kursor), ..Default::default() };
        let mut cel_v = (0.0, 0.0);
        let koniec = self.t >= self.dl;
        match self.stan {
            Stan::Stoi | Stan::Siedzi => {
                c.siad = (self.stan == Stan::Siedzi) as u8 as f32;
                c.radosc = if self.stan == Stan::Siedzi && self.poza.radosc > 0.4 && self.t < 2.4 { 1.0 } else { 0.0 };
                c.zlosc = if self.zly() && c.radosc == 0.0 { 0.8 } else { 0.0 };
                c.smutek = if self.przy_smutnej() && c.radosc == 0.0 { 0.5 } else { 0.0 };
                if koniec {
                    if self.rzecz.as_ref().is_some_and(|r| r.w_rece) {
                        self.rzuc();
                    } else {
                        self.nastepne(we, sw);
                    }
                }
            }
            Stan::Para(g) => self.krok_pary(g, dt, &mut c),
            Stan::ZNieba { za, cel, gora } => self.krok_nieba(dt, za, cel, gora, &mut c),
            Stan::Spi => {
                c.sen = 1.0;
                if self.t > 1.0 && fastrand::f32() < dt * 0.7 {
                    self.znak(Znak::Zet, OS + 68.0 * self.kier, 118.0);
                }
                if koniec {
                    self.zacznij(Stan::Trik(Trik::Przeciaganie), 1.8);
                }
            }
            Stan::Idzie { mut cel, bieg, po } => {
                match po {
                    Po::Rzecz => match r_xy(&self.rzecz) {
                        Some(p) => cel = self.miejsce_przy_rzeczy(p),
                        None => self.t = f32::MAX,
                    },
                    Po::Kursor => {
                        // Jadąc, stoi słupka, więc pyszczek ma wyżej i bliżej osi.
                        let (dx, dy) = if self.jedzie() { (18.0, 104.0) } else { (34.0, 76.0) };
                        // Podchodzi z tej strony, po której już jest; strona liczona z kierunku zmieniałaby się przy każdym obrocie.
                        let bok = if self.x <= self.kursor.0 { 1.0 } else { -1.0 };
                        cel = (self.kursor.0 - bok * dx * self.s, self.kursor.1 + dy * self.s);
                    }
                    Po::Domek => cel = (self.domek.0, self.domek.1 + 4.0),
                    Po::Przytul => cel = self.przy_kursorze(),
                    _ => {}
                }
                let cel = if po == Po::Domek { cel } else { self.w_ekranie(cel) };
                let cel = if !self.ust.grawitacja || self.w_locie || self.przeszkody.przeskok.is_some() {
                    cel
                } else {
                    // To, po co idzie, może wisieć w powietrzu.
                    let dokladnie = matches!(po, Po::Kursor | Po::Przytul | Po::Ciagnij(..) | Po::Minimalizuj(_) | Po::Domek | Po::Rysunek(_) | Po::Odsniez(_) | Po::Film);
                    let Some(cel) = self.po_ziemi(cel, dokladnie, &mut c) else {
                        self.dl += dt;
                        return c;
                    };
                    cel
                };
                // Z grawitacją staje na podłodze, a nie co do piksela w celu, więc nie skacze o te parę pikseli.
                let juz = self.ust.grawitacja && self.przeszkody.przeskok.is_none() && odl((self.x, self.y), cel) < 9.0 * self.s + 3.0;
                if !juz && self.przeskakuje(cel, po, dt, &mut c) {
                    self.dl += dt;
                    self.przerwij_figure();
                    return c;
                }
                let d = odl((self.x, self.y), cel);
                // Jedzenie wylądowało wysoko nad nim: popatrzy chwilę w górę i odpuści, zamiast tuptać pod spodem.
                if juz && po == Po::Rzecz && !self.w_locie && self.rzecz.as_ref().is_some_and(|r| self.y - r.y > 150.0 * self.s && r.v.0.hypot(r.v.1) < 60.0) {
                    self.dl = self.dl.min(self.t + 0.8);
                    c.patrz = (0.2, -1.0);
                }
                let predkosc = if self.w_locie { 260.0 } else if bieg { 300.0 } else { 88.0 * self.poza.typ.chod().tempo } * self.g.tempo * (self.s / 0.625).clamp(0.7, 1.6);
                // Im szybciej biegnie, tym wcześniej hamuje, więc nie przelatuje celu i nie musi zawracać.
                let (predkosc, hamulec) = if self.jedzie() {
                    let spacer = !bieg && matches!(po, Po::Nic | Po::Domek) && self.ust.sztuczki && self.foch <= 0.0 && !self.zly() && !self.przy_smutnej();
                    (self.jazda(predkosc, bieg, d, spacer, dt, &mut c), jazda::HAMULEC)
                } else {
                    (predkosc, 4.5)
                };
                let k = (d / (28.0 * self.s).max(predkosc / hamulec)).min(1.0) * predkosc / d.max(0.01);
                cel_v = ((cel.0 - self.x) * k, (cel.1 - self.y) * k);
                c.patrz = (0.5, 0.0);
                c.radosc = if matches!(po, Po::Rzecz | Po::Oddaj | Po::Schowaj(_)) { 0.45 } else { 0.0 };
                c.zlosc = if self.foch > 0.0 || self.zly() { 1.0 } else { 0.0 };
                // Ląduje tuż przed celem.
                c.leci = (self.w_locie && d > 48.0 * self.s) as u8 as f32;
                // Jedzenie doturlało się bliżej: zaczyna jeść i cofa się pyszczkiem do niego, zamiast zawracać.
                let przy_misce = po == Po::Rzecz && self.rzecz.as_ref().is_some_and(|r| r.zabawa.is_none() && r.z < 2.0 && odl((self.x, self.y), (r.x, r.y + 14.0 * self.s)) < 78.0 * self.s);
                if we.lewy && po == Po::Kursor {
                    self.zacznij(Stan::Siedzi, 3.0);
                } else if self.t > self.dl {
                    // Przed dojściem, bo to, po co szedł, mogło zniknąć mu sprzed nosa i stałby tak bez końca.
                    self.zacznij(Stan::Siedzi, 2.0);
                } else if d < 9.0 * self.s + 3.0 || przy_misce {
                    if self.w_locie && self.ust.grawitacja && !przy_misce {
                        // Podłoga łapie tylko tuż nad sobą, więc ptak lecący od dołu spadłby spod samej krawędzi okna.
                        self.y = cel.1;
                    }
                    self.doszedl(po, sw);
                }
            }
            Stan::Trik(t) => {
                let k = (self.t / self.dl).min(1.0);
                c.radosc = (t != Trik::Przeciaganie && t != Trik::Popisowa) as u8 as f32 * 0.9;
                self.poza.trik = if t == Trik::Popisowa { k } else { 0.0 };
                self.uklad = uklad_triku(t, k);
                self.poza.odruch = 0.0;
                if t == Trik::Odruch {
                    let mut z = Poza { czas: self.poza.czas, patrz: c.patrz, ..Default::default() };
                    self.uklad = self.postac().ruch_odruchu(k, &mut z);
                    // Odruch opisuje ruch zwierzaka patrzącego w prawo.
                    self.uklad.dx *= self.przod.signum();
                    self.uklad.obrot *= self.przod.signum();
                    self.poza.mrug = self.poza.mrug.max(z.mrug);
                    self.poza.odruch = k.max(0.001);
                    self.poza.krok = if z.krok > 0.0 { z.krok } else { self.poza.krok };
                    c = Cele { siad: z.siad, sen: z.sen, ruch: z.ruch, radosc: z.radosc, smutek: z.smutek, zlosc: z.zlosc, pysk: z.pysk, patrz: z.patrz, slupek: z.slupek, lapki: z.lapki, mrug: z.mrug, ..Default::default() };
                }
                if t == Trik::Przeciaganie {
                    self.poza.mrug = (k * PI).sin().max(0.0).sqrt();
                    c.pysk = (k * PI).sin();
                }
                if t == Trik::Taniec && fastrand::f32() < dt * 3.0 {
                    self.znak(Znak::Nuta, los(60.0, 180.0), 60.0);
                }
                if koniec {
                    if !matches!(t, Trik::Przeciaganie | Trik::Odruch) {
                        for x in [70.0, 120.0, 170.0] {
                            self.znak(Znak::Gwiazdka, x, 60.0);
                        }
                    }
                    if std::mem::take(&mut self.na_butach.nowe) && t == Trik::Kreciolek && !self.para && !self.czeka_na_pare && !self.ust.cisza && !self.ust.ukryty {
                        // Nowe łyżwy albo rolki trzeba od razu wypróbować.
                        let cel = self.losowy_cel();
                        self.zacznij(Stan::Idzie { cel, bieg: false, po: Po::Nic }, 14.0);
                    } else {
                        self.zacznij(Stan::Siedzi, 2.0);
                    }
                }
            }
            Stan::Je(r) => {
                c.pysk = (self.t * 11.0).sin() * 0.5 + 0.4;
                c.patrz = (0.6, 1.0);
                let picie = r == self.g.picie;
                // Dziobie jedzenie w rytm gryzienia, a pije spokojniej, z pyszczkiem nisko.
                let kes = if picie { 10.0 + 1.5 * (self.t * 7.0).sin() } else { 8.5 + 3.0 * (self.t * 11.0).sin() };
                self.uklad.obrot = kes * (self.t * 4.0).min(1.0) * self.kier;
                // Dosuwa się do miski na ostatnich krokach.
                if let Some(p) = r_xy(&self.rzecz) {
                    let m = self.w_ekranie(self.miejsce_przy_rzeczy(p));
                    cel_v = ((m.0 - self.x) * 6.0, (m.1 - self.y) * 6.0);
                }
                if !picie {
                    if let Some(rz) = &mut self.rzecz {
                        rz.skala = (1.0 - self.t / self.dl).max(0.05);
                    }
                    if fastrand::f32() < dt * 9.0 {
                        let m = miejsce_pyska(self.postac(), &self.poza);
                        self.znak(Znak::Okruch([0xF2B36B, 0xD6F03A, 0xF4756B][fastrand::usize(..3)]), OS + (m.0 + 20.0 - OS) * self.kier, m.1 + 20.0);
                    }
                }
                if koniec && self.para {
                    self.rzecz = None;
                    self.zacznij(Stan::Para(para::Gest::Cieszy), 0.6);
                    self.serca();
                } else if koniec {
                    self.rzecz = None;
                    self.foch = 0.0;
                    self.zacznij(Stan::Siedzi, 3.5);
                    self.poza.radosc = 1.0;
                    if self.zly() {
                        self.udobruchaj(1.0);
                    } else {
                        self.powiedz(if picie { "picie" } else { "jedzenie" });
                        self.serca();
                    }
                    self.zaprzyjaznij(3);
                    self.zabawy.zapamietaj(self.g.id, |p| p.smakolyki += 1);
                }
            }
            Stan::Miejsce(r) => {
                self.kier = 1.0;
                match r {
                    Rzecz::Kolowrotek => {
                        c.ruch = 1.7;
                        self.poza.krok = (self.poza.krok + dt * 2.6).fract();
                        c.radosc = 0.4;
                    }
                    Rzecz::Dzwonek => {
                        self.uklad = uklad_triku(Trik::Taniec, (self.t / 3.0).fract());
                        c.radosc = 1.0;
                        if fastrand::f32() < dt * 3.0 {
                            self.znak(Znak::Nuta, los(60.0, 180.0), 60.0);
                        }
                    }
                    Rzecz::Szczotka => {
                        // Ociera się bokiem: napiera na włosie, kołysze się i mruży oczy z zadowolenia.
                        let (f, g) = (self.t * 3.0).sin_cos();
                        let k = (self.t * 2.0).min(1.0);
                        self.uklad = Uklad { dx: (-5.0 + 7.0 * f) * k, obrot: 4.5 * g * k, sy: 1.0 + 0.025 * f * g * k, ..Default::default() };
                        c.radosc = (self.t % 5.0 < 3.8) as u8 as f32;
                    }
                    Rzecz::Kaluza | Rzecz::Babelki => {
                        self.uklad = uklad_triku(Trik::Podskoki, (self.t / 2.4).fract());
                        c.radosc = 1.0;
                    }
                    _ => {
                        c.siad = 1.0;
                        c.radosc = (self.t < 4.0 || self.t % 6.0 > 4.0) as u8 as f32;
                    }
                }
                if koniec {
                    self.rzecz = None;
                    self.zacznij(Stan::Siedzi, 3.0);
                    self.powiedz("zabawa");
                }
            }
            Stan::Laser => {
                // Patrzy na kropkę, a nie tam, gdzie akurat jedzie: inaczej kręciłby się przy niej w kółko.
                let bok = self.kursor.0 - self.x;
                if bok.abs() > 12.0 * self.s {
                    self.kier = bok.signum();
                }
                let cel = self.w_ekranie((self.kursor.0 - self.kier * 30.0 * self.s, self.kursor.1 + 40.0 * self.s));
                let cel = if self.ust.grawitacja { self.za_kropka(cel) } else { cel };
                let d = odl((self.x, self.y), cel);
                let k = (d / (40.0 * self.s)).min(1.0) * 380.0 * self.g.tempo / d.max(0.01);
                cel_v = ((cel.0 - self.x) * k, (cel.1 - self.y) * k);
                c.patrz = (0.6, 0.6);
                if d < 20.0 * self.s {
                    // Pacanie kropki: krótkie przypadnięcia do ziemi.
                    let f = (self.t * 9.0).sin().max(0.0);
                    self.uklad = Uklad { sy: 1.0 - 0.10 * f, sx: 1.0 + 0.07 * f, ..Default::default() };
                    c.radosc = 0.45;
                }
                if koniec {
                    self.rzecz = None;
                    self.zacznij(Stan::Siedzi, 3.0);
                    self.powiedz("zabawa");
                }
            }
            Stan::Trzymany => {
                c.wisi = 1.0;
                c.pysk = 0.55;
                let s = self.s;
                // Wisi za kark: kark (130, 62) jest dokładnie pod kursorem.
                // Podniesiony dolatuje do ręki, a potem już się jej trzyma.
                let tempo = 16.0 + 900.0 * self.t * self.t;
                dojdz(&mut self.x, self.kursor.0 - self.kier * 20.0 * s, tempo, dt);
                dojdz(&mut self.y, self.kursor.1 + 148.0 * s, tempo, dt);
                let w = (self.v_kursora.0 * 0.045).clamp(-34.0, 34.0);
                dojdz(&mut self.uklad.obrot, w + (self.t * 6.0).sin() * 3.0, 9.0, dt);
                self.v = (0.0, 0.0);
                self.trzymany_wysoko(&mut c, dt);
                if !we.lewy {
                    self.pusc();
                }
            }
            Stan::Laduje => {
                cel_v = self.v;
                let tarcie = (-3.4 * dt).exp();
                self.v = (self.v.0 * tarcie, self.v.1 * tarcie);
                // Najpierw krótki spadek, potem spłaszczenie i sprężynowanie.
                let po = (self.t - CZAS_SPADKU).max(0.0);
                // Po upadku z nieba plaska się mocniej.
                let sila = if self.przybywa() && !self.postac().lata() { 0.55 } else { 0.24 };
                let k = sila * (-po * 7.0).exp() * (po * 22.0).sin();
                self.uklad = Uklad { lot: SPADEK * (1.0 - (self.t / CZAS_SPADKU).powi(2)).max(0.0), sx: 1.0 + k, sy: 1.0 - k, ..Default::default() };
                let p = self.w_ekranie((self.x, self.y));
                (self.x, self.y) = (lerp(self.x, p.0, 0.3), lerp(self.y, p.1, 0.3));
                if koniec {
                    self.v = (0.0, 0.0);
                    self.zacznij(Stan::Stoi, 1.0);
                    self.po_ladowaniu();
                }
            }
            Stan::TrzymaKursor { v, ostatni, opor } => {
                // Kursor powinien być tam, gdzie go zostawił; różnica to ręka właściciela.
                let (dx, dy) = (self.kursor.0 - ostatni.0, self.kursor.1 - ostatni.1);
                let szarpniecie = dx.hypot(dy);
                // Trzeba powalczyć: liczy się mocne szarpanie, a zwierzak z czasem odzyskuje siły.
                let opor = (opor + szarpniecie - 160.0 * dt).max(0.0);
                let (moc, zly) = (self.moc_chwytu(), self.zly());
                // Zły nie puści od pierwszego szarpnięcia ani od kliknięcia.
                let opor = if zly { (opor + if we.lewy { moc * 0.5 * dt } else { 0.0 }).min(moc * 1.01 * self.t / 2.5) } else { opor };
                let zmeczenie = (opor / moc).min(1.0);
                // Ciągnięty jedzie kawałek za ręką, zapiera się i kręci łebkiem.
                self.x += dx * 0.22;
                self.y += dy * 0.22;
                let tempo = 1.0 - 0.8 * (szarpniecie / 12.0).min(1.0);
                // Z grawitacją ucieka po ziemi, a z powietrza spada razem z kursorem.
                let v = if self.ust.grawitacja { (v.0.hypot(v.1.min(0.0)).max(120.0).copysign(v.0), self.ciezar(v.1, dt)) } else { v };
                let p = self.w_ekranie((self.x + v.0 * tempo * dt, self.y + v.1 * tempo * dt));
                let p = if self.ust.grawitacja { (p.0, p.1.min(self.na_ziemi((p.0, self.y)).1)) } else { p };
                let v = (if (p.0 - self.x).abs() < 0.01 { -v.0 } else { v.0 }, if (p.1 - self.y).abs() < 0.01 { -v.1 } else { v.1 });
                (self.x, self.y) = p;
                self.v = (0.0, 0.0);
                self.kier = v.0.signum();
                c.ruch = tempo * 1.6;
                self.przebieraj(v.0.hypot(v.1) * tempo * dt);
                self.uklad.obrot = (self.t * 26.0).sin() * (2.0 + 9.0 * zmeczenie) * (szarpniecie / 6.0).min(1.0);
                c.radosc = if zmeczenie < 0.5 && !zly { 0.45 } else { 0.0 };
                c.zlosc = if zly { 1.0 } else if zmeczenie > 0.6 { 0.7 } else { 0.0 };
                c.patrz = (0.6, 0.0);
                if opor > moc {
                    // Wyszarpany: leci do tyłu i siada zdziwiony.
                    self.v = (-self.kier * 380.0, 60.0);
                    self.zacznij(Stan::Laduje, 0.8);
                    for x in [70.0, 120.0, 170.0] {
                        self.znak(Znak::Gwiazdka, x, 50.0);
                    }
                    if zly {
                        // Siłowanie trochę rozładowuje złość.
                        self.gniew = (self.gniew - 0.25).max(0.1);
                        let t = self.ogolne("kursor_oddany", "");
                        self.mow(t);
                    }
                } else if koniec || we.lewy && !zly {
                    self.zacznij(Stan::Siedzi, 3.0);
                    if zly {
                        let t = self.ogolne("kursor_oddany", "");
                        self.mow(t);
                    } else {
                        self.poza.radosc = 1.0;
                    }
                } else {
                    let m = self.pysk_na_ekranie((self.x, self.y));
                    let m = (m.0.round(), m.1.round());
                    sw.ustaw_kursor(m);
                    self.kursor = m;
                    self.stan = Stan::TrzymaKursor { v, ostatni: m, opor };
                }
            }
            Stan::Ciagnie { co, kier, mut droga, razem, pcha } => {
                // `kier` = dokąd jedzie okno. Ciągnąc idzie tyłem, pchając przodem.
                let przodem = if pcha { kier } else { -kier };
                self.kier = przodem;
                // Rusza szarpnięciami: zaparcie, mocny ruch, chwila oddechu.
                let takt = ((self.t - 0.6) * 5.5).sin();
                let sila = if self.t > 0.6 { takt.max(0.0) } else { 0.0 };
                let zaparcie = (self.t * 2.5).min(1.0);
                self.uklad.obrot = if pcha { 13.0 } else { -12.0 } * przodem * zaparcie * (0.65 + 0.35 * sila);
                self.uklad.sx = 1.0 + if pcha { -0.05 } else { 0.06 } * sila;
                self.uklad.sy = 1.0 / self.uklad.sx;
                c.pysk = if pcha { 0.0 } else { 0.45 };
                c.patrz = (0.7, 0.0);
                self.poza.mrug = 0.55 * sila;
                let krok = 190.0 * sila * dt * (self.s / 0.625).clamp(0.7, 1.5);
                droga += krok;
                self.x += kier * krok;
                c.ruch = 0.5 + 0.9 * sila;
                c.wisi = 0.7 * self.wisi_na_czyms() as u8 as f32;
                self.przebieraj(przodem * kier * krok);
                if krok > 0.0 {
                    if fastrand::f32() < dt * 7.0 {
                        self.znak(Znak::Para, if pcha { 65.0 } else { 90.0 }, 200.0);
                    }
                    let dx = kier * droga;
                    match co {
                        Ciagane::Okno(id, (x, y)) => sw.ustaw_okno(id, x + dx, y),
                        Ciagane::Ikona(id, (x, y)) => sw.ustaw_ikone(id, (x + dx, y)),
                    }
                }
                self.stan = Stan::Ciagnie { co, kier, droga, razem, pcha };
                // Dwa razy na sekundę patrzy, czy nic tego nie zakryło.
                let zakryte = (self.t * 2.0) as i32 != ((self.t - dt) * 2.0) as i32
                    && match co {
                        Ciagane::Okno(id, _) => !self.widoczne_okna(sw).iter().any(|o| o.id == id),
                        // Nie przez `ikony()`: ono numeruje je od nowa.
                        Ciagane::Ikona(_, (x, y)) => sw.okna().iter().any(|o| o.r.zawiera((x + kier * droga, y))),
                    };
                if droga >= razem || we.lewy || koniec || zakryte {
                    self.zacznij(Stan::Siedzi, 3.0);
                    self.poza.radosc = 1.0;
                }
            }
            Stan::Wciska { id, zrobione } => {
                let k = (self.t / self.dl).min(1.0);
                self.uklad = Uklad { lot: 26.0 * (k * PI).sin(), sy: 1.0 - 0.14 * (k * TAU).sin().min(0.0).abs(), ..Default::default() };
                c.radosc = 1.0;
                if k > 0.6 && !zrobione {
                    // Zanim doszedł, ktoś mógł zacząć w tym oknie pracować albo czymś je zasłonić.
                    if self.widoczne_okna(sw).iter().any(|o| o.id == id && !(self.psota && o.aktywne)) {
                        sw.minimalizuj(id);
                    }
                    self.stan = Stan::Wciska { id, zrobione: true };
                }
                if koniec {
                    self.zacznij(Stan::Siedzi, 3.0);
                }
            }
            Stan::WDomku => {
                (self.x, self.y) = self.domek;
                c.sen = (self.foch <= 0.0) as u8 as f32;
                c.siad = 1.0 - c.sen;
                c.zlosc = c.siad;
                if koniec && !self.byl_nieobecny && self.foch <= 0.0 {
                    self.wyjdz_z_domku();
                    self.zacznij(Stan::Trik(Trik::Przeciaganie), 1.8);
                }
            }
            Stan::Lepi => {
                // Pierwszy skok rozbija starego bałwana, potem rosną trzy kule.
                self.kier = 1.0;
                self.balwan = if self.t < 0.5 { self.balwan } else { ((self.t - 1.0) / (self.dl - 2.0)).clamp(0.0, 1.0) };
                c.radosc = 0.45;
                let f = (self.t * 6.5).sin().max(0.0);
                self.uklad = Uklad { obrot: 9.0 * f, lot: 9.0 * f, dx: 7.0 * f, ..Default::default() };
                let ile = if (0.45..0.8).contains(&self.t) { 60.0 } else { 9.0 };
                if self.t < self.dl - 1.2 && fastrand::f32() < dt * ile {
                    self.znak(Znak::Snieg, los(150.0, 215.0), los(120.0, 190.0));
                }
                if koniec {
                    self.zacznij(Stan::Trik(Trik::Podskoki), 1.3);
                    let t = self.ogolne("balwan", "");
                    self.mow(t);
                }
            }
            Stan::Rzuca { rzucona } => {
                let cel = self.cel_rzutu.unwrap_or(self.kursor);
                self.kier = if cel.0 > self.x { 1.0 } else { -1.0 };
                // Zamach do tyłu, potem szybki wyrzut całym ciałem.
                let k = (self.t / 0.6).min(1.0);
                let wyrzut = (-(self.t - 0.6).max(0.0) * 5.0).exp();
                let zamach = -20.0 * k * k * (3.0 - 2.0 * k);
                self.uklad.obrot = lerp(zamach, 18.0 * wyrzut, zabawy::plynnie(self.t, 0.56, 0.66)) * self.kier;
                c.radosc = if self.t > 0.6 { 1.0 } else { 0.0 };
                if self.t > 0.6 && !rzucona {
                    self.stan = Stan::Rzuca { rzucona: true };
                    let start = (self.x + self.kier * 45.0 * self.s, self.y - 95.0 * self.s);
                    self.rzecz = Some(NaEkranie { r: Rzecz::Sniezka, zabawa: None, x: start.0, y: start.1, z: 0.0, v: (0.0, 0.0, 0.0), obrot: 0.0, w_rece: false, skala: 1.0, wiek: 0.0, kopniecia: 0, pocisk: Some((start, cel, 0.0)), rozprysk: 0.0 });
                }
                if koniec && self.para {
                    self.zacznij(Stan::Para(para::Gest::Stoi), 0.6);
                } else if koniec {
                    self.zacznij(Stan::Siedzi, 3.0);
                    self.poza.radosc = 1.0;
                    let t = self.ogolne("sniezka", "");
                    self.mow(t);
                }
            }
            Stan::LapiePlatki => {
                (c.siad, c.patrz, c.pysk) = (1.0, (0.3, -1.0), 0.95);
                self.uklad.obrot = -7.0 * (self.t * 3.0).min(1.0) * self.kier;
                if fastrand::f32() < dt * 2.4 && self.t < self.dl - 1.0 {
                    self.czastki.push(Czastka { znak: Znak::Platek, x: los(95.0, 185.0), y: -8.0, vx: los(-6.0, 6.0), vy: los(62.0, 84.0), zycie: 1.0 });
                }
                if koniec {
                    self.zacznij(Stan::Siedzi, 3.0);
                    self.poza.radosc = 1.0;
                    let t = self.ogolne("snieg", "");
                    self.mow(t);
                }
            }
            Stan::Odsnieza { kier, styl } => self.krok_odsniezania(dt, kier, styl, &mut c),
            Stan::Toczy { kier } => {
                self.kier = kier;
                let v = 95.0 * self.g.tempo.clamp(0.6, 1.2) * (self.s / 0.625);
                let e = self.ekran_przy((self.x, self.y));
                let nowy = self.x + kier * v * dt;
                let brzeg = nowy < e.x0 + 70.0 * self.s || nowy > e.x1 - 70.0 * self.s;
                let s = self.s;
                // Doszedł mniej więcej na miejsce; łapki dosuwają się do linii śniegu.
                let linia = self.pokrywy.iter().filter(|w| w.rodzaj != Rodzaj::Nawis && nowy > w.x0 && nowy < w.x1).map(|w| w.y - 1.0).find(|y| (y - self.y).abs() < 45.0 * s);
                if let Some(l) = linia {
                    dojdz(&mut self.y, l, 9.0, dt);
                }
                let y = self.y;
                let przed = (nowy + kier * 70.0 * s, y - 2.0);
                let snieg = self.pokrywy.iter().find(|w| (w.y - y).abs() < 14.0 && przed.0 > w.x0 && przed.0 < w.x1).map_or(0.0, |w| w.pelnosc(przed.0 + kier * (13.0 * s + 14.0)));
                self.kop(przed, (13.0 * s).max(9.0));
                let k = match &mut self.rzecz {
                    Some(r) if r.r == Rzecz::Sniezka && r.rozprysk <= 0.0 && !r.w_rece => {
                        r.wiek = 0.0;
                        r.skala = (r.skala + (0.04 + 0.32 * snieg) * dt).min(2.4);
                        r.x = nowy + kier * (48.0 + 15.0 * r.skala) * s;
                        r.y = y - 19.0 * r.skala * s;
                        r.obrot += kier * v * dt / (15.0 * r.skala * s) * 57.3;
                        r.skala
                    }
                    _ => {
                        self.zacznij(Stan::Siedzi, 2.0);
                        return c;
                    }
                };
                self.x = nowy;
                self.uklad.obrot = kier * (7.0 + 2.0 * k + 2.0 * (self.t * 9.0).sin());
                c.ruch = 1.2;
                self.przebieraj(v * dt);
                c.patrz = (0.7, 0.3);
                if fastrand::f32() < dt * 8.0 {
                    self.znak(Znak::Snieg, 165.0, 205.0);
                }
                if koniec || brzeg {
                    self.zacznij(Stan::Trik(Trik::Podskoki), 1.2);
                    let t = self.ogolne("snieg", "");
                    self.mow(t);
                }
            }
            Stan::Tarza => {
                let k = (self.t / self.dl).min(1.0);
                self.uklad = uklad_triku(Trik::Fikolek, (k * 2.0).fract());
                self.uklad.obrot *= if k < 0.5 { 1.0 } else { -1.0 };
                self.uklad.lot *= 0.4;
                c.radosc = 1.0;
                if fastrand::f32() < dt * 26.0 {
                    self.znak(Znak::Snieg, los(60.0, 170.0), los(165.0, 205.0));
                }
                if koniec {
                    self.zacznij(Stan::Siedzi, 3.0);
                    self.poza.radosc = 1.0;
                    let t = self.ogolne("snieg", "");
                    self.mow(t);
                }
            }
            Stan::Zabawa => cel_v = self.krok_zabawy(dt, sw, &mut c),
            Stan::Rysunek => cel_v = self.krok_rysunku(dt, &mut c),
            Stan::Tor => self.krok_toru(dt, &mut c),
            Stan::Pulapka => cel_v = self.krok_pulapki(dt, &mut c),
            Stan::Oglada => self.krok_ogladania(dt, &mut c),
            Stan::Czuje(u) => cel_v = self.krok_uczucia(u, dt, &mut c),
            Stan::Tanczy(styl) => {
                self.krok_tanca(styl, dt, &mut c);
                if koniec && self.stan == Stan::Tanczy(styl) {
                    self.nastepne(we, sw);
                }
            }
            Stan::Czyta => self.krok_czytania(dt, &mut c),
            Stan::Smutny => {
                (c.siad, c.smutek, c.patrz) = (1.0, 1.0, (0.0, 0.8));
                if koniec {
                    self.zacznij(Stan::Stoi, 1.0);
                }
            }
            Stan::Zly => {
                c.zlosc = 1.0;
                let tup = (self.t * 9.0).sin().max(0.0);
                self.uklad = Uklad { lot: 5.0 * tup, ..Default::default() };
                if fastrand::f32() < dt * 2.5 {
                    self.znak(Znak::Para, if fastrand::bool() { 80.0 } else { 185.0 }, 70.0);
                }
                if koniec {
                    self.zacznij(Stan::Stoi, 1.0);
                }
            }
            Stan::Ignoruje => {
                // Odwraca się od kursora i zadziera nosek.
                self.kier = -self.ku(self.kursor.0, -self.kier);
                (c.siad, c.zlosc, c.patrz) = (1.0, 1.0, (1.0, -1.0));
                self.poza.mrug = 1.0;
                if koniec {
                    self.zacznij(Stan::Stoi, 1.0);
                }
            }
        }

        if !matches!(self.stan, Stan::Trzymany | Stan::WDomku | Stan::Ciagnie { .. } | Stan::TrzymaKursor { .. }) {
            // Zatrzymany w pół drogi też dojeżdża, zamiast nagle zacząć dreptać.
            let dojezdza = self.ust.stroj.do_jazdy() && self.poza.jazda.ile > 0.2 && matches!(self.stan, Stan::Stoi | Stan::Siedzi);
            let jedzie = self.jedzie() || dojezdza;
            if self.stan != Stan::Laduje {
                // Na łyżwach i rolkach rozpędza się łagodnie, a hamuje jak zawsze.
                let tempo = if jedzie && self.v.0.hypot(self.v.1) < cel_v.0.hypot(cel_v.1) { 3.6 } else { 9.0 };
                dojdz(&mut self.v.0, cel_v.0, tempo, dt);
                dojdz(&mut self.v.1, cel_v.1, tempo, dt);
            }
            self.x += self.v.0 * dt;
            self.y += self.v.1 * dt;
            let predkosc = self.v.0.hypot(self.v.1);
            if self.stan != Stan::Laduje && predkosc > 6.0 {
                // Do miski poprawia się przodem do niej, więc czasem tyłem.
                // W parze do jedzenia pod łapkami też się cofa, zamiast stawać tyłem do drugiego.
                let je = matches!(self.stan, Stan::Je(_)) || self.para && matches!(self.stan, Stan::Idzie { po: Po::Rzecz, .. });
                if jedzie && c.slupek == 0.0 {
                    self.sunie(predkosc, dt, &mut c);
                } else {
                    // 1,3 to zwykły chód, a od 1,6 bieg, niezależnie od wielkości zwierzaka na ekranie.
                    let v = predkosc / (68.0 * self.g.tempo.max(0.5) * (self.s / 0.625).clamp(0.7, 1.6));
                    c.ruch = c.ruch.max(v.clamp(0.35, 1.6));
                    // Ciężcy i powolni w biegu tylko wydłużają krok.
                    let galop = if self.postac().chod() == Chod::Wlasny { 0.0 } else if self.g.tempo < 0.8 { 0.4 } else { 1.0 };
                    c.chod = 1.0 + galop * ((v - 1.8) / 1.4).clamp(0.0, 1.0);
                    self.przebieraj(if je { self.v.0 * self.kier } else { predkosc } * dt);
                }
                if self.v.0.abs() > 14.0 && !je && self.stan != Stan::Laser {
                    self.kier = self.v.0.signum();
                }
            }
        }
        // Rzucony i zaczepiony w locie też wraca cały na ekran, cokolwiek teraz robi. W chowanego i z nieba wystaje celowo.
        if !matches!(self.stan, Stan::Trzymany | Stan::WDomku | Stan::Ciagnie { .. } | Stan::Zabawa | Stan::ZNieba { .. } | Stan::Laduje)
            // Ci sami dążą do celu na ekranie, a po drodze przechodzą przez styk monitorów, w którym `w_ekranie` by ich zatrzymał.
            && !matches!(self.stan, Stan::Idzie { .. } | Stan::Laser | Stan::Toczy { .. } | Stan::Odsnieza { .. } | Stan::Rysunek | Stan::Tor)
        {
            let p = self.w_ekranie((self.x, self.y));
            if odl(p, (self.x, self.y)) > 8.0 {
                dojdz(&mut self.x, p.0, 14.0, dt);
                dojdz(&mut self.y, p.1, 14.0, dt);
            }
        }
        if let Some(d) = &self.dymek {
            // Przy piosence rusza pyszczkiem do taktu, a na filmie nie gada z pełną buzią.
            if let Some(n) = self.wybrzmialo() {
                c.pysk = c.pysk.max(if self.spiewa(n, d) { (self.poza.czas * 13.0).sin() * 0.4 + 0.4 } else { 0.0 });
            } else if self.stan != Stan::Oglada && d.wiek < d.tekst.chars().count() as f32 * 0.045 {
                c.pysk = c.pysk.max((self.poza.czas * 15.0).sin() * 0.5 + 0.35);
            }
        }
        c
    }

    /// Łapki przebierają dokładnie tak szybko, jak przesuwa się ciało; `droga` w pikselach, ujemna = tyłem.
    fn przebieraj(&mut self, droga: f32) {
        self.poza.krok = (self.poza.krok + droga / (dlugosc_kroku(self.postac(), self.poza.ruch.max(0.35), self.poza.chod) * self.s)).rem_euclid(1.0);
    }

    fn miejsce_przy_rzeczy(&self, p: P) -> P {
        let r = self.rzecz.as_ref().unwrap();
        if r.r.duza() {
            return p;
        }
        // Staje z boku, żeby pyszczek był nad rzeczą.
        let z_boku = if r.zabawa.is_none() { 78.0 } else { 34.0 };
        let kier = if self.x <= p.0 { 1.0 } else { -1.0 };
        // Przy krawędzi ekranu nie ma tam miejsca, więc podchodzi z drugiej strony; na styku monitorów bywa, że z żadnej, i wtedy staje najbliżej, jak się da.
        let [tu, tam] = [kier, -kier].map(|k| p.0 - k * z_boku * self.s);
        let miesci = |x: f32| (self.w_ekranie((x, p.1)).0 - x).abs() < 1.0 && self.obok_na_tym_samym(x, p);
        let nad = if self.obok_na_tym_samym(tu, p) { tu } else { p.0 };
        let x = if miesci(tu) { tu } else if miesci(tam) { tam } else { nad };
        // Pochyła kreska bywa obok wyżej niż pod samą rzeczą.
        (x, if self.ust.grawitacja { self.na_ziemi((x, p.1)).1 } else { p.1 + 14.0 * self.s })
    }

    fn doszedl(&mut self, po: Po, sw: &mut dyn Swiat) {
        match po {
            Po::Nic => self.zacznij(Stan::Stoi, los(0.8, 2.5)),
            Po::Para => self.zacznij(Stan::Para(para::Gest::Stoi), 0.6),
            Po::Rysunek(id) => self.przy_rysunku(id),
            Po::Tor => self.zacznij(Stan::Tor, f32::MAX),
            Po::Zaczepka => {
                self.zacznij(Stan::Trik(Trik::Podskoki), 1.2);
                self.kier = if self.kursor.0 > self.x { 1.0 } else { -1.0 };
            }
            Po::Domek if !self.ma_domek() => self.zacznij(Stan::Stoi, 1.0),
            Po::Domek => self.zacznij(Stan::WDomku, los(60.0, 150.0)),
            Po::Podziw(x) => {
                self.kier = if x > self.x { 1.0 } else { -1.0 };
                self.zacznij(Stan::Trik(Trik::Podskoki), 1.5);
                let t = self.ogolne("balwan_gracza", "");
                self.mow(t);
            }
            Po::Odsniez(kier) => self.zacznij_odsniezac(kier),
            Po::Film => self.siadaj_do_filmu(),
            Po::Przytul => self.przytul(),
            Po::Balwan => {
                self.kier = 1.0;
                self.zacznij(Stan::Lepi, 9.0);
            }
            Po::Kula(kier) => {
                self.kier = kier;
                self.rzecz = Some(NaEkranie { r: Rzecz::Sniezka, zabawa: Some(Zabawa::Turla), x: self.x + kier * 60.0 * self.s, y: self.y, z: 0.0, v: (0.0, 0.0, 0.0), obrot: 0.0, w_rece: false, skala: 0.6, wiek: 0.0, kopniecia: 0, pocisk: None, rozprysk: 0.0 });
                self.zacznij(Stan::Toczy { kier }, los(6.0, 9.0));
            }
            Po::Oddaj => {
                self.upusc();
                self.zacznij(Stan::Siedzi, 4.0);
                self.poza.radosc = 1.0;
                self.powiedz("zabawa");
                self.zaprzyjaznij(3);
                self.zabawy.zapamietaj(self.g.id, |p| p.zabawy += 1);
            }
            Po::Schowaj(0) => {
                self.upusc();
                self.zacznij(Stan::Trik(Trik::Podskoki), 1.2);
                self.powiedz("zabawa");
            }
            Po::Schowaj(n) => {
                let cel = self.losowy_cel();
                self.zacznij(Stan::Idzie { cel, bieg: true, po: Po::Schowaj(n - 1) }, 8.0);
            }
            Po::Kursor => {
                self.kier = if self.x <= self.kursor.0 { 1.0 } else { -1.0 };
                let kat = los(-0.5, 0.5) + if self.kier > 0.0 { 0.0 } else { PI };
                let zly = self.zly();
                let v = if zly { 230.0 } else { 170.0 } * self.g.tempo.max(0.6);
                let m = self.kursor;
                self.zacznij(Stan::TrzymaKursor { v: (kat.cos() * v, kat.sin() * v), ostatni: m, opor: 0.0 }, if zly { los(11.0, 15.0) } else { los(2.5, 5.0) });
                if zly {
                    let t = self.ogolne("kursor_zly", "");
                    self.mow(t);
                } else {
                    self.powiedz("kursor");
                }
            }
            Po::Ciagnij(co, droga, pcha) => {
                // Ktoś mógł je przestawić albo zasłonić, zanim tu doszedł.
                let stoi = match co {
                    Ciagane::Okno(id, p) => self.widoczne_okna(sw).iter().any(|o| o.id == id && !o.powiekszone && odl((o.r.x0, o.r.y0), p) < 3.0),
                    Ciagane::Ikona(id, p) => sw.ikony().iter().any(|i| i.id == id && odl(i.srodek, p) < 3.0),
                };
                if !stoi {
                    return self.zacznij(Stan::Siedzi, 2.0);
                }
                self.kier = if pcha { droga.signum() } else { -droga.signum() };
                self.v = (0.0, 0.0);
                self.zacznij(Stan::Ciagnie { co, kier: droga.signum(), droga: 0.0, razem: droga.abs(), pcha }, 25.0);
            }
            Po::Minimalizuj(id) => {
                self.kier = 1.0;
                self.zacznij(Stan::Wciska { id, zrobione: false }, 0.75);
            }
            Po::Rzecz => {
                let _ = sw;
                let Some(r) = &mut self.rzecz else { return };
                // Jeszcze spada z góry: czeka na nią na dole.
                if self.ust.grawitacja && r.y < self.y - 60.0 * self.s {
                    return;
                }
                if r.r == Rzecz::Sniezka {
                    if r.rozprysk <= 0.0 && r.zabawa.is_some() {
                        self.kier = if r.x > self.x { 1.0 } else { -1.0 };
                        self.zacznij(Stan::Toczy { kier: self.kier }, los(5.0, 7.0));
                    }
                    return;
                }
                match r.zabawa {
                    None => {
                        r.v = (0.0, 0.0, 0.0);
                        self.v = (0.0, 0.0);
                        let (rz, x) = (r.r, r.x);
                        self.kier = (x - self.x).signum();
                        self.zacznij(Stan::Je(rz), 2.8);
                    }
                    Some(Zabawa::Miejsce) => {
                        let (rz, p) = (r.r, (r.x, r.y));
                        // Zwierzak trafia dokładnie w środek i stoi, bo zabawka rysuje się razem z nim.
                        (self.x, self.y) = self.w_ekranie(p);
                        self.v = (0.0, 0.0);
                        self.zacznij(Stan::Miejsce(rz), 14.0);
                    }
                    // W locie jeszcze nie złapie.
                    _ if r.z > 30.0 * self.s => {}
                    Some(Zabawa::Turla) if r.kopniecia < 4 => {
                        r.kopniecia += 1;
                        let kat = los(-0.7, 0.7);
                        r.v = (self.kier * 520.0 * kat.cos(), 520.0 * kat.sin(), 200.0);
                        self.t = 0.0;
                    }
                    Some(Zabawa::Turla) => {
                        self.odruch();
                        self.powiedz("zabawa");
                    }
                    Some(z) => {
                        self.w_pysku = Some(r.r);
                        self.rzecz = None;
                        let (cel, po) = if z == Zabawa::Kradnie { (self.losowy_cel(), Po::Schowaj(2)) } else { ((self.kursor.0 + 60.0 * self.s, self.kursor.1 + 60.0 * self.s), Po::Oddaj) };
                        self.zacznij(Stan::Idzie { cel, bieg: true, po }, 12.0);
                    }
                }
            }
        }
    }
    fn upusc(&mut self) {
        if let Some(r) = self.w_pysku.take() {
            let zabawa = self.g.zabawki.iter().find(|(q, _)| *q == r).map(|(_, z)| *z);
            let v = (self.kier * 60.0, 0.0, 120.0);
            self.rzecz = Some(NaEkranie { r, zabawa, x: self.x + self.kier * 50.0 * self.s, y: self.y - 12.0 * self.s, z: 20.0, v, obrot: 0.0, w_rece: false, skala: 1.0, wiek: 0.0, kopniecia: 0, pocisk: None, rozprysk: 0.0 });
        }
    }
    fn patrz_na(&self, p: P) -> P {
        let (dx, dy) = ((p.0 - self.x) / (320.0 * self.s), (p.1 - self.y + 100.0 * self.s) / (320.0 * self.s));
        let d = dx.hypot(dy);
        if d > 2.2 { (0.25, 0.0) } else { (dx.clamp(-1.0, 1.0) * self.kier, dy.clamp(-1.0, 1.0)) }
    }
    fn pysk_na_ekranie(&self, (x, y): P) -> P {
        let m = miejsce_pyska(self.postac(), &self.poza);
        (x + (m.0 - OS) * self.kier * self.s, y - (ZIEMIA - m.1) * self.s)
    }

    fn krok_pozy(&mut self, dt: f32, c: Cele) {
        let kica = self.postac().chod() == Chod::Kica;
        let z = &mut self.poza;
        z.stroj = self.ust.stroj;
        z.kica = kica;
        dojdz(&mut z.leci, c.leci, 6.0, dt);
        dojdz(&mut z.ruch, c.ruch * (1.0 - z.leci), 10.0, dt);
        dojdz(&mut z.chod, c.chod, 7.0, dt);
        dojdz(&mut z.siad, c.siad, 9.0, dt);
        dojdz(&mut z.sen, c.sen, 5.0, dt);
        dojdz(&mut z.radosc, c.radosc, 12.0, dt);
        dojdz(&mut z.slupek, c.slupek, 13.0, dt);
        dojdz(&mut z.zakrywa, c.zakrywa, 14.0, dt);
        dojdz(&mut z.lapki.0, c.lapki.0, 16.0, dt);
        dojdz(&mut z.lapki.1, c.lapki.1, 16.0, dt);
        dojdz(&mut z.smutek, c.smutek, 6.0, dt);
        dojdz(&mut z.zlosc, c.zlosc, 9.0, dt);
        dojdz(&mut z.pysk, c.pysk.max(0.0), 22.0, dt);
        dojdz(&mut z.wisi, c.wisi, 14.0, dt);
        let (j, cel) = (&mut z.jazda, c.jazda);
        for (q, cel, tempo) in [(&mut j.ile, cel.ile, 9.0), (&mut j.odpych, cel.odpych, 5.0), (&mut j.hamuje, cel.hamuje, 9.0), (&mut j.piruet, cel.piruet, 10.0), (&mut j.jaskolka, cel.jaskolka, 7.0)] {
            dojdz(q, cel, tempo, dt);
        }
        dojdz(&mut z.patrz.0, c.patrz.0, 8.0, dt);
        dojdz(&mut z.patrz.1, c.patrz.1, 8.0, dt);
        self.do_mrugniecia -= dt;
        if !matches!(self.stan, Stan::Ignoruje | Stan::Ciagnie { .. } | Stan::Trik(Trik::Przeciaganie)) {
            z.mrug = (1.0 - (self.do_mrugniecia / 0.09).abs()).max(c.mrug);
        }
        if self.do_mrugniecia < -0.1 {
            self.do_mrugniecia = los(1.8, 5.0);
        }
        self.poza_seansu(dt);
        if c.chwyt.0 > 0.0 {
            self.poza.chwyt = c.chwyt;
        }
        self.poza_uczuc(dt);
        // Obrót trwa zawsze tyle samo: rusza i kończy łagodnie, bo szerokość to sinus.
        self.przod += (self.kier - self.przod).clamp(-9.0 * dt, 9.0 * dt);
    }

    // ---------- Obrazki ----------
    fn uklad_klatki(&self) -> Uklad {
        let z = &self.poza;
        let (mut u, r) = (self.uklad, &self.reszta);
        (u.dx, u.lot, u.obrot, u.sx, u.sy) = (u.dx + r.dx, u.lot + r.lot, u.obrot + r.obrot, u.sx + r.sx, u.sy + r.sy);
        // Kołysanie w biegu wokół łap na ziemi, a nie wokół środka ciała.
        // W połowie zwrotu stoi prosto, żeby nie przeskoczył z jednego boku na drugi.
        let kat = pochylenie(z) * (self.przod * PI / 2.0).sin();
        u.obrot += kat;
        u.dx += (ZIEMIA - 145.0) * kat.to_radians().sin();
        // Jaskółka pochyla go tak mocno, że bez tego łyżwa wisiałaby nad ziemią.
        u.lot -= (ZIEMIA - 145.0) * (1.0 - kat.to_radians().cos()) * z.jazda.ile;
        u.lot += z.leci * (44.0 + 5.0 * (z.czas * 25.0).sin());
        // Obrót jest w układzie ekranu, a odbicie liczy się wcześniej, stąd znak.
        u.obrot *= self.przod.signum();
        // W połowie obrotu lekko przysiada i nigdy nie robi się płaski jak kartka.
        let bok = ((self.przod.abs() * PI / 2.0).sin() * self.zwrot()).max(0.42);
        // Hamując, ustawia się trochę bokiem do kierunku jazdy.
        u.sx *= self.przod.signum() * bok * (1.0 - 0.28 * z.jazda.hamuje);
        u.sy *= 1.0 - 0.1 * (1.0 - bok);
        u
    }
    /// Klatka zwierzaka; punkt (OS, ZIEMIA) płótna leży na (x, y) ekranu.
    pub fn klatka(&self) -> Pixmap {
        let (k, z) = (self.postac(), &self.poza);
        let (u, s) = (self.uklad_klatki(), self.s * self.glebia());
        let pm = obraz_z(s, MARG, |p| {
            let miejsce = if let Stan::Miejsce(r) = self.stan { Some(r) } else { None };
            if let Some(r) = miejsce {
                rzeczy::duza_tyl(p, r, self.t);
            }
            self.rysuj_zabawe(p, false);
            self.rysuj_seans(p, false);
            self.rysuj_gwiazdki(p, false);
            p.grupa(|p| {
                u.zastosuj(p);
                rysuj(p, k, z);
                if self.pryzma > 0.02 {
                    p.grupa(|p| {
                        p.przesun(0.0, 212.0);
                        snieg::kopczyk(p, 178.0 + 12.0 * self.pryzma, 34.0 * self.pryzma.sqrt());
                    });
                }
                if let Some(r) = self.w_pysku {
                    let m = miejsce_pyska(k, z);
                    p.przesun(m.0 + 4.0, m.1 + 10.0);
                    p.skaluj(0.85, 0.85, 0.0, 0.0);
                    rzeczy::mala(p, r, z.czas);
                }
            });
            if let Some(r) = miejsce {
                rzeczy::duza_przod(p, r, self.t);
            }
            self.rysuj_zabawe(p, true);
            self.rysuj_seans(p, true);
            self.rysuj_gwiazdki(p, true);
            for c in &self.czastki {
                rysuj_znak(p, c);
            }
        });
        let mut wynik = Pixmap::new(pm.width(), pm.height()).unwrap();
        self.rysuj_slad(&mut Plotno::nowe(&mut wynik, Transform::from_row(s, 0.0, 0.0, s, MARG[0] * s, MARG[1] * s)));
        if !matches!(self.stan, Stan::Trzymany | Stan::ZNieba { .. }) && !self.nad_ziemia() {
            // Skacząc w głąb ekranu, odrywa się od swojego cienia.
            let c = (6.0 * self.glebia() - 5.0).max(0.0) / (1.0 + u.lot.max(0.0) / 60.0);
            let x = OS + k.cien_x(z) * u.sx.signum();
            Plotno::nowe(&mut wynik, Transform::from_row(s, 0.0, 0.0, s, MARG[0] * s, MARG[1] * s)).elipsa(x, 211.0, 60.0 * c * u.sx.abs().min(1.0).max(0.6), 7.0 * c, alfa(0x14261D, 0.16 * c));
        }
        self.cienie_zabawy(&mut wynik);
        let k = self.cien_kubelka();
        if k > 0.0 {
            Plotno::nowe(&mut wynik, Transform::from_row(s, 0.0, 0.0, s, MARG[0] * s, MARG[1] * s)).elipsa(self.os_kubelka(), 210.0, 24.0 * k, 5.0 * k, alfa(0x14261D, 0.16 * k));
        }
        wynik.draw_pixmap(0, 0, pm.as_ref(), &PixmapPaint::default(), Transform::identity(), None);
        self.zaslon(&mut wynik);
        self.kartka_przed_zuchwa(&mut wynik);
        wynik
    }
    /// Skala domku: 1,6 raza większe płótno niż zwierzak, więc lokator ma swój zwykły rozmiar.
    pub fn klatka_domku(&self) -> Pixmap {
        let s = self.s * 1.6;
        let rysunek = |lokator: bool| {
            let l = self.lewy_domku();
            let mut pm = Pixmap::new(((BOK + l) * s).round() as u32, (BOK * s).round() as u32).unwrap();
            let mut p = Plotno::nowe(&mut pm, Transform::from_row(s, 0.0, 0.0, s, l * s, 0.0));
            let k = lerp(1.0, 0.36, self.zwiniecie);
            p.skaluj(k, k, OS, ZIEMIA);
            rysuj_domek(&mut p, self.postac(), self.poza.czas, (lokator && self.w_domku()).then_some(&self.poza));
            pm
        };
        let mut pm = rysunek(true);
        if self.zima {
            let puste = if self.w_domku() { snieg::szczyty(&rysunek(false)) } else { snieg::szczyty(&pm) };
            snieg::czapa(&mut pm, s * lerp(1.0, 0.5, self.zwiniecie), &puste);
        }
        let mut p = Plotno::nowe(&mut pm, Transform::from_row(s, 0.0, 0.0, s, self.lewy_domku() * s, 0.0));
        let k = lerp(1.0, 0.36, self.zwiniecie);
        p.grupa(|p| {
            p.skaluj(k, k, OS, ZIEMIA);
            self.rysuj_choinke(p);
            if self.zima {
                p.grupa(|p| {
                    p.przesun(-50.0, 212.0);
                    p.skaluj(0.95, 0.95, 0.0, 0.0);
                    if self.rozpad > 0.0 { snieg::rozpad(p, &[32.0, 24.0, 20.0], self.rozpad, true, 44.0) } else { snieg::balwan(p, self.poza.czas, self.balwan) }
                });
                snieg::zaspa(p, 12.0 - self.lewy_domku(), 230.0);
            }
        });
        if self.w_domku() {
            p.skaluj(0.625, 0.625, OS, ZIEMIA);
            for c in &self.czastki {
                rysuj_znak(&mut p, c);
            }
        }
        naklejka(&pm, (2.6 * s).max(1.2))
    }
}

fn r_xy(r: &Option<NaEkranie>) -> Option<P> {
    r.as_ref().map(|r| (r.x, r.y))
}

/// Do czego dąży poza w tej chwili.
#[derive(Default)]
struct Cele {
    zakrywa: f32,
    slupek: f32,
    jazda: Jazda,
    lapki: P,
    chwyt: (f32, P),
    mrug: f32,
    ruch: f32,
    chod: f32,
    siad: f32,
    sen: f32,
    radosc: f32,
    smutek: f32,
    zlosc: f32,
    pysk: f32,
    wisi: f32,
    leci: f32,
    patrz: P,
}

fn uklad_triku(t: Trik, k: f32) -> Uklad {
    let gladko = |a: f32, b: f32| {
        let x = ((k - a) / (b - a)).clamp(0.0, 1.0);
        x * x * (3.0 - 2.0 * x)
    };
    let mut u = Uklad::default();
    match t {
        Trik::Popisowa | Trik::Odruch => {}
        Trik::Salto => {
            let lot = (k - 0.25) / 0.5;
            let g = if lot < 0.0 { 0.15 * gladko(0.0, 0.2) * (1.0 - gladko(0.2, 0.25)) } else if lot < 1.0 { -0.07 * (lot * PI).sin() } else { 0.2 * (-(k - 0.75) * 12.0).exp() * ((k - 0.75) * 26.0).sin() };
            (u.sx, u.sy) = (1.0 + g, 1.0 - g);
            if (0.0..1.0).contains(&lot) {
                u.lot = 34.0 * 4.0 * lot * (1.0 - lot) * 0.9;
                u.obrot = -360.0 * lot * lot * (3.0 - 2.0 * lot);
            }
        }
        Trik::Kreciolek => {
            let f = (gladko(0.0, 1.0) * TAU * 3.0).cos();
            u.sx = if f.abs() < 0.15 { 0.15 * f.signum() } else { f };
        }
        Trik::Podskoki => {
            let f = (k * PI * 3.0).sin().abs();
            u.lot = 26.0 * f;
            let g = 0.10 * (1.0 - f).powi(4) * (k * PI).sin();
            (u.sx, u.sy) = (1.0 + g, 1.0 - g);
        }
        Trik::Taniec => {
            let f = k * TAU * 4.0;
            u.obrot = f.sin() * 11.0;
            u.lot = f.sin().abs() * 7.0;
            u.dx = (f * 0.5).sin() * 8.0;
        }
        Trik::Przeciaganie => {
            let f = (k * PI).sin();
            (u.sx, u.sy) = (1.0 + 0.15 * f, 1.0 - 0.13 * f);
        }
        Trik::Fikolek => {
            u.obrot = 360.0 * gladko(0.1, 0.85);
            u.lot = 34.0 * (k * PI).sin();
        }
    }
    u
}

fn rysuj_znak(p: &mut Plotno, c: &Czastka) {
    let r = (c.zycie * 4.0).min(1.0) * ((1.0 - c.zycie) * 9.0).clamp(0.0, 1.0);
    p.grupa(|p| {
        p.przesun(c.x, c.y);
        p.skaluj(r, r, 0.0, 0.0);
        match c.znak {
            Znak::Serce => uczucia::rysuj_ikonke(p, uczucia::Ikonka::Serce, 0.0),
            Znak::Zet => uczucia::rysuj_ikonke(p, uczucia::Ikonka::Zet, 0.0),
            Znak::Nuta => {
                p.elipsa(-4.0, 7.0, 5.0, 4.0, 0x6B3FA0);
                p.obrysuj(&otwarta(&[(0., 7.), (0., -9.), (8., -5.)]), 3.0, 0x6B3FA0);
            }
            Znak::Ikonka(i) => uczucia::rysuj_ikonke(p, i, c.zycie),
            Znak::Okruch(k) => p.elipsa(0.0, 0.0, 3.4, 3.0, k),
            Znak::Iskra(k) => p.elipsa(0.0, 0.0, 6.0, 6.0, k),
            Znak::Para => {
                p.elipsa(-4.0, 0.0, 7.0, 6.0, 0xC9D3DA);
                p.elipsa(4.0, -3.0, 8.0, 7.0, 0xE3EAEE);
            }
            Znak::Snieg => p.elipsa(0.0, 0.0, 5.0, 4.6, 0xFFFFFF),
            Znak::Platek => {
                for i in 0..3 {
                    let k = i as f32 * PI / 3.0 + c.zycie * 3.0;
                    p.linia(&[(k.cos() * 6.0, k.sin() * 6.0), (-k.cos() * 6.0, -k.sin() * 6.0)], 2.2, 0xB9D9F0);
                }
            }
            Znak::Gwiazdka => p.wypelnij(&wielokat(&std::array::from_fn::<P, 10, _>(|i| {
                let (k, r) = (i as f32 * TAU / 10.0 - PI / 2.0, if i % 2 == 0 { 9.0 } else { 4.2 });
                (k.cos() * r, k.sin() * r)
            })), 0xFFC93C),
        }
    });
}
fn otwarta(q: &[P]) -> tiny_skia::Path {
    let mut b = tiny_skia::PathBuilder::new();
    b.move_to(q[0].0, q[0].1);
    q[1..].iter().for_each(|q| b.line_to(q.0, q.1));
    b.finish().unwrap()
}

#[cfg(test)]
mod testy {
    use super::*;
    #[derive(Default)]
    pub(super) struct Atrapa {
        pub(super) kursor: Option<P>,
        zminimalizowane: Vec<isize>,
        okno_x: f32,
        /// O tyle człowiek przestawił okno.
        przestawione: f32,
        /// Okna leżące nad tamtym.
        pub(super) nad: Vec<Okno>,
        pub(super) pasek: Vec<Prostokat>,
    }
    impl Swiat for Atrapa {
        fn pasek(&mut self) -> Option<Vec<Prostokat>> {
            Some(self.pasek.clone())
        }
        fn okna(&mut self) -> Vec<Okno> {
            let d = self.przestawione;
            let mut okna = self.nad.clone();
            okna.push(Okno { id: 7, r: Prostokat { x0: 900.0 + d, y0: 300.0, x1: 1500.0 + d, y1: 700.0 }, powiekszone: false, aktywne: false });
            okna
        }
        fn ustaw_okno(&mut self, _: isize, x: f32, _: f32) {
            self.okno_x = x;
        }
        fn minimalizuj(&mut self, id: isize) {
            self.zminimalizowane.push(id);
        }
        fn ikony(&mut self) -> Vec<Ikona> {
            vec![]
        }
        fn ustaw_ikone(&mut self, _: usize, _: P) {}
        fn ustaw_kursor(&mut self, p: P) {
            self.kursor = Some(p);
        }
    }
    pub(super) const EKRANY: [Prostokat; 2] = [Prostokat { x0: 0.0, y0: 0.0, x1: 1920.0, y1: 1032.0 }, Prostokat { x0: -1920.0, y0: 41.0, x1: 0.0, y1: 1073.0 }];
    #[test]
    fn fajerwerki_strzelaja_i_gasna() {
        let (mut z, mut sw) = (silnik(), Atrapa::default());
        z.fajerwerki();
        let we = Wejscie { dt: 0.02, kursor: (0.0, 0.0), lewy: false, bezczynny: 0.0, ekrany: EKRANY.to_vec() };
        let iskry = |z: &Silnik| z.czastki.iter().filter(|c| matches!(c.znak, Znak::Iskra(_))).count();
        let mut najwiecej = 0;
        for _ in 0..350 {
            z.krok(&we, &mut sw);
            najwiecej = najwiecej.max(iskry(&z));
        }
        assert!(najwiecej >= 24, "{najwiecej}");
        assert_eq!(iskry(&z), 0);
    }
    /// „Tak” należy do pytania, które widać: ani stare pytanie, ani przypomnienie nie dostaje cudzych przycisków.
    #[test]
    fn nowe_pytanie_zastepuje_to_co_wisi() {
        for co in ["pytanie", "przypomnienie", "gadanie", "nic"] {
            let (mut z, mut sw) = (silnik(), Atrapa::default());
            przez(&mut z, &mut sw, 20.0, (400.0, 500.0));
            z.dymek = None;
            z.kolejka.clear();
            match co {
                "pytanie" => _ = z.zapytaj("Włączyć grawitację?".into()),
                "przypomnienie" => z.przypomnij("Zadzwoń do mamy".into()),
                "gadanie" => z.mow("Ładny dzień"),
                _ => {}
            }
            przez(&mut z, &mut sw, 0.4, (400.0, 500.0));
            let nr = z.zapytaj("Mam już iść?".into());
            let d = z.dymek.as_ref().unwrap();
            assert!(d.tekst == "Mam już iść?" && d.pyta && d.nr == nr, "{co}: {}", d.tekst);
            assert_eq!(z.kolejka.iter().any(|k| k.0 == "Zadzwoń do mamy" && k.1), co == "przypomnienie", "{co}");
            assert!(!z.kolejka.iter().any(|k| k.0.contains("grawitację")), "{co}");
        }
    }
    /// Kto cały dzień słucha muzyki, też dostaje pytania; w filmie nikt nie przeszkadza.
    #[test]
    fn przy_muzyce_mozna_pytac() {
        for co in [crate::media::Co::Muzyka, crate::media::Co::Film] {
            let (mut z, mut sw) = (silnik(), Atrapa::default());
            z.ust.gadanie_min = 3;
            z.seans.gra = Some(crate::media::Gra { co, tytul: "Coś".into(), wykonawca: String::new(), okno: 0 });
            przez(&mut z, &mut sw, 30.0, (400.0, 500.0));
            let mut mozna = 0;
            for _ in 0..600 {
                przez(&mut z, &mut sw, 1.0, (400.0, 500.0));
                mozna += z.moze_pytac() as u32;
            }
            assert!(if co == crate::media::Co::Muzyka { mozna > 60 } else { mozna == 0 }, "{co:?}: {mozna} z 600 s");
        }
    }
    #[test]
    fn dopytuje_takze_w_tancu_i_na_filmie() {
        for co in [crate::media::Co::Muzyka, crate::media::Co::Film] {
            let (mut z, mut sw) = (silnik(), Atrapa::default());
            z.seans.gra = Some(crate::media::Gra { co, tytul: "Coś".into(), wykonawca: String::new(), okno: 0 });
            przez(&mut z, &mut sw, 60.0, (400.0, 500.0));
            z.mow("Jeszcze parę pytań…");
            // Zaraz po tym, jak zniknie dymek, a nie po całym tańcu albo filmie.
            let po = (0..40).find(|_| {
                przez(&mut z, &mut sw, 1.0, (400.0, 500.0));
                z.moze_dopytac()
            });
            assert!(po.is_some_and(|s| s < 12), "{co:?}: po {po:?} s, {:?}", z.stan);
            let nr = z.zapytaj("Radzić?".into());
            przez(&mut z, &mut sw, 20.0, (400.0, 500.0));
            assert!(z.dymek.as_ref().is_some_and(|d| d.nr == nr && d.pyta), "{co:?}: pytanie zniknęło, {:?}", z.stan);
        }
    }
    #[test]
    fn przypomnienia_nie_przepadaja() {
        let (mut z, mut sw) = (silnik(), Atrapa::default());
        z.ust.cisza = true;
        let mut we = Wejscie { dt: 0.05, kursor: (0.0, 0.0), lewy: false, bezczynny: 0.0, ekrany: EKRANY.to_vec() };
        z.przypomnij("P0".into());
        for i in 0..5 {
            z.mow(format!("gadanie {i}"));
            z.przypomnij(format!("P{}", i + 1));
        }
        z.krok(&we, &mut sw);
        z.krok(&we, &mut sw);
        // Nikogo nie ma: pierwsze czeka na dymku.
        we.bezczynny = 100.0;
        for _ in 0..4000 {
            z.krok(&we, &mut sw);
        }
        assert!(z.dymek.as_ref().is_some_and(|d| d.tekst == "P0"));
        we.bezczynny = 0.0;
        let mut byly = vec!["P0".to_string()];
        for _ in 0..2000 {
            z.krok(&we, &mut sw);
            if let Some(d) = &z.dymek && byly.last() != Some(&d.tekst) {
                byly.push(d.tekst.clone());
            }
        }
        assert_eq!(byly[..6], ["P0", "P1", "P2", "P3", "P4", "P5"], "{byly:?}");
    }
    #[test]
    fn schowany_nie_psoci() {
        let (mut z, mut sw) = (silnik(), Atrapa::default());
        z.ust.ukryty = true;
        z.przestan();
        for i in 0..72000 {
            // Mysz cały czas się rusza, więc jest kogo zaczepiać.
            let we = Wejscie { dt: 0.1, kursor: (600.0 + (i % 90) as f32 * 5.0, 500.0), lewy: false, bezczynny: 0.0, ekrany: EKRANY.to_vec() };
            z.krok(&we, &mut sw);
        }
        assert!(sw.kursor.is_none() && sw.zminimalizowane.is_empty() && sw.okno_x == 0.0);
    }
    pub(super) fn silnik() -> Silnik {
        fastrand::seed(3);
        Silnik::nowy(Ustawienia::default(), Worki::new(), 1.0, (600.0, 600.0), (1700.0, 1020.0))
    }
    pub(super) fn przez(z: &mut Silnik, sw: &mut Atrapa, sek: f32, kursor: P) {
        for _ in 0..(sek * 60.0) as u32 {
            let kursor = sw.kursor.take().unwrap_or(kursor);
            z.krok(&Wejscie { dt: 1.0 / 60.0, kursor, lewy: false, bezczynny: 5.0, ekrany: EKRANY.to_vec() }, sw);
            assert!(z.x.is_finite() && z.y.is_finite());
        }
    }
    #[test]
    fn dwie_godziny_na_ekranie() {
        let (mut z, mut sw) = (silnik(), Atrapa::default());
        for i in 0..7200 {
            przez(&mut z, &mut sw, 1.0, (400.0 + (i / 3 % 900) as f32, 500.0));
            // W chowanego siedzi tuż za krawędzią ekranu.
            assert!(z.zabawa_trwa() || EKRANY.iter().any(|e| e.zawiera((z.x, z.y - 1.0))), "uciekł na {:?} w stanie {:?}", (z.x, z.y), z.stan);
        }
    }
    #[test]
    fn zjada_podane_jedzenie() {
        let (mut z, mut sw) = (silnik(), Atrapa::default());
        przez(&mut z, &mut sw, 0.1, (900.0, 500.0));
        z.daj(Rzecz::Kosc, None);
        z.rzuc();
        przez(&mut z, &mut sw, 9.0, (900.0, 500.0));
        assert!(z.rzecz.is_none());
    }
    #[test]
    fn staje_przed_miska_a_nie_na_niej() {
        // Z lewej, z prawej i przy samej krawędzi ekranu.
        for (start, miska) in [(600.0, 900.0), (1300.0, 900.0), (1860.0, 1830.0), (1500.0, 1900.0)] {
            let (mut z, mut sw) = (silnik(), Atrapa::default());
            (z.x, z.y) = (start, 600.0);
            przez(&mut z, &mut sw, 0.1, (miska, 500.0));
            z.daj(Rzecz::Kosc, None);
            z.rzuc();
            for _ in 0..600 {
                przez(&mut z, &mut sw, 0.02, (miska, 500.0));
                if matches!(z.stan, Stan::Je(_)) && z.t > 0.8 {
                    break;
                }
            }
            let przed = (z.rzecz.as_ref().unwrap().x - z.x) * z.kier / z.s;
            assert!((70.0..86.0).contains(&przed), "start {start}, miska {miska}: {przed}");
        }
    }
    #[test]
    fn lapki_nie_slizgaja_sie_po_ziemi() {
        for (id, bieg) in [("pies", false), ("pies", true), ("krolik", false), ("krolik", true), ("kaczka", false), ("slon", true)] {
            let (mut z, mut sw) = (silnik(), Atrapa::default());
            z.ust.gatunek = id.into();
            z.g = gatunki::znajdz(id).unwrap();
            (z.x, z.y) = (100.0, 700.0);
            z.zacznij(Stan::Idzie { cel: (1800.0, 700.0), bieg, po: Po::Nic }, 60.0);
            z.w_locie = false;
            przez(&mut z, &mut sw, 1.0, (0.0, 0.0));
            for _ in 0..60 {
                let (x, a) = (z.x, wymach(&z.poza, TYL_B));
                przez(&mut z, &mut sw, 1.0 / 60.0, (0.0, 0.0));
                let b = wymach(&z.poza, TYL_B);
                if a.1 == 0.0 && b.1 == 0.0 {
                    let slizg = (z.x - x) / z.s + b.0 - a.0;
                    assert!(slizg.abs() < 0.1, "{id}, bieg {bieg}: {slizg}");
                }
            }
        }
    }
    #[test]
    fn przynosi_pilke() {
        let (mut z, mut sw) = (silnik(), Atrapa::default());
        przez(&mut z, &mut sw, 0.1, (900.0, 500.0));
        z.daj(Rzecz::Pilka, Some(Zabawa::Aport));
        z.rzuc();
        let mut niosl = false;
        for _ in 0..200 {
            przez(&mut z, &mut sw, 0.1, (900.0, 500.0));
            niosl |= z.w_pysku == Some(Rzecz::Pilka);
        }
        assert!(niosl && z.w_pysku.is_none());
    }
    #[test]
    fn przesuwa_i_minimalizuje_okno() {
        let (mut z, mut sw) = (silnik(), Atrapa::default());
        przez(&mut z, &mut sw, 0.1, (100.0, 100.0));
        for _ in 0..6 {
            sw.okno_x = 0.0;
            assert!(z.przeciagnij_okno(&mut sw, false));
            przez(&mut z, &mut sw, 28.0, (100.0, 100.0));
            assert!(sw.okno_x > 0.0 && sw.okno_x < 850.0, "okno na {}", sw.okno_x);
        }
        assert!(z.zminimalizuj_okno(&mut sw, false));
        przez(&mut z, &mut sw, 12.0, (100.0, 100.0));
        assert_eq!(sw.zminimalizowane, [7]);
    }
    /// Okno przestawione przez człowieka, zanim zwierzak doszedł, zostaje tam, gdzie je postawił.
    #[test]
    fn nie_cofa_okna_ruszonego_w_drodze() {
        let (mut z, mut sw) = (silnik(), Atrapa::default());
        przez(&mut z, &mut sw, 0.1, (100.0, 100.0));
        assert!(z.przeciagnij_okno(&mut sw, false));
        sw.przestawione = 40.0;
        przez(&mut z, &mut sw, 28.0, (100.0, 100.0));
        assert_eq!(sw.okno_x, 0.0, "ruszył cudze okno");
    }
    /// Okna schowanego za innym nie rusza, choćby zakryło je coś dopiero w drodze albo w połowie ciągnięcia.
    #[test]
    fn nie_rusza_okna_ktorego_nie_widac() {
        let nad = |x0: f32, x1: f32, powiekszone| Okno { id: 9, r: Prostokat { x0, y0: 0.0, x1, y1: 1032.0 }, powiekszone, aktywne: true };
        let (mut z, mut sw) = (silnik(), Atrapa::default());
        przez(&mut z, &mut sw, 0.1, (100.0, 100.0));
        // Całe zakryte, zakryty kawałek paska, powiększone okno na drugim monitorze, okno tuż obok.
        for (okno, widac) in [(nad(0.0, 1920.0, true), false), (nad(1300.0, 1900.0, false), false), (nad(-1920.0, 0.0, true), true), (nad(200.0, 900.0, false), true)] {
            sw.nad = vec![okno];
            assert_eq!(z.widoczne_okna(&mut sw).iter().any(|o| o.id == 7), widac, "{:?}", sw.nad);
        }
        // Większe okno pod spodem niczego nie zasłania.
        sw.nad.clear();
        let okna = [sw.okna().remove(0), nad(0.0, 1920.0, true)];
        assert!(z.widac(&okna, 0) && !z.widac(&[okna[1].clone(), okna[0].clone()], 1));
        sw.nad = vec![nad(0.0, 1920.0, true)];
        for samo in [true, false] {
            assert!(!z.przeciagnij_okno(&mut sw, samo));
        }
        assert!(!z.zminimalizuj_okno(&mut sw, true));
        // Zakryte w drodze.
        for zwija in [false, true] {
            sw.nad.clear();
            assert!(if zwija { z.zminimalizuj_okno(&mut sw, true) } else { z.przeciagnij_okno(&mut sw, true) });
            sw.nad = vec![nad(0.0, 1920.0, true)];
            przez(&mut z, &mut sw, 28.0, (100.0, 100.0));
            assert!(sw.okno_x == 0.0 && sw.zminimalizowane.is_empty(), "ruszył zakryte okno");
        }
        // Zakryte w połowie ciągnięcia.
        sw.nad.clear();
        assert!(z.przeciagnij_okno(&mut sw, true));
        for _ in 0..1500 {
            przez(&mut z, &mut sw, 1.0 / 60.0, (100.0, 100.0));
            if matches!(z.stan, Stan::Ciagnie { droga, .. } if droga > 20.0) {
                break;
            }
        }
        assert!(matches!(z.stan, Stan::Ciagnie { .. }));
        sw.nad = vec![nad(0.0, 1920.0, true)];
        przez(&mut z, &mut sw, 0.6, (100.0, 100.0));
        assert!(!matches!(z.stan, Stan::Ciagnie { .. }), "dalej ciągnie zakryte okno");
        // Ikonę też puszcza, gdy zakryje ją okno.
        for (okno, ciagnie) in [(None, true), (Some(nad(0.0, 1920.0, true)), false)] {
            z.zacznij(Stan::Ciagnie { co: Ciagane::Ikona(0, (400.0, 500.0)), kier: 1.0, droga: 0.0, razem: 260.0, pcha: false }, 25.0);
            sw.nad = okno.into_iter().collect();
            przez(&mut z, &mut sw, 0.6, (100.0, 100.0));
            assert_eq!(matches!(z.stan, Stan::Ciagnie { .. }), ciagnie);
        }
    }
    #[test]
    fn pytanie_czeka_na_odpowiedz_i_nie_ucieka() {
        for id in ["pies", "papuga", "kot"] {
            let (mut z, mut sw) = (silnik(), Atrapa::default());
            z.g = gatunki::znajdz(id).unwrap();
            assert!(z.wolny());
            let nr = z.zapytaj("Gramy?".into());
            let miejsce = (z.x, z.y);
            for i in 0..23 {
                przez(&mut z, &mut sw, 1.0, (100.0, 100.0));
                // Inne odzywki czekają w kolejce, a nie zasłaniają przycisków.
                z.mow("Inne");
                assert!(z.dymek.as_ref().is_some_and(|d| d.nr == nr && d.pyta) && odl(miejsce, (z.x, z.y)) < 3.0, "{id}: {i} s");
            }
            przez(&mut z, &mut sw, 4.0, (100.0, 100.0));
            assert!(z.dymek.as_ref().is_some_and(|d| d.tekst == "Inne" && !d.pyta), "{id}");
        }
    }
    /// Wyrzucony z rozmachem za każdy brzeg, także zaczepiony w locie, po chwili stoi cały na ekranie.
    #[test]
    fn nie_da_sie_go_wyrzucic_za_ekran() {
        let mut zle = vec![];
        for nr in 0..160u64 {
            fastrand::seed(nr);
            let (mut z, mut sw) = (silnik(), Atrapa::default());
            z.ekrany = EKRANY.to_vec();
            (z.x, z.y) = (900.0, 700.0);
            let kat = nr as f32 * 0.7;
            let krok = |z: &mut Silnik, sw: &mut Atrapa, k: P, lewy: bool| z.krok(&Wejscie { dt: 1.0 / 60.0, kursor: k, lewy, bezczynny: 0.0, ekrany: EKRANY.to_vec() }, sw);
            krok(&mut z, &mut sw, (900.0, 600.0), true);
            z.chwyc();
            let e = EKRANY[0];
            let mut k = (900.0, 600.0);
            for i in 0..40 {
                if i > 28 {
                    // Kursor sam zatrzymuje się na brzegu monitora.
                    k = ((k.0 + kat.cos() * 170.0).clamp(e.x0, e.x1 - 1.0), (k.1 + kat.sin() * 170.0).clamp(e.y0, e.y1 + 47.0));
                }
                krok(&mut z, &mut sw, k, true);
            }
            let przerwa = fastrand::usize(..45);
            for i in 0..300 {
                krok(&mut z, &mut sw, k, false);
                if i == przerwa {
                    match nr % 5 {
                        0 => z.poglaszcz(),
                        1 => z.daj(z.g.jedzenie[0], None),
                        2 => z.zacznij(Stan::Siedzi, 60.0),
                        3 => z.zacznij(Stan::Spi, 60.0),
                        _ => {}
                    }
                }
            }
            let p = z.w_ekranie((z.x, z.y));
            if odl(p, (z.x, z.y)) > 12.0 && !matches!(z.stan, Stan::Zabawa) {
                zle.push((nr, z.stan, z.x as i32, z.y as i32));
            }
        }
        assert!(zle.is_empty(), "{} {zle:?}", zle.len());
    }
    /// Styk monitorów niczego nie zatrzymuje, a zabawka upuszczona prosto na zwierzaka nie kręci nim w miejscu.
    #[test]
    fn przechodzi_miedzy_monitorami_i_nie_kreci_sie_przy_zabawce() {
        for gatunek in ["pies", "zolw", "krolik", "papuga"] {
            for (bieg, od, cel) in [(false, 300.0, -400.0), (true, 300.0, -400.0), (false, -300.0, 400.0), (true, -300.0, 400.0)] {
                let (mut z, mut sw) = (silnik(), Atrapa::default());
                z.g = gatunki::znajdz(gatunek).unwrap();
                (z.ust.gatunek, z.x, z.y) = (gatunek.into(), od, 900.0);
                z.zacznij(Stan::Idzie { cel: (cel, 900.0), bieg, po: Po::Schowaj(0) }, 40.0);
                let mut t = 0;
                while matches!(z.stan, Stan::Idzie { .. }) && t < 40 * 60 {
                    przez(&mut z, &mut sw, 1.0 / 60.0, (100.0, 100.0));
                    t += 1;
                }
                assert!((z.x - cel).abs() < 40.0, "{gatunek} bieg {bieg}: stoi na {} zamiast {cel} po {} s", z.x, t / 60);
            }
        }
        for dx in -9..=9 {
            let (mut z, mut sw) = (silnik(), Atrapa::default());
            (z.x, z.y) = (900.0, 700.0);
            z.daj(Rzecz::Pilka, Some(Zabawa::Turla));
            if let Some(r) = &mut z.rzecz {
                (r.x, r.y, r.z, r.v) = (900.0 + 3.0 * dx as f32, 690.0, 0.0, (0.0, 0.0, 0.0));
            }
            z.zacznij(Stan::Idzie { cel: (900.0, 700.0), bieg: true, po: Po::Rzecz }, 15.0);
            let (mut obroty, mut kier) = (0, z.kier);
            for _ in 0..180 {
                przez(&mut z, &mut sw, 1.0 / 60.0, (100.0, 100.0));
                obroty += (z.kier != std::mem::replace(&mut kier, z.kier)) as u32;
            }
            assert!(obroty < 6, "{dx}: {obroty} obrotów, {:?}", z.stan);
        }
    }
    /// Myszka leży nieruchomo, a on staje obok niej z każdej strony: łapie ją od razu, zamiast kręcić się w miejscu.
    #[test]
    fn nieruchomy_kursor_lapie_bez_trzesienia() {
        for dx in -12..=12 {
            for kier in [1.0, -1.0] {
                let (mut z, mut sw) = (silnik(), Atrapa::default());
                let kursor = (900.0, 500.0);
                (z.x, z.y, z.kier) = (kursor.0 + 8.0 * dx as f32, kursor.1 + 76.0 * z.s, kier);
                z.zacznij(Stan::Idzie { cel: kursor, bieg: true, po: Po::Kursor }, 7.0);
                let (mut obroty, mut bylo, mut t) = (0, z.kier, 0.0);
                while matches!(z.stan, Stan::Idzie { .. }) {
                    przez(&mut z, &mut sw, 1.0 / 60.0, kursor);
                    obroty += (z.kier != std::mem::replace(&mut bylo, z.kier)) as u32;
                    t += 1.0 / 60.0;
                }
                assert!(matches!(z.stan, Stan::TrzymaKursor { .. }) && t < 1.5 && obroty <= 2, "{dx} {kier}: {:?} po {t} s, obrotów {obroty}", z.stan);
            }
        }
    }
    #[test]
    fn usposobienie_slychac_i_widac() {
        for t in Typ::WSZYSTKIE {
            for s in ["powitanie", "glaskanie", "jedzenie", "zabawa", "podniesienie", "sniezka", "pobudka", "nuda", "wyjatek"] {
                assert!(teksty::sekcja(teksty::USPOSOBIENIA, &format!("{}/{s}", t.id())).len() >= 8, "{t:?} {s}");
            }
            assert!(teksty::sekcja(teksty::USPOSOBIENIA, &format!("{}/uwiezienie", t.id())).len() >= 6, "{t:?}");
            assert_ne!(t.na_opak(), t);
        }
        let (mut z, mut sw) = (silnik(), Atrapa::default());
        (z.g, z.ust.gatunek) = (gatunki::znajdz("jez").unwrap(), "jez".into());
        przez(&mut z, &mut sw, 0.7, (100.0, 100.0));
        assert_eq!((z.poza.typ, z.poza.typ_znika), (Typ::Gbur, 0.0));
        let gburowate = teksty::sekcja(teksty::USPOSOBIENIA, "gbur/glaskanie");
        let ile = (0..400).filter(|_| gburowate.contains(&z.wypowiedz("glaskanie"))).count();
        assert!((90..240).contains(&ile), "{ile}");
        // Kwestie bez wersji z charakterem zostają gatunkowe.
        assert!(teksty::sekcja(z.g.kwestie, "sen").contains(&z.wypowiedz("sen")));
        z.na_opak = 1.0;
        // Mina zmienia się dopiero, gdy stara zniknie, więc głowa nie skacze.
        przez(&mut z, &mut sw, 0.1, (100.0, 100.0));
        assert!(z.poza.typ == Typ::Gbur && z.poza.typ_znika > 0.0);
        przez(&mut z, &mut sw, 0.5, (100.0, 100.0));
        assert_eq!(z.poza.typ, Typ::Przytulas);
        z.ust.emocje = false;
        przez(&mut z, &mut sw, 1.0, (100.0, 100.0));
        assert_eq!(z.poza.typ, Typ::Zwykly);
        assert!(!gburowate.contains(&z.wypowiedz("glaskanie")));
    }
    /// To, po co szedł, znika w chwili, gdy dochodzi: siada, zamiast stać tak bez końca.
    #[test]
    fn nie_zawiesza_sie_gdy_cel_zniknie() {
        for odstep in [0.0, 3.0, 40.0, 300.0] {
            let (mut z, mut sw) = (silnik(), Atrapa::default());
            z.rzecz = None;
            z.zacznij(Stan::Idzie { cel: (z.x + odstep, z.y), bieg: true, po: Po::Rzecz }, 15.0);
            przez(&mut z, &mut sw, 0.1, (100.0, 100.0));
            assert!(!matches!(z.stan, Stan::Idzie { .. }), "odstęp {odstep}: {:?}", z.stan);
        }
    }
    /// Kursor drży tuż nad nim, a on nie obraca się za każdym drgnięciem.
    #[test]
    fn nie_kreci_sie_pod_kursorem() {
        let (mut z, mut sw) = (silnik(), Atrapa::default());
        przez(&mut z, &mut sw, 0.1, (100.0, 100.0));
        z.zacznij(Stan::Ignoruje, 5.0);
        let (mut obroty, mut kier) = (0, z.kier);
        for i in 0..180 {
            let k = (z.x + if i % 8 < 4 { 5.0 } else { -5.0 }, z.y - 60.0 * z.s);
            przez(&mut z, &mut sw, 1.0 / 60.0, k);
            obroty += (z.kier != kier) as u32;
            kier = z.kier;
        }
        assert!(obroty <= 1, "obrócił się {obroty} razy");
    }
    #[test]
    fn trex_je_mieso_a_reszta_dinozaurow_rosliny() {
        let mut z = silnik();
        z.g = gatunki::znajdz("dino").unwrap();
        z.ust.gatunek = "dino".into();
        for (i, (nazwa, _)) in z.g.odmiany.iter().enumerate() {
            z.ust.odmiany.insert("dino".into(), i);
            let mieso = *nazwa == "T-rex";
            assert_eq!(z.je().contains(&Rzecz::Mieso), mieso, "{nazwa}");
            assert_eq!(z.je().contains(&Rzecz::Paproc), !mieso, "{nazwa}");
            z.ust.emocje = false;
            assert_eq!(teksty::sekcja(z.g.kwestie, "jedzenie").contains(&z.wypowiedz("jedzenie")), !mieso, "{nazwa}");
        }
    }
    /// Lekki ruch ręki nie wystarcza, mocne szarpanie po chwili tak.
    #[test]
    fn o_kursor_trzeba_powalczyc() {
        let ile = |sila: f32, gniew: f32| {
            let (mut z, mut sw) = (silnik(), Atrapa::default());
            z.gniew = gniew;
            z.zacznij(Stan::TrzymaKursor { v: (100.0, 0.0), ostatni: (600.0, 560.0), opor: 0.0 }, if gniew > 0.0 { 15.0 } else { 8.0 });
            let mut k = (600.0, 560.0);
            for i in 0..1000 {
                k.0 += sila * if i % 20 < 10 { 1.0 } else { -1.0 };
                z.krok(&Wejscie { dt: 1.0 / 60.0, kursor: k, lewy: false, bezczynny: 0.0, ekrany: EKRANY.to_vec() }, &mut sw);
                if !matches!(z.stan, Stan::TrzymaKursor { .. }) {
                    return i as f32 / 60.0;
                }
                k = sw.kursor.unwrap();
            }
            f32::MAX
        };
        let (lekko, mocno, zly) = (ile(3.0, 0.0), ile(30.0, 0.0), ile(30.0, 1.0));
        assert!((2.5..9.0).contains(&zly) && zly > mocno * 1.8, "zły: {zly}, zwykły: {mocno}");
        assert!((7.0..9.0).contains(&lekko), "lekko: {lekko}");
        assert!((0.8..3.0).contains(&mocno), "mocno: {mocno}");
    }
    #[test]
    fn foch_mija_po_glaskaniu() {
        let mut z = silnik();
        z.foch = 2.5;
        z.poglaszcz();
        assert_eq!(z.stan, Stan::Ignoruje);
        z.poglaszcz();
        z.poglaszcz();
        assert_eq!(z.stan, Stan::Siedzi);
    }
    #[test]
    fn zwiniecie_domku_nie_chowa_zwierzaka() {
        let (mut z, mut sw) = (silnik(), Atrapa::default());
        z.zacznij(Stan::WDomku, 100.0);
        z.zwin_domek(true);
        for _ in 0..600 {
            assert!(!z.w_domku());
            przez(&mut z, &mut sw, 1.0, (400.0, 500.0));
        }
    }
    #[test]
    fn zimowe_zabawy_sie_koncza() {
        let (mut z, mut sw) = (silnik(), Atrapa::default());
        z.zima = true;
        przez(&mut z, &mut sw, 0.1, (900.0, 500.0));
        z.ulep_balwana();
        let mut najmniej = 1.0f32;
        for _ in 0..240 {
            przez(&mut z, &mut sw, 0.1, (900.0, 500.0));
            najmniej = najmniej.min(z.balwan);
        }
        assert!(najmniej < 0.2 && z.balwan == 1.0, "bałwan {najmniej}..{}", z.balwan);
        z.zacznij(Stan::Rzuca { rzucona: false }, 1.6);
        przez(&mut z, &mut sw, 0.7, (900.0, 500.0));
        assert!(z.rzecz.is_some());
        przez(&mut z, &mut sw, 2.0, (900.0, 500.0));
        assert!(z.rzecz.is_none());
        // Upuszczona śnieżka zaprasza do toczenia.
        z.sniezka();
        z.rzuc();
        let toczyl = (0..90).any(|_| {
            przez(&mut z, &mut sw, 0.1, (900.0, 500.0));
            matches!(z.stan, Stan::Toczy { .. })
        });
        assert!(toczyl, "stan {:?}", z.stan);
    }
    /// Odwrócony śpiący zwierzak miał ucięte ucho: nic nie może dotykać brzegu obrazka.
    #[test]
    fn toczy_kule_i_obrywa_sniezka() {
        let (mut z, mut sw) = (silnik(), Atrapa::default());
        z.zima = true;
        let mut w = Warstwa::nowa(-1, Rodzaj::Dol, EKRANY[0].x0, EKRANY[0].x1, EKRANY[0].y1, 1.0);
        w.rosnij(300.0);
        z.pokrywy.push(w);
        z.krok(&Wejscie { dt: 0.016, kursor: (100.0, 100.0), lewy: false, bezczynny: 0.0, ekrany: EKRANY.to_vec() }, &mut sw);
        assert!(z.tocz_kule());
        let mut najwieksza = 0.0f32;
        for _ in 0..200 {
            przez(&mut z, &mut sw, 0.1, (100.0, 100.0));
            najwieksza = najwieksza.max(z.rzecz.as_ref().map_or(0.0, |r| r.skala));
        }
        assert!(najwieksza > 1.2, "kula urosła do {najwieksza}, stan {:?}", z.stan);
        // Rzut prosto w zwierzaka.
        z.zacznij(Stan::Siedzi, 60.0);
        przez(&mut z, &mut sw, 1.0, (100.0, 100.0));
        let cel = (z.x, z.y - 60.0);
        // Bałwan przy domku przejąłby śnieżkę, a skok kursora z rogu ekranu dodałby do rzutu prędkość w dół.
        z.balwan = 0.0;
        przez(&mut z, &mut sw, 1.0, (cel.0 - 500.0, cel.1));
        z.sniezka();
        for i in 0..12 {
            przez(&mut z, &mut sw, 0.017, (cel.0 - 500.0 + i as f32 * 25.0, cel.1));
        }
        z.rzuc();
        przez(&mut z, &mut sw, 0.5, (cel.0 - 200.0, cel.1));
        assert!(z.odwet, "nie oberwał, stan {:?}", z.stan);
    }
    #[test]
    fn nic_nie_jest_uciete() {
        // Każda odmiana to osobne zadanie dla kilku wątków; ZWIERZAK_GATUNEK=pies zawęża test.
        let tylko = std::env::var("ZWIERZAK_GATUNEK").ok();
        let zadania: Vec<_> = gatunki::gotowe().filter(|g| tylko.as_deref().is_none_or(|t| t == g.id)).flat_map(|g| (0..g.odmiany.len()).map(move |i| (g, i))).collect();
        let (nastepne, zle) = (std::sync::atomic::AtomicUsize::new(0), std::sync::Mutex::new(vec![]));
        std::thread::scope(|w| {
            for _ in 0..std::thread::available_parallelism().map_or(4, |n| n.get() / 2).max(1) {
                w.spawn(|| {
                    while let Some(&(g, nr)) = zadania.get(nastepne.fetch_add(1, std::sync::atomic::Ordering::Relaxed)) {
                        let b = uciecia(g, nr);
                        zle.lock().unwrap().extend(b);
                    }
                });
            }
        });
        let zle = zle.into_inner().unwrap();
        assert!(zle.is_empty(), "{} uciętych klatek:\n{}", zle.len(), zle.join("\n"));
    }
    fn uciecia(g: &'static Gatunek, nr: usize) -> Vec<String> {
        let mut zle = vec![];
        let mut sprawdz = |z: &Silnik, opis: String| {
            let pm = z.klatka();
            let (w, h) = (pm.width() as usize, pm.height() as usize);
            let pelny = |x: usize, y: usize| pm.pixels()[y * w + x].alpha() > 90;
            let bok = (0..h).any(|y| pelny(0, y) || pelny(w - 1, y));
            let gora = (0..w).any(|x| pelny(x, 0) || pelny(x, h - 1));
            if bok || gora {
                zle.push(format!("{} odmiana {nr}: {opis} boki={bok} góra/dół={gora}", g.id));
            }
        };
        let mut z = silnik();
        z.ust.gatunek = g.id.into();
        z.ust.odmiany.insert(g.id.into(), nr);
        z.g = g;
        for (przod, sen, stroj) in [1.0, -1.0].into_iter().flat_map(|p| [0.0, 1.0].map(|s| (p, s))).flat_map(|(p, s)| [Stroj::PELNY, Stroj::NAJWIEKSZY, Stroj::default()].map(|u| (p, s, u))) {
            (z.przod, z.ust.stroj) = (przod, stroj.clone());
            for t in [Trik::Popisowa, Trik::Salto, Trik::Podskoki, Trik::Taniec, Trik::Fikolek, Trik::Odruch] {
                for k in (1..12).step_by(if nr == 0 { 1 } else { 4 }) {
                    let k = k as f32 / 12.0;
                    z.uklad = uklad_triku(t, k);
                    let mut q = Poza { sen, stroj: stroj.clone(), ..Default::default() };
                    if t == Trik::Odruch {
                        z.uklad = z.postac().ruch_odruchu(k, &mut q);
                        (z.uklad.dx, z.uklad.obrot) = (z.uklad.dx * przod, z.uklad.obrot * przod);
                        q.odruch = k;
                    }
                    q.trik = if t == Trik::Popisowa { k } else { 0.0 };
                    z.poza = q;
                    sprawdz(&z, format!("{t:?} k={k:.2} przod={przod} sen={sen} strój={}", stroj.czapka));
                }
            }
            if sen > 0.0 {
                continue;
            }
            // Film i muzyka: od tyłu przy kubełku, wspólne kroki w największym wychyleniu i własny taniec.
            let b = Poza { stroj: stroj.clone(), ..Default::default() };
            for (siega, pysk) in [((0.0, 0.0), 0.0), ((1.0, 0.0), 1.0), ((1.0, 1.0), 1.0)] {
                (z.uklad, z.poza) = (Uklad::default(), Poza { tyl: 1.0, siad: 1.0, siega, pysk, patrz: (1.0, 0.0), ..b });
                sprawdz(&z, format!("tyłem {siega:?} strój={}", stroj.czapka));
            }
            for s in [1.0, -1.0] {
                z.uklad = Uklad { dx: 17.0 * s, lot: 17.0, obrot: 5.5 * s, ..Default::default() };
                z.poza = Poza { sluchawki: 1.0, glowa: (3.0 * s, 0.0, 9.0 * s), merda: 22.0 * s, slupek: (s + 1.0) / 2.0, lapki: (1.0, 1.0), ..b };
                sprawdz(&z, format!("taniec {s} przod={przod} strój={}", stroj.czapka));
            }
            // Na łyżwach i rolkach stoi wyżej i mocno się pochyla, a w podskoku jeszcze leci.
            let jedzie = Jazda { ile: 1.0, odpych: 1.0, ..Default::default() };
            for (jazda, lot) in [(jedzie, 0.0), (jedzie, 34.0), (Jazda { hamuje: 1.0, ..jedzie }, 0.0), (Jazda { piruet: 1.0, ..jedzie }, 0.0), (Jazda { jaskolka: 1.0, ..jedzie }, 0.0)] {
                z.uklad = Uklad { lot, ..Default::default() };
                z.poza = Poza { krok: 0.3, slupek: 1.0, lapki: (0.8, 0.8), jazda, ..b };
                z.poza.stroj.zaloz(STOPY, crate::ubranka::LYZWY as usize, 0);
                sprawdz(&z, format!("jazda {jazda:?} lot={lot} przod={przod} strój={}", stroj.czapka));
            }
            for i in 0..if nr == 0 { 32 } else { 8 } {
                let mut q = Poza { sluchawki: 1.0, ..b };
                let Some(u) = z.postac().ruch_tanca(i as f32 / if nr == 0 { 2.0 } else { 0.5 }, &mut q) else { break };
                (z.uklad, z.poza) = (Uklad { dx: u.dx * przod, obrot: u.obrot * przod, ..u }, q);
                sprawdz(&z, format!("własny taniec {i} przod={przod} strój={}", stroj.czapka));
            }
        }
        zle
    }
}

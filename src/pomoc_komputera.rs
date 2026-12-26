//! „Przewietrz komputer”: rozgląda się, proponuje najwyżej trzy rzeczy, każdą robi dopiero po „Tak”, a na końcu mówi, ile to dało.
//! Zamknięcie programu potwierdza się dwa razy. Moduł jest częścią `okna.rs`.
use super::*;
use crate::{
    jezyk::ulamek,
    dymek::lista::{Wiersz, Znak},
    komputer::{self, Czego, Czemu, Ekran, Kandydat, Krzyzyk, Pomiar, ProbaEkranu, Winny},
    silnik::Dymek,
};
use std::sync::mpsc::{Receiver, Sender, TryRecvError, channel};

const CO: [&str; 7] = ["Procesor", "Karta graficzna", "Pamięć", "Praca dysku", "Wolne na dysku C", "Ekran", "Programy"];
/// Tyle sekund wisi pytanie. Brak odpowiedzi znaczy „Nie”.
const NA_ODPOWIEDZ: f32 = 25.0;
/// Tyle czeka na potwierdzenie nowego odświeżania; ekran mógł zgasnąć, więc potem sam wraca.
const NA_EKRAN: u64 = 15;
/// Przyciski przez chwilę nie działają, żeby drugi klik z rozpędu niczego nie potwierdził.
const MARTWE: f32 = 0.5;
const MARTWE_PEWNOSC: f32 = 1.2;
/// Ekran po zmianie odświeżania gaśnie na chwilę, a „Tak” stoi tam, gdzie przed chwilą.
const MARTWE_EKRAN: f32 = 2.5;

#[derive(Clone, Debug)]
enum Rada {
    /// Największy, o którego nie pyta; tylko o nim mówi.
    Winny(Winny),
    Zamknij { kto: Kandydat, co: Czego, po_grze: bool },
    Zasilanie,
    Ekran(Ekran),
    Dysk(u64),
    Start(usize),
}
impl Rada {
    /// Sekcja z pytaniem i na ile dni „Nie” zamyka temat; zamykanie programów zależy od chwili, więc wraca za każdym razem.
    fn opis(&self) -> (&'static str, u64) {
        match self {
            Rada::Winny(w) => (match w.czemu {
                Czemu::Karty => "pomoc_winny_karty",
                Czemu::Dzwiek => "pomoc_winny_dzwiek",
                Czemu::Windows => "pomoc_winny_windows",
                Czemu::Zostaw => "pomoc_winny_zostaw",
                Czemu::Wiele => "pomoc_winny_wiele",
                Czemu::PoGrze => "pomoc_winny_po_grze",
            }, 0),
            // Zbędne karty nic nie dadzą, gdy przeglądarka męczy dysk, bo to raczej pobieranie.
            Rada::Zamknij { kto, co, po_grze } if *co != Czego::Dysku && komputer::przegladarka(&kto.sciezka) => (if *po_grze { "pomoc_po_grze_karty" } else { "pomoc_przegladarka" }, 0),
            Rada::Zamknij { po_grze: true, .. } => ("pomoc_po_grze", 0),
            Rada::Zamknij { co: Czego::Pamieci, .. } => ("pomoc_pamiec", 0),
            Rada::Zamknij { co: Czego::Procesora, .. } => ("pomoc_procesor", 0),
            Rada::Zamknij { co: Czego::Karty, .. } => ("pomoc_karta", 0),
            Rada::Zamknij { co: Czego::Dysku, .. } => ("pomoc_praca_dysku", 0),
            Rada::Zasilanie => ("pomoc_zasilanie", 7),
            Rada::Ekran(_) => ("pomoc_ekran", 60),
            Rada::Dysk(_) => ("pomoc_dysk", 3),
            Rada::Start(_) => ("pomoc_start_windows", 30),
        }
    }
}

struct Wynik {
    pomiar: Pomiar,
    rady: Vec<Rada>,
    winni: Vec<Winny>,
    /// Rzeczy, o których tylko mówi: sekcja i liczba.
    slowa: Vec<(&'static str, String)>,
}
enum Wiesc {
    Sprawdzone(Znak, String),
    Koniec(Box<Wynik>),
}

enum Krok {
    Patrzy { skad: Receiver<Wiesc>, wiersze: Vec<Wiersz> },
    /// Chwila na przeczytanie dymka, potem kolejna rada.
    Czyta(Instant),
    Pyta { o: Rada, nazwa: String, pewnosc: bool },
    Zamyka { sciezka: String, nazwa: String, co: Czego, od: Instant, powiedziane: bool, zajrzy: Instant },
    /// Nowe odświeżanie na próbę; zniknięcie tej wartości przywraca stare.
    Ekran { proba: ProbaEkranu, od: Instant },
    Mierzy(Receiver<Pomiar>),
}
pub(super) struct Pomoc {
    /// Dymek, który należy do pomocy.
    nr: u32,
    krok: Krok,
    rady: Vec<Rada>,
    przed: Pomiar,
    slowa: Vec<(&'static str, String)>,
    /// Nazwa pliku, nazwa dla człowieka i czego miało przybyć; tylko w pamięci.
    zamkniete: Vec<(String, String, Czego)>,
    /// Kto przeszkadzał w ostatniej grze. Po niej pomiar już go nie pokaże.
    z_gry: Option<(Kandydat, Czego)>,
    cos_zrobione: bool,
}

/// Sprawdza po kolei, żeby było widać, co się dzieje. Urywa się, gdy nikt już nie czeka na wynik.
fn rozejrzyj(wyslij: &Sender<Wiesc>) -> Option<()> {
    let czekaj = |ms| std::thread::sleep(Duration::from_millis(ms));
    let _ = unsafe { CoInitializeEx(None, windows::Win32::System::Com::COINIT_MULTITHREADED) };
    let mut m = komputer::Miernik::nowy();
    czekaj(1800);
    let p = m.zmierz();
    let znak = |zle| if zle { Znak::Uwaga } else { Znak::Dobrze };
    let powiedz = |z, t: String| {
        wyslij.send(Wiesc::Sprawdzone(z, t)).ok()?;
        czekaj(320);
        Some(())
    };
    powiedz(znak(p.brakuje(Czego::Procesora)), format!("{:.0}%", p.procesor))?;
    powiedz(if p.karta.is_some() { znak(p.brakuje(Czego::Karty)) } else { Znak::Czeka }, p.karta.map_or(t("nie wiadomo").into(), |k| format!("{k:.0}%")))?;
    powiedz(znak(p.brakuje(Czego::Pamieci)), tf("{1} z {2} GB", &[&ulamek(p.pamiec.0), &format!("{:.0}", p.pamiec.1)]))?;
    powiedz(if p.dysk.is_some() { znak(p.brakuje(Czego::Dysku)) } else { Znak::Czeka }, p.dysk.map_or(t("nie wiadomo").into(), |d| format!("{d:.0}%")))?;
    let s = pulpit::stan();
    powiedz(znak(s.dysk_gb < MALO_NA_DYSKU), format!("{} GB", s.dysk_gb))?;
    let (ekrany, prad) = (komputer::ekrany(), s.bateria.is_none_or(|b| b.1));
    let wolny = ekrany.iter().find(|e| za_wolny(e)).filter(|_| prad);
    powiedz(znak(wolny.is_some()), wolny.or(ekrany.first()).map_or(t("nie wiadomo").into(), |e| format!("{} Hz", e.teraz)))?;
    let ciezkie = komputer::kogo_zamknac(&p, &komputer::do_zamkniecia(&p));
    let winni = komputer::winni(&p, &ciezkie);
    let ktos = match (winni.first(), ciezkie.len()) {
        (None, 0) => t("w porządku").into(),
        (Some(w), 0) if w.czemu == Czemu::Wiele => t("dużo naraz").into(),
        (Some(w), 0) => w.nazwa.clone(),
        (_, n) => tf("{1} do sprawdzenia", &[&n]),
    };
    powiedz(znak(!winni.is_empty() || !ciezkie.is_empty()), ktos)?;
    let rady = rady(ciezkie, s.bateria, komputer::oszczedza_prad(), wolny.cloned(), s.dysk_gb, komputer::na_starcie());
    let mut slowa = vec![];
    if s.bateria.is_some_and(|b| !b.1) && p.ciezko() {
        slowa.push(("pomoc_ladowarka", String::new()));
    }
    if s.godziny >= 7 * 24 {
        slowa.push(("pomoc_restart", format!("{}", s.godziny / 24)));
    }
    wyslij.send(Wiesc::Koniec(Box::new(Wynik { pomiar: p, rady, winni, slowa }))).ok()
}
const MALO_NA_DYSKU: u64 = 15;
fn za_wolny(e: &Ekran) -> bool {
    e.umie >= e.teraz + 20
}
/// Od tego, co daje najwięcej od razu, do tego, co pomoże dopiero przy następnym starcie.
fn rady(ciezkie: Vec<(Kandydat, Czego)>, bateria: Option<(u8, bool)>, oszczedza: bool, ekran: Option<Ekran>, dysk_gb: u64, na_starcie: usize) -> Vec<Rada> {
    let mut v: Vec<Rada> = ciezkie.into_iter().map(|(kto, co)| Rada::Zamknij { kto, co, po_grze: false }).collect();
    v.extend((oszczedza && bateria.is_some_and(|b| b.1)).then_some(Rada::Zasilanie));
    v.extend((dysk_gb < MALO_NA_DYSKU).then_some(Rada::Dysk(dysk_gb)));
    v.extend(ekran.map(Rada::Ekran));
    v.extend((na_starcie >= 6).then_some(Rada::Start(na_starcie)));
    v
}
/// Co się zmieniło; `true`, gdy naprawdę to czuć.
fn porownaj(przed: &Pomiar, po: &Pomiar, zamkniete: &[(String, String, Czego)]) -> (bool, Vec<Wiersz>) {
    let wolne = |p: &Pomiar| (p.pamiec.1 - p.pamiec.0).max(0.0);
    let (pamiec, procesor) = (wolne(po) - wolne(przed), przed.procesor - po.procesor);
    let znak = |dobrze| if dobrze { Znak::Dobrze } else { Znak::Czeka };
    // Trzy dziesiąte gigabajta to dużo z ośmiu, a nic z sześćdziesięciu czterech.
    let luzniej = pamiec >= (po.pamiec.1 * 0.03).max(0.3);
    let mut w = vec![
        Wiersz { znak: znak(luzniej), nazwa: t("Wolna pamięć").into(), wartosc: tf("z {1} na {2} GB", &[&ulamek(wolne(przed)), &ulamek(wolne(po))]) },
        Wiersz { znak: znak(procesor >= 5.0), nazwa: t("Procesor").into(), wartosc: tf("z {1} na {2}%", &[&format!("{:.0}", przed.procesor), &format!("{:.0}", po.procesor)]) },
    ];
    let mut spadek = procesor;
    for (co, nazwa) in [(Czego::Karty, "Karta graficzna"), (Czego::Dysku, "Praca dysku")] {
        let ile = |p: &Pomiar| if co == Czego::Karty { p.karta } else { p.dysk };
        if zamkniete.iter().any(|z| z.2 == co) && let (Some(a), Some(b)) = (ile(przed), ile(po)) {
            w.push(Wiersz { znak: znak(a - b >= 5.0), nazwa: t(nazwa).into(), wartosc: tf("z {1} na {2}%", &[&format!("{a:.0}"), &format!("{b:.0}")]) });
            spadek = spadek.max(a - b);
        }
    }
    // Komunikatory po krzyżyku lubią zostać przy zegarze i dalej zajmować pamięć.
    let zostaly: Vec<_> = zamkniete.iter().filter(|(exe, ..)| po.programy.iter().any(|p| p.exe == *exe && p.pamiec_gb > 0.05)).collect();
    // Procesor, karta i dysk skaczą same z siebie, więc spadek to zasługa zamknięcia tylko wtedy, gdy coś się naprawdę zamknęło.
    let ulga = spadek >= 10.0 && zostaly.len() < zamkniete.len();
    for (_, nazwa, _) in zostaly {
        w.push(Wiersz { znak: Znak::Uwaga, nazwa: nazwa.clone(), wartosc: t("dalej działa w tle").into() });
    }
    (luzniej || ulga, w)
}

impl App {
    /// Zaczyna rozglądanie; w trakcie poprzedniego nic nie robi.
    pub(super) fn przewietrz(&mut self) {
        if self.pomoc.is_some() {
            return;
        }
        let (wyslij, skad) = channel();
        std::thread::spawn(move || rozejrzyj(&wyslij));
        let wiersze: Vec<_> = CO.iter().enumerate().map(|(i, n)| Wiersz { znak: if i == 0 { Znak::Teraz } else { Znak::Czeka }, nazwa: t(n).into(), wartosc: String::new() }).collect();
        let tekst = self.naglowek(1);
        let nr = self.p.z.pokaz_dymek(Dymek { tekst, lista: wiersze.clone(), zostalo: 20.0, ..Default::default() });
        self.pomoc = Some(Pomoc { nr, krok: Krok::Patrzy { skad, wiersze }, rady: vec![], przed: Pomiar::default(), slowa: vec![], zamkniete: vec![], z_gry: self.gry.wez_przeszkode(), cos_zrobione: false });
    }
    fn naglowek(&self, ktory: usize) -> String {
        tf("Rozglądam się… {1} z {2}", &[&ktory, &CO.len()])
    }
    /// Podmienia listę w wiszącym już dymku, bez mrugania.
    fn odswiez_liste(&mut self, nr: u32, tekst: String, lista: Vec<Wiersz>, sekund: f32) {
        if let Some(d) = self.p.z.dymek.as_mut().filter(|d| d.nr == nr) {
            (d.tekst, d.lista, d.zostalo) = (tekst, lista, sekund);
            self.p.dym_obraz = None;
        }
    }

    pub(super) fn krok_pomocy(&mut self) {
        if self.p.z.ust.ukryty {
            // Schowany nie ma jak pokazać pytania.
            return self.porzuc_pomoc();
        }
        let Some(mut p) = self.pomoc.take() else { return };
        // Uniesiony do góry nie prowadzi rozmowy. Próba ekranu musi jednak umieć się cofnąć zawsze.
        if self.p.z.trzymany() && !matches!(p.krok, Krok::Ekran { .. }) {
            self.pomoc = Some(p);
            return;
        }
        let zniknal = self.p.z.dymek.as_ref().is_none_or(|d| d.nr != p.nr);
        match std::mem::replace(&mut p.krok, Krok::Czyta(Instant::now())) {
            Krok::Patrzy { skad, mut wiersze } => {
                if zniknal {
                    return;
                }
                match skad.try_recv() {
                    Ok(Wiesc::Sprawdzone(znak, wartosc)) => {
                        let i = wiersze.iter().position(|w| w.znak == Znak::Teraz).unwrap_or(0);
                        (wiersze[i].znak, wiersze[i].wartosc) = (znak, wartosc);
                        if let Some(w) = wiersze.get_mut(i + 1) {
                            w.znak = Znak::Teraz;
                        }
                        let tekst = self.naglowek((i + 2).min(CO.len()));
                        self.odswiez_liste(p.nr, tekst, wiersze.clone(), 20.0);
                        p.krok = Krok::Patrzy { skad, wiersze };
                    }
                    Ok(Wiesc::Koniec(w)) => {
                        let czas = teraz();
                        p.rady = w.rady;
                        p.rady.retain(|r| self.pamiec.nie_pytaj.get(r.opis().0).is_none_or(|k| *k <= czas));
                        let mut winni = w.winni;
                        // Po grze ten program już nie męczy, więc zwykły pomiar by go pominął.
                        if let Some((kto, co)) = p.z_gry.take().filter(|(k, _)| komputer::ma_okno(&k.sciezka)) {
                            let nazwa = komputer::nazwa(&kto.sciezka);
                            p.rady.retain(|r| !matches!(r, Rada::Zamknij { kto: k, .. } if k.sciezka == kto.sciezka));
                            winni.retain(|w| w.nazwa != nazwa && w.czemu != Czemu::Wiele);
                            if komputer::slychac(&kto.sciezka) || komputer::przegladarka(&kto.sciezka) && komputer::w_uzyciu(&kto.sciezka) {
                                winni.insert(0, Winny { nazwa, ile: kto.program.ile_czego(co), czemu: Czemu::PoGrze });
                            } else {
                                p.rady.insert(0, Rada::Zamknij { kto, co, po_grze: true });
                            }
                        }
                        winni.truncate(2);
                        p.rady.truncate(3);
                        (p.przed, p.slowa) = (w.pomiar, w.slowa);
                        let same_uwagi = p.rady.is_empty();
                        if same_uwagi && winni.len() < 2 {
                            let uwagi = wiersze.iter().any(|w| w.znak == Znak::Uwaga);
                            let (t, sekund) = match winni.pop() {
                                Some(w) => (self.o_winnym(w), 14.0),
                                None => (self.p.z.ogolne(if uwagi { "pomoc_uwaga" } else { "pomoc_w_porzadku" }, ""), 8.0),
                            };
                            self.odswiez_liste(p.nr, t, wiersze, sekund);
                            return self.dopowiedz(p.slowa);
                        }
                        p.rady.splice(0..0, winni.into_iter().map(Rada::Winny));
                        let t = self.p.z.ogolne(if same_uwagi { "pomoc_wiem" } else { "pomoc_mam" }, "");
                        self.odswiez_liste(p.nr, t, wiersze, 20.0);
                        p.krok = Krok::Czyta(Instant::now() + Duration::from_millis(2600));
                    }
                    Err(TryRecvError::Empty) => p.krok = Krok::Patrzy { skad, wiersze },
                    Err(TryRecvError::Disconnected) => {
                        self.p.z.dymek = None;
                        return self.p.z.mow(t("Coś mi się pomyliło w liczeniu. Spróbuj za chwilę jeszcze raz."));
                    }
                }
            }
            Krok::Czyta(do_kiedy) => {
                // Kto zamknął dymek, już przeczytał i chce iść dalej. Kończy dopiero „Nie”.
                if do_kiedy > Instant::now() && self.p.z.dymek.is_some() {
                    p.krok = Krok::Czyta(do_kiedy);
                } else {
                    return self.nastepna_rada(p);
                }
            }
            // Brak odpowiedzi to też „Nie”.
            Krok::Pyta { .. } if zniknal => return self.podsumuj(p),
            krok @ Krok::Pyta { .. } => p.krok = krok,
            // Przeglądanie wszystkich okien w każdej klatce tylko męczyłoby komputer.
            krok @ Krok::Zamyka { zajrzy, .. } if zajrzy > Instant::now() => p.krok = krok,
            Krok::Zamyka { sciezka, nazwa, co, od, powiedziane, .. } => {
                let minelo = od.elapsed().as_secs_f32();
                if !komputer::ma_okno(&sciezka) {
                    p.zamkniete.push((komputer::plik(&sciezka), nazwa, co));
                    p.cos_zrobione = true;
                    return self.nastepna_rada(p);
                }
                if minelo > 90.0 {
                    // Program został otwarty: ktoś wybrał „Anuluj” albo jeszcze zapisuje. Nie naciska drugi raz.
                    p.cos_zrobione = true;
                    return self.nastepna_rada(p);
                }
                if minelo > 4.0 && !powiedziane {
                    let t = self.p.z.ogolne("pomoc_program_pyta", "").replace("{program}", &nazwa);
                    p.nr = self.p.z.pokaz_dymek(Dymek { zostalo: 8.0, tekst: t, ..Default::default() });
                }
                p.krok = Krok::Zamyka { sciezka, nazwa, co, od, powiedziane: powiedziane || minelo > 4.0, zajrzy: Instant::now() + Duration::from_millis(250) };
            }
            Krok::Ekran { proba, od } => {
                if zniknal || od.elapsed().as_secs() >= NA_EKRAN {
                    drop(proba);
                    self.powiedz_pomoc(&mut p, "pomoc_ekran_wraca", "");
                } else {
                    p.krok = Krok::Ekran { proba, od };
                }
            }
            Krok::Mierzy(skad) => match skad.try_recv() {
                Ok(po) => {
                    let (czuc, wiersze) = porownaj(&p.przed, &po, &p.zamkniete);
                    let tekst = self.p.z.ogolne(if czuc { "pomoc_wynik" } else { "pomoc_prawie_nic" }, "");
                    self.p.z.pokaz_dymek(Dymek { tekst, lista: wiersze, zostalo: 11.0, ..Default::default() });
                    return self.dopowiedz(p.slowa);
                }
                Err(TryRecvError::Empty) => p.krok = Krok::Mierzy(skad),
                Err(TryRecvError::Disconnected) => return,
            },
        }
        self.pomoc = Some(p);
    }
    /// Mówi zdanie i daje chwilę na przeczytanie.
    fn powiedz_pomoc(&mut self, p: &mut Pomoc, sekcja: &str, ile: &str) {
        let tekst = self.p.z.ogolne(sekcja, ile);
        p.nr = self.p.z.pokaz_dymek(Dymek { tekst, zostalo: 5.0, ..Default::default() });
        p.krok = Krok::Czyta(Instant::now() + Duration::from_millis(4600));
    }
    fn nastepna_rada(&mut self, mut p: Pomoc) {
        if p.rady.is_empty() {
            return self.podsumuj(p);
        }
        let rada = p.rady.remove(0);
        if let Rada::Winny(w) = rada {
            let t = self.o_winnym(w);
            self.powiedz_tekst(&mut p, t);
            self.pomoc = Some(p);
            return;
        }
        let (sekcja, _) = rada.opis();
        let (mut nazwa, ile) = (String::new(), match &rada {
            Rada::Zamknij { kto, co, .. } if ["pomoc_po_grze", "pomoc_po_grze_karty", "pomoc_przegladarka"].contains(&sekcja) => kto.program.ile_czego(*co),
            Rada::Zamknij { kto, co, .. } => kto.program.ile(*co),
            Rada::Ekran(e) => e.umie.to_string(),
            Rada::Dysk(gb) => format!("{gb} GB"),
            Rada::Start(n) => n.to_string(),
            Rada::Zasilanie | Rada::Winny(_) => String::new(),
        });
        if let Rada::Zamknij { kto, .. } = &rada {
            if !komputer::ma_okno(&kto.sciezka) {
                // Ktoś zamknął ten program sam: nie ma o co pytać ani po co trzymać zapowiedzi pytania.
                p.cos_zrobione = true;
                self.p.z.dymek = None;
                return self.nastepna_rada(p);
            }
            nazwa = komputer::nazwa(&kto.sciezka);
            if komputer::slychac(&kto.sciezka) {
                self.powiedz_o(&mut p, "pomoc_slychac", &nazwa);
                self.pomoc = Some(p);
                return;
            }
            if komputer::niezapisane(&kto.sciezka) {
                self.powiedz_o(&mut p, "pomoc_niezapisane", &nazwa);
                self.pomoc = Some(p);
                return;
            }
        }
        let t = self.p.z.ogolne(sekcja, &ile).replace("{program}", &nazwa);
        self.zapytaj_pomoc(&mut p, t, rada, nazwa, false);
        self.pomoc = Some(p);
    }
    fn o_winnym(&mut self, w: Winny) -> String {
        let (nazwa, ile) = (w.nazwa.clone(), w.ile.clone());
        self.p.z.ogolne(Rada::Winny(w).opis().0, &ile).replace("{program}", &nazwa)
    }
    fn powiedz_o(&mut self, p: &mut Pomoc, sekcja: &str, nazwa: &str) {
        let tekst = self.p.z.ogolne(sekcja, "").replace("{program}", nazwa);
        self.powiedz_tekst(p, tekst);
    }
    fn powiedz_tekst(&mut self, p: &mut Pomoc, tekst: String) {
        // Powód już padł, więc na końcu nie dodaje „nic nie ruszam”.
        p.cos_zrobione = true;
        p.nr = self.p.z.pokaz_dymek(Dymek { tekst, zostalo: 8.0, ..Default::default() });
        p.krok = Krok::Czyta(Instant::now() + Duration::from_millis(7600));
    }
    fn zapytaj_pomoc(&mut self, p: &mut Pomoc, tekst: String, o: Rada, nazwa: String, pewnosc: bool) {
        p.nr = self.p.z.pokaz_dymek(Dymek { tekst, pyta: true, pewnosc, zostalo: NA_ODPOWIEDZ, ..Default::default() });
        p.krok = Krok::Pyta { o, nazwa, pewnosc };
    }
    /// Dymek pomocy, którego klik nie rusza: jeszcze sprawdza albo dopiero co się pokazał, więc to klik z rozpędu po poprzednim.
    pub(super) fn za_wczesny_klik(&self) -> bool {
        let (Some(d), Some(p)) = (&self.p.z.dymek, &self.pomoc) else { return false };
        p.nr == d.nr && match p.krok {
            Krok::Patrzy { .. } => true,
            Krok::Ekran { .. } => d.wiek < MARTWE_EKRAN,
            _ => d.wiek < if d.pewnosc { MARTWE_PEWNOSC } else { MARTWE },
        }
    }
    /// Kliknięty zwierzak, który właśnie coś zapowiada, od razu przechodzi do rzeczy. `false` = zwykłe głaskanie.
    pub(super) fn dalej_w_pomocy(&mut self) -> bool {
        let Some(Pomoc { krok: Krok::Czyta(do_kiedy), .. }) = &mut self.pomoc else { return false };
        *do_kiedy = Instant::now();
        true
    }
    /// Zaczęła się gra albo film na cały ekran: po powrocie nikt nie pamiętałby pytania. Ekran na próbę wraca przy tym sam.
    pub(super) fn porzuc_pomoc(&mut self) {
        if let Some(p) = self.pomoc.take() {
            self.p.z.dymek.take_if(|d| d.nr == p.nr);
        }
    }
    /// Kliknięcie w dymek z pytaniem pomocy; `false` = to nie jej dymek.
    pub(super) fn klik_pomocy(&mut self, k: P) -> bool {
        let Some(d) = self.p.z.dymek.as_ref().filter(|d| self.pomoc.as_ref().is_some_and(|p| p.nr == d.nr)) else { return false };
        // W pytaniu „na pewno?” z lewej strony, tam gdzie przed chwilą było „Tak”, jest „Zostaw”.
        let tak = self.p.dym.guzik(k, self.p.dpi, d).map(|lewy| lewy != d.pewnosc);
        // Klik obok przycisków niczego nie rozstrzyga; tylko próbę ekranu cofa, bo ten mógł się rozjechać.
        if tak.is_none() && self.pomoc.as_ref().is_some_and(|p| matches!(p.krok, Krok::Pyta { .. })) {
            return true;
        }
        self.p.z.dymek = None;
        if let Some(tak) = tak
            && let Some(p) = self.pomoc.take()
        {
            self.odpowiedz_pomocy(p, tak);
        }
        true
    }
    fn odpowiedz_pomocy(&mut self, mut p: Pomoc, tak: bool) {
        match std::mem::replace(&mut p.krok, Krok::Czyta(Instant::now())) {
            Krok::Ekran { proba, .. } => {
                let hz = proba.0.umie.to_string();
                if tak && proba.zostaw() {
                    p.cos_zrobione = true;
                    self.powiedz_pomoc(&mut p, "pomoc_ekran_zostaje", &hz);
                } else {
                    self.powiedz_pomoc(&mut p, "pomoc_ekran_wraca", "");
                }
            }
            Krok::Pyta { o, .. } if !tak => {
                let (sekcja, dni) = o.opis();
                if dni > 0 {
                    self.pamiec.nie_pytaj.insert(sekcja.into(), teraz() + dni * 86400);
                }
                return self.nastepna_rada(p);
            }
            Krok::Pyta { o: Rada::Zamknij { kto, co, po_grze }, nazwa, pewnosc } => {
                // Od pierwszego pytania ktoś mógł w nim coś zacząć pisać albo odebrać rozmowę.
                if !komputer::ma_okno(&kto.sciezka) {
                    p.cos_zrobione = true;
                    return self.nastepna_rada(p);
                } else if komputer::niezapisane(&kto.sciezka) {
                    self.powiedz_o(&mut p, "pomoc_niezapisane", &nazwa);
                } else if komputer::slychac(&kto.sciezka) {
                    self.powiedz_o(&mut p, "pomoc_slychac", &nazwa);
                } else if !pewnosc {
                    // Przeglądarka nie powie, że w karcie czeka formularz, więc mówi o tym zwierzak.
                    let t = self.p.z.ogolne(if komputer::przegladarka(&kto.sciezka) { "pomoc_pewnosc_karty" } else { "pomoc_pewnosc" }, "").replace("{program}", &nazwa);
                    self.zapytaj_pomoc(&mut p, t, Rada::Zamknij { kto, co, po_grze }, nazwa, true);
                } else {
                    match komputer::zamknij(&kto.sciezka) {
                        Krzyzyk::Wcisniety => p.krok = Krok::Zamyka { sciezka: kto.sciezka, nazwa, co, od: Instant::now(), powiedziane: false, zajrzy: Instant::now() },
                        Krzyzyk::CzekaNaCzlowieka => self.powiedz_o(&mut p, "pomoc_program_pyta", &nazwa),
                        Krzyzyk::Odmowa => self.powiedz_o(&mut p, "pomoc_odmowa", &nazwa),
                    }
                }
            }
            Krok::Pyta { o: Rada::Ekran(e), .. } => match ProbaEkranu::nowa(e) {
                Some(proba) => {
                    let tekst = self.p.z.ogolne("pomoc_ekran_dobrze", &NA_EKRAN.to_string());
                    p.nr = self.p.z.pokaz_dymek(Dymek { tekst, pyta: true, zostalo: NA_EKRAN as f32, ..Default::default() });
                    p.krok = Krok::Ekran { proba, od: Instant::now() };
                }
                None => self.powiedz_pomoc(&mut p, "pomoc_ekran_nie_da", ""),
            },
            Krok::Pyta { o, .. } => {
                // Resztę robi człowiek w Ustawieniach, więc nie zagaduje go kolejnym pytaniem.
                p.rady.clear();
                p.cos_zrobione = true;
                self.pamiec.nie_pytaj.insert(o.opis().0.into(), teraz() + 7 * 86400);
                komputer::otworz_ustawienia(match o {
                    Rada::Dysk(_) => "ms-settings:storagesense",
                    Rada::Start(_) => "ms-settings:startupapps",
                    _ => "ms-settings:powersleep",
                });
                self.powiedz_pomoc(&mut p, match o { Rada::Dysk(_) => "pomoc_otwiera_dysk", Rada::Start(_) => "pomoc_otwiera_start", _ => "pomoc_otwiera_zasilanie" }, "");
            }
            krok => p.krok = krok,
        }
        self.pomoc = Some(p);
    }
    fn podsumuj(&mut self, mut p: Pomoc) {
        if p.zamkniete.is_empty() {
            if !p.cos_zrobione {
                let t = self.p.z.ogolne("pomoc_nic", "");
                self.p.z.mow(t);
            }
            return self.dopowiedz(p.slowa);
        }
        let (wyslij, skad) = channel();
        std::thread::spawn(move || {
            // Zamknięty program oddaje pamięć jeszcze przez chwilę.
            std::thread::sleep(Duration::from_millis(900));
            let mut m = komputer::Miernik::nowy();
            std::thread::sleep(Duration::from_millis(1800));
            let _ = wyslij.send(m.zmierz());
        });
        let tekst = t("Mierzę, ile to dało…").into();
        p.nr = self.p.z.pokaz_dymek(Dymek { tekst, zostalo: 6.0, ..Default::default() });
        p.krok = Krok::Mierzy(skad);
        self.pomoc = Some(p);
    }
    fn dopowiedz(&mut self, slowa: Vec<(&'static str, String)>) {
        if let Some((sekcja, ile)) = slowa.into_iter().next() {
            let t = self.p.z.ogolne(sekcja, &ile);
            self.p.z.mow(t);
        }
    }

    // ---------- Sam zauważa, że komputerowi ciężko ----------
    /// Co dwie sekundy zagląda do ostatniego pomiaru; samo mierzenie jest dużo rzadsze.
    pub(super) fn czuwaj(&mut self, bezczynny: f32) {
        let u = &self.p.z.ust;
        let wolno = u.czuwa && u.pytania && !u.cisza && !u.ukryty && self.pomoc.is_none();
        // Kliknięcie czegoś na drugim monitorze nie przerywa gry, przy której siedzi.
        let w_grze = self.w_meczu() || self.gry.oglada() || self.gry.na_wierzchu();
        // Skoro i tak nie wolno zapytać, nie ma po co mierzyć. O grze ma wiedzieć zawsze, bo po niej ktoś może sam kliknąć „Przewietrz”.
        let wolno = wolno && (w_grze || self.pamiec.nie_pytaj.get("pyta_komputer").is_none_or(|k| *k <= teraz()));
        let co_ile = match (wolno, w_grze) {
            (false, _) => 0,
            // Bez warunku na ruch myszy: ktoś może grać padem.
            (_, true) => 60,
            _ => if bezczynny < 180.0 && !self.pelny_ekran { 15 } else { 0 },
        };
        let Some(p) = komputer::puls(co_ile) else {
            self.sapie = (0, 0);
            return;
        };
        if std::mem::replace(&mut self.sapie.0, p.nr) == p.nr {
            return;
        }
        // O program, w którym ktoś właśnie pracuje, sam nie zaczepia.
        let w_tle: Vec<Kandydat> = p.kandydaci.iter().filter(|k| !k.na_wierzchu).cloned().collect();
        let kto = komputer::kogo_zamknac(&p.pomiar, &w_tle);
        if w_grze {
            // Po grze liczy od nowa, żeby nie pytać dwa razy pod rząd.
            self.sapie.1 = 0;
            return self.ciezko_w_grze(kto);
        }
        self.sapie.1 = if !kto.is_empty() { self.sapie.1 + 1 } else { 0 };
    }
    /// Pięć minut bez przerwy jest ciężko i da się coś z tym zrobić.
    pub(super) fn dlugo_sapie(&self) -> bool {
        self.sapie.1 >= 20
    }
}

#[cfg(test)]
mod testy {
    use super::*;
    use crate::komputer::Program;
    fn program(exe: &str, pamiec_gb: f32) -> Program {
        Program { exe: exe.into(), pamiec_gb, ..Default::default() }
    }
    #[test]
    fn rady_ida_od_najwazniejszej() {
        let kto = Kandydat { program: program("a.exe", 3.0), sciezka: r"\Device\x\a.exe".into(), na_wierzchu: false };
        let v = rady(vec![(kto, Czego::Pamieci)], Some((80, true)), true, komputer::ekrany().into_iter().next(), 4, 9);
        assert_eq!(v.iter().map(|r| r.opis().0).collect::<Vec<_>>(), ["pomoc_pamiec", "pomoc_zasilanie", "pomoc_dysk", "pomoc_ekran", "pomoc_start_windows"]);
        // Na baterii oszczędzanie jest na miejscu, a przy zdrowym komputerze nie ma czego radzić.
        assert!(rady(vec![], Some((80, false)), true, None, 200, 3).is_empty());
    }
    #[test]
    fn wynik_jest_uczciwy() {
        let p = |zajete, procesor, programy| Pomiar { pamiec: (zajete, 8.0), procesor, programy, ..Default::default() };
        let zamkniete = [("a.exe".to_string(), "Program A".to_string(), Czego::Pamieci)];
        let (czuc, w) = porownaj(&p(7.0, 60.0, vec![]), &p(4.5, 20.0, vec![]), &zamkniete);
        assert!(czuc && w.len() == 2 && w[0].wartosc == "z 1,0 na 3,5 GB" && w[1].wartosc == "z 60 na 20%", "{w:?}");
        // Spadek procesora nie jest zasługą programu, który dalej działa.
        assert!(!porownaj(&p(7.0, 60.0, vec![]), &p(7.0, 20.0, vec![program("a.exe", 1.0)]), &zamkniete).0);
        // Gdy chodziło o kartę albo dysk, wynik mówi właśnie o nich.
        let q = |karta, dysk| Pomiar { karta: Some(karta), dysk: Some(dysk), ..p(4.0, 20.0, vec![]) };
        let (czuc, w) = porownaj(&q(97.0, 50.0), &q(15.0, 3.0), &[("a.exe".into(), "Program A".into(), Czego::Karty)]);
        assert!(czuc && w.len() == 3 && w[2].wartosc == "z 97 na 15%", "{w:?}");
        // Pół gigabajta z sześćdziesięciu czterech to jeszcze nie ulga.
        let duzy = |zajete| Pomiar { pamiec: (zajete, 64.0), ..Default::default() };
        assert!(!porownaj(&duzy(62.0), &duzy(61.5), &zamkniete).0 && porownaj(&duzy(62.0), &duzy(59.0), &zamkniete).0);
        // Schował się przy zegarze: mówi o tym i nie chwali się wynikiem.
        let (czuc, w) = porownaj(&p(7.0, 20.0, vec![]), &p(6.95, 21.0, vec![program("a.exe", 1.0)]), &zamkniete);
        assert!(!czuc && w.iter().all(|w| w.znak != Znak::Dobrze) && w[2].nazwa == "Program A", "{w:?}");
    }
    #[test]
    fn kazda_kwestia_istnieje() {
        let kto = Kandydat { program: program("a.exe", 3.0), sciezka: String::new(), na_wierzchu: false };
        let mut s: Vec<&str> = [Czego::Pamieci, Czego::Procesora, Czego::Karty, Czego::Dysku].map(|co| Rada::Zamknij { kto: kto.clone(), co, po_grze: false }.opis().0).to_vec();
        s.push(Rada::Zamknij { kto: kto.clone(), co: Czego::Pamieci, po_grze: true }.opis().0);
        s.push(Rada::Zamknij { kto: Kandydat { sciezka: r"\Device\x\chrome.exe".into(), ..kto.clone() }, co: Czego::Pamieci, po_grze: false }.opis().0);
        s.push(Rada::Zamknij { kto: Kandydat { sciezka: r"\Device\x\chrome.exe".into(), ..kto.clone() }, co: Czego::Karty, po_grze: true }.opis().0);
        assert_eq!(Rada::Zamknij { kto: Kandydat { sciezka: r"\Device\x\chrome.exe".into(), ..kto.clone() }, co: Czego::Dysku, po_grze: false }.opis().0, "pomoc_praca_dysku");
        s.extend([Czemu::Karty, Czemu::Dzwiek, Czemu::Windows, Czemu::Zostaw, Czemu::Wiele, Czemu::PoGrze].map(|czemu| Rada::Winny(Winny { nazwa: String::new(), ile: String::new(), czemu }).opis().0));
        assert!(s.contains(&"pomoc_przegladarka") && s.contains(&"pomoc_po_grze") && s.contains(&"pomoc_po_grze_karty"));
        s.extend([Rada::Zasilanie, Rada::Dysk(1), Rada::Start(6)].map(|r| r.opis().0));
        s.extend("pomoc_ekran pomoc_w_porzadku pomoc_mam pomoc_wynik pomoc_prawie_nic pomoc_nic pomoc_pewnosc pomoc_pewnosc_karty pomoc_slychac pomoc_odmowa pomoc_uwaga pomoc_wiem pomoc_niezapisane pomoc_program_pyta pomoc_ekran_dobrze pomoc_ekran_zostaje pomoc_ekran_wraca pomoc_ekran_nie_da pomoc_otwiera_dysk pomoc_otwiera_start pomoc_otwiera_zasilanie pomoc_ladowarka pomoc_restart pyta_komputer pyta_po_grze pyta_gry gra_start gra_kibic gra_ciezko".split(' '));
        for s in s {
            assert!(crate::teksty::sekcja(include_str!("../dane/ogolne.txt"), s).len() >= 4, "{s}");
        }
    }
    #[test]
    fn po_angielsku_z_kropka_i_po_ludzku() {
        crate::jezyk::ustaw("en");
        let p = |zajete, procesor| Pomiar { pamiec: (zajete, 8.0), procesor, ..Default::default() };
        let (_, w) = porownaj(&p(7.0, 60.0), &p(4.5, 20.0), &[]);
        assert_eq!(w.iter().map(|w| (w.nazwa.as_str(), w.wartosc.as_str())).collect::<Vec<_>>(), [("Free memory", "from 1.0 to 3.5 GB"), ("Processor", "from 60 to 20%")]);
        assert_eq!((program("a.exe", 6.0).ile(Czego::Pamieci), Program { dysk: 45.2, ..Default::default() }.ile(Czego::Dysku)), ("6.0 GB".into(), "45 MB per second".into()));
        assert!(CO.iter().all(|n| t(n) != *n));
        assert_eq!([Czego::Pamieci, Czego::Procesora, Czego::Karty, Czego::Dysku].map(|c| Program::default().ile_czego(c)), ["0.0 GB of memory", "0% of the processor", "0% of the graphics card", "1 MB per second on the disk"]);
    }
    /// Dymki pomocy: `WYJSCIE=folder JEZYK=en cargo test podglad_pomocy -- --ignored`.
    #[test]
    #[ignore]
    fn podglad_pomocy() {
        crate::jezyk::ustaw(&std::env::var("JEZYK").unwrap_or("pl".into()));
        let zdanie = |s, i: usize, ile: &str| crate::teksty::sekcja(crate::teksty::OGOLNE, s)[i].replace("{program}", "Google Chrome").replace("{ile}", ile);
        let kto = Program { pamiec_gb: 6.0, dysk: 45.0, ..Default::default() };
        let wartosci = ["71%".into(), "12%".into(), tf("{1} z {2} GB", &[&ulamek(14.1), &16]), "98%".into(), "212 GB".into(), t("nie wiadomo").into(), "Google Chrome".into()];
        let wiersze: Vec<_> = CO.iter().zip(wartosci).enumerate().map(|(i, (n, wartosc))| Wiersz { znak: if [0, 2, 3, 6].contains(&i) { Znak::Uwaga } else { Znak::Dobrze }, nazwa: t(n).into(), wartosc }).collect();
        let p = |zajete, procesor, programy| Pomiar { pamiec: (zajete, 16.0), procesor, dysk: Some(procesor + 20.0), programy, ..Default::default() };
        let wynik = porownaj(&p(14.1, 71.0, vec![]), &p(8.3, 24.0, vec![program("a.exe", 1.0)]), &[("a.exe".into(), "Discord".into(), Czego::Dysku)]).1;
        let obrazy = [
            dymek::lista::rysuj_liste(&zdanie("pomoc_winny_karty", 0, &kto.ile_czego(Czego::Pamieci)), &wiersze, 1.5, 0.5),
            dymek::rysuj_pytanie(&zdanie("pomoc_przegladarka", 0, &kto.ile_czego(Czego::Pamieci)), 1.5, 0.5, None, dymek::TAK_NIE),
            dymek::rysuj_pytanie(&zdanie("pomoc_po_grze", 0, &kto.ile_czego(Czego::Pamieci)), 1.5, 0.5, None, dymek::TAK_NIE),
            dymek::rysuj_pytanie(&zdanie("pomoc_pewnosc", 0, ""), 1.5, 0.5, None, dymek::PEWNOSC),
            dymek::lista::rysuj_liste(&zdanie("pomoc_wynik", 0, ""), &wynik, 1.5, 0.5),
            dymek::rysuj(t("Mierzę, ile to dało…"), 1.5, 0.5, None),
        ];
        let mut tlo = Pixmap::new(1600, 760).unwrap();
        tlo.fill(crate::plotno::kolor(0xBFD6E6, 1.0));
        for (i, o) in obrazy.iter().enumerate() {
            tlo.draw_pixmap(20 + 530 * (i as i32 % 3), 20 + 380 * (i as i32 / 3), o.as_ref(), &Default::default(), Default::default(), None);
        }
        tlo.save_png(format!("{}/pomoc.png", std::env::var("WYJSCIE").unwrap())).unwrap();
    }
}

//! „Przewietrz komputer”: rozgląda się, proponuje najwyżej trzy rzeczy, każdą robi dopiero po „Tak”, a na końcu mówi, ile to dało.
//! Zamknięcie programu potwierdza się dwa razy. Moduł jest częścią `okna.rs`.
use super::*;
use crate::{
    dymek::lista::{Wiersz, Znak},
    komputer::{self, Czego, Ekran, Kandydat, Krzyzyk, Pomiar, ProbaEkranu},
    silnik::Dymek,
};
use std::sync::mpsc::{Receiver, Sender, TryRecvError, channel};

const CO: [&str; 6] = ["Procesor", "Karta graficzna", "Pamięć", "Wolne na dysku C", "Ekran", "Programy"];
/// Tyle sekund wisi pytanie. Brak odpowiedzi znaczy „Nie”.
const NA_ODPOWIEDZ: f32 = 25.0;
/// Tyle czeka na potwierdzenie nowego odświeżania; ekran mógł zgasnąć, więc potem sam wraca.
const NA_EKRAN: u64 = 15;
/// Przyciski przez chwilę nie działają, żeby drugi klik z rozpędu niczego nie potwierdził.
const MARTWE: f32 = 0.5;
const MARTWE_PEWNOSC: f32 = 1.2;

#[derive(Clone, Debug)]
enum Rada {
    Zamknij { kto: Kandydat, co: Czego },
    Zasilanie,
    Ekran(Ekran),
    Dysk(u64),
    Start(usize),
}
impl Rada {
    /// Sekcja z pytaniem i na ile dni „Nie” zamyka temat; zamykanie programów zależy od chwili, więc wraca za każdym razem.
    fn opis(&self) -> (&'static str, u64) {
        match self {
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
    Zamyka { sciezka: String, nazwa: String, od: Instant, powiedziane: bool, zajrzy: Instant },
    /// Nowe odświeżanie na próbę; zniknięcie tej wartości przywraca stare.
    Ekran { proba: ProbaEkranu, od: Instant },
    Mierzy(Receiver<Pomiar>),
}
pub(super) struct Pomoc {
    /// Dymek, który należy do pomocy. Kliknięty znika, a to znaczy „dość”.
    nr: u32,
    krok: Krok,
    rady: Vec<Rada>,
    przed: Pomiar,
    slowa: Vec<(&'static str, String)>,
    /// Nazwa pliku i nazwa dla człowieka; tylko w pamięci.
    zamkniete: Vec<(String, String)>,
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
    powiedz(if p.karta.is_some() { znak(p.brakuje(Czego::Karty)) } else { Znak::Czeka }, p.karta.map_or("nie wiadomo".into(), |k| format!("{k:.0}%")))?;
    powiedz(znak(p.brakuje(Czego::Pamieci)), format!("{} z {:.0} GB", ulamek(p.pamiec.0), p.pamiec.1))?;
    let s = pulpit::stan();
    powiedz(znak(s.dysk_gb < MALO_NA_DYSKU), format!("{} GB", s.dysk_gb))?;
    let (ekrany, prad) = (komputer::ekrany(), s.bateria.is_none_or(|b| b.1));
    let wolny = ekrany.iter().find(|e| za_wolny(e)).filter(|_| prad);
    powiedz(znak(wolny.is_some()), wolny.or(ekrany.first()).map_or("nie wiadomo".into(), |e| format!("{} Hz", e.teraz)))?;
    let ciezkie = komputer::kogo_zamknac(&p, &komputer::do_zamkniecia(&p));
    powiedz(znak(!ciezkie.is_empty()), match ciezkie.len() { 0 => "w porządku".into(), n => format!("{n} do sprawdzenia") })?;
    let rady = rady(ciezkie, s.bateria, komputer::oszczedza_prad(), wolny.cloned(), s.dysk_gb, komputer::na_starcie());
    let mut slowa = vec![];
    if s.bateria.is_some_and(|b| !b.1) && p.ciezko() {
        slowa.push(("pomoc_ladowarka", String::new()));
    }
    if s.godziny >= 7 * 24 {
        slowa.push(("pomoc_restart", format!("{}", s.godziny / 24)));
    }
    wyslij.send(Wiesc::Koniec(Box::new(Wynik { pomiar: p, rady, slowa }))).ok()
}
const MALO_NA_DYSKU: u64 = 15;
fn za_wolny(e: &Ekran) -> bool {
    e.umie >= e.teraz + 20
}
fn ulamek(x: f32) -> String {
    format!("{x:.1}").replace('.', ",")
}
/// Od tego, co daje najwięcej od razu, do tego, co pomoże dopiero przy następnym starcie.
fn rady(ciezkie: Vec<(Kandydat, Czego)>, bateria: Option<(u8, bool)>, oszczedza: bool, ekran: Option<Ekran>, dysk_gb: u64, na_starcie: usize) -> Vec<Rada> {
    let mut v: Vec<Rada> = ciezkie.into_iter().map(|(kto, co)| Rada::Zamknij { kto, co }).collect();
    v.extend((oszczedza && bateria.is_some_and(|b| b.1)).then_some(Rada::Zasilanie));
    v.extend(ekran.map(Rada::Ekran));
    v.extend((dysk_gb < MALO_NA_DYSKU).then_some(Rada::Dysk(dysk_gb)));
    v.extend((na_starcie >= 6).then_some(Rada::Start(na_starcie)));
    v
}
/// Co się zmieniło; `true`, gdy naprawdę to czuć.
fn porownaj(przed: &Pomiar, po: &Pomiar, zamkniete: &[(String, String)]) -> (bool, Vec<Wiersz>) {
    let wolne = |p: &Pomiar| (p.pamiec.1 - p.pamiec.0).max(0.0);
    let (pamiec, procesor) = (wolne(po) - wolne(przed), przed.procesor - po.procesor);
    let znak = |dobrze| if dobrze { Znak::Dobrze } else { Znak::Czeka };
    let mut w = vec![
        Wiersz { znak: znak(pamiec >= 0.3), nazwa: "Wolna pamięć".into(), wartosc: format!("z {} na {} GB", ulamek(wolne(przed)), ulamek(wolne(po))) },
        Wiersz { znak: znak(procesor >= 5.0), nazwa: "Procesor".into(), wartosc: format!("z {:.0} na {:.0}%", przed.procesor, po.procesor) },
    ];
    // Komunikatory po krzyżyku lubią zostać przy zegarze i dalej zajmować pamięć.
    let zostaly: Vec<_> = zamkniete.iter().filter(|(exe, _)| po.programy.iter().any(|p| p.exe == *exe && p.pamiec_gb > 0.05)).collect();
    // Procesor skacze sam z siebie, więc jego spadek to zasługa zamknięcia tylko wtedy, gdy coś się naprawdę zamknęło.
    let ulga = procesor >= 10.0 && zostaly.len() < zamkniete.len();
    for (_, nazwa) in zostaly {
        w.push(Wiersz { znak: Znak::Uwaga, nazwa: nazwa.clone(), wartosc: "dalej działa w tle".into() });
    }
    (pamiec >= 0.3 || ulga, w)
}

impl App {
    /// Zaczyna rozglądanie; w trakcie poprzedniego nic nie robi.
    pub(super) fn przewietrz(&mut self) {
        if self.pomoc.is_some() {
            return;
        }
        let (wyslij, skad) = channel();
        std::thread::spawn(move || rozejrzyj(&wyslij));
        let wiersze: Vec<_> = CO.iter().enumerate().map(|(i, n)| Wiersz { znak: if i == 0 { Znak::Teraz } else { Znak::Czeka }, nazwa: (*n).into(), wartosc: String::new() }).collect();
        let tekst = self.naglowek(1);
        let nr = self.p.z.pokaz_dymek(Dymek { tekst, lista: wiersze.clone(), zostalo: 20.0, ..Default::default() });
        self.pomoc = Some(Pomoc { nr, krok: Krok::Patrzy { skad, wiersze }, rady: vec![], przed: Pomiar::default(), slowa: vec![], zamkniete: vec![], cos_zrobione: false });
    }
    fn naglowek(&self, ktory: usize) -> String {
        format!("Rozglądam się… {ktory} z {}", CO.len())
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
                        p.rady.truncate(3);
                        (p.przed, p.slowa) = (w.pomiar, w.slowa);
                        if p.rady.is_empty() {
                            let uwagi = wiersze.iter().any(|w| w.znak == Znak::Uwaga);
                            let t = self.p.z.ogolne(if uwagi { "pomoc_uwaga" } else { "pomoc_w_porzadku" }, "");
                            self.odswiez_liste(p.nr, t, wiersze, 8.0);
                            return self.dopowiedz(p.slowa);
                        }
                        let t = self.p.z.ogolne("pomoc_mam", "");
                        self.odswiez_liste(p.nr, t, wiersze, 20.0);
                        p.krok = Krok::Czyta(Instant::now() + Duration::from_millis(2600));
                    }
                    Err(TryRecvError::Empty) => p.krok = Krok::Patrzy { skad, wiersze },
                    Err(TryRecvError::Disconnected) => {
                        self.p.z.dymek = None;
                        return self.p.z.mow("Coś mi się pomyliło w liczeniu. Spróbuj za chwilę jeszcze raz.");
                    }
                }
            }
            Krok::Czyta(do_kiedy) => {
                // Inne zdanie w dymku nie przerywa pomocy, tylko jego zamknięcie.
                if self.p.z.dymek.is_none() && do_kiedy > Instant::now() {
                    return self.podsumuj(p);
                }
                if do_kiedy > Instant::now() {
                    p.krok = Krok::Czyta(do_kiedy);
                } else {
                    return self.nastepna_rada(p);
                }
            }
            // Dymek zamknięty albo bez odpowiedzi: to też jest „Nie”.
            Krok::Pyta { .. } if zniknal => return self.podsumuj(p),
            krok @ Krok::Pyta { .. } => p.krok = krok,
            // Przeglądanie wszystkich okien w każdej klatce tylko męczyłoby komputer.
            krok @ Krok::Zamyka { zajrzy, .. } if zajrzy > Instant::now() => p.krok = krok,
            Krok::Zamyka { sciezka, nazwa, od, powiedziane, .. } => {
                let minelo = od.elapsed().as_secs_f32();
                if !komputer::ma_okno(&sciezka) {
                    p.zamkniete.push((komputer::plik(&sciezka), nazwa));
                    p.cos_zrobione = true;
                    return self.nastepna_rada(p);
                }
                if minelo > 90.0 {
                    // Program został otwarty: ktoś wybrał „Anuluj” albo jeszcze zapisuje. Nie naciska drugi raz.
                    return self.nastepna_rada(p);
                }
                if minelo > 4.0 && !powiedziane {
                    let t = self.p.z.ogolne("pomoc_program_pyta", "").replace("{program}", &nazwa);
                    p.nr = self.p.z.pokaz_dymek(Dymek { zostalo: 8.0, tekst: t, ..Default::default() });
                }
                p.krok = Krok::Zamyka { sciezka, nazwa, od, powiedziane: powiedziane || minelo > 4.0, zajrzy: Instant::now() + Duration::from_millis(250) };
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
        let (sekcja, _) = rada.opis();
        let (mut nazwa, ile) = (String::new(), match &rada {
            Rada::Zamknij { kto, co } => kto.program.ile(*co),
            Rada::Ekran(e) => e.umie.to_string(),
            Rada::Dysk(gb) => format!("{gb} GB"),
            Rada::Start(n) => n.to_string(),
            Rada::Zasilanie => String::new(),
        });
        if let Rada::Zamknij { kto, .. } = &rada {
            if !komputer::ma_okno(&kto.sciezka) || komputer::slychac(&kto.sciezka) {
                return self.nastepna_rada(p);
            }
            nazwa = komputer::nazwa(&kto.sciezka);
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
    fn powiedz_o(&mut self, p: &mut Pomoc, sekcja: &str, nazwa: &str) {
        // Powód już padł, więc na końcu nie dodaje „nic nie ruszam”.
        p.cos_zrobione = true;
        let tekst = self.p.z.ogolne(sekcja, "").replace("{program}", nazwa);
        p.nr = self.p.z.pokaz_dymek(Dymek { tekst, zostalo: 8.0, ..Default::default() });
        p.krok = Krok::Czyta(Instant::now() + Duration::from_millis(7600));
    }
    fn zapytaj_pomoc(&mut self, p: &mut Pomoc, tekst: String, o: Rada, nazwa: String, pewnosc: bool) {
        p.nr = self.p.z.pokaz_dymek(Dymek { tekst, pyta: true, pewnosc, zostalo: NA_ODPOWIEDZ, ..Default::default() });
        p.krok = Krok::Pyta { o, nazwa, pewnosc };
    }
    /// Dymek pomocy dopiero co się pokazał, więc to klik z rozpędu po poprzednim.
    pub(super) fn za_wczesny_klik(&self) -> bool {
        self.p.z.dymek.as_ref().is_some_and(|d| self.pomoc.as_ref().is_some_and(|p| p.nr == d.nr) && d.wiek < if d.pewnosc { MARTWE_PEWNOSC } else { MARTWE })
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
        let tak = self.p.dym.guzik(k, self.p.dpi).map(|lewy| lewy != d.pewnosc);
        self.p.z.dymek = None;
        if let Some(tak) = tak
            && let Some(p) = self.pomoc.take()
        {
            self.odpowiedz_pomocy(p, tak);
        }
        // Obok przycisków: dymek zniknął, więc `krok_pomocy` uzna to za „Nie”.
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
            Krok::Pyta { o: Rada::Zamknij { kto, .. }, nazwa, pewnosc } => {
                // Od pierwszego pytania ktoś mógł w nim coś zacząć pisać albo odebrać rozmowę.
                if !komputer::ma_okno(&kto.sciezka) {
                    return self.nastepna_rada(p);
                } else if komputer::niezapisane(&kto.sciezka) {
                    self.powiedz_o(&mut p, "pomoc_niezapisane", &nazwa);
                } else if komputer::slychac(&kto.sciezka) {
                    self.powiedz_o(&mut p, "pomoc_slychac", &nazwa);
                } else if !pewnosc {
                    // Przeglądarka nie powie, że w karcie czeka formularz, więc mówi o tym zwierzak.
                    let t = self.p.z.ogolne(if komputer::przegladarka(&kto.sciezka) { "pomoc_pewnosc_karty" } else { "pomoc_pewnosc" }, "").replace("{program}", &nazwa);
                    let co = Czego::Pamieci;
                    self.zapytaj_pomoc(&mut p, t, Rada::Zamknij { kto, co }, nazwa, true);
                } else {
                    match komputer::zamknij(&kto.sciezka) {
                        Krzyzyk::Wcisniety => p.krok = Krok::Zamyka { sciezka: kto.sciezka, nazwa, od: Instant::now(), powiedziane: false, zajrzy: Instant::now() },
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
        let tekst = "Mierzę, ile to dało…".into();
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
        let wolno = !u.cisza && !u.ukryty && bezczynny < 180.0 && self.pomoc.is_none();
        // Skoro i tak nie wolno zapytać, nie ma po co mierzyć.
        let wolno = wolno && self.pamiec.nie_pytaj.get("pyta_komputer").is_none_or(|k| *k <= teraz());
        let co_ile = match (wolno, self.gry.oglada()) {
            (false, _) => 0,
            // Mówi o tym w grze tylko wtedy, gdy po niej będzie mu wolno zapytać.
            (_, true) => if u.czuwa && u.pytania { 60 } else { 0 },
            _ => if u.czuwa && u.pytania && !self.pelny_ekran { 15 } else { 0 },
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
        let jest = !komputer::kogo_zamknac(&p.pomiar, &w_tle).is_empty();
        if self.gry.oglada() {
            return self.ciezko_w_grze(jest);
        }
        self.sapie.1 = if jest { self.sapie.1 + 1 } else { 0 };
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
        let v = rady(vec![(kto, Czego::Pamieci)], Some((80, true)), true, None, 4, 9);
        assert_eq!(v.iter().map(|r| r.opis().0).collect::<Vec<_>>(), ["pomoc_pamiec", "pomoc_zasilanie", "pomoc_dysk", "pomoc_start_windows"]);
        // Na baterii oszczędzanie jest na miejscu, a przy zdrowym komputerze nie ma czego radzić.
        assert!(rady(vec![], Some((80, false)), true, None, 200, 3).is_empty());
    }
    #[test]
    fn wynik_jest_uczciwy() {
        let p = |zajete, procesor, programy| Pomiar { pamiec: (zajete, 8.0), procesor, programy, ..Default::default() };
        let zamkniete = [("a.exe".to_string(), "Program A".to_string())];
        let (czuc, w) = porownaj(&p(7.0, 60.0, vec![]), &p(4.5, 20.0, vec![]), &zamkniete);
        assert!(czuc && w.len() == 2 && w[0].wartosc == "z 1,0 na 3,5 GB" && w[1].wartosc == "z 60 na 20%", "{w:?}");
        // Spadek procesora nie jest zasługą programu, który dalej działa.
        assert!(!porownaj(&p(7.0, 60.0, vec![]), &p(7.0, 20.0, vec![program("a.exe", 1.0)]), &zamkniete).0);
        // Schował się przy zegarze: mówi o tym i nie chwali się wynikiem.
        let (czuc, w) = porownaj(&p(7.0, 20.0, vec![]), &p(6.95, 21.0, vec![program("a.exe", 1.0)]), &zamkniete);
        assert!(!czuc && w.iter().all(|w| w.znak != Znak::Dobrze) && w[2].nazwa == "Program A", "{w:?}");
    }
    #[test]
    fn kazda_kwestia_istnieje() {
        let kto = Kandydat { program: program("a.exe", 3.0), sciezka: String::new(), na_wierzchu: false };
        let mut s: Vec<&str> = [Czego::Pamieci, Czego::Procesora, Czego::Karty, Czego::Dysku].map(|co| Rada::Zamknij { kto: kto.clone(), co }.opis().0).to_vec();
        s.extend([Rada::Zasilanie, Rada::Dysk(1), Rada::Start(6)].map(|r| r.opis().0));
        s.extend("pomoc_ekran pomoc_w_porzadku pomoc_mam pomoc_wynik pomoc_prawie_nic pomoc_nic pomoc_pewnosc pomoc_pewnosc_karty pomoc_slychac pomoc_odmowa pomoc_uwaga pomoc_niezapisane pomoc_program_pyta pomoc_ekran_dobrze pomoc_ekran_zostaje pomoc_ekran_wraca pomoc_ekran_nie_da pomoc_otwiera_dysk pomoc_otwiera_start pomoc_otwiera_zasilanie pomoc_ladowarka pomoc_restart pyta_komputer pyta_gry gra_start gra_kibic gra_ciezko".split(' '));
        for s in s {
            assert!(crate::teksty::sekcja(include_str!("../dane/ogolne.txt"), s).len() >= 4, "{s}");
        }
    }
}

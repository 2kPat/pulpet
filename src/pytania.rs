//! Pytania, na które odpowiada się przyciskiem „Tak” albo „Nie”: kiedy je zadać i co zrobić potem. Moduł jest częścią `okna.rs`.
use super::*;
use crate::{pulpit::DOSC_PSOT, relacje, rzeczy::Zabawa};
#[path = "nowosci.rs"]
pub(super) mod nowosci;
use nowosci::Nowosc;

/// Rozmówki bez skutków: pytanie oraz osobne odpowiedzi na „Tak” i na „Nie”.
macro_rules! rozmowy {
    ($($n:literal)*) => { [$([concat!("pyta_r_", $n), concat!("r_", $n, "_tak"), concat!("r_", $n, "_nie")]),*] };
}
const ROZMOWY: [[&str; 3]; 14] = rozmowy!("dzien" "lubisz" "brzuszek" "pizza" "potwor" "sekret" "kosmos" "kursor" "sen" "poniedzialek" "trudne" "mile" "wrozba" "deszcz");
/// Wspólne zabawy dwóch zwierzaków, o które pyta: sekcja z tekstami i numer z `para::SCENY`.
const WE_DWOJE: [(&str, usize); 4] = [("pyta_berek", 1), ("pyta_zapasy", 2), ("pyta_przytulcie", 6), ("pyta_pogadajcie", 0)];

#[derive(Clone, Copy, PartialEq, Debug)]
enum Pyta {
    Ikony,
    /// Zaraz po „Nie” o ikonach: czy to od teraz ich miejsca.
    Zapamietac,
    Kolega,
    Chowany,
    /// Numer zabawki z listy gatunku.
    Zabawka(usize),
    Jedzenie,
    Balwan,
    /// Bitwa na śnieżki albo wielka kula.
    ZabawaWSniegu,
    Snieg,
    Przerwa,
    Zart,
    Ciekawostka,
    Rysunek,
    Cisza,
    Drzemka,
    Obrazek,
    Kubki,
    Picie,
    Sztuczka,
    Prezent,
    Choinka,
    Glaskanie,
    Stan,
    Kino,
    Domek,
    Imie,
    Ubranko,
    /// Numer z `WE_DWOJE`.
    WeDwoje(usize),
    /// Numer z `ROZMOWY`.
    Rozmowa(usize),
    /// Czy zobaczyć, co męczy komputer.
    Komputer,
    /// To samo, ale o programie, który męczył w czasie gry.
    PoGrze,
    /// Czy siadać przy grach na cały ekran.
    Gry,
    /// Ostatni krok oprowadzania: czy otworzyć okno, w którym się go zmienia i ubiera.
    Okno,
    /// Czy włączyć coś, co jest domyślnie wyłączone.
    Wlaczyc(Nowosc),
    /// Czy na pewno zakończyć.
    Pozegnanie,
}
use Pyta::*;
impl Pyta {
    /// Sekcja z tekstami i na ile dni „Nie” zamyka temat.
    fn opis(self) -> (&'static str, u64) {
        match self {
            Ikony => ("pyta_ikony", 0),
            Zapamietac => ("pyta_zapamietac", 0),
            Kolega => ("pyta_kolega", 30),
            Chowany => ("pyta_chowany", 2),
            Zabawka(_) => ("pyta_zabawka", 2),
            Jedzenie => ("pyta_jedzenie", 2),
            Balwan => ("pyta_balwan", 2),
            ZabawaWSniegu => ("pyta_zabawa_w_sniegu", 2),
            Snieg => ("pyta_snieg", 1),
            Przerwa => ("pyta_przerwa", 2),
            Zart => ("pyta_zart", 2),
            Ciekawostka => ("pyta_ciekawostka", 2),
            Rysunek => ("pyta_rysunek", 3),
            Cisza => ("pyta_cisza", 30),
            Drzemka => ("pyta_drzemka", 2),
            Obrazek => ("pyta_obrazek", 2),
            Kubki => ("pyta_kubki", 2),
            Picie => ("pyta_picie", 2),
            Sztuczka => ("pyta_sztuczka", 2),
            Prezent => ("pyta_prezent", 3),
            Choinka => ("pyta_choinka", 3),
            Glaskanie => ("pyta_glaskanie", 1),
            Stan => ("pyta_stan", 7),
            Kino => ("pyta_kino", 3),
            Domek => ("pyta_domek", 2),
            Imie => ("pyta_imie", 30),
            Ubranko => ("pyta_ubranko", 10),
            WeDwoje(i) => (WE_DWOJE[i].0, 2),
            Rozmowa(i) => (ROZMOWY[i][0], 4),
            Komputer => ("pyta_komputer", 3),
            PoGrze => ("pyta_po_grze", 3),
            Gry => ("pyta_gry", 60),
            Okno => ("pokaz_okno", 0),
            Wlaczyc(n) => n.opis(),
            Pozegnanie => ("pozegnanie", 0),
        }
    }
}

pub(super) struct Pytania {
    /// Zadane pytanie i numer dymka, w którym wisi.
    teraz: Option<(Pyta, u32)>,
    /// Sekundy do następnego.
    za: f32,
    /// Ile czasu bez dłuższej przerwy ktoś siedzi przy komputerze.
    przy_komputerze: f32,
    /// Sekundy do następnego literowania i słowo, którego właśnie szuka; `true` = ktoś o to poprosił.
    do_czytania: f32,
    szuka: Option<(std::sync::mpsc::Receiver<Option<(String, P)>>, bool)>,
}
impl Default for Pytania {
    fn default() -> Self {
        Pytania { teraz: None, za: nowosci::minuty(20 + fastrand::u32(..20)), przy_komputerze: 0.0, do_czytania: 60.0 * (5 + fastrand::u32(..6)) as f32, szuka: None }
    }
}

impl App {
    /// Co można teraz zaproponować; jedno z tego trafi do dymka.
    fn propozycje(&self) -> Vec<Pyta> {
        let (z, u) = (&self.p.z, &self.p.z.ust);
        let mut v = vec![Jedzenie, Chowany, Kubki, Drzemka, Rysunek, Picie, Sztuczka, Prezent, Glaskanie, Stan];
        // Za każdym razem inne, i tylko kilka, żeby rozmówki nie wyparły zabaw.
        v.extend(fastrand::choose_multiple(0..ROZMOWY.len(), 5).into_iter().map(Rozmowa));
        // Kolega musi mieć czas i humor, bo scena wyciągnęłaby go ze snu, z piosenki albo z obrazy.
        if z.wolny() && self.drugi.as_ref().is_some_and(|d| d.z.wolny()) {
            v.extend((0..WE_DWOJE.len()).map(WeDwoje));
        }
        let s = &u.stroj;
        v.extend(z.g.zabawki.iter().enumerate().filter(|(_, q)| q.1 == Zabawa::Aport).map(|(i, _)| Zabawka(i)).take(1));
        for (co, mozna) in [
            (Balwan, z.zima && u.sniezy() && u.zabawy_na_sniegu && z.ma_domek() && z.balwan < 1.0),
            // Dwa razy, bo zima trwa krótko, a propozycji jest kilkanaście.
            (ZabawaWSniegu, z.zima && u.sniezy() && u.zabawy_na_sniegu),
            (ZabawaWSniegu, z.zima && u.sniezy() && u.zabawy_na_sniegu),
            (Snieg, z.zima && z.pokrywy.iter().any(|w| w.srednia() > 0.6)),
            // Kto ma włączone przypomnienia o ruchu albo coś odlicza, poradził sobie bez pytania.
            (Przerwa, self.pytania.przy_komputerze > 3000.0 && u.ruch_min == 0 && self.pamiec.minutniki.is_empty()),
            (Zart, u.zarty),
            (Ciekawostka, u.ciekawostki),
            (Obrazek, u.obrazki),
            (Choinka, z.choinka() && z.ma_domek()),
            (Domek, z.ma_domek() && !z.w_domku() && z.seans.gra.is_none()),
            (Kino, u.oglada && z.seans.gra.is_none()),
            (Imie, u.imie.trim().is_empty()),
            (Ubranko, !(s.czapka || s.okulary || s.kurtka || s.spodenki || s.rekawiczki || s.buty || s.szyja || s.plecy)),
            (Cisza, (1..=4).contains(&u.gadanie_min)),
        ] {
            v.extend(mozna.then_some(co));
        }
        v
    }
    pub(super) fn krok_pytan(&mut self, dt: f32, bezczynny: f32) {
        self.sprawdz_slowo();
        self.krok_pozegnania(dt);
        let q = &mut self.pytania;
        q.przy_komputerze = if bezczynny > 300.0 { 0.0 } else { q.przy_komputerze + dt };
        // Bez odpowiedzi temat na dziś zamknięty.
        if let Some((Pozegnanie, _)) = q.teraz.take_if(|q| self.p.z.dymek.as_ref().is_none_or(|d| d.nr != q.1)) {
            self.zostaje_bez_odpowiedzi();
        }
        // Pyta tylko, gdy ktoś jest przy komputerze i jest mu wolno.
        let (z, u) = (&self.p.z, &self.p.z.ust);
        if u.cisza || u.ukryty || self.pelny_ekran || self.caly_ekran || z.grzeczny || bezczynny > 60.0 {
            return;
        }
        // Te zegary idą też, gdy zwierzak chodzi albo coś robi: inaczej pytałby dwa razy rzadziej.
        self.pytania.do_czytania -= dt;
        if u.pytania {
            self.pytania.za -= dt;
            self.nowosci.krok(dt);
        }
        // Po „Tak” na ligę czekają następne pytania.
        let w_rozmowie = !self.pamiec.po_kolei.is_empty();
        if self.pytania.teraz.is_some() || self.pomoc.is_some() || self.drugi.as_ref().is_some_and(|d| d.z.dymek.as_ref().is_some_and(|d| !(w_rozmowie && d.slowa()))) || self.przekazany() || self.rysuje() || MENU.load(Relaxed) {
            return;
        }
        #[cfg(feature = "liga")]
        if u.pytania && (z.moze_pytac() || w_rozmowie && z.moze_dopytac()) && !z.oprowadza() && let Some(co) = self.o_lige(dt) {
            return self.zadaj(co);
        }
        let (z, u) = (&self.p.z, &self.p.z.ust);
        if !z.moze_pytac() {
            return;
        }
        if self.p.z.oprowadza() {
            if self.p.z.pokaz_okno() {
                self.zadaj(Okno);
            }
            return;
        }
        if u.czyta && self.pytania.do_czytania <= 0.0 && z.wolny() && crate::czyta::umie() {
            return self.poczytaj(false);
        }
        if !u.pytania {
            return;
        }
        if let Some(co) = self.nowosc() {
            return self.zadaj(co);
        }
        let u = &self.p.z.ust;
        let czas = teraz();
        let wolno = |p: &Pyta| self.pamiec.nie_pytaj.get(p.opis().0).is_none_or(|k| *k <= czas);
        let co = if self.pulpit.psoty > 0 && wolno(&Ikony) && (self.pulpit.psoty >= DOSC_PSOT || fastrand::u8(..100) == 0) {
            Some(Ikony)
        } else if self.gry.przeszkoda().is_some() && u.czuwa && wolno(&PoGrze) {
            Some(PoGrze)
        } else if self.dlugo_sapie() && u.czuwa && wolno(&Komputer) {
            Some(Komputer)
        } else if !u.oglada_gry && wolno(&Gry) && self.gry.po_grze() {
            Some(Gry)
        } else if self.pytania.za <= 0.0 {
            fastrand::choice(self.propozycje().into_iter().filter(wolno).collect::<Vec<_>>())
        } else {
            None
        };
        // Ktoś mógł już sam poukładać.
        if co == Some(Ikony) && !self.pulpit.jest_co_odlozyc() {
            self.pulpit.psoty = 0;
            return;
        }
        if let Some(co) = co {
            self.zadaj(co);
        }
    }
    fn zadaj(&mut self, co: Pyta) {
        let z_gry = self.gry.przeszkoda().filter(|_| co == PoGrze).map(|(k, c, _)| (k.sciezka.clone(), k.program.ile_czego(*c)));
        if z_gry.as_ref().is_some_and(|z| !crate::komputer::ma_okno(&z.0)) {
            // Zamknięty razem z grą, więc nie ma o czym mówić.
            self.gry.wez_przeszkode();
            return;
        }
        if co == PoGrze && z_gry.is_none() {
            return;
        }
        // Po propozycji włączenia czegoś zwykłe pytanie też ma chwilę poczekać, ale nie znika.
        self.pytania.za = if matches!(co, Wlaczyc(_) | Kolega) { self.pytania.za.max(720.0) } else { nowosci::minuty(30 + fastrand::u32(..45)) };
        self.odsun_nowosci();
        let sekcja = co.opis().0;
        // Pominięte ikony: spyta jeszcze raz za parę godzin, resztę dopiero jutro. Każda gra to osobna sprawa, byle nie co kwadrans.
        let sekund = match co {
            Ikony => 4 * 3600,
            PoGrze => 3600,
            Wlaczyc(_) | Kolega => {
                let razy = self.pamiec.pominiete.entry(sekcja.into()).or_default();
                *razy = razy.saturating_add(1);
                if let Wlaczyc(n) = co { n.przerwa(*razy, !self.pamiec.po_kolei.is_empty()) } else if *razy > 2 { 14 * 86400 } else { 44 * 3600 }
            }
            _ => 20 * 3600,
        };
        self.pamiec.nie_pytaj.insert(sekcja.into(), teraz() + sekund);
        let z = &mut self.p.z;
        let tekst = match co {
            Kolega => z.wypowiedz(sekcja).into(),
            PoGrze if let Some((sciezka, ile)) = z_gry => z.ogolne(sekcja, &ile).replace("{program}", &crate::komputer::nazwa(&sciezka)),
            Zabawka(i) => z.ogolne(sekcja, "").replace("{rzecz}", &crate::jezyk::z_przedimkiem(z.g.zabawki[i].0.nazwa())),
            _ => z.ogolne(sekcja, ""),
        };
        if !tekst.is_empty() {
            let nr = z.zapytaj(tekst);
            if co == Wlaczyc(Nowosc::PadaSnieg) && let Some(d) = &mut z.dymek {
                d.napisy = Some(crate::silnik::WLACZ_SNIEG);
            }
            self.pytania.teraz = Some((co, nr));
        }
    }
    /// Zagląda na mały kawałek ekranu obok siebie. Słowo znajduje się w tle, a `sprawdz_slowo` je odbiera.
    pub(super) fn poczytaj(&mut self, poproszony: bool) {
        self.pytania.do_czytania = 60.0 * (12 + fastrand::u32(..18)) as f32;
        if poproszony && !crate::czyta::umie() {
            return self.p.z.mow(t("Nie umiem czytać na tym komputerze. W Windows brakuje rozpoznawania tekstu dla twojego języka."));
        }
        // Własnych dymków i dymków kolegi nie czyta.
        let nasze: Vec<_> = [Some(&self.p), self.drugi.as_ref()].into_iter().flatten().flat_map(|p| [&p.dym, &p.zw, &p.dom, &p.rz]).filter(|o| o.widoczne).map(|o| [o.x, o.y, o.x + o.w, o.y + o.wys]).collect();
        let (z, dpi) = (&self.p.z, self.p.dpi);
        let e = z.miejsce_dymka();
        let (w, h) = (520.0 * dpi, 190.0 * dpi);
        // Po tej stronie, po której jest więcej miejsca, a gdy obu starcza, po dowolnej.
        let bok = 75.0 * z.s;
        let prawo = match (e.x1 - z.x > w + bok, z.x - e.x0 > w + bok) {
            (true, true) => fastrand::bool(),
            (p, _) => p,
        };
        let x = if prawo { z.x + bok } else { z.x - bok - w }.clamp(e.x0, (e.x1 - w).max(e.x0));
        let y = (z.y - h - fastrand::f32() * 120.0 * dpi).clamp(e.y0, (e.y1 - h).max(e.y0));
        // Sam z siebie nawiązuje do tego, czym ktoś się zajmuje, więc patrzy tam, gdzie jest kursor.
        let mut k = POINT::default();
        let (x, y) = if !poproszony && unsafe { GetCursorPos(&mut k) }.is_ok() {
            let e = z.ekran_przy((k.x as f32, k.y as f32));
            ((k.x as f32 - w / 2.0).clamp(e.x0, (e.x1 - w).max(e.x0)), (k.y as f32 - h / 2.0).clamp(e.y0, (e.y1 - h).max(e.y0)))
        } else {
            (x, y)
        };
        self.pytania.szuka = Some((crate::czyta::szukaj((x as i32, y as i32), (w as i32, h as i32), nasze), poproszony));
    }
    fn sprawdz_slowo(&mut self) {
        use std::sync::mpsc::TryRecvError::*;
        let Some((wynik, poproszony)) = &self.pytania.szuka else { return };
        let (slowo, poproszony) = (match wynik.try_recv() {
            Err(Empty) => return,
            Ok(s) => s,
            Err(Disconnected) => None,
        }, *poproszony);
        self.pytania.szuka = None;
        let z = &mut self.p.z;
        match slowo {
            Some((s, gdzie)) if poproszony || z.wolny() => z.przeczytaj(s, gdzie),
            None if poproszony => z.mow(t("Nie widzę obok siebie żadnego łatwego słowa. Postaw mnie przy jakimś tekście.")),
            // Tu nic nie ma: spróbuje niedługo, może w innym miejscu.
            _ => self.pytania.do_czytania = 90.0,
        }
    }
    /// Kliknięcie w dymek z pytaniem.
    pub(super) fn klik_pytania(&mut self, k: P) {
        if self.klik_pomocy(k) {
            return;
        }
        // Drugie kliknięcie w „Zakończ” nie trafia w przycisk, który dopiero co wyskoczył pod kursorem.
        if self.p.z.dymek.as_ref().is_some_and(|d| d.pyta && d.wiek < 0.35) {
            return;
        }
        let guzik = self.p.z.dymek.take().and_then(|d| self.p.dym.guzik(k, self.p.dpi, &d));
        if let (Some((co, _)), Some(tak)) = (self.pytania.teraz.take(), guzik) {
            self.odpowiedz(co, tak);
        }
    }
    fn odpowiedz(&mut self, co: Pyta, tak: bool) {
        let (sekcja, dni) = co.opis();
        let z = &mut self.p.z;
        if co == Okno {
            let t = z.ogolne("pokaz_koniec", "");
            z.mow(t);
            if tak {
                uruchom_siebie(&["--okno"]);
            }
            return;
        }
        self.pamiec.pominiete.remove(sekcja);
        match co {
            Pozegnanie => return self.odpowiedz_na_pozegnanie(tak),
            Wlaczyc(n) => return self.odpowiedz_na_nowosc(n, tak),
            _ => {}
        }
        z.odpowiedziano(tak || co == Cisza);
        if let Rozmowa(i) = co {
            let t = z.ogolne(ROZMOWY[i][if tak { 1 } else { 2 }], "");
            z.mow(t);
            // Ten sam temat wraca najwcześniej za kilka dni, obojętnie, jaka była odpowiedź.
            self.pamiec.nie_pytaj.insert(sekcja.into(), teraz() + dni * 86400);
            return self.zapisz_pamiec();
        }
        if !tak {
            if dni > 0 {
                self.pamiec.nie_pytaj.insert(sekcja.into(), teraz() + dni * 86400);
            }
            if co == PoGrze {
                // Kto nie chce pomocy po grze, nie chce też za chwilę pytania, czy komputerowi nie ciężko.
                let do_kiedy = self.pamiec.nie_pytaj.entry("pyta_komputer".into()).or_default();
                *do_kiedy = (*do_kiedy).max(teraz() + 20 * 3600);
            }
            if co == Ikony {
                // Samo „Nie” to jeszcze nie zgoda na nowe miejsca, więc o nią pyta osobno. Bez odpowiedzi pamięta po staremu.
                self.pulpit.nie_pytaj();
                self.zadaj(Zapamietac);
                return self.zapisz_pamiec();
            }
            if co == Zapamietac {
                return z.mow(t("Dobrze, pamiętam po staremu. Gdy zmienisz zdanie, kliknij mnie prawym i wybierz „Odłóż ikony”."));
            }
            // „Nie, nie mów rzadziej” to dla niego dobra wiadomość.
            z.powiedz(if co == Cisza { "na_tak" } else { "na_nie" });
            return self.zapisz_pamiec();
        }
        use Polecenie as Po;
        let (polecenie, arg) = match co {
            Ikony => (Po::IkonyNaMiejsce, 1),
            Zapamietac => (Po::ZapamietajIkony, 0),
            Kolega => {
                let kto = relacje::towarzysz(z.g.id);
                if self.zmienione(false, |u| u.zapros(kto)) {
                    // Odesłany potem kolega nie wraca zaraz jako nowa propozycja.
                    self.pamiec.nie_pytaj.insert(sekcja.into(), teraz() + 180 * 86400);
                    self.p.z.powiedz("na_tak");
                }
                return self.zapisz_pamiec();
            }
            Komputer | PoGrze => return self.przewietrz(),
            Glaskanie => return z.poglaszcz(),
            Imie | Ubranko => {
                z.mow(t(if co == Imie { "Otwieram okno! Moje imię wpiszesz po prawej, pod moim obrazkiem." } else { "Otwieram szafę! Ubranka są w oknie po prawej." }));
                uruchom_siebie(&["--okno"]);
                return;
            }
            Picie => (Po::Napoj, 0),
            Sztuczka => (Po::Sztuczka, fastrand::usize(..2)),
            Prezent => (Po::Zabawa, zabawy::PREZENT),
            Choinka => (Po::Zabawa, zabawy::CHOINKA),
            Stan => (Po::StanKomputera, 0),
            // Ktoś włączył film, zanim kliknął „Tak”: to polecenie by go przerwało, a zwierzak i tak już idzie.
            Kino if z.seans.co() == Some(media::Co::Film) => return z.powiedz("na_tak"),
            Kino => (Po::Film, 0),
            Domek => (Po::DoDomku, 0),
            WeDwoje(i) => return self.para.popros_od(0, WE_DWOJE[i].1),
            Gry => {
                if !self.zmienione(false, |u| u.oglada_gry = true) {
                    return;
                }
                self.pamiec.nie_pytaj.insert(sekcja.into(), teraz() + 180 * 86400);
                self.zapisz_pamiec();
                return self.p.z.mow(t("Super! Przy następnej grze siadam w rogu. Wyłączysz to w oknie, w „Zachowaniu”."));
            }
            Cisza => {
                if !self.zmienione(false, |u| u.gadanie_min = 10) {
                    return;
                }
                return self.p.z.mow(t("Dobrze, od teraz będzie tu trochę ciszej. Zmienisz to w oknie, w „Zachowaniu”."));
            }
            Chowany => (Po::Zabawa, zabawy::CHOWANY),
            Kubki => (Po::Zabawa, zabawy::KUBKI),
            Obrazek => (Po::Zabawa, zabawy::OBRAZEK),
            Zabawka(i) => (Po::Zabawka, i),
            Jedzenie => (Po::Nakarm, 0),
            Balwan => (Po::Balwan, 0),
            // Ktoś mógł wyłączyć śnieg, gdy pytanie jeszcze wisiało.
            ZabawaWSniegu if !z.zima || !z.ust.sniezy() => return z.powiedz("na_nie"),
            ZabawaWSniegu => {
                // Na kulę musi leżeć dość śniegu; śnieżka jest zawsze.
                if fastrand::bool() && z.tocz_kule() {
                    return z.mow(t("Toczę wielką kulę! Patrz, jak rośnie!"));
                }
                z.sniezka();
                return z.mow(t("Masz śnieżkę! Rzuć nią we mnie, a ja ci oddam."));
            }
            Snieg => (Po::Odsniez, 0),
            Przerwa => (Po::Minutnik, 20),
            Zart => (Po::Zart, 0),
            Ciekawostka => (Po::Ciekawostka, 0),
            Rysunek => (Po::Rysuj, 0),
            Drzemka => (Po::Spij, 0),
            Okno | Wlaczyc(_) | Pozegnanie | Rozmowa(_) => return,
        };
        if matches!(co, Zabawka(_) | Jedzenie | Picie | Balwan | Snieg | Rysunek | Drzemka) {
            z.powiedz("na_tak");
        }
        if co == Przerwa {
            self.pytania.przy_komputerze = 0.0;
        }
        self.wykonaj(false, polecenie, arg);
    }
}

#[cfg(test)]
mod testy {
    use super::*;
    #[test]
    fn kazde_pytanie_i_kazda_odpowiedz_maja_teksty() {
        let sekcje = [Picie, Sztuczka, Prezent, Choinka, Glaskanie, Stan, Kino, Domek, Imie, Ubranko, ZabawaWSniegu].map(|p| p.opis().0);
        let ile = |n: &str| crate::teksty::sekcja(crate::teksty::OGOLNE, n);
        for en in ["pl", "en"] {
            crate::jezyk::ustaw(en);
            for n in sekcje.into_iter().chain(WE_DWOJE.map(|w| w.0)).chain(ROZMOWY.map(|r| r[0])) {
                assert!(ile(n).len() >= 3 && ile(n).iter().all(|t| t.ends_with('?')), "{en} {n}");
            }
            for n in ROZMOWY.iter().flat_map(|r| &r[1..]) {
                assert!(ile(n).len() >= 3, "{en} {n}");
            }
        }
        crate::jezyk::ustaw("pl");
        assert_eq!(WE_DWOJE.map(|w| para::SCENY[w.1]), ["Berek", "Zapasy na niby", "Przytulcie się", "Pogadajcie"]);
    }
}

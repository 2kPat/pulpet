//! Rzeczy domyślnie wyłączone: zwierzak sam o nie pyta, żeby każdy wiedział, że są. Do tego pytanie przy „Zakończ”. Moduł jest częścią `pytania.rs`.
use super::*;

/// Ustawienie, które można włączyć odpowiedzią „Tak”.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum Nowosc {
    Grawitacja,
    PelnyEkran,
    PsociWGrze,
    Przybornik,
    Czyta,
    Rozrabia,
    Woda,
    Oczy,
    Ruch,
    Autostart,
    PadaSnieg,
    #[cfg(feature = "liga")]
    Liga,
    #[cfg(feature = "liga")]
    LigaRadzi,
    #[cfg(feature = "liga")]
    LigaLitery,
    #[cfg(feature = "liga")]
    LigaSklep,
    #[cfg(feature = "liga")]
    LigaSpiewa,
}
use Nowosc::*;
const ZWYKLE: [Nowosc; 11] = [Grawitacja, PelnyEkran, PsociWGrze, Przybornik, Czyta, Rozrabia, Woda, Oczy, Ruch, Autostart, PadaSnieg];
/// Po zgodzie na ligę pyta o każdą z tych rzeczy osobno, w tej kolejności.
#[cfg(feature = "liga")]
const W_LIDZE: [Nowosc; 4] = [LigaRadzi, LigaLitery, LigaSklep, LigaSpiewa];

impl Nowosc {
    /// Sekcja z tekstami i na ile dni „Nie” zamyka temat.
    pub fn opis(self) -> (&'static str, u64) {
        match self {
            Grawitacja => ("pyta_grawitacja", 45),
            PelnyEkran => ("pyta_pelny_ekran", 60),
            PsociWGrze => ("pyta_psoci_w_grze", 60),
            Przybornik => ("pyta_przybornik", 45),
            Czyta => ("pyta_czyta", 60),
            Rozrabia => ("pyta_rozrabia", 45),
            Woda => ("pyta_woda", 60),
            Oczy => ("pyta_oczy", 60),
            Ruch => ("pyta_ruch", 60),
            Autostart => ("pyta_autostart", 60),
            PadaSnieg => ("pyta_wlacz_snieg", 14),
            #[cfg(feature = "liga")]
            Liga => ("pyta_liga", 45),
            #[cfg(feature = "liga")]
            LigaRadzi => ("pyta_liga_radzi", 365),
            #[cfg(feature = "liga")]
            LigaLitery => ("pyta_liga_litery", 365),
            #[cfg(feature = "liga")]
            LigaSklep => ("pyta_liga_sklep", 365),
            #[cfg(feature = "liga")]
            LigaSpiewa => ("pyta_liga_spiewa", 365),
        }
    }
    /// Po ilu sekundach wraca pytanie zostawione bez odpowiedzi. W środku rozmowy o lidze niedługo, bo reszta na nie czeka.
    #[cfg_attr(not(feature = "liga"), allow(unused_variables))]
    pub fn przerwa(self, pominiete: u8, w_rozmowie: bool) -> u64 {
        #[cfg(feature = "liga")]
        if w_rozmowie && W_LIDZE.contains(&self) && pominiete < 5 {
            return [120, 120, 600, 3600, 3600][pominiete as usize];
        }
        if pominiete > 2 { 14 * 86400 } else { 44 * 3600 }
    }
    /// Jest wyłączone i na tym komputerze da się włączyć.
    fn do_wlaczenia(self, u: &Ustawienia) -> bool {
        match self {
            Grawitacja => !u.grawitacja,
            PelnyEkran => !u.na_pelnym_ekranie,
            // Gdy na pełnym ekranie i tak go nie ma, psoty tam nic nie znaczą.
            PsociWGrze => u.na_pelnym_ekranie && !u.psoci_w_grze,
            Przybornik => !u.przybornik,
            Czyta => !u.czyta && crate::czyta::umie(),
            Rozrabia => !u.rozrabia && (u.lapie_kursor || u.rusza_okna || u.rusza_ikony),
            Woda => u.woda_min == 0,
            Oczy => u.oczy_min == 0,
            Ruch => u.ruch_min == 0,
            // Próbna kopia też nie dopisuje się do Windows.
            Autostart => !crate::komputer::proba() && crate::autostart::warto(),
            PadaSnieg => crate::panel::zima() && !u.sniezy(),
            #[cfg(feature = "liga")]
            Liga => !u.liga_oglada,
            #[cfg(feature = "liga")]
            LigaRadzi => true,
            #[cfg(feature = "liga")]
            LigaLitery => u.liga_radzi,
            #[cfg(feature = "liga")]
            LigaSklep => u.liga_radzi && !u.liga_sklep,
            #[cfg(feature = "liga")]
            LigaSpiewa => u.slucha && u.napisy && u.slowa,
        }
    }
    /// Ktoś włączył to tymczasem w oknie, więc pytanie byłoby spóźnione, a „Nie” by to zgasiło.
    #[cfg(feature = "liga")]
    fn juz_dziala(self, u: &Ustawienia) -> bool {
        match self {
            LigaRadzi => u.liga_radzi,
            LigaLitery => u.liga_litery,
            LigaSklep => u.liga_sklep,
            LigaSpiewa => u.liga_spiewa,
            _ => false,
        }
    }
    fn ustaw(self, u: &mut Ustawienia, tak: bool) {
        match self {
            Grawitacja => u.grawitacja = tak,
            PelnyEkran => u.na_pelnym_ekranie = tak,
            PsociWGrze => u.psoci_w_grze = tak,
            Przybornik => u.przybornik = tak,
            Czyta => u.czyta = tak,
            Rozrabia => u.rozrabia = tak,
            Woda => u.woda_min = 60 * tak as u32,
            Oczy => u.oczy_min = 20 * tak as u32,
            Ruch => u.ruch_min = 45 * tak as u32,
            Autostart => {}
            PadaSnieg => {
                u.snieg = tak;
                if tak && u.gestosc_opadu() == 0.0 {
                    u.opad = Ustawienia::default().opad;
                }
            }
            #[cfg(feature = "liga")]
            Liga => {
                u.liga_oglada = tak;
                // O to zaraz spyta osobno; do tego czasu nic nie działa bez zgody.
                if tak {
                    (u.liga_radzi, u.liga_litery, u.liga_sklep) = (false, false, false);
                    // Bez słów piosenek o śpiewanie nie spyta, więc go nie gasi.
                    u.liga_spiewa &= !LigaSpiewa.do_wlaczenia(u);
                }
            }
            #[cfg(feature = "liga")]
            LigaRadzi => u.liga_radzi = tak,
            #[cfg(feature = "liga")]
            LigaLitery => u.liga_litery = tak,
            #[cfg(feature = "liga")]
            LigaSklep => u.liga_sklep = tak,
            #[cfg(feature = "liga")]
            LigaSpiewa => u.liga_spiewa = tak,
        }
    }
    /// Co mówi po „Tak”: że działa i gdzie to wyłączyć.
    fn po_zgodzie(self) -> &'static str {
        match self {
            Grawitacja => "Włączone! Teraz wszystko spada, ja też. Wyłączysz to w oknie, w „Zachowaniu”.",
            Przybornik => "Proszę bardzo, przybornik już leży na ekranie! Schowasz go w oknie, w „Zabawach”.",
            Czyta => "Super! Czytam tylko na tym komputerze i niczego nie zapisuję. Wyłączysz to w oknie, w „Zachowaniu”.",
            Woda => "Dobrze, przypomnę co godzinę. Zmienisz to w oknie, w „Pomocniku”.",
            Oczy => "Dobrze, przypomnę co 20 minut. Zmienisz to w oknie, w „Pomocniku”.",
            Ruch => "Dobrze, przypomnę co 45 minut. Zmienisz to w oknie, w „Pomocniku”.",
            Autostart => "Załatwione! Od teraz witam cię po każdym włączeniu komputera. Zmienisz to w oknie, w „Zachowaniu”.",
            PadaSnieg => "Hurra, pada! Ile ma sypać, ustawisz w oknie, w „Zachowaniu”.",
            #[cfg(feature = "liga")]
            Liga | LigaRadzi | LigaLitery | LigaSklep | LigaSpiewa => "Zrobione! Wyłączysz to w oknie, w „Pomocniku”.",
            _ => "Zrobione! Wyłączysz to w oknie, w „Zachowaniu”.",
        }
    }
}

/// Próbna kopia nie czeka minutami.
pub(super) fn minuty(n: u32) -> f32 {
    n as f32 * if crate::komputer::proba() { 1.0 } else { 60.0 }
}

pub(in super::super) struct Nowosci {
    /// Sekundy do następnej propozycji.
    za: f32,
    /// Sekundy do sprawdzenia, czy otwarty jest program ligi, i ostatni wynik.
    #[cfg(feature = "liga")]
    liga: (f32, bool),
    /// Tyle sekund drugie „Zakończ” znaczy „tak”.
    zegna: f32,
    /// Kiedy padło pytanie o koniec. Krok aplikacji jest co kilka sekund, więc dwukliku nim nie zmierzy.
    spytal: Option<std::time::Instant>,
    /// Po „Tak” mówi jeszcze „pa” i za tyle sekund kończy.
    koniec: Option<f32>,
}
impl Default for Nowosci {
    fn default() -> Self {
        Nowosci {
            za: minuty(8 + fastrand::u32(..5)),
            #[cfg(feature = "liga")]
            liga: (0.0, false),
            zegna: 0.0,
            spytal: None,
            koniec: None,
        }
    }
}

impl Nowosci {
    pub fn krok(&mut self, dt: f32) {
        self.za -= dt;
    }
    pub fn konczy(&self) -> bool {
        self.koniec.is_some()
    }
}
impl App {
    /// Przed wszystkimi warunkami: pożegnanie nie może utknąć.
    pub(super) fn krok_pozegnania(&mut self, dt: f32) {
        self.nowosci.zegna -= dt;
        if let Some(t) = &mut self.nowosci.koniec {
            *t -= dt;
            if *t <= 0.0 {
                self.wykonaj(false, Polecenie::Zakoncz, 0);
            }
        }
    }
    /// Pyta, czy to na pewno koniec. `false` = nie ma o co albo jak pytać, więc kończy od razu.
    pub(in super::super) fn pozegnaj(&mut self) -> bool {
        // Dwuklik to jedno „Zakończ”, a nie zgoda.
        if self.nowosci.spytal.is_some_and(|t| t.elapsed().as_millis() < 700) && matches!(self.pytania.teraz, Some((Pozegnanie, _))) {
            return true;
        }
        let z = &self.p.z;
        if self.nowosci.zegna > 0.0 || self.nowosci.koniec.is_some() || z.ust.ukryty || self.pelny_ekran || z.trzymany() || z.przybywa() || self.przekazany() || self.rysuje() || self.pomoc.is_some() {
            return false;
        }
        // Przy dwóch zwierzakach musi być jasne, że znikają oba.
        let tekst = if self.drugi.is_some() { self.p.z.ogolne("pozegnanie_dwoje", "") } else { self.p.z.wypowiedz("pozegnanie").into() };
        if tekst.is_empty() {
            return false;
        }
        self.nowosci.zegna = 120.0;
        self.nowosci.spytal = Some(std::time::Instant::now());
        self.pytania.teraz = Some((Pozegnanie, self.p.z.zapytaj(tekst)));
        true
    }
    /// Ktoś kliknął „Zakończ” i odszedł: mówi, że został, a następne „Zakończ” kończy już bez pytania.
    pub(super) fn zostaje_bez_odpowiedzi(&mut self) {
        if self.nowosci.zegna > 0.0 && self.nowosci.koniec.is_none() {
            self.nowosci.zegna = 120.0;
            let t = self.p.z.ogolne("pozegnanie_cisza", "");
            self.p.z.mow(t);
        }
    }
    pub(super) fn odpowiedz_na_pozegnanie(&mut self, tak: bool) {
        let z = &mut self.p.z;
        if tak {
            z.odruch();
            let t = z.wypowiedz("papa");
            z.mow_teraz(t.into());
            self.nowosci.koniec = Some(2.2);
        } else {
            self.nowosci.zegna = 0.0;
            z.odpowiedziano(true);
            z.powiedz("zostaje");
        }
    }
    /// Program ligi jest otwarty, a mecz nie trwa.
    #[cfg(feature = "liga")]
    fn przy_lidze(&mut self, dt: f32) -> bool {
        let (za, jest) = &mut self.nowosci.liga;
        *za -= dt;
        if *za <= 0.0 {
            (*za, *jest) = (5.0, crate::liga::w_poczekalni());
        }
        *jest
    }
    /// Następne pytanie o ligę, gdy otwarty jest jej program.
    #[cfg(feature = "liga")]
    pub(super) fn o_lige(&mut self, dt: f32) -> Option<Pyta> {
        let czas = teraz();
        if self.przy_lidze(dt) {
            let u = &self.p.z.ust;
            self.pamiec.po_kolei.retain(|k| !W_LIDZE.into_iter().any(|n| n.opis().0 == k && n.juz_dziala(u)));
            let wolno = |n: &Nowosc| self.pamiec.nie_pytaj.get(n.opis().0).is_none_or(|k| *k <= czas);
            let co = if !u.liga_oglada {
                Some(Liga)
            } else if let Some(p) = self.pamiec.po_kolei.first() {
                W_LIDZE.into_iter().find(|n| n.opis().0 == p)
            } else {
                // Kto włączył ligę w oknie, mógł nie zauważyć list w sklepie.
                Some(LigaSklep).filter(|n| n.do_wlaczenia(u))
            };
            if let Some(n) = co.filter(wolno) {
                return Some(Wlaczyc(n));
            }
        }
        None
    }
    /// O co zapytać teraz z rzeczy, które ktoś ma wyłączone.
    pub(super) fn nowosc(&mut self) -> Option<Pyta> {
        let czas = teraz();
        if self.nowosci.za > 0.0 {
            return None;
        }
        self.nowosci.za = minuty(12 + fastrand::u32(..9));
        let u = &self.p.z.ust;
        let mut v: Vec<Pyta> = ZWYKLE.into_iter().filter(|n| n.do_wlaczenia(u)).map(Wlaczyc).collect();
        v.extend(u.drugi.is_none().then_some(Kolega));
        v.retain(|p| self.pamiec.nie_pytaj.get(p.opis().0).is_none_or(|k| *k <= czas));
        fastrand::choice(v)
    }
    pub(in super::super) fn nie_wlaczaj_sniegu(&mut self) {
        let (sekcja, dni) = PadaSnieg.opis();
        let k = self.pamiec.nie_pytaj.entry(sekcja.into()).or_default();
        *k = (*k).max(teraz() + dni * 86400);
    }
    /// Pytanie dopiero co padło, więc następna propozycja nie może wyskoczyć zaraz po nim.
    pub(super) fn odsun_nowosci(&mut self) {
        self.nowosci.za = self.nowosci.za.max(minuty(8));
    }
    pub(super) fn odpowiedz_na_nowosc(&mut self, n: Nowosc, tak: bool) {
        let (sekcja, dni) = n.opis();
        #[cfg(feature = "liga")]
        let zapis = tak || W_LIDZE.contains(&n);
        #[cfg(not(feature = "liga"))]
        let zapis = tak;
        // Gdy się nie udało, mówi o tym i kiedyś spyta znowu.
        if n == Autostart && tak {
            if let Err(e) = crate::autostart::ustaw(true) {
                return self.p.z.mow(tf("Windows nie pozwolił tego zmienić: {1}", &[&e.message()]));
            }
        } else if zapis && !self.zmienione(false, |u| n.ustaw(u, tak)) {
            return;
        }
        // Kto po zgodzie sam to potem wyłączy, nie chce, żeby go znowu namawiać.
        self.pamiec.nie_pytaj.insert(sekcja.into(), teraz() + if tak { 180 } else { dni } * 86400);
        #[cfg(feature = "liga")]
        if n == Liga && tak {
            let u = &self.p.z.ust;
            let kolejka: Vec<Nowosc> = W_LIDZE.into_iter().filter(|n| *n != LigaSpiewa || n.do_wlaczenia(u)).collect();
            for k in &kolejka {
                self.pamiec.nie_pytaj.remove(k.opis().0);
                self.pamiec.pominiete.remove(k.opis().0);
            }
            self.pamiec.po_kolei = kolejka.iter().map(|k| k.opis().0.into()).collect();
            self.p.z.odpowiedziano(true);
            // Od razu, bo mecz może zacząć się w połowie pytań.
            let t = self.p.z.ogolne("liga_borderless", "");
            self.p.z.mow(t);
            return self.zapisz_pamiec();
        }
        #[cfg(feature = "liga")]
        if W_LIDZE.contains(&n) {
            let bylo = self.pamiec.po_kolei.len();
            // Kto nie chce rad, nie potrzebuje też ocen kart ani list w sklepie.
            self.pamiec.po_kolei.retain(|k| k != sekcja && (tak || n != LigaRadzi || k == LigaSpiewa.opis().0));
            let z = &mut self.p.z;
            z.odpowiedziano(true);
            // Dopóki ma następne pytanie, nie zagaduje między nimi.
            if bylo > 0 && self.pamiec.po_kolei.is_empty() {
                let t = z.ogolne("liga_koniec", "");
                z.mow(t);
            } else if bylo == 0 {
                z.mow(t(if tak { n.po_zgodzie() } else { "Dobrze, bez list. Jakby co, włączysz je w oknie, w „Pomocniku”." }));
            }
            return self.zapisz_pamiec();
        }
        self.p.z.odpowiedziano(tak);
        if !tak {
            // Przy pierwszej odmowie mówi, jak się takich pytań pozbyć.
            if self.pamiec.nie_pytaj.insert("jak_wylaczyc_pytania".into(), u64::MAX).is_none() {
                self.p.z.mow(t("Dobrze! A jeśli nie chcesz takich pytań, wyłączysz je w oknie, w „Zachowaniu”."));
            } else {
                self.p.z.powiedz("na_nie");
            }
            return self.zapisz_pamiec();
        }
        self.p.z.mow(t(n.po_zgodzie()));
        self.zapisz_pamiec();
    }
}

#[cfg(test)]
mod testy {
    use super::*;
    #[test]
    fn kazda_propozycja_ma_teksty_i_dziala() {
        #[cfg(not(feature = "liga"))]
        let v = ZWYKLE;
        #[cfg(feature = "liga")]
        let v = ZWYKLE.into_iter().chain(W_LIDZE).chain([Liga]);
        for n in v {
            for en in [false, true] {
                crate::jezyk::ustaw(if en { "en" } else { "pl" });
                let t = crate::teksty::sekcja(crate::teksty::OGOLNE, n.opis().0);
                assert!(t.len() >= 2 && t.iter().all(|t| t.contains('?')), "{n:?} {t:?}");
                assert_eq!(super::t(n.po_zgodzie()) != n.po_zgodzie(), en, "{n:?}");
            }
            let mut u = Ustawienia { na_pelnym_ekranie: n == PsociWGrze, ..Default::default() };
            if matches!(n, Grawitacja | PelnyEkran | PsociWGrze | Przybornik | Rozrabia | Woda | Oczy | Ruch) {
                assert!(n.do_wlaczenia(&u), "{n:?}");
                n.ustaw(&mut u, true);
                assert!(!n.do_wlaczenia(&u), "{n:?}");
                n.ustaw(&mut u, false);
                assert!(n.do_wlaczenia(&u), "{n:?}");
            }
        }
        // Obojętnie, jak ktoś wyłączył śnieg: zgoda ma go naprawdę włączyć, a suwaka nie ruszać bez potrzeby.
        for (snieg, opad, po) in [(false, 3, 3), (true, 0, 2), (false, 0, 2)] {
            let mut u = Ustawienia { snieg, opad, ..Default::default() };
            assert!(!u.sniezy());
            PadaSnieg.ustaw(&mut u, true);
            assert!(u.sniezy() && u.opad == po);
        }
        crate::jezyk::ustaw("pl");
    }
}

#[cfg(all(test, feature = "liga"))]
mod testy_ligi {
    use super::*;
    #[test]
    fn zgoda_na_lige_nie_wlacza_reszty() {
        let mut u = Ustawienia { liga_oglada: false, slowa: false, ..Default::default() };
        Liga.ustaw(&mut u, true);
        assert!(u.liga_oglada && !u.liga_radzi && !u.liga_litery && !u.liga_sklep);
        assert!(u.liga_spiewa, "o śpiewanie nie spyta, więc go nie gasi");
        (u.slowa, u.slucha, u.napisy) = (true, true, true);
        Liga.ustaw(&mut u, true);
        assert!(!u.liga_spiewa);
        // Przeoczone pytanie wraca po chwili, bo następne czekają za nim.
        assert!(W_LIDZE.iter().all(|n| n.przerwa(1, true) <= 120 && n.przerwa(9, true) > 86400 && n.przerwa(1, false) > 86400) && Liga.przerwa(1, true) > 86400);
        LigaRadzi.ustaw(&mut u, true);
        assert!(LigaRadzi.juz_dziala(&u) && !LigaLitery.juz_dziala(&u));
    }
}

//! Kibic: podczas meczu siada w lewym dolnym rogu gry z popcornem i mówi to, co przyniesie `liga.rs`.
//! Kliknięty odpowiada, co by teraz kupił; dymek, popcorn i wszystko poza samym zwierzakiem przepuszcza kliknięcia do gry.
//! To osobny silnik z pustym światem: nie umie ruszyć myszą ani oknem.
use super::*;
use crate::{
    dymek::{self, Karta, Przedmiot},
    liga::{self, Lista, Teraz, Wiesc, Wybor, karty::Znaczek, rady::{self, Droga, Pozycja, Rada}, tekst},
    silnik::{Ikona, Okno},
};

/// Niczego nie widzi i niczego nie dotyka.
struct Nic;
impl Swiat for Nic {
    fn okna(&mut self) -> Vec<Okno> {
        vec![]
    }
    fn ustaw_okno(&mut self, _: isize, _: f32, _: f32) {}
    fn minimalizuj(&mut self, _: isize) {}
    fn ikony(&mut self) -> Vec<Ikona> {
        vec![]
    }
    fn ustaw_ikone(&mut self, _: usize, _: P) {}
    fn ustaw_kursor(&mut self, _: P) {}
}

/// Litera leżąca na karcie.
struct Naklejka {
    co: Znaczek,
    o: Okienko,
    /// Sekundy od pojawienia; ujemne = jeszcze czeka na swoją kolej.
    wiek: f32,
    gotowa: bool,
}
/// Tyle trwa wyskoczenie litery.
const WYSKOK: f32 = 0.24;

pub(super) struct Widz {
    kto: Vec<Zwierz>,
    okno: isize,
    ekran: Prostokat,
    psoci: bool,
    /// Ekran ładowania: opowiada, dopóki gra się nie zacznie.
    laduje: bool,
    do_ciekawostki: f32,
    do_kibicowania: f32,
    do_psoty: f32,
    od_pochwaly: f32,
    /// Wisi wybór kart: dymek z radą czeka razem z nimi, a reszta zdań aż do końca wyboru.
    karty: Option<Wybor>,
    litery: Vec<Naklejka>,
    /// Leci piosenka, której słowa pokazuje. Wtedy odzywa się tylko z radą i przy wielkich chwilach, a resztę wyraża ruchem.
    spiewa: bool,
    /// Lista zakupów na ekran ładowania; zostaje po nim, żeby planu nie mówić drugi raz.
    lista: Option<Lista>,
    /// Plan na mecz i ile już czeka; zaraz po starcie wyskakują karty i ucięłyby go w połowie.
    plan: Option<(String, f32)>,
    /// Postać, której należy się rada, i ile ta rada już czeka.
    rada: Option<(String, f32)>,
    /// Kiedy ostatnio padła rada i dla kogo.
    po_radzie: Option<(String, f32)>,
    /// Dymek z drogami do wyboru: czyj, jego numer i dokąd prowadzi każda karta (lista i cel).
    wybor: Option<(usize, u32, Vec<(Option<usize>, u32)>)>,
    /// Która z list na ekranie ładowania jest wybrana, także po zamknięciu dymka.
    wybrana_lista: usize,
    /// Wybór drogi pokazuje sam tylko raz na mecz; potem radzi jeden przedmiot, a drogi są po kliknięciu.
    pytal: bool,
    /// Przedmiot, przy którym powód już padł.
    ostatni_powod: u32,
    /// Mecz się skończył: czy wygraną.
    wynik: Option<bool>,
}

/// Czy zaraz pod okienkiem zwierzaka leży w tym punkcie gra, a nie np. przeglądarka po Alt+Tab.
unsafe fn pod_spodem(okienko: HWND, gra: HWND, p: POINT) -> bool {
    let (mut o, mut r) = (okienko, RECT::default());
    unsafe {
        // Limit, bo inne okna mogą w trakcie zmieniać kolejność.
        for _ in 0..1000 {
            let Ok(n) = GetWindow(o, GW_HWNDNEXT) else { break };
            o = n;
            // Przezroczyste nakładki innych programów, np. Discorda, niczego nie zasłaniają.
            let (styl, nakladka) = (GetWindowLongPtrW(n, GWL_EXSTYLE) as u32, WS_EX_LAYERED.0 | WS_EX_TOPMOST.0);
            let lapie = IsWindowVisible(n).as_bool() && styl & (WS_EX_TRANSPARENT.0 | WS_EX_NOACTIVATE.0) == 0 && styl & nakladka != nakladka;
            if lapie && GetWindowRect(n, &mut r).is_ok() && (r.left..r.right).contains(&p.x) && (r.top..r.bottom).contains(&p.y) && pulpit::cudze_i_widoczne(n) {
                return n == gra;
            }
        }
    }
    false
}
/// Obszar gry na ekranie; `None`, gdy jest schowana albo zasłonięta w rogu, w którym siedzi zwierzak.
/// `moje` = okienka zwierzaka z tego rogu: klikalny dymek leży nad grą, ale jej nie zasłania.
fn gdzie(okno: isize, moje: impl Fn(HWND) -> bool) -> Option<Prostokat> {
    let h = HWND(okno as *mut c_void);
    unsafe {
        let (mut r, mut p) = (RECT::default(), POINT::default());
        if okno == 0 || IsIconic(h).as_bool() || GetClientRect(h, &mut r).is_err() || !ClientToScreen(h, &mut p).as_bool() || r.right < 400 || r.bottom < 300 {
            return None;
        }
        // Nad głową zwierzaka, bo niżej zasłaniałby grę on sam.
        let punkt = POINT { x: p.x + 60, y: p.y + r.bottom - (300.0 * dpi_w((p.x as f32 + 10.0, p.y as f32 + 10.0))).min(r.bottom as f32 / 2.0) as i32 };
        let rog = WindowFromPoint(punkt);
        (GetForegroundWindow() == h || rog == h || moje(rog) && pod_spodem(rog, h, punkt)).then_some(Prostokat { x0: p.x as f32, y0: p.y as f32, x1: (p.x + r.right) as f32, y1: (p.y + r.bottom) as f32 })
    }
}

impl App {
    pub(super) fn w_meczu(&self) -> bool {
        self.widz.is_some()
    }
    pub(super) fn tempo_widza(&self) -> Option<f32> {
        self.widz.as_ref().map(Widz::tempo)
    }
    pub(super) fn krok_ligi(&mut self, dt: f32, zagladaj: bool) {
        let u = &self.p.z.ust;
        let oglada = u.liga_oglada && !u.ukryty && !u.cisza;
        liga::ustaw(oglada, oglada && u.liga_radzi, oglada && u.liga_radzi && u.liga_sklep);
        let liga::Chwila { okno, laduje, karty, mut litery, lista, wiesci, .. } = liga::nowiny();
        if !u.liga_litery {
            litery.clear();
        }
        // Lista kliknięta w poczekalni przechodzi do meczu, nawet gdy nikt nie patrzy na ekran ładowania.
        if okno != 0 && let Some(l) = &lista && let Some((listy, nr)) = self.z_poczekalni.take().filter(|z| z.0 == l.listy) {
            liga::wybierz_droge((Some(nr), listy[nr].rzeczy[0].nr));
            self.wybrana_lista = (okno, nr);
            if let Some(w) = &mut self.widz {
                w.wybrana_lista = nr;
            }
        }
        if zagladaj || okno == 0 {
            let moje = |h| self.widz.as_ref().is_some_and(|w| w.okienka().any(|o| o.h == h));
            let ekran = gdzie(okno, moje).filter(|_| oglada);
            let ten_sam = |w: &Widz| ekran.is_some_and(|e| w.okno == okno && (e.x0, e.y0, e.x1, e.y1) == (w.ekran.x0, w.ekran.y0, w.ekran.x1, w.ekran.y1));
            if self.widz.as_ref().is_some_and(|w| !ten_sam(w)) {
                self.oddaj_widza();
            }
            if let (None, Some(e)) = (&self.widz, ekran) {
                self.widz = Widz::nowy(&self.p.z, okno, e);
                // Po powrocie do tej samej gry ramka stoi tam, gdzie ją zostawił gracz.
                if let Some(w) = self.widz.as_mut().filter(|_| self.wybrana_lista.0 == okno) {
                    w.wybrana_lista = self.wybrana_lista.1;
                }
                if let Some(w) = &mut self.widz {
                    w.pytal = self.pytal == okno;
                }
                self.pelny_ekran = self.widz.is_some();
                self.p.z.przestan();
                if let Some(d) = &mut self.drugi {
                    d.z.przestan();
                }
            }
        }
        match &mut self.widz {
            Some(w) => {
                w.chwila(laduje, karty, lista);
                w.poloz_litery(litery);
                for n in wiesci {
                    w.nowina(n);
                }
                w.krok(dt);
            }
            None => {
                for n in wiesci {
                    self.na_pulpicie(n);
                }
                self.lista_na_pulpicie(okno, lista);
            }
        }
    }
    pub(super) fn spiewa_w_meczu(&self) -> bool {
        let u = &self.p.z.ust;
        self.widz.is_some() && u.liga_spiewa && u.slucha && u.napisy && u.slowa
    }
    /// Piosenka dla zwierzaka w rogu gry; `false` = nie ma go tam i słowa są dla tych na pulpicie.
    pub(super) fn slowa_w_meczu(&mut self, gra: &Option<media::Gra>, rytm: Option<media::Rytm>) -> bool {
        let spiewa = self.spiewa_w_meczu();
        // Po aktualizacji najpierw mówi, że będzie pytać o słowa, a dopiero potem pyta.
        let wolno = self.pamiec.wersja == aktualizacje::WERSJA;
        let film = media::domysl().filter(|g| spiewa && wolno && !self.p.z.odprawiony(&g.tytul));
        let Some(w) = &mut self.widz else { return false };
        w.muzyka(gra.as_ref().filter(|g| spiewa && g.co == media::Co::Muzyka), film, rytm, wolno);
        true
    }
    /// Kliknięto zwierzaka w rogu gry.
    pub(super) fn klik_widza(&mut self, h: HWND, lewy: bool) -> bool {
        self.widz.as_mut().is_some_and(|w| w.klik(h, lewy))
    }
    /// Kliknięto listę w poczekalni. Obok list dymek zamyka się jak zwykle.
    pub(super) fn klik_listy(&mut self, h: HWND) -> bool {
        let p = &mut self.p;
        let (Some((l, nr)), Some(d)) = (&self.lista, p.z.dymek.as_mut().filter(|_| h == p.dym.h)) else { return false };
        let Some(k) = d.karta.as_mut().filter(|k| d.nr == *nr && k.listy.len() > 1) else { return false };
        let Some(i) = p.dym.ktora(p.dpi, k) else { return false };
        k.wybrana = i;
        k.tekst = wybrane(k);
        self.z_poczekalni = Some((l.listy.clone(), i));
        p.dym_obraz = None;
        true
    }
    /// Mecz się skończył albo zmieniły się ustawienia; wraca zwykły zwierzak.
    pub(super) fn oddaj_widza(&mut self) {
        if let Some(mut w) = self.widz.take() {
            // Pamięta, co już opowiedział.
            self.p.z.worki = std::mem::take(&mut w.kto[0].z.worki);
            self.wybrana_lista = (w.okno, w.wybrana_lista);
            if w.pytal {
                self.pytal = w.okno;
            }
            self.pelny_ekran = false;
            // Ekran końcowy szybko znika, więc na pulpicie dodaje jeszcze słowo.
            if let Some(wygrana) = w.wynik {
                self.na_pulpicie(Wiesc::Koniec(wygrana));
            }
        }
    }
    /// W poczekalni lista wisi nad zwierzakiem, dopóki trwa wybór postaci; kliknięta znika.
    fn lista_na_pulpicie(&mut self, okno: isize, lista: Option<Lista>) {
        // Pytanie i „Przewietrz komputer” mają pierwszeństwo; lista pokaże się zaraz po nich.
        if self.pelny_ekran || self.pomoc.is_some() || self.p.z.dymek.as_ref().is_some_and(|d| d.czeka()) || lista.as_ref() == self.lista.as_ref().map(|l| &l.0) {
            return;
        }
        let z = &mut self.p.z;
        // Zamknięta kliknięciem nie wraca tylko po to, żeby dopisać zdanie o sklepie.
        if let (Some(l), Some((stara, nr))) = (&lista, &mut self.lista) && (&l.postac, &l.listy) == (&stara.postac, &stara.listy) && z.dymek.as_ref().is_none_or(|d| d.nr != *nr) {
            stara.clone_from(l);
            return;
        }
        let mut wstep = None;
        if let Some((stara, nr)) = self.lista.take() && let Some(d) = z.dymek.as_mut().filter(|d| d.nr == nr) {
            // Ta sama lista z dopiskiem o sklepie nie zaczyna się od nowego zdania.
            wstep = d.tekst.lines().next().filter(|_| lista.as_ref().is_some_and(|l| l.postac == stara.postac)).map(String::from);
            if lista.is_some() {
                // Ważny dymek wróciłby z kolejki po nowym, czyli ze starą listą.
                z.dymek = None;
            } else {
                d.zostalo = d.zostalo.min(0.2);
            }
        }
        if let Some(l) = lista {
            let t = lista_zakupow(z, &l);
            // Inne listy, czyli inna postać albo mapa, to wybór od nowa.
            let wybrana = match &self.z_poczekalni {
                Some((listy, nr)) if *listy == l.listy => Some(*nr),
                _ => Some(self.wybrana_lista.1).filter(|nr| okno != 0 && self.wybrana_lista.0 == okno && *nr > 0),
            };
            let t = wstep.map_or(t.clone(), |w| format!("{w}{}", t.find('\n').map_or("", |i| &t[i..])));
            let mut karta = do_wyboru(karta_listy(&t, &l), wybrana.unwrap_or(0));
            if let Some(k) = karta.as_mut().filter(|k| wybrana.is_some() && !k.listy.is_empty()) {
                k.tekst = wybrane(k);
            }
            self.lista = Some((l, z.pokaz_dlugo(t, 90.0)));
            if let Some(d) = &mut z.dymek {
                d.karta = karta;
            }
        }
    }
    /// Przed meczem i po nim odzywa się zwykły zwierzak na pulpicie.
    fn na_pulpicie(&mut self, n: Wiesc) {
        if self.pelny_ekran {
            return;
        }
        let z = &mut self.p.z;
        let id = z.g.id;
        match n {
            Wiesc::Klient => {
                let t = tekst(z, id, "klient");
                z.mow(t);
            }
            Wiesc::Konto { poziom, ranga, wysoka } => {
                let t = tekst(z, id, "poziom").replace("{poziom}", &poziom.to_string());
                z.mow(t);
                let sekcja = match (&ranga, wysoka) {
                    (None, _) => "bez_rangi",
                    (_, true) => "ranga_wysoka",
                    _ => "ranga",
                };
                let t = tekst(z, id, sekcja).replace("{ranga}", &ranga.unwrap_or_default());
                z.mow(t);
            }
            Wiesc::Koniec(wygrana) => {
                let t = tekst(z, id, if wygrana { "wygrana" } else { "przegrana" });
                z.mow(t);
            }
            _ => {}
        }
    }
}

impl Widz {
    fn nowy(z: &Silnik, okno: isize, ekran: Prostokat) -> Option<Self> {
        let dpi = dpi_w((ekran.x0 + 10.0, ekran.y1 - 10.0));
        let wyglad = [Some(z.ust.clone()), z.ust.dla_drugiego()];
        let mut kto = vec![];
        for mut u in wyglad.into_iter().flatten() {
            (u.lapie_kursor, u.rusza_okna, u.rusza_ikony, u.sztuczki, u.obrazki, u.ciekawostki, u.zarty) = (false, false, false, false, false, false, false);
            (u.emocje, u.slucha, u.oglada, u.napisy, u.slowa, u.domek, u.snieg, u.dzwieki) = (false, false, true, false, false, false, false, false);
            (u.gadanie_min, u.rozmiar, u.grawitacja) = (0, u.rozmiar.min(120), false);
            let nr = kto.len();
            // Wbiega zza lewej krawędzi i siada w rogu; drugi obok pierwszego.
            let mut s = Silnik::nowy(u, z.worki.clone(), dpi, (ekran.x0 + 10.0, ekran.y1 - 2.0), (ekran.x0, ekran.y1));
            (s.seans.bez_uwag, s.seans.podspiewuje) = (true, true);
            s.ogladaj_tutaj(miejsce(&ekran, nr, s.s));
            let mut zw = Zwierz::nowy(s, w!("ZwierzakDodatek"), dpi).ok()?;
            zw.na_wylot();
            kto.push(zw);
        }
        Some(Widz {
            kto,
            okno,
            ekran,
            psoci: z.ust.psoci_w_grze,
            laduje: false,
            do_ciekawostki: 0.0,
            do_kibicowania: los(90.0, 180.0),
            do_psoty: los(240.0, 420.0),
            od_pochwaly: 99.0,
            karty: None,
            litery: vec![],
            spiewa: false,
            lista: None,
            plan: None,
            rada: None,
            po_radzie: None,
            wybor: None,
            wybrana_lista: 0,
            pytal: false,
            ostatni_powod: 0,
            wynik: None,
        })
    }
    /// Klatka co tyle sekund: gdy siedzi spokojnie, rzadziej, bo procesor jest potrzebny grze.
    pub fn tempo(&self) -> f32 {
        if self.litery.iter().any(|l| !l.gotowa) {
            return 0.02;
        }
        let t = self.kto.iter().map(|k| k.z.tempo_klatek).fold(1.0, f32::min);
        // W rytm piosenki kiwa się płynnie.
        if t >= 0.05 && !self.spiewa && self.kto.iter().all(|k| k.z.dymek.as_ref().is_none_or(|d| d.wiek > 0.3 && d.zostalo > 0.3)) { 0.1 } else { 0.05 }
    }
    pub fn okienka(&self) -> impl Iterator<Item = &Okienko> {
        self.kto.iter().flat_map(|k| [Some(&k.zw), k.ob.as_ref(), Some(&k.rz), Some(&k.dym)].into_iter().flatten()).chain(self.litery.iter().map(|l| &l.o))
    }
    fn poloz_litery(&mut self, nowe: Vec<Znaczek>) {
        self.litery.retain(|l| nowe.iter().any(|n| n.gdzie == l.co.gdzie && n.litera.is_some()));
        for n in nowe {
            let kolej = self.litery.len() as f32;
            match self.litery.iter_mut().find(|l| l.co.gdzie == n.gdzie) {
                Some(l) if l.co == n => {}
                Some(l) => {
                    // Wymieniona karta: nowa litera wyskakuje od nowa.
                    l.wiek = if l.co.litera == n.litera { l.wiek } else { 0.0 };
                    (l.co, l.gotowa) = (n, false);
                }
                None => if let Some(o) = Okienko::nowe(w!("ZwierzakDodatek"), w!("Litera")).ok().filter(|_| n.litera.is_some()) {
                    o.na_wylot(true);
                    // Wchodzą po kolei, od lewej.
                    self.litery.push(Naklejka { co: n, o, wiek: -0.07 * kolej, gotowa: false });
                }
            }
        }
    }
    fn krok_liter(&mut self, dt: f32) {
        for l in self.litery.iter_mut().filter(|l| !l.gotowa) {
            // Pierwsza klatka po długiej przerwie nie może zjeść całego ruchu.
            l.wiek += dt.min(0.04);
            l.gotowa = l.wiek >= WYSKOK;
            if let Some(litera) = l.co.litera.filter(|_| l.wiek > 0.0) {
                let t = (l.wiek / WYSKOK).min(1.0) - 1.0;
                // Rośnie trochę ponad miarę i wraca.
                let pm = dymek::litera(litera, l.co.promien, 1.0 + 2.4 * t * t * t + 1.4 * t * t, l.co.ramka);
                l.o.pokaz(&pm, l.co.x - pm.width() as f32 / 2.0, l.co.y - pm.height() as f32 / 2.0, 1.0);
            }
        }
    }
    /// Słowa ustępują każdej odzywce i wracają, gdy zwierzak skończy mówić.
    fn muzyka(&mut self, gra: Option<&media::Gra>, film: Option<media::Gra>, rytm: Option<media::Rytm>, wolno: bool) {
        // Rytm miesza się z odgłosami gry, więc o tym, czy to piosenka, decyduje jej źródło.
        let slowa = crate::slowa::dla_filmu(gra.filter(|_| wolno).map(|g| (g, media::z_youtube() || media::piosenka())), film);
        self.spiewa = gra.is_some() && slowa.0.is_some();
        let cicho = self.cicho();
        let razem = self.kto.len() > 1 && self.kto.iter().all(|k| k.z.moze_spiewac());
        for (nr, k) in self.kto.iter_mut().enumerate() {
            let s = &mut k.z.seans;
            (s.gra, s.rytm, s.glos) = (gra.cloned(), rytm, razem.then_some(nr));
            (s.slowa, s.sekunda) = if cicho { slowa.clone() } else { (None, None) };
        }
    }

    fn sekcja(&mut self, nr: usize, sekcja: &str) -> String {
        let z = &mut self.kto[nr].z;
        tekst(z, z.g.id, sekcja)
    }
    /// Mówi jeden naraz; drugi milknie.
    fn mow(&mut self, nr: usize, t: String, nastroj: Option<bool>) {
        for (i, k) in self.kto.iter_mut().enumerate() {
            if i == nr {
                k.z.mow_teraz(t.clone());
            } else {
                k.z.dymek = None;
            }
            if i == nr || nastroj.is_some() {
                k.z.kibicuj(nastroj);
            }
        }
        self.do_kibicowania = los(120.0, 240.0);
    }
    fn reakcja(&mut self, sekcja: &str, dobrze: bool) {
        // Rada przy kartach jest ważniejsza niż okrzyk.
        if self.karty.is_some() {
            return;
        }
        if self.spiewa && !matches!(sekcja, "wygrana" | "przegrana" | "pentakill") {
            self.kto.iter_mut().for_each(|k| k.z.kibicuj(Some(dobrze)));
            return;
        }
        let nr = fastrand::usize(..self.kto.len());
        let t = self.sekcja(nr, sekcja);
        self.mow(nr, t, Some(dobrze));
    }
    fn klik(&mut self, h: HWND, lewy: bool) -> bool {
        // Kliknięty obrazek, albo zwierzak, który go trzyma, od razu daje spokój.
        if let Some(k) = self.kto.iter_mut().find(|k| k.ob.as_ref().is_some_and(|o| o.h == h || k.zw.h == h)) {
            odpraw_obrazek(k);
            return true;
        }
        if let Some(nr) = self.kto.iter().position(|k| k.dym.h == h) {
            // Prawym przyciskiem chodzi się w grze, więc on niczego nie wybiera, tylko zabiera dymek z drogi.
            if !lewy {
                self.wybor = None;
                if let Some(d) = &mut self.kto[nr].z.dymek {
                    d.zostalo = d.zostalo.min(0.2);
                }
                return true;
            }
            let k = &self.kto[nr];
            if let Some(i) = k.z.dymek.as_ref().and_then(|d| k.dym.ktora(k.dpi, d.karta.as_ref()?)) {
                self.nastepna(nr, Some(i));
            }
            return true;
        }
        let Some(nr) = self.kto.iter().position(|k| k.zw.h == h) else { return false };
        // Przy kartach dymek z radą i tak wisi, dopóki trwa wybór.
        if self.karty.is_none() {
            self.rada = None;
            if self.nastepna(nr, None) {
                return true;
            }
            // Na ekranie ładowania nie ma jeszcze czego kupować, ale są listy na cały mecz.
            if let Some(l) = self.lista.clone().filter(|_| self.laduje) {
                self.o_listach(nr, &l);
                return true;
            }
            let teraz = match liga::teraz() {
                _ if self.wynik.is_some() => t("Mecz się skończył, więc sklep zamknięty."),
                Teraz::Licze => t("Jeszcze liczę. Kliknij mnie za chwilę."),
                Teraz::Wylaczone => t("Podpowiedzi są wyłączone. Włącza się je w moim oknie, na karcie Pomocnik."),
                Teraz::BezDanych => t("Do tego meczu nie mam danych, więc nic nie podpowiem."),
                Teraz::Pelny => t("Plecak pełny! Już nic więcej nie kupuję."),
                Teraz::Rada(r, drogi) => {
                    // Krótko i wprost, bez żartów: ktoś pyta w środku gry.
                    let powod = r.powod.map(|p| self.sekcja(0, p)).unwrap_or_default();
                    let zdanie = if powod.is_empty() && drogi.len() > 1 { t(ZMIANA) } else { &powod };
                    self.pokaz_drogi(nr, format!("{} {powod}", pytany(&r)), karta_rady(&r, &drogi, zdanie), &drogi);
                    return true;
                }
            };
            self.mow(nr, teraz.into(), None);
            if let Some(d) = &mut self.kto[nr].z.dymek {
                d.zostalo = 9.0;
            }
        }
        true
    }
    /// Mówi zdanie zamienione na ikonki; bez obrazków zostaje sam tekst. `cele` = dokąd prowadzi każda karta.
    fn pokaz_karte(&mut self, nr: usize, t: String, karta: Option<Box<Karta>>, cele: Vec<(Option<usize>, u32)>, sekund: f32) {
        self.mow(nr, t, None);
        if let Some(d) = &mut self.kto[nr].z.dymek {
            self.wybor = karta.as_ref().filter(|k| k.drogi.len() + k.listy.len() > 1).map(|_| (nr, d.nr, cele));
            // Tyle, żeby spokojnie przeczytać w środku gry.
            (d.karta, d.zostalo) = (karta, sekund);
        }
    }
    fn pokaz_drogi(&mut self, nr: usize, t: String, karta: Option<Box<Karta>>, drogi: &[Droga]) {
        let nazwa = |d: &Droga| match rady::nazwa(d.jaka, d.inna.as_deref()) {
            (tytul, opis) if d.jaka == "quest?" => format!("{tytul}, {opis}"),
            (tytul, _) => tytul,
        };
        let inne: String = drogi.iter().skip(1).map(|d| tf(" Albo {1}: „{2}”.", &[&nazwa(d), &d.teraz.nazwa])).collect();
        // Odpowiedź na przeciwników należy do listy z pierwszej karty, także gdy ramka minęła po drodze inną listę.
        let cele = drogi.iter().map(|d| (d.nr.or(drogi[0].nr), d.cel)).collect();
        self.pokaz_karte(nr, format!("{}{inne}", t.trim_end()), karta, cele, 9.0);
    }
    fn o_listach(&mut self, nr: usize, l: &Lista) {
        let t = lista_zakupow(&mut self.kto[nr].z, l);
        let karta = do_wyboru(karta_listy(&t, l), self.wybrana_lista);
        self.pokaz_karte(nr, t, karta, l.listy.iter().enumerate().map(|(i, z)| (Some(i), z.rzeczy[0].nr)).collect(), 20.0);
    }
    /// Wisi wybór, w którym można kliknąć kartę.
    fn wybiera(&self, nr: usize) -> bool {
        self.wybor.as_ref().is_some_and(|w| w.0 == nr && self.kto[nr].z.dymek.as_ref().is_some_and(|d| d.nr == w.1))
    }
    /// Kliknięta karta, a po kliknięciu zwierzaka następna, dostaje ramkę i jest odtąd drogą gracza.
    fn nastepna(&mut self, nr: usize, ktora: Option<usize>) -> bool {
        let Some((czyj, dymek, cele)) = self.wybor.take() else { return false };
        let Some(mut k) = self.kto[nr].z.dymek.as_mut().filter(|d| (czyj, dymek) == (nr, d.nr)).and_then(|d| d.karta.take()) else { return false };
        k.wybrana = ktora.unwrap_or(k.wybrana + 1) % cele.len();
        liga::wybierz_droge(cele[k.wybrana]);
        if !k.listy.is_empty() {
            self.wybrana_lista = k.wybrana;
        }
        k.tekst = wybrane(&k);
        let sekund = if k.listy.is_empty() { 9.0 } else { 20.0 };
        self.pokaz_karte(nr, k.tekst.clone(), Some(k), cele, sekund);
        if let Some(d) = &mut self.kto[nr].z.dymek {
            // To ten sam dymek z ramką gdzie indziej, więc nie wchodzi od nowa.
            d.wiek = 1.0;
        }
        true
    }
    fn nowina(&mut self, n: Wiesc) {
        match n {
            Wiesc::Klient | Wiesc::Konto { .. } | Wiesc::Start => {}
            Wiesc::Cel { .. } if self.lista.is_some() => {}
            Wiesc::Cel { postac, przedmioty } => {
                let nazwy = przedmioty.iter().map(|p| tf("„{1}”", &[p])).collect::<Vec<_>>();
                let lista = match nazwy.split_last() {
                    Some((o, reszta)) if !reszta.is_empty() => tf("{1} i {2}", &[&reszta.join(", "), o]),
                    _ => nazwy.concat(),
                };
                let t = self.sekcja(0, "cel").replace("{postac}", &postac).replace("{przedmioty}", &lista);
                self.plan = Some((t, 0.0));
            }
            Wiesc::Zabojstwo { pierwsza, dobrze_idzie } => {
                if pierwsza {
                    self.reakcja("pierwsza_krew", true);
                } else if self.od_pochwaly > 25.0 {
                    self.reakcja(if dobrze_idzie && fastrand::u8(..3) == 0 { "dobra_gra" } else { "zabojstwo" }, true);
                } else {
                    return;
                }
                self.od_pochwaly = 0.0;
            }
            Wiesc::Seria(ile) => {
                self.reakcja(if ile >= 5 { "pentakill" } else { "seria" }, true);
                self.od_pochwaly = 0.0;
            }
            Wiesc::CalaDruzyna => {
                if self.od_pochwaly > 0.5 {
                    self.reakcja("cala_druzyna", true);
                }
            }
            Wiesc::Smierc => {
                self.reakcja("smierc", false);
                // Zaraz po pocieszeniu przychodzi rada, więc nie rozwleka.
                for k in &mut self.kto {
                    if let Some(d) = &mut k.z.dymek {
                        d.zostalo = d.zostalo.min(3.4);
                    }
                }
            }
            Wiesc::Przedmiot { postac, rada, drogi } => {
                if self.wynik.is_some() {
                    // Po meczu nie ma już czego kupować.
                } else if self.cicho() {
                    self.o_przedmiocie(postac, &rada, &drogi);
                } else {
                    self.rada = Some((postac, 0.0));
                }
            }
            Wiesc::Zakup { .. } | Wiesc::Zmiana { .. } if self.karty.is_some() || self.wynik.is_some() => {}
            Wiesc::Zakup { przedmiot } => {
                // Pochwała to nie rada, więc piosenki nie przerywa.
                if self.spiewa {
                    self.kto.iter_mut().for_each(|k| k.z.kibicuj(Some(true)));
                } else {
                    let t = self.sekcja(0, "zakup").replace("{przedmiot}", &przedmiot);
                    self.mow(0, t, Some(true));
                }
            }
            Wiesc::Zmiana { przedmiot, cel } => {
                let t = self.sekcja(0, "zmiana").replace("{przedmiot}", &przedmiot).replace("{cel}", &cel);
                self.mow(0, t, None);
            }
            Wiesc::Koniec(wygrana) => {
                (self.karty, self.wynik) = (None, Some(wygrana));
                (self.rada, self.plan, self.po_radzie) = (None, None, None);
                self.reakcja(if wygrana { "wygrana" } else { "przegrana" }, wygrana);
            }
        }
    }
    fn cicho(&self) -> bool {
        self.karty.is_none() && self.kto.iter().all(|k| k.z.bez_odzywki())
    }
    fn o_przedmiocie(&mut self, postac: String, r: &Rada, drogi: &[Droga]) {
        // Powód raz na przedmiot, nie przy każdej jego części.
        let powod = r.powod.filter(|_| std::mem::replace(&mut self.ostatni_powod, r.nr) != r.nr).map(|p| self.sekcja(0, p)).unwrap_or_default();
        let t = format!("{} {powod}", self.zdanie_o_przedmiocie(&postac, r));
        let pytal = self.pytal;
        self.pytal |= drogi.len() > 1;
        let (drogi, karta) = o_radzie(r, drogi, &powod, pytal);
        self.pokaz_drogi(0, t, karta, drogi);
        self.po_radzie = Some((postac, 0.0));
    }
    fn zdanie_o_przedmiocie(&mut self, postac: &str, r: &Rada) -> String {
        if r.brak_miejsca {
            return pytany(r);
        }
        let sekcja = if r.caly { "przedmiot" } else if r.kup.is_some() { "skladnik" } else { "brakuje" };
        let t = self.sekcja(0, sekcja).replace("{postac}", postac).replace("{przedmiot}", &r.cel).replace("{ile}", &r.brakuje.to_string());
        t.replace("{skladnik}", r.kup.as_deref().unwrap_or_default())
    }
    /// Ładowanie i karty; także wtedy, gdy zwierzak dopiero wrócił do rogu.
    fn chwila(&mut self, laduje: bool, karty: Option<Wybor>, lista: Option<Lista>) {
        if laduje != self.laduje {
            (self.laduje, self.do_ciekawostki) = (laduje, 9.0);
            // Mecz ruszył, więc listy ustępują pierwszej radzie.
            for d in self.kto.iter_mut().filter_map(|k| k.z.dymek.as_mut()).filter(|d| d.karta.is_some() && !laduje) {
                d.zostalo = d.zostalo.min(0.2);
            }
            if let Some(l) = lista.filter(|_| laduje) {
                // Potem przychodzi czas na ciekawostki, a listy wracają po kliknięciu.
                self.o_listach(0, &l);
                // Listy do wyboru to już to samo pytanie.
                self.pytal |= l.listy.len() > 1;
                self.lista = Some(l);
            } else if laduje {
                let t = self.sekcja(0, "ladowanie");
                self.mow(0, t, None);
            }
        }
        if karty != self.karty && self.wynik.is_none() {
            if let Some(w) = &karty {
                // Rada, której nie dało się doczytać, wraca po wyborze karty, i to z tym samym wyborem dróg.
                let ucieta = self.po_radzie.take().filter(|r| r.1 < 4.0);
                self.pytal &= ucieta.is_none() || self.wybor.is_none();
                self.rada = self.rada.take().or(ucieta);
                // Wisi, dopóki wiszą karty.
                let k = o_kartach(w);
                self.pokaz_karte(0, tf("{1}: „{2}”.", &[&k.tekst, &w.karta.0]), Some(k), vec![], 60.0);
            } else if let Some(d) = &mut self.kto[0].z.dymek {
                d.zostalo = d.zostalo.min(0.2);
            }
            self.karty = karty;
        }
    }

    fn krok(&mut self, dt: f32) {
        let we = Wejscie { dt, kursor: (-9999.0, -9999.0), lewy: false, bezczynny: 0.0, ekrany: vec![self.ekran] };
        for k in &mut self.kto {
            k.z.krok(&we, &mut Nic);
            k.z.sluch.graj.clear();
        }
        // Siedzą blisko, więc gasnąca linijka jednego zasłoniłaby nową drugiego.
        if let [a, b] = &mut self.kto[..] && let (Some(x), Some(y)) = (&a.z.dymek, &b.z.dymek) && x.slowa() && y.slowa() {
            let stary = if x.zostalo < y.zostalo { a } else { b };
            stary.z.dymek = None;
        }
        self.od_pochwaly += dt;
        self.do_kibicowania -= dt;
        for t in [self.plan.as_mut().map(|p| &mut p.1), self.rada.as_mut().map(|r| &mut r.1), self.po_radzie.as_mut().map(|r| &mut r.1)].into_iter().flatten() {
            *t += dt;
        }
        if self.karty.is_some() {
            // Obrazek nie może leżeć na kartach, także gdy zwierzak dopiero po niego sięgał.
            self.kto.iter_mut().for_each(odpraw_obrazek);
            if let Some(d) = &mut self.kto[0].z.dymek {
                d.zostalo = d.zostalo.max(2.0);
            }
        }
        let cicho = self.cicho();
        if cicho && let Some((postac, czeka)) = self.rada.take() {
            // Liczy się to, co radzi teraz, a po długim czekaniu gracz jest już w walce.
            if czeka < 40.0 && let Teraz::Rada(r, drogi) = liga::teraz() {
                self.o_przedmiocie(postac, &r, &drogi);
            }
        } else if cicho && let Some((t, _)) = self.plan.take_if(|p| p.1 > 6.0) {
            self.mow(0, t, None);
        } else if self.laduje {
            self.do_ciekawostki -= dt;
            if cicho && !self.spiewa && self.do_ciekawostki <= 0.0 {
                self.do_ciekawostki = 16.0;
                let nr = fastrand::usize(..self.kto.len());
                let t = self.sekcja(nr, "ciekawostka");
                self.mow(nr, t, None);
            }
        } else if cicho && !self.spiewa && self.do_kibicowania <= 0.0 {
            let nr = fastrand::usize(..self.kto.len());
            let t = self.sekcja(nr, "kibic");
            self.mow(nr, t, None);
        }
        if self.psoci && !self.laduje && self.karty.is_none() {
            self.do_psoty -= dt;
            if self.do_psoty <= 0.0 {
                self.do_psoty = los(400.0, 700.0);
                self.kto[0].z.wyciagnij_obrazek();
            }
        }
        // Po psocie wraca na swoje miejsce.
        for nr in 0..self.kto.len() {
            let z = &mut self.kto[nr].z;
            let cel = miejsce(&self.ekran, nr, z.s);
            if z.siedzi_daleko(cel) {
                z.ogladaj_tutaj(cel);
            }
        }
        self.krok_liter(dt);
        let glowy: Vec<P> = self.kto.iter_mut().map(|k| k.glowa()).collect();
        for nr in 0..self.kto.len() {
            // Tylko dymek z wyborem przyjmuje kliknięcia; każdy inny oddaje je grze.
            let na_wylot = !self.wybiera(nr);
            let k = &mut self.kto[nr];
            if std::mem::replace(&mut k.dym_na_wylot, na_wylot) != na_wylot {
                k.dym.na_wylot(na_wylot);
            }
            k.pokaz(dt, we.kursor, false, glowy.get(1 - nr.min(1)).copied().filter(|_| glowy.len() > 1));
        }
    }
}
/// Zwierzak odkopuje obrazek, a kliknięcia od razu wracają do gry.
fn odpraw_obrazek(k: &mut Zwierz) {
    if let Some(o) = &k.ob {
        o.na_wylot(true);
        k.z.klik_obrazka();
    }
}
/// Podpowiedź, jak pójść inną drogą.
const ZMIANA: &str = "Kliknij tę, którą wybierasz.";
/// Zdanie po kliknięciu drogi albo listy.
fn wybrane(k: &Karta) -> String {
    let (tytul, opis) = k.drogi.iter().map(|d| (&d.tytul, &d.opis)).chain(k.listy.iter().map(|l| (&l.tytul, &l.opis))).nth(k.wybrana).unwrap();
    // Dwie listy „inaczej” różnią się tylko opisem.
    if crate::jezyk::w_obu("{1} inaczej").iter().any(|w| tytul.ends_with(&w[3..])) { tf("Wybrane: {1}, {2}.", &[tytul, opis]) } else { tf("Wybrane: {1}.", &[tytul]) }
}
/// Kilka list z ramką na wybranej i podpowiedzią, że można je klikać.
fn do_wyboru(mut karta: Option<Box<Karta>>, wybrana: usize) -> Option<Box<Karta>> {
    if let Some(k) = karta.as_mut().filter(|k| !k.listy.is_empty()) {
        k.stopka = format!("{} {}", k.stopka, t(ZMIANA)).trim_start().into();
        k.wybrana = wybrana.min(k.listy.len() - 1);
    }
    karta
}
fn o_sklepie(l: &Lista) -> &'static str {
    match l.listy.len() {
        _ if !l.w_sklepie => "",
        1 => t("Jest też w sklepie gry."),
        _ => t("Wszystkie są też w sklepie gry."),
    }
}
pub fn lista_zakupow(z: &mut Silnik, l: &Lista) -> String {
    let mut t = tekst(z, z.g.id, "lista").replace("{postac}", &l.postac);
    if let [jedna] = &l.listy[..] {
        for (i, r) in jedna.rzeczy.iter().enumerate() {
            t += &format!("\n{}. {}", i + 1, r.nazwa);
        }
    } else {
        // Samym tekstem całe listy zajęłyby pół ekranu, więc tylko początek każdej.
        for z in &l.listy {
            t += &format!("\n{}: {}…", z.tytul, z.rzeczy.iter().take(3).map(|r| r.nazwa.as_str()).collect::<Vec<_>>().join(", "));
        }
    }
    format!("{t}\n{}", o_sklepie(l)).trim_end().into()
}
/// Te same listy z ikonkami; bez obrazków zostaje zwykły tekst.
pub fn karta_listy(tekst: &str, l: &Lista) -> Option<Box<Karta>> {
    l.listy[0].rzeczy[0].ikona.as_ref()?.wczytaj()?;
    // Nazwy są już przy ikonkach, więc z tekstu zostaje wstęp.
    let mut k = Karta { tekst: tekst.lines().next()?.into(), stopka: o_sklepie(l).into(), ..Default::default() };
    if let [jedna] = &l.listy[..] {
        k.wiersze = jedna.rzeczy.iter().enumerate().map(|(i, r)| kafelek(r, format!("{}.", i + 1), String::new())).collect();
    } else {
        k.listy = l.listy.iter().map(|z| dymek::Lista { tytul: z.tytul.clone(), opis: z.opis.clone(), ikony: z.rzeczy.iter().filter_map(obrazek).collect() }).collect();
    }
    Some(Box::new(k))
}
/// Co kupić teraz: drogi do wyboru, a gdy jest tylko jedna, ikonka, nazwa, co daje i ile kosztuje. Pod spodem, co z tego będzie i co można wziąć zamiast.
pub fn karta_rady(r: &Rada, drogi: &[Droga], powod: &str) -> Option<Box<Karta>> {
    obrazek(&r.teraz)?;
    if drogi.len() > 1 && !r.brak_miejsca {
        let droga = |d: &Droga| {
            let (tytul, opis) = rady::nazwa(d.jaka, d.inna.as_deref());
            let cena = if d.teraz.brakuje { tf("brak {1}", &[&d.teraz.zloto]) } else { d.teraz.zloto.to_string() };
            dymek::Droga { tytul, opis, teraz: kafelek(&d.teraz, String::new(), cena), potem: d.potem.iter().filter_map(obrazek).collect() }
        };
        return Some(Box::new(Karta { tekst: powod.into(), drogi: drogi.iter().map(droga).collect(), ..Default::default() }));
    }
    let reszta = |p: &Pozycja, przed: &str| kafelek(p, przed.into(), if p.zloto == 0 { String::new() } else if p.brakuje { format!("+{}", p.zloto) } else { p.zloto.to_string() });
    let cena = if r.teraz.brakuje { tf("brakuje {1}", &[&r.teraz.zloto]) } else { r.teraz.zloto.to_string() };
    let duzy = kafelek(&r.teraz, String::new(), cena);
    let tekst = if r.brak_miejsca { t("Plecak pełny. Najpierw sprzedaję coś małego.") } else { powod };
    let wiersze = [(&r.potem, "potem"), (&r.albo, "albo")].into_iter().filter_map(|(p, przed)| Some(reszta(p.as_ref()?, t(przed)))).collect();
    Some(Box::new(Karta { tekst: tekst.into(), duzy: Some(duzy), wiersze, ..Default::default() }))
}
/// Rada, z którą zwierzak odzywa się sam. Gdy o drogę już pytał, dymek jest mały: jeden przedmiot, bez wyboru i dopisków.
pub fn o_radzie<'a>(r: &Rada, drogi: &'a [Droga], powod: &str, pytal: bool) -> (&'a [Droga], Option<Box<Karta>>) {
    let drogi = if pytal { drogi.get(..1).unwrap_or_default() } else { drogi };
    let mut karta = karta_rady(r, drogi, powod);
    if let Some(k) = karta.as_mut().filter(|_| pytal) {
        k.wiersze.clear();
    }
    (drogi, karta)
}
fn obrazek(p: &Pozycja) -> Option<tiny_skia::Pixmap> {
    p.ikona.as_ref()?.wczytaj()
}
fn kafelek(p: &Pozycja, przed: String, cena: String) -> Przedmiot {
    Przedmiot { ikona: obrazek(p), przed, nazwa: p.nazwa.clone(), opis: p.daje.clone(), cena }
}
/// Karty do wyboru jednym spojrzeniem: ich oceny w tej samej kolejności co w grze, a ta wybrana w ramce.
pub fn o_kartach(w: &Wybor) -> Box<Karta> {
    let (ktora, pod_linie) = match w.karta.1 {
        "środkowa" => ("Biorę środkową", "Pod {1} biorę środkową"),
        "druga od lewej" => ("Biorę drugą od lewej", "Pod {1} biorę drugą od lewej"),
        "druga od prawej" => ("Biorę drugą od prawej", "Pod {1} biorę drugą od prawej"),
        "z lewej" => ("Biorę tę z lewej", "Pod {1} biorę tę z lewej"),
        _ => ("Biorę tę z prawej", "Pod {1} biorę tę z prawej"),
    };
    let tekst = w.pod.as_ref().map_or_else(|| t(ktora).into(), |p| tf(pod_linie, &[p]));
    let wybrana = w.oceny.iter().position(|o| o.0 == w.karta.0).unwrap_or(0);
    Box::new(Karta { tekst, oceny: w.oceny.clone(), wybrana, ..Default::default() })
}
pub fn pytany(r: &Rada) -> String {
    match &r.kup {
        _ if r.brak_miejsca => tf("Mam na oku „{1}”, ale plecak jest pełny. Najpierw sprzedaję coś małego.", &[&r.cel]),
        Some(_) if r.caly => tf("Teraz biorę „{1}”. Złota wystarczy na całość.", &[&r.cel]),
        Some(k) => tf("Teraz biorę „{1}”. To część przedmiotu „{2}”, do całości brakuje {3} złota.", &[k, &r.cel, &r.brakuje]),
        None => tf("Zbieram na przedmiot „{1}”. Brakuje jeszcze {2} złota.", &[&r.cel, &r.brakuje]),
    }
}
/// Lewy dolny róg, pod czatem i daleko od minimapy; drugi siada obok pierwszego.
fn miejsce(e: &Prostokat, nr: usize, s: f32) -> P {
    (e.x0 + (95.0 + 230.0 * nr as f32) * s, e.y1 - 2.0)
}
fn los(a: f32, b: f32) -> f32 {
    a + (b - a) * fastrand::f32()
}

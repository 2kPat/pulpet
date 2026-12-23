//! Kibic: podczas meczu siada w lewym dolnym rogu gry z popcornem i mówi to, co przyniesie `liga.rs`.
//! Kliknięty odpowiada, co by teraz kupił; dymek, popcorn i wszystko poza samym zwierzakiem przepuszcza kliknięcia do gry.
//! To osobny silnik z pustym światem: nie umie ruszyć myszą ani oknem.
use super::*;
use crate::{
    liga::{self, Teraz, Wiesc, Wybor, rady::Rada, tekst},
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
    /// Plan na mecz i ile już czeka; zaraz po starcie wyskakują karty i ucięłyby go w połowie.
    plan: Option<(String, f32)>,
    /// Postać, której należy się rada, i ile ta rada już czeka.
    rada: Option<(String, f32)>,
    /// Kiedy ostatnio padła rada i dla kogo.
    po_radzie: Option<(String, f32)>,
    /// Przedmiot, przy którym powód już padł.
    ostatni_powod: u32,
    /// Mecz się skończył: czy wygraną.
    wynik: Option<bool>,
}

/// Obszar gry na ekranie; `None`, gdy jest schowana albo zasłonięta w rogu, w którym siedzi zwierzak.
fn gdzie(okno: isize) -> Option<Prostokat> {
    let h = HWND(okno as *mut c_void);
    unsafe {
        let (mut r, mut p) = (RECT::default(), POINT::default());
        if okno == 0 || IsIconic(h).as_bool() || GetClientRect(h, &mut r).is_err() || !ClientToScreen(h, &mut p).as_bool() || r.right < 400 || r.bottom < 300 {
            return None;
        }
        // Nad głową zwierzaka, bo niżej zasłaniałby grę on sam.
        let rog = WindowFromPoint(POINT { x: p.x + 60, y: p.y + r.bottom - (300.0 * dpi_w((p.x as f32 + 10.0, p.y as f32 + 10.0))).min(r.bottom as f32 / 2.0) as i32 });
        (GetForegroundWindow() == h || rog == h).then_some(Prostokat { x0: p.x as f32, y0: p.y as f32, x1: (p.x + r.right) as f32, y1: (p.y + r.bottom) as f32 })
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
        liga::ustaw(oglada, oglada && u.liga_radzi);
        let liga::Chwila { okno, laduje, karty, wiesci, .. } = liga::nowiny();
        if zagladaj || okno == 0 {
            let ekran = gdzie(okno).filter(|_| oglada);
            let ten_sam = |w: &Widz| ekran.is_some_and(|e| w.okno == okno && (e.x0, e.y0, e.x1, e.y1) == (w.ekran.x0, w.ekran.y0, w.ekran.x1, w.ekran.y1));
            if self.widz.as_ref().is_some_and(|w| !ten_sam(w)) {
                self.oddaj_widza();
            }
            if let (None, Some(e)) = (&self.widz, ekran) {
                self.widz = Widz::nowy(&self.p.z, okno, e);
                self.pelny_ekran = self.widz.is_some();
                self.p.z.przestan();
                if let Some(d) = &mut self.drugi {
                    d.z.przestan();
                }
            }
        }
        match &mut self.widz {
            Some(w) => {
                w.chwila(laduje, karty);
                for n in wiesci {
                    w.nowina(n);
                }
                w.krok(dt);
            }
            None => {
                for n in wiesci {
                    self.na_pulpicie(n);
                }
            }
        }
    }
    /// Kliknięto zwierzaka w rogu gry.
    pub(super) fn klik_widza(&mut self, h: HWND) -> bool {
        self.widz.as_mut().is_some_and(|w| w.klik(h))
    }
    /// Mecz się skończył albo zmieniły się ustawienia; wraca zwykły zwierzak.
    pub(super) fn oddaj_widza(&mut self) {
        if let Some(mut w) = self.widz.take() {
            // Pamięta, co już opowiedział.
            self.p.z.worki = std::mem::take(&mut w.kto[0].z.worki);
            self.pelny_ekran = false;
            // Ekran końcowy szybko znika, więc na pulpicie dodaje jeszcze słowo.
            if let Some(wygrana) = w.wynik {
                self.na_pulpicie(Wiesc::Koniec(wygrana));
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
            (u.gadanie_min, u.rozmiar) = (0, u.rozmiar.min(120));
            let nr = kto.len();
            // Wbiega zza lewej krawędzi i siada w rogu; drugi obok pierwszego.
            let mut s = Silnik::nowy(u, z.worki.clone(), dpi, (ekran.x0 + 10.0, ekran.y1 - 2.0), (ekran.x0, ekran.y1));
            s.seans.bez_uwag = true;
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
            plan: None,
            rada: None,
            po_radzie: None,
            ostatni_powod: 0,
            wynik: None,
        })
    }
    /// Klatka co tyle sekund: gdy siedzi spokojnie, rzadziej, bo procesor jest potrzebny grze.
    pub fn tempo(&self) -> f32 {
        let t = self.kto.iter().map(|k| k.z.tempo_klatek).fold(1.0, f32::min);
        if t >= 0.05 && self.kto.iter().all(|k| k.z.dymek.as_ref().is_none_or(|d| d.wiek > 0.3 && d.zostalo > 0.3)) { 0.1 } else { 0.05 }
    }
    pub fn okienka(&self) -> impl Iterator<Item = &Okienko> {
        self.kto.iter().flat_map(|k| [Some(&k.zw), k.ob.as_ref(), Some(&k.rz), Some(&k.dym)].into_iter().flatten())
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
        let nr = fastrand::usize(..self.kto.len());
        let t = self.sekcja(nr, sekcja);
        self.mow(nr, t, Some(dobrze));
    }
    fn klik(&mut self, h: HWND) -> bool {
        let Some(nr) = self.kto.iter().position(|k| k.zw.h == h) else { return false };
        // Przy kartach dymek z radą i tak wisi, dopóki trwa wybór.
        if self.karty.is_none() {
            self.rada = None;
            let t = self.odpowiedz();
            self.mow(nr, t, None);
            // Do spokojnego przeczytania w środku gry.
            if let Some(d) = &mut self.kto[nr].z.dymek {
                d.zostalo = 9.0;
            }
        }
        true
    }
    /// Krótko i wprost, bez żartów: ktoś pyta w środku gry.
    fn odpowiedz(&mut self) -> String {
        if self.wynik.is_some() {
            return "Mecz się skończył, więc sklep zamknięty.".into();
        }
        let r = match liga::teraz() {
            Teraz::Licze => return "Jeszcze liczę. Kliknij mnie za chwilę.".into(),
            Teraz::Wylaczone => return "Podpowiedzi są wyłączone. Włącza się je w moim oknie, na karcie Pomocnik.".into(),
            Teraz::BezDanych => return "Do tego meczu nie mam danych, więc nic nie podpowiem.".into(),
            Teraz::Pelny => return "Plecak pełny! Już nic więcej nie kupuję.".into(),
            Teraz::Rada(r) => r,
        };
        let t = pytany(&r);
        r.powod.map_or(t.clone(), |p| format!("{t} {}", self.sekcja(0, p)))
    }
    fn nowina(&mut self, n: Wiesc) {
        match n {
            Wiesc::Klient | Wiesc::Konto { .. } | Wiesc::Start => {}
            Wiesc::Cel { postac, przedmioty } => {
                let nazwy = przedmioty.iter().map(|p| format!("„{p}”")).collect::<Vec<_>>();
                let lista = match nazwy.split_last() {
                    Some((o, reszta)) if !reszta.is_empty() => format!("{} i {o}", reszta.join(", ")),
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
            Wiesc::Przedmiot { postac, rada } => {
                if self.wynik.is_some() {
                    // Po meczu nie ma już czego kupować.
                } else if self.cicho() {
                    self.o_przedmiocie(postac, &rada);
                } else {
                    self.rada = Some((postac, 0.0));
                }
            }
            Wiesc::Koniec(wygrana) => {
                (self.karty, self.wynik) = (None, Some(wygrana));
                (self.rada, self.plan, self.po_radzie) = (None, None, None);
                self.reakcja(if wygrana { "wygrana" } else { "przegrana" }, wygrana);
            }
        }
    }
    fn cicho(&self) -> bool {
        self.karty.is_none() && self.kto.iter().all(|k| k.z.dymek.is_none())
    }
    fn o_przedmiocie(&mut self, postac: String, r: &Rada) {
        let t = self.zdanie_o_przedmiocie(&postac, r);
        self.mow(0, t, None);
        self.po_radzie = Some((postac, 0.0));
    }
    fn zdanie_o_przedmiocie(&mut self, postac: &str, r: &Rada) -> String {
        if r.brak_miejsca {
            return pytany(r);
        }
        let sekcja = if r.caly { "przedmiot" } else if r.kup.is_some() { "skladnik" } else { "brakuje" };
        let t = self.sekcja(0, sekcja).replace("{postac}", postac).replace("{przedmiot}", &r.cel).replace("{ile}", &r.brakuje.to_string());
        let t = t.replace("{skladnik}", r.kup.as_deref().unwrap_or_default());
        // Powód raz na przedmiot, nie przy każdej jego części.
        match r.powod.filter(|_| self.ostatni_powod != r.nr) {
            Some(p) => {
                self.ostatni_powod = r.nr;
                format!("{t} {}", self.sekcja(0, p))
            }
            None => t,
        }
    }
    /// Ładowanie i karty; także wtedy, gdy zwierzak dopiero wrócił do rogu.
    fn chwila(&mut self, laduje: bool, karty: Option<Wybor>) {
        if laduje != self.laduje {
            (self.laduje, self.do_ciekawostki) = (laduje, 9.0);
            if laduje {
                let t = self.sekcja(0, "ladowanie");
                self.mow(0, t, None);
            }
        }
        if karty != self.karty && self.wynik.is_none() {
            if let Some(w) = &karty {
                // Rada, której nie dało się doczytać, wraca po wyborze karty.
                self.rada = self.rada.take().or(self.po_radzie.take().filter(|r| r.1 < 4.0));
                let t = o_kartach(&mut self.kto[0].z, w);
                self.mow(0, t, None);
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
        self.od_pochwaly += dt;
        self.do_kibicowania -= dt;
        for t in [self.plan.as_mut().map(|p| &mut p.1), self.rada.as_mut().map(|r| &mut r.1), self.po_radzie.as_mut().map(|r| &mut r.1)].into_iter().flatten() {
            *t += dt;
        }
        if self.karty.is_some() && let Some(d) = &mut self.kto[0].z.dymek {
            d.zostalo = d.zostalo.max(2.0);
        }
        let cicho = self.cicho();
        if cicho && let Some((postac, czeka)) = self.rada.take() {
            // Liczy się to, co radzi teraz, a po długim czekaniu gracz jest już w walce.
            if czeka < 40.0 && let Teraz::Rada(r) = liga::teraz() {
                self.o_przedmiocie(postac, &r);
            }
        } else if cicho && let Some((t, _)) = self.plan.take_if(|p| p.1 > 6.0) {
            self.mow(0, t, None);
        } else if self.laduje {
            self.do_ciekawostki -= dt;
            if cicho && self.do_ciekawostki <= 0.0 {
                self.do_ciekawostki = 16.0;
                let nr = fastrand::usize(..self.kto.len());
                let t = self.sekcja(nr, "ciekawostka");
                self.mow(nr, t, None);
            }
        } else if cicho && self.do_kibicowania <= 0.0 {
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
        let glowy: Vec<P> = self.kto.iter_mut().map(|k| k.glowa()).collect();
        for (nr, k) in self.kto.iter_mut().enumerate() {
            k.pokaz(dt, we.kursor, false, glowy.get(1 - nr.min(1)).copied().filter(|_| glowy.len() > 1));
        }
    }
}
pub fn o_kartach(z: &mut Silnik, w: &Wybor) -> String {
    let id = z.g.id;
    let t = tekst(z, id, "karta").replace("{postac}", &w.postac).replace("{karta}", &w.karta.0);
    let t = format!("{t} To ta {}.", w.karta.1);
    let t = match &w.druga {
        Some(d) => format!("{t} {}", tekst(z, id, "druga").replace("{karta}", &d.0)),
        None => t,
    };
    let oceny: Vec<_> = w.oceny.iter().map(|(gdzie, o)| o.map_or(format!("{gdzie} bez oceny"), |o| format!("{gdzie} {o}"))).collect();
    format!("{t} Oceny: {}.", oceny.join(", "))
}
pub fn pytany(r: &Rada) -> String {
    match &r.kup {
        _ if r.brak_miejsca => format!("Mam na oku „{}”, ale plecak jest pełny. Najpierw sprzedaję coś małego.", r.cel),
        Some(_) if r.caly => format!("Teraz biorę „{}”. Złota wystarczy na całość.", r.cel),
        Some(k) => format!("Teraz biorę „{k}”. To część przedmiotu „{}”, do całości brakuje {} złota.", r.cel, r.brakuje),
        None => format!("Zbieram na przedmiot „{}”. Brakuje jeszcze {} złota.", r.cel, r.brakuje),
    }
}
/// Lewy dolny róg, pod czatem i daleko od minimapy; drugi siada obok pierwszego.
fn miejsce(e: &Prostokat, nr: usize, s: f32) -> P {
    (e.x0 + (95.0 + 230.0 * nr as f32) * s, e.y1 - 2.0)
}
fn los(a: f32, b: f32) -> f32 {
    a + (b - a) * fastrand::f32()
}

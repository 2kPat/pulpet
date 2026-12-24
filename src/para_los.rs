//! Losowe życie dwóch zwierzaków: polecenia, chwytanie, zmiany ustawień, znikające okna i monitory. Program ma `panic = "abort"`,
//! więc każda panika tutaj to zwierzaki znikające z pulpitu.
//! Dłużej: `ZIARNA=0..5000 KROKI=60000 cargo test --lib losowe_zycie_we_dwoch -- --nocapture`.
use super::super::testy::EKRANY;
use super::*;
use crate::media::{Co, Gra, Rytm};

#[derive(Default)]
struct Swiatek {
    kursor: Option<P>,
    okna: Vec<Okno>,
    ikony: Vec<Ikona>,
    /// Kto teraz robi krok i kto w tej klatce ruszył kursor albo okno.
    kto: usize,
    rusza: [bool; 2],
}
impl Swiat for Swiatek {
    fn okna(&mut self) -> Vec<Okno> {
        self.okna.iter().map(|o| Okno { ..*o }).collect()
    }
    fn ustaw_okno(&mut self, id: isize, x: f32, y: f32) {
        self.rusza[self.kto] = true;
        if let Some(o) = self.okna.iter_mut().find(|o| o.id == id) {
            let (w, h) = (o.r.x1 - o.r.x0, o.r.y1 - o.r.y0);
            o.r = Prostokat { x0: x, y0: y, x1: x + w, y1: y + h };
        }
    }
    fn minimalizuj(&mut self, id: isize) {
        self.okna.retain(|o| o.id != id);
    }
    fn ikony(&mut self) -> Vec<Ikona> {
        self.ikony.iter().map(|i| Ikona { ..*i }).collect()
    }
    fn ustaw_ikone(&mut self, id: usize, p: P) {
        self.rusza[self.kto] = true;
        if let Some(i) = self.ikony.iter_mut().find(|i| i.id == id) {
            i.srodek = p;
        }
    }
    fn ustaw_kursor(&mut self, p: P) {
        self.rusza[self.kto] = true;
        self.kursor = Some(p);
    }
}

/// Co wyszło na jaw; `dziennik` pokazuje ostatnie zdarzenia, gdy test pada.
#[derive(Default)]
struct Wynik {
    scen: u32,
    przerwane: u32,
    naraz: u32,
    na_sobie: f32,
    kino_na_sobie: f32,
    kina_razem: f32,
    dziennik: VecDeque<String>,
}

struct Zycie {
    z: Vec<Silnik>,
    p: Para,
    sw: Swiatek,
    ekrany: Vec<Prostokat>,
    kursor: P,
    v: P,
    lewy: bool,
    chwyt: Option<usize>,
    pelny: bool,
    bezczynny: f32,
    gra: Option<Gra>,
    czas: f32,
}

fn gatunek() -> &'static str {
    fastrand::choice(gatunki::gotowe().collect::<Vec<_>>()).unwrap().id
}
fn czy(szansa: f32) -> bool {
    fastrand::f32() < szansa
}
fn punkt(e: &[Prostokat]) -> P {
    let e = fastrand::choice(e).unwrap();
    (los(e.x0, e.x1), los(e.y0, e.y1))
}

impl Zycie {
    fn nowe() -> Self {
        let mut u = Ustawienia { gatunek: gatunek().into(), rozmiar: fastrand::u32(60..=400), gadanie_min: 1, ..Default::default() };
        u.zapros(gatunek());
        let mut s = Zycie {
            z: vec![],
            p: Para::nowa(0.0),
            sw: Swiatek::default(),
            ekrany: EKRANY.to_vec(),
            kursor: (600.0, 500.0),
            v: (0.0, 0.0),
            lewy: false,
            chwyt: None,
            pelny: false,
            bezczynny: 0.0,
            gra: None,
            czas: 0.0,
        };
        s.z.push(Silnik::nowy(u.clone(), Default::default(), fastrand::choice([1.0, 1.25, 1.5, 2.0]).unwrap(), punkt(&s.ekrany), (1750.0, 1026.0)));
        s.przeladuj(u);
        for z in &mut s.z {
            z.zima = czy(0.7);
            z.zabawy.dzien = 20261223;
        }
        s
    }
    /// To samo, co `App::wykonaj(Przeladuj)` i `App::dopasuj_drugiego`.
    fn przeladuj(&mut self, u: Ustawienia) {
        let klucz = |z: &[Silnik]| z.get(1).map(|d| Para::klucz(z[0].g.id, d.g.id));
        let stara = klucz(&self.z);
        self.z[0].przeladuj(u.clone(), 1.0);
        let Some(d) = u.dla_drugiego() else {
            if self.z.len() > 1 {
                self.z.truncate(1);
                self.chwyt = None;
                self.z[0].zostan_sam();
            }
            return;
        };
        if self.z.len() > 1 {
            self.z[1].przeladuj(d, 1.25);
        } else {
            let mut z = Silnik::nowy(d, Default::default(), 1.25, punkt(&self.ekrany), (260.0, 1026.0));
            z.zima = self.z[0].zima;
            z.powiedz("powitanie");
            self.z.push(z);
        }
        if stara != klucz(&self.z) {
            self.zmiana_pary();
        }
    }
    fn zmiana_pary(&mut self) {
        self.p = Para::nowa(na_poczatek(self.z[0].g.id, self.z[1].g.id));
    }
    fn zmien(&mut self, drugi: bool, f: impl FnOnce(&mut Ustawienia)) {
        let mut u = self.z[0].ust.clone();
        u.zmien(drugi, f);
        self.przeladuj(u);
    }

    /// Jedno losowe zdarzenie ze świata albo od człowieka.
    fn zdarzenie(&mut self) -> String {
        let k = fastrand::usize(..self.z.len());
        let dwa = self.z.len() > 1;
        let sw = &mut self.sw;
        let co = fastrand::u32(..60);
        let z = &mut self.z[k];
        match co {
            0 => z.ciekawostka(),
            1 => z.zart(),
            2 => z.popis(),
            3 => z.inna_sztuczka(),
            4 | 5 => {
                let (r, q) = *fastrand::choice(z.g.zabawki).unwrap();
                z.daj(r, Some(q));
            }
            6 | 7 => z.daj(*fastrand::choice(z.g.jedzenie).unwrap(), None),
            8 => z.daj(z.g.picie, None),
            9 => z.zawolaj(),
            10 => z.do_domku(),
            11 => z.spij(),
            12 => _ = z.przeciagnij_okno(sw, false),
            13 => _ = z.zminimalizuj_okno(sw, false),
            14 => _ = z.przeciagnij_ikone(sw),
            15 => z.sniezka(),
            16 => _ = z.odsniez(true),
            17 => z.ulep_balwana(),
            18 => z.odruch(),
            19 => z.przepros(),
            20 => _ = z.tocz_kule(),
            21..=23 => z.zabawa(fastrand::choice([zabawy::CHOWANY, zabawy::KUBKI, zabawy::PREZENT, zabawy::OBRAZEK, zabawy::CHOINKA, zabawy::KONIEC]).unwrap()),
            24 => z.fajerwerki(),
            25 => z.razem(Co::Film),
            26 => z.razem(Co::Muzyka),
            27..=32 if dwa => self.p.popros(fastrand::usize(..SCENY.len())),
            33 => z.przypomnij("Ważne!".into()),
            34 => z.klik_domku(),
            35 => z.zwin_domek(fastrand::bool()),
            36 => _ = z.rozwal_balwana(),
            37 => z.klik_obrazka(),
            38 => _ = z.zamknij_dymek(),
            39 => z.zdenerwuj(),
            40 => z.foch = los(0.5, 4.0),
            41 => z.podnies_rzecz(),
            42 => z.rzuc(),
            43 => self.gra = czy(0.7).then(|| Gra { co: if czy(0.6) { Co::Film } else { Co::Muzyka }, tytul: format!("Tytuł {}", fastrand::u8(..4)), wykonawca: "Ktoś".into(), okno: fastrand::isize(0..5) }),
            44 => {
                let e = *fastrand::choice(&self.ekrany).unwrap();
                let (x, y) = (los(e.x0 - 50.0, e.x1 - 300.0), los(e.y0, e.y1 - 200.0));
                let id = fastrand::isize(1..5);
                sw.okna.retain(|o| o.id != id);
                sw.okna.insert(0, Okno { id, r: Prostokat { x0: x, y0: y, x1: x + los(170.0, 1300.0), y1: y + los(130.0, 800.0) }, powiekszone: czy(0.2), aktywne: czy(0.3) });
            }
            45 => _ = sw.okna.pop(),
            46 => sw.ikony = (0..fastrand::usize(..6)).map(|id| Ikona { id, srodek: punkt(&self.ekrany), wolne: (los(0.0, 400.0), los(0.0, 400.0)) }).collect(),
            47 => {
                self.ekrany = match fastrand::u8(..5) {
                    0 => EKRANY[..1].to_vec(),
                    1 => EKRANY[1..].to_vec(),
                    2 => vec![Prostokat { x0: 0.0, y0: 0.0, x1: 1280.0, y1: 720.0 }],
                    3 => vec![EKRANY[0], Prostokat { x0: 1920.0, y0: -300.0, x1: 3000.0, y1: 1620.0 }],
                    _ => EKRANY.to_vec(),
                };
            }
            48 => self.pelny = czy(0.3),
            49 => self.bezczynny = if czy(0.5) { 0.0 } else { los(0.0, 400.0) },
            50..=57 => return format!("{k}: ustawienie {}", self.ustawienie(k == 1)),
            _ => {
                let zima = czy(0.7);
                self.z.iter_mut().for_each(|z| z.ustaw_zime(zima));
            }
        }
        format!("{k}: zdarzenie {co}")
    }
    fn ustawienie(&mut self, drugi: bool) -> u32 {
        let co = fastrand::u32(..22);
        let (id, n) = (gatunek(), fastrand::usize(..8));
        self.zmien(drugi, |u| match co {
            0..=2 => u.wybierz(id),
            3 => u.stroj = crate::szkielet::Stroj::losowy(),
            4 => _ = u.odmiany.insert(u.gatunek.clone(), n),
            5 => u.imie = "Fąfel".into(),
            6 => u.rozmiar = fastrand::u32(60..=400),
            7 => u.drugi = None,
            8..=10 if !drugi => u.zapros(id),
            11 => u.cisza = czy(0.3),
            12 => u.ukryty = czy(0.3),
            13 => u.domek = !u.domek,
            14 => u.emocje = !u.emocje,
            15 => u.caly_ekran = !u.caly_ekran,
            16 => u.sztuczki = !u.sztuczki,
            17 => u.lapie_kursor = !u.lapie_kursor,
            18 => u.opad = n,
            _ => (u.oglada, u.slucha) = (czy(0.8), czy(0.8)),
        });
        co
    }
    /// Ręka człowieka: idzie, stoi, macha, chwyta i głaszcze.
    fn mysz(&mut self, dt: f32) {
        if let Some(p) = self.sw.kursor.take() {
            self.kursor = p;
        }
        if czy(dt * 0.4) {
            self.v = match fastrand::u8(..5) { 0 | 1 => (0.0, 0.0), 2 => (los(-3500.0, 3500.0), los(-3500.0, 3500.0)), _ => (los(-300.0, 300.0), los(-300.0, 300.0)) };
        }
        if czy(dt * 0.1) {
            // Podjeżdża prosto na zwierzaka.
            let z = fastrand::choice(&self.z).unwrap();
            (self.kursor, self.v) = ((z.x, z.y - 70.0 * z.s), (0.0, 0.0));
        }
        let nowy = (self.kursor.0 + self.v.0 * dt, self.kursor.1 + self.v.1 * dt);
        let e = *fastrand::choice(&self.ekrany).unwrap();
        self.kursor = if self.ekrany.iter().any(|e| e.zawiera(nowy)) { nowy } else { (nowy.0.clamp(e.x0, e.x1 - 1.0), nowy.1.clamp(e.y0, e.y1 - 1.0)) };
        let k = (0..self.z.len()).find(|k| odl(self.kursor, (self.z[*k].x, self.z[*k].y - 70.0 * self.z[*k].s)) < 70.0 * self.z[*k].s);
        if self.v != (0.0, 0.0) {
            self.bezczynny = 0.0;
        }
        if self.lewy && czy(dt * 1.5) {
            self.lewy = false;
            if let Some(k) = self.chwyt.take() {
                let z = &mut self.z[k];
                if z.trzymany() {
                    z.pusc();
                } else {
                    z.poglaszcz();
                    self.p.poglaskany(k);
                }
            }
        } else if !self.lewy && czy(dt * 0.4) {
            self.lewy = true;
            self.chwyt = k.filter(|k| !self.z[*k].nie_odda() && !self.z[*k].klik_zabawy(self.kursor));
        } else if let Some(k) = self.chwyt.filter(|_| self.lewy && czy(dt * 3.0)) && !self.z[k].trzymany() {
            self.z[k].chwyc();
        } else if let Some(k) = k.filter(|_| !self.lewy) {
            self.z[k].glaszcze(self.v.0.hypot(self.v.1).min(400.0) * dt);
        }
    }
    fn krok(&mut self, dt: f32) {
        self.czas += dt;
        self.bezczynny += dt;
        self.mysz(dt);
        let we = Wejscie { dt, kursor: self.kursor, lewy: self.lewy, bezczynny: self.bezczynny, ekrany: self.ekrany.clone() };
        self.sw.rusza = [false; 2];
        for (i, z) in self.z.iter_mut().enumerate() {
            let chce = !z.ust.cisza && !z.ust.ukryty && !self.pelny;
            z.seans.gra = self.gra.clone().filter(|g| chce && (if g.co == Co::Film { z.ust.oglada } else { z.ust.slucha }) || z.seans.reczny() == Some(g.co));
            z.seans.rytm = self.gra.as_ref().filter(|g| g.co == Co::Muzyka).map(|_| Rytm { tempo: 2.0, faza: (self.czas * 2.0).fract() });
            self.sw.kto = i;
            if !self.pelny {
                z.krok(&we, &mut self.sw);
            } else {
                z.przestan();
            }
            z.sluch.graj.clear();
        }
        if let [a, b] = &mut self.z[..]
            && !self.pelny
        {
            self.p.krok([a, b], dt);
        }
        // Co dwie sekundy, jak `co_dwie_sekundy`.
        if (self.czas / 2.0) as u32 != ((self.czas - dt) / 2.0) as u32 {
            for z in &mut self.z {
                if !self.ekrany.iter().any(|e| e.zawiera((z.domek.0, z.domek.1 - 1.0))) {
                    z.domek = (self.ekrany[0].x1 - 170.0, self.ekrany[0].y1 - 6.0);
                }
                z.wroc_na_ekran();
            }
        }
    }
}

fn jedno_zycie(ziarno: u64, kroki: u32, w: &mut Wynik) {
    fastrand::seed(ziarno);
    let mut s = Zycie::nowe();
    // Od spokojnych (jedno zdarzenie na pół minuty) po szalone (kilka na sekundę).
    let gestosc = fastrand::choice([0.03, 0.15, 1.0, 4.0]).unwrap();
    let rwany = czy(0.3);
    let mut trwala = 0.0;
    let mut po_scenie = 0.0;
    let mut stoi = [(Stan::Stoi, 0.0f32); 2];
    let mut naraz = 0.0;
    w.dziennik.clear();
    for i in 0..kroki {
        let dt: f32 = if rwany { fastrand::choice([0.0, 0.001, 0.016, 0.033, 0.09, 0.25, 3.0]).unwrap() } else { 1.0 / 30.0 };
        if czy(dt.min(0.3) * gestosc) {
            let co = s.zdarzenie();
            w.dziennik.push_back(format!("{i} ({:.1} s) {co}", s.czas));
            if w.dziennik.len() > 14 {
                w.dziennik.pop_front();
            }
        }
        let byla = s.z.len() > 1 && s.p.trwa();
        s.krok(dt);
        let trwa = s.z.len() > 1 && s.p.trwa();
        w.scen += (trwa && !byla) as u32;
        let opis = |z: &[Silnik]| z.iter().map(|z| format!("{} {:?} t={:.1} dl={:.1} para={} czeka={} ({:.0},{:.0})", z.g.id, z.stan, z.t, z.dl, z.para, z.czeka_na_pare, z.x, z.y)).collect::<Vec<_>>().join(" | ");
        for z in &s.z {
            assert!(z.x.is_finite() && z.y.is_finite() && z.kier.is_finite() && z.poza.ruch.is_finite(), "ziarno {ziarno} krok {i}: {}", opis(&s.z));
            assert!(z.czastki.len() < 400 && z.kolejka.len() < 200, "ziarno {ziarno} krok {i}: {} {}", z.czastki.len(), z.kolejka.len());
        }
        assert!(s.p.relacja.abs() <= 1.0 && s.p.kroki.len() < 12, "ziarno {ziarno} krok {i}: {} {:?}", s.p.relacja, s.p.kroki);
        // Scena się kończy, a po niej nikt nie zostaje „w scenie”.
        let dt = if s.pelny { 0.0 } else { dt.min(0.1) };
        (trwala, po_scenie) = if trwa { (trwala + dt, 0.0) } else { (0.0, po_scenie + dt) };
        assert!(trwala < 130.0, "ziarno {ziarno} krok {i}: scena trwa {trwala} s, {:?}, {}", s.p.kroki, opis(&s.z));
        if po_scenie > 0.0 {
            for z in &s.z {
                assert!(!z.para, "ziarno {ziarno} krok {i}: po scenie {po_scenie} s wciąż `para`, {}\n{:#?}", opis(&s.z), w.dziennik);
                assert!(po_scenie < 25.0 || !matches!(z.stan, Stan::Para(_) | Stan::Idzie { po: Po::Para, .. }), "ziarno {ziarno} krok {i}: {}", opis(&s.z));
            }
        }
        // Nikt nie utyka w jednym zajęciu.
        for (z, q) in s.z.iter().zip(&mut stoi) {
            let ten_sam = std::mem::discriminant(&z.stan) == std::mem::discriminant(&q.0) && !z.byl_nieobecny && !matches!(z.stan, Stan::Oglada | Stan::Tanczy(_) | Stan::Trzymany | Stan::Zabawa);
            *q = (z.stan, if ten_sam { q.1 + dt.min(0.1) } else { 0.0 });
            assert!(q.1 < 900.0, "ziarno {ziarno} krok {i}: {} s w {:?}, {}\n{:#?}", q.1, z.stan, opis(&s.z), w.dziennik);
        }
        if let [a, b] = &s.z[..] {
            let blisko = (a.x - b.x).abs() < 50.0 * a.s && (a.y - b.y).abs() < 50.0 * a.s;
            w.na_sobie += if blisko && !trwa { dt } else { 0.0 };
            if a.stan == Stan::Oglada && b.stan == Stan::Oglada {
                w.kina_razem += dt;
                w.kino_na_sobie += if blisko { dt } else { 0.0 };
            }
        }
        naraz = if s.sw.rusza == [true; 2] && s.z.iter().all(|z| z.psota || matches!(z.stan, Stan::TrzymaKursor { .. })) { naraz + dt } else { 0.0 };
        w.naraz += (naraz > 0.0 && naraz <= dt) as u32;
        // Rysowanie też potrafi spanikować; rzadko, bo trwa.
        if i % 997 == 0 {
            for z in &s.z {
                z.klatka();
                z.klatka_domku();
                z.klatka_obrazka();
                if let Some(r) = &z.rzecz {
                    r.klatka(z.s);
                }
            }
        }
    }
}

#[test]
fn losowe_zycie_we_dwoch() {
    let ze = |n: &str, d: &str| std::env::var(n).unwrap_or(d.into());
    let (ziarna, kroki) = (ze("ZIARNA", "0..12"), ze("KROKI", "6000").parse().unwrap());
    let (a, b) = ziarna.split_once("..").unwrap();
    let mut w = Wynik::default();
    let ile = b.parse::<u64>().unwrap();
    let start: u64 = a.parse().unwrap();
    for n in start..ile {
        if let Err(e) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| jedno_zycie(n, kroki, &mut w))) {
            println!("ziarno {n} padło; ostatnie zdarzenia: {:#?}", w.dziennik);
            w.przerwane += 1;
            if std::env::var_os("DALEJ").is_none() {
                std::panic::resume_unwind(e);
            }
        }
    }
    println!("ziaren {}, padło {}, scen {}, naraz psocili {}, na sobie {:.0} s, w kinie razem {:.0} s, w tym na sobie {:.0} s", ile - start, w.przerwane, w.scen, w.naraz, w.na_sobie, w.kina_razem, w.kino_na_sobie);
}

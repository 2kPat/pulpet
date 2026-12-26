//! Dwa zwierzaki naraz: rozmowy, berek, zapasy na niby, śnieżki, dzielenie się jedzeniem i zazdrość.
//! Scena to lista kroków; gdy człowiek zajmie się którymś zwierzakiem, scena się urywa, a nie kłóci z jego ręką.
use super::*;
use crate::relacje::{self, Wiez, wiez};
use std::collections::VecDeque;

/// Co robi zwierzak, gdy stoi przy drugim.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Gest {
    Stoi,
    Siedzi,
    Cieszy,
    Zly,
    Smutny,
    /// Doskakuje i odskakuje; `true` = zaczyna drugi.
    Zapasy(bool),
    /// Klapnął na pupę po zapasach.
    Klap,
    Tuli,
    /// Przyczaja się przed skokiem i kręci kuprem.
    Czai,
    /// Kręci głową: nie, dziękuję.
    Nie,
    /// Odwraca się plecami i zadziera nos.
    Foch,
}

fn grupa(r: Rzecz) -> u8 {
    use Rzecz::*;
    match r {
        Mieso | Kosc => 1,
        Rybka | Krewetka => 2,
        Jajko => 3,
        Robaczek | Mucha => 4,
        Marchewka | Salata | Ogorek | Papryka | Groszek | Koperek => 5,
        Jablko | Jagody | Banan | Arbuz => 6,
        Siano | Mniszek | Paproc => 7,
        Slonecznik | Orzech | Zoladz | Ziarenka => 8,
        _ => 0,
    }
}
/// Czy to zje: swoje jedzenie i to, co bardzo podobne. Bambus, eukaliptus czy ostra papryczka są tylko dla znawców.
fn jada(z: &Silnik, r: Rzecz) -> bool {
    let (x, id, je) = (grupa(r), z.g.id, z.je());
    je.contains(&r) || x > 0 && je.iter().any(|j| grupa(*j) == x) || r == Rzecz::Ser && ["pies", "szop"].contains(&id) || r == Rzecz::Babeczka && ["misio", "malpka", "szop", "mysz", "kucyk"].contains(&id)
}

impl Silnik {
    /// Ma teraz czas dla drugiego zwierzaka albo na pytanie do człowieka.
    pub fn wolny(&self) -> bool {
        self.rzecz.is_none() && self.wolny_przy_zabawce()
    }
    /// Można go o coś zapytać albo dostać od niego pytanie; przy piosence też, byle nie w środku tańca z zabawką czy jedzenia.
    pub fn moze_pytac(&self) -> bool {
        self.wolny()
            || self.seans.co() == Some(crate::media::Co::Muzyka)
                && matches!(self.stan, Stan::Stoi | Stan::Siedzi | Stan::Idzie { po: Po::Nic, .. })
                && self.foch <= 0.0
                && !self.zly()
                && self.dymek.as_ref().is_none_or(|d| d.slowa())
                && self.kolejka.is_empty()
                && self.rzecz.is_none()
                && !(self.ust.cisza || self.ust.ukryty || self.byl_nieobecny)
    }
    /// Dalszy ciąg zaczętej rozmowy: nie czeka, aż skończy się taniec albo film, bo ktoś już usłyszał, że będą następne pytania.
    /// W drodze na film jeszcze nie: zatrzymany parę razy usiadłby byle gdzie.
    pub fn moze_dopytac(&self) -> bool {
        (matches!(self.stan, Stan::Stoi | Stan::Siedzi | Stan::Smutny | Stan::WDomku | Stan::Oglada | Stan::Tanczy(_) | Stan::Czuje(_) | Stan::Idzie { po: Po::Nic, .. }))
            && self.foch <= 0.0
            && !self.zly()
            && self.dymek.as_ref().is_none_or(|d| d.slowa())
            && self.kolejka.is_empty()
            && self.rzecz.as_ref().is_none_or(|r| !r.w_rece)
            && !(self.ust.cisza || self.ust.ukryty || self.byl_nieobecny)
    }
    /// To samo, ale obok może leżeć odłożona zabawka.
    fn wolny_przy_zabawce(&self) -> bool {
        // Kto chwilę pospał w domku, da się obudzić.
        (matches!(self.stan, Stan::Stoi | Stan::Siedzi | Stan::Idzie { po: Po::Nic, .. }) || self.stan == Stan::WDomku && self.t > 25.0)
            && self.foch <= 0.0
            && !self.zly()
            && self.dymek.is_none()
            && self.kolejka.is_empty()
            && self.rzecz.as_ref().is_none_or(|r| !r.w_rece && r.zabawa.is_some_and(|q| q != Zabawa::Kropka) && r.pocisk.is_none() && r.v.0.hypot(r.v.1) < 20.0)
            && self.poza.radosc < 0.5
            && !(self.ust.cisza || self.ust.ukryty || self.byl_nieobecny)
            && self.seans.co().is_none()
    }
    /// Wciąż gra w scenie: nikt go nie podniósł, nie pogłaskał ani nie zawołał.
    fn gra_w_scenie(&self) -> bool {
        self.para && matches!(self.stan, Stan::Para(_) | Stan::Je(_) | Stan::Rzuca { .. } | Stan::Idzie { po: Po::Para | Po::Rzecz, .. })
    }
    /// Drugi zwierzak zniknął w środku wspólnej sceny.
    pub fn zostan_sam(&mut self) {
        (self.para, self.drugi_psoci, self.czeka_na_pare, self.cel_rzutu, self.partner, self.slucha, self.rog_drugiego) = (false, false, false, None, None, 0.0, None);
        if matches!(self.stan, Stan::Para(_) | Stan::Idzie { po: Po::Para, .. }) {
            self.zacznij(Stan::Siedzi, 1.0);
        }
    }
    fn ktory_gest(&self) -> Gest {
        if let Stan::Para(g) = self.stan { g } else { Gest::Stoi }
    }
    /// Dymek wisi od chwili i jeszcze trochę powisi: 0..1, bez skoków.
    fn gada(&self) -> f32 {
        self.dymek.as_ref().filter(|d| !d.slowa()).map_or(0.0, |d| (d.wiek * 4.0).min(d.zostalo * 3.0).clamp(0.0, 1.0))
    }
    /// Jak daleko przed siebie sięga w każdym wierszu nad ziemią, w pikselach ekranu.
    fn przod_wierszami(&self, siad: f32, sen: f32) -> Vec<f32> {
        let poza = Poza { siad, sen, stroj: self.ust.stroj, ..Default::default() };
        let pm = obraz_z(self.s, MARG, |p| rysuj(p, self.postac(), &poza));
        let os = (OS + MARG[0]) * self.s;
        let wiersze = pm.pixels().chunks(pm.width() as usize).take(((ZIEMIA + MARG[1]) * self.s) as usize);
        wiersze.rev().map(|w| w.iter().rposition(|p| p.alpha() > 99).map_or(-os, |x| x as f32 - os)).collect()
    }
    fn stoi_w_parze(&self) -> bool {
        matches!(self.stan, Stan::Para(_))
    }
    /// Trzyma pozę, dopóki scena tego chce.
    fn gest(&mut self, g: Gest) {
        if self.stan != Stan::Para(g) {
            self.zacznij(Stan::Para(g), 0.6);
        }
        self.dl = self.t + 0.6;
    }
    fn idz_w_parze(&mut self, cel: P, bieg: bool) {
        self.goni_w_parze(self.na_dole(cel), bieg);
    }
    /// To samo, ale w berku można biegać też po oknach.
    fn goni_w_parze(&mut self, cel: P, bieg: bool) {
        match &mut self.stan {
            Stan::Idzie { cel: c, bieg: b, po: Po::Para } if *b == bieg => *c = cel,
            _ => self.zacznij(Stan::Idzie { cel, bieg, po: Po::Para }, 20.0),
        }
        self.dl = self.t + 20.0;
    }
    /// Jedzenie podskakuje z `x` na miejsce `cel`.
    /// Z tarciem z `krok_rzeczy` zatrzyma się dokładnie w `cel`.
    fn poloz(&mut self, r: Rzecz, x: f32, cel: f32) {
        self.rzecz = Some(NaEkranie { r, zabawa: None, x, y: self.y + 4.0 * self.s, z: 0.0, v: ((cel - x) * 1.7, 0.0, 200.0), obrot: 0.0, w_rece: false, skala: 1.0, wiek: 0.0, kopniecia: 0, pocisk: None, rozprysk: 0.0 });
    }
    /// Idzie do tego, co przed nim leży, i zjada.
    fn zjedz(&mut self) {
        self.zacznij(Stan::Idzie { cel: (self.x, self.y), bieg: false, po: Po::Rzecz }, 12.0);
    }
    /// Kwestia do drugiego zwierzaka; pusta, gdy gatunek nie ma takiej sekcji.
    fn kwestia(&mut self, sekcja: &str) -> String {
        let lista = teksty::sekcja(self.g.pary, sekcja);
        teksty::losuj(&mut self.worki, &format!("para/{}/{sekcja}", self.g.id), &lista).unwrap_or_default().into()
    }
    pub(super) fn krok_pary(&mut self, g: Gest, dt: f32, c: &mut Cele) {
        let on = self.partner.unwrap_or((self.x + self.kier, self.y));
        self.kier = self.ku(on.0, self.kier);
        c.patrz = self.patrz_na(on);
        let (gada, slucha) = (self.gada(), self.slucha);
        let u = &mut self.uklad;
        let t = self.t;
        match g {
            Gest::Stoi => {}
            Gest::Siedzi => c.siad = 1.0,
            Gest::Cieszy => {
                // Kilka podskoków, a potem już tylko uśmiech.
                c.radosc = 1.0;
                let sila = (3.2 - t).clamp(0.0, 1.0);
                let f = (t * 7.0).sin().abs();
                u.lot = 20.0 * f * sila;
                let g = 0.09 * (1.0 - f).powi(4) * sila;
                (u.sx, u.sy) = (1.0 + g, 1.0 - g);
            }
            Gest::Zly => c.zlosc = 1.0,
            Gest::Smutny => (c.siad, c.smutek) = (1.0, 1.0),
            Gest::Czai => {
                let k = (t * 5.0).min(1.0);
                (u.sx, u.sy) = (1.0 + 0.07 * k, 1.0 - 0.12 * k);
                u.dx = k * (3.0 * (t * 24.0).sin() - 6.0 * self.kier);
            }
            Gest::Nie => {
                c.siad = 1.0;
                u.obrot = 6.0 * (t * 11.0).sin() * (1.6 - t).clamp(0.0, 1.0);
            }
            Gest::Foch => {
                self.kier = -self.kier;
                (c.siad, c.zlosc, c.mrug, c.patrz) = (1.0, 1.0, 1.0, (1.0, -1.0));
                u.obrot = -6.0 * self.kier * (t * 4.0).min(1.0);
            }
            Gest::Zapasy(drugi) => {
                // Na zmianę: jeden doskakuje, drugi się odchyla. Łapki w górze, miny wesołe.
                let f = (t * 5.2 + if drugi { PI } else { 0.0 }).sin();
                let start = (t * 3.0).min(1.0);
                u.dx = self.kier * start * if f > 0.0 { 30.0 * f } else { 10.0 * f };
                u.lot = start * 13.0 * (t * 10.4).sin().abs();
                u.obrot = self.kier * start * 11.0 * f;
                c.slupek = start * 0.8;
                c.lapki = (0.5 + 0.5 * f, 0.5 - 0.5 * f);
                c.radosc = 0.7;
                if fastrand::f32() < dt * 2.5 {
                    // Nad głowami, bo na pyszczku zasłaniałaby minę.
                    self.znak(Znak::Gwiazdka, OS + 50.0 * self.kier, los(35.0, 65.0));
                }
            }
            Gest::Klap => {
                (c.siad, c.radosc) = (1.0, if t > 1.0 { 0.7 } else { 0.0 });
                let k = (t / 0.35).min(1.0);
                u.lot = 26.0 * (k * PI).sin().max(0.0);
                u.sy = 1.0 - 0.16 * ((t - 0.35) * 9.0).clamp(0.0, PI).sin();
                u.sx = 2.0 - u.sy;
                c.mrug = (t < 0.9) as u8 as f32;
            }
            Gest::Tuli => {
                (c.siad, c.radosc) = (1.0, 0.9);
                u.obrot = self.kier * 7.0 * (t * 2.5).min(1.0) + 1.5 * (t * 2.2).sin();
                if fastrand::f32() < dt * 1.6 {
                    self.znak(Znak::Serce, los(80.0, 170.0), los(40.0, 70.0));
                }
            }
        }
        // Mówiący kołysze się do słów, a słuchający co chwilę potakuje; pokłócony się odchyla.
        if matches!(g, Gest::Stoi | Gest::Siedzi | Gest::Smutny | Gest::Zly) {
            let skinienie = ((t * 0.7).fract() * 3.0).min(1.0);
            let strona = if g == Gest::Zly { -1.0 } else { 1.0 };
            self.uklad.obrot = self.kier * (gada * (1.5 + 2.5 * (t * 5.5).sin()) + slucha * strona * 5.0 * (skinienie * PI).sin());
        }
        // Widać, kto mówi: rusza pyszczkiem przez pierwszą część dymka.
        if self.dymek.as_ref().is_some_and(|d| d.wiek < d.zostalo) {
            c.pysk = 0.45 + 0.5 * (t * 13.0).sin() * (t * 4.3).cos();
        }
        if self.t >= self.dl {
            self.zacznij(Stan::Siedzi, los(1.0, 3.0));
        }
    }
}

#[derive(Clone, PartialEq, Debug)]
enum Krok {
    /// Podchodzi do drugiego na tyle pikseli (między środkami), a gdy daleko, spotykają się w połowie drogi.
    Podejdz(usize, f32),
    Mowi(usize, String, [Gest; 2]),
    Gesty([Gest; 2], f32),
    /// Kto goni i ile razy jeszcze zamienią się rolami.
    Berek(usize, u8),
    /// Kto wygra.
    Zapasy(usize),
    /// Rzuca śnieżką w drugiego.
    Sniezka(usize),
    /// Kto wyciąga jedzenie i kładzie je przed sobą.
    Wyciaga(usize, Rzecz),
    /// Kto je to, co leży przed drugim (albo przed nim samym).
    Je(usize, Rzecz, usize),
    /// O tyle zmienia się przyjaźń.
    Lubi(f32),
    Spia,
}

/// Wspólne zabawy; kolejność jak w `scena`.
pub const SCENY: [&str; 8] = ["Pogadajcie", "Berek", "Zapasy na niby", "Bitwa na śnieżki", "Poczęstunek", "Podroczcie się", "Przytulcie się", "Zdrzemnijcie się"];
pub const SNIEZKI: usize = 3;

pub struct Para {
    /// Jak bardzo się lubią, -1..1.
    pub relacja: f32,
    kroki: VecDeque<Krok>,
    t: f32,
    do_sceny: f32,
    /// Scena, o którą poprosił człowiek.
    na_prosbe: Option<(usize, usize)>,
    /// Od kiedy czekają, aż oba będą wolne.
    czekaja: f32,
    /// Od kiedy stoją jeden na drugim.
    ciasno: f32,
    /// Co który ostatnio jadł od człowieka i ile sekund temu.
    jadl: [(Option<Rzecz>, f32); 2],
    /// Kto patrzył, jak drugi jest głaskany, i za ile coś powie.
    zazdrosny: Option<(usize, f32)>,
    po_zazdrosci: f32,
    cel: P,
    /// Berek: przy tylu pikselach pyszczki się stykają.
    zetkniecie: f32,
    /// W tym berku jest po czym biegać: raz zauważone okna liczą się do końca rundy.
    sa_okna: bool,
}

/// Przy tylu pikselach między środkami najdłuższe miejsca (pyszczek, trąba, uszy) akurat się stykają.
fn zetkniecie(z: &[&mut Silnik; 2], siad: f32, sen: f32) -> f32 {
    let [a, b] = [0, 1].map(|i| z[i].przod_wierszami(siad, sen));
    a.iter().zip(&b).map(|(p, q)| p + q).fold(0.0, f32::max)
}
fn stoja_blisko(a: &Silnik, b: &Silnik) -> bool {
    odl((a.x, a.y), (b.x, b.y)) < 340.0 * a.s * BOK / (a.ust.rozmiar as f32 * a.g.wielkosc)
}

impl Para {
    pub fn nowa(relacja: f32) -> Self {
        Para { relacja, kroki: VecDeque::new(), t: 0.0, do_sceny: 6.0, na_prosbe: None, czekaja: 0.0, ciasno: 0.0, jadl: [(None, 999.0); 2], zazdrosny: None, po_zazdrosci: 0.0, cel: (0.0, 0.0), zetkniecie: 0.0, sa_okna: false }
    }
    pub fn klucz(a: &str, b: &str) -> String {
        if a < b { format!("{a}+{b}") } else { format!("{b}+{a}") }
    }
    pub fn trwa(&self) -> bool {
        !self.kroki.is_empty()
    }
    /// Wspólna zabawa z menu: numer z `SCENY`.
    pub fn popros(&mut self, co: usize) {
        self.popros_od(fastrand::usize(..2), co);
    }
    /// To samo, ale zaczyna `kto`: ten, który o to pytał.
    pub fn popros_od(&mut self, kto: usize, co: usize) {
        self.na_prosbe = Some((kto, co));
    }
    /// Człowiek pogłaskał jednego; drugi może się poczuć pominięty.
    pub fn poglaskany(&mut self, kto: usize) {
        if self.kroki.is_empty() && self.po_zazdrosci <= 0.0 && self.zazdrosny.is_none() && fastrand::f32() < 0.5 {
            self.zazdrosny = Some((1 - kto, 3.0));
        }
    }

    pub fn krok(&mut self, z: [&mut Silnik; 2], dt: f32) {
        let [a, b] = z;
        a.nie_pyta_po(b);
        b.nie_pyta_po(a);
        // Patrzą sobie w oczy, a nie na łapki.
        let oczy = |z: &Silnik| Some((z.x, z.y - 105.0 * z.s));
        (a.partner, b.partner) = (oczy(b), oczy(a));
        // Stoją blisko, więc i poza sceną mówią po kolei: kto zaczął później (np. powitanie), poczeka, aż zniknie dymek drugiego.
        let blisko = stoja_blisko(a, b);
        let zostaje = |d: &Dymek| d.czeka() || d.karta.is_some();
        if blisko
            && let (Some(p), Some(q)) = (&a.dymek, &b.dymek)
            && p.wiek.min(q.wiek) < 0.3
            && !p.slowa()
            && !q.slowa()
            && !(zostaje(p) && zostaje(q))
        {
            // Pytanie, lista i obrazki zostają na wierzchu: w kolejce zostałby z nich sam tekst.
            let z = if !zostaje(p) && (zostaje(q) || p.wiek < q.wiek) { &mut *a } else { &mut *b };
            if let Some(d) = z.dymek.take()
                && (d.wazny || z.kolejka.is_empty())
            {
                z.kolejka.insert(0, (d.tekst, d.wazny));
            }
        }
        (a.slucha, b.slucha) = if blisko { (b.gada(), a.gada()) } else { (0.0, 0.0) };
        // Kursor i okna rusza naraz tylko jeden, a dwa obrazki mogłyby stanąć w tym samym rogu.
        let zajete = |z: &Silnik| z.obrazki.odbitka.is_some() || matches!(z.stan, Stan::TrzymaKursor { .. } | Stan::Ciagnie { .. } | Stan::Wciska { .. } | Stan::Idzie { po: Po::Kursor | Po::Ciagnij(..) | Po::Minimalizuj(_), .. });
        (a.drugi_psoci, b.drugi_psoci) = (zajete(b), zajete(a));
        let rog = |z: &Silnik| match z.stan {
            Stan::Idzie { cel, po: Po::Film, .. } => Some(cel.0),
            Stan::Oglada => Some(z.x),
            _ => None,
        };
        (a.rog_drugiego, b.rog_drugiego) = (rog(b), rog(a));
        let mut z = [a, b];
        self.po_zazdrosci -= dt;
        for (i, j) in self.jadl.iter_mut().enumerate() {
            j.1 += dt;
            if let Stan::Je(r) = z[i].stan
                && !z[i].para
                && r != z[i].g.picie
            {
                *j = (Some(r), 0.0);
                // Choćby długo czekali na zabawę, na poczęstunek czekają od nowa.
                self.czekaja = 0.0;
            }
        }
        // Śnieżka od człowieka trafia tego, kto jest na jej drodze, nie tylko tego, od którego ją wziął.
        for k in 0..2 {
            let o = 1 - k;
            if let Some(p) = z[k].leci_sniezka() {
                let w_niego = odl(p, (z[o].x, z[o].y - 75.0 * z[o].s)) < (88.0 * z[o].s).max(48.0) && !matches!(z[o].stan, Stan::Trzymany | Stan::WDomku);
                if (w_niego || z[o].sniezka_w_balwana(p))
                    && let Some(r) = &mut z[k].rzecz
                {
                    r.rozprysk = 0.01;
                }
                if w_niego {
                    z[o].oberwij(p.0);
                }
            }
        }
        if self.na_prosbe.is_some() && self.kroki.is_empty() {
            for z in &mut z {
                z.wyjdz_z_domku();
                z.daj_spokoj();
                z.rzecz = None;
                z.dymek.take_if(|d| !d.wazny && !d.czeka());
            }
        }
        if self.kroki.is_empty() {
            // Zmiana gatunku w połowie sceny wymienia `Para`, a znaki tamtej sceny zostają na zwierzakach.
            if z.iter().any(|z| z.para) {
                self.koniec(&mut z);
            }
            self.moze_cos(&mut z, dt);
            if self.kroki.is_empty() {
                return self.rozsun(&mut z, dt);
            }
            self.t = 0.0;
            for z in &mut z {
                z.wyjdz_z_domku();
                z.para = true;
                z.gest(Gest::Stoi);
            }
        }
        if !z.iter().all(|z| z.gra_w_scenie()) {
            return self.koniec(&mut z);
        }
        let s = (z[0].s + z[1].s) / 2.0;
        let odleglosc = odl((z[0].x, z[0].y), (z[1].x, z[1].y));
        let start = self.t == 0.0;
        self.t += dt;
        let gotowe = match self.kroki[0].clone() {
            Krok::Podejdz(k, odstep) => {
                let o = 1 - k;
                if start {
                    let (ja, on) = ((z[k].x, z[k].y), (z[o].x, z[o].y));
                    let bok = odstep;
                    let kier = if ja.0 < on.0 { -1.0 } else { 1.0 };
                    let daleko = odleglosc > 520.0 * s;
                    let mut srodek = if daleko { z[o].w_ekranie((lerp(ja.0, on.0, 0.5), lerp(ja.1, on.1, 0.5))) } else { on };
                    // Przy krawędzi dymek nie ma się gdzie odsunąć, więc wychodzą trochę na środek.
                    let e = z[o].ekran_przy(srodek);
                    let luz = (460.0 * s).min((e.x1 - e.x0) / 3.0);
                    srodek.0 = srodek.0.clamp(e.x0 + luz, e.x1 - luz);
                    let mut cel = z[k].w_ekranie((srodek.0 + kier * bok, srodek.1));
                    if (cel.0 - srodek.0).abs() < bok * 0.8 {
                        cel = z[k].w_ekranie((srodek.0 - kier * bok, srodek.1));
                    }
                    z[k].idz_w_parze(cel, odleglosc > 420.0 * s);
                    if (srodek.0 - on.0).abs() > 30.0 * s || daleko || z[o].na_dole(on).1 - on.1 > 30.0 * s {
                        z[o].idz_w_parze(srodek, daleko);
                    }
                }
                for z in &mut z {
                    if z.stoi_w_parze() {
                        z.gest(Gest::Stoi);
                    }
                }
                z.iter().all(|z| z.stoi_w_parze())
            }
            Krok::Mowi(k, tekst, gesty) => {
                if start && !tekst.is_empty() {
                    z[k].mow(tekst.clone());
                    // W rozmowie odpowiedź pada szybciej, niż znika zwykły dymek.
                    if let Some(d) = z[k].dymek.as_mut().filter(|d| !d.wazny) {
                        d.zostalo -= 0.9;
                    }
                }
                for (z, g) in z.iter_mut().zip(gesty) {
                    z.gest(g);
                }
                tekst.is_empty() || self.t > 0.5 && z[k].dymek.is_none()
            }
            Krok::Gesty(gesty, ile) => {
                for (z, g) in z.iter_mut().zip(gesty) {
                    z.gest(g);
                }
                self.t > ile
            }
            Krok::Berek(k, zmiany) => {
                let o = 1 - k;
                let (goni, ucieka) = ((z[k].x, z[k].y), (z[o].x, z[o].y));
                let strona = if goni.0 < ucieka.0 { 1.0 } else { -1.0 };
                let czeka = z[o].stoi_w_parze() && !start;
                if start {
                    (self.zetkniecie, self.sa_okna) = (zetkniecie(&z, 0.0, 0.0), false);
                }
                let ucieczki = z[o].ucieczki(self.zetkniecie);
                self.sa_okna |= !ucieczki.is_empty();
                // Gdy jest po czym biegać, ucieka dłużej i odpoczywa dopiero na oknie.
                let (dlugo, odpocznie) = if self.sa_okna { (6.0, z[o].na_jakims_oknie()) } else { (0.0, true) };
                let w_locie = z.iter().any(|z| z.w_powietrzu());
                if z[o].w_powietrzu() {
                    // Skoku nie przerywa.
                } else if self.t > 5.0 + dlugo || odpocznie && odleglosc > if czeka { 220.0 } else { 400.0 } * s {
                    // Daleko uciekł: staje i podskakuje, a po chwili daje się złapać.
                    z[o].gest(Gest::Cieszy);
                } else {
                    if start || czeka || odl(ucieka, self.cel) < 45.0 * s {
                        // Z kilku losowych miejsc wybiera to najdalej od goniącego, najchętniej nie przez niego.
                        let cele = (0..6).map(|_| z[o].w_ekranie((ucieka.0 + los(-600.0, 600.0) * s, ucieka.1 + los(-180.0, 180.0) * s)));
                        let ocena = |p: P| odl(p, goni) - if (p.0 - ucieka.0) * strona < 0.0 { 400.0 * s } else { 0.0 };
                        // Okna są ciekawsze niż podłoga.
                        let cele: Vec<_> = if ucieczki.is_empty() || fastrand::f32() < 0.2 { cele.map(|p| z[o].na_ziemi(p)).collect() } else { ucieczki };
                        self.cel = cele.into_iter().max_by(|p, q| ocena(*p).total_cmp(&ocena(*q))).unwrap();
                    }
                    z[o].goni_w_parze(self.cel, true);
                }
                // Obok uciekającego może już nie być okna, wtedy podchodzi z drugiej strony.
                let obok = |k: f32| (ucieka.0 - k * strona * self.zetkniecie, ucieka.1 + 2.0);
                let na_rowni = |p: P| z[k].na_ziemi(p).1 - ucieka.1 < 40.0 * s;
                let przy_nim = if na_rowni(obok(1.0)) || !na_rowni(obok(-1.0)) { obok(1.0) } else { obok(-1.0) };
                // Gdy drugi stoi tuż za stykiem monitorów, bliżej się nie da.
                let blizej_nie = odleglosc < self.zetkniecie + 70.0 * s && odl(goni, z[k].w_ekranie(przy_nim)) < 12.0 * s;
                let zlapany = !w_locie && self.t > 1.6 && (odleglosc < self.zetkniecie + 14.0 * s || blizej_nie) || self.t > 15.0 + dlugo;
                if zlapany || self.t > 2.7 && self.t - dt <= 2.7 {
                    // Dwa dymki naraz by na siebie zachodziły, więc jeden milknie, zanim odezwie się drugi.
                    for d in z.iter_mut().filter_map(|z| z.dymek.as_mut()) {
                        d.zostalo = d.zostalo.min(0.2);
                    }
                }
                if start {
                    let t = z[k].kwestia("goni");
                    z[k].mow(t);
                } else if self.t > 3.0 && self.t - dt <= 3.0 {
                    let t = z[o].kwestia("ucieka");
                    z[o].mow(t);
                }
                if self.t < 0.7 {
                    z[k].gest(Gest::Czai);
                } else if !z[k].w_powietrzu() {
                    // Dużo szybszy najpierw się tylko skrada, inaczej zabawa trwałaby sekundę. Staje obok, nie na drugim.
                    let bieg = z[k].g.tempo < 1.9 * z[o].g.tempo || self.t > 4.0;
                    let cel = z[k].na_ziemi(przy_nim);
                    z[k].goni_w_parze(cel, bieg);
                }
                if zlapany {
                    let g = if k == 0 { [Gest::Cieszy, Gest::Klap] } else { [Gest::Klap, Gest::Cieszy] };
                    let mut dalej = vec![Krok::Gesty(g, 1.6)];
                    if zmiany > 0 {
                        dalej.push(Krok::Berek(o, zmiany - 1));
                    }
                    for (i, d) in dalej.into_iter().enumerate() {
                        self.kroki.insert(1 + i, d);
                    }
                }
                zlapany
            }
            Krok::Zapasy(k) => {
                let koniec = self.t > 3.4;
                if !koniec {
                    z[0].gest(Gest::Zapasy(false));
                    z[1].gest(Gest::Zapasy(true));
                } else {
                    let (w, p) = (z[k].kwestia("wygrana"), z[1 - k].kwestia("przegrana"));
                    let g = if k == 0 { [Gest::Cieszy, Gest::Klap] } else { [Gest::Klap, Gest::Cieszy] };
                    self.kroki.insert(1, Krok::Mowi(k, w, g));
                    self.kroki.insert(2, Krok::Mowi(1 - k, p, [Gest::Siedzi; 2]));
                }
                koniec
            }
            Krok::Sniezka(_) if !z.iter().all(|z| z.zima) => true,
            Krok::Sniezka(k) => {
                let o = 1 - k;
                if start {
                    z[k].cel_rzutu = Some((z[o].x, z[o].y - 75.0 * z[o].s));
                    z[k].zacznij(Stan::Rzuca { rzucona: false }, 1.6);
                }
                if z[o].stoi_w_parze() {
                    let g = z[o].ktory_gest();
                    z[o].gest(g);
                }
                let trafiony = z[k].rzecz.as_ref().is_some_and(|r| r.r == Rzecz::Sniezka && r.rozprysk > 0.0);
                if trafiony && z[o].stan != Stan::Para(Gest::Klap) {
                    for _ in 0..7 {
                        let x = OS + z[o].kier * los(10.0, 60.0);
                        z[o].znak(Znak::Snieg, x, los(60.0, 120.0));
                    }
                    z[o].gest(Gest::Klap);
                }
                if z[k].stoi_w_parze() {
                    z[k].gest(Gest::Cieszy);
                }
                self.t > 2.6 && z[k].stoi_w_parze()
            }
            Krok::Wyciaga(k, r) => {
                if start {
                    // W połowie drogi, żeby nie schowało się pod żadnym z nich.
                    let (x, cel) = (z[k].x, (z[0].x + z[1].x) / 2.0);
                    z[k].poloz(r, x, cel);
                }
                if let Some(r) = &mut z[k].rzecz {
                    r.skala = (self.t * 4.0).min(1.0);
                }
                for z in &mut z {
                    z.gest(Gest::Siedzi);
                }
                self.t > 0.5
            }
            Krok::Je(k, r, od) => {
                if start {
                    let skad = z[od].rzecz.take().map_or(z[od].x, |r| r.x);
                    let cel = z[k].x + z[k].kier * 78.0 * z[k].s;
                    z[k].poloz(r, skad, if k == od { skad } else { cel });
                    z[k].zjedz();
                    // Dobrzy koledzy jedzą razem.
                    if k != od && self.relacja > 0.25 {
                        let x = z[od].x;
                        let cel = x + z[od].kier * 78.0 * z[od].s;
                        z[od].poloz(r, x, cel);
                        z[od].zjedz();
                    }
                }
                // Kto nie je, patrzy z taką miną, z jaką skończył rozmowę.
                if z[1 - k].stoi_w_parze() {
                    let g = z[1 - k].ktory_gest();
                    z[1 - k].gest(g);
                }
                self.t > 1.0 && z.iter().all(|z| z.stoi_w_parze())
            }
            Krok::Lubi(ile) => {
                self.relacja = (self.relacja + ile).clamp(-1.0, 1.0);
                for z in &mut z {
                    z.dl = z.t + 0.6;
                }
                true
            }
            Krok::Spia => {
                for z in &mut z {
                    z.para = false;
                    z.zacznij(Stan::Spi, los(30.0, 50.0));
                }
                return self.koniec(&mut z);
            }
        };
        if gotowe {
            self.kroki.pop_front();
            self.t = 0.0;
        } else if self.t > 24.0 {
            // Coś stanęło na drodze: nie czekają na siebie bez końca.
            self.kroki.clear();
        }
        if self.kroki.is_empty() {
            self.koniec(&mut z);
        }
    }
    /// Dwa zwierzaki nie stoją jeden na drugim: jeden odchodzi kawałek dalej.
    fn rozsun(&mut self, z: &mut [&mut Silnik; 2], dt: f32) {
        let s = (z[0].s + z[1].s) / 2.0;
        let stoja = z.iter().all(|z| matches!(z.stan, Stan::Stoi | Stan::Siedzi | Stan::Spi | Stan::Tanczy(_) | Stan::Oglada));
        let blisko = (z[0].x - z[1].x).abs() < 85.0 * s && (z[0].y - z[1].y).abs() < 60.0 * s;
        self.ciasno = if stoja && blisko { self.ciasno + dt } else { 0.0 };
        if self.ciasno > 1.5 {
            self.ciasno = 0.0;
            let k = (z[0].stan == Stan::Spi) as usize;
            let kier = if z[k].x > z[1 - k].x { 1.0 } else { -1.0 };
            let dalej = |z: &Silnik, kier: f32| z.w_ekranie((z.x + kier * 190.0 * s, z.y));
            let mut cel = dalej(z[k], kier);
            if (cel.0 - z[k].x).abs() < 100.0 * s {
                cel = dalej(z[k], -kier);
            }
            let po = if z[k].stan == Stan::Oglada { Po::Film } else { Po::Nic };
            z[k].zacznij(Stan::Idzie { cel, bieg: false, po }, 8.0);
        }
    }
    fn koniec(&mut self, z: &mut [&mut Silnik; 2]) {
        self.kroki.clear();
        self.do_sceny = los(20.0, 70.0);
        for z in z {
            if z.stoi_w_parze() && z.rzecz.as_ref().is_some_and(|r| r.rozprysk <= 0.0) {
                // Scena się urwała, a jedzenie leży: zjada je ten, kto je wyciągnął.
                z.zjedz();
            }
            (z.para, z.czeka_na_pare) = (false, false);
            z.cel_rzutu = None;
        }
    }

    /// Wybiera następną scenę, jeśli oba mają czas.
    fn moze_cos(&mut self, z: &mut [&mut Silnik; 2], dt: f32) {
        self.do_sceny -= dt;
        if let Some((kto, co)) = self.na_prosbe.take() {
            self.kroki = self.scena(z, kto, co).into();
            return;
        }
        // Mają na coś ochotę, ale jeden kończy swoje sprawy: drugi chwilę poczeka, zamiast iść w swoją stronę.
        let zajety = |z: &Silnik| matches!(z.stan, Stan::Spi | Stan::Oglada | Stan::Tanczy(_)) || z.zly() || z.foch > 0.0;
        let chca = self.do_sceny <= 0.0 || self.zazdrosny.is_some_and(|(_, za)| za < 0.0) || self.jadl.iter().any(|j| j.0.is_some());
        self.czekaja = if chca { self.czekaja + dt } else { 0.0 };
        let czekaja = chca && self.czekaja < 25.0 && !z.iter().any(|z| zajety(z));
        // Oba śpią u siebie: niech śpią.
        if z.iter().all(|z| z.w_domku()) {
            return;
        }
        for z in z.iter_mut() {
            z.czeka_na_pare = czekaja;
        }
        if self.czekaja > 60.0 {
            self.do_sceny = los(20.0, 60.0);
        }
        // Jeden dostał jeść, a drugi nie: od przyjaciela dostanie kęs, rywal zje przy nim z rozmachem.
        for k in 0..2 {
            let o = 1 - k;
            let (r, temu) = self.jadl[k];
            if let Some(r) = r
                && (5.0..40.0).contains(&temu)
                // Zapach jedzenia budzi nawet śpiocha.
                && z[k].wolny()
                && (z[o].wolny_przy_zabawce() || matches!(z[o].stan, Stan::Spi | Stan::WDomku) && z[o].seans.co().is_none() && z[o].foch <= 0.0)
            {
                self.jadl[k].0 = None;
                if self.jadl[o].1 > 60.0 {
                    match &mut z[o].rzecz {
                        Some(r) if r.r == Rzecz::Sniezka => r.rozprysk = 0.01,
                        // Jedzenie położone dla niego zostaje.
                        r => drop(r.take_if(|r| r.zabawa.is_some())),
                    }
                    self.kroki = self.dzieli_sie(z, k, r).into();
                    return;
                }
            }
            if temu > 40.0 {
                self.jadl[k].0 = None;
            }
        }
        if let Some((k, za)) = &mut self.zazdrosny {
            *za -= dt;
            let (k, za) = (*k, *za);
            if za < 0.0 {
                if za < -12.0 {
                    self.zazdrosny = None;
                } else if self.jadl.iter().all(|j| j.0.is_none()) && z.iter().all(|z| z.wolny()) {
                    (self.zazdrosny, self.po_zazdrosci) = (None, los(150.0, 400.0));
                    let t = z[k].kwestia("zazdrosc");
                    let mut g = [Gest::Siedzi; 2];
                    g[k] = Gest::Smutny;
                    let pocieszenie = if self.relacja > 0.0 { Krok::Gesty([Gest::Tuli; 2], 1.8) } else { Krok::Gesty([Gest::Foch; 2], 1.5) };
                    self.kroki = [Krok::Podejdz(k, self.odstep(z, 0)), Krok::Mowi(k, t, g), pocieszenie].into();
                    return;
                }
            }
        }
        // Świeżo nakarmiony najpierw się dzieli: losowa zabawa nie może tego uprzedzić.
        if self.do_sceny > 0.0 || self.jadl.iter().any(|j| j.0.is_some()) || !z.iter().all(|z| z.wolny()) {
            return;
        }
        let k = fastrand::usize(..2);
        let co = self.losuj_scene(z, k);
        self.kroki = self.scena(z, k, co).into();
    }

    fn dzieli_sie(&mut self, z: &mut [&mut Silnik; 2], k: usize, r: Rzecz) -> Vec<Krok> {
        let o = 1 - k;
        let mut s = vec![Krok::Podejdz(o, self.odstep(z, 4)), Krok::Wyciaga(k, r)];
        if self.relacja < -0.15 && fastrand::f32() < 0.6 {
            // Rywal nie częstuje, tylko się droczy.
            let t = z[k].kwestia("nie_lubi");
            let mut g = [Gest::Stoi; 2];
            (g[k], g[o]) = (Gest::Cieszy, Gest::Smutny);
            s.extend([Krok::Mowi(k, t, g), Krok::Je(k, r, k), Krok::Lubi(-0.02)]);
            return s;
        }
        let czestuje = z[k].kwestia("czestuje");
        s.push(Krok::Mowi(k, czestuje, [Gest::Siedzi; 2]));
        s.extend(self.je_albo_nie(z, o, r, k));
        s
    }
    /// `k` częstowany przez `od`: je i dziękuje albo grzecznie odmawia, a wtedy zjada to częstujący.
    fn je_albo_nie(&self, z: &mut [&mut Silnik; 2], k: usize, r: Rzecz, od: usize) -> Vec<Krok> {
        if jada(z[k], r) {
            let t = z[k].kwestia("dziekuje");
            vec![Krok::Je(k, r, od), Krok::Mowi(k, t, [Gest::Siedzi; 2]), Krok::Gesty([Gest::Cieszy; 2], 1.0), Krok::Lubi(0.05)]
        } else {
            let (nie, szkoda) = (z[k].kwestia("odmawia"), z[od].kwestia("co_traci"));
            let mut g = [Gest::Siedzi; 2];
            g[k] = Gest::Nie;
            vec![Krok::Mowi(k, nie, g), Krok::Mowi(od, szkoda, [Gest::Siedzi; 2]), Krok::Je(od, r, od), Krok::Lubi(0.01)]
        }
    }

    /// Od wzajemnej sympatii, charakterów i pory roku zależy, na co mają ochotę.
    fn losuj_scene(&self, z: &[&mut Silnik; 2], k: usize) -> usize {
        let o = 1 - k;
        let (w, r) = (wiez(self.relacja), self.relacja);
        let (p, q) = (z[k].charakter(), z[o].charakter());
        let energia = (p.energia + q.energia) / 2.0;
        let zima = z.iter().all(|z| z.zima);
        let sztuczki = z[k].ust.sztuczki;
        let wagi = [
            4.0,
            if sztuczki { 1.8 * energia } else { 0.0 },
            if sztuczki { 1.0 + (w == Wiez::Rywale) as u8 as f32 } else { 0.0 },
            if zima && z[k].ust.zabawy_na_sniegu { 1.4 } else { 0.0 },
            if r > -0.15 { 1.3 } else { 0.3 },
            if w == Wiez::Rywale { 1.6 } else { 0.0 },
            if r > 0.25 { 1.3 } else { 0.0 },
            if r > 0.4 { 0.5 * (p.spioch + q.spioch) / 2.0 } else { 0.0 },
        ];
        let mut los_ = fastrand::f32() * wagi.iter().sum::<f32>();
        wagi.iter().position(|x| { los_ -= x; los_ < 0.0 }).unwrap_or(0)
    }
    /// Ile pikseli między środkami: tyle, żeby się nie zasłaniali, i trochę luzu zależnie od zabawy i sympatii.
    fn odstep(&self, z: &[&mut Silnik; 2], co: usize) -> f32 {
        let luz = match (co, wiez(self.relacja)) {
            (3, _) => 150.0,
            (4, _) => 42.0,
            (2, _) => 18.0,
            // Do snu i przytulania policzek w policzek.
            (6 | 7, _) => -8.0,
            (_, Wiez::Rywale) => 40.0,
            (_, Wiez::Znajomi) => 26.0,
            (_, Wiez::Koledzy) => 16.0,
            (_, Wiez::Przyjaciele) => 8.0,
        };
        let (siad, sen) = (if matches!(co, 1 | 2 | 3 | 5) { 0.0 } else { 1.0 }, (co == 7) as u8 as f32);
        zetkniecie(z, siad, sen) + luz * (z[0].s + z[1].s) / 2.0
    }
    fn scena(&mut self, z: &mut [&mut Silnik; 2], k: usize, co: usize) -> Vec<Krok> {
        let o = 1 - k;
        let (w, r) = (wiez(self.relacja), self.relacja);
        let (p, q) = (z[k].charakter(), z[o].charakter());
        let mut s = vec![Krok::Podejdz(k, self.odstep(z, co))];
        let mowi = |z: &mut [&mut Silnik; 2], kto: usize, co: &str, g: [Gest; 2]| Krok::Mowi(kto, z[kto].kwestia(co), g);
        let siedza = [Gest::Siedzi; 2];
        match co {
            0 => {
                let id = format!("{}: ", z[o].g.id);
                let lista: Vec<_> = teksty::sekcja(z[k].g.pary, "rozmowy").into_iter().filter_map(|l| l.strip_prefix(id.as_str())).collect();
                let klucz = format!("para/{}/{}", z[k].g.id, z[o].g.id);
                if let Some((a, b)) = teksty::losuj(&mut z[k].worki, &klucz, &lista).and_then(|l| l.split_once(" | ")) {
                    s.extend([Krok::Mowi(k, a.into(), siedza), Krok::Mowi(o, b.into(), siedza)]);
                }
                s.push(match w {
                    Wiez::Rywale => Krok::Gesty([Gest::Foch; 2], 1.6),
                    Wiez::Przyjaciele => Krok::Gesty([Gest::Tuli; 2], 2.0),
                    _ => Krok::Gesty([Gest::Cieszy; 2], 0.9),
                });
                s.push(Krok::Lubi(0.015));
            }
            1 => {
                s.push(mowi(z, k, "do_zabawy", [Gest::Stoi; 2]));
                s.extend([Krok::Gesty([Gest::Cieszy; 2], 0.7), Krok::Berek(k, 1), Krok::Lubi(0.03)]);
            }
            2 => {
                // Silniejszy charakter wygrywa częściej, ale nie zawsze.
                let kto = if fastrand::f32() < p.upor / (p.upor + q.upor) { k } else { o };
                s.push(mowi(z, k, "walka", [Gest::Stoi; 2]));
                s.extend([Krok::Gesty([Gest::Czai; 2], 0.7), Krok::Zapasy(kto), Krok::Lubi(0.02)]);
            }
            3 => {
                s.push(mowi(z, k, "do_zabawy", [Gest::Stoi; 2]));
                s.extend([Krok::Sniezka(k), Krok::Sniezka(o)]);
                if fastrand::bool() {
                    s.push(Krok::Sniezka(k));
                }
                s.extend([Krok::Gesty([Gest::Cieszy; 2], 1.1), Krok::Lubi(0.02)]);
            }
            4 => {
                // Głodny prosi, a przyjaciel wyciąga coś swojego.
                let mut g = siedza;
                g[k] = Gest::Smutny;
                s.push(mowi(z, k, "glodny", g));
                if r > 0.0 || fastrand::bool() {
                    let jedzenie = z[o].je();
                    // Częściej trafia w gust, niż pudłuje.
                    let dobre = jedzenie.iter().copied().find(|j| jada(z[k], *j)).filter(|_| fastrand::f32() < 0.7);
                    let co = dobre.unwrap_or(jedzenie[fastrand::usize(..jedzenie.len())]);
                    s.extend([Krok::Wyciaga(o, co), mowi(z, o, "czestuje", siedza)]);
                    s.extend(self.je_albo_nie(z, k, co, o));
                } else {
                    s.extend([mowi(z, o, "nie_lubi", g), Krok::Lubi(-0.02)]);
                }
            }
            5 => {
                s.push(mowi(z, k, "nie_lubi", [Gest::Zly; 2]));
                s.extend([mowi(z, o, "nie_lubi", [Gest::Zly; 2]), Krok::Gesty([Gest::Foch; 2], 1.8)]);
                // Dwa droczące się zwierzaki w końcu się do siebie przekonują.
                if fastrand::f32() < 0.4 {
                    s.push(Krok::Lubi(-0.02));
                } else {
                    s.extend([Krok::Gesty([Gest::Cieszy; 2], 1.0), Krok::Lubi(0.03)]);
                }
            }
            6 => {
                s.push(mowi(z, k, "lubi", siedza));
                s.extend([Krok::Gesty([Gest::Tuli; 2], 3.0), Krok::Lubi(0.03)]);
            }
            _ => {
                s.push(mowi(z, k, "spi_razem", siedza));
                s.extend([Krok::Lubi(0.03), Krok::Spia]);
            }
        }
        s
    }
}
/// Od czego zaczyna się znajomość tych dwóch.
pub fn na_poczatek(a: &str, b: &str) -> f32 {
    relacje::poczatkowa(a, b)
}

#[cfg(test)]
#[path = "para_los.rs"]
mod losowo;
#[cfg(test)]
mod testy {
    use super::super::testy::*;
    use super::*;

    fn dwa(a: &str, b: &str) -> [Silnik; 2] {
        [(a, 500.0), (b, 1100.0)].map(|(id, x)| {
            let u = Ustawienia { gatunek: id.into(), ..Default::default() };
            let mut z = Silnik::nowy(u, Default::default(), 1.0, (x, 900.0), (x, 1026.0));
            z.zima = true;
            z
        })
    }
    /// Prowadzi scenę do końca; `co` dostaje oba zwierzaki po każdym kroku.
    fn graj(p: &mut Para, z: &mut [Silnik; 2], sekund: f32, mut co: impl FnMut(&mut Para, &mut [Silnik; 2], f32)) {
        let mut sw = Atrapa::default();
        let we = Wejscie { dt: 0.02, kursor: (60.0, 60.0), lewy: false, bezczynny: 0.0, ekrany: EKRANY.to_vec() };
        for i in 0..(sekund / 0.02) as usize {
            for z in z.iter_mut() {
                z.krok(&we, &mut sw);
            }
            let [a, b] = z;
            p.krok([a, b], 0.02);
            co(p, z, i as f32 * 0.02);
        }
    }
    #[test]
    fn kazda_zabawa_dochodzi_do_konca() {
        for (a, b) in [("pies", "kot"), ("zolw", "leniwiec"), ("slon", "mysz"), ("sowa", "sowa")] {
            for co in 0..SCENY.len() {
                let (mut p, mut z) = (Para::nowa(na_poczatek(a, b)), dwa(a, b));
                p.do_sceny = f32::MAX;
                p.popros(co);
                let (mut trwala, mut dlugo) = (0.0, 0.0);
                graj(&mut p, &mut z, 90.0, |p, z, t| {
                    p.do_sceny = f32::MAX;
                    if p.trwa() {
                        (trwala, dlugo) = (trwala + 0.02, t);
                        assert!(z.iter().any(|z| z.dymek.is_none()), "{a}+{b} {}: mówią naraz", SCENY[co]);
                    }
                });
                assert!(trwala > 1.0 && dlugo < 75.0, "{a}+{b} {}: {trwala} {dlugo}", SCENY[co]);
                assert!(!p.trwa() && z.iter().all(|z| !z.para && !matches!(z.stan, Stan::Para(_))), "{a}+{b} {}", SCENY[co]);
            }
        }
    }
    /// Przy rozmowie pyszczki się nie zasłaniają i nikt się nie przekręca, także przy dużej różnicy wzrostu.
    #[test]
    fn rozmawiaja_prosto_i_obok_siebie() {
        for (a, b) in [("zyrafa", "mysz"), ("slon", "papuga"), ("zolw", "kot"), ("krokodyl", "zaba")] {
            let (mut p, mut z) = (Para::nowa(-0.5), dwa(a, b));
            p.popros(0);
            let mut gadaly = 0.0;
            graj(&mut p, &mut z, 20.0, |_, z, _| {
                if z.iter().all(|z| z.stan == Stan::Para(Gest::Siedzi)) {
                    gadaly += 0.02;
                    assert!(z.iter().all(|z| z.uklad.obrot.abs() < 12.0), "{a}+{b} przekręcone");
                    let [p, q] = z;
                    let luz = (p.x - q.x).abs() - zetkniecie(&[p, q], 1.0, 0.0);
                    assert!(luz > 0.0, "{a}+{b} zachodzą na siebie: {luz}");
                }
            });
            assert!(gadaly > 4.0, "{a}+{b} rozmawiały {gadaly} s");
        }
    }
    #[test]
    fn blisko_siebie_witaja_sie_po_kolei() {
        // W ziarnach 1, 104 i 376 drugi odchodzi, zanim zdąży odpowiedzieć: z daleka może już mówić razem z pierwszym.
        for n in (0..20).chain([104, 376]) {
            fastrand::seed(n);
            let (mut p, mut z) = (Para::nowa(0.5), dwa("pies", "kot"));
            z[1].x = z[0].x + 120.0;
            let mut slowa = vec![];
            for (z, t) in z.iter_mut().zip(["Hau!", "Miau!"]) {
                z.dymek = None;
                z.mow(t);
            }
            let mut blisko = true;
            graj(&mut p, &mut z, 8.0, |_, z, _| {
                blisko &= stoja_blisko(&z[0], &z[1]);
                let widac: Vec<_> = z.iter().filter_map(|z| z.dymek.as_ref()).map(|d| d.tekst.clone()).collect();
                assert!(widac.len() < 2 || !blisko, "ziarno {n}: {widac:?}");
                slowa.extend(widac);
            });
            slowa.dedup();
            assert_eq!(slowa[..2], ["Hau!", "Miau!"], "ziarno {n}");
        }
    }
    #[test]
    fn glaskanie_i_podnoszenie_przerywaja_scene() {
        for podnies in [false, true] {
            let (mut p, mut z) = (Para::nowa(0.5), dwa("pies", "lis"));
            p.popros(2);
            graj(&mut p, &mut z, 4.0, |_, _, _| {});
            assert!(p.trwa());
            if podnies { z[1].chwyc() } else { z[1].poglaszcz() }
            graj(&mut p, &mut z, 0.1, |_, _, _| {});
            assert!(!p.trwa() && !z[0].para && !z[1].para);
        }
    }
    #[test]
    fn nakarmiony_dzieli_sie_z_przyjacielem() {
        // Piesek dostaje kość: lew zje, a owieczka grzecznie odmówi.
        for (kto, zje, n) in [("lew", true, 1), ("owieczka", false, 2)] {
            fastrand::seed(n);
            let (mut p, mut z) = (Para::nowa(0.8), dwa("pies", kto));
            p.do_sceny = f32::MAX;
            graj(&mut p, &mut z, 3.0, |_, _, _| {});
            z[0].daj(Rzecz::Kosc, None);
            let mut jadl = [0.0; 2];
            graj(&mut p, &mut z, 60.0, |p, z, _| {
                if matches!(p.kroki.front(), Some(Krok::Je(..))) {
                    assert!((z[1].x - z[0].x) * z[0].kier > 0.0 && (z[0].x - z[1].x) * z[1].kier > 0.0, "{kto}: je tyłem do drugiego");
                }
                for (i, z) in z.iter().enumerate() {
                    if p.trwa() && matches!(z.stan, Stan::Je(Rzecz::Kosc)) {
                        jadl[i] += 0.02;
                    }
                }
            });
            // Przyjaciel je razem z nim, a gdy ten drugi odmówi, zjada sam.
            assert_eq!((jadl[0] > 1.0, jadl[1] > 1.0), (true, zje), "{kto} {jadl:?}");
        }
    }
    #[test]
    fn dzielenie_sie_wyprzedza_losowa_zabawe() {
        for n in 0..12 {
            fastrand::seed(n);
            let (mut p, mut z) = (Para::nowa(0.7), dwa("krolik", "swinka"));
            p.do_sceny = f32::MAX;
            graj(&mut p, &mut z, 3.0, |_, _, _| {});
            let r = z[0].g.jedzenie[0];
            z[0].daj(r, None);
            let mut dostal = false;
            graj(&mut p, &mut z, 45.0, |p, z, _| {
                // Pora na losową zabawę wypada akurat przy misce.
                if !z[0].para && matches!(z[0].stan, Stan::Je(_)) {
                    p.do_sceny = 0.0;
                    // A co drugi raz drugi jest akurat zazdrosny o głaskanie.
                    p.zazdrosny = (n % 2 == 1).then_some((1, 0.0));
                }
                dostal |= z[1].para && z[1].stan == Stan::Je(r);
            });
            assert!(dostal, "ziarno {n}");
        }
    }
    /// Drugi kończy sztuczkę, ma obok piłkę albo kulę, albo para długo czekała na zabawę: poczęstunek i tak rusza od razu.
    #[test]
    fn dzieli_sie_zaraz_po_jedzeniu() {
        for n in (0..32).chain([171, 251, 343]) {
            fastrand::seed(n);
            let (mut p, mut z) = (Para::nowa(0.7), dwa("krolik", "swinka"));
            p.do_sceny = f32::MAX;
            graj(&mut p, &mut z, 3.0, |_, _, _| {});
            let r = z[0].g.jedzenie[0];
            z[0].daj(r, None);
            let (mut skonczyl, mut po) = (false, None);
            graj(&mut p, &mut z, 60.0, |p, z, _| {
                if !z[0].para && matches!(z[0].stan, Stan::Je(_)) && !skonczyl {
                    skonczyl = true;
                    match n % 4 {
                        0 => z[1].zacznij(Stan::Trik(Trik::Podskoki), 1.5),
                        1 => z[1].rzecz = Some(NaEkranie { r: Rzecz::Pilka, zabawa: Some(Zabawa::Aport), x: 1200.0, y: 1026.0, z: 0.0, v: (0.0, 0.0, 0.0), obrot: 0.0, w_rece: false, skala: 1.0, wiek: 0.0, kopniecia: 0, pocisk: None, rozprysk: 0.0 }),
                        2 => z[1].rzecz = Some(NaEkranie { r: Rzecz::Sniezka, zabawa: Some(Zabawa::Turla), x: 1200.0, y: 1026.0, z: 0.0, v: (0.0, 0.0, 0.0), obrot: 0.0, w_rece: false, skala: 2.0, wiek: 0.0, kopniecia: 0, pocisk: None, rozprysk: 0.0 }),
                        _ => (p.do_sceny, p.czekaja) = (0.0, 40.0),
                    }
                }
                if p.trwa() && po.is_none() {
                    po = Some(p.jadl[0].1);
                }
            });
            assert!(po.is_some_and(|po| po < 10.0), "ziarno {n}: {po:?}");
        }
    }
    /// Jedzenie, po które drugi nie doszedł, nie znika tylko dlatego, że pierwszy zjadł swoje.
    #[test]
    fn jedzenie_drugiego_nie_znika() {
        fastrand::seed(1);
        let (mut p, mut z) = (Para::nowa(0.7), dwa("krolik", "swinka"));
        p.do_sceny = f32::MAX;
        graj(&mut p, &mut z, 3.0, |_, _, _| {});
        let (r, jego) = (z[0].g.jedzenie[0], z[1].g.jedzenie[0]);
        // Zrezygnował i siedzi; bez tego mógłby zasnąć i obudzić się dopiero na poczęstunek.
        z[1].zacznij(Stan::Siedzi, 1e6);
        z[1].poloz(jego, 1200.0, 1200.0);
        z[0].daj(r, None);
        graj(&mut p, &mut z, 45.0, |_, z, _| assert!(z[1].rzecz.as_ref().is_some_and(|q| q.r == jego)));
        assert!(p.jadl[0].1 < 40.0, "pierwszy miał zjeść swoje");
    }
    /// Zjadł i oba poszły do domków: po godzinie nie ma już czym częstować.
    #[test]
    fn dawno_zjedzonym_nie_czestuje() {
        let (mut p, mut z) = (Para::nowa(0.7), dwa("krolik", "swinka"));
        p.do_sceny = f32::MAX;
        graj(&mut p, &mut z, 10.0, |_, _, _| {});
        // Zjedzone dawno, bo oba siedziały w domkach; teraz wyszedł tylko pierwszy.
        (z[0].stan, z[1].stan) = (Stan::Siedzi, Stan::WDomku);
        p.jadl[0] = (Some(z[0].g.jedzenie[0]), 3600.0);
        graj(&mut p, &mut z, 20.0, |p, _, _| assert!(!p.trwa()));
    }
    #[test]
    fn sniezka_od_czlowieka_trafia_drugiego() {
        let (mut p, mut z) = (Para::nowa(0.0), dwa("pies", "kot"));
        p.do_sceny = f32::MAX;
        z[0].rzecz = Some(NaEkranie { r: Rzecz::Sniezka, zabawa: None, x: 900.0, y: 850.0, z: 0.0, v: (900.0, 0.0, 0.0), obrot: 0.0, w_rece: false, skala: 1.0, wiek: 0.0, kopniecia: 0, pocisk: None, rozprysk: 0.0 });
        graj(&mut p, &mut z, 0.6, |_, _, _| {});
        assert!(z[1].trafienia > 0.0 && z[0].trafienia == 0.0);
    }
    #[test]
    fn obrazek_wyciaga_naraz_tylko_jeden() {
        let (mut p, mut z) = (Para::nowa(0.0), dwa("pies", "kot"));
        p.do_sceny = f32::MAX;
        // Ekrany poznaje w pierwszym kroku.
        graj(&mut p, &mut z, 0.1, |_, _, _| {});
        assert!(z[0].wyciagnij_obrazek());
        graj(&mut p, &mut z, 0.1, |_, _, _| {});
        assert!(z[1].drugi_psoci && !z[0].drugi_psoci);
        z[0].poglaszcz();
        graj(&mut p, &mut z, 8.0, |_, _, _| {});
        assert!(!z[1].drugi_psoci, "odbitka już zjechała");
    }
    #[test]
    fn sniezka_rozbija_tez_balwana_drugiego() {
        let (mut p, mut z) = (Para::nowa(0.0), dwa("pies", "kot"));
        (z[1].domek, z[1].balwan) = ((1600.0, 1026.0), 1.0);
        let d = z[1].s * 1.6;
        z[0].rzecz = Some(NaEkranie { r: Rzecz::Sniezka, zabawa: None, x: 1400.0 - 160.0 * d, y: 1026.0 - 60.0 * d, z: 0.0, v: (1500.0, 0.0, 200.0), obrot: 0.0, w_rece: false, skala: 1.0, wiek: 0.0, kopniecia: 0, pocisk: None, rozprysk: 0.0 });
        graj(&mut p, &mut z, 0.3, |_, _, _| {});
        assert!(z[1].balwan == 0.0 && z[1].rozpad > 0.0);
    }
    #[test]
    fn zmiana_gatunku_konczy_scene() {
        let (mut p, mut z) = (Para::nowa(0.5), dwa("pies", "lis"));
        p.popros(2);
        graj(&mut p, &mut z, 4.0, |_, _, _| {});
        assert!(p.trwa() && z[1].para);
        z[0].przeladuj(Ustawienia { gatunek: "kot".into(), ..Default::default() }, 1.0);
        p = Para::nowa(0.0);
        graj(&mut p, &mut z, 0.1, |_, _, _| {});
        assert!(!p.trwa() && !z[0].para && !z[1].para);
    }
    #[test]
    fn wspolna_zabawa_nie_zjada_przypomnienia() {
        let (mut p, mut z) = (Para::nowa(0.5), dwa("pies", "lis"));
        z[0].przypomnij("Leki!".into());
        graj(&mut p, &mut z, 0.1, |_, _, _| {});
        p.popros(1);
        let mut widac = 0.0;
        graj(&mut p, &mut z, 20.0, |_, z, _| widac += if z[0].dymek.as_ref().is_some_and(|d| d.tekst == "Leki!") { 0.02 } else { 0.0 });
        assert!(widac > 2.6, "{widac}");
    }
    #[test]
    fn otwarte_menu_zabiera_kursor() {
        let (mut p, mut z) = (Para::nowa(0.5), dwa("pies", "lis"));
        graj(&mut p, &mut z, 0.1, |_, _, _| {});
        z[1].doszedl(Po::Kursor, &mut Atrapa::default());
        assert!(matches!(z[1].stan, Stan::TrzymaKursor { .. }));
        z[1].zostaw_kursor();
        assert_eq!(z[1].stan, Stan::Siedzi);
    }
    #[test]
    fn w_kinie_kazdy_ma_swoj_rog() {
        for n in 0..20 {
            fastrand::seed(n);
            let (mut p, mut z) = (Para::nowa(0.0), dwa("pies", "kot"));
            p.do_sceny = f32::MAX;
            (z[0].x, z[1].x) = (los(100.0, 1800.0), los(100.0, 1800.0));
            // Jeden rusza od razu, a drugi kończy sztuczkę.
            graj(&mut p, &mut z, 0.1, |_, _, _| {});
            z[n as usize % 2].popis();
            for z in &mut z {
                z.seans.gra = Some(crate::media::Gra { co: crate::media::Co::Film, tytul: "Film".into(), wykonawca: String::new(), okno: 7 });
            }
            graj(&mut p, &mut z, 25.0, |_, _, _| {});
            assert!(z.iter().all(|z| z.stan == Stan::Oglada) && (z[0].x - z[1].x).abs() > 200.0, "{n}: {:?} {}, {:?} {}", z[0].stan, z[0].x, z[1].stan, z[1].x);
        }
        // Nie wiadomo, w którym oknie leci film: siadają tam, gdzie stoją, ale nie jeden na drugim.
        let (mut p, mut z) = (Para::nowa(0.0), dwa("pies", "kot"));
        z[1].x = z[0].x + 10.0;
        z.iter_mut().for_each(|z| z.razem(crate::media::Co::Film));
        graj(&mut p, &mut z, 15.0, |_, _, _| {});
        assert!(z.iter().all(|z| z.stan == Stan::Oglada) && (z[0].x - z[1].x).abs() > 85.0 * z[0].s);
    }
    #[test]
    fn nie_stoja_jeden_na_drugim_i_znajomosc_sie_zmienia() {
        let mut scen = 0;
        for ziarno in 0..8 {
            fastrand::seed(ziarno);
            let (mut p, mut z) = (Para::nowa(0.0), dwa("pies", "kot"));
            p.do_sceny = 5.0;
            z[1].x = z[0].x;
            let (mut razem, mut trwala) = (0.0, false);
            graj(&mut p, &mut z, 900.0, |p, z, _| {
                razem += if (z[0].x - z[1].x).abs() < 40.0 * z[0].s && (z[0].y - z[1].y).abs() < 40.0 * z[0].s { 0.02 } else { 0.0 };
                scen += (p.trwa() && !trwala) as u32;
                trwala = p.trwa();
            });
            assert!(razem < 60.0, "{ziarno}: stały na sobie {razem} s");
            assert!(p.relacja != 0.0);
        }
        // Jeden kwadrans bywa pechowy, więc liczy się średnia.
        assert!((5 * 8..40 * 8).contains(&scen), "{scen} scen przez osiem kwadransów");
    }
}

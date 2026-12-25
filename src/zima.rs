//! Zimowe zabawy: bałwany lepione przez użytkownika, rozwalanie bałwana i odśnieżanie ekranu.
//! Podmoduł silnika, żeby miał dostęp do jego stanu.
use super::*;

/// Od tej wielkości kula zostaje tam, gdzie ją położono; mniejsza jest śnieżką do zabawy.
const DUZA_KULA: f32 = 1.3;
/// Większej nie da się rzucić.
const DO_RZUTU: f32 = 1.7;
const NAJWIEKSZA: f32 = 7.0;
/// Promień śnieżki o skali 1 w jednostkach rysunku.
const PROMIEN: f32 = 15.0;
/// Ile sekund trwa rozpad bałwana.
const ROZPAD: f32 = 0.9;

/// Kule postawione przez użytkownika jedna na drugiej; trzy to gotowy bałwan.
pub struct Budowla {
    /// Środek podstawy na ekranie.
    pub x: f32,
    pub y: f32,
    /// Skale kul od dołu.
    pub kule: Vec<f32>,
    wiek: f32,
    od_kuli: f32,
    rozpad: f32,
}
impl Budowla {
    pub fn gotowy(&self) -> bool {
        self.kule.len() >= 3
    }
    fn promienie(&self) -> Vec<f32> {
        self.kule.iter().map(|k| k * PROMIEN).collect()
    }
    /// Zmienia się tak szybko, że trzeba rysować każdą klatkę.
    pub fn w_ruchu(&self) -> bool {
        self.od_kuli < 1.6 || self.rozpad > 0.0
    }
    /// Obraz i położenie środka podstawy na nim, w pikselach.
    pub fn klatka(&self, s: f32) -> (Pixmap, P) {
        let r = self.promienie();
        let ostatnia = *r.last().unwrap();
        let bok = (r[0] * 1.3).max(r.get(1).map_or(0.0, |r| r * 2.3)) + 8.0 + if self.rozpad > 0.0 { r[0] * 1.6 + 30.0 } else { 0.0 };
        let gora = snieg::wysokosc(&r) + ostatnia * 1.8 + 12.0;
        let mut pm = Pixmap::new(((2.0 * bok) * s) as u32 + 1, ((gora + r[0] * 0.3 + 8.0) * s) as u32 + 1).unwrap();
        let mut p = Plotno::nowe(&mut pm, Transform::from_row(s, 0.0, 0.0, s, bok * s, gora * s));
        if self.rozpad > 0.0 {
            snieg::rozpad(&mut p, &r, self.rozpad, self.gotowy(), bok - r[0] * 0.45);
        } else {
            let stroj = if self.gotowy() { ((self.od_kuli - 0.55) / 0.35).clamp(0.0, 1.0) } else { 0.0 };
            snieg::stos(&mut p, self.wiek, &r, stroj, (-self.od_kuli * 7.0).exp() * (self.od_kuli * 19.0).cos());
        }
        (naklejka(&pm, (1.8 * s).max(1.0)), (bok * s, gora * s))
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum Styl {
    /// Strąca łapką, jak kot.
    Pac,
    /// Pcha nosem jak pług.
    Pcha,
    /// Skacze po oknie, aż wszystko zleci.
    Skok,
}

impl Silnik {
    pub(super) fn krok_zimy(&mut self, dt: f32) {
        self.od_zburzenia += dt;
        self.bez_sniegu = (self.bez_sniegu - dt).max(0.0);
        self.odsniezanie = (self.odsniezanie - dt).max(0.0);
        if self.rozpad > 0.0 {
            self.rozpad += dt / ROZPAD;
            if self.rozpad >= 1.0 {
                self.rozpad = 0.0;
            }
        }
        if self.reakcja > 0.0 {
            self.reakcja -= dt;
            if self.reakcja <= 0.0 {
                self.zareaguj_na_zburzenie();
            }
        }
        for b in &mut self.budowle {
            b.wiek += dt;
            b.od_kuli += dt;
            if b.rozpad > 0.0 {
                b.rozpad += dt / ROZPAD;
            } else if b.wiek > if b.gotowy() { 1500.0 } else { 420.0 } {
                b.rozpad = 0.001;
            }
        }
        self.budowle.retain(|b| b.rozpad < 1.0);
        if !self.zima {
            self.budowle.clear();
            self.odsniezanie = 0.0;
        }
        self.krok_kuli_w_rece(dt);
    }

    /// Wyłączony śnieg znika od razu, razem z tym, co zwierzak właśnie z nim robi.
    pub fn ustaw_zime(&mut self, zima: bool) {
        if !std::mem::replace(&mut self.zima, zima) || zima {
            return;
        }
        let po_kule = self.rzecz.take_if(|r| r.r == Rzecz::Sniezka).is_some();
        self.czastki.retain(|c| !matches!(c.znak, Znak::Snieg | Znak::Platek));
        (self.do_lepienia, self.odwet, self.cel_rzutu) = (false, false, None);
        let zimowe = match self.stan {
            Stan::Lepi | Stan::Rzuca { .. } | Stan::LapiePlatki | Stan::Tarza | Stan::Toczy { .. } | Stan::Odsnieza { .. } | Stan::Czuje(uczucia::Uczucie::Poslizg) => true,
            Stan::Idzie { po, .. } => matches!(po, Po::Kula(_) | Po::Balwan | Po::Podziw(_) | Po::Odsniez(_)) || po_kule && po == Po::Rzecz,
            _ => false,
        };
        if zimowe {
            self.zacznij(Stan::Siedzi, 3.0);
        }
    }

    // ---------- Kula w ręce i bałwan użytkownika ----------
    /// Trzymana kula przesuwana po śniegu nabiera go i rośnie; im większa, tym wolniej.
    fn krok_kuli_w_rece(&mut self, dt: f32) {
        let Some(skala) = self.rzecz.as_ref().filter(|r| r.r == Rzecz::Sniezka && r.w_rece).map(|r| r.skala) else { return };
        let promien = PROMIEN * skala * self.s;
        let zebrane = self.kop(self.kursor, promien.max(16.0 * self.s));
        let obrot = self.v_kursora.0 * dt / promien * 57.3;
        if let Some(r) = &mut self.rzecz {
            r.wiek = 0.0;
            r.skala = (skala + zebrane / (120.0 * self.s.max(0.4) / 0.625 * skala.powf(1.3))).min(NAJWIEKSZA);
            r.obrot += obrot;
        }
        // Dopóki ktoś lepi, zwierzak patrzy i nie odchodzi do swoich spraw.
        if matches!(self.stan, Stan::Siedzi) {
            self.dl = self.dl.max(self.t + 3.0);
        }
    }
    /// Puszczona spokojnie kula zostaje na miejscu albo ląduje na innej. Zwraca false, gdy to zwykła śnieżka.
    pub(super) fn postaw_kule(&mut self) -> bool {
        let Some(r) = self.rzecz.as_ref().filter(|r| r.r == Rzecz::Sniezka && r.w_rece) else { return false };
        let (skala, p, s) = (r.skala, (r.x, r.y), self.s);
        if self.v_kursora.0.hypot(self.v_kursora.1) > 420.0 && skala <= DO_RZUTU {
            return false;
        }
        let promien = PROMIEN * skala;
        let na = self.budowle.iter_mut().find(|b| {
            let r = b.promienie();
            !b.gotowy() && b.rozpad <= 0.0 && (p.0 - b.x).abs() < (r[0] + 14.0) * s && p.1 < b.y && p.1 > b.y - (snieg::wysokosc(&r) + promien + 150.0) * s
        });
        if let Some(b) = na {
            b.kule.push(skala);
            (b.od_kuli, b.wiek) = (0.0, 0.0);
            let (gotowy, x, y, szeroki) = (b.gotowy(), b.x, b.y, b.kule[0] * PROMIEN);
            self.rzecz = None;
            self.od_uwagi = 0.0;
            self.sluch.dodaj(if gotowy { "sukces" } else { "ladowanie" });
            if gotowy && !self.ust.ukryty && self.uwaga(3.0) {
                self.wyjdz_z_domku();
                let bok = if self.x < x { -1.0 } else { 1.0 };
                self.zacznij(Stan::Idzie { cel: (x + bok * (szeroki + 95.0) * s, y), bieg: true, po: Po::Podziw(x) }, 12.0);
            }
            return true;
        }
        if skala < DUZA_KULA {
            return false;
        }
        let e = self.ekran_przy(p);
        // Kula leży na ziemi, a nie wisi środkiem na kursorze.
        let y = (p.1 + promien * 0.95 * s).min(e.y1 - 1.0);
        self.rzecz = None;
        self.od_uwagi = 0.0;
        if self.budowle.len() >= 4 {
            self.budowle.remove(0);
        }
        self.budowle.push(Budowla { x: p.0, y, kule: vec![skala], wiek: 0.0, od_kuli: 0.0, rozpad: 0.0 });
        if skala > 4.0 && !self.ust.ukryty {
            let t = self.ogolne("wielka_kula", "");
            self.mow(t);
        }
        true
    }
    /// Bierze do ręki najwyższą kulę niedokończonego bałwana, żeby ją dotoczyć albo przestawić.
    pub fn chwyc_kule(&mut self, nr: usize) {
        let Some(b) = self.budowle.get_mut(nr) else { return };
        let Some(skala) = b.kule.pop() else { return };
        b.wiek = 0.0;
        if b.kule.is_empty() {
            self.budowle.remove(nr);
        }
        self.sniezka();
        if let Some(r) = &mut self.rzecz {
            r.skala = skala;
        }
    }
    pub fn rozwal_budowle(&mut self, nr: usize) {
        let Some(b) = self.budowle.get_mut(nr).filter(|b| b.rozpad <= 0.0) else { return };
        b.rozpad = 0.001;
        self.sluch.dodaj("rozpad_balwana");
        let x = b.x;
        if !self.ust.ukryty && matches!(self.stan, Stan::Stoi | Stan::Siedzi | Stan::Idzie { po: Po::Nic, .. }) {
            self.kier = if x > self.x { 1.0 } else { -1.0 };
            self.odruch();
        }
    }
    /// Rzucona śnieżka trafia w bałwana (swojego albo tego przy domku).
    pub(super) fn sniezka_w_balwana(&mut self, p: P) -> bool {
        let s = self.s;
        let trafiony = self.budowle.iter().position(|b| {
            let r = b.promienie();
            b.rozpad <= 0.0 && (p.0 - b.x).abs() < (r[0] + 12.0) * s && p.1 < b.y && p.1 > b.y - (snieg::wysokosc(&r) + 14.0) * s
        });
        if let Some(nr) = trafiony {
            self.rozwal_budowle(nr);
            return true;
        }
        let d = s * 1.6;
        self.ma_domek() && (p.0 - (self.domek.0 - 160.0 * d)).abs() < 36.0 * d && (self.domek.1 - 135.0 * d..self.domek.1).contains(&p.1) && self.rozwal_balwana()
    }

    // ---------- Rozwalanie bałwana przy domku ----------
    /// Zwraca false, gdy nie ma czego rozwalać.
    pub fn rozwal_balwana(&mut self) -> bool {
        if self.rozpad > 0.0 || self.balwan < 0.3 {
            return false;
        }
        if self.stan == Stan::Lepi {
            self.stan = Stan::Stoi;
            self.dl = 0.0;
        }
        self.zburzenia = if self.od_zburzenia > 600.0 { 1 } else { self.zburzenia.saturating_add(1) };
        self.od_zburzenia = 0.0;
        self.od_uwagi = 0.0;
        self.balwan = 0.0;
        self.rozpad = 0.001;
        self.sluch.dodaj("rozpad_balwana");
        self.reakcja = 0.7;
        true
    }
    /// Najpierw zdziwienie, potem złość, a na końcu obraza i koniec lepienia; im cierpliwszy, tym później.
    fn zly_od_balwana(&self) -> u8 {
        if self.ust.emocje { (self.charakter().cierpliwosc() as u8).div_ceil(2) } else { 2 }
    }
    fn zareaguj_na_zburzenie(&mut self) {
        if self.ust.ukryty {
            return;
        }
        if self.trzymany() {
            self.reakcja = 0.5;
            return;
        }
        self.wyjdz_z_domku();
        (self.dymek, self.byl_nieobecny) = (None, false);
        self.kier = if self.domek.0 - 160.0 * 1.6 * self.s > self.x { 1.0 } else { -1.0 };
        let zly_od = self.zly_od_balwana();
        self.do_lepienia = self.zburzenia <= zly_od + 1;
        let sekcja = match self.zburzenia {
            n if n < zly_od => {
                self.odruch();
                "balwan_zburzony1"
            }
            n if n == zly_od => {
                self.zacznij(Stan::Zly, 3.0);
                self.zdenerwuj();
                "balwan_zburzony2"
            }
            n if n == zly_od + 1 => {
                self.zacznij(Stan::Zly, 4.0);
                self.zdenerwuj();
                self.odwet = true;
                "balwan_zburzony3"
            }
            _ => {
                self.foch = 3.0 * self.charakter().upor;
                self.zacznij(Stan::Ignoruje, 20.0);
                "balwan_obraza"
            }
        };
        let t = self.ogolne(sekcja, "");
        self.mow(t);
    }

    // ---------- Odśnieżanie ----------
    /// Śnieg nie przybywa, gdy zwierzak sprząta i jeszcze chwilę potem.
    pub fn czysto(&self) -> bool {
        self.odsniezanie > 0.0 || self.bez_sniegu > 0.0
    }
    fn styl_odsniezania(&self) -> Styl {
        match self.g.id {
            "slon" | "hipopotam" | "nosorozec" | "misio" | "krowka" | "dino" | "kapibara" | "panda" => Styl::Skok,
            "kot" | "tygrys" | "lew" | "lampart" | "szop" | "pandka" | "malpka" | "lemur" | "lis" | "fenek" | "wiewiorka" | "chomik" | "mysz" | "surykatka" => Styl::Pac,
            _ => Styl::Pcha,
        }
    }
    /// Idzie zrzucić śnieg z najbliższego okna; `wszystko` = sprząta, aż cały ekran będzie czysty.
    pub fn odsniez(&mut self, wszystko: bool) -> bool {
        let s = self.s;
        if wszystko && self.odsniezanie <= 0.0 {
            self.odsniezanie = 240.0;
            // Pod sufitem nie ma gdzie stanąć, więc nawisy i śnieg z najwyższych okien zlatują od samego tupnięcia.
            for i in 0..self.pokrywy.len() {
                if !self.siegnie(&self.pokrywy[i]) {
                    self.pokrywy[i].zrzuc();
                }
            }
        }
        let prog = if wszystko { 0.1 } else { 0.3 };
        let mut gdzie = None::<(f32, f32, f32, f32)>;
        for w in &self.pokrywy {
            let okno = w.rodzaj == Rodzaj::Okno;
            if w.spada() || w.srednia() < prog || !self.siegnie(w) || !(wszystko || okno) {
                continue;
            }
            let m = (50.0 * s).min((w.x1 - w.x0) / 4.0);
            for (x, kier) in [(w.x0 + m, 1.0), (w.x1 - m, -1.0)] {
                // Najpierw okna: to, co z nich spadnie, posprząta później na dole.
                let koszt = odl((self.x, self.y), (x, w.y)) + if okno { 0.0 } else { 1e5 };
                if gdzie.is_none_or(|g| koszt < g.0) {
                    gdzie = Some((koszt, x, w.y - 1.0, kier));
                }
            }
        }
        let Some((_, x, y, kier)) = gdzie else { return false };
        self.wyjdz_z_domku();
        self.zacznij(Stan::Idzie { cel: (x, y), bieg: true, po: Po::Odsniez(kier) }, 14.0);
        true
    }
    /// Czy zwierzak zmieści się nad tym śniegiem i będzie go tam widać.
    fn siegnie(&self, w: &Warstwa) -> bool {
        w.rodzaj != Rodzaj::Nawis && !w.zaslonieta && w.y > self.ekran_przy(((w.x0 + w.x1) / 2.0, w.y)).y0 + 110.0 * self.s
    }
    pub(super) fn zacznij_odsniezac(&mut self, kier: f32) {
        let styl = self.styl_odsniezania();
        self.zacznij(Stan::Odsnieza { kier, styl }, 60.0);
    }
    pub(super) fn krok_odsniezania(&mut self, dt: f32, kier: f32, styl: Styl, c: &mut Cele) {
        let (s, x, y) = (self.s, self.x, self.y);
        self.kier = kier;
        // Krawędzie dwóch okien bywają tuż obok siebie: zwierzak idzie po najbliższej (z równych po brudniejszej), a zgarnia ze wszystkich.
        let mut pod_lapami: Vec<_> = self.pokrywy.iter_mut().filter(|w| w.rodzaj != Rodzaj::Nawis && !w.spada() && x > w.x0 - 60.0 * s && x < w.x1 + 60.0 * s && (w.y - 1.0 - y).abs() < 45.0 * s).collect();
        pod_lapami.sort_by(|a, b| (a.y - y).abs().total_cmp(&(b.y - y).abs()).then(b.srednia().total_cmp(&a.srednia())));
        let Some((w, obok)) = pod_lapami.split_first_mut() else {
            return self.koniec_odsniezania();
        };
        let okno = w.rodzaj == Rodzaj::Okno;
        dojdz(&mut self.y, w.y - 1.0, 9.0, dt);
        if styl == Styl::Skok && okno {
            self.uklad = uklad_triku(Trik::Podskoki, (self.t / 1.5).min(1.0));
            c.radosc = 0.8;
            if self.t > 1.45 {
                w.zrzuc();
                self.koniec_odsniezania();
            }
            return;
        }
        let f = (self.t * TAU * 1.5).sin();
        let v = 150.0 * self.g.tempo.clamp(0.7, 1.3) * (s / 0.625) * if styl == Styl::Pac { if f > 0.0 { 1.5 } else { 0.35 } } else { 1.0 };
        self.x += kier * v * dt;
        let przed = self.x + kier * 62.0 * s;
        // Na starcie sprząta też to, co ma za plecami.
        let za = if self.t < 0.3 { 100.0 } else { 44.0 } * s;
        let zebrane = w.kop(przed, 34.0 * s) + w.kop(self.x, za);
        for w in obok {
            w.kop(przed, 34.0 * s);
            w.kop(self.x, za);
        }
        // Okno może wystawać poza ekran, a on nie.
        let brzeg = if kier > 0.0 { przed > w.x1 - 6.0 } else { przed < w.x0 + 6.0 } || !self.ekrany.iter().any(|e| przed >= e.x0 && przed < e.x1);
        if brzeg {
            w.kop(przed, 90.0 * s);
        }
        // Na oknie pryzma obsypuje się na bieżąco, na ziemi rośnie aż do ściany.
        self.pryzma = (self.pryzma + zebrane * 0.0016) * if okno { (-2.2 * dt).exp() } else { 1.0 };
        self.pryzma = self.pryzma.min(1.0);
        c.ruch = 1.5;
        self.przebieraj(v * dt);
        c.patrz = (0.7, 0.9);
        if styl == Styl::Pac {
            // Pac, pac: raz jedna łapka, raz druga.
            c.slupek = 1.0;
            c.lapki = if f > 0.0 { (0.75, 0.0) } else { (0.0, 0.75) };
            c.ruch = 0.0;
            self.uklad.obrot = kier * (6.0 + 5.0 * f);
        } else {
            self.uklad.obrot = kier * (8.0 + 2.0 * (self.t * 9.0).sin());
        }
        if zebrane > 1.0 && fastrand::f32() < dt * 26.0 {
            self.znak(Znak::Snieg, los(172.0, 206.0), los(178.0, 206.0));
        }
        if brzeg || self.t > self.dl {
            for _ in 0..12 {
                self.znak(Znak::Snieg, los(165.0, 215.0), los(150.0, 205.0));
            }
            self.koniec_odsniezania();
        }
    }
    pub(super) fn koniec_odsniezania(&mut self) {
        self.pryzma = 0.0;
        if self.odsniezanie > 0.0 {
            // Jeszcze coś spada z okien: poczekaj, aż doleci.
            if self.pokrywy.iter().any(|w| w.spada()) {
                return self.zacznij(Stan::Stoi, 1.0);
            }
            if self.odsniez(true) {
                return;
            }
            self.odsniezanie = 0.0;
            self.bez_sniegu = 300.0;
            // Radosny podskok strąca resztki z brzegów.
            for w in self.pokrywy.iter_mut().filter(|w| w.srednia() > 0.01) {
                w.zrzuc();
            }
            self.zacznij(Stan::Trik(Trik::Podskoki), 1.4);
        } else {
            self.zacznij(Stan::Siedzi, 2.5);
            if fastrand::bool() {
                return;
            }
        }
        let t = self.ogolne("odsniezanie", "");
        self.mow(t);
    }
}

#[cfg(test)]
mod testy_zimy {
    use super::*;
    use crate::silnik::testy::{Atrapa, EKRANY, przez, silnik};

    #[test]
    fn wylaczony_snieg_znika_w_srodku_zabawy() {
        let czysto = |z: &Silnik| z.rzecz.as_ref().is_none_or(|r| r.r != Rzecz::Sniezka) && z.budowle.is_empty() && z.pryzma == 0.0 && !z.czastki.iter().any(|c| matches!(c.znak, Znak::Snieg | Znak::Platek));
        let cel = (EKRANY[0].x0 + 600.0, EKRANY[0].y1);
        let idz = |z: &mut Silnik, po| z.zacznij(Stan::Idzie { cel, bieg: false, po }, 14.0);
        for co in 0..13 {
            let mut z = zimowy();
            let mut sw = Atrapa::default();
            przez(&mut z, &mut sw, 0.2, (900.0, 500.0));
            match co {
                0 => idz(&mut z, Po::Kula(1.0)),
                1 => idz(&mut z, Po::Balwan),
                2 => idz(&mut z, Po::Podziw(cel.0)),
                3 => idz(&mut z, Po::Odsniez(1.0)),
                4 => {
                    z.y = cel.1 - 1.0;
                    z.doszedl(Po::Kula(1.0), &mut sw);
                }
                5 => z.zacznij(Stan::Lepi, 9.0),
                6 => z.zacznij(Stan::Rzuca { rzucona: false }, 1.6),
                7 => z.zacznij(Stan::LapiePlatki, 5.5),
                8 => z.zacznij(Stan::Tarza, 3.4),
                9 => {
                    z.y = cel.1 - 1.0;
                    z.zacznij(Stan::Odsnieza { kier: 1.0, styl: Styl::Pcha }, 8.0);
                }
                10 => z.sniezka(),
                11 => {
                    z.daj(Rzecz::Sniezka, Some(Zabawa::Turla));
                    z.rzecz.as_mut().unwrap().w_rece = false;
                    idz(&mut z, Po::Rzecz);
                }
                _ => z.zacznij(Stan::Czuje(uczucia::Uczucie::Poslizg), 2.0),
            }
            przez(&mut z, &mut sw, if co == 12 { 0.3 } else { 0.9 }, (900.0, 500.0));
            assert!(co != 4 || matches!(z.stan, Stan::Toczy { .. }) && z.rzecz.is_some());
            assert!(co != 9 || matches!(z.stan, Stan::Odsnieza { .. }) && z.pryzma > 0.02);
            z.ustaw_zime(false);
            // Od następnej klatki śniegu nie ma i sam już nie wraca.
            for _ in 0..60 * 20 {
                przez(&mut z, &mut sw, 1.0 / 60.0, (900.0, 500.0));
                assert!(czysto(&z), "{co}: {:?}", z.stan);
            }
        }
    }
    fn zimowy() -> Silnik {
        let mut z = silnik();
        z.zima = true;
        let e = EKRANY[0];
        for (id, rodzaj, x0, x1, y) in [(-1, Rodzaj::Dol, e.x0, e.x1, e.y1), (7, Rodzaj::Okno, e.x0 + 300.0, e.x0 + 900.0, e.y0 + 400.0)] {
            let mut w = Warstwa::nowa(id, rodzaj, x0, x1, y, 1.0);
            w.rosnij(400.0);
            z.pokrywy.push(w);
        }
        z
    }
    /// Po śniegu na oknie schowanym za innym nie chodzi, a przy pełnym sprzątaniu ten śnieg zlatuje sam.
    #[test]
    fn nie_chodzi_po_oknie_ktorego_nie_widac() {
        for zaslonieta in [false, true] {
            let (mut z, mut sw) = (zimowy(), Atrapa::default());
            przez(&mut z, &mut sw, 0.1, (900.0, 500.0));
            z.pokrywy[1].zaslonieta = zaslonieta;
            assert_eq!(z.odsniez(false), !zaslonieta);
            (z.x, z.y) = (600.0, 399.0);
            let na_oknie = (0..40).any(|_| z.tocz_kule() && matches!(z.stan, Stan::Idzie { cel, .. } if cel.1 < 500.0));
            assert_eq!(na_oknie, !zaslonieta);
            assert!(z.odsniez(true));
            assert_eq!(z.pokrywy[1].spada(), zaslonieta);
        }
    }
    #[test]
    fn uzytkownik_lepi_balwana_i_go_rozwala() {
        let (mut z, mut sw) = (zimowy(), Atrapa::default());
        let y = EKRANY[0].y1 - 12.0;
        for nr in 0..3 {
            z.sniezka();
            // Toczenie po śniegu, każda kula w innym miejscu; potem spokojne odłożenie.
            for i in 0..100 {
                przez(&mut z, &mut sw, 0.02, (40.0 + nr as f32 * 400.0 + i as f32 * 4.0, y));
            }
            assert!(z.rzecz.as_ref().unwrap().skala > DUZA_KULA, "kula {nr} za mała: {}", z.rzecz.as_ref().unwrap().skala);
            let gdzie = z.budowle.first().map_or((700.0, y - 20.0), |b| (b.x, b.y - snieg::wysokosc(&b.promienie()) * z.s - 10.0));
            przez(&mut z, &mut sw, 1.0, gdzie);
            z.rzuc();
            assert_eq!(z.budowle.iter().map(|b| b.kule.len()).collect::<Vec<_>>(), [nr + 1]);
        }
        assert!(z.budowle[0].gotowy() && matches!(z.stan, Stan::Idzie { po: Po::Podziw(_), .. }), "stan {:?}", z.stan);
        z.rozwal_budowle(0);
        przez(&mut z, &mut sw, 1.2, (0.0, 0.0));
        assert!(z.budowle.is_empty());
    }
    #[test]
    fn klikanie_kopczyka_nie_przerywa_lepienia() {
        let (mut z, mut sw) = (silnik(), Atrapa::default());
        przez(&mut z, &mut sw, 1.0, (100.0, 100.0));
        z.balwan = 0.0;
        for _ in 0..80 {
            if z.balwan < 0.3 {
                z.ulep_balwana();
            }
            przez(&mut z, &mut sw, 0.5, (100.0, 100.0));
        }
        assert!(z.balwan > 0.3, "{}", z.balwan);
    }
    #[test]
    fn balwan_odbudowany_kilka_razy_potem_obraza() {
        for id in ["kangur", "jez"] {
            let (mut z, mut sw) = (zimowy(), Atrapa::default());
            z.pokrywy.clear();
            z.g = gatunki::znajdz(id).unwrap();
            z.ust.gatunek = id.into();
            let ostatni = z.zly_od_balwana() + 2;
            assert_eq!(ostatni, if id == "jez" { 3 } else { 6 });
            for raz in 1..=ostatni {
                assert!(z.rozwal_balwana(), "raz {raz}");
                assert!(!z.rozwal_balwana());
                let mut ulepiony = false;
                for _ in 0..700 {
                    przez(&mut z, &mut sw, 0.1, (900.0, 100.0));
                    if z.balwan == 1.0 && z.stan != Stan::Lepi {
                        ulepiony = true;
                        break;
                    }
                    if raz == ostatni && z.foch > 0.0 {
                        break;
                    }
                }
                assert_eq!(ulepiony, raz < ostatni, "{id}: raz {raz}, stan {:?}", z.stan);
            }
        }
    }
    #[test]
    fn wylaczone_zabawy_koncza_sprzatanie() {
        let mut z = zimowy();
        assert!(z.odsniez(true) && z.odsniezanie > 0.0);
        z.przeladuj(Ustawienia { zabawy_na_sniegu: false, ..z.ust.clone() }, 1.0);
        assert!(z.odsniezanie == 0.0 && z.stan == Stan::Siedzi && z.zima);
    }
    #[test]
    fn sprzata_az_bedzie_czysto() {
        for (id, obok) in [("kot", 0.0), ("krolik", 0.0), ("krowka", 0.0), ("kot", 14.0), ("krolik", 14.0), ("kot", 0.5)] {
            let (mut z, mut sw) = (zimowy(), Atrapa::default());
            if obok > 0.0 {
                // Drugie okno z krawędzią tuż obok pierwszej.
                let o = z.pokrywy.iter().find(|w| w.rodzaj == Rodzaj::Okno).unwrap();
                let mut w = Warstwa::nowa(99, Rodzaj::Okno, o.x0 - 70.0, o.x1 - 100.0, o.y + obok, 1.0);
                w.rosnij(1e4);
                z.pokrywy.push(w);
            }
            // Okno pod samą górną krawędzią ekranu, nad którym nie ma gdzie stanąć.
            let mut w = Warstwa::nowa(98, Rodzaj::Okno, 100.0, 900.0, EKRANY[0].y0 + 30.0, 1.0);
            w.rosnij(1e4);
            z.pokrywy.push(w);
            z.g = gatunki::znajdz(id).unwrap();
            assert!(z.odsniez(true));
            for _ in 0..2400 {
                przez(&mut z, &mut sw, 0.1, (0.0, 0.0));
                for w in &mut z.pokrywy {
                    w.krok_spadania(0.1);
                }
                z.pokrywy.retain(|w| !w.spada());
                if z.bez_sniegu > 0.0 {
                    break;
                }
            }
            let zostalo: Vec<f32> = z.pokrywy.iter().map(|w| w.srednia()).collect();
            assert!(z.bez_sniegu > 0.0 && zostalo.iter().all(|s| *s < 0.1), "{id} {obok}: {zostalo:?}, stan {:?}", z.stan);
        }
    }
}

//! Pyta, co znaczy słowo, które `czyta.rs` znalazło na ekranie. Czasem najpierw je literuje.
use super::*;
use crate::czyta;

/// Tyle sekund przygląda się słowu, zanim zacznie, i tyle trwa jedna litera.
const WSTEP: f32 = 3.2;
const LITERA: f32 = 0.55;
/// Jak często od razu pyta o słowo, zamiast je literować.
const PYTA: f32 = 0.8;

#[derive(Default)]
pub(super) struct Czytane {
    slowo: String,
    gdzie: P,
    /// Dymek z literami.
    nr: u32,
}

impl Silnik {
    pub fn przeczytaj(&mut self, slowo: String, gdzie: P) {
        self.wyjdz_z_domku();
        if fastrand::f32() < PYTA {
            let t = self.ogolne("czyta_pyta", "");
            self.mow(wstaw(&t, &slowo.to_lowercase()));
            self.kier = if gdzie.0 < self.x { -1.0 } else { 1.0 };
            return self.zacznij(Stan::Siedzi, 5.0);
        }
        self.literuj(slowo, gdzie);
    }
    pub(super) fn literuj(&mut self, slowo: String, gdzie: P) {
        self.czytane = Czytane { slowo, gdzie, nr: 0 };
        self.zacznij(Stan::Czyta, 30.0);
        self.powiedz("czyta_start");
    }
    pub(super) fn krok_czytania(&mut self, dt: f32, c: &mut Cele) {
        let (dx, dy) = (self.czytane.gdzie.0 - self.x, self.czytane.gdzie.1 - (self.y - 110.0 * self.s));
        self.kier = if dx < 0.0 { -1.0 } else { 1.0 };
        let d = dx.hypot(dy).max(1.0);
        (c.siad, c.patrz) = (1.0, (dx.abs() / d, dy / d));
        let t = self.t - WSTEP;
        if t < 0.0 {
            // Przysuwa nos, bo literki są małe.
            self.uklad = Uklad { obrot: 7.0 * (t + WSTEP - 1.0).clamp(0.0, 1.0) * self.kier, ..Default::default() };
            return;
        }
        // Ważne przypomnienie albo kliknięcie w dymek przerywa czytanie.
        let trwa = self.dymek.as_ref().is_some_and(|d| d.nr == self.czytane.nr);
        if self.czytane.nr != 0 && !trwa || self.dymek.as_ref().is_some_and(|d| d.wazny) {
            return self.zacznij(Stan::Siedzi, 2.0);
        }
        let n = self.czytane.slowo.chars().count();
        let ile = (t / LITERA) as usize + 1;
        // Każda litera to małe kiwnięcie i otwarty pyszczek.
        let k = (t / LITERA).fract();
        let takt = if ile <= n { (k * PI).sin() } else { 0.0 };
        c.pysk = 0.8 * takt;
        self.uklad = Uklad { obrot: (7.0 - 4.0 * takt) * self.kier, sy: 1.0 + 0.02 * takt, ..Default::default() };
        if ile > n + 1 {
            return self.podsumuj(n);
        }
        if self.czytane.nr == 0 {
            self.nr_dymka += 1;
            self.czytane.nr = self.nr_dymka;
            let litery: Vec<_> = self.czytane.slowo.to_uppercase().chars().map(String::from).collect();
            self.dymek = Some(Dymek { tekst: litery.join("-"), nr: self.nr_dymka, ..Default::default() });
        }
        if let Some(d) = &mut self.dymek {
            (d.litery, d.zostalo) = (Some(ile.min(n)), 1.0 + dt);
        }
    }
    fn podsumuj(&mut self, n: usize) {
        let slowo = self.czytane.slowo.to_lowercase();
        let trudne = fastrand::f32() < if n > 7 { 0.65 } else { 0.35 };
        let t = match czyta::temat(&slowo).filter(|_| fastrand::f32() < 0.75) {
            Some(s) => self.ogolne(s, ""),
            None => self.wypowiedz(if trudne { "czyta_nie_wie" } else { "czyta_wie" }).into(),
        };
        self.dymek = None;
        self.mow(wstaw(&t, &slowo));
        self.zacznij(Stan::Siedzi, 5.0);
        self.poza.radosc = !trudne as u8 as f32;
    }
}
/// Na początku zdania słowo dostaje wielką literę.
fn wstaw(zdanie: &str, slowo: &str) -> String {
    let mut z = slowo.chars();
    let duze: String = z.next().into_iter().flat_map(char::to_uppercase).chain(z).collect();
    match zdanie.strip_prefix("{slowo}") {
        Some(dalej) => duze + &dalej.replace("{slowo}", slowo),
        None => zdanie.replace("{slowo}", slowo),
    }
}

#[cfg(test)]
mod testy {
    use super::super::testy::*;
    use super::*;
    #[test]
    fn pyta_co_znaczy() {
        for t in crate::teksty::sekcja(OGOLNE, "czyta_pyta") {
            let t = wstaw(t, "faktura");
            assert!(t.to_lowercase().contains("faktura") && t.ends_with('?') && !t.contains('{'), "{t}");
        }
    }
    #[test]
    fn literuje_po_kolei_i_mowi_cale_slowo() {
        assert_eq!(wstaw("{slowo}! Aport: {slowo}!", "żaba"), "Żaba! Aport: żaba!");
        for g in crate::gatunki::gotowe() {
            for slowo in ["Pizza", "chrząszcz", "OKNO"] {
                let (mut z, mut sw) = (silnik(), Atrapa::default());
                z.g = g;
                z.literuj(slowo.into(), (900.0, 560.0));
                let (mut widac, mut ostatni) = (0, String::new());
                for _ in 0..14 * 60 {
                    przez(&mut z, &mut sw, 1.0 / 60.0, (100.0, 100.0));
                    let Some(d) = &z.dymek else { continue };
                    if let Some(n) = d.litery {
                        assert!(n == widac || n == widac + 1, "{}: przeskoczył z {widac} na {n}", g.id);
                        widac = n;
                    } else if widac > 0 && ostatni.is_empty() {
                        ostatni = d.tekst.to_lowercase();
                    }
                }
                assert!(widac == slowo.chars().count() && ostatni.contains(&slowo.to_lowercase()) && !ostatni.contains('{'), "{} {slowo}: {widac} {ostatni}", g.id);
                assert!(z.stan != Stan::Czyta);
            }
        }
    }
}

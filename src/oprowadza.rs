//! Pierwsze kroki: na start zwierzak w pół minuty pokazuje trzy rzeczy. Kto zrobi, o co prosi, od razu idzie dalej; kto nie ma ochoty, też nie utknie.
use super::*;

/// Tyle sekund wisi jedna wskazówka.
const CZEKA: f32 = 14.0;
/// Tyle czeka na chwilę, w której da się zapytać o okno; potem rezygnuje, bo ktoś odszedł od komputera.
const NA_PYTANIE: f32 = 60.0;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Krok {
    Glask,
    Menu,
    /// Pyta o to okno programu, bo tylko ono umie je otworzyć.
    Okno,
}
#[derive(Debug)]
pub struct Pokaz {
    krok: Krok,
    /// Numer dymka ze wskazówką i ile już wisi; `None` = jeszcze jej nie powiedział.
    mowi: Option<(u32, f32)>,
}

impl Silnik {
    /// Na prośbę człowieka: budzi się, odkłada zabawę i film, a urazę puszcza w niepamięć.
    pub fn oprowadz(&mut self) {
        (self.gniew, self.foch, self.od_uwagi) = (0.0, 0.0, 0.0);
        if !self.trzymany() && !self.przybywa() && self.stan != Stan::Pulapka {
            self.przerwij_zabawe();
            self.przestan();
            self.wyjdz_z_domku();
            self.rzecz = None;
            self.zacznij(Stan::Siedzi, 6.0);
        }
        self.pierwsze_kroki();
    }
    pub(super) fn pierwsze_kroki(&mut self) {
        self.odloz_seans();
        self.pokaz = Some(Pokaz { krok: Krok::Glask, mowi: None });
    }
    pub fn oprowadza(&self) -> bool {
        self.pokaz.is_some()
    }
    /// Ktoś właśnie zrobił to, o co prosi wskazówka.
    pub fn pokazane(&mut self, co: Krok) {
        if let Some(p) = self.pokaz.as_ref().filter(|p| p.krok == co) {
            let nr = p.mowi.map(|m| m.0);
            self.dymek.take_if(|d| Some(d.nr) == nr);
            self.dalej();
        }
    }
    fn dalej(&mut self) {
        self.pokaz = self.pokaz.take().and_then(|p| match p.krok {
            Krok::Glask => Some(Pokaz { krok: Krok::Menu, mowi: None }),
            Krok::Menu => Some(Pokaz { krok: Krok::Okno, mowi: None }),
            Krok::Okno => None,
        });
    }
    /// Pora zapytać o okno. Zwraca true tylko raz.
    pub fn pokaz_okno(&mut self) -> bool {
        self.dymek.is_none() && self.pokaz.take_if(|p| p.krok == Krok::Okno).is_some()
    }
    pub(super) fn krok_pokazu(&mut self, dt: f32) {
        let Some((krok, mowi)) = self.pokaz.as_ref().map(|p| (p.krok, p.mowi)) else { return };
        // W grze, w ciszy i schowany nikogo nie oprowadza.
        if self.ust.cisza || self.ust.ukryty || self.grzeczny || self.zly() || self.foch > 0.0 {
            self.dymek.take_if(|d| Some(d.nr) == mowi.map(|m| m.0));
            self.pokaz = None;
            return;
        }
        // Sam z siebie nic teraz nie zaczyna i nie zagaduje.
        self.do_gadania = self.do_gadania.max(20.0);
        if matches!(self.stan, Stan::Stoi | Stan::Idzie { po: Po::Nic | Po::Kursor, .. } | Stan::TrzymaKursor { .. }) {
            self.zacznij(Stan::Siedzi, 6.0);
        } else if self.stan == Stan::Siedzi {
            self.dl = self.dl.max(self.t + 1.0);
        } else if self.stan != Stan::Pulapka {
            return;
        }
        match mowi {
            Some((_, t)) if t >= if krok == Krok::Okno { NA_PYTANIE } else { CZEKA } => self.dalej(),
            Some((nr, t)) => self.pokaz = Some(Pokaz { krok, mowi: Some((nr, t + dt)) }),
            // Najpierw kończy to, co mówi.
            None if krok == Krok::Okno => self.pokaz = Some(Pokaz { krok, mowi: Some((0, 0.0)) }),
            None if self.dymek.is_none() && self.kolejka.is_empty() => {
                let t = self.ogolne(if krok == Krok::Glask { "pokaz_glask" } else { "pokaz_menu" }, "");
                self.mow(t);
                if let Some(d) = &mut self.dymek {
                    d.zostalo = CZEKA;
                }
                self.pokaz = Some(Pokaz { krok, mowi: Some((self.nr_dymka, 0.0)) });
            }
            None => (),
        }
    }
}

#[cfg(test)]
mod testy {
    use super::super::testy::{Atrapa, przez, silnik};
    use super::*;

    fn nowy() -> (Silnik, Atrapa) {
        let mut z = silnik();
        z.oprowadz();
        (z, Atrapa::default())
    }
    #[test]
    fn kto_robi_co_trzeba_idzie_od_razu_dalej() {
        let (mut z, mut sw) = nowy();
        przez(&mut z, &mut sw, 1.0, (400.0, 500.0));
        let nr = z.dymek.as_ref().unwrap().nr;
        // Menu otwarte za wcześnie nic nie przeskakuje.
        z.pokazane(Krok::Menu);
        assert_eq!(z.pokaz.as_ref().unwrap().krok, Krok::Glask);
        z.poglaszcz();
        assert!(z.dymek.as_ref().is_none_or(|d| d.nr != nr), "wskazówka znika od razu");
        assert_eq!(z.pokaz.as_ref().unwrap().krok, Krok::Menu);
        przez(&mut z, &mut sw, 9.0, (400.0, 500.0));
        assert!(z.pokaz.as_ref().unwrap().mowi.is_some() && !z.pokaz_okno());
        z.pokazane(Krok::Menu);
        assert!(z.pokaz_okno() && !z.pokaz_okno() && !z.oprowadza());
    }
    #[test]
    fn bez_odpowiedzi_nie_utknie_i_nie_odejdzie() {
        let (mut z, mut sw) = nowy();
        let (x, mut czas) = (z.x, 0.0);
        while !z.pokaz_okno() {
            przez(&mut z, &mut sw, 0.5, (400.0, 500.0));
            czas += 0.5;
            assert!(czas < 40.0 && z.x == x, "{czas} s, {:?}", z.stan);
        }
        assert!(czas > 2.0 * CZEKA - 1.0);
    }
    #[test]
    fn nikt_nie_odpowiada_wiec_wraca_do_swoich_spraw() {
        let (mut z, mut sw) = nowy();
        przez(&mut z, &mut sw, 2.0 * CZEKA + NA_PYTANIE + 5.0, (400.0, 500.0));
        assert!(!z.oprowadza() && !z.pokaz_okno());
    }
    #[test]
    fn na_prosbe_budzi_sie_i_nie_strzela_focha() {
        for stan in [Stan::Spi, Stan::Oglada, Stan::Tanczy(0), Stan::Trik(Trik::Podskoki), Stan::Smutny] {
            let (mut z, mut sw) = (silnik(), Atrapa::default());
            (z.gniew, z.foch, z.od_uwagi) = (1.0, 5.0, 3000.0);
            z.zacznij(stan, 60.0);
            z.oprowadz();
            let mut czas = 0.0;
            while !z.pokaz_okno() {
                przez(&mut z, &mut sw, 0.5, (400.0, 500.0));
                czas += 0.5;
                assert!(z.oprowadza() && czas < 40.0, "{czas} s, {:?}", z.stan);
            }
        }
    }
    #[test]
    fn grajaca_muzyka_i_film_czekaja_na_koniec() {
        use crate::media::{Co, Gra};
        for co in [Co::Muzyka, Co::Film] {
            let (mut z, mut sw) = (silnik(), Atrapa::default());
            z.seans.gra = Some(Gra { co, tytul: "Coś".into(), wykonawca: String::new(), okno: 0 });
            przez(&mut z, &mut sw, 6.0, (400.0, 500.0));
            assert!(z.seans.co().is_some(), "{co:?}");
            z.oprowadz();
            let mut czas = 0.0;
            while !(z.wolny() && z.pokaz_okno()) {
                przez(&mut z, &mut sw, 0.5, (400.0, 500.0));
                czas += 0.5;
                assert!(z.oprowadza() && czas < 40.0, "{co:?} {czas} s, {:?}", z.stan);
            }
            // Przyciski „Tak” i „Nie” stoją w miejscu.
            let (x, nr) = (z.x, z.zapytaj("Otworzyć okno?".into()));
            for _ in 0..20 {
                przez(&mut z, &mut sw, 0.5, (400.0, 500.0));
                assert!(z.x == x && z.stan == Stan::Siedzi && z.dymek.as_ref().unwrap().nr == nr, "{co:?} {:?}", z.stan);
            }
            z.dymek = None;
            przez(&mut z, &mut sw, 6.0, (400.0, 500.0));
            assert!(matches!(z.stan, Stan::Tanczy(_) | Stan::Oglada | Stan::Idzie { po: Po::Film, .. }), "{:?}", z.stan);
            assert!(z.seans.co().is_some(), "wraca do tego, co robił: {co:?}");
        }
    }
    /// Pół godziny pracy bez dotykania zwierzaka.
    #[test]
    fn spokojny_naprawde_rzadko_sie_odzywa() {
        let ile = |tryb: crate::ustawienia::Tryb, glaszcze: bool| {
            let mut dymki = 0;
            for ziarno in 0..6 {
                fastrand::seed(ziarno);
                let (mut z, mut sw) = (silnik(), Atrapa::default());
                tryb.ustaw(&mut z.ust);
                let przed = z.nr_dymka;
                for n in 0..1800 {
                    if glaszcze && n % 200 == 0 {
                        z.poglaszcz();
                    }
                    przez(&mut z, &mut sw, 1.0, (400.0 + (n % 7) as f32 * 90.0, 500.0));
                }
                dymki += z.nr_dymka - przed;
            }
            dymki as f32 / 6.0
        };
        use crate::ustawienia::Tryb::*;
        let (s, n) = (ile(Spokojny, false), ile(Normalny, false));
        let mut cichy = silnik();
        Spokojny.ustaw(&mut cichy.ust);
        cichy.ust.gadanie_min = 0;
        let mut sw = Atrapa::default();
        for n in 0..1800 {
            przez(&mut cichy, &mut sw, 1.0, (400.0 + (n % 7) as f32 * 90.0, 500.0));
        }
        assert!(cichy.nr_dymka <= 3, "wyłączone zagadywanie: {}", cichy.nr_dymka);
        assert!(s <= 5.0 && s < n, "{s} {n}");
        // Kto dostaje trochę uwagi, nie woła o nią, więc widać samo gadanie i psoty.
        let (s, n, r) = (ile(Spokojny, true), ile(Normalny, true), ile(Rozrabiaka, true));
        println!("z głaskaniem: {s} {n} {r}");
        assert!(s < n && n < r, "{s} {n} {r}");
    }
    #[test]
    fn w_ciszy_i_w_grze_milknie() {
        for gra in [false, true] {
            let (mut z, mut sw) = nowy();
            przez(&mut z, &mut sw, 1.0, (400.0, 500.0));
            assert!(z.dymek.is_some());
            if gra { z.grzeczny = true } else { z.ust.cisza = true }
            przez(&mut z, &mut sw, 0.1, (400.0, 500.0));
            assert!(!z.oprowadza() && z.dymek.is_none());
        }
    }
}

//! Jazda na łyżwach i rolkach: rozpęd, sunięcie, hamowanie, figury i ślad na lodzie.
use super::*;
use crate::ptak::{gorka, od};

/// Im większy, tym później i ostrzej hamuje przed celem.
pub(super) const HAMULEC: f32 = 3.4;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Figura {
    Piruet,
    Jaskolka,
    Podskok,
    Slalom,
}
impl Figura {
    fn trwa(self) -> f32 {
        match self {
            Figura::Piruet => 1.9,
            Figura::Jaskolka => 2.1,
            Figura::Podskok => 0.8,
            Figura::Slalom => 2.4,
        }
    }
    /// Kręcąc się, zwalnia.
    fn tempo(self) -> f32 {
        if self == Figura::Piruet { 0.5 } else { 1.0 }
    }
}

#[derive(Default)]
pub(super) struct NaButach {
    /// Figura i jej postęp 0..1.
    figura: Option<(Figura, f32)>,
    do_figury: f32,
    /// Dopiero co założone, jeszcze niewypróbowane.
    pub nowe: bool,
    /// Ostatnie miejsca łyżew na ekranie i ich wiek.
    slad: Vec<(P, f32)>,
}

impl Silnik {
    /// Przemieszcza się teraz na łyżwach albo rolkach, a nie na piechotę ani w locie.
    pub(super) fn jedzie(&self) -> bool {
        self.ust.stroj.do_jazdy()
            && match self.stan {
                Stan::Idzie { .. } => !self.w_locie,
                Stan::Laser => true,
                // W zabawach ptaki zawsze lecą.
                Stan::Zabawa => !self.postac().lata(),
                _ => false,
            }
    }
    fn na_lodzie(&self) -> bool {
        self.ust.stroj.jakie[STOPY].0 != ROLKI
    }
    pub(super) fn przerwij_figure(&mut self) {
        self.na_butach.figura = None;
    }

    /// Prędkość jazdy tam, gdzie pieszo byłaby `pieszo`; `d` = ile zostało do celu. Na `spacer`ze robi figury.
    pub(super) fn jazda(&mut self, pieszo: f32, bieg: bool, d: f32, spacer: bool, dt: f32, c: &mut Cele) -> f32 {
        let (v, predkosc) = (self.v.0.hypot(self.v.1), pieszo * if bieg { 1.4 } else { 1.75 });
        let (hamowanie, lod) = (predkosc / HAMULEC, self.na_lodzie());
        self.na_butach.do_figury -= dt;
        let b = &mut self.na_butach;
        if b.figura.is_none() && b.do_figury <= 0.0 && spacer && v > 0.7 * predkosc && fastrand::f32() < dt * 0.6 {
            let f = match (lod, fastrand::bool()) {
                (true, true) => Figura::Piruet,
                (true, false) => Figura::Jaskolka,
                (false, true) => Figura::Podskok,
                (false, false) => Figura::Slalom,
            };
            // Musi zdążyć ją skończyć przed hamowaniem.
            if d > f.trwa() * f.tempo() * predkosc + hamowanie {
                (b.figura, b.do_figury) = (Some((f, 0.0)), los(5.0, 12.0));
            }
        }
        let mut tempo = 1.0;
        self.uklad = Uklad::default();
        if let Some((f, t)) = b.figura {
            let k = (t + dt / f.trwa()).min(1.0);
            b.figura = (k < 1.0).then_some((f, k));
            let trwa = (k < 0.82) as u8 as f32;
            tempo = f.tempo();
            match f {
                Figura::Piruet => {
                    self.uklad = uklad_triku(Trik::Kreciolek, k);
                    // Bokiem nigdy nie jest płaski jak kartka.
                    self.uklad.sx = self.uklad.sx.signum() * self.uklad.sx.abs().max(0.4);
                    (c.jazda.piruet, c.lapki) = (trwa, (trwa, trwa));
                }
                Figura::Jaskolka => (c.jazda.jaskolka, c.lapki) = (trwa, (0.35 + 0.45 * trwa, 0.35 + 0.45 * trwa)),
                Figura::Podskok => {
                    // Przysiad, lot i ugięcie przy lądowaniu.
                    let (w_dol, lot) = (gorka(k, 0.0, 0.3) + gorka(k, 0.75, 1.0), ((k - 0.2) / 0.6).clamp(0.0, 1.0));
                    self.uklad = Uklad { lot: 34.0 * 4.0 * lot * (1.0 - lot), sy: 1.0 - 0.13 * w_dol, sx: 1.0 + 0.09 * w_dol, ..Default::default() };
                    c.lapki = (0.7, 0.7);
                }
                Figura::Slalom => {
                    // Kładzie się w zakręty wokół kółek, raz w jedną, raz w drugą stronę.
                    let kat = 12.0 * (k * TAU * 2.0).sin() * od(k, 0.0, 0.15) * (1.0 - od(k, 0.85, 1.0));
                    self.uklad = Uklad { obrot: kat, dx: (ZIEMIA - 145.0) * kat.to_radians().sin(), ..Default::default() };
                    c.lapki = (0.45 + kat / 40.0, 0.45 - kat / 40.0);
                }
            }
            if f == Figura::Piruet && k >= 1.0 && fastrand::f32() < 0.35 && !self.ust.cisza && self.dymek.is_none() && self.bez_odzywki() {
                let t = self.ogolne("lyzwy", "");
                self.mow(t);
            }
        } else if d > 2.0 * hamowanie {
            // Kilka odepchnięć i długie sunięcie.
            c.jazda.odpych = (self.t % 4.0 < 2.6) as u8 as f32;
        }
        if d < 0.6 * hamowanie && v > 0.15 * predkosc {
            c.jazda.hamuje = 1.0;
            c.lapki = (0.6, 0.6);
            let (co, ile) = if lod { (Znak::Okruch(0xD9EFFF), 34.0) } else { (Znak::Para, 5.0) };
            if fastrand::f32() < dt * ile {
                let sila = if lod { los(50.0, 130.0) } else { -20.0 };
                self.czastki.push(Czastka { znak: co, x: OS + self.kier * if lod { los(28.0, 48.0) } else { -30.0 }, y: 206.0, vx: self.kier * sila, vy: los(-110.0, -50.0) * if lod { 1.0 } else { 0.2 }, zycie: 0.55 });
            }
        }
        predkosc * tempo * (0.88 + 0.12 * c.jazda.odpych)
    }

    /// Poza jazdy z prędkością `v`; łapki nie przebierają, tylko odpychają się w spokojnym rytmie.
    pub(super) fn sunie(&mut self, v: f32, dt: f32, c: &mut Cele) {
        (c.jazda.ile, c.slupek) = (1.0, 1.0);
        match self.stan {
            Stan::Idzie { .. } => {}
            Stan::Stoi | Stan::Siedzi => c.jazda.hamuje = 1.0,
            _ => c.jazda.odpych = 1.0,
        }
        let z = &mut self.poza;
        z.krok = (z.krok + dt * (0.45 + 0.0013 * v / self.s).min(1.1)).rem_euclid(1.0);
        // Wolniej niż naprawdę: przy tej prędkości szprychy zlałyby się w migotanie.
        z.jazda.kolka = (z.jazda.kolka + 0.3 * v * dt / (4.7 * self.s) * 57.3) % 360.0;
        if c.lapki == (0.0, 0.0) {
            let f = 0.2 * c.jazda.odpych * (z.krok * TAU).sin();
            c.lapki = (0.35 + f, 0.35 - f);
        }
        if self.na_lodzie() {
            let (tu, s, slad) = ((self.x, self.y), self.s, &mut self.na_butach.slad);
            let d = slad.last().map_or(f32::MAX, |q| odl(q.0, tu));
            // Skąd indziej niż przed chwilą: to już nowa jazda.
            if d > 60.0 * s {
                slad.clear();
            }
            if d > 5.0 * s {
                slad.push((tu, 0.0));
            }
        }
    }
    pub(super) fn krok_sladu(&mut self, dt: f32) {
        self.na_butach.slad.retain_mut(|q| {
            q.1 += dt / 0.7;
            q.1 < 1.0
        });
    }
    /// Dwie gasnące kreski po płozach; `p` ma układ współrzędnych zwierzaka.
    pub(super) fn rysuj_slad(&self, p: &mut Plotno) {
        let tu = |q: P| ((q.0 - self.x) / self.s + OS, (q.1 - self.y) / self.s + ZIEMIA);
        let q: Vec<P> = self.na_butach.slad.iter().map(|q| tu(q.0)).filter(|q| odl(*q, (OS, ZIEMIA)) < 170.0).collect();
        let Some(k) = self.na_butach.slad.last().map(|q| 1.0 - q.1).filter(|_| q.len() > 1) else { return };
        // Coraz krótsze kreski jedna na drugiej: im dalej od łyżew, tym bledszy ślad.
        for i in 0..4 {
            let q = &q[(q.len() * i / 4).min(q.len() - 2)..];
            for (y, grubosc, farba) in [(2.4, 2.2, alfa(0x5F92BF, 0.26 * k)), (1.4, 1.3, alfa(0xF4FBFF, 0.4 * k))] {
                for y in [y, y + 4.4] {
                    p.linia(&q.iter().map(|q| (q.0, q.1 + y)).collect::<Vec<_>>(), grubosc, farba.clone());
                }
            }
        }
    }
}

#[cfg(test)]
mod testy {
    use super::{super::testy::{Atrapa, przez, silnik}, *};
    use crate::ubranka::LYZWY;

    fn w_drodze(id: &str, but: Option<u8>, droga: f32, bieg: bool) -> (Silnik, Atrapa) {
        let mut z = silnik();
        z.ust.gatunek = id.into();
        z.g = gatunki::znajdz(id).unwrap();
        if let Some(b) = but {
            z.ust.stroj.zaloz(STOPY, b as usize, 0);
        }
        (z.x, z.y) = (100.0, 700.0);
        z.zacznij(Stan::Idzie { cel: (100.0 + droga, 700.0), bieg, po: Po::Nic }, 60.0);
        (z, Atrapa::default())
    }
    #[test]
    fn jedzie_szybciej_niz_idzie_i_staje_u_celu() {
        for (id, but, bieg) in [("pies", LYZWY, false), ("pies", ROLKI, true), ("slon", ROLKI, false), ("kaczka", LYZWY, true)] {
            let czas = |but: Option<u8>| {
                let (mut z, mut sw) = w_drodze(id, but, 900.0, bieg);
                z.w_locie = false;
                let (mut t, mut hamowal) = (0.0, false);
                while matches!(z.stan, Stan::Idzie { .. }) {
                    przez(&mut z, &mut sw, 1.0 / 60.0, (0.0, 0.0));
                    t += 1.0 / 60.0;
                    hamowal |= z.poza.jazda.hamuje > 0.5;
                    assert!(z.x < 1002.0 && t < 30.0, "{id}: przejechał cel, x={}", z.x);
                    assert!(but.is_none() || z.poza.ruch < 0.01, "{id} drepcze w butach do jazdy");
                }
                assert!((z.x - 1000.0).abs() < 9.0 * z.s + 3.0 && z.stan == Stan::Stoi, "{id}: x={}, {:?}", z.x, z.stan);
                assert_eq!(hamowal, but.is_some());
                z.dl = 9.0;
                przez(&mut z, &mut sw, 1.2, (0.0, 0.0));
                assert!(z.poza.jazda.ile < 0.01 && z.na_butach.slad.is_empty() && (z.x - 1000.0).abs() < 12.0);
                t
            };
            let (pieszo, jazda) = (czas(None), czas(Some(but)));
            assert!((1.2..1.8).contains(&(pieszo / jazda)), "{id}: pieszo {pieszo} s, jazda {jazda} s");
            println!("{id} bieg={bieg}: {pieszo:.2} s pieszo, {jazda:.2} s w butach");
        }
    }
    /// Przy nieruchomej kropce lasera nie obraca się bez końca.
    #[test]
    fn przy_kropce_nie_drzy() {
        for (id, but) in [("pies", LYZWY), ("slon", ROLKI), ("kot", LYZWY), ("krolik", ROLKI)] {
            for n in 0..10 {
                let (mut z, mut sw) = w_drodze(id, Some(but), 900.0, false);
                z.s = 0.625;
                z.x += 7.0 * n as f32;
                z.zacznij(Stan::Laser, 30.0);
                let (mut zwroty, mut kier) = (0, z.kier);
                let we = Wejscie { dt: 1.0 / 64.0, kursor: (700.0, 660.0), lewy: false, bezczynny: 5.0, ekrany: crate::silnik::testy::EKRANY.to_vec() };
                for i in 0..11 * 64 {
                    z.krok(&we, &mut sw);
                    zwroty += (i > 6 * 64 && z.kier != kier) as u32;
                    kier = z.kier;
                }
                assert!(zwroty == 0 && z.stan == Stan::Laser, "{id} {n}: {zwroty}, {:?}", z.stan);
            }
        }
    }
    #[test]
    fn w_locie_i_po_zdjeciu_butow_po_staremu() {
        let (mut z, mut sw) = w_drodze("kaczka", Some(LYZWY), 900.0, false);
        przez(&mut z, &mut sw, 1.0, (0.0, 0.0));
        assert!(z.w_locie && z.poza.leci > 0.9 && z.poza.jazda.ile == 0.0);
        let (mut z, mut sw) = w_drodze("pies", Some(ROLKI), 900.0, false);
        przez(&mut z, &mut sw, 1.0, (0.0, 0.0));
        assert!(z.poza.jazda.ile > 0.9 && z.poza.ruch < 0.01);
        z.ust.stroj = Stroj::default();
        przez(&mut z, &mut sw, 0.4, (0.0, 0.0));
        assert!(z.poza.jazda.ile < 0.05 && z.poza.ruch > 0.9);
        // Nowe łyżwy: mówi o nich, okręca się i jedzie je wypróbować.
        let mut ust = z.ust.clone();
        ust.stroj.zaloz(STOPY, LYZWY as usize, 0);
        z.przeladuj(ust, 1.0);
        assert!(teksty::sekcja(OGOLNE, "lyzwy").contains(&&*z.dymek.as_ref().unwrap().tekst));
        przez(&mut z, &mut sw, 1.6, (0.0, 0.0));
        assert!(z.jedzie() && z.poza.jazda.ile > 0.5);
    }
}

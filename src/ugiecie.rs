//! Okno lekko ugina się pod lądującym zwierzakiem i wraca co do piksela na swoje miejsce.
use super::*;
use std::{cell::Cell, time::Instant};

const TRWA: f32 = 0.7;

pub(super) struct Ugiecie {
    id: isize,
    /// O ile pikseli najniżej.
    ile: f32,
    t: f32,
    /// Od ilu sekund czeka, aż okno wróci na ekran albo na swoje miejsce.
    czeka: f32,
    /// Skąd ruszyło i gdzie je ostatnio postawiono.
    baza: Option<(Prostokat, f32)>,
}
thread_local! {
    /// Okno, które ugina jeden z dwóch zwierzaków. Drugi wziąłby ugięte za stojące na swoim miejscu.
    static ZAJETE: Cell<Option<(isize, Instant)>> = const { Cell::new(None) };
}
fn waga(id: &str) -> f32 {
    match id {
        "slon" | "hipopotam" | "nosorozec" => 1.6,
        "misio" | "panda" | "krowka" | "zyrafa" | "zebra" | "kucyk" | "lew" | "tygrys" | "krokodyl" | "dino" | "smok" | "renifer" | "foka" => 1.25,
        "mysz" | "chomik" | "jez" | "wiewiorka" | "zaba" | "kurczak" | "papuga" | "aksolotl" | "surykatka" | "fenek" | "lemur" => 0.6,
        _ => 1.0,
    }
}
/// Ułamek największego ugięcia: szybko w dół, potem dwa coraz mniejsze zakołysania.
fn sprezyna(t: f32) -> f32 {
    1.65 * (-5.5 * t).exp() * (15.0 * t).sin()
}

impl Silnik {
    /// Wylądował na oknie; siła jak przy rozpłaszczeniu, od 0,1 do 0,5.
    pub(super) fn ugnij(&mut self, id: isize, sila: f32) {
        let zajete = ZAJETE.get().is_some_and(|(_, od)| od.elapsed().as_secs_f32() < 2.0 * TRWA);
        if self.graw.ugiecie.is_none() && !zajete && !self.graw.wcisniety && self.ust.rusza_okna && !self.ust.ukryty && !self.grzeczny {
            let ile = ((3.0 + 9.0 * sila) * waga(self.g.id) * self.s.max(0.6)).clamp(2.0, 11.0);
            self.graw.ugiecie = Some(Ugiecie { id, ile, t: 0.0, czeka: 0.0, baza: None });
            ZAJETE.set(Some((id, Instant::now())));
        }
    }
    pub(super) fn krok_ugiecia(&mut self, dt: f32, sw: &mut dyn Swiat) {
        let Some(mut u) = self.graw.ugiecie.take() else { return };
        let r = sw.okno(u.id).filter(|o| !o.powiekszone).map(|o| o.r);
        let (baza, y) = match (r, u.baza) {
            (Some(r), Some(b)) => {
                // Ktoś je właśnie przesuwa albo rozciąga: od tej chwili to jego sprawa.
                let bok = [r.x0 - b.0.x0, r.x1 - b.0.x1, (r.y1 - r.y0) - (b.0.y1 - b.0.y0)].iter().any(|d| d.abs() > 1.0);
                if bok || (r.y0 - b.0.y0).abs() > u.ile + 3.0 {
                    // Sam program zmienił swój rozmiar: góra okna musi jeszcze wrócić.
                    if !self.graw.wcisniety && (r.y0 - b.1).abs() <= 1.0 && b.1 != b.0.y0 {
                        sw.ustaw_okno(u.id, r.x0, b.0.y0);
                    }
                    return ZAJETE.set(None);
                }
                if b.1 == b.0.y0 && u.t >= TRWA {
                    // Zajęty program przesuwa okno z opóźnieniem. Do tego czasu nikt nie weźmie ugiętego za proste.
                    u.czeka += dt;
                    if (r.y0 - b.0.y0).abs() > 1.0 && u.czeka < 5.0 {
                        ZAJETE.set(Some((u.id, Instant::now())));
                        self.graw.ugiecie = Some(u);
                        return;
                    }
                    return ZAJETE.set(None);
                }
                b
            }
            (Some(r), None) => {
                // Przypięte do góry albo dołu ekranu straciłoby przypięcie.
                let e = self.ekran_przy(((r.x0 + r.x1) / 2.0, r.y0));
                if r.y0 <= e.y0 + 1.0 || (r.y1 - e.y1).abs() <= 2.0 {
                    return ZAJETE.set(None);
                }
                (r, r.y0)
            }
            // Zwinięte albo powiększone w połowie ugięcia: dokończy, gdy wróci.
            (None, Some(_)) if u.czeka < 600.0 => {
                u.czeka += dt;
                self.graw.ugiecie = Some(u);
                return;
            }
            _ => return ZAJETE.set(None),
        };
        u.t += dt;
        let koniec = u.t >= TRWA || self.graw.wcisniety;
        if koniec {
            (u.t, u.czeka) = (TRWA, 0.0);
        }
        let cel = if koniec { baza.y0 } else { baza.y0 + (u.ile * sprezyna(u.t)).round() };
        if cel != y {
            sw.ustaw_okno(u.id, baza.x0, cel);
            self.graw.jedzie = true;
        }
        ZAJETE.set(Some((u.id, Instant::now())));
        u.baza = Some((baza, cel));
        self.graw.ugiecie = Some(u);
    }
    /// Zwierzak znika albo przestaje się ruszać, więc okno od razu wraca na miejsce.
    pub fn wyprostuj(&mut self, sw: &mut dyn Swiat) {
        let Some(Ugiecie { id, ile, baza: Some((b, y)), .. }) = self.graw.ugiecie.take() else { return };
        ZAJETE.set(None);
        if y != b.y0 && sw.okno(id).is_some_and(|o| !o.powiekszone && (o.r.x0 - b.x0).abs() <= 1.0 && (o.r.y0 - b.y0).abs() <= ile + 3.0) {
            sw.ustaw_okno(id, b.x0, b.y0);
        }
    }
}

#[cfg(test)]
mod testy {
    use super::super::testy::*;
    use super::*;

    /// Upuszczony na okno. Zwraca, o ile najniżej i najwyżej było okno, i sprawdza, że zwierzak się z nim nie rozstaje.
    fn upusc(z: &mut Silnik, b: &mut Biurko, mut co: impl FnMut(&mut Biurko)) -> (f32, f32) {
        ZAJETE.set(None);
        (z.y, z.graw.stal) = (330.0, false);
        let y0 = b.okna[0].r.y0;
        let mut w = (0.0f32, 0.0f32);
        for _ in 0..60 * 3 {
            krok(z, b, (100.0, 100.0), false);
            co(b);
            let d = b.okna[0].r.y0 - y0;
            w = (w.0.max(d), w.1.min(d));
            if z.graw.ugiecie.is_some() && !z.spada() {
                assert!((z.y - b.okna[0].r.y0).abs() < 8.0, "odstaje: {} {}", z.y, b.okna[0].r.y0);
            }
        }
        w
    }
    #[test]
    fn ugina_sie_lekko_i_wraca_co_do_piksela() {
        let mut ile = vec![];
        for g in ["mysz", "pies", "slon"] {
            let (mut z, mut b) = na_oknie(g);
            let r = b.okna[0].r;
            let (dol, gora) = upusc(&mut z, &mut b, |_| ());
            assert!((2.0..=11.0).contains(&dol) && gora >= -5.0, "{g}: {dol} {gora}");
            assert!(b.okna[0].r == r && z.graw.ugiecie.is_none() && (z.y - r.y0).abs() < 1.0, "{g}");
            ile.push(dol);
        }
        assert!(ile[0] < ile[1] && ile[1] < ile[2], "{ile:?}");
    }
    #[test]
    fn przypietego_nie_rusza_a_przesuwane_zostawia() {
        let (mut z, mut b) = na_oknie("pies");
        b.okna[0].r.y1 = z.ekran_przy((850.0, 500.0)).y1;
        assert_eq!(upusc(&mut z, &mut b, |_| ()), (0.0, 0.0));

        let (mut z, mut b) = na_oknie("pies");
        let mut gdzie = None;
        upusc(&mut z, &mut b, |b| {
            if gdzie.is_none() && b.okna[0].r.y0 > 502.0 {
                b.ustaw_okno(1, 640.0, 520.0);
                gdzie = Some(b.okna[0].r);
            }
        });
        assert!(gdzie == Some(b.okna[0].r));
    }
    #[test]
    fn klikniete_w_trakcie_od_razu_wraca() {
        let (mut z, mut b) = na_oknie("slon");
        ZAJETE.set(None);
        (z.y, z.graw.stal) = (330.0, false);
        while b.okna[0].r.y0 < 503.0 {
            krok(&mut z, &mut b, (100.0, 100.0), false);
        }
        krok(&mut z, &mut b, (100.0, 100.0), true);
        assert!(b.okna[0].r.y0 == 500.0);
        krok(&mut z, &mut b, (100.0, 100.0), true);
        assert!(b.okna[0].r.y0 == 500.0 && z.graw.ugiecie.is_none());
    }
    /// Cokolwiek przerwie ugięcie, okno wraca tam, gdzie stało.
    #[test]
    fn przerwane_tez_wraca() {
        for co in ["bez grawitacji", "zwinięte", "zmieniło wysokość", "zwierzak znika"] {
            let (mut z, mut b) = na_oknie("slon");
            ZAJETE.set(None);
            (z.y, z.graw.stal) = (330.0, false);
            while b.okna[0].r.y0 < 503.0 {
                krok(&mut z, &mut b, (100.0, 100.0), false);
            }
            match co {
                "bez grawitacji" => z.ust.grawitacja = false,
                "zwinięte" => {
                    let o = b.okna.remove(0);
                    przez(&mut z, &mut b, 2.0);
                    b.okna.push(o);
                }
                "zmieniło wysokość" => b.okna[0].r.y1 += 40.0,
                _ => {
                    z.wyprostuj(&mut b);
                    assert!(b.okna[0].r.y0 == 500.0);
                }
            }
            przez(&mut z, &mut b, 1.5);
            assert!(b.okna[0].r.y0 == 500.0 && ZAJETE.get().is_none(), "{co}: {}", b.okna[0].r.y0);
        }
    }
    #[test]
    fn schowany_w_grze_i_bez_zgody_nie_ugina() {
        for co in 0..3 {
            let (mut z, mut b) = na_oknie("slon");
            ZAJETE.set(None);
            match co {
                0 => z.ust.ukryty = true,
                1 => z.grzeczny = true,
                _ => z.ust.rusza_okna = false,
            }
            assert_eq!(upusc(&mut z, &mut b, |_| ()), (0.0, 0.0), "{co}");
        }
    }
}

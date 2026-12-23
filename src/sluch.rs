//! Co słychać: patrzy, co zwierzak właśnie robi, i dobiera dźwięki. Niczego w jego zachowaniu nie zmienia.
//! Nazwy to pliki z `dane/dzwieki`; „glos”, „radosc” i „glaskanie” zależą od gatunku. Gra je `okna.rs`.
use super::*;
use std::mem::{discriminant, replace};

/// Tyle sekund po zajęciu się zwierzakiem słychać wszystko, co robi.
const PO_UWADZE: f32 = 12.0;
/// Sam z siebie odzywa się najwyżej raz na tyle sekund.
const PRZERWA: f32 = 180.0;

#[derive(Default)]
pub struct Sluch {
    /// Dźwięki czekające na odtworzenie.
    pub graj: Vec<&'static str>,
    slychac: f32,
    do_glosu: f32,
    bylo: Option<Bylo>,
}
/// Poprzedni krok, żeby zauważyć zmianę.
struct Bylo {
    stan: Stan,
    t: f32,
    od_uwagi: f32,
    do_gadania: f32,
    balwan: f32,
    kula: f32,
    rozprysk: f32,
    nr_dymka: u32,
    gatunek: &'static str,
    glosnosc: (bool, u32),
    osniezone: Vec<isize>,
}
impl Sluch {
    /// Właściciel czegoś chce, więc przez chwilę słychać wszystko.
    pub fn uslysz(&mut self) {
        self.slychac = PO_UWADZE;
    }
    /// Dźwięk słyszalny zawsze.
    pub fn dodaj(&mut self, d: &'static str) {
        if self.graj.len() < 6 {
            self.graj.push(d);
        }
    }
    /// Tylko wtedy, gdy ktoś się nim zajmuje.
    pub(super) fn przy_okazji(&mut self, d: &'static str) {
        if self.slychac > 0.0 {
            self.dodaj(d);
        }
    }
    /// Także sam z siebie, ale rzadko.
    fn odezwij(&mut self, d: &'static str) {
        if self.slychac > 0.0 || self.do_glosu <= 0.0 {
            self.do_glosu = PRZERWA;
            self.dodaj(d);
        }
    }
}

impl Silnik {
    pub(super) fn posluchaj(&mut self, dt: f32) {
        let kula = self.rzecz.as_ref().filter(|r| r.r == Rzecz::Sniezka);
        let teraz = Bylo {
            stan: self.stan,
            t: self.t,
            od_uwagi: self.od_uwagi,
            do_gadania: self.do_gadania,
            balwan: self.balwan,
            kula: kula.filter(|r| r.w_rece).map_or(0.0, |r| r.skala),
            rozprysk: kula.map_or(0.0, |r| r.rozprysk),
            nr_dymka: self.nr_dymka,
            gatunek: self.g.id,
            glosnosc: (self.ust.dzwieki, self.ust.glosnosc),
            osniezone: self.pokrywy.iter().filter(|w| w.do_toczenia()).map(|w| w.id).collect(),
        };
        let spadl = |b: &Bylo| self.pokrywy.iter().any(|w| w.spada() && b.osniezone.contains(&w.id));
        let Some(b) = &self.sluch.bylo else {
            self.sluch.bylo = Some(teraz);
            return;
        };
        let spadl = spadl(b);
        let b = replace(self.sluch.bylo.as_mut().unwrap(), teraz);
        let (radosc, zima, picie, wolny) = (self.poza.radosc > 0.7, self.zima, self.g.picie, self.rzecz.is_none());
        let (stan, t, balwan, zagadal) = (self.stan, self.t, self.balwan, self.do_gadania > b.do_gadania + 1.0 && self.nr_dymka != b.nr_dymka);
        let (uwaga, kula, rozprysk) = (self.od_uwagi < b.od_uwagi, kula.is_some_and(|r| r.w_rece && b.kula > 0.0 && r.skala > b.kula + 0.001), kula.is_some_and(|r| r.rozprysk > 0.0 && b.rozprysk <= 0.0));
        let (inny_gatunek, inna_glosnosc) = (self.g.id != b.gatunek, (self.ust.dzwieki, self.ust.glosnosc) != b.glosnosc);
        let nowy_dymek = self.nr_dymka != b.nr_dymka;
        let poczatek = t < b.t || discriminant(&stan) != discriminant(&b.stan);

        let s = &mut self.sluch;
        s.do_glosu -= dt;
        // Zegar stoi, dopóki robi to, o co go poproszono.
        if matches!(stan, Stan::Stoi | Stan::Siedzi | Stan::Spi | Stan::WDomku | Stan::Idzie { po: Po::Nic, .. }) {
            s.slychac -= dt;
        }
        if uwaga {
            s.uslysz();
        }

        // Świat: śnieg i szarpanie kursora słychać zawsze, bo to robi człowiek.
        let odsniezal = matches!(b.stan, Stan::Odsnieza { .. });
        if spadl && !odsniezal {
            s.dodaj("snieg_z_okna");
        }
        if odsniezal && poczatek {
            s.przy_okazji("snieg_z_okna");
        }
        if kula {
            s.dodaj("toczenie_kuli");
        }
        if matches!(stan, Stan::TrzymaKursor { opor, .. } if opor > 0.12 * MOC_CHWYTU) {
            s.dodaj("gumka");
        }

        // Próbka przy suwaku ma zabrzmieć od razu.
        if inna_glosnosc {
            s.dodaj("glos");
        } else if inny_gatunek {
            s.przy_okazji("glos");
        }
        if rozprysk {
            s.przy_okazji("sniezka");
        }
        if zagadal {
            s.odezwij("glos");
        }
        // Najpierw się odzywa, a głaskany dalej mruczy.
        if uwaga && stan == Stan::Siedzi && radosc && wolny {
            s.przy_okazji(if poczatek { "glos" } else { "glaskanie" });
        }
        if (0.9..1.0).contains(&b.balwan) && balwan >= 1.0 {
            s.przy_okazji("sukces");
        }
        match stan {
            Stan::Toczy { .. } => s.przy_okazji("toczenie_kuli"),
            Stan::Lepi if balwan > 0.0 && balwan < 1.0 => s.przy_okazji("toczenie_kuli"),
            // Dwa chrapnięcia po zaśnięciu wystarczą.
            Stan::Spi | Stan::WDomku if [3.0, 7.0].iter().any(|k| b.t < *k && t >= *k) => s.przy_okazji("chrapanie"),
            _ => {}
        }
        if poczatek {
            match stan {
                Stan::Smutny => s.odezwij("ojej"),
                Stan::Zly => s.odezwij("glos"),
                Stan::Idzie { bieg: true, po: Po::Zaczepka, .. } => s.odezwij("radosc"),
                Stan::Idzie { bieg: true, .. } => s.przy_okazji("tup"),
                Stan::Trik(Trik::Przeciaganie) => s.przy_okazji("ziewanie"),
                Stan::Trik(Trik::Odruch | Trik::Popisowa | Trik::Taniec) => s.przy_okazji("radosc"),
                Stan::Trik(_) => s.przy_okazji("skok"),
                Stan::Je(r) => s.przy_okazji(if r == picie { "chlipanie" } else { "chrupanie" }),
                Stan::Miejsce(Rzecz::Dzwonek) => s.przy_okazji("dzwoneczki"),
                Stan::Miejsce(_) => s.przy_okazji("radosc"),
                Stan::Odsnieza { .. } => s.przy_okazji("toczenie_kuli"),
                Stan::Trzymany => s.przy_okazji("glos"),
                Stan::Laduje if matches!(b.stan, Stan::TrzymaKursor { .. }) => s.dodaj("skok"),
                Stan::Laduje => s.przy_okazji(if zima { "ladowanie" } else { "tup" }),
                Stan::Siedzi if matches!(b.stan, Stan::Je(_) | Stan::Idzie { po: Po::Oddaj, .. }) => s.przy_okazji("radosc"),
                _ => {}
            }
        }
        if nowy_dymek {
            s.przy_okazji("dymek");
        }
    }
}

#[cfg(test)]
mod testy {
    use super::{super::testy::*, *};
    use crate::dzwieki;
    /// Zbiera dźwięki z kolejnych sekund.
    fn slychac(z: &mut Silnik, sek: f32) -> Vec<&'static str> {
        let (mut sw, mut v) = (Atrapa::default(), vec![]);
        for _ in 0..(sek * 60.0) as u32 {
            przez(z, &mut sw, 0.02, (900.0, 500.0));
            v.append(&mut z.sluch.graj);
        }
        v
    }
    #[test]
    fn dzwieki_pasuja_do_tego_co_robi() {
        let mut z = silnik();
        slychac(&mut z, 0.1);
        z.ust.glosnosc += 5;
        assert_eq!(slychac(&mut z, 0.1), ["glos"]);
        z.poglaszcz();
        assert!(slychac(&mut z, 0.5).starts_with(&["glos", "dymek"]));
        z.poglaszcz();
        assert_eq!(slychac(&mut z, 0.5), ["glaskanie"]);
        z.daj(Rzecz::Kosc, None);
        z.rzuc();
        let v = slychac(&mut z, 9.0);
        assert!(v.contains(&"chrupanie") && v.contains(&"radosc"), "{v:?}");
        assert!(z.rozwal_balwana() && z.sluch.graj.contains(&"rozpad_balwana"));
        z.chwyc();
        z.posluchaj(0.02);
        assert!(z.sluch.graj.contains(&"glos"));
    }
    #[test]
    fn sam_z_siebie_rzadko_i_tylko_znane_dzwieki() {
        let mut z = silnik();
        z.zima = true;
        let mut ile = 0;
        for _ in 0..3600 {
            let v = slychac(&mut z, 1.0);
            assert!(v.iter().all(|d| dzwieki::plik(d, "pies").is_some()), "{v:?}");
            ile += v.iter().filter(|d| ["glos", "radosc", "ojej"].contains(d)).count();
        }
        assert!((3..=3600 / PRZERWA as usize + 1).contains(&ile), "{ile} razy w godzinę");
    }
}

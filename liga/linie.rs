//! Które karty pasują do której linii, np. do AP albo On-Hit tej samej postaci.
//! Baza nie ma wyników kart osobno dla każdej linii. Widać w niej za to, u jakich postaci karta sprawdza się lepiej: u tych, które kupują moc umiejętności, czy u tych od szybkich ataków.
use super::{
    dane::{Baza, Rzecz},
    rady::STYLE,
};
use std::collections::HashMap;

const ILE: usize = STYLE.len();
/// Jaka część zakupów przypada na każdy ze `STYLE`; razem 1.
pub type Styl = [f32; ILE];
const BRUISER: usize = 4;
/// Część mocy umiejętności na tej liście.
pub fn ap(styl: &Styl) -> f32 {
    styl[0]
}
/// Karty, które z opisu dają coś tylko jednej stronie: sile ataku (escAPADe, Blunt Force, Ultra Hydra) albo mocy umiejętności (ADAPt, Wooglet's Witchcap, Witchful Thinking).
const TYLKO_AD: [u32; 3] = [1206, 1007, 2141];
const TYLKO_AP: [u32; 3] = [1205, 1156, 1097];
/// Tyle traci taka karta na liście bez jej strony; mniej więcej jedna litera.
const KARA: f32 = 0.03;
/// Porównujemy różne postacie, więc część różnicy to sama postać, a nie jej przedmioty. Dlatego liczy się połowa.
const SILA: f32 = 0.5;
/// Hamuje wnioski z małej liczby postaci.
const HAMULEC: f32 = 1.0;
/// Od tylu gier wynik karty u jednej postaci liczy się w połowie.
const GIER: f32 = 3000.0;

/// Styl zakupów: przedmiot i jak często się trafia. Rzecz z dwóch stylów liczy się po połowie.
pub fn styl(rzeczy: &HashMap<u32, Rzecz>, zakupy: impl Iterator<Item = (u32, f32)>) -> Option<Styl> {
    let mut v = [0.0; ILE];
    for (nr, waga) in zakupy {
        let Some(r) = rzeczy.get(&nr).filter(|r| r.gotowa() && !r.buty()) else { continue };
        let mut pasuje = STYLE.map(|s| s.1(nr, r));
        // Rzeczy od samej siły ataku nie mają własnego stylu; bez nich lista AD wyglądałaby na taką, jaka jest jej reszta.
        pasuje[BRUISER] |= r.tag("Damage") && !r.tag("AttackSpeed") && !pasuje.contains(&true);
        let ile = pasuje.iter().filter(|p| **p).count();
        for (v, _) in v.iter_mut().zip(pasuje).filter(|(_, p)| *p) {
            *v += waga / ile as f32;
        }
    }
    let razem: f32 = v.iter().sum();
    (razem > 0.0).then(|| v.map(|x| x / razem))
}
/// O ile lepiej karta działa w każdym stylu. `u_postaci` = styl postaci, wynik karty u niej i liczba gier.
pub fn pociag(u_postaci: &[(Styl, f32, f32)]) -> Styl {
    let waga = |gier: f32| gier / (gier + GIER);
    let razem: f32 = u_postaci.iter().map(|p| waga(p.2)).sum();
    if razem < 5.0 {
        return [0.0; ILE];
    }
    let srednio = |co: &dyn Fn(&(Styl, f32, f32)) -> f32| u_postaci.iter().map(|p| waga(p.2) * co(p)).sum::<f32>() / razem;
    let (styl, wynik): (Styl, f32) = (std::array::from_fn(|i| srednio(&|p| p.0[i])), srednio(&|p| p.1));
    // Regresja grzbietowa: układ równań `ILE` na `ILE` z wynikiem w ostatniej kolumnie.
    let mut m = [[0.0; ILE + 1]; ILE];
    for (s, w, gier) in u_postaci {
        let x: [f32; ILE + 1] = std::array::from_fn(|i| if i < ILE { s[i] - styl[i] } else { w - wynik });
        for i in 0..ILE {
            for j in 0..=ILE {
                m[i][j] += waga(*gier) * x[i] * x[j];
            }
        }
    }
    for i in 0..ILE {
        m[i][i] += HAMULEC;
    }
    // Hamulec na przekątnej sprawia, że nigdy nie ma na niej zera.
    for i in 0..ILE {
        let wiersz = m[i].map(|x| x / m[i][i]);
        m[i] = wiersz;
        for j in (0..ILE).filter(|j| *j != i) {
            let razy = m[j][i];
            for (x, w) in m[j].iter_mut().zip(wiersz) {
                *x -= razy * w;
            }
        }
    }
    m.map(|w| w[ILE])
}
/// O ile zmienia się wynik karty, gdy gracz idzie tą listą przedmiotów, a nie tym, co na tej postaci kupuje się średnio.
pub fn zmiana<'a>(b: &'a Baza, nr: u32, lista: &[u32]) -> Option<impl Fn(u32) -> f32 + 'a> {
    let (u_niej, cel) = (b.style_postaci.get(&nr)?, styl(&b.rzeczy, lista.iter().map(|i| (*i, 1.0)))?);
    let o_ile: Styl = std::array::from_fn(|i| (cel[i] - u_niej[i]) * SILA);
    // Wsparcie i tank nie są po żadnej stronie.
    let ad: f32 = cel[1..=BRUISER].iter().sum();
    let kara = move |karta| if TYLKO_AD.contains(&karta) && ad < 0.25 || TYLKO_AP.contains(&karta) && ap(&cel) < 0.25 { KARA } else { 0.0 };
    Some(move |karta| b.style_kart.get(&karta).map_or(0.0, |s| s.iter().zip(&o_ile).map(|(a, b)| a * b).sum()) - kara(karta))
}

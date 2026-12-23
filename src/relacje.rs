//! Kto z kim się lubi: od -1 (rywale) do 1 (najlepsi przyjaciele). To punkt wyjścia; wspólne zabawy, poczęstunki i kłótnie go potem przesuwają.
use crate::{charakter::charakter, gatunki};

/// Pary z historią: bajki, natura i podobne upodobania. Reszta wynika z charakterów i z tego, kto na kogo poluje.
#[rustfmt::skip]
const PARY: &[(&str, &str, f32)] = &[
    ("pies", "kot", -0.45), ("pies", "owieczka", 0.6), ("pies", "lis", -0.1), ("pies", "misio", 0.2), ("pies", "wiewiorka", -0.3), ("pies", "kucyk", 0.6), ("pies", "kaczka", 0.1),
    ("kot", "mysz", -0.5), ("kot", "papuga", -0.4), ("kot", "chomik", -0.35), ("kot", "krowka", 0.4), ("kot", "sowa", 0.3), ("kot", "lew", 0.5), ("kot", "tygrys", 0.45), ("kot", "kurczak", -0.3),
    ("lis", "kurczak", -0.6), ("lis", "krolik", -0.35), ("lis", "jez", -0.2), ("lis", "fenek", 0.75), ("lis", "szop", 0.5), ("lis", "sowa", 0.2), ("lis", "kaczka", -0.4),
    ("slon", "mysz", -0.2), ("slon", "zyrafa", 0.6), ("slon", "hipopotam", 0.4), ("slon", "nosorozec", 0.3), ("slon", "swinka", 0.3), ("slon", "kapibara", 0.6),
    ("panda", "pandka", 0.65), ("panda", "koala", 0.6), ("panda", "misio", 0.55), ("pandka", "szop", 0.5), ("pandka", "lemur", 0.35),
    ("zolw", "krolik", -0.1), ("zolw", "leniwiec", 0.8), ("zolw", "zaba", 0.5), ("zolw", "krokodyl", 0.1), ("leniwiec", "koala", 0.75), ("leniwiec", "chomik", 0.1), ("leniwiec", "malpka", 0.3),
    ("pingwin", "foka", -0.25), ("pingwin", "renifer", 0.4), ("pingwin", "kurczak", 0.3), ("pingwin", "kaczka", 0.4), ("foka", "misio", -0.35), ("foka", "wydra", 0.55), ("foka", "aksolotl", 0.3),
    ("chomik", "mysz", 0.5), ("chomik", "swinka", 0.6), ("chomik", "wiewiorka", 0.4), ("chomik", "jez", 0.4), ("mysz", "sowa", -0.55), ("mysz", "wiewiorka", 0.3), ("mysz", "zyrafa", 0.7), ("mysz", "lew", 0.6),
    ("wiewiorka", "jez", 0.4), ("wiewiorka", "sowa", -0.25), ("wiewiorka", "bobr", 0.3), ("krolik", "swinka", 0.7), ("krolik", "jez", 0.4), ("krolik", "kurczak", 0.6), ("krolik", "sowa", -0.3), ("krolik", "kangur", 0.6), ("jez", "zaba", -0.25),
    ("lew", "tygrys", -0.3), ("lew", "zebra", -0.55), ("lew", "zyrafa", -0.2), ("lew", "surykatka", 0.3), ("lew", "lampart", 0.1), ("lew", "hipopotam", -0.2), ("tygrys", "lampart", 0.4), ("tygrys", "panda", 0.2), ("tygrys", "smok", 0.5), ("lampart", "malpka", -0.35), ("lampart", "leniwiec", -0.1),
    ("krokodyl", "zebra", -0.5), ("krokodyl", "hipopotam", -0.15), ("krokodyl", "dino", 0.75), ("krokodyl", "malpka", -0.25), ("krokodyl", "kaczka", 0.15), ("krokodyl", "smok", 0.5), ("krokodyl", "kurczak", 0.2),
    ("zebra", "zyrafa", 0.65), ("zebra", "kucyk", 0.7), ("zebra", "nosorozec", 0.2), ("zebra", "hipopotam", 0.2), ("zyrafa", "nosorozec", 0.2), ("nosorozec", "hipopotam", 0.4), ("nosorozec", "jednorozec", 0.5), ("nosorozec", "surykatka", 0.3),
    ("kucyk", "jednorozec", 0.85), ("jednorozec", "smok", 0.3), ("jednorozec", "renifer", 0.6), ("smok", "dino", 0.7), ("smok", "aksolotl", 0.6), ("smok", "owieczka", -0.2), ("dino", "kurczak", 0.65), ("dino", "zolw", 0.6), ("dino", "nosorozec", 0.4),
    ("krowka", "owieczka", 0.65), ("krowka", "kucyk", 0.55), ("krowka", "kurczak", 0.4), ("krowka", "alpaka", 0.5), ("krowka", "renifer", 0.5), ("owieczka", "alpaka", 0.6), ("alpaka", "kapibara", 0.6), ("owieczka", "lis", -0.35), ("alpaka", "lis", -0.3),
    ("kaczka", "kurczak", 0.55), ("kaczka", "zaba", 0.2), ("kaczka", "bobr", 0.5), ("kaczka", "kapibara", 0.7), ("bobr", "wydra", 0.6), ("bobr", "kapibara", 0.65), ("bobr", "szop", 0.1), ("wydra", "szop", 0.35), ("wydra", "kapibara", 0.7), ("wydra", "aksolotl", 0.0), ("zaba", "aksolotl", 0.65),
    ("malpka", "lemur", 0.6), ("malpka", "kapibara", 0.7), ("malpka", "slon", 0.5), ("malpka", "papuga", 0.4), ("papuga", "sowa", -0.15), ("papuga", "kurczak", 0.3), ("surykatka", "fenek", 0.5), ("surykatka", "zyrafa", 0.4), ("kangur", "koala", 0.7), ("kangur", "alpaka", 0.2), ("misio", "krolik", 0.2),
    ("szop", "kot", -0.2), ("szop", "misio", 0.3), ("krokodyl", "kapibara", 0.55), ("mysz", "kapibara", 0.5), ("lampart", "kapibara", 0.1), ("lew", "kapibara", 0.3), ("tygrys", "kapibara", 0.3),
];
/// Mięsożercy i ci, którzy woleliby ich nie spotkać w lesie. Na pulpicie nikt nikogo nie zjada, ale szacunek zostaje.
const DRAPIEZNE: [&str; 9] = ["kot", "lis", "sowa", "lew", "tygrys", "lampart", "krokodyl", "fenek", "smok"];
const PLOCHE: [&str; 13] = ["mysz", "chomik", "swinka", "krolik", "kurczak", "kaczka", "wiewiorka", "zaba", "jez", "owieczka", "zebra", "papuga", "surykatka"];

/// Na początku znajomości; kolejność nie ma znaczenia.
pub fn poczatkowa(a: &str, b: &str) -> f32 {
    if a == b {
        return 0.6;
    }
    if let Some(p) = PARY.iter().find(|p| (p.0, p.1) == (a, b) || (p.0, p.1) == (b, a)) {
        return p.2;
    }
    let (p, q) = (charakter(a, ""), charakter(b, ""));
    // Podobne tempo życia zbliża, dwa uparciuchy się ścierają, a kapibara lubi każdego.
    let mut r = 0.3 - 0.25 * (p.energia - q.energia).abs() - 0.35 * (p.upor * q.upor - 1.0).max(0.0) + 0.15 * (p.pieszczoch + q.pieszczoch - 2.0);
    if DRAPIEZNE.contains(&a) && PLOCHE.contains(&b) || DRAPIEZNE.contains(&b) && PLOCHE.contains(&a) {
        r -= 0.35;
    }
    if a == "kapibara" || b == "kapibara" {
        r += 0.4;
    }
    r.clamp(-0.6, 0.6)
}

/// Kogo zaprosić, gdy człowiek sam nie wybiera: kogoś, z kim od razu się polubi.
pub fn towarzysz(id: &str) -> &'static str {
    let lubi: Vec<_> = gatunki::gotowe().filter(|g| g.id != id && poczatkowa(id, g.id) >= 0.4).collect();
    fastrand::choice(lubi).map_or("kapibara", |g| g.id)
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Wiez {
    Rywale,
    Znajomi,
    Koledzy,
    Przyjaciele,
}
impl Wiez {
    pub fn nazwa(self) -> &'static str {
        match self {
            Wiez::Rywale => "rywale",
            Wiez::Znajomi => "znajomi",
            Wiez::Koledzy => "dobrzy koledzy",
            Wiez::Przyjaciele => "przyjaciele",
        }
    }
}
pub fn wiez(r: f32) -> Wiez {
    match r {
        r if r < -0.15 => Wiez::Rywale,
        r if r < 0.25 => Wiez::Znajomi,
        r if r < 0.55 => Wiez::Koledzy,
        _ => Wiez::Przyjaciele,
    }
}

#[cfg(test)]
mod testy {
    use super::*;
    #[test]
    fn pary_sa_z_prawdziwych_gatunkow_i_bez_powtorek() {
        for (i, (a, b, r)) in PARY.iter().enumerate() {
            assert!(gatunki::znajdz(a).is_some() && gatunki::znajdz(b).is_some() && a != b, "{a} {b}");
            assert!((-1.0..=1.0).contains(r));
            assert!(!PARY[..i].iter().any(|p| (p.0, p.1) == (*a, *b) || (p.0, p.1) == (*b, *a)), "{a} {b} dwa razy");
        }
        for g in DRAPIEZNE.iter().chain(&PLOCHE) {
            assert!(gatunki::znajdz(g).is_some(), "{g}");
        }
    }
    #[test]
    fn jest_kogo_lubic_i_z_kim_sie_spierac() {
        let mut ile = [0; 4];
        for a in gatunki::gotowe() {
            for b in gatunki::gotowe() {
                assert_eq!(poczatkowa(a.id, b.id), poczatkowa(b.id, a.id));
                if a.id < b.id {
                    ile[wiez(poczatkowa(a.id, b.id)) as usize] += 1;
                }
            }
        }
        assert!(ile.iter().all(|&n| n > 60), "{ile:?}");
    }
}

//! Usposobienie widać na co dzień: mina, sposób trzymania głowy i chód. Emocje (złość, smutek, radość) i sen je zasłaniają.
use crate::{plotno::*, szkielet::*};
use std::f32::consts::TAU;

#[derive(Clone, Copy, Default, PartialEq, Eq, Hash, Debug)]
pub enum Typ {
    #[default]
    Zwykly,
    Gbur,
    Wesolek,
    Leniuch,
    Dumny,
    Niesmialy,
    Lobuz,
    Przytulas,
    Powazny,
}

enum Usta {
    Zwykle,
    /// Kąciki w dół (dodatnie) albo prosta kreska (zero).
    Kreska(f32),
    /// Jeden kącik wyżej.
    Krzywe,
    /// Uchylony uśmiech od ucha do ucha.
    Szerokie,
    Male,
}

struct Mina {
    /// Ile oka zasłania powieka: lewe i prawe, 0..1.
    powieki: [f32; 2],
    /// O ile niżej powieka schodzi przy nosie niż na zewnątrz.
    skos: f32,
    /// Brwi (lewa, prawa): wysokość nad okiem i o ile niżej jest koniec przy nosie; `None` = nie widać.
    brwi: Option<[P; 2]>,
    usta: Usta,
    rumieniec: f32,
    /// Dokąd ucieka wzrokiem.
    wzrok: P,
    /// Głowa: w bok, w dół, przechył w stopniach.
    glowa: (f32, f32, f32),
}

/// Jak wysoko odrywa się od ziemi, o ile stopni kołysze się na boki i jak szybko przebiera nogami.
pub struct Chod {
    pub podskok: f32,
    pub kolysze: f32,
    pub tempo: f32,
}

impl Typ {
    pub const WSZYSTKIE: [Typ; 8] = [Typ::Gbur, Typ::Wesolek, Typ::Leniuch, Typ::Dumny, Typ::Niesmialy, Typ::Lobuz, Typ::Przytulas, Typ::Powazny];
    /// Gdy jest mu źle, jedni się złoszczą, a inni smutnieją.
    pub fn zlosci_sie(self) -> bool {
        matches!(self, Typ::Gbur | Typ::Dumny | Typ::Lobuz | Typ::Powazny)
    }
    /// Tak zaczynają się nazwy sekcji w `dane/usposobienia.txt`.
    pub fn id(self) -> &'static str {
        match self {
            Typ::Zwykly => "",
            Typ::Gbur => "gbur",
            Typ::Wesolek => "wesolek",
            Typ::Leniuch => "leniuch",
            Typ::Dumny => "dumny",
            Typ::Niesmialy => "niesmialy",
            Typ::Lobuz => "lobuz",
            Typ::Przytulas => "przytulas",
            Typ::Powazny => "powazny",
        }
    }
    /// Do okna wyboru.
    pub fn nazwa(self) -> &'static str {
        match self {
            Typ::Zwykly => "",
            Typ::Gbur => "Typ gburowaty",
            Typ::Wesolek => "Typ wesoły",
            Typ::Leniuch => "Typ leniwy",
            Typ::Dumny => "Typ dumny",
            Typ::Niesmialy => "Typ nieśmiały",
            Typ::Lobuz => "Typ łobuzerski",
            Typ::Przytulas => "Typ przytulaśny",
            Typ::Powazny => "Typ poważny",
        }
    }
    /// Czyją minę przybiera w rzadkiej chwili, gdy zachowuje się na odwrót.
    pub fn na_opak(self) -> Typ {
        match self {
            Typ::Zwykly => Typ::Zwykly,
            Typ::Gbur | Typ::Lobuz => Typ::Przytulas,
            Typ::Leniuch | Typ::Niesmialy => Typ::Wesolek,
            Typ::Wesolek => Typ::Powazny,
            Typ::Dumny | Typ::Powazny => Typ::Lobuz,
            Typ::Przytulas => Typ::Dumny,
        }
    }
    pub fn chod(self) -> Chod {
        let c = |podskok, kolysze, tempo| Chod { podskok, kolysze, tempo };
        match self {
            Typ::Gbur => c(0.5, 2.6, 0.85),
            Typ::Wesolek => c(2.6, 0.0, 1.12),
            Typ::Leniuch => c(0.3, 1.6, 0.72),
            Typ::Dumny => c(0.8, 0.0, 0.88),
            Typ::Niesmialy => c(0.6, 0.0, 0.95),
            Typ::Lobuz => c(1.6, 1.4, 1.06),
            Typ::Przytulas => c(1.2, 1.0, 0.95),
            Typ::Powazny => c(0.7, 0.0, 1.0),
            Typ::Zwykly => c(1.0, 0.0, 1.0),
        }
    }
    fn mina(self) -> Option<Mina> {
        let m = Mina { powieki: [0.0; 2], skos: 0.0, brwi: None, usta: Usta::Zwykle, rumieniec: 0.0, wzrok: (0.0, 0.0), glowa: (0.0, 0.0, 0.0) };
        Some(match self {
            Typ::Zwykly => return None,
            Typ::Gbur => Mina { powieki: [0.38; 2], skos: 3.4, brwi: Some([(-17.5, 2.8); 2]), usta: Usta::Kreska(3.0), glowa: (0.0, 3.0, 2.0), ..m },
            Typ::Wesolek => Mina { brwi: Some([(-22.5, -2.0); 2]), usta: Usta::Szerokie, rumieniec: 0.15, glowa: (0.0, -2.0, 0.0), ..m },
            Typ::Leniuch => Mina { powieki: [0.58, 0.52], usta: Usta::Male, glowa: (0.0, 4.0, 4.0), ..m },
            Typ::Dumny => Mina { powieki: [0.36; 2], skos: -2.0, brwi: Some([(-19.5, 0.0), (-24.0, -1.0)]), usta: Usta::Krzywe, glowa: (0.0, -3.0, -7.0), ..m },
            Typ::Niesmialy => Mina { brwi: Some([(-23.0, -4.5); 2]), usta: Usta::Male, rumieniec: 0.55, wzrok: (-1.6, 2.2), glowa: (-1.0, 3.0, -4.0), ..m },
            Typ::Lobuz => Mina { powieki: [0.36, 0.0], skos: 3.0, brwi: Some([(-17.0, 3.0), (-24.0, -2.0)]), usta: Usta::Krzywe, glowa: (0.0, 0.0, 4.0), ..m },
            Typ::Przytulas => Mina { usta: Usta::Zwykle, rumieniec: 0.4, brwi: Some([(-22.0, -3.0); 2]), glowa: (0.0, 1.0, 6.0), ..m },
            Typ::Powazny => Mina { powieki: [0.2; 2], skos: 2.0, brwi: Some([(-20.0, 1.5); 2]), usta: Usta::Kreska(0.0), glowa: (0.0, -2.0, 0.0), ..m },
        })
    }
}

/// Na ile widać usposobienie, 0..1: silna emocja, sen i zdziwiona buzia je zasłaniają.
fn sila(z: &Poza) -> f32 {
    let emocja = z.smutek.max(z.zlosc).max(z.sen).max(z.zakrywa).max(z.wisi).max(z.odruch.min(0.1) * 10.0).max(z.trik.min(0.1) * 10.0);
    (1.0 - emocja * 1.6).clamp(0.0, 1.0) * (1.0 - z.typ_znika)
}

/// Rumieniec i wzrok dochodzą do tego, co zwierzak akurat robi.
pub(crate) fn dopasuj(z: &Poza) -> Poza {
    let (Some(m), s) = (z.typ.mina(), sila(z)) else { return *z };
    let patrz = (z.patrz.0 + m.wzrok.0 * s, z.patrz.1 + m.wzrok.1 * s);
    Poza { rumieniec: z.rumieniec.max(m.rumieniec * s), patrz, ..*z }
}
/// O ile przesunąć i przechylić głowę.
pub(crate) fn glowa(z: &Poza) -> (f32, f32, f32) {
    // Przy kubełku z popcornem pyszczek musi trafić w ziarno.
    let s = sila(z) * (1.0 - z.schyla.max(z.siega.1)).clamp(0.0, 1.0);
    z.typ.mina().map_or((0.0, 0.0, 0.0), |m| (m.glowa.0 * s, m.glowa.1 * s, m.glowa.2 * s))
}
/// Kołysanie całego ciała w kroku, w stopniach.
pub(crate) fn kolysanie(z: &Poza) -> f32 {
    // W galopie i kicaniu ciało kołysze się już po swojemu.
    let idzie = if z.kica { 0.0 } else { (2.0 - z.chod).clamp(0.0, 1.0) };
    z.typ.chod().kolysze * (z.krok * TAU).sin() * z.ruch.min(1.0) * (1.0 - z.jazda.ile) * idzie * (1.0 - z.typ_znika)
}
pub(crate) fn podskok(z: &Poza) -> f32 {
    lerp(1.0, z.typ.chod().podskok, (1.0 - z.jazda.ile).clamp(0.0, 1.0) * (1.0 - z.typ_znika))
}

/// Kolor tego, co otacza każde oko: łaty pandy, maski szopa albo zwykłego futra. Wołać, zanim oczy są narysowane i przesunięte za wzrokiem.
pub(crate) fn kolor_powiek(p: &Plotno, postac: &dyn Postac, z: &Poza) -> [u32; 2] {
    if let Some(k) = postac.kolor_powieki() {
        return [k; 2];
    }
    let (oczy, futro, (rx, ry)) = (postac.oczy(), postac.futro(), postac.powieka());
    if z.typ.mina().is_none_or(|m| m.powieki == [0.0; 2]) {
        return [futro; 2];
    }
    oczy.map(|(x, y)| {
        // Po bokach i nad okiem; wygrywa kolor najbliższy wszystkim pozostałym, więc pasek czy kropka nie przeszkadza.
        let k: Vec<u32> = [-3.3_f32, -2.9, -2.4, -1.9, -1.2, -0.7, -0.2, 0.2].iter().filter_map(|a| p.kolor_w((x + (rx + 2.5) * a.cos(), y + (ry + 2.5) * a.sin()))).collect();
        let daleko = |a: u32, b: u32| [16, 8, 0].iter().map(|s| ((a >> s & 255) as i32 - (b >> s & 255) as i32).abs()).sum::<i32>();
        k.iter().copied().min_by_key(|a| k.iter().map(|b| daleko(*a, *b)).sum::<i32>()).unwrap_or(futro)
    })
}
/// Czy usposobienie rysuje teraz własne brwi; przy złości i smutku robi to szkielet.
pub(crate) fn brwi(z: &Poza) -> bool {
    z.smutek.max(z.zlosc) < 0.1 && sila(z) >= 0.05 && z.typ.mina().is_some_and(|m| m.brwi.is_some())
}
/// Powieki i brwi, na wierzchu oczu.
pub(crate) fn na_oczach(p: &mut Plotno, postac: &dyn Postac, z: &Poza, kolory: [u32; 2]) {
    let (Some(m), s) = (z.typ.mina(), sila(z)) else { return };
    if s < 0.05 {
        return;
    }
    let (rx, ry) = postac.powieka();
    let widac = z.radosc <= 0.5 && z.mrug <= 0.7 && !z.stroj.ciemne_szkla();
    for (i, (x, y)) in postac.oczy().into_iter().enumerate() {
        let strona = if i == 0 { 1.0 } else { -1.0 };
        let ile = m.powieki[i] * s;
        if widac && ile > 0.03 {
            let brzeg = y + (ry - 0.5) * (2.0 * ile - 1.0);
            let (a, b) = ((x - 14.0, brzeg - m.skos * s * strona), (x + 14.0, brzeg + m.skos * s * strona));
            p.przytnij(&elipsa(x, y, rx, ry).unwrap(), |p| {
                p.wypelnij(&wielokat(&[(x - 14.0, y - 20.0), (x + 14.0, y - 20.0), b, a]), ciemniej(kolory[i], 0.09));
                p.linia(&[a, b], 3.4, CIEMNY);
            });
        }
        if let Some(b) = m.brwi.filter(|_| brwi(z) && postac.miejsce_na_brwi()) {
            // Dodatnie = koniec przy nosie niżej.
            let ((wys, k), g) = (b[i], 3.6 * s);
            let wys = wys - 2.0 * z.radosc;
            // Prawa jest krótsza, bo dalej zaczyna się ucho.
            let (l, r) = if i == 0 { (8.5, 8.5) } else { (8.5, 5.0) };
            p.linia(&[(x - l, y + wys - k * strona), (x, y + wys - 1.6), (x + r, y + wys + k * strona)], g, CIEMNY);
        }
    }
}

/// Usta usposobienia; (x, y) = tuż pod nosem, `w` = połowa szerokości. Zwraca `false`, gdy pasują zwykłe.
pub(crate) fn usta(p: &mut Plotno, x: f32, y: f32, w: f32, z: &Poza) -> bool {
    let Some(m) = z.typ.mina() else { return false };
    if sila(z) < 0.5 || z.pysk > 0.05 {
        return false;
    }
    match m.usta {
        Usta::Zwykle => return false,
        // Zrzęda też się cieszy, tylko nie chce tego pokazać.
        Usta::Kreska(k) => {
            let k = lerp(k, -1.5, z.radosc);
            p.linia(&[(x - w, y + 5.0 + k), (x, y + 5.0), (x + w, y + 5.0 + k)], 3.2, CIEMNY)
        }
        Usta::Krzywe if z.radosc < 0.5 => p.linia(&[(x - 0.8 * w, y + 6.0), (x + 0.24 * w, y + 6.5), (x + 1.24 * w, y + 0.5)], 3.2, CIEMNY),
        Usta::Male if z.radosc < 0.5 => p.linia(&[(x - 4.5, y + 4.5), (x, y + 6.0), (x + 4.5, y + 4.5)], 3.0, CIEMNY),
        Usta::Szerokie if z.radosc < 0.5 && w < 9.0 => {
            usmiech(p, x, y, &Poza { typ: Typ::Zwykly, pysk: 0.45, ..*z });
        }
        _ => return false,
    }
    true
}

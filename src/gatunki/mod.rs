//! Lista gatunków. Rysunek siedzi w `<id>.rs`, teksty w `dane/ciekawostki`, `dane/kwestie` i `dane/komentarze`.
use crate::{
    rzeczy::{Rzecz, Zabawa},
    szkielet::Postac,
};

/// Rasa albo umaszczenie: nazwa do okna i rysunek.
pub type Odmiana = (&'static str, &'static dyn Postac);

pub struct Gatunek {
    pub id: &'static str,
    pub nazwa: &'static str,
    /// Rysunek pierwszej odmiany.
    pub postac: &'static dyn Postac,
    pub odmiany: &'static [Odmiana],
    /// Mnożnik szybkości chodzenia.
    pub tempo: f32,
    /// Mnożnik wielkości na ekranie.
    pub wielkosc: f32,
    pub jedzenie: &'static [Rzecz],
    pub picie: Rzecz,
    pub zabawki: &'static [(Rzecz, Zabawa)],
    pub ciekawostki: &'static str,
    pub kwestie: &'static str,
    /// Co mówi o konkretnych obrazkach: linie `id: tekst` w sekcji `[obrazki]`.
    pub komentarze: &'static str,
    /// Co mówi o rysunkach użytkownika.
    pub rysunki: &'static str,
    /// Rozmowy z innymi gatunkami i kwestie na wspólne sceny.
    pub pary: &'static str,
    /// shortcut: zaślepka rysunku to krótki plik; usunąć, gdy wszystkie gatunki będą narysowane.
    rysunek: bool,
}
impl Gatunek {
    /// Co lubi ta odmiana. Z naszych dinozaurów mięso je tylko T-rex, reszta naprawdę skubała rośliny.
    pub fn je(&self, odmiana: usize) -> &'static [Rzecz] {
        if self.odmiany.get(odmiana).is_some_and(|o| o.0 == "T-rex") { &[Rzecz::Mieso, Rzecz::Kosc, Rzecz::Jajko] } else { self.jedzenie }
    }
}

macro_rules! gatunki {
    ($($id:ident $nazwa:literal $tempo:literal $wielkosc:literal [$($jedzenie:ident),*] $picie:ident [$($zabawka:expr),*];)*) => {
        $(pub mod $id;)*
        pub static WSZYSTKIE: &[Gatunek] = &[$(Gatunek {
            id: stringify!($id),
            nazwa: $nazwa,
            postac: $id::ODMIANY[0].1,
            odmiany: $id::ODMIANY,
            tempo: $tempo,
            wielkosc: $wielkosc,
            jedzenie: &[$(Rzecz::$jedzenie),*],
            picie: Rzecz::$picie,
            zabawki: &[$($zabawka),*],
            ciekawostki: include_str!(concat!("../../dane/ciekawostki/", stringify!($id), ".txt")),
            kwestie: include_str!(concat!("../../dane/kwestie/", stringify!($id), ".txt")),
            komentarze: include_str!(concat!("../../dane/komentarze/", stringify!($id), ".txt")),
            rysunki: include_str!(concat!("../../dane/rysunki/", stringify!($id), ".txt")),
            pary: include_str!(concat!("../../dane/pary/", stringify!($id), ".txt")),
            rysunek: include_str!(concat!(stringify!($id), ".rs")).len() > 1100,
        }),*];
        /// W tej samej kolejności: ciekawostki, kwestie, komentarze, rysunki i pary.
        pub static PO_ANGIELSKU: &[[&str; 5]] = &[$([
            include_str!(concat!("../../dane/en/ciekawostki/", stringify!($id), ".txt")),
            include_str!(concat!("../../dane/en/kwestie/", stringify!($id), ".txt")),
            include_str!(concat!("../../dane/en/komentarze/", stringify!($id), ".txt")),
            include_str!(concat!("../../dane/en/rysunki/", stringify!($id), ".txt")),
            include_str!(concat!("../../dane/en/pary/", stringify!($id), ".txt")),
        ]),*];
    };
}

gatunki! {
    pies "Piesek" 1.00 1.00 [Kosc, Mieso, Marchewka] Miska [(Rzecz::Pilka, Zabawa::Aport)];
    kot "Kotek" 1.05 0.95 [Rybka, Mieso] Fontanna [(Rzecz::Laser, Zabawa::Kropka), (Rzecz::Klebek, Zabawa::Turla)];
    krolik "Królik" 1.15 0.90 [Siano, Koperek, Marchewka] Poidelko [(Rzecz::Wiklina, Zabawa::Turla)];
    panda "Panda" 0.70 1.10 [Bambus, Jablko] KubekBambusowy [(Rzecz::DuzaPilka, Zabawa::Turla)];
    zolw "Żółw" 0.40 0.85 [Mniszek, Salata, Ogorek] MiskaKamien [(Rzecz::Kaluza, Zabawa::Miejsce)];
    pingwin "Pingwin" 0.70 0.95 [Rybka, Krewetka] WiaderkoLodu [(Rzecz::Kamyk, Zabawa::Aport)];
    chomik "Chomik" 1.00 0.75 [Slonecznik, Orzech] Naparstek [(Rzecz::Kolowrotek, Zabawa::Miejsce)];
    lis "Lisek" 1.15 1.00 [Jagody, Jajko, Mieso] KubekBlaszany [(Rzecz::Skarpetka, Zabawa::Kradnie)];
    jez "Jeż" 0.60 0.80 [Robaczek, Jablko] Spodek [(Rzecz::Rolka, Zabawa::Turla)];
    wiewiorka "Wiewiórka" 1.25 0.85 [Orzech, Zoladz] Skorupka [(Rzecz::Szyszka, Zabawa::Kradnie)];
    sowa "Sowa" 0.70 0.90 [Mieso, Robaczek] Konewka [(Rzecz::Myszka, Zabawa::Aport)];
    papuga "Papuga" 0.80 0.80 [Slonecznik, Jablko] Kokos [(Rzecz::Dzwonek, Zabawa::Miejsce)];
    zaba "Żabka" 0.80 0.75 [Mucha, Robaczek] LiscRosy [(Rzecz::Lilia, Zabawa::Miejsce)];
    kaczka "Kaczuszka" 0.70 0.85 [Groszek, Salata] Konewka [(Rzecz::Kaluza, Zabawa::Miejsce)];
    swinka "Świnka morska" 0.90 0.80 [Siano, Papryka, Ogorek] Poidelko [(Rzecz::Tunel, Zabawa::Miejsce)];
    koala "Koala" 0.45 0.95 [Eukaliptus] Filizanka [(Rzecz::Konar, Zabawa::Miejsce)];
    szop "Szop pracz" 0.90 1.00 [Jajko, Jagody, Krewetka] Sloik [(Rzecz::Blyskotka, Zabawa::Kradnie)];
    wydra "Wydra" 0.95 0.95 [Rybka, Krewetka] Muszla [(Rzecz::Kamyk, Zabawa::Turla)];
    aksolotl "Aksolotl" 0.60 0.80 [Robaczek, Krewetka] Szklanka [(Rzecz::Babelki, Zabawa::Miejsce)];
    krowka "Włochata krówka" 0.65 1.10 [Siano, Mniszek, Jablko] Kanka [(Rzecz::Szczotka, Zabawa::Miejsce)];
    kapibara "Kapibara" 0.60 1.10 [Siano, Arbuz] Czarka [(Rzecz::GoraceZrodlo, Zabawa::Miejsce)];
    slon "Słonik" 0.65 1.10 [Banan, Jablko, Siano] Wiadro [(Rzecz::DuzaPilka, Zabawa::Turla)];
    hipopotam "Hipopotamek" 0.60 1.10 [Arbuz, Salata, Siano] Balia [(Rzecz::Kaluza, Zabawa::Miejsce)];
    tygrys "Tygrysek" 1.10 1.05 [Mieso, Rybka] Dzban [(Rzecz::Karton, Zabawa::Miejsce)];
    lew "Lewek" 1.05 1.05 [Mieso, Kosc] Puchar [(Rzecz::Klebek, Zabawa::Turla)];
    lampart "Lamparcik" 1.25 1.00 [Mieso, Rybka] Tykwa [(Rzecz::Konar, Zabawa::Miejsce)];
    zebra "Zebra" 1.20 1.05 [Siano, Marchewka, Jablko] Koryto [(Rzecz::Balonik, Zabawa::Turla)];
    zyrafa "Żyrafa" 0.85 1.15 [Akacja, Marchewka] WysokaSzklanka [(Rzecz::Balonik, Zabawa::Turla)];
    nosorozec "Nosorożec" 0.80 1.10 [Siano, Akacja, Jablko] Beczulka [(Rzecz::Opona, Zabawa::Turla)];
    malpka "Małpka" 1.15 0.90 [Banan, Orzech, Jagody] KubekZeSlomka [(Rzecz::Hustawka, Zabawa::Miejsce)];
    krokodyl "Krokodylek" 0.65 1.00 [Rybka, Mieso, Jajko] Kociolek [(Rzecz::GumowaKaczka, Zabawa::Aport)];
    pandka "Panda czerwona" 0.95 0.95 [Bambus, Jagody, Jajko] MiskaKamien [(Rzecz::Szyszka, Zabawa::Kradnie)];
    leniwiec "Leniwiec" 0.35 0.95 [Akacja, Papryka, Ogorek] Kokos [(Rzecz::Konar, Zabawa::Miejsce)];
    alpaka "Alpaka" 0.80 1.10 [Siano, Marchewka, Jablko] Wiadro [(Rzecz::Wiklina, Zabawa::Turla)];
    kangur "Kangurek" 1.25 1.05 [Siano, Marchewka, Mniszek] KubekBlaszany [(Rzecz::Pilka, Zabawa::Turla)];
    lemur "Lemurek" 1.10 0.90 [Banan, Mniszek, Jagody] Czarka [(Rzecz::Hustawka, Zabawa::Miejsce)];
    surykatka "Surykatka" 1.15 0.80 [Robaczek, Jajko] Spodek [(Rzecz::Tunel, Zabawa::Miejsce)];
    renifer "Reniferek" 0.95 1.10 [Siano, Jablko, Marchewka] WiaderkoLodu [(Rzecz::Dzwonek, Zabawa::Miejsce)];
    foka "Foczka" 0.55 1.00 [Rybka, Krewetka] Balia [(Rzecz::DuzaPilka, Zabawa::Turla)];
    misio "Niedźwiadek" 0.75 1.05 [Rybka, Jagody, Arbuz] Kufel [(Rzecz::DuzaPilka, Zabawa::Turla)];
    fenek "Fenek" 1.20 0.80 [Robaczek, Jajko, Jagody] Czajniczek [(Rzecz::Skarpetka, Zabawa::Kradnie)];
    smok "Smoczek" 1.00 1.05 [Papryczka, Mieso, Babeczka] Rog [(Rzecz::Blyskotka, Zabawa::Kradnie)];
    dino "Dinuś" 0.90 1.05 [Paproc, Salata, Jablko] KamiennyKubek [(Rzecz::Opona, Zabawa::Turla)];
    jednorozec "Jednorożec" 1.15 1.05 [Babeczka, Jablko, Jagody] TeczowyKielich [(Rzecz::Balonik, Zabawa::Turla)];
    kucyk "Kucyk" 1.25 1.05 [Jablko, Marchewka, Siano] Bidon [(Rzecz::DuzaPilka, Zabawa::Turla)];
    owieczka "Owieczka" 0.75 0.95 [Siano, Mniszek, Jablko] Butelka [(Rzecz::Dzwonek, Zabawa::Miejsce)];
    bobr "Bóbr" 0.70 0.95 [Kora, Jablko, Marchewka] Pieniek [(Rzecz::Konar, Zabawa::Miejsce)];
    kurczak "Kurczaczek" 1.05 0.70 [Ziarenka, Robaczek, Salata] KieliszekNaJajko [(Rzecz::Klebek, Zabawa::Turla)];
    mysz "Myszka" 1.30 0.65 [Ser, Ziarenka, Orzech] Nakretka [(Rzecz::Kolowrotek, Zabawa::Miejsce)];
}

pub fn znajdz(id: &str) -> Option<&'static Gatunek> {
    WSZYSTKIE.iter().find(|g| g.id == id)
}
/// Gatunki, które mają już swój rysunek i teksty.
pub fn gotowe() -> impl Iterator<Item = &'static Gatunek> {
    WSZYSTKIE.iter().filter(|g| g.rysunek && !g.ciekawostki.trim().is_empty() && !g.kwestie.trim().is_empty())
}

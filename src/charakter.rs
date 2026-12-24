//! Charakter zależny od gatunku i rasy: mnożniki zachowań, 1.0 = zwyczajnie, zakres 0.3..2.0.
use crate::usposobienie::Typ::{self, *};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Charakter {
    /// Jak często biega i robi sztuczki.
    pub energia: f32,
    /// Jak często podkrada kursor, ikony i okna.
    pub psota: f32,
    /// Jak szybko tęskni i prosi o głaskanie.
    pub pieszczoch: f32,
    /// Jak mocno trzyma kursor i jak długo się gniewa.
    pub upor: f32,
    /// Jak często i długo śpi.
    pub spioch: f32,
    /// Jak często sam zagaduje.
    pub gadula: f32,
    /// Jak łatwo się płoszy.
    pub plochliwy: f32,
    /// Mina, chód i sposób mówienia.
    pub typ: Typ,
    /// Jedno krótkie zdanie do okna wyboru, np. „Uparty gaduła, kocha śnieg”.
    pub opis: &'static str,
}
const ZWYKLY: Charakter =
    Charakter { energia: 1.0, psota: 1.0, pieszczoch: 1.0, upor: 1.0, spioch: 1.0, gadula: 1.0, plochliwy: 1.0, typ: Zwykly, opis: "" };

impl Charakter {
    /// Przy której śnieżce z rzędu ma dość: gbur zaraz po pierwszej, wesołek bardzo późno.
    pub fn cierpliwosc(&self) -> i32 {
        let typ = match self.typ {
            Gbur => 2,
            Dumny | Powazny | Zwykly => 3,
            Niesmialy | Lobuz => 4,
            Leniuch => 5,
            Przytulas => 6,
            Wesolek => 8,
        };
        let upor = (self.upor < 0.75) as i32 - (self.upor > 1.4) as i32;
        (typ + upor).max(2)
    }
    /// Ile sekund złość mija sama: wesołek zapomina po dwóch minutach, uparty gbur pamięta kwadrans.
    pub fn zlosc_mija(&self) -> f32 {
        let typ = match self.typ {
            Gbur => 1.7,
            Dumny => 1.4,
            Wesolek | Przytulas => 0.5,
            Leniuch | Lobuz => 0.7,
            _ => 1.0,
        };
        (300.0 * typ * self.upor).clamp(90.0, 900.0)
    }
}

/// Najpierw szuka rasy, potem samego gatunku (pusta nazwa odmiany).
pub fn charakter(gatunek: &str, odmiana: &str) -> Charakter {
    let szukaj = |o: &str| CHARAKTERY.iter().find(|c| c.0 == gatunek && c.1 == o).map(|c| c.2);
    szukaj(odmiana).or_else(|| szukaj("")).unwrap_or(ZWYKLY)
}

const fn c([energia, psota, pieszczoch, upor, spioch, gadula, plochliwy]: [f32; 7], typ: Typ, opis: &'static str) -> Charakter {
    Charakter { energia, psota, pieszczoch, upor, spioch, gadula, plochliwy, typ, opis }
}

/// (gatunek, nazwa odmiany z `ODMIANY` albo "", charakter); liczby w kolejności pól `Charakter`.
#[rustfmt::skip]
const CHARAKTERY: &[(&str, &str, Charakter)] = &[
    ("pies", "", c([1.3, 1.1, 1.5, 0.7, 0.9, 1.2, 0.7], Wesolek, "Wierny entuzjasta, cieszy się ze wszystkiego")),
    ("pies", "Kundelek", c([1.2, 1.2, 1.6, 0.8, 0.9, 1.0, 0.9], Lobuz, "Sprytny i wdzięczny, jedyny w swoim rodzaju")),
    ("pies", "Husky", c([1.7, 1.5, 1.0, 1.8, 0.7, 1.9, 0.5], Lobuz, "Uparty gaduła, kocha śnieg i długie biegi")),
    ("pies", "Dalmatyńczyk", c([1.8, 1.1, 1.3, 1.1, 0.7, 0.9, 0.8], Wesolek, "Niezmordowany biegacz, źle znosi nudę")),
    ("pies", "Owczarek niemiecki", c([1.3, 0.6, 1.1, 1.2, 0.7, 0.8, 0.3], Powazny, "Czujny strażnik, lubi mieć zadanie")),
    ("pies", "Labrador", c([1.5, 1.4, 1.5, 0.6, 0.9, 1.0, 0.3], Wesolek, "Wesoły łakomczuch, wskoczy do każdej kałuży")),
    ("pies", "Golden retriever", c([1.1, 0.7, 2.0, 0.4, 1.0, 0.8, 0.3], Przytulas, "Łagodny przyjaciel wszystkich, ekspert od przytulania")),
    ("pies", "Corgi", c([1.4, 1.3, 1.0, 1.6, 0.8, 1.4, 0.5], Lobuz, "Odważny pasterz na krótkich nóżkach")),
    ("pies", "Pudel", c([1.5, 1.1, 1.3, 1.0, 0.7, 1.1, 1.0], Dumny, "Bystrzak z klasą, uczy się sztuczek w mig")),
    ("pies", "Buldog", c([0.5, 0.6, 1.2, 1.9, 1.5, 0.7, 0.3], Gbur, "Marsowa mina, chrapanie i serce z waty")),
    ("pies", "Basset", c([0.3, 0.4, 1.3, 1.3, 2.0, 0.6, 0.4], Leniuch, "Uszy do ziemi, oczy do litości, kanapa na zawsze")),
    ("kot", "", c([0.8, 1.4, 0.7, 1.5, 1.7, 0.8, 1.0], Dumny, "Dumny arystokrata, głaskanie tylko na jego zasadach")),
    ("kot", "Szary pręgowany", c([1.1, 1.5, 0.8, 1.2, 1.4, 0.7, 1.0], Lobuz, "Podwórkowy łowca, zna każdy zakamarek")),
    ("kot", "Rudy pręgowany", c([1.2, 1.7, 1.5, 0.9, 1.6, 1.2, 0.5], Wesolek, "Rudy kumpel, pierwszy do zabawy i do miski")),
    ("kot", "Czarny", c([0.9, 1.2, 1.2, 1.2, 1.5, 0.5, 1.0], Niesmialy, "Tajemniczy cień, w środku pieszczoch")),
    ("kot", "Syjamski", c([1.6, 1.4, 1.8, 1.4, 0.7, 2.0, 0.8], Przytulas, "Największy gaduła wśród kotów, nie znosi samotności")),
    ("kot", "Trikolor", c([1.2, 1.4, 0.8, 1.7, 1.2, 1.1, 0.9], Gbur, "Charakterek w trzech kolorach")),
    ("kot", "Brytyjski niebieski", c([0.5, 0.6, 0.7, 1.1, 1.8, 0.4, 0.5], Leniuch, "Flegmatyk o pluszowych policzkach")),
    ("kot", "Biały", c([0.8, 0.9, 1.0, 1.2, 1.6, 0.8, 1.2], Dumny, "Pedant w białym futrze, ciągle się myje")),
    ("krolik", "", c([1.2, 0.8, 1.0, 0.9, 1.0, 0.5, 1.7], Niesmialy, "Czujny i nieśmiały, z radości kica")),
    ("krolik", "Łaciaty", c([1.6, 1.0, 1.0, 0.9, 0.8, 0.6, 1.4], Wesolek, "Żywy i wesoły, wszędzie go pełno")),
    ("krolik", "Dziki", c([1.5, 0.5, 0.4, 1.0, 0.6, 0.4, 2.0], Niesmialy, "Nieufny dzikus, znika przy pierwszym szeleście")),
    ("krolik", "Wiedeński biały", c([0.6, 0.5, 1.2, 0.6, 1.3, 0.4, 1.0], Przytulas, "Spokojny i łagodny, z niebieskimi oczami")),
    ("krolik", "Baran", c([0.7, 0.6, 1.7, 0.6, 1.4, 0.4, 0.8], Przytulas, "Miękki pieszczoch z opadniętymi uszami")),
    ("krolik", "Kalifornijski", c([0.8, 0.5, 1.3, 0.6, 1.1, 0.5, 1.1], Powazny, "Zrównoważony i delikatny, lubi stały rozkład dnia")),
    ("panda", "", c([0.5, 0.6, 1.0, 0.9, 1.6, 0.7, 0.7], Leniuch, "Leniwa smakoszka, żyje od bambusa do bambusa")),
    ("panda", "Brązowa z Qinling", c([0.8, 0.5, 1.1, 0.8, 1.3, 0.5, 1.6], Niesmialy, "Rzadki gość z gór, chowa się za bambusem")),
    ("panda", "Biała", c([1.2, 1.0, 1.2, 0.7, 1.1, 1.0, 0.8], Wesolek, "Biała jak kulka śniegu, turla się dla zabawy")),
    ("zolw", "", c([0.3, 0.4, 0.7, 1.3, 1.3, 0.6, 1.0], Leniuch, "Powolny filozof, nigdzie się nie spieszy")),
    ("zolw", "Błotny", c([0.6, 0.5, 0.4, 1.0, 1.2, 0.4, 1.9], Niesmialy, "Ostrożny, na byle szelest wskakuje do wody")),
    ("zolw", "Stepowy", c([0.8, 0.8, 0.9, 1.7, 1.8, 0.6, 0.5], Gbur, "Uparty kopacz, potrafi przespać pół roku")),
    ("zolw", "Czerwonolicy", c([0.7, 0.8, 0.7, 1.1, 1.4, 0.7, 1.0], Leniuch, "Miłośnik opalania, rumieni się od urodzenia")),
    ("zolw", "Zielony morski", c([1.3, 0.4, 0.7, 1.0, 0.9, 0.5, 0.7], Powazny, "Wieczny wędrowiec, w wodzie całkiem szybki")),
    ("zolw", "Promienisty", c([0.5, 0.5, 0.9, 1.3, 1.2, 0.8, 0.7], Dumny, "Gwiazdy na skorupie, nosi je jak koronę")),
    ("pingwin", "", c([1.0, 0.9, 0.8, 0.9, 0.9, 1.0, 0.8], Dumny, "Dżentelmen we fraku, ceni dobre maniery")),
    ("pingwin", "Adeli", c([1.4, 1.7, 0.7, 1.3, 0.8, 1.2, 0.6], Lobuz, "Ciekawski zbieracz cudzych kamyków")),
    ("pingwin", "Cesarski", c([0.5, 0.4, 1.1, 1.0, 1.0, 0.6, 0.4], Powazny, "Cierpliwy olbrzym, sam spokój")),
    ("pingwin", "Skalny", c([1.6, 1.5, 0.5, 1.8, 0.7, 1.6, 0.4], Gbur, "Zadziorny skoczek z żółtymi brwiami")),
    ("pingwin", "Maskowy", c([1.2, 1.0, 0.6, 1.7, 1.7, 1.0, 0.6], Gbur, "Drzemie po kilka sekund, kłóci się całą resztę dnia")),
    ("pingwin", "Mały niebieski", c([1.0, 0.6, 0.8, 0.8, 1.2, 1.3, 1.6], Niesmialy, "Nieśmiały nocny marek w granatowym fraczku")),
    ("chomik", "", c([1.4, 1.1, 0.7, 0.8, 1.3, 0.7, 1.4], Powazny, "Kierownik spiżarni, wszystko chowa w policzki")),
    ("chomik", "Syryjski złoty", c([1.2, 1.1, 1.0, 1.2, 1.3, 0.6, 1.0], Gbur, "Samotnik z zasadami, spokojny na dłoni")),
    ("chomik", "Dżungarski", c([1.2, 0.8, 1.3, 0.6, 1.2, 0.7, 1.2], Przytulas, "Łagodny maluch w futrzanych kapciach")),
    ("chomik", "Roborowskiego", c([2.0, 1.2, 0.3, 0.7, 0.6, 0.6, 1.9], Niesmialy, "Najmniejszy i najszybszy, nie daje się złapać")),
    ("chomik", "Perłowy", c([0.7, 0.6, 0.9, 0.7, 1.9, 0.4, 1.0], Leniuch, "Perełka wśród śpiochów, wstaje na kolację")),
    ("lis", "", c([1.2, 1.7, 0.8, 1.1, 1.0, 1.0, 1.1], Lobuz, "Chytry złodziejaszek skarpetek")),
    ("lis", "Lis polarny", c([1.3, 1.3, 0.7, 1.1, 1.1, 0.7, 0.9], Powazny, "Wytrwały piechur, mróz mu niestraszny")),
    ("lis", "Srebrny", c([1.0, 1.2, 1.7, 0.7, 0.9, 1.0, 0.5], Przytulas, "Merda ogonem jak pies, ciągnie go do ludzi")),
    ("lis", "Krzyżak", c([1.1, 1.0, 0.7, 1.4, 0.9, 0.8, 1.0], Dumny, "Krzyż na grzbiecie i maniery z wyższych sfer")),
    ("jez", "", c([0.7, 0.6, 0.6, 1.5, 1.5, 0.6, 1.6], Gbur, "Zrzęda o miękkim sercu")),
    ("jez", "Białobrzuchy", c([1.0, 0.6, 0.8, 1.3, 1.4, 0.5, 1.9], Niesmialy, "Domowy nieśmiałek, prycha ze strachu")),
    ("jez", "Uszaty", c([1.7, 1.0, 0.6, 1.0, 1.2, 0.6, 1.2], Wesolek, "Sprinter, woli uciec, niż się zwinąć")),
    ("jez", "Cynamonowy", c([1.0, 0.7, 1.6, 0.6, 1.3, 0.8, 0.8], Przytulas, "Pachnie szarlotką i chce się przytulać, ostrożnie")),
    ("jez", "Łaciaty", c([1.4, 1.6, 0.9, 1.0, 1.0, 1.1, 0.8], Lobuz, "Każda łata z innej przygody")),
    ("jez", "Albinos", c([0.6, 0.5, 0.8, 0.9, 2.0, 0.4, 1.1], Leniuch, "Różowe oczy, wiecznie przymknięte")),
    ("wiewiorka", "", c([1.8, 1.3, 0.6, 0.8, 0.7, 1.6, 1.4], Wesolek, "Roztrzepana gaduła, wiecznie szuka orzechów")),
    ("wiewiorka", "Szara", c([1.5, 1.7, 1.0, 1.2, 0.7, 1.2, 0.6], Lobuz, "Śmiała bywalczyni parków, sama podejdzie po orzech")),
    ("wiewiorka", "Pręgowiec", c([1.7, 1.2, 0.5, 1.1, 1.4, 1.5, 1.5], Powazny, "Zapobiegliwa zbieraczka, ostrzega ćwierkaniem")),
    ("wiewiorka", "Czarna", c([1.3, 1.0, 0.7, 1.3, 0.8, 0.8, 0.9], Dumny, "Zawsze w wieczorowym futrze")),
    ("wiewiorka", "Biała", c([1.2, 0.6, 1.0, 0.6, 1.0, 0.6, 1.8], Niesmialy, "Najrzadsza w parku i trochę tym speszona")),
    ("sowa", "", c([0.6, 0.5, 0.6, 1.1, 1.4, 1.3, 0.8], Dumny, "Pani profesor, ma wykład na każdy temat")),
    ("sowa", "Uszatka", c([0.5, 0.4, 0.7, 0.9, 1.4, 0.7, 1.3], Niesmialy, "Mistrzyni udawania gałęzi")),
    ("sowa", "Śnieżna", c([0.8, 0.6, 0.5, 1.2, 1.0, 0.6, 0.6], Powazny, "Białe opanowanie, czuwa także za dnia")),
    ("sowa", "Płomykówka", c([1.0, 0.8, 0.7, 1.0, 1.1, 1.6, 1.2], Wesolek, "Nocna śpiewaczka bez talentu do śpiewu")),
    ("sowa", "Puszczyk", c([0.7, 0.9, 0.6, 1.6, 1.3, 1.4, 0.5], Gbur, "Pilnuje swojego drzewa i głośno o tym pohukuje")),
    ("sowa", "Pójdźka", c([1.4, 1.1, 1.0, 1.2, 0.8, 1.2, 0.7], Lobuz, "Mała i śmiała, kłania się wszystkiemu, co ją dziwi")),
    ("papuga", "", c([1.3, 1.3, 1.4, 1.1, 0.8, 2.0, 0.8], Dumny, "Gwiazda estrady, mówi bez przerwy")),
    ("papuga", "Ararauna", c([1.2, 1.3, 1.7, 1.0, 0.8, 1.6, 0.5], Wesolek, "Towarzyska gwiazda, łatwo się zaprzyjaźnia")),
    ("papuga", "Falista", c([1.6, 0.9, 1.1, 0.6, 0.9, 1.9, 1.3], Wesolek, "Ćwierka od rana, kocha towarzystwo")),
    ("papuga", "Kakadu", c([1.5, 1.8, 2.0, 1.6, 0.7, 1.8, 0.6], Przytulas, "Przytulanka z wielkim głosem, nie znosi nudy")),
    ("papuga", "Żako", c([0.7, 0.8, 1.0, 1.3, 0.8, 1.4, 1.5], Powazny, "Ostrożny mędrzec, zapamięta każde słowo")),
    ("papuga", "Ara czerwona", c([1.6, 1.8, 1.1, 1.5, 0.7, 1.9, 0.4], Lobuz, "Czerwona jak alarm i tak samo głośna")),
    ("zaba", "", c([1.0, 0.8, 0.7, 1.1, 1.0, 1.1, 1.3], Dumny, "Królewna stawu, lubi ukłony")),
    ("zaba", "Rzekotka drzewna", c([1.4, 0.9, 0.9, 0.8, 0.9, 1.9, 1.2], Wesolek, "Malutka, a kumka na całą okolicę")),
    ("zaba", "Chwytnica kolorowa", c([0.8, 0.7, 0.8, 0.8, 1.7, 0.6, 1.6], Leniuch, "Śpi cały dzień, straszy czerwonymi oczami")),
    ("zaba", "Drzewołaz niebieski", c([1.3, 1.2, 0.5, 1.4, 0.6, 0.9, 0.4], Lobuz, "Mały, śmiały i jaskrawy")),
    ("zaba", "Żaba trawna", c([0.8, 0.6, 0.8, 0.7, 1.4, 0.5, 1.4], Niesmialy, "Cicha i skromna, lubi chłód")),
    ("zaba", "Ropucha szara", c([0.4, 0.4, 1.0, 1.4, 1.4, 0.6, 0.5], Gbur, "Flegmatyczna ogrodniczka, woli chodzić, niż skakać")),
    ("kaczka", "", c([1.1, 0.8, 1.0, 0.9, 0.9, 1.3, 1.0], Powazny, "Kapitan żeglugi kałużowej")),
    ("kaczka", "Żółte kaczątko", c([1.5, 0.9, 2.0, 0.4, 1.2, 1.5, 1.6], Przytulas, "Puchaty maluch, chodzi za tobą krok w krok")),
    ("kaczka", "Kaczor krzyżówka", c([1.0, 0.8, 0.7, 1.2, 0.9, 0.6, 0.8], Dumny, "Elegant z zieloną głową, kwacze półgłosem")),
    ("kaczka", "Kaczka krzyżówka", c([1.1, 0.7, 1.2, 1.1, 0.8, 1.8, 1.0], Powazny, "Głośna i zaradna, trzyma załogę w ryzach")),
    ("kaczka", "Pekińska", c([0.7, 0.6, 1.3, 0.6, 1.1, 1.4, 0.6], Przytulas, "Domatorka, spokojna i towarzyska")),
    ("kaczka", "Mandarynka", c([1.0, 0.5, 0.6, 0.8, 0.9, 0.5, 1.7], Niesmialy, "Wstydliwa piękność, mieszka w dziupli")),
    ("swinka", "", c([0.9, 0.5, 1.3, 0.7, 0.9, 1.4, 1.8], Niesmialy, "Strachliwa pieszczocha, piszczy na widok jedzenia")),
    ("swinka", "Ruda gładka", c([1.5, 0.9, 1.2, 0.6, 0.8, 1.6, 0.9], Wesolek, "Z radości podskakuje jak popcorn")),
    ("swinka", "Czarno-biała", c([1.0, 0.6, 0.9, 1.0, 0.8, 1.0, 1.0], Powazny, "W ubarwieniu galowym, pilnuje pory sałaty")),
    ("swinka", "Rozetka", c([1.3, 1.5, 1.0, 1.2, 0.8, 1.3, 0.8], Lobuz, "Sierść w każdą stronę, pomysły też")),
    ("swinka", "Kremowa", c([0.7, 0.5, 1.9, 0.5, 1.3, 0.9, 1.0], Przytulas, "Miękka jak budyń, kolana to jej ulubione miejsce")),
    ("koala", "", c([0.3, 0.3, 1.2, 0.9, 2.0, 0.4, 0.6], Leniuch, "Śpioch i przytulak, energię odkłada na jutro")),
    ("koala", "Południowy", c([0.4, 0.5, 0.8, 1.6, 1.7, 0.7, 0.5], Gbur, "Większy, puchatszy i niewyspany mimo dwudziestu godzin snu")),
    ("koala", "Biały", c([0.4, 0.4, 1.9, 0.6, 1.6, 0.5, 0.7], Przytulas, "Trzyma się człowieka jak eukaliptusa")),
    ("szop", "", c([1.3, 2.0, 0.8, 1.3, 1.0, 1.0, 0.9], Lobuz, "Nocny handlarz, wszystko obmaca łapkami")),
    ("szop", "Blond", c([1.4, 1.3, 1.2, 0.8, 0.9, 1.3, 0.6], Wesolek, "Słoneczna maska, z każdego kosza robi imprezę")),
    ("szop", "Rudobrązowy", c([1.0, 1.2, 0.7, 1.7, 1.1, 0.9, 0.7], Gbur, "Liczy swoje skarby i nikomu nie pożycza")),
    ("szop", "Ciemny", c([0.9, 1.0, 0.9, 1.0, 1.1, 0.4, 1.7], Niesmialy, "Cień z obrączkami na ogonie, wychodzi, gdy nikt nie patrzy")),
    ("wydra", "", c([1.7, 1.2, 1.2, 0.8, 0.9, 1.2, 0.7], Wesolek, "Sportsmenka, ze wszystkiego robi zawody")),
    ("wydra", "Kałan morski", c([0.9, 1.1, 1.5, 0.7, 1.4, 0.8, 0.6], Leniuch, "Dryfuje na plecach z kamykiem pod pachą")),
    ("wydra", "Arirania", c([1.5, 1.2, 1.0, 1.5, 0.8, 1.9, 0.4], Powazny, "Hałaśliwa kapitanka wielkiej rodziny")),
    ("wydra", "Wyderka orientalna", c([1.8, 1.4, 1.6, 0.7, 0.8, 1.7, 0.8], Lobuz, "Drobna wiercipięta, wszystko sprawdza paluszkami")),
    ("aksolotl", "", c([0.5, 0.5, 1.0, 0.6, 1.0, 0.9, 0.8], Wesolek, "Wiecznie uśmiechnięty, dziwi się wszystkiemu")),
    ("aksolotl", "Dziki", c([0.5, 0.8, 0.6, 1.5, 1.1, 0.6, 0.8], Gbur, "Z samego dna jeziora i z takim samym humorem")),
    ("aksolotl", "Złoty", c([0.6, 0.5, 0.9, 1.2, 0.9, 0.8, 0.5], Dumny, "Świeci jak moneta i dobrze o tym wie")),
    ("aksolotl", "Czarny", c([0.4, 0.4, 1.0, 0.7, 1.8, 0.4, 0.9], Leniuch, "Leży na dnie i to jest cały plan dnia")),
    ("aksolotl", "Albinos", c([0.6, 0.4, 1.7, 0.5, 1.0, 0.7, 1.0], Przytulas, "Różowe skrzela, wielkie serce")),
    ("krowka", "", c([0.7, 0.5, 1.4, 0.9, 1.1, 0.9, 0.6], Przytulas, "Dobroduszna góralka z grzywką na oczach")),
    ("krowka", "Czarna", c([0.8, 0.7, 0.7, 1.8, 1.0, 0.7, 0.4], Gbur, "Pierwotna barwa rasy i pierwotny upór")),
    ("krowka", "Żółtawa", c([0.9, 0.6, 1.2, 0.7, 1.0, 1.4, 0.5], Wesolek, "Słoneczna jak łąka w lipcu")),
    ("krowka", "Biała", c([0.7, 0.4, 0.9, 1.2, 1.0, 0.7, 0.6], Dumny, "Czysta grzywka mimo błota po kolana")),
    ("krowka", "Srebrna", c([0.6, 0.4, 1.1, 0.7, 1.2, 0.5, 1.6], Niesmialy, "Zagląda na świat zza srebrnej zasłonki")),
    ("kapibara", "", c([0.4, 0.3, 1.2, 0.4, 1.3, 0.6, 0.4], Leniuch, "Oaza spokoju, dogada się z każdym")),
    ("kapibara", "Piaskowa", c([0.7, 0.5, 1.8, 0.4, 1.1, 0.8, 0.4], Przytulas, "Każdy może się o nią oprzeć i prawie każdy to robi")),
    ("kapibara", "Czekoladowa", c([0.6, 0.4, 0.9, 0.8, 1.1, 0.5, 0.6], Powazny, "Ratowniczka gorących źródeł, czuwa z wody")),
    ("slon", "", c([0.8, 0.7, 1.5, 0.9, 0.9, 0.9, 0.8], Przytulas, "Czuły, wszystko pamięta, potyka się o własną trąbę")),
    ("slon", "Leśny", c([0.7, 0.6, 1.0, 0.9, 1.0, 0.5, 1.5], Niesmialy, "Cichy ogrodnik z gęstego lasu")),
    ("slon", "Indyjski", c([0.9, 0.7, 1.2, 0.8, 0.8, 1.1, 0.6], Wesolek, "Maluje trąbą i chlapie z rozmachem")),
    ("slon", "Biały", c([0.6, 0.4, 0.9, 1.3, 1.0, 0.8, 0.4], Dumny, "Przywykł do pałaców, prosi o dywan")),
    ("hipopotam", "", c([1.0, 1.1, 0.9, 1.6, 1.2, 1.1, 0.5], Gbur, "Chlapie, burczy i łatwo się złości")),
    ("hipopotam", "Karłowaty", c([0.8, 0.6, 0.6, 0.8, 1.2, 0.4, 1.8], Niesmialy, "Nieśmiały samotnik, woli las od tłoku")),
    ("hipopotam", "Różowy", c([0.9, 0.8, 1.6, 0.8, 1.2, 1.2, 0.6], Przytulas, "Policzki rumiane na stałe, uścisk wagi ciężkiej")),
    ("tygrys", "", c([1.3, 1.3, 1.1, 1.2, 1.2, 1.0, 0.9], Lobuz, "Wielki łowca, który trochę się boi")),
    ("tygrys", "Syberyjski", c([1.2, 1.0, 0.9, 1.2, 1.3, 0.7, 0.7], Powazny, "Śnieżny wędrowiec w grubym futrze")),
    ("tygrys", "Biały", c([1.0, 0.8, 0.8, 1.3, 1.2, 0.7, 0.5], Dumny, "Niebieskie oczy i mina z portretu")),
    ("tygrys", "Złoty", c([1.0, 0.8, 1.7, 0.7, 1.4, 1.0, 0.5], Przytulas, "Najmniej groźny z tygrysów, najbardziej puchaty")),
    ("lew", "", c([0.9, 1.0, 1.2, 1.3, 1.7, 1.2, 0.5], Dumny, "Przyszły król, ćwiczy groźny ryk")),
    ("lew", "Lwica", c([1.4, 1.0, 1.2, 1.3, 1.3, 0.7, 0.5], Powazny, "Zaradna łowczyni, trzyma rodzinę razem")),
    ("lew", "Biały lew", c([0.8, 0.6, 1.1, 0.9, 1.4, 0.6, 1.3], Niesmialy, "Król, który woli nie przemawiać")),
    ("lew", "Ciemnogrzywy", c([0.8, 0.8, 0.7, 1.8, 1.6, 1.1, 0.3], Gbur, "Najciemniejsza grzywa w okolicy i najkrótsza cierpliwość")),
    ("lampart", "", c([1.4, 1.5, 0.5, 1.3, 1.1, 0.4, 1.0], Lobuz, "Cichy agent i akrobata, mówi mało")),
    ("lampart", "Irbis śnieżny", c([1.3, 0.8, 0.7, 0.9, 1.2, 0.3, 1.7], Niesmialy, "Nieśmiały duch gór, nie umie ryczeć")),
    ("lampart", "Jaguar", c([1.2, 1.2, 0.7, 1.6, 1.1, 0.7, 0.4], Dumny, "Pewny siebie siłacz, kocha wodę")),
    ("lampart", "Czarna pantera", c([1.1, 1.0, 0.7, 1.3, 1.1, 0.4, 0.6], Powazny, "Nocna warta, widać tylko oczy")),
    ("zebra", "", c([1.2, 0.6, 0.8, 1.0, 0.7, 1.0, 1.4], Dumny, "Stylistka w paski, pilnuje dobrego gustu")),
    ("zebra", "Źrebak", c([1.8, 1.2, 1.6, 0.5, 1.2, 1.2, 1.6], Wesolek, "Kudłaty maluch na za długich nogach")),
    ("zebra", "Grevy'ego", c([0.9, 0.5, 0.5, 1.4, 0.7, 0.7, 0.9], Gbur, "Niezależna samotniczka w cienkie paseczki")),
    ("zebra", "Górska", c([1.4, 0.6, 0.7, 1.1, 0.7, 0.8, 1.2], Wesolek, "Zwinna alpinistka, stromizny jej niestraszne")),
    ("zyrafa", "", c([0.8, 0.5, 0.9, 0.7, 0.4, 0.8, 1.0], Przytulas, "Łagodna i rozmarzona, wszystko widzi z góry")),
    ("zyrafa", "Masajska", c([0.8, 0.6, 0.8, 1.2, 0.5, 0.8, 0.6], Dumny, "Łaty jak liście winorośli, spojrzenie z góry")),
    ("zyrafa", "Rothschilda", c([1.2, 0.8, 1.1, 0.7, 0.5, 1.1, 0.6], Wesolek, "Zajrzy każdemu do okna, najchętniej w porze śniadania")),
    ("zyrafa", "Biała", c([0.7, 0.4, 0.8, 0.6, 0.5, 0.4, 1.8], Niesmialy, "Tak rzadka, że sama się dziwi")),
    ("nosorozec", "", c([1.1, 1.2, 1.1, 1.3, 1.1, 0.8, 0.9], Przytulas, "Rozpędzony czołg z miękkim sercem")),
    ("nosorozec", "Czarny", c([1.4, 1.1, 0.5, 1.6, 0.8, 0.8, 1.7], Gbur, "Nerwowy samotnik, najpierw szarżuje, potem pyta")),
    ("nosorozec", "Indyjski", c([0.8, 0.8, 0.9, 1.0, 1.2, 0.9, 0.7], Leniuch, "Opancerzony pływak, miłośnik błota")),
    ("nosorozec", "Sumatrzański", c([1.0, 0.9, 0.8, 0.8, 1.1, 2.0, 1.3], Wesolek, "Mały i włochaty, ciągle sobie podśpiewuje")),
    ("malpka", "", c([1.9, 1.8, 1.2, 1.0, 0.7, 1.6, 0.7], Lobuz, "Pomysłowa psotnica, ma siedem pomysłów na minutę")),
    ("malpka", "Kapucynka", c([1.6, 2.0, 1.0, 1.2, 0.7, 1.2, 0.8], Lobuz, "Wynalazczyni, z każdego kamienia zrobi narzędzie")),
    ("malpka", "Makak japoński", c([0.9, 0.8, 1.4, 1.0, 1.4, 0.7, 0.7], Leniuch, "Miłośniczka ciepłych kąpieli i śnieżek")),
    ("malpka", "Szympansik", c([1.5, 1.6, 1.7, 1.1, 0.9, 1.6, 0.6], Wesolek, "Mały myśliciel, uwielbia łaskotki")),
    ("malpka", "Sajmiri", c([2.0, 1.5, 0.9, 0.6, 0.6, 1.7, 1.4], Wesolek, "Żywe srebro, w grupie najraźniej")),
    ("malpka", "Tamaryna cesarska", c([1.3, 0.8, 1.0, 0.9, 1.0, 1.1, 1.2], Dumny, "Ma wielkie wąsy i jeszcze większe plany")),
    ("krokodyl", "", c([0.5, 1.0, 1.2, 1.1, 1.5, 0.8, 0.5], Przytulas, "Groźny tylko z uśmiechu")),
    ("krokodyl", "Aligator", c([0.5, 0.8, 1.1, 0.8, 1.7, 0.7, 0.4], Leniuch, "Wyluzowany mieszkaniec bagien")),
    ("krokodyl", "Gawial", c([0.7, 0.5, 0.8, 0.6, 1.1, 0.5, 1.5], Niesmialy, "Nieśmiały rybak z bardzo długim pyskiem")),
    ("krokodyl", "Albinos", c([0.4, 0.5, 1.0, 1.4, 1.4, 0.7, 0.4], Dumny, "Unika słońca, bo cera wymaga troski")),
    ("pandka", "", c([1.2, 0.9, 0.9, 0.9, 1.4, 0.8, 1.6], Niesmialy, "Staje na dwóch łapkach i udaje groźną")),
    ("pandka", "Chińska", c([1.4, 1.5, 0.9, 1.1, 1.1, 1.0, 0.7], Lobuz, "Ogon w pierścienie, łapki w cudzych jabłkach")),
    ("pandka", "Jasna", c([0.7, 0.5, 1.6, 0.6, 1.6, 0.6, 0.9], Przytulas, "Zawija się we własny ogon i robi obok miejsce")),
    ("leniwiec", "", c([0.3, 0.3, 1.1, 0.8, 1.9, 0.4, 0.4], Leniuch, "Najpowolniejszy z powolnych, zawsze pogodny")),
    ("leniwiec", "Dwupalczasty", c([0.5, 0.4, 0.9, 1.1, 1.7, 0.5, 0.6], Leniuch, "Sprinter wśród leniwców, czyli nadal powolny")),
    ("leniwiec", "Zielonkawy", c([0.3, 0.4, 1.6, 0.6, 1.6, 0.5, 0.4], Przytulas, "Porasta glonami, bo nie chce puścić")),
    ("alpaka", "", c([0.8, 0.6, 0.9, 1.2, 0.9, 0.9, 1.2], Dumny, "Elegantka z grzywką, dba o fryzurę")),
    ("alpaka", "Karmelowa", c([1.0, 0.7, 1.6, 0.6, 0.9, 1.0, 0.8], Przytulas, "Słodka jak nazwa, miękka jak sweter")),
    ("alpaka", "Brązowa", c([0.8, 0.9, 0.6, 1.7, 1.0, 0.7, 0.6], Gbur, "Pluje tylko z ważnych powodów, a ma ich sporo")),
    ("alpaka", "Czarna", c([0.8, 0.5, 0.9, 0.8, 1.0, 0.5, 1.6], Niesmialy, "Zerka spod grzywki i liczy, że nikt nie patrzy")),
    ("alpaka", "Suri", c([1.2, 0.8, 1.1, 1.0, 0.7, 1.2, 0.7], Wesolek, "Dredy fruwają w rytm każdej piosenki")),
    ("kangur", "", c([1.9, 1.1, 0.8, 1.1, 0.9, 1.1, 0.8], Wesolek, "Trener, który nie umie usiedzieć")),
    ("kangur", "Walabia", c([1.5, 0.9, 0.8, 0.7, 0.9, 0.8, 1.6], Niesmialy, "Mały i płochliwy, za to bardzo skoczny")),
    ("kangur", "Szary", c([1.5, 1.7, 0.8, 1.2, 0.9, 1.0, 0.6], Lobuz, "Kieszenie pełne cudzych drobiazgów")),
    ("kangur", "Albinos", c([1.1, 0.7, 1.7, 0.6, 1.0, 0.8, 1.0], Przytulas, "Skacze prosto w objęcia")),
    ("lemur", "", c([1.5, 1.3, 1.1, 0.8, 1.0, 1.4, 0.9], Wesolek, "Dusza towarzystwa z pasiastym ogonem")),
    ("lemur", "Katta", c([1.2, 1.1, 1.3, 0.9, 1.1, 1.2, 0.9], Leniuch, "Słoneczny imprezowicz, najpierw się opala")),
    ("lemur", "Wari czarno-biały", c([1.3, 1.0, 0.9, 1.1, 1.0, 2.0, 0.9], Lobuz, "Najgłośniejszy krzykacz w całym lesie")),
    ("lemur", "Sifaka", c([1.7, 0.8, 1.0, 0.7, 1.0, 0.8, 1.2], Wesolek, "Urodzony tancerz, po ziemi skacze bokiem")),
    ("lemur", "Wari rudy", c([1.0, 0.8, 1.6, 0.9, 1.0, 1.7, 0.7], Przytulas, "Rudy szalik na szyję, sam się zawiązuje")),
    ("surykatka", "", c([1.4, 0.9, 1.0, 0.9, 0.7, 1.2, 1.6], Powazny, "Strażniczka na posterunku, widzi wszystko")),
    ("surykatka", "Ruda", c([1.6, 1.6, 1.0, 1.0, 0.7, 1.4, 0.8], Lobuz, "Schodzi z warty, żeby coś zmalować")),
    ("surykatka", "Ciemna", c([0.9, 0.7, 0.7, 1.7, 0.8, 0.9, 0.8], Gbur, "Pilnuje norki i ma uwagi do wszystkich")),
    ("renifer", "", c([1.1, 0.5, 1.1, 0.8, 0.8, 0.8, 0.9], Powazny, "Kapitan zimowych lotów, zawsze gotowy na święta")),
    ("renifer", "Czerwononosy", c([1.3, 0.7, 1.4, 0.7, 0.6, 1.1, 0.6], Wesolek, "Świąteczny przewodnik z lampką na nosie")),
    ("renifer", "Leśny", c([1.0, 0.4, 0.8, 0.7, 0.9, 0.5, 1.7], Niesmialy, "Cichy jak las po śniegu")),
    ("renifer", "Biały", c([0.9, 0.5, 0.9, 1.2, 0.8, 0.7, 0.6], Dumny, "Biały jak pierwsza strona bajki")),
    ("foka", "", c([1.0, 0.9, 1.2, 0.7, 1.6, 0.9, 1.0], Wesolek, "Wesoła plażowiczka, na zmianę klaszcze i drzemie")),
    ("foka", "Szara", c([1.3, 1.2, 1.1, 1.1, 1.3, 1.2, 0.7], Lobuz, "Ciekawska i głośna, zagląda wszędzie")),
    ("foka", "Pospolita", c([0.8, 0.6, 0.7, 0.7, 1.6, 0.5, 1.6], Niesmialy, "Ostrożna, najpierw długo się przygląda")),
    ("foka", "Obrączkowana", c([0.9, 0.6, 0.8, 0.7, 1.4, 0.6, 1.8], Niesmialy, "Mała, okrągła i bardzo czujna")),
    ("foka", "Harfowa", c([0.7, 0.6, 1.8, 0.4, 1.8, 0.8, 1.1], Przytulas, "Biała kluseczka, robi wielkie oczy")),
    ("misio", "", c([0.8, 0.8, 1.4, 1.0, 1.7, 0.8, 0.5], Przytulas, "Łakomczuch, przytula się całym sobą")),
    ("misio", "Polarny", c([1.1, 0.9, 0.8, 1.1, 1.1, 0.6, 0.4], Powazny, "Wytrwały pływak i samotny wędrowiec")),
    ("misio", "Brunatny", c([0.8, 0.9, 1.4, 1.2, 2.0, 0.8, 0.5], Leniuch, "Mistrz drzemki, jesienią myśli tylko o jedzeniu")),
    ("misio", "Czarny", c([1.2, 1.2, 1.0, 0.7, 1.4, 0.7, 1.6], Niesmialy, "Ostrożny wspinacz, w razie czego ucieka na drzewo")),
    ("fenek", "", c([1.6, 1.4, 0.7, 1.0, 1.3, 1.2, 1.7], Lobuz, "Wielkie uszy, słyszy nawet szept")),
    ("fenek", "Jasny", c([1.1, 0.7, 0.9, 0.7, 1.3, 0.6, 1.8], Niesmialy, "Uszy jak radary, a najgłośniejsze jest własne serce")),
    ("fenek", "Rudawy", c([1.7, 1.1, 1.1, 0.8, 1.0, 1.6, 0.8], Wesolek, "Pustynna sprężynka, kopie doły dla sportu")),
    ("smok", "", c([1.1, 1.2, 1.0, 1.3, 1.1, 1.0, 0.4], Powazny, "Mały strażnik skarbów, łatwo się zapala")),
    ("smok", "Ognisty", c([1.6, 1.4, 0.9, 1.7, 0.7, 1.3, 0.3], Gbur, "Gorąca głowa, najpierw zionie, potem myśli")),
    ("smok", "Lodowy", c([0.7, 0.7, 0.8, 1.0, 1.3, 0.6, 0.6], Dumny, "Chłodny tylko z wierzchu")),
    ("smok", "Nocny", c([1.2, 1.1, 0.9, 0.9, 1.1, 0.5, 1.0], Niesmialy, "Cichy lotnik, ożywa po zmroku")),
    ("smok", "Wawelski", c([0.8, 1.0, 1.1, 1.2, 1.3, 1.4, 0.4], Lobuz, "Krakowski łakomczuch, barany omija z daleka")),
    ("dino", "", c([1.2, 1.0, 1.2, 1.0, 1.0, 1.0, 0.7], Wesolek, "Mały wielkolud, dziwi się nowym czasom")),
    ("dino", "Stegozaur", c([0.7, 0.7, 1.1, 1.1, 1.2, 0.7, 0.7], Leniuch, "Zamyślony, kolce ma na wszelki wypadek")),
    ("dino", "Triceratops", c([1.1, 1.0, 1.0, 1.8, 0.9, 0.8, 0.5], Gbur, "Uparciuch z trzema rogami, zawsze idzie prosto")),
    ("dino", "T-rex", c([1.6, 1.5, 1.4, 1.4, 1.0, 1.4, 0.3], Wesolek, "Wielki głos, małe rączki, ogromne serce")),
    ("dino", "Diplodok", c([0.5, 0.5, 1.1, 0.6, 1.3, 0.7, 0.9], Przytulas, "Długi, łagodny i trochę spóźniony")),
    ("jednorozec", "", c([1.0, 0.6, 1.3, 0.7, 0.9, 1.0, 1.0], Dumny, "Gwiazdor z rogiem, wszędzie zostawia brokat")),
    ("jednorozec", "Tęczowy", c([1.4, 1.0, 1.2, 0.8, 0.8, 1.4, 0.6], Wesolek, "Kolorowy showman, zawsze w dobrym humorze")),
    ("jednorozec", "Nocny", c([0.9, 0.7, 1.0, 0.9, 1.2, 0.5, 1.2], Niesmialy, "Cichy marzyciel, rozkwita po zmroku")),
    ("jednorozec", "Różany", c([0.8, 0.5, 1.7, 0.5, 1.0, 0.9, 1.1], Przytulas, "Romantyk, wzrusza się byle czym")),
    ("jednorozec", "Złoty", c([0.9, 0.8, 0.9, 1.5, 1.1, 1.1, 0.5], Dumny, "Gwiazda pierwszej wielkości, lubi luksus")),
    ("kucyk", "", c([1.5, 1.1, 1.1, 1.6, 0.8, 0.9, 0.7], Powazny, "Mały sportowiec, uparty i ambitny")),
    ("kucyk", "Gniady", c([0.9, 0.7, 1.7, 0.8, 0.9, 0.8, 0.6], Przytulas, "Opiera łeb na ramieniu i zostaje")),
    ("kucyk", "Siwy", c([0.7, 0.5, 1.0, 1.1, 1.4, 0.6, 0.5], Leniuch, "Zna każdy skrót do stajni")),
    ("kucyk", "Srokaty", c([1.6, 1.5, 1.0, 1.3, 0.7, 1.2, 0.6], Lobuz, "Otwiera każdą furtkę, także zamkniętą")),
    ("kucyk", "Izabelowaty", c([1.1, 0.7, 1.0, 1.3, 0.8, 0.9, 0.6], Dumny, "Złota sierść, grzywa jak z reklamy szamponu")),
    ("owieczka", "", c([0.7, 0.4, 1.4, 0.6, 1.1, 0.9, 1.6], Niesmialy, "Łagodna, wszystko lubi robić w stadzie")),
    ("owieczka", "Czarnonosa Valais", c([1.0, 0.8, 1.8, 0.7, 1.0, 1.0, 0.7], Przytulas, "Ufna i ciekawska, chodzi za człowiekiem jak piesek")),
    ("owieczka", "Czarnogłówka", c([0.9, 0.6, 0.9, 1.0, 0.8, 0.8, 0.9], Powazny, "Liczy całe stado i nigdy przy tym nie zasypia")),
    ("owieczka", "Czarna", c([1.4, 1.6, 0.9, 1.3, 0.8, 1.1, 0.6], Lobuz, "Ma własne zdanie i własną ścieżkę")),
    ("bobr", "", c([1.4, 1.1, 0.7, 1.4, 0.8, 0.6, 0.9], Powazny, "Pracuś, ciągle coś buduje")),
    ("bobr", "Kanadyjski", c([1.6, 1.2, 1.0, 1.1, 0.7, 1.1, 0.6], Wesolek, "Budowniczy z rozmachem, śpiewa przy pracy")),
    ("bobr", "Czarny", c([1.1, 0.8, 0.6, 1.9, 0.8, 0.7, 0.7], Gbur, "Każdą tamę poprawi, choć była dobra")),
    ("kurczak", "", c([1.5, 0.8, 1.7, 0.5, 1.1, 1.6, 1.6], Przytulas, "Ciekawskie maleństwo, nie lubi być samo")),
    ("kurczak", "Zielononóżka", c([1.8, 1.2, 0.8, 1.3, 0.7, 1.4, 1.3], Lobuz, "Żywe i samodzielne maleństwo, woli łąkę od kurnika")),
    ("kurczak", "Jedwabisty", c([0.6, 0.4, 2.0, 0.4, 1.3, 0.9, 1.0], Przytulas, "Puchaty i łagodny jak kotek")),
    ("kurczak", "Czarny", c([1.0, 0.6, 0.9, 0.6, 1.1, 0.7, 1.9], Niesmialy, "Puchaty cień, który boi się własnego cienia")),
    ("mysz", "", c([1.5, 1.5, 0.8, 0.7, 0.8, 0.7, 1.8], Niesmialy, "Cicha i szybka, znika przy każdym hałasie")),
    ("mysz", "Biała", c([1.2, 1.1, 1.4, 0.6, 0.9, 0.8, 0.9], Przytulas, "Oswojona i ciekawska, człowieka zna od pokoleń")),
    ("mysz", "Brązowa", c([1.6, 1.8, 0.8, 1.1, 0.7, 0.9, 1.1], Lobuz, "Zna drogę do każdego sera")),
    ("mysz", "Łaciata", c([1.6, 1.0, 1.2, 0.6, 0.7, 1.4, 0.8], Wesolek, "Tańczy w kółko i zaprasza innych")),
];

#[cfg(test)]
mod testy {
    use super::*;
    use crate::gatunki::WSZYSTKIE;
    #[test]
    fn tabela_pasuje_do_gatunkow() {
        for (g, o, c) in CHARAKTERY {
            let gatunek = WSZYSTKIE.iter().find(|x| x.id == *g).unwrap_or_else(|| panic!("nie ma gatunku {g}"));
            assert!(o.is_empty() || gatunek.odmiany.iter().any(|x| x.0 == *o), "nie ma odmiany {g}/{o}");
            for w in [c.energia, c.psota, c.pieszczoch, c.upor, c.spioch, c.gadula, c.plochliwy] {
                assert!((0.3..=2.0).contains(&w), "{g}/{o}: {w}");
            }
            assert_ne!(c.typ, Zwykly, "{g}/{o}");
            assert!(o.is_empty() || !crate::teksty::sekcja(crate::teksty::RASY, &format!("{g}/{o}")).is_empty(), "brak kwestii {g}/{o}");
        }
        let (gbur, wesolek) = (charakter("jez", ""), charakter("pies", "Labrador"));
        assert!(gbur.cierpliwosc() == 2 && wesolek.cierpliwosc() > 7 && gbur.zlosc_mija() > 4.0 * wesolek.zlosc_mija());
        assert_ne!(charakter("pies", "Husky"), charakter("pies", ""));
        assert_eq!(charakter("pies", "nieznana"), charakter("pies", ""));
    }
}

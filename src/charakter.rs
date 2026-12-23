//! Charakter zależny od gatunku i rasy: mnożniki zachowań, 1.0 = zwyczajnie, zakres 0.3..2.0.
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
    /// Jedno krótkie zdanie do okna wyboru, np. „Uparty gaduła, kocha śnieg”.
    pub opis: &'static str,
}
const ZWYKLY: Charakter =
    Charakter { energia: 1.0, psota: 1.0, pieszczoch: 1.0, upor: 1.0, spioch: 1.0, gadula: 1.0, plochliwy: 1.0, opis: "" };

/// Najpierw szuka rasy, potem samego gatunku (pusta nazwa odmiany).
pub fn charakter(gatunek: &str, odmiana: &str) -> Charakter {
    let szukaj = |o: &str| CHARAKTERY.iter().find(|c| c.0 == gatunek && c.1 == o).map(|c| c.2);
    szukaj(odmiana).or_else(|| szukaj("")).unwrap_or(ZWYKLY)
}

const fn c([energia, psota, pieszczoch, upor, spioch, gadula, plochliwy]: [f32; 7], opis: &'static str) -> Charakter {
    Charakter { energia, psota, pieszczoch, upor, spioch, gadula, plochliwy, opis }
}

/// (gatunek, nazwa odmiany z `ODMIANY` albo "", charakter); liczby w kolejności pól `Charakter`.
#[rustfmt::skip]
const CHARAKTERY: &[(&str, &str, Charakter)] = &[
    ("pies", "", c([1.3, 1.1, 1.5, 0.7, 0.9, 1.2, 0.7], "Wierny entuzjasta, cieszy się ze wszystkiego")),
    ("pies", "Kundelek", c([1.2, 1.2, 1.6, 0.8, 0.9, 1.0, 0.9], "Sprytny i wdzięczny, jedyny w swoim rodzaju")),
    ("pies", "Husky", c([1.7, 1.5, 1.0, 1.8, 0.7, 1.9, 0.5], "Uparty gaduła, kocha śnieg i długie biegi")),
    ("pies", "Dalmatyńczyk", c([1.8, 1.1, 1.3, 1.1, 0.7, 0.9, 0.8], "Niezmordowany biegacz, źle znosi nudę")),
    ("pies", "Owczarek niemiecki", c([1.3, 0.6, 1.1, 1.2, 0.7, 0.8, 0.3], "Czujny strażnik, lubi mieć zadanie")),
    ("pies", "Labrador", c([1.5, 1.4, 1.5, 0.6, 0.9, 1.0, 0.3], "Wesoły łakomczuch, wskoczy do każdej kałuży")),
    ("pies", "Golden retriever", c([1.1, 0.7, 2.0, 0.4, 1.0, 0.8, 0.3], "Łagodny przyjaciel wszystkich, ekspert od przytulania")),
    ("pies", "Corgi", c([1.4, 1.3, 1.0, 1.6, 0.8, 1.4, 0.5], "Odważny pasterz na krótkich nóżkach")),
    ("pies", "Pudel", c([1.5, 1.1, 1.3, 1.0, 0.7, 1.1, 1.0], "Bystrzak z klasą, uczy się sztuczek w mig")),
    ("kot", "", c([0.8, 1.4, 0.7, 1.5, 1.7, 0.8, 1.0], "Dumny arystokrata, głaskanie tylko na jego zasadach")),
    ("kot", "Szary pręgowany", c([1.1, 1.5, 0.8, 1.2, 1.4, 0.7, 1.0], "Podwórkowy łowca, zna każdy zakamarek")),
    ("kot", "Rudy pręgowany", c([1.2, 1.7, 1.5, 0.9, 1.6, 1.2, 0.5], "Rudy kumpel, pierwszy do zabawy i do miski")),
    ("kot", "Czarny", c([0.9, 1.2, 1.2, 1.2, 1.5, 0.5, 1.0], "Tajemniczy cień, w środku pieszczoch")),
    ("kot", "Syjamski", c([1.6, 1.4, 1.8, 1.4, 0.7, 2.0, 0.8], "Największy gaduła wśród kotów, nie znosi samotności")),
    ("kot", "Trikolor", c([1.2, 1.4, 0.8, 1.7, 1.2, 1.1, 0.9], "Charakterek w trzech kolorach")),
    ("kot", "Brytyjski niebieski", c([0.5, 0.6, 0.7, 1.1, 1.8, 0.4, 0.5], "Flegmatyk o pluszowych policzkach")),
    ("kot", "Biały", c([0.8, 0.9, 1.0, 1.2, 1.6, 0.8, 1.2], "Pedant w białym futrze, ciągle się myje")),
    ("krolik", "", c([1.2, 0.8, 1.0, 0.9, 1.0, 0.5, 1.7], "Czujny i nieśmiały, z radości kica")),
    ("krolik", "Łaciaty", c([1.6, 1.0, 1.0, 0.9, 0.8, 0.6, 1.4], "Żywy i wesoły, wszędzie go pełno")),
    ("krolik", "Dziki", c([1.5, 0.5, 0.4, 1.0, 0.6, 0.4, 2.0], "Nieufny dzikus, znika przy pierwszym szeleście")),
    ("krolik", "Wiedeński biały", c([0.6, 0.5, 1.2, 0.6, 1.3, 0.4, 1.0], "Spokojny i łagodny, z niebieskimi oczami")),
    ("krolik", "Baran", c([0.7, 0.6, 1.7, 0.6, 1.4, 0.4, 0.8], "Miękki pieszczoch z opadniętymi uszami")),
    ("krolik", "Kalifornijski", c([0.8, 0.5, 1.3, 0.6, 1.1, 0.5, 1.1], "Zrównoważony i delikatny, lubi stały rozkład dnia")),
    ("panda", "", c([0.5, 0.6, 1.0, 0.9, 1.6, 0.7, 0.7], "Leniwa smakoszka, żyje od bambusa do bambusa")),
    ("zolw", "", c([0.3, 0.4, 0.7, 1.3, 1.3, 0.6, 1.0], "Powolny filozof, nigdzie się nie spieszy")),
    ("zolw", "Błotny", c([0.6, 0.5, 0.4, 1.0, 1.2, 0.4, 1.9], "Ostrożny, na byle szelest wskakuje do wody")),
    ("zolw", "Stepowy", c([0.8, 0.8, 0.9, 1.7, 1.8, 0.6, 0.5], "Uparty kopacz, potrafi przespać pół roku")),
    ("zolw", "Czerwonolicy", c([0.7, 0.8, 0.7, 1.1, 1.4, 0.7, 1.0], "Miłośnik opalania, rumieni się od urodzenia")),
    ("zolw", "Zielony morski", c([1.3, 0.4, 0.7, 1.0, 0.9, 0.5, 0.7], "Wieczny wędrowiec, w wodzie całkiem szybki")),
    ("pingwin", "", c([1.0, 0.9, 0.8, 0.9, 0.9, 1.0, 0.8], "Dżentelmen we fraku, ceni dobre maniery")),
    ("pingwin", "Adeli", c([1.4, 1.7, 0.7, 1.3, 0.8, 1.2, 0.6], "Ciekawski zbieracz cudzych kamyków")),
    ("pingwin", "Cesarski", c([0.5, 0.4, 1.1, 1.0, 1.0, 0.6, 0.4], "Cierpliwy olbrzym, sam spokój")),
    ("pingwin", "Skalny", c([1.6, 1.5, 0.5, 1.8, 0.7, 1.6, 0.4], "Zadziorny skoczek z żółtymi brwiami")),
    ("pingwin", "Maskowy", c([1.2, 1.0, 0.6, 1.7, 1.7, 1.0, 0.6], "Drzemie po kilka sekund, kłóci się całą resztę dnia")),
    ("pingwin", "Mały niebieski", c([1.0, 0.6, 0.8, 0.8, 1.2, 1.3, 1.6], "Nieśmiały nocny marek w granatowym fraczku")),
    ("chomik", "", c([1.4, 1.1, 0.7, 0.8, 1.3, 0.7, 1.4], "Kierownik spiżarni, wszystko chowa w policzki")),
    ("chomik", "Syryjski złoty", c([1.2, 1.1, 1.0, 1.2, 1.3, 0.6, 1.0], "Samotnik z zasadami, spokojny na dłoni")),
    ("chomik", "Dżungarski", c([1.2, 0.8, 1.3, 0.6, 1.2, 0.7, 1.2], "Łagodny maluch w futrzanych kapciach")),
    ("chomik", "Roborowskiego", c([2.0, 1.2, 0.3, 0.7, 0.6, 0.6, 1.9], "Najmniejszy i najszybszy, nie daje się złapać")),
    ("lis", "", c([1.2, 1.7, 0.8, 1.1, 1.0, 1.0, 1.1], "Chytry złodziejaszek skarpetek")),
    ("lis", "Lis polarny", c([1.3, 1.3, 0.7, 1.1, 1.1, 0.7, 0.9], "Wytrwały piechur, mróz mu niestraszny")),
    ("lis", "Srebrny", c([1.0, 1.2, 1.7, 0.7, 0.9, 1.0, 0.5], "Merda ogonem jak pies, ciągnie go do ludzi")),
    ("jez", "", c([0.7, 0.6, 0.6, 1.5, 1.5, 0.6, 1.6], "Zrzęda o miękkim sercu")),
    ("jez", "Białobrzuchy", c([1.0, 0.6, 0.8, 1.3, 1.4, 0.5, 1.9], "Domowy nieśmiałek, prycha ze strachu")),
    ("jez", "Uszaty", c([1.7, 1.0, 0.6, 1.0, 1.2, 0.6, 1.2], "Sprinter, woli uciec, niż się zwinąć")),
    ("wiewiorka", "", c([1.8, 1.3, 0.6, 0.8, 0.7, 1.6, 1.4], "Roztrzepana gaduła, wiecznie szuka orzechów")),
    ("wiewiorka", "Szara", c([1.5, 1.7, 1.0, 1.2, 0.7, 1.2, 0.6], "Śmiała bywalczyni parków, sama podejdzie po orzech")),
    ("wiewiorka", "Pręgowiec", c([1.7, 1.2, 0.5, 1.1, 1.4, 1.5, 1.5], "Zapobiegliwa zbieraczka, ostrzega ćwierkaniem")),
    ("sowa", "", c([0.6, 0.5, 0.6, 1.1, 1.4, 1.3, 0.8], "Pani profesor, ma wykład na każdy temat")),
    ("sowa", "Uszatka", c([0.5, 0.4, 0.7, 0.9, 1.4, 0.7, 1.3], "Mistrzyni udawania gałęzi")),
    ("sowa", "Śnieżna", c([0.8, 0.6, 0.5, 1.2, 1.0, 0.6, 0.6], "Białe opanowanie, czuwa także za dnia")),
    ("sowa", "Płomykówka", c([1.0, 0.8, 0.7, 1.0, 1.1, 1.6, 1.2], "Nocna śpiewaczka bez talentu do śpiewu")),
    ("sowa", "Puszczyk", c([0.7, 0.9, 0.6, 1.6, 1.3, 1.4, 0.5], "Pilnuje swojego drzewa i głośno o tym pohukuje")),
    ("sowa", "Pójdźka", c([1.4, 1.1, 1.0, 1.2, 0.8, 1.2, 0.7], "Mała i śmiała, kłania się wszystkiemu, co ją dziwi")),
    ("papuga", "", c([1.3, 1.3, 1.4, 1.1, 0.8, 2.0, 0.8], "Gwiazda estrady, mówi bez przerwy")),
    ("papuga", "Ararauna", c([1.2, 1.3, 1.7, 1.0, 0.8, 1.6, 0.5], "Towarzyska gwiazda, łatwo się zaprzyjaźnia")),
    ("papuga", "Falista", c([1.6, 0.9, 1.1, 0.6, 0.9, 1.9, 1.3], "Ćwierka od rana, kocha towarzystwo")),
    ("papuga", "Kakadu", c([1.5, 1.8, 2.0, 1.6, 0.7, 1.8, 0.6], "Przytulanka z wielkim głosem, nie znosi nudy")),
    ("papuga", "Żako", c([0.7, 0.8, 1.0, 1.3, 0.8, 1.4, 1.5], "Ostrożny mędrzec, zapamięta każde słowo")),
    ("zaba", "", c([1.0, 0.8, 0.7, 1.1, 1.0, 1.1, 1.3], "Królewna stawu, lubi ukłony")),
    ("zaba", "Rzekotka drzewna", c([1.4, 0.9, 0.9, 0.8, 0.9, 1.9, 1.2], "Malutka, a kumka na całą okolicę")),
    ("zaba", "Chwytnica kolorowa", c([0.8, 0.7, 0.8, 0.8, 1.7, 0.6, 1.6], "Śpi cały dzień, straszy czerwonymi oczami")),
    ("zaba", "Drzewołaz niebieski", c([1.3, 1.2, 0.5, 1.4, 0.6, 0.9, 0.4], "Mały, śmiały i jaskrawy")),
    ("zaba", "Żaba trawna", c([0.8, 0.6, 0.8, 0.7, 1.4, 0.5, 1.4], "Cicha i skromna, lubi chłód")),
    ("zaba", "Ropucha szara", c([0.4, 0.4, 1.0, 1.4, 1.4, 0.6, 0.5], "Flegmatyczna ogrodniczka, woli chodzić, niż skakać")),
    ("kaczka", "", c([1.1, 0.8, 1.0, 0.9, 0.9, 1.3, 1.0], "Kapitan żeglugi kałużowej")),
    ("kaczka", "Żółte kaczątko", c([1.5, 0.9, 2.0, 0.4, 1.2, 1.5, 1.6], "Puchaty maluch, chodzi za tobą krok w krok")),
    ("kaczka", "Kaczor krzyżówka", c([1.0, 0.8, 0.7, 1.2, 0.9, 0.6, 0.8], "Elegant z zieloną głową, kwacze półgłosem")),
    ("kaczka", "Kaczka krzyżówka", c([1.1, 0.7, 1.2, 1.1, 0.8, 1.8, 1.0], "Głośna i zaradna, trzyma załogę w ryzach")),
    ("kaczka", "Pekińska", c([0.7, 0.6, 1.3, 0.6, 1.1, 1.4, 0.6], "Domatorka, spokojna i towarzyska")),
    ("kaczka", "Mandarynka", c([1.0, 0.5, 0.6, 0.8, 0.9, 0.5, 1.7], "Wstydliwa piękność, mieszka w dziupli")),
    ("swinka", "", c([0.9, 0.5, 1.3, 0.7, 0.9, 1.4, 1.8], "Strachliwa pieszczocha, piszczy na widok jedzenia")),
    ("koala", "", c([0.3, 0.3, 1.2, 0.9, 2.0, 0.4, 0.6], "Śpioch i przytulak, energię odkłada na jutro")),
    ("szop", "", c([1.3, 2.0, 0.8, 1.3, 1.0, 1.0, 0.9], "Nocny handlarz, wszystko obmaca łapkami")),
    ("wydra", "", c([1.7, 1.2, 1.2, 0.8, 0.9, 1.2, 0.7], "Sportsmenka, ze wszystkiego robi zawody")),
    ("wydra", "Kałan morski", c([0.9, 1.1, 1.5, 0.7, 1.4, 0.8, 0.6], "Dryfuje na plecach z kamykiem pod pachą")),
    ("wydra", "Arirania", c([1.5, 1.2, 1.0, 1.5, 0.8, 1.9, 0.4], "Hałaśliwa kapitanka wielkiej rodziny")),
    ("wydra", "Wyderka orientalna", c([1.8, 1.4, 1.6, 0.7, 0.8, 1.7, 0.8], "Drobna wiercipięta, wszystko sprawdza paluszkami")),
    ("aksolotl", "", c([0.5, 0.5, 1.0, 0.6, 1.0, 0.9, 0.8], "Wiecznie uśmiechnięty, dziwi się wszystkiemu")),
    ("krowka", "", c([0.7, 0.5, 1.4, 0.9, 1.1, 0.9, 0.6], "Dobroduszna góralka z grzywką na oczach")),
    ("kapibara", "", c([0.4, 0.3, 1.2, 0.4, 1.3, 0.6, 0.4], "Oaza spokoju, dogada się z każdym")),
    ("slon", "", c([0.8, 0.7, 1.5, 0.9, 0.9, 0.9, 0.8], "Czuły, wszystko pamięta, potyka się o własną trąbę")),
    ("slon", "Leśny", c([0.7, 0.6, 1.0, 0.9, 1.0, 0.5, 1.5], "Cichy ogrodnik z gęstego lasu")),
    ("hipopotam", "", c([1.0, 1.1, 0.9, 1.6, 1.2, 1.1, 0.5], "Wesoły chlapacz, ale łatwo się złości")),
    ("hipopotam", "Karłowaty", c([0.8, 0.6, 0.6, 0.8, 1.2, 0.4, 1.8], "Nieśmiały samotnik, woli las od tłoku")),
    ("tygrys", "", c([1.3, 1.3, 1.1, 1.2, 1.2, 1.0, 0.9], "Wielki łowca, który trochę się boi")),
    ("tygrys", "Syberyjski", c([1.2, 1.0, 0.9, 1.2, 1.3, 0.7, 0.7], "Śnieżny wędrowiec w grubym futrze")),
    ("lew", "", c([0.9, 1.0, 1.2, 1.3, 1.7, 1.2, 0.5], "Przyszły król, ćwiczy groźny ryk")),
    ("lew", "Lwica", c([1.4, 1.0, 1.2, 1.3, 1.3, 0.7, 0.5], "Zaradna łowczyni, trzyma rodzinę razem")),
    ("lampart", "", c([1.4, 1.5, 0.5, 1.3, 1.1, 0.4, 1.0], "Cichy agent i akrobata, mówi mało")),
    ("lampart", "Irbis śnieżny", c([1.3, 0.8, 0.7, 0.9, 1.2, 0.3, 1.7], "Nieśmiały duch gór, nie umie ryczeć")),
    ("lampart", "Jaguar", c([1.2, 1.2, 0.7, 1.6, 1.1, 0.7, 0.4], "Pewny siebie siłacz, kocha wodę")),
    ("zebra", "", c([1.2, 0.6, 0.8, 1.0, 0.7, 1.0, 1.4], "Stylistka w paski, pilnuje dobrego gustu")),
    ("zebra", "Źrebak", c([1.8, 1.2, 1.6, 0.5, 1.2, 1.2, 1.6], "Kudłaty maluch na za długich nogach")),
    ("zebra", "Grevy'ego", c([0.9, 0.5, 0.5, 1.4, 0.7, 0.7, 0.9], "Niezależna samotniczka w cienkie paseczki")),
    ("zebra", "Górska", c([1.4, 0.6, 0.7, 1.1, 0.7, 0.8, 1.2], "Zwinna alpinistka, stromizny jej nie straszne")),
    ("zyrafa", "", c([0.8, 0.5, 0.9, 0.7, 0.4, 0.8, 1.0], "Łagodna i rozmarzona, wszystko widzi z góry")),
    ("nosorozec", "", c([1.1, 1.2, 1.1, 1.3, 1.1, 0.8, 0.9], "Rozpędzony czołg z miękkim sercem")),
    ("nosorozec", "Czarny", c([1.4, 1.1, 0.5, 1.6, 0.8, 0.8, 1.7], "Nerwowy samotnik, najpierw szarżuje, potem pyta")),
    ("nosorozec", "Indyjski", c([0.8, 0.8, 0.9, 1.0, 1.2, 0.9, 0.7], "Opancerzony pływak, miłośnik błota")),
    ("nosorozec", "Sumatrzański", c([1.0, 0.9, 0.8, 0.8, 1.1, 2.0, 1.3], "Mały i włochaty, ciągle sobie podśpiewuje")),
    ("malpka", "", c([1.9, 1.8, 1.2, 1.0, 0.7, 1.6, 0.7], "Pomysłowa psotnica, ma siedem pomysłów na minutę")),
    ("malpka", "Kapucynka", c([1.6, 2.0, 1.0, 1.2, 0.7, 1.2, 0.8], "Wynalazczyni, z każdego kamienia zrobi narzędzie")),
    ("malpka", "Makak japoński", c([0.9, 0.8, 1.4, 1.0, 1.4, 0.7, 0.7], "Miłośniczka ciepłych kąpieli i śnieżek")),
    ("malpka", "Szympansik", c([1.5, 1.6, 1.7, 1.1, 0.9, 1.6, 0.6], "Mały myśliciel, uwielbia łaskotki")),
    ("malpka", "Sajmiri", c([2.0, 1.5, 0.9, 0.6, 0.6, 1.7, 1.4], "Żywe srebro, w grupie najraźniej")),
    ("malpka", "Tamaryna cesarska", c([1.3, 0.8, 1.0, 0.9, 1.0, 1.1, 1.2], "Ma wielkie wąsy i jeszcze większe plany")),
    ("krokodyl", "", c([0.5, 1.0, 1.2, 1.1, 1.5, 0.8, 0.5], "Groźny tylko z uśmiechu")),
    ("krokodyl", "Aligator", c([0.5, 0.8, 1.1, 0.8, 1.7, 0.7, 0.4], "Wyluzowany mieszkaniec bagien")),
    ("krokodyl", "Gawial", c([0.7, 0.5, 0.8, 0.6, 1.1, 0.5, 1.5], "Nieśmiały rybak z bardzo długim pyskiem")),
    ("pandka", "", c([1.2, 0.9, 0.9, 0.9, 1.4, 0.8, 1.6], "Staje na dwóch łapkach i udaje groźną")),
    ("leniwiec", "", c([0.3, 0.3, 1.1, 0.8, 1.9, 0.4, 0.4], "Najpowolniejszy z powolnych, zawsze pogodny")),
    ("leniwiec", "Dwupalczasty", c([0.5, 0.4, 0.9, 1.1, 1.7, 0.5, 0.6], "Sprinter wśród leniwców, czyli nadal powolny")),
    ("alpaka", "", c([0.8, 0.6, 0.9, 1.2, 0.9, 0.9, 1.2], "Elegantka z grzywką, dba o fryzurę")),
    ("kangur", "", c([1.9, 1.1, 0.8, 1.1, 0.9, 1.1, 0.8], "Trener, który nie umie usiedzieć")),
    ("kangur", "Walabia", c([1.5, 0.9, 0.8, 0.7, 0.9, 0.8, 1.6], "Mały i płochliwy, za to bardzo skoczny")),
    ("lemur", "", c([1.5, 1.3, 1.1, 0.8, 1.0, 1.4, 0.9], "Dusza towarzystwa z pasiastym ogonem")),
    ("lemur", "Katta", c([1.2, 1.1, 1.3, 0.9, 1.1, 1.2, 0.9], "Słoneczny imprezowicz, najpierw się opala")),
    ("lemur", "Wari czarno-biały", c([1.3, 1.0, 0.9, 1.1, 1.0, 2.0, 0.9], "Najgłośniejszy krzykacz w całym lesie")),
    ("lemur", "Sifaka", c([1.7, 0.8, 1.0, 0.7, 1.0, 0.8, 1.2], "Urodzony tancerz, po ziemi skacze bokiem")),
    ("surykatka", "", c([1.4, 0.9, 1.0, 0.9, 0.7, 1.2, 1.6], "Strażniczka na posterunku, widzi wszystko")),
    ("renifer", "", c([1.1, 0.5, 1.1, 0.8, 0.8, 0.8, 0.9], "Kapitan zimowych lotów, zawsze gotowy na święta")),
    ("renifer", "Czerwononosy", c([1.3, 0.7, 1.4, 0.7, 0.6, 1.1, 0.6], "Świąteczny przewodnik z lampką na nosie")),
    ("foka", "", c([1.0, 0.9, 1.2, 0.7, 1.6, 0.9, 1.0], "Wesoła plażowiczka, na zmianę klaszcze i drzemie")),
    ("foka", "Szara", c([1.3, 1.2, 1.1, 1.1, 1.3, 1.2, 0.7], "Ciekawska i głośna, zagląda wszędzie")),
    ("foka", "Pospolita", c([0.8, 0.6, 0.7, 0.7, 1.6, 0.5, 1.6], "Ostrożna, najpierw długo się przygląda")),
    ("foka", "Obrączkowana", c([0.9, 0.6, 0.8, 0.7, 1.4, 0.6, 1.8], "Mała, okrągła i bardzo czujna")),
    ("foka", "Harfowa", c([0.7, 0.6, 1.8, 0.4, 1.8, 0.8, 1.1], "Biała kluseczka, robi wielkie oczy")),
    ("misio", "", c([0.8, 0.8, 1.4, 1.0, 1.7, 0.8, 0.5], "Łakomczuch, przytula się całym sobą")),
    ("misio", "Polarny", c([1.1, 0.9, 0.8, 1.1, 1.1, 0.6, 0.4], "Wytrwały pływak i samotny wędrowiec")),
    ("misio", "Brunatny", c([0.8, 0.9, 1.4, 1.2, 2.0, 0.8, 0.5], "Mistrz drzemki, jesienią myśli tylko o jedzeniu")),
    ("misio", "Czarny", c([1.2, 1.2, 1.0, 0.7, 1.4, 0.7, 1.6], "Ostrożny wspinacz, w razie czego ucieka na drzewo")),
    ("fenek", "", c([1.6, 1.4, 0.7, 1.0, 1.3, 1.2, 1.7], "Wielkie uszy, słyszy nawet szept")),
    ("smok", "", c([1.1, 1.2, 1.0, 1.3, 1.1, 1.0, 0.4], "Mały strażnik skarbów, łatwo się zapala")),
    ("smok", "Ognisty", c([1.6, 1.4, 0.9, 1.7, 0.7, 1.3, 0.3], "Gorąca głowa, najpierw zionie, potem myśli")),
    ("smok", "Lodowy", c([0.7, 0.7, 0.8, 1.0, 1.3, 0.6, 0.6], "Chłodny tylko z wierzchu")),
    ("smok", "Nocny", c([1.2, 1.1, 0.9, 0.9, 1.1, 0.5, 1.0], "Cichy lotnik, ożywa po zmroku")),
    ("smok", "Wawelski", c([0.8, 1.0, 1.1, 1.2, 1.3, 1.4, 0.4], "Krakowski łakomczuch, barany omija z daleka")),
    ("dino", "", c([1.2, 1.0, 1.2, 1.0, 1.0, 1.0, 0.7], "Mały wielkolud, dziwi się nowym czasom")),
    ("dino", "Stegozaur", c([0.7, 0.7, 1.1, 1.1, 1.2, 0.7, 0.7], "Zamyślony, kolce ma na wszelki wypadek")),
    ("dino", "Triceratops", c([1.1, 1.0, 1.0, 1.8, 0.9, 0.8, 0.5], "Uparciuch z trzema rogami, zawsze idzie prosto")),
    ("dino", "T-rex", c([1.6, 1.5, 1.4, 1.4, 1.0, 1.4, 0.3], "Wielki głos, małe rączki, ogromne serce")),
    ("dino", "Diplodok", c([0.5, 0.5, 1.1, 0.6, 1.3, 0.7, 0.9], "Długi, łagodny i trochę spóźniony")),
    ("jednorozec", "", c([1.0, 0.6, 1.3, 0.7, 0.9, 1.0, 1.0], "Gwiazdor z rogiem, wszędzie zostawia brokat")),
    ("jednorozec", "Tęczowy", c([1.4, 1.0, 1.2, 0.8, 0.8, 1.4, 0.6], "Kolorowy showman, zawsze w dobrym humorze")),
    ("jednorozec", "Nocny", c([0.9, 0.7, 1.0, 0.9, 1.2, 0.5, 1.2], "Cichy marzyciel, rozkwita po zmroku")),
    ("jednorozec", "Różany", c([0.8, 0.5, 1.7, 0.5, 1.0, 0.9, 1.1], "Romantyk, wzrusza się byle czym")),
    ("jednorozec", "Złoty", c([0.9, 0.8, 0.9, 1.5, 1.1, 1.1, 0.5], "Gwiazda pierwszej wielkości, lubi luksus")),
    ("kucyk", "", c([1.5, 1.1, 1.1, 1.6, 0.8, 0.9, 0.7], "Mały sportowiec, uparty i ambitny")),
    ("owieczka", "", c([0.7, 0.4, 1.4, 0.6, 1.1, 0.9, 1.6], "Łagodna, wszystko lubi robić w stadzie")),
    ("owieczka", "Czarnonosa Valais", c([1.0, 0.8, 1.8, 0.7, 1.0, 1.0, 0.7], "Ufna i ciekawska, chodzi za człowiekiem jak piesek")),
    ("bobr", "", c([1.4, 1.1, 0.7, 1.4, 0.8, 0.6, 0.9], "Pracuś, ciągle coś buduje")),
    ("kurczak", "", c([1.5, 0.8, 1.7, 0.5, 1.1, 1.6, 1.6], "Ciekawskie maleństwo, nie lubi być samo")),
    ("kurczak", "Zielononóżka", c([1.8, 1.2, 0.8, 1.3, 0.7, 1.4, 1.3], "Żywe i samodzielne maleństwo, woli łąkę od kurnika")),
    ("kurczak", "Jedwabisty", c([0.6, 0.4, 2.0, 0.4, 1.3, 0.9, 1.0], "Puchaty i łagodny jak kotek")),
    ("mysz", "", c([1.5, 1.5, 0.8, 0.7, 0.8, 0.7, 1.8], "Cicha i szybka, znika przy każdym hałasie")),
    ("mysz", "Biała", c([1.2, 1.1, 1.4, 0.6, 0.9, 0.8, 0.9], "Oswojona i ciekawska, człowieka zna od pokoleń")),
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
            assert!(o.is_empty() || !crate::teksty::sekcja(crate::teksty::RASY, &format!("{g}/{o}")).is_empty(), "brak kwestii {g}/{o}");
        }
        assert_ne!(charakter("pies", "Husky"), charakter("pies", ""));
        assert_eq!(charakter("pies", "nieznana"), charakter("pies", ""));
    }
}

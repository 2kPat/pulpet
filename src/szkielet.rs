//! Wspólny szkielet wszystkich zwierzaków: ta sama głowa, oczy, łapki, pozy i ubranka.
//! Gatunek dokłada tylko kolory, uszy, ogon, pyszczek i wzór futra (cecha `Postac`).
use crate::{plotno::*, ubranka, usposobienie::{self, Typ}};
use std::f32::consts::{PI, TAU};

/// Co zwierzak akurat robi. Wszystkie pola płynnie przechodzą między wartościami.
#[derive(Clone, Copy, Default)]
pub struct Poza {
    pub czas: f32,
    /// Faza kroku 0..1 i siła ruchu: 0 stoi, 1 idzie, 1.6 biegnie.
    pub krok: f32,
    pub ruch: f32,
    /// Rodzaj chodu: 0 poza w sztuczce, 1 idzie, 2 galopuje. Decyduje o kolejności łap.
    pub chod: f32,
    /// Kica zamiast iść: rusza wszystkie łapki prawie razem.
    pub kica: bool,
    pub siad: f32,
    pub sen: f32,
    pub mrug: f32,
    pub radosc: f32,
    pub pysk: f32,
    /// Trzymany myszą w powietrzu.
    pub wisi: f32,
    /// Dokąd patrzy, -1..1.
    pub patrz: P,
    /// Emocje 0..1: brwi, oczy i buzia robią się smutne albo złe.
    pub smutek: f32,
    pub zlosc: f32,
    /// Zawstydzony: czerwone policzki, 0..1.
    pub rumieniec: f32,
    /// Dumny: korona spada z góry na czubek głowy, 0..1.
    pub korona: f32,
    /// Otwarta buzia jest okrągła, a nie uśmiechnięta: dziwi się, ziewa albo ma dość.
    pub okragle: bool,
    /// Popisowa sztuczka gatunku: 0 = nie trwa, potem rośnie do 1.
    pub trik: f32,
    /// Naturalny odruch gatunku (strach albo zabawa): 0 = nie trwa, potem rośnie do 1.
    pub odruch: f32,
    /// Stoi słupka na dwóch łapkach, 0..1.
    pub slupek: f32,
    /// Przednie łapki w słupku, bliższa i dalsza: 0 = przy piersi, 1 = wysoko w górze.
    pub lapki: P,
    /// Leci (tylko gatunki z `lata()`): skrzydła machają, nogi podkulone.
    pub leci: f32,
    /// Zakrywa oczy łapkami albo skrzydłami, 0..1.
    pub zakrywa: f32,
    /// 1 = widać go od tyłu, bo patrzy razem z nami w ekran. Uszy i ogon rysują wtedy swoją drugą stronę.
    pub tyl: f32,
    /// Popcorn: jak blisko kubełka jest łapka (trąba, język) i jak blisko pyszczka, 0..1.
    pub siega: P,
    /// Popcorn: jak nisko schyla się do kubełka pyszczkiem, 0..1.
    pub schyla: f32,
    /// Łapka (przy popcornie też skrzydło, trąba, język) trzyma się punktu płótna: jak mocno, 0..1, i którego.
    pub chwyt: (f32, P),
    /// W łapce jest ziarno.
    pub niesie: bool,
    /// Siedząc tyłem, ogląda się na nas przez ramię: 0 = patrzy w ekran, 1 = widać buzię.
    pub obejrzy: f32,
    /// Słuchawki: 0 = brak, 1 = na uszach; pomiędzy zjeżdżają z góry.
    pub sluchawki: f32,
    /// Ruch głowy w rytm muzyki: w bok, w dół i przechył w stopniach.
    pub glowa: (f32, f32, f32),
    /// O ile stopni ogon odchyla się w rytm muzyki.
    pub merda: f32,
    pub stroj: Stroj,
    pub jazda: Jazda,
    pub typ: Typ,
    /// O ile słabiej widać usposobienie, 0..1: tędy jedna mina przechodzi w drugą.
    pub typ_znika: f32,
}
/// Jazda na łyżwach albo rolkach. Zwierzak stoi wtedy słupka, bo buty są tylko na tylnych łapkach.
#[derive(Clone, Copy, Default, Debug)]
pub struct Jazda {
    /// Jak bardzo jedzie, 0..1; tak samo reszta poza kółkami.
    pub ile: f32,
    /// Odpycha się raz bliższą, raz dalszą nogą, w rytmie `Poza::krok`; 0 = tylko sunie.
    pub odpych: f32,
    pub hamuje: f32,
    pub piruet: f32,
    /// Na jednej nodze, z drugą wyciągniętą do tyłu.
    pub jaskolka: f32,
    /// Obrót kółek w stopniach.
    pub kolka: f32,
}

/// Wahanie w czasie, które płynnie zmienia tempo z `a` na `b`, gdy `w` rośnie od 0 do 1.
/// Samo `czas * lerp(a, b, w)` po godzinie działania przeskakiwałoby o setki obrotów i ogon by migotał.
pub fn rytm(czas: f32, a: f32, b: f32, w: f32, faza: f32) -> f32 {
    lerp((czas * a + faza).sin(), (czas * b + faza).sin(), w)
}

/// Do tańca, gdy `b` = ile uderzeń minęło: 1 w chwili uderzenia, 0 w połowie drogi do następnego.
pub fn bum(b: f32) -> f32 {
    (0.5 + 0.5 * (b * std::f32::consts::TAU).cos()).powf(1.4)
}
/// Na przemian 1 i -1 w kolejnych uderzeniach, pomiędzy nimi płynnie.
pub fn na_boki(b: f32) -> f32 {
    (b * std::f32::consts::PI).cos()
}
/// Do tańca w dwóch częściach: 0 w pierwszych czterech uderzeniach, 1 w następnych, z płynnym przejściem na końcu każdej.
pub fn druga_czesc(b: f32) -> f32 {
    let b = b.rem_euclid(8.0);
    crate::ptak::od(b, 3.4, 4.0) - crate::ptak::od(b, 7.4, 8.0)
}

// ---------- Chód ----------
/// Numery łap dla `wymach`.
pub const TYL_B: usize = 0;
pub const TYL_D: usize = 1;
pub const PRZOD_B: usize = 2;
pub const PRZOD_D: usize = 3;
/// O jaką część cyklu łapa wyprzedza tylną bliższą: w sztuczkach na krzyż, w chodzie jedna po drugiej,
/// w galopie tylne i przednie parami, w kicaniu prawie razem.
const FAZY: [[f32; 4]; 4] = [[0.0, 0.5, 0.5, 0.0], [0.0, 0.5, 0.75, 0.25], [0.0, 0.12, 0.45, 0.57], [0.0, 0.0, 0.15, 0.15]];
/// Kiedy w cyklu wszystkie łapy są w powietrzu: galop i kicanie.
const LOT_GALOPU: f32 = 0.715;
const LOT_KICANIA: f32 = 0.925;

/// Jak gatunek się porusza.
#[derive(Clone, Copy, PartialEq)]
pub enum Chod {
    /// Idzie, a w biegu galopuje.
    Lapy,
    Kica,
    /// Bez galopu: ptaki przebierają nóżkami, kangur i foka same rysują ruch tułowia.
    Wlasny,
}

/// Przez jaką część cyklu stopa stoi na ziemi.
fn podparcie(chod: f32, kica: bool) -> f32 {
    let (idzie, biegnie) = if kica { (0.42, 0.25) } else { (0.56, 0.3) };
    lerp(idzie, biegnie, (chod - 1.0).clamp(0.0, 1.0))
}
/// Droga w jednym cyklu kroku, w jednostkach rysunku: dokładnie taka, żeby stojąca stopa nie ślizgała się po ziemi.
pub fn dlugosc_kroku(k: &dyn Postac, ruch: f32, chod: f32) -> f32 {
    2.0 * k.zasieg_kroku() * ruch / podparcie(chod, k.chod() == Chod::Kica)
}
/// Przesunięcie stopy od zwykłego miejsca: krok albo dyndanie w powietrzu.
/// Na ziemi stopa cofa się równo z nią, w powietrzu łukiem wraca do przodu.
pub fn wymach(z: &Poza, lapa: usize) -> P {
    let zwis = ((z.czas * 7.0 + FAZY[0][lapa] * TAU).sin() * 4.0 * z.wisi, 5.0 * z.wisi);
    if lapa <= TYL_D && z.stroj.do_jazdy() {
        let (x, y) = w_jezdzie(z, lapa).0;
        return (x + zwis.0, y + zwis.1);
    }
    if lapa == PRZOD_B && z.chwyt.0 > 0.0 {
        // Bliższa przednia opiera się o coś, więc ani nie idzie, ani nie dynda.
        let stopa = lerp_p((123., 204.), lerp_p((116., 170.), (47., 100.), z.lapki.0), z.slupek);
        let krok = wymach(&Poza { chwyt: (0.0, stopa), ..*z }, lapa);
        return lerp_p(krok, (z.chwyt.1.0 - stopa.0, z.chwyt.1.1 - stopa.1), z.chwyt.0);
    }
    let (w, b) = (z.chod.min(1.0), (z.chod - 1.0).clamp(0.0, 1.0));
    let faza = if z.kica { lerp(FAZY[0][lapa], FAZY[3][lapa], w) } else { lerp(lerp(FAZY[0][lapa], FAZY[1][lapa], w), FAZY[2][lapa], b) };
    let d = podparcie(z.chod, z.kica);
    // 0 = stopa właśnie dotyka ziemi, `d` = odrywa się.
    let f = (z.krok + faza - 0.5 + d / 2.0).rem_euclid(1.0);
    if f < d {
        return (ZASIEG * z.ruch * (1.0 - 2.0 * f / d) + zwis.0, zwis.1);
    }
    let u = (f - d) / (1.0 - d);
    // Tuż po oderwaniu jeszcze chwilę ucieka do tyłu, a przed postawieniem już się cofa.
    let x = 2.0 * u * u * (3.0 - 2.0 * u) - 1.0 - 1.5 * u * (1.0 - u) * (1.0 - 2.0 * u);
    (ZASIEG * z.ruch * x + zwis.0, zwis.1 - if z.kica { 10.0 } else { 7.0 } * z.ruch * (u * PI).sin())
}
/// Płoza i kółka mają tyle wysokości, o tyle wyżej jest więc stopa.
const PLOZA: f32 = 7.0;
/// O ile wyżej jest całe ciało, gdy stoi na płozach; w jeździe dodatkowo prostuje nogi i ugina je przy odepchnięciu.
pub(crate) fn na_plozach(z: &Poza) -> f32 {
    if !z.stroj.do_jazdy() {
        return 0.0;
    }
    let j = &z.jazda;
    (PLOZA + j.ile * (7.0 - 5.0 * j.hamuje + 2.0 * j.odpych * (z.krok * 2.0 * TAU).sin())) * (1.0 - z.siad) * (1.0 - z.sen)
}
/// Przesunięcie stopy w łyżwie albo rolce i jej obrót (dodatni = palce w dół).
fn w_jezdzie(z: &Poza, lapa: usize) -> (P, f32) {
    use crate::ptak::od;
    let (j, blizsza) = (&z.jazda, lapa == TYL_B);
    let f = (z.krok + if blizsza { 0.0 } else { 0.5 }).rem_euclid(1.0);
    // Odepchnięcie do tyłu, powrót w powietrzu i długie sunięcie.
    let (x, y, kat) = if f < 0.3 {
        let u = od(f, 0.0, 0.3);
        (lerp(6.0, -32.0, u), -2.0 * u, 20.0 * u * u)
    } else {
        let u = od(f, 0.3, 0.62);
        (lerp(-32.0, 6.0, u), -2.0 * (1.0 - u) - 11.0 * (u * PI).sin(), 20.0 * (1.0 - u) + 14.0 * (u * PI).sin())
    };
    let o = j.odpych.max(z.ruch.min(1.0));
    let (x, y, kat) = (x * o, y * o, kat * o);
    let ku = |(x, y, kat): (f32, f32, f32), cel: (f32, f32, f32), t: f32| (lerp(x, cel.0, t), lerp(y, cel.1, t), lerp(kat, cel.2, t));
    let hamulec = match (z.stroj.jakie[ubranka::STOPY].0 == ubranka::ROLKI, blizsza) {
        // Rolki hamuje piętą wysuniętej nogi, na łyżwach staje bokiem, obiema płozami naraz.
        (true, true) => (17.0, -3.0, -20.0),
        (true, false) => (-3.0, 0.0, 0.0),
        (false, _) => (11.0, 0.0, 0.0),
    };
    let (x, y, kat) = ku((x, y, kat), hamulec, j.hamuje);
    let (x, y, kat) = ku((x, y, kat), if blizsza { (17.0, -14.0, 24.0) } else { (-16.0, 0.0, 0.0) }, j.piruet);
    let (x, y, kat) = ku((x, y, kat), if blizsza { (-44.0, -6.0, 62.0) } else { (-20.0, 0.0, 0.0) }, j.jaskolka);
    // Pochyla się całe ciało, a płoza ma dalej leżeć płasko na ziemi.
    let (nachylenie, na_ziemi) = (pochylenie(z), if blizsza { 1.0 - j.jaskolka } else { 1.0 });
    let pod_noga = if blizsza { 97.0 } else { 131.0 } + x - OS;
    ((x, y - PLOZA - pod_noga * nachylenie.to_radians().tan() * na_ziemi), kat - nachylenie * na_ziemi)
}
/// Wysokość tułowia w kroku: w chodzie dwa małe wahnięcia na cykl, najniżej przy stawianiu łap; w galopie i kicaniu jeden sus.
pub fn podskok(z: &Poza) -> f32 {
    let sus = if z.kica {
        // Parabola w locie, ugięcie na ziemi.
        let w = (0.85 - podparcie(z.chod, true)) / 2.0;
        let u = ((z.krok - LOT_KICANIA + 0.5).rem_euclid(1.0) - 0.5).abs();
        if u < w { 13.0 * (1.0 - (u / w).powi(2)) } else { -2.5 * ((u - w) / (0.5 - w) * PI / 2.0).sin() }
    } else {
        2.5 + 2.5 * ((z.krok - LOT_GALOPU) * TAU).cos()
    };
    lerp((z.krok * TAU).cos().abs() * 3.0 * usposobienie::podskok(z), sus, if z.kica { z.chod.min(1.0) } else { (z.chod - 1.0).clamp(0.0, 1.0) }) * z.ruch + na_plozach(z)
}
/// Kołysanie całego ciała w susach, w stopniach: przód w górę przy wybiciu, w dół przy lądowaniu.
/// W jeździe pochyla się do przodu, a hamując, odchyla do tyłu.
pub fn pochylenie(z: &Poza) -> f32 {
    let (sila, lot) = if z.kica { (3.6 * z.chod.min(1.0), LOT_KICANIA) } else { (2.6 * (z.chod - 1.0).clamp(0.0, 1.0), LOT_GALOPU) };
    let j = &z.jazda;
    let jazda = 10.0 * j.ile * (1.0 - j.piruet) + 1.5 * j.odpych * (z.krok * 2.0 * TAU).cos();
    sila * z.ruch * ((z.krok - lot) * TAU).sin() + lerp(lerp(jazda, -13.0, j.hamuje), 36.0, j.jaskolka) + usposobienie::kolysanie(z)
}

/// Jak silnik układa całego zwierzaka: obrót, podskok, zgniatanie, odbicie w lustrze.
#[derive(Clone, Copy)]
pub struct Uklad {
    pub dx: f32,
    pub lot: f32,
    pub obrot: f32,
    pub sx: f32,
    pub sy: f32,
}
impl Default for Uklad {
    fn default() -> Self {
        Uklad { dx: 0.0, lot: 0.0, obrot: 0.0, sx: 1.0, sy: 1.0 }
    }
}
/// Oś obrotu i odbicia zwierzaka na płótnie.
pub const OS: f32 = 110.0;
impl Uklad {
    pub fn zastosuj(&self, p: &mut Plotno) {
        p.przesun(self.dx, -self.lot);
        p.skaluj(self.sx, self.sy, OS, ZIEMIA);
        p.obroc(self.obrot, OS, 145.0);
    }
    /// Gdzie na płótnie ląduje punkt narysowany w układzie zwierzaka.
    pub fn punkt(&self, (x, y): P) -> P {
        let (s, c) = self.obrot.to_radians().sin_cos();
        let (dx, dy) = (x - OS, y - 145.0);
        let (x, y) = (OS + dx * c - dy * s, 145.0 + dx * s + dy * c);
        (OS + (x - OS) * self.sx + self.dx, ZIEMIA + (y - ZIEMIA) * self.sy - self.lot)
    }
}

/// Gotowy obrazek z białą obwódką; `f` rysuje na płótnie 240×240.
pub fn obraz(skala: f32, f: impl FnOnce(&mut Plotno)) -> tiny_skia::Pixmap {
    obraz_z(skala, [0.0; 4], f)
}
/// Jak `obraz`, ale z marginesem [lewy, górny, prawy, dolny] wokół płótna.
pub fn obraz_z(skala: f32, [l, g, pr, d]: [f32; 4], f: impl FnOnce(&mut Plotno)) -> tiny_skia::Pixmap {
    let w = ((BOK + l + pr) * skala).round() as u32;
    let h = ((BOK + g + d) * skala).round() as u32;
    let mut pm = tiny_skia::Pixmap::new(w, h).unwrap();
    f(&mut Plotno::nowe(&mut pm, tiny_skia::Transform::from_row(skala, 0.0, 0.0, skala, l * skala, g * skala)));
    naklejka(&pm, (2.6 * skala).max(1.2))
}

#[derive(Clone, Copy, Default, PartialEq, Hash, Debug, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Stroj {
    pub czapka: bool,
    pub okulary: bool,
    pub kurtka: bool,
    pub spodenki: bool,
    pub rekawiczki: bool,
    pub buty: bool,
    pub szyja: bool,
    pub plecy: bool,
    /// Co dokładnie jest w każdym miejscu i w jakim kolorze: numery z `ubranka::MIEJSCA`.
    pub jakie: [(u8, u8); 8],
}
impl Stroj {
    pub const PELNY: Stroj =
        Stroj { czapka: true, okulary: true, kurtka: true, spodenki: true, rekawiczki: true, buty: true, szyja: false, plecy: false, jakie: [(0, 0); 8] };
    /// Ma na łapkach łyżwy albo rolki.
    pub fn do_jazdy(&self) -> bool {
        self.buty && matches!(self.jakie[ubranka::STOPY].0, ubranka::LYZWY | ubranka::ROLKI)
    }
}

pub const CIEMNY: u32 = 0x3A2430;
/// Wymach stopy w przód i w tył przy `ruch` 1, w jednostkach rysunku.
pub const ZASIEG: f32 = 13.0;

pub trait Postac: Sync {
    fn futro(&self) -> u32;
    /// Połowa szerokości i wysokości powieki; większa tylko przy większych oczach.
    fn powieka(&self) -> P {
        (12.0, 14.5)
    }
    /// Kolor powiek, gdy tło oka jest zbyt nierówne, żeby go odczytać z obrazka.
    fn kolor_powieki(&self) -> Option<u32> {
        None
    }
    /// Czy brwi usposobienia mają tu miejsce: grzywka je tnie, a własne plamki nad oczami udają drugą parę.
    fn miejsce_na_brwi(&self) -> bool {
        true
    }
    fn lapki(&self) -> u32 {
        self.futro()
    }
    /// (0,0) = nasada ogona, ogon idzie w lewo.
    fn ogon(&self, p: &mut Plotno, z: &Poza);
    /// Wzór przycięty do tułowia; układ płótna, tułów mniej więcej 62..154 × 134..208.
    fn wzor_tulowia(&self, _p: &mut Plotno, _z: &Poza) {}
    // Głowa: (0,0) = środek, promień 54×47. Twarz jest lekko w prawo, środek x=8.
    fn uszy_tyl(&self, _p: &mut Plotno, _z: &Poza) {}
    fn wzor_glowy(&self, _p: &mut Plotno, _z: &Poza) {}
    fn pyszczek(&self, p: &mut Plotno, z: &Poza);
    fn uszy_przod(&self, _p: &mut Plotno, _z: &Poza) {}

    // --- Rzadziej potrzebne ---
    /// O ile grzbiet wystaje ponad tułów (skorupa, kolce): tyle wyżej leży plecak i skrzydełka.
    fn grzbiet(&self) -> f32 {
        0.0
    }
    /// Ptaki: tułów pionowo, dwie nóżki, skrzydła zamiast przednich łap (rysuje je `ptak.rs`).
    fn ptak(&self) -> bool {
        false
    }
    fn chod(&self) -> Chod {
        if self.ptak() { Chod::Wlasny } else { Chod::Lapy }
    }
    /// Zmień tylko razem z rysunkiem łap: z tego silnik liczy tempo przebierania nogami.
    fn zasieg_kroku(&self) -> f32 {
        ZASIEG
    }
    /// Umie latać: dłuższą drogę pokonuje w powietrzu (`z.leci` = 1), machając skrzydłami.
    fn lata(&self) -> bool {
        false
    }
    fn skrzydla(&self) -> u32 {
        ciemniej(self.futro(), 0.15)
    }
    /// Ptaki: kolor pasa piór między barkiem a lotkami, np. żółty u ary. `None` = jak futro.
    fn pokrywy(&self) -> Option<u32> { None }
    /// Pod całym zwierzakiem, układ płótna (np. kolce, skrzela wystające zza tułowia).
    fn za_cialem(&self, _p: &mut Plotno, _z: &Poza) {}
    /// Na tułowiu i ubranku, ale bez przycinania (np. skorupa); układ płótna.
    fn na_tulowiu(&self, _p: &mut Plotno, _z: &Poza) {}
    /// O ile w bok od środka stoi cień, gdy sztuczka przenosi zwierzaka po płótnie.
    fn cien_x(&self, _z: &Poza) -> f32 {
        0.0
    }
    /// Które przednie łapki (dalszą, bliższą) gatunek rysuje w tej pozie sam.
    fn wlasne_lapki(&self, _z: &Poza) -> (bool, bool) {
        (false, false)
    }
    /// Na samym wierzchu, układ płótna (np. bąbelki, język łapiący muchę).
    fn efekty(&self, _p: &mut Plotno, _z: &Poza) {}
    /// Przesunięcie, obrót i skala głowy (np. chowanie w skorupie, kręcenie głową sowy).
    fn uklad_glowy(&self, _z: &Poza) -> Uklad {
        Uklad::default()
    }
    /// Środki oczu w układzie głowy.
    fn oczy(&self) -> [P; 2] {
        [(-15.0, 7.5), (31.0, 7.5)]
    }
    /// Popisowa sztuczka: nazwa do menu i czas trwania w sekundach. Rysunek czyta postęp z `z.trik`.
    fn sztuczka(&self) -> (&'static str, f32) {
        ("Podskok", 1.0)
    }

    /// O ile pyszczek leży gdzie indziej niż u reszty (długa szyja, wysunięta głowa).
    fn przesun_pysk(&self, _z: &Poza) -> P {
        (0.0, 0.0)
    }

    /// Tuż pod głową, na łapkach; układ płótna (np. brzuszek foki).
    fn pod_glowa(&self, _p: &mut Plotno, _z: &Poza) {}
    /// O ile wyżej siedzi czapka, gdy oczy są prawie na czubku głowy (żaba).
    fn wyzej_czapka(&self) -> f32 {
        0.0
    }

    /// Szerokość kołnierza kurtki; mniejsza, gdy z kurtki wystaje cienka szyja.
    fn szer_kolnierza(&self, _z: &Poza) -> f32 {
        1.0
    }

    /// Naturalny odruch, gdy zwierzak się przestraszy albo bawi: nazwa do menu i czas w sekundach.
    fn odruch(&self) -> (&'static str, f32) {
        ("Staje słupka", 2.0)
    }
    /// Poza odruchu; `k` rośnie od 0 do 1, a `z` zaczyna jako zwykłe stanie. Silnik sam wygładza wejście i powrót.
    /// Zwraca ruch całego ciała. Własne rysunki mogą czytać postęp z `z.odruch`.
    fn ruch_odruchu(&self, k: f32, z: &mut Poza) -> Uklad {
        z.slupek = 1.0;
        z.patrz.0 = (k * TAU).sin();
        Uklad::default()
    }

    // --- Od tyłu, przy oglądaniu filmów (`tyl.rs`). Uszy i ogon to te same metody co z przodu, tylko z `z.tyl` = 1. ---
    /// Czym bierze popcorn z kubełka.
    fn je_popcorn(&self) -> crate::tyl::Je {
        crate::tyl::Je::Rozne
    }
    /// Wzór przycięty do pleców; układ płótna, plecy 66..154 × 118..210, środek x = 110.
    fn tyl_tulowia(&self, _p: &mut Plotno, _z: &Poza) {}
    /// Wzór przycięty do tyłu głowy; układ głowy, środek x = 0.
    fn tyl_glowy(&self, _p: &mut Plotno, _z: &Poza) {}
    /// Na głowie, ale bez przycinania (rogi, grzywa, czub); układ głowy.
    fn tyl_uszu(&self, _p: &mut Plotno, _z: &Poza) {}
    /// Na plecach, bez przycinania (skorupa, kolce); układ płótna.
    fn tyl_grzbiet(&self, _p: &mut Plotno, _z: &Poza) {}
    /// Gdzie od tyłu jest głowa względem zwykłego miejsca i jak duża (długa szyja); szyję rysuje `tyl_grzbiet`.
    fn tyl_uklad_glowy(&self, _z: &Poza) -> Uklad {
        Uklad::default()
    }
    /// Pod całym zwierzakiem i na samym wierzchu; układ płótna.
    fn tyl_za_cialem(&self, _p: &mut Plotno, _z: &Poza) {}
    fn tyl_na_wierzchu(&self, _p: &mut Plotno, _z: &Poza) {}
    /// Kopytko zamiast łapki z palcami: jego kolor.
    fn tyl_kopytko(&self) -> Option<u32> {
        None
    }
    /// Co na głowie zasłania słuchawki (rogi przed pałąkiem, długi pysk); układ głowy.
    fn na_sluchawkach(&self, _p: &mut Plotno, _z: &Poza) {}

    /// Własny taniec gatunku; `b` = ile uderzeń minęło (całkowite = uderzenie, pomocne `bum` i `na_boki`), `z` zaczyna jako zwykłe stanie.
    /// Z `z` liczą się: siad, sen, ruch, krok, radosc, zlosc, pysk, patrz, slupek, lapki, mrug, glowa, merda. Zwierzak patrzy w prawo.
    fn ruch_tanca(&self, _b: f32, _z: &mut Poza) -> Option<Uklad> {
        None
    }

    // --- Domek: osobne płótno 240×240 pokazywane 1,6 raza większe; zwierzak w środku ma skalę 0,625. ---
    fn domek(&self) -> &'static str {
        "domek"
    }
    fn domek_tyl(&self, _p: &mut Plotno, _czas: f32) {}
    fn domek_przod(&self, _p: &mut Plotno, _czas: f32) {}
    /// Przesunięcie zwierzaka w domku względem środka podłogi (110, 210).
    fn w_domku(&self) -> P {
        (0.0, 0.0)
    }

    /// Zwróć true, jeśli narysowano całość samemu (np. jeż zwinięty w kulkę w trakcie sztuczki).
    fn calosc(&self, _p: &mut Plotno, _z: &Poza) -> bool {
        false
    }
}

/// Domek ze zwierzakiem w środku (albo pusty).
pub fn rysuj_domek(p: &mut Plotno, k: &dyn Postac, czas: f32, lokator: Option<&Poza>) {
    k.domek_tyl(p, czas);
    if let Some(z) = lokator {
        p.grupa(|p| {
            let (dx, dy) = k.w_domku();
            p.przesun(dx, dy);
            p.skaluj(0.625, 0.625, OS, ZIEMIA);
            rysuj(p, k, z);
        });
    }
    k.domek_przod(p, czas);
}

/// Środek głowy i pyszczka na płótnie w danej pozie (do trzymania rzeczy w zębach).
pub fn srodek_glowy(k: &dyn Postac, z: &Poza) -> P {
    if k.ptak() {
        crate::ptak::glowa_w(z)
    } else {
        // Śpiący kładzie brodę na tym, co ma pod szyją, zamiast wciskać to w ziemię.
        let pod_broda = if z.stroj.w_helmie() { 14.0 } else if z.stroj.szyja || z.stroj.kurtka { 9.0 } else { 0.0 };
        lerp_p(lerp_p(lerp_p((134., 105.), (132., 100.), z.siad), (150., 163. - pod_broda), z.sen), (118., 86.), z.slupek)
    }
}
pub fn miejsce_pyska(k: &dyn Postac, z: &Poza) -> P {
    let (z, u) = (&usposobienie::dopasuj(z), usposobienie::glowa(z));
    let (g, d) = (srodek_glowy(k, z), k.przesun_pysk(z));
    (g.0 + u.0 + 8.0 + z.patrz.0 * 4.0 + d.0, g.1 + u.1 + 26.0 + z.patrz.1 * 3.0 + d.1 - na_plozach(z))
}

const TULOW_STOI: [P; 9] =
    [(64., 168.), (71., 149.), (94., 139.), (124., 138.), (146., 150.), (150., 174.), (134., 192.), (98., 194.), (72., 187.)];
const TULOW_SIEDZI: [P; 9] =
    [(68., 190.), (73., 164.), (92., 144.), (122., 136.), (143., 150.), (147., 176.), (138., 202.), (106., 208.), (80., 206.)];
const TULOW_SPI: [P; 9] =
    [(44., 190.), (52., 170.), (76., 159.), (108., 161.), (136., 172.), (144., 192.), (128., 208.), (88., 209.), (54., 207.)];
const TULOW_SLUPEK: [P; 9] =
    [(80., 182.), (82., 152.), (96., 128.), (122., 125.), (142., 146.), (146., 178.), (136., 202.), (108., 208.), (86., 203.)];

pub fn rysuj(p: &mut Plotno, k: &dyn Postac, z: &Poza) {
    if k.calosc(p, z) {
        return;
    }
    if z.tyl > 0.5 {
        return crate::tyl::rysuj(p, k, z);
    }
    k.za_cialem(p, z);
    if k.ptak() {
        crate::ptak::cialo(p, k, z);
    } else {
        cialo(p, k, z);
    }
    k.efekty(p, z);
}

fn cialo(p: &mut Plotno, k: &dyn Postac, z: &Poza) {
    let oddech = rytm(z.czas, 2.4, 1.3, z.sen, 0.0);
    let podskok = podskok(z);
    let tulow = miedzy(&miedzy(&miedzy(&TULOW_STOI, &TULOW_SIEDZI, z.siad), &TULOW_SPI, z.sen), &TULOW_SLUPEK, z.slupek);
    let poza3 = |stoi: P, siedzi: P, spi: P| lerp_p(lerp_p(stoi, siedzi, z.siad), spi, z.sen);

    // Łapki: biodro i stopa w trzech pozach plus wymach w kroku.
    let lapa = |biodro: P, stopa: P, nr: usize| {
        let (dx, dy) = wymach(z, nr);
        ((biodro.0, biodro.1 - podskok), (stopa.0 + dx, stopa.1 + dy))
    };
    let slup = |q: P, s: P| lerp_p(q, s, z.slupek);
    let tyl_d = lapa(slup(poza3((99., 184.), (106., 192.), (84., 196.)), (128., 192.)), slup(poza3((102., 203.), (116., 204.), (90., if z.stroj.buty { 197. } else { 205. })), (131., 204.)), TYL_D);
    let tyl_b = lapa(slup(poza3((78., 184.), (86., 190.), (66., 196.)), (97., 192.)), slup(poza3((77., 204.), (97., 205.), (72., 206.)), (96., 206.)), TYL_B);
    // W słupku przednie łapki leżą na piersi albo unoszą się na boki, obok głowy.
    let przod_d = lapa(slup(poza3((144., 178.), (139., 172.), (136., 194.)), (136., 150.)), slup(poza3((148., 203.), (149., 204.), (166., 205.)), lerp_p((146., 168.), (190., 100.), z.lapki.1)), PRZOD_D);
    let przod_b = lapa(slup(poza3((124., 180.), (122., 172.), (122., 196.)), (100., 150.)), slup(poza3((123., 204.), (127., 205.), (144., 206.)), lerp_p((116., 170.), (47., 100.), z.lapki.0)), PRZOD_B);

    p.grupa(|p| {
        let nasada = slup(poza3((68., 160.), (74., 186.), (50., 188.)), (84., 192.));
        p.przesun(nasada.0, nasada.1 - podskok);
        p.obroc(z.merda, 0.0, 0.0);
        k.ogon(p, z);
    });

    let (rekaw, nogawka) = (z.stroj.rekaw(), z.stroj.spodenki.then_some(SPODENKI));
    let (swoja_d, swoja_b) = k.wlasne_lapki(z);
    // Łapki na oczach leżą na głowie, więc rysują się na końcu.
    let (g, oczy, na_oczach) = (srodek_glowy(k, z), k.oczy(), z.zakrywa > 0.3);
    let na_oko = |q: (P, P), o: P| (lerp_p(q.0, (q.0.0, q.0.1 - 8.0), z.zakrywa), lerp_p(q.1, (g.0 + o.0, g.1 + o.1 + 1.0), z.zakrywa));
    let (przod_d, przod_b) = (na_oko(przod_d, oczy[1]), na_oko(przod_b, oczy[0]));
    let przednia = |p: &mut Plotno, l: (P, P), dalsza: bool| lapka(p, k, l, dalsza, rekaw, z.stroj.rekawiczki.then_some(But::Rekawiczka));
    lapka(p, k, tyl_d, true, nogawka, z.but(TYL_D));
    if !na_oczach && !swoja_d {
        przednia(p, przod_d, true);
    }

    p.grupa(|p| {
        p.przesun(0.0, -podskok);
        p.skaluj(1.0, 1.0 + oddech * 0.012 + 0.05 * z.wisi, 108.0, 206.0);
        let ksztalt = plama(&tulow);
        p.wypelnij(&ksztalt, pion(138.0, k.futro(), 208.0, ciemniej(k.futro(), 0.16)));
        p.przytnij(&ksztalt, |p| {
            k.wzor_tulowia(p, z);
            // Cień głowy na tułowiu osadza ją na szyi.
            let g = slup(poza3((136., 151.), (134., 147.), (152., 176.)), (118., 132.));
            p.elipsa(g.0, g.1, 46.0, 14.0, alfa(ciemniej(k.futro(), 0.8), 0.14));
            p.grupa(|p| {
                // W słupku pas leży w poprzek brzucha: kurtka u góry, spodenki na dole.
                let (a, b) = pas(&tulow);
                p.obroc(-81.0 * z.slupek, (a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0);
                if z.stroj.spodenki {
                    spodenki(p, &tulow);
                }
                if z.stroj.kurtka {
                    if z.stroj.jakie[ubranka::TULOW].0 == 0 {
                        kurtka(p, &tulow);
                    }
                    ubranka::na_tulowiu(p, z, (a, b));
                }
            });
            if z.stroj.kurtka && z.stroj.jakie[ubranka::TULOW].0 == 0 {
                for i in 0..3 {
                    let q = lerp_p(tulow[4], tulow[5], i as f32 * lerp(0.55, 0.28, z.slupek) + lerp(0.15, -0.1, z.slupek));
                    p.elipsa(q.0 - 7.0, q.1, 3.0, 3.0, 0xFFD24D);
                }
            }
            // Cień bliższych łapek, żeby nie zlewały się z brzuszkiem.
            for ((a, b), ubranie) in [(tyl_b, nogawka), (przod_b, rekaw)].into_iter().take(2 - swoja_b as usize) {
                let d = podskok;
                p.linia(&[(a.0 - 1.0, a.1 + d - 1.5), (b.0 - 1.0, b.1 + d)], 26.0, alfa(ciemniej(k.futro(), 0.75), 0.30));
                if let Some(m) = ubranie {
                    let c = lerp_p(a, b, 0.55);
                    p.linia(&[(a.0, a.1 + d), (c.0, c.1 + d)], 28.0, alfa(ciemniej(m, 0.45), 0.55));
                }
            }
        });
        p.grupa(|p| k.na_tulowiu(p, z));
        ubranka::na_plecach(p, k, z);
    });

    lapka(p, k, tyl_b, false, nogawka, z.but(TYL_B));
    if !na_oczach && !swoja_b {
        przednia(p, przod_b, false);
    }

    k.pod_glowa(p, z);
    glowa_na_miejscu(p, k, z);
    if na_oczach {
        przednia(p, przod_d, false);
        przednia(p, przod_b, false);
    }
}

pub(crate) fn glowa_na_miejscu(p: &mut Plotno, k: &dyn Postac, z: &Poza) {
    let (gx, gy) = srodek_glowy(k, z);
    let oddech = rytm(z.czas, 2.4, 1.3, z.sen, 0.0);
    let podskok = if k.ptak() { crate::ptak::podskok(z) } else { podskok(z) };
    p.grupa(|p| {
        // Głowa dogania tułów z małym opóźnieniem (follow-through).
        let kiw = ((z.krok - 0.12) * TAU * 2.0).sin() * 1.6 * z.ruch;
        let u = usposobienie::glowa(z);
        p.przesun(gx + z.glowa.0 + u.0, gy + z.glowa.1 + u.1 + kiw - podskok + oddech * 0.7);
        p.obroc((z.czas * 1.1).sin() * 1.2 + z.patrz.0 * 2.0 + 5.0 * z.sen + z.glowa.2 + u.2 - 22.0 * z.jazda.jaskolka, 0.0, 40.0);
        if z.stroj.kurtka {
            p.grupa(|p| {
                p.skaluj(k.szer_kolnierza(z), 1.0, -34.0, 0.0);
                kolnierz(p, if z.stroj.jakie[ubranka::TULOW].0 == 0 { 0xFFF8EA } else { jasniej(z.stroj.rekaw().unwrap_or(KURTKA), 0.25) });
            });
        }
        let u = k.uklad_glowy(z);
        p.przesun(u.dx, -u.lot);
        p.obroc(u.obrot, 0.0, 0.0);
        p.skaluj(u.sx, u.sy, 0.0, 0.0);
        if z.stroj.w_helmie() {
            ubranka::pod_szyba(p, |p| glowa(p, k, z));
        } else {
            glowa(p, k, z);
        }
        if !z.stroj.w_helmie() {
            p.przesun(0.0, -k.wyzej_czapka());
        }
        ubranka::na_glowie(p, k, z);
        if z.korona > 0.02 {
            // Ta sama, co w szafie, więc pasuje na każdą głowę; na wysokiej czapce siada wyżej.
            let mut stroj = Stroj::default();
            stroj.zaloz(ubranka::GLOWA, 5, 0);
            let wyzej = if matches!(z.stroj.ma(ubranka::GLOWA), None | Some((2 | 3 | 5 | 8, _))) { 0.0 } else { 28.0 };
            p.przesun(0.0, -wyzej - 26.0 * (1.0 - z.korona));
            p.skaluj(z.korona, z.korona, 0.0, -34.0);
            ubranka::ubierz(p, &Poza { stroj, ..*z }, ubranka::GLOWA);
        }
    });
}

pub(crate) fn glowa(p: &mut Plotno, k: &dyn Postac, z: &Poza) {
    // Pod łapkami oczy są zamknięte.
    let z = &usposobienie::dopasuj(&Poza { mrug: z.mrug.max(z.zakrywa), ..*z });
    let f = k.futro();
    k.uszy_tyl(p, z);
    ubranka::ubierz(p, z, ubranka::SZYJA);
    // Szerokie policzki nisko: proporcje malucha.
    let ksztalt = plama(&[(0., -46.), (34., -36.), (53., -4.), (47., 26.), (24., 43.), (0., 46.), (-25., 43.), (-48., 26.), (-54., -4.), (-34., -36.)]);
    p.wypelnij(&ksztalt, promien((-14.0, -26.0), 92.0, jasniej(f, 0.22), ciemniej(f, 0.10)));
    let (dx, dy) = (z.patrz.0 * 4.0, z.patrz.1 * 3.0);
    p.przytnij(&ksztalt, |p| {
        p.przesun(dx * 0.5, dy * 0.5);
        k.wzor_glowy(p, z);
        for x in [-30.0, 44.0] {
            let (r, x, y) = (z.rumieniec, x + dx * 0.5, 23.0 + dy * 0.5);
            p.elipsa(x, y, 9.5 + 3.5 * r, 6.2 + 2.3 * r, alfa(miks(0xFF7F86, 0xF4475A, r), 0.42 + 0.2 * z.radosc + 0.33 * r));
            if r > 0.05 {
                for i in [-5.0, 0.0, 5.0] {
                    p.linia(&[(x + i + 1.5, y - 3.0), (x + i - 1.5, y + 3.0)], 1.8, alfa(0xC02840, 0.75 * r));
                }
            }
        }
    });
    let powieki = usposobienie::kolor_powiek(p, k, z);
    p.grupa(|p| {
        p.przesun(dx, dy);
        let oczy = k.oczy();
        for (x, y) in oczy {
            oko(p, x, y, z);
        }
        brwi(p, oczy, z);
        if z.stroj.okulary {
            ubranka::na_oczach(p, oczy, z);
        }
        p.grupa(|p| k.pyszczek(p, z));
        usposobienie::na_oczach(p, k, z, powieki);
        // Powieki, rzęsy i kolor oczu z `pyszczek` wracają pod szkła, a nos, róg i dziób zostają na wierzchu.
        if z.stroj.okulary {
            for (x, y) in oczy {
                p.przytnij(&elipsa(x, y, 14.0, 16.0).unwrap(), |p| ubranka::na_oczach(p, oczy, z));
            }
        }
    });
    k.uszy_przod(p, z);
}

fn oko(p: &mut Plotno, x: f32, y: f32, z: &Poza) {
    if z.radosc > 0.5 {
        p.linia(&[(x - 9.0, y + 3.0), (x, y - 5.5), (x + 9.0, y + 3.0)], 4.2, CIEMNY);
    } else if z.sen > 0.5 || z.mrug > 0.7 {
        // Węższa pod łapkami, żeby kąciki nie wystawały.
        let r = 9.0 - 5.0 * z.zakrywa;
        p.linia(&[(x - r, y), (x, y + 5.0), (x + r, y)], 4.0, CIEMNY);
    } else {
        p.grupa(|p| {
            p.skaluj(1.0, 1.0 - z.mrug * 0.8, x, y + 4.0);
            p.elipsa(x, y, 11.0, 13.5, pion(y - 8.0, CIEMNY, y + 15.0, 0x9A5E55));
            p.elipsa(x - 3.2 + z.patrz.0, y - 5.0 + z.patrz.1, 4.9, 5.5, 0xFFFFFF);
            p.elipsa(x + 4.2, y + 5.4, 2.5, 2.5, alfa(0xFFFFFF, 0.9));
        });
    }
}

/// Brwi i łezka: jedyne, co odróżnia „jest mi smutno” od „obraziłem się”.
fn brwi(p: &mut Plotno, [l, r]: [P; 2], z: &Poza) {
    let sila = z.smutek.max(z.zlosc);
    if sila < 0.1 {
        return;
    }
    // Dodatnie = wewnętrzne końce w dół (złość), ujemne = w górę (smutek).
    let k = if z.zlosc > z.smutek { 5.0 } else { -4.5 } * sila;
    let y = -20.0 + if z.zlosc > z.smutek { 3.0 * sila } else { 0.0 };
    p.linia(&[(l.0 - 9.0, l.1 + y - k), (l.0 + 8.0, l.1 + y + k)], 4.2, CIEMNY);
    p.linia(&[(r.0 - 8.0, r.1 + y + k), (r.0 + 9.0, r.1 + y - k)], 4.2, CIEMNY);
    if z.smutek > 0.6 && z.smutek > z.zlosc {
        let t = (z.czas * 0.45).fract();
        let (x, y) = (r.0 + 9.0, r.1 + 12.0 + t * 16.0);
        p.plama(&[(x, y - 6.0), (x + 4.0, y + 1.0), (x, y + 5.0), (x - 4.0, y + 1.0)], alfa(0x7CC8F5, 0.95 * (1.0 - t * t)));
    }
}

/// Uśmiech „ω” z otwieraną buzią; (x, y) = tuż pod nosem.
pub fn usmiech(p: &mut Plotno, x: f32, y: f32, z: &Poza) {
    if z.okragle && z.pysk > 0.05 {
        return okragla(p, x, y + 4.0, z.pysk);
    }
    if z.smutek.max(z.zlosc) > 0.5 && z.pysk < 0.2 {
        p.linia(&[(x - 7.5, y + 7.5), (x, y + 3.0), (x + 7.5, y + 7.5)], 3.0, CIEMNY);
        return;
    }
    if usposobienie::usta(p, x, y, 8.5, z) {
        return;
    }
    let o = z.pysk.max(z.radosc * 0.75);
    if o > 0.05 {
        let h = 4.0 + 11.0 * o;
        let buzia = plama(&[(x - 8.5, y + 4.0), (x, y + 5.5), (x + 8.5, y + 4.0), (x + 5.5, y + h), (x, y + h + 2.5), (x - 5.5, y + h)]);
        p.wypelnij(&buzia, 0x8C3044);
        p.przytnij(&buzia, |p| p.elipsa(x, y + h + 2.0, 6.5, 5.5, 0xFF8E97));
    }
    p.linia(&[(x - 11.0, y + 2.0), (x - 6.5, y + 6.0), (x, y + 1.0)], 2.8, CIEMNY);
    p.linia(&[(x + 11.0, y + 2.0), (x + 6.5, y + 6.0), (x, y + 1.0)], 2.8, CIEMNY);
}

/// Buzia w „o”: małe przy zdziwieniu, duże przy ziewaniu; (x, y) = jej górny brzeg.
pub fn okragla(p: &mut Plotno, x: f32, y: f32, o: f32) {
    let (rx, ry) = (3.0 + 5.0 * o, 3.0 + 7.0 * o);
    let buzia = elipsa(x, y + ry, rx, ry).unwrap();
    p.wypelnij(&buzia, 0x8C3044);
    p.przytnij(&buzia, |p| p.elipsa(x, y + ry * 2.1, rx * 0.8, ry * 0.7, 0xFF8E97));
    p.obrysuj(&buzia, 2.4, CIEMNY);
}

#[derive(Clone, Copy)]
pub(crate) enum But {
    Kalosz,
    Rekawiczka,
    /// Łyżwa albo rolka: kolor, obrót stopy i obrót kółek, w stopniach.
    DoJazdy { rolka: bool, kolor: u32, kat: f32, kolka: f32 },
}
impl Poza {
    /// Co ma na tylnej łapce.
    pub(crate) fn but(&self, lapa: usize) -> Option<But> {
        let s = &self.stroj;
        if !s.do_jazdy() {
            return s.buty.then_some(But::Kalosz);
        }
        Some(But::DoJazdy { rolka: s.jakie[ubranka::STOPY].0 == ubranka::ROLKI, kolor: s.rzecz(ubranka::STOPY).1, kat: w_jezdzie(self, lapa).1, kolka: self.jazda.kolka })
    }
}
impl But {
    /// `b` = stopa; łyżwa i rolka stoją na niej o `PLOZA` wyżej, więc sięgają głębiej pod nią.
    pub(crate) fn rysuj(self, p: &mut Plotno, b: P, dalsza: bool) {
        match self {
            But::Kalosz => kalosz(p, b, dalsza),
            But::Rekawiczka => rekawiczka(p, b, dalsza),
            But::DoJazdy { rolka, kolor, kat, kolka } => p.grupa(|p| {
                p.przesun(b.0, b.1);
                p.obroc(kat, 4.0, 15.0);
                ubranka::do_jazdy(p, if dalsza { ciemniej(kolor, 0.22) } else { kolor }, rolka.then_some(kolka), dalsza);
            }),
        }
    }
}

pub(crate) fn lapka(p: &mut Plotno, k: &dyn Postac, (a, b): (P, P), dalsza: bool, material: Option<u32>, but: Option<But>) {
    let cien = |c: u32| if dalsza { ciemniej(c, 0.22) } else { c };
    let f = cien(k.lapki());
    p.linia(&[a, b], 21.0, f);
    // Uniesiona łapka obraca się razem z ramieniem, żeby palce i rękawiczka celowały w górę.
    let w_gore = ((a.1 - b.1) / 30.0).clamp(0.0, 1.0);
    let kat = -(b.0 - a.0).atan2(b.1 - a.1).to_degrees() * w_gore;
    let t = |p: &mut Plotno| p.obroc(kat, b.0, b.1);
    if !matches!(but, Some(But::DoJazdy { .. })) {
        p.grupa(|p| {
            t(p);
            p.elipsa(b.0 + 3.0 * (1.0 - w_gore), b.1 - 1.0, 13.0, lerp(8.0, 11.0, w_gore), f);
        });
    }
    if but.is_none() && w_gore < 0.5 {
        for d in [5.0, 10.0] {
            p.linia(&[(b.0 + d, b.1 + 1.0), (b.0 + d + 0.5, b.1 + 4.5)], 1.8, alfa(ciemniej(f, 0.7), 0.5));
        }
    }
    if let Some(m) = material {
        // Rękaw albo nogawka kończy się nad stopą i ma jaśniejszy mankiet.
        let c = lerp_p(a, b, 0.55);
        p.linia(&[a, c], 25.0, cien(m));
        let (nx, ny) = kierunek(a, b);
        p.linia(&[(c.0 - ny * 9.0 + nx * 9.0, c.1 + nx * 9.0 + ny * 9.0), (c.0 + ny * 9.0 + nx * 9.0, c.1 - nx * 9.0 + ny * 9.0)], 6.0, cien(jasniej(m, 0.45)));
    }
    if let Some(but) = but {
        p.grupa(|p| {
            if let But::Rekawiczka = but {
                t(p);
            }
            but.rysuj(p, b, dalsza);
        });
    }
}

pub(crate) fn kalosz(p: &mut Plotno, b: P, dalsza: bool) {
    let cien = |c: u32| if dalsza { ciemniej(c, 0.22) } else { c };
            let c = cien(0xFFC93C);
            p.linia(&[(b.0, b.1 - 7.0), b], 22.0, c);
            p.elipsa(b.0 + 5.0, b.1 - 1.0, 16.0, 9.5, c);
            p.linia(&[(b.0 - 8.0, b.1 + 7.0), (b.0 + 17.0, b.1 + 7.0)], 4.0, cien(0xD98E1F));
            p.linia(&[(b.0 - 9.0, b.1 - 15.0), (b.0 + 9.0, b.1 - 15.0)], 5.0, cien(0xFFE39A));
            p.elipsa(b.0 + 10.0, b.1 - 5.0, 3.6, 2.0, alfa(0xFFFFFF, 0.7));
}

pub(crate) fn rekawiczka(p: &mut Plotno, b: P, dalsza: bool) {
    let cien = |c: u32| if dalsza { ciemniej(c, 0.22) } else { c };
            let c = cien(0x3FB68B);
            p.elipsa(b.0 + 3.0, b.1 - 2.0, 15.0, 11.0, c);
            p.elipsa(b.0 - 8.0, b.1 - 6.0, 5.5, 6.5, c);
            p.linia(&[(b.0 - 8.0, b.1 - 13.0), (b.0 + 10.0, b.1 - 13.0)], 7.5, cien(0xF6FFF9));
            serce(p, b.0 + 4.0, b.1 - 2.0, 3.6, cien(0xFFFFFF));
}

pub(crate) fn kierunek(a: P, b: P) -> P {
    let (x, y) = (b.0 - a.0, b.1 - a.1);
    let d = x.hypot(y).max(0.01);
    (x / d, y / d)
}

pub fn serce(p: &mut Plotno, x: f32, y: f32, r: f32, farba: impl Into<Farba>) {
    p.plama(
        &[(x, y - r * 0.55), (x + r * 0.55, y - r), (x + r * 1.05, y - r * 0.35), (x + r * 0.6, y + r * 0.45), (x, y + r), (x - r * 0.6, y + r * 0.45), (x - r * 1.05, y - r * 0.35), (x - r * 0.55, y - r)],
        farba,
    );
}

// ---------- Ubranka ----------
pub(crate) const KURTKA: u32 = 0x4B93D8;
pub(crate) const SPODENKI: u32 = 0xF4756B;

/// Środek linii pasa: górny i dolny punkt tułowia mniej więcej w połowie.
fn pas(t: &[P; 9]) -> (P, P) {
    (lerp_p(t[2], t[3], 0.25), lerp_p(t[7], t[6], 0.25))
}

fn kurtka(p: &mut Plotno, t: &[P; 9]) {
    let (g, d) = pas(t);
    // Przód tułowia od pasa w prawo, z zapasem poza sylwetkę (i tak przycięte).
    p.plama(&[(g.0 + 3.0, g.1 - 12.0), (200.0, g.1 - 30.0), (205.0, d.1 + 12.0), (d.0 + 3.0, d.1 + 10.0), (lerp(g.0, d.0, 0.5) - 5.0, lerp(g.1, d.1, 0.5))], pion(g.1, jasniej(KURTKA, 0.12), d.1, ciemniej(KURTKA, 0.12)));
    for i in 1..3 {
        let x = i as f32 * 15.0;
        p.linia(&[(g.0 + x, g.1 - 8.0), (lerp(g.0, d.0, 0.5) - 4.0 + x, lerp(g.1, d.1, 0.5)), (d.0 + x, d.1 + 8.0)], 2.2, alfa(ciemniej(KURTKA, 0.5), 0.45));
    }
    p.linia(&[(g.0, g.1 - 12.0), (lerp(g.0, d.0, 0.5) - 5.0, lerp(g.1, d.1, 0.5)), (d.0, d.1 + 10.0)], 8.0, 0xFFF3DC);
}

fn kolnierz(p: &mut Plotno, k: u32) {
    for (x, y) in [(-34., 38.), (-20., 45.), (-4., 49.), (12., 48.), (27., 43.)] {
        p.elipsa(x, y, 12.0, 9.5, ciemniej(k, 0.1));
        p.elipsa(x - 1.0, y - 1.5, 10.5, 8.0, k);
    }
    p.linia(&[(-36., 37.), (-20., 44.), (0., 47.), (22., 44.), (34., 39.)], 7.0, alfa(ciemniej(k, 0.6), 0.4));
}

fn spodenki(p: &mut Plotno, t: &[P; 9]) {
    let (g, d) = pas(t);
    let s = lerp_p(g, d, 0.5);
    p.plama(&[(g.0 + 4.0, g.1 - 10.0), (s.0, s.1), (d.0 + 4.0, d.1 + 12.0), (20.0, d.1 + 14.0), (22.0, g.1 - 8.0)], pion(g.1, jasniej(SPODENKI, 0.1), d.1, ciemniej(SPODENKI, 0.1)));
    for (x, y) in [(-12., -16.), (-26., -4.), (-10., 6.), (-28., 16.), (-40., 6.), (-14., 24.), (-38., -18.)] {
        p.elipsa(s.0 + x, s.1 + y, 3.2, 3.2, alfa(0xFFFFFF, 0.85));
    }
    p.linia(&[(g.0, g.1 - 6.0), (s.0 - 5.0, s.1), (d.0, d.1 + 6.0)], 7.0, jasniej(SPODENKI, 0.45));
}

pub(crate) fn okulary(p: &mut Plotno, oczy: [P; 2]) {
    const RAMKA: u32 = 0x6B3FA0;
    for (x, y) in oczy {
        p.elipsa(x, y, 17.5, 17.5, alfa(0xDDF3FF, 0.10));
        p.obrysuj(&elipsa(x, y, 17.5, 17.5).unwrap(), 4.0, RAMKA);
        p.linia(&[(x - 12.5, y + 4.5), (x - 8.5, y + 10.0)], 2.4, alfa(0xFFFFFF, 0.7));
    }
    let [l, r] = oczy;
    p.linia(&[(l.0 + 17.0, l.1 - 2.5), ((l.0 + r.0) / 2.0, (l.1 + r.1) / 2.0 - 6.0), (r.0 - 17.0, r.1 - 2.5)], 4.0, RAMKA);
    p.linia(&[(l.0 - 17.0, l.1 - 3.5), (l.0 - 31.0, l.1 - 7.5)], 4.0, RAMKA);
}

pub(crate) fn czapka(p: &mut Plotno, z: &Poza) {
    let maj = (z.czas * 2.6).sin() * 2.5 + (z.krok * TAU).sin() * 4.0 * z.ruch;
    p.grupa(|p| {
        p.przesun(-2.0, -33.0);
        p.obroc(-7.0, 0.0, 0.0);
        p.skaluj(0.94, 0.9, 0.0, 0.0);
        let czubek = (-52.0 + maj, -14.0 + maj.abs() * 0.4);
        // Cień w zagięciu; bez niego w szparze widać ucho albo tło.
        p.plama(&[(-34., 2.), (-45., -8.), (-46., -22.), (-34., -37.), (-14., -38.), (-22., -8.)], 0xA92238);
        p.plama(&[(-36., 2.), (-31., -20.), (-22., -33.), (-36., -30.), (czubek.0 + 7.0, czubek.1 - 6.0), (czubek.0 - 6.0, czubek.1 - 14.0), (czubek.0 + 8.0, czubek.1 - 36.0), (-14., -58.), (14., -47.), (31., -20.), (37., 2.)], promien((0.0, -40.0), 62.0, 0xF25353, 0xC92B3E));
        p.elipsa(czubek.0, czubek.1 - 8.0, 11.0, 11.0, 0xE9DFD6);
        p.elipsa(czubek.0 - 1.0, czubek.1 - 9.5, 9.6, 9.4, 0xFFFFFF);
        for i in 0..7 {
            let x = -36.0 + i as f32 * 12.0;
            p.elipsa(x, 4.0 + (x / 38.0).powi(2) * 5.0, 10.0, 9.0, 0xE9DFD6);
        }
        for i in 0..7 {
            let x = -36.0 + i as f32 * 12.0;
            p.elipsa(x - 0.5, 2.0 + (x / 38.0).powi(2) * 5.0, 9.4, 8.0, 0xFFFFFF);
        }
    });
}

/// Przycisk „–” albo „×” w stylu naklejki, lekko przekrzywiony.
pub fn naklejka_przycisk(pm: &mut tiny_skia::Pixmap, (x, y): P, r: f32, zamknij: bool) {
    let mut p = Plotno::nowe(pm, tiny_skia::Transform::from_translate(x, y));
    p.obroc(if zamknij { 11.0 } else { -10.0 }, 0.0, 0.0);
    p.skaluj(r / 10.0, r / 10.0, 0.0, 0.0);
    let ksztalt = plama(&[(-9., -6.), (-6., -9.), (6., -9.), (9., -6.), (9., 6.), (6., 9.), (-6., 9.), (-9., 6.)]);
    p.grupa(|p| {
        p.przesun(0.6, 1.6);
        p.obrysuj(&ksztalt, 4.4, alfa(0x14261D, 0.22));
    });
    p.obrysuj(&ksztalt, 4.4, 0xFFFFFF);
    p.wypelnij(&ksztalt, if zamknij { 0xF25353 } else { 0xFFC93C });
    if zamknij {
        p.linia(&[(-4., -4.), (4., 4.)], 2.8, 0xFFFFFF);
        p.linia(&[(4., -4.), (-4., 4.)], 2.8, 0xFFFFFF);
    } else {
        p.linia(&[(-4.5, 2.), (4.5, 2.)], 2.8, CIEMNY);
    }
}

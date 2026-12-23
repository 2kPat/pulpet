//! Co zwierzak kupiłby teraz na miejscu gracza. Czyste liczenie, bez sieci i ekranu.
use super::dane::{Baza, Postac};

pub struct Sytuacja {
    /// Identyfikator postaci małymi literami, np. `drmundo`.
    pub postac: String,
    pub mapa: u32,
    pub zloto: i32,
    pub mam: Vec<u32>,
    /// Wolne miejsca w plecaku.
    pub wolne: usize,
    /// Do czego dążył poprzednio, żeby nie zmieniać zdania w połowie zakupów.
    pub cel: Option<u32>,
    pub wrogowie: Vec<String>,
}
#[derive(Clone, PartialEq, Debug)]
pub struct Rada {
    /// Do czego dąży.
    pub cel: String,
    pub nr: u32,
    /// Na co już wystarcza złota: cały cel albo jego część.
    pub kup: Option<String>,
    pub caly: bool,
    pub brakuje: i32,
    /// Nie ma go gdzie włożyć: żadna rzecz z plecaka nie jest jego częścią.
    pub brak_miejsca: bool,
    /// Sekcja tekstów z powodem, np. `magia`.
    pub powod: Option<&'static str>,
}

/// Postacie, które same dużo się leczą albo leczą innych.
const LECZA: [&str; 26] = [
    "aatrox", "belveth", "briar", "drmundo", "fiddlesticks", "gwen", "illaoi", "kayn", "milio", "nami", "nilah", "olaf", "renataglasc", "renata", "samira", "sona", "soraka", "swain",
    "sylas", "taric", "trundle", "vladimir", "volibear", "warwick", "yuumi", "zac",
];
/// Przebijają część pancerza albo odporności; stałe przebicie na tankach prawie nie działa.
const NA_TANKI: [u32; 8] = [3036, 3033, 6694, 3071, 3302, 3135, 3137, 8010];
/// Cassiopeia nie nosi butów.
const BOSA: u32 = 69;

/// Dolicza koszt brakujących części; `pula` to rzeczy z plecaka, każda liczy się raz.
fn rozbij(b: &Baza, nr: u32, pula: &mut Vec<u32>, brak: &mut Vec<(u32, i32)>) -> i32 {
    if let Some(i) = pula.iter().position(|m| *m == nr) {
        pula.swap_remove(i);
        return 0;
    }
    let Some(r) = b.rzeczy.get(&nr) else { return 0 };
    let ile = r.baza + r.z.iter().map(|z| rozbij(b, *z, pula, brak)).sum::<i32>();
    brak.push((nr, ile));
    ile
}
/// Plecak po oddaniu części na ten przedmiot.
#[cfg(test)]
pub fn powod(b: &Baza, nr: u32, wrogowie: &[String]) -> Option<&'static str> {
    Wrogowie::nowi(b, wrogowie).powod(b, nr)
}
#[cfg(test)]
pub fn po_zakupie(b: &Baza, nr: u32, mam: &[u32]) -> Vec<u32> {
    let mut pula = mam.to_vec();
    rozbij(b, nr, &mut pula, &mut vec![]);
    pula
}
/// Jaka część ceny już jest w plecaku.
fn zaczete(b: &Baza, nr: u32, mam: &[u32]) -> f32 {
    let cena = b.rzeczy.get(&nr).map_or(1, |r| r.cena.max(1));
    1.0 - rozbij(b, nr, &mut mam.to_vec(), &mut vec![]) as f32 / cena as f32
}

struct Wrogowie {
    magia: usize,
    fizyczni: usize,
    lecza: usize,
    twardzi: usize,
}
impl Wrogowie {
    fn nowi(b: &Baza, kto: &[String]) -> Self {
        let p: Vec<&Postac> = kto.iter().filter_map(|k| b.postacie.get(k)).collect();
        let magia = p.iter().filter(|p| p.magia).count();
        Wrogowie {
            magia,
            fizyczni: p.len() - magia,
            lecza: kto.iter().filter(|k| LECZA.contains(&k.as_str())).count(),
            twardzi: p.iter().filter(|p| p.klasy.first().is_some_and(|k| k == "Tank")).count(),
        }
    }
    /// Dlaczego ten przedmiot pasuje akurat przeciwko nim.
    fn powod(&self, b: &Baza, nr: u32) -> Option<&'static str> {
        let r = b.rzeczy.get(&nr)?;
        match () {
            _ if r.rany && self.lecza >= 2 => Some("leczenie"),
            _ if (r.tag("SpellBlock") || r.tag("MagicResist")) && self.magia >= 3 => Some("magia"),
            _ if r.tag("Armor") && self.fizyczni >= 4 => Some("fizyczne"),
            _ if NA_TANKI.contains(&(nr % 10_000)) && self.twardzi >= 2 => Some("pancerz"),
            _ => None,
        }
    }
}
fn buty(p: &Postac, w: &Wrogowie) -> u32 {
    // Jhin nie korzysta z prędkości ataku, a Ezreal i Qiyana wolą częściej używać umiejętności.
    match p.nr {
        202 => return 3009,
        81 | 246 => return 3158,
        // Miss Fortune i Kog'Maw grają tu na moc umiejętności.
        21 | 96 => return 3020,
        _ => {}
    }
    match p.klasy.first().map_or("", |k| k.as_str()) {
        "Tank" | "Fighter" => if w.magia >= w.fizyczni { 3111 } else { 3047 },
        "Mage" => 3020,
        "Marksman" | "Assassin" if p.magia => 3020,
        "Marksman" => 3006,
        _ => 3158,
    }
}
/// Rdzeń, który już się składa, a na początku ten z najlepszą oceną.
fn rdzen(b: &Baza, p: &Postac, s: &Sytuacja) -> Vec<u32> {
    let zestawy = b.rdzenie.get(&p.nr).into_iter().flatten().map(|(v, ocena)| {
        let v: Vec<u32> = v.iter().filter_map(|i| b.na_mapie(*i, s.mapa)).collect();
        // Pojedynczy Long Sword pasuje do wszystkiego, więc liczy się dopiero większy kawałek.
        let juz: f32 = v.iter().map(|i| zaczete(b, *i, &s.mam)).filter(|z| *z > 0.35).sum();
        (juz + ocena, v)
    });
    zestawy.max_by(|a, b| a.0.total_cmp(&b.0)).map_or(vec![], |z| z.1)
}
/// Trzy pierwsze cele na początek meczu.
pub fn plan(b: &Baza, s: &Sytuacja) -> Vec<String> {
    let Some(p) = b.postacie.get(&s.postac) else { return vec![] };
    rdzen(b, p, s).iter().filter_map(|i| Some(b.rzeczy.get(i)?.nazwa.clone())).collect()
}

/// Rzeczy z plecaka pod numerami ze sklepu.
fn ze_sklepu(b: &Baza, s: &Sytuacja) -> Vec<u32> {
    let zwykly = |m: &u32| {
        let m = *b.przemiany.get(m).unwrap_or(m);
        // Tryby specjalne mają te same rzeczy pod numerem z przedrostkiem, np. 773031.
        Some(m % 10_000).filter(|n| s.mapa != 30 && m > 10_000 && b.na_mapie(*n, s.mapa) == Some(*n)).unwrap_or(m)
    };
    s.mam.iter().map(zwykly).collect()
}
/// Sześć gotowych przedmiotów, licząc buty: nie ma już czego kupować.
pub fn pelny(b: &Baza, s: &Sytuacja) -> bool {
    ze_sklepu(b, s).iter().filter_map(|m| b.rzeczy.get(m)).filter(|r| r.gotowa() || r.buty()).count() >= 6
}
pub fn przedmiot(b: &Baza, s: &Sytuacja) -> Option<Rada> {
    let p = b.postacie.get(&s.postac)?;
    if pelny(b, s) {
        return None;
    }
    let s = &Sytuacja { postac: s.postac.clone(), wrogowie: s.wrogowie.clone(), mam: ze_sklepu(b, s), ..*s };
    let w = Wrogowie::nowi(b, &s.wrogowie);
    let moje: Vec<_> = s.mam.iter().filter_map(|m| b.rzeczy.get(m)).collect();
    let (gotowe, ma_buty) = (moje.iter().filter(|r| r.gotowa()).count(), moje.iter().any(|r| r.buty()));
    // To, co zostanie w plecaku po złożeniu przedmiotu z posiadanych części.
    let reszta = |i: u32| {
        let mut pula = s.mam.clone();
        // Same części: drugi taki sam przedmiot nie zwalnia miejsca po pierwszym.
        for z in b.rzeczy.get(&i).into_iter().flat_map(|r| &r.z) {
            rozbij(b, *z, &mut pula, &mut vec![]);
        }
        pula
    };
    let miesci = |i: u32| s.wolne > 0 || reszta(i).len() < s.mam.len();
    // Gra nie sprzeda drugiego przedmiotu z tą samą wyjątkową umiejętnością, chyba że pierwszy jest jego częścią.
    let wolny = |i: &u32| {
        let ma = |j: &String| reszta(*i).iter().filter_map(|m| b.rzeczy.get(m)).any(|r| r.jedyne.contains(j));
        !s.mam.contains(i) && b.rzeczy.get(i).is_some_and(|r| !r.jedyne.iter().any(ma))
    };
    let brak: Vec<u32> = rdzen(b, p, s).into_iter().filter(wolny).collect();
    let but = b.na_mapie(buty(p, &w), s.mapa).filter(|i| !ma_buty && gotowe >= 1 && p.nr != BOSA && s.mapa != 30 && miesci(*i));
    // Najpierw kończy to, co zaczęte, potem buty, potem reszta po kolei.
    let trzymany = s.cel.filter(|i| wolny(i) && zaczete(b, *i, &s.mam) > 0.2);
    let zaczety = trzymany.or_else(|| brak.iter().copied().find(|i| zaczete(b, *i, &s.mam) > 0.35));
    let cel = zaczety.or(but).or_else(|| brak.iter().copied().find(|i| miesci(*i))).or_else(|| {
        let dobre = b.polecane.get(&p.nr)?.iter().filter_map(|(i, ocena, czesto)| {
            let nr = b.na_mapie(*i, s.mapa)?;
            let powod = w.powod(b, nr);
            // Rzadki przedmiot ma sens tylko wtedy, gdy odpowiada na tych przeciwników.
            let wolno = *czesto > match powod {
                Some("leczenie") => 0.01,
                Some(_) => 0.03,
                None => 0.04,
            };
            let plus = if powod.is_some() { 0.025 } else { 0.0 } + 0.05 * zaczete(b, nr, &s.mam);
            // Przy pełnym plecaku pierwszeństwo ma to, co da się złożyć z jego zawartości.
            (wolno && wolny(&nr)).then_some((ocena + plus + miesci(nr) as u8 as f32, nr))
        });
        dobre.max_by(|a, b| a.0.total_cmp(&b.0)).map(|d| d.1)
    })?;
    let mut brak = vec![];
    let ile = rozbij(b, cel, &mut s.mam.clone(), &mut brak);
    let brak_miejsca = !miesci(cel);
    let caly = ile <= s.zloto && !brak_miejsca;
    let kup = if caly { Some(cel) } else { brak.iter().filter(|c| c.1 <= s.zloto && c.0 != cel && miesci(c.0)).max_by_key(|c| c.1).map(|c| c.0) };
    let nazwa = |i: u32| b.rzeczy[&i].nazwa.clone();
    Some(Rada { cel: nazwa(cel), nr: cel, kup: kup.map(nazwa), caly, brakuje: (ile - s.zloto).max(0), brak_miejsca, powod: w.powod(b, cel) })
}

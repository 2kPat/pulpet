//! Rysunki użytkownika: kreski kredką, zgadywanie, co przedstawiają, i ich wygląd na ekranie. Nie zna Windows ani zwierzaka.
use crate::plotno::*;
use std::sync::LazyLock;
use tiny_skia::{LineCap, LineJoin, Paint, Path, PathBuilder, Pixmap, Shader, Stroke, Transform};

/// Co zwierzak robi z rysunkiem.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Robi {
    Wchodzi,
    /// Siada w środku i odjeżdża razem z rysunkiem.
    Jedzie,
    /// Wskakuje na wierzch i siada.
    Wskakuje,
    /// Wchodzi po stopniach na samą górę.
    Wspina,
    /// Kładzie się na wierzchu i zasypia.
    Spi,
    Zjada,
    Toczy,
    Odlatuje,
    /// Siada pod rysunkiem.
    Chowa,
    Biegnie,
    /// Staje obok i przeżywa.
    Cieszy,
    Podziwia,
    Kocha,
    Tanczy,
    Ziewa,
    Kreci,
    Boi,
}
use Robi::*;
/// Id z `dane/rysunki.txt`, nazwa w menu „To jest…” i zachowanie.
pub static RZECZY: [(&str, &str, Robi); 36] = [
    ("domek", "domek", Wchodzi),
    ("namiot", "namiot", Wchodzi),
    ("podest", "półka", Wskakuje),
    ("schody", "schody", Wspina),
    ("lozko", "łóżko", Spi),
    ("krzeslo", "krzesło", Wskakuje),
    ("chmura", "chmurka", Wskakuje),
    ("jablko", "jabłko", Zjada),
    ("marchewka", "marchewka", Zjada),
    ("ryba", "ryba", Zjada),
    ("kosc", "kość", Zjada),
    ("lody", "lody", Zjada),
    ("tort", "tort", Zjada),
    ("grzyb", "grzyb", Zjada),
    ("pilka", "piłka", Toczy),
    ("balon", "balon", Odlatuje),
    ("slonce", "słońce", Podziwia),
    ("ksiezyc", "księżyc", Ziewa),
    ("serce", "serce", Kocha),
    ("gwiazda", "gwiazda", Podziwia),
    ("kwiatek", "kwiatek", Podziwia),
    ("drzewo", "drzewo", Chowa),
    ("choinka", "choinka", Tanczy),
    ("balwan", "bałwan", Cieszy),
    ("buzka", "buźka", Cieszy),
    ("ludzik", "ludzik", Cieszy),
    ("kotek", "kotek", Cieszy),
    ("prezent", "prezent", Cieszy),
    ("auto", "auto", Jedzie),
    ("duch", "duch", Boi),
    ("parasol", "parasol", Chowa),
    ("spirala", "spirala", Kreci),
    ("strzalka", "strzałka", Biegnie),
    ("blyskawica", "błyskawica", Boi),
    ("pudelko", "pudełko", Wchodzi),
    ("klatka", "klatka", Boi),
];

/// Kredki do wyboru.
pub const KREDKI: [u32; 6] = [0x33363D, 0xE5484D, 0xF29B2E, 0x3E9B4F, 0x2F7DD1, 0x9152C7];

#[derive(Clone, Debug, PartialEq)]
pub struct Kreska {
    pub p: Vec<P>,
    pub kolor: u32,
}

// ---------- Zgadywanie ----------
/// Tyle punktów zostaje z całego rysunku.
const N: usize = 48;
/// Punkt chmury: położenie i kierunek kreski jako cosinus i sinus.
type Q = (f32, f32, f32, f32);
type Chmura = [Q; N];

fn dlugosc(p: &[P]) -> f32 {
    p.windows(2).map(|w| odl(w[0], w[1])).sum()
}
fn odl(a: P, b: P) -> f32 {
    (a.0 - b.0).hypot(a.1 - b.1)
}
/// Co tyle samo drogi, razem z kierunkiem; kropka daje jeden punkt.
fn rowno(p: &[P], co: f32, mut dodaj: impl FnMut(P, f32)) {
    let kat = |a: P, b: P| (b.1 - a.1).atan2(b.0 - a.0);
    let mut zostalo = co / 2.0;
    if dlugosc(p) < co / 2.0 {
        return dodaj(p[0], 0.0);
    }
    for w in p.windows(2) {
        let d = odl(w[0], w[1]);
        let mut t = zostalo;
        while t <= d {
            dodaj(lerp_p(w[0], w[1], t / d), kat(w[0], w[1]));
            t += co;
        }
        zostalo = t - d;
    }
}
fn chmura<'a>(kreski: impl Iterator<Item = &'a [P]> + Clone) -> Option<Chmura> {
    let razem: f32 = kreski.clone().map(dlugosc).sum();
    if razem < 1.0 {
        return None;
    }
    let mut v: Vec<Q> = vec![];
    // Krótkie kreski (oczy, guziki) też się liczą, więc każda daje choć jeden punkt.
    for k in kreski {
        rowno(k, razem / N as f32, |p, kat| v.push((p.0, p.1, kat.cos(), kat.sin())));
    }
    let n = v.len();
    let mut c: Chmura = std::array::from_fn(|i| v[i * n / N]);
    let (x0, x1) = c.iter().fold((f32::MAX, f32::MIN), |a, q| (a.0.min(q.0), a.1.max(q.0)));
    let (y0, y1) = c.iter().fold((f32::MAX, f32::MIN), |a, q| (a.0.min(q.1), a.1.max(q.1)));
    let bok = (x1 - x0).max(y1 - y0).max(1.0);
    // Środek ramki, a nie środek ciężkości: ten drugi ucieka przy zamalowanym fragmencie.
    let s = ((x0 + x1) / 2.0, (y0 + y1) / 2.0);
    for q in &mut c {
        (q.0, q.1) = ((q.0 - s.0) / bok, (q.1 - s.1) / bok);
    }
    Some(c)
}
/// Jak daleko punktom `a` do najbliższych w `b` i na odwrót; kierunek liczy się trochę mniej niż miejsce.
fn roznica(a: &Chmura, b: &Chmura) -> f32 {
    let d = |p: &Q, q: &Q| {
        // Sinus kąta między kreskami; zwrot się nie liczy, bo nie wiadomo, z której strony ktoś zaczął.
        let k = p.3 * q.2 - p.2 * q.3;
        (p.0 - q.0).powi(2) + (p.1 - q.1).powi(2) + 0.05 * k * k
    };
    let strona = |a: &Chmura, b: &Chmura| a.iter().map(|p| b.iter().map(|q| d(p, q)).fold(f32::MAX, f32::min).sqrt()).sum::<f32>();
    (strona(a, b) + strona(b, a)) / (2 * N) as f32
}

/// Które z tych kształtów mają wśród reszty podobny do siebie, niezależnie od wielkości.
pub fn podobne(v: &[&[P]], prog: f32) -> Vec<bool> {
    let c: Vec<_> = v.iter().map(|k| chmura(std::iter::once(*k))).collect();
    (0..c.len()).map(|i| (0..c.len()).any(|j| i != j && c[i].as_ref().zip(c[j].as_ref()).is_some_and(|(a, b)| roznica(a, b) < prog))).collect()
}
/// Wiersz pliku: `nazwa x,y x,y … | x,y …`.
pub fn wczytaj_wiersz(l: &str) -> Option<(usize, Vec<Vec<P>>)> {
    let (n, r) = l.trim().split_once(char::is_whitespace)?;
    let nr = RZECZY.iter().position(|r| r.0 == n)?;
    let kreski: Option<Vec<Vec<P>>> = r.split('|').map(|k| k.split_whitespace().map(|q| q.split_once(',').and_then(|(x, y)| Some((x.parse().ok().filter(|v: &f32| v.is_finite())?, y.parse().ok().filter(|v: &f32| v.is_finite())?)))).collect::<Option<Vec<P>>>().filter(|k| !k.is_empty())).collect();
    Some((nr, kreski?))
}
pub fn zapisz_wiersz(nr: usize, kreski: &[Kreska]) -> String {
    let k: Vec<String> = kreski.iter().map(|k| k.p.iter().map(|p| format!("{:.0},{:.0}", p.0, p.1)).collect::<Vec<_>>().join(" ")).collect();
    format!("{} {}", RZECZY[nr].0, k.join(" | "))
}
/// Wzorce i numer, od którego zaczynają się te, których ktoś nauczył sam.
pub struct Wzorce(Vec<(usize, Chmura)>, usize);
impl Wzorce {
    pub fn wczytaj(tekst: &str) -> Self {
        let mut w = Wzorce(vec![], 0);
        w.doczytaj(tekst);
        w.1 = w.0.len();
        w
    }
    /// Dokłada to, czego ktoś nauczył sam.
    pub fn doczytaj(&mut self, tekst: &str) {
        for (nr, k) in tekst.lines().filter_map(wczytaj_wiersz) {
            self.dopisz(nr, k.iter().map(|k| k.as_slice()));
        }
    }
    /// Najbliższy z nauczonych, jeśli w ogóle pasuje.
    fn nauczony(&self, c: &Chmura) -> Option<(usize, f32)> {
        self.0[self.1..].iter().map(|(n, w)| (*n, roznica(c, w))).filter(|n| n.1 < PROG).min_by(|a, b| a.1.total_cmp(&b.1))
    }
    pub fn dodaj(&mut self, nr: usize, kreski: &[Kreska]) {
        self.dopisz(nr, kreski.iter().map(|k| k.p.as_slice()));
    }
    /// Także przechylony w obie strony, bo mało kto rysuje prosto.
    fn dopisz<'a>(&mut self, nr: usize, kreski: impl Iterator<Item = &'a [P]>) {
        let kreski: Vec<&[P]> = kreski.collect();
        for kat in [-10f32, 0.0, 10.0] {
            let (sn, cs) = kat.to_radians().sin_cos();
            let k: Vec<Vec<P>> = kreski.iter().map(|k| k.iter().map(|p| (p.0 * cs - p.1 * sn, p.0 * sn + p.1 * cs)).collect()).collect();
            self.0.extend(chmura(k.iter().map(|k| k.as_slice())).map(|c| (nr, c)));
        }
    }
    /// Najlepsze trafienie dla każdej rzeczy, od najbliższego.
    fn ranking(&self, c: &Chmura) -> Vec<(usize, f32)> {
        let mut naj = [f32::MAX; RZECZY.len()];
        for (n, w) in &self.0 {
            naj[*n] = naj[*n].min(roznica(c, w));
        }
        let mut v: Vec<_> = naj.into_iter().enumerate().filter(|n| n.1 < f32::MAX).collect();
        v.sort_by(|a, b| a.1.total_cmp(&b.1));
        v
    }
}
/// Rysunki z programu; to, czego użytkownik nauczył sam, dochodzi w `Silnik`.
pub static WBUDOWANE: LazyLock<&str> = LazyLock::new(|| include_str!("../dane/rysunki.txt"));
/// Dalej niż tyle od każdego wzorca to już „nie wiem”.
const PROG: f32 = 0.108;

/// Co to jest i jak daleko do wzorca; `None`, gdy nic nie pasuje.
pub fn zgadnij(w: &Wzorce, kreski: &[Kreska]) -> (Option<usize>, f32) {
    // Prosta kreska w dowolnym kierunku to coś, na co się wskakuje, a nie strzałka bez grotu.
    if let [k] = kreski
        && odl(k.p[0], *k.p.last().unwrap()) > 0.93 * dlugosc(&k.p)
    {
        return (RZECZY.iter().position(|r| r.0 == "podest"), 0.0);
    }
    let Some(c) = chmura(kreski.iter().map(|k| k.p.as_slice())) else { return (None, 1.0) };
    match w.ranking(&c).first() {
        Some(&(n, d)) => ((d < PROG).then_some(n), d),
        None => (None, 1.0),
    }
}

/// Dzieli kreski na osobne rysunki: razem trzyma to, co się styka, prawie styka albo leży jedno w drugim.
fn grupy(kreski: &[Kreska], luz: f32) -> Vec<Vec<usize>> {
    let ramki: Vec<_> = kreski.iter().map(|k| ramka(std::slice::from_ref(k))).collect();
    let mut gr: Vec<usize> = (0..kreski.len()).collect();
    for i in 0..kreski.len() {
        for j in 0..i {
            let (a, b) = (ramki[i], ramki[j]);
            let w_srodku = |a: (P, P), b: (P, P)| a.0.0 >= b.0.0 && a.0.1 >= b.0.1 && a.1.0 <= b.1.0 && a.1.1 <= b.1.1;
            let daleko = a.0.0 - b.1.0 > luz || b.0.0 - a.1.0 > luz || a.0.1 - b.1.1 > luz || b.0.1 - a.1.1 > luz;
            let blisko = || kreski[i].p.iter().step_by(2).any(|p| kreski[j].p.iter().any(|q| odl(*p, *q) < luz));
            if gr[i] != gr[j] && !daleko && (w_srodku(a, b) || w_srodku(b, a) || blisko()) {
                let (z, na) = (gr[i], gr[j]);
                gr.iter_mut().filter(|g| **g == z).for_each(|g| *g = na);
            }
        }
    }
    let mut nr: Vec<usize> = gr.clone();
    nr.sort();
    nr.dedup();
    nr.iter().map(|n| (0..kreski.len()).filter(|i| gr[*i] == *n).collect()).collect()
}
/// Kreski ułożone jak pismo: kawałki podobnej wysokości jeden za drugim, razem z kropkami i ogonkami. `przerwa` to najdalszy odstęp
/// między nimi jako część wysokości.
pub fn rzadki(kreski: &[Kreska], dpi: f32, przerwa: f32) -> Vec<Vec<usize>> {
    let litery = grupy(kreski, 4.0 * dpi);
    let ramki: Vec<_> = litery.iter().map(|g| g.iter().map(|i| ramka(std::slice::from_ref(&kreski[*i]))).reduce(|(a, b), (c, d)| ((a.0.min(c.0), a.1.min(c.1)), (b.0.max(d.0), b.1.max(d.1)))).unwrap()).collect();
    let mut gr: Vec<usize> = (0..litery.len()).collect();
    for i in 0..litery.len() {
        for j in 0..i {
            let wys = |n: usize| ramki[n].1.1 - ramki[n].0.1;
            let (m, d) = if wys(i) < wys(j) { (i, j) } else { (j, i) };
            let ((ma, mb), (da, db), h) = (ramki[m], ramki[d], wys(d));
            let odstep = (ma.0 - db.0).max(da.0 - mb.0);
            let obok = mb.1.min(db.1) - ma.1.max(da.1) > 0.5 * wys(m) && h < 2.2 * wys(m) && odstep < przerwa * h;
            let (x, y) = ((ma.0 + mb.0) / 2.0, (ma.1 + mb.1) / 2.0);
            let kropka = wys(m) < 0.5 * h && mb.0 - ma.0 < 0.9 * h && x > da.0 - 0.3 * h && x < db.0 + 0.3 * h && y > da.1 - 0.5 * h && y < db.1 + 0.5 * h;
            if gr[i] != gr[j] && (obok || kropka) {
                let (z, na) = (gr[i], gr[j]);
                gr.iter_mut().filter(|g| **g == z).for_each(|g| *g = na);
            }
        }
    }
    let mut nr = gr.clone();
    nr.sort();
    nr.dedup();
    nr.iter().filter_map(|n| {
        let czesci: Vec<usize> = (0..litery.len()).filter(|i| gr[*i] == *n).collect();
        let v: Vec<usize> = czesci.iter().flat_map(|i| litery[*i].clone()).collect();
        // Litery stoją obok siebie, a nie jedna w drugiej: pręty klatki czytają się jak „111”.
        let w_innej = |m: usize| czesci.iter().any(|d| {
            let ((ma, mb), (da, db)) = (ramki[m], ramki[*d]);
            let (x, y, ile) = ((ma.0 + mb.0) / 2.0, (ma.1 + mb.1) / 2.0, (mb.1 - ma.1) / (db.1 - da.1).max(1.0));
            m != *d && ile > 0.7 && ile < 1.25 && y > da.1 && y < db.1 && (x - da.0) / (db.0 - da.0).max(1.0) > 0.25 && (db.0 - x) / (db.0 - da.0).max(1.0) > 0.25
        });
        (!czesci.iter().any(|m| w_innej(*m))).then_some(v)
    }).collect()
}
/// Czy to, co Windows odczytał z kresek, jest słowem. Z rysunków wychodzą mu najwyżej dwa znaki, więc krótsze tylko z listy.
pub fn czy_slowo(t: &str) -> bool {
    let (litery, znaki) = (t.chars().filter(|c| c.is_alphanumeric()).count(), t.chars().filter(|c| !c.is_whitespace()).count());
    // Płotki w rzędzie Windows czyta jako „lIl1”.
    let kreski = t.chars().all(|c| "lI1i|!. ".contains(c));
    // „AAAA”, „XXX” i „mmmm” to raczej namiociki, krzyżaki i płotki.
    let mut znaki_slowa = t.chars().filter(|c| c.is_alphanumeric()).flat_map(char::to_lowercase);
    let jedna = litery >= 3 && znaki_slowa.next().is_some_and(|p| !"oz".contains(p) && znaki_slowa.all(|c| c == p));
    // „#” to drabinka.
    !kreski && !jedna && !t.contains('#') && litery >= 3 && litery * 10 >= znaki * 7 || ["ok", "gg", "no", "hi", "xd", "yo", "ja", "ty", "my"].contains(&t.trim().to_lowercase().as_str())
}
/// Zamalowane kółko: kreska obok kreski, więc widać plamę, a nie wzór, i nic nie wystaje poza koło.
fn kulka(kreski: &[Kreska], dpi: f32) -> bool {
    let (a, b) = ramka(kreski);
    let (w, h) = (b.0 - a.0, b.1 - a.1);
    let (sx, sy) = ((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0);
    let wystaje = |p: &P| ((p.0 - sx) / w * 2.0).hypot((p.1 - sy) / h * 2.0) > 1.18;
    let (ile, poza) = kreski.iter().flat_map(|k| &k.p).fold((0, 0), |(i, n), p| (i + 1, n + wystaje(p) as usize));
    let tusz = kreski.iter().map(|k| dlugosc(&k.p)).sum::<f32>();
    // Większe musi być naprawdę okrągłe, bo serce, gwiazda i domek też bywają zamalowane.
    let mut zasieg = [0.0f32; 16];
    let odcinki = kreski.iter().flat_map(|k| k.p.windows(2)).flat_map(|o| (0..=8).map(|i| lerp_p(o[0], o[1], i as f32 / 8.0)));
    for p in odcinki {
        let (x, y) = ((p.0 - sx) / w * 2.0, (p.1 - sy) / h * 2.0);
        let k = (y.atan2(x) / std::f32::consts::TAU * 16.0).rem_euclid(16.0) as usize % 16;
        zasieg[k] = zasieg[k].max(x.hypot(y));
    }
    let okragle = w.max(h) <= 26.0 * dpi || zasieg.iter().filter(|z| **z < 0.75).count() <= 1;
    okragle && w.min(h) > 5.0 * dpi && w.max(h) < 1.4 * w.min(h) && w * h * 0.785 < 5.5 * dpi * tusz && poza * 12 <= ile
}
/// Co to jest, razem z zamalowaną kulką; to, czego ktoś nauczył sam, ma pierwszeństwo.
pub fn co_to(w: &Wzorce, v: &[Kreska], dpi: f32) -> (Option<usize>, f32) {
    let z = zgadnij(w, v);
    // Domek albo buźka podobne do wzorca jak dwie krople wody nie stają się piłką. Kulka malowana w kółko wygląda jak spirala.
    let pewne = z.0.is_some_and(|n| RZECZY[n].0 != "spirala") && z.1 < 0.7 * PROG;
    if pewne || !kulka(v, dpi) {
        return z;
    }
    match chmura(v.iter().map(|k| k.p.as_slice())).and_then(|c| w.nauczony(&c)) {
        Some((n, d)) => (Some(n), d),
        None => (RZECZY.iter().position(|r| r.0 == "pilka"), z.1),
    }
}
/// Gotowe rysunki z tego, co powstało na kartce: osobno domek, osobno słońce nad nim.
pub fn podziel(w: &Wzorce, kreski: &[Kreska], dpi: f32) -> Vec<(Vec<Kreska>, Option<usize>)> {
    // Przypadkowe kliknięcie albo drgnięcie ręki to nie rysunek, ale mała zamalowana kulka już tak: liczy się, ile kreski w nią poszło.
    let znaczace = |v: &[Kreska]| {
        let (a, b) = ramka(v);
        let duzy = (b.0 - a.0).max(b.1 - a.1);
        // Drgnięcie na ukos jest dłuższe niż wyższe czy szersze, a to dalej jedna kreska.
        let prosto = 1.6 * (b.0 - a.0).hypot(b.1 - a.1);
        duzy > 26.0 * dpi || duzy > 6.0 * dpi && v.iter().map(|k| dlugosc(&k.p)).sum::<f32>() > prosto.max(26.0 * dpi)
    };
    let wybierz = |ii: &[usize]| ii.iter().map(|i| kreski[*i].clone()).collect::<Vec<_>>();
    let czesci: Vec<_> = grupy(kreski, 26.0 * dpi).iter().map(|g| wybierz(g)).filter(|v| znaczace(v)).map(|v| (co_to(w, &v, dpi), v)).collect();
    if czesci.len() > 1 {
        // Buźka bez obrysu albo promienie dalej od słońca: całość mówi więcej niż kawałki.
        let (co, d) = zgadnij(w, kreski);
        let srednio = czesci.iter().map(|c| c.0.1).sum::<f32>() / czesci.len() as f32;
        if co.is_some() && d < srednio * 0.8 {
            return vec![(kreski.to_vec(), co)];
        }
    }
    czesci.into_iter().map(|((co, _), v)| (v, co)).collect()
}
/// Mała resztka po gumce nie przepada, gdy ktoś dorysuje coś obok: ta w środku rysunku należy do niego, reszta zostaje osobno,
/// bo daleki skrawek rozciągnąłby domek na pół ekranu.
pub fn oddaj_resztki(gotowe: &mut Vec<(Vec<Kreska>, Option<usize>)>, kreski: &[Kreska], stare: &[Kreska]) {
    let ma = |v: &[Kreska], k: &Kreska| v.iter().any(|q| q.p == k.p);
    let mut osobno = vec![];
    for k in stare.iter().filter(|k| ma(kreski, k)) {
        if gotowe.iter().any(|g| ma(&g.0, k)) {
            continue;
        }
        let w_ramce = |v: &[Kreska]| {
            let (a, b) = ramka(v);
            k.p.iter().all(|p| p.0 >= a.0 && p.0 <= b.0 && p.1 >= a.1 && p.1 <= b.1)
        };
        match gotowe.iter_mut().find(|g| w_ramce(&g.0)) {
            Some(g) => g.0.push(k.clone()),
            None => osobno.push(k.clone()),
        }
    }
    if !osobno.is_empty() {
        gotowe.push((osobno, None));
    }
}
pub fn ramka(kreski: &[Kreska]) -> (P, P) {
    kreski.iter().flat_map(|k| &k.p).fold(((f32::MAX, f32::MAX), (f32::MIN, f32::MIN)), |(a, b), p| ((a.0.min(p.0), a.1.min(p.1)), (b.0.max(p.0), b.1.max(p.1))))
}

// ---------- Wygląd ----------
/// Punkt z myszy dochodzi do kreski dopiero, gdy coś wnosi.
pub fn dopisz(k: &mut Vec<P>, p: P, dpi: f32) -> bool {
    let nowy = k.last().is_none_or(|o| odl(*o, p) >= 2.5 * dpi);
    if nowy {
        k.push(p);
    }
    nowy
}
/// Gładka linia przez środki odcinków: drżenie ręki znika, kształt zostaje.
fn gladka(p: &[P]) -> Option<Path> {
    let mut b = PathBuilder::new();
    let (a, z) = (*p.first()?, *p.last()?);
    b.move_to(a.0, a.1);
    for w in p.windows(2).skip(1) {
        let s = lerp_p(w[0], w[1], 0.5);
        b.quad_to(w[0].0, w[0].1, s.0, s.1);
    }
    // Kropka to linia zerowej długości z okrągłymi końcami.
    b.line_to(z.0 + 0.01, z.1);
    b.finish()
}
/// Ta sama gładka linia jako gęste punkty; gdy już są gęste, zostają bez zmian.
fn gesto(p: &[P]) -> Vec<P> {
    if p.windows(2).all(|w| odl(w[0], w[1]) <= 12.0) {
        return p.to_vec();
    }
    let (mut v, mut od) = (vec![p[0]], p[0]);
    let mut luk = |a: P, b: P, c: P| {
        let n = ((odl(a, b) + odl(b, c)) / 6.0).ceil().max(1.0) as usize;
        v.extend((1..=n).map(|i| { let t = i as f32 / n as f32; lerp_p(lerp_p(a, b, t), lerp_p(b, c, t), t) }));
    };
    for w in p.windows(2).skip(1) {
        let s = lerp_p(w[0], w[1], 0.5);
        luk(od, w[0], s);
        od = s;
    }
    let z = p[p.len() - 1];
    luk(od, lerp_p(od, z, 0.5), z);
    v
}
fn obrot_p(p: P, stopnie: f32) -> P {
    let (s, c) = stopnie.to_radians().sin_cos();
    (p.0 * c - p.1 * s, p.0 * s + p.1 * c)
}
/// Kredka: biała obwódka jak u zwierzaka, kolor i jaśniejsze, przerywane smugi wosku.
pub fn kredka<'a>(pm: &mut Pixmap, kreski: impl Iterator<Item = (&'a [P], u32)>, t: Transform, grub: f32, wariant: u32) {
    let gotowe: Vec<(Path, u32)> = kreski
        .filter_map(|(k, kolor)| {
            // Każdy wariant faluje trochę inaczej: pokazywane po kolei dają żywą kreskę.
            let w = wariant as f32;
            let a = if wariant == 0 { 0.0 } else { 0.13 * grub };
            let p: Vec<P> = k.iter().enumerate().map(|(i, p)| (p.0 + a * (i as f32 * 0.83 + w * 2.1).sin(), p.1 + a * (i as f32 * 0.71 + w * 3.7).cos())).collect();
            Some((gladka(&p)?, kolor))
        })
        .collect();
    let mut linia = |s: &Path, grub: f32, k: u32| {
        let paint = Paint { shader: Shader::SolidColor(kolor(k, 1.0)), anti_alias: true, ..Default::default() };
        pm.stroke_path(s, &paint, &Stroke { width: grub, line_cap: LineCap::Round, line_join: LineJoin::Round, ..Default::default() }, t, None);
    };
    for (s, _) in &gotowe {
        linia(s, grub * 1.62, 0xFFFFFF);
    }
    for (s, k) in &gotowe {
        linia(s, grub, *k);
    }
}

#[derive(Clone)]
pub struct Rysunek {
    pub id: u32,
    /// Punkty względem środka, w pikselach.
    pub kreski: Vec<Kreska>,
    pub x: f32,
    pub y: f32,
    /// Połowa szerokości i wysokości.
    pub pol: P,
    pub co: Option<usize>,
    /// Odczytane słowo, gdy to pismo, a nie rysunek.
    pub napis: Option<String>,
    /// Ktoś sam powiedział, co to jest.
    pub nazwany: bool,
    /// Zwierzak wszedł tu sam, więc jest u siebie, a nie w więzieniu.
    pub swoj: bool,
    pub obrot: f32,
    /// Gaśnie przy znikaniu.
    pub krycie: f32,
    pub znika: bool,
    /// Wygryzione kółka: środek i promień względem środka rysunku.
    pub gryzy: Vec<(P, f32)>,
    /// Ile sekund jeszcze faluje.
    pub zywy: f32,
    pub wiek: f32,
    /// Zwierzak już się nim bawił.
    pub ogladany: bool,
    /// Rozbity młotkiem: miejsce uderzenia względem środka i sekundy od niego.
    pub rozpad: Option<(P, f32)>,
    /// Rośnie, gdy gumka coś zmieni; po tym okno wie, że trzeba narysować od nowa.
    pub zmiana: u32,
    pub zmiana_sprawdzona: u32,
}
/// Taka część wysokości rysunku to najniższy dach.
const DACH: f32 = 0.14;
/// Ile sekund lecą kawałki rozbitego rysunku i jak daleko.
pub const ROZPAD: f32 = 0.9;
const ROZRZUT: f32 = 190.0;
impl Rysunek {
    pub fn nowy(id: u32, mut kreski: Vec<Kreska>, co: Option<usize>) -> Self {
        let (a, b) = ramka(&kreski);
        let (x, y) = ((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0);
        kreski.iter_mut().flat_map(|k| &mut k.p).for_each(|p| *p = (p.0 - x, p.1 - y));
        Rysunek { id, kreski, x, y, pol: ((b.0 - a.0) / 2.0, (b.1 - a.1) / 2.0), co, napis: None, nazwany: false, swoj: false, obrot: 0.0, krycie: 1.0, znika: false, gryzy: vec![], zywy: 4.0, wiek: 0.0, ogladany: false, rozpad: None, zmiana: 0, zmiana_sprawdzona: 0 }
    }
    /// Rysunek, na którym da się stanąć i przez który nie da się przejść.
    pub fn stoi(&self) -> bool {
        !self.znika && self.rozpad.is_none() && !self.kreski.is_empty()
    }
    /// Kreski w pikselach ekranu.
    pub fn na_ekranie(&self) -> Vec<Kreska> {
        let mut v = if self.gryzy.is_empty() { self.kreski.clone() } else { self.kreski.iter().flat_map(|k| self.niezjedzone(k)).collect() };
        v.iter_mut().flat_map(|k| &mut k.p).for_each(|p| *p = (p.0 + self.x, p.1 + self.y));
        v
    }
    pub fn odleglosc(&self, p: P) -> f32 {
        let (q, mut d) = ((p.0 - self.x, p.1 - self.y), f32::MAX);
        for k in &self.kreski {
            rowno(&k.p, 4.0, |p, _| d = d.min(odl(p, q)));
        }
        d
    }
    /// Gumka przejechała od `a` do `b`; true, gdy coś starła.
    pub fn wymaz(&mut self, a: P, b: P, r: f32) -> bool {
        // Auto w czasie jazdy i tocząca się piłka są przechylone.
        let do_rysunku = |p: P| obrot_p((p.0 - self.x, p.1 - self.y), -self.obrot);
        let (a, b) = (do_rysunku(a), do_rysunku(b));
        let l = odl(a, b).max(0.01).powi(2);
        let starty = |p: P| {
            let k = (((p.0 - a.0) * (b.0 - a.0) + (p.1 - a.1) * (b.1 - a.1)) / l).clamp(0.0, 1.0);
            odl(p, lerp_p(a, b, k)) < r
        };
        if a.0.min(b.0) - r > self.pol.0 || a.0.max(b.0) + r < -self.pol.0 || a.1.min(b.1) - r > self.pol.1 || a.1.max(b.1) + r < -self.pol.1 {
            return false;
        }
        let blisko = |p: P, q: P| p.0.min(q.0) < a.0.max(b.0) + r && p.0.max(q.0) > a.0.min(b.0) - r && p.1.min(q.1) < a.1.max(b.1) + r && p.1.max(q.1) > a.1.min(b.1) - r;
        let mut zmienione = false;
        self.kreski = std::mem::take(&mut self.kreski).into_iter().flat_map(|k| {
            // Tnie to, co widać, czyli gładką linię, a nie łamaną między rzadkimi punktami.
            let p = gesto(&k.p);
            // Punkty poza gumką zostają co do jednego, więc kreska nie skraca się tam, gdzie nikt jej nie ściera.
            let (mut v, mut teraz, mut starta) = (vec![], vec![], starty(p[0]));
            if !starta {
                teraz.push(p[0]);
            }
            let mut dotknieta = starta;
            for w in p.windows(2) {
                let n = if blisko(w[0], w[1]) { odl(w[0], w[1]).ceil().max(1.0) as usize } else { 1 };
                let mut p = w[0];
                for i in 1..=n {
                    let q = if i == n { w[1] } else { lerp_p(w[0], w[1], i as f32 / n as f32) };
                    match (std::mem::replace(&mut starta, starty(q)), starta) {
                        (false, true) => {
                            dotknieta = true;
                            teraz.push(p);
                            v.push(std::mem::take(&mut teraz));
                        }
                        (true, false) => teraz.push(q),
                        (false, false) if i == n => teraz.push(q),
                        _ => {}
                    }
                    p = q;
                }
            }
            if !dotknieta {
                return vec![k];
            }
            zmienione = true;
            v.push(teraz);
            // Po okruszkach zostałyby same kropki.
            v.into_iter().filter(|p| dlugosc(p) > 4.0).map(|p| Kreska { p, kolor: k.kolor }).collect()
        }).collect();
        self.zmiana += zmienione as u32;
        zmienione
    }
    /// Po gumce środek i rozmiar są inne.
    pub fn przelicz(&mut self) {
        self.wysrodkuj();
        self.zmiana += 1;
    }
    /// Odjechana piłka zostaje przechylona: od teraz to zwykły rysunek, który da się zetrzeć i dorysować.
    pub fn utrwal_obrot(&mut self) {
        let kat = std::mem::take(&mut self.obrot);
        if kat != 0.0 {
            self.kreski.iter_mut().flat_map(|k| &mut k.p).chain(self.gryzy.iter_mut().map(|g| &mut g.0)).for_each(|p| *p = obrot_p(*p, kat));
            self.wysrodkuj();
        }
    }
    fn wysrodkuj(&mut self) {
        if self.kreski.is_empty() {
            return;
        }
        let (a, b) = ramka(&self.kreski);
        let s = ((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0);
        self.kreski.iter_mut().flat_map(|k| &mut k.p).for_each(|p| *p = (p.0 - s.0, p.1 - s.1));
        self.gryzy.iter_mut().for_each(|g| g.0 = (g.0.0 - s.0, g.0.1 - s.1));
        let s = obrot_p(s, self.obrot);
        (self.x, self.y, self.pol) = (self.x + s.0, self.y + s.1, ((b.0 - a.0) / 2.0, (b.1 - a.1) / 2.0));
    }
    /// Kawałki kresek w chwili `t` po uderzeniu w `ud`: odskakują od młotka, kręcą się i spadają.
    fn kawalki(&self, ud: P, t: f32) -> Vec<Kreska> {
        let mut v = vec![];
        for k in &self.kreski {
            let mut p = vec![];
            rowno(&k.p, 3.0, |q, _| p.push(q));
            for c in p.chunks(12).filter(|c| c.len() > 1) {
                // Los zależy tylko od numeru kawałka, więc w każdej klatce leci tak samo.
                let los = |n: u32| (((v.len() as u32 + 1) * 7919 + n * 104729) % 1000) as f32 / 1000.0;
                let s = c[c.len() / 2];
                let l = odl(s, ud).max(1.0);
                let sila = (40.0 + 130.0 * los(1)) * (1.0 + 60.0 / l).min(1.8);
                let d = ((s.0 - ud.0) / l * sila * t, (s.1 - ud.1) / l * sila * t - 130.0 * los(2) * t + 330.0 * t * t);
                let (sn, cs) = ((los(3) - 0.5) * 11.0 * t).sin_cos();
                let obroc = |q: &P| (s.0 + d.0 + (q.0 - s.0) * cs - (q.1 - s.1) * sn, s.1 + d.1 + (q.0 - s.0) * sn + (q.1 - s.1) * cs);
                v.push(Kreska { p: c.iter().map(obroc).collect(), kolor: k.kolor });
            }
        }
        v
    }
    pub fn robi(&self) -> Option<Robi> {
        if self.napis.is_some() { Some(Podziwia) } else { self.co.map(|c| RZECZY[c].2) }
    }
    /// Zwierzak w środku jest u siebie, a nie w więzieniu: sam tu wszedł, ktoś powiedział, że to domek, albo widać dach.
    pub fn u_siebie(&self) -> bool {
        matches!(self.robi(), Some(Wchodzi | Jedzie)) && (self.swoj || self.nazwany || self.ma_dach() && self.co.is_some_and(|c| RZECZY[c].0 != "pudelko"))
    }
    /// Środek góry wystaje ponad oba boki: domek i auto, a nie pudełko ani klatka.
    fn ma_dach(&self) -> bool {
        let (w, h) = self.pol;
        let y = |a: f32, b: f32| self.wierzch(a * w, b * w);
        let (Some(l), Some(p), Some(s)) = (y(-0.96, -0.8), y(0.8, 0.96), y(-0.5, 0.5)) else { return false };
        (l + p) / 2.0 - s > DACH * 2.0 * h
    }
    /// Najwyższy punkt kresek między `a` i `b` (względem środka); na tym da się stanąć.
    pub fn wierzch(&self, a: f32, b: f32) -> Option<f32> {
        let mut y = f32::MAX;
        for k in &self.kreski {
            rowno(&k.p, 3.0, |p, _| if p.0 >= a && p.0 <= b { y = y.min(p.1) });
        }
        (y < f32::MAX).then_some(y)
    }
    /// Na jakiej wysokości ekranu da się stanąć na tym rysunku w punkcie `x`, nie wyżej niż `od`. Bok pionowej kreski to nie półka: nad
    /// półką musi być `luz`.
    pub fn polka(&self, x: f32, pol: f32, od: f32, luz: f32) -> Option<f32> {
        if (x - self.x).abs() > self.pol.0 + pol || self.y + self.pol.1 < od {
            return None;
        }
        let mut y = vec![];
        for k in &self.kreski {
            rowno(&k.p, 3.0, |p, _| if (p.0 + self.x - x).abs() <= pol { y.push(p.1 + self.y) });
        }
        y.sort_by(f32::total_cmp);
        let nad = |i: usize| i == 0 || y[i] - y[i - 1] > luz;
        (0..y.len()).find(|i| y[*i] >= od && nad(*i)).map(|i| y[i])
    }
    /// Najwyższy punkt kresek między `a` i `b`, względem środka.
    pub fn szczyt(&self, a: f32, b: f32) -> Option<P> {
        let mut w: Option<P> = None;
        for k in &self.kreski {
            rowno(&k.p, 3.0, |p, _| if p.0 >= a && p.0 <= b && w.is_none_or(|w| p.1 < w.1) { w = Some(p) });
        }
        w
    }
    /// Kreski dotykające ciała na drodze z `od` w kierunku `k`: po ilu pikselach pierwszy raz i kiedy już żadna. Ciało to pas o połowie
    /// szerokości `pol`, od `wys.0` do `wys.1` nad łapkami. To, co dotyka go od tyłu, nie przeszkadza w odejściu.
    pub fn zamiata(&self, od: P, k: P, dal: f32, pol: f32, wys: P) -> Option<P> {
        let o = (od.0 - self.x, od.1 - self.y);
        let kon = (o.0 + k.0 * dal, o.1 + k.1 * dal);
        if o.0.min(kon.0) - pol > self.pol.0 || o.0.max(kon.0) + pol < -self.pol.0 || o.1.min(kon.1) - wys.1 > self.pol.1 || o.1.max(kon.1) - wys.0 < -self.pol.1 {
            return None;
        }
        // Kiedy współrzędna punktu, która teraz wynosi `q`, mieści się między `a` i `b`.
        let kiedy = |q: f32, k: f32, a: f32, b: f32| match k.abs() < 1e-4 {
            true if q >= a && q <= b => (f32::MIN, f32::MAX),
            true => (f32::MAX, f32::MIN),
            _ => (((q - a) / k).min((q - b) / k), ((q - a) / k).max((q - b) / k)),
        };
        let mut w: Option<P> = None;
        for kr in &self.kreski {
            rowno(&kr.p, 4.0, |p, _| {
                let q = (p.0 - o.0, p.1 - o.1);
                let (x, y) = (kiedy(q.0, k.0, -pol, pol), kiedy(q.1, k.1, -wys.1, -wys.0));
                let (a, b) = (x.0.max(y.0), x.1.min(y.1));
                let przed = q.0 * k.0 + (q.1 + (wys.0 + wys.1) / 2.0) * k.1 > 0.0;
                if a <= b && b > 0.0 && a <= dal && (a > 0.5 || przed) {
                    w = Some(w.map_or((a.max(0.0), b), |w| (w.0.min(a.max(0.0)), w.1.max(b))));
                }
            });
        }
        w
    }
    /// W ilu pikselach od `od` w kierunku `k` leżą przecięcia z kreskami, nie dalej niż `dal`.
    #[cfg(test)]
    pub fn przeciecia(&self, od: P, k: P, dal: f32, mut jest: impl FnMut(f32)) {
        let o = (od.0 - self.x, od.1 - self.y);
        let kon = (o.0 + k.0 * dal, o.1 + k.1 * dal);
        if o.0.min(kon.0) > self.pol.0 + 2.0 || o.0.max(kon.0) < -self.pol.0 - 2.0 || o.1.min(kon.1) > self.pol.1 + 2.0 || o.1.max(kon.1) < -self.pol.1 - 2.0 {
            return;
        }
        for kr in &self.kreski {
            for w in kr.p.windows(2) {
                let e = (w[1].0 - w[0].0, w[1].1 - w[0].1);
                let m = k.0 * e.1 - k.1 * e.0;
                if m.abs() < 1e-6 {
                    continue;
                }
                let q = (w[0].0 - o.0, w[0].1 - o.1);
                let (t, u) = ((q.0 * e.1 - q.1 * e.0) / m, (q.0 * k.1 - q.1 * k.0) / m);
                if (0.0..=dal).contains(&t) && (0.0..=1.0).contains(&u) {
                    jest(t);
                }
            }
        }
    }
    /// W którą stronę pokazuje strzałka: grot jest szerszy niż trzonek.
    pub fn strona_strzalki(&self) -> P {
        let poziomo = self.pol.0 >= self.pol.1;
        let os = |p: P| if poziomo { p } else { (p.1, p.0) };
        let pol = os(self.pol).0.max(1.0);
        let mut szer = [(f32::MAX, f32::MIN); 2];
        for k in &self.kreski {
            rowno(&k.p, 3.0, |p, _| {
                let (u, v) = os(p);
                if u.abs() > pol * 0.35 {
                    let s = &mut szer[(u > 0.0) as usize];
                    *s = (s.0.min(v), s.1.max(v));
                }
            });
        }
        let z = if szer[1].1 - szer[1].0 >= szer[0].1 - szer[0].0 { 1.0 } else { -1.0 };
        if poziomo { (z, 0.0) } else { (0.0, z) }
    }
    /// Który z trzech kształtów falującej kreski widać; 0 = już nie faluje.
    pub fn wariant(&self) -> u32 {
        if self.zywy > 0.0 { 1 + (self.wiek * 6.0) as u32 % 3 } else { 0 }
    }
    /// Klatka i jej lewy górny róg na ekranie.
    pub fn klatka(&self, grub: f32) -> (Pixmap, P) {
        let m = grub * 1.5 + 3.0;
        let r = if self.obrot == 0.0 { self.pol } else { let d = self.pol.0.hypot(self.pol.1); (d, d) };
        let m = if self.rozpad.is_some() { m + ROZRZUT } else { m };
        let (w, h) = ((r.0 + m).ceil(), (r.1 + m).ceil());
        let mut pm = Pixmap::new(w as u32 * 2, h as u32 * 2).unwrap();
        let wariant = self.wariant();
        let t = Transform::from_translate(w, h).pre_rotate(self.obrot);
        if let Some((ud, czas)) = self.rozpad {
            kredka(&mut pm, self.kawalki(ud, czas).iter().map(|k| (k.p.as_slice(), k.kolor)), t, grub, 0);
        } else if self.gryzy.is_empty() {
            kredka(&mut pm, self.kreski.iter().map(|k| (k.p.as_slice(), k.kolor)), t, grub, wariant);
        } else {
            let kawalki: Vec<_> = self.kreski.iter().flat_map(|k| self.niezjedzone(k)).collect();
            kredka(&mut pm, kawalki.iter().map(|k| (k.p.as_slice(), k.kolor)), t, grub, wariant);
        }
        (pm, (self.x - w, self.y - h))
    }
    fn niezjedzone(&self, k: &Kreska) -> Vec<Kreska> {
        let mut v = vec![vec![]];
        rowno(&k.p, 3.0, |p, _| {
            if self.gryzy.iter().any(|g| odl(p, g.0) < g.1) {
                v.push(vec![]);
            } else {
                v.last_mut().unwrap().push(p);
            }
        });
        v.into_iter().filter(|p| p.len() > 1).map(|p| Kreska { p, kolor: k.kolor }).collect()
    }
}

#[cfg(test)]
mod testy {
    use super::*;
    fn kr(p: &[P]) -> Kreska {
        Kreska { p: p.to_vec(), kolor: 0 }
    }
    fn probki(tekst: &str) -> Vec<(String, Vec<Kreska>)> {
        tekst.lines().filter_map(|l| {
            let (n, r) = l.trim().split_once(' ')?;
            let k = r.split('|').map(|k| Kreska { p: k.split_whitespace().map(|q| { let (x, y) = q.split_once(',').unwrap(); (x.parse::<f32>().unwrap() * 2.2, y.parse::<f32>().unwrap() * 2.2) }).collect(), kolor: 0 }).collect();
            Some((n.to_string(), k))
        }).collect()
    }
    /// Po turlaniu rysunek jest obrócony i nadgryziony: gumka trafia tam, gdzie widać, a ślady ugryzień się nie przesuwają.
    /// Zamalowana kulka: zygzak od góry do dołu, zygzak z obrysem albo kółka coraz większe.
    fn zamalowana(d: f32, jak: u8, x: f32) -> Vec<Kreska> {
        let r = d / 2.0;
        let k = |p: Vec<P>| Kreska { p: p.into_iter().map(|p| (p.0 + x, p.1 + 300.0)).collect(), kolor: 0 };
        let obrys = || k((0..=24).map(|i| i as f32 / 24.0 * std::f32::consts::TAU).map(|a| (r * a.cos(), r * a.sin())).collect());
        let ile = (d / 3.0).max(4.0) as i32;
        let zygzak = || k((0..=ile).flat_map(|i| {
            let y = -r + d * i as f32 / ile as f32;
            let w = (r * r - y * y).max(0.0).sqrt();
            if i % 2 == 0 { [(-w, y), (w, y)] } else { [(w, y), (-w, y)] }
        }).collect());
        match jak {
            0 => vec![zygzak()],
            1 => vec![obrys(), zygzak()],
            2 => vec![k((0..=(ile * 12)).map(|i| (i as f32 / 24.0 * std::f32::consts::TAU, r * i as f32 / (ile * 12) as f32)).map(|(a, r)| (r * a.cos(), r * a.sin())).collect())],
            _ => vec![obrys()],
        }
    }
    #[test]
    fn mala_kulka_zostaje_i_jest_pilka() {
        let w = Wzorce::wczytaj(&WBUDOWANE);
        for d in [10.0, 14.0, 20.0, 30.0, 50.0, 90.0] {
            for jak in 0..4 {
                let v = podziel(&w, &zamalowana(d, jak, 300.0), 1.0);
                let co: Vec<_> = v.iter().map(|v| v.1.map(|n| RZECZY[n].0)).collect();
                eprintln!("{d} {jak} {co:?}");
                assert!(d > 40.0 && jak == 3 || co == [Some("pilka")], "{d} {jak}: {co:?}");
            }
        }
        // Zamalowane serce i gwiazda to nie piłka, a nauczone zamalowane jabłko zostaje jabłkiem.
        let zamaluj = |r: &dyn Fn(f32) -> f32| {
            let brzeg: Vec<P> = (0..=60).map(|i| i as f32 / 60.0 * std::f32::consts::TAU).map(|a| (300.0 + r(a) * a.sin(), 300.0 - r(a) * a.cos())).collect();
            let srodek = brzeg.iter().flat_map(|p| [(300.0, 300.0), *p]).collect();
            vec![Kreska { p: brzeg.clone(), kolor: 0 }, Kreska { p: srodek, kolor: 0 }]
        };
        for d in [35.0, 60.0] {
            let gwiazda = zamaluj(&|a| d * if (a * 5.0 / std::f32::consts::TAU).fract().min(1.0 - (a * 5.0 / std::f32::consts::TAU).fract()) < 0.25 { 0.5 } else { 0.22 });
            assert_ne!(co_to(&w, &gwiazda, 1.0).0.map(|n| RZECZY[n].0), Some("pilka"), "gwiazda {d}");
        }
        let mut w = w;
        let jablko = RZECZY.iter().position(|r| r.0 == "jablko").unwrap();
        w.dodaj(jablko, &zamalowana(60.0, 1, 300.0));
        assert_eq!(co_to(&w, &zamalowana(50.0, 1, 100.0), 1.0).0, Some(jablko));
        // Samo kliknięcie i drgnięcie ręki to dalej nie rysunek.
        for p in [vec![(5.0, 5.0)], vec![(5.0, 5.0), (15.0, 12.0), (19.0, 14.0)], vec![(5.0, 5.0), (24.0, 24.0)], vec![(5.0, 5.0), (29.0, 17.0)]] {
            assert!(podziel(&w, &[Kreska { p, kolor: 0 }], 1.0).is_empty());
        }
    }
    #[test]
    fn maly_domek_to_nie_pilka() {
        // Każdy wzorzec rozpoznawany bez samego siebie, zmniejszony do kilkudziesięciu punktów.
        let wiersze: Vec<_> = WBUDOWANE.lines().filter_map(wczytaj_wiersz).collect();
        for bok in [20.0, 28.0, 40.0] {
            let (mut sam, mut z_kulka) = (0, 0);
            for (nr, (co, kreski)) in wiersze.iter().enumerate().step_by(9) {
                let mut bez = Wzorce(vec![], 0);
                wiersze.iter().enumerate().filter(|w| w.0 != nr).for_each(|(_, (n, k))| bez.dodaj(*n, &k.iter().map(|p| Kreska { p: p.clone(), kolor: 0 }).collect::<Vec<_>>()));
                bez.1 = bez.0.len();
                let v: Vec<_> = kreski.iter().map(|p| Kreska { p: p.clone(), kolor: 0 }).collect();
                let (a, b) = ramka(&v);
                let k = bok / (b.0 - a.0).max(b.1 - a.1);
                let v: Vec<_> = v.iter().map(|q| Kreska { p: q.p.iter().map(|p| ((p.0 - a.0) * k, (p.1 - a.1) * k)).collect(), kolor: 0 }).collect();
                sam += (zgadnij(&bez, &v).0 == Some(*co)) as u32;
                z_kulka += (co_to(&bez, &v, 1.0).0 == Some(*co)) as u32;
            }
            assert!(z_kulka * 100 >= sam * 85, "{bok}: {sam} {z_kulka}");
        }
    }
    #[test]
    fn gumka_na_obroconym_i_nadgryzionym() {
        let nowy = || Rysunek::nowy(1, vec![Kreska { p: (0..=60).map(|i| (100.0 + 10.0 * i as f32, 300.0)).collect(), kolor: 0 }], None);
        for utrwalony in [false, true] {
            // Pozioma kreska o środku (400, 300) stoi teraz pionowo.
            let mut r = nowy();
            r.obrot = 90.0;
            if utrwalony {
                r.utrwal_obrot();
                assert!(r.obrot == 0.0 && r.zmiana == 0 && r.pol.1 > 299.0);
            }
            assert!(!r.wymaz((200.0, 300.0), (220.0, 300.0), 14.0) && r.wymaz((380.0, 0.0), (420.0, 0.0), 14.0));
            r.przelicz();
            r.utrwal_obrot();
            let (a, b) = ramka(&r.na_ekranie());
            assert!((a.0 - 400.0).abs() < 0.1 && (b.0 - 400.0).abs() < 0.1 && (a.1 - 14.0).abs() < 1.5 && (b.1 - 600.0).abs() < 0.1, "{utrwalony} {a:?} {b:?}");
        }
        let mut r = nowy();
        r.gryzy.push(((-200.0, 0.0), 30.0));
        let dziura = |r: &Rysunek| (r.na_ekranie()[0].p.last().unwrap().0, r.na_ekranie()[1].p[0].0);
        let bylo = dziura(&r);
        r.wymaz((700.0, 300.0), (600.0, 300.0), 14.0);
        r.przelicz();
        let jest = dziura(&r);
        assert!((bylo.0 - jest.0).abs() < 3.1 && (bylo.1 - jest.1).abs() < 3.1, "{bylo:?} {jest:?}");
    }
    /// Szybko narysowana kreska ma rzadkie punkty; przecięta nie zmienia kształtu.
    #[test]
    fn przeciecie_nie_zmienia_ksztaltu_reszty() {
        let p = vec![(100.0, 100.0), (180.0, 100.0), (180.0, 200.0), (260.0, 200.0), (400.0, 330.0)];
        let gladkie = gesto(&p);
        let mut r = Rysunek::nowy(1, vec![Kreska { p, kolor: 0 }], None);
        assert!(r.wymaz((330.0, 265.0), (331.0, 266.0), 14.0));
        for k in r.na_ekranie() {
            assert!(gesto(&k.p).iter().all(|q| gladkie.windows(2).any(|w| (0..=8).any(|i| odl(lerp_p(w[0], w[1], i as f32 / 8.0), *q) < 1.0))), "{:?}", k.p);
        }
    }
    #[test]
    fn resztka_po_gumce_nie_ginie_przy_dorysowaniu() {
        let k = |a: P, b: P| Kreska { p: vec![a, b], kolor: 0 };
        let (w_srodku, daleka, klik) = (k((200.0, 150.0), (210.0, 150.0)), k((500.0, 100.0), (515.0, 100.0)), k((900.0, 100.0), (903.0, 100.0)));
        let stara = k((100.0, 100.0), (400.0, 200.0));
        let razem = [w_srodku.clone(), daleka.clone(), stara.clone(), klik];
        let mut gotowe = vec![(vec![stara.clone()], None)];
        oddaj_resztki(&mut gotowe, &razem, &[w_srodku.clone(), daleka.clone(), stara]);
        assert!(gotowe.len() == 2 && gotowe[0].0.len() == 2 && gotowe[0].0[1].p == w_srodku.p);
        assert!(gotowe[1].0.len() == 1 && gotowe[1].0[0].p == daleka.p);
    }
    /// Gumka ściera tylko to, co pod nią: daleki koniec kreski ani drgnie, a przerwa ma szerokość kółka.
    #[test]
    fn gumka_sciera_dokladnie_to_co_pod_nia() {
        let linia: Vec<P> = (0..=100).map(|i| (100.0 + 10.0 * i as f32, 300.0)).collect();
        let mut r = Rysunek::nowy(1, vec![Kreska { p: linia, kolor: 0 }], None);
        for i in 0..300 {
            let x = 400.0 + i as f32;
            r.wymaz((x, 300.0), (x + 1.0, 300.0), 14.0);
        }
        let k = r.na_ekranie();
        assert_eq!(k.len(), 2);
        let (l, p) = (&k[0].p, &k[1].p);
        assert_eq!((l[0], *p.last().unwrap()), ((100.0, 300.0), (1100.0, 300.0)));
        assert!((l.last().unwrap().0 - 386.0).abs() < 1.6 && (p[0].0 - 714.0).abs() < 1.6, "{:?} {:?}", l.last(), p[0]);
        // Tuż obok kreski nie rusza niczego, a kropka znika od jednego dotknięcia.
        assert!(!r.wymaz((200.0, 316.0), (300.0, 316.0), 14.0));
        let mut kropka = Rysunek::nowy(2, vec![Kreska { p: vec![(50.0, 50.0)], kolor: 0 }], None);
        assert!(kropka.wymaz((52.0, 50.0), (52.0, 50.0), 14.0) && kropka.kreski.is_empty());
    }
    #[test]
    fn kazda_rzecz_ma_wzorce() {
        let w = Wzorce::wczytaj(&WBUDOWANE);
        assert_eq!(WBUDOWANE.lines().filter(|l| !l.trim().is_empty() && !l.starts_with('#')).count() * 3, w.0.len(), "nieczytelny wiersz");
        for (i, r) in RZECZY.iter().enumerate() {
            assert!(w.0.iter().filter(|x| x.0 == i).count() >= 12, "{}", r.0);
        }
    }
    /// Zestaw próbny powstał niezależnie od wzorców: `PROBA=plik cargo test proba_rysunkow -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn proba_rysunkow() {
        let w = Wzorce::wczytaj(&WBUDOWANE);
        let (mut dobrze, mut wtrojce, mut ile, mut obce, mut obcych) = (0, 0, 0, 0, 0);
        for (n, k) in probki(&std::fs::read_to_string(std::env::var("PROBA").unwrap()).unwrap()) {
            let r = w.ranking(&chmura(k.iter().map(|k| k.p.as_slice())).unwrap());
            let trzy: Vec<_> = r.iter().take(3).map(|x| format!("{} {:.3}", RZECZY[x.0].0, x.1)).collect();
            let co = zgadnij(&w, &k).0.map(|c| RZECZY[c].0);
            if n == "cos" {
                obcych += 1;
                obce += (co.is_none()) as u32;
                println!("  obce: {trzy:?}");
                continue;
            }
            ile += 1;
            dobrze += (co == Some(n.as_str())) as u32;
            wtrojce += r.iter().take(3).any(|x| RZECZY[x.0].0 == n) as u32;
            if co != Some(n.as_str()) {
                println!("  {n}: {trzy:?}");
            }
        }
        println!("dobrze {dobrze}/{ile}, w trójce {wtrojce}/{ile}, obcych odrzuconych {obce}/{obcych}");
    }
    /// Co mówi na zwykłe kształty: `KSZTALTY=plik cargo test proba_ksztaltow -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn proba_ksztaltow() {
        let (w, mut v) = (Wzorce::wczytaj(&WBUDOWANE), std::collections::BTreeMap::<(String, &str), u32>::new());
        for (n, k) in probki(&std::fs::read_to_string(std::env::var("KSZTALTY").unwrap()).unwrap()) {
            let dach = if Rysunek::nowy(1, k.clone(), None).ma_dach() { " z dachem" } else { "" };
            *v.entry((n + dach, zgadnij(&w, &k).0.map_or("nie wiem", |c| RZECZY[c].0))).or_default() += 1;
        }
        v.iter().for_each(|(k, n)| println!("  {} -> {} x{n}", k.0, k.1));
    }
    #[test]
    fn slowo_to_nie_dom_z_oknem() {
        let l = |x: f32, p: &[P]| kr(&p.iter().map(|p| (x + p.0, p.1)).collect::<Vec<_>>());
        // „HI” z kropką i dom z drzwiami obok.
        let k = [l(0.0, &[(0.0, 0.0), (0.0, 60.0)]), l(0.0, &[(0.0, 30.0), (35.0, 30.0)]), l(35.0, &[(0.0, 0.0), (0.0, 60.0)]), l(60.0, &[(0.0, 0.0), (2.0, 60.0)]), l(60.0, &[(0.0, -20.0), (3.0, -18.0)]),
            l(400.0, &[(0.0, 0.0), (0.0, 200.0), (200.0, 200.0), (200.0, 0.0), (0.0, 0.0)]), l(400.0, &[(80.0, 200.0), (80.0, 120.0), (120.0, 120.0), (120.0, 200.0)])];
        let v = rzadki(&k, 1.0, 0.8);
        assert_eq!(v.into_iter().map(|mut g| { g.sort(); g }).collect::<Vec<_>>(), [vec![0, 1, 2, 3, 4], vec![5, 6]]);
        assert!(czy_slowo("HEJ") && czy_slowo("ok") && czy_slowo("Żaba 2") && !czy_slowo("8-8") && !czy_slowo("/.'") && !czy_slowo("As") && !czy_slowo("lIl1") && !czy_slowo("| I l l"));
    }
    #[test]
    fn kwadrat_to_nie_dom() {
        let r = |k: &[P], co: &str| Rysunek::nowy(1, vec![kr(k)], RZECZY.iter().position(|r| r.0 == co));
        // Krzywy kwadrat z górą wyższą z jednej strony i dom z niskim dachem.
        let (kw, dom) = ([(0.0, 20.0), (200.0, 0.0), (198.0, 200.0), (4.0, 196.0), (0.0, 20.0)], [(0.0, 50.0), (100.0, 0.0), (200.0, 50.0), (200.0, 200.0), (0.0, 200.0), (0.0, 50.0)]);
        assert!(!r(&kw, "domek").u_siebie() && r(&dom, "domek").u_siebie() && !r(&dom, "pudelko").u_siebie());
        assert!(Rysunek { swoj: true, ..r(&kw, "pudelko") }.u_siebie() && Rysunek { nazwany: true, ..r(&kw, "domek") }.u_siebie());
        let w = Wzorce::wczytaj(&WBUDOWANE);
        assert_eq!(zgadnij(&w, &[kr(&kw)]).0.map(|c| RZECZY[c].0), Some("pudelko"));
    }
    #[test]
    fn dzieli_kartke_na_osobne_rysunki() {
        let w = Wzorce::wczytaj("");
        let dom = kr(&[(0.0, 100.0), (0.0, 200.0), (100.0, 200.0), (100.0, 100.0), (0.0, 100.0)]);
        let dach = kr(&[(-5.0, 98.0), (50.0, 40.0), (105.0, 98.0)]);
        let okno = kr(&[(40.0, 130.0), (60.0, 130.0), (60.0, 150.0), (40.0, 130.0)]);
        let slonce = kr(&[(300.0, 20.0), (340.0, 60.0), (300.0, 80.0), (300.0, 20.0)]);
        let klik = kr(&[(600.0, 600.0)]);
        let v = podziel(&w, &[dom, slonce, dach, okno, klik], 1.0);
        assert_eq!(v.iter().map(|r| r.0.len()).collect::<Vec<_>>(), [3, 1]);
    }
    #[test]
    fn strzalka_i_wierzch() {
        let s = |k: &[Kreska]| Rysunek::nowy(1, k.to_vec(), None).strona_strzalki();
        assert_eq!(s(&[kr(&[(0.0, 50.0), (200.0, 50.0)]), kr(&[(170.0, 20.0), (200.0, 50.0), (170.0, 80.0)])]), (1.0, 0.0));
        assert_eq!(s(&[kr(&[(200.0, 50.0), (0.0, 52.0)]), kr(&[(30.0, 20.0), (0.0, 50.0), (30.0, 80.0)])]), (-1.0, 0.0));
        assert_eq!(s(&[kr(&[(50.0, 200.0), (50.0, 0.0), (20.0, 30.0)]), kr(&[(50.0, 0.0), (80.0, 30.0)])]), (0.0, -1.0));
        // Krzesło: oparcie z lewej, siedzisko niżej.
        let k = Rysunek::nowy(1, vec![kr(&[(0.0, 0.0), (0.0, 100.0)]), kr(&[(0.0, 60.0), (60.0, 60.0), (60.0, 100.0)])], None);
        assert_eq!((k.wierzch(-30.0, -25.0).unwrap().round(), k.wierzch(0.0, 20.0).unwrap().round()), (-49.0, 10.0));
        assert!(k.wierzch(500.0, 600.0).is_none());
    }
    #[test]
    fn ugryziony_ma_dziure() {
        let mut r = Rysunek::nowy(1, vec![kr(&[(0.0, 0.0), (300.0, 0.0)])], None);
        let pelny = |r: &Rysunek| r.klatka(7.0).0.pixels().iter().filter(|p| p.alpha() > 0).count();
        let przed = pelny(&r);
        r.gryzy.push(((0.0, 0.0), 40.0));
        assert!(pelny(&r) < przed * 4 / 5);
        assert_eq!(r.niezjedzone(&r.kreski[0]).len(), 2);
        r.gryzy.push(((0.0, 0.0), 400.0));
        assert_eq!(pelny(&r), 0);
    }
}

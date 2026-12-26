//! Narysowany tor przeszkód: poznaje, że kilka kresek w rzędzie to tor, układa trasę i pokonuje ją do mety. Moduł jest częścią silnika.
use super::*;
use crate::rysunek::{Kreska, RZECZY, Rysunek};

/// Tyle przeszkód to już tor.
const NAJMNIEJ: usize = 3;
/// Połowa szerokości zwierzaka na lądowisku.
const POL: f32 = 32.0;
/// Niższe i węższe przeszkody przeskakuje, na resztę wskakuje.
const NISKA: P = (70.0, 125.0);
/// Rozpoznane rysunki, które też są przeszkodami.
const PRZESZKODY: [&str; 6] = ["podest", "schody", "lozko", "krzeslo", "pudelko", "klatka"];

/// Te kształty mówią same za siebie: trzy serduszka w rzędzie to serduszka, choćby były proste.
const WYRAZNE: [&str; 15] = ["pilka", "ksiezyc", "serce", "gwiazda", "slonce", "jablko", "marchewka", "kosc", "lody", "balon", "spirala", "strzalka", "blyskawica", "chmura", "parasol"];
/// Kaktus przypomina lody albo strzałkę, obręcz na kiju balon, a kamień chmurę: w rzędzie na wspólnej ziemi to jednak przeszkody.
const MOZE: [&str; 11] = ["pilka", "spirala", "lody", "strzalka", "blyskawica", "balon", "drzewo", "prezent", "kotek", "chmura", "parasol"];
/// Te dwa liczą się nawet wtedy, gdy cały rząd jest taki sam; cztery kotki to cztery kotki.
const JEDNAKOWE: [&str; 2] = ["balon", "drzewo"];

/// Rysunek z punktu widzenia toru.
#[derive(Clone)]
struct Kandydat {
    kreski: Vec<Vec<P>>,
    nazwa: Option<&'static str>,
    nazwany: bool,
    id: u32,
}

/// Jedna przeszkoda na ekranie: ramka i gęste punkty jej kresek.
#[derive(Clone, Debug, PartialEq)]
struct Przeszkoda {
    a: P,
    b: P,
    p: Vec<P>,
    /// Zwykła kreska, płotek albo półka, a nie na przykład kwiatek.
    prawdziwa: bool,
    /// Będzie przeszkodą, jeśli stoi w rzędzie z innymi.
    moze: Option<&'static str>,
    /// Sięga ziemi, a nie wisi.
    stoi: bool,
    id: u32,
}
impl Przeszkoda {
    fn nowa(p: Vec<P>, prawdziwa: bool, id: u32) -> Self {
        let (a, b) = p.iter().fold(((f32::MAX, f32::MAX), (f32::MIN, f32::MIN)), |(a, b), p| ((a.0.min(p.0), a.1.min(p.1)), (b.0.max(p.0), b.1.max(p.1))));
        Przeszkoda { a, b, p, prawdziwa, moze: None, stoi: false, id }
    }
    fn w(&self) -> f32 {
        self.b.0 - self.a.0
    }
    fn h(&self) -> f32 {
        self.b.1 - self.a.1
    }
    fn sx(&self) -> f32 {
        (self.a.0 + self.b.0) / 2.0
    }
    /// Czy w `x` da się stanąć, a nie tylko zjechać ze zbocza.
    fn plasko(&self, p: P, s: f32) -> bool {
        self.wierzch(p.0, 32.0 * s).is_some_and(|q| p.1 - q.1 < 20.0 * s)
    }
    /// Najwyższe miejsce w pobliżu `x`, najchętniej dokładnie w nim.
    fn wierzch(&self, x: f32, pol: f32) -> Option<P> {
        let blisko = |p: &&P| (p.0 - x).abs() <= pol;
        let y = self.p.iter().filter(blisko).map(|p| p.1).min_by(f32::total_cmp)?;
        self.p.iter().filter(blisko).filter(|p| p.1 < y + 5.0).min_by(|p, q| (p.0 - x).abs().total_cmp(&(q.0 - x).abs())).copied()
    }
    /// Miejsca, na których staje, w kierunku `kier`: na wąskiej jedno, po szerokiej idzie krótkimi susami.
    fn stopnie(&self, kier: f32, s: f32) -> Vec<P> {
        if self.w() < 130.0 * s {
            return self.wierzch(self.sx(), self.w() / 2.0 + 1.0).into_iter().collect();
        }
        let (od, dal) = (24.0 * s, self.w() - 48.0 * s);
        let n = (dal / (95.0 * s)).ceil().max(1.0);
        let mut v: Vec<P> = (0..=n as usize).filter_map(|i| self.wierzch(self.a.0 + od + dal * i as f32 / n, 14.0 * s)).collect();
        if v.iter().any(|p| self.plasko(*p, s)) {
            v.retain(|p| self.plasko(*p, s));
        } else {
            v = self.wierzch(self.sx(), self.w()).into_iter().collect();
        }
        if kier < 0.0 {
            v.reverse();
        }
        v
    }
}

/// Rozpoznany tor: przeszkody od lewej do prawej, a gdy to wieża, od dołu do góry.
struct Uklad {
    przeszkody: Vec<Przeszkoda>,
    wieza: bool,
    ziemia: f32,
    /// Ktoś narysował też ziemię.
    kreska: bool,
}

fn gesto(k: &[P]) -> Vec<P> {
    let mut v = vec![k[0]];
    for o in k.windows(2) {
        let n = (odl(o[0], o[1]) / 4.0).ceil().max(1.0);
        v.extend((1..=n as usize).map(|i| (lerp(o[0].0, o[1].0, i as f32 / n), lerp(o[0].1, o[1].1, i as f32 / n))));
    }
    v
}
/// Kilka załamań jedną kreską (trójkąt, górka, płotek) to przeszkoda, nawet gdy komuś przypomina namiot.
fn prosta(kreski: &[Vec<P>]) -> bool {
    fn zalamania(k: &[P], luz: f32) -> usize {
        let (a, b) = (k[0], k[k.len() - 1]);
        let dl = odl(a, b);
        let daleko = |p: &P| if dl < 1.0 { odl(*p, a) } else { ((b.0 - a.0) * (p.1 - a.1) - (b.1 - a.1) * (p.0 - a.0)).abs() / dl };
        match k.iter().enumerate().map(|(i, p)| (i, daleko(p))).max_by(|p, q| p.1.total_cmp(&q.1)) {
            Some((i, d)) if d > luz && i > 0 && i < k.len() - 1 => zalamania(&k[..=i], luz) + 1 + zalamania(&k[i..], luz),
            _ => 0,
        }
    }
    let r = Przeszkoda::nowa(kreski.concat(), true, 0);
    let luz = 0.14 * r.w().max(r.h());
    kreski.len() <= 3 && kreski.iter().map(|k| zalamania(k, luz)).sum::<usize>() <= 4
}
/// Kreski, które się stykają, to jedna przeszkoda.
fn sklej(kreski: Vec<Vec<P>>, luz: f32) -> Vec<Vec<P>> {
    let mut v: Vec<Przeszkoda> = vec![];
    for k in kreski {
        let k = Przeszkoda::nowa(k, true, 0);
        // Najpierw ramki: porównywanie wszystkich punktów gęstej kratki trwałoby ćwierć sekundy.
        let blisko = |q: &Przeszkoda| q.a.0 < k.b.0 + luz && k.a.0 < q.b.0 + luz && q.a.1 < k.b.1 + luz && k.a.1 < q.b.1 + luz;
        let k = &k;
        let styka = |q: &mut Przeszkoda| blisko(q) && q.p.iter().step_by(2).any(|a| k.p.iter().step_by(2).any(|b| (a.0 - b.0).abs() < luz && (a.1 - b.1).abs() < luz && odl(*a, *b) < luz));
        let razem: Vec<P> = v.extract_if(.., |q| styka(q)).flat_map(|q| q.p).collect();
        v.push(Przeszkoda::nowa(razem.into_iter().chain(k.p.iter().copied()).collect(), true, 0));
    }
    v.into_iter().map(|q| q.p).collect()
}
/// O taką część wysokości opada średnio ostry szczyt w ćwierci drogi do doliny; fala tylko o 0,15.
const OSTRE: f32 = 0.17;
/// Pasmo gór jedną kreską: każdy szczyt to osobna przeszkoda.
fn garby(p: &Przeszkoda, s: f32) -> Option<(Vec<Przeszkoda>, f32)> {
    let (kol, prog) = (8.0 * s, 30.0 * s);
    let n = (p.w() / kol).ceil() as usize + 1;
    let mut y = vec![f32::MAX; n];
    for q in &p.p {
        let i = ((q.0 - p.a.0) / kol) as usize;
        y[i.min(n - 1)] = y[i.min(n - 1)].min(q.1);
    }
    for i in 1..n {
        if y[i] == f32::MAX {
            y[i] = y[i - 1];
        }
    }
    // Na zmianę: szukaj szczytu, szukaj doliny. Liczy się tylko różnica większa niż drżenie ręki.
    let (mut szczyty, mut doliny, mut w_gore, mut naj) = (vec![], vec![0], true, 0);
    for i in 0..n {
        if w_gore && y[i] < y[naj] || !w_gore && y[i] > y[naj] {
            naj = i;
        } else if (y[i] - y[naj]).abs() > prog {
            if w_gore { szczyty.push(naj) } else { doliny.push(naj) }
            (w_gore, naj) = (!w_gore, i);
        }
    }
    if w_gore && y[naj] + prog < y[*doliny.last()?] {
        szczyty.push(naj);
    }
    doliny.push(n - 1);
    if szczyty.len() < NAJMNIEJ || doliny.len() <= szczyty.len() {
        return None;
    }
    // Góry mają ostre szczyty, a fala obłe: ćwierć drogi do doliny od czubka zdążyły już opaść.
    let opada = |i: usize, k: usize| {
        let x = p.p.iter().filter(|q| (q.0 - p.a.0 - (i as f32 + 0.5) * kol).abs() < 1.5 * kol).min_by(|a, b| a.1.total_cmp(&b.1))?.0;
        let y_w = |x: f32| p.p.iter().min_by(|a, b| (a.0 - x).abs().total_cmp(&(b.0 - x).abs())).map(|q| q.1 - y[i]);
        let bok = |d: usize| Some(y_w(x + (d as f32 - i as f32) * kol / 4.0)? / (y[d] - y[i]));
        Some(bok(doliny[k])?.min(bok(doliny[k + 1])?))
    };
    // Kreska zaczęta od samego czubka nie ma z tej strony zbocza.
    let ostre: Vec<f32> = szczyty.iter().enumerate().filter(|(k, i)| **i >= doliny[*k] + 3 && doliny[k + 1] >= **i + 3).filter_map(|(k, i)| opada(*i, k)).collect();
    let ostrosc = ostre.iter().sum::<f32>() / ostre.len().max(1) as f32;
    if ostrosc < OSTRE {
        return None;
    }
    let ziemia = doliny.iter().map(|i| y[*i]).fold(f32::MIN, f32::max);
    let v = szczyty.iter().enumerate().filter_map(|(k, _)| {
        let (l, r) = (p.a.0 + doliny[k] as f32 * kol, p.a.0 + (doliny[k + 1] + 1) as f32 * kol);
        let dno = y[doliny[k]].min(y[doliny[k + 1]]) - 6.0 * s;
        let q: Vec<P> = p.p.iter().filter(|q| q.0 >= l && q.0 <= r && q.1 < dno).copied().collect();
        (!q.is_empty()).then(|| Przeszkoda::nowa(q, true, p.id))
    }).collect();
    Some((v, ziemia))
}

/// Długa, prawie pozioma kreska pod trzema innymi rzeczami.
fn jak_ziemia(z: &Przeszkoda, inne: &[Przeszkoda], s: f32) -> bool {
    let nad = inne.iter().filter(|r| *r != z && r.w().max(r.h()) > 24.0 * s && r.sx() > z.a.0 - 20.0 * s && r.sx() < z.b.0 + 20.0 * s && r.b.1 < z.b.1 + 34.0 * s).count();
    z.w() > 260.0 * s && z.h() < (0.14 * z.w()).max(26.0 * s) && nad >= NAJMNIEJ
}
/// Kaktusy, obręcze i drzewka stojące równo w rzędzie to przeszkody, choć każde z osobna wygląda na coś innego.
fn dolicz_stojace(v: &mut [Przeszkoda], s: f32) {
    let moga: Vec<usize> = (0..v.len()).filter(|i| v[*i].prawdziwa || v[*i].moze.is_some()).collect();
    let rowno = |i: usize| -> Vec<usize> { moga.iter().copied().filter(|j| (v[*j].b.1 - v[i].b.1).abs() < 32.0 * s && (0.4..2.5).contains(&(v[*j].h() / v[i].h().max(1.0)))).collect() };
    let Some(rzad) = moga.iter().map(|i| rowno(*i)).max_by_key(|r| r.len()).filter(|r| r.len() >= NAJMNIEJ) else { return };
    let nazwa = v[rzad[0]].moze;
    if rzad.iter().all(|i| !v[*i].prawdziwa && v[*i].moze == nazwa) && nazwa.is_some_and(|n| !JEDNAKOWE.contains(&n)) {
        return;
    }
    // Kotek, piłka i prezent obok siebie to obrazek; kaktusy mają różne nazwy, ale są do siebie podobne.
    let podobne = crate::rysunek::podobne(&rzad.iter().map(|i| &v[*i].p[..]).collect::<Vec<_>>(), 0.10);
    let pewne = rzad.iter().filter(|i| v[**i].prawdziwa).count() >= 2;
    for i in rzad.into_iter().zip(podobne).filter(|k| pewne || k.1).map(|k| k.0) {
        v[i].prawdziwa |= v[i].h() < 260.0 * s;
    }
}
/// Najlepszy tor z tych rysunków; gdy są dwa rzędy jeden nad drugim, dłuższy z nich.
fn rozpoznaj(rysunki: &[Kandydat], s: f32) -> Option<Uklad> {
    rozpoznaj_rzad(rysunki, s).or_else(|| {
        let dol = |r: &Kandydat| r.kreski.iter().flatten().map(|p| p.1).fold(f32::MIN, f32::max);
        let mut v = rysunki.to_vec();
        v.sort_by(|a, b| dol(a).total_cmp(&dol(b)));
        let rzedy: Vec<_> = v.chunk_by(|a, b| dol(b) - dol(a) < 120.0 * s).collect();
        if rzedy.len() < 2 {
            return None;
        }
        rzedy.into_iter().filter_map(|r| rozpoznaj_rzad(r, s)).max_by_key(|u| u.przeszkody.len())
    })
}
fn rozpoznaj_rzad(rysunki: &[Kandydat], s: f32) -> Option<Uklad> {
    let mut v: Vec<Przeszkoda> = vec![];
    let mut kreska: Option<(P, P, f32)> = None;
    let mut gory_z = false;
    for Kandydat { kreski, nazwa, nazwany, id } in rysunki {
        let prawdziwa = if nazwa.is_none_or(|n| PRZESZKODY.contains(&n)) { Some(true) } else if nazwa.is_some_and(|n| WYRAZNE.contains(&n)) || *nazwany { Some(false) } else { None };
        let mut kreski: Vec<Vec<P>> = kreski.iter().filter(|k| !k.is_empty()).map(|k| gesto(k)).collect();
        // Góry jedną kreską idą cały czas w bok, a bazgroły w kółko.
        let gora = kreski.len() == 1 && kreski[0].windows(2).map(|o| (o[1].0 - o[0].0).abs()).sum::<f32>() < 1.25 * Przeszkoda::nowa(kreski[0].clone(), true, 0).w();
        let prawdziwa = &(prawdziwa.unwrap_or_else(|| gora || prosta(&kreski)));
        gory_z |= gora;
        // Długa, prawie pozioma kreska, na której stoją inne, to ziemia.
        let ramki: Vec<Przeszkoda> = kreski.iter().map(|k| Przeszkoda::nowa(k.clone(), true, 0)).collect();
        let stoi_na = |z: &Przeszkoda| ramki.iter().filter(|r| *r != z && r.h() > 24.0 * s && r.sx() > z.a.0 - 20.0 * s && r.sx() < z.b.0 + 20.0 * s && (r.b.1 - (z.a.1 + z.b.1) / 2.0).abs() < 34.0 * s).count();
        let ziemia = ramki.iter().position(|z| jak_ziemia(z, &ramki, s) && stoi_na(z) >= 1);
        let mut osobne = false;
        if let Some(i) = ziemia {
            let bez: Vec<Vec<P>> = kreski.iter().enumerate().filter(|(j, _)| *j != i).map(|(_, k)| k.clone()).collect();
            // Dom też stoi na długiej kresce, ale jego ściany łączy dach.
            if sklej(bez.clone(), 14.0 * s).len() >= NAJMNIEJ {
                kreska = Some((ramki[i].a, ramki[i].b, (ramki[i].a.1 + ramki[i].b.1) / 2.0));
                (kreski, osobne) = (bez, true);
            }
        }
        if *prawdziwa || osobne {
            v.extend(sklej(kreski, 14.0 * s).into_iter().map(|p| Przeszkoda::nowa(p, true, *id)));
        } else {
            v.push(Przeszkoda { moze: nazwa.filter(|n| !nazwany && MOZE.contains(n)), ..Przeszkoda::nowa(kreski.concat(), false, *id) });
        }
    }
    // Ziemia narysowana osobno, na przykład najpierw ona, a przeszkody potem.
    if kreska.is_none() {
        let stoi = |z: &Przeszkoda| v.iter().any(|r| r != z && r.h() > 24.0 * s && (r.b.1 - (z.a.1 + z.b.1) / 2.0).abs() < 45.0 * s);
        if let Some(i) = v.iter().position(|z| jak_ziemia(z, &v, s) && stoi(z)) {
            let z = v.remove(i);
            kreska = Some((z.a, z.b, (z.a.1 + z.b.1) / 2.0));
        }
    }
    v.retain(|e| e.w().max(e.h()) > 24.0 * s);
    dolicz_stojace(&mut v, s);
    let mut gory = None;
    if let [jedna] = &v[..] && gory_z && jedna.w() > 200.0 * s && let Some((g, z)) = garby(jedna, s) {
        (v, gory) = (g, Some(z));
    }
    // Oczy w buźce i okna w domu to nie przeszkody, a to, w czym siedzą, to obrazek.
    let w = |m: &Przeszkoda, d: &Przeszkoda| m != d && m.a.0 > d.a.0 && m.b.0 < d.b.0 && m.a.1 > d.a.1 && m.b.1 < d.b.1;
    let wszystkie = v.clone();
    v.retain(|e| !wszystkie.iter().any(|d| w(e, d)));
    for e in &mut v {
        e.prawdziwa &= wszystkie.iter().filter(|m| w(m, e)).count() < 2 && e.h() < 480.0 * s && e.w() < 800.0 * s;
    }
    if v.iter().filter(|e| e.prawdziwa).count() < NAJMNIEJ {
        return None;
    }
    // Wspólny poziom, na którym stoi najwięcej przeszkód.
    let polka = |e: &Przeszkoda| e.w() >= 45.0 * s && e.h() <= (0.5 * e.w()).min(60.0 * s);
    let ziemia = gory.or(kreska.map(|k| k.2)).or_else(|| {
        let doly: Vec<f32> = v.iter().filter(|e| e.prawdziwa && !polka(e)).map(|e| e.b.1).collect();
        let ile = |y: f32| doly.iter().filter(|d| (y - **d).abs() < 45.0 * s).count();
        let y = doly.iter().copied().max_by_key(|y| (ile(*y), *y as i32))?;
        let razem: Vec<f32> = doly.iter().copied().filter(|d| (y - d).abs() < 45.0 * s).collect();
        (razem.len() >= 2).then(|| razem.iter().copied().fold(f32::MIN, f32::max))
    });
    let nisko = v.iter().filter(|e| e.prawdziwa).map(|e| e.b.1).fold(f32::MIN, f32::max);
    let poziom = ziemia.unwrap_or(nisko + 46.0 * s);
    for e in &mut v {
        e.stoi = ziemia.is_some() && (e.b.1 - poziom).abs() < 90.0 * s;
    }
    // Wąskie rzeczy, które wiszą w powietrzu, to raczej deszcz albo litery.
    let odrzut = |e: &Przeszkoda| !e.stoi && e.w() < 45.0 * s;
    let obce: Vec<Przeszkoda> = v.extract_if(.., |e| !e.prawdziwa || odrzut(e)).collect();
    let (dl, wys) = (v.iter().map(|e| e.sx()).fold(f32::MIN, f32::max) - v.iter().map(|e| e.sx()).fold(f32::MAX, f32::min), v.iter().map(|e| e.a.1).fold(f32::MIN, f32::max) - v.iter().map(|e| e.a.1).fold(f32::MAX, f32::min));
    let wieza = wys > 1.25 * dl;
    if wieza { v.sort_by(|a, b| b.a.1.total_cmp(&a.a.1)) } else { v.sort_by(|a, b| a.sx().total_cmp(&b.sx())) }
    let laczy = |p: &Przeszkoda, q: &Przeszkoda| {
        let (dx, dy) = (q.a.0.max(p.a.0) - q.b.0.min(p.b.0), (p.a.1 - q.a.1).abs());
        if wieza {
            // Szczeble drabiny są za gęste, a półki za wysoko nad sobą nie do przeskoczenia.
            // Równo jedna pod drugą to lista, a nie drabinka z półek.
            return polka(p) && polka(q) && (p.sx() - q.sx()).abs() > 0.35 * p.w().max(q.w()) && (75.0 * s..380.0 * s).contains(&dy) && dx < 380.0 * s;
        }
        let blisko = if p.stoi && q.stoi { dx < 700.0 * s } else { dx < 450.0 * s && dy < 360.0 * s };
        // Między dwiema wąskimi kreskami musi się zmieścić, inaczej to kraty albo litery.
        let miejsce = dx > 50.0 * s || gory.is_some() || (polka(p) || polka(q)) && (dx > 0.0 || dy > 75.0 * s);
        blisko && miejsce
    };
    let mut naj: Vec<Przeszkoda> = vec![];
    let mut teraz: Vec<Przeszkoda> = vec![];
    for e in v {
        if teraz.last().is_some_and(|p| !laczy(p, &e)) {
            teraz.clear();
        }
        teraz.push(e);
        if teraz.len() > naj.len() {
            naj.clone_from(&teraz);
        }
    }
    let ile = naj.len();
    // Trzy równe kreski obok siebie, zwłaszcza długie, to podkreślenia; półki wiszą na różnych wysokościach.
    let dlugie = naj.iter().all(|e| e.w() > 190.0 * s);
    let wysoko = |f: fn(f32, f32) -> f32, od: f32| naj.iter().map(|e| e.a.1).fold(od, f);
    if ile == NAJMNIEJ && !wieza && naj.iter().all(|e| polka(e) && e.h() < 0.2 * e.w()) && kreska.is_none() && wysoko(f32::max, f32::MIN) - wysoko(f32::min, f32::MAX) < if dlugie { 140.0 } else { 60.0 } * s {
        return None;
    }
    // Przeszkadza tylko to, co jest przy torze, a nie stare rysunki na drugim końcu pulpitu.
    let (x0, x1, y0, y1) = naj.iter().fold((f32::MAX, f32::MIN, f32::MAX, f32::MIN), |r, e| (r.0.min(e.a.0), r.1.max(e.b.0), r.2.min(e.a.1), r.3.max(e.b.1)));
    let m = 120.0 * s;
    let zle = obce.iter().filter(|e| e.b.0 > x0 - m && e.a.0 < x1 + m && e.b.1 > y0 - m && e.a.1 < y1 + m).count();
    (ile >= NAJMNIEJ && zle * 2 <= ile).then_some(Uklad { przeszkody: naj, wieza, ziemia: poziom, kreska: kreska.is_some() || gory.is_some() })
}

/// Następny punkt trasy; bez łuku biegnie do niego po ziemi.
#[derive(Clone, Copy, Debug)]
struct Punkt {
    na: P,
    luk: Option<f32>,
}
#[derive(Debug)]
pub(super) struct Tor {
    ids: Vec<u32>,
    droga: Vec<Punkt>,
    etap: usize,
    t: f32,
    razem: f32,
    od: P,
    wersja: u32,
    /// Gdzie stały przeszkody, gdy układał trasę.
    odcisk: Vec<(u32, i32, i32, u32)>,
    grawitacja: bool,
    s: f32,
    /// Już się nim zachwycił.
    powiedzial: bool,
}
/// Z którego zamieszkanego rysunku powstał ten: ktoś coś dorysował lokatorowi.
fn mieszkanie(r: &Rysunek, stare: &[Rysunek]) -> Option<usize> {
    stare.iter().position(|q| q.swoj && (q.x - r.x).abs() < r.pol.0 + 4.0 && (q.y - r.y).abs() < r.pol.1 + 4.0)
}
impl Tor {
    #[cfg(test)]
    pub fn gdzie(&self) -> String {
        format!("etap {} z {} t{:.2} od {:?} {:?}", self.etap, self.droga.len(), self.t, self.od, self.droga.get(self.etap))
    }
    pub fn ids(&self) -> &[u32] {
        &self.ids
    }
    pub fn ma(&self, id: u32) -> bool {
        self.ids.contains(&id)
    }
}

impl Silnik {
    fn uklad_toru(&self) -> Option<Uklad> {
        self.uklad_z(self.malowanie.rysunki.iter().map(|r| (r, r.id)))
    }
    fn uklad_z<'a>(&self, rysunki: impl Iterator<Item = (&'a Rysunek, u32)>) -> Option<Uklad> {
        let v: Vec<_> = rysunki.filter(|(r, _)| r.stoi() && !r.znika && r.gryzy.is_empty() && r.napis.is_none())
            .map(|(r, id)| (r, Kandydat { kreski: r.na_ekranie().into_iter().map(|k| k.p).collect(), nazwa: r.co.map(|c| RZECZY[c].0), nazwany: r.nazwany, id })).collect();
        // Każdy monitor osobno; rysunek należy do tego, na którym ma środek, i musi zmieścić się nad nim zwierzak.
        self.ekrany.iter().filter_map(|e| {
            let tu: Vec<_> = v.iter().filter(|(r, _)| e.zawiera((r.x, r.y)) && r.y - r.pol.1 > e.y0 + 150.0 * self.s).map(|k| k.1.clone()).collect();
            rozpoznaj(&tu, self.s)
        }).max_by_key(|u| u.przeszkody.len())
    }
    /// Które z tych rysunków tworzą tor, po kolei od jednego końca; przy dwóch zwierzakach jeszcze nie wiadomo, czyje są.
    pub fn tor_z(&self, rysunki: &[Rysunek]) -> Vec<usize> {
        let mut v: Vec<usize> = self.uklad_z(rysunki.iter().zip(0..)).into_iter().flat_map(|u| u.przeszkody).map(|e| e.id as usize).collect();
        v.dedup();
        v
    }
    /// Tor przeszkód dostaje w całości jeden z dwóch zwierzaków: ten, który ma już jego część, a inaczej bliższy początku.
    /// Zwraca numery nowych rysunków z toru i to, czy bierze je drugi.
    /// `stare` to rysunki, do których ktoś coś właśnie dorysował.
    pub fn podziel_tor(&mut self, d: &mut Silnik, gotowe: &[(Vec<Kreska>, Option<usize>)], stare: &[Rysunek]) -> Option<(Vec<usize>, bool)> {
        let (p, n) = (self, gotowe.len());
        let mut v: Vec<Rysunek> = gotowe.iter().map(|(k, co)| Rysunek::nowy(0, k.clone(), *co)).collect();
        // Mieszkania nikt nie oddaje: dla lokatora stałoby się więzieniem.
        let mieszkania: Vec<usize> = (0..n).filter(|i| mieszkanie(&v[*i], stare).is_some()).collect();
        v.extend(p.malowanie.rysunki.iter().cloned());
        let ile_p = v.len() - n;
        v.extend(d.malowanie.rysunki.iter().cloned());
        // Zamknięty nie pobiegnie, a dużo mniejszy albo większy może tego za tor nie uważać.
        let (tor_p, tor_d) = (p.tor_z(&v), d.tor_z(&v));
        let umie = (!p.w_pulapce() && !tor_p.is_empty(), !d.w_pulapce() && !tor_d.is_empty());
        let tor = if tor_p.is_empty() || umie == (false, true) { tor_d } else { tor_p };
        let (nowe, stare): (Vec<usize>, Vec<usize>) = tor.iter().copied().filter(|i| !mieszkania.contains(i)).partition(|i| *i < n);
        if nowe.is_empty() {
            return None;
        }
        let (u_p, u_d): (Vec<usize>, Vec<usize>) = stare.into_iter().partition(|i| *i < n + ile_p);
        let konce = [&v[tor[0]], &v[tor[tor.len() - 1]]];
        let daleko = |z: &Silnik| konce.iter().map(|r| (r.x - z.x).hypot(r.y - z.y)).fold(f32::MAX, f32::min);
        // Kto siedzi w jednej z przeszkód, ten biegnie.
        let u_siebie = |z: &Silnik, i: &usize| v[*i].u_siebie() && z.malowanie.bawi_sie(v[*i].id);
        let lokator = (u_p.iter().any(|i| u_siebie(p, i)), u_d.iter().any(|i| u_siebie(d, i)));
        let drugi = if umie.0 != umie.1 { umie.1 } else if lokator.0 != lokator.1 { lokator.1 } else if u_p.len() == u_d.len() { daleko(d) < daleko(p) } else { u_d.len() > u_p.len() };
        let ids = |z: &Silnik, k: &[usize]| k.iter().filter(|i| !u_siebie(z, i)).map(|i| v[*i].id).collect::<Vec<_>>();
        if drugi {
            let k = ids(p, &u_p);
            let r = p.oddaj_rysunki(&k);
            d.przyjmij_rysunki(r);
        } else {
            let k = ids(d, &u_d);
            let r = d.oddaj_rysunki(&k);
            p.przyjmij_rysunki(r);
        }
        Some((nowe, drugi))
    }
    /// Rozdaje nowe rysunki: tor w całości, mieszkanie z powrotem lokatorowi, resztę bliższemu.
    /// Pierwszych `ile_p` ze `stare` było u tego zwierzaka, reszta u drugiego. Zwraca, czy tor wziął drugi.
    pub fn rozdaj_rysunki(&mut self, mut d: Option<&mut Silnik>, gotowe: Vec<(Vec<Kreska>, Option<usize>)>, stare: &[Rysunek], ile_p: usize) -> Option<bool> {
        let tor = d.as_deref_mut().and_then(|d| self.podziel_tor(d, &gotowe, stare));
        for (i, (kreski, co)) in gotowe.into_iter().enumerate() {
            let r = Rysunek::nowy(0, kreski.clone(), co);
            let odl = |z: &Silnik| (z.x - r.x).hypot(z.y - r.y - r.pol.1);
            let drugi = if let Some((_, drugi)) = tor.as_ref().filter(|t| t.0.contains(&i)) {
                *drugi
            } else if let Some(k) = mieszkanie(&r, stare) {
                k >= ile_p
            } else {
                d.as_deref().is_some_and(|d| odl(d) < odl(self))
            };
            let z = if drugi { d.as_deref_mut().unwrap_or(self) } else { &mut *self };
            z.dodaj_dorysowany(kreski, co, stare);
        }
        tor.map(|t| t.1)
    }
    fn odcisk(&self, ids: &[u32]) -> Vec<(u32, i32, i32, u32)> {
        self.malowanie.rysunki.iter().filter(|r| ids.contains(&r.id) && r.stoi() && !r.znika).map(|r| (r.id, r.x as i32, r.y as i32, r.zmiana)).collect()
    }
    /// Tor, do którego należy ten rysunek: idzie na start.
    pub(super) fn rusz_na_tor(&mut self, id: u32) -> bool {
        let Some(u) = self.uklad_toru().filter(|u| u.przeszkody.iter().any(|e| e.id == id)) else { return false };
        let (start, droga) = self.trasa(&u);
        let mut ids: Vec<u32> = u.przeszkody.iter().map(|e| e.id).collect();
        ids.dedup();
        let bieg = odl(start, (self.x, self.y)) > 260.0 * self.s;
        self.zacznij(Stan::Idzie { cel: start, bieg, po: Po::Tor }, 25.0);
        let odcisk = self.odcisk(&ids);
        self.tor = Some(Tor { ids, droga, etap: 0, t: 0.0, razem: 0.0, od: start, wersja: self.malowanie.wersja, odcisk, grawitacja: self.ust.grawitacja, s: self.s / self.malowanie.skala(), powiedzial: false });
        true
    }
    /// Rysunki toru, który już zna.
    pub(super) fn znany_tor(&self) -> Vec<u32> {
        let ids: Vec<u32> = self.uklad_toru().into_iter().flat_map(|u| u.przeszkody).map(|e| e.id).collect();
        if self.malowanie.rysunki.iter().any(|r| r.ogladany && ids.contains(&r.id)) { ids } else { vec![] }
    }
    /// Trasa od bliższego końca: gdzie podejść i co po kolei zrobić.
    fn trasa(&self, u: &Uklad) -> (P, Vec<Punkt>) {
        let (s, v) = (self.s, &u.przeszkody);
        let (l, r) = (v.iter().map(|e| e.a.0).fold(f32::MAX, f32::min), v.iter().map(|e| e.b.0).fold(f32::MIN, f32::max));
        // Wieżę zaczyna od strony najniższej półki, a rząd od końca, przy którym stoi.
        let kier = if u.wieza { if v[1].sx() < v[0].sx() { -1.0 } else { 1.0 } } else if (self.x - l).abs() <= (self.x - r).abs() { 1.0 } else { -1.0 };
        let mut v: Vec<&Przeszkoda> = v.iter().collect();
        if kier < 0.0 && !u.wieza {
            v.reverse();
        }
        let podloga = |x: f32| self.na_ziemi((x, u.ziemia - 4.0)).1;
        // Z grawitacją nie biega w powietrzu: między przeszkodami ląduje tylko na narysowanej ziemi albo na prawdziwej podłodze.
        let ziemia = if self.ust.grawitacja && !u.kreska { podloga(v[0].sx()) } else { u.ziemia };
        let grunt = !u.wieza && (!self.ust.grawitacja || u.kreska || (ziemia - u.ziemia).abs() < 70.0 * s);
        let (przed, za) = (|e: &Przeszkoda| if kier > 0.0 { e.a.0 } else { e.b.0 }, |e: &Przeszkoda| if kier > 0.0 { e.b.0 } else { e.a.0 });
        let na_ekranie = |p: P| self.w_ekranie(p);
        let wejscie = (przed(v[0]) - kier * 85.0 * s, ziemia);
        let start = na_ekranie(wejscie);
        // Start na ziemi, na którą najpierw trzeba wskoczyć, bo prawdziwa podłoga jest niżej.
        let dojscie = if self.ust.grawitacja { na_ekranie((start.0, podloga(start.0))) } else { start };
        let ciasno = odl(start, wejscie) > 6.0 * s;
        let mut d: Vec<Punkt> = vec![];
        let (mut tu, mut u_gory) = (dojscie, false);
        let skok = |d: &mut Vec<Punkt>, tu: &mut P, na: P, przez: &[&Przeszkoda]| {
            let na = na_ekranie(na);
            d.push(Punkt { na, luk: Some(self.luk(*tu, na, przez)) });
            *tu = na;
        };
        let bieg = |d: &mut Vec<Punkt>, tu: &mut P, x: f32| {
            if (x - tu.0) * kier > 10.0 * s {
                *tu = (x, tu.1);
                d.push(Punkt { na: *tu, luk: None });
            }
        };
        if grunt && u.kreska && (dojscie.1 - ziemia).abs() > 20.0 * s && !ciasno {
            skok(&mut d, &mut tu, start, &[]);
        }
        for (i, e) in v.iter().enumerate() {
            let nast = v.get(i + 1);
            let luka = nast.map_or(f32::MAX, |n| (przed(n) - za(e)) * kier);
            let miejsce = grunt && luka >= 2.0 * POL * s;
            let ladowanie = (za(e) + kier * (72.0 * s).min(luka / 2.0), ziemia);
            let niska = miejsce && e.stoi && e.w() <= NISKA.0 * s && ziemia - e.a.1 <= NISKA.1 * s && !u_gory && !(i == 0 && ciasno);
            if niska {
                bieg(&mut d, &mut tu, przed(e) - kier * 62.0 * s);
                skok(&mut d, &mut tu, ladowanie, &[e]);
                continue;
            }
            let stopnie = e.stopnie(if u.wieza { (e.sx() - tu.0).signum() } else { kier }, s);
            let stopnie = if u.wieza { e.wierzch(tu.0.clamp(e.a.0 + (30.0 * s).min(e.w() / 2.0), e.b.0 - (30.0 * s).min(e.w() / 2.0)), 14.0 * s).into_iter().collect() } else { stopnie };
            let Some(pierwszy) = stopnie.first().copied() else { continue };
            if u_gory && grunt && odl(tu, pierwszy) > 420.0 * s && i > 0 {
                let p = v[i - 1];
                skok(&mut d, &mut tu, (za(p) + kier * 60.0 * s, ziemia), &[p]);
                u_gory = false;
            }
            if !u_gory && (grunt || i == 0) {
                bieg(&mut d, &mut tu, przed(e) - kier * 80.0 * s);
            }
            for q in stopnie {
                skok(&mut d, &mut tu, q, &[e]);
            }
            u_gory = true;
            if miejsce && nast.is_some_and(|n| n.stoi) && luka >= 110.0 * s {
                skok(&mut d, &mut tu, ladowanie, &[e]);
                u_gory = false;
            }
        }
        // Meta: kawałek za ostatnią przeszkodą, na ziemi.
        let ost = v[v.len() - 1];
        if u_gory {
            let bok = if u.wieza { if tu.0 > (l + r) / 2.0 { r + 75.0 * s } else { l - 75.0 * s } } else { za(ost) + kier * 75.0 * s };
            let y = if self.ust.grawitacja && !(u.kreska && grunt) { podloga(bok) } else { ziemia };
            let na = na_ekranie((bok, y));
            // Przy samej krawędzi ekranu zostaje na górze, a zejdzie sam.
            if (na.0 - bok).abs() < 30.0 * s {
                skok(&mut d, &mut tu, na, &[ost]);
            }
        } else {
            let x = na_ekranie((tu.0 + kier * 70.0 * s, ziemia)).0;
            bieg(&mut d, &mut tu, x);
        }
        (dojscie, d)
    }
    /// Jak wysokim łukiem skoczyć, żeby nie zahaczyć o przeszkodę po drodze.
    fn luk(&self, a: P, b: P, przez: &[&Przeszkoda]) -> f32 {
        let s = self.s;
        let trzeba = przez.iter().flat_map(|e| &e.p).filter_map(|q| {
            let k = (q.0 - a.0) / (b.0 - a.0);
            (0.12..=0.88).contains(&k).then(|| (lerp(a.1, b.1, k) - q.1 + 8.0 * s) / (4.0 * k * (1.0 - k)))
        }).fold(0.0, f32::max);
        let wolne = ((a.1 + b.1) / 2.0 - self.ekran_przy(b).y0 - 150.0 * s).max(8.0 * s);
        (34.0 * s + 0.3 * (b.1 - a.1).abs()).max(trzeba).min(300.0 * s).min(wolne)
    }
    /// Zanim ruszy, mówi, co widzi.
    pub(super) fn krok_dojscia_na_tor(&mut self) {
        if self.tor.as_ref().is_some_and(|t| !t.powiedzial) {
            self.powiedz_o_rysunku("tor");
            self.tor.as_mut().unwrap().powiedzial = true;
        }
    }
    pub(super) fn krok_toru(&mut self, dt: f32, c: &mut Cele) {
        self.v = (0.0, 0.0);
        let Some(mut t) = self.tor.take() else { return self.zacznij(Stan::Siedzi, 1.0) };
        t.razem += dt;
        // Ktoś ruszył przeszkody spod łapek.
        // Rozmiar z ustawień: samo wyjście z małego domku, w którym się skulił, niczego nie zmienia.
        let inaczej = t.grawitacja != self.ust.grawitacja || (t.s * self.malowanie.skala() / self.s - 1.0).abs() > 0.02;
        if t.wersja != self.malowanie.wersja || inaczej {
            t.wersja = self.malowanie.wersja;
            // Słoneczko dorysowane obok w niczym nie przeszkadza.
            if inaczej || self.odcisk(&t.ids) != t.odcisk {
                self.tor = Some(t);
                return self.zacznij(Stan::Laduje, 0.8);
            }
        }
        if t.razem > 90.0 {
            self.malowanie.po_torze(&t.ids);
            return self.zacznij(Stan::Laduje, 0.8);
        }
        let Some(p) = t.droga.get(t.etap).copied() else { return self.meta(t) };
        if t.t == 0.0 {
            t.od = (self.x, self.y);
        }
        t.t += dt;
        c.patrz = (0.7, 0.0);
        c.radosc = 0.5;
        let koniec = if let Some(luk) = p.luk {
            let dl = (0.28 + 0.001 * odl(t.od, p.na) / self.s + 0.0005 * luk / self.s).min(1.1);
            c.leci = self.postac().lata() as u8 as f32;
            self.skok_lukiem(t.od, p.na, t.t, dl, luk)
        } else {
            let dal = p.na.0 - self.x;
            let v = 290.0 * self.g.tempo.max(0.6) * (self.s / 0.625).clamp(0.7, 1.6) * (0.35 + t.t * 3.0).min(1.0);
            let krok = (v * dt).min(dal.abs());
            self.kier = if dal < 0.0 { -1.0 } else { 1.0 };
            self.x += krok * self.kier;
            // Sąsiedni monitor może kończyć się wyżej, a start wypaść parę pikseli obok: wyrównuje w biegu, nie skokiem.
            let y = p.na.1.min(self.ekran_przy((self.x, p.na.1)).y1 - 2.0);
            self.y += (y - self.y).clamp(-0.6 * v * dt, 0.6 * v * dt);
            self.uklad = super::Uklad::default();
            c.ruch = 1.0;
            c.chod = if self.postac().chod() == Chod::Wlasny || self.g.tempo < 0.8 { 1.0 } else { 1.8 };
            self.przebieraj(krok);
            dal.abs() <= krok + 0.01
        };
        if koniec {
            (t.etap, t.t) = (t.etap + 1, 0.0);
            if p.luk.is_some() {
                self.sluch.przy_okazji("skok");
            }
        }
        self.tor = Some(t);
    }
    fn meta(&mut self, t: Tor) {
        self.malowanie.po_torze(&t.ids);
        self.malowanie.odpocznij(los(90.0, 200.0));
        self.zacznij(Stan::Trik(Trik::Podskoki), 1.6);
        self.poza.radosc = 1.0;
        for x in [70.0, 120.0, 170.0] {
            self.znak(Znak::Gwiazdka, x, 60.0);
        }
        self.serca();
        self.powiedz_o_rysunku("tor_meta");
    }
}

#[cfg(test)]
#[path = "tor_testy.rs"]
mod testy;

#[cfg(test)]
#[path = "tor_proby.rs"]
mod proby;

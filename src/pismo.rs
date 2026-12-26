//! Czyta słowa napisane ołówkiem. Robi to sam Windows na tym komputerze, bez internetu; gdy nie umie, zostają rysunki.
use crate::{plotno::P, rysunek::{Kreska, czy_slowo, ramka, rzadki}};
use std::sync::atomic::{AtomicBool, Ordering::SeqCst};
use windows::{
    Foundation::{Collections::IIterable, Point},
    UI::Input::Inking::{InkRecognitionTarget, InkRecognizerContainer, InkStrokeBuilder, InkStrokeContainer},
    Win32::System::Com::{COINIT_MULTITHREADED, CoInitializeEx},
};

/// Dłuższy napis nie zmieści się ładnie w dymku.
const NAJDLUZEJ: usize = 24;

/// Litery stoją blisko siebie; płotki w rzędzie, które Windows czyta jako „mam”, dzieli prawie tyle, ile mają wysokości.
fn rozstrzelone(kreski: &[&Kreska]) -> bool {
    let mut v: Vec<(P, P)> = kreski.iter().map(|k| ramka(std::slice::from_ref(*k))).collect();
    v.sort_by(|a, b| a.0.0.total_cmp(&b.0.0));
    let (mut przerwy, mut prawy) = (vec![], f32::MAX);
    for (a, b) in &v {
        if a.0 > prawy {
            przerwy.push(a.0 - prawy);
        }
        prawy = if prawy == f32::MAX { b.0 } else { prawy.max(b.0) };
    }
    przerwy.sort_by(f32::total_cmp);
    let h = v.iter().map(|k| k.1.1).fold(f32::MIN, f32::max) - v.iter().map(|k| k.0.1).fold(f32::MAX, f32::min);
    przerwy.len() >= 2 && przerwy[przerwy.len() / 2] > 0.65 * h
}
/// Same litery podobne do płotków, namiocików i patyków; KOT pisany szeroko to dalej kot.
fn jak_przeszkody(t: &str) -> bool {
    t.to_uppercase().chars().filter(|c| c.is_alphanumeric()).all(|c| "AXMNVWUHIO01".contains(c))
}
fn czytaj(co: &InkRecognizerContainer, kreski: &[&Kreska]) -> windows::core::Result<String> {
    let (b, s) = (InkStrokeBuilder::new()?, InkStrokeContainer::new()?);
    for k in kreski.iter().filter(|k| k.p.len() > 1) {
        s.AddStroke(&b.CreateStroke(&IIterable::from(k.p.iter().map(|p| Point { X: p.0, Y: p.1 }).collect::<Vec<_>>()))?)?;
    }
    let mut t = vec![];
    for w in co.RecognizeAsync(&s, InkRecognitionTarget::All)?.join()? {
        let s = String::from_utf16_lossy(&w.GetTextCandidates()?.GetAt(0)?);
        // Małe „lol” i „gg” wyglądają dla niego jak liczby.
        t.push(match s.as_str() {
            "101" | "1o1" | "l0l" => "lol".into(),
            "99" => "gg".into(),
            _ => s,
        });
    }
    Ok(t.join(" "))
}
/// Pierwsze czytanie wczytuje słowniki i trwa ze 200 ms, więc robi się je zawczasu, gdy ktoś bierze ołówek.
pub fn rozgrzej() {
    static RAZ: std::sync::Once = std::sync::Once::new();
    RAZ.call_once(|| {
        w_tle(|| czytaj(&InkRecognizerContainer::new()?, &[&Kreska { p: vec![(0.0, 0.0), (0.0, 50.0)], kolor: 0 }]));
    });
}
/// Ostatnie czytanie nie zdążyło i dalej trwa: następne nie ma na co czekać.
static ZAWISL: AtomicBool = AtomicBool::new(false);
/// Osobny wątek: okno ma własny tryb COM, a gdyby Windows się zamyślił, rysowanie nie stanie.
/// Jeden na cały czas: dwa czytania naraz potrafią wywrócić program, a tak następne czeka na poprzednie.
fn w_tle<T: Send + 'static>(f: impl FnOnce() -> T + Send + 'static) -> std::sync::mpsc::Receiver<T> {
    type Praca = Box<dyn FnOnce() + Send>;
    static WATEK: std::sync::LazyLock<std::sync::Mutex<std::sync::mpsc::Sender<Praca>>> = std::sync::LazyLock::new(|| {
        let (daj, wez) = std::sync::mpsc::channel::<Praca>();
        std::thread::spawn(move || {
            let _ = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
            for f in wez {
                f();
                ZAWISL.store(false, SeqCst);
            }
        });
        std::sync::Mutex::new(daj)
    });
    let (daj, wez) = std::sync::mpsc::channel();
    if let Ok(w) = WATEK.lock() {
        let _ = w.send(Box::new(move || _ = daj.send(f())));
    }
    wez
}
/// shortcut: okno czeka tu na wynik ok. 0,1 s po skończonym rysunku; gdyby na słabym komputerze było to widać, czytać w tle.
/// Zabiera z kresek te, które składają się na słowa.
pub fn wyjmij_slowa(kreski: &mut Vec<Kreska>, dpi: f32) -> Vec<(Vec<Kreska>, String)> {
    // Tylu kresek nie ma żadne słowo, a czytanie trwałoby za długo.
    if kreski.len() > 60 || ZAWISL.load(SeqCst) {
        return vec![];
    }
    let v = std::mem::take(kreski);
    let kopia = v.clone();
    let wez = w_tle(move || {
        let mut slowa: Vec<(Vec<usize>, String)> = vec![];
        let Ok(co) = InkRecognizerContainer::new() else { return slowa };
        // Najpierw całe zdanie, a gdy to nie zdanie, pojedyncze słowa.
        for przerwa in [1.5, 0.8] {
            for g in rzadki(&kopia, dpi, przerwa) {
                if slowa.iter().any(|s| s.0.contains(&g[0])) {
                    continue;
                }
                match czytaj(&co, &g.iter().map(|i| &kopia[*i]).collect::<Vec<_>>()) {
                    Ok(t) if czy_slowo(&t) && !(jak_przeszkody(&t) && rozstrzelone(&g.iter().map(|i| &kopia[*i]).collect::<Vec<_>>())) => slowa.push((g, t)),
                    t => {
                        #[cfg(test)]
                        println!("    nie słowo: {t:?}");
                        _ = t;
                    }
                }
            }
        }
        slowa
    });
    let slowa = wez.recv_timeout(std::time::Duration::from_millis(800)).unwrap_or_else(|_| {
        ZAWISL.store(true, SeqCst);
        // Mogło skończyć dokładnie teraz: wtedy nikt już tego nie cofnie.
        wez.try_recv().inspect(|_| ZAWISL.store(false, SeqCst)).unwrap_or_default()
    });
    *kreski = v.iter().enumerate().filter(|(i, _)| slowa.iter().all(|s| !s.0.contains(i))).map(|k| k.1.clone()).collect();
    slowa.into_iter().map(|(g, t)| {
        let t = if t.chars().count() > NAJDLUZEJ { t.chars().take(NAJDLUZEJ - 1).chain(['…']).collect() } else { t };
        (g.iter().map(|i| v[*i].clone()).collect(), t)
    }).collect()
}

#[cfg(test)]
mod testy {
    use super::*;
    /// Zestaw próbny z wierszami `napis:SŁOWO x,y …`: `KSZTALTY=plik cargo test czyta_napisy -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn czyta_napisy() {
        rozgrzej();
        std::thread::sleep(std::time::Duration::from_millis(800));
        let (mut dobrze, mut ile, mut zmyslone, mut rysunkow, mut czasy) = (0, 0, 0, 0, vec![]);
        for l in std::fs::read_to_string(std::env::var("KSZTALTY").unwrap()).unwrap().lines() {
            let (n, r) = l.split_once(' ').unwrap();
            let mut k: Vec<Kreska> = r.split('|').map(|k| Kreska { p: k.split_whitespace().map(|q| { let (x, y) = q.split_once(',').unwrap(); (x.parse().unwrap(), y.parse().unwrap()) }).collect(), kolor: 0 }).collect();
            let t = std::time::Instant::now();
            let slowa: Vec<String> = wyjmij_slowa(&mut k, 1.0).into_iter().map(|s| s.1).collect();
            czasy.push(t.elapsed().as_millis());
            if let Some(n) = n.strip_prefix("napis:") {
                ile += 1;
                let ok = k.is_empty() && slowa.len() == 1 && slowa[0].to_lowercase() == n.to_lowercase();
                dobrze += ok as u32;
                if !ok {
                    println!("  {n}: {slowa:?}, zostało kresek {}", k.len());
                }
            } else {
                rysunkow += 1;
                zmyslone += !slowa.is_empty() as u32;
                if !slowa.is_empty() {
                    println!("  {n} wzięte za {slowa:?}");
                }
            }
        }
        println!("czas: pierwszy {} ms, najdłuższy następny {:?} ms", czasy[0], czasy[1..].iter().max());
        println!("napisy {dobrze}/{ile}, rysunki wzięte za napis {zmyslone}/{rysunkow}");
    }
}

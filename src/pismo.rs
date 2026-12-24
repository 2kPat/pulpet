//! Czyta słowa napisane ołówkiem. Robi to sam Windows na tym komputerze, bez internetu; gdy nie umie, zostają rysunki.
use crate::rysunek::{Kreska, czy_slowo, rzadki};
use windows::{
    Foundation::{Collections::IIterable, Point},
    UI::Input::Inking::{InkRecognitionTarget, InkRecognizerContainer, InkStrokeBuilder, InkStrokeContainer},
    Win32::System::Com::{COINIT_MULTITHREADED, CoIncrementMTAUsage, CoInitializeEx},
};

/// Dłuższy napis nie zmieści się ładnie w dymku.
const NAJDLUZEJ: usize = 24;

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
        // Bez tego Windows zwalnia wszystko zaraz po końcu wątku i następne czytanie zaczyna od zera.
        let _ = unsafe { CoIncrementMTAUsage() };
        w_tle(|| czytaj(&InkRecognizerContainer::new()?, &[&Kreska { p: vec![(0.0, 0.0), (0.0, 50.0)], kolor: 0 }]));
    });
}
/// Osobny wątek: okno ma własny tryb COM, a gdyby Windows się zamyślił, rysowanie nie stanie.
fn w_tle<T: Send + 'static>(f: impl FnOnce() -> T + Send + 'static) -> std::sync::mpsc::Receiver<T> {
    let (daj, wez) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let _ = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
        let _ = daj.send(f());
    });
    wez
}
/// shortcut: okno czeka tu na wynik ok. 0,1 s po skończonym rysunku; gdyby na słabym komputerze było to widać, czytać w tle.
/// Zabiera z kresek te, które składają się na słowa.
pub fn wyjmij_slowa(kreski: &mut Vec<Kreska>, dpi: f32) -> Vec<(Vec<Kreska>, String)> {
    // Tylu kresek nie ma żadne słowo, a czytanie trwałoby za długo.
    if kreski.len() > 60 {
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
                    Ok(t) if czy_slowo(&t) => slowa.push((g, t)),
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
    let slowa = wez.recv_timeout(std::time::Duration::from_millis(800)).unwrap_or_default();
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

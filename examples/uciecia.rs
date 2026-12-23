//! uciecia <id…> – szuka odmian wystających poza płótno 240×240 (gołe i ubrane, nastroje, krok, sztuczka).
use zwierzak::{gatunki, szkielet::*};
fn main() {
    for id in std::env::args().skip(1) {
        for (nazwa, k) in gatunki::znajdz(&id).unwrap().odmiany {
            let mut zle = std::collections::BTreeMap::new();
            for i in 0..60 {
                let t = i as f32 / 60.0;
                for stroj in [Stroj::default(), Stroj::PELNY] {
                    let b = Poza { czas: t * 7.0, stroj, ..Default::default() };
                    for (n, z) in [("stoi", b), ("biegnie", Poza { krok: t * 4.0 % 1.0, ruch: 1.6, radosc: 1.0, ..b }), ("siedzi", Poza { siad: 1.0, radosc: t, ..b }), ("śpi", Poza { sen: 1.0, ..b }), ("zasypia", Poza { sen: t, ..b }), ("smutny", Poza { smutek: t, siad: 1.0, ..b }), ("zły", Poza { zlosc: 1.0, krok: t, ruch: 1.0, ..b }), ("wisi", Poza { wisi: 1.0, ..b }), ("sztuczka", Poza { trik: t, ..b })] {
                        let pm = obraz(0.4, |p| rysuj(p, *k, &z));
                        let w = pm.width() as usize;
                        let px = pm.pixels();
                        if (0..w).any(|j| [j, (w - 1) * w + j, j * w, j * w + w - 1].iter().any(|&q| px[q].alpha() > 90)) {
                            *zle.entry(n).or_insert(0) += 1;
                        }
                    }
                }
            }
            println!("{id} {nazwa}: {zle:?}");
        }
    }
}

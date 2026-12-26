//! Obrazki na stronę internetową: `strona <folder>` zapisuje pasek klatek każdego gatunku i `zwierzaki.json`.
//! `strona <folder> film|muzyka` zapisuje klatki sceny z czterema zwierzakami, 15 na sekundę, bez tła.
//! Klatki: 0-7 krok, 8 stoi, 9 mruga, 10 siedzi, 11 siedzi i mruga, 12-13 cieszy się, 14 spada, 15 tyłem.
use tiny_skia::{Pixmap, PixmapPaint, Transform};
use zwierzak::{
    gatunki,
    jezyk::{self, t},
    media::{Co, Rytm},
    plotno::P,
    silnik::*,
    ustawienia::Ustawienia,
    szkielet::*,
};

const S: f32 = 0.8;
const BRZEG: [f32; 4] = [30.0, 34.0, 30.0, 0.0];

struct Pusto;
impl Swiat for Pusto {
    fn okna(&mut self) -> Vec<Okno> {
        vec![]
    }
    fn ustaw_okno(&mut self, _: isize, _: f32, _: f32) {}
    fn minimalizuj(&mut self, _: isize) {}
    fn ikony(&mut self) -> Vec<Ikona> {
        vec![]
    }
    fn ustaw_ikone(&mut self, _: usize, _: P) {}
    fn ustaw_kursor(&mut self, _: P) {}
}

/// Sceny są na całą szerokość strony, więc rysują się większe niż na pulpicie.
const K: f32 = 1.5;
fn scena(gdzie: &str, co: &str) {
    let muzyka = co == "muzyka";
    let ids = if muzyka { ["lis", "chomik", "smok", "krowka"] } else { ["pies", "slon", "zaba", "papuga"] };
    let e = Prostokat { x0: 0.0, y0: 0.0, x1: 4000.0, y1: 1400.0 };
    let mut stado: Vec<Silnik> = ids
        .iter()
        .map(|id| {
            let ust = Ustawienia { gatunek: (*id).into(), ciekawostki: false, zarty: false, lapie_kursor: false, snieg: false, ..Default::default() };
            Silnik::nowy(ust, Default::default(), 1.55 * K, (1000.0, 1300.0), (3800.0, 1380.0))
        })
        .collect();
    let (w, h, ziemia) = ((1600.0 * K) as u32, (470.0 * K) as u32, 440.0 * K);
    let mut takt = 0.0f32;
    for n in 0..(60 * 60 + 8 * 60) {
        takt += 1.0 / 30.0;
        for (i, z) in stado.iter_mut().enumerate() {
            fastrand::seed((n * 4 + i) as u64);
            z.seans.rytm = muzyka.then_some(Rytm { tempo: 2.0, faza: takt % 1.0 });
            z.krok(&Wejscie { dt: 1.0 / 60.0, kursor: (3900.0, 60.0), lewy: false, bezczynny: 1.0, ekrany: vec![e] }, &mut Pusto);
            if n == 30 + i * 47 {
                z.razem(if muzyka { Co::Muzyka } else { Co::Film });
            }
        }
        let od = if muzyka { 20 * 60 } else { 4 * 60 };
        if n < od || n >= od + 8 * 60 || n % 4 != 0 {
            continue;
        }
        let mut kl = Pixmap::new(w, h).unwrap();
        for (i, z) in stado.iter_mut().enumerate() {
            let k = z.klatka();
            kl.draw_pixmap(((230.0 + i as f32 * 380.0) * K - (OS + MARG[0]) * z.s) as i32, (ziemia - (zwierzak::plotno::ZIEMIA + MARG[1]) * z.s) as i32, k.as_ref(), &PixmapPaint::default(), Transform::identity(), None);
        }
        kl.save_png(format!("{gdzie}/{co}-{:03}.png", (n - od) / 4)).unwrap();
    }
}

fn main() {
    let gdzie = std::env::args().nth(1).unwrap();
    if let Some(co) = std::env::args().nth(2) {
        return scena(&gdzie, &co);
    }
    let mut opis = vec![];
    for g in gatunki::gotowe() {
        let k = g.postac;
        let kica = k.chod() == Chod::Kica;
        let b = Poza { czas: 0.4, kica, patrz: (0.3, 0.0), ..Default::default() };
        let mut klatki: Vec<Poza> = (0..8).map(|i| Poza { krok: i as f32 / 8.0, ruch: 1.0, chod: 1.0, czas: i as f32 * 0.785, patrz: (0.5, 0.0), ..b }).collect();
        klatki.extend([
            b,
            Poza { mrug: 1.0, ..b },
            Poza { siad: 1.0, patrz: (0.0, 0.0), ..b },
            Poza { siad: 1.0, mrug: 1.0, patrz: (0.0, 0.0), ..b },
            Poza { siad: 1.0, radosc: 1.0, czas: 0.2, ..b },
            Poza { siad: 1.0, radosc: 1.0, czas: 0.9, pysk: 0.6, ..b },
            Poza { wisi: 1.0, pysk: 0.7, okragle: true, patrz: (0.0, 0.8), ..b },
            Poza { siad: 1.0, tyl: 1.0, patrz: (0.0, 0.0), ..b },
        ]);
        let obrazy: Vec<Pixmap> = klatki.iter().map(|z| obraz_z(S, BRZEG, |p| rysuj(p, k, z))).collect();
        let (w, h) = (obrazy[0].width(), obrazy[0].height());
        let mut pas = Pixmap::new(w * obrazy.len() as u32, h).unwrap();
        for (i, o) in obrazy.iter().enumerate() {
            pas.draw_pixmap((i as u32 * w) as i32, 0, o.as_ref(), &PixmapPaint::default(), Transform::identity(), None);
        }
        pas.save_png(format!("{gdzie}/{}.png", g.id)).unwrap();
        jezyk::ustaw("en");
        let en = t(g.nazwa);
        jezyk::ustaw("pl");
        opis.push(serde_json::json!({"id": g.id, "pl": g.nazwa, "en": en, "duzy": g.wielkosc, "tempo": g.tempo, "kica": kica, "krok": dlugosc_kroku(k, 1.0, 1.0), "w": w, "h": h, "ziemia": (zwierzak::plotno::ZIEMIA + BRZEG[1]) * S}));
    }
    std::fs::write(format!("{gdzie}/zwierzaki.json"), serde_json::to_string(&opis).unwrap()).unwrap();
}

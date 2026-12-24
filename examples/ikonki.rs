//! Zwierzaki schowane za ikoną pulpitu, bez ruszania pulpitu: `ikonki plik.png [bok ikony] [skala ekranu] [film: id gatunku]`.
//! Zwykle wiersz to gatunek, a kolumny to kolejne kryjówki; z gatunkiem na końcu: jedna zabawa klatka po klatce, z oknem po drodze.
use tiny_skia::{Pixmap, Transform};
use zwierzak::{plotno::*, silnik::*, szkielet::*, ustawienia::Ustawienia};

const W: f32 = 1000.0;
const H: f32 = 560.0;
const OKNO: Prostokat = Prostokat { x0: 560.0, y0: 130.0, x1: 960.0, y1: 430.0 };
struct Atrapa {
    ikona: Skrytka,
    okno: bool,
    klik: bool,
}
impl Swiat for Atrapa {
    fn okna(&mut self) -> Vec<Okno> {
        if self.okno { vec![Okno { id: 1, r: OKNO, powiekszone: false, aktywne: false }] } else { vec![] }
    }
    fn ustaw_okno(&mut self, _: isize, _: f32, _: f32) {}
    fn minimalizuj(&mut self, _: isize) {}
    fn ikony(&mut self) -> Vec<Ikona> {
        vec![]
    }
    fn ustaw_ikone(&mut self, _: usize, _: P) {}
    fn ustaw_kursor(&mut self, _: P) {}
    fn skrytki(&mut self, _: bool) -> Option<Vec<Skrytka>> {
        Some(vec![self.ikona.clone()])
    }
    fn widac_pulpit(&mut self, p: P) -> Option<bool> {
        Some(!self.okno || !OKNO.zawiera(p))
    }
    fn klik(&mut self) -> bool {
        self.klik
    }
}
/// Folder, program i kartka w kwadracie 48×48.
fn ikona(nr: usize, bok: f32) -> Pixmap {
    let mut pm = Pixmap::new(bok as u32, bok as u32).unwrap();
    let mut p = Plotno::nowe(&mut pm, Transform::from_scale(bok / 48.0, bok / 48.0));
    match nr % 3 {
        0 => {
            p.wypelnij(&wielokat(&[(2.0, 9.0), (17.0, 9.0), (21.0, 13.0), (46.0, 13.0), (46.0, 40.0), (2.0, 40.0)]), 0xE3A21A);
            p.wypelnij(&wielokat(&[(2.0, 17.0), (46.0, 17.0), (46.0, 41.0), (2.0, 41.0)]), 0xFFD15C);
        }
        1 => {
            p.wypelnij(&plama(&[(3., 6.), (6., 3.), (42., 3.), (45., 6.), (45., 42.), (42., 45.), (6., 45.), (3., 42.)]), 0x3B6FE0);
            p.elipsa(24.0, 24.0, 11.0, 11.0, 0xFFFFFF);
        }
        _ => {
            p.wypelnij(&wielokat(&[(8.0, 1.0), (31.0, 1.0), (40.0, 10.0), (40.0, 47.0), (8.0, 47.0)]), 0xFFFFFF);
            for y in [16.0, 22.0, 28.0, 34.0] {
                p.linia(&[(14.0, y), (34.0, y)], 2.0, 0x9AA5B1);
            }
        }
    }
    pm
}
fn tapeta(pm: &mut Pixmap) {
    let (w, h) = (pm.width() as f32, pm.height() as f32);
    let mut p = Plotno::nowe(pm, Transform::identity());
    p.wypelnij(&wielokat(&[(0.0, 0.0), (w, 0.0), (w, h), (0.0, h)]), pion(0.0, 0x1C4E8A, h, 0x6FA8D8));
}
fn naloz(pm: &mut Pixmap, k: &Pixmap, x: f32, y: f32) {
    pm.draw_pixmap(x.round() as i32, y.round() as i32, k.as_ref(), &Default::default(), Transform::identity(), None);
}
fn naloz_zwierzaka(pm: &mut Pixmap, z: &Silnik) {
    if z.krycie() > 0.0 {
        let s = z.s * z.glebia();
        naloz(pm, &z.klatka(), z.x - (OS + MARG[0]) * s, z.y - (ZIEMIA + MARG[1]) * s);
    }
}
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let licz = |i: usize, d: f32| a.get(i).map_or(d, |v| v.parse().unwrap());
    let (bok, dpi) = (licz(2, 48.0), licz(3, 1.0));
    let e = Prostokat { x0: 0.0, y0: 0.0, x1: W, y1: H };
    let nowa = |id: &str, nr: usize, x: f32, y: f32| {
        let pm = ikona(nr, bok);
        let maska = pm.pixels().iter().map(|q| q.alpha()).collect();
        let ust = Ustawienia { gatunek: id.into(), domek: false, ..Default::default() };
        let z = Silnik::nowy(ust, Default::default(), dpi, (200.0, 520.0), (900.0, 552.0));
        (z, Atrapa { ikona: Skrytka { r: Prostokat { x0: x, y0: y, x1: x + bok, y1: y + bok }, maska }, okno: false, klik: false }, pm)
    };
    let krok = |z: &mut Silnik, sw: &mut Atrapa, kursor: P| z.krok(&Wejscie { dt: 1.0 / 60.0, kursor, lewy: false, bezczynny: 5.0, ekrany: vec![e] }, sw);
    if let Some(id) = a.get(4) {
        // Film z okna do pulpitu: skok, okno znika, zwierzak wystaje, klik w ikonę.
        let (kol, klatki) = (6, [(156, 5, 18), (300, 12, 3), (420, 5, 15)].into_iter().flat_map(|(od, co, ile)| (0..ile).map(move |i| od + i * co)).collect::<Vec<i32>>());
        for ziarno in 0.. {
            let (mut z, mut sw, ik) = nowa(id, 0, 740.0, 250.0);
            krok(&mut z, &mut sw, (500.0, 300.0));
            fastrand::seed(ziarno);
            z.zabawa(zabawy::CHOWANY);
            let mut ark = Pixmap::new(kol * 400, (klatki.len() as u32).div_ceil(kol) * 226).unwrap();
            let mut za_ikona = false;
            for n in 0..500 {
                sw.okno = n < 290;
                sw.klik = n == 420;
                krok(&mut z, &mut sw, (752.0, 262.0));
                za_ikona |= z.w_glebi();
                let Some(nr) = klatki.iter().position(|k| *k == n) else { continue };
                let mut pm = Pixmap::new(W as u32, H as u32).unwrap();
                tapeta(&mut pm);
                naloz(&mut pm, &ik, 740.0, 250.0);
                if sw.okno {
                    let r = OKNO;
                    let mut p = Plotno::nowe(&mut pm, Transform::identity());
                    p.wypelnij(&wielokat(&[(r.x0, r.y0), (r.x1, r.y0), (r.x1, r.y1), (r.x0, r.y1)]), 0xF4F4F4);
                    p.wypelnij(&wielokat(&[(r.x0, r.y0), (r.x1, r.y0), (r.x1, r.y0 + 30.0), (r.x0, r.y0 + 30.0)]), 0xD0D7DE);
                }
                naloz_zwierzaka(&mut pm, &z);
                let (x, y) = ((nr as u32 % kol * 400) as f32, (nr as u32 / kol * 226) as f32);
                ark.draw_pixmap(0, 0, pm.as_ref(), &tiny_skia::PixmapPaint { quality: tiny_skia::FilterQuality::Bilinear, ..Default::default() }, Transform::from_row(0.396, 0.0, 0.0, 0.396, x, y), None);
            }
            if za_ikona {
                return ark.save_png(&a[1]).unwrap();
            }
        }
    }
    // Trzy razy większe piksele, a po lewej prawdziwy rozmiar.
    let (kratka, ile) = ((bok * 2.6) as u32, 9);
    let gatunki = ["pies", "krolik", "kot", "slon", "pingwin", "zyrafa", "jez", "papuga"];
    let mut ark = Pixmap::new(kratka * 2 * ile, kratka * 2 * gatunki.len() as u32).unwrap();
    tapeta(&mut ark);
    for (w, id) in gatunki.iter().enumerate() {
        let (mut nr, mut ziarno) = (0, 0);
        while nr < ile {
            ziarno += 1;
            let (mut z, mut sw, ik) = nowa(id, nr as usize, 500.0, 200.0);
            fastrand::seed(ziarno);
            krok(&mut z, &mut sw, (500.0, 300.0));
            z.zabawa(zabawy::CHOWANY);
            let t = std::time::Instant::now();
            (0..330).for_each(|_| krok(&mut z, &mut sw, (100.0, 100.0)));
            if !z.w_glebi() {
                assert!(ziarno < 300, "{id}: nigdzie się nie mieści");
                continue;
            }
            if nr == 0 {
                println!("{id}: {:?} na 330 kroków", t.elapsed());
            }
            let mut pm = Pixmap::new(kratka, kratka).unwrap();
            let (x, y) = (500.0 + bok / 2.0 - kratka as f32 / 2.0, 200.0 + bok / 2.0 - kratka as f32 / 2.0);
            naloz(&mut pm, &ik, 500.0 - x, 200.0 - y);
            let s = z.s * z.glebia();
            // Zaokrąglenie jak w okienku, żeby wycięcie trafiło w ikonę.
            let (lx, ly) = ((z.x - (OS + MARG[0]) * s).round(), (z.y - (ZIEMIA + MARG[1]) * s).round());
            naloz(&mut pm, &z.klatka(), lx - x.round(), ly - y.round());
            ark.draw_pixmap(0, 0, pm.as_ref(), &Default::default(), Transform::from_row(2.0, 0.0, 0.0, 2.0, (nr * kratka * 2) as f32, (w as u32 * kratka * 2) as f32), None);
            nr += 1;
        }
    }
    ark.save_png(&a[1]).unwrap();
}

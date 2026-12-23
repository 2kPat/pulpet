//! Arkusz klatek zabawy bez ruszania pulpitu: `zabawy <id> <nr zabawy> plik.png [ziarno] [co ile s] [od s] [odmiana]`.
use tiny_skia::{Pixmap, Transform};
use zwierzak::{plotno::*, silnik::*, szkielet::*, ustawienia::Ustawienia};

const OKNO: Prostokat = Prostokat { x0: 330.0, y0: 230.0, x1: 720.0, y1: 460.0 };
const E: Prostokat = Prostokat { x0: 0.0, y0: 0.0, x1: 1000.0, y1: 560.0 };
struct Atrapa;
impl Swiat for Atrapa {
    fn okna(&mut self) -> Vec<Okno> {
        vec![Okno { id: 1, r: OKNO, powiekszone: false, aktywne: false }]
    }
    fn ustaw_okno(&mut self, _: isize, _: f32, _: f32) {}
    fn minimalizuj(&mut self, _: isize) {}
    fn ikony(&mut self) -> Vec<Ikona> {
        vec![]
    }
    fn ustaw_ikone(&mut self, _: usize, _: P) {}
    fn ustaw_kursor(&mut self, _: P) {}
}

fn scena(z: &Silnik, kursor: P) -> Pixmap {
    let mut pm = Pixmap::new(1000, 580).unwrap();
    pm.fill(tiny_skia::Color::from_rgba8(0x1C, 0x4E, 0x8A, 255));
    let mut p = Plotno::nowe(&mut pm, Transform::identity());
    let r = OKNO;
    p.wypelnij(&wielokat(&[(r.x0, r.y0), (r.x1, r.y0), (r.x1, r.y1), (r.x0, r.y1)]), 0xF4F4F4);
    p.wypelnij(&wielokat(&[(r.x0, r.y0), (r.x1, r.y0), (r.x1, r.y0 + 30.0), (r.x0, r.y0 + 30.0)]), 0xD0D7DE);
    p.wypelnij(&wielokat(&[(0.0, 560.0), (1000.0, 560.0), (1000.0, 580.0), (0.0, 580.0)]), 0x20262E);
    let mut naloz = |k: &Pixmap, x: f32, y: f32| pm.draw_pixmap(x.round() as i32, y.round() as i32, k.as_ref(), &Default::default(), Transform::identity(), None);
    if z.ust.domek {
        let s = z.s * 1.6;
        naloz(&z.klatka_domku(), z.domek.0 - (OS + z.lewy_domku()) * s, z.domek.1 - ZIEMIA * s);
    }
    if let Some(r) = z.rzecz.as_ref().filter(|_| !z.w_rzeczy()) {
        naloz(&r.klatka(z.s), r.x - r.polowa() * z.s, r.y - r.z - r.polowa() * z.s);
    }
    naloz(&z.klatka(), z.x - (OS + MARG[0]) * z.s, z.y - (ZIEMIA + MARG[1]) * z.s);
    if let Some(d) = &z.dymek {
        let k = zwierzak::dymek::rysuj(&d.tekst, 1.2, 0.5, None);
        let (x, y) = (z.x + 10.0 * z.s, z.y - 158.0 * z.s);
        naloz(&k, (x - k.width() as f32 / 2.0).clamp(4.0, 996.0 - k.width() as f32), (y - k.height() as f32).max(2.0));
    }
    Plotno::nowe(&mut pm, Transform::identity()).elipsa(kursor.0, kursor.1, 6.0, 6.0, 0xF25353);
    pm
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let licz = |i: usize, d: f32| a.get(i).map_or(d, |v| v.parse().unwrap());
    fastrand::seed(licz(4, 1.0) as u64);
    let (co_ile, od) = (licz(5, 0.5), licz(6, 0.0));
    let mut ust = Ustawienia { gatunek: a[1].clone(), domek: a[2] == "3", ..Default::default() };
    ust.odmiany.insert(a[1].clone(), licz(7, 0.0) as usize);
    let mut z = Silnik::nowy(ust, Default::default(), 1.6, (230.0, 470.0), (760.0, 552.0));
    z.zabawy.dzien = 20261224;
    z.zima = a[2] == "3";
    // Kursor stoi z boku; `ZWIERZAK_KLIK=sekunda,x,y` klika w podanej chwili (kilka klików po średniku).
    let kliki: Vec<[f32; 3]> = std::env::var("ZWIERZAK_KLIK").unwrap_or_default().split(';').filter(|k| !k.is_empty()).map(|k| {
        let v: Vec<f32> = k.split(',').map(|v| v.parse().unwrap()).collect();
        [v[0], v[1], v[2]]
    }).collect();
    let mut kursor = (930.0, 60.0);
    let mut krok = |z: &mut Silnik, t: f32| {
        for k in kliki.iter().filter(|k| t >= k[0] && t < k[0] + 1.0 / 60.0) {
            kursor = (z.x + k[1] * z.s, z.y + k[2] * z.s);
            println!("klik {:?}: {}", k, z.klik_zabawy(kursor));
        }
        z.krok(&Wejscie { dt: 1.0 / 60.0, kursor, lewy: false, bezczynny: 1.0, ekrany: vec![E] }, &mut Atrapa);
        kursor
    };
    krok(&mut z, -1.0);
    z.zabawa(a[2].parse().unwrap());
    let (kol, ile) = (4, 20);
    let mut ark = Pixmap::new(kol * 480, ile / kol * 280).unwrap();
    let mut t = 0.0;
    for i in 0..ile {
        let mut k = (0.0, 0.0);
        while t <= od + i as f32 * co_ile {
            k = krok(&mut z, t);
            t += 1.0 / 60.0;
        }
        let gladko = tiny_skia::PixmapPaint { quality: tiny_skia::FilterQuality::Bilinear, ..Default::default() };
        let m = Transform::from_scale(0.476, 0.476).post_translate((i % kol * 480) as f32, (i / kol * 280) as f32);
        ark.draw_pixmap(0, 0, scena(&z, k).as_ref(), &gladko, m, None);
    }
    ark.save_png(&a[3]).unwrap();
}

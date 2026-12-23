//! Podgląd scen z silnika bez ruszania prawdziwego pulpitu: `sceny <id> plik.png`.
use tiny_skia::{Pixmap, Transform};
use zwierzak::{plotno::*, silnik::*, szkielet::*, ustawienia::Ustawienia};

struct Atrapa {
    okno: P,
    kursor: P,
}
const W: f32 = 420.0;
impl Swiat for Atrapa {
    fn okna(&mut self) -> Vec<Okno> {
        let (x, y) = self.okno;
        vec![Okno { id: 1, r: Prostokat { x0: x, y0: y, x1: x + W, y1: y + 260.0 }, powiekszone: false, aktywne: false }]
    }
    fn ustaw_okno(&mut self, _: isize, x: f32, y: f32) {
        self.okno = (x, y);
    }
    fn minimalizuj(&mut self, _: isize) {}
    fn ikony(&mut self) -> Vec<Ikona> {
        vec![]
    }
    fn ustaw_ikone(&mut self, _: usize, _: P) {}
    fn ustaw_kursor(&mut self, p: P) {
        self.kursor = p;
    }
}
const E: Prostokat = Prostokat { x0: 0.0, y0: 0.0, x1: 1000.0, y1: 520.0 };

fn rysuj_scene(z: &Silnik, a: &Atrapa, domek: bool) -> Pixmap {
    let mut pm = Pixmap::new(1000, 520).unwrap();
    pm.fill(tiny_skia::Color::from_rgba8(0x1C, 0x4E, 0x8A, 255));
    if domek {
        let s = z.s * 1.6;
        let d = z.klatka_domku();
        pm.draw_pixmap((z.domek.0 - (OS + MARG_DOMKU[0]) * s) as i32, (z.domek.1 - ZIEMIA * s) as i32, d.as_ref(), &Default::default(), Transform::identity(), None);
    } else {
        let mut p = Plotno::nowe(&mut pm, Transform::identity());
        let (x, y) = a.okno;
        p.wypelnij(&wielokat(&[(x, y), (x + W, y), (x + W, y + 260.0), (x, y + 260.0)]), 0xF4F4F4);
        p.wypelnij(&wielokat(&[(x, y), (x + W, y), (x + W, y + 32.0), (x, y + 32.0)]), 0xD0D7DE);
    }
    if let Some(r) = z.rzecz.as_ref().filter(|_| !z.w_rzeczy()) {
        let k = r.klatka(z.s);
        pm.draw_pixmap((r.x - r.polowa() * z.s) as i32, (r.y - r.z - r.polowa() * z.s) as i32, k.as_ref(), &Default::default(), Transform::identity(), None);
    }
    if !z.w_domku() {
        let k = z.klatka();
        pm.draw_pixmap((z.x - (OS + MARG[0]) * z.s) as i32, (z.y - (ZIEMIA + MARG[1]) * z.s) as i32, k.as_ref(), &Default::default(), Transform::identity(), None);
    }
    Plotno::nowe(&mut pm, Transform::identity()).elipsa(a.kursor.0, a.kursor.1, 5.0, 5.0, 0xF25353);
    pm
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let mut klatki = vec![];
    let nowy = |x: f32| {
        let ust = Ustawienia { gatunek: a[1].clone(), stroj: Stroj { czapka: true, ..Default::default() }, ..Default::default() };
        let mut z = Silnik::nowy(ust, Default::default(), 1.6, (x, 400.0), (720.0, 500.0));
        z.zima = true;
        z
    };
    let krok = |z: &mut Silnik, sw: &mut Atrapa, sek: f32| {
        for _ in 0..(sek * 60.0) as u32 {
            let we = Wejscie { dt: 1.0 / 60.0, kursor: sw.kursor, lewy: false, bezczynny: 1.0, ekrany: vec![E] };
            z.krok(&we, sw);
        }
    };
    // Okno: dwa ziarna losowe, żeby trafić na ciągnięcie i na pchanie.
    for ziarno in [1, 2, 3, 4] {
        fastrand::seed(ziarno);
        let (mut z, mut sw) = (nowy(500.0), Atrapa { okno: (300.0, 110.0), kursor: (900.0, 40.0) });
        krok(&mut z, &mut sw, 0.05);
        z.przeciagnij_okno(&mut sw, false);
        let start = sw.okno.0;
        for _ in 0..200 {
            krok(&mut z, &mut sw, 0.05);
            if (sw.okno.0 - start).abs() > 45.0 {
                break;
            }
        }
        krok(&mut z, &mut sw, 0.1);
        klatki.push(rysuj_scene(&z, &sw, false));
    }
    // Bałwan i domek.
    fastrand::seed(5);
    let (mut z, mut sw) = (nowy(300.0), Atrapa { okno: (0.0, 0.0), kursor: (500.0, 60.0) });
    krok(&mut z, &mut sw, 0.05);
    klatki.push(rysuj_scene(&z, &sw, true));
    z.ulep_balwana();
    krok(&mut z, &mut sw, 5.5);
    klatki.push(rysuj_scene(&z, &sw, true));
    z.sniezka();
    krok(&mut z, &mut sw, 0.3);
    z.rzuc();
    krok(&mut z, &mut sw, 0.4);
    klatki.push(rysuj_scene(&z, &sw, true));
    z.do_domku();
    krok(&mut z, &mut sw, 14.0);
    klatki.push(rysuj_scene(&z, &sw, true));
    let mut ark = Pixmap::new(1000, 1040).unwrap();
    let maly = Transform::from_scale(0.5, 0.5);
    let gladko = tiny_skia::PixmapPaint { quality: tiny_skia::FilterQuality::Bilinear, ..Default::default() };
    for (i, k) in klatki.iter().enumerate() {
        ark.draw_pixmap(0, 0, k.as_ref(), &gladko, maly.post_translate((i % 2) as f32 * 500.0, (i / 2) as f32 * 260.0), None);
    }
    ark.save_png(&a[2]).unwrap();
}

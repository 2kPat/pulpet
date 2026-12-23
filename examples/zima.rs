//! Zimowe sceny bez ruszania pulpitu: `zima <id gatunku do odśnieżania>... plik.png`.
use tiny_skia::{Pixmap, Transform};
use zwierzak::{plotno::*, pokrywa::*, silnik::*, szkielet::*, ustawienia::Ustawienia};

struct Atrapa(P);
impl Swiat for Atrapa {
    fn okna(&mut self) -> Vec<Okno> {
        vec![]
    }
    fn ustaw_okno(&mut self, _: isize, _: f32, _: f32) {}
    fn minimalizuj(&mut self, _: isize) {}
    fn ikony(&mut self) -> Vec<Ikona> {
        vec![]
    }
    fn ustaw_ikone(&mut self, _: usize, _: P) {}
    fn ustaw_kursor(&mut self, p: P) {
        self.0 = p;
    }
}
const E: Prostokat = Prostokat { x0: 0.0, y0: 0.0, x1: 1000.0, y1: 520.0 };

fn rysuj(z: &Silnik, domek: bool) -> Pixmap {
    let mut pm = Pixmap::new(1000, 520).unwrap();
    pm.fill(tiny_skia::Color::from_rgba8(0x1C, 0x4E, 0x8A, 255));
    let t = Transform::identity();
    for w in &z.pokrywy {
        if w.rodzaj == Rodzaj::Okno {
            Plotno::nowe(&mut pm, t).wypelnij(&wielokat(&[(w.x0, w.y), (w.x1, w.y), (w.x1, w.y + 150.0), (w.x0, w.y + 150.0)]), 0xF4F4F4);
        }
        let (k, (x, y)) = w.rysuj();
        pm.draw_pixmap(x as i32, y as i32, k.as_ref(), &Default::default(), t, None);
    }
    if domek {
        let s = z.s * 1.6;
        pm.draw_pixmap((z.domek.0 - (OS + MARG_DOMKU[0]) * s) as i32, (z.domek.1 - ZIEMIA * s) as i32, z.klatka_domku().as_ref(), &Default::default(), t, None);
    }
    for b in &z.budowle {
        let (k, (dx, dy)) = b.klatka(z.s);
        pm.draw_pixmap((b.x - dx) as i32, (b.y - dy) as i32, k.as_ref(), &Default::default(), t, None);
    }
    if !z.w_domku() {
        pm.draw_pixmap((z.x - (OS + MARG[0]) * z.s) as i32, (z.y - (ZIEMIA + MARG[1]) * z.s) as i32, z.klatka().as_ref(), &Default::default(), t, None);
    }
    if let Some(r) = z.rzecz.as_ref().filter(|_| !z.w_rzeczy()) {
        let k = r.klatka(z.s);
        pm.draw_pixmap((r.x - r.polowa() * z.s) as i32, (r.y - r.z - r.polowa() * z.s) as i32, k.as_ref(), &Default::default(), t, None);
    }
    pm
}

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let (plik, gatunki) = a.split_last().unwrap();
    let nowy = |id: &str, x: f32| {
        fastrand::seed(4);
        let ust = Ustawienia { gatunek: id.into(), ..Default::default() };
        let mut z = Silnik::nowy(ust, Default::default(), 1.4, (x, 480.0), (760.0, 500.0));
        z.zima = true;
        z
    };
    let krok = |z: &mut Silnik, sw: &mut Atrapa, sek: f32| {
        for _ in 0..(sek * 60.0) as u32 {
            z.krok(&Wejscie { dt: 1.0 / 60.0, kursor: sw.0, lewy: false, bezczynny: 1.0, ekrany: vec![E] }, sw);
        }
    };
    let snieg = |z: &mut Silnik| {
        for (id, rodzaj, x0, x1, y) in [(-1, Rodzaj::Dol, 0.0, 1000.0, 520.0), (7, Rodzaj::Okno, 240.0, 760.0, 300.0)] {
            let mut w = Warstwa::nowa(id, rodzaj, x0, x1, y, z.s);
            w.rosnij(400.0);
            z.pokrywy.push(w);
        }
    };
    let mut klatki = vec![];
    // Bałwan użytkownika: trzy kule, potem strój, potem rozpad.
    let (mut z, mut sw) = (nowy(&gatunki[0], 150.0), Atrapa((500.0, 500.0)));
    snieg(&mut z);
    for (nr, skala) in [3.4f32, 2.4, 1.8].into_iter().enumerate() {
        z.sniezka();
        z.rzecz.as_mut().unwrap().skala = skala;
        sw.0 = (500.0, [470.0, 390.0, 310.0][nr]);
        krok(&mut z, &mut sw, 0.5);
        if nr == 1 {
            klatki.push(rysuj(&z, false));
        }
        z.rzuc();
        krok(&mut z, &mut sw, if nr == 0 { 0.3 } else { 0.06 });
        if nr == 1 {
            klatki.push(rysuj(&z, false));
        }
    }
    krok(&mut z, &mut sw, 2.6);
    klatki.push(rysuj(&z, false));
    z.rozwal_budowle(0);
    krok(&mut z, &mut sw, 0.3);
    klatki.push(rysuj(&z, false));
    // Bałwan przy domku.
    let (mut z, mut sw) = (nowy(&gatunki[0], 250.0), Atrapa((100.0, 100.0)));
    krok(&mut z, &mut sw, 0.1);
    z.rozwal_balwana();
    krok(&mut z, &mut sw, 0.3);
    klatki.push(rysuj(&z, true));
    krok(&mut z, &mut sw, 1.6);
    klatki.push(rysuj(&z, true));
    // Odśnieżanie okna i ziemi.
    for id in gatunki {
        let (mut z, mut sw) = (nowy(id, 200.0), Atrapa((900.0, 60.0)));
        snieg(&mut z);
        z.odsniez(false);
        krok(&mut z, &mut sw, 3.6);
        klatki.push(rysuj(&z, false));
        z.pokrywy.remove(1);
        z.y = 500.0;
        z.odsniez(true);
        krok(&mut z, &mut sw, 5.5);
        klatki.push(rysuj(&z, false));
    }
    let mut ark = Pixmap::new(1500, 260 * klatki.len().div_ceil(3) as u32).unwrap();
    let gladko = tiny_skia::PixmapPaint { quality: tiny_skia::FilterQuality::Bilinear, ..Default::default() };
    for (i, k) in klatki.iter().enumerate() {
        ark.draw_pixmap(0, 0, k.as_ref(), &gladko, Transform::from_scale(0.5, 0.5).post_translate((i % 3) as f32 * 500.0, (i / 3) as f32 * 260.0), None);
    }
    ark.save_png(plik).unwrap();
}

//! Wspólna scena dwóch zwierzaków, prosto z silnika: `para plik.png <a> <b> <scena 0..7> [co_ms] [sympatia] [od_ms] [stroj 0/1] [ziarno] [rozmiar]`; 20 klatek od lewej do prawej.
//! Scena 8: człowiek karmi pierwszego, 9: głaszcze pierwszego.
use tiny_skia::{Pixmap, PixmapPaint, Transform};
use zwierzak::{dymek, plotno::*, silnik::{para::*, *}, szkielet::{OS, Stroj}, ustawienia::Ustawienia};

struct Atrapa;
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
    fn ustaw_kursor(&mut self, _: P) {}
}
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let l = |n: usize, d: f32| a.get(n).map_or(d, |x| x.parse().unwrap());
    fastrand::seed(l(8, 1.0) as u64);
    let e = Prostokat { x0: 0.0, y0: 0.0, x1: 1920.0, y1: 1032.0 };
    let mut z = [(1, 800.0), (2, 1040.0)].map(|(i, x)| {
        let ust = Ustawienia { gatunek: a[i].clone(), ciekawostki: false, zarty: false, domek: false, rozmiar: l(9, 150.0) as u32, stroj: if l(7, 0.0) > 0.0 { Stroj::losowy(10) } else { Stroj::default() }, ..Default::default() };
        let mut z = Silnik::nowy(ust, Default::default(), 1.0, (x, 700.0), (x, 1000.0));
        z.zima = true;
        z
    });
    let mut p = Para::nowa(l(5, na_poczatek(&a[1], &a[2])));
    match l(3, 0.0) as usize {
        8 => z[0].daj(z[0].g.jedzenie[0], None),
        9 => (0..20).for_each(|_| p.poglaskany(0)),
        n => p.popros(n),
    }
    let (szer, wys, co) = (600u32, 280u32, l(4, 400.0) / 1000.0);
    let mut ark = Pixmap::new(szer * 4, wys * 5).unwrap();
    ark.fill(kolor(0xD6E7F3, 1.0));
    let (mut t, czubki) = (0.0, z.each_ref().map(|z| z.czubek()));
    for n in 0..20u32 {
        while t < l(6, 0.0) / 1000.0 + co * n as f32 {
            t += 1.0 / 60.0;
            for z in &mut z {
                z.krok(&Wejscie { dt: 1.0 / 60.0, kursor: (100.0, 100.0), lewy: false, bezczynny: 1.0, ekrany: vec![e] }, &mut Atrapa);
            }
            let [a, b] = &mut z;
            p.krok([a, b], 1.0 / 60.0);
        }
        let mut k = Pixmap::new(szer, wys).unwrap();
        let sr = (z[0].x + z[1].x) / 2.0 - szer as f32 / 2.0;
        let gora = z[0].y.max(z[1].y) - wys as f32 + 40.0;
        let mut rys = |pm: &Pixmap, x: f32, y: f32, opacity: f32| k.draw_pixmap((x - sr) as i32, (y - gora) as i32, pm.as_ref(), &PixmapPaint { opacity, ..Default::default() }, Transform::identity(), None);
        for z in &z {
            if let Some(r) = z.rzecz.as_ref().filter(|_| !z.w_rzeczy()) {
                let pm = r.klatka(z.s);
                rys(&pm, r.x - r.polowa() * z.s, r.y - r.z - r.polowa() * z.s, 1.0);
            }
            rys(&z.klatka(), z.x - (OS + MARG[0]) * z.s, z.y - (ZIEMIA + MARG[1]) * z.s, 1.0);
        }
        let glowy = [0, 1].map(|i| (z[i].x + 10.0 * z[i].s, z[i].y - (czubki[i] + 5.0) * z[i].s));
        for i in 0..2 {
            if let Some(d) = &z[i].dymek {
                // Jak `krok_dymka` w okna.rs.
                let pm = dymek::rysuj(&d.tekst, 1.0, 0.5, None);
                let (w, h) = (pm.width() as f32, pm.height() as f32);
                let (x, dol) = dymek::miejsce((w, h), glowy[i], Some(glowy[1 - i]), &e, 1.0);
                rys(&dymek::rysuj(&d.tekst, 1.0, (glowy[i].0 - x) / w, None), x, dol - h, (d.wiek / 0.16).min(d.zostalo / 0.2).clamp(0.0, 1.0));
            }
        }
        ark.draw_pixmap((n % 4 * szer) as i32, (n / 4 * wys) as i32, k.as_ref(), &PixmapPaint::default(), Transform::identity(), None);
    }
    ark.save_png(&a[0]).unwrap();
}

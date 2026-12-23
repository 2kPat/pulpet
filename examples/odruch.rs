//! Klatki odruchu gatunku: `odruch <id> plik.png [strój] [nr odmiany]`.
use tiny_skia::{Pixmap, Transform};
use zwierzak::{gatunki, silnik::MARG, szkielet::*};
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let k = gatunki::znajdz(&a[1]).unwrap().odmiany[a.get(4).map_or(0, |n| n.parse().unwrap())].1;
    let stroj = if a.get(3).is_some_and(|s| s == "strój") { Stroj::PELNY } else { Stroj::default() };
    let (s, n) = (0.75, 12);
    let (w, h) = ((388.0 * s) as u32, (346.0 * s) as u32);
    let mut ark = Pixmap::new(w * 4, h * 3).unwrap();
    ark.fill(tiny_skia::Color::from_rgba8(0x2A, 0x5C, 0x8C, 255));
    for i in 0..n {
        let f = (i as f32 + 0.5) / n as f32;
        let mut z = Poza { czas: f * k.odruch().1, stroj, ..Default::default() };
        let u = k.ruch_odruchu(f, &mut z);
        z.odruch = f;
        let pm = obraz_z(s, MARG, |p| { u.zastosuj(p); rysuj(p, k, &z) });
        ark.draw_pixmap(((i % 4) * w) as i32, ((i / 4) * h) as i32, pm.as_ref(), &Default::default(), Transform::identity(), None);
    }
    ark.save_png(&a[2]).unwrap();
}

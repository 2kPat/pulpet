//! Ikona pliku programu z rysunku zwierzaka: `cargo run --example ikona` zapisuje dane/ikona.ico.
use tiny_skia::{FillRule, Mask, Paint, PathBuilder, Pixmap, PixmapPaint, Transform};
use zwierzak::{gatunki, plotno::*, szkielet::*};

fn main() {
    let pies = gatunki::znajdz("pies").unwrap().postac;
    let obrazy: Vec<(u32, Vec<u8>)> = [16, 20, 24, 32, 40, 48, 64, 128, 256]
        .map(|bok: u32| {
            let b = bok as f32;
            let s = b / 184.0;
            let mut pm = Pixmap::new(bok, bok).unwrap();
            let mut p = Plotno::nowe(&mut pm, Transform::from_scale(s, s));
            p.przesun(-43.0, -24.0);
            rysuj(&mut p, pies, &Poza::default());
            // Kafelek w kolorze okna; zwierzak wygląda zza jego dolnej krawędzi.
            let (r, k) = (b * 0.22, b * 0.22 * 0.45);
            let mut pb = PathBuilder::new();
            pb.move_to(r, 0.0);
            for (x, y) in [(b, 0.0), (b, b), (0.0, b), (0.0, 0.0)] {
                let (sx, sy) = ((b - 2.0 * x) / b, (b - 2.0 * y) / b);
                let (wx, wy, zx, zy) = if (x == 0.0) == (y == 0.0) { (0.0, sy, sx, 0.0) } else { (sx, 0.0, 0.0, sy) };
                pb.line_to(x + wx * r, y + wy * r);
                pb.cubic_to(x + wx * k, y + wy * k, x + zx * k, y + zy * k, x + zx * r, y + zy * r);
            }
            pb.close();
            let kafel = pb.finish().unwrap();
            let mut paint = Paint { anti_alias: true, ..Default::default() };
            paint.set_color(kolor(0x0F352E, 1.0));
            let mut w = Pixmap::new(bok, bok).unwrap();
            w.fill_path(&kafel, &paint, FillRule::Winding, Transform::identity(), None);
            let mut maska = Mask::new(bok, bok).unwrap();
            maska.fill_path(&kafel, FillRule::Winding, true, Transform::identity());
            w.draw_pixmap(0, 0, naklejka(&pm, (b / 48.0).max(0.6)).as_ref(), &PixmapPaint::default(), Transform::identity(), Some(&maska));
            (bok, w.encode_png().unwrap())
        })
        .into();
    // Format .ico: nagłówek, spis obrazków, obrazki PNG.
    let mut ico = vec![0, 0, 1, 0, obrazy.len() as u8, 0];
    let mut gdzie = 6 + 16 * obrazy.len() as u32;
    for (bok, png) in &obrazy {
        ico.extend([*bok as u8, *bok as u8, 0, 0, 1, 0, 32, 0]);
        ico.extend((png.len() as u32).to_le_bytes());
        ico.extend(gdzie.to_le_bytes());
        gdzie += png.len() as u32;
    }
    obrazy.iter().for_each(|(_, png)| ico.extend(png));
    std::fs::write("dane/ikona.ico", ico).unwrap();
}

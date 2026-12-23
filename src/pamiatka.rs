//! Naklejka: obrazek PNG zwierzaka w jego stroju, z przezroczystym tłem, do wysłania komuś.
use crate::{gatunki, szkielet::*, ustawienia::{self, Ustawienia}};
use std::{io, os::windows::process::CommandExt, path::{Path, PathBuf}, process::Command};
use tiny_skia::{IntRect, Pixmap};

const MARG: [f32; 4] = [76.0, 72.0, 72.0, 34.0];

pub fn obrazek(k: &dyn Postac, stroj: Stroj) -> Pixmap {
    let z = Poza { czas: 0.4, patrz: (0.3, 0.0), siad: 1.0, radosc: 0.35, stroj, ..Default::default() };
    przytnij(&obraz_z(3.0, MARG, |p| rysuj(p, k, &z)))
}

/// Bez pustych brzegów, żeby naklejka nie wisiała w pustym kwadracie.
fn przytnij(pm: &Pixmap) -> Pixmap {
    let w = pm.width();
    let (mut x0, mut y0, mut x1, mut y1) = (w, pm.height(), 0, 0);
    for (i, _) in pm.pixels().iter().enumerate().filter(|(_, q)| q.alpha() > 0) {
        let (x, y) = (i as u32 % w, i as u32 / w);
        (x0, y0, x1, y1) = (x0.min(x), y0.min(y), x1.max(x + 1), y1.max(y + 1));
    }
    IntRect::from_ltrb(x0 as i32, y0 as i32, x1 as i32, y1 as i32).and_then(|r| pm.clone_rect(r)).unwrap_or_else(|| pm.clone())
}

/// Zapisuje kolejny plik w folderze danych i pokazuje go w Eksploratorze.
pub fn zapisz(u: &Ustawienia) -> io::Result<PathBuf> {
    let g = gatunki::znajdz(&u.gatunek).unwrap_or(&gatunki::WSZYSTKIE[0]);
    let folder = ustawienia::folder().join("naklejki");
    std::fs::create_dir_all(&folder)?;
    let plik = wolna_nazwa(&folder, g.id);
    let png = obrazek(g.odmiany[u.odmiana().min(g.odmiany.len() - 1)].1, u.stroj).encode_png().map_err(io::Error::other)?;
    std::fs::write(&plik, png)?;
    let _ = Command::new("explorer").raw_arg(format!("/select,\"{}\"", plik.display())).spawn();
    Ok(plik)
}
fn wolna_nazwa(folder: &Path, id: &str) -> PathBuf {
    (1..).map(|n| folder.join(format!("{id}-{n}.png"))).find(|p| !p.exists()).unwrap()
}

#[cfg(test)]
mod testy {
    use super::*;
    #[test]
    fn naklejka_jest_przycieta_i_calkiem_miesci_zwierzaka() {
        let pm = obrazek(gatunki::WSZYSTKIE[0].odmiany[0].1, Stroj::PELNY);
        let (w, h) = (pm.width() as usize, pm.height() as usize);
        let pusty = |mut i: Box<dyn Iterator<Item = usize>>| i.all(|i| pm.pixels()[i].alpha() == 0);
        assert!(!pusty(Box::new(0..w)) && !pusty(Box::new((h - 1) * w..h * w)));
        assert!(!pusty(Box::new((0..h).map(|y| y * w))) && !pusty(Box::new((0..h).map(|y| y * w + w - 1))));
        assert!(w < 1100 && h < 1000 && w > 300);
    }
}

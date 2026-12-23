//! Śmieszne obrazki, które zwierzak wyciąga zza krawędzi ekranu: spis i rozpakowanie JPEG przez Windows (WIC).
//! Pliki leżą w `dane/obrazki`; `build.rs` wkompilowuje wszystkie, więc dołożenie nowego nie wymaga zmian w kodzie.
use crate::teksty::{self, Worki};
use std::sync::LazyLock;
use tiny_skia::Pixmap;
use windows::Win32::{
    Foundation::E_FAIL,
    Graphics::Imaging::*,
    System::Com::{CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx},
};

// `PLIKI`: pary (id, zawartość pliku).
include!(concat!(env!("OUT_DIR"), "/obrazki.rs"));
static SPIS: &str = include_str!("../dane/obrazki/lista.txt");

pub struct Obrazek {
    pub id: &'static str,
    /// Rozmiar jednej klatki i liczba klatek w siatce; zdjęcie ma jedną.
    pub w: u32,
    pub h: u32,
    pub klatek: u32,
    /// Milisekundy na klatkę.
    pub ms: u32,
    plik: &'static [u8],
}
/// Linia z błędem albo bez pliku po prostu wypada ze spisu.
pub static LISTA: LazyLock<Vec<Obrazek>> = LazyLock::new(|| SPIS.lines().filter_map(z_linii).collect());

fn z_linii(l: &'static str) -> Option<Obrazek> {
    let mut p = l.split('|').map(str::trim);
    let id = p.next()?;
    let mut liczba = || p.next()?.parse().ok();
    let (w, h, klatek, ms) = (liczba()?, liczba()?, liczba()?, liczba()?);
    let plik = PLIKI.iter().find(|q| q.0 == id)?.1;
    (w > 0 && h > 0 && klatek > 0).then_some(Obrazek { id, w, h, klatek, ms, plik })
}

/// Każdy obrazek raz, zanim któryś się powtórzy. Po dołożeniu plików losowanie zaczyna się od nowa, więc nowe trafiają się od razu.
pub fn losowy(worki: &mut Worki) -> Option<&'static Obrazek> {
    let id: Vec<_> = LISTA.iter().map(|o| o.id).collect();
    let id = teksty::losuj(worki, &format!("obrazki{}", id.len()), &id)?;
    LISTA.iter().find(|o| o.id == id)
}

/// Klatki w rozmiarze na ekran; uszkodzony plik daje `None`. Trwa kilkanaście milisekund.
pub fn wczytaj(o: &Obrazek, w: u32, h: u32) -> Option<Vec<Pixmap>> {
    let rozpakuj = || -> windows::core::Result<Vec<Pixmap>> {
        unsafe {
            let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
            let f: IWICImagingFactory = CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER)?;
            let strumien = f.CreateStream()?;
            strumien.InitializeFromMemory(o.plik)?;
            let jpg = f.CreateDecoderFromStream(&strumien, std::ptr::null(), WICDecodeMetadataCacheOnDemand)?.GetFrame(0)?;
            let rgba = f.CreateFormatConverter()?;
            rgba.Initialize(&jpg, &GUID_WICPixelFormat32bppPRGBA, WICBitmapDitherTypeNone, None, 0.0, WICBitmapPaletteTypeCustom)?;
            let siatka = f.CreateBitmapFromSource(&rgba, WICBitmapCacheOnLoad)?;
            let mut rozmiar = (0, 0);
            siatka.GetSize(&mut rozmiar.0, &mut rozmiar.1)?;
            let kolumn = (rozmiar.0 / o.w).max(1);
            // Każda klatka skalowana osobno, żeby na brzegach nie było widać sąsiedniej.
            (0..o.klatek)
                .map(|i| {
                    let klatka = f.CreateBitmapClipper()?;
                    klatka.Initialize(&siatka, &WICRect { X: (i % kolumn * o.w) as i32, Y: (i / kolumn * o.h) as i32, Width: o.w as i32, Height: o.h as i32 })?;
                    let mala = f.CreateBitmapScaler()?;
                    mala.Initialize(&klatka, w, h, WICBitmapInterpolationModeHighQualityCubic)?;
                    let mut pm = Pixmap::new(w, h).ok_or(E_FAIL)?;
                    mala.CopyPixels(std::ptr::null(), w * 4, pm.data_mut())?;
                    Ok(pm)
                })
                .collect()
        }
    };
    rozpakuj().ok()
}

#[cfg(test)]
mod testy {
    use super::*;
    #[test]
    fn kazda_pozycja_ma_plik_o_zgodnych_wymiarach() {
        for l in SPIS.lines().filter(|l| !l.trim().is_empty()) {
            let o = z_linii(l).unwrap_or_else(|| panic!("zła linia albo brak pliku: {l}"));
            assert_eq!(l.split('|').count(), 10, "{l}");
            assert!(o.klatek == 1 || o.ms > 0, "{l}");
            // Klatka poza siatką byłaby błędem WIC.
            assert_eq!(wczytaj(&o, 40, 30).map(|k| k.len()), Some(o.klatek as usize), "{l}");
        }
        for (id, _) in PLIKI {
            assert!(LISTA.iter().any(|o| o.id == *id), "{id}.jpg nie ma na liście");
        }
        let mut id: Vec<_> = LISTA.iter().map(|o| o.id).collect();
        id.sort();
        id.dedup();
        assert_eq!(id.len(), LISTA.len(), "powtórzone id");
    }
    #[test]
    fn uszkodzony_plik_to_brak_obrazka() {
        let zly = |plik| Obrazek { id: "zly", w: 100, h: 100, klatek: 4, ms: 80, plik };
        assert!(wczytaj(&zly(b""), 50, 50).is_none());
        assert!(wczytaj(&zly(b"\xFF\xD8\xFF\xE0 to nie jest zdjecie"), 50, 50).is_none());
        // Mniej klatek, niż obiecuje spis.
        if let Some((_, plik)) = PLIKI.first() {
            assert!(wczytaj(&Obrazek { klatek: 4000, ..zly(plik) }, 50, 50).is_none());
        }
    }
}

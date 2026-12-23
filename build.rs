//! Ikona i dane wersji w pliku programu. Zasoby (.res) składamy sami, bo zestaw GNU nie ma windres;
//! ten sam plik przyjmują rust-lld i link.exe z Visual Studio.
use std::{env, fs, path::PathBuf};

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=dane/ikona.ico");
    let ico = fs::read("dane/ikona.ico").expect("dane/ikona.ico: uruchom `cargo run --example ikona`");
    let mut res = zasob(0, 0, &[]);
    res[16..].fill(0);
    // W zasobach każdy obrazek leży osobno, a spis zamiast miejsca w pliku podaje jego numer.
    let ile = u16::from_le_bytes([ico[4], ico[5]]);
    let mut spis = ico[..6].to_vec();
    for i in 0..ile {
        let wpis = &ico[6 + 16 * i as usize..][..16];
        let [dl, gdzie] = [8, 12].map(|o| u32::from_le_bytes(wpis[o..o + 4].try_into().unwrap()) as usize);
        res.extend(zasob(3, i + 1, &ico[gdzie..][..dl]));
        spis.extend(&wpis[..12]);
        spis.extend((i + 1).to_le_bytes());
    }
    res.extend(zasob(14, 1, &spis));
    res.extend(zasob(16, 1, &wersja()));
    let plik = PathBuf::from(env::var("OUT_DIR").unwrap()).join("zasoby.res");
    fs::write(&plik, res).unwrap();
    println!("cargo:rustc-link-arg-bins={}", plik.display());
    obrazki();
}

/// Tablica wszystkich `dane/obrazki/*.jpg` dla `src/obrazki.rs`.
fn obrazki() {
    println!("cargo:rerun-if-changed=dane/obrazki");
    let folder = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap()).join("dane/obrazki");
    let mut jpg: Vec<_> = fs::read_dir(folder).unwrap().map(|p| p.unwrap().path()).filter(|p| p.extension().is_some_and(|r| r == "jpg")).collect();
    jpg.sort();
    let wpisy: String = jpg.iter().map(|p| format!("({:?}, include_bytes!({p:?})),\n", p.file_stem().unwrap())).collect();
    fs::write(PathBuf::from(env::var("OUT_DIR").unwrap()).join("obrazki.rs"), format!("static PLIKI: &[(&str, &[u8])] = &[{wpisy}];")).unwrap();
}

/// Jeden wpis pliku .res o liczbowym typie i numerze.
fn zasob(typ: u16, numer: u16, dane: &[u8]) -> Vec<u8> {
    let mut w = vec![];
    w.extend((dane.len() as u32).to_le_bytes());
    w.extend(32u32.to_le_bytes());
    for x in [0xFFFF, typ, 0xFFFF, numer, 0, 0, 0x1030, 0x0415, 0, 0, 0, 0] {
        w.extend(u16::to_le_bytes(x));
    }
    w.extend(dane);
    w.resize(w.len().next_multiple_of(4), 0);
    w
}

/// VS_VERSIONINFO: to, co pokazują Właściwości pliku.
fn wersja() -> Vec<u8> {
    let v = env::var("CARGO_PKG_VERSION").unwrap();
    let l: Vec<u32> = v.split(['.', '-']).take(3).map(|x| x.parse().unwrap()).collect();
    let nr = [l[0] << 16 | l[1], l[2] << 16];
    let stale = [0xFEEF04BD, 0x10000, nr[0], nr[1], nr[0], nr[1], 0x3F, 0, 0x40004, 1, 0, 0, 0];
    let stale: Vec<u8> = stale.iter().flat_map(|x: &u32| x.to_le_bytes()).collect();
    let napisy = [("FileDescription", "PulPet, zwierzak na pulpicie"), ("FileVersion", &v), ("InternalName", "PulPet"), ("OriginalFilename", "PulPet.exe"), ("ProductName", "PulPet"), ("ProductVersion", &v)]
        .map(|(k, t)| blok(k, 1, &utf16(t), &[]));
    let tablica = blok("041504B0", 1, &[], &napisy);
    let jezyk = blok("Translation", 0, &[0x15, 0x04, 0xB0, 0x04], &[]);
    blok("VS_VERSION_INFO", 0, &stale, &[blok("StringFileInfo", 1, &[], &[tablica]), blok("VarFileInfo", 1, &[], &[jezyk])])
}
/// Długość wartości tekstowej liczy się w znakach, binarnej w bajtach; wszystko wyrównane do 4 bajtów.
fn blok(klucz: &str, tekst: u16, wartosc: &[u8], dzieci: &[Vec<u8>]) -> Vec<u8> {
    let dl = wartosc.len() as u16 / (1 + tekst);
    let mut w = vec![0, 0];
    w.extend(dl.to_le_bytes());
    w.extend(tekst.to_le_bytes());
    w.extend(utf16(klucz));
    for czesc in std::iter::once(wartosc).chain(dzieci.iter().map(Vec::as_slice)) {
        w.resize(w.len().next_multiple_of(4), 0);
        w.extend(czesc);
    }
    let cale = w.len() as u16;
    w[..2].copy_from_slice(&cale.to_le_bytes());
    w
}
fn utf16(s: &str) -> Vec<u8> {
    s.encode_utf16().chain([0]).flat_map(u16::to_le_bytes).collect()
}

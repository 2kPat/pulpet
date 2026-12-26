//! Plansza z dymkami pomocy komputerowi i oglądania gier: `pomoc plik.png [gatunek]`. Liczby są przykładowe.
use tiny_skia::{Pixmap, PixmapPaint, Transform};
use zwierzak::{dymek::{self, lista::{Wiersz, Znak::{self, *}, rysuj_liste}}, gatunki, plotno::*, szkielet::*, tyl::{kubelek_przod, kubelek_wnetrze}};

const W: u32 = 640;
const H: u32 = 470;
const D: f32 = 1.3;

fn naloz(ark: &mut Pixmap, pm: &Pixmap, x: f32, y: f32) {
    ark.draw_pixmap(x as i32, y as i32, pm.as_ref(), &PixmapPaint::default(), Transform::identity(), None);
}
fn w(znak: Znak, nazwa: &str, wartosc: &str) -> Wiersz {
    Wiersz { znak, nazwa: nazwa.into(), wartosc: wartosc.into() }
}
fn tlo(gra: bool) -> Pixmap {
    let mut pm = Pixmap::new(W, H).unwrap();
    pm.fill(kolor(0xBFD6E6, 1.0));
    let (sz, wy) = (W as f32, H as f32);
    let mut p = Plotno::nowe(&mut pm, Transform::identity());
    if !gra {
        p.wypelnij(&prostokat(sz / 2.0, wy - 14.0, sz / 2.0, 14.0, 0.0), 0xEAF1F6);
        return pm;
    }
    p.wypelnij(&prostokat(sz / 2.0, wy / 2.0, sz / 2.0, wy / 2.0, 0.0), pion(0.0, 0x24405E, wy, 0xD98F6A));
    p.elipsa(470.0, 215.0, 34.0, 34.0, 0xFFE2B0);
    p.plama(&[(-60.0, 300.0), (120.0, 215.0), (300.0, 300.0), (520.0, 235.0), (720.0, 310.0), (720.0, 560.0), (-60.0, 560.0)], 0x3E5568);
    p.plama(&[(-60.0, 390.0), (180.0, 340.0), (420.0, 385.0), (720.0, 335.0), (720.0, 620.0), (-60.0, 620.0)], 0x263B45);
    // Pasek życia i mapka, żeby było widać, że to gra.
    p.wypelnij(&prostokat(110.0, 26.0, 84.0, 8.0, 4.0), 0x1B2A33);
    p.wypelnij(&prostokat(90.0, 26.0, 62.0, 5.0, 3.0), 0xC8473F);
    p.wypelnij(&prostokat(sz - 62.0, 62.0, 44.0, 44.0, 6.0), 0x1B2A33);
    p.elipsa(sz - 72.0, 70.0, 4.0, 4.0, 0xFFCB3D);
    pm
}
/// Zwierzak stoi w `x`, a dymek wyrasta z jego głowy jak w programie.
fn scena(g: &gatunki::Gatunek, z: Poza, kubelek: bool, x: f32, gra: bool, dym: impl Fn(f32) -> Pixmap) -> Pixmap {
    let mut pm = tlo(gra);
    let s = 0.86;
    let k = obraz(s, |p| {
        if kubelek { kubelek_wnetrze(p, 1.0) }
        rysuj(p, g.postac, &z);
        if kubelek { kubelek_przod(p) }
    });
    let ziemia = H as f32 - if gra { 4.0 } else { 30.0 };
    naloz(&mut pm, &k, x - OS * s, ziemia - ZIEMIA * s);
    let gora = (0..k.height()).find(|y| (0..k.width()).any(|x| k.pixel(x, *y).unwrap().alpha() > 128)).unwrap_or(0) as f32;
    let glowa = (x + 10.0 * s, ziemia - ZIEMIA * s + gora - 5.0);
    let q = dym(0.5);
    let lewy = (glowa.0 - q.width() as f32 / 2.0).clamp(8.0, W as f32 - q.width() as f32 - 8.0);
    let q = dym((glowa.0 - lewy) / q.width() as f32);
    naloz(&mut pm, &q, lewy, glowa.1 - q.height() as f32);
    pm
}
fn menu() -> Pixmap {
    let mut pm = Pixmap::new(330, 212).unwrap();
    let mut p = Plotno::nowe(&mut pm, Transform::identity());
    p.wypelnij(&prostokat(165.0, 106.0, 163.0, 104.0, 10.0), 0xFBFCFD);
    p.obrysuj(&prostokat(165.0, 106.0, 163.0, 104.0, 10.0), 1.2, 0xB9C4CC);
    p.wypelnij(&prostokat(165.0, 81.0, 155.0, 23.0, 7.0), 0xFFE9A8);
    for (i, t) in ["Nakarm i napój", "Przewietrz komputer", "Zabawy", "Jak się ma komputer?"].iter().enumerate() {
        // `napis` środkuje, a menu ma wyrównane do lewej.
        let mut n = Pixmap::new(330, 40).unwrap();
        dymek::napis(&mut n, t, 19.0, (165.0, 20.0), 0x14261D);
        let lewy = (0..330).find(|x| (0..40).any(|y| n.pixel(*x, y).unwrap().alpha() > 0)).unwrap();
        naloz(&mut pm, &n, 24.0 - lewy as f32, 12.0 + 49.0 * i as f32);
    }
    pm
}

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let g = gatunki::znajdz(a.get(1).map_or("pies", |s| s)).unwrap();
    let b = Poza { czas: 0.4, patrz: (0.2, 0.0), ..Default::default() };
    let siad = Poza { siad: 1.0, ..b };
    let tyl = Poza { siad: 1.0, tyl: 1.0, ..b };
    let pyta = |t: &'static str| move |o: f32| dymek::rysuj_pytanie(t, D, o, None, dymek::TAK_NIE);
    let mowi = |t: &'static str| move |o: f32| dymek::rysuj(t, D, o, None);
    let lista = |t: &'static str, w: Vec<Wiersz>| move |o: f32| rysuj_liste(t, &w, D, o);
    let mut pierwsza = tlo(false);
    let k = obraz(0.86, |p| rysuj(p, g.postac, &b));
    naloz(&mut pierwsza, &k, 170.0 - OS * 0.86, H as f32 - 30.0 - ZIEMIA * 0.86);
    naloz(&mut pierwsza, &menu(), 270.0, 120.0);
    let sceny = [
        ("1. Klikasz „Przewietrz komputer”", "prawy przycisk na zwierzaku", pierwsza),
        ("2. Rozgląda się i mówi, co widzi", "trwa kilka sekund", scena(g, b, false, 320.0, false, lista("Rozglądam się… 5 z 6", vec![
            w(Uwaga, "Procesor", "71%"), w(Dobrze, "Karta graficzna", "12%"), w(Uwaga, "Pamięć", "14 z 16 GB"), w(Dobrze, "Wolne na dysku C", "212 GB"), w(Teraz, "Ekran", ""), w(Czeka, "Programy", ""),
        ]))),
        ("3. Pyta o jedną rzecz naraz", "najwyżej trzy pytania, każde z powodem", scena(g, siad, false, 320.0, false, pyta("Google Chrome trzyma 6,0 GB pamięci, a wolnej już brakuje. Zamknąć ten program?"))),
        ("4. Przed zamknięciem pyta drugi raz", "tam, gdzie było „Tak”, jest teraz „Zostaw”", scena(g, siad, false, 320.0, false, |o| dymek::rysuj_pytanie("Na pewno zamknąć Google Chrome? Zapisz w nim najpierw wszystko, co ważne.", D, o, None, dymek::PEWNOSC))),
        ("5. Mierzy przed i po", "mówi prawdę, także gdy wyszło mało", scena(g, Poza { radosc: 1.0, ..b }, false, 320.0, false, lista("Przewietrzone! Tyle to dało:", vec![
            w(Dobrze, "Pamięć", "z 14,1 na 8,3 GB"), w(Dobrze, "Procesor", "z 71 na 24%"), w(Dobrze, "Ekran", "z 60 na 165 Hz"),
        ]))),
        ("6. Gdy nic nie trzeba", "nie wymyśla problemów", scena(g, siad, false, 320.0, false, mowi("Wszystko sprawdzone i jest w porządku. Nie mam tu czego poprawiać."))),
        ("7. Sam pyta, gdy długo jest ciężko", "po kilku minutach, rzadko, nie w grze", scena(g, siad, false, 320.0, false, pyta("Komputer od paru minut ciężko sapie. Zobaczyć, co go tak męczy?"))),
        ("8. Inna gra: siada w rogu i ogląda", "kliknięcia lecą do gry, mówi rzadko", scena(g, tyl, true, 130.0, true, mowi("Ładne widoki. Pilnuję popcornu."))),
        ("9. Gra ma ciężko", "w grze jedno zdanie, pytanie dopiero po niej", scena(g, tyl, true, 130.0, true, mowi("Coś w tle zajmuje komputer. Po grze mogę sprawdzić, co to."))),
    ];
    let (odst, nag) = (20u32, 84u32);
    let mut ark = Pixmap::new(3 * W + 4 * odst, 3 * (H + nag) + odst).unwrap();
    ark.fill(kolor(0xF4F1EA, 1.0));
    for (n, (tytul, pod, pm)) in sceny.iter().enumerate() {
        let (x, y) = (odst + n as u32 % 3 * (W + odst), n as u32 / 3 * (H + nag));
        let cx = (x + W / 2) as f32;
        dymek::napis(&mut ark, tytul, 25.0, (cx, y as f32 + 32.0), 0x14261D);
        dymek::napis(&mut ark, pod, 18.0, (cx, y as f32 + 62.0), 0x4D5B54);
        naloz(&mut ark, pm, x as f32, (y + nag) as f32);
    }
    ark.save_png(&a[0]).unwrap();
}

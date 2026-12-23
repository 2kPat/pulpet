//! Rysunki jedzenia i naczyń z piciem: środek w (0,0), promień do 26, spód na y=22.
use crate::{plotno::*, rzeczy::Rzecz, szkielet::{CIEMNY, kierunek, serce as serduszko}};
use tiny_skia::{Path, PathBuilder};

const WODA: u32 = 0x6CC3F2;
const ZIELEN: u32 = 0x6DB85C;
const CZERWIEN: u32 = 0xE0525C;
const BIEL: u32 = 0xFFFDF6;

pub fn rysuj(p: &mut Plotno, r: Rzecz, czas: f32) {
    p.grupa(|p| match r {
        Rzecz::Siano => siano(p),
        Rzecz::Koperek => koperek(p),
        Rzecz::Marchewka => marchewka(p),
        Rzecz::Bambus => bambus(p),
        Rzecz::Jablko => jablko(p),
        Rzecz::Kosc => {
            p.przesun(0.0, 1.8);
            p.obroc(-32.0, 0.0, 0.0);
            kosc(p, 0xF8E8CE);
        }
        Rzecz::Mieso => mieso(p),
        Rzecz::Rybka => rybka(p),
        Rzecz::Salata => salata(p),
        Rzecz::Mniszek => mniszek(p),
        Rzecz::Krewetka => krewetka(p),
        Rzecz::Slonecznik => slonecznik(p),
        Rzecz::Orzech => orzech(p),
        Rzecz::Jagody => jagody(p),
        Rzecz::Jajko => jajko(p),
        Rzecz::Robaczek => robaczek(p, czas),
        Rzecz::Zoladz => zoladz(p),
        Rzecz::Mucha => mucha(p, czas),
        Rzecz::Groszek => groszek(p),
        Rzecz::Papryka => papryka(p),
        Rzecz::Ogorek => ogorek(p),
        Rzecz::Eukaliptus => eukaliptus(p),
        Rzecz::Arbuz => arbuz(p),
        Rzecz::Banan => banan(p),
        Rzecz::Akacja => akacja(p, czas),
        Rzecz::Ser => ser(p),
        Rzecz::Ziarenka => ziarenka(p),
        Rzecz::Paproc => paproc(p, czas),
        Rzecz::Babeczka => babeczka(p),
        Rzecz::Papryczka => papryczka(p, czas),
        Rzecz::Kora => kora(p),
        Rzecz::Miska => miska(p, czas),
        Rzecz::Fontanna => fontanna(p, czas),
        Rzecz::Poidelko => poidelko(p, czas),
        Rzecz::KubekBambusowy => kubek_bambusowy(p, czas),
        Rzecz::MiskaKamien => miska_kamien(p, czas),
        Rzecz::WiaderkoLodu => wiaderko(p, czas),
        Rzecz::KubekBlaszany => kubek_blaszany(p, czas),
        Rzecz::Spodek => spodek(p, czas),
        Rzecz::Skorupka => skorupka(p, czas),
        Rzecz::Konewka => konewka(p, czas),
        Rzecz::Kokos => kokos(p, czas),
        Rzecz::LiscRosy => lisc_rosy(p, czas),
        Rzecz::Filizanka => filizanka(p, czas),
        Rzecz::Sloik => sloik(p, czas),
        Rzecz::Muszla => muszla(p, czas),
        Rzecz::Szklanka => szklanka(p, czas),
        Rzecz::Czarka => czarka(p, czas),
        Rzecz::Naparstek => naparstek(p, czas),
        Rzecz::Kanka => kanka(p, czas),
        Rzecz::Wiadro => wiadro(p, czas),
        Rzecz::Balia => balia(p, czas),
        Rzecz::Dzban => dzban(p, czas),
        Rzecz::Puchar => puchar(p, czas),
        Rzecz::Tykwa => tykwa(p, czas),
        Rzecz::Koryto => koryto(p, czas),
        Rzecz::WysokaSzklanka => wysoka_szklanka(p, czas),
        Rzecz::Beczulka => beczulka(p, czas),
        Rzecz::KubekZeSlomka => kubek_ze_slomka(p, czas),
        Rzecz::Kociolek => kociolek(p, czas),
        Rzecz::Rog => rog(p, czas),
        Rzecz::TeczowyKielich => teczowy_kielich(p, czas),
        Rzecz::KamiennyKubek => kamienny_kubek(p, czas),
        Rzecz::Kufel => kufel(p, czas),
        Rzecz::Czajniczek => czajniczek(p, czas),
        Rzecz::Pieniek => pieniek(p, czas),
        Rzecz::Butelka => butelka(p, czas),
        Rzecz::Bidon => bidon(p, czas),
        Rzecz::KieliszekNaJajko => kieliszek_na_jajko(p, czas),
        Rzecz::Nakretka => nakretka(p, czas),
        _ => {} // zabawki rysuje `zabawki.rs`
    });
}

// ---- klocki wspólne ----

/// Wielokąt z zaokrąglonymi rogami (wystaje o `r` poza punkty). Tylko kryjące farby.
fn bryla(p: &mut Plotno, punkty: &[P], r: f32, farba: impl Into<Farba>) {
    let (s, f) = (wielokat(punkty), farba.into());
    p.wypelnij(&s, f);
    p.obrysuj(&s, r * 2.0, f);
}
/// Kształt między dwoma łukami z `a` do `b`; `g` i `d` to punkty, przez które łuki przechodzą w połowie.
fn soczewka(a: P, b: P, g: P, d: P) -> Path {
    let k = |q: P| (q.0 * 2.0 - (a.0 + b.0) / 2.0, q.1 * 2.0 - (a.1 + b.1) / 2.0);
    let (g, d) = (k(g), k(d));
    let mut s = PathBuilder::new();
    s.move_to(a.0, a.1);
    s.quad_to(g.0, g.1, b.0, b.1);
    s.quad_to(d.0, d.1, a.0, a.1);
    s.close();
    s.finish().unwrap()
}
fn lisc(p: &mut Plotno, a: P, b: P, szer: f32, k: u32) {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let (nx, ny) = (-dy / dx.hypot(dy) * szer, dx / dx.hypot(dy) * szer);
    let s = lerp_p(a, b, 0.45);
    p.wypelnij(&soczewka(a, b, (s.0 + nx, s.1 + ny), (s.0 - nx, s.1 - ny)), k);
    p.linia(&[a, lerp_p(a, b, 0.75)], 1.0, jasniej(k, 0.4));
}
fn polysk(p: &mut Plotno, punkty: &[P], grubosc: f32) {
    p.linia(punkty, grubosc, alfa(0xFFFFFF, 0.5));
}
/// Otwór naczynia widziany lekko z góry, z falującym płynem.
fn brzeg(p: &mut Plotno, y: f32, rx: f32, ry: f32, k: u32, plyn: u32, czas: f32) {
    p.elipsa(0.0, y, rx, ry, k);
    let (wx, wy) = (rx - 2.0, ry - 1.5);
    p.elipsa(0.0, y, wx, wy, ciemniej(k, 0.3));
    let srodek = elipsa(0.0, y, wx, wy).unwrap();
    p.przytnij(&srodek, |p| {
        p.elipsa(0.0, y + 1.3, wx, wy, pion(y - wy, jasniej(plyn, 0.2), y + wy, plyn));
        let f = (czas * 1.7).sin() * 1.5;
        let g = (czas * 1.7 + 1.0).sin() * 1.5;
        polysk(p, &[(-wx * 0.55 + f, y + 1.4), (-wx * 0.3 + f, y + 0.4), (f, y + 0.6)], 1.3);
        polysk(p, &[(wx * 0.15 + g, y + wy * 0.6), (wx * 0.45 + g, y + wy * 0.35)], 1.2);
    });
}
/// Para: smużki wijące się w górę od `y`.
fn para(p: &mut Plotno, y: f32, czas: f32) {
    for (i, x) in [-6.0_f32, 1.0, 8.0].into_iter().enumerate() {
        let f = |k: f32| (czas * 2.0 + i as f32 * 1.7 + k).sin() * 1.3;
        let h = 11.0 + (czas * 1.3 + i as f32 * 2.0).sin() * 1.5;
        p.linia(&[(x, y), (x + f(1.0), y - h * 0.35), (x - f(2.0), y - h * 0.7), (x + f(3.0), y - h)], 2.2, 0xDDE8EF);
    }
}
/// Bąbelki płynące od `dol` do `gora`, rosną po drodze.
fn babelki(p: &mut Plotno, szer: f32, dol: f32, gora: f32, ile: usize, czas: f32) {
    for i in 0..ile {
        let f = i as f32;
        let t = (czas * 0.35 + f * 0.383).fract();
        let x = ((f * 2.4).sin() * 0.85 + (czas * 3.0 + f).sin() * 0.1) * szer;
        let r = (1.1 + (i % 3) as f32 * 0.5) * (0.6 + t * 0.4);
        p.elipsa(x, lerp(dol, gora, t), r, r, 0xF4FCFF);
    }
}
fn kropla(p: &mut Plotno, x: f32, y: f32, r: f32) {
    p.plama(&[(x, y - r * 1.7), (x + r * 0.9, y), (x, y + r), (x - r * 0.9, y)], WODA);
    p.elipsa(x - r * 0.3, y, r * 0.25, r * 0.35, 0xF4FCFF);
}
/// Słomka w paski od `a` (w płynie) do `b`.
fn slomka(p: &mut Plotno, a: P, b: P, kolory: &[u32]) {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let d = dx.hypot(dy);
    let q = |t: f32, s: f32| (a.0 + (dx * t - dy * s * 2.3) / d, a.1 + (dy * t + dx * s * 2.3) / d);
    p.wypelnij(&wielokat(&[q(0.0, -1.0), q(0.0, 1.0), q(d, 1.0), q(d, -1.0)]), BIEL);
    let mut t = 1.0;
    for k in kolory.iter().cycle() {
        if t + 4.0 >= d {
            break;
        }
        p.wypelnij(&wielokat(&[q(t, -1.0), q(t + 1.6, 1.0), q(t + 4.4, 1.0), q(t + 2.8, -1.0)]), *k);
        t += 5.6;
    }
}
/// Plasterek cytrusa.
fn plaster(p: &mut Plotno, x: f32, y: f32, r: f32) {
    p.elipsa(x, y, r, r, 0xF6B22E);
    p.elipsa(x, y, r * 0.84, r * 0.84, 0xFFF7D6);
    for i in 0..6 {
        let k = i as f32 * std::f32::consts::TAU / 6.0 + 0.3;
        let (s, c) = k.sin_cos();
        p.linia(&[(x + c * r * 0.3, y + s * r * 0.3), (x + c * r * 0.58, y + s * r * 0.58)], r * 0.27, 0xFFD54F);
    }
}
fn kostka(p: &mut Plotno, x: f32, y: f32, r: f32, kat: f32) {
    p.grupa(|p| {
        p.przesun(x, y);
        p.obroc(kat, 0.0, 0.0);
        bryla(p, &[(-r, -r), (r, -r), (r, r), (-r, r)], 1.8, pion(-r, 0xF1FBFF, r, 0xB4E1F7));
        polysk(p, &[(-r * 0.7, r * 0.2), (-r * 0.7, -r * 0.7), (r * 0.2, -r * 0.7)], 1.6);
    });
}
/// Dwoje oczek, rumieńce i uśmiech; `s` = 1 to rozstaw oczu 9.
fn buzia(p: &mut Plotno, x: f32, y: f32, s: f32) {
    for k in [-1.0, 1.0] {
        p.elipsa(x + k * 4.5 * s, y, 2.3 * s, 2.9 * s, CIEMNY);
        p.elipsa(x + k * 4.5 * s - 0.6 * s, y - 1.0 * s, 0.95 * s, 1.1 * s, 0xFFFFFF);
        p.elipsa(x + k * 7.2 * s, y + 3.6 * s, 1.9 * s, 1.3 * s, alfa(0xFF7F7A, 0.65));
    }
    p.linia(&[(x - 1.9 * s, y + 2.8 * s), (x, y + 4.2 * s), (x + 1.9 * s, y + 2.8 * s)], 1.1 * s, CIEMNY);
}

// ---- jedzenie ----

fn kosc(p: &mut Plotno, k: u32) {
    for (dy, k) in [(1.2, ciemniej(k, 0.22)), (-0.8, k)] {
        p.linia(&[(-14.0, dy), (14.0, dy)], 9.5, k);
        for (x, y) in [(-16.0, -5.6), (-16.0, 5.6), (16.0, -5.6), (16.0, 5.6)] {
            p.elipsa(x, y + dy, 6.8, 6.8, k);
        }
    }
    polysk(p, &[(-18.0, -9.0), (-14.5, -9.2)], 2.4);
    polysk(p, &[(-8.0, -3.0), (6.0, -3.0)], 1.8);
}

fn mieso(p: &mut Plotno) {
    p.przesun(2.0, -1.0);
    p.obroc(40.0, 0.0, 0.0);
    let k = 0xF8E8CE;
    p.linia(&[(0.0, 4.0), (0.0, 19.0)], 6.6, pion(6.0, ciemniej(k, 0.3), 14.0, k));
    p.elipsa(-3.8, 21.0, 4.7, 4.7, k);
    p.elipsa(3.8, 21.0, 4.7, 4.7, k);
    let udko = [(0.0, -24.0), (11.0, -20.5), (15.5, -9.5), (11.0, 1.5), (4.0, 8.0), (-4.0, 8.0), (-11.0, 1.5), (-15.5, -9.5), (-11.0, -20.5)];
    p.plama(&udko, promien((-5.0, -14.0), 26.0, 0xEBA05A, 0xB45F36));
    polysk(p, &[(-10.3, -6.5), (-9.8, -13.0), (-5.5, -18.2)], 3.4);
    for (x, y) in [(6.0, -14.0), (8.0, -5.0), (0.5, -2.5)] {
        p.linia(&[(x - 1.8, y - 0.8), (x + 1.8, y + 0.8)], 1.8, 0x9A4C2C);
    }
}

fn marchewka(p: &mut Plotno) {
    p.przesun(-0.5, 3.0);
    p.obroc(34.0, 0.0, 0.0);
    p.skaluj(1.1, 1.03, 0.0, 0.0);
    lisc(p, (-1.0, -10.0), (-14.0, -22.0), 4.6, ciemniej(ZIELEN, 0.12));
    lisc(p, (1.0, -10.0), (13.0, -23.0), 4.6, ciemniej(ZIELEN, 0.12));
    lisc(p, (0.0, -9.0), (0.0, -28.5), 5.0, ZIELEN);
    let k = 0xF98B35;
    let ksztalt = [(0.0, -12.5), (8.5, -10.5), (10.0, -4.0), (6.0, 9.0), (1.4, 21.0), (-1.4, 21.0), (-6.0, 9.0), (-10.0, -4.0), (-8.5, -10.5)];
    p.plama(&ksztalt, pion(-12.0, jasniej(k, 0.15), 22.0, ciemniej(k, 0.1)));
    for (a, b, y) in [(3.5, 8.6, -4.0), (-7.0, -2.5, 3.0), (1.0, 4.8, 9.0)] {
        p.linia(&[(a, y), (b, y - 0.6)], 1.8, ciemniej(k, 0.25));
    }
    polysk(p, &[(-6.3, -2.0), (-6.0, -6.5), (-3.5, -8.8)], 2.4);
}

fn siano(p: &mut Plotno) {
    let k = 0xEBC45A;
    for i in 0..15 {
        // kolejność „w poprzek”, żeby sąsiednie źdźbła nachodziły na siebie nierówno
        let j = i * 4 % 15;
        let t = j as f32 / 7.0 - 1.0;
        let n = (j as f32 * 2.7).sin();
        let kol = [k, ciemniej(k, 0.2), 0xCFC766, jasniej(k, 0.45)][j % 4];
        let dol = (t * 17.0 - n * 2.0, 19.5 - t * t * 2.5 + n);
        p.linia(&[(t * 22.0 + n * 2.0, -20.5 + t * t * 9.0 + n * 3.0), (t * 6.5, -3.0), (t * 5.5, 5.0), dol], 2.9, kol);
    }
    p.linia(&[(-6.5, 0.5), (0.0, 2.2), (6.5, 0.5)], 5.4, CZERWIEN);
    polysk(p, &[(-5.0, -0.2), (-1.0, 0.8)], 1.6);
}

fn koperek(p: &mut Plotno) {
    let (c, j) = (0x63AA4B, 0x8ED063);
    // pęczek pierzastych gałązek: rozwidlone, cienkie igiełki po obu stronach łodyżki
    for (kat, dl, j) in [(-46.0, 27.0, ciemniej(j, 0.1)), (46.0, 27.0, ciemniej(j, 0.1)), (0.0, 34.0, jasniej(j, 0.15)), (-23.0, 32.0, j), (23.0, 32.0, j)] {
        p.grupa(|p| {
            p.przesun(0.0, 11.0);
            p.obroc(kat, 0.0, 0.0);
            for i in 0..6 {
                let t = i as f32 / 5.0;
                let y = -dl * (0.38 + t * 0.52);
                let l = 6.4 - (t - 0.35).abs() * 4.5;
                for s in [-1.0, 1.0] {
                    let q = (s * l * 0.5, y - l * 0.35);
                    p.linia(&[(0.0, y), q, (s * l * 0.75, y - l * 1.05)], 1.5, j);
                    p.linia(&[q, (s * l * 1.15, y - l * 0.4)], 1.5, j);
                }
            }
            p.linia(&[(0.0, 0.0), (0.0, -dl)], 1.8, c);
        });
    }
    for x in [-5.0, 0.0, 5.0] {
        p.linia(&[(0.0, 11.0), (x, 20.5)], 2.6, c);
    }
    p.linia(&[(-3.4, 11.5), (0.0, 12.3), (3.4, 11.5)], 4.2, 0xF4756B);
}

fn bambus(p: &mut Plotno) {
    let k = 0x7FC05A;
    p.obroc(7.0, 0.0, 0.0);
    let mut lodyga = |x: f32, w: f32, kolanka: &[f32], k: u32| {
        for y in kolanka.windows(2) {
            bryla(p, &[(x - w + 1.5, y[0] + 1.8), (x + w - 1.5, y[0] + 1.8), (x + w - 1.5, y[1] - 1.8), (x - w + 1.5, y[1] - 1.8)], 1.5, k);
            p.linia(&[(x + w - 1.6, y[0] + 2.4), (x + w - 1.6, y[1] - 2.4)], 2.4, ciemniej(k, 0.15));
            p.linia(&[(x - w + 2.6, y[0] + 3.4), (x - w + 2.6, y[1] - 3.4)], 2.0, jasniej(k, 0.5));
        }
        for y in &kolanka[1..kolanka.len() - 1] {
            p.linia(&[(x - w + 0.6, *y), (x + w - 0.6, *y)], 2.6, ciemniej(k, 0.28));
        }
        p.elipsa(x, kolanka[0] + 1.0, w - 0.6, 2.0, jasniej(k, 0.6));
    };
    lodyga(8.5, 5.0, &[-9.0, 6.0, 20.0], ciemniej(k, 0.1));
    lodyga(-4.0, 6.5, &[-24.0, -9.0, 7.0, 21.5], k);
    for (a, b, s) in [((0.0, -9.0), (19.0, -21.0), 4.4), ((1.0, -9.0), (22.0, -7.0), 3.8), ((-9.0, 7.0), (-24.0, -3.0), 4.0)] {
        lisc(p, a, b, s, 0x4F9E4A);
    }
}

fn jablko(p: &mut Plotno) {
    p.plama(
        &[(0.0, -10.5), (9.0, -14.5), (19.0, -9.0), (21.0, 3.0), (14.5, 17.0), (6.0, 21.5), (0.0, 20.0), (-6.0, 21.5), (-14.5, 17.0), (-21.0, 3.0), (-19.0, -9.0), (-9.0, -14.5)],
        promien((-7.0, -4.0), 30.0, 0xF7665F, 0xC93445),
    );
    p.elipsa(0.0, -10.0, 6.0, 2.4, 0xA82A3B);
    p.linia(&[(0.0, -10.0), (0.5, -16.0), (-2.5, -22.5)], 3.0, 0x8A5A3A);
    lisc(p, (0.5, -15.0), (17.0, -23.0), 5.0, ZIELEN);
    polysk(p, &[(-14.8, 1.0), (-14.5, -4.5), (-10.5, -9.0)], 3.6);
}

fn rybka(p: &mut Plotno) {
    let k = 0x5FA8DC;
    p.przesun(0.0, 6.0);
    p.plama(&[(-8.0, 0.0), (-17.0, -8.0), (-24.0, -12.0), (-21.0, 0.0), (-24.0, 12.0), (-17.0, 8.0)], ciemniej(k, 0.12));
    p.plama(&[(-4.0, -9.0), (0.0, -19.0), (8.0, -20.0), (13.0, -10.0)], ciemniej(k, 0.12));
    let cialo = plama(&[(-13.0, 0.0), (-6.0, -10.5), (7.0, -14.5), (19.0, -9.0), (24.5, 0.5), (19.0, 10.0), (7.0, 15.0), (-6.0, 10.5)]);
    p.wypelnij(&cialo, pion(-14.0, jasniej(k, 0.15), 8.0, k));
    p.przytnij(&cialo, |p| p.elipsa(8.0, 15.5, 22.0, 11.0, 0xE4F3FA));
    for (x, y) in [(-5.0, -3.5), (1.5, -6.5), (1.5, 0.5)] {
        p.linia(&[(x, y - 2.5), (x - 2.0, y), (x, y + 2.5)], 1.6, jasniej(k, 0.5));
    }
    p.linia(&[(8.0, -8.5), (5.5, -1.0), (8.0, 6.0)], 1.8, ciemniej(k, 0.2));
    p.elipsa(15.0, -3.0, 3.3, 3.9, CIEMNY);
    p.elipsa(14.2, -4.4, 1.3, 1.5, 0xFFFFFF);
    p.elipsa(13.5, 4.0, 2.8, 1.8, alfa(0xFF7F7A, 0.6));
    p.linia(&[(18.5, 4.0), (20.5, 5.0), (22.5, 3.4)], 1.4, CIEMNY);
}

fn falbana(p: &mut Plotno, y: f32, rx: f32, ry: f32, ile: usize, k: u32) {
    p.elipsa(0.0, y, rx, ry, k);
    let b = (rx + ry) * 1.75 / ile as f32;
    for i in 0..ile {
        let (s, c) = ((i as f32 + 0.5) / ile as f32 * std::f32::consts::TAU).sin_cos();
        p.elipsa(c * (rx - b * 0.3), y + s * (ry - b * 0.3), b, b, k);
    }
}
fn salata(p: &mut Plotno) {
    falbana(p, -1.0, 20.0, 18.5, 11, 0x5FAE4A);
    falbana(p, 3.0, 15.0, 14.0, 9, 0x86CB5C);
    falbana(p, 7.0, 9.5, 10.0, 7, 0xB5E27C);
    let z = 0xEFF8D2;
    p.linia(&[(0.0, 19.0), (0.0, 1.0)], 2.6, z);
    for (y, l) in [(13.0, 6.5), (7.0, 5.5)] {
        p.linia(&[(-l, y - 4.5), (0.0, y), (l, y - 4.5)], 1.7, z);
    }
    for s in [-1.0, 1.0] {
        p.linia(&[(s * 13.0, 9.0), (s * 15.0, 0.0), (s * 12.5, -8.0)], 1.7, 0xB5E27C);
    }
}

fn mniszek(p: &mut Plotno) {
    for s in [-1.0, 1.0] {
        p.grupa(|p| {
            p.skaluj(s, 1.0, 0.0, 0.0);
            let zab = [(0.0, 20.5), (8.0, 19.0), (9.5, 21.0), (14.0, 15.5), (17.0, 16.5), (22.5, 5.0), (15.0, 8.0), (13.5, 5.0), (9.0, 11.0), (6.5, 9.0), (3.0, 15.0)];
            bryla(p, &zab, 0.9, if s > 0.0 { ZIELEN } else { ciemniej(ZIELEN, 0.12) });
            p.linia(&[(2.0, 18.0), (11.0, 13.5), (18.0, 8.5)], 1.2, jasniej(ZIELEN, 0.45));
        });
    }
    p.linia(&[(0.0, -6.0), (1.0, 8.0), (0.0, 20.0)], 3.4, 0x8CCB6B);
    for (ile, r, g, k) in [(16, 15.0, 4.6, 0xF5AE1F), (13, 11.0, 4.0, 0xFFCB35), (9, 6.0, 3.4, 0xFFE27A)] {
        for i in 0..ile {
            let (s, c) = (i as f32 / ile as f32 * std::f32::consts::TAU).sin_cos();
            p.linia(&[(0.0, -8.0), (c * r, -8.0 + s * r)], g, k);
        }
    }
    p.elipsa(0.0, -8.0, 3.0, 3.0, 0xF5AE1F);
}

fn krewetka(p: &mut Plotno) {
    let k = 0xFF9273;
    for (a, b) in [((5.0, 16.0), (20.0, 9.0)), ((5.0, 17.0), (22.0, 15.5)), ((5.0, 18.0), (19.0, 21.5))] {
        lisc(p, a, b, 3.4, 0xEE6A58);
    }
    for (a, b) in [((-4.0, 6.0), (3.0, 10.0)), ((-3.0, 2.0), (6.0, 6.0)), ((0.0, -3.0), (9.5, 2.5))] {
        p.linia(&[a, b], 2.0, 0xEE6A58);
    }
    for i in (0..7).rev() {
        let (s, c) = (-40.0 - i as f32 * 37.5_f32).to_radians().sin_cos();
        let r = 10.0 - i as f32 * 0.8;
        p.elipsa(c * 13.0 - 1.0, 2.0 + s * 13.5, r, r, if i % 2 == 0 { k } else { jasniej(k, 0.42) });
    }
    p.plama(&[(4.0, -15.0), (14.0, -15.0), (23.0, -7.0), (15.0, -0.5), (6.0, 0.0)], k);
    p.linia(&[(17.0, -10.0), (22.0, -19.0), (15.0, -24.0)], 1.6, 0xEE6A58);
    p.linia(&[(14.0, -12.0), (15.0, -19.0), (7.0, -23.0)], 1.6, 0xEE6A58);
    p.elipsa(13.0, -8.5, 2.6, 3.1, CIEMNY);
    p.elipsa(12.3, -9.6, 1.0, 1.2, 0xFFFFFF);
    p.elipsa(11.5, -3.6, 2.4, 1.5, alfa(0xE8464F, 0.5));
}

fn slonecznik(p: &mut Plotno) {
    p.linia(&[(0.0, 6.0), (0.0, 20.0)], 4.0, ciemniej(ZIELEN, 0.1));
    lisc(p, (0.0, 20.5), (18.0, 12.0), 5.0, ZIELEN);
    lisc(p, (0.0, 20.5), (-18.0, 12.0), 5.0, ZIELEN);
    for (faza, r, k) in [(0.5, 19.5, 0xEE9A1C), (0.0, 19.5, 0xFFCB38)] {
        for i in 0..9 {
            let (s, c) = ((i as f32 + faza) / 9.0 * std::f32::consts::TAU).sin_cos();
            p.wypelnij(
                &soczewka((c * 4.0, -5.5 + s * 4.0), (c * r, -5.5 + s * r), (c * 12.0 - s * 4.3, -5.5 + s * 12.0 + c * 4.3), (c * 12.0 + s * 4.3, -5.5 + s * 12.0 - c * 4.3)),
                k,
            );
        }
    }
    p.elipsa(0.0, -5.5, 9.6, 9.6, promien((-2.0, -8.0), 13.0, 0x8F5A38, 0x5E3626));
    for (ile, r) in [(8, 6.6), (4, 2.9)] {
        for i in 0..ile {
            let (s, c) = ((i as f32 + 0.5) / ile as f32 * std::f32::consts::TAU).sin_cos();
            p.elipsa(c * r, -5.5 + s * r, 1.25, 1.25, 0xD9A066);
        }
    }
}

fn orzech(p: &mut Plotno) {
    let k = 0xCC8F52;
    p.plama(
        &[(0.0, -18.5), (9.0, -15.5), (17.5, -7.0), (20.0, 5.0), (14.0, 17.0), (0.0, 21.5), (-14.0, 17.0), (-20.0, 5.0), (-17.5, -7.0), (-9.0, -15.5)],
        promien((-6.0, -4.0), 30.0, jasniej(k, 0.2), ciemniej(k, 0.2)),
    );
    let c = ciemniej(k, 0.32);
    for s in [-1.0, 1.0] {
        p.linia(&[(s * 5.5, -11.0), (s * 10.0, -6.0), (s * 8.0, 0.0), (s * 13.5, 4.0)], 1.9, c);
        p.linia(&[(s * 5.5, 5.0), (s * 9.0, 9.0), (s * 6.5, 15.0)], 1.9, c);
        p.linia(&[(s * 14.5, -3.0), (s * 16.5, 1.0)], 1.9, c);
        p.linia(&[(s * 12.5, 10.0), (s * 14.5, 8.5)], 1.9, c);
    }
    p.linia(&[(0.0, -18.0), (1.6, -8.0), (-1.4, 5.0), (0.0, 20.5)], 5.0, jasniej(k, 0.35));
    p.linia(&[(0.0, -17.0), (1.6, -8.0), (-1.4, 5.0), (0.0, 20.0)], 1.7, c);
}

fn jagody(p: &mut Plotno) {
    let k = 0x5E78D0;
    lisc(p, (2.0, -12.0), (22.0, -21.0), 5.4, ZIELEN);
    lisc(p, (-2.0, -12.0), (-18.0, -20.0), 4.6, ciemniej(ZIELEN, 0.12));
    for (x, y) in [(1.0, -5.0), (-11.5, 9.5), (11.5, 10.0)] {
        p.elipsa(x, y, 12.0, 12.0, promien((x - 4.0, y - 4.0), 17.0, jasniej(k, 0.2), 0x3E4C9C));
        for i in 0..5 {
            let (s, c) = (i as f32 / 5.0 * std::f32::consts::TAU - 1.57).sin_cos();
            p.elipsa(x + 1.5 + c * 3.4, y - 1.0 + s * 3.0, 2.0, 1.8, 0x33407F);
        }
        p.elipsa(x + 1.5, y - 1.0, 2.0, 1.8, 0x7F95E0);
        polysk(p, &[(x - 8.3, y + 0.5), (x - 7.8, y - 3.5), (x - 5.0, y - 7.0)], 2.2);
    }
}

fn jajo(x: f32, y: f32, r: f32, h: f32) -> Path {
    plama(&[(0.0, -1.0), (0.62, -0.68), (1.0, 0.15), (0.72, 0.8), (0.0, 1.0), (-0.72, 0.8), (-1.0, 0.15), (-0.62, -0.68)].map(|q| (x + q.0 * r, y + q.1 * h)))
}
fn jajko(p: &mut Plotno) {
    let k = 0xF3CFA6;
    p.wypelnij(&jajo(-7.0, 0.0, 15.5, 21.5), promien((-12.0, -7.0), 30.0, jasniej(k, 0.35), ciemniej(k, 0.18)));
    for (x, y, r) in [(-12.0, -5.0, 1.8), (-4.0, -13.0, 1.5), (-17.0, 5.0, 1.5), (-1.5, -7.0, 1.3), (-13.0, 13.0, 1.6)] {
        p.elipsa(x, y, r, r, 0xC98F62);
    }
    p.grupa(|p| {
        p.obroc(14.0, 9.0, 8.0);
        p.wypelnij(&jajo(9.0, 7.0, 13.5, 15.5), 0xE6D3C2);
        p.wypelnij(&jajo(9.0, 6.4, 12.4, 14.4), BIEL);
        p.elipsa(9.0, 9.0, 7.4, 7.4, promien((7.0, 7.0), 9.0, 0xFFCB45, 0xF7A325));
        polysk(p, &[(4.5, 9.0), (5.4, 6.0), (8.0, 4.6)], 1.8);
    });
}

fn robaczek(p: &mut Plotno, czas: f32) {
    let k = 0x9BD45F;
    let fala = 0.85 + (czas * 3.0).sin() * 0.15;
    let y = |i: f32| 14.0 - (i / 4.0 * 3.14).sin() * 10.5 * fala;
    for i in 0..4 {
        let f = i as f32;
        let x = -18.5 + f * 7.2;
        if i < 2 {
            p.elipsa(x, y(f) + 6.6, 2.8, 2.2, 0xF2A65A);
        }
        p.elipsa(x, y(f), 7.6, 7.6, if i % 2 == 0 { ciemniej(k, 0.14) } else { jasniej(k, 0.3) });
    }
    let g = 5.0 + (czas * 3.0).sin() * 0.8;
    for s in [-1.0, 1.0] {
        let koniec = (11.0 + s * 6.5, g - 21.0 + (czas * 4.0 + s).sin());
        p.linia(&[(11.0 + s * 3.0, g - 9.0), (11.0 + s * 4.0, g - 16.0), koniec], 1.8, ciemniej(k, 0.35));
        p.elipsa(koniec.0, koniec.1, 2.6, 2.6, 0xFF8E7D);
    }
    p.elipsa(12.0, g, 13.0, 12.5, promien((7.0, g - 5.0), 22.0, jasniej(k, 0.3), k));
    buzia(p, 13.0, g + 0.5, 1.2);
}

fn zoladz(p: &mut Plotno) {
    p.obroc(14.0, 0.0, 3.0);
    let (k, c) = (0xD98F4A, 0x8F5D3B);
    p.plama(&[(-13.0, -6.0), (13.0, -6.0), (15.0, 3.0), (9.5, 13.5), (3.5, 19.0), (0.0, 22.0), (-3.5, 19.0), (-9.5, 13.5), (-15.0, 3.0)], promien((-5.0, 2.0), 24.0, jasniej(k, 0.2), ciemniej(k, 0.15)));
    polysk(p, &[(-9.5, 3.0), (-8.0, 9.0), (-5.0, 13.0)], 2.8);
    p.linia(&[(0.0, -16.0), (1.0, -20.0), (4.5, -23.5)], 3.6, ciemniej(c, 0.15));
    let czapka = plama(&[(-18.0, -4.0), (-15.0, -12.5), (0.0, -18.5), (15.0, -12.5), (18.0, -4.0), (9.0, -0.5), (0.0, 0.5), (-9.0, -0.5)]);
    p.wypelnij(&czapka, pion(-18.0, jasniej(c, 0.15), 0.0, c));
    p.przytnij(&czapka, |p| {
        for (y, ile) in [(-13.0, 3), (-8.0, 4), (-3.0, 5)] {
            for i in 0..ile {
                let x = (i as f32 - (ile - 1) as f32 / 2.0) * 7.4;
                p.linia(&[(x - 2.7, y - 1.4), (x, y + 1.0), (x + 2.7, y - 1.4)], 1.7, jasniej(c, 0.38));
            }
        }
    });
}

fn mucha(p: &mut Plotno, czas: f32) {
    let k = 0x6F78B8;
    p.przesun(0.0, (czas * 3.0).sin() * 0.8);
    let trzepot = (czas * 22.0).sin() * 7.0;
    for s in [-1.0, 1.0] {
        p.grupa(|p| {
            p.skaluj(s, 1.0, 0.0, 0.0);
            p.obroc(trzepot, 5.0, 4.0);
            p.plama(&[(4.0, 5.0), (12.0, -10.0), (22.0, -15.0), (25.0, -5.0), (17.0, 6.0)], pion(-15.0, 0xEAF7FF, 6.0, 0xB5DDF3));
            p.linia(&[(8.0, 2.0), (15.0, -5.0), (20.5, -10.0)], 1.3, 0x93C6E4);
        });
        p.linia(&[(s * 6.0, 14.0), (s * 13.0, 15.0), (s * 14.5, 19.5)], 1.9, ciemniej(k, 0.4));
        p.linia(&[(s * 3.0, -14.0), (s * 4.0, -20.0), (s * 8.5, -21.5)], 1.7, ciemniej(k, 0.4));
        p.elipsa(s * 8.5, -21.5, 1.9, 1.9, 0xFFC933);
    }
    let brzuch = elipsa(0.0, 11.0, 10.0, 10.5).unwrap();
    p.wypelnij(&brzuch, ciemniej(k, 0.18));
    p.przytnij(&brzuch, |p| p.linia(&[(-11.0, 14.5), (0.0, 17.0), (11.0, 14.5)], 3.0, jasniej(k, 0.35)));
    p.elipsa(0.0, -3.0, 14.0, 12.5, promien((-4.0, -8.0), 22.0, jasniej(k, 0.25), k));
    for s in [-1.0, 1.0] {
        p.elipsa(s * 7.0, -4.5, 6.6, 7.6, pion(-12.0, 0xC23A55, 4.0, 0xF4758A));
        p.elipsa(s * 7.0 - 1.8, -7.5, 2.4, 2.8, 0xFFFFFF);
        p.elipsa(s * 7.0 + 1.8, -1.5, 1.2, 1.4, 0xFFD3DA);
    }
    p.linia(&[(-2.6, 4.4), (0.0, 6.2), (2.6, 4.4)], 1.5, CIEMNY);
}

fn groszek(p: &mut Plotno) {
    let k = 0x6DB84F;
    p.przesun(0.0, 5.0);
    p.obroc(-18.0, 0.0, 0.0);
    p.linia(&[(20.0, -1.0), (24.0, -5.0), (22.0, -10.0)], 2.8, ciemniej(k, 0.2));
    p.wypelnij(&soczewka((-25.0, -3.0), (23.0, -3.0), (0.0, -10.0), (0.0, 15.0)), ciemniej(k, 0.25));
    for (x, y, r) in [(-14.0, 0.5, 5.4), (13.0, 0.5, 5.4), (-5.0, 1.0, 6.6), (5.0, 1.0, 6.6)] {
        p.elipsa(x, y, r, r, promien((x - 2.0, y - 2.5), r * 1.6, 0xCDF08A, 0x8FD050));
        p.elipsa(x - r * 0.35, y - r * 0.4, 1.5, 1.2, alfa(0xFFFFFF, 0.8));
    }
    p.wypelnij(&soczewka((-25.0, -3.0), (23.0, -3.0), (0.0, 7.0), (0.0, 16.5)), pion(0.0, jasniej(k, 0.2), 16.0, k));
    polysk(p, &[(-9.0, 9.4), (-1.0, 11.4), (7.0, 10.4)], 1.7);
}

fn papryka(p: &mut Plotno) {
    let k = 0xFFB52B;
    for s in [-1.0, 1.0] {
        p.plama(&[(s * 5.0, -14.0), (s * 14.0, -14.0), (s * 19.5, -5.0), (s * 17.0, 10.0), (s * 11.5, 19.5), (s * 4.0, 18.0), (0.0, 0.0)], pion(-14.0, k, 20.0, ciemniej(k, 0.2)));
    }
    p.plama(&[(0.0, -14.0), (7.5, -12.0), (9.5, 0.0), (7.0, 15.0), (0.0, 21.5), (-7.0, 15.0), (-9.5, 0.0), (-7.5, -12.0)], pion(-14.0, jasniej(k, 0.25), 21.0, k));
    p.linia(&[(0.0, -13.0), (0.5, -18.0), (5.0, -22.5)], 5.0, 0x4F9E4A);
    p.plama(&[(-11.0, -12.0), (-5.0, -16.5), (5.0, -16.5), (11.0, -12.0), (5.0, -12.5), (0.0, -9.5), (-5.0, -12.5)], ZIELEN);
    polysk(p, &[(-14.3, 3.0), (-14.8, -4.0), (-12.0, -9.0)], 3.2);
}

fn ogorek(p: &mut Plotno) {
    let k = 0x55A54C;
    p.grupa(|p| {
        p.obroc(-38.0, 0.0, 0.0);
        p.linia(&[(-14.5, -5.0), (0.0, -8.0), (15.0, -5.0)], 18.0, k);
        for (y, a, b) in [(-12.5, -12.0, 9.0), (-7.0, -17.0, 16.0), (-1.5, -14.0, 12.0)] {
            p.linia(&[(a, y + 2.0), ((a + b) / 2.0, y - 0.5), (b, y + 2.0)], 1.7, jasniej(k, 0.4));
        }
    });
    let (x, y) = (10.0, 9.5);
    p.elipsa(x, y, 12.5, 12.5, ciemniej(k, 0.12));
    p.elipsa(x, y, 10.6, 10.6, 0xE2F4B8);
    p.elipsa(x, y, 7.4, 7.4, 0xC5E68F);
    for i in 0..6 {
        p.grupa(|p| {
            p.obroc(i as f32 * 60.0, x, y);
            p.elipsa(x, y - 4.6, 1.1, 2.2, 0xFBFCE6);
        });
    }
}

fn eukaliptus(p: &mut Plotno) {
    let (a, b) = (0x86BFA4, 0xA8D7BF);
    for (x, y, r) in [(-4.0, 12.0, 8.6), (0.0, -1.5, 7.6), (2.5, -13.0, 6.2)] {
        for (s, k) in [(-1.0, a), (1.0, b)] {
            p.grupa(|p| {
                p.przesun(x, y);
                p.obroc(s * -22.0, 0.0, 0.0);
                p.elipsa(s * (r + 1.5), 0.0, r, r * 0.88, k);
                p.linia(&[(0.0, 0.0), (s * r * 1.7, 0.0)], 1.4, jasniej(k, 0.5));
            });
        }
    }
    p.elipsa(5.5, -21.0, 4.0, 4.6, b);
    p.linia(&[(-7.0, 20.5), (-2.0, 6.0), (1.0, -8.0), (4.5, -18.0)], 2.8, 0xA8795A);
}

fn arbuz(p: &mut Plotno) {
    let klin = |s: f32| {
        let q = |x: f32, y: f32| (x * s, -20.0 + (y + 20.0) * s);
        let (l, r, d) = (q(-21.0, 8.0), q(21.0, 8.0), q(0.0, 30.0));
        let mut b = PathBuilder::new();
        b.move_to(0.0, -20.0);
        b.line_to(r.0, r.1);
        b.quad_to(d.0, d.1, l.0, l.1);
        b.close();
        b.finish().unwrap()
    };
    for (s, k) in [(1.0, 0x4F9E4A), (0.9, 0xE2F4B8), (0.82, 0xF5626C)] {
        p.wypelnij(&klin(s), k);
        p.obrysuj(&klin(s), 4.6, k);
    }
    for (x, y) in [(0.0, -10.0), (-5.0, -1.0), (5.5, -0.5), (-10.5, 6.5), (0.0, 8.0), (10.5, 6.5)] {
        p.plama(&[(x, y - 2.3), (x + 1.4, y + 0.6), (x, y + 1.7), (x - 1.4, y + 0.6)], 0x5A2A35);
    }
    polysk(p, &[(-3.5, -12.5), (-8.0, -4.5)], 1.8);
}

fn banan(p: &mut Plotno) {
    let k = 0xFFD54A;
    p.przesun(3.5, 0.6);
    p.skaluj(0.94, 0.96, 0.0, 0.0);
    // Dwa banany z jednej kiści: tylny odchylony wokół ogonka.
    for (kat, k) in [(15.0, ciemniej(k, 0.16)), (0.0, k)] {
        p.grupa(|p| {
            p.obroc(kat, 11.0, -19.0);
            let skorka = plama(&[(7.5, -17.0), (14.0, -18.5), (19.5, -6.0), (17.0, 7.0), (7.0, 17.0), (-7.0, 20.5), (-19.5, 17.5), (-20.0, 13.5), (-9.0, 11.0), (1.0, 5.0), (7.0, -5.0)]);
            p.wypelnij(&skorka, pion(-18.0, jasniej(k, 0.15), 21.0, ciemniej(k, 0.08)));
            p.linia(&[(12.5, -14.0), (14.0, -3.0), (9.0, 8.0), (-2.0, 14.5), (-15.0, 16.0)], 1.8, ciemniej(k, 0.2));
            p.linia(&[(-18.6, 14.8), (-20.2, 16.6)], 4.0, 0x7A5138);
            p.linia(&[(10.5, -17.5), (10.0, -22.5)], 5.0, 0xB98A3C);
        });
    }
    p.linia(&[(8.0, -23.0), (12.5, -23.0)], 4.0, 0x7A5138);
    polysk(p, &[(10.0, -8.0), (8.5, -1.0), (3.5, 6.0)], 2.4);
}

fn akacja(p: &mut Plotno, czas: f32) {
    let k = 0x7DBB57;
    p.przesun(1.0, 3.0);
    p.skaluj(0.85, 0.88, 0.0, 0.0);
    p.linia(&[(-15.0, 20.0), (-7.0, 8.0), (2.0, -3.0), (9.0, -18.0)], 3.0, 0x9A6B4C);
    // Pierzaste liście: pary drobnych listków na cienkiej osi.
    let w = (czas * 1.6).sin() * 1.5;
    for (x, y, kat, dl, k) in [(-10.0, 12.0, 78.0, 25.0, ciemniej(k, 0.12)), (-4.0, 4.0, -62.0, 23.0, ciemniej(k, 0.12)), (2.0, -3.0, 70.0, 23.0, k), (8.0, -15.0, 24.0, 10.0, k), (4.0, -8.0, -40.0, 20.0, k)] {
        p.grupa(|p| {
            p.przesun(x, y);
            p.obroc(kat + w, 0.0, 0.0);
            p.linia(&[(0.0, 0.0), (0.0, -dl + 1.5)], 1.4, ciemniej(k, 0.2));
            let ile = (dl / 4.4) as i32;
            for i in 0..ile {
                let y = -5.0 - i as f32 * 4.3;
                for s in [-1.0, 1.0] {
                    p.grupa(|p| {
                        p.obroc(s * -28.0, 0.0, y);
                        p.elipsa(s * 4.3, y, 3.9, 1.85, if s > 0.0 { jasniej(k, 0.2) } else { k });
                    });
                }
            }
            p.elipsa(0.0, -dl, 1.9, 2.8, jasniej(k, 0.2));
        });
    }
    for (x, y, r) in [(-6.0, -13.0, 5.4), (16.0, 14.0, 4.6)] {
        for i in 0..9 {
            let (s, c) = (i as f32 / 9.0 * std::f32::consts::TAU).sin_cos();
            p.elipsa(x + c * r * 0.8, y + s * r * 0.8, r * 0.36, r * 0.36, 0xF9BE2E);
        }
        p.elipsa(x, y, r * 0.86, r * 0.86, 0xFFDB57);
    }
}

fn ser(p: &mut Plotno) {
    let k = 0xFFC93C;
    let przod = [(-21.5, 4.5), (21.5, -1.5), (21.5, 19.5), (-21.5, 19.5)];
    bryla(p, &[(-21.5, 4.0), (9.0, -15.0), (21.5, -2.0)], 2.4, jasniej(k, 0.42));
    bryla(p, &przod, 2.4, pion(0.0, k, 22.0, ciemniej(k, 0.1)));
    let ciemny = ciemniej(k, 0.24);
    p.przytnij(&wielokat(&[(-24.0, 2.6), (24.0, -3.8), (24.0, 22.0), (-24.0, 22.0)]), |p| {
        for (x, y, r) in [(-11.0, 12.5, 5.2), (4.5, 7.0, 3.6), (13.5, 14.5, 5.0), (1.5, 17.5, 2.6), (22.0, 3.5, 4.2), (-20.5, 20.0, 3.4)] {
            p.elipsa(x, y, r, r, ciemny);
            p.elipsa(x + r * 0.16, y + r * 0.22, r * 0.78, r * 0.74, ciemniej(k, 0.13));
        }
    });
    p.elipsa(7.5, -6.0, 4.4, 2.6, k);
    p.elipsa(-4.5, -1.2, 2.8, 1.5, k);
}

fn ziarenka(p: &mut Plotno) {
    // Kopczyk od dołu do góry: pszenica, słonecznik i proso na zmianę.
    let kolory = [0xF2BE62, 0xD98F45, 0xFFE0A0];
    for (i, (x, y, kat)) in [
        (-18.5, 17.5, -72.0), (18.5, 17.5, 74.0), (-9.0, 16.0, 40.0), (9.5, 16.0, -34.0), (0.0, 16.4, 86.0),
        (-13.5, 9.0, 24.0), (13.0, 8.4, -58.0), (-4.5, 7.4, -28.0), (5.0, 6.6, 62.0),
        (-7.0, -1.6, 66.0), (6.4, -2.4, 18.0), (-0.4, -9.6, -40.0),
    ].into_iter().enumerate() {
        let k = kolory[i * 2 % 3];
        p.grupa(|p| {
            p.przesun(x, y);
            p.obroc(kat, 0.0, 0.0);
            p.plama(&[(0.0, -7.4), (4.2, -1.0), (3.8, 4.4), (0.0, 6.4), (-3.8, 4.4), (-4.2, -1.0)], promien((-1.5, -2.0), 9.0, jasniej(k, 0.2), ciemniej(k, 0.14)));
            p.linia(&[(0.4, -3.6), (0.4, 3.4)], 1.4, ciemniej(k, 0.32));
        });
    }
}

fn paproc(p: &mut Plotno, czas: f32) {
    let k = 0x7CC25A;
    p.obroc((czas * 1.5).sin() * 1.5, 0.0, 22.0);
    p.przesun(1.5, 0.6);
    p.skaluj(0.91, 0.91, 0.0, 0.0);
    // Pastorał: łodyga zwija się w spiralę, a na jej grzbiecie siedzą małe listki.
    let s = (1.0, -7.5);
    let punkt = |i: i32, o: f32| {
        let t = i as f32 / 26.0;
        let a = (180.0 + 590.0 * t).to_radians();
        let r = lerp(13.5, 1.5, t) + o;
        (s.0 + a.cos() * r, s.1 + a.sin() * r)
    };
    for i in 0..13 {
        let q = punkt(i, 5.6);
        let r = lerp(4.2, 2.6, i as f32 / 12.0);
        p.elipsa(q.0, q.1, r, r, if i % 2 == 0 { 0x5EA74B } else { 0x92D06D });
    }
    for (x, y, dx, dl) in [(-12.0, 1.0, -1.0, 8.0), (-10.4, 8.0, -1.0, 10.0), (-9.0, 8.0, 1.0, 12.0), (-7.4, 14.5, -1.0, 11.0), (-6.5, 14.5, 1.0, 14.0)] {
        lisc(p, (x, y), (x + dx * dl, y - 3.6), 2.8, if dx > 0.0 { 0x92D06D } else { 0x5EA74B });
    }
    let mut os = vec![(-4.0, 20.0), (-7.5, 12.0), (-11.0, 2.0)];
    os.extend((0..=26).map(|i| punkt(i, 0.0)));
    p.linia(&os, 6.6, ciemniej(k, 0.18));
    p.linia(&os, 4.2, jasniej(k, 0.2));
}

fn babeczka(p: &mut Plotno) {
    let papierek = 0xF78FA7;
    let kubek = wielokat(&[(-16.5, 3.0), (16.5, 3.0), (12.0, 21.5), (-12.0, 21.5)]);
    p.wypelnij(&kubek, papierek);
    p.przytnij(&kubek, |p| {
        for i in -3..=3 {
            let x = i as f32 * 5.4;
            p.linia(&[(x, 2.0), (x * 0.74, 23.0)], 2.2, jasniej(papierek, 0.42));
        }
        p.elipsa(0.0, 3.0, 19.0, 4.4, ciemniej(papierek, 0.2));
    });
    // Krem w trzech coraz mniejszych falbanach.
    let krem = 0xFFF0D2;
    for (y, rx, ry) in [(0.0, 19.5, 6.6), (-7.5, 14.5, 6.0), (-14.0, 8.8, 5.0)] {
        p.elipsa(0.0, y + 1.6, rx, ry, ciemniej(krem, 0.14));
        p.elipsa(0.0, y, rx, ry, krem);
    }
    let (r, z, n, f) = (0xF4756B, 0x5DBB9B, 0x5E9BE0, 0xB07FD8);
    for (x, y, kat, k) in [(-13.0, 0.0, 30.0, n), (-5.0, 2.4, -50.0, r), (4.0, 0.6, 20.0, z), (12.5, 1.0, -30.0, f), (-8.4, -7.4, -20.0, z), (0.6, -6.0, 60.0, f), (8.6, -8.0, 25.0, r), (-4.0, -14.0, 40.0, n)] {
        p.grupa(|p| {
            p.obroc(kat, x, y);
            p.linia(&[(x - 1.7, y), (x + 1.7, y)], 2.3, k);
        });
    }
    p.linia(&[(1.0, -20.0), (5.0, -25.0)], 1.6, 0x6B8F47);
    p.elipsa(0.4, -18.4, 4.8, 4.6, promien((-1.0, -20.0), 7.0, 0xF7645C, 0xC93142));
    p.elipsa(-1.2, -20.0, 1.3, 1.1, 0xFFFFFF);
}

fn papryczka(p: &mut Plotno, czas: f32) {
    let k = 0xE8453F;
    // Płomyk tańczy przy czubku.
    p.grupa(|p| {
        let f = (czas * 6.0).sin();
        p.przesun(-15.5, 1.0);
        p.skaluj(1.0 - 0.05 * f, 1.0 + 0.08 * f, 0.0, 8.0);
        p.obroc((czas * 4.3).sin() * 4.0, 0.0, 8.0);
        p.plama(&[(1.0, -21.0), (3.4, -12.0), (8.0, -6.0), (7.4, 3.4), (0.0, 8.0), (-7.4, 3.4), (-7.6, -5.0), (-3.6, -9.0)], pion(-20.0, 0xFFB52E, 8.0, 0xF4763B));
        p.plama(&[(0.6, -9.0), (4.0, -1.4), (3.4, 4.0), (0.0, 6.0), (-3.4, 4.0), (-3.4, -1.4)], 0xFFE07A);
    });
    p.plama(&[(8.5, -12.5), (18.0, -14.0), (23.5, -5.0), (21.0, 7.0), (11.0, 17.0), (-5.0, 21.6), (-19.0, 19.0), (-21.5, 15.6), (-10.0, 14.0), (1.0, 8.0), (6.0, -2.0)], pion(-14.0, jasniej(k, 0.1), 22.0, ciemniej(k, 0.18)));
    polysk(p, &[(18.4, -6.0), (16.6, 3.0), (9.0, 11.0)], 2.8);
    p.linia(&[(14.0, -14.0), (13.0, -20.0), (16.0, -24.0)], 4.0, 0x5E9A45);
    p.plama(&[(5.6, -9.0), (8.0, -15.0), (14.0, -17.4), (20.0, -15.4), (23.0, -10.0), (18.0, -11.2), (14.4, -7.8), (10.6, -10.8)], ZIELEN);
}

fn kora(p: &mut Plotno) {
    let k = 0x9A6B4C;
    let drewno = 0xFBE3B4;
    for (a, b) in [((11.0, -10.0), (6.0, -25.0)), ((14.0, -12.0), (18.5, -25.5)), ((1.0, -2.0), (-9.0, -15.0)), ((15.0, -8.0), (25.0, -3.0))] {
        lisc(p, a, b, 3.2, if a.0 > 12.0 { 0x8CC46A } else { 0x6BAA55 });
    }
    // Patyk po skosie; środek obgryziony do jasnego drewna, z karbami po ząbkach.
    p.linia(&[(-17.5, 14.5), (16.0, -11.0)], 13.0, k);
    p.linia(&[(-15.0, 8.8), (12.0, -11.8)], 2.4, jasniej(k, 0.28));
    let (dx, dy) = kierunek((-17.5, 14.5), (16.0, -11.0));
    let q = |t: f32, w: f32| (-17.5 + dx * t - dy * w, 14.5 + dy * t + dx * w);
    p.plama(&[q(12.0, -4.6), q(20.0, -5.4), q(28.0, -4.6), q(30.0, 0.0), q(28.0, 4.6), q(20.0, 5.4), q(12.0, 4.6), q(10.0, 0.0)], drewno);
    for i in 0..4 {
        let t = 13.4 + i as f32 * 4.4;
        p.linia(&[q(t, -3.4), q(t + 1.6, 0.0), q(t, 3.4)], 1.6, ciemniej(drewno, 0.26));
    }
    // Ścięty koniec ze słojem.
    p.grupa(|p| {
        p.przesun(-19.0, 15.7);
        p.obroc(-37.0, 0.0, 0.0);
        p.elipsa(0.0, 0.0, 4.4, 6.4, drewno);
        p.obrysuj(&elipsa(0.0, 0.0, 2.0, 3.2).unwrap(), 1.2, ciemniej(drewno, 0.26));
    });
}

// ---- picie ----

fn miska(p: &mut Plotno, czas: f32) {
    let k = CZERWIEN;
    bryla(p, &[(-17.5, 0.0), (17.5, 0.0), (21.5, 19.0), (-21.5, 19.0)], 3.0, pion(0.0, jasniej(k, 0.1), 22.0, ciemniej(k, 0.15)));
    brzeg(p, -2.0, 21.0, 8.0, jasniej(k, 0.35), WODA, czas);
    p.grupa(|p| {
        p.przesun(0.0, 13.5);
        p.skaluj(0.5, 0.5, 0.0, 0.0);
        kosc(p, 0xFFF1DC);
    });
    polysk(p, &[(-17.5, 7.5), (-19.0, 15.0)], 2.2);
}

fn fontanna(p: &mut Plotno, czas: f32) {
    let k = 0x86D0C2;
    bryla(p, &[(-18.0, 6.0), (18.0, 6.0), (15.5, 19.0), (-15.5, 19.0)], 3.0, pion(5.0, k, 22.0, ciemniej(k, 0.18)));
    brzeg(p, 4.5, 22.0, 6.8, jasniej(k, 0.5), WODA, czas);
    p.linia(&[(0.0, 3.0), (0.0, -12.0)], 5.0, jasniej(k, 0.5));
    for s in [-1.0, 1.0] {
        let luk = [(s * 1.0, -15.0), (s * 7.0, -21.5), (s * 13.0, -13.0), (s * 14.5, 4.0)];
        p.linia(&luk, 3.4, 0x8FD6F8);
        for i in 0..3 {
            let t = (czas * 0.8 + i as f32 / 3.0).fract() * 3.0;
            let n = (t as usize).min(2);
            let q = lerp_p(luk[n], luk[n + 1], t - n as f32);
            p.elipsa(q.0, q.1, 1.6, 1.6, 0xF4FCFF);
        }
        p.elipsa(s * 14.5, 5.0, 3.8, 1.4, 0xF4FCFF);
    }
    for (x, y) in [(-6.5, -12.5), (6.5, -12.5), (-3.6, -10.0), (3.6, -10.0), (0.0, -9.2)] {
        p.elipsa(x, y, 4.2, 3.0, 0xF78FA7);
    }
    p.elipsa(0.0, -13.6, 4.4, 2.6, 0xFFD54F);
    // rybka na ściance
    p.wypelnij(&soczewka((-6.0, 16.0), (5.0, 16.0), (-0.5, 12.4), (-0.5, 19.6)), BIEL);
    bryla(p, &[(4.0, 16.0), (8.0, 13.4), (8.0, 18.6)], 0.6, BIEL);
    p.elipsa(-3.0, 15.4, 0.9, 0.9, ciemniej(k, 0.3));
}

fn poidelko(p: &mut Plotno, czas: f32) {
    // Stojak: bez niego butelka balansowała na dzióbku.
    let d = 0xE3A66A;
    p.linia(&[(-4.0, 19.8), (20.0, 19.8)], 4.4, ciemniej(d, 0.2));
    p.linia(&[(16.0, 18.0), (16.0, -18.0)], 4.6, d);
    p.linia(&[(15.2, 15.0), (15.2, -17.0)], 1.4, jasniej(d, 0.4));
    p.linia(&[(16.0, -11.0), (4.0, -11.0)], 4.0, ciemniej(d, 0.2));
    p.przesun(-2.0, -2.0);
    p.skaluj(0.9, 0.9, 0.0, 0.0);
    p.obroc(14.0, 0.0, 0.0);
    let s = 0xAEB9C6;
    p.linia(&[(0.0, 2.0), (0.0, 11.0), (5.0, 16.5)], 5.0, s);
    p.linia(&[(-1.0, 4.0), (-1.0, 10.5)], 1.5, jasniej(s, 0.7));
    p.elipsa(6.5, 17.5, 4.0, 4.0, promien((5.2, 16.0), 5.2, 0xF6FAFD, 0x8D9AAA));
    bryla(p, &[(-9.0, -21.0), (9.0, -21.0), (9.0, -5.0), (-9.0, -5.0)], 3.5, 0xDDF3FB);
    let y = -15.0 + (czas * 1.7).sin() * 0.5;
    bryla(p, &[(-8.0, y), (8.0, y), (8.0, -4.0), (-8.0, -4.0)], 2.0, pion(y, jasniej(WODA, 0.15), -2.0, 0x4FAAE6));
    babelki(p, 6.0, -5.0, y + 1.0, 5, czas);
    polysk(p, &[(-8.0, -6.0), (-8.0, -19.0)], 2.4);
    bryla(p, &[(-10.0, -2.5), (10.0, -2.5), (6.5, 3.0), (-6.5, 3.0)], 2.0, 0xF4756B);
    polysk(p, &[(-9.0, -2.0), (-2.0, -2.0)], 1.5);
}

fn kubek_bambusowy(p: &mut Plotno, czas: f32) {
    let k = 0x8CC765;
    bryla(p, &[(-14.0, -7.0), (14.0, -7.0), (13.0, 19.5), (-13.0, 19.5)], 2.0, pion(-8.0, k, 22.0, ciemniej(k, 0.15)));
    p.linia(&[(-15.0, 8.0), (0.0, 10.0), (15.0, 8.0)], 3.4, ciemniej(k, 0.25));
    p.linia(&[(-14.5, 6.4), (0.0, 8.4), (14.5, 6.4)], 1.4, jasniej(k, 0.5));
    polysk(p, &[(-11.0, 0.0), (-11.0, 4.0)], 2.6);
    polysk(p, &[(-10.8, 13.0), (-10.4, 17.5)], 2.6);
    brzeg(p, -8.0, 17.0, 6.5, 0xEFF2BE, WODA, czas);
    lisc(p, (13.0, 9.0), (25.0, -5.0), 4.2, 0x4F9E4A);
    lisc(p, (12.0, 9.0), (25.0, 10.0), 3.6, ZIELEN);
}

fn miska_kamien(p: &mut Plotno, czas: f32) {
    let k = 0xA9AFBC;
    p.plama(&[(-23.0, 2.0), (0.0, 0.0), (23.0, 2.0), (23.0, 10.0), (15.0, 20.0), (0.0, 21.5), (-14.0, 20.5), (-22.0, 12.0)], pion(0.0, k, 22.0, ciemniej(k, 0.25)));
    for (x, y, r) in [(-9.0, 14.0, 1.8), (6.0, 16.5, 1.5), (12.0, 11.5, 2.0), (-1.0, 11.0, 1.2)] {
        p.elipsa(x, y, r * 1.3, r, ciemniej(k, 0.28));
    }
    brzeg(p, 1.0, 23.5, 8.0, jasniej(k, 0.35), WODA, czas);
    for (x, y, r) in [(-20.0, 5.0, 4.2), (-15.0, 8.0, 3.8), (-21.0, 10.0, 3.0), (-10.0, 9.0, 2.4)] {
        p.elipsa(x, y, r, r * 0.85, 0x7DB95C);
    }
    p.elipsa(-18.0, 5.0, 1.8, 1.2, 0xA9DA80);
}

fn wiaderko(p: &mut Plotno, czas: f32) {
    let k = 0x5C9BDD;
    p.linia(&[(-17.5, -2.0), (-14.0, -17.0), (0.0, -24.0), (14.0, -17.0), (17.5, -2.0)], 2.6, 0xAEB9C6);
    bryla(p, &[(-16.0, 0.0), (16.0, 0.0), (12.5, 19.5), (-12.5, 19.5)], 2.0, pion(0.0, k, 22.0, ciemniej(k, 0.2)));
    brzeg(p, -1.0, 19.0, 6.5, jasniej(k, 0.5), WODA, czas);
    let f = (czas * 1.7).sin() * 0.7;
    kostka(p, 1.5, -10.0 + f * 0.6, 4.6, 12.0);
    kostka(p, -8.0, -4.5 + f, 4.6, -18.0);
    kostka(p, 9.0, -3.5 - f, 4.4, 24.0);
    for i in 0..3 {
        p.grupa(|p| {
            p.obroc(i as f32 * 60.0, 0.0, 13.0);
            p.linia(&[(0.0, 7.8), (0.0, 18.2)], 1.9, BIEL);
        });
    }
}

fn kubek_blaszany(p: &mut Plotno, czas: f32) {
    let k = 0x3FA796;
    p.przesun(-3.5, 0.0);
    p.linia(&[(13.0, -4.0), (23.0, -4.0), (23.5, 8.0), (13.0, 11.0)], 4.6, ciemniej(k, 0.12));
    bryla(p, &[(-14.0, -9.0), (14.0, -9.0), (14.0, 19.5), (-14.0, 19.5)], 2.0, pion(-9.0, k, 22.0, ciemniej(k, 0.2)));
    for (x, y, r) in [(-8.0, 3.0, 1.4), (-1.0, 8.0, 1.1), (6.0, 2.5, 1.5), (9.5, 11.0, 1.2), (-5.0, 14.0, 1.5), (4.0, 16.0, 1.1), (-11.0, 9.5, 1.0)] {
        p.elipsa(x, y, r, r, 0xF6F3E4);
    }
    brzeg(p, -10.0, 17.2, 6.5, 0xF6F3E4, WODA, czas);
}

fn spodek(p: &mut Plotno, czas: f32) {
    let k = 0xF7B7BF;
    p.plama(&[(-24.0, 9.0), (24.0, 9.0), (15.0, 17.5), (8.0, 21.5), (-8.0, 21.5), (-15.0, 17.5)], ciemniej(k, 0.18));
    p.elipsa(0.0, 7.0, 25.5, 11.0, 0xFFF1E6);
    for i in 0..14 {
        let (s, c) = (i as f32 / 14.0 * std::f32::consts::TAU).sin_cos();
        p.elipsa(c * 22.3, 7.0 + s * 9.0, 2.0, 1.3, k);
    }
    p.przesun(0.0, 7.0);
    brzeg(p, 0.0, 19.0, 7.2, ciemniej(k, 0.05), WODA, czas);
    // kręgi po kropli, która spada na środek
    let t = (czas * 0.6).fract();
    p.obrysuj(&elipsa(0.0, 1.0, 2.0 + t * 11.0, 0.8 + t * 4.0).unwrap(), 1.1, alfa(0xFFFFFF, 0.9 * (1.0 - t)));
    kropla(p, 0.0, -17.0 + t * t * 16.0, 3.0 * (t * 6.0).min(1.0));
}

fn skorupka(p: &mut Plotno, czas: f32) {
    let k = 0xCC8F52; // ten sam kolor co `orzech`
    let lupina = plama(&[(-24.0, -3.0), (0.0, 0.0), (24.0, -3.0), (22.0, 9.0), (14.0, 18.5), (0.0, 21.8), (-14.0, 18.5), (-22.0, 9.0)]);
    p.wypelnij(&lupina, promien((-7.0, 3.0), 32.0, k, ciemniej(k, 0.3)));
    let c = ciemniej(k, 0.38);
    for s in [-1.0, 1.0] {
        p.linia(&[(s * 5.5, 8.5), (s * 9.5, 11.0), (s * 6.0, 14.5), (s * 8.5, 17.5)], 2.0, c);
        p.linia(&[(s * 13.0, 6.5), (s * 15.5, 9.5), (s * 13.0, 13.5)], 2.0, c);
        p.linia(&[(s * 20.0, 3.5), (s * 19.0, 8.0)], 2.0, c);
    }
    p.linia(&[(0.0, 6.0), (1.2, 11.0), (-0.8, 16.0), (0.0, 20.0)], 4.2, jasniej(k, 0.3));
    p.linia(&[(0.0, 6.0), (1.2, 11.0), (-0.8, 16.0), (0.0, 20.0)], 1.5, c);
    // brzeg połówki orzecha jest spiczasty na końcach
    let r = 0xF0CFA0;
    p.plama(&[(-25.5, -4.0), (-14.0, -9.0), (0.0, -11.0), (14.0, -9.0), (25.5, -4.0), (14.0, 3.6), (0.0, 6.4), (-14.0, 3.6)], r);
    p.przesun(0.0, -2.4);
    brzeg(p, 0.0, 20.5, 7.6, r, WODA, czas);
}

fn konewka(p: &mut Plotno, czas: f32) {
    let k = 0xFFC23D;
    let c = ciemniej(k, 0.18);
    p.przesun(-3.0, 0.0);
    p.linia(&[(-10.0, -1.0), (-20.0, 1.0), (-20.0, 12.0), (-11.0, 15.0)], 3.6, c);
    p.linia(&[(-7.0, -5.0), (-6.0, -17.0), (6.0, -17.0), (7.0, -5.0)], 3.6, c);
    p.linia(&[(8.0, 13.0), (15.0, 6.0), (20.0, -7.0)], 6.0, c);
    p.grupa(|p| {
        p.obroc(28.0, 21.0, -9.0);
        bryla(p, &[(16.5, -11.0), (25.5, -11.0), (23.0, -7.0), (19.0, -7.0)], 1.4, k);
    });
    bryla(p, &[(-11.0, -4.0), (11.0, -4.0), (13.0, 19.0), (-13.0, 19.0)], 2.5, pion(-5.0, k, 22.0, c));
    brzeg(p, -5.0, 13.5, 5.0, jasniej(k, 0.5), WODA, czas);
    p.grupa(|p| {
        p.przesun(0.0, 11.0);
        serce(p, 4.6, 0xF4756B);
    });
    for i in 0..3 {
        let t = (czas * 0.8 + i as f32 / 3.0).fract();
        kropla(p, 24.0 + (i % 2) as f32 * 2.6, -3.0 + t * 22.0, 2.4 * (t * 6.0).min((1.0 - t) * 6.0).min(1.0));
    }
}
fn serce(p: &mut Plotno, r: f32, k: u32) {
    let mut b = PathBuilder::new();
    b.move_to(0.0, r);
    b.cubic_to(-r * 1.9, -r * 0.2, -r * 0.8, -r * 1.5, 0.0, -r * 0.45);
    b.cubic_to(r * 0.8, -r * 1.5, r * 1.9, -r * 0.2, 0.0, r);
    b.close();
    p.wypelnij(&b.finish().unwrap(), k);
}

fn kokos(p: &mut Plotno, czas: f32) {
    let k = 0x94623F;
    let lupina = plama(&[(-22.5, 0.0), (0.0, 1.0), (22.5, 0.0), (20.0, 11.0), (11.0, 19.5), (0.0, 21.5), (-11.0, 19.5), (-20.0, 11.0)]);
    p.wypelnij(&lupina, pion(0.0, k, 22.0, ciemniej(k, 0.3)));
    for (x, y) in [(-14.0, 10.0), (-7.0, 15.0), (1.0, 11.5), (8.0, 16.0), (14.0, 10.5)] {
        p.linia(&[(x - 2.2, y), (x + 2.2, y + 0.6)], 1.7, jasniej(k, 0.3));
    }
    p.elipsa(0.0, -1.0, 23.5, 9.0, ciemniej(k, 0.1));
    p.elipsa(0.0, -1.3, 21.6, 7.7, BIEL);
    brzeg(p, -0.8, 18.0, 5.9, 0xFFF3E2, 0xA9DDEB, czas);
    slomka(p, (3.0, 0.0), (12.0, -23.0), &[0xF4756B]);
    p.elipsa(3.0, 0.6, 3.6, 1.2, 0xF4FCFF);
    for i in 0..5 {
        let (s, c) = (i as f32 / 5.0 * std::f32::consts::TAU - 1.57).sin_cos();
        p.elipsa(-15.0 + c * 4.0, -7.0 + s * 4.0, 3.4, 3.4, 0xF78FA7);
    }
    p.elipsa(-15.0, -7.0, 2.4, 2.4, 0xFFD54F);
}

fn lisc_rosy(p: &mut Plotno, czas: f32) {
    let k = 0x74C25E;
    p.linia(&[(-20.0, 6.0), (-25.0, 2.0), (-23.0, -5.0)], 3.0, ciemniej(k, 0.2));
    p.wypelnij(&soczewka((-23.0, 4.0), (25.0, -6.0), (0.0, -4.0), (2.0, 21.0)), ciemniej(k, 0.2));
    let f = (czas * 2.0).sin() * 0.05;
    let mut rosa = |x: f32, y: f32, r: f32, f: f32| {
        p.grupa(|p| {
            p.skaluj(1.0 + f, 1.0 - f, x, y + r);
            p.elipsa(x, y, r, r * 0.92, pion(y - r, 0xC8EDFC, y + r, 0x55B1EA));
            p.elipsa(x - r * 0.35, y - r * 0.38, r * 0.26, r * 0.2, 0xFFFFFF);
            polysk(p, &[(x + r * 0.1, y + r * 0.62), (x + r * 0.5, y + r * 0.35)], r * 0.16);
        });
    };
    rosa(1.0, -2.0, 12.0, f);
    rosa(-14.0, 3.5, 5.0, -f);
    rosa(16.5, -3.0, 5.6, -f);
    p.wypelnij(&soczewka((-23.0, 4.0), (25.0, -6.0), (1.0, 8.5), (2.0, 21.5)), pion(4.0, jasniej(k, 0.2), 21.0, k));
    let z = jasniej(k, 0.55);
    p.linia(&[(-16.0, 9.0), (1.5, 15.0), (18.0, 3.5)], 1.5, z);
    for (a, b) in [((-7.0, 13.0), (-9.5, 9.5)), ((2.0, 15.0), (1.0, 10.5)), ((10.0, 10.8), (10.0, 6.5))] {
        p.linia(&[a, b], 1.2, z);
    }
}

fn filizanka(p: &mut Plotno, czas: f32) {
    let k = 0xF6A3B2;
    p.elipsa(0.0, 18.5, 23.0, 3.6, ciemniej(k, 0.2));
    p.elipsa(0.0, 17.3, 23.0, 3.6, 0xFFF1E6);
    p.linia(&[(12.0, 0.0), (22.0, -1.0), (20.5, 8.0), (10.0, 10.0)], 3.8, ciemniej(k, 0.1));
    p.plama(&[(-16.0, -4.0), (0.0, -4.0), (16.0, -4.0), (14.5, 7.0), (8.0, 16.0), (0.0, 17.5), (-8.0, 16.0), (-14.5, 7.0)], pion(-4.0, k, 18.0, ciemniej(k, 0.15)));
    brzeg(p, -4.0, 17.0, 5.8, 0xFFF1E6, 0xC9793A, czas);
    p.grupa(|p| {
        p.przesun(0.0, 8.0);
        serce(p, 4.4, 0xFFF1E6);
    });
    para(p, -11.0, czas);
}

fn sloik(p: &mut Plotno, czas: f32) {
    let szklo = 0xDDF1F6;
    bryla(p, &[(-10.0, -15.0), (10.0, -15.0), (10.0, -10.0), (-10.0, -10.0)], 2.0, szklo);
    bryla(p, &[(-13.0, -7.0), (13.0, -7.0), (13.0, 18.0), (-13.0, 18.0)], 4.0, szklo);
    bryla(p, &[(-12.0, -4.0), (12.0, -4.0), (12.0, 17.0), (-12.0, 17.0)], 3.0, pion(-6.0, 0xFFE98C, 20.0, 0xFFC93B));
    p.elipsa(0.0, -6.0, 13.5, 2.4 + (czas * 1.7).sin() * 0.3, 0xFFF3B8);
    plaster(p, 3.0, 8.0, 8.5);
    babelki(p, 11.0, 18.0, -4.0, 6, czas);
    p.linia(&[(-10.5, -11.0), (10.5, -11.0)], 1.8, 0xB4D6E0);
    p.elipsa(0.0, -16.0, 12.0, 3.4, 0xF4FCFF);
    p.elipsa(0.0, -15.8, 10.0, 2.2, 0xB4D6E0);
    slomka(p, (3.0, -14.8), (9.0, -24.5), &[0xF4756B]);
    polysk(p, &[(-12.8, 14.0), (-12.8, -2.0)], 2.8);
}

fn muszla(p: &mut Plotno, czas: f32) {
    let k = 0xF8A9A4;
    for i in [0, 6, 1, 5, 2, 4, 3] {
        let (s, c) = (-90.0 + (i as f32 - 3.0) * 23.0_f32).to_radians().sin_cos();
        let kol = if i % 2 == 0 { k } else { jasniej(k, 0.45) };
        p.wypelnij(&wielokat(&[(0.0, 9.0), (c * 23.0 - s * 5.4, 6.0 + s * 23.0 + c * 5.4), (c * 23.0 + s * 5.4, 6.0 + s * 23.0 - c * 5.4)]), kol);
        p.elipsa(c * 22.5, 6.0 + s * 22.5, 5.2, 5.2, kol);
    }
    let dol = plama(&[(-22.0, 6.0), (0.0, 7.0), (22.0, 6.0), (18.0, 15.0), (8.0, 21.0), (-8.0, 21.0), (-18.0, 15.0)]);
    p.wypelnij(&dol, pion(6.0, k, 22.0, ciemniej(k, 0.15)));
    p.przytnij(&dol, |p| {
        for x in [-14.0, -5.0, 5.0, 14.0] {
            p.linia(&[(x, 10.0), (x * 0.45, 22.0)], 1.9, jasniej(k, 0.5));
        }
    });
    brzeg(p, 6.0, 23.0, 7.0, 0xFFE4D6, WODA, czas);
    p.elipsa(8.0, 4.0, 4.0, 4.0, promien((6.8, 2.6), 6.0, 0xFFFFFF, 0xE3CFE6));
}

fn szklanka(p: &mut Plotno, czas: f32) {
    let szklo = 0xDDF1F9;
    bryla(p, &[(-14.0, -20.0), (14.0, -20.0), (11.0, 19.5), (-11.0, 19.5)], 2.2, szklo);
    p.elipsa(0.0, -20.0, 16.2, 4.0, 0xF4FCFF);
    p.elipsa(0.0, -19.6, 13.6, 2.6, 0xC3E3EF);
    bryla(p, &[(-12.3, -10.0), (12.3, -10.0), (10.2, 17.0), (-10.2, 17.0)], 2.0, pion(-12.0, 0xA6E0FA, 19.0, 0x5BB8EE));
    p.elipsa(0.0, -11.5, 14.2, 3.4, 0xCDEFFC);
    babelki(p, 9.5, 17.0, -9.0, 11, czas);
    kostka(p, -4.5, -11.0 + (czas * 1.7).sin() * 0.7, 4.0, -14.0);
    polysk(p, &[(-12.8, -4.0), (-11.0, 14.0)], 2.6);
}

fn czarka(p: &mut Plotno, czas: f32) {
    let k = 0x4C6FA8;
    bryla(p, &[(-8.0, 15.0), (8.0, 15.0), (7.0, 20.0), (-7.0, 20.0)], 1.8, ciemniej(k, 0.3));
    p.plama(&[(-20.0, -2.0), (0.0, -2.0), (20.0, -2.0), (18.5, 8.0), (10.0, 17.0), (0.0, 18.5), (-10.0, 17.0), (-18.5, 8.0)], pion(-2.0, k, 18.0, ciemniej(k, 0.2)));
    for x in [-10.0_f32, 0.0, 10.0] {
        let y = 8.2 - x.abs() * 0.1;
        for r in [4.0, 1.4] {
            let luk: [P; 7] = std::array::from_fn(|i| {
                let (s, c) = (i as f32 * 30.0_f32).to_radians().sin_cos();
                (x + c * r, y + 2.0 - s * r)
            });
            p.linia(&luk, 1.5, 0xE8F0F6);
        }
    }
    brzeg(p, -3.0, 21.0, 7.2, 0xF3E3C6, 0xE9A93A, czas);
    p.grupa(|p| {
        p.przesun(5.0 + (czas * 0.9).sin() * 1.2, -2.0);
        p.skaluj(1.0, 0.45, 0.0, 0.0);
        plaster(p, 0.0, 0.0, 8.0);
    });
    para(p, -11.5, czas);
}

fn naparstek(p: &mut Plotno, czas: f32) {
    let k = 0xF3C24F;
    p.przesun(-3.5, 0.0);
    let cialo = plama(&[(-14.5, -10.0), (0.0, -10.0), (14.5, -10.0), (13.6, 2.0), (12.4, 11.0), (8.0, 19.0), (0.0, 21.8), (-8.0, 19.0), (-12.4, 11.0), (-13.6, 2.0)]);
    p.wypelnij(&cialo, pion(-7.0, jasniej(k, 0.15), 22.0, ciemniej(k, 0.2)));
    p.przytnij(&cialo, |p| {
        for w in 0..4 {
            for i in 0..6 {
                let x = (i as f32 - 2.5 + (w % 2) as f32 * 0.5 - 0.25) * 4.9;
                let y = 4.6 + w as f32 * 4.2 - x * x * 0.012;
                p.elipsa(x, y, 1.4, 1.4, ciemniej(k, 0.33));
                p.elipsa(x + 0.2, y + 0.4, 0.9, 0.9, jasniej(k, 0.2));
            }
        }
        p.linia(&[(-15.0, -1.6), (0.0, 0.8), (15.0, -1.6)], 2.2, ciemniej(k, 0.22));
    });
    brzeg(p, -10.0, 16.0, 6.2, jasniej(k, 0.55), WODA, czas);
    // guzik obok: od razu widać, że to przybory do szycia i że naczynie jest malutkie
    let g = 0xF4758A;
    p.elipsa(18.6, 14.8, 7.2, 7.2, ciemniej(g, 0.2));
    p.elipsa(18.2, 14.2, 6.9, 6.8, g);
    p.obrysuj(&elipsa(18.2, 14.2, 4.6, 4.5).unwrap(), 1.0, jasniej(g, 0.5));
    for (x, y) in [(16.6, 12.7), (19.8, 12.7), (16.6, 15.7), (19.8, 15.7)] {
        p.elipsa(x, y, 1.0, 1.0, 0x8F2F4C);
    }
}

fn kanka(p: &mut Plotno, czas: f32) {
    let k = 0xB4C3D3;
    for s in [-1.0, 1.0] {
        p.linia(&[(s * 7.5, -11.0), (s * 16.5, -12.0), (s * 18.5, -3.0), (s * 12.5, 2.0)], 3.2, ciemniej(k, 0.3));
    }
    p.plama(&[(-8.0, -17.0), (8.0, -17.0), (8.4, -10.0), (13.5, -2.0), (15.0, 6.0), (14.6, 19.0), (10.0, 21.8), (-10.0, 21.8), (-14.6, 19.0), (-15.0, 6.0), (-13.5, -2.0), (-8.4, -10.0)], pion(-16.0, jasniej(k, 0.35), 22.0, ciemniej(k, 0.18)));
    for (y, x) in [(-9.5, 8.0), (1.0, 13.8), (17.0, 14.2)] {
        p.linia(&[(-x, y), (0.0, y + 1.8), (x, y)], 1.8, ciemniej(k, 0.26));
    }
    kropla(p, 0.8, 10.0, 4.2);
    polysk(p, &[(-10.4, 6.0), (-10.5, 13.5)], 2.8);
    p.przesun(0.0, -18.0);
    brzeg(p, 0.0, 13.0, 5.2, jasniej(k, 0.6), WODA, czas);
}

/// Pionowe klepki i obręcze (`y`, wygięcie) przycięte do drewnianego naczynia.
fn klepki(p: &mut Plotno, ksztalt: &Path, k: u32, szer: f32, obrecze: &[P]) {
    p.przytnij(ksztalt, |p| {
        for i in -3..=3 {
            let x = i as f32 * szer / 3.5;
            p.linia(&[(x, -12.0), (x * 1.06, 6.0), (x, 24.0)], 1.5, ciemniej(k, 0.3));
        }
        for &(y, c) in obrecze {
            let luk = [(-28.0, y - c * 0.5), (0.0, y + c), (28.0, y - c * 0.5)];
            p.linia(&luk, 4.2, 0x8593A6);
            p.linia(&luk.map(|(x, y)| (x, y - 1.0)), 1.2, 0xC6D1DE);
        }
    });
}

fn wiadro(p: &mut Plotno, czas: f32) {
    let k = 0xF58A4B;
    let palak = [(-18.5, -4.0), (-14.0, -18.0), (0.0, -23.5), (14.0, -18.0), (18.5, -4.0)];
    p.linia(&palak, 2.4, 0x9AA7B8);
    p.linia(&[(-5.0, -23.2), (0.0, -23.6), (5.0, -23.2)], 4.8, 0xB57B52);
    bryla(p, &[(-17.5, -2.0), (17.5, -2.0), (13.0, 19.5), (-13.0, 19.5)], 2.2, pion(-2.0, jasniej(k, 0.08), 22.0, ciemniej(k, 0.16)));
    p.wypelnij(&wielokat(&[(-18.6, 6.0), (-9.0, 7.6), (0.0, 8.0), (9.0, 7.6), (18.6, 6.0), (17.4, 12.0), (8.5, 13.6), (0.0, 14.0), (-8.5, 13.6), (-17.4, 12.0)]), 0xFFF1DC);
    polysk(p, &[(-13.6, 3.0), (-11.2, 17.0)], 2.6);
    brzeg(p, -3.5, 21.0, 7.6, jasniej(k, 0.4), WODA, czas);
    for s in [-1.0, 1.0] {
        p.elipsa(s * 18.6, -2.6, 2.5, 2.5, 0x9AA7B8);
    }
}

fn balia(p: &mut Plotno, czas: f32) {
    let k = 0xD39A63;
    // Uszy balii: dwie wyższe klepki z dziurką.
    for s in [-1.0, 1.0] {
        bryla(p, &[(s * 19.0, -8.0), (s * 23.0, -8.0), (s * 23.0, 4.0), (s * 19.0, 4.0)], 1.6, ciemniej(k, 0.12));
        p.elipsa(s * 21.0, -5.0, 1.8, 1.8, ciemniej(k, 0.5));
    }
    let boki = plama(&[(-24.5, 2.0), (0.0, 3.0), (24.5, 2.0), (22.5, 14.0), (20.0, 20.0), (0.0, 22.2), (-20.0, 20.0), (-22.5, 14.0)]);
    p.wypelnij(&boki, pion(2.0, k, 22.0, ciemniej(k, 0.18)));
    klepki(p, &boki, k, 24.0, &[(17.0, 1.8)]);
    brzeg(p, 2.0, 25.0, 9.0, jasniej(k, 0.38), WODA, czas);
    // Pianka i bańka unosząca się nad wodą.
    for (x, y, r) in [(-14.0, 1.0, 3.4), (-9.5, 2.6, 2.8), (-11.0, -1.6, 2.8), (14.0, 3.0, 2.6), (10.8, 4.4, 2.0)] {
        p.elipsa(x, y, r, r * 0.9, 0xF4FCFF);
    }
    for (i, x) in [-3.0_f32, 8.0].into_iter().enumerate() {
        let t = (czas * 0.3 + i as f32 * 0.5).fract();
        let (x, y, r) = (x + (czas * 2.0 + i as f32).sin() * 1.5, -2.0 - t * 17.0, 3.6 * (t * 5.0).min((1.0 - t) * 5.0).min(1.0));
        p.elipsa(x, y, r, r, 0xBDE6F8);
        p.elipsa(x - r * 0.3, y - r * 0.35, r * 0.3, r * 0.3, 0xFFFFFF);
    }
}

fn dzban(p: &mut Plotno, czas: f32) {
    let k = 0xDB7F4E;
    p.linia(&[(8.0, -14.0), (19.0, -14.0), (21.0, -3.0), (15.0, 5.0)], 4.6, ciemniej(k, 0.16));
    let brzuch = plama(&[(-8.0, -19.0), (8.0, -19.0), (8.0, -11.0), (15.0, -3.0), (17.5, 7.0), (12.5, 18.0), (6.5, 21.8), (-6.5, 21.8), (-12.5, 18.0), (-17.5, 7.0), (-15.0, -3.0), (-8.0, -11.0)]);
    p.wypelnij(&brzuch, promien((-6.0, -2.0), 28.0, jasniej(k, 0.2), ciemniej(k, 0.12)));
    p.przytnij(&brzuch, |p| {
        // Tygrysie paski: kliny od boków do środka.
        for s in [-1.0, 1.0] {
            for (y, l) in [(-1.0, 9.0), (6.0, 12.0), (13.0, 9.0)] {
                p.wypelnij(&soczewka((s * 19.0, y), (s * (18.0 - l), y + 1.6), (s * (18.0 - l * 0.4), y - 1.6), (s * (18.0 - l * 0.4), y + 2.6)), 0x7A3F30);
            }
        }
        p.linia(&[(-12.0, -11.4), (0.0, -9.4), (12.0, -11.4)], 3.0, 0xFFE3B8);
    });
    polysk(p, &[(-9.0, -3.4), (-6.0, -6.6)], 2.4);
    p.plama(&[(-8.0, -23.5), (-16.0, -21.0), (-9.0, -15.5)], jasniej(k, 0.3)); // dziobek
    p.przesun(0.0, -19.5);
    brzeg(p, 0.0, 11.4, 5.0, jasniej(k, 0.3), WODA, czas);
    let t = (czas * 0.55).fract();
    kropla(p, -16.0, 4.0 + t * t * 34.0, 2.5 * (t * 5.0).min((1.0 - t) * 6.0).min(1.0));
}

fn puchar(p: &mut Plotno, czas: f32) {
    let k = 0xF7C23C;
    for s in [-1.0, 1.0] {
        p.linia(&[(s * 14.0, -13.0), (s * 22.5, -14.0), (s * 20.5, -4.0), (s * 10.0, 0.0)], 3.0, ciemniej(k, 0.2));
    }
    p.plama(&[(-13.0, 21.5), (-11.5, 17.8), (-4.0, 15.5), (-2.8, 8.0), (2.8, 8.0), (4.0, 15.5), (11.5, 17.8), (13.0, 21.5), (0.0, 22.0)], pion(6.0, ciemniej(k, 0.2), 22.0, k));
    p.plama(&[(-16.0, -16.0), (0.0, -16.0), (16.0, -16.0), (14.6, -5.0), (8.0, 4.0), (0.0, 6.6), (-8.0, 4.0), (-14.6, -5.0)], pion(-16.0, jasniej(k, 0.2), 7.0, ciemniej(k, 0.14)));
    p.elipsa(0.0, 8.6, 5.0, 2.8, jasniej(k, 0.3));
    polysk(p, &[(-12.0, -8.0), (-10.0, -2.5), (-7.0, 0.8)], 2.4);
    // Klejnoty.
    for (x, y, r, c) in [(0.0, -3.6, 4.2, 0xE0525C), (-8.2, -5.2, 2.2, 0x4DB6A6), (8.2, -5.2, 2.2, 0x5E78D0)] {
        p.elipsa(x, y, r + 1.0, r + 1.0, ciemniej(k, 0.3));
        p.elipsa(x, y, r, r, c);
        p.elipsa(x - r * 0.3, y - r * 0.35, r * 0.32, r * 0.3, 0xFFFFFF);
    }
    brzeg(p, -16.5, 17.5, 6.4, jasniej(k, 0.5), WODA, czas);
    let i = 4.2 * (czas * 2.6).sin().max(0.0);
    let (x, y) = (14.5, 10.0);
    if i > 0.5 {
        p.wypelnij(&wielokat(&[(x, y - i), (x + i * 0.25, y - i * 0.25), (x + i, y), (x + i * 0.25, y + i * 0.25), (x, y + i), (x - i * 0.25, y + i * 0.25), (x - i, y), (x - i * 0.25, y - i * 0.25)]), 0xFFE58A);
    }
}

fn tykwa(p: &mut Plotno, czas: f32) {
    let k = 0xE3A24B;
    p.przesun(-3.5, 0.0);
    // Szyjka tykwy zostaje jako uchwyt.
    p.linia(&[(12.0, 9.0), (21.0, 5.0), (24.5, -5.0), (22.0, -14.0)], 8.0, ciemniej(k, 0.1));
    p.linia(&[(22.2, -14.5), (20.5, -19.5)], 3.6, 0x7F6A3A);
    let misa = plama(&[(-21.0, 0.0), (0.0, 1.0), (21.0, 0.0), (20.0, 10.0), (12.0, 19.0), (0.0, 21.8), (-12.0, 19.0), (-20.0, 10.0)]);
    p.wypelnij(&misa, promien((-7.0, 4.0), 30.0, jasniej(k, 0.12), ciemniej(k, 0.2)));
    p.przytnij(&misa, |p| {
        // Cętki jak u lamparta: ciemna obrączka z jaśniejszym środkiem.
        for (x, y, r) in [(-14.0, 10.5, 3.2), (-5.5, 13.5, 3.4), (4.0, 11.5, 3.2), (12.5, 13.0, 3.0), (-0.5, 19.0, 2.4), (-10.5, 18.0, 2.2), (17.5, 7.5, 2.4)] {
            p.elipsa(x, y, r, r * 0.86, 0x7A4A30);
            p.elipsa(x + r * 0.3, y - r * 0.2, r * 0.5, r * 0.42, jasniej(k, 0.1));
        }
    });
    brzeg(p, 0.0, 22.0, 8.0, 0xFBE3B4, WODA, czas);
}

fn koryto(p: &mut Plotno, czas: f32) {
    let k = 0xBE8456;
    for s in [-1.0, 1.0] {
        p.linia(&[(s * 20.5, 1.0), (s * 13.0, 20.0)], 4.0, ciemniej(k, 0.32));
        p.linia(&[(s * 11.5, 6.0), (s * 21.0, 20.0)], 4.0, ciemniej(k, 0.18));
    }
    let r = jasniej(k, 0.35);
    bryla(p, &[(-18.5, -12.0), (18.5, -12.0), (23.5, 2.5), (-23.5, 2.5)], 1.8, r);
    let woda = wielokat(&[(-16.6, -10.0), (16.6, -10.0), (20.6, 1.8), (-20.6, 1.8)]);
    p.wypelnij(&woda, ciemniej(k, 0.35));
    p.przytnij(&woda, |p| {
        let f = |i: f32| (czas * 1.7 + i).sin();
        p.wypelnij(&wielokat(&[(-22.0, -6.8 + f(0.0) * 0.4), (22.0, -6.8 + f(1.5) * 0.4), (22.0, 4.0), (-22.0, 4.0)]), pion(-7.0, jasniej(WODA, 0.2), 3.0, WODA));
        polysk(p, &[(-13.0 + f(0.0) * 1.5, -3.2), (-8.0 + f(0.0) * 1.5, -4.2), (-2.0 + f(0.0) * 1.5, -3.8)], 1.3);
        polysk(p, &[(5.0 + f(2.0) * 1.5, -0.6), (12.0 + f(2.0) * 1.5, -1.4)], 1.3);
    });
    bryla(p, &[(-23.5, 3.5), (23.5, 3.5), (18.5, 13.0), (-18.5, 13.0)], 1.8, pion(3.0, k, 15.0, ciemniej(k, 0.14)));
    p.linia(&[(-20.5, 8.4), (-6.0, 8.8), (20.5, 8.4)], 1.4, ciemniej(k, 0.32));
    for (x, y) in [(-10.0, 5.8), (9.0, 11.4)] {
        p.linia(&[(x - 3.0, y), (x + 3.0, y)], 1.3, ciemniej(k, 0.25));
    }
    for (x, y) in [(-20.0, 5.6), (20.0, 5.6), (-17.0, 11.6), (17.0, 11.6)] {
        p.elipsa(x, y, 1.2, 1.2, 0x6B4A42);
    }
}

fn wysoka_szklanka(p: &mut Plotno, czas: f32) {
    let szklo = 0xDDF1F9;
    p.elipsa(0.0, 19.6, 8.6, 2.6, 0xB9DDEC);
    p.elipsa(0.0, 18.8, 8.6, 2.4, szklo);
    bryla(p, &[(-5.8, -21.0), (5.8, -21.0), (4.0, 16.0), (-4.0, 16.0)], 1.8, szklo);
    p.elipsa(0.0, -21.4, 7.5, 2.6, 0xF4FCFF);
    p.elipsa(0.0, -21.2, 5.8, 1.5, 0xB9DDEC);
    bryla(p, &[(-4.9, -14.5), (4.9, -14.5), (3.5, 14.0), (-3.5, 14.0)], 1.4, pion(-15.0, 0xA6E0FA, 15.0, 0x4FAEE8));
    p.elipsa(0.0, -15.6, 6.2, 1.8 + (czas * 1.7).sin() * 0.25, 0xCDEFFC);
    babelki(p, 3.4, 13.0, -13.5, 7, czas);
    polysk(p, &[(-4.6, -11.0), (-3.5, 9.0)], 1.8);
    // Listek mięty i plasterek na rancie.
    lisc(p, (-2.0, -20.5), (-12.0, -25.0), 3.0, ZIELEN);
    plaster(p, 7.6, -18.6, 6.0);
}

fn beczulka(p: &mut Plotno, czas: f32) {
    let k = 0xC98A55;
    let beczka = plama(&[(-13.5, -12.0), (0.0, -11.0), (13.5, -12.0), (17.5, -2.0), (17.8, 8.0), (13.8, 20.0), (0.0, 22.0), (-13.8, 20.0), (-17.8, 8.0), (-17.5, -2.0)]);
    p.wypelnij(&beczka, pion(-12.0, jasniej(k, 0.1), 22.0, ciemniej(k, 0.2)));
    klepki(p, &beczka, k, 17.0, &[(-6.5, 2.0), (15.5, 2.0)]);
    brzeg(p, -12.5, 15.5, 6.0, jasniej(k, 0.38), WODA, czas);
    // Kranik, z którego kapie.
    let zloto = 0xFFC93C;
    p.linia(&[(-3.0, 5.0), (5.0, 5.0), (7.0, 9.5)], 4.4, ciemniej(zloto, 0.14));
    p.elipsa(-3.5, 5.0, 4.2, 4.2, zloto);
    p.linia(&[(1.5, 4.0), (1.5, 0.6)], 2.4, ciemniej(zloto, 0.14));
    p.linia(&[(-2.2, 0.2), (5.2, 0.2)], 3.2, CZERWIEN);
    let t = (czas * 0.7).fract();
    kropla(p, 7.0, 13.0 + t * t * 6.4, 2.6 * (t * 4.0).min((1.0 - t) * 6.0).min(1.0));
}

fn kubek_ze_slomka(p: &mut Plotno, czas: f32) {
    let szklo = 0xE3F3F8;
    bryla(p, &[(-13.0, -8.0), (13.0, -8.0), (9.6, 19.6), (-9.6, 19.6)], 2.2, szklo);
    bryla(p, &[(-11.8, -3.0), (11.8, -3.0), (9.0, 18.0), (-9.0, 18.0)], 1.8, pion(-4.0, 0x9BDCF9, 20.0, 0x55B1EA));
    p.elipsa(0.0, -4.4, 13.0, 2.0 + (czas * 1.7).sin() * 0.3, 0xCDEFFC);
    babelki(p, 9.0, 17.0, -3.0, 6, czas);
    // Bananowa naklejka.
    p.elipsa(0.0, 7.6, 7.2, 7.0, BIEL);
    p.plama(&[(3.6, 3.0), (5.0, 7.0), (2.4, 11.0), (-2.6, 12.2), (-4.8, 10.6), (-1.0, 9.2), (1.6, 6.4), (2.0, 3.2)], 0xFFCB38);
    polysk(p, &[(-11.6, 0.0), (-9.8, 14.0)], 2.2);
    // Wieczko i zgięta, kolorowa słomka.
    let paski = [0xF4756B, 0xFFC93C, 0x4DB6A6, 0x7E8BE0];
    slomka(p, (2.0, -8.0), (4.6, -20.5), &paski);
    p.elipsa(4.5, -20.4, 2.3, 2.3, paski[0]);
    slomka(p, (5.0, -20.6), (18.0, -24.0), &paski[2..]);
    bryla(p, &[(-14.0, -10.4), (14.0, -10.4), (14.0, -8.6), (-14.0, -8.6)], 1.8, 0xF78FA7);
    p.linia(&[(-12.5, -11.0), (6.0, -11.0)], 1.4, alfa(0xFFFFFF, 0.55));
}

fn kociolek(p: &mut Plotno, czas: f32) {
    let k = 0x565064;
    for s in [-1.0, 1.0] {
        p.linia(&[(s * 10.0, 16.0), (s * 13.0, 20.0)], 5.0, ciemniej(k, 0.3));
        p.obrysuj(&elipsa(s * 20.5, 2.0, 3.6, 4.2).unwrap(), 2.6, 0x8593A6);
    }
    p.plama(&[(-16.0, -4.0), (0.0, -3.0), (16.0, -4.0), (21.0, 5.0), (17.0, 15.5), (8.0, 20.5), (-8.0, 20.5), (-17.0, 15.5), (-21.0, 5.0)], promien((-8.0, 2.0), 30.0, jasniej(k, 0.22), ciemniej(k, 0.2)));
    polysk(p, &[(-15.5, 9.0), (-15.0, 4.0), (-11.5, 1.4)], 2.8);
    brzeg(p, -5.0, 18.5, 7.0, jasniej(k, 0.3), 0x62CDB9, czas);
    // Bulgocze: bąble rosną na wodzie i odrywają się w górę.
    for i in 0..5 {
        let f = i as f32;
        let t = (czas * 0.5 + f * 0.37).fract();
        let r = (2.2 + (i % 3) as f32 * 0.8) * (t * 4.0).min((1.0 - t) * 4.0).min(1.0);
        let (x, y) = ((f * 2.3).sin() * 11.0 + (czas * 2.0 + f).sin(), -5.0 - t * t * 15.0);
        p.elipsa(x, y, r, r, 0x9BE5D3);
        p.elipsa(x - r * 0.3, y - r * 0.35, r * 0.3, r * 0.3, 0xFFFFFF);
    }
}

fn rog(p: &mut Plotno, czas: f32) {
    let k = 0xE9CFA0;
    // Drewniana podstawka z wycięciem na róg.
    for (a, b) in [((-6.0, 6.0), (-13.0, 20.0)), ((9.0, 8.0), (15.0, 20.0))] {
        p.linia(&[a, b], 4.4, 0x8A5A40);
    }
    p.linia(&[(-15.0, 20.0), (17.0, 20.0)], 4.0, 0xA87450);
    p.plama(&[(-23.0, -14.0), (3.0, -14.0), (4.0, -4.0), (10.0, 0.0), (17.0, -5.0), (20.0, -14.0), (24.6, -19.0), (25.4, -8.0), (20.0, 6.0), (8.0, 13.6), (-8.0, 11.0), (-18.0, 1.0)], Farba::Pion { y0: -14.0, c0: kolor(jasniej(k, 0.25), 1.0), y1: 14.0, c1: kolor(ciemniej(k, 0.2), 1.0) });
    p.plama(&[(17.6, -7.0), (20.0, -14.0), (24.6, -19.0), (25.4, -8.0), (24.0, -3.0)], 0x7A5648);
    // Złote okucia.
    p.linia(&[(-20.4, -4.0), (-8.0, -1.4), (3.4, -4.6)], 4.4, 0xF7C23C);
    p.linia(&[(9.6, -0.4), (11.0, 5.0), (13.6, 11.0)], 3.8, 0xF7C23C);
    p.elipsa(-8.4, -1.8, 2.4, 2.4, CZERWIEN);
    p.przesun(-10.0, 0.0);
    brzeg(p, -14.5, 14.6, 6.2, 0xFFDB7A, WODA, czas);
}

fn iskra(p: &mut Plotno, x: f32, y: f32, i: f32, k: u32) {
    if i > 0.6 {
        let m = i * 0.26;
        p.wypelnij(&wielokat(&[(x, y - i), (x + m, y - m), (x + i, y), (x + m, y + m), (x, y + i), (x - m, y + m), (x - i, y), (x - m, y - m)]), k);
    }
}

fn teczowy_kielich(p: &mut Plotno, czas: f32) {
    p.plama(&[(-13.0, 21.4), (-11.0, 17.8), (0.0, 16.0), (11.0, 17.8), (13.0, 21.4), (0.0, 22.0)], pion(15.0, 0xE7C6F7, 22.0, 0xB98BE0));
    // Nóżka skręcona jak róg jednorożca.
    let nozka = wielokat(&[(-4.4, 2.0), (4.4, 2.0), (2.8, 18.0), (-2.8, 18.0)]);
    p.wypelnij(&nozka, 0xFFF3DC);
    p.przytnij(&nozka, |p| {
        for i in 0..5 {
            let y = 4.0 + i as f32 * 4.0;
            p.linia(&[(-6.0, y + 2.4), (6.0, y - 2.4)], 1.7, 0xF7C23C);
        }
    });
    let czasza = plama(&[(-17.0, -16.0), (0.0, -16.0), (17.0, -16.0), (16.6, -7.0), (11.0, 2.0), (0.0, 6.6), (-11.0, 2.0), (-16.6, -7.0)]);
    p.wypelnij(&czasza, 0xB58BE6);
    p.przytnij(&czasza, |p| {
        for (i, k) in [0xF4756B, 0xFFA64D, 0xFFD54A, 0x7DCB74, 0x62B4F0].into_iter().enumerate() {
            let y = -12.5 + i as f32 * 3.7;
            p.linia(&[(-20.0, y - 3.4), (0.0, y + 1.4), (20.0, y - 3.4)], 4.4, k);
        }
    });
    polysk(p, &[(-13.0, -6.0), (-10.0, -0.4)], 2.4);
    brzeg(p, -16.5, 18.0, 6.4, 0xFFF3FA, WODA, czas);
    iskra(p, 20.0, 5.0, 5.4 * (czas * 2.4).sin().max(0.0), 0xFFE58A);
    iskra(p, -19.0, 8.0, 4.4 * (czas * 2.4 + 2.2).sin().max(0.0), 0xF9B4DC);
}

fn kamienny_kubek(p: &mut Plotno, czas: f32) {
    let k = 0xA9A6B4;
    p.linia(&[(12.0, -7.0), (22.0, -7.0), (22.5, 8.0), (12.0, 11.0)], 6.6, ciemniej(k, 0.16));
    // Grubo ciosany: obrys z kantami.
    bryla(p, &[(-15.5, -11.0), (12.5, -11.0), (15.0, 2.0), (13.0, 18.6), (-13.0, 18.6), (-17.0, 6.0)], 3.0, pion(-12.0, jasniej(k, 0.12), 22.0, ciemniej(k, 0.18)));
    for (a, b, c) in [((-18.0, 0.0), (-13.5, 2.0), (-14.0, 6.6)), ((14.0, 9.0), (10.4, 11.6), (11.0, 15.6))] {
        p.linia(&[a, b, c], 1.7, ciemniej(k, 0.3));
    }
    for (x, y, r) in [(-11.0, 14.6, 1.8), (11.4, 1.6, 2.0), (-12.0, -2.8, 1.3)] {
        p.elipsa(x, y, r * 1.2, r, ciemniej(k, 0.18));
    }
    // Wykuty trójpalczasty trop dinozaura.
    let trop = 0x6FBF73;
    for (x, y) in [(-7.4, 2.0), (-0.8, -1.4), (5.8, 2.0)] {
        p.linia(&[(-0.8, 10.4), (x, y)], 4.2, trop);
    }
    p.elipsa(-0.8, 11.0, 4.6, 4.0, trop);
    p.przesun(-1.4, 0.0);
    brzeg(p, -12.0, 17.6, 6.6, jasniej(k, 0.32), WODA, czas);
}

fn kufel(p: &mut Plotno, czas: f32) {
    let szklo = 0xDDF1F9;
    let ucho = [(12.0, -8.0), (22.0, -7.6), (22.6, 9.0), (12.0, 12.0)];
    p.linia(&ucho, 5.4, 0xBFE0EE);
    p.linia(&ucho, 2.0, 0xF4FCFF);
    bryla(p, &[(-15.4, -15.0), (11.4, -15.0), (12.4, 19.4), (-16.4, 19.4)], 2.4, szklo);
    p.elipsa(-2.0, -16.0, 15.6, 3.4, 0xF4FCFF);
    p.elipsa(-2.0, -15.6, 13.4, 2.2, 0xB9DDEC);
    let plyn = [(-14.0, -7.0), (10.0, -7.0), (10.8, 16.0), (-14.8, 16.0)];
    bryla(p, &plyn, 1.6, pion(-8.0, 0x7CCBF5, 18.0, 0x3F9FE0));
    p.elipsa(-2.0, -8.0, 13.6, 2.4 + (czas * 1.7).sin() * 0.3, 0xCDEFFC);
    p.grupa(|p| {
        p.przesun(-2.0, 0.0);
        babelki(p, 10.0, 15.0, -6.0, 6, czas);
    });
    // Grube fasetki kufla i kostki lodu, które kołyszą się na wodzie.
    for x in [-10.4, -2.0, 6.4] {
        p.linia(&[(x, 3.0), (x, 14.0)], 4.2, alfa(0xFFFFFF, 0.28));
    }
    let f = |i: f32| (czas * 1.6 + i).sin();
    kostka(p, -8.6, -9.5 + f(0.0) * 0.7, 4.6, -12.0 + f(0.0) * 4.0);
    kostka(p, 4.4, -10.5 + f(2.0) * 0.7, 5.0, 14.0 + f(2.0) * 4.0);
    kostka(p, -1.6, -4.0 + f(4.0) * 0.7, 4.0, 38.0 + f(4.0) * 4.0);
}

fn czajniczek(p: &mut Plotno, czas: f32) {
    let zloto = 0xF0B73C;
    // Szklany imbryk, w środku miętowa herbata z listkami.
    p.linia(&[(13.0, -3.0), (24.0, -5.0), (22.0, 9.0), (12.0, 13.0)], 3.6, zloto);
    p.plama(&[(-12.0, 11.0), (-19.0, 5.0), (-21.0, -5.0), (-25.0, -9.0), (-19.0, -10.0), (-16.0, -4.0), (-13.0, 2.0)], 0xBFE3E0);
    p.elipsa(0.0, 6.8, 17.0, 14.6, 0xDDF3F0);
    let w = elipsa(0.0, 7.4, 14.6, 12.4).unwrap();
    p.przytnij(&w, |p| {
        let f = (czas * 1.7).sin();
        p.plama(&[(-18.0, 0.4 + f * 0.6), (0.0, 0.0), (18.0, 0.4 - f * 0.6), (18.0, 24.0), (-18.0, 24.0)], pion(0.0, 0xDCE886, 20.0, 0xA9C94A));
        p.linia(&[(-16.0, 0.8 + f * 0.6), (0.0, 0.4), (16.0, 0.8 - f * 0.6)], 1.8, 0xF2F7C0);
        for (x, y, kat) in [(-5.0, 10.0, 0.0), (6.0, 7.0, 2.0), (2.0, 15.0, 4.0)] {
            let d = (czas * 1.1 + kat).sin();
            lisc(p, (x - 5.0, y + d), (x + 5.0, y - 2.0 - d), 3.0, 0x4FA765);
        }
    });
    polysk(p, &[(-12.0, 9.0), (-12.0, 3.0), (-8.4, -2.0)], 2.4);
    p.linia(&[(-8.0, 20.6), (8.0, 20.6)], 2.8, zloto);
    p.plama(&[(-10.4, -6.0), (-7.0, -11.6), (0.0, -13.4), (7.0, -11.6), (10.4, -6.0), (0.0, -4.8)], pion(-13.0, jasniej(zloto, 0.25), -5.0, zloto));
    p.elipsa(0.0, -14.8, 2.9, 2.9, CZERWIEN);
    // Para leci z dziobka.
    p.grupa(|p| {
        p.przesun(-22.0, -11.0);
        let f = |k: f32| (czas * 2.0 + k).sin() * 1.4;
        p.linia(&[(-0.6, 0.0), (1.0 + f(0.0), -4.0), (-0.6 + f(2.0), -8.0), (1.4 + f(3.4), -12.0)], 2.4, 0xDDE8EF);
    });
}

fn pieniek(p: &mut Plotno, czas: f32) {
    let k = 0xA06C4A;
    let pien = plama(&[(-18.5, -6.0), (0.0, -5.0), (18.5, -6.0), (17.4, 8.0), (20.0, 16.0), (24.0, 20.4), (12.0, 21.0), (6.0, 19.6), (-2.0, 22.0), (-10.0, 19.8), (-23.0, 20.6), (-19.4, 15.0), (-17.4, 6.0)]);
    p.wypelnij(&pien, pion(-6.0, jasniej(k, 0.06), 22.0, ciemniej(k, 0.2)));
    p.przytnij(&pien, |p| {
        for (x, a, b) in [(-12.6, 4.0, 17.0), (-6.0, 6.0, 12.0), (1.0, 4.0, 18.0), (7.6, 5.0, 11.0), (13.4, 3.0, 17.0)] {
            p.linia(&[(x, a), (x + 0.8, (a + b) * 0.5), (x - 0.4, b)], 2.0, ciemniej(k, 0.32));
        }
    });
    // Zielona gałązka i muchomorek, żeby pieniek żył.
    lisc(p, (-15.0, 6.0), (-25.0, -1.0), 3.4, ZIELEN);
    lisc(p, (-15.0, 6.5), (-25.5, 9.0), 3.0, 0x8CC96F);
    p.linia(&[(15.5, 18.6), (15.5, 13.0)], 4.0, 0xFFF3DC);
    p.plama(&[(8.6, 13.4), (10.0, 8.2), (15.6, 5.8), (21.2, 8.2), (22.6, 13.4), (15.6, 14.6)], CZERWIEN);
    for (x, y) in [(12.4, 10.8), (17.4, 8.8), (19.0, 12.0)] {
        p.elipsa(x, y, 1.3, 1.1, 0xFFFFFF);
    }
    p.elipsa(0.0, -6.5, 20.0, 8.2, ciemniej(k, 0.1));
    p.elipsa(0.0, -6.8, 18.0, 7.0, 0xF0CD94);
    p.obrysuj(&elipsa(0.0, -6.8, 16.0, 6.0).unwrap(), 1.0, 0xCB9A62);
    brzeg(p, -6.6, 14.4, 5.4, 0xB98350, WODA, czas);
}

fn butelka(p: &mut Plotno, czas: f32) {
    let szklo = 0xD8EDF7;
    let cialo = plama(&[(-8.0, -8.0), (8.0, -8.0), (12.0, -2.0), (12.4, 8.0), (12.0, 18.0), (7.0, 21.8), (-7.0, 21.8), (-12.0, 18.0), (-12.4, 8.0), (-12.0, -2.0)]);
    p.wypelnij(&cialo, szklo);
    let srodek = plama(&[(-6.4, -6.4), (6.4, -6.4), (9.8, -1.4), (10.2, 8.0), (9.8, 17.0), (6.0, 19.8), (-6.0, 19.8), (-9.8, 17.0), (-10.2, 8.0), (-9.8, -1.4)]);
    p.wypelnij(&srodek, 0xB9DDEC);
    p.przytnij(&srodek, |p| {
        let f = (czas * 1.8).sin() * 0.8;
        p.plama(&[(-14.0, 0.6 + f), (0.0, 0.0), (14.0, 0.6 - f), (14.0, 26.0), (-14.0, 26.0)], pion(0.0, 0xFFFFFF, 22.0, 0xF3E6DA));
        babelki(p, 7.0, 4.0, 0.0, 3, czas);
    });
    // Podziałka i serduszko.
    for (i, y) in [4.4, 9.0, 13.6].into_iter().enumerate() {
        p.linia(&[(9.4, y), (if i == 1 { 4.0 } else { 6.0 }, y)], 1.7, 0x7FB4DE);
    }
    serduszko(p, -3.0, 10.0, 4.6, 0xF78FA7);
    polysk(p, &[(-10.6, 1.0), (-10.8, 14.0)], 1.8);
    // Nakrętka i smoczek.
    p.plama(&[(-6.4, -14.0), (-4.6, -18.0), (-3.0, -20.0), (-3.4, -23.4), (0.0, -25.6), (3.4, -23.4), (3.0, -20.0), (4.6, -18.0), (6.4, -14.0)], pion(-25.0, 0xFFD9A0, -13.0, 0xF0AE6C));
    polysk(p, &[(-1.6, -22.0), (-2.6, -17.0)], 1.5);
    bryla(p, &[(-8.6, -12.6), (8.6, -12.6), (8.6, -8.6), (-8.6, -8.6)], 1.8, 0x7FB4F0);
    for x in [-5.4, 0.0, 5.4] {
        p.linia(&[(x, -12.4), (x, -8.8)], 1.6, 0xB4D6FA);
    }
}

fn bidon(p: &mut Plotno, czas: f32) {
    let k = 0xF4756B;
    // Wcięcie w połowie, żeby dobrze leżał w kopytku.
    let cialo = plama(&[(-9.0, -11.0), (9.0, -11.0), (11.6, -4.0), (8.6, 3.0), (11.6, 9.0), (11.4, 19.0), (7.0, 21.8), (-7.0, 21.8), (-11.4, 19.0), (-11.6, 9.0), (-8.6, 3.0), (-11.6, -4.0)]);
    p.wypelnij(&cialo, 0xDDF1F9);
    p.przytnij(&cialo, |p| {
        let f = (czas * 1.8).sin() * 0.8;
        p.plama(&[(-14.0, -6.0 + f), (0.0, -6.6), (14.0, -6.0 - f), (14.0, 26.0), (-14.0, 26.0)], pion(-7.0, 0x9BDCF9, 22.0, 0x4FAEE8));
        p.linia(&[(-14.0, -5.6 + f), (0.0, -6.2), (14.0, -5.6 - f)], 1.8, 0xCDEFFC);
        babelki(p, 8.0, 19.0, -5.0, 6, czas);
        for y in [1.2, 5.4] {
            p.linia(&[(-14.0, y), (0.0, y + 1.0), (14.0, y)], 2.6, k);
        }
    });
    // Podkowa na szczęście.
    p.linia(&[(-3.8, 18.0), (-5.0, 13.0), (-3.0, 9.8), (0.0, 9.0), (3.0, 9.8), (5.0, 13.0), (3.8, 18.0)], 2.9, 0xFFD54A);
    polysk(p, &[(-8.6, -8.0), (-9.4, -4.0)], 2.2);
    polysk(p, &[(-9.4, 9.6), (-9.2, 17.0)], 2.2);
    bryla(p, &[(-9.6, -14.4), (9.6, -14.4), (9.6, -11.0), (-9.6, -11.0)], 1.8, k);
    bryla(p, &[(-4.6, -19.0), (4.6, -19.0), (6.0, -15.8), (-6.0, -15.8)], 1.6, ciemniej(k, 0.14));
    bryla(p, &[(-2.2, -23.6), (2.2, -23.6), (2.2, -20.0), (-2.2, -20.0)], 1.5, 0xFFF1DC);
}

fn kieliszek_na_jajko(p: &mut Plotno, czas: f32) {
    let k = 0x6FB6E8;
    p.plama(&[(-12.0, 21.4), (-10.0, 18.0), (-3.6, 15.6), (-3.2, 10.0), (3.2, 10.0), (3.6, 15.6), (10.0, 18.0), (12.0, 21.4), (0.0, 22.0)], pion(9.0, ciemniej(k, 0.18), 22.0, k));
    // Połówka skorupki z wodą siedzi w kieliszku; ząbki z przodu zasłaniają brzeg wody.
    let jajko = 0xFFF1DC;
    for (x, y) in [(-10.0, -14.0), (-3.0, -17.4), (4.6, -15.6), (10.6, -14.2)] {
        p.wypelnij(&wielokat(&[(x - 4.6, -8.0), (x, y), (x + 4.6, -8.0)]), 0xD9B78C);
    }
    brzeg(p, -8.6, 15.2, 5.4, 0xD9B78C, WODA, czas);
    p.wypelnij(&wielokat(&[(-15.4, -12.4), (-11.4, -4.0), (-7.4, -8.6), (-3.6, -1.4), (0.6, -6.6), (4.8, -1.4), (8.2, -8.4), (11.6, -4.0), (15.4, -12.4), (16.6, -3.0), (14.0, 6.0), (-14.0, 6.0), (-16.6, -3.0)]), pion(-10.0, jasniej(jajko, 0.6), 8.0, ciemniej(jajko, 0.04)));
    for (x, y) in [(-10.6, 0.0), (11.0, 0.4), (1.0, 0.4)] {
        p.elipsa(x, y, 1.3, 1.1, 0xE3B98C);
    }
    p.plama(&[(-16.0, 1.6), (0.0, 4.0), (16.0, 1.6), (13.4, 8.4), (6.0, 12.6), (-6.0, 12.6), (-13.4, 8.4)], pion(1.0, jasniej(k, 0.14), 13.0, ciemniej(k, 0.08)));
    p.linia(&[(-15.0, 2.6), (0.0, 4.8), (15.0, 2.6)], 2.4, jasniej(k, 0.55));
    for x in [-7.6, 0.0, 7.6] {
        p.elipsa(x, 8.4 - x.abs() * 0.14, 1.7, 1.7, 0xFFE07A);
    }
}

fn nakretka(p: &mut Plotno, czas: f32) {
    let k = 0x4B93D8;
    // Plastikowa nakrętka do góry dnem: gęste karby do odkręcania i pierścień zabezpieczający.
    let bok = plama(&[(-21.0, 4.0), (0.0, 5.0), (21.0, 4.0), (20.6, 14.0), (19.0, 18.4), (10.0, 21.4), (0.0, 22.2), (-10.0, 21.4), (-19.0, 18.4), (-20.6, 14.0)]);
    p.wypelnij(&bok, pion(4.0, k, 22.0, ciemniej(k, 0.2)));
    p.przytnij(&bok, |p| {
        for i in 0..11 {
            let x = (lerp(-80.0, 80.0, i as f32 / 10.0)).to_radians().sin() * 20.4;
            let y = 6.4 * (1.0 - (x / 22.0).powi(2)).max(0.0).sqrt();
            p.linia(&[(x, 8.4 + y), (x * 0.98, 13.0 + y)], 2.0, jasniej(k, 0.4));
        }
    });
    p.elipsa(0.0, 4.6, 23.4, 9.0, ciemniej(k, 0.24));
    p.elipsa(0.0, 2.6, 23.4, 9.0, jasniej(k, 0.12));
    brzeg(p, 2.0, 21.0, 7.6, jasniej(k, 0.55), 0x8FDCF7, czas);
    // Kropelka skacze nad wodą.
    let t = (czas * 0.6).fract();
    kropla(p, 5.0, -17.0 + 17.0 * t * t, 3.0 * (t * 5.0).min((1.0 - t) * 7.0).min(1.0));
}

/// Każda rzecz w każdej chwili coś rysuje, nie wywala programu i nie wychodzi poza swoje pole.
#[test]
fn mieszcza_sie_w_polu() {
    let mut zle = vec![];
    for &r in crate::rzeczy::RZECZY.iter().filter(|r| (**r as u8) < Rzecz::Pilka as u8) {
        for i in 0..40 {
            let mut pm = tiny_skia::Pixmap::new(80, 80).unwrap();
            rysuj(&mut Plotno::nowe(&mut pm, tiny_skia::Transform::from_translate(40.0, 40.0)), r, i as f32 * 0.31);
            let pelne: Vec<_> = (0..6400).filter(|i| pm.pixels()[*i].alpha() > 40).map(|i| (i as i32 % 80 - 40, i as i32 / 80 - 40)).collect();
            let (x0, x1) = (pelne.iter().map(|q| q.0).min().unwrap(), pelne.iter().map(|q| q.0).max().unwrap());
            let (y0, y1) = (pelne[0].1, pelne[pelne.len() - 1].1);
            if x0 < -27 || x1 > 26 || y0 < -27 || !(18..=22).contains(&y1) {
                zle.push(format!("{r:?} {i}: x {x0}..{x1}, y {y0}..{y1}"));
            }
        }
    }
    assert!(zle.is_empty(), "{zle:#?}");
}

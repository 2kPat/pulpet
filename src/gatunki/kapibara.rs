use super::{lis::listek, pandka::{druga_czesc, kolysze}, zolw::plynnie};
use crate::{plotno::*, ptak::gorka, szkielet::*};
use std::f32::consts::{PI, TAU};

/// Przechył głowy w stopniach podczas balansowania.
fn przechyl(t: f32) -> f32 {
    (plynnie(0.2, 0.3, t) - plynnie(0.6, 0.7, t)) * ((t - 0.2) * TAU * 4.2).sin() * 9.0
}

/// Ugięcie głowy pod pomarańczą i zamach przed podrzuceniem.
fn ugiecie(t: f32) -> f32 {
    let puls = |a: f32, b: f32| (PI * ((t - a) / (b - a)).clamp(0.0, 1.0)).sin();
    7.0 * puls(0.15, 0.24) + 9.0 * puls(0.68, 0.76) - 4.0 * puls(0.76, 0.84)
}

pub struct Zwierzak {
    futro: u32,
    lapki: u32,
    pysk: u32,
    nos: u32,
    /// Szczecina i wnętrze uszu.
    szczecina: u32,
    ucho: u32,
    /// Rozjaśnienie wokół oczu, bez którego oczy giną w ciemnym futrze.
    wokol_oczu: Option<u32>,
}
impl Postac for Zwierzak {
    fn futro(&self) -> u32 {
        self.futro
    }
    fn lapki(&self) -> u32 {
        self.lapki
    }
    fn ogon(&self, _p: &mut Plotno, _z: &Poza) {}
    fn wzor_tulowia(&self, p: &mut Plotno, z: &Poza) {
        let siad = z.siad.max(z.slupek);
        p.elipsa(lerp(132.0, 138.0, z.sen), lerp(lerp(200.0, 192.0, siad), 214.0, z.sen), 46.0, lerp(22.0, 36.0, siad * (1.0 - z.sen)), jasniej(self.futro, 0.42));
        // Szorstka sierść na zadzie.
        let (x, y) = lerp_p(lerp_p((76., 154.), (78., 170.), z.siad), (66., 176.), z.sen);
        for (dx, dy) in [(0., 6.), (9., -3.), (12., 9.), (22., 1.), (2., 18.), (24., 13.)] {
            p.linia(&[(x + dx, y + dy), (x + dx - 4.0, y + dy + 6.0)], 3.0, alfa(self.szczecina, 0.55));
        }
    }
    fn uszy_tyl(&self, p: &mut Plotno, z: &Poza) {
        // Kapibara jest spokojna: uszka tylko czasem drgną, a w rytm muzyki strzyże nimi zamiast merdać.
        let drgniecie = ((z.czas * 0.9).sin().max(0.0).powi(12)) * (z.czas * 30.0).sin() * 9.0;
        let maj = drgniecie + (z.krok * TAU * 2.0).cos() * 4.0 * z.ruch + 22.0 * z.smutek - 14.0 * z.zlosc + 5.0 * z.radosc + z.merda;
        // Jedyna reakcja na spadający listek: trzepnięcie uchem.
        let trzep = (plynnie(0.6, 0.63, -z.odruch) - plynnie(0.7, 0.76, -z.odruch)) * (z.odruch * 130.0).sin() * 24.0;
        for (x, s) in [(-34.0, 1.0), (40.0, -1.0)] {
            p.grupa(|p| {
                // Pałąk słuchawek leży za nimi, więc wystają nad niego.
                p.przesun(x - 3.0 * z.tyl, -34.0 - 6.0 * z.sluchawki);
                p.obroc(if s < 0.0 { trzep } else { 0.0 }, 0.0, 8.0);
                p.skaluj(s, 1.0, 0.0, 0.0);
                p.obroc(-22.0 - maj, 0.0, 8.0);
                p.plama(&[(-8.5, 8.), (-9., -4.), (0., -11.), (9., -4.), (8.5, 8.)], ciemniej(self.futro, 0.2));
                if z.tyl < 0.5 {
                    p.elipsa(0.0, -1.5, 4.5, 5.6, self.ucho);
                }
            });
        }
    }
    fn wzor_glowy(&self, p: &mut Plotno, _z: &Poza) {
        if let Some(k) = self.wokol_oczu {
            for (x, y) in self.oczy() {
                p.elipsa(x, y + 2.0, 25.0, 25.0, Farba::Promien { s: (x, y + 2.0), r: 25.0, c0: kolor(k, 1.0), c1: kolor(k, 0.0) });
            }
        }
        for (x, y, k) in [(-12., -40., -3.), (-3., -43., 0.), (7., -43., 1.), (16., -40., 4.), (2., -35., 0.5)] {
            p.linia(&[(x, y), (x + k, y + 7.0)], 3.2, alfa(self.szczecina, 0.55));
        }
    }
    fn tyl_tulowia(&self, p: &mut Plotno, _z: &Poza) {
        p.elipsa(110.0, 212.0, 38.0, 24.0, ciemniej(self.futro, 0.14));
        // Szorstka sierść układa się w dół, na obie strony od grzbietu.
        for y in 0..5 {
            for x in -2..=2 {
                let (x, y) = (x as f32 * 15.0 + 7.5 * (y % 2) as f32 - 3.7, 140.0 + y as f32 * 13.0);
                p.linia(&[(110.0 + x, y), (110.0 + x * 1.08, y + 7.0)], 3.0, alfa(self.szczecina, 0.55));
            }
        }
    }
    fn tyl_glowy(&self, p: &mut Plotno, _z: &Poza) {
        for (x, y) in [(-16., -38.), (-5., -42.), (6., -42.), (17., -38.), (-11., -26.), (0., -29.), (11., -26.), (-6., -13.), (6., -13.), (0., 1.)] {
            p.linia(&[(x, y), (x * 1.15, y + 8.0)], 3.2, alfa(self.szczecina, 0.55));
        }
    }
    /// Spokój ponad wszystko: przeżuwa w rytm, potem z zamkniętymi oczami ugina kolana, a na finał jeden malutki podskok.
    fn ruch_tanca(&self, b: f32, z: &mut Poza) -> Option<Uklad> {
        let (t, stoi, bum) = (b.rem_euclid(8.0), druga_czesc(b), bum(b));
        // Głowa dojeżdża chwilę po tułowiu.
        let (s, glowa) = ((b * TAU / 4.0).sin(), ((b - 0.35) * TAU / 4.0).sin());
        let hop = gorka(t, 6.4, 7.0);
        z.siad = 1.0 - stoi;
        z.pysk = 0.5 * bum * (1.0 - stoi) + 0.4 * hop;
        z.mrug = stoi * (1.0 - plynnie(6.3, 6.5, t));
        z.radosc = (6.9..7.7).contains(&t) as u8 as f32;
        z.merda = 38.0 * bum * (1.0 - stoi);
        z.glowa = (lerp(6.0 * glowa, 0.0, stoi), lerp(4.0, 11.0, stoi) * bum - 6.0 * hop, lerp(11.0 * glowa, 5.0 * s, stoi));
        let u = kolysze(lerp(10.0, 3.0, stoi) * s, 34.0);
        Some(Uklad { lot: u.lot + 20.0 * hop, sx: 1.0 + lerp(0.04, 0.07, stoi) * bum, sy: 1.0 - lerp(0.06, 0.13, stoi) * bum, ..u })
    }
    fn oczy(&self) -> [P; 2] {
        [(-18.0, -2.0), (34.0, -2.0)]
    }
    fn pyszczek(&self, p: &mut Plotno, z: &Poza) {
        // Ciężkie powieki: spokój ponad wszystko.
        if z.radosc <= 0.5 && z.sen <= 0.5 && z.mrug <= 0.7 && z.typ == Default::default() {
            for ((x, y), s) in self.oczy().into_iter().zip([1.0, -1.0]) {
                p.grupa(|p| {
                    p.skaluj(1.0, 1.0 - z.mrug * 0.8, x, y + 4.0);
                    // Zewnętrzny kącik (s = strona) opada: łagodnie, nie ponuro.
                    let (l, r) = (y - 8.2 + 1.8 * s, y - 8.2 - 1.8 * s);
                    p.przytnij(&wielokat(&[(x - 14.0, y - 18.0), (x + 14.0, y - 18.0), (x + 14.0, r), (x - 14.0, l)]), |p| p.elipsa(x, y, 11.3, 13.9, jasniej(self.futro, 0.08 + 0.05 * s)));
                    p.linia(&[(x - 10.0, l + 0.6), (x, y - 9.4), (x + 10.0, r + 0.6)], 2.5, CIEMNY);
                });
            }
        }
        // Długi, prostokątny, ciemniejszy pyszczek z szeroko rozstawionymi nozdrzami.
        p.plama(&[(-8., 10.), (8., 9.), (24., 10.), (35., 15.), (38., 27.), (37., 40.), (28., 47.), (8., 48.5), (-12., 47.), (-21., 40.), (-22., 27.), (-19., 15.)], pion(9.0, self.pysk, 48.0, jasniej(self.pysk, 0.3)));
        p.plama(&[(-10., 13.), (8., 11.), (26., 13.), (30., 20.), (24., 27.), (8., 28.), (-8., 27.), (-14., 20.)], self.nos);
        p.elipsa(-2.5, 20.0, 3.3, 4.0, CIEMNY);
        p.elipsa(18.5, 20.0, 3.3, 4.0, CIEMNY);
        p.linia(&[(-3., 14.6), (8., 13.4), (17., 14.4)], 2.6, alfa(0xFFFFFF, 0.32));
        usmiech(p, 8.0, 31.0, z);
        p.linia(&[(8., 27.), (8., 32.)], 2.6, CIEMNY);
    }
    fn uklad_glowy(&self, z: &Poza) -> Uklad {
        // Ujemny `trik` przychodzi z `calosc`.
        if z.trik >= 0.0 {
            // Na koniec odruchu lekko przechyla głowę i listek się zsuwa.
            return Uklad { obrot: 9.0 * (plynnie(0.66, 0.74, -z.odruch) - plynnie(0.84, 0.94, -z.odruch)), ..Default::default() };
        }
        Uklad { obrot: przechyl(-z.trik), lot: -ugiecie(-z.trik) - self.znizenie(z, -z.trik), ..Default::default() }
    }

    fn sztuczka(&self) -> (&'static str, f32) {
        ("Balansuje yuzu", 3.8)
    }
    fn odruch(&self) -> (&'static str, f32) {
        ("Niewzruszona", 3.4)
    }
    fn ruch_odruchu(&self, k: f32, z: &mut Poza) -> Uklad {
        // Zerka na listek dopiero, gdy już na niej leży. Potem długie westchnienie.
        z.patrz = lerp_p((0.0, 0.1), (0.1, -1.0), plynnie(0.3, 0.38, k) - plynnie(0.44, 0.5, k));
        let klap = plynnie(0.25, 0.28, k) - plynnie(0.28, 0.36, k);
        let wdech = plynnie(0.4, 0.54, k) - plynnie(0.56, 0.66, k);
        Uklad { sx: 1.0 + 0.025 * klap + 0.015 * wdech, sy: 1.0 - 0.035 * klap + 0.035 * wdech, ..Default::default() }
    }
    fn calosc(&self, p: &mut Plotno, z: &Poza) -> bool {
        if z.odruch > 0.0 {
            let k = z.odruch;
            // Bardzo powolne mrugnięcie. Ujemny `odruch` mówi reszcie rysunku, że to już ten przebieg.
            let mrug = z.mrug.max(plynnie(0.45, 0.52, k) - plynnie(0.6, 0.66, k));
            let z0 = Poza { odruch: -k, mrug, ..*z };
            rysuj(p, self, &z0);
            let g = srodek_glowy(self, &z0);
            let czubek = (g.0 + 6.0, g.1 - if z.stroj.czapka { 74.0 } else { 46.0 });
            // Listek buja się w powietrzu, leży na głowie, zsuwa się i ląduje na ziemi.
            let (spada, zsuwa) = ((k / 0.26).min(1.0), ((k - 0.7) / 0.24).clamp(0.0, 1.0));
            let buja = (spada * 3.0 * PI).sin() * (1.0 - spada);
            let w_dol = (zsuwa - 0.25).max(0.0) / 0.75;
            let q = (
                czubek.0 + 40.0 * buja + 74.0 * plynnie(0.0, 0.6, zsuwa) + 8.0 * (w_dol * 6.0).sin(),
                lerp(lerp(-50.0, czubek.1, spada), 204.0, w_dol * w_dol) + 12.0 * zsuwa.min(0.25),
            );
            let s = plynnie(0.0, 0.05, k) * (1.0 - plynnie(0.95, 1.0, k));
            let kat = 78.0 + 50.0 * buja + 40.0 * plynnie(0.0, 0.4, zsuwa) - 28.0 * plynnie(0.7, 1.0, zsuwa);
            p.przesun(q.0, q.1);
            p.obroc(kat, 0.0, 0.0);
            p.skaluj(s, s, 0.0, 0.0);
            listek(p, (0.0, 15.0), 0.0, 30.0, 0x7DBB57);
            p.linia(&[(0.0, 19.0), (0.0, -8.0)], 2.0, 0x5B9A45);
            return true;
        }
        let t = z.trik;
        if t <= 0.0 {
            return false;
        }
        let patrzy = plynnie(0.02, 0.1, t) - plynnie(0.82, 0.9, t);
        let z0 = Poza {
            trik: -t,
            ruch: 0.0,
            sen: z.sen * (1.0 - plynnie(0.0, 0.08, t) + plynnie(0.92, 1.0, t)),
            pysk: z.pysk.max(plynnie(0.78, 0.84, t) - plynnie(0.87, 0.9, t)),
            radosc: if t > 0.88 && t < 0.98 { 1.0 } else { z.radosc },
            patrz: lerp_p(z.patrz, (przechyl(t) / 18.0, -0.9), patrzy),
            ..*z
        };
        rysuj(p, self, &z0);

        // Yuzu spada na głowę, turla się przeciwnie do przechyłu, a na końcu wpada prosto do pyszczka.
        let g = srodek_glowy(self, &z0);
        let r = if z.stroj.czapka { 86.0 } else { 58.0 };
        let kat = (przechyl(t) - przechyl(t - 0.035) * 0.55).to_radians() - if z.stroj.czapka { 0.18 } else { 0.0 };
        let dol = ugiecie(t.min(0.76)) + self.znizenie(z, t);
        let na_glowie = (g.0 + r * kat.sin(), g.1 + dol - r * kat.cos());
        let spadek = ((t - 0.09) / 0.07).clamp(0.0, 1.0);
        let lot = ((t - 0.74) / 0.13).clamp(0.0, 1.0);
        let pysk = (g.0 + 8.0, g.1 + 34.0);
        let mut q = lerp_p(na_glowie, pysk, lot);
        q.0 += 72.0 * (lot * PI).sin();
        q.1 = (q.1 - 36.0 * (lot * PI).sin() * (1.0 - lot)).max(24.0);
        q.1 = lerp(24.0, q.1, spadek * spadek);
        let s = plynnie(0.03, 0.09, t) * (1.0 - 0.45 * plynnie(0.4, 0.95, lot)) * (1.0 - plynnie(0.93, 1.0, lot));
        if s > 0.01 {
            p.przesun(q.0, q.1);
            p.obroc(-przechyl(t) * 3.0 + lot * 360.0, 0.0, 0.0);
            p.skaluj(s, s, 0.0, 0.0);
            yuzu(p, 0.0, 0.0, 14.0);
        }
        true
    }

    fn domek(&self) -> &'static str {
        "kocyk pod daszkiem"
    }
    fn w_domku(&self) -> P {
        (-3.0, -7.0)
    }
    fn domek_tyl(&self, p: &mut Plotno, _czas: f32) {
        // Mata z bambusa za plecami.
        for i in 0..13 {
            let x = 46.0 + i as f32 * 11.0;
            let k = if i % 2 == 0 { 0xE9D39A } else { 0xDDC384 };
            p.linia(&[(x, 104.0), (x, 200.0)], 11.5, k);
            for y in [128.0 + (i % 3) as f32 * 9.0, 172.0 + (i % 4) as f32 * 6.0] {
                p.linia(&[(x - 4.0, y), (x + 4.0, y)], 2.2, alfa(ciemniej(k, 0.5), 0.45));
            }
        }
        for y in [120.0, 162.0] {
            p.linia(&[(42., y), (182., y)], 4.0, 0xB98A55);
        }
        for x in [36.0, 188.0] {
            p.linia(&[(x, 92.0), (x, 210.0)], 12.0, 0xA8744A);
            p.linia(&[(x - 2.5, 96.0), (x - 2.5, 206.0)], 3.0, alfa(0xFFFFFF, 0.25));
        }
        // Kocyk w kratę.
        let koc = wielokat(&[(40., 194.), (184., 194.), (206., 218.), (18., 218.)]);
        p.wypelnij(&koc, 0xF27F6F);
        p.obrysuj(&koc, 6.0, 0xF27F6F);
        p.przytnij(&koc, |p| {
            for i in 0..7 {
                let u = (i as f32 + 0.5) / 7.0;
                p.linia(&[(lerp(40., 184., u), 190.), (lerp(14., 210., u), 222.)], 9.0, alfa(0xFFF1DC, 0.55));
            }
            for (y, h) in [(199., 4.0), (211., 6.0)] {
                p.linia(&[(8., y), (216., y)], h, alfa(0xFFF1DC, 0.55));
            }
        });
    }
    fn domek_przod(&self, p: &mut Plotno, czas: f32) {
        // Frędzle koca.
        for i in 0..20 {
            let x = 17.0 + i as f32 * 10.0;
            p.linia(&[(x, 219.0), (x + (czas * 1.4 + x).sin() * 0.8, 226.0)], 4.0, 0xFFF1DC);
        }
        p.linia(&[(16., 219.), (208., 219.)], 4.5, 0xDC6258);
        yuzu(p, 32.0, 208.0, 9.5);
        yuzu(p, 48.0, 212.0, 8.5);
        // Strzecha w trzech warstwach, od dołu do góry.
        for (y, x0, x1, k) in [(96., 14., 210., 0xD9AE62), (76., 34., 190., 0xE6BF74), (56., 58., 166., 0xF0CE88)] {
            let n = ((x1 - x0) / 9.0) as i32;
            for i in 0..=n {
                let u = i as f32 / n as f32;
                let x = lerp(x0, x1, u);
                let gora = lerp(x, 112.0, 0.24);
                let k = if i % 2 == 0 { k } else { ciemniej(k, 0.1) };
                let maj = (czas * 1.3 + x * 0.08).sin() * 0.8;
                p.linia(&[(gora, y - 27.0), (x + maj, y + ((i * 5) % 3) as f32 * 1.5)], 11.0, k);
            }
        }
        p.linia(&[(76., 30.), (148., 30.)], 13.0, 0xB9854F);
        p.linia(&[(78., 27.), (146., 27.)], 3.0, alfa(0xFFFFFF, 0.3));
        for x in [90.0, 112.0, 134.0] {
            p.linia(&[(x, 24.0), (x, 37.0)], 4.0, 0x8A5E3C);
        }
        // Lampion.
        p.grupa(|p| {
            p.obroc((czas * 1.2).sin() * 4.0, 186.0, 100.0);
            p.linia(&[(186., 98.), (186., 110.)], 2.2, 0x8A5E3C);
            p.elipsa(186.0, 124.0, 13.0, 14.0, promien((186., 126.), 15.0, 0xFFF0A8, 0xFF9A5C));
            for d in [-6.0, 0.0, 6.0] {
                p.linia(&[(186. - 11.5, 124. + d), (186., 125.5 + d), (186. + 11.5, 124. + d)], 1.4, alfa(0xD96B45, 0.5));
            }
            p.linia(&[(180., 110.5), (192., 110.5)], 4.0, 0x8A5E3C);
            p.linia(&[(180., 137.5), (192., 137.5)], 4.0, 0x8A5E3C);
        });
    }
}

impl Zwierzak {
    /// W czapce głowa schodzi niżej, żeby yuzu zmieściło się na płótnie.
    fn znizenie(&self, z: &Poza, t: f32) -> f32 {
        if z.stroj.czapka { 9.0 * (plynnie(0.0, 0.1, t) - plynnie(0.88, 1.0, t)) } else { 0.0 }
    }
}

fn yuzu(p: &mut Plotno, x: f32, y: f32, r: f32) {
    p.elipsa(x, y, r, r * 0.95, promien((x - r * 0.3, y - r * 0.4), r * 1.7, 0xFFC94F, 0xF58A2E));
    for (dx, dy) in [(0.35, 0.2), (0.0, 0.45), (-0.4, 0.25), (0.5, -0.2)] {
        p.elipsa(x + dx * r, y + dy * r, r * 0.07, r * 0.07, alfa(0xD96F22, 0.6));
    }
    p.elipsa(x - r * 0.4, y - r * 0.42, r * 0.24, r * 0.15, alfa(0xFFFFFF, 0.7));
    p.linia(&[(x, y - r * 0.85), (x + r * 0.05, y - r * 1.1)], r * 0.16, 0x7A5A3A);
    p.plama(&[(x + r * 0.05, y - r * 0.95), (x + r * 0.4, y - r * 1.3), (x + r * 0.85, y - r * 1.15), (x + r * 0.45, y - r * 0.85)], 0x6DBB58);
}

/// Odmiany do wyboru w oknie; pierwsza jest domyślna.
pub const ODMIANY: &[super::Odmiana] = &[
    ("Brązowa", &Zwierzak { futro: 0xC48E5E, lapki: 0xA5734D, pysk: 0xA06E50, nos: 0x7A5142, szczecina: 0x9A6850, ucho: 0x8A5848, wokol_oczu: None }),
    ("Piaskowa", &Zwierzak { futro: 0xEBCB94, lapki: 0xD3AE78, pysk: 0xC79C74, nos: 0x96694F, szczecina: 0xB98A58, ucho: 0xB27F62, wokol_oczu: None }),
    ("Czekoladowa", &Zwierzak { futro: 0x7F5442, lapki: 0x6A4538, pysk: 0x8E6654, nos: 0x5C3B35, szczecina: 0xB08468, ucho: 0x54363A, wokol_oczu: Some(0xC9A48C) }),
];

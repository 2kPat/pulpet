use super::{owieczka::{golo, rzedy, szer_glowy, szer_plecow}, panda::{gladko, jasne_powieki, obwodka_oczu}, smok::w_pozie};
use crate::{plotno::*, szkielet::*, ubranka};
use std::f32::consts::{PI, TAU};

/// Chmurka z loczków; Suri zamiast nich ma długie proste kędziory.
pub struct Zwierzak {
    welna: u32,
    twarz: u32,
    lapki: u32,
    ucho: u32,
    /// Ciemna sierść: oczy dostają jasną obwódkę.
    ciemna: bool,
    suri: bool,
    /// Tylko w sztuczce: ruch szczęki -1..1, nadęte policzki 0..1, obrót głowy w stopniach.
    zuje: f32,
    nadeta: f32,
    kiwa: f32,
}
const BIALA: Zwierzak = Zwierzak { welna: 0xFFF8EC, twarz: 0xF9DFC6, lapki: 0xF5DCC4, ucho: 0xF5B9AC, ciemna: false, suri: false, zuje: 0.0, nadeta: 0.0, kiwa: 0.0 };
const KARMELOWA: Zwierzak = Zwierzak { welna: 0xE2A661, twarz: 0xF8D9AE, lapki: 0xD2934F, ucho: 0xF6C3A4, ..BIALA };
const BRAZOWA: Zwierzak = Zwierzak { welna: 0x97614A, twarz: 0xCD9B7B, lapki: 0x7D4E3D, ucho: 0xD9A08E, ..BIALA };
const CZARNA: Zwierzak = Zwierzak { welna: 0x4C434F, twarz: 0x776A76, lapki: 0x3D3541, ucho: 0x9A8490, ciemna: true, ..BIALA };
const SURI: Zwierzak = Zwierzak { welna: 0xF0D5A4, twarz: 0xFDEBD2, lapki: 0xE8C79A, suri: true, ..BIALA };

fn poza3(z: &Poza, stoi: P, siedzi: P, spi: P) -> P {
    lerp_p(lerp_p(stoi, siedzi, z.siad), spi, z.sen)
}
impl Zwierzak {
    /// Kłąb wełny ze ślimaczkiem: ciemniejszy brzeg od dołu.
    fn loczek(&self, p: &mut Plotno, x: f32, y: f32, r: f32) {
        let k = self.welna;
        p.elipsa(x, y, r, r, ciemniej(k, 0.17));
        p.elipsa(x - r * 0.07, y - r * 0.11, r * 0.92, r * 0.9, promien((x - r * 0.3, y - r * 0.5), r * 1.7, jasniej(k, 0.22), k));
        if r > 8.0 {
            p.linia(&[(x + r * 0.42, y + r * 0.12), (x + r * 0.08, y + r * 0.42), (x - r * 0.34, y + r * 0.1), (x - r * 0.05, y - r * 0.28), (x + r * 0.16, y - r * 0.02)], 1.9, alfa(ciemniej(k, 0.4), 0.28));
        }
    }
    /// Prosty, lekko skręcony kędzior od skóry `a` do końca `b`.
    fn kedzior(&self, p: &mut Plotno, a: P, b: P, w: f32, i: usize) {
        let k = [self.welna, ciemniej(self.welna, 0.1), jasniej(self.welna, 0.3)][i % 3];
        let (x, y) = kierunek(a, b);
        let q = |t: f32, bok: f32| {
            let s = lerp_p(a, b, t);
            (s.0 - y * bok, s.1 + x * bok)
        };
        p.plama(&[q(-0.06, 0.0), q(0.05, w * 0.5), q(0.4, w * 0.6), q(0.75, w * 0.42), q(1.0, 0.0), q(0.75, -w * 0.3), q(0.4, -w * 0.48), q(0.05, -w * 0.5)], k);
        p.linia(&[q(0.15, -w * 0.12), q(0.45, w * 0.16), q(0.8, 0.0)], 1.8, alfa(ciemniej(self.welna, 0.45), 0.3));
    }
    /// Kędziory po obu stronach głowy i krótka grzywka z przedziałkiem.
    fn grzywa(&self, p: &mut Plotno, z: &Poza) {
        let fala = |i: usize| (z.czas * 1.7 + i as f32 * 0.8).sin() * 1.2 - ((z.krok - 0.1) * TAU * 2.0 + i as f32 * 0.3).sin() * 3.0 * z.ruch;
        let pasma: [(P, P); 6] = [((-34., -20.), (-52., 34.)), ((-28., -32.), (-45., 22.)), ((-18., -40.), (-39., 2.)), ((-6., -46.), (-27., -15.)), ((4., -46.), (-8., -14.)), ((9., -46.), (5., -17.))];
        for (i, (a, b)) in pasma.into_iter().enumerate() {
            if z.stroj.czapka && i > 2 {
                continue;
            }
            for s in [-1.0, 1.0] {
                self.kedzior(p, (6.0 + s * (6.0 - a.0), a.1), (6.0 + s * (6.0 - b.0) - 8.0 * s.max(0.0) * (i < 3) as u8 as f32 + fala(i), b.1), 14.0, i + (s > 0.0) as usize);
            }
        }
    }
}

impl Postac for Zwierzak {
    fn futro(&self) -> u32 {
        self.welna
    }
    fn lapki(&self) -> u32 {
        self.lapki
    }
    fn ogon(&self, p: &mut Plotno, z: &Poza) {
        let m = rytm(z.czas, 2.4, 12.0, z.radosc, 0.0) * lerp(4.0, 13.0, z.radosc) * (1.0 - z.sen * 0.85) + ((z.krok - 0.2) * TAU).sin() * 7.0 * z.ruch;
        p.obroc(m + 26.0 * z.radosc - 10.0 * z.smutek + 14.0 * z.sen, 0.0, 0.0);
        if self.suri {
            for (i, b) in [(-6., 34.), (-20., 28.), (-13., 35.)].into_iter().enumerate() {
                self.kedzior(p, (-3.0 - 3.0 * i as f32, -4.0), b, 14.0, i);
            }
        } else {
            for (x, y, r) in [(-13., 19., 8.), (-13., 9., 10.5), (-6., -1., 12.5)] {
                self.loczek(p, x, y, r);
            }
        }
    }
    fn na_tulowiu(&self, p: &mut Plotno, z: &Poza) {
        // Wełna po obrysie i w środku tułowia, od dołu do góry; ubranko ją przykrywa.
        let (s, r) = (poza3(z, (106., 166.), (108., 177.), (94., 187.)), poza3(z, (39., 23.), (33., 28.), (45., 18.)));
        // Sweter, płaszcz i pszczółka zaczynają się dalej z tyłu niż kurtka.
        let dluzej = match z.stroj.ma(ubranka::TULOW) { Some((1, _)) => 24.0, Some((2, _)) => 33.0, Some((3, _)) => 90.0, _ => 0.0 };
        let pas = poza3(z, (101., 0.), (100., 0.), (86., 0.)).0 - dluzej;
        let widac = |x: f32| if x < pas { !z.stroj.spodenki } else { !z.stroj.kurtka };
        if self.suri {
            let fala = |i: usize| (z.czas * 1.6 + i as f32 * 0.7).sin() * 1.3 - ((z.krok - 0.15) * TAU * 2.0 + i as f32 * 0.4).sin() * 3.0 * z.ruch;
            for (rzad, (dy, dl)) in [(0.1, 27.0), (-0.45, 27.0), (-0.95, 26.0)].into_iter().enumerate() {
                for i in 0..10 {
                    let u = i as f32 / 4.5 - 1.0 + 0.1 * (rzad % 2) as f32;
                    let a = (s.0 + u * r.0, s.1 + r.1 * (dy + 0.45 * u * u));
                    if widac(a.0) {
                        let dol = (a.1 + dl).min(lerp(202.0, 207.0, z.sen));
                        self.kedzior(p, a, (a.0 + u * 7.0 + fala(i), dol.max(a.1 + 8.0)), 13.0, i + rzad);
                    }
                }
            }
            return;
        }
        for (k, ile, od, promien) in [(1.0, 13, 0.0, 12.0), (0.52, 7, 0.4, 13.0)] {
            // Pary po obu stronach: najpierw najniższe.
            for i in 0..ile {
                let a = PI * 0.5 + (i / 2) as f32 * TAU / ile as f32 * if i % 2 == 0 { 1.0 } else { -1.0 } + od;
                let q = (s.0 + a.cos() * r.0 * k, s.1 + a.sin() * r.1 * k);
                if widac(q.0) {
                    self.loczek(p, q.0, q.1, promien);
                }
            }
        }
    }
    fn efekty(&self, p: &mut Plotno, z: &Poza) {
        // Loki na szyi zasłaniają zapięcie peleryny, więc wiąże się ją jeszcze raz na wierzchu.
        if let (true, Some((2, barwa))) = (z.sen < 0.3, z.stroj.ma(ubranka::PLECY)) {
            let k = *ubranka::MIEJSCA[ubranka::PLECY].1[2].kolory.get(barwa).unwrap_or(&0xE23D4E);
            let c = w_pozie(z, [(136., 142.), (130., 140.), (146., 196.), (122., 126.)]);
            let sznur = [(-30., -2.), (-14., 11.), (4., 14.), (20., 9.), (30., -3.)].map(|(x, y)| (x + c.0, y + c.1 - podskok(z)));
            p.linia(&sznur, 7.0, jasniej(k, 0.12));
            p.elipsa(sznur[2].0, sznur[2].1, 6.5, 6.5, 0xE9A92C);
            p.elipsa(sznur[2].0 - 0.5, sznur[2].1 - 1.0, 5.0, 5.0, 0xFFD66B);
        }
        // Wełniane portki na bliższych łapkach; w leżeniu chowają się pod tułowiem i głową.
        let zostaje = (1.0 - z.sen * 2.5).max(0.0);
        for (q, ubrana) in [(poza3(z, (78., 183.), (87., 189.), (66., 196.)), z.stroj.spodenki), (poza3(z, (124., 180.), (122., 173.), (122., 196.)), z.stroj.kurtka)] {
            if ubrana || zostaje < 0.1 {
                continue;
            }
            let y = q.1 - podskok(z);
            if self.suri {
                for (i, dx) in [-8.0, 8.0, 0.0].into_iter().enumerate() {
                    self.kedzior(p, (q.0 + dx, y - 12.0), (q.0 + dx * 1.2 + 1.0, y - 12.0 + 26.0 * zostaje), 12.0, i);
                }
            } else {
                for (dx, dy, r) in [(1., 7., 10.5), (-6., -1., 10.), (7., -2., 10.)] {
                    self.loczek(p, q.0 + dx, y + dy, r * zostaje);
                }
            }
        }
    }
    /// Mniejsza głowa wyżej: spod niej widać szyję. W kurtce siedzi w kołnierzu, a zakrywając oczy, chyli się do łapek.
    fn uklad_glowy(&self, z: &Poza) -> Uklad {
        let s = lerp(0.86, 0.9, z.sen);
        Uklad { dx: 1.0 - 5.0 * z.sen, lot: lerp(if z.stroj.kurtka { 4.0 } else { 15.0 } * (1.0 - z.sen), -1.0, z.zakrywa), obrot: self.kiwa, sx: s, sy: s }
    }
    fn uszy_tyl(&self, p: &mut Plotno, z: &Poza) {
        let maj = (z.czas * 1.6).sin() * 2.0 + (z.krok * TAU * 2.0).cos() * 5.0 * z.ruch + (z.czas * 11.0).sin() * 4.0 * z.radosc;
        for (x, s) in [(-31.0, 1.0), (41.0, -1.0)] {
            p.grupa(|p| {
                p.przesun(x - 5.0 * z.tyl, -30.0);
                p.skaluj(s, 1.0, 0.0, 0.0);
                p.obroc(maj * s - 9.0 - 62.0 * z.smutek * (1.0 - z.sen) - 44.0 * z.zlosc - 22.0 * z.sen, 0.0, 0.0);
                p.plama(&[(-9., 10.), (-12., -12.), (-10., -32.), (-1., -47.), (7., -34.), (11., -12.), (9., 10.)], pion(-46.0, ciemniej(self.welna, 0.08), 0.0, ciemniej(self.welna, 0.16)));
                if z.tyl < 0.5 {
                    p.plama(&[(-4., 6.), (-6., -12.), (-5., -28.), (-1., -38.), (3., -28.), (5., -12.), (4., 6.)], self.ucho);
                }
            });
        }
        // Szyja, a pod kołnierzem tylko jej początek.
        let szyja: &[(f32, f32, f32)] = if z.stroj.kurtka { &[(-20., 36., 15.), (22., 36., 15.), (0., 38., 17.)] } else { &[(-15., 66., 14.), (15., 66., 14.), (0., 70., 14.), (-23., 54., 14.), (23., 54., 14.), (0., 56., 17.), (-26., 40., 14.), (26., 40., 14.)] };
        let krotsza = |y: f32| lerp(y, y.min(40.0), z.sen);
        if self.suri {
            for (i, x) in [-30., 30., -20., 20., -8., 8., 0.].into_iter().enumerate() {
                let y = if z.stroj.kurtka { 52.0 } else { 86.0 - f32::abs(x) * 0.5 };
                self.kedzior(p, (x, 22.0), (x * 0.9, lerp(y, 50.0, z.sen)), 17.0, i);
            }
            return;
        }
        for &(x, y, r) in szyja {
            self.loczek(p, x, krotsza(y), r);
        }
        // Wianek loczków wokół głowy.
        for i in 0..15 {
            let a = PI * 0.5 + (i as f32 + 0.5) / 15.0 * TAU;
            let q = (a.cos() * 48.0, a.sin() * 41.0 - 3.0);
            if !(z.stroj.czapka && q.1 < -28.0) {
                self.loczek(p, q.0, q.1, 12.5);
            }
        }
    }
    fn wzor_glowy(&self, p: &mut Plotno, z: &Poza) {
        p.plama(&[(8., -19.), (26., -27.), (45., -17.), (54., 6.), (48., 29.), (28., 43.), (8., 46.), (-12., 43.), (-32., 29.), (-38., 6.), (-29., -17.), (-10., -27.)], pion(-26.0, self.twarz, 46.0, jasniej(self.twarz, 0.2)));
        if self.ciemna {
            obwodka_oczu(p, self.oczy(), z);
        }
    }
    fn pyszczek(&self, p: &mut Plotno, z: &Poza) {
        if self.ciemna {
            jasne_powieki(p, self.oczy(), z);
        } else if z.radosc.max(z.sen) <= 0.5 && z.mrug <= 0.7 {
            // Długie rzęsy.
            for ((x, y), s) in self.oczy().into_iter().zip([-1.0, 1.0]) {
                for (dx, dy, ex, ey) in [(9.0, -8.0, 14.5, -12.5), (10.8, -3.5, 17.0, -5.5)] {
                    p.linia(&[(x + s * dx, y + dy), (x + s * ex, y + ey)], 2.6, CIEMNY);
                }
            }
        }
        let jasna = jasniej(self.twarz, 0.55);
        p.przesun(self.zuje * 2.5, 0.0);
        p.elipsa(8.0, 25.5, 17.0 + 5.0 * self.nadeta, 13.5, jasna);
        if self.nadeta > 0.02 {
            for x in [-9.0, 25.0] {
                p.elipsa(x, 27.0, 13.0 * self.nadeta, 11.5 * self.nadeta, jasna);
            }
        }
        if self.nadeta > 0.3 {
            p.elipsa(8.0, 30.0, 3.4, 3.8, 0x8C3044);
        } else {
            usmiech(p, 8.0, 22.0 + self.zuje.abs() * 1.2, z);
        }
        p.przesun(-self.zuje * 2.5, 0.0);
        p.plama(&[(1.5, 15.5), (8., 14.), (14.5, 15.5), (12., 20.), (8., 23.), (4., 20.)], if self.ciemna { CIEMNY } else { 0x6B4246 });
        p.elipsa(5.8, 16.4, 2.2, 1.2, alfa(0xFFFFFF, 0.6));
    }
    fn tyl_uklad_glowy(&self, z: &Poza) -> Uklad {
        let u = self.uklad_glowy(z);
        // Do kubełka schyla całą szyję.
        Uklad { dx: 0.0, lot: u.lot * (1.0 - 0.7 * z.schyla), ..u }
    }
    fn je_popcorn(&self) -> crate::tyl::Je {
        crate::tyl::Je::Pysk
    }
    fn tyl_grzbiet(&self, p: &mut Plotno, z: &Poza) {
        p.przesun(110.0, 0.0);
        if self.suri {
            for (i, (x, y)) in rzedy((180.0, 134.0), 4, 10.0, szer_plecow, |y| golo(z, y)).into_iter().enumerate() {
                let fala = (z.czas * 1.6 + i as f32 * 0.7).sin() * 1.2;
                self.kedzior(p, (x, y), (x * 1.1 + fala, y + if z.stroj.spodenki { 172.0 - y } else { 28.0 }), 13.0, i);
            }
            return;
        }
        for (x, y) in rzedy((195.0, 132.0), 6, 18.0, szer_plecow, |y| golo(z, y)) {
            self.loczek(p, x, y, 12.5);
        }
    }
    fn tyl_uszu(&self, p: &mut Plotno, z: &Poza) {
        let widac = |y: f32| !z.stroj.czapka || y > -26.0;
        if self.suri {
            // Przedziałek na środku, kędziory spływają na obie strony.
            for (i, (x, y)) in rzedy((14.0, -46.0), 5, 11.0, szer_glowy, widac).into_iter().enumerate() {
                self.kedzior(p, (x * 0.92, y), (x * 1.12, y + 32.0), 14.0, i);
            }
            return;
        }
        for (x, y) in rzedy((32.0, -46.0), 6, 18.0, szer_glowy, widac) {
            self.loczek(p, x, y, 13.0);
        }
    }
    /// Szyja sunie szeroko na boki i ugina się na każde uderzenie, jak u tancerki, a potem alpaka idzie jak po wybiegu i zarzuca grzywką.
    fn ruch_tanca(&self, b: f32, z: &mut Poza) -> Option<Uklad> {
        let (bum, bok, takt) = (bum(b), na_boki(b), b.rem_euclid(8.0));
        let wybieg = gladko(takt, 3.5, 4.2) * (1.0 - gladko(takt, 7.4, 8.0));
        let rzut = [0.0, 0.0, bum, 0.0][b.round().rem_euclid(4.0) as usize] * wybieg;
        // Przymrużone oczy gwiazdy.
        (z.mrug, z.pysk) = (0.45, 0.35 * (1.0 - bum) * (1.0 - wybieg));
        z.glowa = (17.0 * bok * (1.0 - wybieg), lerp(15.0 * bum - 5.0, 2.0 * bum - 4.0 * rzut, wybieg), lerp(12.0, 4.0, wybieg) * bok - 17.0 * rzut);
        (z.ruch, z.krok) = (wybieg, (b * 0.5).rem_euclid(1.0).max(0.001));
        z.merda = lerp(-18.0 * bok, 16.0 * bok, wybieg);
        Some(Uklad { dx: lerp(-8.0 * bok, 11.0 * (b * PI * 0.5).sin(), wybieg), obrot: 3.0 * bok * wybieg, sx: 1.0 + 0.04 * bum * (1.0 - wybieg), sy: 1.0 - lerp(0.09, 0.03, wybieg) * bum, ..Default::default() })
    }
    fn uszy_przod(&self, p: &mut Plotno, z: &Poza) {
        if z.tyl > 0.5 {
            return;
        }
        p.przesun(z.patrz.0 * 2.5, z.patrz.1 * 2.0);
        if self.suri {
            self.grzywa(p, z);
        } else if !z.stroj.czapka {
            for (x, y, r) in [(-31., -28., 11.5), (43., -28., 11.5), (-17., -33., 13.), (30., -33., 13.), (-2., -30., 12.5), (16., -30., 12.5), (-22., -47., 12.), (32., -47., 12.), (-6., -51., 14.), (18., -51., 14.), (6., -44., 14.5)] {
                self.loczek(p, x, y, r);
            }
        }
    }

    fn sztuczka(&self) -> (&'static str, f32) {
        ("Pluje do celu", 3.6)
    }
    fn calosc(&self, p: &mut Plotno, z: &Poza) -> bool {
        let t = z.trik;
        if t <= 0.0 {
            return false;
        }
        // Żuje, odchyla się z nadętymi policzkami i strąca puszkę z pieńka.
        let (strzal, traf) = (0.5, 0.58);
        let scena = gladko(t, 0.0, 0.1) - gladko(t, 0.92, 1.0);
        let zuje = gladko(t, 0.1, 0.14) - gladko(t, 0.36, 0.4);
        let nadeta = gladko(t, 0.36, 0.46) - gladko(t, strzal, strzal + 0.02);
        let wyrzut = gladko(t, strzal - 0.02, strzal + 0.02) - gladko(t, 0.56, 0.66);
        let ja = Zwierzak { zuje: (t * 46.0).sin() * zuje, nadeta, kiwa: -13.0 * nadeta + 11.0 * wyrzut, ..*self };
        let z0 = Poza {
            trik: 0.0,
            ruch: 0.0,
            siad: z.siad * (1.0 - scena),
            radosc: z.radosc.max(gladko(t, 0.6, 0.64) - gladko(t, 0.9, 0.98)),
            patrz: lerp_p(z.patrz, (1.0, 0.7), scena),
            ..*z
        };
        let x0 = -28.0 * scena;
        pieniek(p, scena);
        p.grupa(|p| {
            p.przesun(x0 + 3.0 * wyrzut, 0.0);
            p.skaluj(1.0 + 0.03 * nadeta, 1.0 - 0.03 * nadeta, OS, ZIEMIA);
            rysuj(p, &ja, &z0);
        });
        // Puszka: stoi, po trafieniu robi salto i ląduje obok pieńka.
        let lot = ((t - traf) / 0.17).clamp(0.0, 1.0);
        p.grupa(|p| {
            p.przesun(lerp(203.0, 216.0, lot), lerp(170.0, 202.0, lot) - 200.0 * lot * (1.0 - lot));
            p.skaluj(scena, scena, 0.0, 14.0);
            p.obroc(450.0 * lot, 0.0, 0.0);
            puszka(p);
        });
        let w = (t - strzal) / (traf - strzal);
        if (0.0..1.0).contains(&w) {
            for i in 0..3 {
                let w = (w - i as f32 * 0.12).max(0.0);
                let r = 5.5 - 1.3 * i as f32;
                p.elipsa(lerp(128.0, 196.0, w), lerp(if z.stroj.kurtka { 131.0 } else { 120.0 }, 166.0, w) - 60.0 * w * (1.0 - w), r, r, 0x9BD6F4);
            }
        }
        let b = (t - traf) / 0.16;
        if (0.0..1.0).contains(&b) {
            for i in 0..6 {
                let a = -PI + i as f32 / 5.0 * PI;
                let (d, r) = (10.0 + 20.0 * b.sqrt(), 4.6 * (1.0 - b));
                p.elipsa(203.0 + a.cos() * d, 164.0 + a.sin() * d, r, r, if i % 2 == 0 { 0xFFC93C } else { 0x9BD6F4 });
            }
        }
        true
    }

    /// Prawdziwe alpaki z radości skaczą na czterech sztywnych nogach naraz.
    fn odruch(&self) -> (&'static str, f32) {
        ("Skacze jak sprężynka", 2.2)
    }
    fn ruch_odruchu(&self, k: f32, z: &mut Poza) -> Uklad {
        let u = ((k - 0.1) / 0.78).clamp(0.0, 0.999) * 3.0;
        let hop = (u.fract() * PI).sin();
        let przysiad = gladko(k, 0.0, 0.08) * (1.0 - gladko(k, 0.9, 1.0)) * (1.0 - hop).powi(4);
        z.radosc = gladko(k, 0.1, 0.16) - gladko(k, 0.92, 1.0);
        Uklad {
            lot: [18.0, 32.0, 20.0][u as usize] * hop,
            obrot: [-5.0, 6.0, -3.0][u as usize] * hop,
            sx: 1.0 + 0.08 * przysiad - 0.03 * hop,
            sy: 1.0 - 0.12 * przysiad + 0.04 * hop,
            ..Default::default()
        }
    }

    fn domek(&self) -> &'static str {
        "chatka w Andach"
    }
    fn w_domku(&self) -> P {
        (-9.0, -5.0)
    }
    fn domek_tyl(&self, p: &mut Plotno, _czas: f32) {
        p.wypelnij(&wielokat(&[(46., 78.), (174., 78.), (174., 209.), (46., 209.)]), pion(78.0, 0x5C3140, 209.0, 0x8E4F48));
        // Tkany kilim na ścianie i kolorowe posłanie.
        for (i, k) in [0xF2B544, 0x3FA79A, 0xF08A5D].into_iter().enumerate() {
            let y = 126.0 + i as f32 * 9.0;
            p.linia(&[(76., y), (110., y + 3.0), (144., y)], 9.5, ciemniej(k, 0.42));
        }
        p.elipsa(110.0, 208.0, 62.0, 12.0, 0xC9464F);
        p.elipsa(110.0, 206.0, 56.0, 9.0, 0xF2B544);
        p.elipsa(110.0, 206.0, 48.0, 6.5, 0xF4776A);
    }
    fn domek_przod(&self, p: &mut Plotno, czas: f32) {
        const GLINA: u32 = 0xF1D2A6;
        let sciana = plama(&[(26., 210.), (28., 140.), (36., 84.), (110., 70.), (184., 84.), (192., 140.), (194., 210.), (186., 215.), (110., 216.), (34., 215.)]);
        let wejscie = plama(&[(56., 214.), (54., 158.), (64., 116.), (110., 98.), (156., 116.), (166., 158.), (164., 214.), (110., 224.)]);
        p.z_otworem(&sciana, &wejscie, pion(70.0, jasniej(GLINA, 0.25), 214.0, ciemniej(GLINA, 0.1)));
        // Kamienna podmurówka.
        for (x, y, rx, k) in [(34., 207., 12., 0), (47., 209., 9., 1), (32., 193., 9., 2), (45., 196., 8., 0), (36., 181., 8., 1), (186., 207., 12., 1), (173., 209., 9., 2), (188., 193., 9., 0), (175., 196., 8., 1), (184., 181., 8., 2)] {
            p.elipsa(x, y, rx, 7.0, ciemniej([0xC2A78F, 0xAE9486, 0xD3B99B][k], 0.2));
            p.elipsa(x - 0.6, y - 1.0, rx - 1.2, 5.8, [0xC2A78F, 0xAE9486, 0xD3B99B][k]);
        }
        // Tkana taśma wokół wejścia.
        for (w, k) in [(17.0, 0xD9525A), (10.5, 0xF2B544), (4.5, 0x3FA79A)] {
            p.linia(&[(50., 174.), (49., 156.), (60., 112.), (110., 92.), (160., 112.), (171., 156.), (170., 174.)], w, k);
        }
        // Pompony pod okapem.
        for i in 0..11 {
            let (x, y) = (25.0 + i as f32 * 17.0 + (czas * 1.8 + i as f32 * 0.9).sin() * 1.3, 92.0);
            p.elipsa(x, y, 5.4, 5.4, [0xF4776A, 0xFFF3DC, 0x7A5AA6][i % 3]);
            p.elipsa(x - 1.3, y - 1.5, 2.3, 2.1, alfa(0xFFFFFF, 0.45));
        }
        // Dach z okrągłych dachówek, najpierw dolny rząd.
        const DACH: u32 = 0xDB7350;
        for rzad in 0..4 {
            let (y, pol) = (76.0 - rzad as f32 * 17.0, 94.0 - rzad as f32 * 15.0);
            let ile = 9 - rzad;
            for i in 0..ile {
                let x = 110.0 - pol + (i as f32 + 0.5) * 2.0 * pol / ile as f32;
                let r = pol / ile as f32 + 0.8;
                let k = [DACH, jasniej(DACH, 0.14), ciemniej(DACH, 0.1)][(i * 2 + rzad) % 3];
                p.plama(&[(x - r, y - 15.0), (x + r, y - 15.0), (x + r, y), (x + r * 0.6, y + 8.0), (x, y + 10.0), (x - r * 0.6, y + 8.0), (x - r, y)], pion(y - 15.0, ciemniej(k, 0.2), y + 8.0, k));
            }
        }
        for x in [-1.0, 1.0] {
            p.linia(&[(110.0 + x * 95.0, 78.0), (110.0 + x * 74.0, 44.0), (110.0 + x * 46.0, 14.0)], 9.0, ciemniej(DACH, 0.12));
        }
        p.linia(&[(64., 14.), (110., 10.5), (156., 14.)], 11.0, ciemniej(DACH, 0.12));
        p.linia(&[(68., 11.5), (110., 8.0), (152., 11.5)], 2.8, alfa(0xFFFFFF, 0.35));
        // Kaktus z kwiatkiem.
        p.linia(&[(207., 212.), (207., 172.)], 15.0, 0x5FA765);
        p.linia(&[(207., 198.), (219., 195.), (220., 183.)], 9.0, 0x5FA765);
        p.linia(&[(204., 208.), (204., 172.)], 2.4, alfa(0xFFFFFF, 0.35));
        for (x, y) in [(209., 180.), (209., 192.), (209., 204.), (220., 187.)] {
            p.linia(&[(x, y), (x + 3.0, y - 2.0)], 1.8, 0xE9F5D4);
        }
        for i in 0..5 {
            let a = i as f32 / 5.0 * TAU - PI / 2.0;
            p.elipsa(207.0 + a.cos() * 4.6, 162.0 + a.sin() * 4.6, 3.8, 3.8, 0xF27C9B);
        }
        p.elipsa(207.0, 162.0, 3.0, 3.0, 0xFFD24D);
        p.plama(&[(195., 214.), (197., 205.), (207., 203.), (219., 206.), (222., 214.), (208., 217.)], 0xD9A06B);
    }
}

fn pieniek(p: &mut Plotno, s: f32) {
    p.grupa(|p| {
        p.przesun(203.0, 212.0);
        p.skaluj(s, s, 0.0, 0.0);
        p.plama(&[(-17., -27.), (17., -27.), (18., -8.), (22., 1.), (0., 4.), (-22., 1.), (-18., -8.)], pion(-27.0, 0xA8714F, 2.0, 0x84543F));
        p.elipsa(0.0, -27.0, 18.0, 5.5, 0xF0CFA0);
        p.obrysuj(&elipsa(0.0, -27.0, 9.0, 2.6).unwrap(), 1.8, 0xCF9C68);
    });
}

/// Puszka na 28 wysoka, (0,0) = środek.
fn puszka(p: &mut Plotno) {
    p.wypelnij(&wielokat(&[(-10., -12.), (10., -12.), (10., 12.), (-10., 12.)]), 0xE4524F);
    p.wypelnij(&wielokat(&[(-10., -5.), (10., -5.), (10., 5.), (-10., 5.)]), 0xFFF3DC);
    p.elipsa(0.0, 12.0, 10.0, 3.2, 0xAEBBC4);
    p.elipsa(0.0, -12.0, 10.0, 3.2, 0xD5DEE4);
    p.linia(&[(-6., -8.), (-6., 9.)], 2.6, alfa(0xFFFFFF, 0.4));
    serce(p, 1.5, 0.0, 4.0, 0xE4524F);
}

/// Odmiany do wyboru w oknie; pierwsza jest domyślna.
pub const ODMIANY: &[super::Odmiana] = &[("Biała", &BIALA), ("Karmelowa", &KARMELOWA), ("Brązowa", &BRAZOWA), ("Czarna", &CZARNA), ("Suri", &SURI)];

use super::{
    kucyk::{Pasmo, kopytka, wlosy},
    panda::{gladko, jasne_powieki, obwodka_oczu},
    zebra::{nogi, podskok, rekawiczka_na_wierzch},
};
use crate::{plotno::*, szkielet::*};
use std::f32::consts::{PI, TAU};

/// Chmurka na nóżkach; Valais ma zamiast niej długie loczki, czarny nos i zakręcone rogi.
pub struct Zwierzak {
    welna: u32,
    twarz: u32,
    pysk: u32,
    nos: u32,
    lapki: u32,
    ucho: (u32, u32),
    kopyto: u32,
    /// Ciemno wokół oczu: potrzebna jasna obwódka i jasne powieki.
    ciemna: bool,
    valais: bool,
}
const BIALA: Zwierzak = Zwierzak { welna: 0xFFFAF0, twarz: 0xFCE3D0, pysk: 0xFFF1E4, nos: 0xEE9A9C, lapki: 0xF3D3BD, ucho: (0xF6D6C0, 0xF6B3AE), kopyto: 0x8A6A66, ciemna: false, valais: false };
const CZARNY: u32 = 0x423943;

impl Zwierzak {
    /// Kłęby jednej chmury: najpierw wszystkie cienie, potem wszystkie światła, więc w środku nie ma granic.
    fn chmura(&self, p: &mut Plotno, kleby: &[(f32, f32, f32)]) {
        for &(x, y, r) in kleby {
            p.elipsa(x, y + 1.6, r, r, ciemniej(self.welna, 0.15));
        }
        for &(x, y, r) in kleby {
            p.elipsa(x - 0.5, y - 0.9, r * 0.93, r * 0.93, self.welna);
        }
    }
    fn zawijas(&self, p: &mut Plotno, (x, y): P, r: f32) {
        // Jasną kreskę widać na czarnej wełnie, ciemną na białej.
        for (dy, k) in [(1.6, jasniej(self.welna, 0.3)), (0.0, ciemniej(self.welna, 0.35))] {
            p.linia(&[(x - r, y + dy - r * 0.2), (x - r * 0.4, y + dy + r * 0.6), (x + r * 0.5, y + dy + r * 0.5), (x + r, y + dy - r * 0.4)], 2.4, alfa(k, 0.4));
        }
    }
    /// Rogi zakręcone jak ślimaki.
    fn rogi(&self, p: &mut Plotno) {
        for s in [-1.0, 1.0] {
            p.grupa(|p| {
                p.skaluj(s, 1.0, 0.0, 0.0);
                let os: Vec<P> = (0..=12)
                    .map(|i| {
                        let t = i as f32 / 12.0;
                        let (y, x) = (-2.5 + t * 6.6).sin_cos();
                        let r = lerp(19.0, 4.5, t);
                        (54.0 + x * r, -25.0 + y * r)
                    })
                    .collect();
                for (w, k) in [(12.5, 0xB08F66), (9.0, 0xE2C89C)] {
                    for (i, d) in os.windows(2).enumerate() {
                        p.linia(d, w * lerp(1.0, 0.55, i as f32 / 11.0), k);
                    }
                }
            });
        }
    }
    /// Falujące loczki Valais zwisające z punktów `skad`.
    fn loczki(&self, p: &mut Plotno, z: &Poza, skad: &[(f32, f32, f32)]) {
        let pasma: Vec<Pasmo> = skad.iter().map(|&(x, y, dl)| ([(x, y), (x - 4.5, y + dl * 0.28), (x + 3.5, y + dl * 0.54), (x - 3.5, y + dl * 0.78), (x + 3.0, y + dl)], 15.0)).collect();
        wlosy(p, z, &pasma, &[self.welna, ciemniej(self.welna, 0.07), jasniej(self.welna, 0.6)], 12.0 * z.ruch);
    }
}
/// Środek i promienie wełny na tułowiu.
fn tulow(z: &Poza) -> (P, P) {
    let w = |a, b, c, d| lerp_p(lerp_p(lerp_p(a, b, z.siad), c, z.sen), d, z.slupek);
    (w((106., 164.), (108., 176.), (93., 187.), (112., 168.)), w((40., 23.), (33., 29.), (46., 17.), (27., 36.)))
}

/// Rzędy punktów od `dol` do `gora`, trochę roztrzepane, w szerokości `szer(y)` od środka; bez zasłoniętych przez `widac`.
/// Tym samym sposobem kładzie wełnę na plecach i z tyłu głowy owieczka i alpaka.
pub(super) fn rzedy((dol, gora): P, ile: usize, krok: f32, szer: impl Fn(f32) -> f32, widac: impl Fn(f32) -> bool) -> Vec<P> {
    let mut q = vec![];
    for i in 0..ile {
        let y = lerp(dol, gora, i as f32 / (ile - 1) as f32);
        let w = szer(y);
        let n = ((2.0 * w / krok).round() as usize).max(1) + i % 2;
        if widac(y) {
            q.extend((0..=n).map(|j| {
                let (u, f) = (lerp(-1.0, 1.0, j as f32 / n as f32), (i * 5 + j * 3) as f32);
                (u * w + 2.2 * (f * 1.9).sin(), y + 7.0 * u * u - 3.0 + 2.6 * (f * 1.3).cos())
            }));
        }
    }
    q
}
/// Połowa szerokości pleców i tyłu głowy na wysokości `y`.
pub(super) fn szer_plecow(y: f32) -> f32 {
    if y < 178.0 { lerp(18.0, 42.0, ((y - 118.0) / 60.0).max(0.0).powf(0.7)) } else { lerp(42.0, 35.0, (y - 178.0) / 28.0) }
}
pub(super) fn szer_glowy(y: f32) -> f32 {
    50.0 * (1.0 - (y / 50.0).powi(2)).max(0.04).sqrt()
}
/// Czego na plecach nie zasłania ubranko: kurtka jest nad pasem, spodenki pod nim, a sweter i płaszcz wszędzie.
pub(super) fn golo(z: &Poza, y: f32) -> bool {
    if y < 172.0 { !z.stroj.kurtka } else { !z.stroj.spodenki && z.stroj.ma(crate::ubranka::TULOW).is_none_or(|(rzecz, _)| rzecz == 0) }
}

impl Postac for Zwierzak {
    fn futro(&self) -> u32 {
        self.welna
    }
    fn lapki(&self) -> u32 {
        self.lapki
    }
    fn ogon(&self, p: &mut Plotno, z: &Poza) {
        let m = rytm(z.czas, 2.4, 14.0, z.radosc, 0.0) * lerp(4.0, 15.0, z.radosc) * (1.0 - z.sen * 0.85) + ((z.krok - 0.2) * TAU).sin() * 8.0 * z.ruch;
        p.obroc(m + 24.0 * z.radosc - 8.0 * z.smutek + 24.0 * z.sen.max(z.slupek), 0.0, 0.0);
        if self.valais {
            self.loczki(p, z, &[(-14., -6., 30.), (-4., -8., 32.), (-10., -8., 35.)]);
        } else {
            self.chmura(p, &[(-15., 16., 8.5), (-14., 6., 10.5), (-6., -2., 12.)]);
        }
    }
    fn na_tulowiu(&self, p: &mut Plotno, z: &Poza) {
        let (s, r) = tulow(z);
        // Sweter i płaszcz sięgają zadu, kurtka tylko do pasa.
        let caly = z.stroj.kurtka && z.stroj.jakie[crate::ubranka::TULOW].0 != 0;
        let (dol, gora) = (!z.stroj.spodenki && !caly, !z.stroj.kurtka);
        let pas = lerp(lerp(lerp(101.0, 100.0, z.siad), 86.0, z.sen), 108.0, z.slupek);
        // Jak daleko punkt jest przed pasem; w słupku pas leży w poprzek.
        let przed = |q: P| lerp(q.0 - pas, 173.0 - q.1, z.slupek);
        let welna = |q: P| if przed(q) < 0.0 { dol } else { gora };
        // Dokąd zwisa: nad kaloszami jest podwinięta, a w słupku kończy się nad spodenkami.
        let ziemia = if !dol { lerp(207.0, 180.0, z.slupek) } else if z.stroj.buty { 194.0 } else { 207.0 };
        if self.valais {
            let mut skad = vec![];
            for (rzad, (v, dl)) in [(0.15, 27.0), (-0.42, 28.0), (-0.98, 27.0)].into_iter().enumerate() {
                for i in 0..9 {
                    let u = i as f32 / 4.0 - 1.0 + 0.1 * (rzad % 2) as f32;
                    let q = (s.0 + u * r.0, s.1 + r.1 * (v * lerp(1.0, 1.5, z.sen) + 0.4 * u * u));
                    if welna(q) {
                        skad.push((q.0, q.1, (ziemia - 1.0 - q.1).clamp(8.0, dl)));
                    }
                }
            }
            self.loczki(p, z, &skad);
        } else {
            let mut kleby = vec![];
            let mut klab = |x: f32, y: f32, kr: f32| {
                let q = (s.0 + x * r.0, (s.1 + y * r.1).min(ziemia - kr));
                if welna(q) {
                    // Przy ubranku kłąb cofa się tak, żeby kończył się na pasie.
                    let za = if !gora { (przed(q) + kr - 3.0).max(0.0) } else if !dol { (przed(q) - kr + 3.0).min(0.0) } else { 0.0 };
                    kleby.push((q.0 - za * (1.0 - z.slupek), q.1 + za * z.slupek, kr));
                }
            };
            for i in 0..13 {
                let (y, x) = (i as f32 / 13.0 * TAU + 0.2).sin_cos();
                klab(x, y, [14.0, 12.0, 13.0][i % 3]);
            }
            for x in [-0.55, -0.15, 0.2, 0.6] {
                klab(x, 0.0, r.1.min(r.0) * 0.98);
            }
            self.chmura(p, &kleby);
            for (x, y, w) in [(-0.72, -0.35, 7.5), (-0.3, 0.3, 6.5), (-0.22, -0.7, 6.0), (0.3, 0.5, 6.0), (0.75, 0.1, 6.5)] {
                let q = (s.0 + x * r.0, s.1 + y * r.1);
                if welna(q) {
                    self.zawijas(p, q, w);
                }
            }
        }
        p.przesun(0.0, podskok(z));
        kopytka(p, z, true, self.kopyto, self.lapki);
    }
    fn efekty(&self, p: &mut Plotno, z: &Poza) {
        // Wełniane portki na bliższych nóżkach; w leżeniu chowają się pod tułowiem i głową.
        let [.., tyl, przod] = nogi(z);
        let widac = (1.0 - 2.5 * z.sen).max(0.0);
        // Na dwóch łapkach ramię jest tuż pod brodą, więc kłębek ustępuje temu, co na szyi.
        let ramie = if z.stroj.ma(crate::ubranka::SZYJA).is_some() { widac * (1.0 - z.slupek) } else { widac };
        for ((biodro, stopa), slupek, ubrana, but, zostaje) in [(tyl, (97., 192.), z.stroj.spodenki, z.stroj.buty, widac), (przod, (100., 150.), z.stroj.kurtka, z.stroj.rekawiczki, ramie)] {
            if ubrana || zostaje < 0.1 {
                continue;
            }
            let (x, y) = lerp_p(lerp_p(biodro, stopa, 0.12), slupek, z.slupek);
            let y = if but { y - 11.0 } else { y };
            p.grupa(|p| {
                p.skaluj(zostaje, zostaje, x, y - 22.0);
                if self.valais {
                    self.loczki(p, z, &[(x - 8.0, y - 13.0, 24.0), (x + 9.0, y - 13.0, 24.0), (x, y - 14.0, 28.0)]);
                } else {
                    self.chmura(p, &[(x - 6.0, y, 10.0), (x + 7.0, y - 1.0, 10.0), (x + 1.0, y + 5.0, 10.5), (x, y - 8.0, 11.0)]);
                }
            });
        }
        kopytka(p, z, false, self.kopyto, self.lapki);
        rekawiczka_na_wierzch(p, z);
    }
    fn uklad_glowy(&self, z: &Poza) -> Uklad {
        Uklad { dx: -6.0 * z.sen, sx: 0.95, sy: 0.95, ..Default::default() }
    }
    fn uszy_tyl(&self, p: &mut Plotno, z: &Poza) {
        // Uszy odstają na boki i lekko opadają.
        let maj = (z.czas * 1.6).sin() * 3.0 - (z.krok * TAU * 2.0).cos() * 9.0 * z.ruch + (z.czas * 11.0).sin() * 6.0 * z.radosc;
        for s in [-1.0, 1.0] {
            p.grupa(|p| {
                p.przesun(4.0 * (1.0 - z.tyl), 0.0);
                p.skaluj(s, 1.0, 0.0, 0.0);
                p.przesun(44.0, -9.0);
                p.obroc(14.0 + maj - 16.0 * z.radosc + 34.0 * z.smutek + 10.0 * z.sen - 26.0 * z.zlosc, 0.0, 0.0);
                p.plama(&[(-8., -8.), (8., -13.), (25., -9.), (36., 3.), (25., 10.), (8., 10.), (-8., 8.)], self.ucho.0);
                if z.tyl < 0.5 {
                    p.plama(&[(0., -3.), (10., -7.), (22., -4.), (29., 3.), (21., 5.5), (9., 5.), (0., 4.)], self.ucho.1);
                }
            });
        }
    }
    fn wzor_glowy(&self, p: &mut Plotno, z: &Poza) {
        p.elipsa(4.0, 2.0, 66.0, 60.0, promien((-10.0, -12.0), 74.0, jasniej(self.twarz, 0.2), ciemniej(self.twarz, 0.06)));
        if self.valais {
            // Czarne okulary i nos, jak namalowane tuszem.
            for (x, y) in self.oczy() {
                p.elipsa(x, y + 1.0, 16.5, 18.5, CZARNY);
            }
            p.plama(&[(8., -3.), (16., 7.), (23., 17.), (19., 25.), (8., 27.), (-3., 25.), (-7., 17.), (0., 7.)], CZARNY);
        }
        if self.ciemna {
            obwodka_oczu(p, self.oczy(), z);
        }
    }
    fn miejsce_na_brwi(&self) -> bool {
        false
    }
    fn pyszczek(&self, p: &mut Plotno, z: &Poza) {
        if self.ciemna {
            jasne_powieki(p, self.oczy(), z);
        }
        if !self.valais {
            p.elipsa(8.0, 27.0, 21.0, 15.0, self.pysk);
        }
        let y = if self.valais { 4.0 } else { 0.0 };
        usmiech(p, 8.0, 23.0 + y, z);
        p.linia(&[(8., 20.0 + y), (8., 24.5 + y)], 2.6, CIEMNY);
        p.plama(&[(0., 14.0 + y), (8., 12.8 + y), (16., 14.0 + y), (13., 19.0 + y), (8., 21.8 + y), (3., 19.0 + y)], self.nos);
        p.elipsa(5.2, 15.2 + y, 2.6, 1.3, alfa(0xFFFFFF, 0.6));
    }
    fn je_popcorn(&self) -> crate::tyl::Je {
        crate::tyl::Je::Pysk
    }
    fn tyl_kopytko(&self) -> Option<u32> {
        Some(self.kopyto)
    }
    fn tyl_grzbiet(&self, p: &mut Plotno, z: &Poza) {
        p.przesun(110.0, 0.0);
        if self.valais {
            let skad: Vec<_> = rzedy((176.0, 124.0), 4, 10.5, szer_plecow, |y| golo(z, y)).into_iter().map(|(x, y)| (x, y, if y > 170.0 || !z.stroj.spodenki { 31.0 } else { 172.0 - y })).collect();
            return self.loczki(p, z, &skad);
        }
        let kleby: Vec<_> = rzedy((195.0, 126.0), 6, 17.0, szer_plecow, |y| golo(z, y)).into_iter().map(|(x, y)| (x, y, 12.5)).collect();
        self.chmura(p, &kleby);
        for (x, y, r) in [(-24., 150., 6.5), (14., 160., 6.5), (-8., 178., 6.), (30., 182., 6.), (-32., 176., 5.5), (12., 194., 6.)] {
            if golo(z, y) {
                self.zawijas(p, (x, y), r);
            }
        }
    }
    fn tyl_uszu(&self, p: &mut Plotno, z: &Poza) {
        let widac = |y: f32| !z.stroj.czapka || y > -28.0;
        if self.valais {
            let skad: Vec<_> = rzedy((10.0, -48.0), 4, 10.5, szer_glowy, widac).into_iter().map(|(x, y)| (x, y, 32.0)).collect();
            self.loczki(p, z, &skad);
            return self.rogi(p);
        }
        let kleby: Vec<_> = rzedy((33.0, -47.0), 6, 17.0, szer_glowy, widac).into_iter().map(|(x, y)| (x, y, 13.0)).collect();
        self.chmura(p, &kleby);
        for (x, y, r) in [(-20., -36., 6.5), (14., -42., 6.5), (-32., -10., 6.), (2., -14., 6.5), (31., -16., 6.), (-14., 14., 6.5), (22., 12., 6.5), (2., 36., 6.)] {
            if widac(y) {
                self.zawijas(p, (x, y), r);
            }
        }
    }
    /// Siedzi i trzęsie się jak galaretka z chmurki, a potem hopsa na boki na sztywnych nóżkach; co czwarte uderzenie „beee”.
    fn ruch_tanca(&self, b: f32, z: &mut Poza) -> Option<Uklad> {
        let (bum, takt) = (bum(b), b.rem_euclid(8.0));
        let hopsa = gladko(takt, 3.5, 4.1) * (1.0 - gladko(takt, 7.5, 8.0));
        let nr = b.floor().rem_euclid(2.0) * 2.0 - 1.0;
        let beee = [0.0, 0.0, 0.0, bum][b.round().rem_euclid(4.0) as usize];
        (z.siad, z.radosc) = (1.0 - hopsa, 1.0);
        z.pysk = beee;
        z.glowa = (0.0, 5.0 * bum - 4.0 * beee, lerp(5.0 * na_boki(b), -4.0 * nr * (1.0 - bum), hopsa) - 6.0 * beee);
        // Ogonek trzepie dwa razy na uderzenie.
        z.merda = 14.0 * (b * TAU).sin();
        let drga = (b * TAU * 2.0).sin() * 0.02 * (1.0 - hopsa);
        Some(Uklad { dx: 13.0 * (b * PI * 0.5).sin() * hopsa, lot: 19.0 * (1.0 - bum) * hopsa, obrot: 6.0 * nr * (1.0 - bum) * hopsa, sx: 1.0 + 0.06 * bum + drga, sy: 1.0 - 0.07 * bum - drga })
    }
    fn uszy_przod(&self, p: &mut Plotno, z: &Poza) {
        if z.tyl > 0.5 {
            return;
        }
        p.przesun(4.0 + z.patrz.0 * 2.0, z.patrz.1 * 1.5);
        let goly = !z.stroj.czapka;
        if self.valais {
            self.rogi(p);
            let x: &[(f32, f32, f32)] = if goly { &[(-34., -36., 29.), (34., -36., 29.), (-24., -46., 30.), (25., -46., 30.), (-13., -51., 32.), (14., -51., 32.), (1., -54., 34.)] } else { &[(-37., -30., 27.), (37., -30., 27.), (-22., -32., 21.), (23., -32., 21.), (0., -34., 22.)] };
            return self.loczki(p, z, x);
        }
        // Wełniana czapeczka od ucha do ucha.
        let mut kleby = vec![(-45., -20., 11.), (45., -20., 11.), (-32., -27., 13.), (32., -27., 13.), (-16., -31., 13.), (17., -31., 13.), (0., -29., 13.)];
        if goly {
            kleby.extend([(-37., -36., 13.), (37., -36., 13.), (-24., -45., 14.), (24., -45., 14.), (-8., -50., 15.), (10., -50., 15.), (0., -40., 15.)]);
        }
        self.chmura(p, &kleby);
        if goly {
            for q in [(-22., -38.), (3., -45.), (26., -37.)] {
                self.zawijas(p, q, 6.5);
            }
        }
    }

    fn sztuczka(&self) -> (&'static str, f32) {
        ("Liczy owieczki", 4.0)
    }
    fn calosc(&self, p: &mut Plotno, z: &Poza) -> bool {
        // Kładzie się i liczy; po trzeciej owieczce zasypia, a na koniec się budzi.
        let t = z.trik;
        if t <= 0.0 {
            return false;
        }
        let kladzie = gladko(t, 0.0, 0.1) - gladko(t, 0.93, 1.0);
        let spi = gladko(t, 0.76, 0.82) - gladko(t, 0.93, 0.98);
        let sen = gladko(t, 0.1, 0.17) - gladko(t, 0.78, 0.84);
        if sen > 0.03 {
            // Dymek ze snem wyrasta znad głowy.
            for (x, y, r) in [(196., 104., 5.), (206., 88., 7.5)] {
                p.elipsa(x, y, r * sen, r * sen, 0xDCE7FB);
            }
            p.grupa(|p| {
                p.skaluj(sen, sen, 190.0, 80.0);
                for (x, y, rx, ry) in [(30., 44., 23., 24.), (62., 30., 34., 23.), (110., 27., 40., 22.), (160., 30., 36., 23.), (207., 44., 24., 24.), (70., 54., 44., 22.), (120., 54., 56., 23.), (172., 54., 42., 22.)] {
                    p.elipsa(x, y, rx, ry, 0xDCE7FB);
                }
                p.linia(&[(26., 67.), (120., 69.5), (212., 67.)], 5.0, 0x9CCB8B);
                for x in [109., 131.] {
                    p.linia(&[(x, 53.), (x, 67.)], 5.0, 0xB9835C);
                }
                for y in [56., 62.] {
                    p.linia(&[(102., y), (138., y)], 4.0, 0xCF9C70);
                }
                for i in 0..3 {
                    let f = (t - 0.17 - 0.2 * i as f32) / 0.21;
                    if !(0.0..1.0).contains(&f) {
                        continue;
                    }
                    let hop = ((f - 0.24) / 0.5).clamp(0.0, 1.0);
                    let s = 0.25 * gladko(f, 0.0, 0.1) * (1.0 - gladko(f, 0.9, 1.0));
                    p.grupa(|p| {
                        p.przesun(lerp(36.0, 206.0, f), 67.0 - 58.0 * hop * (1.0 - hop));
                        p.obroc(-16.0 * (hop * TAU).sin() * (1.0 - hop), 0.0, -20.0);
                        p.skaluj(s, s, 0.0, 0.0);
                        p.przesun(-OS, -ZIEMIA);
                        if s > 0.02 {
                            rysuj(p, self, &Poza { czas: z.czas, krok: f * 4.0, ruch: 1.3, radosc: 1.0, ..Default::default() });
                        }
                    });
                    // Przeskoczyła, więc się liczy.
                    let r = gladko(f, 0.56, 0.68) * (1.0 - gladko(f, 0.93, 1.0));
                    cyfra(p, i, (50.0, 43.0), r + 0.25 * (r * PI).sin());
                }
            });
        }
        let z0 = Poza {
            trik: 0.0,
            ruch: 0.0,
            siad: z.siad * (1.0 - kladzie),
            // Poniżej połowy oczy są jeszcze otwarte.
            sen: (z.sen * (1.0 - kladzie)).max(0.49 * kladzie).max(spi),
            mrug: z.mrug.max((gladko(t, 0.3, 0.7) * 0.68) * (1.0 - gladko(t, 0.95, 1.0))),
            patrz: lerp_p(z.patrz, (lerp(-0.9, 0.9, ((t - 0.17) / 0.2).rem_euclid(1.0)), -1.0), sen),
            pysk: z.pysk.max(0.9 * (gladko(t, 0.66, 0.71) - gladko(t, 0.74, 0.78))),
            ..*z
        };
        p.grupa(|p| {
            p.skaluj(1.0 - 0.06 * kladzie, 1.0 - 0.06 * kladzie, OS, ZIEMIA);
            rysuj(p, self, &z0);
        });
        for i in 0..3 {
            let f = ((t - 0.78) * 6.0 - i as f32 * 0.3).clamp(0.0, 1.0);
            let r = 8.5 * (0.5 + 0.6 * f) * (f * PI).sin();
            if r > 1.5 {
                let (x, y) = (84.0 - f * 20.0 + i as f32 * 5.0, 128.0 - f * 70.0);
                for l in [[(x - r, y - r), (x + r, y - r)], [(x + r, y - r), (x - r, y + r)], [(x - r, y + r), (x + r, y + r)]] {
                    p.linia(&l, 4.4, 0x7C8FD0);
                }
            }
        }
        true
    }

    fn odruch(&self) -> (&'static str, f32) {
        ("Hopsa na sztywnych nóżkach", 2.4)
    }
    fn ruch_odruchu(&self, k: f32, z: &mut Poza) -> Uklad {
        // Zastyga zdziwiona, cztery sztywne podskoki na boki i triumfalne „beee”.
        let u = ((k - 0.16) / 0.62).clamp(0.0, 0.9999) * 4.0;
        let (i, hop) = (u as usize, (u.fract() * PI).sin());
        let w = gladko(k, 0.06, 0.16) * (1.0 - gladko(k, 0.78, 0.86));
        let przysiad = w * (1.0 - hop).powi(3);
        let bok = |i: usize| [0.0, 9.0, -9.0, 7.0, 0.0][i];
        z.radosc = gladko(k, 0.2, 0.26) - gladko(k, 0.76, 0.82);
        z.pysk = gladko(k, 0.82, 0.87) - gladko(k, 0.95, 1.0);
        z.patrz = (0.0, -0.9 * z.pysk);
        Uklad {
            dx: lerp(bok(i), bok(i + 1), u.fract()),
            lot: [20.0, 26.0, 30.0, 18.0][i] * hop,
            obrot: [7.0, -8.0, 8.0, -5.0][i] * hop,
            sx: 1.0 + 0.08 * przysiad - 0.03 * hop,
            sy: 1.0 - 0.12 * przysiad + 0.04 * hop,
        }
    }

    fn domek(&self) -> &'static str {
        "bacówka"
    }
    fn w_domku(&self) -> P {
        (-4.0, -6.0)
    }
    fn domek_tyl(&self, p: &mut Plotno, czas: f32) {
        // Świerki za chatą i dym z komina.
        for (x, y, s) in [(20., 200., 1.0), (204., 200., 1.1)] {
            p.linia(&[(x, y), (x, y - 20.0)], 8.0, 0x7A5644);
            for (i, k) in [0x4E8A6B, 0x5B9A77, 0x6BAA85].into_iter().enumerate() {
                let (yy, w) = (y - 14.0 - i as f32 * 26.0 * s, (30.0 - i as f32 * 6.0) * s * 0.62);
                p.plama(&[(x - w, yy), (x - w * 0.4, yy - 22.0 * s), (x, yy - 40.0 * s), (x + w * 0.4, yy - 22.0 * s), (x + w, yy), (x, yy + 4.0)], k);
            }
        }
        for i in 0..3 {
            let f = (czas * 0.28 + i as f32 / 3.0).fract();
            let r = (4.0 + 6.0 * f) * (f * PI).sin();
            p.elipsa(156.0 + (f * 5.0 + i as f32).sin() * 4.0, 24.0 - f * 14.0, r, r * 0.9, 0xE6EBF2);
        }
        p.wypelnij(&wielokat(&[(148., 26.), (164., 26.), (164., 70.), (148., 70.)]), 0xA7A0A6);
        p.linia(&[(147., 26.), (165., 26.)], 5.0, 0x857D85);
        p.wypelnij(&wielokat(&[(48., 84.), (172., 84.), (172., 210.), (48., 210.)]), pion(84.0, 0x4E3432, 210.0, 0x8A5A42));
        for y in [122., 140., 158., 176.] {
            p.linia(&[(50., y), (170., y)], 2.4, alfa(0x2F1F22, 0.4));
        }
        // Wełniane posłanie w góralskie pasy.
        p.elipsa(110.0, 208.0, 63.0, 12.0, 0xC5454B);
        p.elipsa(110.0, 206.0, 56.0, 9.0, 0xFFF3DF);
        p.elipsa(110.0, 205.0, 45.0, 6.0, 0x3E7F9E);
    }
    fn domek_przod(&self, p: &mut Plotno, _czas: f32) {
        const BAL: u32 = 0xC98E5E;
        // Ściany z bali, końce wystają na rogach.
        for (i, y) in [204., 188., 172., 156., 140., 124., 108.].into_iter().enumerate() {
            let k = [BAL, jasniej(BAL, 0.12), ciemniej(BAL, 0.07)][i % 3];
            for (a, b, koniec) in [(30., 52., 30.), (168., 190., 190.)] {
                p.linia(&[(a, y), (b, y)], 15.0, ciemniej(k, 0.22));
                p.linia(&[(a, y - 1.2), (b, y - 1.2)], 12.0, k);
                p.elipsa(koniec, y - 0.5, 6.6, 6.8, 0xF0D2A4);
                p.obrysuj(&elipsa(koniec, y - 0.5, 3.2, 3.3).unwrap(), 1.4, 0xC79A67);
            }
        }
        // Futryna z łukiem.
        for (w, k) in [(12.0, 0x8A5A40), (7.0, 0xE3B27C)] {
            p.linia(&[(55., 209.), (55., 140.), (66., 108.), (110., 93.), (154., 108.), (165., 140.), (165., 209.)], w, k);
        }
        // Stromy dach z gontów, od okapu do kalenicy.
        const GONT: u32 = 0x8B6457;
        let dach = wielokat(&[(110., 9.), (210., 92.), (210., 106.), (10., 106.), (10., 92.)]);
        p.przytnij(&dach, |p| for rzad in 0..6 {
            let y = 90.0 - rzad as f32 * 15.0;
            let pol = (y - 9.0) * 1.2 + 17.0;
            let ile = 11 - rzad * 3 / 2;
            for i in 0..ile {
                let r = pol / ile as f32;
                let x = 110.0 - pol + (2 * i + 1) as f32 * r;
                let k = [GONT, jasniej(GONT, 0.1), ciemniej(GONT, 0.1), jasniej(GONT, 0.18)][(i * 3 + rzad * 2) % 4];
                p.plama(&[(x - r, y - 16.0), (x + r, y - 16.0), (x + r + 0.6, y + 4.0), (x, y + 10.0), (x - r - 0.6, y + 4.0)], pion(y - 14.0, ciemniej(k, 0.22), y + 8.0, k));
            }
        });
        for s in [-1.0, 1.0] {
            p.linia(&[(110.0 + s * 101.0, 94.0), (110.0, 11.0)], 9.0, 0x6A4A44);
            p.linia(&[(110.0 + s * 99.0, 91.0), (110.0, 9.5)], 3.0, alfa(0xFFFFFF, 0.25));
        }
        // Parzenica nad wejściem.
        p.elipsa(110.0, 60.0, 18.0, 18.0, 0x6A4A44);
        p.elipsa(110.0, 60.0, 15.0, 15.0, 0xFFF3DF);
        serce(p, 110.0, 61.0, 9.0, 0xD84A50);
        serce(p, 110.0, 60.5, 4.0, 0xFFF3DF);
        // Płotek i trawa.
        for x0 in [2.0, 184.0] {
            for y in [190., 202.] {
                p.linia(&[(x0 + 2.0, y), (x0 + 34.0, y)], 5.0, 0xD9A878);
            }
            for i in 0..3 {
                let x = x0 + 5.0 + i as f32 * 13.0;
                p.linia(&[(x, 183.), (x, 212.)], 7.0, 0xE9BE8C);
            }
        }
        for (x, k) in [(8., -20.), (15., 8.), (30., -12.), (40., 22.), (180., -22.), (192., 10.), (206., -10.), (216., 18.)] {
            super::lis::listek(p, (x, 217.0), k, 15.0, 0x7DB866);
        }
    }
}

/// Cyfra 1–3 (`nr` od zera) na 26 wysoka.
fn cyfra(p: &mut Plotno, nr: usize, (x, y): P, s: f32) {
    if s < 0.05 {
        return;
    }
    let d: &[P] = match nr {
        0 => &[(-6., -7.), (1., -13.), (1., -13.), (1., 13.), (1., 13.)],
        1 => &[(-8., -7.), (-1., -13.), (8., -7.), (4., 2.), (-8., 13.), (-8., 13.), (9., 13.), (9., 13.)],
        _ => &[(-8., -10.), (0., -13.), (8., -7.), (0., -0.5), (0., -0.5), (9., 6.), (0., 13.), (-9., 9.)],
    };
    p.grupa(|p| {
        p.przesun(x, y);
        p.skaluj(s, s, 0.0, 0.0);
        p.linia(d, 11.0, 0xFFFFFF);
        p.linia(d, 6.0, 0x5D74C4);
    });
}

/// Odmiany do wyboru w oknie; pierwsza jest domyślna.
pub const ODMIANY: &[super::Odmiana] = &[
    ("Biała", &BIALA),
    ("Czarnogłówka", &Zwierzak { twarz: 0x564B57, pysk: 0x988A95, nos: CIEMNY, lapki: 0x4B414C, ucho: (0x4B414C, 0x8A7480), kopyto: 0x2F2832, ciemna: true, ..BIALA }),
    ("Czarna", &Zwierzak { welna: 0x5B505E, twarz: 0x83737F, pysk: 0xB3A4AE, nos: CIEMNY, lapki: 0x463D49, ucho: (0x74656F, 0xB58F97), kopyto: 0x2F2832, ciemna: true, ..BIALA }),
    // Rasa ze szwajcarskiego kantonu Valais (Wallis), nie z Walii.
    ("Czarnonosa Valais", &Zwierzak { welna: 0xFDF5E6, twarz: 0xFFF9EE, pysk: 0xFFF9EE, nos: 0x2C2430, lapki: 0xF5EAD8, ucho: (CZARNY, 0x7A6670), kopyto: CZARNY, ciemna: true, valais: true }),
];

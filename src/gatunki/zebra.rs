use super::panda::gladko;
use crate::{plotno::*, szkielet::*};
use std::f32::consts::{PI, TAU};

const KOPYTO: u32 = 0x4A3F4A;

pub struct Zwierzak {
    futro: u32,
    pas: u32,
    /// Ile pasków na tułowiu, ich połowa szerokości i jak nisko schodzą (1 = po brzuch).
    ile: usize,
    szer: f32,
    dol: f32,
    /// Szerokość i wysokość uszu.
    ucho: P,
    /// Pyszczek od góry do dołu.
    pysk: (u32, u32),
    /// Kudłata grzywka i meszek źrebaka.
    puch: bool,
}
impl Zwierzak {
    /// Siła pasków: w połowie sztuczki spadają na ziemię (`trik` ujemny, patrz `calosc`).
    fn sila(&self, z: &Poza) -> f32 {
        let t = -z.trik;
        1.0 - gladko(t, 0.12, 0.3) + gladko(t, 0.66, 0.74)
    }
}
impl Postac for Zwierzak {
    fn futro(&self) -> u32 {
        self.futro
    }
    fn ogon(&self, p: &mut Plotno, z: &Poza) {
        let m = rytm(z.czas, 2.4, 9.0, z.radosc, 0.0) * lerp(5.0, 12.0, z.radosc) * (1.0 - 0.8 * z.sen) + ((z.krok - 0.2) * TAU).sin() * 7.0 * z.ruch;
        // Zwisa, a gdy zebra siada albo leży, kładzie się na ziemi.
        p.obroc(m + 14.0 * z.radosc.max(z.ruch.min(1.0)) + 46.0 * z.siad.max(z.sen).max(z.slupek) + 14.0 * z.sen, 0.0, 0.0);
        let s = 1.0 - 0.2 * z.sen;
        p.skaluj(s, s, 0.0, 0.0);
        let os = [(6., 0.), (-10., 0.), (-20., 10.), (-24., 22.)];
        if z.tyl > 0.5 {
            // Na pasiastych plecach jasny ogon ginąłby bez obwódki.
            p.linia(&os, 12.5, miks(self.futro, self.pas, 0.35));
        }
        p.linia(&os, 9.0, ciemniej(self.futro, 0.05));
        for (a, b) in [((-6., -4.), (-7., 4.)), ((-16., 1.), (-11., 8.)), ((-24., 11.), (-17., 13.))] {
            kreska(p, &[a, b], 3.6 * self.sila(z), self.pas);
        }
        p.plama(&[(-20., 16.), (-15., 26.), (-17., 38.), (-26., 47.), (-34., 40.), (-33., 27.), (-28., 17.)], ciemniej(self.pas, 0.1));
    }
    fn wzor_tulowia(&self, p: &mut Plotno, z: &Poza) {
        for i in 0..self.ile {
            let u = (i as f32 + 0.6) / self.ile as f32;
            // Co drugi pasek krótszy, jak u prawdziwej zebry.
            let v = self.dol * if i % 2 == 0 { 1.0 } else { 0.78 };
            pasek(p, na_ciele(z, u + 0.02, -0.2), na_ciele(z, u - 0.03, v * 0.5), na_ciele(z, u + 0.02, v), self.szer * self.sila(z), self.pas);
        }
    }
    fn na_tulowiu(&self, p: &mut Plotno, z: &Poza) {
        // Dalsze nóżki; bliższe są w `efekty`, bo szkielet rysuje je po tułowiu.
        p.przesun(0.0, podskok(z));
        let [tyl, przod, ..] = nogi(z);
        self.noga(p, z, tyl, true, false);
        if !na_oczach(z) {
            self.noga(p, z, przod, true, true);
        }
    }
    fn efekty(&self, p: &mut Plotno, z: &Poza) {
        let [_, przod_d, tyl, przod] = nogi(z);
        self.noga(p, z, tyl, false, false);
        rekawiczka_na_wierzch(p, z);
        if na_oczach(z) {
            self.noga(p, z, przod_d, false, true);
        }
        // Śpiąca zebra chowa bliższą przednią nóżkę pod głową.
        if z.sen < 0.35 {
            self.noga(p, z, przod, false, true);
        }
    }
    fn uszy_tyl(&self, p: &mut Plotno, z: &Poza) {
        // Stojąca grzywa: szczotka od czoła po kark, w pasy jak reszta.
        let w = (z.czas * 2.1).sin() * 1.2 + (z.krok * TAU * 2.0).cos() * 2.5 * z.ruch;
        let luk = |r: f32, i: usize| {
            let a = (-62.0 - i as f32 * 12.5 + w * r / 66.0).to_radians();
            (a.cos() * r, a.sin() * r)
        };
        if z.tyl < 0.5 {
            let grzywa: Vec<P> = (0..=10).map(|i| luk([65.0, 69.0][i % 2] - 0.05 * (i as f32 - 4.0).powi(2), i)).chain([(-30., 20.), (20., -20.)]).collect();
            let grzywa = plama(&grzywa);
            p.wypelnij(&grzywa, miks(ciemniej(self.futro, 0.12), self.pas, self.sila(z)));
            p.przytnij(&grzywa, |p| {
                for i in (1..10).step_by(2) {
                    p.linia(&[luk(20.0, i), luk(80.0, i)], 7.0, self.futro);
                }
            });
        }
        let maj = (z.czas * 1.9).sin() * 2.0 + (z.krok * TAU * 2.0).cos() * 5.0 * z.ruch + (z.czas * 12.0).sin() * 3.5 * z.radosc;
        for (x, s) in [(-35.0, 1.0), (41.0, -1.0)] {
            p.grupa(|p| {
                p.przesun(x, -30.0);
                p.skaluj(s, 1.0, 0.0, 0.0);
                p.obroc(maj * s - 16.0 - 34.0 * z.smutek * (1.0 - 0.6 * z.sen) - 34.0 * z.zlosc, 0.0, 0.0);
                p.skaluj(self.ucho.0, self.ucho.1, 0.0, 0.0);
                let ucho = plama(&[(-9., 12.), (-16., -8.), (-13., -28.), (-2., -39.), (9., -28.), (13., -8.), (9., 12.)]);
                p.wypelnij(&ucho, self.futro);
                p.przytnij(&ucho, |p| p.elipsa(-2.0, -39.0, 20.0, 13.0, self.pas));
                if z.tyl > 0.5 {
                    // Z tyłu ucho ma jeszcze ciemny pasek w poprzek.
                    p.przytnij(&ucho, |p| p.linia(&[(-20., -8.), (-1., -12.), (20., -8.)], 6.5, self.pas));
                } else {
                    p.plama(&[(-5., 8.), (-10., -7.), (-7., -22.), (-1., -28.), (5., -21.), (8., -7.), (5., 8.)], 0xEBC3BE);
                }
            });
        }
    }
    fn wzor_glowy(&self, p: &mut Plotno, z: &Poza) {
        let s = self.sila(z);
        // Wachlarz pasków zbiega się na czole, boczne idą od policzków do oczu.
        let gesto = self.ile as f32 / 7.0;
        let n = (5.0 * gesto).round() as i32 | 1;
        for i in 0..n {
            let x = lerp(-30.0, 46.0, i as f32 / (n - 1) as f32);
            let k = if i % 2 == 0 { -12.0 } else { -21.0 };
            pasek(p, (x * 1.12, -58.0), (lerp(x, 8.0, 0.3), -36.0), (lerp(x, 8.0, 0.62), k), self.szer * 0.86 * s, self.pas);
        }
        let n = (4.0 * gesto).round() as i32;
        for i in 0..n {
            let y = lerp(-19.0, 30.0, i as f32 / (n - 1) as f32);
            let krocej = (i % 2) as f32 * 4.0;
            pasek(p, (-64.0, y + 2.0), (-48.0, y - 1.0), (-33.0 - krocej, y * 0.8 + 1.0), self.szer * 0.8 * s, self.pas);
            pasek(p, (70.0, y + 2.0), (58.0, y - 1.0), (47.0 + krocej, y * 0.8 + 1.0), self.szer * 0.8 * s, self.pas);
        }
        p.elipsa(8.0, 36.0, 32.0, 22.0, pion(14.0, self.pysk.0, 46.0, self.pysk.1));
    }
    fn pyszczek(&self, p: &mut Plotno, z: &Poza) {
        for x in [-1.5, 17.5] {
            p.elipsa(x, 20.0, 3.4, 2.6, CIEMNY);
        }
        usmiech(p, 8.0, 25.0, z);
    }
    fn uszy_przod(&self, p: &mut Plotno, z: &Poza) {
        // Grzywka opada na czoło.
        let w = (z.czas * 2.1 - 0.6).sin() * 1.5;
        if self.puch {
            for (x, y, kat, dl) in [(-47., 10., -112., 17.), (-44., 21., -126., 17.), (-37., 31., -142., 16.), (49., 10., 112., 14.), (46., 21., 126., 14.)] {
                super::lis::listek(p, (x, y), kat + w * 2.0, dl, self.futro);
            }
            for (x, kat, dl) in [(-12., 212., 30.), (-1., 194., 35.), (24., 154., 28.), (10., 176., 38.)].into_iter().filter(|_| z.tyl < 0.5) {
                super::lis::listek(p, (x, -52.0), kat + w * 2.0, dl, miks(self.futro, self.pas, self.sila(z)));
            }
            return;
        }
        if z.tyl > 0.5 {
            return;
        }
        p.plama(&[(-10., -46.), (2., -62.), (18., -58.), (22., -44.), (17. + w, -31.), (11., -41.), (6. + w, -27.), (1., -40.), (-6. + w, -33.)], miks(ciemniej(self.futro, 0.12), self.pas, self.sila(z)));
    }

    fn je_popcorn(&self) -> crate::tyl::Je {
        crate::tyl::Je::Pysk
    }
    fn tyl_tulowia(&self, p: &mut Plotno, _z: &Poza) {
        // Na przemian pas przez całe plecy i dwa kliny z boków; na zadzie coraz bardziej opadają.
        for i in 0..self.ile {
            let u = (i as f32 + 0.5) / self.ile as f32;
            let (y, w) = (lerp(118.0, 206.0, u), self.szer);
            let opada = 4.0 + 8.0 * u;
            if i % 2 == 1 {
                p.plama(&[(58., y + opada), (84., y - w), (110., y - 3.0 - w * 0.7), (136., y - w), (162., y + opada), (137., y + w * 0.9), (110., y - 3.0 + w * 0.7), (83., y + w * 0.9)], self.pas);
                continue;
            }
            for s in [-1.0, 1.0] {
                pasek(p, (110.0 + s * 50.0, y + opada), (110.0 + s * 32.0, y + 1.0), (110.0 + s * 12.0, y - 4.0), w, self.pas);
            }
        }
    }
    fn tyl_glowy(&self, p: &mut Plotno, _z: &Poza) {
        let n = (5.5 * self.ile as f32 / 7.0).round() as i32;
        for i in 0..n {
            let u = i as f32 / (n - 1) as f32;
            let y = lerp(-31.0, 33.0, u);
            for s in [-1.0, 1.0] {
                pasek(p, (s * 56.0, y + lerp(-2.0, 9.0, u)), (s * 38.0, y + 1.0), (s * if i % 2 == 0 { 15.0 } else { 23.0 }, y - 7.0), self.szer * 0.9, self.pas);
            }
        }
    }
    fn tyl_uszu(&self, p: &mut Plotno, z: &Poza) {
        // Grzywa jak szczotka: od czubka głowy środkiem aż po kark.
        let w = (z.czas * 2.1).sin() * 1.2;
        let bok = |s: f32| move |i: usize| (s * ([7.5, 11.0][i % 2] - 0.4 * i as f32), -50.0 + i as f32 * 12.5);
        let czub = [(-9.0 + w, -65.0), (-4.0 + w * 0.5, -59.0), (w * 1.3, -70.0), (4.0 + w * 0.5, -59.0), (9.0 + w, -65.0)];
        let grzywa = plama(&czub.into_iter().chain((0..8).map(bok(1.0))).chain([(0.0, 52.0)]).chain((0..8).rev().map(bok(-1.0))).collect::<Vec<P>>());
        p.obrysuj(&grzywa, 5.0, self.futro);
        p.wypelnij(&grzywa, ciemniej(self.pas, 0.1));
    }
    fn tyl_na_wierzchu(&self, p: &mut Plotno, z: &Poza) {
        kopyta_z_tylu(p, z, KOPYTO);
    }
    /// Defiluje z zadartym noskiem i zamkniętymi oczami, a potem stepuje kopytkami i zarzuca zadem na boki.
    fn ruch_tanca(&self, b: f32, z: &mut Poza) -> Option<Uklad> {
        let (bum, bok, t) = (bum(b), na_boki(b), b.rem_euclid(8.0));
        let stepuje = gladko(t, 3.6, 4.2) - gladko(t, 7.4, 8.0);
        let defiluje = 1.0 - stepuje;
        // Przy stepowaniu nóżki przebierają cztery razy szybciej.
        (z.ruch, z.krok) = (0.95 * defiluje + stepuje, (t * 0.5 + 1.5 * (t - 4.0).max(0.0)).rem_euclid(1.0).max(0.001));
        (z.mrug, z.radosc) = (defiluje, stepuje);
        z.patrz = (0.5 * defiluje, -0.9 * defiluje);
        z.pysk = 0.5 * bum * stepuje;
        // Głowa zostaje w miejscu, a zad jeździ pod nią z boku na bok i co drugie uderzenie podskakuje.
        let kat = 4.5 * (1.0 - bok) * stepuje;
        z.glowa = (-18.0 * bok * stepuje, (6.0 * bum - 8.0) * defiluje + 5.0 * bum * stepuje, (6.0 * bok - 6.0) * defiluje - 1.3 * kat);
        z.merda = 20.0 * bok * defiluje - 34.0 * bok * stepuje;
        Some(Uklad { dx: 13.0 * (b * PI / 2.0).sin() * defiluje + 19.0 * bok * stepuje, lot: 3.0 * (1.0 - bum) * defiluje + 5.0 * (1.0 - bum) * stepuje + 34.0 * kat.to_radians().sin(), obrot: kat, sx: 1.0 - 0.05 * bok * stepuje, sy: 1.0 - 0.03 * bum - 0.03 * bum * stepuje })
    }

    fn sztuczka(&self) -> (&'static str, f32) {
        ("Gubi paski", 4.0)
    }
    fn calosc(&self, p: &mut Plotno, z: &Poza) -> bool {
        // Ujemny `trik` = rysunek w środku sztuczki, paski same czytają z niego postęp.
        let t = z.trik;
        if t <= 0.0 {
            return false;
        }
        let trzesie = gladko(t, 0.03, 0.08) - gladko(t, 0.24, 0.32);
        let szok = gladko(t, 0.32, 0.38) - gladko(t, 0.56, 0.62);
        let przysiad = gladko(t, 0.56, 0.62) - gladko(t, 0.63, 0.66);
        let skok = ((t - 0.64) / 0.14).clamp(0.0, 1.0);
        let radosc = gladko(t, 0.66, 0.7) - gladko(t, 0.93, 1.0);
        let ladowanie = (skok * PI * 2.0 - PI).max(0.0).sin() * (1.0 - skok);
        let u = Uklad {
            obrot: (t * 110.0).sin() * 6.0 * trzesie,
            lot: 88.0 * skok * (1.0 - skok),
            sx: 1.0 + 0.05 * przysiad,
            sy: 1.0 - 0.12 * przysiad - 0.1 * ladowanie,
            ..Default::default()
        };
        let z0 = Poza {
            trik: -t,
            ruch: 0.0,
            siad: z.siad * (1.0 - gladko(t, 0.0, 0.06) + gladko(t, 0.94, 1.0)),
            sen: z.sen * (1.0 - gladko(t, 0.0, 0.06) + gladko(t, 0.94, 1.0)),
            mrug: z.mrug.max(0.8 * trzesie).max((1.0 - ((t - 0.44) / 0.02).abs()).max(0.0)).max((1.0 - ((t - 0.5) / 0.02).abs()).max(0.0)),
            radosc: z.radosc.max(radosc),
            pysk: z.pysk.max(0.75 * szok),
            patrz: lerp_p(z.patrz, (0.5, 1.0), szok),
            ..*z
        };
        p.grupa(|p| {
            u.zastosuj(p);
            rysuj(p, self, &z0);
        });
        // Paski zsuwają się na stosik przed łapkami, a potem wskakują z powrotem.
        for i in 0..8 {
            let f = i as f32;
            let start = 0.13 + 0.015 * ((i * 5) % 8) as f32;
            let (spada, wraca) = (gladko(t, start, start + 0.12), gladko(t, 0.64 + 0.004 * f, 0.73 + 0.004 * f));
            let widac = gladko(t, start - 0.02, start + 0.02) * (1.0 - gladko(wraca, 0.8, 1.0));
            if widac < 0.05 {
                continue;
            }
            let skad = u.punkt([(84., 80.), (96., 168.), (150., 74.), (80., 112.), (118., 162.), (178., 104.), (76., 176.), (122., 66.)][i]);
            // Dwa rzędy: pięć na dole, trzy na nich.
            let stos = if i < 5 { (110.0 + f * 21.0, 209.0) } else { (131.0 + (f - 5.0) * 21.0, 198.5) };
            let (x, y) = lerp_p(lerp_p(skad, stos, spada), skad, wraca);
            let y = y - 46.0 * spada * (1.0 - spada) - 60.0 * wraca * (1.0 - wraca);
            p.grupa(|p| {
                p.przesun(x, y);
                p.obroc(lerp(80.0, [-7.0, 5.0, 9.0, -10.0][i % 4], spada) + 300.0 * wraca, 0.0, 0.0);
                p.skaluj(widac, widac, 0.0, 0.0);
                p.plama(&[(-14., 3.5), (-6., -3.), (5., -4.), (14., 2.5), (5., 2.6), (-5., 4.)], self.pas);
            });
        }
        true
    }

    fn odruch(&self) -> (&'static str, f32) {
        ("Wierzga", 2.2)
    }
    fn ruch_odruchu(&self, k: f32, z: &mut Poza) -> Uklad {
        let garb = |a: f32, b: f32| (((k - a) / (b - a)).clamp(0.0, 1.0) * PI).sin();
        // Przysiad, dwa kopniaki zadem w górę i zadowolone parsknięcie.
        let (przysiad, raz, dwa) = (garb(0.0, 0.18), garb(0.14, 0.4), garb(0.42, 0.7));
        let kop = raz.max(dwa);
        z.ruch = 1.9 * kop;
        z.krok = 0.75;
        z.zlosc = 0.7 * gladko(k, 0.05, 0.15) * (1.0 - gladko(k, 0.66, 0.74));
        z.radosc = gladko(k, 0.72, 0.78);
        z.pysk = 0.8 * kop + 0.6 * garb(0.76, 0.96);
        z.patrz.0 = -0.8 * kop;
        // Przednie kopytka zostają przy ziemi, stąd `lot` razem z obrotem.
        Uklad { obrot: 21.0 * kop - 5.0 * przysiad, lot: 12.0 * kop, sy: 1.0 - 0.1 * przysiad - 0.05 * garb(0.68, 0.8), ..Default::default() }
    }

    fn domek(&self) -> &'static str {
        "pod akacją"
    }
    fn w_domku(&self) -> P {
        (-6.0, -6.0)
    }
    fn domek_tyl(&self, p: &mut Plotno, _czas: f32) {
        // Zachód słońca nad sawanną.
        let kadr = plama(&[(26., 206.), (18., 150.), (36., 92.), (74., 60.), (110., 52.), (146., 60.), (184., 92.), (202., 150.), (194., 206.), (110., 214.)]);
        p.wypelnij(&kadr, pion(56.0, 0xF9B36B, 176.0, 0xFFE3A6));
        p.przytnij(&kadr, |p| {
            p.elipsa(118.0, 138.0, 48.0, 48.0, 0xFFF0C4);
            p.elipsa(118.0, 138.0, 40.0, 40.0, 0xFFD071);
            p.plama(&[(0., 180.), (40., 164.), (90., 172.), (150., 162.), (230., 176.), (230., 230.), (0., 230.)], 0xE2A654);
            p.plama(&[(0., 196.), (60., 184.), (120., 190.), (180., 184.), (230., 194.), (230., 230.), (0., 230.)], 0xCF9145);
        });
        // Pień akacji stoi za zebrą.
        p.linia(&[(40., 210.), (46., 170.), (42., 128.), (52., 92.), (70., 66.)], 14.0, 0x8A5A45);
        p.linia(&[(43., 132.), (34., 104.), (26., 80.)], 9.0, 0x8A5A45);
        p.linia(&[(38., 206.), (43., 170.), (39., 130.), (48., 94.)], 3.0, alfa(0xFFFFFF, 0.2));
    }
    fn domek_przod(&self, p: &mut Plotno, czas: f32) {
        // Płaska, parasolowata korona akacji.
        let w = (czas * 1.1).sin() * 1.5;
        for (x, y, rx, ry, k) in [(40., 66., 34., 17., 0x6F9A48), (180., 66., 34., 17., 0x6F9A48), (76., 54., 42., 21., 0x7FAE52), (146., 54., 42., 21., 0x7FAE52), (110., 42., 50., 23., 0x95C263)] {
            p.elipsa(x + w, y, rx, ry, k);
        }
        for (x, y) in [(62., 46.), (104., 30.), (152., 46.)] {
            p.linia(&[(x - 14.0 + w, y + 4.0), (x + w, y - 2.0), (x + 14.0 + w, y + 2.0)], 4.0, alfa(0xE5F2B4, 0.6));
        }
        // Kępy suchej trawy po bokach wejścia.
        for (x, n) in [(26., 5), (52., 3), (172., 3), (196., 5)] {
            for i in 0..n {
                let k = (i as f32 - (n - 1) as f32 / 2.0) * 17.0 + w * 2.0;
                super::lis::listek(p, (x, 216.0), k, 34.0 - k.abs() * 0.3, [0xD9A84E, 0xEBC46C][i % 2]);
            }
        }
        p.plama(&[(12., 212.), (40., 207.), (110., 209.), (180., 207.), (208., 212.), (180., 219.), (110., 220.), (40., 219.)], 0xC98A42);
    }
}
impl Zwierzak {
    /// Paski i kopytko na jednej nóżce.
    fn noga(&self, p: &mut Plotno, z: &Poza, n: (P, P), dalsza: bool, przod: bool) {
        let (nogawka, but) = if przod { (z.stroj.kurtka, z.stroj.rekawiczki) } else { (z.stroj.spodenki, z.stroj.buty) };
        let k = if dalsza { ciemniej(self.pas, 0.12) } else { self.pas };
        for v in [0.14, 0.38, 0.62, 0.84] {
            if v > (if nogawka { 0.8 } else if dalsza { 0.5 } else { 0.0 }) && v < goly(n.0, n.1, but) {
                w_poprzek(p, n, v, self.szer.min(5.0) * 0.8 * self.sila(z), k);
            }
        }
        if !but {
            kopyto(p, n, if dalsza { ciemniej(KOPYTO, 0.2) } else { KOPYTO });
        }
    }
}

fn pasek(p: &mut Plotno, a: P, s: P, b: P, w: f32, k: u32) {
    if w > 0.2 {
        let (dx, dy) = kierunek(a, b);
        p.plama(&[(a.0 - dy * w, a.1 + dx * w), (s.0 - dy * w * 0.85, s.1 + dx * w * 0.85), b, (s.0 + dy * w * 0.85, s.1 - dx * w * 0.85), (a.0 + dy * w, a.1 - dx * w)], k);
    }
}
/// Lekko wygięta kreska w poprzek nóżki, `v` od biodra (0) do stopy (1).
fn w_poprzek(p: &mut Plotno, (a, b): (P, P), v: f32, w: f32, k: u32) {
    let (s, (dx, dy)) = (lerp_p(a, b, v), kierunek(a, b));
    let r = 10.2 - w / 2.0;
    kreska(p, &[(s.0 - dy * r, s.1 + dx * r), (s.0 + dx * 1.6, s.1 + dy * 1.6), (s.0 + dy * r, s.1 - dx * r)], w, k);
}
/// Linia, która przy zerowej grubości naprawdę znika.
fn kreska(p: &mut Plotno, punkty: &[P], w: f32, k: u32) {
    if w > 0.2 {
        p.linia(punkty, w, k);
    }
}
/// Kopytko na końcu nóżki `(biodro, stopa)`; uniesione obraca się razem z ramieniem, tak jak łapka w szkielecie.
pub fn kopyto(p: &mut Plotno, (a, (x, y)): (P, P), k: u32) {
    let w_gore = ((a.1 - y) / 30.0).clamp(0.0, 1.0);
    p.grupa(|p| {
        p.obroc(-(x - a.0).atan2(y - a.1).to_degrees() * w_gore, x, y);
        p.przesun(-3.0 * w_gore, 2.0 * w_gore);
        p.plama(&[(x - 10.0, y + 0.5), (x + 3.0, y - 2.0), (x + 15.5, y + 0.5), (x + 12.5, y + 6.0), (x + 3.0, y + 7.6), (x - 7.5, y + 6.5)], k);
    });
}

/// Kopytka siedzącego tyłem: tam, gdzie `tyl.rs` stawia stopy.
pub(super) fn kopyta_z_tylu(p: &mut Plotno, z: &Poza, k: u32) {
    for x in [70.0, 150.0] {
        if !z.stroj.buty {
            p.plama(&[(x - 14.0, 205.0), (x, 202.5), (x + 14.0, 205.0), (x + 11.0, 211.5), (x, 213.4), (x - 11.0, 211.5)], k);
        }
    }
}
/// Dokąd na nóżce od biodra (0) do stopy (1) widać sierść: kalosz i rękawiczka zakrywają ostatnie 19 punktów.
pub fn goly((ax, ay): P, (bx, by): P, but: bool) -> f32 {
    if but { 1.0 - 19.0 / (ax - bx).hypot(ay - by).max(19.0) } else { 1.0 }
}
/// Kopytko tylnej nóżki rysuje się na końcu, a w biegu mija przednią łapkę, więc rękawiczka wraca na wierzch.
pub fn rekawiczka_na_wierzch(p: &mut Plotno, z: &Poza) {
    if z.stroj.rekawiczki && z.ruch > 0.0 && z.sen < 0.3 && z.slupek < 0.1 {
        rekawiczka(p, nogi(z)[3].1, false);
    }
}

pub use crate::szkielet::podskok;
/// Biodro i stopa: tył dalszy, przód dalszy, tył bliższy, przód bliższy. Te same liczby co w szkielecie, który nie udostępnia nóżek.
pub fn nogi(z: &Poza) -> [(P, P); 4] {
    let poza4 = |[a, b, c, d]: [P; 4]| lerp_p(lerp_p(lerp_p(a, b, z.siad), c, z.sen), d, z.slupek);
    let mut nogi = [
        ([(99., 184.), (106., 192.), (84., 196.), (128., 192.)], [(102., 203.), (116., 204.), (90., 205.), (131., 204.)], TYL_D),
        ([(144., 178.), (139., 172.), (136., 194.), (136., 150.)], [(148., 203.), (149., 204.), (166., 205.), lerp_p((146., 168.), (190., 100.), z.lapki.1)], PRZOD_D),
        ([(78., 184.), (86., 190.), (66., 196.), (97., 192.)], [(77., 204.), (97., 205.), (72., 206.), (96., 206.)], TYL_B),
        ([(124., 180.), (122., 172.), (122., 196.), (100., 150.)], [(123., 204.), (127., 205.), (144., 206.), lerp_p((116., 170.), (47., 100.), z.lapki.0)], PRZOD_B),
    ]
    .map(|(b, s, nr): ([P; 4], [P; 4], usize)| {
        let (b, s, (dx, dy)) = (poza4(b), poza4(s), wymach(z, nr));
        ((b.0, b.1 - podskok(z)), (s.0 + dx, s.1 + dy))
    });
    // Zabawa w „a kuku”: przednie łapki lądują na oczach.
    let g = srodek_glowy(&STEPOWA, z);
    for (i, oko) in [1, 3].into_iter().zip([STEPOWA.oczy()[1], STEPOWA.oczy()[0]]) {
        let (a, b) = nogi[i];
        nogi[i] = (lerp_p(a, (a.0, a.1 - 8.0), z.zakrywa), lerp_p(b, (g.0 + oko.0, g.1 + oko.1 + 1.0), z.zakrywa));
    }
    nogi
}
/// Łapki na oczach szkielet rysuje na głowie, więc paski i kopytka też muszą być na wierzchu.
pub fn na_oczach(z: &Poza) -> bool {
    z.zakrywa > 0.3
}
/// Punkt na tułowiu w każdej pozie: `u` od zadu (0) do piersi (1), `v` od grzbietu (0) do brzucha (1).
pub fn na_ciele(z: &Poza, u: f32, v: f32) -> P {
    let poza4 = |[a, b, c, d]: [[P; 5]; 4]| miedzy(&miedzy(&miedzy(&a, &b, z.siad), &c, z.sen), &d, z.slupek);
    let grzbiet = poza4([
        [(64., 168.), (71., 149.), (94., 139.), (124., 138.), (146., 150.)],
        [(68., 190.), (73., 164.), (92., 144.), (122., 136.), (143., 150.)],
        [(44., 190.), (52., 170.), (76., 159.), (108., 161.), (136., 172.)],
        [(88., 206.), (80., 184.), (81., 160.), (92., 136.), (112., 124.)],
    ]);
    let brzuch = poza4([
        [(66., 176.), (76., 189.), (98., 194.), (134., 192.), (150., 174.)],
        [(70., 198.), (84., 207.), (106., 208.), (138., 202.), (147., 176.)],
        [(47., 200.), (60., 208.), (88., 209.), (128., 208.), (144., 192.)],
        [(132., 206.), (146., 186.), (146., 164.), (142., 146.), (128., 126.)],
    ]);
    let i = (u.clamp(0.0, 0.999) * 4.0) as usize;
    let t = u * 4.0 - i as f32;
    lerp_p(lerp_p(grzbiet[i], grzbiet[i + 1], t), lerp_p(brzuch[i], brzuch[i + 1], t), v)
}

/// Odmiany do wyboru w oknie; pierwsza jest domyślna.
pub const ODMIANY: &[super::Odmiana] = &[
    ("Stepowa", &STEPOWA),
    ("Źrebak", &Zwierzak { futro: 0xFBF1E3, pas: 0x8A5B42, puch: true, pysk: (0xB79A8C, 0x8C6D62), ..STEPOWA }),
    // Grevy'ego: gęste, wąskie paski, biały brzuch i wielkie okrągłe uszy.
    ("Grevy'ego", &Zwierzak { ile: 12, szer: 2.7, dol: 0.68, ucho: (1.35, 1.0), pysk: (0xB9A9AE, 0x85757F), ..STEPOWA }),
    // Górska: białe zostają tylko brzuch i środek pyszczka, nos rudawy.
    ("Górska", &Zwierzak { futro: 0xFFF6E8, pas: 0x3E3340, ile: 6, szer: 6.0, dol: 0.72, ucho: (0.92, 1.08), pysk: (0xC98F6E, 0x6F5A62), ..STEPOWA }),
];

const STEPOWA: Zwierzak = Zwierzak { futro: 0xFCF8F3, pas: 0x463C4A, ile: 7, szer: 4.8, dol: 1.0, ucho: (1.0, 1.0), pysk: (0xA5949F, 0x7B6C79), puch: false };

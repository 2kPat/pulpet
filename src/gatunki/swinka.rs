use super::pandka::{druga_czesc, kosmyki, na_lapie};
use crate::{plotno::*, szkielet::*};
use std::f32::consts::{PI, TAU};

const BIEL: u32 = 0xFFF3E4;
const RUDY: u32 = 0xEE9A4D;
const BRAZ: u32 = 0xA66E57;
const CZERN: u32 = 0x625867;
const ROZ: u32 = 0xF2A79B;
const MORSKI: u32 = 0x55B5AE;
const KREM: u32 = 0xFFF1D8;
const KORAL: u32 = 0xF4756B;
const SIANO: u32 = 0xE8C772;

fn gladko(a: f32, b: f32, t: f32) -> f32 {
    let x = ((t - a) / (b - a)).clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

pub struct Zwierzak {
    futro: u32,
    lapki: u32,
    /// Łaty po bokach głowy, między nimi zostaje jasna strzałka.
    laty: Option<[u32; 2]>,
    uszy: [u32; 2],
    kuper: u32,
    /// Szeroki pas za przednimi łapkami.
    pas: Option<u32>,
    /// Sterczący czubek z wicherkiem na czole.
    czub: Option<u32>,
    /// Rasa abisyńska: futro nastroszone w rozetki na całym ciele.
    nastroszona: bool,
}

const TROJKOLOROWA: Zwierzak = Zwierzak {
    futro: BIEL,
    lapki: 0xFFDCC8,
    laty: Some([RUDY, BRAZ]),
    uszy: [BRAZ, RUDY],
    kuper: BRAZ,
    pas: Some(RUDY),
    czub: Some(BIEL),
    nastroszona: false,
};
const RUDA: Zwierzak =
    Zwierzak { futro: 0xF0A057, laty: None, uszy: [0xE08C48; 2], kuper: 0xF0A057, pas: None, czub: None, ..TROJKOLOROWA };
const CZARNO_BIALA: Zwierzak =
    Zwierzak { laty: Some([CZERN; 2]), uszy: [CZERN; 2], kuper: CZERN, pas: None, czub: None, ..TROJKOLOROWA };
const ROZETKA: Zwierzak = Zwierzak {
    futro: 0xC99467,
    laty: None,
    uszy: [0xA8714C; 2],
    kuper: 0xC99467,
    pas: None,
    czub: Some(0xE8BE92),
    nastroszona: true,
    ..TROJKOLOROWA
};
const KREMOWA: Zwierzak =
    Zwierzak { futro: 0xFCE0B6, laty: None, uszy: [0xF0C48F; 2], kuper: 0xFCE0B6, pas: None, czub: Some(0xFFFBF3), ..TROJKOLOROWA };

/// Trzy coraz niższe hopki: przechył, wysokość i postęp bieżącego.
fn hop(k: f32) -> (f32, f32, f32) {
    for (a, b, obrot, wys) in [(0.45, 0.68, -13.0, 50.0), (0.69, 0.84, 11.0, 27.0), (0.85, 0.95, -4.0, 11.0)] {
        if (a..b).contains(&k) {
            return (obrot, wys, (k - a) / (b - a));
        }
    }
    (0.0, 0.0, 0.0)
}

impl Zwierzak {
    fn futro_kupra(&self) -> Farba {
        // Bez łat kuper musi mieć ten sam cień co tułów.
        let (y0, y1, t) = if self.kuper == self.futro { (138.0, 208.0, 0.16) } else { (140.0, 206.0, 0.2) };
        pion(y0, self.kuper, y1, ciemniej(self.kuper, t))
    }
    /// Bez łat policzki mają ten sam gradient co głowa w szkielecie, więc stapiają się z nią bez szwu.
    fn policzki(&self) -> [Farba; 2] {
        let f = self.futro;
        self.laty.map_or([promien((-14.0, -26.0), 92.0, jasniej(f, 0.22), ciemniej(f, 0.10)); 2], |l| l.map(Farba::from))
    }
}

impl Postac for Zwierzak {
    fn futro(&self) -> u32 {
        self.futro
    }
    fn lapki(&self) -> u32 {
        self.lapki
    }
    /// Świnka nie ma ogona, tylko okrągły kuperek.
    fn ogon(&self, p: &mut Plotno, z: &Poza) {
        if z.stroj.spodenki || z.tyl > 0.5 {
            return;
        }
        p.obroc((z.czas * 15.0).sin() * 3.0 * z.radosc, 10.0, 14.0);
        let y = lerp(13.0, -1.0, z.siad.max(z.sen).max(z.slupek));
        let nasada = lerp_p(lerp_p(lerp_p((68., 160.), (74., 186.), z.siad), (50., 188.), z.sen), (84., 192.), z.slupek);
        // Rysuje w układzie płótna, żeby cień zgadzał się z tułowiem.
        p.przesun(-nasada.0, -nasada.1);
        let (x, y) = (nasada.0 + 11.0, nasada.1 + y);
        if self.nastroszona {
            for (kat, d) in [(232., 14.), (262., 16.), (292., 16.), (322., 14.)] {
                let a = (kat as f32).to_radians();
                kosmyk(p, (x + a.sin() * 18.0, y - a.cos() * 18.0), kat - 14.0, d, 8.5, ciemniej(self.kuper, 0.09));
            }
        }
        p.elipsa(x, y, 23.0, 23.0, self.futro_kupra());
    }
    fn na_tulowiu(&self, p: &mut Plotno, z: &Poza) {
        if z.stroj.spodenki {
            return;
        }
        // Zakrywa jasną krawędź tułowia na styku z kuperkiem.
        let plecy = miedzy(&miedzy(&[(70., 184.), (64., 168.), (69., 153.)], &[(77., 203.), (68., 190.), (72., 168.)], z.siad), &[(52., 205.), (44., 190.), (50., 173.)], z.sen);
        let plecy = miedzy(&plecy, &[(84., 201.), (80., 184.), (80., 168.)], z.slupek);
        p.linia(&plecy, 4.0, self.futro_kupra());
        // Długie futro na brzuszku skraca łapki.
        let h = 11.0 * (1.0 - z.siad.max(z.sen).max(z.slupek));
        if h > 1.0 && !z.stroj.kurtka {
            p.elipsa(112.0, 191.0, 38.0, h, pion(138.0, self.futro, 208.0, ciemniej(self.futro, 0.16)));
        }
    }
    /// Szeroki, tępy pyszczek i głowa prawie bez szyi.
    fn uklad_glowy(&self, _z: &Poza) -> Uklad {
        Uklad { lot: -3.0, sx: 1.08, sy: 1.0, ..Default::default() }
    }
    fn wzor_tulowia(&self, p: &mut Plotno, z: &Poza) {
        let q = |a: P, b: P, c: P, d: P| lerp_p(lerp_p(lerp_p(a, b, z.siad), c, z.sen), d, z.slupek);
        let k = q((64., 164.), (68., 186.), (50., 184.), (76., 188.));
        let s = q((93., 150.), (92., 160.), (82., 172.), (94., 150.));
        if let Some(pas) = self.pas {
            p.elipsa(s.0, s.1, 20.0, 26.0, pas);
        }
        p.elipsa(k.0 - 4.0, k.1, 25.0, 34.0, self.futro_kupra());
        if self.nastroszona {
            wir(p, k.0 + 14.0, k.1 - 6.0, 13.0, ciemniej(self.futro, 0.55));
            wir(p, s.0 + 17.0, s.1 + 6.0, 11.0, ciemniej(self.futro, 0.55));
        }
    }
    /// Pucołowate policzki poszerzają głowę u dołu.
    fn uszy_tyl(&self, p: &mut Plotno, z: &Poza) {
        let [l, r] = self.policzki();
        if z.tyl > 0.5 {
            // Czubek stoi na czole, więc zza głowy wystaje tylko jego góra.
            if let Some(k) = self.czub.filter(|_| !z.stroj.czapka) {
                p.grupa(|p| {
                    p.przesun(-8.0, 2.0);
                    czubek(p, z, k);
                });
            }
        }
        policzek(p, -32.0, l);
        policzek(p, 32.0, r);
        if self.nastroszona {
            let maj = (z.czas * 1.8).sin() * 2.0 + (z.krok * TAU * 2.0).sin() * 5.0 * z.ruch;
            for (kat, d) in [(98., 15.), (120., 17.), (142., 14.), (218., 14.), (240., 17.), (262., 15.)] {
                let a = (kat as f32).to_radians();
                kosmyk(p, (a.sin() * 44.0, 2.0 - a.cos() * 36.0), kat + maj, d, 9.5, ciemniej(self.futro, 0.09));
            }
        }
    }
    fn wzor_glowy(&self, p: &mut Plotno, z: &Poza) {
        let Some([l, r]) = self.laty else {
            p.elipsa(8.0, 34.0, 29.0, 18.0, jasniej(self.futro, 0.38));
            return;
        };
        p.plama(&[(-70., -60.), (-2., -64.), (0., -30.), (-1., -6.), (-10., 16.), (-26., 32.), (-70., 40.)], l);
        p.plama(&[(80., -60.), (20., -64.), (17., -30.), (17., -6.), (26., 16.), (40., 30.), (80., 40.)], r);
        if l == CZERN {
            // Jaśniejsze futerko wokół oczu, żeby ciemne oczy nie ginęły.
            let t = lerp(0.24, 0.08, z.sen.max(z.radosc));
            for (x, y) in self.oczy() {
                p.elipsa(x + z.patrz.0 * 2.0, y + z.patrz.1 * 1.5 - 1.0, 14.5, 17.0, jasniej(CZERN, t));
            }
        }
    }
    fn tyl_za_cialem(&self, p: &mut Plotno, z: &Poza) {
        if !self.nastroszona || z.stroj.kurtka || z.stroj.spodenki {
            return;
        }
        for (x, y, kat) in [(80., 150., 96.), (72., 166., 104.), (68., 182., 110.), (72., 196., 122.)] {
            for s in [-1.0, 1.0] {
                kosmyk(p, (110.0 - s * (110.0 - x), y), -s * kat, 15.0, 9.0, ciemniej(self.futro, 0.09));
            }
        }
    }
    /// Kolorowy kuperek i pas przechodzą z boków na plecy.
    fn tyl_tulowia(&self, p: &mut Plotno, _z: &Poza) {
        if let Some(pas) = self.pas {
            p.plama(&[(50., 132.), (84., 140.), (110., 134.), (136., 141.), (170., 134.), (170., 160.), (138., 166.), (112., 160.), (84., 166.), (50., 158.)], pas);
        }
        if self.kuper != self.futro {
            p.plama(&[(40., 178.), (72., 180.), (90., 172.), (110., 177.), (130., 171.), (150., 180.), (180., 178.), (180., 230.), (40., 230.)], self.futro_kupra());
        }
        let k = ciemniej(self.futro, 0.55);
        if self.nastroszona {
            for (x, y, r) in [(110., 146., 13.), (91., 174., 13.), (130., 176., 12.)] {
                wir(p, x, y, r, k);
            }
        } else if self.laty.is_none() {
            kosmyki(p, &[(110., 142.), (100., 154.), (120., 154.), (110., 166.)], k);
        }
    }
    fn tyl_glowy(&self, p: &mut Plotno, _z: &Poza) {
        let Some([l, r]) = self.laty else {
            let k = ciemniej(self.futro, 0.55);
            if self.nastroszona {
                wir(p, 0.0, -2.0, 15.0, k);
            } else {
                kosmyki(p, &[(0., -14.), (-10., -2.), (10., -2.)], k);
            }
            return;
        };
        // Jasna strzałka z czoła zwęża się na karku.
        p.plama(&[(-70., -60.), (-9., -64.), (-8., -30.), (-6., -4.), (-10., 20.), (-20., 60.), (-70., 60.)], r);
        p.plama(&[(70., -60.), (9., -64.), (8., -30.), (6., -4.), (10., 20.), (20., 60.), (70., 60.)], l);
    }
    /// Najpierw drobi łapkami i niucha w rytm, a potem popcorning: skoki z zakręceniem kuprem, za każdym razem w inną stronę.
    fn ruch_tanca(&self, b: f32, z: &mut Poza) -> Option<Uklad> {
        let (skacze, bum, u) = (druga_czesc(b), bum(b), b.rem_euclid(1.0));
        let hop = 4.0 * u * (1.0 - u);
        let (lot, pupa) = (hop * skacze, hop * (1.0 - skacze));
        let strona = if b.rem_euclid(2.0) < 1.0 { 1.0 } else { -1.0 };
        z.krok = u.max(0.001);
        z.ruch = 0.75 * (1.0 - skacze) + 1.1 * lot;
        (z.radosc, z.pysk) = (skacze, 0.3 * skacze);
        z.patrz = (0.4 * (1.0 - skacze), 0.0);
        // Podwójne niuchnięcie na każde uderzenie.
        z.glowa = (6.0 * na_boki(b) * (1.0 - skacze), lerp(4.0 + 4.0 * (b * TAU * 2.0).cos(), 3.0 * bum, skacze), 11.0 * na_boki(b) * (1.0 - skacze));
        // Przednie łapki stoją, a pupa podskakuje i ląduje równo z uderzeniem.
        let u = na_lapie(13.0 * pupa, 26.0);
        Some(Uklad {
            dx: u.dx + 13.0 * (b * TAU / 4.0).sin() * (1.0 - skacze) + 7.0 * strona * lot,
            lot: u.lot + 29.0 * lot,
            obrot: u.obrot + 13.0 * strona * lot,
            sx: 1.0 + 0.06 * bum,
            sy: 1.0 - 0.09 * bum + 0.05 * lot,
        })
    }
    fn pyszczek(&self, p: &mut Plotno, z: &Poza) {
        usmiech(p, 8.0, 21.5, z);
        let n = (z.czas * 9.0).sin() * (z.czas * 0.7).sin().max(0.0) * (1.0 - z.sen);
        p.plama(&[(-0.5 - n, 15.5), (8., 12.5), (16.5 + n, 15.5), (13., 20.0), (8., 22.), (3., 20.0)], 0xE98A8C);
        for x in [4.4, 11.6] {
            p.elipsa(x, 17.6, 1.5, 1.2, alfa(CIEMNY, 0.55));
        }
        p.elipsa(7.0, 14.8, 3.0, 1.1, alfa(0xFFFFFF, 0.7));
    }
    fn uszy_przod(&self, p: &mut Plotno, z: &Poza) {
        if z.tyl > 0.5 {
            // Od tyłu lewa i prawa strona zamieniają się kolorami; policzki poruszają się przy chrupaniu.
            let [prawy, lewy] = self.policzki();
            for (s, k) in [(-1.0, lewy), (1.0, prawy)] {
                p.przytnij(&wielokat(&[(90. * s, -4.), (46. * s, -4.), (48. * s, 8.), (44. * s, 28.), (30. * s, 41.), (30. * s, 60.), (90. * s, 60.)]), |p| p.elipsa(33.0 * s, 19.0, 23.0 + 4.0 * z.pysk, 22.0 + 2.0 * z.pysk, k));
            }
        } else {
            // Jeszcze raz brzegi policzków, żeby nie było widać krawędzi głowy pod łatami.
            let [lewy, prawy] = self.policzki();
            let (dx, dy) = (z.patrz.0 * 4.0, z.patrz.1 * 3.0);
            let r = dx + if z.stroj.okulary { 52.0 } else if z.smutek > 0.5 || self.laty == CZARNO_BIALA.laty { 46.0 } else { 43.5 };
            p.przytnij(&wielokat(&[(-90., 8.), (-43., 8.), (-41., 35.), (-90., 60.)]), |p| policzek(p, -32.0, lewy));
            p.przytnij(&wielokat(&[(90., 8.), (r, 8.), (r, 18.), (r.min(42.0), 35.), (90., 60.)]), |p| {
                policzek(p, 32.0, prawy);
                p.elipsa(44.0 + dx, 23.0 + dy, 9.5, 6.2, alfa(0xFF7F86, 0.42 + 0.2 * z.radosc));
            });
        }
        // Ujemny `trik` to faza podskoku z `calosc`: płatki uszu łopoczą.
        let lot = (1.0 - (z.trik.min(0.0) * TAU).cos()) * 0.5;
        let kiw = (z.czas * 1.6).sin() * 2.5 + (z.krok * TAU * 2.0).cos() * 9.0 * z.ruch + (z.czas * 12.0).sin() * 4.0 * z.radosc
            - 42.0 * lot + 16.0 * z.smutek - 22.0 * z.zlosc + 8.0 * z.sen;
        let [a, b] = if z.tyl > 0.5 { [self.uszy[1], self.uszy[0]] } else { self.uszy };
        for (x, s, k) in [(-41.0 - 3.0 * z.tyl, -1.0, a), (47.0 - 3.0 * z.tyl, 1.0, b)] {
            p.grupa(|p| {
                p.przesun(x, -24.0);
                p.skaluj(s, 1.0, 0.0, 0.0);
                p.obroc(52.0 + kiw, 0.0, 0.0);
                p.plama(&[(-6., -8.), (6., -13.), (18., -12.), (27., -3.), (23., 6.), (24., 12.), (13., 14.), (2., 10.), (-7., 4.)], pion(-13.0, jasniej(k, 0.08), 18.0, ciemniej(k, 0.22)));
                if z.tyl < 0.5 {
                    p.plama(&[(1., -4.), (9., -7.), (17., -6.), (20., -1.), (17., 6.), (8., 6.)], alfa(ROZ, 0.9));
                }
            });
        }
        if let Some(k) = self.czub.filter(|_| !z.stroj.czapka && z.tyl < 0.5) {
            czubek(p, z, k);
        }
    }

    fn sztuczka(&self) -> (&'static str, f32) {
        ("Popcorning", 2.6)
    }
    fn odruch(&self) -> (&'static str, f32) {
        ("Zamiera i hop!", 2.4)
    }
    fn ruch_odruchu(&self, k: f32, z: &mut Poza) -> Uklad {
        // Przywiera do ziemi jak słup, tylko oczy chodzą na boki. A potem wystrzela w górę.
        let zamarla = gladko(0.0, 0.05, k) - gladko(0.4, 0.44, k);
        z.patrz = (zamarla * (gladko(0.12, 0.17, k) - 2.0 * gladko(0.25, 0.3, k)), 0.0);
        let (obrot, wys, u) = hop(k);
        let lot = (u * PI).sin();
        z.krok = 1.25 + 0.5 * (k > 0.7) as u8 as f32;
        z.ruch = 1.2 * lot;
        z.radosc = gladko(0.44, 0.48, k) - gladko(0.95, 1.0, k);
        let g = (1.0 - gladko(0.0, 0.2, u.min(1.0 - u))) * (gladko(0.4, 0.46, k) - gladko(0.92, 1.0, k));
        Uklad { lot: wys * lot, obrot: obrot * lot, sx: 1.0 + 0.09 * zamarla + 0.12 * g - 0.06 * lot, sy: 1.0 - 0.14 * zamarla - 0.15 * g + 0.08 * lot, ..Default::default() }
    }
    fn calosc(&self, p: &mut Plotno, z: &Poza) -> bool {
        if z.odruch > 0.0 {
            // Uszy łopoczą tak samo jak w sztuczce.
            rysuj(p, self, &Poza { odruch: 0.0, trik: -hop(z.odruch).2, ..*z });
            return true;
        }
        if z.trik <= 0.0 || z.trik >= 1.0 {
            return false;
        }
        const SKOKI: [(f32, f32); 5] = [(0.65, -7.0), (1.0, 11.0), (0.75, -12.0), (1.0, 12.0), (0.6, -5.0)];
        let t = z.trik;
        let w = gladko(0.0, 0.08, t) * (1.0 - gladko(0.92, 1.0, t));
        let f = ((t - 0.08) / 0.84).clamp(0.0, 0.9999) * SKOKI.len() as f32;
        let (n, u) = (f as usize, f.fract());
        let (sila, skret) = SKOKI[n];
        let lot = (u * PI).sin();
        let ziemia = 1.0 - gladko(0.0, 0.2, u.min(1.0 - u));
        // Z każdego odbicia strzela kilka prażonych ziarenek.
        for i in 0..SKOKI.len() * 3 {
            let k = (f - (i / 3) as f32) / 1.5;
            if (0.0..1.0).contains(&k) && t > 0.08 {
                let bok = [-1.0, 1.0, if (i / 3) % 2 == 0 { -0.55 } else { 0.55 }][i % 3];
                let x = 112.0 + bok * (52.0 + 48.0 * k);
                let y = 202.0 - (92.0 + (i * 7 % 5) as f32 * 9.0) * (k * PI).sin() * (1.0 - k * 0.35);
                popcorn(p, x, y, k * 260.0 * bok, gladko(0.0, 0.15, k) * (1.0 - gladko(0.8, 1.0, k)));
            }
        }
        p.grupa(|p| {
            // W czapce świnka jest wyższa, więc na czas skoków odrobinę maleje.
            let m = if z.stroj.czapka { 1.0 - 0.1 * w } else { 1.0 };
            Uklad {
                lot: 27.0 * sila * lot,
                obrot: skret * lot,
                sx: m * (1.0 + (0.09 * ziemia - 0.05 * lot) * w),
                sy: m * (1.0 - (0.11 * ziemia - 0.05 * lot) * w),
                ..Default::default()
            }
            .zastosuj(p);
            let poza = Poza {
                trik: -(u * w).max(0.001),
                siad: z.siad * (1.0 - w),
                krok: lerp(z.krok, 0.25 + 0.5 * (n % 2) as f32, w),
                ruch: lerp(z.ruch, 1.0 * lot, w),
                radosc: z.radosc.max(w),
                ..*z
            };
            rysuj(p, self, &poza);
        });
        true
    }

    fn domek(&self) -> &'static str {
        "kolorowy namiocik"
    }
    fn w_domku(&self) -> P {
        (-14.0, -5.0)
    }
    fn domek_tyl(&self, p: &mut Plotno, _czas: f32) {
        p.wypelnij(&wielokat(&[(40., 92.), (180., 92.), (184., 210.), (36., 210.)]), pion(92.0, 0x2E5560, 210.0, 0x47807F));
        p.elipsa(110.0, 205.0, 66.0, 9.0, ciemniej(SIANO, 0.1));
        siano(p, 48.0, 172.0, 204.0, 7.0);
    }
    fn domek_przod(&self, p: &mut Plotno, czas: f32) {
        let pasek = |i: usize| if i % 2 == 0 { MORSKI } else { KREM };
        let wejscie: [P; 7] = [(110., 90.), (84., 96.), (64., 116.), (53., 146.), (48., 176.), (46., 200.), (46., 213.)];
        for lustro in [false, true] {
            p.grupa(|p| {
                if lustro {
                    p.skaluj(-1.0, 1.0, 110.0, 0.0);
                }
                let mut v = vec![(24., 213.), (30., 84.), (110., 84.)];
                v.extend(wejscie);
                p.przytnij(&wielokat(&v), |p| {
                    for i in 0..5 {
                        let x = 18.0 + i as f32 * 18.0;
                        let k = pasek(i + lustro as usize);
                        p.wypelnij(&wielokat(&[(x, 80.), (x + 18.4, 80.), (x + 18.4, 214.), (x, 214.)]), pion(90.0, ciemniej(k, 0.14), 150.0, k));
                    }
                });
                // Zasłonka zebrana na bok i przewiązana.
                p.plama(&[(108., 88.), (86., 90.), (62., 106.), (47., 140.), (44., 164.), (38., 190.), (38., 213.), (62., 213.), (58., 188.), (52., 166.), (60., 146.), (80., 116.), (108., 96.)], pion(90.0, jasniej(KORAL, 0.12), 213.0, ciemniej(KORAL, 0.08)));
                p.linia(&[(92., 94.), (66., 118.), (50., 152.)], 2.2, alfa(ciemniej(KORAL, 0.45), 0.4));
                p.linia(&[(47., 178.), (47., 208.)], 2.2, alfa(ciemniej(KORAL, 0.45), 0.4));
                p.linia(&[(42., 164.), (48., 167.), (54., 166.)], 6.0, 0xFFC93C);
            });
        }
        // Dach: ukośne pasy zbiegają się w czubku, dół ma falbankę.
        const CZUB: P = (110.0, 32.0);
        let skraj = |t: f32| CZUB.1 + 58.0 * t.powf(0.8);
        let mut dach: Vec<P> = (0..=8).map(|i| i as f32 / 8.0).map(|t| (CZUB.0 - 96.0 * t, skraj(t))).collect();
        dach.extend((0..=8).rev().map(|i| i as f32 / 8.0).map(|t| (CZUB.0 + 96.0 * t, skraj(t))));
        for i in 0..8 {
            let x = 26.0 + i as f32 * 24.0;
            p.elipsa(x, 91.0, 12.6, 11.0, ciemniej(pasek(i), 0.1));
        }
        p.przytnij(&wielokat(&dach), |p| {
            for i in 0..8 {
                let x = 14.0 + i as f32 * 24.0;
                p.wypelnij(&wielokat(&[(CZUB.0, CZUB.1 - 4.0), (x - 0.3, 92.0), (x + 24.3, 92.0)]), pion(32.0, jasniej(pasek(i), 0.2), 92.0, pasek(i)));
            }
        });
        p.linia(&[(15., 90.5), (110., 90.5), (205., 90.5)], 5.0, 0xFFC93C);
        // Chorągiewka na szczycie.
        p.linia(&[(110., 36.), (110., 12.)], 4.0, 0xC98258);
        let f = (czas * 3.0).sin() * 2.5;
        p.plama(&[(111., 11.), (122., 13. + f * 0.4), (138., 17. + f), (123., 22. + f * 0.6), (111., 25.)], KORAL);
        p.elipsa(110.0, 11.0, 4.0, 4.0, 0xFFC93C);
        siano(p, 26.0, 196.0, 214.0, 8.0);
    }
}

fn policzek(p: &mut Plotno, x: f32, k: Farba) {
    p.elipsa(x, 19.0, 23.0, 22.0, k);
}

/// Kosmyk futra o zaokrąglonym czubku; kąt 0 = w górę, rośnie zgodnie z zegarem.
fn kosmyk(p: &mut Plotno, (x, y): P, kat: f32, d: f32, w: f32, k: u32) {
    p.grupa(|p| {
        p.przesun(x, y);
        p.obroc(kat, 0.0, 0.0);
        p.plama(&[(-w, 5.), (-w * 0.8, -d * 0.45), (-1.0, -d * 0.96), (2.0, -d), (w * 0.85, -d * 0.4), (w, 5.)], k);
    });
}

/// Rozetka na czole: zakręcony wicherek i sterczący czubek.
fn czubek(p: &mut Plotno, z: &Poza, k: u32) {
    let maj = (z.czas * 2.0).sin() * 2.0 + (z.krok * TAU).sin() * 5.0 * z.ruch;
    let (x, y) = (8.0 + z.patrz.0 * 2.0, -33.0 + z.patrz.1);
    for (kat, d) in [(-66., 19.), (66., 18.), (-38., 24.), (42., 23.), (-9., 29.), (17., 26.)] {
        kosmyk(p, (x + kat * 0.06, y), kat + maj, d, 8.5, ciemniej(k, (kat as f32).abs() * 0.0012));
    }
    p.elipsa(x, y, 15.0, 12.0, ciemniej(k, 0.02));
    wir(p, x, y, 10.5, ciemniej(k, 0.5));
}

/// Włoski rozchodzące się spiralnie ze środka rozetki.
fn wir(p: &mut Plotno, x: f32, y: f32, r: f32, k: u32) {
    for i in 0..7 {
        let w = |r: f32, skret: f32| {
            let a = i as f32 / 7.0 * TAU + skret;
            (x + a.cos() * r, y + a.sin() * r * 0.8)
        };
        p.linia(&[w(r * 0.24, 0.0), w(r * 0.62, 0.25), w(r, 0.7)], 2.0, alfa(k, 0.3));
    }
}

fn popcorn(p: &mut Plotno, x: f32, y: f32, kat: f32, s: f32) {
    p.grupa(|p| {
        p.przesun(x, y);
        p.obroc(kat, 0.0, 0.0);
        p.skaluj(s, s, 0.0, 0.0);
        for (dx, dy, r) in [(-4.5, 1.5, 5.0), (4.5, 2.0, 5.0), (0.0, -4.0, 5.6)] {
            p.elipsa(dx, dy, r, r, promien((dx - 1.0, dy - 2.0), 8.0, 0xFFFDF4, 0xFFE3A0));
        }
        p.elipsa(0.0, 2.0, 2.4, 2.0, 0xE9A94A);
    });
}

fn siano(p: &mut Plotno, x0: f32, x1: f32, y: f32, h: f32) {
    for i in 0..((x1 - x0) / 5.0) as usize {
        let f = i as f32;
        let x = x0 + f * 5.0;
        let k = (f * 2.4).sin();
        p.linia(&[(x - k * 5.0, y), (x + k * 4.0, y - h * (0.6 + 0.4 * (f * 1.7).cos()))], 2.8, [SIANO, jasniej(SIANO, 0.35), ciemniej(SIANO, 0.15)][i % 3]);
    }
}

/// Odmiany do wyboru w oknie; pierwsza jest domyślna.
pub const ODMIANY: &[super::Odmiana] = &[
    ("Trójkolorowa", &TROJKOLOROWA),
    ("Ruda gładka", &RUDA),
    ("Czarno-biała", &CZARNO_BIALA),
    ("Rozetka", &ROZETKA),
    ("Kremowa", &KREMOWA),
];

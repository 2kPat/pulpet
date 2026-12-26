//! Uczucia poza złością: duma, zawroty głowy, wstyd, ciekawość, tęsknota, wdzięczność, rozespanie i dość głaskania.
//! Każde to jeden stan `Stan::Czuje`. Siłę, długość i częstość ustala `Charakter`, a zły albo obrażony ich nie okazuje.
use super::{zabawy::plynnie, *};
use crate::ptak::gorka;
use std::mem::{replace, take};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Uczucie {
    Duma,
    Zawroty,
    Ostrozny,
    /// Pojawiło się nowe okno.
    Zaskoczenie,
    /// Kursor długo stoi obok.
    Ciekawosc,
    /// Ktoś od dłuższej chwili stuka w klawisze.
    Zagaduje,
    /// Rozjechał się w biegu na śniegu; zaraz potem jest mu wstyd.
    Poslizg,
    Wstyd,
    /// Zagląda do kogoś, kto długo pisze, wzdycha, a potem siada tyłem.
    Tesknota,
    Tylem,
    Przytula,
    Rozespanie,
    /// Dość głaskania: macha ogonem i się odsuwa.
    Dosc,
    /// Pieszczoch po tym samym prosi o jeszcze.
    Jeszcze,
}
use Uczucie::*;

/// Obrazek obok głowy w chwili zmiany uczucia.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Ikonka {
    Blysk,
    Serce,
    Zet,
    Spirala,
    Wykrzyknik,
    Pytajnik,
    Kropla,
    Chmurka,
    Zygzak,
}

/// Tyle zmian prędkości ręki (px/s, przy zwykłej wielkości) kręci w głowie: ok. 1,5 s mocnego machania.
const MACHANIE: f32 = 14000.0;
/// Po tylu sekundach stukania pyta, co powstaje.
const STUKA: f32 = 14.0;
/// Z taką prędkością trzeba nim rzucić, żeby się przestraszył.
const RZUT: f32 = 900.0;
/// Od tego poziomu przyjaźni sam przychodzi się przytulić.
const PRZYJACIEL: u32 = 4;

pub struct Uczucia {
    machanie: f32,
    v: P,
    w_glowie: bool,
    /// Gwiazdki wokół głowy, 0..1.
    gwiazdki: f32,
    /// Ile sekund jeszcze boi się ręki i ile jeszcze jest zaspany.
    ostrozny: f32,
    rozespany: f32,
    zaspany: bool,
    /// Ma z czego być dumny, gdy skończy skakać.
    chluba: bool,
    /// Jak mocno człowiek walczył o kursor.
    walka: f32,
    /// Ile sekund głaskania się uzbierało i ile minęło od ostatniego.
    glaskane: f32,
    od_glasku: f32,
    /// Ile sekund człowiek pisze i nie rusza myszą.
    pisze: f32,
    /// Ile sekund ostatnio stukał w klawisze bez przerwy i za ile znów wolno o to zapytać.
    stuka: f32,
    do_pytania: f32,
    /// Ile sekund do następnego uczucia bez powodu i do przytulania.
    do_samego: f32,
    do_przytulania: f32,
    /// Okna widoczne przy ostatnim sprawdzeniu.
    okna: Option<Vec<isize>>,
    do_okien: f32,
    /// Na co patrzy zaskoczony.
    cel: P,
    bylo: Stan,
}
impl Default for Uczucia {
    fn default() -> Self {
        Uczucia {
            machanie: 0.0,
            v: (0.0, 0.0),
            w_glowie: false,
            gwiazdki: 0.0,
            ostrozny: 0.0,
            rozespany: 0.0,
            zaspany: false,
            chluba: false,
            walka: 0.0,
            glaskane: 0.0,
            od_glasku: 9.0,
            pisze: 0.0,
            stuka: 0.0,
            do_pytania: los(20.0, 90.0),
            do_samego: 60.0,
            do_przytulania: 420.0,
            okna: None,
            do_okien: 0.0,
            cel: (0.0, 0.0),
            bylo: Stan::Stoi,
        }
    }
}

/// Przechyla całe ciało wokół łapek na ziemi, a nie wokół brzucha.
fn przechyl(kat: f32) -> Uklad {
    Uklad { obrot: kat, dx: (ZIEMIA - 145.0) * kat.to_radians().sin(), ..Default::default() }
}

impl Silnik {
    /// Ktoś może pisać: warto przez chwilę sprawdzać, czy to nie sama mysz.
    pub fn podejrzewa_pisanie(&self) -> bool {
        self.uczucia.stuka > STUKA / 3.0 && self.uczucia.do_pytania <= 0.0 && self.ust.gadanie_min > 0 && !self.grzeczny && !self.ust.cisza && self.czuje()
    }
    /// Kółko, kliknięcie albo drgnięcie myszy: to nie było pisanie.
    pub fn ruszona_mysz(&mut self) {
        self.uczucia.stuka = 0.0;
    }
    /// Gdy jeden właśnie spytał, drugi nie pyta o to samo. Poczęstunek też jest ważniejszy niż pytanie.
    pub(super) fn nie_pyta_po(&mut self, o: &Silnik) {
        if self.para || self.czeka_na_pare || matches!(o.stan, Stan::Je(_)) {
            self.uczucia.do_pytania = self.uczucia.do_pytania.max(15.0);
        }
        if o.uczucia.do_pytania > self.uczucia.do_pytania + 200.0 {
            self.uczucia.do_pytania = o.uczucia.do_pytania + los(60.0, 180.0);
        }
    }
    /// Jest w nastroju na inne uczucia niż złość.
    fn czuje(&self) -> bool {
        self.ust.emocje && !self.ust.ukryty && !self.zly() && self.foch <= 0.0
    }
    /// Pokazuje uczucie; false, gdy to nie pora na nie.
    pub(super) fn zawstydz(&mut self) {
        self.poczuj(Wstyd);
    }
    /// To samo bez zdania o wstydzie, bo zaraz powie coś innego.
    pub(super) fn zawstydz_po_cichu(&mut self) {
        self.poczuj_z(Wstyd, false);
    }
    fn poczuj(&mut self, u: Uczucie) -> bool {
        self.poczuj_z(u, true)
    }
    fn poczuj_z(&mut self, u: Uczucie, mowi: bool) -> bool {
        if !self.czuje() {
            return false;
        }
        let ch = self.charakter();
        let strach = ch.plochliwy.clamp(0.7, 1.6);
        let i = Znak::Ikonka;
        // Ile trwa, co widać obok głowy, sekcja tekstów i jak często ją słychać.
        let (dl, znak, sekcja, szansa) = match u {
            Duma => (2.7, i(Ikonka::Blysk), "duma", 0.5),
            Zawroty => (2.4 + 1.2 * strach, i(Ikonka::Spirala), "zawroty", 0.8),
            Ostrozny => (2.4 * strach, i(Ikonka::Kropla), "", 0.0),
            Zaskoczenie => (3.4, i(Ikonka::Wykrzyknik), "nowe_okno", 0.5),
            Ciekawosc => (4.4, i(Ikonka::Pytajnik), "ciekawosc", 0.5),
            // Mówi tylko ten, komu wolno zagadywać; tekst dochodzi po uczuciu, bo każdy gatunek ma własny.
            Zagaduje => (4.4, i(Ikonka::Pytajnik), "", 0.0),
            Poslizg => (1.15, i(Ikonka::Wykrzyknik), "", 0.0),
            Wstyd => (3.6, i(Ikonka::Kropla), "wstyd", 0.8),
            Tesknota => (4.8, i(Ikonka::Chmurka), "tesknota", 0.6),
            Tylem => (11.0, i(Ikonka::Chmurka), "", 0.0),
            Przytula => (5.0, i(Ikonka::Serce), "przytulanie", 0.7),
            Rozespanie => (4.0 * ch.spioch.clamp(0.8, 1.4), i(Ikonka::Zet), "rozespanie", 1.0),
            Dosc => (1.9, i(Ikonka::Zygzak), "glaskanie_dosc", 1.0),
            Jeszcze => (2.6, i(Ikonka::Serce), "glaskanie_jeszcze", 1.0),
        };
        self.zacznij(Stan::Czuje(u), dl);
        let (g, bok) = (self.glowa_na_plotnie(), self.przod.signum());
        // Obok głowy, bo nad nią jest dymek. Nowy nastrój zastępuje poprzedni.
        self.czastki.retain(|k| !k.znak.nastroj());
        self.czastki.push(Czastka { znak, x: (g.0 + 70.0 * bok).clamp(-50.0, 290.0), y: (g.1 - 42.0).max(-40.0), vx: 2.5 * bok, vy: -5.0, zycie: 1.0 });
        if mowi && !sekcja.is_empty() && !self.ust.cisza && fastrand::f32() < szansa * ch.gadula {
            let t = self.ogolne(sekcja, "");
            self.dymek.take_if(|d| !d.wazny && !d.czeka());
            self.mow(t);
        }
        true
    }
    /// Środek głowy na płótnie, razem z obrotem i podskokiem całego zwierzaka.
    fn glowa_na_plotnie(&self) -> P {
        let (k, z) = (self.postac(), &self.poza);
        let m = miejsce_pyska(k, z);
        // Długie szyje podają położenie pyszczka już razem z układem głowy.
        let u = if k.przesun_pysk(z) == (0.0, 0.0) { k.uklad_glowy(z) } else { Uklad::default() };
        self.uklad_klatki().punkt((m.0 - 8.0 + z.glowa.0 + u.dx, m.1 - 26.0 + z.glowa.1 - u.lot))
    }

    // ---------- Skąd się biorą ----------
    /// Co krok: porównuje, co robił przed chwilą, z tym, co robi teraz, więc reszta silnika nic o uczuciach nie wie.
    pub(super) fn krok_uczuc(&mut self, dt: f32, we: &Wejscie, sw: &mut dyn Swiat) {
        let (ch, stan, t) = (self.charakter(), self.stan, self.t);
        let (s, strach) = (self.s / 0.625, ch.plochliwy.clamp(0.9, 1.4));
        let v = self.v_kursora;
        let szybko = v.0.hypot(v.1);
        let q = &mut self.uczucia;
        let bylo = replace(&mut q.bylo, stan);
        for x in [&mut q.ostrozny, &mut q.rozespany, &mut q.do_samego, &mut q.do_przytulania, &mut q.do_pytania] {
            *x = (*x - dt).max(0.0);
        }
        q.od_glasku += dt;
        if q.od_glasku > 2.0 {
            q.glaskane = (q.glaskane - dt / 3.0).max(0.0);
        }
        // Niesiony spokojnie raz przyspiesza i raz zwalnia; machany robi to w kółko.
        let zmiana = odl(v, replace(&mut q.v, v)) / s;
        q.machanie = if stan == Stan::Trzymany { (q.machanie + zmiana - 3500.0 * dt).max(0.0) } else { 0.0 };
        q.w_glowie |= q.machanie * strach > MACHANIE || stan == Stan::Laduje && self.v.0.hypot(self.v.1) * strach > RZUT;
        if let Stan::TrzymaKursor { opor, .. } = stan {
            q.walka = q.walka.max(opor);
        }
        q.pisze = if self.kursor_stoi > 5.0 && we.bezczynny < 3.0 { q.pisze + dt } else if self.kursor_stoi < 1.0 { (q.pisze - 4.0 * dt).max(0.0) } else { q.pisze };
        // Klawiszy nie widzi. Wie tylko, że co chwilę coś się dzieje, a mysz stoi; resztę wyjaśnia `ruszona_mysz`.
        q.stuka = if self.kursor_stoi > 2.0 && we.bezczynny < 0.7 { (q.stuka + dt).min(STUKA + 1.0) } else { (q.stuka - 1.5 * dt).max(0.0) };
        // Porzucony w połowie drogi podarek nie zostaje w pyszczku.
        if self.w_pysku.is_some() && self.rzecz.is_none() && !matches!(stan, Stan::Idzie { po: Po::Oddaj | Po::Schowaj(_) | Po::Przytul, .. } | Stan::Czuje(Przytula)) {
            self.upusc();
        }

        // Obudził go człowiek, i to nie głaskaniem.
        let spal = matches!(bylo, Stan::Spi | Stan::WDomku) && self.poza.sen > 0.8;
        if spal && self.od_uwagi < 0.3 && self.poza.radosc < 0.9 && !matches!(stan, Stan::Spi | Stan::WDomku | Stan::Trik(Trik::Przeciaganie)) && self.czuje() {
            (self.uczucia.zaspany, self.uczucia.rozespany) = (true, 7.0 * ch.spioch.clamp(0.8, 1.4));
        }
        if !matches!(stan, Stan::Trzymany | Stan::Laduje | Stan::Stoi | Stan::Siedzi) {
            (self.uczucia.zaspany, self.uczucia.w_glowie) = (false, false);
        }
        if matches!(stan, Stan::Stoi | Stan::Siedzi) {
            if take(&mut self.uczucia.w_glowie) {
                self.uczucia.zaspany = false;
                if self.poczuj(Zawroty) {
                    self.sluch.dodaj("ojej");
                }
                return;
            }
            if take(&mut self.uczucia.zaspany) {
                self.poczuj(Rozespanie);
                return;
            }
        }
        // Dalej tylko wtedy, gdy ktoś to zobaczy.
        if self.byl_nieobecny || we.bezczynny > 60.0 || !self.czuje() {
            self.uczucia.chluba = false;
            return;
        }
        let zabral = self.rzecz.as_ref().is_some_and(|r| r.w_rece || r.r == Rzecz::Sniezka);
        match (bylo, stan) {
            (Stan::Lepi, Stan::Trik(_)) => self.uczucia.chluba = true,
            (Stan::Trik(k), Stan::Siedzi) if t < 0.1 && (take(&mut self.uczucia.chluba) || k == Trik::Popisowa && self.od_uwagi < 15.0) => {
                self.poczuj(Duma);
                return;
            }
            // Utrzymał kursor do końca, choć ktoś go wyrywał; radość ma tylko wtedy, gdy nikt mu nie przerwał (np. menu).
            (Stan::TrzymaKursor { .. }, _) if stan != bylo && !matches!(stan, Stan::TrzymaKursor { .. }) => {
                if take(&mut self.uczucia.walka) > 0.15 * MOC_CHWYTU && stan == Stan::Siedzi && self.poza.radosc > 0.9 && !we.lewy {
                    self.poczuj(Duma);
                }
                return;
            }
            // Biegł, biegł i nie dogonił.
            (Stan::Idzie { po: Po::Rzecz, .. }, Stan::Siedzi) if t < 0.1 && !zabral && self.poza.radosc < 0.9 => {
                self.poczuj(Wstyd);
                return;
            }
            _ => {}
        }

        let d = odl((self.x, self.y - 75.0 * self.s), self.kursor) / self.s;
        let wolny = matches!(stan, Stan::Stoi | Stan::Siedzi | Stan::Idzie { po: Po::Nic, .. });
        if self.uczucia.ostrozny > 0.0 && wolny && d < 190.0 && szybko > 120.0 * s {
            // Każde cofnięcie trochę go ośmiela.
            self.uczucia.ostrozny -= 6.0;
            self.poczuj(Ostrozny);
            return;
        }
        // ---------- Bez wyraźnego powodu, więc rzadko ----------
        if self.ust.cisza || !wolny || self.rzecz.is_some() || self.dymek.is_some() {
            self.uczucia.okna = None;
            return;
        }
        let q = &mut self.uczucia;
        let stoi = self.kursor_stoi;
        let poziom = self.zabawy.przyjazn.get(self.g.id).map_or(1, |p| p.poziom());
        if q.do_przytulania <= 0.0 && poziom >= PRZYJACIEL && (3.0..25.0).contains(&stoi) && !we.lewy {
            q.do_przytulania = los(720.0, 1500.0) / ch.pieszczoch.clamp(0.6, 1.6);
            // Drobiazg to jego własna mała zabawka albo smakołyk.
            let drobiazg = self.g.zabawki.iter().map(|z| z.0).find(|r| !r.duza() && *r != Rzecz::Laser).unwrap_or(self.je()[0]);
            self.w_pysku = (fastrand::f32() < 0.6).then_some(drobiazg);
            return self.zacznij(Stan::Idzie { cel: self.kursor, bieg: false, po: Po::Przytul }, 14.0);
        }
        if q.stuka > STUKA && q.do_pytania <= 0.0 && self.ust.gadanie_min > 0 && !self.grzeczny {
            (q.stuka, q.do_pytania, q.do_samego) = (0.0, los(720.0, 1500.0) / ch.gadula.clamp(0.6, 1.6), q.do_samego.max(120.0));
            if self.poczuj(Zagaduje) {
                self.powiedz("pisze");
            }
            return;
        }
        if q.do_samego > 0.0 {
            q.okna = None;
            return;
        }
        let pieszczoch = ch.pieszczoch.clamp(0.6, 1.6);
        if q.pisze > 160.0 / pieszczoch && self.od_uwagi > 120.0 {
            q.pisze = 0.0;
            q.do_samego = los(300.0, 540.0) / pieszczoch;
            self.poczuj(Tesknota);
            return;
        }
        if self.zima && matches!(stan, Stan::Idzie { bieg: true, .. }) && !self.w_locie && t > 0.7 && self.v.0.abs() > 60.0 && fastrand::f32() < dt {
            q.do_samego = los(240.0, 480.0);
            self.poczuj(Poslizg);
            return;
        }
        if d < 210.0 && (6.0..20.0).contains(&stoi) && we.bezczynny > 3.0 && fastrand::f32() < dt / 2.0 {
            q.do_samego = los(200.0, 420.0);
            self.poczuj(Ciekawosc);
            return;
        }
        q.do_okien -= dt;
        if q.do_okien <= 0.0 {
            q.do_okien = 1.0;
            let okna = sw.okna();
            let nowe: Vec<_> = q.okna.replace(okna.iter().map(|o| o.id).collect()).map_or(vec![], |byly| okna.iter().filter(|o| !byly.contains(&o.id)).collect());
            // Kilka naraz to raczej inny pulpit niż nowe okno.
            if let [o] = nowe[..] {
                q.do_samego = los(200.0, 420.0);
                q.cel = ((o.r.x0 + o.r.x1) / 2.0, (o.r.y0 + o.r.y1) / 2.0);
                self.poczuj(Zaskoczenie);
            }
        }
    }
    /// Woła to `poglaszcz`: true, gdy zamiast zwykłej radości ma już dość albo prosi o jeszcze.
    pub(super) fn dosc_glaskania(&mut self) -> bool {
        if !self.czuje() {
            return false;
        }
        let pieszczoch = self.charakter().pieszczoch;
        let q = &mut self.uczucia;
        // Głaskanie oswaja po strachu.
        q.ostrozny = 0.0;
        q.glaskane += replace(&mut q.od_glasku, 0.0).clamp(0.05, 1.2);
        if matches!(self.stan, Stan::Czuje(Dosc | Jeszcze)) {
            return true;
        }
        if q.glaskane < 8.0 + 10.0 * pieszczoch {
            return false;
        }
        q.glaskane *= 0.4;
        self.wyjdz_z_domku();
        self.poczuj(if pieszczoch >= 1.3 { Jeszcze } else { Dosc })
    }
    /// Doszedł do kursora z zamiarem przytulenia.
    pub(super) fn przytul(&mut self) {
        if !self.poczuj(Przytula) {
            self.zacznij(Stan::Stoi, 1.0);
        }
    }
    /// Gdzie stanąć, żeby kursor dotykał policzka.
    pub(super) fn przy_kursorze(&self) -> P {
        let bok = if self.kursor.0 > self.x { 1.0 } else { -1.0 };
        (self.kursor.0 - bok * 82.0 * self.s, self.kursor.1 + 92.0 * self.s)
    }

    // ---------- Jak wyglądają ----------
    /// Zwraca prędkość, z jaką sunie po ziemi.
    pub(super) fn krok_uczucia(&mut self, u: Uczucie, dt: f32, c: &mut Cele) -> P {
        let (t, dl, kier, s) = (self.t, self.dl, self.kier, self.s);
        let ch = self.charakter();
        if t >= dl || !self.czuje() {
            self.po_uczuciu(u);
            return (0.0, 0.0);
        }
        let do_kursora = self.ku(self.kursor.0, self.kier);
        let blisko = odl((self.x, self.y - 75.0 * s), self.kursor) < 230.0 * s;
        // Wejście i wyjście każdego uczucia są łagodne; `zamach` to mały przysiad na początek.
        let wyj = 1.0 - plynnie(t, dl - 0.4, dl - 0.05);
        let m = plynnie(t, 0.12, 0.42) * wyj;
        let zamach = gorka(t, 0.0, 0.26);
        // Ruch głowy (w bok, w dół, przechył) i ogona; poza dogania je z opóźnieniem.
        let (mut glowa, mut merda) = ((0.0, 0.0, 0.0), 0.0);
        let mut ukl = Uklad::default();
        let mut sunie = (0.0, 0.0);
        match u {
            Duma => {
                // Pierś do przodu, nosek w górę, oczy zamknięte i dwa sapnięcia z zadowolenia.
                let hm = gorka(t, 0.6, 1.0) + gorka(t, 1.3, 1.7);
                ukl = przechyl(-4.0 * m * kier);
                (ukl.sx, ukl.sy) = (1.0 + 0.05 * zamach + 0.035 * hm, 1.0 - 0.08 * zamach + 0.05 * m + 0.02 * hm);
                glowa = (-3.0 * m, -5.0 * m - 2.0 * hm, -9.0 * m);
                merda = 11.0 * (t * 8.0).sin() * m;
                (c.siad, c.mrug, c.radosc, c.patrz) = (1.0, m, 0.45, (0.3, -1.0));
                if m > 0.5 && fastrand::f32() < dt * 2.6 {
                    let g = self.glowa_na_plotnie();
                    self.znak(Znak::Ikonka(Ikonka::Blysk), g.0 + if fastrand::bool() { -84.0 } else { 84.0 }, g.1 + los(-15.0, 60.0));
                }
            }
            Zawroty => {
                // Słania się z łapki na łapkę, wodzi oczami w kółko, a na koniec otrząsa.
                let m = plynnie(t, 0.0, 0.3) * (1.0 - plynnie(t, dl - 1.1, dl - 0.7));
                let f = |t: f32| t * 3.7;
                ukl = przechyl(6.5 * (f(t) + 0.6).sin() * m);
                let krok = 13.0 * (f(t).sin() - f(t - dt).sin()) * m;
                ukl.dx += 13.0 * f(t).sin() * m;
                self.przebieraj(krok * kier * s);
                c.ruch = 0.6 * m;
                glowa = (4.0 * (f(t) - 0.7).sin() * m * kier, 3.0 * (2.0 * f(t)).cos() * m, 10.0 * (f(t) - 0.7).sin() * m * kier);
                let otrzasa = gorka(t, dl - 0.75, dl - 0.1);
                glowa.2 += 26.0 * (t * 40.0).sin() * otrzasa;
                (c.patrz, c.smutek, c.mrug) = (((t * 6.0).cos() * 0.9 * m, (t * 6.0).sin() * 0.9 * m), 0.35 * m, otrzasa);
                c.pysk = 0.25 * m;
            }
            Ostrozny => {
                // Przypada do ziemi, drży i cofa się, nie spuszczając oka z ręki.
                self.kier = do_kursora;
                (ukl.sx, ukl.sy) = (1.0 + 0.045 * m, 1.0 - 0.09 * m);
                ukl.dx = 0.9 * (t * 46.0).sin() * m * ch.plochliwy;
                glowa = (-4.0 * m, 5.0 * m, -3.0 * m);
                merda = -9.0 * m;
                (c.patrz, c.smutek) = (self.patrz_na(self.kursor), 0.5);
                if blisko && (0.3..1.7).contains(&t) {
                    let v = 62.0 * s * gorka(t, 0.3, 1.7);
                    let x = self.w_ekranie((self.x - self.kier * v * dt, self.y)).0;
                    self.przebieraj((x - self.x) * self.kier);
                    c.ruch = if x == self.x { 0.0 } else { 0.5 };
                    self.x = x;
                }
            }
            Zaskoczenie => {
                // Hop z wrażenia, a potem przechyla głowę, żeby lepiej się przyjrzeć.
                let bok = self.uczucia.cel.0 - self.x;
                if bok.abs() > 60.0 * s {
                    self.kier = bok.signum();
                }
                let (lot, bec) = (gorka(t, 0.12, 0.42), gorka(t, 0.4, 0.62));
                (ukl.lot, ukl.sx, ukl.sy) = (17.0 * lot, 1.0 + 0.08 * gorka(t, 0.0, 0.2) - 0.05 * lot + 0.07 * bec, 1.0 - 0.10 * gorka(t, 0.0, 0.2) + 0.07 * lot - 0.08 * bec);
                let n = plynnie(t, 0.95, 1.25) * wyj;
                let zmiana = plynnie(t, 2.0, 2.3);
                glowa = (4.0 * n, -2.0 * n, lerp(12.0, -11.0, zmiana) * n);
                (c.patrz, c.pysk) = (self.patrz_na(self.uczucia.cel), 0.45 * (plynnie(t, 0.1, 0.2) - plynnie(t, 2.1, 2.35)) + 0.35 * gorka(t, 0.1, 0.7));
                // Z wrażenia zapomina mrugać.
                if t < 2.3 {
                    self.do_mrugniecia = self.do_mrugniecia.max(0.4);
                }
                merda = 12.0 * (t * 6.0).sin() * n;
            }
            Ciekawosc | Zagaduje => {
                // Nachyla się do kursora i ogląda go raz jednym, raz drugim okiem.
                self.kier = do_kursora;
                ukl = przechyl(2.5 * m * self.kier);
                ukl.sy = 1.0 - 0.05 * zamach;
                glowa = (8.0 * m, 3.0 * m, lerp(-20.0, 22.0, plynnie(t, 1.9, 2.3)) * m);
                (c.siad, c.patrz) = (1.0, self.patrz_na(self.kursor));
                merda = 8.0 * (t * 4.0).sin() * m;
            }
            Poslizg => {
                // Łapki odjeżdżają do przodu, chwila w powietrzu i siada na pupę.
                let (lot, bec) = (gorka(t, 0.08, 0.5), (1.0 - plynnie(t, 0.55, 1.0)) * plynnie(t, 0.42, 0.5));
                ukl = przechyl(-19.0 * gorka(t, 0.0, 0.62) * kier);
                (ukl.lot, ukl.sx, ukl.sy) = (13.0 * lot, 1.0 + 0.12 * bec, 1.0 - 0.15 * bec);
                (c.siad, c.pysk) = ((t > 0.3) as u8 as f32, 0.9 * gorka(t, 0.0, 0.8));
                glowa = (0.0, 7.0 * bec, 8.0 * bec);
                c.patrz = (0.3, -0.4);
                if t >= 0.48 && t - dt < 0.48 {
                    // Śnieg pryska spod pupy na boki i opada, zanim minie linię ziemi.
                    for i in 0..12 {
                        let bok = if i % 2 == 0 { 1.0 } else { -1.0 };
                        self.czastki.push(Czastka { znak: Znak::Snieg, x: OS + bok * los(20.0, 50.0), y: 200.0, vx: bok * los(30.0, 95.0), vy: los(-95.0, -45.0), zycie: los(0.42, 0.52) });
                    }
                }
                sunie = (self.v.0 * 0.7, 0.0);
                self.x = self.w_ekranie((self.x, self.y)).0;
            }
            Wstyd => {
                // Odwraca się, kuli i czerwieni, a potem dwa razy zerka, czy ktoś widział.
                if t < 0.1 {
                    self.kier = -self.ku(self.kursor.0, -self.kier);
                }
                let zerka = plynnie(t, 1.0, 1.15) - plynnie(t, 1.5, 1.65) + plynnie(t, 2.3, 2.45) - plynnie(t, 2.8, 2.95);
                (ukl.sx, ukl.sy) = (1.0 + 0.02 * m, 1.0 - 0.05 * m);
                glowa = (lerp(5.0, -5.0, zerka) * m, (7.0 - 5.0 * zerka) * m, lerp(8.0, -7.0, zerka) * m);
                merda = 5.0 * (t * 9.0).sin() * m;
                (c.siad, c.smutek, c.mrug) = (1.0, 0.4, 0.3 * m * (1.0 - zerka));
                c.patrz = lerp_p((1.0, 0.9), (-1.0, -0.2), zerka);
            }
            Tesknota => {
                // Staje słupka i zagląda, a potem siada z długim westchnieniem.
                let (wdech, wydech) = (gorka(t, 1.9, 3.0), gorka(t, 2.7, 4.4));
                c.slupek = (0.2..1.6).contains(&t) as u8 as f32;
                (c.siad, c.smutek) = (1.0, if t > 1.5 { 0.55 } else { 0.0 });
                c.patrz = if t < 1.7 { self.patrz_na(self.kursor) } else { (0.2, 0.9) };
                (ukl.sx, ukl.sy) = (1.0 - 0.02 * wdech + 0.03 * wydech, 1.0 + 0.045 * wdech - 0.055 * wydech);
                glowa = (0.0, -4.0 * wdech + 9.0 * wydech, 5.0 * (t * 2.4).sin() * c.slupek + 5.0 * wydech);
                if t >= 3.1 && t - dt < 3.1 {
                    let g = self.glowa_na_plotnie();
                    self.znak(Znak::Para, g.0 + 62.0 * self.przod.signum(), g.1 + 26.0);
                }
            }
            Tylem => {
                // Obrót i zerkanie przez ramię są te same, co przy filmie (`poza_seansu`).
                let wydech = gorka(t, 2.0, 3.4) + gorka(t, 7.0, 8.4);
                (ukl.sx, ukl.sy) = (1.0 + 0.025 * wydech, 1.0 - 0.05 * wydech);
                (c.siad, c.smutek) = (1.0, 0.55);
                merda = 4.0 * (t * 1.8).sin();
                // Ruszyła się mysz tuż obok: jednak ktoś o nim pamięta.
                if t > 1.0 && blisko && self.kursor_stoi < 0.3 {
                    self.zacznij(Stan::Siedzi, 3.0);
                    self.poza.radosc = 1.0;
                    return (0.0, 0.0);
                }
            }
            Przytula => {
                self.kier = do_kursora;
                if t > 0.3 && self.w_pysku.is_some() {
                    self.upusc();
                }
                // Ociera się policzkiem o kursor.
                let f = (t * 2.7).sin();
                ukl = przechyl((3.0 + 1.5 * f) * m * self.kier);
                ukl.sy = 1.0 - 0.06 * zamach;
                glowa = (6.0 * m, 3.0 * f * m, (9.0 * f + 4.0) * m);
                merda = 15.0 * (t * 7.0).sin() * m;
                (c.siad, c.radosc, c.patrz) = (1.0, 1.0, (0.8, 0.0));
                if m > 0.5 && fastrand::f32() < dt * 1.4 {
                    let g = self.glowa_na_plotnie();
                    self.znak(Znak::Serce, g.0 - los(-10.0, 50.0) * self.kier, g.1 - 58.0);
                }
                if t > 0.8 && !blisko {
                    self.dl = self.dl.min(t + 0.5);
                }
            }
            Rozespanie => {
                // Ziewa, kiwa się, głowa opada i w ostatniej chwili się podrywa.
                let ziewa = gorka(t, 0.3, 1.4);
                let f = ((t - 1.4).max(0.0) / 1.25).fract();
                let opada = plynnie(f, 0.05, 0.8) * (1.0 - plynnie(f, 0.8, 0.95)) * wyj;
                ukl = przechyl(2.4 * (t * 1.9).sin() * m * kier);
                ukl.sy = 1.0 + 0.03 * ziewa - 0.03 * opada;
                glowa = (2.0 * opada, 11.0 * opada - 4.0 * ziewa, 7.0 * opada - 6.0 * ziewa);
                (c.siad, c.pysk, c.zlosc, c.patrz) = (1.0, ziewa, 0.35 * (1.0 - ziewa), (0.1, 0.6));
                // Przy ziewaniu powieki są ciężkie, ale nie zamknięte, bo z otwartą buzią wyglądałoby to na śmiech.
                c.mrug = 0.62 + 0.06 * ziewa + 0.38 * opada;
            }
            Dosc => {
                // Odwraca się, ogon chodzi jak bat, a oko pilnuje ręki.
                if blisko {
                    self.kier = -self.ku(self.kursor.0, -self.kier);
                }
                ukl.sy = 1.0 - 0.05 * zamach;
                merda = 24.0 * (t * 12.0).sin() * m;
                glowa = (-3.0 * m, -3.0 * m, -6.0 * m);
                (c.siad, c.zlosc, c.mrug, c.patrz) = (1.0, 0.75, 0.35 * m, (-1.0, -0.2));
            }
            Jeszcze => {
                // Podskakuje i przebiera łapkami przy piersi.
                let f = (t * 9.0).sin();
                ukl = Uklad { lot: 7.0 * f.abs() * m, sy: 1.0 - 0.07 * zamach, ..Default::default() };
                (c.slupek, c.radosc) = (1.0, 1.0);
                c.lapki = ((0.35 + 0.3 * f) * m, (0.35 - 0.3 * f) * m);
                glowa = (0.0, 0.0, 6.0 * (t * 4.5).sin() * m);
                merda = 20.0 * (t * 11.0).sin() * m;
            }
        }
        self.uklad = ukl;
        (self.seans.glowa, self.seans.merda) = (glowa, merda);
        sunie
    }
    fn po_uczuciu(&mut self, u: Uczucie) {
        let strach = self.charakter().plochliwy.clamp(0.5, 1.8);
        match u {
            Zawroty => {
                self.uczucia.ostrozny = 22.0 * strach;
                if self.poczuj(Ostrozny) {
                    return;
                }
            }
            Poslizg if self.poczuj(Wstyd) => return,
            Tesknota if self.poczuj(Tylem) => return,
            Rozespanie => self.uczucia.rozespany = self.uczucia.rozespany.min(1.5),
            Dosc if self.czuje() => {
                let cel = self.w_ekranie((self.x + self.kier * 190.0 * self.s, self.y));
                return self.zacznij(Stan::Idzie { cel, bieg: false, po: Po::Nic }, 5.0);
            }
            _ => {}
        }
        // Rzecz trzymana w ręce dalej go zajmuje.
        let czeka = self.rzecz.as_ref().is_some_and(|r| r.w_rece);
        self.zacznij(Stan::Siedzi, if czeka { 9.0 } else { 2.0 });
    }
    /// Siedzi do nas tyłem z tęsknoty; drugie: właśnie ogląda się przez ramię.
    pub(super) fn odwrocony(&self) -> (bool, bool) {
        let tylem = self.stan == Stan::Czuje(Tylem) && self.t < self.dl - 0.5;
        (tylem, tylem && ((3.8..5.8).contains(&self.t) || self.t > 8.8))
    }
    /// Rumieniec, ciężkie powieki i gwiazdki wokół głowy; woła `krok_pozy`.
    pub(super) fn poza_uczuc(&mut self, dt: f32) {
        let q = &mut self.uczucia;
        let kreci = q.w_glowie && self.ust.emocje && self.gniew <= 0.0 && self.foch <= 0.0 || self.stan == Stan::Czuje(Zawroty) && self.t < self.dl - 0.9;
        dojdz(&mut q.gwiazdki, kreci as u8 as f32, 9.0, dt);
        dojdz(&mut self.poza.rumieniec, (self.stan == Stan::Czuje(Wstyd)) as u8 as f32, 4.0, dt);
        dojdz(&mut self.poza.korona, (self.stan == Stan::Czuje(Duma) && self.t < self.dl - 0.4) as u8 as f32, 9.0, dt);
        self.poza.okragle = matches!(self.stan, Stan::Czuje(Zaskoczenie | Rozespanie | Dosc));
        if q.rozespany > 0.0 && !matches!(self.stan, Stan::Trik(_)) {
            self.poza.mrug = self.poza.mrug.max(0.6);
            self.poza.radosc = self.poza.radosc.min(0.45);
        }
    }
    /// Gwiazdki krążą wokół czubka głowy: najpierw te z tyłu, a po narysowaniu zwierzaka te z przodu.
    pub(super) fn rysuj_gwiazdki(&self, p: &mut Plotno, przed: bool) {
        let w = self.uczucia.gwiazdki;
        if w < 0.03 {
            return;
        }
        let g = self.glowa_na_plotnie();
        for i in 0..4 {
            let (f, c) = (self.poza.czas * 5.0 + i as f32 * TAU / 4.0).sin_cos();
            if (f > 0.0) == przed {
                p.grupa(|p| {
                    p.przesun(g.0 + 50.0 * w * c, g.1 - 52.0 + 12.0 * f);
                    let r = w * (0.95 + 0.25 * f);
                    p.skaluj(r, r, 0.0, 0.0);
                    p.obroc(c * 25.0, 0.0, 0.0);
                    rysuj_ikonke(p, Ikonka::Blysk, 0.5);
                });
            }
        }
    }

    // ---------- Słowem ----------
    /// Jaki ma humor, do menu i okna. Pasuje po imieniu i po dwukropku, bez rodzaju.
    pub fn humor(&self) -> &'static str {
        let q = &self.uczucia;
        match self.stan {
            _ if !self.ust.emocje => "w dobrym humorze",
            _ if self.foch > 0.0 => "strzela focha",
            _ if self.zly() => "w złym humorze",
            Stan::Spi | Stan::WDomku => "w krainie snów",
            Stan::Czuje(Duma) => "pęka z dumy",
            Stan::Czuje(Zawroty) => "z zawrotami głowy",
            Stan::Czuje(Zaskoczenie | Ciekawosc | Zagaduje) => "bardzo ciekawi się światem",
            Stan::Czuje(Poslizg | Wstyd) => "trochę wstydu",
            Stan::Czuje(Tesknota | Tylem) | Stan::Smutny => "trochę smutno",
            Stan::Czuje(Dosc) => "na razie dość głaskania",
            Stan::Czuje(Przytula | Jeszcze) => "w nastroju na przytulanie",
            _ if q.ostrozny > 0.0 => "jeszcze trochę strachu",
            _ if q.rozespany > 0.0 => "jeszcze pół we śnie",
            _ if self.od_uwagi > 420.0 => "trochę smutno",
            _ if self.od_uwagi < 90.0 => "w świetnym humorze",
            _ => "w dobrym humorze",
        }
    }
    /// Uczucie bez powodu, do podglądu w `examples/przeglad.rs`; nazwa jak w `Uczucie`, małymi literami.
    pub fn pokaz_uczucie(&mut self, nazwa: &str) -> bool {
        let u = [Duma, Zawroty, Ostrozny, Zaskoczenie, Ciekawosc, Zagaduje, Poslizg, Wstyd, Tesknota, Tylem, Przytula, Rozespanie, Dosc, Jeszcze].into_iter().find(|u| format!("{u:?}").to_lowercase() == nazwa);
        self.uczucia.cel = self.kursor;
        u.is_some_and(|u| self.poczuj(u))
    }
}

/// Ikonki mają środek w (0, 0) i ok. 26 jednostek wysokości; `zycie` 1..0 daje im sprężyste wejście.
pub(super) fn rysuj_ikonke(p: &mut Plotno, i: Ikonka, zycie: f32) {
    let w = 1.0 + 0.3 * gorka(1.0 - zycie, 0.0, 0.3);
    p.skaluj(w, w, 0.0, 0.0);
    match i {
        Ikonka::Serce => serce(p, 0.0, 0.0, 9.5, 0xF25353),
        Ikonka::Zet => p.obrysuj(&otwarta(&[(-6., -7.), (6., -7.), (-6., 7.), (6., 7.)]), 3.6, 0x4B93D8),
        Ikonka::Blysk => p.wypelnij(&wielokat(&std::array::from_fn::<P, 8, _>(|i| {
            let (k, r) = (i as f32 * TAU / 8.0 - PI / 2.0, if i % 2 == 0 { 9.5 } else { 3.6 });
            (k.cos() * r, k.sin() * r)
        })), 0xFFC93C),
        Ikonka::Spirala => {
            let q: [P; 22] = std::array::from_fn(|i| {
                let (k, r) = (i as f32 * 0.56, 1.0 + i as f32 * 0.52);
                (k.cos() * r, k.sin() * r)
            });
            p.linia(&q, 3.6, 0x6B3FA0);
        }
        Ikonka::Wykrzyknik => {
            p.obroc(9.0, 0.0, 0.0);
            p.wypelnij(&plama(&[(-4.6, -13.), (0., -14.5), (4.6, -13.), (2.4, 3.), (-2.4, 3.)]), 0xF4756B);
            p.elipsa(0.0, 9.5, 3.5, 3.5, 0xF4756B);
        }
        Ikonka::Pytajnik => {
            p.obroc(9.0, 0.0, 0.0);
            p.linia(&[(-6.5, -7.5), (-3., -12.), (3., -12.), (6.5, -7.5), (4., -2.5), (0., 0.), (0., 3.5)], 4.6, 0x4B93D8);
            p.elipsa(0.0, 10.5, 3.2, 3.2, 0x4B93D8);
        }
        Ikonka::Kropla => {
            p.obroc(12.0, 0.0, 0.0);
            p.plama(&[(0., -13.), (6.5, 0.), (6., 7.), (0., 10.5), (-6., 7.), (-6.5, 0.)], pion(-12.0, 0xA5DBFA, 10.0, 0x5BB2EA));
            p.elipsa(-2.4, 3.5, 1.7, 2.8, alfa(0xFFFFFF, 0.85));
        }
        Ikonka::Chmurka => {
            for (x, y, r) in [(-8., 1., 8.), (8., 1., 8.), (0., -4., 9.5), (0., 4., 8.5)] {
                p.elipsa(x, y, r, r * 0.9, 0xDCE7F0);
            }
            p.elipsa(-12.0, 13.5, 2.8, 2.5, 0xDCE7F0);
            serce(p, 0.0, 0.5, 6.0, 0x7D9CC4);
        }
        Ikonka::Zygzak => p.obrysuj(&otwarta(&[(-11., 6.), (-6., -7.), (-1., 5.), (4., -8.), (9., 4.), (12., -5.)]), 4.0, 0xF4756B),
    }
}

#[cfg(test)]
mod testy {
    use super::{super::testy::{EKRANY, silnik}, *};

    /// Pulpit z oknami, których numery test podaje sam.
    #[derive(Default)]
    struct Biurko {
        okna: Vec<isize>,
        kursor: Option<P>,
    }
    impl Swiat for Biurko {
        fn okna(&mut self) -> Vec<Okno> {
            self.okna.iter().map(|id| Okno { id: *id, r: Prostokat { x0: 900.0, y0: 300.0, x1: 1500.0, y1: 700.0 }, powiekszone: false, aktywne: true }).collect()
        }
        fn ustaw_okno(&mut self, _: isize, _: f32, _: f32) {}
        fn minimalizuj(&mut self, _: isize) {}
        fn ikony(&mut self) -> Vec<Ikona> {
            vec![]
        }
        fn ustaw_ikone(&mut self, _: usize, _: P) {}
        fn ustaw_kursor(&mut self, p: P) {
            self.kursor = Some(p);
        }
    }
    /// Zwierzak i człowiek: gdzie trzyma kursor, czy wciska przycisk i kiedy ostatnio coś zrobił.
    struct Scena {
        z: Silnik,
        b: Biurko,
        kursor: P,
        lewy: bool,
        bezczynny: f32,
        bylo: Vec<Uczucie>,
    }
    impl Scena {
        fn nowa(id: &str) -> Self {
            let mut z = silnik();
            z.g = gatunki::znajdz(id).unwrap();
            z.ust.gatunek = id.into();
            (z.ust.lapie_kursor, z.ust.rusza_okna, z.ust.sztuczki, z.ust.gadanie_min) = (false, false, false, 0);
            z.zacznij(Stan::Siedzi, 1e6);
            Scena { z, b: Biurko::default(), kursor: (100.0, 100.0), lewy: false, bezczynny: 0.0, bylo: vec![] }
        }
        fn krok(&mut self) {
            let kursor = self.b.kursor.take().unwrap_or(self.kursor);
            self.z.krok(&Wejscie { dt: 1.0 / 60.0, kursor, lewy: self.lewy, bezczynny: self.bezczynny, ekrany: EKRANY.to_vec() }, &mut self.b);
            if let Stan::Czuje(u) = self.z.stan && self.bylo.last() != Some(&u) {
                self.bylo.push(u);
            }
        }
        fn mija(&mut self, sek: f32) {
            for _ in 0..(sek * 60.0) as u32 {
                self.krok();
            }
        }
        /// Kursor tuż przy policzku.
        fn przy_nim(&mut self) {
            self.kursor = (self.z.x + 85.0 * self.z.s, self.z.y - 90.0 * self.z.s);
        }
        fn machaj(&mut self, sek: f32) {
            self.lewy = true;
            self.z.chwyc();
            for i in 0..(sek * 60.0) as u32 {
                self.kursor = (900.0 + 170.0 * (i as f32 * 0.25).sin(), 500.0);
                self.krok();
            }
            self.lewy = false;
        }
        fn glaszcz(&mut self, sek: f32) {
            for _ in 0..(sek * 3.0) as u32 {
                self.z.poglaszcz();
                self.mija(0.33);
            }
        }
    }
    /// Co musi zrobić człowiek albo świat, żeby zwierzak to poczuł.
    fn wywolaj(u: Uczucie, s: &mut Scena) {
        let z = &mut s.z;
        match u {
            Duma => z.popis(),
            Zawroty | Ostrozny => s.machaj(2.0),
            Zaskoczenie => {
                (z.uczucia.do_samego, s.b.okna) = (0.0, vec![1, 2]);
                s.mija(2.0);
                s.b.okna.push(3);
            }
            Ciekawosc => {
                z.uczucia.do_samego = 0.0;
                s.bezczynny = 8.0;
                s.przy_nim();
            }
            Zagaduje => (z.uczucia.do_pytania, z.ust.gadanie_min) = (0.0, 5),
            Poslizg | Wstyd => {
                (z.zima, z.uczucia.do_samego) = (true, 0.0);
                (z.x, z.y) = (100.0, 900.0);
                z.zacznij(Stan::Idzie { cel: (1800.0, 900.0), bieg: true, po: Po::Nic }, 20.0);
                z.w_locie = false;
            }
            Tesknota | Tylem => {
                (z.uczucia.do_samego, z.uczucia.pisze, z.od_uwagi) = (0.0, 400.0, 200.0);
                s.mija(6.0);
            }
            Przytula => {
                z.uczucia.do_przytulania = 0.0;
                let mut p = zabawy::Przyjazn::default();
                p.punkty = 500;
                z.zabawy.przyjazn.insert(z.g.id.into(), p);
            }
            Rozespanie => {
                z.spij();
                s.mija(3.0);
                s.lewy = true;
                s.z.chwyc();
                s.mija(0.5);
                s.lewy = false;
            }
            Dosc | Jeszcze => s.glaszcz(40.0),
        }
        s.mija(26.0);
    }
    fn gatunek(u: Uczucie) -> &'static str {
        if u == Dosc { "kot" } else { "pies" }
    }
    const WSZYSTKIE: [Uczucie; 14] = [Duma, Zawroty, Ostrozny, Zaskoczenie, Ciekawosc, Zagaduje, Poslizg, Wstyd, Tesknota, Tylem, Przytula, Rozespanie, Dosc, Jeszcze];

    #[test]
    fn kazde_uczucie_przychodzi_i_mija() {
        for u in WSZYSTKIE {
            let mut s = Scena::nowa(gatunek(u));
            wywolaj(u, &mut s);
            assert!(s.bylo.contains(&u), "{u:?} nie przyszło, było {:?}", s.bylo);
            s.bezczynny = 0.0;
            s.kursor = (100.0, 100.0);
            for _ in 0..60 {
                s.mija(0.5);
                if !matches!(s.z.stan, Stan::Czuje(_)) {
                    break;
                }
            }
            assert!(!matches!(s.z.stan, Stan::Czuje(_)), "{u:?} nie mija");
        }
    }
    #[test]
    fn zly_obrazony_i_bez_humorow_nic_nie_okazuje() {
        for u in WSZYSTKIE {
            for jak in 0..4 {
                let mut s = Scena::nowa(gatunek(u));
                match jak {
                    0 => s.z.zdenerwuj(),
                    1 => s.z.foch = 1e6,
                    2 => s.z.ust.emocje = false,
                    _ => s.z.ust.ukryty = true,
                }
                // Złość nie może minąć w trakcie próby ani od głaskania.
                for _ in 0..if matches!(u, Dosc | Jeszcze) { 6 } else { 1 } {
                    if matches!(u, Dosc | Jeszcze) { s.glaszcz(1.0) } else { wywolaj(u, &mut s) }
                    if jak == 0 {
                        s.z.zdenerwuj();
                    }
                }
                assert!(s.bylo.is_empty(), "{u:?} mimo wszystko ({jak}): {:?}", s.bylo);
            }
        }
    }
    /// Pisanie na klawiaturze to ciągłe stukanie; kółko myszy przy czytaniu rusza się raz na chwilę.
    #[test]
    fn pyta_o_pisanie_a_nie_o_czytanie() {
        for (co_ile, pyta) in [(0.25, true), (1.6, false)] {
            let mut s = Scena::nowa("pies");
            (s.z.uczucia.do_pytania, s.z.ust.gadanie_min) = (0.0, 5);
            s.z.do_gadania = 1e6;
            for i in 0..90 * 60 {
                s.bezczynny = (i as f32 / 60.0) % co_ile;
                s.krok();
            }
            assert_eq!(s.bylo.contains(&Zagaduje), pyta, "co {co_ile} s: {:?}", s.bylo);
        }
    }
    /// Pisanie sprzed chwili nie liczy się na zapas, sama mysz to nie pisanie, a z dwóch pyta jeden.
    #[test]
    fn mysz_to_nie_pisanie() {
        let mut s = Scena::nowa("pies");
        (s.z.uczucia.do_pytania, s.z.ust.gadanie_min, s.bezczynny) = (400.0, 5, 0.1);
        for _ in 0..60 * 60 {
            s.krok();
        }
        assert!(s.z.uczucia.stuka <= STUKA + 1.0 && !s.z.podejrzewa_pisanie());
        s.z.uczucia.do_pytania = 0.0;
        // W ciszy i schowany i tak by nie spytał, więc myszy nie słucha.
        assert!(s.z.podejrzewa_pisanie());
        (s.z.ust.cisza, s.z.ust.ukryty) = (true, false);
        assert!(!s.z.podejrzewa_pisanie());
        (s.z.ust.cisza, s.z.ust.ukryty) = (false, true);
        assert!(!s.z.podejrzewa_pisanie());
        s.z.ust.ukryty = false;
        for i in 0..40 * 60 {
            if s.z.podejrzewa_pisanie() && i % 20 == 0 {
                s.z.ruszona_mysz();
            }
            s.krok();
        }
        assert!(!s.bylo.contains(&Zagaduje));
        let mut o = Scena::nowa("kot");
        (s.z.uczucia.do_pytania, o.z.uczucia.do_pytania) = (900.0, 10.0);
        o.z.nie_pyta_po(&s.z);
        s.z.nie_pyta_po(&o.z);
        assert!(s.z.uczucia.do_pytania == 900.0 && o.z.uczucia.do_pytania > 950.0);
    }
    /// Cisza: nic samo z siebie i ani słowa, ale na rzut dalej reaguje. Gdy nikogo nie ma, też nic.
    #[test]
    fn w_ciszy_i_bez_nikogo_nic_samo_z_siebie() {
        for u in [Zaskoczenie, Ciekawosc, Zagaduje, Poslizg, Tesknota, Przytula] {
            let mut s = Scena::nowa("pies");
            s.z.ust.cisza = true;
            wywolaj(u, &mut s);
            assert!(s.bylo.is_empty(), "{u:?} w ciszy");
            let mut s = Scena::nowa("pies");
            s.bezczynny = 100.0;
            (s.z.uczucia.do_samego, s.z.uczucia.do_przytulania, s.z.uczucia.pisze) = (0.0, 0.0, 999.0);
            s.b.okna.push(1);
            s.mija(20.0);
            assert!(s.bylo.is_empty(), "{u:?} bez nikogo");
        }
        let mut s = Scena::nowa("pies");
        s.z.ust.cisza = true;
        s.machaj(2.0);
        s.z.dymek = None;
        s.mija(3.0);
        assert!(s.bylo.contains(&Zawroty) && s.z.dymek.is_none());
    }
    /// Zwykłe przeniesienie nikogo nie straszy, nawet szybkie albo tam i z powrotem.
    #[test]
    fn niesienie_nie_kreci_w_glowie() {
        for (klatek, wraca) in [(60.0, false), (30.0, false), (36.0, true)] {
            let mut s = Scena::nowa("krolik");
            s.kursor = (200.0, 500.0);
            s.mija(0.3);
            s.lewy = true;
            s.z.chwyc();
            for i in 0..90 {
                let i = i as f32;
                let powrot = if wraca { plynnie(i, klatek, 2.0 * klatek) } else { 0.0 };
                s.kursor = (200.0 + 1000.0 * (plynnie(i, 0.0, klatek) - powrot), 500.0);
                s.krok();
            }
            s.lewy = false;
            s.mija(5.0);
            assert!(s.bylo.is_empty(), "{klatek} {wraca}: {:?}", s.bylo);
        }
    }
    #[test]
    fn mocny_rzut_straszy_a_glaskanie_uspokaja() {
        let mut s = Scena::nowa("krolik");
        s.lewy = true;
        s.z.chwyc();
        for i in 0..20 {
            s.kursor = (500.0 + 45.0 * i as f32, 500.0);
            s.krok();
        }
        s.lewy = false;
        s.mija(8.0);
        assert!(s.bylo.starts_with(&[Zawroty, Ostrozny]), "{:?}", s.bylo);
        assert!(s.z.uczucia.ostrozny > 5.0);
        s.z.poglaszcz();
        assert_eq!(s.z.uczucia.ostrozny, 0.0);
    }
    /// Kto lubi pieszczoty, prosi o więcej; reszta się odsuwa. Kilka głasków nikogo nie męczy.
    #[test]
    fn przeglaskany_zaleznie_od_charakteru() {
        for (id, co) in [("pies", Jeszcze), ("kurczak", Jeszcze), ("kot", Dosc), ("jez", Dosc), ("misio", Dosc)] {
            let mut s = Scena::nowa(id);
            s.glaszcz(5.0);
            assert!(s.bylo.is_empty(), "{id} ma dość po pięciu sekundach");
            s.glaszcz(40.0);
            assert_eq!(s.bylo.first(), Some(&co), "{id}");
        }
    }
    #[test]
    fn duma_po_balwanie_i_wygranej_walce() {
        let mut s = Scena::nowa("pies");
        s.z.zima = true;
        s.z.zacznij(Stan::Lepi, 3.0);
        s.mija(6.0);
        assert_eq!(s.bylo, [Duma]);
        // Szarpany do końca, nieszarpany i szarpany, ale przerwany otwarciem menu.
        for (szarpie, menu) in [(true, false), (false, false), (true, true)] {
            let mut s = Scena::nowa("pies");
            s.kursor = (600.0, 560.0);
            s.krok();
            s.z.zacznij(Stan::TrzymaKursor { v: (100.0, 0.0), ostatni: (600.0, 560.0), opor: 0.0 }, 3.0);
            for i in 0..240 {
                let k = s.b.kursor.take().unwrap_or(s.kursor);
                s.kursor = (k.0 + if szarpie { 8.0 * if i % 20 < 10 { 1.0 } else { -1.0 } } else { 0.0 }, k.1);
                s.krok();
                if menu && i == 100 {
                    s.z.zacznij(Stan::Siedzi, 6.0);
                }
            }
            assert_eq!(s.bylo.contains(&Duma), szarpie && !menu, "szarpie: {szarpie}, menu: {menu}, stan {:?}", s.z.stan);
        }
    }
    #[test]
    fn przytulony_zostawia_drobiazg() {
        let (mut z_drobiazgiem, mut razem) = (0, 0);
        for n in 0..8 {
            let mut s = Scena::nowa("pies");
            fastrand::seed(n);
            wywolaj(Przytula, &mut s);
            razem += s.bylo.contains(&Przytula) as u32;
            z_drobiazgiem += s.z.rzecz.is_some() as u32;
            assert!(s.z.w_pysku.is_none(), "drobiazg został w pyszczku");
        }
        assert!(razem == 8 && z_drobiazgiem > 0, "przytulił się {razem} razy, z drobiazgiem {z_drobiazgiem}");
    }
    #[test]
    fn nie_dogonil_wiec_sie_wstydzi() {
        let mut s = Scena::nowa("pies");
        s.z.daj(Rzecz::Pilka, Some(Zabawa::Aport));
        s.z.rzuc();
        s.krok();
        // Piłka ciągle ucieka.
        for _ in 0..1000 {
            if let Some(r) = &mut s.z.rzecz {
                (r.x, r.y) = if s.z.x > 900.0 { (100.0, 900.0) } else { (1700.0, 900.0) };
            }
            s.krok();
        }
        assert!(s.bylo.contains(&Wstyd), "{:?}", s.bylo);
    }
    /// Przez dwie godziny zwykłej pracy uczucia są smaczkiem, a nie ciągłym przerywaniem.
    #[test]
    fn samorzutne_sa_rzadkie() {
        let mut s = Scena::nowa("pies");
        s.z.dl = 1.0;
        let mut kiedy = vec![];
        for i in 0..7200 {
            // Minuta pisania, minuta z myszą; co pięć minut nowe okno.
            (s.bezczynny, s.kursor) = (1.0, if i / 60 % 2 == 0 { s.kursor } else { (400.0 + (i % 60) as f32 * 9.0, 700.0) });
            if i % 300 == 0 {
                s.b.okna.push(i);
            }
            let ile = s.bylo.len();
            s.bylo.push(Duma);
            s.mija(1.0);
            s.bylo.remove(ile);
            if s.bylo.len() > ile {
                kiedy.push(i);
            }
        }
        assert!((4..60).contains(&kiedy.len()), "{} razy: {:?}", kiedy.len(), s.bylo);
    }
    #[test]
    fn humor_mowi_co_czuje() {
        let mut s = Scena::nowa("pies");
        assert_eq!(s.z.humor(), "w świetnym humorze");
        s.z.od_uwagi = 500.0;
        assert_eq!(s.z.humor(), "trochę smutno");
        s.z.zdenerwuj();
        assert_eq!(s.z.humor(), "w złym humorze");
        s.z.ust.emocje = false;
        assert_eq!(s.z.humor(), "w dobrym humorze");
    }
    /// Jak `nic_nie_jest_uciete`, ale dla całych uczuć: w obie strony, goły i w największym stroju.
    #[test]
    fn nic_nie_ucina_uczuc() {
        let tylko = std::env::var("ZWIERZAK_GATUNEK").ok();
        let mut zle = vec![];
        for g in gatunki::gotowe().filter(|g| tylko.as_deref().is_none_or(|t| t == g.id)) {
            for (u, strona, stroj) in WSZYSTKIE.into_iter().flat_map(|u| [1.0, -1.0].map(|k| (u, k))).flat_map(|(u, k)| [Stroj::default(), Stroj::NAJWIEKSZY].map(|s| (u, k, s))) {
                let mut s = Scena::nowa(g.id);
                s.z.ust.stroj = stroj;
                s.kursor = (s.z.x + 85.0 * strona * s.z.s, s.z.y - 90.0 * s.z.s);
                (s.z.kier, s.z.przod) = (strona, strona);
                s.mija(0.3);
                assert!(s.z.pokaz_uczucie(&format!("{u:?}").to_lowercase()), "{u:?}");
                let mut klatek = 0;
                for n in 0..200 {
                    s.krok();
                    if s.z.stan != Stan::Czuje(u) {
                        break;
                    }
                    if n % 7 != 0 {
                        continue;
                    }
                    klatek += 1;
                    let pm = s.z.klatka();
                    let (w, h) = (pm.width() as usize, pm.height() as usize);
                    let pelny = |x: usize, y: usize| pm.pixels()[y * w + x].alpha() > 90;
                    if (0..h).any(|y| pelny(0, y) || pelny(w - 1, y)) || (0..w).any(|x| pelny(x, 0) || pelny(x, h - 1)) {
                        zle.push(format!("{} {u:?} w stronę {strona}, t={:.2}, strój={}", g.id, s.z.t, stroj.czapka));
                    }
                }
                assert!(klatek > 8, "{} {u:?}: tylko {klatek} klatek", g.id);
            }
        }
        assert!(zle.is_empty(), "{} uciętych klatek:\n{}", zle.len(), zle.join("\n"));
    }
}

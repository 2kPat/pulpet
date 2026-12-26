//! Skoki z okna na okno: do dalekiego się przygotowuje, czasem nie doskakuje, a odsunięte okno to nasza wina.
//! Tu jest też lęk wysokości tego, kogo trzymamy myszką wysoko nad ziemią.
use super::*;

/// Od tej odległości (w jednostkach rysunku) skok jest daleki.
const DALEKO: f32 = 210.0;
/// Co który skok się nie udaje przeciętnemu zwierzakowi.
const PECH: f32 = 0.12;
/// O tyle może przesunąć się okno, żeby w nie jeszcze trafił.
const ODSUNIETE: f32 = 50.0;
/// Trzymany co najmniej tak wysoko widzi pod sobą przepaść.
const WYSOKO: f32 = 230.0;
/// Wisząc, stoi łapkami o tyle poniżej krawędzi i o tyle obok niej.
const ZWIS: P = (72.0, 104.0);
const DYNDA: f32 = 2.3;
/// Od takiej wysokości upadek w ogóle się liczy, a od takiej boli.
const KLAP: f32 = 260.0;
const BARDZO_WYSOKO: f32 = 700.0;

#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum Los {
    Trafi,
    ZaKrotko,
    /// Łapie się krawędzi i chwilę wisi; `true` = potem się wciąga.
    Brzeg(bool),
}
#[derive(Clone, Copy, PartialEq)]
enum Faza {
    Ocenia,
    Cofa,
    Biegnie,
    Przysiada,
    Leci,
}
#[derive(Clone, Copy)]
pub(super) struct Sus {
    id: isize,
    /// Gdzie jest okno, na które skacze, i gdzie było na początku skoku.
    r: Prostokat,
    bylo: P,
    skad: P,
    dokad: P,
    daleki: bool,
    los: Los,
    faza: Faza,
    t: f32,
    /// O ile cofa się przed skokiem; 0 = skacze z przysiadu.
    rozbieg: f32,
    v: P,
}
/// Bok okna, w który trafia ten, kto nie doskoczył.
#[derive(Clone, Copy)]
pub(super) struct Bok {
    x: f32,
    kier: f32,
    /// Okno, którego krawędzi się złapie, i czy się na nie wciągnie.
    lapie: Option<(isize, bool)>,
}

/// Koty i małpy prawie zawsze trafiają, ciężcy i niezdary często pudłują.
fn niezdara(id: &str) -> f32 {
    match id {
        "kot" | "lampart" | "malpka" | "lemur" | "wiewiorka" | "kangur" | "zaba" => 0.2,
        "tygrys" | "lew" | "fenek" | "lis" | "krolik" | "szop" | "surykatka" | "pandka" | "mysz" | "renifer" | "jednorozec" | "kucyk" | "zebra" => 0.6,
        "misio" | "panda" | "koala" | "pingwin" | "foka" | "kurczak" | "krowka" | "krokodyl" | "swinka" | "aksolotl" | "bobr" | "kapibara" | "zyrafa" => 1.8,
        "slon" | "hipopotam" | "nosorozec" | "zolw" | "leniwiec" => 2.7,
        _ => 1.0,
    }
}

impl Grawitacja {
    /// Nowy stan przerywa skok i to, co miał o nim powiedzieć.
    pub(in crate::silnik) fn bez_skoku(&mut self) {
        (self.skok, self.skokow, self.sus, self.po_skoku) = (None, 0, None, None);
    }
    /// Kwestię o podniesieniu wolno zastąpić tą o wysokości.
    pub(in crate::silnik) fn podniesiony(&mut self, dymek: u32) {
        (self.dymek, self.do_slowa) = (dymek, 1.6);
    }
}
impl Silnik {
    /// Kwestia o skoku. Zastępuje poprzednią kwestię o tym samym skoku, ale nie przerywa niczego innego.
    pub(super) fn o_skoku(&mut self, sekcja: &str, szansa: f32) {
        let swoja = self.dymek.as_ref().is_some_and(|d| d.nr == self.graw.dymek);
        // O tym, co mu się zwyczajnie udaje, nie opowiada za każdym razem.
        let zwykle = matches!(sekcja, "skok_rozbieg" | "skok_udany" | "upadek");
        let szansa = if zwykle && !swoja && self.graw.do_opowiesci > 0.0 { 0.0 } else { szansa };
        if self.ust.cisza || self.ust.gadanie_min == 0 || self.para || !(swoja || self.bez_odzywki()) || fastrand::f32() >= szansa {
            // Milczy, ale stara kwestia już nie pasuje do tego, co się dzieje.
            if let Some(d) = self.dymek.as_mut().filter(|_| swoja) {
                d.zostalo = d.zostalo.min(0.2);
            }
            return;
        }
        let t = self.wypowiedz(sekcja);
        if !t.is_empty() {
            self.dymek.take_if(|_| swoja);
            self.mow(t);
            self.graw.dymek = self.nr_dymka;
            self.graw.do_opowiesci = (self.ust.gadanie_min as f32 * 36.0).clamp(60.0, 600.0);
        }
    }
    /// Do gatunku dochodzi rasa: żywe psy skaczą pewniej niż ospałe na krótkich łapkach.
    fn niezdarnosc(&self) -> f32 {
        niezdara(self.g.id) / self.charakter().energia.clamp(0.7, 1.4)
    }
    /// Stoi na krawędzi: odbija się od razu albo najpierw się przygotowuje. Komu się spieszy, ten skacze zwyczajnie.
    pub(super) fn na_sasiednie(&mut self, id: isize, (skad, dokad): (P, P)) {
        let Some(r) = self.graw.okna.iter().find(|o| o.id == id).map(|o| o.r) else { return };
        let s = self.s;
        let dla_zabawy = matches!(self.stan, Stan::Idzie { po: Po::Nic, .. }) && !self.para;
        let daleki = dla_zabawy && (dokad.0 - skad.0).abs() > DALEKO * s;
        // Na okno tuż obok nie da się nie trafić.
        let pech = if dla_zabawy && (dokad.0 - skad.0).abs() > 100.0 * s && !self.postac().lata() { PECH * self.niezdarnosc() * if daleki { 1.4 } else { 1.0 } } else { 0.0 };
        let los = match fastrand::f32() {
            p if p >= pech => Los::Trafi,
            // Kto nie ma łapek do trzymania, od razu spada.
            _ if matches!(self.g.id, "pingwin" | "kurczak") || fastrand::f32() < 0.5 => Los::ZaKrotko,
            _ => Los::Brzeg(fastrand::bool()),
        };
        #[cfg(test)]
        let los = self.graw.los_na_probe.unwrap_or(los);
        let miejsce = self.graw.na.map_or(0.0, |n| if dokad.0 > skad.0 { skad.0 - n.1.x0 } else { n.1.x1 - skad.0 }) - 30.0 * s;
        let rozbieg = if miejsce > 90.0 * s && fastrand::f32() < 0.6 { miejsce.min(190.0 * s) } else { 0.0 };
        // Cofa się tylko po tym, co widać: część okna może zasłaniać inne.
        let kier = (dokad.0 - skad.0).signum();
        let widac = (1..=4).all(|i| self.podloga_od((skad.0 - kier * rozbieg * i as f32 / 4.0, skad.1), f32::MIN).1 == self.graw.na.map(|n| n.0));
        let rozbieg = if widac { rozbieg } else { 0.0 };
        let faza = if daleki { Faza::Ocenia } else { Faza::Przysiada };
        self.graw.sus = Some(Sus { id, r, bylo: (r.x0, r.y0), skad, dokad, daleki, los, faza, t: 0.0, rozbieg, v: (0.0, 0.0) });
        if daleki {
            self.o_skoku("skok_rozbieg", 0.6);
        } else if los == Los::Trafi {
            self.skocz();
        }
    }
    /// Przygotowuje się do skoku. `false`: nie skacze, bo okno obok zniknęło albo odjechało.
    pub(super) fn szykuje_sie(&mut self, c: &mut Cele) -> bool {
        let Some(mut q) = self.graw.sus.filter(|q| q.faza != Faza::Leci) else { return false };
        let (s, dt) = (self.s, self.graw.dt);
        // Rozpędzony już nie wyhamuje.
        if q.faza != Faza::Biegnie {
            let Some((skad, dokad)) = self.przerwa(q.id, if q.dokad.0 > q.skad.0 { f32::MAX } else { f32::MIN }) else {
                (self.graw.sus, self.uklad) = (None, Uklad::default());
                return false;
            };
            (q.skad, q.dokad) = (skad, dokad);
            q.r = self.graw.okna.iter().find(|o| o.id == q.id).map_or(q.r, |o| o.r);
            q.bylo = (q.r.x0, q.r.y0);
        }
        let kier = (q.dokad.0 - q.skad.0).signum();
        (self.v, self.kier) = ((0.0, 0.0), kier);
        q.t += dt;
        let mut u = Uklad::default();
        c.patrz = (0.9, if q.dokad.1 > q.skad.1 + 60.0 * s { 0.6 } else { 0.1 });
        let dalej = |q: &mut Sus, f: Faza| (q.faza, q.t) = (f, 0.0);
        match q.faza {
            Faza::Ocenia => {
                // Wychyla się, patrzy w dół, a potem na drugą stronę.
                u.obrot = 7.0 * kier * crate::ptak::gorka(q.t, 0.1, 0.8);
                if q.t < 0.55 {
                    c.patrz = (0.7, 1.0);
                }
                if q.t > 1.0 {
                    let f = if q.rozbieg > 0.0 { Faza::Cofa } else { Faza::Przysiada };
                    dalej(&mut q, f);
                }
            }
            Faza::Cofa => {
                let zostalo = q.rozbieg - (q.skad.0 - self.x) * kier;
                if zostalo > 1.0 {
                    let krok = (120.0 * s * dt).min(zostalo);
                    self.x -= krok * kier;
                    (c.ruch, c.chod, q.t) = (0.7, 1.0, 0.0);
                    self.przebieraj(-krok);
                } else {
                    // Na końcu mały zamach w tył.
                    let k = (q.t / 0.3).min(1.0);
                    (u.sy, u.sx, u.obrot) = (1.0 - 0.1 * k, 1.0 + 0.1 * k, -4.0 * kier * k);
                    if q.t > 0.4 {
                        dalej(&mut q, Faza::Biegnie);
                    }
                }
            }
            Faza::Biegnie => {
                let krok = (160.0 + 1500.0 * q.t).min(620.0) * s * dt;
                self.x += krok * kier;
                (c.ruch, c.chod) = (1.3, 2.0);
                self.przebieraj(krok);
                if (q.skad.0 - self.x) * kier <= 0.0 {
                    dalej(&mut q, Faza::Leci);
                }
            }
            Faza::Przysiada => {
                // Przed dalekim skokiem przyczaja się nisko i kręci zadkiem jak kot.
                let (ile, dl) = if q.daleki { (0.25, 1.0) } else { (0.16, 0.18) };
                let k = (q.t / dl / 0.45).min(1.0);
                let g = ile * k * (2.0 - k);
                (u.sy, u.sx) = (1.0 - g, 1.0 + g);
                if q.daleki && q.t > 0.4 {
                    u.dx = 2.6 * (q.t * 27.0).sin();
                }
                if q.t > dl {
                    dalej(&mut q, Faza::Leci);
                }
            }
            Faza::Leci => {}
        }
        (self.uklad, self.graw.sus) = (u, Some(q));
        if q.faza == Faza::Leci {
            self.skocz();
        }
        true
    }
    fn skocz(&mut self) {
        let Some(q) = &mut self.graw.sus else { return };
        q.faza = Faza::Leci;
        let (q, s, od) = (*q, self.s, (self.x, self.y));
        self.sluch.przy_okazji("skok");
        let na = self.graw.na.take();
        if q.los == Los::Trafi {
            // Przygotowany odbija się od razu, bez drugiego zamachu.
            self.graw.skok = Some((od, q.dokad, if q.daleki { maluje::ZAMACH } else { 0.0 }));
            return;
        }
        // Leci łukiem prosto w bok okna, trochę za nisko.
        let kier = (q.dokad.0 - q.skad.0).signum();
        let bok = if kier > 0.0 { q.r.x0 } else { q.r.x1 };
        let (cel, lapie) = match q.los {
            Los::Brzeg(wciaga) => ((bok - kier * ZWIS.0 * s, q.r.y0 + ZWIS.1 * s), Some((q.id, wciaga))),
            _ => ((bok - kier * 44.0 * s, q.r.y0 + 60.0 * s), None),
        };
        let t = 0.36 + 0.0009 * (cel.0 - od.0).abs() / s;
        let v = ((cel.0 - od.0) * OPOR / (1.0 - (-OPOR * t).exp()), (cel.1 - od.1) / t - 0.5 * G * s * t);
        let pod = q.r.y0.max(na.map_or(f32::MIN, |n| n.1.y0)) + LUZ * s + 1.0;
        (self.graw.sus, self.graw.po_skoku) = (None, Some("skok_zly"));
        self.graw.spadek = Some(Spadek { etap: Etap::Leci, t: 0.0, v, szczyt: self.y, pod, gapa: false, bok: Some(Bok { x: cel.0, kier, lapie }) });
    }
    /// Klatka udanego skoku na okno obok; `true` = wylądował.
    pub(super) fn leci_na_sasiednie(&mut self, od: P, na: P, t: f32) -> bool {
        let Some(q) = self.graw.sus else { return true };
        let (s, przed) = (self.s, (self.x, self.y));
        let d = odl(od, na);
        let dl = if q.daleki { (0.34 + 0.0011 * d / s).min(1.2) } else { (0.28 + 0.0011 * d / s).min(1.3) };
        let koniec = self.skok(od, na, t, dl);
        if q.daleki {
            let k = ((t - maluje::ZAMACH) / dl).clamp(0.0, 1.0);
            // Pod górną krawędzią ekranu leci bardziej płasko, żeby było go widać.
            let wolne = ((od.1.min(na.1) - self.ekran_przy(od).y0) / s - 150.0).max(0.0) * s;
            self.y -= (0.14 * d).min(wolne * 0.5) * 4.0 * k * (1.0 - k);
        }
        let dt = self.graw.dt.max(0.001);
        self.graw.sus = Some(Sus { v: ((self.x - przed.0) / dt, (self.y - przed.1) / dt), ..q });
        koniec
    }
    /// Doskoczył daleko: przysiada przy lądowaniu i jest z siebie dumny.
    pub(super) fn doskoczyl(&mut self) {
        let Some(q) = self.graw.sus.take().filter(|q| q.daleki) else { return };
        (self.graw.na, self.graw.stal, self.graw.po_skoku) = (Some((q.id, q.r)), true, Some("skok_udany"));
        self.pyl();
        self.sluch.przy_okazji("tup");
        self.graw.spadek = Some(Spadek { etap: Etap::Plask(0.24), t: 0.0, v: (0.0, 0.0), szczyt: self.y, pod: f32::MIN, gapa: false, bok: None });
    }
    /// Pilnuje okna, na które właśnie skacze: drobny ruch goni, a odsunięte albo zamknięte znaczy, że nie trafi.
    pub(super) fn pilnuj_okna(&mut self, sw: &mut dyn Swiat) {
        let Some(mut q) = self.graw.sus else { return };
        let teraz = sw.okno(q.id).filter(|o| !o.powiekszone).map(|o| o.r);
        // Na spisie okien opiera się reszta, a odświeża się on rzadziej.
        if let Some(i) = self.graw.okna.iter().position(|o| o.id == q.id) {
            match teraz {
                Some(r) => self.graw.okna[i].r = r,
                None => drop(self.graw.okna.remove(i)),
            }
        }
        if !matches!(q.faza, Faza::Biegnie | Faza::Leci) {
            return;
        }
        match teraz {
            Some(r) if odl((r.x0, r.y0), q.bylo) < ODSUNIETE * self.s => {
                let d = (r.x0 - q.r.x0, r.y0 - q.r.y0);
                (q.r, q.dokad) = (r, (q.dokad.0 + d.0, q.dokad.1 + d.1));
                if let Some(k) = &mut self.graw.skok {
                    k.1 = q.dokad;
                }
                self.graw.sus = Some(q);
            }
            // Jeszcze biegnie: skoczy w to miejsce, w którym okno było, i dopiero w locie zauważy, że go nie ma.
            _ if q.faza == Faza::Biegnie => {}
            _ if self.graw.skok.is_some() => {
                (self.graw.skok, self.graw.sus, self.graw.po_skoku) = (None, None, Some("skok_okno"));
                let v = if q.v.0.hypot(q.v.1) < 2500.0 { q.v } else { (0.0, 0.0) };
                self.graw.spadek = Some(Spadek { etap: Etap::Leci, t: 0.0, v, szczyt: self.y, pod: f32::MIN, gapa: false, bok: None });
            }
            _ => {}
        }
    }
    /// Doleciał do boku okna: łapie się krawędzi albo się od niej odbija.
    pub(super) fn w_bok_okna(&mut self, f: &mut Spadek) {
        let Some(b) = f.bok.filter(|b| (self.x - b.x) * b.kier >= 0.0) else { return };
        f.bok = None;
        let r = b.lapie.and_then(|(id, _)| self.graw.okna.iter().find(|o| o.id == id)).map(|o| o.r);
        if let (Some((id, wciaga)), Some(r)) = (b.lapie, r)
            && (self.y - r.y0 - ZWIS.1 * self.s).abs() < 60.0 * self.s
        {
            (f.etap, f.t) = (Etap::Dynda { id, kier: b.kier, wciaga }, 0.0);
            self.ugnij(id, 0.2);
            self.sluch.przy_okazji("tup");
            return;
        }
        self.x = b.x;
        f.v.0 *= -0.16;
        self.sluch.przy_okazji("tup");
    }
    /// Wisi na krawędzi. `false`: już nie wisi.
    pub(super) fn dynda(&mut self, f: &mut Spadek, (id, kier, wciaga): (isize, f32, bool), c: &mut Cele, sw: &mut dyn Swiat) -> bool {
        let (s, dt) = (self.s, self.graw.dt);
        let okno = sw.okno(id).filter(|o| !o.powiekszone).map(|o| o.r);
        let bok = okno.map(|r| if kier > 0.0 { r.x0 } else { r.x1 });
        let Some((r, bok)) = okno.zip(bok).filter(|(r, bok)| odl((*bok - kier * ZWIS.0 * s, r.y0 + ZWIS.1 * s), (self.x, self.y)) < 90.0 * s.max(0.5)) else {
            // Ktoś wyrwał mu okno z łapek.
            (f.etap, f.t, f.v, f.pod, self.graw.po_skoku) = (Etap::Leci, 0.0, (0.0, 0.0), self.y, Some("skok_okno"));
            self.uklad = Uklad::default();
            return true;
        };
        dojdz(&mut self.x, bok - kier * ZWIS.0 * s, 30.0, dt);
        dojdz(&mut self.y, r.y0 + ZWIS.1 * s, 30.0, dt);
        (self.kier, self.v) = (kier, (0.0, 0.0));
        // Druga łapka macha, zanim też się złapie; w połowie patrzy w dół i szybko z powrotem.
        let macha = f.t < 0.7;
        (c.slupek, c.wisi) = (1.0, 1.0);
        c.lapki = if macha { (0.4 + 0.4 * (f.t * 18.0).sin(), 1.0) } else { (0.0, 1.0) };
        c.chwyt = (if macha { 0.0 } else { ((f.t - 0.7) / 0.15).min(1.0) }, (172.0, 101.0));
        c.patrz = if (0.9..1.5).contains(&f.t) { (0.2, 1.0) } else { (0.5, -0.8) };
        c.pysk = 0.7;
        self.uklad = Uklad { obrot: 5.0 * (f.t * 5.0).sin() * (1.0 - 0.6 * f.t / DYNDA), ..Default::default() };
        if f.t - dt < 0.3 && f.t >= 0.3 {
            self.o_skoku("skok_brzeg", 0.75);
        }
        if f.t < DYNDA {
            return true;
        }
        self.uklad = Uklad::default();
        self.poza.chwyt.0 = 0.0;
        if wciaga && matches!(self.stan, Stan::Idzie { .. }) {
            let dokad = (bok + kier * 40.0 * s, r.y0);
            self.graw.po_skoku = None;
            self.graw.sus = Some(Sus { id, r, bylo: (r.x0, r.y0), skad: (self.x, self.y), dokad, daleki: false, los: Los::Trafi, faza: Faza::Leci, t: 0.0, rozbieg: 0.0, v: (0.0, 0.0) });
            self.graw.skok = Some(((self.x, self.y), dokad, 0.0));
            return false;
        }
        (f.etap, f.t, f.v, f.pod) = (Etap::Leci, 0.0, (-kier * 40.0 * s, 0.0), r.y0 + LUZ * s + 1.0);
        true
    }
    /// Pozbierał się po skoku i coś o nim mówi. `false`: nie było o czym.
    pub(super) fn po_skoku(&mut self) -> bool {
        let Some(co) = self.graw.po_skoku.take() else { return false };
        if !matches!(self.stan, Stan::Idzie { .. }) {
            return false;
        }
        match co {
            "skok_udany" => {
                if fastrand::f32() < 0.4 {
                    self.zacznij(Stan::Trik(Trik::Podskoki), 1.1);
                }
                self.o_skoku(co, 0.7);
            }
            "skok_okno" => {
                // Odwraca się do kursora, żeby było wiadomo, do kogo ma pretensje.
                self.kier = self.ku(self.kursor.0, self.kier);
                let zly = self.ust.emocje && self.usposobienie().zlosci_sie();
                if zly { self.zacznij(Stan::Zly, 2.4) } else { self.zacznij(Stan::Siedzi, 4.0) }
                self.o_skoku(co, 0.95);
            }
            _ => {
                self.zacznij(Stan::Siedzi, 3.5);
                self.zawstydz_po_cichu();
                self.o_skoku(co, 0.85);
            }
        }
        true
    }
    /// Spadł i już się pozbierał. `wysokosc` w jednostkach rysunku.
    pub(super) fn po_upadku(&mut self, wysokosc: f32, z_reki: bool) {
        if wysokosc < KLAP || !matches!(self.stan, Stan::Stoi | Stan::Siedzi | Stan::Idzie { .. }) {
            return;
        }
        if self.postac().lata() {
            // Sam z siebie ląduje co chwilę, więc chwali się tylko wtedy, gdy ktoś go upuścił.
            if z_reki {
                self.o_skoku("umiem_latac", 0.85);
            }
            return;
        }
        if wysokosc < BARDZO_WYSOKO {
            return self.o_skoku("upadek", if z_reki { 0.75 } else { 0.5 });
        }
        for x in [80.0, 120.0, 160.0] {
            self.znak(Znak::Gwiazdka, x, 50.0);
        }
        match self.usposobienie() {
            // Szedł po coś, więc tylko się otrzepuje i idzie dalej.
            _ if matches!(self.stan, Stan::Idzie { .. }) => {}
            Typ::Wesolek | Typ::Lobuz => self.zacznij(Stan::Trik(Trik::Podskoki), 1.1),
            Typ::Niesmialy | Typ::Dumny => self.zawstydz_po_cichu(),
            _ => self.zacznij(Stan::Siedzi, 3.5),
        }
        self.o_skoku("upadek_wysoko", 0.9);
    }
    /// Kto ma skrzydła, nie skacze na inne okno ani na inną wysokość, tylko tam leci.
    pub(in crate::silnik) fn trzeba_podfrunac(&self, cel: P) -> bool {
        self.ust.grawitacja && self.postac().lata() && {
            let (y, id) = self.podloga_od(cel, f32::MIN);
            (cel.1 - self.y).abs() > 30.0 * self.s || (y - self.y).abs() > 30.0 * self.s || id != self.graw.na.map(|n| n.0)
        }
    }
    /// Trzymany wysoko: strachliwy drży i zerka w dół, reszta podziwia widoki.
    pub(in crate::silnik) fn trzymany_wysoko(&mut self, c: &mut Cele, dt: f32) {
        if !self.ust.grawitacja || self.podloga_od((self.x, self.y), f32::MIN).0 - self.y < WYSOKO * self.s {
            self.graw.do_slowa = self.graw.do_slowa.max(0.9);
            return;
        }
        let ch = self.charakter();
        let smialy = self.postac().lata() || matches!(self.usposobienie(), Typ::Wesolek | Typ::Lobuz) && ch.plochliwy < 1.3;
        if smialy {
            (c.radosc, c.patrz) = (0.8, (0.6, 0.3));
        } else {
            let w_dol = self.t % 2.4 < 1.5;
            c.patrz = if w_dol { (0.2, 1.0) } else { (0.0, -0.3) };
            (c.pysk, c.smutek) = (if w_dol { 0.8 } else { 0.3 }, 0.5);
            self.uklad.dx = if self.usposobienie() == Typ::Niesmialy || ch.plochliwy >= 1.2 { 1.5 * (self.t * 43.0).sin() } else { 0.0 };
        }
        self.graw.do_slowa -= dt;
        if self.graw.do_slowa <= 0.0 {
            self.graw.do_slowa = los(9.0, 15.0);
            self.o_skoku("w_gorze", 0.9);
        }
    }
    /// Kto lata, na dalsze okno przefruwa. Skok to nie jest, ale też ma się czym pochwalić i na kogo narzekać.
    pub(super) fn krok_przelotu(&mut self, sw: &mut dyn Swiat) {
        let leci = match self.stan {
            Stan::Idzie { cel, po: Po::Nic, .. } if self.w_locie && self.ust.grawitacja => Some(cel),
            _ => None,
        };
        match (leci, self.graw.przelot) {
            (Some(cel), None) if self.t < 0.1 => {
                let okno = self.graw.okna.iter().find(|o| !o.powiekszone && (o.r.y0 - cel.1).abs() < 3.0 && (o.r.x0..o.r.x1).contains(&cel.0));
                if let Some(o) = okno.filter(|o| self.graw.na.is_none_or(|n| n.0 != o.id)) {
                    (self.graw.przelot, self.graw.dymek) = (Some((o.id, o.r)), 0);
                    self.o_skoku("skok_rozbieg", 0.3);
                }
            }
            (Some(_), Some((id, r))) => {
                if sw.okno(id).is_none_or(|o| odl((o.r.x0, o.r.y0), (r.x0, r.y0)) > ODSUNIETE * self.s) {
                    self.graw.przelot = None;
                    self.zacznij(Stan::Siedzi, 4.0);
                    self.o_skoku("skok_okno", 0.95);
                }
            }
            (None, Some((id, _))) => {
                self.graw.przelot = None;
                if self.stan != Stan::Trzymany && (self.graw.na.is_some_and(|n| n.0 == id) || self.podloga_od((self.x, self.y), f32::MIN).1 == Some(id)) {
                    self.o_skoku("skok_udany", 0.3);
                }
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod testy {
    use super::super::testy::*;
    use super::*;

    /// Stoi na oknie 600–1100, a obok, za szeroką przerwą, jest okno 1300–1750.
    fn przed_skokiem(gatunek: &str, los: Los) -> (Silnik, Biurko) {
        let (mut z, mut b) = na_oknie(gatunek);
        b.okna.push(okno(2, 1300.0, 560.0, 1750.0));
        przez(&mut z, &mut b, 0.4);
        (z.graw.los_na_probe, z.ust.gadanie_min) = (Some(los), 5);
        z.zacznij(Stan::Idzie { cel: (1550.0, 560.0), bieg: false, po: Po::Nic }, 20.0);
        (z, b)
    }
    /// Ptak z grawitacją: na sąsiednie okno i na wyższe leci, nigdy nie skacze.
    #[test]
    fn ptaki_lataja_miedzy_oknami() {
        for g in ["kaczka", "papuga", "sowa", "smok"] {
            for y in [500.0, 560.0, 300.0] {
                let (mut z, mut b) = na_oknie(g);
                b.okna.push(okno(2, 1200.0, y, 1700.0));
                przez(&mut z, &mut b, 0.4);
                z.x = 1080.0;
                z.zacznij(Stan::Idzie { cel: (1240.0, y), bieg: false, po: Po::Nic }, 20.0);
                let mut lecial = false;
                for _ in 0..60 * 15 {
                    krok(&mut z, &mut b, (100.0, 100.0), false);
                    assert!(z.graw.skok.is_none() && z.graw.sus.is_none(), "{g}: skacze");
                    lecial |= z.w_locie;
                    if !matches!(z.stan, Stan::Idzie { .. }) { break; }
                }
                przez(&mut z, &mut b, 1.0);
                assert!(lecial && (z.y - y).abs() < 2.0 && z.x > 1150.0, "{g} {y}: {lecial} {:?}", (z.x, z.y));
            }
        }
    }
    /// Przypomnienie nie ginie, gdy ktoś podniesie zwierzaka i ten zacznie się bać wysokości.
    #[test]
    fn podniesiony_nie_gubi_przypomnienia() {
        let jest = |z: &Silnik| z.dymek.as_ref().is_some_and(|d| d.tekst.contains("LEKI")) || z.kolejka.iter().any(|k| k.0.contains("LEKI"));
        for n in 0..12 {
            let (mut z, mut b) = na_oknie("pies");
            fastrand::seed(n);
            b.okna.clear();
            przez(&mut z, &mut b, 3.0);
            (z.ust.gadanie_min, z.dymek) = (5, None);
            z.kolejka.clear();
            z.przypomnij("LEKI trzeba wziąć teraz, bo inaczej będzie za późno".into());
            (0..30).for_each(|_| krok(&mut z, &mut b, (800.0, 900.0), false));
            assert!(jest(&z));
            z.chwyc();
            (0..150).for_each(|_| krok(&mut z, &mut b, (700.0, 200.0), true));
            assert!(jest(&z), "ziarno {n}");
        }
    }
    /// Pogłaskany, uśpiony albo kliknięty, gdy wisi na krawędzi: nie zostaje w powietrzu.
    #[test]
    fn wiszacy_po_kliknieciu_spada() {
        for co in 0..4 {
            let (mut z, mut b) = przed_skokiem("pies", Los::Brzeg(true));
            for _ in 0..60 * 20 {
                krok(&mut z, &mut b, (100.0, 100.0), false);
                if matches!(&z.graw.spadek, Some(Spadek { etap: Etap::Dynda { .. }, t, .. }) if *t > 1.0) { break; }
            }
            assert!(z.spada());
            match co { 0 => z.poglaszcz(), 1 => z.spij(), 2 => z.poczekaj(), _ => z.odruch() }
            let (mut wisi, mut naj) = (0, 0);
            for _ in 0..60 * 30 {
                let y = z.y;
                krok(&mut z, &mut b, (100.0, 100.0), false);
                let w_powietrzu = z.podloga_od((z.x, z.y), f32::MIN).0 - z.y > 12.0;
                wisi = if w_powietrzu && z.y == y && !z.spada() { wisi + 1 } else { 0 };
                naj = naj.max(wisi);
            }
            assert!(naj < 30, "{co}: wisi {naj} klatek, {:?}", z.stan);
        }
    }
    /// Okno znika w trakcie rozbiegu: spada na ziemię i z niej nie skacze jak z procy.
    #[test]
    fn okno_znika_w_rozbiegu() {
        let mut rozbiegow = 0;
        for n in 0..12 {
            let (mut z, mut b) = przed_skokiem("pies", Los::Trafi);
            fastrand::seed(n);
            for _ in 0..60 * 20 {
                krok(&mut z, &mut b, (100.0, 100.0), false);
                if z.graw.sus.is_some_and(|q| q.faza == Faza::Biegnie) || z.graw.na.is_some_and(|n| n.0 == 2) { break; }
            }
            // Czasem skacze z przysiadu, bez rozbiegu.
            if z.graw.sus.is_none() { continue; }
            rozbiegow += 1;
            b.minimalizuj(1);
            let mut ziemia = false;
            for _ in 0..60 * 8 {
                let p = (z.x, z.y);
                krok(&mut z, &mut b, (100.0, 100.0), false);
                ziemia |= (z.y - DOL).abs() < 1.0;
                assert!(!ziemia || odl(p, (z.x, z.y)) < 45.0, "ziarno {n}");
            }
            assert!(ziemia, "ziarno {n}: {:?}", (z.x, z.y));
        }
        assert!(rozbiegow > 1, "tylko {rozbiegow}");
    }
    /// Aż wyląduje i coś zrobi; zwraca, czy wisiał na krawędzi.
    fn do_konca(z: &mut Silnik, b: &mut Biurko, mut co: impl FnMut(&mut Silnik, &mut Biurko)) -> bool {
        let (mut wisial, mut skoczyl) = (false, false);
        for _ in 0..60 * 26 {
            let (x, y) = (z.x, z.y);
            krok(z, b, (100.0, 100.0), false);
            co(z, b);
            assert!(odl((x, y), (z.x, z.y)) < 45.0, "przeskok obrazu: {:?} -> {:?}", (x, y), (z.x, z.y));
            wisial |= matches!(&z.graw.spadek, Some(Spadek { etap: Etap::Dynda { .. }, .. }));
            skoczyl |= z.graw.skok.is_some() || z.spada();
            if skoczyl && z.graw.skok.is_none() && !z.spada() && z.graw.po_skoku.is_none() && z.graw.sus.is_none() && z.graw.ugiecie.is_none() {
                break;
            }
        }
        assert!(skoczyl);
        wisial
    }
    #[test]
    fn daleki_skok_kazdego_gatunku_konczy_sie_jak_trzeba() {
        for (n, g) in gatunki::gotowe().enumerate() {
            fastrand::seed(n as u64);
            for (los, dol, wisi) in [(Los::Trafi, false, false), (Los::ZaKrotko, true, false), (Los::Brzeg(false), true, true), (Los::Brzeg(true), false, true)] {
                let (mut z, mut b) = przed_skokiem(g.id, los);
                if z.w_locie {
                    continue;
                }
                assert_eq!(do_konca(&mut z, &mut b, |_, _| ()), wisi, "{} {los:?}", g.id);
                let y = if dol { DOL } else { 560.0 };
                assert!((z.y - y).abs() < 1.0, "{} {los:?}: {:?}", g.id, (z.x, z.y));
            }
        }
    }
    #[test]
    fn odsuniete_i_zamkniete_okno_to_nasza_wina() {
        for (n, zamyka) in [(0, false), (1, true), (2, false), (3, true)] {
            fastrand::seed(n);
            let (mut z, mut b) = przed_skokiem("pies", Los::Trafi);
            let mut wina = false;
            do_konca(&mut z, &mut b, |z, b| {
                if z.graw.skok.is_some() {
                    if zamyka {
                        b.minimalizuj(2);
                    } else {
                        // Po kawałku, tak jak przeciąga człowiek.
                        let x = b.okna[1].r.x0 + 20.0;
                        b.ustaw_okno(2, x, 760.0);
                    }
                }
                wina |= z.graw.po_skoku == Some("skok_okno");
            });
            assert!(wina && z.graw.na.is_none_or(|n| n.0 != 2) && matches!(z.stan, Stan::Siedzi | Stan::Zly), "{n}: {:?}", z.stan);
        }
        // Wyrwane z łapek, gdy na nim wisi.
        let (mut z, mut b) = przed_skokiem("pies", Los::Brzeg(true));
        assert!(do_konca(&mut z, &mut b, |z, b| {
            if matches!(&z.graw.spadek, Some(Spadek { etap: Etap::Dynda { .. }, t, .. }) if *t > 1.0) {
                b.minimalizuj(2);
            }
        }));
        assert!((z.y - DOL).abs() < 1.0);
    }
    /// Okno odjeżdża, zanim skoczy: nie skacze w pustkę i nie zostaje w połowie przygotowań.
    #[test]
    fn rezygnuje_gdy_okno_odjedzie_przed_skokiem() {
        let (mut z, mut b) = przed_skokiem("pies", Los::Trafi);
        while z.graw.sus.is_none() {
            krok(&mut z, &mut b, (100.0, 100.0), false);
        }
        b.ustaw_okno(2, 1700.0, 900.0);
        krok(&mut z, &mut b, (100.0, 100.0), false);
        assert!(z.graw.sus.is_none() && z.graw.skok.is_none());
    }
    #[test]
    fn mowi_o_skoku_ale_nie_w_ciszy() {
        for cisza in [false, true] {
            let mut slowa = 0;
            for n in 0..12 {
                fastrand::seed(n);
                let (mut z, mut b) = przed_skokiem("pies", Los::Brzeg(false));
                (z.ust.cisza, z.dymek) = (cisza, None);
                do_konca(&mut z, &mut b, |z, _| slowa += (z.graw.dymek != 0) as u32);
            }
            assert_eq!(slowa == 0, cisza);
        }
    }
    #[test]
    fn trzymany_wysoko_boi_sie_i_o_tym_mowi() {
        let (mut z, mut b) = na_oknie("krolik");
        (z.ust.gadanie_min, b.okna) = (5, vec![]);
        z.chwyc();
        let pierwszy = z.nr_dymka;
        for _ in 0..60 * 6 {
            krok(&mut z, &mut b, (700.0, 200.0), true);
        }
        assert!(z.graw.dymek > pierwszy || z.graw.do_slowa > 2.0);
        assert!(z.poza.smutek > 0.2);
    }
    #[test]
    fn kazdy_gatunek_i_charakter_ma_swoje_kwestie() {
        for g in gatunki::gotowe() {
            for (s, ile) in [("skok_rozbieg", 6), ("skok_udany", 6), ("skok_zly", 8), ("skok_okno", 6), ("skok_brzeg", 5), ("w_gorze", 8)] {
                if g.postac.lata() && matches!(s, "skok_zly" | "skok_brzeg") {
                    continue;
                }
                assert!(teksty::sekcja(g.kwestie, s).len() >= ile, "{} {s}", g.id);
                assert!(teksty::sekcja(teksty::USPOSOBIENIA, &format!("gbur/{s}")).len() >= 8, "{s}");
            }
        }
    }
}

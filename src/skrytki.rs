//! W chowanego za ikoną pulpitu: zwierzak skacze w głąb ekranu, maleje i siedzi za prawdziwą ikoną, a wystaje mu ucho albo ogon.
//! Moduł jest częścią silnika. Ikon nigdy nie rusza, a zmniejszony jest tylko obrazek, więc po każdym przerwaniu rozmiar wraca sam.
use super::{zabawy::{Gra, Koniec, plynnie}, *};

#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum Etap {
    /// Przysiad przed skokiem.
    Zamach,
    Leci,
    /// Spada za ikonę, spłaszcza się i nurkuje.
    Laduje,
    Siedzi,
    Wraca(Koniec),
}
pub(super) struct ZaIkona {
    ikona: Skrytka,
    pelna: Prostokat,
    /// W którą stronę wystaje: (0, -1) w górę, (1, 0) w prawo.
    strona: P,
    /// Piksele na jednostkę rysunku, gdy siedzi za ikoną.
    mala: f32,
    /// Gdzie stoją łapki, gdy nic nie wystaje, gdy coś wystaje i gdy zerka; `kier` to przód zwierzaka, `pochyl` jego przechył.
    nora: P,
    wystaje: P,
    zerka: P,
    kier: f32,
    pochyl: f32,
    /// Krańce tego, co wystaje: po nich widać, czy nic go nie zasłania.
    krance: Vec<P>,
    pub(super) etap: Etap,
    t: f32,
    razem: f32,
    /// Skąd skoczył (tam też wróci), czubek łuku i skąd leci z powrotem.
    pub(super) skad: P,
    szczyt: P,
    od: P,
    /// Ile lotu za nim: 0 = duży, przed oknami, 1 = mały, za ikoną.
    lot: f32,
    okna: Vec<Prostokat>,
    /// Ile sekund nic go nie zasłania; zero, gdy leży na nim okno.
    odkryty: f32,
    wyglada: bool,
    zmiana: f32,
    podpowiedzial: bool,
    pyta: f32,
}
/// W tym miejscu lotu jest najwyżej i przechodzi za okna.
const SZCZYT: f32 = 0.45;

/// Prostokąt, w którym ikona ma jakieś piksele.
fn pelna(q: &Skrytka) -> Prostokat {
    let bok = (q.r.x1 - q.r.x0) as usize;
    let mut r = Prostokat { x0: q.r.x1, y0: q.r.y1, x1: q.r.x0, y1: q.r.y0 };
    for (i, _) in q.maska.iter().enumerate().filter(|(_, a)| **a > 128) {
        let (x, y) = (q.r.x0 + (i % bok) as f32, q.r.y0 + (i / bok) as f32);
        r = Prostokat { x0: r.x0.min(x), y0: r.y0.min(y), x1: r.x1.max(x + 1.0), y1: r.y1.max(y + 1.0) };
    }
    r
}
/// Ile ikony jest w tym pikselu ekranu, 0..1.
fn ikona_w(q: &Skrytka, x: i32, y: i32) -> f32 {
    let bok = (q.r.x1 - q.r.x0) as i32;
    let (x, y) = (x - q.r.x0 as i32, y - q.r.y0 as i32);
    if (0..bok).contains(&x) && (0..bok).contains(&y) { q.maska[(y * bok + x) as usize] as f32 / 255.0 } else { 0.0 }
}
/// O tyle zwierzak zachodzi za krawędź ikony, bo ta bywa zaokrąglona albo wycięta.
fn luz(pelna: &Prostokat) -> f32 {
    (0.2 * (pelna.x1 - pelna.x0)).round()
}
/// Zza ikony wystaje tylko z jednej strony; to, co z tułowia sięgałoby dalej z innej, nie jest rysowane.
fn w_strefie(pelna: &Prostokat, strona: P, x: i32, y: i32) -> bool {
    let (x, y, luz) = (x as f32, y as f32, luz(pelna));
    // Poza szerokością ikony równo z jej krawędzią: machnięty ogon nie zostawia obok strzępków.
    let zaklad = |v: f32, od: f32, do_: f32| if (od..do_).contains(&v) { luz } else { 0.0 };
    if strona.1 < 0.0 {
        return y < pelna.y0 + zaklad(x, pelna.x0, pelna.x1);
    }
    let luz = zaklad(y, pelna.y0, pelna.y1);
    if strona.0 < 0.0 { x < pelna.x0 + luz } else { x >= pelna.x1 - luz }
}
/// Lewy górny róg klatki na ekranie, dokładnie tam, gdzie stawia ją okienko.
fn rog((x, y): P, s: f32) -> (i32, i32) {
    ((x - (OS + MARG[0]) * s).round() as i32, (y - (ZIEMIA + MARG[1]) * s).round() as i32)
}

impl Silnik {
    fn za_ikona(&self) -> Option<&ZaIkona> {
        if let Some(Gra::ZaIkona(g)) = &self.zabawy.gra { Some(g) } else { None }
    }
    /// Kryjówka za którąś z ikon: taka, żeby wystawał kawałek, a nie pół zwierzaka.
    pub(super) fn skrytka(&self, ikony: Vec<Skrytka>) -> Option<ZaIkona> {
        // Zamknięty w narysowanym kółku nigdzie nie skoczy.
        if self.przeszkody.pulapka.is_some() {
            return None;
        }
        // Przymiarka trwa po kilkanaście milisekund, więc po trzech nieudanych daje spokój.
        // Za ikoną pod własnym domkiem nikt by go nie zobaczył.
        let bok = OS * 1.6 * self.s;
        let pod_domkiem = |q: &Skrytka| self.ma_domek() && q.r.x1 > self.domek.0 - bok && q.r.x0 < self.domek.0 + bok && q.r.y1 > self.domek.1 - 2.0 * bok && q.r.y0 < self.domek.1;
        ikony.into_iter().filter(|q| !q.maska.is_empty() && !pod_domkiem(q)).take(3).find_map(|q| self.przymierz(q))
    }
    fn przymierz(&self, ikona: Skrytka) -> Option<ZaIkona> {
        let (r, pelna) = (ikona.r, pelna(&ikona));
        let bok = r.x1 - r.x0;
        // Odłączony monitor albo sam skrawek obrazka to żadna kryjówka.
        if !self.ekrany.iter().any(|e| e.zawiera((r.x0, r.y0)) && e.zawiera((r.x1, r.y1))) || (pelna.x1 - pelna.x0).min(pelna.y1 - pelna.y0) < bok * 0.5 {
            return None;
        }
        let na_ekranie = |x: i32, y: i32| y < r.y1 as i32 && self.ekrany.iter().any(|e| e.zawiera((x as f32, y as f32)));
        let czubek = self.czubek();
        let mut dobre = vec![];
        for wielkosc in [1.35, 1.2, 1.1, 1.0, 0.9, 0.8] {
            let mala = (bok * wielkosc / czubek).min(self.s);
            for (kier, pochyl) in [(1.0, 0.0), (-1.0, 0.0), (1.0, -14.0), (-1.0, 14.0), (1.0, 14.0), (-1.0, -14.0)] {
                let u = Uklad { sx: kier, obrot: pochyl * kier, ..Default::default() };
                let pm = obraz_z(mala, MARG, |p| p.grupa(|p| {
                    u.zastosuj(p);
                    rysuj(p, self.postac(), &Poza { stroj: self.ust.stroj, ..Default::default() });
                }));
                let w = pm.width() as usize;
                let cialo: Vec<(i32, i32)> = pm.pixels().iter().enumerate().filter(|(_, q)| q.alpha() > 128).map(|(i, _)| ((i % w) as i32, (i / w) as i32)).collect();
                for strona in [(0.0, -1.0), (-1.0, 0.0), (1.0, 0.0)] {
                    // Przechyla się tylko na zewnątrz.
                    if strona.0 * pochyl < 0.0 {
                        continue;
                    }
                    // Jak daleko na zewnątrz jest piksel i gdzie leży wzdłuż krawędzi ikony.
                    let na_zewnatrz = |q: &(i32, i32)| if strona.1 < 0.0 { -q.1 } else { q.0 * strona.0 as i32 };
                    let wzdluz = |q: &(i32, i32)| if strona.1 < 0.0 { q.0 } else { q.1 };
                    let (k0, k1) = if strona.1 < 0.0 { (pelna.x0, pelna.x1) } else { (pelna.y0, pelna.y1) };
                    let Some(kraj) = cialo.iter().map(na_zewnatrz).max() else { continue };
                    let luz = luz(&pelna) as usize;
                    // Dla każdej głębokości: ile pikseli leży bliżej kraju i jak szeroki jest tam zwierzak.
                    let mut profil = vec![(0, i32::MAX, i32::MIN); bok as usize * 3];
                    for q in &cialo {
                        if let Some(p) = profil.get_mut((kraj - na_zewnatrz(q)) as usize) {
                            *p = (p.0 + 1, p.1.min(wzdluz(q)), p.2.max(wzdluz(q)));
                        }
                    }
                    let mut razem = 0;
                    for p in &mut profil {
                        razem += std::mem::replace(&mut p.0, razem);
                    }
                    let ile = |h: usize| profil[h].0 as f32 / cialo.len() as f32;
                    let wystajace = |h: usize, lg: (i32, i32)| cialo.iter().filter(move |q| kraj - na_zewnatrz(q) < h as i32).map(move |q| (q.0 + lg.0, q.1 + lg.1));
                    // Róg klatki, przy którym wystaje dokładnie `h` pikseli, a ikona zakrywa całe przecięcie.
                    let wysun = |h: usize| {
                        let (a, b) = profil[h..h + luz].iter().fold((i32::MAX, i32::MIN), |(a, b), p| (a.min(p.1), b.max(p.2)));
                        if a > b || (b - a + 1) as f32 > k1 - k0 - 2.0 {
                            return None;
                        }
                        let (wzdluz, h) = (((k0 + k1 - (a + b + 1) as f32) / 2.0).round() as i32, h as i32);
                        Some(if strona.1 < 0.0 { (wzdluz, pelna.y0 as i32 + kraj - h) } else if strona.0 < 0.0 { (pelna.x0 as i32 + kraj - h, wzdluz) } else { (pelna.x1 as i32 - 1 - kraj + h, wzdluz) })
                    };
                    let miejsce = |lg: (i32, i32)| (lg.0 as f32 + (OS + MARG[0]) * mala, lg.1 as f32 + (ZIEMIA + MARG[1]) * mala);
                    let pasuje = |od: f32, dol: f32| (1..(bok * 1.2) as usize).rev().filter(|h| (od..dol).contains(&ile(*h))).find_map(|h| Some((h, wysun(h)?)).filter(|(h, lg)| wystajace(*h, *lg).all(|q| na_ekranie(q.0, q.1))));
                    let Some((h, lg)) = pasuje(0.15, 0.28) else { continue };
                    let zerka = pasuje(0.28, 0.42).map_or(lg, |z| z.1);
                    let v: Vec<_> = wystajace(h, lg).collect();
                    let kraniec = |f: fn(&(i32, i32)) -> i32| v.iter().min_by_key(|q| f(q)).map(|q| (q.0 as f32, q.1 as f32));
                    let srodek = ((pelna.x0 + pelna.x1) / 2.0, (pelna.y0 + pelna.y1) / 2.0);
                    let krance: Vec<P> = [kraniec(|q| q.0), kraniec(|q| -q.0), kraniec(|q| q.1), kraniec(|q| -q.1), Some(srodek)].into_iter().flatten().collect();
                    let m = miejsce(lg);
                    let nora = (m.0 - strona.0 * (h + 2) as f32, m.1 - strona.1 * (h + 2) as f32);
                    dobre.push((mala, strona, nora, m, miejsce(zerka), kier, pochyl, krance));
                }
            }
            if !dobre.is_empty() {
                break;
            }
        }
        let (mala, strona, nora, wystaje, zerka, kier, pochyl, krance) = fastrand::choice(dobre)?;
        let skad = (self.x, self.y);
        Some(ZaIkona {
            ikona, pelna, strona, mala, nora, wystaje, zerka, kier, pochyl, krance, skad,
            etap: Etap::Zamach, t: 0.0, razem: 0.0, szczyt: skad, od: skad, lot: 0.0, okna: vec![], odkryty: 0.0, wyglada: false, zmiana: 0.0, podpowiedzial: false, pyta: 3.0,
        })
    }

    // ---------- Co widać ----------
    /// O ile zwierzak jest teraz mniejszy niż zwykle.
    pub fn glebia(&self) -> f32 {
        self.za_ikona().map_or(1.0, |g| (g.mala / self.s).min(1.0).powf(plynnie(g.lot, 0.0, 1.0)))
    }
    /// Zero, gdy ikonę, za którą siedzi, zasłania jakieś okno.
    pub fn krycie(&self) -> f32 {
        self.za_ikona().filter(|g| g.etap == Etap::Siedzi).map_or(1.0, |g| plynnie(g.odkryty, 0.2, 0.36))
    }
    /// Jest już w głębi ekranu, więc kliknięcia mają trafiać w to, co naprawdę leży na pulpicie.
    pub fn w_glebi(&self) -> bool {
        self.za_ikona().is_some_and(|g| g.lot > SZCZYT)
    }
    /// Zza ikony odzywa się gdzieś z dołu ekranu, żeby dymek nie zdradził miejsca.
    pub fn glos_z_glebi(&self) -> Option<P> {
        // Znaleziony mówi już od siebie.
        let wraca = self.za_ikona().is_some_and(|g| matches!(g.etap, Etap::Wraca(_)));
        (self.w_glebi() && !wraca).then(|| {
            let e = self.ekran_przy((self.x, self.y));
            ((e.x0 + e.x1) / 2.0, e.y1 - 8.0)
        })
    }
    /// Gdzie będzie stał, gdy zabawa się skończy.
    pub fn miejsce(&self) -> P {
        self.za_ikona().map_or((self.x, self.y), |g| g.skad)
    }
    pub(super) fn tempo_skrytki(&self) -> Option<f32> {
        self.za_ikona().filter(|g| g.etap == Etap::Siedzi).map(|g| if g.odkryty > 0.0 { 0.033 } else { 0.1 })
    }
    /// Wraca na ekran od razu: gra na cały ekran, schowanie, inny układ monitorów.
    pub(super) fn zza_ikony(&mut self) {
        if self.za_ikona().is_some() {
            self.zacznij(Stan::Siedzi, 3.0);
        }
    }
    /// Ściera to, co jest za ikoną i za oknami, a pod ikoną wszystko, bo tam jest jej podpis.
    pub(super) fn za_ikone(&self, g: &ZaIkona, k: &mut Pixmap, s: f32) {
        // Przez chwilę na szczycie łuku znika stopniowo, bo właśnie przechodzi na drugą stronę.
        let sila = plynnie(g.lot, SZCZYT, SZCZYT + 0.08);
        if sila == 0.0 {
            return;
        }
        let ((x0, y0), w) = (rog((self.x, self.y), s), k.width() as i32);
        let siedzi = g.etap == Etap::Siedzi;
        // Wychodząc, pokazuje się cały, ale nie w jednej klatce.
        let reszta = match g.etap {
            Etap::Siedzi => 1.0,
            Etap::Wraca(_) => 1.0 - plynnie(g.t, 0.0, 0.12),
            _ => 0.0,
        };
        // Kwadrat, bo na wygładzonej krawędzi ikony tło już raz prześwituje i zostałaby jasna kreska.
        for (i, q) in k.pixels_mut().iter_mut().enumerate().filter(|(_, q)| q.alpha() > 0) {
            let (x, y) = (x0 + i as i32 % w, y0 + i as i32 / w);
            let p = (x as f32, y as f32);
            let za = if p.1 >= g.ikona.r.y1 || !siedzi && g.okna.iter().any(|o| o.zawiera(p)) { 1.0 } else { ikona_w(&g.ikona, x, y).powi(2) };
            let za: f32 = if reszta > za && !w_strefie(&g.pelna, g.strona, x, y) { reszta } else { za };
            if za > 0.0 {
                let z = 1.0 - za * sila;
                let f = |v: u8| (v as f32 * z) as u8;
                *q = tiny_skia::PremultipliedColorU8::from_rgba(f(q.red()), f(q.green()), f(q.blue()), f(q.alpha())).unwrap_or(tiny_skia::PremultipliedColorU8::TRANSPARENT);
            }
        }
    }

    // ---------- Przebieg ----------
    /// Najwyższy punkt skoku: nad wszystkimi oknami, które stoją mu na drodze.
    fn nad_oknami(&self, a: P, b: P, okna: &[Prostokat]) -> P {
        let (s, mut x) = (self.s, lerp(a.0, b.0, SZCZYT));
        // Okno, które zasłania ikonę, przeskakuje górą, a nie bokiem.
        if let Some(o) = okna.iter().find(|o| o.zawiera((b.0, b.1 - 1.0))) {
            let zapas = (60.0 * s).min((o.x1 - o.x0) / 2.0);
            x = x.clamp(o.x0 + zapas, o.x1 - zapas);
        }
        let e = self.ekran_przy((x, a.1.min(b.1)));
        let y = (a.1.min(b.1) - 70.0 * s).max(e.y0 + 110.0 * s);
        (x, okna.iter().filter(|o| o.x0 < x + 80.0 * s && o.x1 > x - 80.0 * s && o.y1 > y - 160.0 * s).fold(y, |y, o| y.min(o.y0)))
    }
    /// Miejsce na łuku; `lot` od 0 (duży, z przodu) do 1 (mały, w głębi).
    fn na_luku(g: &ZaIkona) -> P {
        // W bok leci łagodnie także przez szczyt: dwie parabole o wspólnej prędkości, bez zawracania.
        let (a, b) = ((g.szczyt.0 - g.skad.0) / SZCZYT, (g.od.0 - g.szczyt.0) / (1.0 - SZCZYT));
        let v = if a * b <= 0.0 { 0.0 } else { (2.0 * a.abs().min(b.abs())).min((a.abs() + b.abs()) / 2.0) * a.signum() };
        let (t, odcinek, srednia, koniec) = if g.lot < SZCZYT { (g.lot - SZCZYT, SZCZYT, a, g.skad.1) } else { (g.lot - SZCZYT, 1.0 - SZCZYT, b, g.od.1) };
        let k = t.abs() / odcinek;
        (g.szczyt.0 + t * (v + (srednia - v) * k), lerp(g.szczyt.1, koniec, 1.0 - (k * PI / 2.0).cos()))
    }
    fn wraca(&mut self, g: &mut ZaIkona, jak: Koniec, sw: &mut dyn Swiat) {
        if jak == Koniec::Znaleziony {
            // Ląduje obok swojej kryjówki, prosto przed znalazcą.
            g.skad = self.w_ekranie((g.wystaje.0, g.ikona.r.y1 + 170.0 * self.s));
            self.dymek = None;
            self.kolejka.retain(|k| k.1);
            self.rzeknij("chowany_znaleziony");
            self.zaprzyjaznij(4);
            self.sluch.uslysz();
        } else {
            g.skad = self.w_ekranie(g.skad);
        }
        g.okna = sw.okna().into_iter().map(|o| o.r).collect();
        g.od = (self.x, self.y);
        g.szczyt = self.nad_oknami(g.skad, g.od, &g.okna);
        (g.etap, g.t) = (Etap::Wraca(jak), 0.0);
    }

    pub(super) fn krok_za_ikona(&mut self, g: &mut ZaIkona, dt: f32, sw: &mut dyn Swiat, c: &mut Cele) {
        let r = g.ikona.r;
        g.t += dt;
        self.v = (0.0, 0.0);
        c.patrz = (0.4, -0.2);
        c.radosc = 1.0;
        // Lot trwa tym dłużej, im dalej ma do ikony.
        let czas = (odl(g.skad, g.od) / 2300.0).clamp(0.75, 1.25);
        match g.etap {
            Etap::Zamach => {
                (g.skad, g.od) = ((self.x, self.y), ((g.pelna.x0 + g.pelna.x1) / 2.0, r.y1));
                if g.t <= dt {
                    self.kier = if g.od.0 < self.x { -1.0 } else { 1.0 };
                }
                self.uklad.sy = 1.0 - 0.2 * plynnie(g.t, 0.0, 0.2);
                self.uklad.sx = 1.0 + 0.08 * plynnie(g.t, 0.0, 0.2);
                if g.t > 0.26 {
                    self.uklad = Uklad::default();
                    g.okna = sw.okna().into_iter().map(|o| o.r).collect();
                    g.szczyt = self.nad_oknami(g.skad, g.od, &g.okna);
                    self.sluch.przy_okazji("skok");
                    (g.etap, g.t) = (Etap::Leci, 0.0);
                }
            }
            Etap::Leci | Etap::Wraca(_) => {
                let k = (g.t / czas).min(1.0);
                let tam = g.etap == Etap::Leci;
                g.lot = if tam { k } else { 1.0 - k };
                (self.x, self.y) = Self::na_luku(g);
                let luk = (k * PI).sin();
                self.uklad = Uklad { sy: 1.0 + 0.12 * luk, sx: 1.0 - 0.06 * luk, obrot: if tam { 9.0 * self.kier * luk } else { g.pochyl * (1.0 - 4.0 * k).max(0.0) }, ..Default::default() };
                c.leci = (self.postac().lata() && k < 0.8) as u8 as f32;
                if g.lot > SZCZYT && tam {
                    // Dymek leciałby za nim i pokazał, za którą ikoną siedzi.
                    self.dymek.take_if(|d| !d.wazny && !d.czeka());
                }
                if k >= 1.0 {
                    self.uklad = Uklad::default();
                    if let Etap::Wraca(jak) = g.etap {
                        self.koniec_chowanego(jak);
                    } else {
                        (g.etap, g.t) = (Etap::Laduje, 0.0);
                    }
                }
            }
            Etap::Laduje => {
                self.uklad.sy = 1.0 - 0.24 * plynnie(g.t, 0.0, 0.07) * (1.0 - plynnie(g.t, 0.1, 0.22));
                self.y = lerp(r.y1, r.y1 + (r.y1 - r.y0) * 2.2, plynnie(g.t, 0.2, 0.42));
                if g.t > 0.45 {
                    self.uklad = Uklad::default();
                    (self.x, self.y) = g.nora;
                    // Obraca się i przechyla, gdy go nie widać.
                    (self.kier, self.przod) = (g.kier, g.kier);
                    (g.etap, g.t, g.zmiana) = (Etap::Siedzi, 0.0, los(4.0, 7.0));
                }
            }
            Etap::Siedzi => {
                g.razem += dt;
                g.zmiana -= dt;
                g.pyta -= dt;
                let zaslania: Vec<_> = g.krance.iter().filter_map(|p| sw.widac_pulpit(*p)).collect();
                if zaslania.contains(&false) {
                    g.odkryty = 0.0;
                } else if g.odkryty > 0.0 || !zaslania.is_empty() {
                    g.odkryty += dt;
                }
                if g.zmiana <= 0.0 {
                    g.wyglada = !g.wyglada;
                    g.zmiana = if g.wyglada { los(1.4, 2.4) } else { los(3.0, 7.0) };
                }
                // Przez pierwszą chwilę siedzi cicho, a potem powoli wystawia uszy albo ogon.
                let cel = if g.t < 0.7 { g.nora } else if g.wyglada { g.zerka } else { g.wystaje };
                dojdz(&mut self.x, cel.0, 7.0, dt);
                dojdz(&mut self.y, cel.1, 7.0, dt);
                let chichot = plynnie((g.t * 0.31).fract(), 0.80, 0.85) * (g.t * 40.0).sin();
                self.uklad.obrot = g.pochyl + 3.0 * chichot;
                c.patrz = if g.wyglada { (((g.t * 2.2).sin() * 1.4).clamp(-1.0, 1.0), -0.2) } else { (0.3, 0.2) };
                if g.razem > 25.0 && !g.podpowiedzial && self.dymek.is_none() {
                    g.podpowiedzial = true;
                    self.rzeknij("za_ikonka_podpowiedz");
                }
                // Kliknięcie trafia normalnie w ikonę; zwierzak tylko je zauważa.
                let pole = g.krance.iter().fold(r, |q, p| Prostokat { x0: q.x0.min(p.0), y0: q.y0.min(p.1), x1: q.x1.max(p.0 + 1.0), y1: q.y1.max(p.1 + 1.0) });
                if g.odkryty > 0.0 && sw.klik() && pole.zawiera(self.kursor) && sw.widac_pulpit(self.kursor) != Some(false) {
                    return self.wraca(g, Koniec::Znaleziony, sw);
                }
                if g.pyta <= 0.0 && let Some(ikony) = sw.skrytki(false) {
                    g.pyta = 3.0;
                    if !ikony.iter().any(|q| odl((q.r.x0, q.r.y0), (r.x0, r.y0)) < 2.0 && q.r.x1 - q.r.x0 == r.x1 - r.x0) {
                        return self.wraca(g, Koniec::Odkryty, sw);
                    }
                }
                if g.razem > 60.0 {
                    self.wraca(g, Koniec::Dumny, sw);
                }
            }
        }
    }
}

#[cfg(test)]
mod testy {
    use super::super::testy::EKRANY;
    use super::*;

    const IKONA: Prostokat = Prostokat { x0: 1000.0, y0: 400.0, x1: 1048.0, y1: 448.0 };
    /// Pulpit z jedną ikoną: pełnym kwadratem z przezroczystym marginesem.
    struct Pulpit {
        ikona: Option<Prostokat>,
        okno: bool,
        klik: bool,
        ekrany: Vec<Prostokat>,
    }
    impl Swiat for Pulpit {
        fn okna(&mut self) -> Vec<Okno> {
            if self.okno { vec![Okno { id: 1, r: Prostokat { x0: 700.0, y0: 200.0, x1: 1500.0, y1: 800.0 }, powiekszone: false, aktywne: true }] } else { vec![] }
        }
        fn ustaw_okno(&mut self, _: isize, _: f32, _: f32) {}
        fn minimalizuj(&mut self, _: isize) {}
        fn ikony(&mut self) -> Vec<Ikona> {
            vec![]
        }
        fn ustaw_ikone(&mut self, _: usize, _: P) {
            panic!("chowanie ruszyło ikonę");
        }
        fn ustaw_kursor(&mut self, _: P) {}
        fn skrytki(&mut self, _: bool) -> Option<Vec<Skrytka>> {
            let maska = (0..48 * 48).map(|i| if (2..46).contains(&(i % 48)) && (2..46).contains(&(i / 48)) { 255 } else { 0 }).collect();
            Some(self.ikona.map(|r| Skrytka { r, maska }).into_iter().collect())
        }
        fn widac_pulpit(&mut self, _: P) -> Option<bool> {
            Some(!self.okno)
        }
        fn klik(&mut self) -> bool {
            self.klik
        }
    }
    fn przez(z: &mut Silnik, sw: &mut Pulpit, sek: f32) {
        for _ in 0..(sek * 60.0) as u32 {
            let ekrany = sw.ekrany.clone();
            z.krok(&Wejscie { dt: 1.0 / 60.0, kursor: (1024.0, 424.0), lewy: false, bezczynny: 5.0, ekrany }, sw);
            sw.klik = false;
        }
    }
    fn etap(z: &Silnik) -> Option<Etap> {
        z.za_ikona().map(|g| g.etap)
    }
    fn zacznij(gatunek: &str) -> (Silnik, Pulpit) {
        fastrand::seed(5);
        let ust = Ustawienia { gatunek: gatunek.into(), ..Default::default() };
        let mut z = Silnik::nowy(ust, Worki::new(), 1.0, (600.0, 900.0), (1700.0, 1020.0));
        let mut sw = Pulpit { ikona: Some(IKONA), okno: false, klik: false, ekrany: EKRANY.to_vec() };
        przez(&mut z, &mut sw, 0.1);
        chowaj(&mut z);
        (z, sw)
    }
    fn chowaj(z: &mut Silnik) {
        z.zabawa(zabawy::CHOWANY);
        if let Some(Gra::Chowany(g)) = &mut z.zabawy.gra {
            g.pulpit = true;
        }
    }
    fn schowaj(gatunek: &str) -> (Silnik, Pulpit) {
        let (mut z, mut sw) = zacznij(gatunek);
        przez(&mut z, &mut sw, 7.0);
        assert_eq!(etap(&z), Some(Etap::Siedzi), "{gatunek}");
        (z, sw)
    }
    /// Zwykły rozmiar, cały obrazek i miejsce na ekranie.
    fn wrocil(z: &Silnik) -> bool {
        !z.zabawa_trwa() && z.glebia() == 1.0 && z.krycie() == 1.0 && !z.w_glebi() && z.glos_z_glebi().is_none() && z.w_ekranie((z.x, z.y)) == (z.x, z.y)
    }

    #[test]
    fn kazdemu_wystaje_kawalek() {
        for g in gatunki::WSZYSTKIE.iter() {
            let (mut z, mut sw) = schowaj(g.id);
            let widac = |z: &Silnik| z.klatka().pixels().iter().filter(|q| q.alpha() > 128).count() as f32;
            let kawalek = (0..15).map(|_| {
                przez(&mut z, &mut sw, 0.2);
                widac(&z)
            }).sum::<f32>() / 15.0;
            let mala = z.s * z.glebia();
            assert!(z.w_glebi() && mala <= z.s);
            let caly = obraz_z(mala, MARG, |p| rysuj(p, z.postac(), &z.poza)).pixels().iter().filter(|q| q.alpha() > 128).count() as f32;
            assert!((0.1..0.45).contains(&(kawalek / caly)), "{}: wystaje {:.2}", g.id, kawalek / caly);
        }
    }
    #[test]
    fn znaleziony_klikiem_w_ikone() {
        let (mut z, mut sw) = schowaj("kot");
        assert!(z.krycie() == 1.0 && !z.klik_zabawy(z.kursor));
        sw.klik = true;
        przez(&mut z, &mut sw, 0.1);
        assert!(matches!(etap(&z), Some(Etap::Wraca(Koniec::Znaleziony))) && z.dymek.is_some());
        assert_eq!(z.zabawy.przyjazn["kot"].punkty, 4);
        przez(&mut z, &mut sw, 1.5);
        assert!(wrocil(&z) && odl((z.x, z.y), (1024.0, 448.0)) < 300.0);
    }
    #[test]
    fn pod_oknem_go_nie_widac() {
        let (mut z, mut sw) = zacznij("pies");
        sw.okno = true;
        przez(&mut z, &mut sw, 7.0);
        assert_eq!((etap(&z), z.krycie()), (Some(Etap::Siedzi), 0.0));
        // Klik trafia w okno, nie w ikonę pod nim.
        sw.klik = true;
        przez(&mut z, &mut sw, 0.5);
        assert_eq!(etap(&z), Some(Etap::Siedzi));
        sw.okno = false;
        przez(&mut z, &mut sw, 0.5);
        assert_eq!(z.krycie(), 1.0);
        sw.okno = true;
        przez(&mut z, &mut sw, 0.02);
        assert_eq!(z.krycie(), 0.0);
    }
    #[test]
    fn nieznaleziony_podpowiada_i_wraca() {
        let (mut z, mut sw) = schowaj("krolik");
        z.dymek = None;
        przez(&mut z, &mut sw, 25.0);
        assert!(teksty::sekcja(OGOLNE, "za_ikonka_podpowiedz").contains(&&*z.dymek.as_ref().unwrap().tekst));
        let skad = z.glos_z_glebi().unwrap();
        assert!(odl(skad, (1024.0, 424.0)) > 300.0, "dymek zdradza miejsce: {skad:?}");
        przez(&mut z, &mut sw, 38.0);
        assert!(wrocil(&z) && odl((z.x, z.y), (600.0, 900.0)) < 60.0, "{:?}", (z.x, z.y));
        assert!(!z.zabawy.przyjazn.contains_key("krolik"));
    }
    /// Cokolwiek go przerwie i kiedykolwiek, wraca cały i we właściwym rozmiarze.
    #[test]
    fn przerwany_zawsze_wraca_do_siebie() {
        type Przerwij = fn(&mut Silnik, &mut Pulpit);
        let powody: [(&str, Przerwij); 8] = [
            ("menu", |z, _| z.zabawa(zabawy::KONIEC)),
            ("pelny ekran", |z, _| z.przestan()),
            ("zlapany", |z, _| z.chwyc()),
            ("schowany", |z, _| z.przeladuj(Ustawienia { ukryty: true, ..z.ust.clone() }, 1.0)),
            ("inny gatunek", |z, _| z.przeladuj(Ustawienia { gatunek: "lis".into(), ..z.ust.clone() }, 1.0)),
            ("odlaczony monitor", |_, sw| sw.ekrany.truncate(1)),
            ("ikona zniknela", |_, sw| sw.ikona = None),
            ("ikona przesunieta", |_, sw| sw.ikona = Some(Prostokat { x0: 1112.0, x1: 1160.0, ..IKONA })),
        ];
        for (opis, przerwij) in powody {
            for kiedy in [2.7, 3.1, 3.5, 4.3, 4.9, 9.0] {
                let (mut z, mut sw) = zacznij("pies");
                przez(&mut z, &mut sw, kiedy);
                assert!(etap(&z).is_some(), "{opis} po {kiedy} s");
                let (s, rozmiar) = (z.s, z.ust.rozmiar);
                przerwij(&mut z, &mut sw);
                // Zmiany na pulpicie zauważa po chwili, a wtedy jeszcze wyskakuje zza ikony.
                przez(&mut z, &mut sw, if opis.starts_with("ikona") { 11.0 - kiedy } else { 0.02 });
                assert!(z.trzymany() && z.glebia() == 1.0 || wrocil(&z), "{opis} po {kiedy} s: {:?}", (z.x, z.y));
                assert!(z.ust.rozmiar == rozmiar && (z.s == s || opis == "inny gatunek"), "{opis}");
            }
        }
        // Większy w trakcie: za ikoną nadal mały, a potem już duży.
        let (mut z, mut sw) = schowaj("pies");
        let maly = z.s * z.glebia();
        z.przeladuj(Ustawienia { rozmiar: 300, ..z.ust.clone() }, 1.0);
        assert!((z.s * z.glebia() - maly).abs() < 1e-3 && etap(&z).is_some());
        sw.klik = true;
        przez(&mut z, &mut sw, 2.0);
        assert!(wrocil(&z) && z.s > maly * 3.0);
    }
    /// Bez ikon zostają stare kryjówki.
    #[test]
    fn bez_ikon_chowa_sie_po_staremu() {
        let (mut z, mut sw) = zacznij("pies");
        sw.ikona = None;
        przez(&mut z, &mut sw, 6.0);
        assert!(matches!(z.zabawy.gra, Some(Gra::Chowany(_))) && z.glebia() == 1.0);
    }
}

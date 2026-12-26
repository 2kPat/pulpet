//! Start z nieba: znad ekranu wystają łapki, pada okrzyk, potem spadek i lądowanie obok domku. Kto ma skrzydła, zlatuje łukiem.
use super::*;

/// Tyle sekund łapki zwisają u góry ekranu, zanim puści. Okrzyk pada tuż przed końcem, bo dymek je zasłania.
const ZWIS: f32 = 1.3;
const OKRZYK: f32 = 0.85;

impl Silnik {
    /// Spadnie po `za` sekundach i dopiero na ziemi się przywita: inaczej ten, kto nas nie zna, a inaczej zły albo zaprzyjaźniony.
    pub fn spadnij(&mut self, za: f32, znamy_sie: bool, gniew: f32) {
        self.gniew = gniew;
        let poziom = self.zabawy.przyjazn.get(self.g.id).map_or(1, |p| p.poziom());
        self.powitanie = Some(if !znamy_sie && poziom == 1 {
            "pierwszy_raz"
        } else if self.zly() {
            "laduje_zly"
        } else if poziom >= 4 && fastrand::u8(..3) > 0 {
            "laduje_lubi"
        } else {
            "laduje"
        });
        self.zacznij(Stan::ZNieba { za, cel: (0.0, 0.0), gora: 0.0 }, f32::MAX);
        // Do pierwszego kroku czeka poza ekranem.
        self.y = -1e4;
    }
    /// Spada albo jeszcze się nie przywitał.
    pub fn przybywa(&self) -> bool {
        self.powitanie.is_some()
    }
    /// Na ziemi obok domku, a przy krawędzi ekranu po jego drugiej stronie.
    fn przy_domku(&self) -> P {
        let (s, (x, y)) = (self.s, self.domek);
        let domek = |bok: f32| if self.ma_domek() { bok * s * 1.6 } else { 0.0 };
        let lewy = x - domek(if self.zima || self.choinka() { OS + self.lewy_domku() } else { OS }) - 60.0 * s;
        let p = self.w_ekranie((if lewy < self.ekran_przy(self.domek).x0 + 60.0 * s { x + domek(BOK - OS) + 60.0 * s } else { lewy }, y + 4.0));
        self.na_ziemi(p)
    }
    pub(super) fn krok_nieba(&mut self, dt: f32, za: f32, cel: P, gora: f32, c: &mut Cele) {
        let (s, t) = (self.s, self.t - za);
        let minelo = |m: f32| t >= m && t - dt < m;
        if t < 0.0 {
            return;
        }
        if t - dt < 0.0 {
            let cel = self.przy_domku();
            let mut gora = self.ekran_przy(cel).y0;
            // Monitor nad monitorem: spada przez oba.
            while let Some(e) = self.ekrany.iter().find(|e| e.zawiera((cel.0, gora - 1.0))) {
                gora = e.y0;
            }
            (self.x, self.y) = (cel.0, gora - 40.0 * s);
            self.kier = if self.kursor.0 < cel.0 { -1.0 } else { 1.0 };
            self.stan = Stan::ZNieba { za, cel, gora };
            self.poprzedni.1 = self.stan;
            return;
        }
        let zwis = gora + 58.0 * s;
        if t < ZWIS {
            // Łapki wsuwają się zza krawędzi i majtają.
            let k = 1.0 - (1.0 - (t / 0.4).min(1.0)).powi(3);
            self.y = lerp(gora - 40.0 * s, zwis, k);
            (c.wisi, c.ruch) = (1.0, 1.0);
            self.uklad.obrot = 5.0 * (t * 11.0).sin();
            if minelo(OKRZYK) {
                self.powiedz("spada");
            }
            return;
        }
        let (droga, skrzydla) = (cel.1 - zwis, self.postac().lata());
        let dl = if skrzydla { 1.9 } else { (0.95 * (droga / 1000.0).max(0.0).sqrt()).clamp(0.45, 1.5) };
        let k = ((t - ZWIS) / dl).min(1.0);
        c.pysk = 1.0;
        if skrzydla {
            let g = k * k * (3.0 - 2.0 * k);
            c.leci = (k < 0.85) as u8 as f32;
            (self.x, self.y) = (self.w_ekranie((cel.0 - self.kier * 150.0 * s * (k * PI).sin(), cel.1)).0, lerp(zwis, cel.1, g));
        } else {
            // Spada coraz szybciej i po drodze robi koziołka.
            c.wisi = 1.0;
            let obrot = ((k - 0.15) / 0.75).clamp(0.0, 1.0);
            self.y = lerp(zwis, cel.1, k * k);
            self.uklad = Uklad { obrot: 360.0 * obrot * obrot * (3.0 - 2.0 * obrot), sx: 1.0 - 0.1 * k, sy: 1.0 + 0.12 * k, ..Default::default() };
        }
        if k >= 1.0 {
            (self.x, self.y) = cel;
            self.zacznij(Stan::Laduje, 0.8);
            // Już dotyka ziemi, więc od razu się spłaszcza.
            (self.t, self.v, self.reszta) = (CZAS_SPADKU, (0.0, 0.0), Uklad { sx: 0.0, sy: 0.0, ..Default::default() });
            self.poprzedni = (Uklad::default(), self.stan);
            if !skrzydla {
                self.pyl();
            }
        }
    }
    /// Kłęby kurzu (zimą śniegu) spod łapek i gwiazdki nad głową.
    pub(super) fn pyl(&mut self) {
        for i in 0..12 {
            let bok = if i % 2 == 0 { -1.0 } else { 1.0 };
            let znak = if self.zima { Znak::Snieg } else { Znak::Okruch(0xD9CDBB) };
            self.czastki.push(Czastka { znak, x: OS + bok * los(18.0, 40.0), y: 204.0, vx: bok * los(40.0, 130.0), vy: los(-120.0, -40.0), zycie: los(0.6, 1.0) });
        }
        for x in [84.0, 110.0, 136.0] {
            self.znak(Znak::Gwiazdka, x, 40.0);
        }
    }
    /// Pierwsze słowa na ziemi, także gdy ktoś złapał go w locie.
    pub(super) fn przywitaj(&mut self) {
        let Some(jak) = self.powitanie.take() else { return };
        // Przypomnienia z czasu, gdy komputer był wyłączony, muszą się doczekać swojej kolei.
        self.kolejka.retain(|k| k.1);
        self.dymek.take_if(|d| !d.wazny && !d.czeka());
        self.powiedz(jak);
        if std::mem::take(&mut self.nowy_dom) {
            self.pierwsze_kroki();
        }
        // Kto w locie dostał polecenie, robi je, a nie popisuje się na powitanie.
        if !matches!(self.stan, Stan::Stoi | Stan::Siedzi) {
            return;
        }
        match jak {
            "laduje_zly" => self.zacznij(Stan::Zly, 2.6),
            "pierwszy_raz" => {
                self.poza.radosc = 1.0;
                self.zacznij(Stan::Siedzi, 6.0);
            }
            _ => {
                if jak == "laduje_lubi" {
                    self.serca();
                }
                self.zacznij(Stan::Trik(Trik::Podskoki), 1.3);
            }
        }
    }
}

#[cfg(test)]
mod testy {
    use super::super::testy::*;
    use super::*;

    #[test]
    fn spada_obok_domku_i_wita_sie_po_swojemu() {
        for (id, znamy, gniew, jak) in [("pies", false, 0.0, "pierwszy_raz"), ("pies", true, 0.0, "laduje"), ("slon", true, 0.8, "laduje_zly"), ("papuga", true, 0.0, "laduje")] {
            let (mut z, mut sw) = (silnik(), Atrapa::default());
            z.ust.gatunek = id.into();
            z.g = gatunki::znajdz(id).unwrap();
            z.spadnij(0.5, znamy, gniew);
            przez(&mut z, &mut sw, 0.4, (400.0, 500.0));
            assert!(z.y < -200.0 && z.dymek.is_none(), "{id}: za wcześnie, y = {}", z.y);
            let mut wczesniej = z.y;
            while matches!(z.stan, Stan::ZNieba { .. }) {
                przez(&mut z, &mut sw, 0.0167, (400.0, 500.0));
                assert!(z.y >= wczesniej - 0.1, "{id}: leci w górę");
                wczesniej = z.y;
                assert!(z.poza.czas < 6.0, "{id}: nie wylądował");
            }
            assert!((z.y - 1024.0).abs() < 8.0 && z.x < z.domek.0 - 100.0 * z.s && z.x > 900.0, "{id}: wylądował w {:?}", (z.x, z.y));
            przez(&mut z, &mut sw, 1.0, (400.0, 500.0));
            let t = z.dymek.as_ref().map(|d| d.tekst.clone()).unwrap_or_default();
            assert!(teksty::sekcja(z.g.kwestie, jak).iter().any(|l| l.replace("{imie}", z.g.nazwa) == t), "{id} [{jak}]: „{t}”");
            assert!(!z.przybywa());
            assert!(matches!((jak, z.stan), ("laduje", Stan::Trik(Trik::Podskoki)) | ("laduje_zly", Stan::Zly) | ("pierwszy_raz", Stan::Siedzi)), "{id}: {:?}", z.stan);
        }
    }
    #[test]
    fn powitanie_nie_zjada_przypomnien() {
        let (mut z, mut sw) = (silnik(), Atrapa::default());
        z.spadnij(0.3, true, 0.0);
        for t in ["Kup mleko", "Zadzwoń"] {
            z.przypomnij(t.into());
        }
        let mut bylo = std::collections::BTreeSet::new();
        for _ in 0..60 * 60 {
            przez(&mut z, &mut sw, 1.0 / 60.0, (400.0, 500.0));
            z.wroc_na_ekran();
            bylo.extend(z.dymek.as_ref().map(|d| d.tekst.clone()));
        }
        assert!(["Kup mleko", "Zadzwoń"].iter().all(|t| bylo.iter().any(|b| b.contains(t))), "{bylo:?}");
    }
    #[test]
    fn zlapany_w_locie_tez_sie_wita() {
        let (mut z, mut sw) = (silnik(), Atrapa::default());
        z.spadnij(0.0, true, 0.0);
        przez(&mut z, &mut sw, 1.3, (400.0, 500.0));
        z.chwyc();
        z.pusc();
        przez(&mut z, &mut sw, 1.5, (400.0, 500.0));
        assert!(!z.przybywa() && z.dymek.is_some());
        // Zawołany, zanim się pokazał, wraca na ekran.
        z.spadnij(3.0, true, 0.0);
        przez(&mut z, &mut sw, 0.5, (400.0, 500.0));
        z.zawolaj();
        przez(&mut z, &mut sw, 0.2, (400.0, 500.0));
        assert!(EKRANY.iter().any(|e| e.zawiera((z.x, z.y - 1.0))), "{:?}", (z.x, z.y));
    }
}

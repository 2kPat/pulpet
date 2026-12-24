//! Zły humor: skąd się bierze, jak go widać i jak go poprawić.
use super::*;

impl Silnik {
    /// Jest zły, ale dalej się bawi; foch to już krok dalej.
    pub fn zly(&self) -> bool {
        self.ust.emocje && self.gniew > 0.0
    }
    pub fn zdenerwuj(&mut self) {
        self.gniew = 1.0;
        // Na złość szybciej sięga po kursor.
        self.po_kursorze = self.po_kursorze.min(los(12.0, 30.0));
    }
    /// Coś miłego. `ile` = jaka część złości mija.
    pub(super) fn udobruchaj(&mut self, ile: f32) {
        if !self.zly() {
            return;
        }
        self.gniew = (self.gniew - ile).max(0.0);
        let sekcja = if self.gniew < 0.05 {
            self.gniew = 0.0;
            self.trafienia = 0.0;
            self.odwet = false;
            self.serca();
            self.poza.radosc = 1.0;
            "zgoda"
        } else {
            "jeszcze_zly"
        };
        let t = self.ogolne(sekcja, "");
        self.mow(t);
    }
    /// „Przeproś” z menu: znaczy tyle, co dwa głaski.
    pub fn przepros(&mut self) {
        if self.uwaga(1.0) {
            self.udobruchaj(0.4);
            self.wyjdz_z_domku();
            self.zacznij(Stan::Siedzi, 4.0);
        }
    }
    pub(super) fn krok_humoru(&mut self, dt: f32) {
        self.trafienia = (self.trafienia - dt / 30.0).max(0.0);
        self.gniew = (self.gniew - dt / self.charakter().zlosc_mija()).max(0.0);
        if self.zly() && !self.w_domku() && !matches!(self.stan, Stan::Spi | Stan::Oglada | Stan::Tanczy(_)) && fastrand::f32() < dt / 5.0 {
            self.znak(Znak::Para, fastrand::choice([90.0, 170.0]).unwrap(), 58.0);
        }
    }
    /// Ile szarpania trzeba, żeby oddał kursor; zły zapiera się dużo mocniej i nie puszcza od razu.
    pub(super) fn moc_chwytu(&self) -> f32 {
        MOC_CHWYTU * self.charakter().upor * if self.zly() { 2.4 } else { 1.0 }
    }
}

#[cfg(test)]
mod testy {
    use super::super::testy::*;
    use super::*;

    #[test]
    fn za_duzo_sniezek_zlosci_a_dobroc_pomaga() {
        let (mut z, mut sw) = (silnik(), Atrapa::default());
        let mut widziane = vec![];
        let cierpliwosc = z.charakter().cierpliwosc();
        for _ in 0..cierpliwosc + 3 {
            z.rzecz = None;
            z.daj(Rzecz::Sniezka, None);
            z.oberwij(0.0);
            widziane.push((z.zly(), z.foch > 0.0));
            przez(&mut z, &mut sw, 1.0, (100.0, 100.0));
        }
        assert!(widziane[..cierpliwosc as usize - 1].iter().all(|w| *w == (false, false)), "na początku to zabawa: {widziane:?}");
        assert!(widziane.iter().any(|w| *w == (true, false)), "najpierw zły: {widziane:?}");
        assert!(widziane.last().unwrap().1, "na końcu foch: {widziane:?}");
        for _ in 0..12 {
            z.poglaszcz();
            przez(&mut z, &mut sw, 0.5, (100.0, 100.0));
        }
        assert!(!z.zly() && z.foch <= 0.0, "głaskanie nie pomogło: gniew {}, foch {}", z.gniew, z.foch);
    }
    /// Złość widać w dymku od razu, choć przed chwilą się śmiał; przypomnienie jednak nie przepada.
    #[test]
    fn zly_nie_konczy_wesolych_zdan() {
        let mut z = silnik();
        z.mow("Hihi, jeszcze!");
        z.mow("I jeszcze jedną!");
        z.przypomnij("Pora na przerwę".into());
        z.trafienia = z.charakter().cierpliwosc() as f32 - 1.0;
        z.oberwij(0.0);
        assert!(z.zly());
        let d = z.dymek.as_ref().unwrap().tekst.clone();
        assert!(!d.contains("Hihi") && z.kolejka.iter().all(|k| k.0 != "I jeszcze jedną!"), "{d}");
        assert!(z.kolejka.iter().any(|k| k.1), "przypomnienie zostaje");
    }
    /// Porwany kursor leży na pyszczku, więc szarpanie wygląda jak głaskanie.
    #[test]
    fn szarpanie_to_nie_glaskanie() {
        let (mut z, mut sw) = (silnik(), Atrapa::default());
        z.zdenerwuj();
        z.zacznij(Stan::TrzymaKursor { v: (100.0, 0.0), ostatni: (600.0, 500.0), opor: 0.0 }, 12.0);
        let mut k = (600.0, 500.0);
        for i in 0..240 {
            z.krok(&Wejscie { dt: 1.0 / 60.0, kursor: k, lewy: false, bezczynny: 0.0, ekrany: EKRANY.to_vec() }, &mut sw);
            k = sw.kursor.unwrap();
            z.glaszcze(40.0);
            assert!(z.nie_odda(), "puścił po {i} klatkach");
        }
        z.poczekaj();
        assert!(!z.nie_odda(), "otwarte menu oddaje mysz");
    }
    #[test]
    fn smakolyk_przelamuje_foch_a_nowy_zwierzak_nie_jest_zly() {
        let mut z = silnik();
        z.zdenerwuj();
        z.foch = 3.5;
        z.daj(z.g.jedzenie[0], None);
        z.rzuc();
        assert!(z.foch <= 0.0 && z.stan != Stan::Ignoruje);
        let mut u = z.ust.clone();
        u.wybierz("lis");
        z.przeladuj(u, 1.0);
        assert!(!z.zly());
    }
    #[test]
    fn zlosc_mija_sama() {
        let (mut z, mut sw) = (silnik(), Atrapa::default());
        z.zdenerwuj();
        assert!(z.zly());
        let mija = z.charakter().zlosc_mija();
        przez(&mut z, &mut sw, mija + 5.0, (100.0, 100.0));
        assert!(!z.zly());
    }
    #[test]
    fn bez_humorow_nigdy_nie_jest_zly() {
        let mut z = silnik();
        z.ust.emocje = false;
        for _ in 0..9 {
            z.rzecz = None;
            z.daj(Rzecz::Sniezka, None);
            z.oberwij(0.0);
        }
        assert!(!z.zly() && z.foch <= 0.0);
    }
}

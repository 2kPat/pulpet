//! Zakładka „Zabawy” i serduszka przyjaźni. Moduł jest częścią `panel.rs` (widzi jego prywatne pola).
use super::*;
use crate::silnik::para::{SCENY, SNIEZKI};
use crate::silnik::zabawy::{self, CHOINKA, CHOWANY, KUBKI, OBRAZEK, PREZENT, Przyjazn};
use std::collections::BTreeMap;

/// Z pliku stanu zwierzaka okno czyta tylko przyjaźń i minutniki i nigdy go nie zapisuje.
#[derive(Default, serde::Deserialize)]
#[serde(default)]
pub struct Stan {
    pub przyjazn: BTreeMap<String, Przyjazn>,
    pub relacje: BTreeMap<String, f32>,
    /// Koniec odliczania (sekundy UTC) i na ile minut było nastawione.
    pub minutniki: Vec<(u64, u32)>,
}

impl Okno {
    pub(super) fn odswiez_przyjazn(&mut self) {
        let czas = czas_pliku(&ustawienia::folder().join("stan.json"));
        if czas != self.stan_czas {
            self.stan_czas = czas;
            self.stan = ustawienia::wczytaj("stan.json");
        }
    }
    /// Serduszko z numerem poziomu w środku.
    pub(super) fn serce_z_poziomem(&mut self, ui: &Ui, srodek: Pos2, poziom: u32) {
        let (ctx, bok) = (ui.ctx().clone(), 24.0);
        let px = (bok * ui.pixels_per_point()).round() as u32;
        let tex = self.tekstura(&ctx, ("serce z poziomem", px), 0, px, || obrazek(px, 26.0, ui.pixels_per_point(), |p| serce(p, 13.0, 13.0, 9.5, 0xF25353)));
        let r = Rect::from_center_size(srodek, Vec2::splat(bok));
        ui.painter().image(tex.id(), r, Rect::from_min_max(Pos2::ZERO, pos2(1.0, 1.0)), BIALY);
        ui.painter().text(srodek - vec2(0.0, 1.0), Align2::CENTER_CENTER, poziom, czcionka(11.5, true), BIALY);
    }
    /// Co i na którym poziomie czeka jako następne.
    fn nastepna_nagroda(&self) -> Option<(u32, &'static str)> {
        let mam = zabawy::najlepszy(&self.stan.przyjazn);
        (mam + 1..=10).find_map(|n| crate::ubranka::nagroda(n).map(|r| (n, jezyk::t(r.nazwa))))
    }
    fn przyjazn(&self) -> Przyjazn {
        self.stan.przyjazn.get(&self.u.gatunek).cloned().unwrap_or_default()
    }

    /// Dziesięć serduszek; następne napełnia się od lewej w miarę zbierania.
    pub(super) fn serduszka(&mut self, ui: &mut Ui, lg: Pos2, bok: f32) {
        let (p, ctx, ppp) = (self.przyjazn(), ui.ctx().clone(), ui.pixels_per_point());
        let px = (bok * ppp).round() as u32;
        let mut tex = |kolor: u32| self.tekstura(&ctx, ("serce", kolor, px), 0, px, || obrazek(px, 22.0, 0.0, |p| serce(p, 11.0, 11.0, 9.5, kolor)));
        // Puste mają kolor przycisków, więc widać je i na białym, i na niebieskim.
        let [r, g, b, _] = ui.visuals().extreme_bg_color.to_array();
        let (pelne, puste) = (tex(0xF25353), tex(u32::from_be_bytes([0, r, g, b])));
        let krok = bok * 1.12;
        for i in 0..10 {
            let r = Rect::from_min_size(lg + vec2(i as f32 * krok, 0.0), Vec2::splat(bok));
            let ile = (p.poziom() as f32 + p.postep() - i as f32).clamp(0.0, 1.0);
            postaw(ui, &puste, r, (0.0, 1.0, 1.0));
            if ile > 0.0 {
                let widac = r.with_max_x(r.left() + r.width() * ile);
                ui.painter().with_clip_rect(widac.intersect(ui.clip_rect())).image(pelne.id(), r, Rect::from_min_max(Pos2::ZERO, pos2(1.0, 1.0)), Color32::WHITE);
            }
        }
        let pole = Rect::from_min_size(lg, vec2(9.0 * krok + bok, bok));
        let mut opis = tf("Przyjaźń: poziom {1} z 10", &[&p.poziom()]);
        if let Some((n, co)) = self.nastepna_nagroda() {
            opis += "\n";
            opis += &tf("Nagroda na poziomie {1}: {2}", &[&n, &co]);
        }
        let r = ui.interact(pole.expand(5.0), Id::unique(("serduszka", bok as u32)), Sense::hover());
        r.widget_info(|| WidgetInfo::labeled(Role::Label, true, &opis));
        r.on_hover_text(opis);
    }

    pub(super) fn karta_zabawy(&mut self, ui: &mut Ui, wys: f32) {
        const ODSTEP: f32 = 20.0;
        // Tytuł, opis i odstęp do następnego rzędu.
        const TEKST: f32 = 92.0;
        const PODPIS: f32 = TEKST + ODSTEP;
        let ctx = ui.ctx().clone();
        let (t, ppp, lg, szer) = (ctx.time(), ctx.pixels_per_point(), ui.cursor().min, ui.available_width());
        let g = wybrany(&self.u);
        let mut lista = vec![
            (CHOWANY, jezyk::t("Chowany"), jezyk::t("Kliknij to, co wystaje zza okna, ikony albo paska zadań.")),
            (KUBKI, jezyk::t("Trzy kubki"), jezyk::t("Zgadnij, gdzie jest smakołyk. Z każdą rundą szybciej.")),
            (PREZENT, jezyk::t("Prezent"), jezyk::t("Przyniesie paczkę. Kliknij ją i zobacz, co jest w środku.")),
            (OBRAZEK, jezyk::t("Śmieszny obrazek"), jezyk::t("Wyciągnie go zza ekranu. Kliknij obrazek, a zniknie.")),
        ];
        if self.u.snieg && self.u.domek && zabawy::swieta(zabawy::dzis()) {
            lista.push((CHOINKA, jezyk::t("Ubieranie choinki"), jezyk::t("Poprawi bombkę i przełączy lampki. Klikaj też samą choinkę.")));
        }
        let kol = if lista.len() == 4 { 2 } else { 3 };
        let rzedy = lista.len().div_ceil(kol) as f32;
        let kom = vec2((szer - ODSTEP * (kol - 1) as f32) / kol as f32, ((wys - 104.0) / rzedy - PODPIS).clamp(120.0, 220.0).floor());
        let bok = ((kom.y * 0.94).min(kom.x * 0.9) / 4.0).round() * 4.0;
        let px = (bok * ppp).round() as u32;
        let mut wybrana = None;
        let nr_odmiany = odmiana(&self.u, g);
        {
            for (i, (nr, nazwa, opis)) in lista.iter().enumerate() {
                let pole = Rect::from_min_size(lg + vec2((i % kol) as f32 * (kom.x + ODSTEP), (i / kol) as f32 * (kom.y + PODPIS)), kom);
                let karta = pole.with_max_y(pole.bottom() + TEKST);
                ui.painter().rect_filled(karta, ROG + 2.0, BIALY);
                let r = miniatura(ui, Id::unique(("zabawa", *nr)), karta, nazwa, 0.0, false, Role::Button, |ui, nad, skok| {
                    if *nr == CHOWANY {
                        return self.zza_okna(ui, pole, nad);
                    }
                    let tex = self.tekstura(&ctx, ("zabawa", *nr), (g.id, nr_odmiany), px, || {
                        obrazek(px, 170.0, 1.8 * ppp, |p| {
                            p.przesun(85.0, 158.0);
                            zabawy::obrazek(p, *nr, g.je(nr_odmiany)[0]);
                        })
                    });
                    postaw(ui, &tex, Rect::from_center_size(pole.center(), Vec2::splat(bok)), skok);
                });
                ui.painter().galley(pole.left_bottom() + vec2(16.0, 4.0), uciety(ui, nazwa, 16.5, true, pole.width() - 24.0), TUSZ);
                let opis = napis(ui, opis, 14.0, false, CICHY, pole.width() - 28.0);
                ui.painter().galley(pole.left_bottom() + vec2(16.0, 28.0), opis, CICHY);
                if r.clicked() {
                    wybrana = Some(*nr);
                }
            }
        }
        match wybrana {
            Some(nr) if self.dziala => self.kaz(t, (Polecenie::Zabawa, nr)),
            Some(_) => {
                self.powiedz(t, jezyk::t("Najpierw wypuść mnie na ekran.").into());
                self.zacheta_od = if self.bez_ruchu { -9.0 } else { t };
            }
            None => {}
        }
        ui.allocate_space(vec2(szer, rzedy * (kom.y + PODPIS)));
        ui.add_space(6.0);
        let (u, d) = (&mut self.u, self.dziala);
        let mut co = None;
        grupa(ui, jezyk::t("Rysowanie"), false, |ui| {
            let opis = jezyk::t("Ołówek, gumka i młotek w pudełku. Zwierzak zgaduje, co powstało, i się tym bawi, a przez kreski nie przejdzie. Narysuj kółko wokół niego albo kilka przeszkód w rzędzie!");
            wiersz(ui, d, &mut co, &mut u.przybornik, jezyk::t("Przybornik na ekranie"), opis, &[(jezyk::t("Rysuj"), Polecenie::Rysuj, 0), (jezyk::t("Zmaż rysunki"), Polecenie::Zmaz, 0)]);
        });
        if let Some(r) = co {
            self.kaz(t, r);
        }
        if self.u.drugi.is_some() {
            let sniezki = self.u.sniezy() && zima();
            grupa(ui, jezyk::t("We dwójkę"), false, |ui| {
                let sceny: Vec<_> = SCENY.iter().enumerate().filter(|(i, _)| *i != SNIEZKI || sniezki).collect();
                let szer = (ui.available_width() - 16.0) / 3.0;
                for rzad in sceny.chunks(3) {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 8.0;
                        for (i, nazwa) in rzad {
                            if ui.add_enabled_ui(self.dziala, |ui| guzik_szer(ui, jezyk::t(nazwa), false, szer, 38.0)).inner.clicked() {
                                self.kaz(t, (Polecenie::Para, *i));
                            }
                        }
                    });
                    ui.add_space(4.0);
                }
            });
        }
        grupa(ui, jezyk::t("Przyjaźń"), false, |ui| {
            let (p, lg) = (self.przyjazn(), ui.cursor().min);
            self.serduszka(ui, lg + vec2(0.0, 6.0), 22.0);
            ui.allocate_space(vec2(10.0, 36.0));
            let poziom = match p.do_nastepnego() {
                0 => jezyk::t("Najwyższy poziom. Lepszych przyjaciół nie ma.").into(),
                n => tf("Poziom {1} z 10. Do następnego serduszka: {2} pkt.", &[&p.poziom(), &n]),
            };
            ui.label(egui::RichText::new(poziom).size(15.5).color(TUSZ));
            let razem: Vec<_> = [(p.dni, jezyk::t("Wspólne dni")), (p.glaski, jezyk::t("Głaski")), (p.smakolyki, jezyk::t("Smakołyki")), (p.zabawy, jezyk::t("Zabawy"))].into_iter().filter(|(n, _)| *n > 0).map(|(n, co)| format!("{co}: {n}")).collect();
            if !razem.is_empty() {
                ui.label(egui::RichText::new(razem.join("  ·  ")).size(15.5).color(TUSZ));
            }
            self.nagrody(ui);
            ui.add_space(3.0);
            ui.label(egui::RichText::new(jezyk::t("Punkty daje głaskanie, karmienie i zabawa. Nigdy nie przepadają, a każdy gatunek ma swoje. Rzeczy z szafy są wspólne dla wszystkich.")).size(14.0).color(CICHY));
        });
    }

    /// Pięć nagród w rzędzie; te, które jeszcze czekają, są blade i mają na sobie poziom.
    fn nagrody(&mut self, ui: &mut Ui) {
        const BOK_N: f32 = 74.0;
        let (ctx, ppp, mam) = (ui.ctx().clone(), ui.pixels_per_point(), zabawy::najlepszy(&self.stan.przyjazn));
        let px = ((BOK_N - 12.0) * ppp).round() as u32;
        ui.add_space(6.0);
        let lg = ui.cursor().min;
        let mut czeka: Vec<_> = MIEJSCA.iter().enumerate().flat_map(|(m, (_, r))| r.iter().enumerate().map(move |(i, r)| (m, i, r))).filter(|x| x.2.od > 0).collect();
        czeka.sort_by_key(|x| x.2.od);
        for (n, (m, i, rzecz)) in czeka.into_iter().enumerate() {
            let pole = Rect::from_min_size(lg + vec2(n as f32 * (BOK_N + 8.0), 0.0), Vec2::splat(BOK_N));
            ui.painter().rect_filled(pole, ROG + 2.0, BIALY);
            let tex = self.tekstura(&ctx, ("nagroda", m, i), 0, px, || ubranko(m, i, 0, px, 1.6 * ppp));
            let zamkniete = rzecz.od > mam;
            ui.painter().image(tex.id(), pole.shrink(6.0), Rect::from_min_max(Pos2::ZERO, pos2(1.0, 1.0)), BIALY.gamma_multiply(if zamkniete { 0.38 } else { 1.0 }));
            if zamkniete {
                self.serce_z_poziomem(ui, pole.right_bottom() - vec2(13.0, 13.0), rzecz.od);
            }
            let nazwa = jezyk::t(rzecz.nazwa);
            let opis = if zamkniete { tf("{1}, od {2}. poziomu", &[&nazwa, &rzecz.od]) } else { tf("{1}, już w szafie", &[&nazwa]) };
            let r = ui.interact(pole, Id::unique(("nagroda", n)), Sense::hover());
            r.widget_info(|| WidgetInfo::labeled(Role::Label, true, &opis));
            r.on_hover_text(opis);
        }
        ui.allocate_space(vec2(1.0, BOK_N + 4.0));
    }

    /// Wybrany zwierzak wygląda zza okna, a pod kursorem wychyla się bardziej.
    fn zza_okna(&mut self, ui: &Ui, pole: Rect, nad: bool) {
        let (ctx, ppp) = (ui.ctx().clone(), ui.pixels_per_point());
        let (g, k) = (wybrany(&self.u), postac(&self.u, wybrany(&self.u)));
        let bok = (pole.height() * 1.25 / 4.0).round() * 4.0;
        let tex = self.maly_zwierzak(&ctx, "chowany", (g.id, odmiana(&self.u, g)), k, (self.u.stroj, typ(&self.u, g, odmiana(&self.u, g))), (nad, false), (bok * ppp).round() as u32);
        let krawedz = pole.top() + (pole.height() * 0.62).round();
        let wychylony = ctx.animate_bool(Id::unique("wychylony"), nad);
        // Na płótnie 240: oczy ok. 105, podłoga 210.
        let stopy = krawedz + bok * (lerp(0.40, 0.29, wychylony));
        let widac = pole.with_max_y(krawedz).intersect(ui.clip_rect());
        ui.painter().with_clip_rect(widac).image(tex.id(), plotno_na(pole.center().x, stopy, bok), Rect::from_min_max(Pos2::ZERO, pos2(1.0, 1.0)), Color32::WHITE);
        let okno = Rect::from_min_max(pos2(pole.left() + pole.width() * 0.14, krawedz), pos2(pole.right() - pole.width() * 0.14, pole.bottom()));
        ui.painter().rect_filled(okno, 0.0, TLO);
        ui.painter().rect_filled(okno.with_max_y(krawedz + 16.0), 0.0, NIEBO);
        for i in 0..3 {
            ui.painter().circle_filled(pos2(okno.right() - 10.0 - 11.0 * i as f32, krawedz + 8.0), 2.6, BIALY);
        }
    }
}

#[cfg(test)]
mod testy {
    #[test]
    fn czyta_serduszka_z_pliku_zwierzaka() {
        let s: super::Stan = serde_json::from_str(r#"{"domek_zwiniety":true,"przyjazn":{"pies":{"punkty":70,"dzis":3,"dzien":20261223}}}"#).unwrap();
        let p = &s.przyjazn["pies"];
        assert_eq!((p.poziom(), p.do_nastepnego()), (3, 50));
    }
}

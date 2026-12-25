//! Zestawy „PulPet” w sklepie gry, w tym samym miejscu co zestawy z innych programów. Zapisuje je program ligi na koncie gracza;
//! cudzych zestawów nie rusza, a własne z poprzedniej postaci zastępuje nowymi.
use super::{dane::Baza, rady};
use crate::jezyk::t;
use serde_json::{Value, json};

/// Po tym początku poznaje swoje zestawy.
const NASZE: &str = "70756c70-6574-4000-8000-";

pub struct Zestawy {
    lista: Vec<Value>,
}
/// Na ARAM-ie zaczyna się z taką ilością złota; na innych mapach początek wygląda inaczej.
const NA_START: i32 = 1400;
/// Półki jednego zestawu: droga po kolei, a pod nią to, na co można coś z niej wymienić.
pub fn polki(b: &Baza, id: &str, mapa: u32, z: &rady::Zestaw) -> Vec<(&'static str, Vec<u32>)> {
    let start = if mapa == super::OTCHLAN { rady::na_start(b, id, mapa, z.rzeczy[0], NA_START) } else { vec![] };
    let (najpierw, potem) = z.rzeczy.split_at(3);
    let mut v = vec![("Na start", start), ("Najpierw", najpierw.to_vec()), ("Potem", potem.to_vec()), ("Inne buty", rady::inne_buty(b, id, mapa, &z.rzeczy))];
    let mut okazje = rady::na_okazje(b, id, mapa, z.styl, &z.rzeczy);
    // Dobre na każdego stoją wyżej niż rzeczy na szczególne okazje.
    okazje.sort_by_key(|o| o.0 != "zamiast");
    v.extend(okazje.into_iter().map(|(powod, v)| {
        let nazwa = match powod {
            "zamiast" => "Też dobre, na wymianę",
            "leczenie" => "Gdy dużo się leczą",
            "magia" => "Gdy mają dużo magii",
            "fizyczne" => "Gdy mają dużo siły ataku",
            _ => "Gdy mają tanki",
        };
        (nazwa, v)
    }));
    v.retain(|p| !p.1.is_empty());
    v
}
impl Zestawy {
    pub fn nowe(b: &Baza, nr: u32, mapa: u32) -> Option<Self> {
        let (id, p) = b.postacie.iter().find(|p| p.1.nr == nr)?;
        let rzeczy = |v: &[u32]| v.iter().map(|i| json!({"id": i.to_string(), "count": 1})).collect::<Vec<_>>();
        let blok = |nazwa: &'static str, v: &[u32]| json!({"type": t(nazwa), "hideIfSummonerSpell": "", "showIfSummonerSpell": "", "items": rzeczy(v)});
        let lista = rady::zestawy(b, id, mapa).iter().enumerate().map(|(i, z)| {
            let bloki: Vec<_> = polki(b, id, mapa, z).iter().map(|(nazwa, v)| blok(nazwa, v)).collect();
            // Ta sama nazwa co w dymku, żeby było wiadomo, która to lista.
            let (nazwa, _) = rady::nazwa(z.styl, z.inna(b));
            let dopisek = z.inna(b).map_or(String::new(), |i| format!(", {i}"));
            // Numer postaci w środku, bo po zmianie postaci to już inny zestaw.
            json!({
                "uid": format!("{NASZE}{nr:08}{mapa:03}{i}"), "title": format!("PulPet: {nazwa}{dopisek} ({})", p.nazwa), "type": "custom", "map": "any", "mode": "any", "sortrank": 0,
                "startedFrom": "blank", "associatedChampions": [nr], "associatedMaps": [mapa], "blocks": bloki, "preferredItemSlots": [],
            })
        }).collect::<Vec<_>>();
        (!lista.is_empty()).then_some(Zestawy { lista })
    }
    /// Czy wszystkie są już w tym, co ma program ligi, i to z tymi samymi rzeczami i nazwami: po nowej wersji gry rady bywają inne, a po zmianie języka nazwy.
    pub fn sa_w(&self, zapisane: &Value) -> bool {
        let rzeczy = |z: &Value| z["blocks"].as_array().into_iter().flatten().flat_map(|b| std::iter::once(&b["type"]).chain(b["items"].as_array().into_iter().flatten().map(|i| &i["id"]))).cloned().collect::<Vec<_>>();
        let nasze = |z: &Value| zapisane["itemSets"].as_array().is_some_and(|v| v.iter().any(|x| x["uid"] == z["uid"] && x["title"] == z["title"] && rzeczy(x) == rzeczy(z)));
        self.lista.iter().all(nasze)
    }
    /// To, co ma program ligi, z naszymi zestawami na końcu. `None` = odpowiedź w innym układzie, więc lepiej jej nie ruszać.
    pub fn dopisz_do(&self, mut zapisane: Value) -> Option<Value> {
        let konto = zapisane.get("accountId")?.as_u64()?;
        let v = zapisane.get_mut("itemSets")?.as_array_mut()?;
        // Bez konta i bez zestawów: program ligi pewnie jeszcze ich nie wczytał, a zapis skasowałby prawdziwe.
        if konto == 0 && v.is_empty() {
            return None;
        }
        v.retain(|z| !z["uid"].as_str().is_some_and(|u| u.starts_with(NASZE)));
        v.extend(self.lista.iter().cloned());
        Some(zapisane)
    }
}

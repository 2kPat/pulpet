//! Zestawy „PulPet” w sklepie gry, w tym samym miejscu co zestawy z innych programów. Zapisuje je program ligi na koncie gracza;
//! cudzych zestawów nie rusza, a własne z poprzedniej postaci zastępuje nowymi.
use super::{dane::Baza, rady};
use serde_json::{Value, json};

/// Po tym początku poznaje swoje zestawy.
const NASZE: &str = "70756c70-6574-4000-8000-";

pub struct Zestawy {
    /// Nazwy stylów, np. „AP”, do pokazania w dymku.
    pub style: Vec<String>,
    lista: Vec<Value>,
}
impl Zestawy {
    pub fn nowe(b: &Baza, nr: u32, mapa: u32) -> Option<Self> {
        let (id, p) = b.postacie.iter().find(|p| p.1.nr == nr)?;
        let rzeczy = |v: &[u32]| v.iter().map(|i| json!({"id": i.to_string(), "count": 1})).collect::<Vec<_>>();
        let blok = |nazwa: &str, v: &[u32]| json!({"type": nazwa, "hideIfSummonerSpell": "", "showIfSummonerSpell": "", "items": rzeczy(v)});
        let zestawy = rady::zestawy(b, id, mapa);
        let dopisek = |z: &rady::Zestaw| z.inaczej.map_or(String::new(), |i| format!(" ({})", b.rzeczy[&i].nazwa));
        let lista = zestawy.iter().enumerate().map(|(i, z)| {
            let mut bloki = vec![blok("Po kolei", &z.rzeczy)];
            bloki.extend(rady::na_okazje(b, id, mapa, z.styl, &z.rzeczy).iter().map(|(powod, v)| {
                let nazwa = match *powod {
                    "leczenie" => "Gdy dużo się leczą",
                    "magia" => "Gdy mają dużo magii",
                    "fizyczne" => "Gdy mają dużo siły ataku",
                    _ => "Gdy mają tanki",
                };
                blok(nazwa, v)
            }));
            // Numer postaci w środku, bo po zmianie postaci to już inny zestaw.
            json!({
                "uid": format!("{NASZE}{nr:08}{mapa:03}{i}"), "title": format!("PulPet: {} {}{}", z.styl, p.nazwa, dopisek(z)), "type": "custom", "map": "any", "mode": "any", "sortrank": 0,
                "startedFrom": "blank", "associatedChampions": [nr], "associatedMaps": [mapa], "blocks": bloki, "preferredItemSlots": [],
            })
        }).collect::<Vec<_>>();
        (!lista.is_empty()).then(|| Zestawy { style: zestawy.iter().map(|z| format!("{}{}", z.styl, dopisek(z))).collect(), lista })
    }
    /// Czy wszystkie są już w tym, co ma program ligi, i to z tymi samymi rzeczami: po nowej wersji gry rady bywają inne.
    pub fn sa_w(&self, zapisane: &Value) -> bool {
        let rzeczy = |z: &Value| z["blocks"].as_array().into_iter().flatten().flat_map(|b| b["items"].as_array().into_iter().flatten()).map(|i| i["id"].clone()).collect::<Vec<_>>();
        let nasze = |z: &Value| zapisane["itemSets"].as_array().is_some_and(|v| v.iter().any(|x| x["uid"] == z["uid"] && rzeczy(x) == rzeczy(z)));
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

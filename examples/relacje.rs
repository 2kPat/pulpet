//! Tabela dla autorów tekstów: kto z kim jaki ma stosunek na początku.
use zwierzak::{gatunki, relacje::*};
fn main() {
    for a in gatunki::gotowe() {
        for w in [Wiez::Przyjaciele, Wiez::Koledzy, Wiez::Znajomi, Wiez::Rywale] {
            let kto: Vec<_> = gatunki::gotowe().filter(|b| wiez(poczatkowa(a.id, b.id)) == w).map(|b| b.id).collect();
            println!("{} {w:?}: {}", a.id, kto.join(" "));
        }
    }
}

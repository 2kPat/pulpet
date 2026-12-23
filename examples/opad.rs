//! Czy opad śniegu zamyka się czysto: `opad` tworzy go i usuwa kilka razy.
use windows::core::w;
use zwierzak::{opad::Opad, silnik::Prostokat};
fn main() {
    for i in 0..3 {
        let mut o = Opad::nowy(w!("STATIC"), &[Prostokat { x0: 0.0, y0: 0.0, x1: 600.0, y1: 400.0 }], 1.0, 1.0).unwrap();
        o.pokaz(true);
        std::thread::sleep(std::time::Duration::from_millis(300));
        println!("{i} usuwam");
        drop(o);
        println!("{i} usunięty");
    }
}

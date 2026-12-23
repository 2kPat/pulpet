//! Pokazuje, co wykrywa `media`: `media [sekundy]`.
use zwierzak::media;
fn main() {
    let ile = std::env::args().nth(1).map_or(20, |x| x.parse().unwrap());
    if std::env::args().nth(2).is_some() {
        println!("{:?}", media::podglad());
        return;
    }
    media::pilnuj();
    for i in 0..ile {
        let g = media::teraz(true, true);
        println!("{i:3}s {:?} tytuł: {} zn. {:?}", g.as_ref().map(|g| g.co), g.as_ref().map_or(0, |g| g.tytul.chars().count()), media::rytm());
        std::thread::sleep(std::time::Duration::from_secs(1));
    }
}

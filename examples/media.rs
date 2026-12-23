//! Pokazuje, co wykrywa `media`: `media [sekundy]`.
use zwierzak::{media, slowa};
fn main() {
    let ile = std::env::args().nth(1).map_or(20, |x| x.parse().unwrap());
    if std::env::args().nth(2).is_some() {
        println!("{:?}", media::podglad());
        return;
    }
    media::pilnuj();
    for i in 0..ile {
        let g = media::teraz(true, true);
        let (rytm, wolno) = (media::rytm(), media::piosenka());
        let (s, sek) = slowa::dla(g.as_ref().filter(|g| g.co == media::Co::Muzyka).map(|g| (g, rytm.is_some() && wolno)));
        let linijka = s.as_ref().zip(sek).and_then(|(s, t)| s.iter().rfind(|l| l.od <= t && t <= l.od + 6.0)).map(|l| l.tekst.chars().count());
        println!("{i:3}s {:?} tytuł: {} zn. {rytm:?} piosenka: {wolno}, słowa: {}, sekunda: {sek:.1?}, linijka: {linijka:?} zn.", g.as_ref().map(|g| g.co), g.as_ref().map_or(0, |g| g.tytul.chars().count()), s.is_some());
        std::thread::sleep(std::time::Duration::from_secs(1));
    }
}

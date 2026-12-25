//! Próba ręczna na prawdziwym pulpicie: stawia ikony na zajętych miejscach, tak jak robił to zwierzak, i sprawdza,
//! czy sprzątanie oddaje CAŁY układ. Nie wypisuje nazw. Zawsze kończy pełnym przywróceniem.
//! Z argumentem `ulozenie` sprawdza zapamiętywanie całego pulpitu: rozrzuca, zapomina, co ruszył, i układa z zapisu.
//! Z argumentem `jedna` przesuwa tylko jedną ikonę na wolne miejsce obok i sprawdza też odpowiedź „Nie”.
use zwierzak::{pulpit::Pulpit, silnik::Swiat};
fn main() {
    unsafe {
        let _ = windows::Win32::UI::HiDpi::SetProcessDpiAwarenessContext(windows::Win32::UI::HiDpi::DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        let _ = windows::Win32::System::Com::CoInitializeEx(None, windows::Win32::System::Com::COINIT_APARTMENTTHREADED);
        // Bez tego widać tylko ikony niezasłonięte przez okna.
        std::env::set_var("ZWIERZAK_PROBA", "1");
    }
    let czekaj = || std::thread::sleep(std::time::Duration::from_millis(1100));
    let miejsca = |p: &mut Pulpit| p.ikony().iter().map(|i| (i.srodek.0 as i32, i.srodek.1 as i32)).collect::<Vec<_>>();
    let mut p = Pulpit::default();
    let start = miejsca(&mut p);
    println!("ikon: {}", start.len());
    if std::env::args().nth(1).as_deref() == Some("jedna") {
        let Some(i) = p.ikony().into_iter().find(|i| i.wolne.1 > 40.0) else { return println!("brak ikony z wolnym miejscem po prawej") };
        let ile = |a: &[(i32, i32)], b: &[(i32, i32)]| a.iter().zip(b).filter(|(a, b)| a != b).count();
        p.ustaw_ikone(i.id, (i.srodek.0 + i.wolne.1.min(110.0), i.srodek.1));
        czekaj();
        println!("coś doszło: {}, psot: {}, ruszonych: {}", p.rozlicz(), p.psoty, p.ruszone.len());
        println!("zmieniło miejsce: {}", ile(&start, &miejsca(&mut p)));
        p.nie_pytaj();
        println!("„Tak” po wcześniejszym „Nie”: {:?}, zmienione dalej: {}", p.ikony_na_miejsce(false), ile(&start, &miejsca(&mut p)));
        println!("z menu: {:?}", p.ikony_na_miejsce(true));
        czekaj();
        println!("nie na swoim miejscu: {}, na liście zostało: {}", ile(&start, &miejsca(&mut p)), p.ruszone.len());
        return;
    }
    let zle = |a: &[(i32, i32)], b: &[(i32, i32)]| a.iter().zip(b).filter(|(a, b)| a != b).count();
    let ulozenie = std::env::args().nth(1).as_deref() == Some("ulozenie");
    if ulozenie {
        println!("zapamiętane: {}", p.zapamietaj_ulozenie());
    }
    for (kto, na) in [(0, 1), (start.len() - 1, 2), (3, start.len() / 2)] {
        let i = p.ikony();
        let cel = i[na].srodek;
        p.ustaw_ikone(i[kto].id, cel);
        czekaj();
    }
    let po = miejsca(&mut p);
    println!("ruszone ręką zwierzaka: 3, a miejsce zmieniło: {}", zle(&start, &po));
    if ulozenie {
        let zapis = serde_json::to_string(&p.zapamietane).unwrap();
        p = Pulpit::nowy(vec![], vec![], serde_json::from_str(&zapis).unwrap(), 0);
        println!("z zapisu: {:?}", p.odloz_wszystko());
    } else {
        println!("(wróciło, nie wróciło) = {:?}", p.ikony_na_miejsce(true));
    }
    czekaj();
    println!("nie na swoim miejscu po sprzątaniu: {}", zle(&start, &miejsca(&mut p)));
}

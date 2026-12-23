//! Dźwięki: krótkie nagrania wkompilowane w program. Każde gra w osobnym wątku, który kończy się razem z nim,
//! więc animacja nigdy nie czeka, a dwa dźwięki mogą brzmieć naraz.
use std::{
    sync::Mutex,
    time::{Duration, Instant},
};
use windows::{
    Win32::Media::Audio::*,
    core::PSTR,
};

const HZ: u32 = 22050;
/// Nagłówek WAV; pliki przygotowuje zawsze to samo narzędzie, a test pilnuje kształtu.
const NAGLOWEK: usize = 44;

macro_rules! nagrania {
    ($($n:ident)*) => { &[$((stringify!($n), include_bytes!(concat!("../dane/dzwieki/", stringify!($n), ".wav")))),*] };
}
/// Gatunek bez nagrania po prostu milczy; nowy plik wystarczy dopisać do tej listy.
static NAGRANIA: &[(&str, &[u8])] = nagrania! {
    pies kot krolik panda zolw pingwin chomik lis jez wiewiorka sowa papuga zaba kaczka swinka koala szop
    wydra aksolotl krowka kapibara slon hipopotam tygrys lew lampart zebra zyrafa nosorozec malpka krokodyl
    pandka leniwiec alpaka kangur lemur surykatka renifer foka pies_radosc kot_radosc krolik_radosc
    panda_radosc zolw_radosc pingwin_radosc chomik_radosc lis_radosc jez_radosc wiewiorka_radosc sowa_radosc
    papuga_radosc zaba_radosc kaczka_radosc swinka_radosc koala_radosc szop_radosc wydra_radosc
    aksolotl_radosc krowka_radosc kapibara_radosc slon_radosc hipopotam_radosc tygrys_radosc lew_radosc
    lampart_radosc zebra_radosc zyrafa_radosc nosorozec_radosc malpka_radosc krokodyl_radosc pandka_radosc
    leniwiec_radosc alpaka_radosc kangur_radosc lemur_radosc surykatka_radosc renifer_radosc foka_radosc
    zadowolenie ziewanie snieg_z_okna rozpad_balwana gumka dzwoneczki prezent sukces ojej mruczenie chrupanie
    chlipanie toczenie_kuli chrapanie skok ladowanie sniezka dymek tup misio fenek smok dino jednorozec kucyk
    owieczka bobr kurczak mysz misio_radosc fenek_radosc smok_radosc dino_radosc jednorozec_radosc
    kucyk_radosc owieczka_radosc bobr_radosc kurczak_radosc mysz_radosc
};
/// Te przy głaskaniu mruczą, reszta wzdycha z zadowolenia.
const MRUCZA: [&str; 9] = ["kot", "tygrys", "lew", "lampart", "krolik", "swinka", "szop", "lemur", "kapibara"];

/// Nagranie o tej nazwie; „glos”, „radosc” i „glaskanie” zależą od gatunku.
pub fn plik(nazwa: &str, gatunek: &str) -> Option<&'static (&'static str, &'static [u8])> {
    let radosc = format!("{gatunek}_radosc");
    let nazwa = match nazwa {
        "glos" => gatunek,
        "radosc" => &radosc,
        "glaskanie" if MRUCZA.contains(&gatunek) => "mruczenie",
        "glaskanie" => "zadowolenie",
        n => n,
    };
    NAGRANIA.iter().find(|n| n.0 == nazwa)
}

/// Co gra i do kiedy.
static GRA: Mutex<Vec<(&str, Instant)>> = Mutex::new(vec![]);

/// Gra nagranie, jeśli to samo już nie brzmi i nie ma tłoku. Wraca od razu.
pub fn zagraj(nazwa: &str, gatunek: &str, glosnosc: u32) {
    let Some((klucz, wav)) = plik(nazwa, gatunek) else { return };
    let probki = sciszone(&wav[NAGLOWEK..], glosnosc);
    let dl = Duration::from_secs_f32(probki.len() as f32 / HZ as f32);
    {
        let (mut gra, teraz) = (GRA.lock().unwrap(), Instant::now());
        gra.retain(|g| g.1 > teraz);
        if gra.len() >= 3 || gra.iter().any(|g| g.0 == *klucz) {
            return;
        }
        gra.push((klucz, teraz + dl.max(Duration::from_millis(300))));
    }
    let _ = std::thread::Builder::new().spawn(move || odtworz(probki, dl));
}
/// Ucho słyszy głośność nieliniowo, stąd potęga: w połowie suwaka jest mniej więcej o połowę ciszej.
fn sciszone(dane: &[u8], glosnosc: u32) -> Vec<i16> {
    let k = (glosnosc.min(100) as f32 / 100.0).powf(1.5);
    dane.chunks_exact(2).map(|b| (i16::from_le_bytes([b[0], b[1]]) as f32 * k) as i16).collect()
}
/// Zwraca, czy system przyjął dźwięk; bez głośników po prostu jest cicho.
fn odtworz(mut probki: Vec<i16>, dl: Duration) -> bool {
    let format = WAVEFORMATEX { wFormatTag: WAVE_FORMAT_PCM as u16, nChannels: 1, nSamplesPerSec: HZ, nAvgBytesPerSec: HZ * 2, nBlockAlign: 2, wBitsPerSample: 16, cbSize: 0 };
    let mut h = HWAVEOUT::default();
    let mut n = WAVEHDR { lpData: PSTR(probki.as_mut_ptr().cast()), dwBufferLength: probki.len() as u32 * 2, ..Default::default() };
    let ile = size_of::<WAVEHDR>() as u32;
    unsafe {
        if waveOutOpen(Some(&mut h), WAVE_MAPPER, &format, None, None, CALLBACK_NULL) != 0 {
            return false;
        }
        let gra = waveOutPrepareHeader(h, &mut n, ile) == 0 && waveOutWrite(h, &mut n, ile) == 0;
        if gra {
            std::thread::sleep(dl + Duration::from_millis(250));
        }
        waveOutReset(h);
        waveOutUnprepareHeader(h, &mut n, ile);
        waveOutClose(h);
        gra
    }
}

#[cfg(test)]
mod testy {
    use super::*;
    #[test]
    fn nagrania_maja_wlasciwy_format_i_sa_na_liscie() {
        let mut razem = 0;
        for (n, w) in NAGRANIA {
            assert_eq!((&w[..4], &w[36..40], u16::from_le_bytes([w[22], w[23]]), u32::from_le_bytes([w[24], w[25], w[26], w[27]]), w[34]), (&b"RIFF"[..], &b"data"[..], 1, HZ, 16), "{n}");
            razem += w.len();
        }
        assert!(razem < 5_000_000);
        let pliki = std::fs::read_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/dane/dzwieki")).unwrap().flatten().filter(|p| p.path().extension().is_some_and(|e| e == "wav")).count();
        assert_eq!(pliki, NAGRANIA.len());
        assert!(plik("glos", "wombat").is_none() && plik("glaskanie", "kot").unwrap().0 == "mruczenie");
    }
    #[test]
    fn glosnosc_przeskalowuje_probki() {
        let d: Vec<u8> = [10000i16, -10000].iter().flat_map(|p| p.to_le_bytes()).collect();
        assert_eq!(sciszone(&d, 100), [10000, -10000]);
        assert_eq!(sciszone(&d, 0), [0, 0]);
        assert!((3000..4000).contains(&sciszone(&d, 50)[0]));
    }
    /// Gra samą ciszę, żeby sprawdzić drogę do głośników bez hałasu: `cargo test -- --ignored cisza`.
    #[test]
    #[ignore]
    fn cisza_dochodzi_do_glosnikow() {
        assert!(odtworz(vec![0; 2205], Duration::from_millis(100)));
    }
}

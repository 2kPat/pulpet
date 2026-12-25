//! Czyta na głos słowo, które widzi obok siebie na ekranie: literuje je i mówi, co o nim myśli.
//! Czytaniem zajmuje się sam Windows na tym komputerze. Obraz ma wielkość małej kartki, zostaje w pamięci i od razu znika.
use crate::{jezyk::en, plotno::P};
use windows::{
    Graphics::Imaging::{BitmapPixelFormat, SoftwareBitmap},
    Media::Ocr::OcrEngine,
    Storage::Streams::DataWriter,
    Win32::{Graphics::Gdi::*, System::Com::{COINIT_MULTITHREADED, CoInitializeEx}},
};

/// Najczęstsze tematy: sekcja w `dane/ogolne.txt` i początki słów; spacja na końcu = całe słowo.
const TEMATY: [(&str, &[&str]); 9] = [
    ("slowo_jedzenie", &["pizz", "obiad", "śniadan", "kolacj", "ciast", "czekolad", "lody ", "zup", "kanapk", "chleb", "owoc", "kawa ", "kawy ", "kawę ", "herbat", "przepis", "smacz", "restaurac", "burger", "makaron", "food", "coffee", "cake", "lunch", "dinner"]),
    ("slowo_zwierze", &["kot ", "kota ", "koty ", "kotek", "pies ", "psa ", "psy ", "piesek", "zwierz", "ptak", "koń ", "ryba", "rybk", "krow", "królik", "chomik", "mysz", "niedźwied", "tygrys", "lew ", "małp", "animal", "puppy", "kitten", "bird"]),
    ("slowo_praca", &["prac", "biur", "raport", "faktur", "projekt", "spotkan", "klient", "umow", "zadani", "termin", "firm", "szef", "office", "report", "meeting", "project", "invoice", "deadline"]),
    ("slowo_wolne", &["wakacj", "urlop", "weekend", "ferie", "wolne", "odpocz", "sobot", "niedziel", "holiday", "vacation", "relax", "wycieczk", "święt"]),
    ("slowo_pieniadze", &["pieniąd", "pieniędz", "złoty", "złot", "cena", "ceny", "koszt", "płatno", "zapłac", "promocj", "rabat", "sklep", "kupon", "money", "price", "sale ", "shop", "cash"]),
    ("slowo_dom", &["dom ", "domu ", "domek", "mieszkan", "pokój", "kuchni", "łazienk", "kanap", "łóżk", "ogród", "ogrod", "rodzin", "home ", "house", "family", "garden"]),
    ("slowo_pogoda", &["pogod", "deszcz", "śnieg", "słońc", "słonec", "burz", "wiatr", "mróz", "chmur", "temperatur", "weather", "rain", "snow", "sunny", "storm"]),
    ("slowo_gra", &["gra ", "gry ", "grę ", "gracz", "mecz", "wygran", "przegran", "poziom", "turniej", "game", "player", "level", "score", "match"]),
    ("slowo_milosc", &["miłoś", "kocha", "serc", "przyjaźń", "przyjaci", "przytul", "buzia", "całus", "love", "heart", "friend"]),
];
const TEMATY_EN: [(&str, &[&str]); 9] = [
    ("slowo_jedzenie", &["food", "pizz", "coffee", "cake", "breakfast", "lunch", "dinner", "supper", "burger", "cookie", "chocolat", "sandwich", "pasta", "cheese", "recipe", "restaurant", "snack", "fruit", "bread", "soup ", "soups ", "dessert", "delicious", "tasty", "yummy", "pancake", "bacon", "candy"]),
    ("slowo_zwierze", &["animal", "puppy", "puppies", "kitten", "kitty", "cats ", "dogs ", "bird", "fish ", "fishes", "horse", "rabbit", "bunny", "hamster", "tiger", "lion ", "lions ", "monkey", "bears ", "cows ", "duck ", "ducks ", "penguin", "elephant", "turtle", "wildlife", "pets "]),
    ("slowo_praca", &["work ", "works ", "working", "worker", "jobs ", "office ", "offices ", "report", "meeting", "project", "invoice", "deadline", "business", "client", "task ", "tasks ", "contract", "boss ", "manager", "schedule", "spreadsheet", "colleague", "company", "career"]),
    ("slowo_wolne", &["holiday", "vacation", "relax", "weekend", "trip ", "trips ", "travel", "friday", "saturday", "sunday", "beach", "getaway"]),
    ("slowo_pieniadze", &["money", "price", "sale ", "sales ", "shop", "cash", "discount", "coupon", "cost ", "costs ", "paid ", "payment", "bank ", "banks ", "dollar", "budget", "cheap", "store ", "stores ", "wallet"]),
    ("slowo_dom", &["home ", "homes ", "house", "family", "families", "garden", "kitchen", "bathroom", "bedroom", "sofa ", "couch", "room ", "rooms ", "apartment", "cozy ", "pillow", "blanket"]),
    ("slowo_pogoda", &["weather", "rain ", "rainy", "raining", "snow", "sunny", "sunshine", "storm", "cloud", "wind ", "windy", "foggy", "thunder", "forecast", "temperature", "umbrella"]),
    ("slowo_gra", &["game", "gaming", "player", "playing", "level", "score", "match ", "matches ", "tournament", "winner", "victory", "puzzle"]),
    ("slowo_milosc", &["love", "heart", "friend", "hugs ", "kiss ", "kisses ", "valentine", "darling", "romantic", "romance", "wedding"]),
];
pub fn temat(slowo: &str) -> Option<&'static str> {
    let s = format!("{} ", slowo.to_lowercase());
    if en() { &TEMATY_EN } else { &TEMATY }.iter().find(|t| t.1.iter().any(|p| s.starts_with(p))).map(|t| t.0)
}

/// Czegoś takiego lepiej nie czytać na głos przy ludziach.
const BRZYDKIE: [&str; 62] = [
    "kurw", "chuj", "huj", "pierd", "pierdo", "jeb", "pizd", "cip", "dziwk", "dup", "seks", "porn", "kutas", "fiut", "cwel", "pedal", "pedał", "szmat", "ruch", "gwalt", "gwałt", "gown", "gówn", "gowien", "gówien", "sra", "zdzir", "nazi",
    "hitler", "fuck", "shit", "bitch", "cunt", "nigg", "sex", "dick", "slut", "whore", "cock", "penis", "vagin", "pussy", "rape", "tits", "boob", "asshole", "fag", "nude", "naked", "xxx", "suicid", "cyck", "sperm", "dildo", "burdel", "szczać", "szczyn", "debil", "idiot", "kretyn", "blowjob", "wank",
];
/// To samo dla angielskiego; `W_SRODKU` to kawałki z listy wyżej, które siedzą też w zwykłych słowach („recipe”, „grape”, „peacock”), więc liczy się tylko początek.
const BRZYDKIE_EN: [&str; 17] = ["bastard", "piss", "twat", "orgas", "erotic", "horny", "retard", "fetish", "molest", "incest", "genital", "semen", "tranny", "hooker", "stripper", "kinky", "jerkoff"];
const W_SRODKU: [&str; 4] = ["cip", "dup", "rape", "cock"];
const SMUTNE_EN: [&str; 17] = ["wars ", "grief", "griev", "mourn", "coffin", "cemeter", "tragic", "depress", "violen", "divorc", "illness", "disease", "terroris", "massacre", "corpse", "assault", "injur"];
/// Same w sobie nic nie znaczą, a po angielsku stoją w co drugim miejscu.
const PUSTE_EN: [&str; 48] = [
    "that", "this", "with", "from", "have", "your", "will", "been", "were", "they", "them", "than", "then", "what", "when", "where", "which", "while", "there", "their", "these", "those", "would", "could", "should", "about", "into", "just", "also", "only",
    "some", "such", "very", "more", "most", "much", "many", "each", "does", "here", "over", "upon", "must", "might", "because", "other", "after", "before",
];
/// Z tego nie wypada żartować (początki słów; spacja na końcu = całe słowo).
const SMUTNE: [&str; 38] = [
    "pogrzeb", "nowotw", "rakiem ", "szpital", "wojn", "wojen", "śmier", "umar", "umrz", "umier", "zmar", "chor", "wypad", "zabó", "zabi", "morder", "samobój", "żałob", "trumn", "cmentarz", "tragedi", "ofiar", "depresj", "przemoc", "gwałto", "rozwód",
    "funeral", "cancer", "death", "dead ", "kill", "murder", "died ", "dying", "hospital", "victim", "tumor", "abuse",
];
/// Gdy coś takiego widać obok, nie czyta tam niczego.
fn tajne(slowo: &str) -> bool {
    let s = slowo.to_lowercase();
    if en() && (["credential", "signin", "logon", "username"].iter().any(|t| s.contains(t)) || ["ssn", "otp"].contains(&s.trim_matches(|c: char| !c.is_alphanumeric()))) {
        return true;
    }
    ["hasł", "haseł", "passw", "passcode", "logowani", "zaloguj", "login", "cvv", "cvc", "pesel"].iter().any(|t| s.contains(t)) || s.trim_matches(|c: char| !c.is_alphanumeric()) == "pin"
}
/// Zwykłe słowo, które da się przeliterować: bez cyfr, haseł, adresów i nazw w środku pisanych wielką literą.
pub fn dobre(s: &str) -> Option<String> {
    let s = s.trim_matches(|c: char| ".,;:!?…()[]„”\"'«»-–".contains(c));
    let n = s.chars().count();
    let male = s.to_lowercase();
    let cale = format!("{male} ");
    // „chorus” i „chores” nie mają nic wspólnego z chorobą.
    if SMUTNE.iter().any(|s| cale.starts_with(s) && !(en() && *s == "chor")) || en() && (PUSTE_EN.contains(&male.as_str()) || SMUTNE_EN.iter().any(|s| cale.starts_with(s)) || BRZYDKIE_EN.iter().any(|b| male.contains(b))) {
        return None;
    }
    let samogloski = male.chars().filter(|c| "aeiouyąęó".contains(*c)).count();
    let wielkosc = s.chars().skip(1).all(char::is_lowercase) || s.chars().all(char::is_uppercase);
    // Tylko całe słowa, bo „suk” siedzi w „sukience”, a „zab” w „zabawie”.
    if ["suka", "suko", "suki", "ciota", "cioty", "zabić", "zabij", "śmierć"].contains(&male.as_str()) {
        return None;
    }
    let brzydkie = |b: &&str| if en() && W_SRODKU.contains(b) { male.starts_with(*b) } else { male.contains(*b) };
    // „strength” ma jedną samogłoskę na osiem liter, polskie słowa najwyżej na sześć.
    let gestosc = if en() { 8 } else { 6 };
    ((4..=11).contains(&n) && s.chars().all(|c| c.is_alphabetic() && crate::dymek::zna(c)) && wielkosc && samogloski * gestosc >= n && samogloski < n && !BRZYDKIE.iter().any(brzydkie)).then(|| s.into())
}

/// Szuka w prostokącie słowa, zaczynając od największych liter. Oddaje je razem z miejscem na ekranie.
fn znajdz((x, y): (i32, i32), (w, h): (i32, i32), nasze: &[[i32; 4]]) -> Option<(String, P)> {
    // Mały tekst Windows czyta dużo lepiej, gdy jest powiększony.
    const RAZY: i32 = 2;
    let (sz, wy) = (w * RAZY, h * RAZY);
    let bgra = unsafe {
        let ekran = GetDC(None);
        let dc = CreateCompatibleDC(Some(ekran));
        let info = BITMAPINFO { bmiHeader: BITMAPINFOHEADER { biSize: size_of::<BITMAPINFOHEADER>() as u32, biWidth: sz, biHeight: -wy, biPlanes: 1, biBitCount: 32, ..Default::default() }, ..Default::default() };
        let mut bity = std::ptr::null_mut();
        let v = CreateDIBSection(Some(ekran), &info, DIB_RGB_COLORS, &mut bity, None, 0).ok().and_then(|bmp| {
            let stare = SelectObject(dc, bmp.into());
            SetStretchBltMode(dc, HALFTONE);
            let udane = StretchBlt(dc, 0, 0, sz, wy, Some(ekran), x, y, w, h, SRCCOPY).as_bool();
            let v = std::slice::from_raw_parts(bity as *const u8, (sz * wy * 4) as usize).to_vec();
            SelectObject(dc, stare);
            let _ = DeleteObject(bmp.into());
            udane.then_some(v)
        });
        let _ = DeleteDC(dc);
        ReleaseDC(None, ekran);
        v?
    };
    let czytaj = || -> windows::core::Result<Vec<(f32, String, P)>> {
        let zapis = DataWriter::new()?;
        zapis.WriteBytes(&bgra)?;
        let bmp = SoftwareBitmap::CreateCopyFromBuffer(&zapis.DetachBuffer()?, BitmapPixelFormat::Bgra8, sz, wy)?;
        let mut v = vec![];
        for l in OcrEngine::TryCreateFromUserProfileLanguages()?.RecognizeAsync(&bmp)?.join()?.Lines()? {
            for s in l.Words()? {
                let (r, t) = (s.BoundingRect()?, s.Text()?.to_string_lossy());
                if tajne(&t) {
                    return Ok(vec![]);
                }
                // Ucięte na brzegu kartki przeczytałby źle.
                if let Some(t) = dobre(&t).filter(|_| r.X > 6.0 && r.X + r.Width < sz as f32 - 6.0) {
                    let s = ((x as f32) + (r.X + r.Width / 2.0) / RAZY as f32, y as f32 + (r.Y + r.Height / 2.0) / RAZY as f32);
                    let w_naszym = |o: &[i32; 4]| (o[0]..o[2]).contains(&(s.0 as i32)) && (o[1]..o[3]).contains(&(s.1 as i32));
                    if !nasze.iter().any(w_naszym) {
                        v.push((r.Height, t, s));
                    }
                }
            }
        }
        Ok(v)
    };
    let mut v = czytaj().ok()?;
    // Najpierw słowa, o których ma coś do powiedzenia, potem wyraźniejsze; ale nie zawsze to samo.
    v.sort_by(|a, b| (temat(&b.1).is_some(), b.0).partial_cmp(&(temat(&a.1).is_some(), a.0)).unwrap());
    v.truncate(5);
    fastrand::choice(v).map(|s| (s.1, s.2))
}
/// Czy Windows ma tu rozpoznawanie tekstu dla któregoś z języków użytkownika.
pub fn umie() -> bool {
    static UMIE: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *UMIE.get_or_init(|| OcrEngine::TryCreateFromUserProfileLanguages().is_ok())
}
/// To samo w tle, bo pierwsze czytanie potrafi trwać pół sekundy.
pub fn szukaj(rog: (i32, i32), wymiary: (i32, i32), nasze: Vec<[i32; 4]>) -> std::sync::mpsc::Receiver<Option<(String, P)>> {
    let (daj, wez) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let _ = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
        let _ = daj.send(znajdz(rog, wymiary, &nasze));
    });
    wez
}

#[cfg(test)]
mod testy {
    use super::*;
    #[test]
    fn przy_hasle_niczego_nie_czyta() {
        assert!(["Hasło:", "haseł", "Password", "Zaloguj", "PIN:", "CVV"].iter().all(|s| tajne(s)));
        assert!(["pingwin", "opinia", "Faktura", "wakacje", "hasać"].iter().all(|s| !tajne(s)));
    }
    #[test]
    fn wybiera_zwykle_slowa() {
        for (s, ma_byc) in [("Pizza,", true), ("(wakacje)", true), ("OBIAD", true), ("źdźbło", true), ("hasło123", false), ("kot", false), ("https", false), ("camelCase", false), ("xkcdq", false), ("a.b.c", false), ("Konstantynopol", false), ("kurwa", false), ("Suka", false), ("gówno", false), ("sukienka", true), ("zabawa", true), ("ruchome", false), ("aaaa", false), ("Pogrzeb", false), ("nowotwór", false), ("szpitalu", false), ("wojny", false), ("hospital", false), ("chodnik", true)] {
            assert_eq!(dobre(s).is_some(), ma_byc, "{s}");
        }
        assert_eq!((temat("Pizzeria"), temat("Kotlet"), temat("kot"), temat("stół")), (Some("slowo_jedzenie"), None, Some("slowo_zwierze"), None));
        for (s, _) in TEMATY {
            assert!(TEMATY_EN.iter().any(|t| t.0 == s), "{s}");
            assert!(crate::teksty::sekcja(crate::teksty::OGOLNE, s).len() >= 4, "{s}");
        }
    }
    #[test]
    fn po_angielsku_wybiera_angielskie() {
        crate::jezyk::ustaw("en");
        for (s, ma_byc) in [("Recipe,", true), ("(holiday)", true), ("COFFEE", true), ("strength", true), ("grapes", true), ("peacock", true), ("chorus", true), ("duplicate", false), ("don't", false), ("that", false), ("There", false), ("cat", false), ("https", false), ("report.pdf", false), ("hello123", false), ("iPhone", false), ("shit", false), ("Bastards", false), ("rapes", false), ("kurwa", false), ("funeral", false), ("divorced", false), ("killed", false), ("pogrzeb", false)] {
            assert_eq!(dobre(s).is_some(), ma_byc, "{s}");
        }
        assert_eq!((temat("Recipes"), temat("pies"), temat("works"), temat("Lovely"), temat("table")), (Some("slowo_jedzenie"), None, Some("slowo_praca"), Some("slowo_milosc"), None));
        assert!(["Password", "Username:", "Sign-in", "PIN", "SSN:", "credentials"].iter().filter(|s| tajne(s)).count() == 5 && !tajne("hotpot") && !tajne("spinning"));
    }
}

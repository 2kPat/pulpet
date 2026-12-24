//! Cienka warstwa nad tiny-skia: kształty w układzie 240×240, przekształcenia i przycinanie.
use tiny_skia::{
    Color, FillRule, GradientStop, LineCap, LineJoin, LinearGradient, Mask, Paint, Path, PathBuilder, Pixmap,
    Point, RadialGradient, Shader, SpreadMode, Stroke, Transform,
};

/// Bok płótna zwierzaka i wysokość „podłogi” w jednostkach rysunku.
pub const BOK: f32 = 240.0;
pub const ZIEMIA: f32 = 210.0;

pub type P = (f32, f32);

#[derive(Clone, Copy)]
pub enum Farba {
    Kolor(Color),
    Pion { y0: f32, c0: Color, y1: f32, c1: Color },
    Promien { s: P, r: f32, c0: Color, c1: Color },
}

pub fn kolor(hex: u32, a: f32) -> Color {
    let k = |przes: u32| ((hex >> przes) & 255) as f32 / 255.0;
    Color::from_rgba(k(16), k(8), k(0), a.clamp(0.0, 1.0)).unwrap()
}
impl From<u32> for Farba {
    fn from(hex: u32) -> Self {
        Farba::Kolor(kolor(hex, 1.0))
    }
}
pub fn alfa(hex: u32, a: f32) -> Farba {
    Farba::Kolor(kolor(hex, a))
}
/// Gradient pionowy.
pub fn pion(y0: f32, c0: u32, y1: f32, c1: u32) -> Farba {
    Farba::Pion { y0, c0: kolor(c0, 1.0), y1, c1: kolor(c1, 1.0) }
}
/// Gradient kołowy od środka `s` (c0) do promienia `r` (c1).
pub fn promien(s: P, r: f32, c0: u32, c1: u32) -> Farba {
    Farba::Promien { s, r, c0: kolor(c0, 1.0), c1: kolor(c1, 1.0) }
}
/// Miesza dwa kolory: t=0 daje a, t=1 daje b.
pub fn miks(a: u32, b: u32, t: f32) -> u32 {
    [16, 8, 0].iter().fold(0, |w, &s| {
        let (x, y) = (((a >> s) & 255) as f32, ((b >> s) & 255) as f32);
        w | (((x + (y - x) * t).round() as u32) << s)
    })
}
/// Cień i światło są ciepłe, żeby kolory nie szarzały.
pub fn ciemniej(k: u32, t: f32) -> u32 {
    miks(k, 0x5A2E3C, t)
}
pub fn jasniej(k: u32, t: f32) -> u32 {
    miks(k, 0xFFF6E4, t)
}
pub fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}
pub fn lerp_p(a: P, b: P, t: f32) -> P {
    (lerp(a.0, b.0, t), lerp(a.1, b.1, t))
}

pub struct Plotno<'a> {
    pm: &'a mut Pixmap,
    t: Transform,
    maska: Option<Mask>,
}

impl<'a> Plotno<'a> {
    pub fn nowe(pm: &'a mut Pixmap, t: Transform) -> Self {
        Plotno { pm, t, maska: None }
    }
    /// Przekształcenia zrobione w środku znikają po wyjściu.
    pub fn grupa(&mut self, f: impl FnOnce(&mut Self)) {
        let t = self.t;
        f(self);
        self.t = t;
    }
    pub fn przesun(&mut self, dx: f32, dy: f32) {
        self.t = self.t.pre_translate(dx, dy);
    }
    pub fn obroc(&mut self, stopnie: f32, cx: f32, cy: f32) {
        self.t = self.t.pre_concat(Transform::from_rotate_at(stopnie, cx, cy));
    }
    pub fn skaluj(&mut self, sx: f32, sy: f32, cx: f32, cy: f32) {
        self.t = self.t.pre_translate(cx, cy).pre_scale(sx, sy).pre_translate(-cx, -cy);
    }
    /// Kolor, który już jest w tym miejscu; `None` poza obrazkiem i tam, gdzie jest przezroczysty.
    pub fn kolor_w(&self, (x, y): P) -> Option<u32> {
        let mut q = tiny_skia::Point::from_xy(x, y);
        self.t.map_point(&mut q);
        let c = self.pm.pixel(q.x.max(0.0) as u32, q.y.max(0.0) as u32).filter(|c| c.alpha() == 255)?;
        Some((c.red() as u32) << 16 | (c.green() as u32) << 8 | c.blue() as u32)
    }
    /// Rysuje `f` przycięte do kształtu.
    pub fn przytnij(&mut self, ksztalt: &Path, f: impl FnOnce(&mut Self)) {
        let stara = self.maska.take();
        let m = match &stara {
            // Zagnieżdżone przycięcie zawęża poprzednie.
            Some(s) => {
                let mut m = s.clone();
                m.intersect_path(ksztalt, FillRule::Winding, true, self.t);
                m
            }
            None => {
                let mut m = Mask::new(self.pm.width(), self.pm.height()).unwrap();
                m.fill_path(ksztalt, FillRule::Winding, true, self.t);
                m
            }
        };
        self.maska = Some(m);
        f(self);
        self.maska = stara;
    }

    pub fn wypelnij(&mut self, sciezka: &Path, farba: impl Into<Farba>) {
        let paint = Paint { shader: cieniowanie(farba.into()), anti_alias: true, ..Default::default() };
        self.pm.fill_path(sciezka, &paint, FillRule::Winding, self.t, self.maska.as_ref());
    }
    pub fn obrysuj(&mut self, sciezka: &Path, grubosc: f32, farba: impl Into<Farba>) {
        let paint = Paint { shader: cieniowanie(farba.into()), anti_alias: true, ..Default::default() };
        let s = Stroke { width: grubosc, line_cap: LineCap::Round, line_join: LineJoin::Round, ..Default::default() };
        self.pm.stroke_path(sciezka, &paint, &s, self.t, self.maska.as_ref());
    }
    pub fn elipsa(&mut self, cx: f32, cy: f32, rx: f32, ry: f32, farba: impl Into<Farba>) {
        if let Some(s) = elipsa(cx, cy, rx, ry) {
            self.wypelnij(&s, farba);
        }
    }
    /// Gładki zamknięty kształt przechodzący przez punkty.
    pub fn plama(&mut self, punkty: &[P], farba: impl Into<Farba>) {
        self.wypelnij(&plama(punkty), farba);
    }
    /// Kształt z wyciętym otworem (np. ściana domku z wejściem).
    pub fn z_otworem(&mut self, zewnatrz: &Path, otwor: &Path, farba: impl Into<Farba>) {
        let mut b = PathBuilder::new();
        b.push_path(zewnatrz);
        b.push_path(otwor);
        let paint = Paint { shader: cieniowanie(farba.into()), anti_alias: true, ..Default::default() };
        self.pm.fill_path(&b.finish().unwrap(), &paint, FillRule::EvenOdd, self.t, self.maska.as_ref());
    }
    /// Gładka linia przez punkty, zaokrąglone końce.
    pub fn linia(&mut self, punkty: &[P], grubosc: f32, farba: impl Into<Farba>) {
        self.obrysuj(&krzywa(punkty, false), grubosc, farba);
    }
}

fn cieniowanie(f: Farba) -> Shader<'static> {
    let stopnie = |a, b| vec![GradientStop::new(0.0, a), GradientStop::new(1.0, b)];
    let (s, zapas) = match f {
        Farba::Kolor(c) => return Shader::SolidColor(c),
        Farba::Pion { y0, c0, y1, c1 } => (
            LinearGradient::new(
                Point::from_xy(0.0, y0),
                Point::from_xy(0.0, y1),
                stopnie(c0, c1),
                SpreadMode::Pad,
                Transform::identity(),
            ),
            c0,
        ),
        Farba::Promien { s, r, c0, c1 } => {
            let s = Point::from_xy(s.0, s.1);
            (RadialGradient::new(s, 0.0, s, r, stopnie(c0, c1), SpreadMode::Pad, Transform::identity()), c0)
        }
    };
    s.unwrap_or(Shader::SolidColor(zapas))
}

pub fn elipsa(cx: f32, cy: f32, rx: f32, ry: f32) -> Option<Path> {
    tiny_skia::Rect::from_xywh(cx - rx, cy - ry, rx * 2.0, ry * 2.0).and_then(PathBuilder::from_oval)
}
/// Prostokąt z rogami o promieniu `r`, podany środkiem i połową boków.
pub fn prostokat(cx: f32, cy: f32, rx: f32, ry: f32, r: f32) -> Path {
    let r = r.min(rx).min(ry);
    let (k, l, p, g, d) = (r * 0.4477, cx - rx, cx + rx, cy - ry, cy + ry);
    let mut b = tiny_skia::PathBuilder::new();
    b.move_to(l + r, g);
    b.line_to(p - r, g);
    b.cubic_to(p - k, g, p, g + k, p, g + r);
    b.line_to(p, d - r);
    b.cubic_to(p, d - k, p - k, d, p - r, d);
    b.line_to(l + r, d);
    b.cubic_to(l + k, d, l, d - k, l, d - r);
    b.line_to(l, g + r);
    b.cubic_to(l, g + k, l + k, g, l + r, g);
    b.close();
    b.finish().unwrap()
}
/// Wielokąt o prostych bokach.
pub fn wielokat(punkty: &[P]) -> Path {
    let mut b = PathBuilder::new();
    b.move_to(punkty[0].0, punkty[0].1);
    for q in &punkty[1..] {
        b.line_to(q.0, q.1);
    }
    b.close();
    b.finish().unwrap()
}
pub fn plama(punkty: &[P]) -> Path {
    krzywa(punkty, true)
}
/// Catmull-Rom zamieniony na krzywe Béziera.
fn krzywa(p: &[P], zamknieta: bool) -> Path {
    let n = p.len() as isize;
    let w = |i: isize| p[(if zamknieta { i.rem_euclid(n) } else { i.clamp(0, n - 1) }) as usize];
    let mut b = PathBuilder::new();
    b.move_to(p[0].0, p[0].1);
    for i in 0..(if zamknieta { n } else { n - 1 }) {
        let (a, s, k, d) = (w(i - 1), w(i), w(i + 1), w(i + 2));
        b.cubic_to(
            s.0 + (k.0 - a.0) / 6.0,
            s.1 + (k.1 - a.1) / 6.0,
            k.0 - (d.0 - s.0) / 6.0,
            k.1 - (d.1 - s.1) / 6.0,
            k.0,
            k.1,
        );
    }
    if zamknieta {
        b.close();
    }
    // Zdegenerowany kształt znika z rysunku, zamiast wyłączyć program.
    b.finish().unwrap_or_else(|| PathBuilder::from_circle(-9999.0, -9999.0, 1.0).unwrap())
}
/// Punkty pomiędzy dwiema pozami tego samego kształtu.
pub fn miedzy<const N: usize>(a: &[P; N], b: &[P; N], t: f32) -> [P; N] {
    std::array::from_fn(|i| lerp_p(a[i], b[i], t))
}

/// Jasna obwódka jak na naklejce: zwierzak jest widoczny na każdej tapecie.
pub fn naklejka(pm: &Pixmap, grubosc: f32) -> Pixmap {
    let (w, h) = (pm.width() as usize, pm.height() as usize);
    let krycie: Vec<u8> = pm.pixels().iter().map(|q| q.alpha()).collect();
    let mut obwodka = krycie.clone();
    for i in 0..20 {
        let (s, c) = (i as f32 / 20.0 * std::f32::consts::TAU).sin_cos();
        let (dx, dy) = ((c * grubosc).round() as isize, (s * grubosc).round() as isize);
        let ile = w - dx.unsigned_abs().min(w);
        let (z, d) = ((-dx).max(0) as usize, dx.max(0) as usize);
        for y in dy.max(0) as usize..(h as isize + dy.min(0)).max(0) as usize {
            let zrodlo = (y as isize - dy) as usize * w + z;
            for (o, k) in obwodka[y * w + d..][..ile].iter_mut().zip(&krycie[zrodlo..][..ile]) {
                *o = (*o).max(*k);
            }
        }
    }
    let mut wynik = pm.clone();
    for (q, o) in wynik.pixels_mut().iter_mut().zip(obwodka) {
        if o > q.alpha() {
            // Biel pod spodem: tyle, ile rysunek jeszcze nie zakrył.
            let biel = (o as u16 * (255 - q.alpha() as u16) / 255) as u8;
            let f = |k: u8| k.saturating_add(biel);
            let a = f(q.alpha());
            *q = tiny_skia::PremultipliedColorU8::from_rgba(f(q.red()).min(a), f(q.green()).min(a), f(q.blue()).min(a), a).unwrap();
        }
    }
    wynik
}

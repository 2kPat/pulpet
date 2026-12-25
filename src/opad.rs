//! Padający śnieg rysowany przez kartę graficzną (DirectComposition): raz ustawiony, spada sam,
//! bez udziału procesora i bez przesuwania okien.
use crate::{silnik::Prostokat, snieg};
use windows::{
    Win32::{
        Foundation::*,
        Graphics::{
            Direct3D::{D3D_DRIVER_TYPE_HARDWARE, D3D_DRIVER_TYPE_WARP},
            Direct3D11::*,
            DirectComposition::*,
            Dxgi::{Common::*, IDXGIDevice},
        },
        UI::WindowsAndMessaging::*,
    },
    core::{Interface, PCWSTR, Result, w},
};

pub struct Opad {
    h: HWND,
    u: IDCompositionDevice,
    // Cel musi żyć tak długo jak okno, inaczej obraz znika.
    _cel: IDCompositionTarget,
    ekrany: Vec<Prostokat>,
    /// Płatki osobno dla każdego monitora i czy tam padają.
    korzen: IDCompositionVisual,
    warstwy: Vec<(IDCompositionVisual, bool)>,
    gestosc: f32,
    widoczny: bool,
}
/// Karta graficzna do śniegu. Otwiera się ponad 0,1 s, więc w osobnym wątku, żeby zwierzak przy tym nie stawał.
pub struct Karta(ID3D11Device, ID3D11DeviceContext);
// Urządzenie D3D11 bez flagi SINGLETHREADED wolno podać innemu wątkowi, a tu używa go zawsze tylko jeden.
unsafe impl Send for Karta {}
impl Karta {
    pub fn w_tle() -> std::thread::JoinHandle<Option<Karta>> {
        std::thread::spawn(|| {
            [D3D_DRIVER_TYPE_HARDWARE, D3D_DRIVER_TYPE_WARP].into_iter().find_map(|rodzaj| {
                let (mut d3d, mut kontekst) = (None, None);
                unsafe { D3D11CreateDevice(None, rodzaj, HMODULE::default(), D3D11_CREATE_DEVICE_BGRA_SUPPORT, None, D3D11_SDK_VERSION, Some(&mut d3d), None, Some(&mut kontekst)) }.ok()?;
                Some(Karta(d3d?, kontekst?))
            })
        })
    }
}
impl Drop for Opad {
    fn drop(&mut self) {
        let _ = unsafe { DestroyWindow(self.h) };
    }
}
impl Opad {
    pub fn nowy(Karta(d3d, kontekst): Karta, klasa: PCWSTR, ekrany: &[Prostokat], dpi: f32, gestosc: f32) -> Result<Self> {
        let brzeg = |f: fn(f32, f32) -> f32, k: fn(&Prostokat) -> f32| ekrany.iter().map(k).reduce(f).unwrap_or(0.0);
        let (x0, y0) = (brzeg(f32::min, |e| e.x0), brzeg(f32::min, |e| e.y0));
        let (x1, y1) = (brzeg(f32::max, |e| e.x1), brzeg(f32::max, |e| e.y1));
        unsafe {
            let u: IDCompositionDevice = DCompositionCreateDevice(&d3d.cast::<IDXGIDevice>()?)?;
            let korzen = u.CreateVisual()?;
            // Kliknięcia przechodzą przez śnieg na wylot.
            let styl = WS_EX_NOREDIRECTIONBITMAP | WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE;
            let h = CreateWindowExW(styl, klasa, w!("Platki"), WS_POPUP, x0 as i32, y0 as i32, (x1 - x0) as i32, (y1 - y0) as i32, None, None, None, None)?;
            let cel = SetLayeredWindowAttributes(h, COLORREF(0), 255, LWA_ALPHA).and_then(|_| u.CreateTargetForHwnd(h, true)).inspect_err(|_| {
                let _ = DestroyWindow(h);
            })?;
            let mut wynik = Opad { h, korzen, u, _cel: cel, ekrany: ekrany.to_vec(), warstwy: vec![], gestosc, widoczny: false };
            let u = wynik.u.clone();

            let mut obrazki = vec![];
            for bok in [7.0, 9.0, 14.0, 18.0] {
                let bok = (bok * dpi).round() as u32;
                let pow = u.CreateSurface(bok, bok, DXGI_FORMAT_B8G8R8A8_UNORM, DXGI_ALPHA_MODE_PREMULTIPLIED)?;
                let mut o = POINT::default();
                let t: ID3D11Texture2D = pow.BeginDraw(None, &mut o)?;
                let bgra: Vec<u8> = snieg::platek(bok, 0.0).data().chunks_exact(4).flat_map(|q| [q[2], q[1], q[0], q[3]]).collect();
                let (x, y) = (o.x as u32, o.y as u32);
                let gdzie = D3D11_BOX { left: x, top: y, front: 0, right: x + bok, bottom: y + bok, back: 1 };
                kontekst.UpdateSubresource(&t, 0, Some(&gdzie), bgra.as_ptr() as _, bok * 4, 0);
                pow.EndDraw()?;
                obrazki.push((bok as f32, pow));
            }
            for e in ekrany {
                let warstwa = u.CreateVisual()?;
                let ile = ((e.x1 - e.x0) / (56.0 * dpi) * gestosc) as usize;
                for i in 0..ile {
                    let (bok, obraz) = &obrazki[fastrand::usize(..4)];
                    let v = u.CreateVisual()?;
                    v.SetContent(obraz)?;
                    let predkosc = (20.0 + bok / dpi * 2.4) * dpi;
                    let (gora, dol) = (e.y0 - y0 - bok, e.y1 - y0);
                    // Pierwszy raz zaczyna w losowym miejscu, potem zawsze od góry.
                    let start = gora + fastrand::f32() * (dol - gora);
                    let (t1, t) = ((dol - start) / predkosc, (dol - gora) / predkosc);
                    let y = u.CreateAnimation()?;
                    y.AddCubic(0.0, start, predkosc, 0.0, 0.0)?;
                    y.AddCubic(t1 as f64, gora, predkosc, 0.0, 0.0)?;
                    y.AddRepeat((t1 + t) as f64, t as f64)?;
                    v.SetOffsetY(&y)?;
                    let x = u.CreateAnimation()?;
                    let srodek = e.x0 - x0 + (i as f32 + fastrand::f32()) / ile as f32 * (e.x1 - e.x0);
                    x.AddSinusoidal(0.0, srodek, (10.0 + 16.0 * fastrand::f32()) * dpi, 0.08 + 0.1 * fastrand::f32(), 360.0 * fastrand::f32())?;
                    v.SetOffsetX(&x)?;
                    if *bok > 11.0 * dpi {
                        let (o, k) = (u.CreateRotateTransform()?, u.CreateAnimation()?);
                        k.AddCubic(0.0, 0.0, 25.0 + 40.0 * fastrand::f32(), 0.0, 0.0)?;
                        o.SetAngle(&k)?;
                        o.SetCenterX2(bok / 2.0)?;
                        o.SetCenterY2(bok / 2.0)?;
                        v.SetTransform(&o)?;
                    }
                    warstwa.AddVisual(&v, false, None::<&IDCompositionVisual>)?;
                }
                wynik.korzen.AddVisual(&warstwa, false, None::<&IDCompositionVisual>)?;
                wynik.warstwy.push((warstwa, true));
            }
            wynik._cel.SetRoot(&wynik.korzen)?;
            wynik.u.Commit()?;
            Ok(wynik)
        }
    }
    pub fn pokaz(&mut self, tak: bool) {
        if self.widoczny != tak {
            self.widoczny = tak;
            let _ = unsafe { ShowWindow(self.h, if tak { SW_SHOWNOACTIVATE } else { SW_HIDE }) };
        }
    }
    /// Na monitorze z filmem albo grą na cały ekran nie pada.
    pub fn omin(&mut self, zakryte: &[bool]) {
        let mut zmiana = false;
        for ((w, pada), zakryty) in self.warstwy.iter_mut().zip(zakryte) {
            if *pada == *zakryty {
                (*pada, zmiana) = (!zakryty, true);
                let _ = unsafe { if *zakryty { self.korzen.RemoveVisual(&*w) } else { self.korzen.AddVisual(&*w, false, None::<&IDCompositionVisual>) } };
            }
        }
        if zmiana {
            let _ = unsafe { self.u.Commit() };
        }
    }
    /// Po zmianie monitorów, ilości śniegu albo resecie karty graficznej trzeba zbudować opad od nowa.
    pub fn aktualny(&self, ekrany: &[Prostokat], gestosc: f32) -> bool {
        self.ekrany == ekrany && self.gestosc == gestosc && unsafe { self.u.CheckDeviceState() }.is_ok_and(|b| b.as_bool())
    }
}

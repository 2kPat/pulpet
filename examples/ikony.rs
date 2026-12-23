//! Położenia ikon pulpitu, do porównania przed i po psotach: `ZWIERZAK_PROBA=1 ikony`.
use zwierzak::{pulpit::Pulpit, silnik::Swiat};
fn main() {
    let _ = unsafe { windows::Win32::System::Com::CoInitialize(None) };
    println!("{:?}", Pulpit::nowy(vec![]).ikony().iter().map(|i| (i.srodek.0 as i32, i.srodek.1 as i32)).collect::<Vec<_>>());
}

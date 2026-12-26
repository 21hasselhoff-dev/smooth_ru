//! Keyboard layouts: which one the window in front types in, and which ones Windows has.
use windows::core::HSTRING;
use windows::Win32::Foundation::*;
use windows::Win32::Globalization::*;
use windows::Win32::System::Threading::GetCurrentThreadId;
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::WindowsAndMessaging::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Layout {
    /// The three letters Windows shows for it in the tray.
    pub code: String,
    /// The name of its language, the way Windows says it.
    pub name: String,
}

/// The layout of the thread that owns the window in front.
fn in_front() -> HKL {
    unsafe {
        let h = GetForegroundWindow();
        let thread = if h.0.is_null() { 0 } else { GetWindowThreadProcessId(h, None) };
        GetKeyboardLayout(if thread == 0 { GetCurrentThreadId() } else { thread })
    }
}

fn list() -> Vec<HKL> {
    unsafe {
        let n = GetKeyboardLayoutList(None);
        if n <= 0 {
            return vec![];
        }
        let mut v = vec![HKL(std::ptr::null_mut()); n as usize];
        let m = GetKeyboardLayoutList(Some(&mut v));
        v.truncate(m.max(0) as usize);
        v
    }
}

/// The layout the window in front is typing in.
pub fn active() -> Layout {
    layout(in_front())
}

/// The layouts the user can switch between, in the order Windows keeps them.
pub fn installed() -> Vec<Layout> {
    let mut out: Vec<Layout> = vec![];
    for h in list() {
        let l = layout(h);
        if !out.contains(&l) {
            out.push(l);
        }
    }
    out
}

/// Change the window in front to the next layout of those installed.
pub fn next() {
    let all = list();
    if all.len() < 2 {
        return;
    }
    unsafe {
        let cur = in_front();
        let i = all.iter().position(|h| h.0 == cur.0).unwrap_or(0);
        let h = GetForegroundWindow();
        if !h.0.is_null() {
            let _ = PostMessageW(Some(h), WM_INPUTLANGCHANGEREQUEST, WPARAM(0), LPARAM(all[(i + 1) % all.len()].0 as isize));
        }
    }
}

fn layout(hkl: HKL) -> Layout {
    let langid = (hkl.0 as usize & 0xffff) as u32;
    let primary = langid & 0x3ff;
    unsafe {
        let mut buf = [0u16; 128];
        let n = LCIDToLocaleName(langid, Some(&mut buf), 0);
        let locale = if n > 0 { String::from_utf16_lossy(&buf[..(n as usize).saturating_sub(1).min(buf.len())]) } else { String::new() };
        let mut name = [0u16; 128];
        let m = if locale.is_empty() { 0 } else { GetLocaleInfoEx(&HSTRING::from(locale.as_str()), LOCALE_SLOCALIZEDDISPLAYNAME, Some(&mut name)) };
        let name = if m > 0 { String::from_utf16_lossy(&name[..(m as usize).saturating_sub(1).min(name.len())]) } else { locale.clone() };
        Layout { code: code(primary, &locale), name }
    }
}

/// The three letters of a language in the tray of Windows.
fn code(primary: u32, locale: &str) -> String {
    let c = match primary {
        0x01 => "ARA",
        0x02 => "BGR",
        0x07 => "DEU",
        0x08 => "ELL",
        0x09 => "ENG",
        0x0a => "ESP",
        0x0b => "FIN",
        0x0c => "FRA",
        0x0d => "HEB",
        0x0e => "HUN",
        0x10 => "ITA",
        0x11 => "JPN",
        0x12 => "KOR",
        0x13 => "NLD",
        0x14 => "NOR",
        0x15 => "POL",
        0x16 => "POR",
        0x18 => "RON",
        0x19 => "РУС",
        0x1a => "HRV",
        0x1b => "SLK",
        0x1c => "ALB",
        0x1d => "SWE",
        0x1e => "THA",
        0x1f => "TUR",
        0x21 => "IND",
        0x22 => "УКР",
        0x23 => "BLR",
        0x24 => "SLV",
        0x25 => "EST",
        0x26 => "LAV",
        0x27 => "LIT",
        0x29 => "FAS",
        0x2a => "VIE",
        0x2b => "ARM",
        0x2c => "AZE",
        0x2d => "BAS",
        0x2f => "MKD",
        0x36 => "AFR",
        0x37 => "GEO",
        0x39 => "HIN",
        0x3a => "MLT",
        0x3e => "MSA",
        0x3f => "ҚАЗ",
        0x40 => "KYR",
        0x42 => "UZB",
        0x43 => "TAT",
        0x44 => "BNG",
        0x46 => "GUJ",
        0x47 => "TAM",
        0x49 => "TEL",
        0x4a => "KAN",
        0x4e => "MAR",
        0x50 => "MNG",
        0x52 => "WEL",
        0x56 => "GAL",
        0x5b => "SIN",
        _ => return locale.split('-').next().unwrap_or("").to_uppercase(),
    };
    c.into()
}

#[cfg(test)]
mod tests {
    #[test]
    fn codes_for_common_languages() {
        assert_eq!(super::code(0x09, "en-US"), "ENG");
        assert_eq!(super::code(0x19, "ru-RU"), "РУС");
        assert_eq!(super::code(0x15, "pl-PL"), "POL");
        assert_eq!(super::code(0x22, "uk-UA"), "УКР");
        assert_eq!(super::code(0x99, "cs-CZ"), "CS");
    }
    #[test]
    fn this_computer_has_a_layout_in_front() {
        let l = super::active();
        assert!(!l.name.is_empty(), "{l:?}");
        assert!(!l.code.is_empty(), "{l:?}");
        assert!(!super::installed().is_empty());
    }
}

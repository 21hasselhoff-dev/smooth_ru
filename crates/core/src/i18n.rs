//! English is the source language; the key is the English text itself.
use crate::config::Lang;
use std::collections::HashMap;
use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::OnceLock;

static LANG: AtomicU8 = AtomicU8::new(0);

pub fn set_lang(lang: Lang) {
    LANG.store(
        match lang {
            Lang::Ru => 1,
            Lang::En | Lang::Auto => 0,
        },
        Ordering::Relaxed,
    );
}
pub fn lang() -> Lang {
    match LANG.load(Ordering::Relaxed) {
        1 => Lang::Ru,
        _ => Lang::En,
    }
}
/// Language code for services that speak several languages, like Open-Meteo.
pub fn code() -> &'static str {
    match lang() {
        Lang::Ru => "ru",
        _ => "en",
    }
}
/// Russian writes a comma in decimal numbers.
pub fn comma() -> bool {
    lang() == Lang::Ru
}
pub fn russian() -> bool {
    lang() == Lang::Ru
}

fn ru_table() -> &'static HashMap<&'static str, &'static str> {
    static RU: OnceLock<HashMap<&'static str, &'static str>> = OnceLock::new();
    RU.get_or_init(|| include_str!("ru.txt").lines().filter_map(|l| l.split_once(" = ")).collect())
}

pub fn tr(en: &'static str) -> &'static str {
    match lang() {
        Lang::Ru => ru_table().get(en).copied().unwrap_or(en),
        Lang::En | Lang::Auto => en,
    }
}
/// Whether every language has this text: English is the source, so only Russian can be missing.
pub fn known(en: &str) -> bool {
    ru_table().contains_key(en)
}

/// `n` of something, with the plural forms of the current language:
/// `plural(5, "app", "apps", ["приложение", "приложения", "приложений"])`.
pub fn plural(n: u64, one: &str, many: &str, ru: [&str; 3]) -> String {
    let word = match lang() {
        Lang::Ru => match (n % 10, n % 100) {
            (1, t) if t != 11 => ru[0],
            (2..=4, t) if !(12..=14).contains(&t) => ru[1],
            _ => ru[2],
        },
        Lang::En | Lang::Auto => {
            if n == 1 {
                one
            } else {
                many
            }
        }
    };
    format!("{n} {word}")
}

const MONTHS: [&str; 12] = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];
const MONTHS_RU: [&str; 12] = ["января", "февраля", "марта", "апреля", "мая", "июня", "июля", "августа", "сентября", "октября", "ноября", "декабря"];
const MONTHS_RU_NOM: [&str; 12] = ["Январь", "Февраль", "Март", "Апрель", "Май", "Июнь", "Июль", "Август", "Сентябрь", "Октябрь", "Ноябрь", "Декабрь"];
const DAYS: [&str; 7] = ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday"];
const DAYS_RU: [&str; 7] = ["понедельник", "вторник", "среда", "четверг", "пятница", "суббота", "воскресенье"];
const SHORT_RU: [&str; 7] = ["пн", "вт", "ср", "чт", "пт", "сб", "вс"];

pub fn weekday(w: usize) -> &'static str {
    match lang() {
        Lang::Ru => DAYS_RU[w % 7],
        Lang::En | Lang::Auto => DAYS[w % 7],
    }
}
pub fn weekday_short(w: usize) -> &'static str {
    match lang() {
        Lang::Ru => SHORT_RU[w % 7],
        Lang::En | Lang::Auto => &DAYS[w % 7][..3],
    }
}
pub fn month(m: u8) -> &'static str {
    let i = (m.max(1) as usize - 1) % 12;
    match lang() {
        Lang::Ru => MONTHS_RU_NOM[i],
        Lang::En | Lang::Auto => MONTHS[i],
    }
}
/// Russian names of days are written small, but not at the beginning of a line.
pub fn capital(s: &str) -> String {
    let mut c = s.chars();
    c.next().map_or(String::new(), |f| f.to_uppercase().collect::<String>() + c.as_str())
}
/// `Thursday, December 24` / `четверг, 24 декабря`.
pub fn long_date(d: crate::date::Date) -> String {
    let i = (d.m.max(1) as usize - 1) % 12;
    match lang() {
        Lang::Ru => format!("{}, {} {}", weekday(d.weekday()), d.d, MONTHS_RU[i]),
        Lang::En | Lang::Auto => format!("{}, {} {}", weekday(d.weekday()), MONTHS[i], d.d),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// `set_lang` is one global for the whole process; these tests take turns on it.
    static ONE_AT_A_TIME: std::sync::Mutex<()> = std::sync::Mutex::new(());
    #[test]
    fn plurals_and_dates() {
        let _guard = ONE_AT_A_TIME.lock().unwrap_or_else(|e| e.into_inner());
        set_lang(Lang::En);
        let r = ["файл", "файла", "файлов"];
        let f = |n| plural(n, "file", "files", r);
        assert_eq!((f(1), f(2), f(11), f(21)), ("1 file".into(), "2 files".into(), "11 files".into(), "21 files".into()));
        assert_eq!(long_date(crate::date::Date::new(2026, 12, 24)), "Thursday, December 24");
        assert_eq!((weekday_short(0), month(12), tr("Settings"), code(), comma()), ("Mon", "December", "Settings", "en", false));
        set_lang(Lang::Ru);
        assert_eq!((0..7).map(|d| capital(weekday(d))).collect::<String>(), "ПонедельникВторникСредаЧетвергПятницаСубботаВоскресенье");
        assert_eq!(long_date(crate::date::Date::new(2026, 12, 24)), "четверг, 24 декабря");
        assert_eq!((weekday_short(0), month(12)), ("пн", "Декабрь"));
        assert_eq!((tr("Settings"), code(), comma()), ("Настройки", "ru", true));
        set_lang(Lang::Auto);
        assert_eq!(lang(), Lang::En);
        assert_eq!(f(1), "1 file");
    }
    /// Boundary numbers: ends in 1, but not 11; 12–14 take the many form; 21, 101, 121 are singular again.
    #[test]
    fn plural_boundaries() {
        let _guard = ONE_AT_A_TIME.lock().unwrap_or_else(|e| e.into_inner());
        let r = ["файл", "файла", "файлов"];
        set_lang(Lang::En);
        assert_eq!(plural(1, "file", "files", r), "1 file");
        for n in [0, 2, 5, 11, 12, 14, 21, 22, 25, 101, 111, 121] {
            assert_eq!(plural(n, "file", "files", r), format!("{n} files"));
        }
        set_lang(Lang::Ru);
        let f = |n| plural(n, "file", "files", r).split_once(' ').unwrap().1.to_string();
        let cases = [
            (1, "файл"),
            (2, "файла"),
            (5, "файлов"),
            (11, "файлов"),
            (21, "файл"),
            (22, "файла"),
            (25, "файлов"),
            (101, "файл"),
            (111, "файлов"),
            (121, "файл"),
            (0, "файлов"),
            (12, "файлов"),
            (14, "файлов"),
        ];
        for (n, want) in cases {
            assert_eq!(f(n), want, "{n}");
        }
        set_lang(Lang::En);
    }
    /// English and Auto need no translation table at all, and Russian must actually have the text.
    #[test]
    fn english_and_auto_need_no_polish_table() {
        let _guard = ONE_AT_A_TIME.lock().unwrap_or_else(|e| e.into_inner());
        assert!(!std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/pl.txt").exists());
        set_lang(Lang::En);
        assert_eq!((tr("Settings"), tr("A text no table has")), ("Settings", "A text no table has"));
        set_lang(Lang::Auto);
        assert_eq!((tr("Settings"), tr("A text no table has")), ("Settings", "A text no table has"));
        set_lang(Lang::Ru);
        assert_eq!(tr("Settings"), "Настройки");
        assert_eq!(tr("A text no table has"), "A text no table has");
        assert!(known("Settings"));
        assert!(!known("A text no table has"));
        assert!(!std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/pl.txt").exists());
        set_lang(Lang::En);
    }
}

use std::cell::RefCell;
use std::collections::HashMap;
use std::collections::hash_map::Entry;

use gpui::SharedString;
use icu_calendar::{Date as IcuDate, Gregorian, types::Weekday};
use icu_datetime::{FixedCalendarDateTimeFormatter, fieldsets};
use icu_locale_core::Locale;

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub(crate) enum DateFormatKind {
    DateShort,
    DateMedium,
    DateLong,
    WeekdayShort,
    MonthLong,
    YearMedium,
    DayShort,
}

enum CachedFormatter {
    Date(FixedCalendarDateTimeFormatter<Gregorian, fieldsets::YMD>),
    Weekday(FixedCalendarDateTimeFormatter<Gregorian, fieldsets::E>),
    Month(FixedCalendarDateTimeFormatter<Gregorian, fieldsets::M>),
    Year(FixedCalendarDateTimeFormatter<Gregorian, fieldsets::Y>),
    Day(FixedCalendarDateTimeFormatter<Gregorian, fieldsets::D>),
}

impl CachedFormatter {
    fn try_new(kind: DateFormatKind, locale: &Locale) -> Option<Self> {
        let prefs = locale.clone().into();
        Some(match kind {
            DateFormatKind::DateShort => Self::Date(
                FixedCalendarDateTimeFormatter::try_new(prefs, fieldsets::YMD::short()).ok()?,
            ),
            DateFormatKind::DateMedium => Self::Date(
                FixedCalendarDateTimeFormatter::try_new(prefs, fieldsets::YMD::medium()).ok()?,
            ),
            DateFormatKind::DateLong => Self::Date(
                FixedCalendarDateTimeFormatter::try_new(prefs, fieldsets::YMD::long()).ok()?,
            ),
            DateFormatKind::WeekdayShort => Self::Weekday(
                FixedCalendarDateTimeFormatter::try_new(prefs, fieldsets::E::short()).ok()?,
            ),
            DateFormatKind::MonthLong => Self::Month(
                FixedCalendarDateTimeFormatter::try_new(prefs, fieldsets::M::long()).ok()?,
            ),
            DateFormatKind::YearMedium => Self::Year(
                FixedCalendarDateTimeFormatter::try_new(prefs, fieldsets::Y::medium()).ok()?,
            ),
            DateFormatKind::DayShort => Self::Day(
                FixedCalendarDateTimeFormatter::try_new(prefs, fieldsets::D::short()).ok()?,
            ),
        })
    }

    fn format_date(&self, date: &IcuDate<Gregorian>) -> Option<String> {
        match self {
            Self::Date(formatter) => Some(formatter.format(date).to_string()),
            Self::Month(formatter) => Some(formatter.format(date).to_string()),
            Self::Year(formatter) => Some(formatter.format(date).to_string()),
            Self::Day(formatter) => Some(formatter.format(date).to_string()),
            Self::Weekday(_) => None,
        }
    }

    fn format_weekday(&self, weekday: Weekday) -> Option<String> {
        match self {
            Self::Weekday(formatter) => Some(formatter.format(&weekday).to_string()),
            _ => None,
        }
    }
}

const LOCALE_CAPACITY: usize = 16;
const TEXT_CAPACITY: usize = 512;

struct CachedKind {
    formatter: CachedFormatter,
    texts: HashMap<(i32, u8, u8), SharedString>,
}

impl CachedKind {
    fn text(
        &mut self,
        key: (i32, u8, u8),
        format: impl FnOnce(&CachedFormatter) -> Option<String>,
    ) -> Option<SharedString> {
        if let Some(text) = self.texts.get(&key) {
            return Some(text.clone());
        }
        let text = SharedString::from(format(&self.formatter)?);
        if self.texts.len() >= TEXT_CAPACITY {
            self.texts.clear();
        }
        self.texts.insert(key, text.clone());
        Some(text)
    }
}

type FormatterCache = HashMap<Locale, HashMap<DateFormatKind, CachedKind>>;

thread_local! {
    static FORMATTER_CACHE: RefCell<FormatterCache> = RefCell::new(HashMap::new());
}

/// Formats a Gregorian date, or returns `None` when the date does not exist or
/// `locale` has no formatter.
pub(crate) fn format_date(
    kind: DateFormatKind,
    locale: &Locale,
    year: i32,
    month: u8,
    day: u8,
) -> Option<SharedString> {
    FORMATTER_CACHE.with_borrow_mut(|cache| {
        cached_kind(cache, kind, locale)?.text((year, month, day), |formatter| {
            formatter.format_date(&IcuDate::try_new_gregorian(year, month, day).ok()?)
        })
    })
}

pub(crate) fn format_weekday(locale: &Locale, weekday: Weekday) -> Option<SharedString> {
    FORMATTER_CACHE.with_borrow_mut(|cache| {
        cached_kind(cache, DateFormatKind::WeekdayShort, locale)?
            .text((0, 0, weekday as u8), |formatter| {
                formatter.format_weekday(weekday)
            })
    })
}

fn cached_kind<'a>(
    cache: &'a mut FormatterCache,
    kind: DateFormatKind,
    locale: &Locale,
) -> Option<&'a mut CachedKind> {
    if !cache.contains_key(locale) {
        if cache.len() >= LOCALE_CAPACITY {
            cache.clear();
        }
        cache.insert(locale.clone(), HashMap::new());
    }
    match cache.get_mut(locale)?.entry(kind) {
        Entry::Occupied(entry) => Some(entry.into_mut()),
        Entry::Vacant(entry) => Some(entry.insert(CachedKind {
            formatter: CachedFormatter::try_new(kind, locale)?,
            texts: HashMap::new(),
        })),
    }
}

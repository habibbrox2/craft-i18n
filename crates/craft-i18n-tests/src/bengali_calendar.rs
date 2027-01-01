//! Bengali (Bangla) calendar and time helpers.
//!
//! Month names and time expressions for `bn`, `bn-BD` and `bn-IN`. The Gregorian ↔ Bangla
//! date conversion is an approximation (Baishakh 1 ≈ 14 April, Bangla months 30–32 days);
//! it is not an astronomical Bangla calendar.

/// Whether `year` is a leap year in the Gregorian calendar.
fn is_leap_year(year: i32) -> bool {
    (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
}

/// Days in a Gregorian month (1 = January … 12 = December).
fn days_in_gregorian_month(month: i32, year: i32) -> i32 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if is_leap_year(year) => 29,
        2 => 28,
        _ => 0,
    }
}

/// The twelve Bangla months in calendar order (Baishakh = 1 … Chaitra = 12).
const BANGLA_MONTHS: &[&str; 12] = &[
    "বৈশাখ",
    "জ্যৈষ্ঠ",
    "আষাঢ়",
    "শ্রাবণ",
    "ভাদ্র",
    "আশ্বিন",
    "কার্তিক",
    "আগ্রহায়ণ",
    "পৌষ",
    "মাঘ",
    "ফাল্গুন",
    "চৈত্র",
];

/// Romanised Bangla month names, in the same order as [`BANGLA_MONTHS`].
const BANGLA_MONTHS_EN: &[&str; 12] = &[
    "Baishakh",
    "Jaistha",
    "Ashad",
    "Shrabon",
    "Bhadra",
    "Ashwin",
    "Kartik",
    "Agrahayan",
    "Poush",
    "Magh",
    "Falgun",
    "Chaitra",
];

/// A date in the Bangla calendar.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BanglaDate {
    /// Bangla year (e.g. 1431).
    pub bangla_year: i32,
    /// Bangla month name in Bengali script (e.g. "বৈশাখ").
    pub bangla_month: String,
    /// Day of the Bangla month (1-31, or 32 for Chaitra in a Bangla year that spans a
    /// Gregorian leap day).
    pub bangla_day: i32,
}

/// Approximate day of the Gregorian year on which Baishakh 1 falls (14 April).
fn boishakh_day_of_year(year: i32) -> i32 {
    31 + days_in_gregorian_month(2, year) + 31 + 14
}

/// Approximate day of the Bangla year (0-based) at which month `index` begins.
fn month_start_day(index: usize) -> i32 {
    (index as i32 * 365) / 12
}

impl BanglaDate {
    /// Convert a Gregorian date to an approximate Bangla date.
    ///
    /// # Errors
    ///
    /// Returns an error when `month` is outside 1..=12 or `day` is not a day of that month.
    pub fn from_gregorian(year: i32, month: i32, day: i32) -> Result<Self, String> {
        if !(1..=12).contains(&month) {
            return Err(format!("invalid Gregorian month: {month}"));
        }
        let max_day = days_in_gregorian_month(month, year);
        if !(1..=max_day).contains(&day) {
            return Err(format!("invalid Gregorian day: {day}"));
        }

        let mut day_of_year = day;
        for month_before in 1..month {
            day_of_year += days_in_gregorian_month(month_before, year);
        }
        let first_day = boishakh_day_of_year(year);
        let (day_of_bangla_year, bangla_year) = if day_of_year >= first_day {
            (day_of_year - first_day, year - 593)
        } else {
            let previous = year - 1;
            let year_days = 365 + i32::from(is_leap_year(previous));
            let before = day_of_year + year_days - boishakh_day_of_year(previous);
            (before, year - 594)
        };

        // A Bangla year spanning a Gregorian leap day has 366 days; the extra day belongs to
        // Chaitra, the last month.
        let bangla_year_days = 365 + i32::from(is_leap_year(bangla_year + 594));
        let day_of_bangla_year = day_of_bangla_year.min(bangla_year_days - 1);
        let month_index = (((day_of_bangla_year + 1) * 12) / 365).clamp(0, 11) as usize;
        let bangla_day = day_of_bangla_year - month_start_day(month_index) + 1;

        Ok(Self {
            bangla_year,
            bangla_month: BANGLA_MONTHS[month_index].to_owned(),
            bangla_day,
        })
    }

    /// Convert this Bangla date back to an approximate Gregorian `(year, month, day)`.
    ///
    /// # Errors
    ///
    /// Returns an error when `bangla_month` is not one of the twelve Bangla month names or
    /// `bangla_day` is outside the approximate length of that month.
    pub fn to_gregorian(&self) -> Result<(i32, i32, i32), String> {
        let name = self.bangla_month.as_str();
        let Some(month_index) = BANGLA_MONTHS.iter().position(|&m| m == name) else {
            return Err(format!("unknown Bangla month: {name}"));
        };
        let mut month_days = month_start_day(month_index + 1) - month_start_day(month_index);
        if month_index + 1 == BANGLA_MONTHS.len() {
            // Chaitra absorbs the extra day of a Bangla year that spans a Gregorian leap day.
            month_days += i32::from(is_leap_year(self.bangla_year + 594));
        }
        if !(1..=month_days).contains(&self.bangla_day) {
            return Err(format!("invalid Bangla day: {}", self.bangla_day));
        }

        let day_of_bangla_year = month_start_day(month_index) + self.bangla_day - 1;
        let mut year = self.bangla_year + 593;
        let mut day_of_year = boishakh_day_of_year(year) + day_of_bangla_year;
        let year_days = 365 + i32::from(is_leap_year(year));
        if day_of_year > year_days {
            day_of_year -= year_days;
            year += 1;
        }

        for month in 1..=12 {
            let days = days_in_gregorian_month(month, year);
            if day_of_year <= days {
                return Ok((year, month, day_of_year));
            }
            day_of_year -= days;
        }
        Err(format!("invalid day of year: {day_of_year}"))
    }
}

/// A fixed demonstration date: 1 Baishakh 1431 (14 April 2024).
///
/// A real "today" needs a calendar source; this crate has no `chrono` dependency.
#[must_use]
pub fn current_bangla_date() -> BanglaDate {
    BanglaDate {
        bangla_year: 1431,
        bangla_month: BANGLA_MONTHS[0].to_owned(),
        bangla_day: 1,
    }
}

/// Format a Bangla date.
///
/// - `"short"` → `1431-01-01` (year, month number, day)
/// - `"bangla"` → `১ বৈশাখ, ১৪৩১` (Bengali numerals)
/// - anything else, `"full"` included → `1 বৈশাখ, 1431`
#[must_use]
pub fn format_bangla_date(date: &BanglaDate, style: &str) -> String {
    if style == "short" {
        return format!(
            "{}-{:02}-{:02}",
            date.bangla_year,
            month_to_number(&date.bangla_month),
            date.bangla_day
        );
    }
    let written = format!(
        "{} {}, {}",
        date.bangla_day, date.bangla_month, date.bangla_year
    );
    if style == "bangla" {
        crate::bengali::convert_digits_to_bengali(&written)
    } else {
        written
    }
}

/// Convert a Bangla month name in Bengali script to its 1-based number (unknown → 1).
fn month_to_number(month: &str) -> u32 {
    BANGLA_MONTHS
        .iter()
        .position(|&m| m == month)
        .map_or(1, |p| (p + 1) as u32)
}

/// Romanised Bangla month name (1 = Baishakh … 12 = Chaitra; out of range → "Baishakh").
#[must_use]
pub fn bangla_month_name(month: u32) -> &'static str {
    month
        .checked_sub(1)
        .and_then(|i| BANGLA_MONTHS_EN.get(i as usize))
        .copied()
        .unwrap_or("Baishakh")
}

/// Bangla month name in Bengali script (1 = বৈশাখ … 12 = চৈত্র; out of range → "বৈশাখ").
#[must_use]
pub fn bangla_month_script(month: u32) -> &'static str {
    month
        .checked_sub(1)
        .and_then(|i| BANGLA_MONTHS.get(i as usize))
        .copied()
        .unwrap_or("বৈশাখ")
}

/// Format an hour in 24-hour time with a Bengali day period (সকাল, দুপুর, বিকেল, রাত).
#[must_use]
pub fn format_bangla_time_hour(hour: u32, minute: u32) -> String {
    let period = match hour {
        0..=5 => "রাত",
        6..=11 => "সকাল",
        12..=15 => "দুপুর",
        16..=19 => "বিকেল",
        _ => "রাত",
    };
    format!("{hour:02}:{minute:02} {period}")
}

/// Format an hour in 12-hour time with Bengali AM/PM (পূর্বাহ্ণ / অপরাহ্ণ).
#[must_use]
pub fn format_bangla_time_12h(hour: u32, minute: u32) -> String {
    let hour_12 = if hour % 12 == 0 { 12 } else { hour % 12 };
    let am_pm = if hour < 12 {
        "পূর্বাহ্ণ"
    } else {
        "অপরাহ্ণ"
    };
    format!("{hour_12:02}:{minute:02} {am_pm}")
}

/// Relative time expression in Bengali ("today", "yesterday", "tomorrow", "noon", "night").
#[must_use]
pub fn relative_bengali_time(description: &str) -> String {
    let word = match description {
        "today" => "আজ",
        "yesterday" => "গতকাল",
        "tomorrow" => "আগামীকাল",
        "noon" => "দুপুরে",
        "night" => "রাতে",
        _ => description,
    };
    word.to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Gregorian → Bangla → Gregorian, so a failure names the date that broke and why.
    fn round_trip(year: i32, month: i32, day: i32) -> Result<(i32, i32, i32), String> {
        BanglaDate::from_gregorian(year, month, day).and_then(|date| date.to_gregorian())
    }

    #[test]
    fn month_names_are_bengali_script() {
        // Every month name is Bengali script. This file shipped "আशWIN", which renders but is
        // not a Bangla word, so the script is the thing to assert, not the spelling.
        for name in BANGLA_MONTHS {
            assert!(
                name.chars().all(|c| ('\u{0980}'..='\u{09ff}').contains(&c)),
                "{name}"
            );
        }
        for pair in BANGLA_MONTHS.windows(2) {
            assert_ne!(pair[0], pair[1]);
        }
        // The two tables line up, and an index off either end falls back to Baishakh.
        for index in 1..=12 {
            assert!(BANGLA_MONTHS.contains(&bangla_month_script(index)));
            assert_eq!(
                bangla_month_name(index),
                BANGLA_MONTHS_EN[index as usize - 1]
            );
        }
        assert_eq!(bangla_month_script(0), BANGLA_MONTHS[0]);
        assert_eq!(bangla_month_name(13), BANGLA_MONTHS_EN[0]);
    }

    #[test]
    fn round_trip_returns_the_date_it_started_from() {
        for (year, month, day) in [
            (2024, 4, 14),
            (2024, 7, 20),
            (2024, 12, 31),
            (2025, 1, 10),
            (2025, 4, 13),
        ] {
            assert_eq!(round_trip(year, month, day), Ok((year, month, day)));
        }
    }

    #[test]
    fn conversion_rejects_dates_it_cannot_read() {
        // A bad Gregorian day, a bad month, a Bangla day outside the month and a month name
        // that is not in the table all return an error instead of a wrong date.
        assert!(BanglaDate::from_gregorian(2024, 13, 1).is_err());
        assert!(BanglaDate::from_gregorian(2024, 2, 30).is_err());
        let day_zero = BanglaDate {
            bangla_year: 1431,
            bangla_month: "বৈশাখ".to_owned(),
            bangla_day: 0,
        };
        assert!(BanglaDate::to_gregorian(&day_zero).is_err());
        let romanised = BanglaDate {
            bangla_year: 1431,
            bangla_month: "Ashwin".to_owned(),
            bangla_day: 1,
        };
        assert!(BanglaDate::to_gregorian(&romanised).is_err());
    }

    #[test]
    fn every_day_of_a_leap_year_round_trips() {
        // 2024 is a Gregorian leap year, so the Bangla year that starts in it has a 32-day
        // Chaitra; every day of 2023, 2024 and 2025 must survive the round trip.
        for year in [2023, 2024, 2025] {
            for month in 1..=12 {
                for day in 1..=days_in_gregorian_month(month, year) {
                    assert_eq!(
                        round_trip(year, month, day),
                        Ok((year, month, day)),
                        "{year}-{month:02}-{day:02}"
                    );
                }
            }
        }
        // The leap day lands as a 32nd Chaitra, and the next day opens the new Bangla year.
        let chaitra = BanglaDate {
            bangla_year: 1430,
            bangla_month: BANGLA_MONTHS[11].to_owned(),
            bangla_day: 32,
        };
        assert_eq!(BanglaDate::from_gregorian(2024, 4, 13), Ok(chaitra));
        let baishakh = BanglaDate {
            bangla_year: 1431,
            bangla_month: BANGLA_MONTHS[0].to_owned(),
            bangla_day: 1,
        };
        assert_eq!(BanglaDate::from_gregorian(2024, 4, 14), Ok(baishakh));
    }

    #[test]
    fn date_formats_use_bengali_script() {
        let date = current_bangla_date();
        assert_eq!(format_bangla_date(&date, "full"), "1 বৈশাখ, 1431");
        assert_eq!(format_bangla_date(&date, "short"), "1431-01-01");
        assert_eq!(format_bangla_date(&date, "bangla"), "১ বৈশাখ, ১৪৩১");
        // An unknown style falls back to the readable long form, not to a broken pattern.
        assert_eq!(format_bangla_date(&date, "unknown"), "1 বৈশাখ, 1431");
    }

    #[test]
    fn relative_bengali_time_is_bengali() {
        assert_eq!(relative_bengali_time("today"), "আজ");
        assert_eq!(relative_bengali_time("yesterday"), "গতকাল");
        assert_eq!(relative_bengali_time("tomorrow"), "আগামীকাল");
        assert_eq!(relative_bengali_time("noon"), "দুপুরে");
        assert_eq!(relative_bengali_time("night"), "রাতে");
        assert_eq!(relative_bengali_time("other"), "other");
    }

    #[test]
    fn format_bangla_time_uses_periods() {
        assert_eq!(format_bangla_time_hour(14, 30), "14:30 দুপুর");
        assert_eq!(format_bangla_time_hour(8, 5), "08:05 সকাল");
        assert_eq!(format_bangla_time_12h(14, 30), "02:30 অপরাহ্ণ");
        assert_eq!(format_bangla_time_12h(9, 5), "09:05 পূর্বাহ্ণ");
    }
}

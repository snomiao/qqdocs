//! The time and the calendar, without a zone database.
//!
//! `ls --dates` prints a UTC date, which is plain arithmetic. The local day
//! of the call counter is zone.rs's.

use std::time::{SystemTime, UNIX_EPOCH};

/// `Date.now()`
pub fn now_ms() -> Option<f64> {
    SystemTime::now().duration_since(UNIX_EPOCH).ok().map(|since| since.as_millis() as f64)
}

/// `new Date(ms).toISOString().slice(0, 10)` for the years 0000 to 9999.
pub fn utc_date(ms: f64) -> Option<String> {
    if !ms.is_finite() {
        return None;
    }
    let days = (ms.trunc() / 86_400_000.0).floor() as i64;
    // Civil date from days since 1970-01-01 (Howard Hinnant's algorithm).
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let day_of_era = z.rem_euclid(146_097);
    let year_of_era = (day_of_era - day_of_era / 1460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let shifted_month = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * shifted_month + 2) / 5 + 1;
    let month = if shifted_month < 10 { shifted_month + 3 } else { shifted_month - 9 };
    let year = year_of_era + era * 400 + i64::from(month <= 2);
    (0..=9999).contains(&year).then(|| format!("{year:04}-{month:02}-{day:02}"))
}

/// `Date.parse()` of a date as HTTP writes it: `Wed, 21 Oct 2026 07:28:00 GMT`.
pub fn http_date_ms(text: &str) -> Option<f64> {
    let words: Vec<&str> = text.split(' ').collect();
    let [_, day, month, year, time, "GMT"] = words.as_slice() else { return None };
    let number = |text: &str, digits: usize| (text.len() == digits && text.bytes().all(|b| b.is_ascii_digit())).then(|| text.parse::<i64>().ok()).flatten();
    let month = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"].iter().position(|name| name == month)? as i64 + 1;
    let (day, year) = (number(day, 2)?, number(year, 4)?);
    let parts: Vec<i64> = time.split(':').map(|part| number(part, 2)).collect::<Option<_>>()?;
    let [hours, minutes, seconds] = parts.as_slice() else { return None };
    // Days since 1970-01-01 (Howard Hinnant's algorithm).
    let shifted = if month <= 2 { year - 1 } else { year };
    let era = shifted.div_euclid(400);
    let year_of_era = shifted.rem_euclid(400);
    let day_of_year = (153 * ((month + 9) % 12) + 2) / 5 + day - 1;
    let days = era * 146_097 + year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year - 719_468;
    Some((((days * 24 + hours) * 60 + minutes) * 60 + seconds) as f64 * 1000.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn http_dates() {
        assert_eq!(http_date_ms("Thu, 01 Jan 1970 00:00:00 GMT"), Some(0.0));
        assert_eq!(http_date_ms("Thu, 29 Feb 2024 23:59:59 GMT"), Some(1_709_251_199_000.0));
        for other in ["2024-02-29", "Thu, 29 Feb 2024 23:59:59 +0100", "", "Thu, 1 Jan 1970 00:00:00 GMT"] {
            assert_eq!(http_date_ms(other), None, "{other}");
        }
    }

    #[test]
    fn utc_dates() {
        assert_eq!(utc_date(0.0).unwrap(), "1970-01-01");
        assert_eq!(utc_date(-1.0).unwrap(), "1969-12-31");
        assert_eq!(utc_date(951_782_400_000.0).unwrap(), "2000-02-29");
        assert_eq!(utc_date(1_709_251_199_999.0).unwrap(), "2024-02-29");
        assert_eq!(utc_date(253_402_300_799_999.0).unwrap(), "9999-12-31");
        assert_eq!(utc_date(253_402_300_800_000.0), None);
        assert_eq!(utc_date(-62_167_219_200_000.0).unwrap(), "0000-01-01");
        assert_eq!(utc_date(-62_167_219_200_001.0), None);
    }
}

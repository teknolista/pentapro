//! Restricted RFC 3339 timestamps for events and receipts (I6-X-02).
//!
//! The accepted grammar is `YYYY-MM-DD[T ]HH:MM[:SS[.f{1,9}]](Z|±HH:MM|±HHMM|±HH)`.
//! This is intentionally narrower than Python's full `fromisoformat`.

use crate::run_state::{Error, error};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Timestamp {
    pub seconds: i64,
    pub nanos: u32,
}

impl Timestamp {
    #[allow(dead_code)] // Receipts use UTC generation in SL3.
    pub fn now() -> Self {
        let duration = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default();
        Self {
            seconds: duration.as_secs() as i64,
            nanos: duration.subsec_nanos(),
        }
    }

    #[allow(dead_code)] // Receipts use UTC formatting in SL3.
    pub fn format(self) -> String {
        let (year, month, day) = civil_from_days(self.seconds.div_euclid(86_400));
        let day_seconds = self.seconds.rem_euclid(86_400);
        let hour = day_seconds / 3_600;
        let minute = (day_seconds % 3_600) / 60;
        let second = day_seconds % 60;
        let mut out = format!("{year:04}-{month:02}-{day:02}T{hour:02}:{minute:02}:{second:02}");
        if self.nanos > 0 {
            let mut fraction = format!("{:09}", self.nanos);
            while fraction.ends_with('0') {
                fraction.pop();
            }
            out.push('.');
            out.push_str(&fraction);
        }
        out.push_str("+00:00");
        out
    }
}

pub fn parse(value: &str) -> Result<Timestamp, Error> {
    let bytes = value.as_bytes();
    if bytes.len() < 16 || !value.is_ascii() {
        return Err(error("invalid_content", "Invalid ISO 8601 timestamp"));
    }
    let year = number(&value[0..4])? as i32;
    expect(bytes, 4, b'-')?;
    let month = number(&value[5..7])?;
    expect(bytes, 7, b'-')?;
    let day = number(&value[8..10])?;
    if !matches!(bytes[10], b'T' | b' ') {
        return Err(error("invalid_content", "Invalid ISO 8601 timestamp"));
    }
    let hour = number(&value[11..13])?;
    expect(bytes, 13, b':')?;
    let minute = number(&value[14..16])?;
    let mut index = 16;
    let mut second = 0;
    let mut nanos = 0;
    if bytes.get(index) == Some(&b':') {
        let seconds = value
            .get(17..19)
            .ok_or_else(|| error("invalid_content", "Invalid ISO 8601 timestamp"))?;
        second = number(seconds)?;
        index = 19;
        if bytes.get(index) == Some(&b'.') {
            index += 1;
            let start = index;
            while index < bytes.len() && bytes[index].is_ascii_digit() {
                index += 1;
            }
            let digits = index - start;
            if !(1..=9).contains(&digits) {
                return Err(error("invalid_content", "Invalid ISO 8601 fraction"));
            }
            let mut padded = value[start..index].to_owned();
            padded.push_str(&"0".repeat(9 - digits));
            nanos = padded
                .parse()
                .map_err(|_| error("invalid_content", "Invalid timestamp"))?;
        }
    }
    let offset = match bytes.get(index) {
        Some(b'Z') => {
            index += 1;
            0
        }
        Some(sign @ (b'+' | b'-')) => {
            let sign = if *sign == b'-' { -1 } else { 1 };
            index += 1;
            let start = index;
            while index < bytes.len() && (bytes[index].is_ascii_digit() || bytes[index] == b':') {
                index += 1;
            }
            let digits = &value[start..index];
            let (hours, minutes) = match digits.len() {
                2 => (number(digits)?, 0),
                4 => (number(&digits[0..2])?, number(&digits[2..4])?),
                5 if digits.as_bytes()[2] == b':' => {
                    (number(&digits[0..2])?, number(&digits[3..5])?)
                }
                _ => return Err(error("invalid_content", "Invalid timestamp offset")),
            };
            if hours > 23 || minutes > 59 {
                return Err(error("invalid_content", "Invalid timestamp offset"));
            }
            sign * (hours as i64 * 3_600 + minutes as i64 * 60)
        }
        _ => return Err(error("invalid_content", "Timestamp requires an offset")),
    };
    if index != bytes.len() {
        return Err(error("invalid_content", "Trailing timestamp characters"));
    }
    if !(1..=12).contains(&month)
        || day == 0
        || day > days_in_month(year, month)
        || hour > 23
        || minute > 59
        || second > 59
    {
        return Err(error("invalid_content", "Invalid timestamp fields"));
    }
    let days = days_from_civil(year, month, day);
    let seconds = days * 86_400 + hour as i64 * 3_600 + minute as i64 * 60 + second as i64 - offset;
    Ok(Timestamp { seconds, nanos })
}

fn number(value: &str) -> Result<u32, Error> {
    value
        .parse()
        .map_err(|_| error("invalid_content", "Invalid timestamp number"))
}

fn expect(bytes: &[u8], index: usize, byte: u8) -> Result<(), Error> {
    if bytes.get(index) == Some(&byte) {
        Ok(())
    } else {
        Err(error("invalid_content", "Invalid timestamp separator"))
    }
}

fn days_in_month(year: i32, month: u32) -> u32 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if (year % 4 == 0 && year % 100 != 0) || year % 400 == 0 => 29,
        2 => 28,
        _ => 0,
    }
}

fn days_from_civil(year: i32, month: u32, day: u32) -> i64 {
    let year = year - i32::from(month <= 2);
    let era = if year >= 0 { year } else { year - 399 } / 400;
    let yoe = year - era * 400;
    let month = month as i32;
    let doy = (153 * (month + if month > 2 { -3 } else { 9 }) + 2) / 5 + day as i32 - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    (era * 146_097 + doe - 719_468) as i64
}

#[allow(dead_code)] // Used by Timestamp::format in SL3.
fn civil_from_days(days: i64) -> (i32, u32, u32) {
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let mut year = (yoe + era * 400) as i32;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let month = (mp + if mp < 10 { 3 } else { -9 }) as u32;
    if month <= 2 {
        year += 1;
    }
    (year, month, day)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_offsets_and_fractions() {
        let value = parse("2026-12-06T21:00:00.5+00:00").unwrap();
        assert_eq!(value.nanos, 500_000_000);
        assert_eq!(value.format(), "2026-12-06T21:00:00.5+00:00");
        assert!(parse("2026-12-06").is_err());
        assert!(parse("2026-12-06T21:00:00").is_err());
    }

    #[test]
    fn normalizes_offsets() {
        let utc = parse("2026-12-06T21:00:00Z").unwrap();
        let offset = parse("2026-12-06T18:00:00-03:00").unwrap();
        assert_eq!(utc, offset);
    }

    #[test]
    fn malformed_inputs_return_errors_without_panicking() {
        assert!(parse("202é-12-06T21:00:00Z").is_err());
        assert!(parse("2026-12-06T21:00:").is_err());
        assert!(parse("2026-12-06T21:00").is_err());
    }
}

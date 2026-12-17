use std::process::{Command, Stdio};
use std::time::{SystemTime, UNIX_EPOCH};

#[must_use]
pub fn is_a_day(text: &str) -> bool {
    let bytes = text.as_bytes();
    bytes.len() == 10
        && bytes.iter().enumerate().all(|(index, byte)| match index {
            4 | 7 => *byte == b'-',
            _ => byte.is_ascii_digit(),
        })
}

fn is_a_clock(text: &str) -> bool {
    let parts: Vec<&str> = text.split(':').collect();
    matches!(parts.len(), 2 | 3)
        && parts
            .iter()
            .all(|part| part.len() == 2 && part.bytes().all(|byte| byte.is_ascii_digit()))
}

#[must_use]
pub fn is_a_time(text: &str) -> bool {
    text.strip_suffix('Z')
        .and_then(|rest| rest.split_once('T'))
        .is_some_and(|(day, clock)| is_a_day(day) && is_a_clock(clock))
}

#[must_use]
pub fn day_of(seconds: u64) -> String {
    let days = seconds / 86_400 + 719_468;
    let era = days / 146_097;
    let day_of_era = days % 146_097;
    let year_of_era =
        (day_of_era - day_of_era / 1_460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let shifted_month = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * shifted_month + 2) / 5 + 1;
    let month = if shifted_month < 10 {
        shifted_month + 3
    } else {
        shifted_month - 9
    };
    let year = year_of_era + era * 400 + u64::from(month <= 2);
    format!("{year:04}-{month:02}-{day:02}")
}

#[must_use]
pub fn today() -> String {
    let local = Command::new("date")
        .arg("+%Y-%m-%d")
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
        .ok()
        .filter(|output| output.status.success())
        .and_then(|output| String::from_utf8(output.stdout).ok())
        .map(|text| text.trim().to_string())
        .filter(|text| is_a_day(text));
    local.unwrap_or_else(|| {
        let seconds = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |elapsed| elapsed.as_secs());
        day_of(seconds)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_count_of_seconds_gives_its_day() {
        assert_eq!(day_of(0), "1970-01-01");
        assert_eq!(day_of(86_399), "1970-01-01");
        assert_eq!(day_of(86_400), "1970-01-02");
        assert_eq!(day_of(951_782_400), "2000-02-29");
        assert_eq!(day_of(1_709_251_199), "2024-02-29");
        assert_eq!(day_of(1_709_251_200), "2024-03-01");
        assert_eq!(day_of(1_797_033_600), "2026-12-12");
        assert_eq!(day_of(4_102_444_800), "2100-01-01");
        assert_eq!(day_of(4_107_542_400), "2100-03-01");
    }

    #[test]
    fn a_day_is_four_digits_two_digits_and_two_digits() {
        assert!(is_a_day("2026-12-11"));
        for text in [
            "2026-12-1",
            "2026/12/11",
            "20261211",
            "2026-12-111",
            "today",
        ] {
            assert!(!is_a_day(text), "{text}");
        }
    }

    #[test]
    fn a_time_is_a_day_and_a_clock_with_or_without_seconds_in_utc() {
        for text in [
            "2026-12-17T09:09:41Z",
            "2026-12-17T09:09Z",
            "2026-02-30T25:61:00Z",
        ] {
            assert!(is_a_time(text), "{text}");
        }
        for text in [
            "",
            "2026-12-17",
            "2026-12-17T09:09:41",
            "2026-12-17T09:09:41+09:00",
            "2026-12-17 09:09:41Z",
            "2026-12-17T09Z",
            "2026-12-17T09:09:41:00Z",
            "2026-12-17T9:09Z",
            "2026-12-17T09:0aZ",
            "today T09:09Z",
            "2026-12-17T09:09:41Z, or so",
        ] {
            assert!(!is_a_time(text), "{text}");
        }
    }

    #[test]
    fn today_is_a_day() {
        assert!(is_a_day(&today()));
    }
}

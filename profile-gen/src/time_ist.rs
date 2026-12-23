use std::time::{SystemTime, UNIX_EPOCH};

const IST_OFFSET_SECS: i64 = 3 * 3600;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Season {
    Winter,
    Spring,
    Summer,
    Autumn,
}

impl Season {
    pub fn from_month(month: u8) -> Self {
        match month {
            12 | 1 | 2 => Self::Winter,
            3..=5 => Self::Spring,
            6..=8 => Self::Summer,
            _ => Self::Autumn,
        }
    }

    pub fn label_en(self) -> &'static str {
        match self {
            Self::Winter => "WINTER",
            Self::Spring => "SPRING",
            Self::Summer => "SUMMER",
            Self::Autumn => "AUTUMN",
        }
    }

    #[allow(dead_code)]
    pub fn label_tr(self) -> &'static str {
        match self {
            Self::Winter => "KIŞ",
            Self::Spring => "İLKBAHAR",
            Self::Summer => "YAZ",
            Self::Autumn => "SONBAHAR",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IstanbulTime {
    pub year: i32,
    pub month: u8,
    pub day: u8,
    pub hour: u8,
    pub minute: u8,
}

impl IstanbulTime {
    pub fn now() -> Self {
        let secs = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs() as i64)
            .unwrap_or(0);
        Self::from_unix_secs(secs)
    }

    pub fn from_unix_secs(secs: i64) -> Self {
        let local = secs + IST_OFFSET_SECS;
        let days = local.div_euclid(86_400);
        let secs_of_day = local.rem_euclid(86_400);

        let (year, month, day) = civil_from_days(days);
        let hour = (secs_of_day / 3_600) as u8;
        let minute = ((secs_of_day % 3_600) / 60) as u8;

        Self {
            year,
            month,
            day,
            hour,
            minute,
        }
    }

    pub fn season(&self) -> Season {
        Season::from_month(self.month)
    }

    pub fn format_short(&self) -> String {
        format!(
            "{:04}-{:02}-{:02} {:02}:{:02} IST",
            self.year, self.month, self.day, self.hour, self.minute
        )
    }

    pub fn format_clock(&self) -> String {
        format!("{:02}:{:02} IST", self.hour, self.minute)
    }
}

/// Howard Hinnant's exact civil_from_days algorithm (days since 1970-01-01).
fn civil_from_days(z: i64) -> (i32, u8, u8) {
    let z = z + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64; // [0, 146096]
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365; // [0, 399]
    let y = (yoe as i64) + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100); // [0, 365]
    let mp = (5 * doy + 2) / 153; // [0, 11]
    let d = doy - (153 * mp + 2) / 5 + 1; // [1, 31]
    let m = if mp < 10 { mp + 3 } else { mp - 9 }; // [1, 12]
    let year = y + i64::from(m <= 2);
    (year as i32, m as u8, d as u8)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts_known_istanbul_timestamp_2026_12_23() {
        // 2026-12-23T12:30:00Z -> 2026-12-23 15:30 IST (UTC+3)
        let t = IstanbulTime::from_unix_secs(1_798_029_000);
        assert_eq!(t.year, 2026);
        assert_eq!(t.month, 12);
        assert_eq!(t.day, 23);
        assert_eq!(t.hour, 15);
        assert_eq!(t.minute, 30);
        assert_eq!(t.season(), Season::Winter);
        assert_eq!(t.format_short(), "2026-12-23 15:30 IST");
        assert_eq!(t.format_clock(), "15:30 IST");
    }

    #[test]
    fn handles_leap_year_day() {
        // 2024-02-29T12:00:00Z -> 2024-02-29 15:00 IST
        let t = IstanbulTime::from_unix_secs(1_709_208_000);
        assert_eq!(
            (t.year, t.month, t.day, t.hour, t.minute),
            (2024, 2, 29, 15, 0)
        );
        assert_eq!(t.season(), Season::Winter);
    }

    #[test]
    fn handles_midnight_rollover_to_next_day() {
        // 2026-12-23T21:30:00Z -> 2026-12-24 00:30 IST
        let t = IstanbulTime::from_unix_secs(1_798_061_400);
        assert_eq!(
            (t.year, t.month, t.day, t.hour, t.minute),
            (2026, 12, 24, 0, 30)
        );
    }

    #[test]
    fn maps_all_seasons() {
        assert_eq!(Season::from_month(1).label_en(), "WINTER");
        assert_eq!(Season::from_month(4).label_tr(), "İLKBAHAR");
        assert_eq!(Season::from_month(7).label_en(), "SUMMER");
        assert_eq!(Season::from_month(10).label_tr(), "SONBAHAR");
    }
}

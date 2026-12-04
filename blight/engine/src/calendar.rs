pub(crate) fn is_valid_iso_date(value: &str) -> bool {
    let bytes = value.as_bytes();
    if bytes.len() != 10
        || bytes[4] != b'-'
        || bytes[7] != b'-'
        || !bytes
            .iter()
            .enumerate()
            .all(|(index, byte)| matches!(index, 4 | 7) || byte.is_ascii_digit())
    {
        return false;
    }

    let Ok(year) = value[0..4].parse::<u32>() else {
        return false;
    };
    let Ok(month) = value[5..7].parse::<u32>() else {
        return false;
    };
    let Ok(day) = value[8..10].parse::<u32>() else {
        return false;
    };
    if year == 0 || !(1..=12).contains(&month) {
        return false;
    }

    let leap_year = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    let days_in_month = match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if leap_year => 29,
        2 => 28,
        _ => return false,
    };
    (1..=days_in_month).contains(&day)
}

#[cfg(test)]
mod tests {
    use super::is_valid_iso_date;

    #[test]
    fn accepts_valid_calendar_dates_and_gregorian_leap_days() {
        assert!(is_valid_iso_date("2026-12-04"));
        assert!(is_valid_iso_date("2000-02-29"));
        assert!(is_valid_iso_date("2024-02-29"));
        assert!(is_valid_iso_date("2026-04-30"));
    }

    #[test]
    fn rejects_impossible_dates_and_non_leap_centuries() {
        for value in [
            "2026-02-29",
            "1900-02-29",
            "2026-02-30",
            "2026-04-31",
            "2026-13-01",
            "2026-00-10",
            "0000-01-01",
            "2026-12-00",
            "2026-12-32",
            "2026/12/04",
        ] {
            assert!(!is_valid_iso_date(value), "accepted invalid date: {value}");
        }
    }
}

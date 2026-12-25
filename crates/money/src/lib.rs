//! Amounts in cents.

/// The percentage of an amount in cents, rounded to the nearest cent, half away from zero.
pub fn percent(cents: i64, rate: i64) -> i64 {
    let hundredths = cents * rate;
    // The remainder keeps the sign, so dividing it by 50 yields -1, 0 or 1.
    hundredths / 100 + hundredths % 100 / 50
}

#[cfg(test)]
mod tests {
    use super::percent;

    #[test]
    fn exact_percentage() {
        assert_eq!(percent(1000, 13), 130);
    }

    #[test]
    fn rounds_to_nearest_cent_with_half_away_from_zero() {
        assert_eq!(percent(1050, 13), 137);
        assert_eq!(percent(-1050, 13), -137);
        assert_eq!(percent(149, 1), 1);
        assert_eq!(percent(-149, 1), -1);
        assert_eq!(percent(150, 1), 2);
        assert_eq!(percent(-150, 1), -2);
    }
}

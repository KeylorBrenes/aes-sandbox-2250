//! Amounts in cents.

/// The percentage of an amount in cents.
pub fn percent(cents: i64, rate: i64) -> i64 {
    cents * rate / 100
}

#[cfg(test)]
mod tests {
    use super::percent;

    #[test]
    fn exact_percentage() {
        assert_eq!(percent(1000, 13), 130);
    }
}

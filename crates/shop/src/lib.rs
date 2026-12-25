//! The total of a purchase.

/// The amount with a 13 % tax, in cents.
pub fn total(cents: i64) -> i64 {
    cents + money::percent(cents, 13)
}

#[cfg(test)]
mod tests {
    use super::total;

    #[test]
    fn adds_the_tax() {
        assert_eq!(total(1000), 1130);
    }
}

//! Amounts in cents.

/// The percentage of an amount in cents, rounded to the nearest cent, half away from zero.
pub fn percent(cents: i64, rate: i64) -> i64 {
    let hundredths = cents * rate;
    // The remainder keeps the sign, so dividing it by 50 yields -1, 0 or 1.
    hundredths / 100 + hundredths % 100 / 50
}

/// Un importe en céntimos con dos decimales, como `10.50` o `-0.05`.
pub fn format_cents(cents: i64) -> String {
    let sign = if cents < 0 { "-" } else { "" };
    let absolute = cents.unsigned_abs();
    format!("{sign}{}.{:02}", absolute / 100, absolute % 100)
}

#[cfg(test)]
mod tests {
    use super::{format_cents, percent};

    #[test]
    fn muestra_dos_decimales_con_signo() {
        assert_eq!(format_cents(1050), "10.50");
        assert_eq!(format_cents(5), "0.05");
        assert_eq!(format_cents(0), "0.00");
        assert_eq!(format_cents(-5), "-0.05");
        assert_eq!(format_cents(-1050), "-10.50");
    }

    #[test]
    fn el_texto_conserva_el_importe() {
        for cents in (-1000..=1000).chain([i64::MIN, i64::MAX]) {
            let shown = format_cents(cents);
            assert_eq!(shown.find('.'), Some(shown.len() - 3), "{shown}");
            assert_eq!(shown.replace('.', "").parse(), Ok(cents), "{shown}");
        }
    }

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

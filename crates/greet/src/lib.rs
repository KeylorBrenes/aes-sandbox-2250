//! A greeting, unrelated to the amounts.

/// A greeting for a name.
pub fn hello(name: &str) -> String {
    format!("Hola, {name}")
}

#[cfg(test)]
mod tests {
    use super::hello;

    #[test]
    fn greets() {
        assert_eq!(hello("Ana"), "Hola, Ana");
    }
}

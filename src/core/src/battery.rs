//! What a battery can still hold.

/// Below this share of its first capacity a battery counts as worn.
const WORN: u64 = 80;

/// Say how healthy a battery is, from the numbers the kernel gives for it.
///
/// `full` is what it holds now and `design` what it held when it was new.
pub fn health(full: &str, design: &str) -> Option<String> {
    let number = |text: &str| text.trim().parse::<u64>().ok().filter(|n| *n > 0);
    let (full, design) = (number(full)?, number(design)?);
    // A new battery often holds a little more than its maker promised.
    let share = (full.saturating_mul(100) / design).min(100);
    let word = if share < WORN { "Worn" } else { "Good" };
    Some(format!("{word}, holds {share} % of what it did when new"))
}

/// The address of a battery in the service that looks after the power.
pub fn address(name: &str) -> String {
    let letter = |c: char| if c.is_ascii_alphanumeric() { c } else { '_' };
    let name: String = name.chars().map(letter).collect();
    format!("/org/freedesktop/UPower/devices/battery_{name}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn health_is_a_share_of_the_first_capacity() {
        let said = |full, design| health(full, design).unwrap_or_default();
        assert!(said("46500000\n", "50000000\n").starts_with("Good, holds 93 %"));
        assert!(said("39999999", "50000000").starts_with("Worn, holds 79 %"));
        assert!(said("52000000", "50000000").contains("100 %"));
    }

    #[test]
    fn numbers_that_cannot_be_right_say_nothing() {
        for (full, design) in [("", "5"), ("5", "0"), ("0", "5"), ("-5", "5"), ("x", "y")] {
            assert_eq!(health(full, design), None);
        }
    }

    #[test]
    fn the_address_has_no_sign_the_bus_refuses() {
        let wanted = "/org/freedesktop/UPower/devices/battery_macsmc_battery";
        assert_eq!(address("macsmc-battery"), wanted);
    }
}

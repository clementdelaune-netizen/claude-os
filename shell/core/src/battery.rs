//! Batterie : lecture de /sys/class/power_supply/BAT*.

#[derive(Debug, PartialEq)]
pub struct Battery { pub percent: u8, pub charging: bool }

/// Lit (capacity, status) d'un dossier de batterie.
pub fn parse(capacity: &str, status: &str) -> Option<Battery> {
    let percent = capacity.trim().parse::<u8>().ok()?.min(100);
    let s = status.trim();
    Some(Battery { percent, charging: s == "Charging" || s == "Full" })
}

/// Première batterie trouvée sur le PC (None pour un PC de bureau ou un mini PC).
pub fn read() -> Option<Battery> {
    let dir = std::fs::read_dir("/sys/class/power_supply").ok()?;
    for e in dir.flatten() {
        let p = e.path();
        if std::fs::read_to_string(p.join("type")).map(|t| t.trim() == "Battery").unwrap_or(false) {
            let cap = std::fs::read_to_string(p.join("capacity")).ok()?;
            let st = std::fs::read_to_string(p.join("status")).unwrap_or_default();
            return parse(&cap, &st);
        }
    }
    None
}

/// Nom d'icône pour le pourcentage.
pub fn icon(b: &Battery) -> String {
    let lvl = match b.percent { 0..=9 => "empty", 10..=34 => "low", 35..=74 => "good", _ => "full" };
    format!("battery-{lvl}{}-symbolic", if b.charging { "-charging" } else { "" })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn lit() {
        assert_eq!(parse("87\n", "Discharging\n"), Some(Battery { percent: 87, charging: false }));
        assert_eq!(parse("100", "Full"), Some(Battery { percent: 100, charging: true }));
        assert_eq!(parse("abc", "Charging"), None);
        assert_eq!(icon(&Battery { percent: 20, charging: true }), "battery-low-charging-symbolic");
    }
}

/// Sortie de `wpctl get-volume @DEFAULT_AUDIO_SINK@` → (pourcentage, muet).
pub fn parse_wpctl(out: &str) -> Option<(u8, bool)> {
    let rest = out.trim().strip_prefix("Volume:")?.trim();
    let num = rest.split_whitespace().next()?;
    let v: f32 = num.parse().ok()?;
    let pct = (v * 100.0).round().clamp(0.0, 100.0) as u8;
    Some((pct, rest.contains("[MUTED]")))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn parses() {
        assert_eq!(parse_wpctl("Volume: 0.45 [MUTED]\n"), Some((45, true)));
        assert_eq!(parse_wpctl("Volume: 1.00\n"), Some((100, false)));
        assert_eq!(parse_wpctl("Volume: 1.50"), Some((100, false)));
        assert_eq!(parse_wpctl(""), None);
        assert_eq!(parse_wpctl("Couldn't connect to PipeWire"), None);
    }
}

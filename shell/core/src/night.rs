//! Mode nuit (lumière plus chaude) entre deux heures choisies, via wlsunset.

/// "21:30" → Some((21, 30)) ; invalide → None.
pub fn parse_time(s: &str) -> Option<(u8, u8)> {
    let (h, m) = s.trim().split_once(':')?;
    let (h, m): (u8, u8) = (h.parse().ok()?, m.parse().ok()?);
    (h < 24 && m < 60).then_some((h, m))
}
pub fn format_time(h: u8, m: u8) -> String {
    format!("{h:02}:{m:02}")
}
/// Arguments de wlsunset : début = coucher (-s), fin = lever (-S).
pub fn wlsunset_args(start: (u8, u8), end: (u8, u8)) -> Vec<String> {
    ["-s", &format_time(start.0, start.1), "-S", &format_time(end.0, end.1), "-d", "900", "-t", "3800", "-T", "6500"]
        .iter()
        .map(|s| s.to_string())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn times() {
        assert_eq!(parse_time("21:30"), Some((21, 30)));
        assert_eq!(parse_time(" 7:05 "), Some((7, 5)));
        assert_eq!(parse_time("24:00"), None);
        assert_eq!(parse_time("12:60"), None);
        assert_eq!(parse_time("midi"), None);
        assert_eq!(format_time(7, 5), "07:05");
    }
    #[test]
    fn args() {
        assert_eq!(wlsunset_args((21, 0), (7, 30)), vec!["-s", "21:00", "-S", "07:30", "-d", "900", "-t", "3800", "-T", "6500"]);
    }
}

//! Widget météo : lecture des réponses d'Open-Meteo (sans dépendance JSON).

/// Valeur numérique de la clé `key` dans un objet JSON (première occurrence après `after`).
pub fn json_number(json: &str, after: &str, key: &str) -> Option<f64> {
    let start = if after.is_empty() { 0 } else { json.find(after)? + after.len() };
    let rest = &json[start..];
    let pat = format!("\"{key}\":");
    let i = rest.find(&pat)? + pat.len();
    let num: String = rest[i..].trim_start().chars().take_while(|c| c.is_ascii_digit() || matches!(c, '-' | '.' | 'e' | 'E' | '+')).collect();
    num.parse().ok()
}

fn json_string(json: &str, after: &str, key: &str) -> Option<String> {
    let start = if after.is_empty() { 0 } else { json.find(after)? + after.len() };
    let rest = &json[start..];
    let pat = format!("\"{key}\":\"");
    let i = rest.find(&pat)? + pat.len();
    Some(rest[i..].split('"').next()?.to_string())
}
/// Réponse de géocodage → (latitude, longitude, nom).
pub fn parse_geocode(json: &str) -> Option<(f64, f64, String)> {
    let after = "\"results\":[";
    Some((json_number(json, after, "latitude")?, json_number(json, after, "longitude")?, json_string(json, after, "name")?))
}
/// Réponse météo → (température °C, code météo WMO).
pub fn parse_current(json: &str) -> Option<(f64, u32)> {
    let after = "\"current\":{";
    Some((json_number(json, after, "temperature_2m")?, json_number(json, after, "weather_code")? as u32))
}
/// Code WMO → (texte français, icône).
pub fn describe(code: u32) -> (&'static str, &'static str) {
    match code {
        0 => ("Ciel dégagé", "weather-clear-symbolic"),
        1 | 2 => ("Peu nuageux", "weather-few-clouds-symbolic"),
        3 => ("Couvert", "weather-overcast-symbolic"),
        45 | 48 => ("Brouillard", "weather-fog-symbolic"),
        51..=57 => ("Bruine", "weather-showers-scattered-symbolic"),
        61..=67 | 80..=82 => ("Pluie", "weather-showers-symbolic"),
        71..=77 | 85 | 86 => ("Neige", "weather-snow-symbolic"),
        95..=99 => ("Orage", "weather-storm-symbolic"),
        _ => ("—", "weather-severe-alert-symbolic"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const GEO: &str = r#"{"results":[{"id":2988507,"name":"Paris","latitude":48.85341,"longitude":2.3488,"country":"France"}],"generationtime_ms":0.5}"#;
    const CUR: &str = r#"{"latitude":48.86,"current_units":{"temperature_2m":"°C"},"current":{"time":"2026-12-20T19:00","interval":900,"temperature_2m":6.4,"weather_code":61}}"#;
    #[test]
    fn geocode() {
        assert_eq!(parse_geocode(GEO), Some((48.85341, 2.3488, "Paris".to_string())));
        assert_eq!(parse_geocode(r#"{"generationtime_ms":0.2}"#), None);
    }
    #[test]
    fn current() {
        assert_eq!(parse_current(CUR), Some((6.4, 61)));
        assert_eq!(parse_current("{}"), None);
        assert_eq!(parse_current(r#"{"current":{"temperature_2m":-3,"weather_code":0}}"#), Some((-3.0, 0)));
    }
    #[test]
    fn codes() {
        assert_eq!(describe(0).0, "Ciel dégagé");
        assert_eq!(describe(61).0, "Pluie");
        assert_eq!(describe(73).0, "Neige");
        assert_eq!(describe(95).0, "Orage");
        assert_eq!(describe(999).0, "—");
    }
}

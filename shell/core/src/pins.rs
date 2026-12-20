//! Applis épinglées dans la barre du bas.
pub const DEFAULT: &[&str] = &["rustyfiles", "google-chrome", "foot"];

/// "a, b,,c" → ["a","b","c"] sans doublons ; vide → défaut.
pub fn parse(s: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for p in s.split(',').map(str::trim).filter(|p| !p.is_empty()) {
        if !out.iter().any(|o| o == p) {
            out.push(p.to_string());
        }
    }
    if out.is_empty() {
        return DEFAULT.iter().map(|s| s.to_string()).collect();
    }
    out
}
pub fn serialize(p: &[String]) -> String {
    p.join(",")
}
/// Ajoute à la fin, ou retire si déjà présent. Renvoie true si l'appli est maintenant épinglée.
pub fn toggle(p: &mut Vec<String>, id: &str) -> bool {
    if let Some(i) = p.iter().position(|x| x == id) {
        p.remove(i);
        false
    } else {
        p.push(id.to_string());
        true
    }
}
/// Une fenêtre (app_id Wayland) correspond-elle à l'appli `id` ? ex. "com.rustyfiles.linux" ↔ "rustyfiles".
pub fn window_matches(app_id: &str, id: &str) -> bool {
    let (a, id) = (app_id.to_lowercase(), id.to_lowercase());
    if a.is_empty() || id.is_empty() {
        return false;
    }
    a == id || (!id.contains('.') && a.split('.').any(|seg| seg == id))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn parse_and_serialize() {
        assert_eq!(parse(" a, b,,a ,c"), vec!["a", "b", "c"]);
        assert_eq!(parse(""), DEFAULT.iter().map(|s| s.to_string()).collect::<Vec<_>>());
        assert_eq!(serialize(&["a".into(), "b".into()]), "a,b");
    }
    #[test]
    fn toggling() {
        let mut p = vec!["a".to_string()];
        assert!(toggle(&mut p, "b"));
        assert_eq!(p, vec!["a", "b"]);
        assert!(!toggle(&mut p, "a"));
        assert_eq!(p, vec!["b"]);
    }
    #[test]
    fn matching_windows() {
        assert!(window_matches("com.rustyfiles.linux", "rustyfiles"));
        assert!(window_matches("google-chrome", "google-chrome"));
        assert!(window_matches("Google-chrome", "google-chrome"));
        assert!(window_matches("foot", "foot"));
        assert!(window_matches("org.gnome.Loupe", "org.gnome.Loupe"));
        assert!(!window_matches("footclient", "foot"));
        assert!(!window_matches("", "foot"));
        assert!(!window_matches("org.xfce.mousepad", "org.gnome.Loupe"));
    }
}

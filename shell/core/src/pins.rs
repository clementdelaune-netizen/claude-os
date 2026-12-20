//! Applis épinglées dans la barre du bas.
pub const DEFAULT: &[&str] = &["rustyfiles", "google-chrome", "foot"];

/// "a, b,,c" → ["a","b","c"] sans doublons ; vide → liste vide.
pub fn parse(s: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for p in s.split(',').map(str::trim).filter(|p| !p.is_empty()) {
        if !out.iter().any(|o| o == p) {
            out.push(p.to_string());
        }
    }
    out
}

/// Les applis épinglées d'origine (quand la clé n'existe pas encore dans la config).
pub fn defaults() -> Vec<String> {
    DEFAULT.iter().map(|s| s.to_string()).collect()
}

pub fn pin(p: &mut Vec<String>, id: &str) {
    if !p.iter().any(|x| x == id) {
        p.push(id.to_string());
    }
}

pub fn unpin(p: &mut Vec<String>, id: &str) {
    p.retain(|x| x != id);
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
        assert!(parse("").is_empty());
        assert_eq!(defaults(), vec!["rustyfiles", "google-chrome", "foot"]);
        assert_eq!(serialize(&["a".into(), "b".into()]), "a,b");
    }
    #[test]
    fn pin_unpin_explicit() {
        let mut p = vec!["a".to_string()];
        pin(&mut p, "a");
        pin(&mut p, "b");
        assert_eq!(p, vec!["a", "b"]);
        unpin(&mut p, "a");
        unpin(&mut p, "zz");
        assert_eq!(p, vec!["b"]);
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

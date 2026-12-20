//! Historique des notifications : sortie de `makoctl history`.

#[derive(Debug, PartialEq, Clone)]
pub struct Notif { pub app: String, pub summary: String, pub body: String }

pub fn parse_history(out: &str) -> Vec<Notif> {
    let mut v: Vec<Notif> = Vec::new();
    for line in out.lines() {
        if let Some(rest) = line.strip_prefix("Notification ") {
            let summary = rest.split_once(": ").map(|(_, s)| s.trim().to_string()).unwrap_or_default();
            v.push(Notif { app: String::new(), summary, body: String::new() });
        } else if let Some(n) = v.last_mut() {
            let t = line.trim();
            if let Some(a) = t.strip_prefix("App name: ") { n.app = a.to_string(); }
            else if let Some(b) = t.strip_prefix("Body: ") { n.body = b.to_string(); }
        }
    }
    v
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn historique() {
        let out = "Notification 4: Wi-Fi connecté\n  App name: NetworkManager\n  Urgency: normal\nNotification 2: Capture: enregistrée\n  App name: Claude OS\n  Body: Dans Images\n";
        let v = parse_history(out);
        assert_eq!(v.len(), 2);
        assert_eq!(v[0], Notif { app: "NetworkManager".into(), summary: "Wi-Fi connecté".into(), body: String::new() });
        assert_eq!(v[1].summary, "Capture: enregistrée");
        assert_eq!(v[1].body, "Dans Images");
        assert!(parse_history("").is_empty());
    }
}

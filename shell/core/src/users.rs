//! Création de comptes : nom d'utilisateur à partir d'un prénom.

/// « Léa Martin » → « lea-martin ». None si rien d'utilisable.
pub fn login_from_name(name: &str) -> Option<String> {
    let mut out = String::new();
    for c in name.trim().to_lowercase().chars() {
        let c = match c {
            'à' | 'â' | 'ä' | 'á' => 'a', 'é' | 'è' | 'ê' | 'ë' => 'e', 'î' | 'ï' | 'í' => 'i',
            'ô' | 'ö' | 'ó' => 'o', 'ù' | 'û' | 'ü' | 'ú' => 'u', 'ç' => 'c', 'ñ' => 'n', 'ÿ' => 'y',
            c => c,
        };
        if c.is_ascii_lowercase() || c.is_ascii_digit() { out.push(c); }
        else if (c == ' ' || c == '-' || c == '_') && !out.is_empty() && !out.ends_with('-') { out.push('-'); }
    }
    let out = out.trim_end_matches('-').chars().take(30).collect::<String>();
    if out.is_empty() || !out.starts_with(|c: char| c.is_ascii_lowercase()) { return None; }
    if ["root", "claude", "sudo", "admin", "daemon", "nobody"].contains(&out.as_str()) { return None; }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn noms() {
        assert_eq!(login_from_name("Léa"), Some("lea".into()));
        assert_eq!(login_from_name("  Jean Émile "), Some("jean-emile".into()));
        assert_eq!(login_from_name("Zoé'; rm -rf /"), Some("zoe-rm-rf".into()));
        assert_eq!(login_from_name("123"), None);
        assert_eq!(login_from_name(""), None);
        assert_eq!(login_from_name("root"), None);
    }
}

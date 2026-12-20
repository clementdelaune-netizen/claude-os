use crate::apps::App;

/// Minuscules, sans accents.
pub fn normalize(s: &str) -> String {
    s.chars()
        .flat_map(|c| c.to_lowercase())
        .map(|c| match c {
            'à' | 'â' | 'ä' | 'á' | 'ã' => 'a',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'î' | 'ï' | 'í' => 'i',
            'ô' | 'ö' | 'ó' | 'õ' => 'o',
            'ù' | 'û' | 'ü' | 'ú' => 'u',
            'ç' => 'c',
            'ÿ' => 'y',
            'ñ' => 'n',
            c => c,
        })
        .collect()
}

/// Ceux dont le nom commence par la requête d'abord, puis ceux qui la contiennent.
pub fn filter<'a>(apps: &'a [App], q: &str) -> Vec<&'a App> {
    let q = normalize(q.trim());
    if q.is_empty() {
        return apps.iter().collect();
    }
    let (mut first, mut rest) = (Vec::new(), Vec::new());
    for a in apps {
        let n = normalize(&a.name);
        if n.starts_with(&q) {
            first.push(a);
        } else if n.contains(&q) {
            rest.push(a);
        }
    }
    first.extend(rest);
    first
}

#[cfg(test)]
mod tests {
    use super::*;
    fn app(n: &str) -> App { App { id: n.into(), name: n.into(), exec: "x".into(), icon: None, terminal: false } }

    #[test]
    fn case_and_accent_insensitive() {
        let apps = vec![app("Google Chrome"), app("Écran"), app("Fichiers")];
        let r: Vec<_> = filter(&apps, "chro").iter().map(|a| a.name.clone()).collect();
        assert_eq!(r, vec!["Google Chrome"]);
        let r: Vec<_> = filter(&apps, "ECRAN").iter().map(|a| a.name.clone()).collect();
        assert_eq!(r, vec!["Écran"]);
        assert_eq!(filter(&apps, "  ").len(), 3);
        assert!(filter(&apps, "zzz").is_empty());
    }

    #[test]
    fn prefix_matches_first() {
        let apps = vec![app("Moniteur système"), app("Système")];
        let r: Vec<_> = filter(&apps, "syst").iter().map(|a| a.name.clone()).collect();
        assert_eq!(r, vec!["Système", "Moniteur système"]);
    }
}

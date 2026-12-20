//! Recherche de fichiers par nom dans le dossier personnel (barre de recherche).
use std::path::{Path, PathBuf};

/// Cherche les fichiers et dossiers dont le nom contient `q` (sans casse ni accents),
/// en ignorant les dossiers cachés. S'arrête après `limit` résultats ou `max_dirs` dossiers lus.
/// `stop` est consulté à chaque dossier : s'il renvoie true, la recherche s'arrête (recherche remplacée).
pub fn search(root: &Path, q: &str, limit: usize, max_dirs: usize, stop: &dyn Fn() -> bool) -> Vec<PathBuf> {
    let q = crate::search::normalize(q.trim());
    let mut out = Vec::new();
    if q.is_empty() || limit == 0 {
        return out;
    }
    // parcours en largeur : les résultats proches du dossier personnel d'abord
    let mut queue = std::collections::VecDeque::from([root.to_path_buf()]);
    let mut seen_dirs = 0;
    while let Some(dir) = queue.pop_front() {
        seen_dirs += 1;
        if seen_dirs > max_dirs || stop() {
            break;
        }
        let Ok(rd) = std::fs::read_dir(&dir) else { continue };
        let mut entries: Vec<_> = rd.flatten().collect();
        entries.sort_by_key(|e| e.file_name());
        for e in entries {
            let name = e.file_name().to_string_lossy().to_string();
            if name.starts_with('.') {
                continue;
            }
            let path = e.path();
            if crate::search::normalize(&name).contains(&q) {
                out.push(path.clone());
                if out.len() >= limit {
                    return out;
                }
            }
            if e.file_type().map(|t| t.is_dir()).unwrap_or(false) {
                queue.push_back(path);
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn finds_by_name_skips_hidden_and_respects_limit() {
        let d = std::env::temp_dir().join(format!("cs-files-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(d.join("Documents/Écoles")).unwrap();
        std::fs::create_dir_all(d.join(".cache")).unwrap();
        std::fs::write(d.join("Documents/Écoles/rapport-ecole.pdf"), "").unwrap();
        std::fs::write(d.join("Documents/notes.txt"), "").unwrap();
        std::fs::write(d.join(".cache/ecole-cachee.txt"), "").unwrap();
        let mut r: Vec<String> = search(&d, "ECOLE", 10, 100, &|| false).iter().map(|p| p.strip_prefix(&d).unwrap().to_string_lossy().to_string()).collect();
        r.sort();
        assert_eq!(r, vec!["Documents/Écoles", "Documents/Écoles/rapport-ecole.pdf"]);
        assert_eq!(search(&d, "ecole", 1, 100, &|| false).len(), 1);
        assert!(search(&d, " ", 10, 100, &|| false).is_empty());
        assert!(search(&d, "ecole", 10, 100, &|| true).is_empty());
        assert!(search(Path::new("/nexiste/pas"), "x", 10, 100, &|| false).is_empty());
    }
}

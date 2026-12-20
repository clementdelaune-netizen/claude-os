use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct App {
    pub id: String,
    pub name: String,
    pub exec: String,
    pub icon: Option<String>,
    pub terminal: bool,
}

pub fn parse_desktop(text: &str, lang: &str) -> Option<App> {
    let mut in_entry = false;
    let (mut name, mut name_lang, mut exec, mut icon) = (None, None, None, None);
    let mut typ = None;
    let (mut name_region, mut terminal, mut only, mut not, mut try_exec) = (None, false, None, None, None);
    // "fr_FR" → clés Name[fr_FR] puis Name[fr]
    let short = lang.split(['_', '.', '@']).next().unwrap_or(lang);
    let rkey = format!("Name[{}]", lang.split(['.', '@']).next().unwrap_or(lang));
    let lkey = format!("Name[{short}]");
    for line in text.lines() {
        let line = line.trim();
        if line.starts_with('[') {
            in_entry = line == "[Desktop Entry]";
            continue;
        }
        if !in_entry || line.starts_with('#') {
            continue;
        }
        let Some((k, v)) = line.split_once('=') else { continue };
        let (k, v) = (k.trim(), v.trim());
        match k {
            "Name" => name = Some(v.to_string()),
            "Exec" => exec = Some(v.to_string()),
            "Icon" if !v.is_empty() => icon = Some(v.to_string()),
            "Type" => typ = Some(v.to_string()),
            "NoDisplay" | "Hidden" if v.eq_ignore_ascii_case("true") => return None,
            "Terminal" => terminal = v.eq_ignore_ascii_case("true"),
            "OnlyShowIn" => only = Some(v.to_string()),
            "NotShowIn" => not = Some(v.to_string()),
            "TryExec" => try_exec = Some(v.to_string()),
            _ if k == rkey && rkey != lkey => name_region = Some(v.to_string()),
            _ if k == lkey => name_lang = Some(v.to_string()),
            _ => {}
        }
    }
    if typ.as_deref().is_some_and(|t| t != "Application") {
        return None;
    }
    let ours = |list: &str| list.split(';').any(|d| matches!(d.trim().to_ascii_lowercase().as_str(), "labwc" | "wlroots"));
    if only.as_deref().is_some_and(|l| !ours(l)) || not.as_deref().is_some_and(ours) {
        return None;
    }
    if let Some(t) = try_exec {
        if !program_exists(&t) {
            return None;
        }
    }
    Some(App { id: String::new(), name: name_region.or(name_lang).or(name)?, exec: exec?, icon, terminal })
}

fn program_exists(p: &str) -> bool {
    if p.contains('/') {
        return std::path::Path::new(p).exists();
    }
    std::env::var_os("PATH").is_some_and(|path| std::env::split_paths(&path).any(|d| d.join(p).is_file()))
}

/// Les dossiers sont lus dans l'ordre : le premier qui fournit un id gagne.
pub fn load_all(dirs: &[PathBuf], lang: &str) -> Vec<App> {
    let mut out: Vec<App> = Vec::new();
    let mut seen = std::collections::HashSet::new();
    for dir in dirs {
        let Ok(rd) = std::fs::read_dir(dir) else { continue };
        let mut files: Vec<_> = rd.flatten().map(|e| e.path()).collect();
        files.sort();
        for p in files {
            if p.extension().and_then(|e| e.to_str()) != Some("desktop") {
                continue;
            }
            let Some(id) = p.file_stem().and_then(|s| s.to_str()).map(str::to_string) else { continue };
            if seen.contains(&id) {
                continue;
            }
            let Ok(text) = std::fs::read_to_string(&p) else { continue };
            seen.insert(id.clone());
            if let Some(mut app) = parse_desktop(&text, lang) {
                app.id = id;
                out.push(app);
            }
        }
    }
    out.sort_by_key(|a| crate::search::normalize(&a.name));
    out
}

/// Découpe la ligne Exec (guillemets gérés) et retire les codes %f %U etc.
pub fn exec_cmdline(exec: &str) -> Vec<String> {
    let mut args = Vec::new();
    let mut cur = String::new();
    let mut has = false;
    let mut quoted = false;
    let mut chars = exec.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '"' => { quoted = !quoted; has = true; }
            '\\' if quoted => { if let Some(n) = chars.next() { cur.push(n); } }
            ' ' | '\t' if !quoted => {
                if has { args.push(std::mem::take(&mut cur)); has = false; }
            }
            '%' => match chars.next() {
                Some('%') => { cur.push('%'); has = true; }
                Some(_) | None => {}
            },
            _ => { cur.push(c); has = true; }
        }
    }
    if has { args.push(cur); }
    args.retain(|a| !a.is_empty());
    args
}

#[cfg(test)]
mod tests {
    use super::*;

    const CHROME: &str = "[Desktop Entry]\nType=Application\nName=Google Chrome\nName[fr]=Google Chrome (fr)\nExec=/usr/bin/google-chrome-stable %U\nIcon=google-chrome\n\n[Desktop Action new-window]\nName=Nouvelle fenêtre\nExec=/usr/bin/google-chrome-stable --new-window\n";

    #[test]
    fn localized_name_wins_and_actions_ignored() {
        let a = parse_desktop(CHROME, "fr").unwrap();
        assert_eq!(a.name, "Google Chrome (fr)");
        assert_eq!(a.exec, "/usr/bin/google-chrome-stable %U");
        assert_eq!(a.icon.as_deref(), Some("google-chrome"));
    }

    #[test]
    fn falls_back_to_plain_name() {
        let a = parse_desktop("[Desktop Entry]\nName=Foot\nExec=foot\n", "fr").unwrap();
        assert_eq!(a.name, "Foot");
        assert_eq!(a.icon, None);
    }

    #[test]
    fn hidden_or_broken_entries_rejected() {
        assert!(parse_desktop("[Desktop Entry]\nName=X\nExec=x\nNoDisplay=true\n", "fr").is_none());
        assert!(parse_desktop("[Desktop Entry]\nName=X\nExec=x\nHidden=true\n", "fr").is_none());
        assert!(parse_desktop("[Desktop Entry]\nName=X\n", "fr").is_none());
        assert!(parse_desktop("[Desktop Entry]\nExec=x\n", "fr").is_none());
        assert!(parse_desktop("n'importe quoi", "fr").is_none());
        assert!(parse_desktop("[Desktop Entry]\nType=Link\nName=X\nExec=x\n", "fr").is_none());
    }

    #[test]
    fn terminal_and_region_names_and_show_in() {
        let a = parse_desktop("[Desktop Entry]\nName=Htop\nName[fr_FR]=Moniteur\nExec=htop\nTerminal=true\n", "fr_FR").unwrap();
        assert!(a.terminal);
        assert_eq!(a.name, "Moniteur");
        let a = parse_desktop("[Desktop Entry]\nName=X\nName[fr]=Xfr\nExec=x\n", "fr_FR").unwrap();
        assert_eq!(a.name, "Xfr");
        assert!(!a.terminal);
        assert!(parse_desktop("[Desktop Entry]\nName=G\nExec=g\nOnlyShowIn=GNOME;KDE;\n", "fr").is_none());
        assert!(parse_desktop("[Desktop Entry]\nName=G\nExec=g\nOnlyShowIn=GNOME;labwc;\n", "fr").is_some());
        assert!(parse_desktop("[Desktop Entry]\nName=G\nExec=g\nNotShowIn=labwc;\n", "fr").is_none());
        assert!(parse_desktop("[Desktop Entry]\nName=G\nExec=g\nTryExec=/nexiste/pas\n", "fr").is_none());
        assert!(parse_desktop("[Desktop Entry]\nName=G\nExec=g\nTryExec=sh\n", "fr").is_some());
    }

    #[test]
    fn exec_field_codes_removed() {
        assert_eq!(exec_cmdline("/usr/bin/google-chrome-stable %U"), vec!["/usr/bin/google-chrome-stable"]);
        assert_eq!(exec_cmdline("foot -e \"htop -d 5\" %f"), vec!["foot", "-e", "htop -d 5"]);
        assert_eq!(exec_cmdline("app --pct=100%%"), vec!["app", "--pct=100%"]);
    }

    #[test]
    fn load_all_sorts_dedups_and_skips_unreadable() {
        let d1 = std::env::temp_dir().join(format!("cs-a-{}", std::process::id()));
        let d2 = std::env::temp_dir().join(format!("cs-b-{}", std::process::id()));
        std::fs::create_dir_all(&d1).unwrap();
        std::fs::create_dir_all(&d2).unwrap();
        std::fs::write(d1.join("zed.desktop"), "[Desktop Entry]\nName=Zed\nExec=zed\n").unwrap();
        std::fs::write(d1.join("foot.desktop"), "[Desktop Entry]\nName=Terminal perso\nExec=foot\n").unwrap();
        std::fs::write(d2.join("foot.desktop"), "[Desktop Entry]\nName=Terminal système\nExec=foot\n").unwrap();
        std::fs::write(d2.join("bad.desktop"), [0xff, 0xfe, 0x00]).unwrap();
        std::fs::write(d2.join("readme.txt"), "[Desktop Entry]\nName=Pas une appli\nExec=x\n").unwrap();
        let apps = load_all(&[d1.clone(), d2.clone(), PathBuf::from("/nexiste/pas")], "fr");
        let names: Vec<_> = apps.iter().map(|a| a.name.as_str()).collect();
        assert_eq!(names, vec!["Terminal perso", "Zed"]);
        assert_eq!(apps[0].id, "foot");
    }
}

//! ~/.config/claude-shell/config : lignes `clé=valeur`.
use std::path::PathBuf;

#[derive(Clone, Debug)]
pub struct Config {
    pub theme: String,
    pub wallpaper: Option<String>,
    pub pinned: Vec<String>,
}

fn path() -> PathBuf {
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(".config"));
    base.join("claude-shell").join("config")
}

impl Config {
    pub fn load() -> Config {
        let mut c = Config { theme: "dark".into(), wallpaper: None, pinned: claude_core::pins::parse("") };
        if let Ok(t) = std::fs::read_to_string(path()) {
            for l in t.lines() {
                if let Some((k, v)) = l.split_once('=') {
                    match k.trim() {
                        "theme" if v.trim() == "light" || v.trim() == "dark" => c.theme = v.trim().into(),
                        "wallpaper" if !v.trim().is_empty() => c.wallpaper = Some(v.trim().into()),
                        "pinned" => c.pinned = claude_core::pins::parse(v),
                        _ => {}
                    }
                }
            }
        }
        c
    }

    pub fn save(&self) {
        let p = path();
        if let Some(d) = p.parent() {
            let _ = std::fs::create_dir_all(d);
        }
        let mut s = format!("theme={}\npinned={}\n", self.theme, claude_core::pins::serialize(&self.pinned));
        if let Some(w) = &self.wallpaper {
            s.push_str(&format!("wallpaper={w}\n"));
        }
        let _ = std::fs::write(p, s);
    }
}

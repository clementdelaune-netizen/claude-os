//! ~/.config/claude-shell/config : lignes `clé=valeur`.
use std::path::PathBuf;

#[derive(Clone, Debug)]
pub struct Config {
    pub theme: String,
    pub wallpaper: Option<String>,
    pub pinned: Vec<String>,
    pub night: bool,
    pub night_start: (u8, u8),
    pub night_end: (u8, u8),
    pub widgets: Vec<String>,
    pub city: String,
    pub accent: String,
    pub desktop_icons: bool,
    pub dock_autohide: bool,
    /// cacher la barre quand une fenêtre est agrandie (elle revient avec la souris en bas)
    pub dock_smart: bool,
    pub show_battery: bool,
    pub sounds: bool,
    pub startup_sound: bool,
    pub text_scale: u32,
    pub idle_screen: u32,
    pub idle_sleep: u32,
    pub dock_size: String,
    pub startup_apps: Vec<String>,
    pub kb_layout: String,
    pub mouse_speed: i32,
    pub recent: Vec<String>,
    pub dock_top: bool,
    pub corner: u32,
    pub transparency: bool,
    pub font: String,
    pub cursor_theme: String,
    pub cursor_size: u32,
    pub notif_sound: String,
    pub anim_wallpaper: bool,
    pub welcomed: bool,
}

fn path() -> PathBuf {
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(".config"));
    base.join("claude-shell").join("config")
}

impl Config {
    pub fn load() -> Config {
        let mut c = Config { theme: "dark".into(), wallpaper: None, pinned: claude_core::pins::defaults(), night: false, night_start: (21, 0), night_end: (7, 0), widgets: Vec::new(), city: String::new(), accent: "orange".into(), desktop_icons: true, dock_autohide: false, dock_smart: true, sounds: true, startup_sound: true, text_scale: 100, idle_screen: 10, idle_sleep: 0, dock_size: "moyen".into(), startup_apps: Vec::new(), kb_layout: "fr".into(), mouse_speed: 0, recent: Vec::new(), dock_top: false, corner: 14, transparency: false, font: "Inter".into(), cursor_theme: "Adwaita".into(), cursor_size: 24, notif_sound: "message".into(), anim_wallpaper: false, welcomed: false, show_battery: false };
        if let Ok(t) = std::fs::read_to_string(path()) {
            for l in t.lines() {
                if let Some((k, v)) = l.split_once('=') {
                    match k.trim() {
                        "theme" if v.trim() == "light" || v.trim() == "dark" => c.theme = v.trim().into(),
                        "wallpaper" if !v.trim().is_empty() => c.wallpaper = Some(v.trim().into()),
                        "pinned" => c.pinned = claude_core::pins::parse(v),
                        "night" => c.night = v.trim() == "1",
                        "night_start" => if let Some(t) = claude_core::night::parse_time(v) { c.night_start = t },
                        "night_end" => if let Some(t) = claude_core::night::parse_time(v) { c.night_end = t },
                        "widgets" => c.widgets = v.split(',').map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect(),
                        "city" => c.city = v.trim().to_string(),
                        "accent" => c.accent = v.trim().to_string(),
                        "desktop_icons" => c.desktop_icons = v.trim() == "1",
                        "dock_autohide" => c.dock_autohide = v.trim() == "1",
                        "dock_smart" => c.dock_smart = v.trim() == "1",
                        "sounds" => c.sounds = v.trim() == "1",
                        "startup_sound" => c.startup_sound = v.trim() == "1",
                        "text_scale" => if let Ok(n) = v.trim().parse::<u32>() { c.text_scale = n.clamp(80, 200) },
                        "idle_screen" => if let Ok(n) = v.trim().parse() { c.idle_screen = n },
                        "idle_sleep" => if let Ok(n) = v.trim().parse() { c.idle_sleep = n },
                        "dock_size" if ["petit", "moyen", "grand"].contains(&v.trim()) => c.dock_size = v.trim().into(),
                        "startup_apps" => c.startup_apps = v.split(',').map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect(),
                        "kb_layout" if !v.trim().is_empty() && v.trim().chars().all(|ch| ch.is_ascii_alphanumeric() || ch == '_') => c.kb_layout = v.trim().into(),
                        "recent" => c.recent = v.split(',').map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).take(6).collect(),
                        "dock_top" => c.dock_top = v.trim() == "1",
                        "corner" => if let Ok(n) = v.trim().parse::<u32>() { c.corner = n.min(30) },
                        "transparency" => c.transparency = v.trim() == "1",
                        "font" if !v.trim().is_empty() && v.trim().chars().all(|ch| ch.is_ascii_alphanumeric() || " -_".contains(ch)) => c.font = v.trim().into(),
                        "cursor_theme" if !v.trim().is_empty() && v.trim().chars().all(|ch| ch.is_ascii_alphanumeric() || " -_".contains(ch)) => c.cursor_theme = v.trim().into(),
                        "cursor_size" => if let Ok(n) = v.trim().parse::<u32>() { c.cursor_size = n.clamp(16, 96) },
                        "notif_sound" if !v.trim().is_empty() && v.trim().chars().all(|ch| ch.is_ascii_alphanumeric() || " -_".contains(ch)) => c.notif_sound = v.trim().into(),
                        "anim_wallpaper" => c.anim_wallpaper = v.trim() == "1",
                        "welcomed" => c.welcomed = v.trim() == "1",
                        "show_battery" => c.show_battery = v.trim() == "1",
                        "mouse_speed" => if let Ok(n) = v.trim().parse::<i32>() { c.mouse_speed = n.clamp(-10, 10) },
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
        use claude_core::night::format_time;
        let mut s = format!(
            "theme={}\npinned={}\nnight={}\nnight_start={}\nnight_end={}\nwidgets={}\ncity={}\naccent={}\ndesktop_icons={}\ndock_autohide={}\nsounds={}\nstartup_sound={}\n",
            self.theme,
            claude_core::pins::serialize(&self.pinned),
            if self.night { 1 } else { 0 },
            format_time(self.night_start.0, self.night_start.1),
            format_time(self.night_end.0, self.night_end.1),
            self.widgets.join(","),
            self.city.replace('\n', " "),
            self.accent,
            self.desktop_icons as u8,
            self.dock_autohide as u8,
            self.sounds as u8,
            self.startup_sound as u8
        );
        s.push_str(&format!(
            "text_scale={}\nidle_screen={}\nidle_sleep={}\ndock_size={}\nstartup_apps={}\nkb_layout={}\nmouse_speed={}\n",
            self.text_scale, self.idle_screen, self.idle_sleep, self.dock_size, self.startup_apps.join(","), self.kb_layout, self.mouse_speed
        ));
        s.push_str(&format!("recent={}\n", self.recent.join(",")));
        s.push_str(&format!("show_battery={}\n", self.show_battery as u8));
        s.push_str(&format!("dock_smart={}\n", self.dock_smart as u8));
        s.push_str(&format!(
            "dock_top={}\ncorner={}\ntransparency={}\nfont={}\ncursor_theme={}\ncursor_size={}\nnotif_sound={}\nanim_wallpaper={}\nwelcomed={}\n",
            self.dock_top as u8, self.corner, self.transparency as u8, self.font, self.cursor_theme, self.cursor_size, self.notif_sound, self.anim_wallpaper as u8, self.welcomed as u8
        ));
        if let Some(w) = &self.wallpaper {
            s.push_str(&format!("wallpaper={w}\n"));
        }
        // écriture atomique : un fichier temporaire puis renommage
        let tmp = p.with_extension("tmp");
        if std::fs::write(&tmp, s).is_ok() {
            let _ = std::fs::rename(&tmp, &p);
        }
    }
}

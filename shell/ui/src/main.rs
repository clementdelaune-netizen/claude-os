//! claude-shell : le bureau de Claude OS (fond d'écran, dock, menu Démarrer).
mod config;
mod dock;
mod guard;
mod settings;
mod startmenu;
mod toplevels;
mod tray;
mod widgets;
mod util;
mod wallpaper;

use std::cell::RefCell;
use std::rc::Rc;

use gtk::prelude::*;
use gtk::{gdk, gio, glib};

pub struct Shell {
    pub app: gtk::Application,
    pub config: RefCell<config::Config>,
    pub menu: RefCell<Option<startmenu::StartMenu>>,
    pub css: gtk::CssProvider,
    pub wallpaper_pic: RefCell<Option<gtk::Picture>>,
    pub dock_rebuild: RefCell<Option<Rc<dyn Fn()>>>,
    pub settings: RefCell<Option<gtk::Window>>,
    pub night_child: RefCell<Option<std::process::Child>>,
    pub idle_child: RefCell<Option<std::process::Child>>,
    pub widgets_refresh: RefCell<Option<Rc<dyn Fn()>>>,
}

pub type ShellRef = Rc<Shell>;

pub const ACCENTS: &[(&str, &str)] = &[("orange", "#e2875f"), ("bleu", "#4a90d9"), ("vert", "#3fa66b"), ("violet", "#9b6bd6"), ("rose", "#d9607f")];

const BASE_CSS: &str = include_str!("../style/base.css");
const DARK_CSS: &str = include_str!("../style/dark.css");
const LIGHT_CSS: &str = include_str!("../style/light.css");

impl Shell {
    pub fn apply_theme(&self) {
        let theme = self.config.borrow().theme.clone();
        let colors = if theme == "light" { LIGHT_CSS } else { DARK_CSS };
        let accent = ACCENTS.iter().find(|(n, _)| *n == self.config.borrow().accent).map(|(_, c)| *c).unwrap_or("#e2875f");
        self.css.load_from_string(&format!("{colors}\n@define-color cs_accent {accent};\n{BASE_CSS}"));
        if let Some(s) = gtk::Settings::default() {
            s.set_gtk_application_prefer_dark_theme(theme != "light");
            s.set_gtk_icon_theme_name(Some(if theme == "light" { "Papirus" } else { "Papirus-Dark" }));
        }
    }

    /// Épingle ou désépingle une appli dans la barre du bas.
    pub fn toggle_pin(&self, id: &str) {
        let pinned = self.is_pinned(id);
        self.set_pinned(id, !pinned);
    }

    pub fn set_pinned(&self, id: &str, on: bool) {
        {
            let mut c = self.config.borrow_mut();
            if on { claude_core::pins::pin(&mut c.pinned, id) } else { claude_core::pins::unpin(&mut c.pinned, id) }
            c.save();
        }
        self.refresh_dock();
    }

    pub fn is_pinned(&self, id: &str) -> bool {
        self.config.borrow().pinned.iter().any(|p| p == id)
    }

    pub fn refresh_dock(&self) {
        let f = self.dock_rebuild.borrow().clone();
        if let Some(f) = f {
            f();
        }
    }

    pub fn set_wallpaper(&self, path: Option<String>) {
        {
            let mut c = self.config.borrow_mut();
            c.wallpaper = path.clone();
            c.save();
        }
        if let Some(p) = self.wallpaper_pic.borrow().as_ref() {
            wallpaper::set_picture(p, path.as_deref());
        }
    }

    pub fn set_theme(&self, theme: &str) {
        {
            let mut c = self.config.borrow_mut();
            c.theme = theme.into();
            c.save();
        }
        self.apply_theme();
    }

    /// (Re)lance ou arrête wlsunset selon les réglages du mode nuit.
    pub fn apply_night(&self) {
        if let Some(mut c) = self.night_child.borrow_mut().take() {
            let _ = c.kill();
            let _ = c.wait();
        }
        // un wlsunset resté d'une session précédente garderait l'écran orangé
        let _ = std::process::Command::new("pkill").args(["-x", "wlsunset"]).status();
        let (on, start, end) = { let c = self.config.borrow(); (c.night, c.night_start, c.night_end) };
        if on {
            let child = std::process::Command::new("wlsunset")
                .args(claude_core::night::wlsunset_args(start, end))
                .stdout(std::process::Stdio::null())
                .stderr(std::process::Stdio::null())
                .spawn()
                .ok();
            *self.night_child.borrow_mut() = child;
        }
    }

    /// Taille du texte : pour le shell (dpi GTK) et pour les autres applis (gsettings).
    pub fn apply_text_scale(&self) {
        let pct = self.config.borrow().text_scale.clamp(80, 200);
        if let Some(s) = gtk::Settings::default() {
            s.set_gtk_xft_dpi((96 * 1024 * pct / 100) as i32);
        }
        let f = format!("{:.2}", pct as f64 / 100.0);
        util::spawn_str(&["gsettings", "set", "org.gnome.desktop.interface", "text-scaling-factor", &f]);
    }

    /// Mise en veille : écran éteint puis PC en veille après N minutes (0 = jamais).
    pub fn apply_idle(&self) {
        if let Some(mut c) = self.idle_child.borrow_mut().take() {
            let _ = c.kill();
            let _ = c.wait();
        }
        let (scr, slp) = { let c = self.config.borrow(); (c.idle_screen, c.idle_sleep) };
        let mut args: Vec<String> = vec!["-w".into()];
        if scr > 0 {
            args.extend(["timeout".into(), (scr * 60).to_string(), "wlopm --off '*'".into(), "resume".into(), "wlopm --on '*'".into()]);
        }
        if slp > 0 {
            args.extend(["timeout".into(), (slp * 60).to_string(), "systemctl suspend".into()]);
        }
        args.extend(["before-sleep".into(), "[ -f /etc/claude-os/lock-at-login ] && claude-lock; true".into(), "after-resume".into(), "wlopm --on '*'".into()]);
        if scr == 0 && slp == 0 {
            return;
        }
        *self.idle_child.borrow_mut() = std::process::Command::new("swayidle").args(&args).spawn().ok();
    }

    /// Clavier et souris : fichiers labwc de l'utilisateur, puis rechargement de labwc.
    pub fn apply_input(&self) {
        let (kb, speed) = { let c = self.config.borrow(); (c.kb_layout.clone(), c.mouse_speed) };
        let dir = std::path::PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(".config/labwc");
        let _ = std::fs::create_dir_all(&dir);
        let _ = std::fs::write(dir.join("environment"), format!("XKB_DEFAULT_LAYOUT={kb}\n"));
        let rc = format!(
            "<?xml version=\"1.0\"?>\n<labwc_config>\n  <libinput>\n    <device category=\"default\">\n      <pointerSpeed>{:.1}</pointerSpeed>\n    </device>\n  </libinput>\n</labwc_config>\n",
            speed as f64 / 10.0
        );
        let _ = std::fs::write(dir.join("rc.xml"), rc);
        util::spawn_str(&["labwc", "--reconfigure"]);
    }

    /// Lance les applis choisies dans « Applis au démarrage ».
    pub fn launch_startup_apps(&self) {
        let ids = self.config.borrow().startup_apps.clone();
        if ids.is_empty() { return; }
        let apps = dock::all_apps();
        for id in ids {
            if let Some(a) = dock::find_app(&apps, &id) {
                util::spawn(&dock::app_cmdline(&a));
            }
        }
    }

    pub fn toggle_menu(&self) {
        if let Some(m) = self.menu.borrow().as_ref() {
            m.toggle();
        }
    }
}

fn main() -> glib::ExitCode {
    let args: Vec<String> = std::env::args().collect();
    if args.iter().any(|a| a == "--installer-guard") {
        return guard::run();
    }

    let app = gtk::Application::builder()
        .application_id("os.claude.Shell")
        .flags(gio::ApplicationFlags::HANDLES_COMMAND_LINE)
        .build();

    let shell: Rc<RefCell<Option<ShellRef>>> = Rc::new(RefCell::new(None));

    let s2 = shell.clone();
    app.connect_command_line(move |app, cl| {
        let args: Vec<String> = cl.arguments().iter().map(|a| a.to_string_lossy().to_string()).collect();
        let first = s2.borrow().is_none();
        if first {
            let sh = Rc::new(Shell {
                app: app.clone(),
                config: RefCell::new(config::Config::load()),
                menu: RefCell::new(None),
                css: gtk::CssProvider::new(),
                wallpaper_pic: RefCell::new(None),
                dock_rebuild: RefCell::new(None),
                settings: RefCell::new(None),
                night_child: RefCell::new(None),
                idle_child: RefCell::new(None),
                widgets_refresh: RefCell::new(None),
            });
            if let Some(display) = gdk::Display::default() {
                gtk::style_context_add_provider_for_display(&display, &sh.css, gtk::STYLE_PROVIDER_PRIORITY_APPLICATION);
            }
            sh.apply_theme();
            sh.apply_night();
            sh.apply_text_scale();
            sh.apply_idle();
            if sh.config.borrow().startup_sound && !std::env::var("CLAUDE_SHELL_NO_SOUND").is_ok() {
                util::spawn_str(&["pw-play", "/usr/share/claude-os/startup.wav"]);
            }
            wallpaper::build(&sh);
            *sh.menu.borrow_mut() = Some(startmenu::StartMenu::new(&sh));
            dock::build(&sh);
            sh.launch_startup_apps();
            *s2.borrow_mut() = Some(sh);
            // garde l'application en vie même sans fenêtre « normale »
            std::mem::forget(app.hold());
        }
        if args.iter().any(|a| a == "--settings") {
            if let Some(sh) = s2.borrow().as_ref() {
                settings::show(sh);
            }
        }
        if args.iter().any(|a| a == "--toggle-menu") {
            if let Some(sh) = s2.borrow().as_ref() {
                sh.toggle_menu();
            }
        }
        glib::ExitCode::SUCCESS
    });

    app.run()
}

impl Shell {
    pub fn refresh_widgets(&self) {
        let f = self.widgets_refresh.borrow().clone();
        if let Some(f) = f {
            f();
        }
    }
}

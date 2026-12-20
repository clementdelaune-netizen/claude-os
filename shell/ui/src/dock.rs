use std::cell::RefCell;
use std::rc::Rc;
use std::sync::mpsc;

use claude_core::apps::{exec_cmdline, App};
use gtk::prelude::*;
use gtk::glib;
use gtk4_layer_shell::{Edge, Layer, LayerShell};

use crate::toplevels::{self, Cmd, Window};
use crate::{tray, util, ShellRef};

/// Les applis épinglées, par identifiant de fichier .desktop.
pub const PINNED: &[&str] = &["rustyfiles", "google-chrome", "foot"];

pub fn find_app(apps: &[App], id: &str) -> Option<App> {
    apps.iter().find(|a| a.id == id).cloned()
}

pub fn all_apps() -> Vec<App> {
    let mut dirs = Vec::new();
    if let Some(d) = gtk::glib::user_data_dir().to_str() {
        dirs.push(std::path::PathBuf::from(d).join("applications"));
    }
    for d in gtk::glib::system_data_dirs() {
        dirs.push(d.join("applications"));
    }
    claude_core::apps::load_all(&dirs, "fr")
}

fn icon_image(name: Option<&str>, size: i32) -> gtk::Image {
    let img = match name {
        Some(n) if n.starts_with('/') => gtk::Image::from_file(n),
        Some(n) => gtk::Image::from_icon_name(n),
        None => gtk::Image::from_icon_name("application-x-executable"),
    };
    img.set_pixel_size(size);
    img
}

fn matches(w: &Window, app_id: &str) -> bool {
    let a = w.app_id.to_lowercase();
    let id = app_id.to_lowercase();
    !a.is_empty() && (a == id || a.starts_with(&id) || id.starts_with(&a))
}

pub fn build(sh: &ShellRef) {
    let win = gtk::ApplicationWindow::new(&sh.app);
    win.init_layer_shell();
    win.set_layer(Layer::Top);
    win.set_namespace(Some("claude-dock"));
    win.set_anchor(Edge::Bottom, true);
    win.set_margin(Edge::Bottom, 8);
    win.set_exclusive_zone(68);
    win.add_css_class("dock-window");

    let bar = gtk::Box::new(gtk::Orientation::Horizontal, 4);
    bar.add_css_class("dock");

    // bouton Démarrer
    let start = gtk::Button::new();
    start.add_css_class("dock-item");
    start.add_css_class("start-button");
    let logo = icon_image(Some("/usr/share/claude-os/logo.svg"), 30);
    start.set_child(Some(&logo));
    start.set_tooltip_text(Some("Démarrer (touche Windows)"));
    {
        let sh = sh.clone();
        start.connect_clicked(move |_| sh.toggle_menu());
    }
    bar.append(&start);
    bar.append(&sep());

    let pinned_box = gtk::Box::new(gtk::Orientation::Horizontal, 4);
    let running_box = gtk::Box::new(gtk::Orientation::Horizontal, 4);
    bar.append(&pinned_box);
    bar.append(&running_box);
    bar.append(&sep());
    bar.append(&tray::build(sh));

    win.set_child(Some(&bar));
    win.present();

    // fenêtres ouvertes
    let (up_tx, up_rx) = mpsc::channel::<Vec<Window>>();
    let (cmd_tx, cmd_rx) = mpsc::channel::<Cmd>();
    toplevels::start(up_tx, cmd_rx);
    let windows: Rc<RefCell<Vec<Window>>> = Rc::new(RefCell::new(Vec::new()));
    let cmd_tx = Rc::new(cmd_tx);

    let rebuild = {
        let (pinned_box, running_box, windows, cmd_tx) = (pinned_box.clone(), running_box.clone(), windows.clone(), cmd_tx.clone());
        Rc::new(move || {
            let apps = all_apps();
            let wins = windows.borrow().clone();
            clear(&pinned_box);
            clear(&running_box);
            for id in PINNED {
                let app = find_app(&apps, id);
                let open: Vec<Window> = wins.iter().filter(|w| matches(w, id)).cloned().collect();
                let b = gtk::Button::new();
                b.add_css_class("dock-item");
                let col = gtk::Box::new(gtk::Orientation::Vertical, 0);
                col.append(&icon_image(app.as_ref().and_then(|a| a.icon.as_deref()).or(Some(id)), 36));
                let dot = gtk::Box::new(gtk::Orientation::Horizontal, 0);
                dot.add_css_class("dot");
                dot.set_halign(gtk::Align::Center);
                dot.set_opacity(if open.is_empty() { 0.0 } else { 1.0 });
                if open.iter().any(|w| w.active) {
                    dot.add_css_class("active");
                }
                col.append(&dot);
                b.set_child(Some(&col));
                match &app {
                    Some(a) => b.set_tooltip_text(Some(&a.name)),
                    None if *id == "google-chrome" => b.set_tooltip_text(Some("Installer Google Chrome")),
                    None => b.set_tooltip_text(Some(id)),
                }
                let cmd_tx = cmd_tx.clone();
                let id = id.to_string();
                b.connect_clicked(move |_| {
                    if let Some(w) = open.first() {
                        let _ = cmd_tx.send(Cmd::Click(w.id));
                    } else if let Some(a) = &app {
                        util::spawn(&exec_cmdline(&a.exec));
                    } else if id == "google-chrome" {
                        util::spawn_str(&["claude-chrome-setup", "--now"]);
                    }
                });
                pinned_box.append(&b);
            }
            for w in wins.iter().filter(|w| !PINNED.iter().any(|p| matches(w, p))) {
                let app = apps.iter().find(|a| a.id.eq_ignore_ascii_case(&w.app_id) || a.icon.as_deref() == Some(w.app_id.as_str()));
                let b = gtk::Button::new();
                b.add_css_class("dock-item");
                let col = gtk::Box::new(gtk::Orientation::Vertical, 0);
                let icon = app.and_then(|a| a.icon.clone()).unwrap_or_else(|| w.app_id.clone());
                let img = icon_image(Some(&icon), 36);
                col.append(&img);
                let dot = gtk::Box::new(gtk::Orientation::Horizontal, 0);
                dot.add_css_class("dot");
                dot.set_halign(gtk::Align::Center);
                if w.active {
                    dot.add_css_class("active");
                }
                col.append(&dot);
                b.set_child(Some(&col));
                b.set_tooltip_text(Some(if w.title.is_empty() { &w.app_id } else { &w.title }));
                let id = w.id;
                let cmd_tx1 = cmd_tx.clone();
                b.connect_clicked(move |_| { let _ = cmd_tx1.send(Cmd::Click(id)); });
                // clic du milieu : fermer
                let mid = gtk::GestureClick::new();
                mid.set_button(2);
                let cmd_tx2 = cmd_tx.clone();
                mid.connect_pressed(move |_, _, _, _| { let _ = cmd_tx2.send(Cmd::Close(id)); });
                b.add_controller(mid);
                running_box.append(&b);
            }
            running_box.set_visible(running_box.first_child().is_some());
        })
    };
    rebuild();

    {
        let (windows, rebuild) = (windows.clone(), rebuild.clone());
        let mut ticks = 0u32;
        let pinned_sig = |apps: &[App]| PINNED.iter().map(|p| find_app(apps, p).is_some()).collect::<Vec<_>>();
        let mut last_sig = pinned_sig(&all_apps());
        glib::timeout_add_local(std::time::Duration::from_millis(100), move || {
            let mut latest = None;
            while let Ok(l) = up_rx.try_recv() {
                latest = Some(l);
            }
            ticks += 1;
            if let Some(l) = latest {
                *windows.borrow_mut() = l;
                rebuild();
            } else if ticks % 50 == 0 {
                // toutes les 5 s : une appli installée entre-temps (Chrome) apparaît
                let sig = pinned_sig(&all_apps());
                if sig != last_sig {
                    last_sig = sig;
                    rebuild();
                }
            }
            glib::ControlFlow::Continue
        });
    }
}

fn sep() -> gtk::Separator {
    let s = gtk::Separator::new(gtk::Orientation::Vertical);
    s.add_css_class("dock-sep");
    s
}

fn clear(b: &gtk::Box) {
    while let Some(c) = b.first_child() {
        b.remove(&c);
    }
}

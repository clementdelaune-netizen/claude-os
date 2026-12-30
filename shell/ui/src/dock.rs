use std::cell::RefCell;
use std::rc::Rc;
use std::sync::mpsc;

use claude_core::apps::{exec_cmdline, App};
use gtk::prelude::*;
use gtk::glib;
use gtk4_layer_shell::{Edge, KeyboardMode, Layer, LayerShell};

use crate::toplevels::{self, Cmd, Window};
use crate::{tray, util, ShellRef};

pub fn find_app(apps: &[App], id: &str) -> Option<App> {
    apps.iter().find(|a| a.id == id).cloned()
}

thread_local! {
    static APPS_CACHE: std::cell::RefCell<(Vec<Option<std::time::SystemTime>>, Vec<App>)> = Default::default();
    /// Vrai tant qu'un menu clic droit du dock est ouvert (on ne reconstruit pas le dock dessous).
    pub static CONTEXT_OPEN: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Ligne de commande d'une appli (les applis « terminal » s'ouvrent dans foot).
pub fn app_cmdline(a: &App) -> Vec<String> {
    let mut c = exec_cmdline(&a.exec);
    if a.terminal {
        let mut t = vec!["foot".to_string(), "-e".to_string()];
        t.append(&mut c);
        c = t;
    }
    c
}

/// Liste des applis, relue seulement si un dossier d'applications a changé.
pub fn all_apps() -> Vec<App> {
    let dirs = app_dirs();
    let stamps: Vec<_> = dirs.iter().map(|d| std::fs::metadata(d).and_then(|m| m.modified()).ok()).collect();
    APPS_CACHE.with(|c| {
        let mut c = c.borrow_mut();
        if c.0 != stamps || c.1.is_empty() {
            let lang = std::env::var("LANG").unwrap_or_else(|_| "fr_FR".into());
            *c = (stamps, claude_core::apps::load_all(&dirs, &lang));
        }
        c.1.clone()
    })
}

fn app_dirs() -> Vec<std::path::PathBuf> {
    let mut dirs = Vec::new();
    if let Some(d) = gtk::glib::user_data_dir().to_str() {
        dirs.push(std::path::PathBuf::from(d).join("applications"));
    }
    for d in gtk::glib::system_data_dirs() {
        dirs.push(d.join("applications"));
    }
    dirs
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

/// L'appli (id de .desktop) d'une fenêtre ouverte, si on la connaît.
fn window_app<'a>(apps: &'a [App], w: &Window) -> Option<&'a App> {
    apps.iter().find(|a| claude_core::pins::window_matches(&w.app_id, &a.id) || a.icon.as_deref().is_some_and(|i| i.eq_ignore_ascii_case(&w.app_id)))
}

fn matches_in(apps: &[App], w: &Window, id: &str) -> bool {
    claude_core::pins::window_matches(&w.app_id, id) || window_app(apps, w).is_some_and(|a| a.id == id)
}

/// Petit menu contextuel (clic droit) sous forme de liste de boutons.
/// Traits sous l'icône : un par fenêtre ouverte (3 au plus), comme Windows.
fn window_dots(open: &[Window]) -> gtk::Box {
    let row = gtk::Box::new(gtk::Orientation::Horizontal, 3);
    row.set_halign(gtk::Align::Center);
    let n = open.len().clamp(1, 3);
    for _ in 0..n {
        let dot = gtk::Box::new(gtk::Orientation::Horizontal, 0);
        dot.add_css_class("dot");
        if open.iter().any(|w| w.active) { dot.add_css_class("active"); }
        row.append(&dot);
    }
    row.set_opacity(if open.is_empty() { 0.0 } else { 1.0 });
    row
}

/// Liste des fenêtres d'une appli, pour choisir laquelle afficher.
fn window_list(anchor: &gtk::Button, open: &[Window], cmd_tx: &Rc<mpsc::Sender<Cmd>>) {
    let titles: Vec<String> = open.iter().map(|w| if w.title.is_empty() { w.app_id.clone() } else if w.title.chars().count() > 45 { format!("{}…", w.title.chars().take(44).collect::<String>()) } else { w.title.clone() }).collect();
    let mut items: Vec<(&str, Box<dyn Fn()>)> = Vec::new();
    for (w, t) in open.iter().zip(titles.iter()) {
        let (c, id) = (cmd_tx.clone(), w.id);
        items.push((t.as_str(), Box::new(move || { let _ = c.send(Cmd::Focus(id)); })));
    }
    context_menu(anchor, items);
}

pub fn context_menu(anchor: &impl IsA<gtk::Widget>, items: Vec<(&str, Box<dyn Fn()>)>) {
    let pop = gtk::Popover::new();
    pop.add_css_class("panel");
    pop.set_has_arrow(false);
    CONTEXT_OPEN.with(|c| c.set(true));
    let v = gtk::Box::new(gtk::Orientation::Vertical, 2);
    v.set_margin_top(4);
    v.set_margin_bottom(4);
    v.set_margin_start(4);
    v.set_margin_end(4);
    for (label, action) in items {
        let b = gtk::Button::with_label(label);
        b.add_css_class("flat");
        b.add_css_class("ctx-item");
        if let Some(l) = b.child().and_downcast::<gtk::Label>() {
            l.set_xalign(0.0);
        }
        let pop2 = pop.downgrade();
        b.connect_clicked(move |_| {
            if let Some(p) = pop2.upgrade() { p.popdown(); }
            action();
        });
        v.append(&b);
    }
    pop.set_child(Some(&v));
    pop.set_parent(anchor);
    pop.connect_closed(|p| {
        let p = p.clone();
        glib::idle_add_local_once(move || {
            p.unparent();
            CONTEXT_OPEN.with(|c| c.set(false));
        });
    });
    pop.popup();
}

fn on_right_click(w: &impl IsA<gtk::Widget>, f: impl Fn() + 'static) {
    let g = gtk::GestureClick::new();
    g.set_button(gtk::gdk::BUTTON_SECONDARY);
    g.connect_pressed(move |_, _, _, _| f());
    w.add_controller(g);
}

pub fn build(sh: &ShellRef) {
    let win = gtk::ApplicationWindow::new(&sh.app);
    win.init_layer_shell();
    win.set_layer(Layer::Top);
    win.set_namespace(Some("claude-dock"));
    win.set_anchor(Edge::Bottom, true);
    win.set_exclusive_zone(68);
    win.add_css_class("dock-window");
    // la barre peut recevoir le clavier quand on clique dessus (mot de passe Wi-Fi, etc.)
    win.set_keyboard_mode(KeyboardMode::OnDemand);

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
    // barre de recherche : ouvre le menu Démarrer, curseur dans la recherche
    let search = gtk::Button::new();
    search.add_css_class("dock-search");
    let sbox = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    let sicon = gtk::Image::from_icon_name("system-search-symbolic");
    sbox.append(&sicon);
    let slabel = gtk::Label::new(Some("Rechercher"));
    sbox.append(&slabel);
    search.set_child(Some(&sbox));
    search.set_tooltip_text(Some("Rechercher une appli ou un fichier"));
    {
        let sh = sh.clone();
        search.connect_clicked(move |_| sh.toggle_menu());
    }
    bar.append(&search);
    bar.append(&sep());

    let pinned_box = gtk::Box::new(gtk::Orientation::Horizontal, 4);
    let running_box = gtk::Box::new(gtk::Orientation::Horizontal, 4);
    bar.append(&pinned_box);
    bar.append(&running_box);
    bar.append(&sep());
    bar.append(&tray::build(sh));

    // masquage automatique : la barre glisse vers le bas, une fine bande en bas la fait revenir
    let rev = gtk::Revealer::new();
    rev.set_transition_type(gtk::RevealerTransitionType::SlideUp);
    rev.set_transition_duration(180);
    rev.set_child(Some(&bar));
    rev.set_reveal_child(true);
    let outer = gtk::Box::new(gtk::Orientation::Vertical, 0);
    let strip_top = gtk::Box::new(gtk::Orientation::Horizontal, 0);
    strip_top.set_size_request(-1, 0);
    strip_top.set_visible(false);
    outer.append(&strip_top);
    outer.append(&rev);
    let strip = gtk::Box::new(gtk::Orientation::Horizontal, 0);
    // bande de 2 pixels tout en bas : la barre revient seulement quand la souris touche le bord
    strip.set_size_request(-1, 0);
    outer.append(&strip);
    win.set_child(Some(&outer));
    let hovered = Rc::new(std::cell::Cell::new(false));
    // moment où la barre est réapparue (elle reste au moins un instant, même si la souris ne bouge plus)
    let shown_at = Rc::new(std::cell::Cell::new(std::time::Instant::now()));
    {
        let motion = gtk::EventControllerMotion::new();
        let h = hovered.clone();
        motion.connect_enter(move |_, _, _| h.set(true));
        let h = hovered.clone();
        motion.connect_leave(move |_| h.set(false));
        win.add_controller(motion);
    }
    win.present();

    // barre cachée : la fenêtre de la barre disparaît, et une bande de 2 pixels tout au bord de l'écran
    // (fenêtre à part, invisible) la fait revenir quand la souris la touche
    let trigger = gtk::Window::new();
    trigger.set_application(Some(&sh.app));
    trigger.init_layer_shell();
    trigger.set_layer(Layer::Top);
    trigger.set_namespace(Some("claude-dock-trigger"));
    trigger.set_anchor(Edge::Left, true);
    trigger.set_anchor(Edge::Right, true);
    trigger.set_anchor(Edge::Bottom, true);
    trigger.set_exclusive_zone(-1);
    trigger.set_keyboard_mode(KeyboardMode::None);
    trigger.add_css_class("dock-trigger");
    trigger.set_default_size(10, 2);
    let tbox = gtk::Box::new(gtk::Orientation::Horizontal, 0);
    tbox.set_size_request(-1, 2);
    trigger.set_child(Some(&tbox));
    {
        let motion = gtk::EventControllerMotion::new();
        let inside = Rc::new(std::cell::Cell::new(false));
        let (i, r, w, t, sa) = (inside.clone(), rev.clone(), win.clone(), trigger.clone(), shown_at.clone());
        motion.connect_enter(move |_, _, _| {
            if std::env::var_os("CLAUDE_DEBUG").is_some() { eprintln!("enter trigger"); }
            i.set(true);
            // petite attente : la barre ne surgit pas quand la souris ne fait que passer
            let (i, r, w, t, sa) = (i.clone(), r.clone(), w.clone(), t.clone(), sa.clone());
            glib::timeout_add_local_once(std::time::Duration::from_millis(150), move || {
                if !i.get() { return; }
                sa.set(std::time::Instant::now());
                let _ = &t;
                w.set_visible(true);
                r.set_reveal_child(true);
            });
        });
        motion.connect_leave(move |_| inside.set(false));
        trigger.add_controller(motion);
    }
    // la bande reste toujours là (la cacher puis la remontrer lui fait perdre la souris)
    trigger.present();
    {
        let (w, t, shw) = (win.clone(), trigger.clone(), Rc::downgrade(sh));
        rev.connect_child_revealed_notify(move |r| {
            if !r.is_child_revealed() && !r.reveals_child() {
                let top = shw.upgrade().map(|s| s.config.borrow().dock_top).unwrap_or(false);
                t.set_anchor(Edge::Top, top);
                t.set_anchor(Edge::Bottom, !top);
                w.set_visible(false);
                if std::env::var_os("CLAUDE_DEBUG").is_some() { let t2 = t.clone(); glib::timeout_add_local_once(std::time::Duration::from_millis(300), move || eprintln!("trigger {}x{} mapped={}", t2.width(), t2.height(), t2.is_mapped())); }
            }
        });
    }

    // fenêtres ouvertes
    let (up_tx, up_rx) = mpsc::channel::<Vec<Window>>();
    let (cmd_tx, cmd_rx) = mpsc::channel::<Cmd>();
    toplevels::start(up_tx, cmd_rx);
    let windows: Rc<RefCell<Vec<Window>>> = Rc::new(RefCell::new(Vec::new()));
    let cmd_tx = Rc::new(cmd_tx);

    let rebuild: Rc<dyn Fn()> = {
        let (pinned_box, running_box, windows, cmd_tx) = (pinned_box.clone(), running_box.clone(), windows.clone(), cmd_tx.clone());
        let shw = Rc::downgrade(sh);
        let (winw, logo) = (win.downgrade(), logo.clone());
        let (rev2, strip_top2, strip2, bar2) = (rev.clone(), strip_top.clone(), strip.clone(), bar.clone());
        Rc::new(move || {
            let Some(sh) = shw.upgrade() else { return };
            let (isz, autohide) = { let c = sh.config.borrow(); (dock_icon_size(&c.dock_size), c.dock_autohide || c.dock_smart) };
            logo.set_pixel_size(isz - 6);
            let top = sh.config.borrow().dock_top;
            if let Some(w) = winw.upgrade() {
                w.set_exclusive_zone(if autohide { 0 } else { isz + 32 });
                w.set_anchor(Edge::Top, top);
                w.set_anchor(Edge::Bottom, !top);
            }
            strip_top2.set_visible(top);
            strip2.set_visible(!top);
            rev2.set_transition_type(if top { gtk::RevealerTransitionType::SlideDown } else { gtk::RevealerTransitionType::SlideUp });
            if top { bar2.add_css_class("dock-top"); } else { bar2.remove_css_class("dock-top"); }
            set_menu_direction(bar2.upcast_ref(), if top { gtk::ArrowType::Down } else { gtk::ArrowType::Up });
            let pinned = sh.config.borrow().pinned.clone();
            let apps = all_apps();
            let wins = windows.borrow().clone();
            if std::env::var_os("CLAUDE_SHELL_DEBUG").is_some() {
                for w in &wins { eprintln!("fenetre app_id={:?} titre={:?}", w.app_id, w.title); }
            }
            clear(&pinned_box);
            clear(&running_box);
            for id in &pinned {
                let id = id.as_str();
                let app = find_app(&apps, id);
                let open: Vec<Window> = wins.iter().filter(|w| matches_in(&apps, w, id)).cloned().collect();
                let b = gtk::Button::new();
                b.add_css_class("dock-item");
                let col = gtk::Box::new(gtk::Orientation::Vertical, 0);
                col.append(&icon_image(app.as_ref().and_then(|a| a.icon.as_deref()).or(Some(id)), isz));
                col.append(&window_dots(&open));
                b.set_child(Some(&col));
                match &app {
                    Some(a) => b.set_tooltip_text(Some(&a.name)),
                    None if id == "google-chrome" => b.set_tooltip_text(Some("Installer Google Chrome")),
                    None => b.set_tooltip_text(Some(id)),
                }
                {
                    let (sh2, id2, b2, first) = (sh.clone(), id.to_string(), b.downgrade(), open.first().map(|w| w.id));
                    let (app2, cmd2) = (app.clone(), cmd_tx.clone());
                    on_right_click(&b, move || {
                        let mut items: Vec<(&str, Box<dyn Fn()>)> = Vec::new();
                        if let Some(a) = app2.clone() {
                            items.push(("Nouvelle fenêtre", Box::new(move || util::spawn(&app_cmdline(&a)))));
                        }
                        if let Some(wid) = first {
                            let c = cmd2.clone();
                            items.push(("Fermer la fenêtre", Box::new(move || { let _ = c.send(Cmd::Close(wid)); })));
                        }
                        let (sh3, id3) = (sh2.clone(), id2.clone());
                        items.push(("Retirer de la barre", Box::new(move || sh3.set_pinned(&id3, false))));
                        if let Some(b2) = b2.upgrade() { context_menu(&b2, items); }
                    });
                }
                let cmd_tx = cmd_tx.clone();
                let id = id.to_string();
                b.connect_clicked(move |b| {
                    if open.len() > 1 {
                        window_list(b, &open, &cmd_tx);
                    } else if let Some(w) = open.first() {
                        let _ = cmd_tx.send(Cmd::Click(w.id));
                    } else if let Some(a) = &app {
                        util::spawn(&app_cmdline(a));
                    } else if id == "google-chrome" {
                        util::spawn_str(&["claude-chrome-setup", "--now"]);
                    }
                });
                pinned_box.append(&b);
            }
            let others: Vec<&Window> = wins.iter().filter(|w| !pinned.iter().any(|p| matches_in(&apps, w, p))).collect();
            let mut seen: Vec<String> = Vec::new();
            for w in others.iter().copied() {
                if seen.contains(&w.app_id) { continue; }
                seen.push(w.app_id.clone());
                let group: Vec<Window> = others.iter().filter(|o| o.app_id == w.app_id).map(|o| (*o).clone()).collect();
                let app = window_app(&apps, w);
                let b = gtk::Button::new();
                b.add_css_class("dock-item");
                let col = gtk::Box::new(gtk::Orientation::Vertical, 0);
                let icon = app.and_then(|a| a.icon.clone()).unwrap_or_else(|| w.app_id.clone());
                let img = icon_image(Some(&icon), isz);
                col.append(&img);
                col.append(&window_dots(&group));
                b.set_child(Some(&col));
                let name = app.map(|a| a.name.clone()).unwrap_or_else(|| if w.title.is_empty() { w.app_id.clone() } else { w.title.clone() });
                b.set_tooltip_text(Some(&if group.len() > 1 { format!("{} ({} fenêtres)", name, group.len()) } else { name }));
                let id = w.id;
                let cmd_tx1 = cmd_tx.clone();
                b.connect_clicked(move |b| { if group.len() > 1 { window_list(b, &group, &cmd_tx1); } else { let _ = cmd_tx1.send(Cmd::Click(id)); } });
                // clic du milieu : fermer
                let mid = gtk::GestureClick::new();
                mid.set_button(2);
                let cmd_tx2 = cmd_tx.clone();
                mid.connect_pressed(move |_, _, _, _| { let _ = cmd_tx2.send(Cmd::Close(id)); });
                b.add_controller(mid);
                {
                    let (sh2, b2, cmd2) = (sh.clone(), b.downgrade(), cmd_tx.clone());
                    let pin_id = app.map(|a| a.id.clone());
                    on_right_click(&b, move || {
                        let mut items: Vec<(&str, Box<dyn Fn()>)> = Vec::new();
                        if let Some(pid) = pin_id.clone() {
                            let sh3 = sh2.clone();
                            items.push(("Épingler à la barre", Box::new(move || sh3.set_pinned(&pid, true))));
                        }
                        let c = cmd2.clone();
                        items.push(("Fermer la fenêtre", Box::new(move || { let _ = c.send(Cmd::Close(id)); })));
                        if let Some(b2) = b2.upgrade() { context_menu(&b2, items); }
                    });
                }
                running_box.append(&b);
            }
            running_box.set_visible(running_box.first_child().is_some());
        })
    };
    rebuild();
    *sh.dock_rebuild.borrow_mut() = Some(rebuild.clone());

    {
        let (windows, rebuild) = (windows.clone(), rebuild.clone());
        let mut ticks = 0u32;
        let shw = Rc::downgrade(sh);
        let pinned_sig = move |apps: &[App]| {
            let pinned = shw.upgrade().map(|s| s.config.borrow().pinned.clone()).unwrap_or_default();
            pinned.iter().map(|p| find_app(apps, p).is_some()).collect::<Vec<_>>()
        };
        let mut last_sig = pinned_sig(&all_apps());
        let mut pending: Option<Vec<Window>> = None;
        let (shw2, rev, bar, hovered) = (Rc::downgrade(sh), rev.clone(), bar.clone(), hovered.clone());
        let (shown_at, win2, trigger2) = (shown_at.clone(), win.clone(), trigger.clone());
        let mut idle_ticks = 0u32;
        glib::timeout_add_local(std::time::Duration::from_millis(150), move || {
            let (always, smart) = shw2.upgrade().map(|s| { let c = s.config.borrow(); (c.dock_autohide, c.dock_smart) }).unwrap_or((false, false));
            // mode « intelligent » : la barre se cache seulement si une fenêtre agrandie (ou plein écran) est affichée
            let autohide = always || (smart && windows.borrow().iter().any(|w| !w.minimized && (w.maximized || w.fullscreen)));
            let just_shown = shown_at.get().elapsed() < std::time::Duration::from_millis(1500);
            if !autohide || hovered.get() || just_shown || CONTEXT_OPEN.with(|c| c.get()) || popover_open(bar.upcast_ref()) {
                idle_ticks = 0;
                if !rev.reveals_child() { let _ = &trigger2; win2.set_visible(true); rev.set_reveal_child(true); }
            } else {
                idle_ticks += 1;
                if idle_ticks == 6 { rev.set_reveal_child(false); }
            }
            while let Ok(l) = up_rx.try_recv() {
                pending = Some(l);
            }
            ticks += 1;
            let ctx_open = CONTEXT_OPEN.with(|c| c.get());
            if pending.is_some() && !ctx_open {
                let l = pending.take().unwrap();
                // ne reconstruit que si quelque chose de visible a changé (pas pour un simple titre)
                let changed = {
                    let old = windows.borrow();
                    old.len() != l.len() || old.iter().zip(l.iter()).any(|(a, b)| a.id != b.id || a.app_id != b.app_id || a.active != b.active)
                };
                let titles_only = !changed;
                *windows.borrow_mut() = l;
                if !titles_only { rebuild(); }
            } else if ticks % 33 == 0 && !ctx_open {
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

/// Les menus de la barre s'ouvrent vers le haut (barre en bas) ou vers le bas (barre en haut).
fn set_menu_direction(w: &gtk::Widget, dir: gtk::ArrowType) {
    let mut c = w.first_child();
    while let Some(ch) = c {
        if let Some(mb) = ch.downcast_ref::<gtk::MenuButton>() { mb.set_direction(dir); }
        set_menu_direction(&ch, dir);
        c = ch.next_sibling();
    }
}

pub fn dock_icon_size(size: &str) -> i32 {
    match size { "petit" => 28, "grand" => 46, _ => 36 }
}

/// Un menu de la barre (Wi-Fi, son, calendrier…) est-il ouvert ?
fn popover_open(w: &gtk::Widget) -> bool {
    let mut c = w.first_child();
    while let Some(ch) = c {
        if ch.downcast_ref::<gtk::Popover>().is_some_and(|p| p.is_visible()) || popover_open(&ch) {
            return true;
        }
        c = ch.next_sibling();
    }
    false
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

//! Menu Démarrer : recherche, grille d'applis, boutons d'alimentation.
use std::cell::RefCell;
use std::rc::Rc;

use claude_core::apps::App;
use claude_core::search;
use gtk::prelude::*;
use gtk::{gdk, glib};
use gtk4_layer_shell::{Edge, KeyboardMode, Layer, LayerShell};

use crate::{dock, util, ShellRef};

pub struct StartMenu {
    win: gtk::ApplicationWindow,
    entry: gtk::SearchEntry,
    apps: Rc<RefCell<Vec<App>>>,
    refill: Rc<dyn Fn()>,
    card: gtk::Box,
}

impl StartMenu {
    pub fn new(sh: &ShellRef) -> StartMenu {
        let win = gtk::ApplicationWindow::new(&sh.app);
        win.init_layer_shell();
        win.set_layer(Layer::Overlay);
        win.set_namespace(Some("claude-menu"));
        for e in [Edge::Top, Edge::Bottom, Edge::Left, Edge::Right] {
            win.set_anchor(e, true);
        }
        win.set_exclusive_zone(-1);
        win.set_keyboard_mode(KeyboardMode::Exclusive);
        win.add_css_class("menu-backdrop");

        let card = gtk::Box::new(gtk::Orientation::Vertical, 12);
        card.add_css_class("start-menu");
        card.set_halign(gtk::Align::Center);
        card.set_valign(gtk::Align::End);
        card.set_margin_bottom(80);
        card.set_size_request(620, 560);

        let entry = gtk::SearchEntry::new();
        entry.set_placeholder_text(Some("Rechercher une appli ou un fichier"));
        entry.add_css_class("menu-search");
        card.append(&entry);

        // calcul (« 12*8 ») et recherche sur le web
        let calc_btn = gtk::Button::new();
        calc_btn.add_css_class("search-extra");
        calc_btn.set_visible(false);
        card.append(&calc_btn);
        let web_btn = gtk::Button::new();
        web_btn.add_css_class("search-extra");
        web_btn.set_visible(false);
        card.append(&web_btn);
        {
            let win2 = win.clone();
            calc_btn.connect_clicked(move |b| {
                if let Some(r) = unsafe { b.data::<String>("result").map(|p| p.as_ref().clone()) } {
                    copy_text(&r);
                    win2.set_visible(false);
                }
            });
            let win2 = win.clone();
            web_btn.connect_clicked(move |b| {
                if let Some(url) = unsafe { b.data::<String>("url").map(|p| p.as_ref().clone()) } {
                    open_url(&url);
                    win2.set_visible(false);
                }
            });
        }

        // applis récentes (menu vide)
        let recent_title = gtk::Label::new(Some("Récents"));
        recent_title.add_css_class("section-title");
        recent_title.set_halign(gtk::Align::Start);
        card.append(&recent_title);
        let recent_flow = gtk::FlowBox::new();
        recent_flow.set_max_children_per_line(6);
        recent_flow.set_min_children_per_line(6);
        recent_flow.set_selection_mode(gtk::SelectionMode::None);
        recent_flow.set_homogeneous(true);
        recent_flow.set_activate_on_single_click(true);
        recent_flow.add_css_class("app-grid");
        card.append(&recent_flow);

        let title = gtk::Label::new(Some("Applications"));
        title.add_css_class("section-title");
        title.set_halign(gtk::Align::Start);
        card.append(&title);

        let flow = gtk::FlowBox::new();
        flow.set_max_children_per_line(6);
        flow.set_min_children_per_line(6);
        flow.set_selection_mode(gtk::SelectionMode::Single);
        flow.set_homogeneous(true);
        flow.set_valign(gtk::Align::Start);
        flow.set_activate_on_single_click(true);
        flow.add_css_class("app-grid");
        let scroll = gtk::ScrolledWindow::builder().child(&flow).vexpand(true).hscrollbar_policy(gtk::PolicyType::Never).build();
        card.append(&scroll);
        let files_title = gtk::Label::new(Some("Fichiers"));
        files_title.add_css_class("section-title");
        files_title.set_halign(gtk::Align::Start);
        files_title.set_visible(false);
        card.append(&files_title);
        let files = gtk::ListBox::new();
        files.add_css_class("file-results");
        files.set_selection_mode(gtk::SelectionMode::None);
        files.set_visible(false);
        card.append(&files);
        let empty = gtk::Label::new(Some("Aucune application trouvée"));
        empty.add_css_class("dim");
        empty.set_visible(false);
        card.append(&empty);

        // pied : utilisateur + alimentation
        let foot = gtk::Box::new(gtk::Orientation::Horizontal, 8);
        foot.add_css_class("menu-footer");
        let avatar = gtk::Image::from_icon_name("avatar-default-symbolic");
        avatar.set_pixel_size(24);
        foot.append(&avatar);
        let real = glib::real_name().to_string_lossy().trim().to_string();
        let name = if real.is_empty() || real == "Unknown" { glib::user_name().to_string_lossy().to_string() } else { real };
        let user = gtk::Label::new(Some(&name));
        user.set_hexpand(true);
        user.set_xalign(0.0);
        foot.append(&user);
        {
            let b = gtk::Button::from_icon_name("preferences-system-symbolic");
            b.add_css_class("power");
            b.set_tooltip_text(Some("Paramètres"));
            let (win2, shw) = (win.clone(), Rc::downgrade(sh));
            b.connect_clicked(move |_| {
                win2.set_visible(false);
                if let Some(sh) = shw.upgrade() { crate::settings::show(&sh); }
            });
            foot.append(&b);
        }
        for (icon, tip, cmd) in [
            ("system-log-out-symbolic", "Se déconnecter / changer de compte", vec!["labwc", "--exit"]),
            ("system-lock-screen-symbolic", "Verrouiller", vec!["claude-lock"]),
            ("system-reboot-symbolic", "Redémarrer", vec!["systemctl", "reboot"]),
            ("system-shutdown-symbolic", "Éteindre", vec!["systemctl", "poweroff"]),
        ] {
            let b = gtk::Button::from_icon_name(icon);
            b.add_css_class("power");
            b.set_tooltip_text(Some(tip));
            let win2 = win.clone();
            b.connect_clicked(move |_| {
                win2.set_visible(false);
                util::spawn_str(&cmd);
            });
            foot.append(&b);
        }
        card.append(&foot);

        let overlay_root = gtk::Box::new(gtk::Orientation::Vertical, 0);
        overlay_root.set_hexpand(true);
        overlay_root.set_vexpand(true);
        card.set_vexpand(true);
        overlay_root.append(&card);
        win.set_child(Some(&overlay_root));

        // clic en dehors de la carte : fermer
        let outside = gtk::GestureClick::new();
        {
            let (win, card) = (win.clone(), card.clone());
            outside.connect_pressed(move |g, _, x, y| {
                let root = g.widget().unwrap();
                if let Some(b) = card.compute_bounds(&root) {
                    if !b.contains_point(&gtk::graphene::Point::new(x as f32, y as f32)) {
                        win.set_visible(false);
                    }
                }
            });
        }
        overlay_root.add_controller(outside);

        let apps: Rc<RefCell<Vec<App>>> = Rc::new(RefCell::new(Vec::new()));
        let refill: Rc<dyn Fn()> = {
            let (apps, flow, entry, empty, win) = (apps.clone(), flow.clone(), entry.clone(), empty.clone(), win.clone());
            let (recent_flow, recent_title, calc_btn, web_btn) = (recent_flow.clone(), recent_title.clone(), calc_btn.clone(), web_btn.clone());
            let shw = Rc::downgrade(sh);
            Rc::new(move || {
                while let Some(c) = flow.first_child() { flow.remove(&c); }
                while let Some(c) = recent_flow.first_child() { recent_flow.remove(&c); }
                let list = apps.borrow();
                let q = entry.text().to_string();
                // récents : seulement quand on n'a rien tapé
                let recent: Vec<String> = shw.upgrade().map(|s| s.config.borrow().recent.clone()).unwrap_or_default();
                let mut nrec = 0;
                if q.trim().is_empty() {
                    for id in &recent {
                        if let Some(a) = list.iter().find(|a| &a.id == id) {
                            let t = app_tile(a, &win);
                            unsafe { t.set_data("id", a.id.clone()); }
                            recent_flow.append(&t);
                            nrec += 1;
                        }
                    }
                }
                recent_flow.set_visible(nrec > 0);
                recent_title.set_visible(nrec > 0);
                // calcul
                match claude_core::calc::eval(&q) {
                    Some(v) => {
                        let r = claude_core::calc::format(v);
                        calc_btn.set_label(&format!("=  {r}     (clic : copier le résultat)"));
                        unsafe { calc_btn.set_data("result", r); }
                        calc_btn.set_visible(true);
                    }
                    None => calc_btn.set_visible(false),
                }
                // recherche web
                if q.trim().chars().count() >= 2 && calc_btn.is_visible() == false {
                    web_btn.set_label(&format!("Rechercher « {} » sur le web", q.trim()));
                    unsafe { web_btn.set_data("url", claude_core::calc::web_search_url(&q)); }
                    web_btn.set_visible(true);
                } else {
                    web_btn.set_visible(false);
                }
                let found = search::filter(&list, &q);
                empty.set_visible(found.is_empty() && !calc_btn.is_visible() && !web_btn.is_visible());
                for a in found {
                    let tile = app_tile(a, &win);
                    unsafe { tile.set_data("id", a.id.clone()); }
                    if let Some(sh) = shw.upgrade() {
                        let (id, t2) = (a.id.clone(), tile.downgrade());
                        let g = gtk::GestureClick::new();
                        g.set_button(gdk::BUTTON_SECONDARY);
                        g.connect_pressed(move |_, _, _, _| {
                            let label = if sh.is_pinned(&id) { "Retirer de la barre" } else { "Épingler à la barre" };
                            let (sh2, id2) = (sh.clone(), id.clone());
                            if let Some(t2) = t2.upgrade() { dock::context_menu(&t2, vec![(label, Box::new(move || sh2.toggle_pin(&id2)))]); }
                        });
                        tile.add_controller(g);
                    }
                    flow.append(&tile);
                }
                if let Some(first) = flow.child_at_index(0) {
                    flow.select_child(&first);
                }
            })
        };
        {
            let r = refill.clone();
            let (files, files_title, win2) = (files.clone(), files_title.clone(), win.clone());
            let gen = std::sync::Arc::new(std::sync::atomic::AtomicU64::new(0));
            let empty2 = empty.clone();
            entry.connect_search_changed(move |e| {
                r();
                let q = e.text().to_string();
                use std::sync::atomic::Ordering;
                let my = gen.fetch_add(1, Ordering::SeqCst) + 1;
                while let Some(c) = files.first_child() { files.remove(&c); }
                files.set_visible(false);
                files_title.set_visible(false);
                if q.trim().chars().count() < 2 { return; }
                let (files, files_title, gen, win2, empty3) = (files.clone(), files_title.clone(), gen.clone(), win2.clone(), empty2.clone());
                let gen2 = gen.clone();
                util::run_async(
                    move || {
                        // petite attente : on ne cherche pas à chaque lettre tapée vite
                        std::thread::sleep(std::time::Duration::from_millis(300));
                        let home = glib::home_dir();
                        let stale = || gen2.load(Ordering::SeqCst) != my;
                        if stale() { return Vec::new(); }
                        claude_core::files::search(&home, &q, 6, 4000, &stale)
                    },
                    move |found| {
                        if gen.load(Ordering::SeqCst) != my { return; } // une recherche plus récente a remplacé celle-ci
                        if !found.is_empty() { empty3.set_visible(false); }
                        files_title.set_visible(!found.is_empty());
                        files.set_visible(!found.is_empty());
                        for p in found {
                            files.append(&file_row(&p, &win2));
                        }
                    },
                );
            });
        }
        {
            let (flow, win, calc_btn, web_btn) = (flow.clone(), win.clone(), calc_btn.clone(), web_btn.clone());
            entry.connect_activate(move |_| {
                if calc_btn.is_visible() {
                    calc_btn.emit_clicked();
                } else if let Some(c) = flow.selected_children().first() {
                    c.activate();
                } else if web_btn.is_visible() {
                    web_btn.emit_clicked();
                } else {
                    win.set_visible(false);
                }
            });
        }
        for f in [&flow, &recent_flow] {
            let shw = Rc::downgrade(sh);
            f.connect_child_activated(move |_, child| {
                unsafe {
                    if let Some(cmd) = child.data::<Vec<String>>("cmd") {
                        util::spawn(cmd.as_ref());
                    }
                    if let (Some(id), Some(sh)) = (child.data::<String>("id").map(|p| p.as_ref().clone()), shw.upgrade()) {
                        let mut c = sh.config.borrow_mut();
                        c.recent.retain(|x| *x != id);
                        c.recent.insert(0, id);
                        c.recent.truncate(6);
                        c.save();
                    }
                }
                if let Some(w) = child.root().and_downcast::<gtk::Window>() {
                    w.set_visible(false);
                }
            });
        }

        let keys = gtk::EventControllerKey::new();
        {
            let (win, flow, entry) = (win.clone(), flow.clone(), entry.clone());
            keys.connect_key_pressed(move |_, key, _, _| match key {
                gdk::Key::Escape => { win.set_visible(false); glib::Propagation::Stop }
                gdk::Key::Down | gdk::Key::Up | gdk::Key::Left | gdk::Key::Right if entry.has_focus() => {
                    if let Some(c) = flow.selected_children().first() { c.grab_focus(); }
                    glib::Propagation::Proceed
                }
                _ => glib::Propagation::Proceed,
            });
        }
        win.add_controller(keys);

        StartMenu { win, entry, apps, refill, card }
    }

    /// Place le menu près de la barre (en bas ou en haut).
    pub fn set_top(&self, top: bool) {
        self.card.set_valign(if top { gtk::Align::Start } else { gtk::Align::End });
        self.card.set_margin_bottom(if top { 0 } else { 80 });
        self.card.set_margin_top(if top { 80 } else { 0 });
    }

    pub fn toggle(&self) {
        if self.win.is_visible() {
            self.win.set_visible(false);
        } else {
            *self.apps.borrow_mut() = dock::all_apps();
            self.entry.set_text("");
            (self.refill)();
            self.win.present();
            self.entry.grab_focus();
        }
    }
}

fn file_row(p: &std::path::Path, win: &gtk::ApplicationWindow) -> gtk::Button {
    let b = gtk::Button::new();
    b.add_css_class("flat");
    b.add_css_class("file-row");
    let h = gtk::Box::new(gtk::Orientation::Horizontal, 10);
    let is_dir = p.is_dir();
    h.append(&gtk::Image::from_icon_name(if is_dir { "folder" } else { "text-x-generic" }));
    let name = gtk::Label::new(Some(&p.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default()));
    name.set_xalign(0.0);
    name.set_ellipsize(gtk::pango::EllipsizeMode::Middle);
    h.append(&name);
    let dir = gtk::Label::new(Some(&p.parent().map(|d| d.to_string_lossy().replace(&*glib::home_dir().to_string_lossy(), "~")).unwrap_or_default()));
    dir.add_css_class("dim");
    dir.set_hexpand(true);
    dir.set_xalign(1.0);
    dir.set_ellipsize(gtk::pango::EllipsizeMode::Start);
    h.append(&dir);
    b.set_child(Some(&h));
    let (p, win) = (p.to_path_buf(), win.clone());
    b.connect_clicked(move |_| {
        win.set_visible(false);
        if p.is_dir() {
            util::spawn(&["rustyfiles-launch".to_string(), p.to_string_lossy().to_string()]);
        } else {
            let uri = gtk::gio::File::for_path(&p).uri();
            let _ = gtk::gio::AppInfo::launch_default_for_uri(&uri, None::<&gtk::gio::AppLaunchContext>);
        }
    });
    b
}

fn app_tile(a: &App, _win: &gtk::ApplicationWindow) -> gtk::FlowBoxChild {
    let v = gtk::Box::new(gtk::Orientation::Vertical, 6);
    v.add_css_class("app-tile");
    let img = match a.icon.as_deref() {
        Some(n) if n.starts_with('/') => gtk::Image::from_file(n),
        Some(n) => gtk::Image::from_icon_name(n),
        None => gtk::Image::from_icon_name("application-x-executable"),
    };
    img.set_pixel_size(44);
    v.append(&img);
    let l = gtk::Label::new(Some(&a.name));
    l.set_ellipsize(gtk::pango::EllipsizeMode::End);
    l.set_max_width_chars(11);
    l.set_justify(gtk::Justification::Center);
    v.append(&l);
    let child = gtk::FlowBoxChild::new();
    child.set_child(Some(&v));
    child.set_tooltip_text(Some(&a.name));
    unsafe { child.set_data("cmd", dock::app_cmdline(a)); }
    child
}

/// Copie un texte dans le presse-papiers.
pub fn copy_text(t: &str) {
    if let Ok(mut c) = std::process::Command::new("wl-copy").stdin(std::process::Stdio::piped()).spawn() {
        use std::io::Write;
        if let Some(mut i) = c.stdin.take() { let _ = i.write_all(t.as_bytes()); }
        std::thread::spawn(move || { let _ = c.wait(); });
    }
}

/// Ouvre une adresse web (Chrome s'il est installé, sinon le navigateur par défaut).
pub fn open_url(url: &str) {
    let chrome = ["google-chrome", "google-chrome-stable"].into_iter().find(|b| glib::find_program_in_path(b).is_some());
    match chrome {
        Some(b) => util::spawn_str(&[b, url]),
        None => util::spawn_str(&["xdg-open", url]),
    }
}

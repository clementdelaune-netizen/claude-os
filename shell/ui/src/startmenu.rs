//! Menu Démarrer : recherche, grille d'applis, boutons d'alimentation.
use std::cell::RefCell;
use std::rc::Rc;

use claude_core::apps::{exec_cmdline, App};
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
        entry.set_placeholder_text(Some("Rechercher une application"));
        entry.add_css_class("menu-search");
        card.append(&entry);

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
        for (icon, tip, cmd) in [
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
            Rc::new(move || {
                while let Some(c) = flow.first_child() { flow.remove(&c); }
                let list = apps.borrow();
                let found = search::filter(&list, &entry.text());
                empty.set_visible(found.is_empty());
                for a in found {
                    flow.append(&app_tile(a, &win));
                }
                if let Some(first) = flow.child_at_index(0) {
                    flow.select_child(&first);
                }
            })
        };
        {
            let r = refill.clone();
            entry.connect_search_changed(move |_| r());
        }
        {
            let (flow, win) = (flow.clone(), win.clone());
            entry.connect_activate(move |_| {
                if let Some(c) = flow.selected_children().first() {
                    c.activate();
                } else {
                    win.set_visible(false);
                }
            });
        }
        flow.connect_child_activated(|_, child| {
            child.child().and_then(|c| c.first_child()).map(|_| ());
            unsafe {
                if let Some(cmd) = child.data::<Vec<String>>("cmd") {
                    util::spawn(cmd.as_ref());
                }
            }
            if let Some(w) = child.root().and_downcast::<gtk::Window>() {
                w.set_visible(false);
            }
        });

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

        StartMenu { win, entry, apps, refill }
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
    unsafe { child.set_data("cmd", exec_cmdline(&a.exec)); }
    child
}

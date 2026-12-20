//! Appli Paramètres : apparence, Wi-Fi, son, barre des tâches, à propos.
use gtk::glib;
use gtk::prelude::*;

use crate::{dock, tray, util, ShellRef};

pub fn show(sh: &ShellRef) {
    if let Some(w) = sh.settings.borrow().as_ref() {
        w.present();
        return;
    }
    let win = gtk::Window::builder().title("Paramètres").default_width(760).default_height(540).build();
    win.set_application(Some(&sh.app));
    win.add_css_class("settings");
    let stack = gtk::Stack::new();
    stack.set_transition_type(gtk::StackTransitionType::Crossfade);
    stack.set_hexpand(true);
    let side = gtk::StackSidebar::new();
    side.set_stack(&stack);
    side.set_size_request(190, -1);
    let root = gtk::Box::new(gtk::Orientation::Horizontal, 0);
    root.append(&side);
    root.append(&gtk::Separator::new(gtk::Orientation::Vertical));
    root.append(&stack);
    win.set_child(Some(&root));

    stack.add_titled(&appearance(sh, &win), Some("appearance"), "Apparence");
    let (wifi_page, wifi_refresh) = wifi_page();
    stack.add_titled(&wifi_page, Some("wifi"), "Wi-Fi");
    stack.add_titled(&sound_page(), Some("sound"), "Son");
    stack.add_titled(&dock_page(sh), Some("dock"), "Barre des tâches");
    stack.add_titled(&desktop_page(sh), Some("desktop"), "Bureau et widgets");
    stack.add_titled(&devices_page(), Some("devices"), "Bluetooth et imprimantes");
    stack.add_titled(&display_page(sh), Some("display"), "Écran et veille");
    stack.add_titled(&startup_page(sh), Some("startup"), "Applis au démarrage");
    stack.add_titled(&input_page(sh), Some("input"), "Clavier et souris");
    stack.add_titled(&datetime_page(), Some("datetime"), "Date et heure");
    stack.add_titled(&account_page(), Some("account"), "Compte");
    stack.add_titled(&about_page(), Some("about"), "À propos");
    stack.connect_visible_child_name_notify(move |s| {
        if s.visible_child_name().as_deref() == Some("wifi") { wifi_refresh(true); }
    });

    let shw = std::rc::Rc::downgrade(sh);
    win.connect_close_request(move |_| {
        if let Some(sh) = shw.upgrade() { *sh.settings.borrow_mut() = None; }
        glib::Propagation::Proceed
    });
    *sh.settings.borrow_mut() = Some(win.clone());
    win.present();
}

fn page(title: &str) -> (gtk::ScrolledWindow, gtk::Box) {
    let v = gtk::Box::new(gtk::Orientation::Vertical, 14);
    v.set_margin_top(24);
    v.set_margin_bottom(24);
    v.set_margin_start(28);
    v.set_margin_end(28);
    let t = gtk::Label::new(Some(title));
    t.add_css_class("title-1");
    t.add_css_class("settings-title");
    t.set_halign(gtk::Align::Start);
    v.append(&t);
    let sc = gtk::ScrolledWindow::builder().child(&v).hscrollbar_policy(gtk::PolicyType::Never).build();
    (sc, v)
}

fn row(label: &str, sub: Option<&str>, widget: &impl IsA<gtk::Widget>) -> gtk::Box {
    let r = gtk::Box::new(gtk::Orientation::Horizontal, 12);
    r.add_css_class("settings-row");
    let col = gtk::Box::new(gtk::Orientation::Vertical, 2);
    col.set_hexpand(true);
    let l = gtk::Label::new(Some(label));
    l.set_xalign(0.0);
    col.append(&l);
    if let Some(s) = sub {
        let d = gtk::Label::new(Some(s));
        d.set_xalign(0.0);
        d.add_css_class("dim");
        d.set_wrap(true);
        col.append(&d);
    }
    r.append(&col);
    widget.set_valign(gtk::Align::Center);
    r.append(widget);
    r
}

fn appearance(sh: &ShellRef, win: &gtk::Window) -> gtk::ScrolledWindow {
    let (sc, v) = page("Apparence");
    let dark = gtk::Switch::new();
    dark.set_active(sh.config.borrow().theme != "light");
    {
        let sh = sh.clone();
        dark.connect_active_notify(move |s| sh.set_theme(if s.is_active() { "dark" } else { "light" }));
    }
    v.append(&row("Thème sombre", Some("Désactive pour passer en thème clair."), &dark));
    let accents = gtk::Box::new(gtk::Orientation::Horizontal, 6);
    for (name, col) in crate::ACCENTS {
        let b = gtk::Button::new();
        b.add_css_class("accent-dot");
        b.set_tooltip_text(Some(name));
        let css = gtk::CssProvider::new();
        css.load_from_string(&format!("button {{ background: {col}; }}"));
        #[allow(deprecated)]
        b.style_context().add_provider(&css, gtk::STYLE_PROVIDER_PRIORITY_APPLICATION + 1);
        let sh2 = sh.clone();
        b.connect_clicked(move |_| {
            { let mut c = sh2.config.borrow_mut(); c.accent = name.to_string(); c.save(); }
            sh2.apply_theme();
        });
        accents.append(&b);
    }
    v.append(&row("Couleur d'accent", None, &accents));

    // mode nuit
    let night = gtk::Switch::new();
    night.set_active(sh.config.borrow().night);
    v.append(&row("Mode nuit", Some("Couleurs plus chaudes le soir pour reposer les yeux."), &night));
    let (start, end) = { let c = sh.config.borrow(); (c.night_start, c.night_end) };
    let start_w = time_picker(start);
    let end_w = time_picker(end);
    let hours = gtk::Box::new(gtk::Orientation::Vertical, 8);
    hours.append(&row("S'active à", None, &start_w.0));
    hours.append(&row("Se désactive à", None, &end_w.0));
    hours.set_sensitive(night.is_active());
    v.append(&hours);
    let save_night: std::rc::Rc<dyn Fn()> = {
        let (sh, night, hours) = (sh.clone(), night.clone(), hours.clone());
        let (sh_, sm_, eh_, em_) = (start_w.1.clone(), start_w.2.clone(), end_w.1.clone(), end_w.2.clone());
        std::rc::Rc::new(move || {
            {
                let mut c = sh.config.borrow_mut();
                c.night = night.is_active();
                c.night_start = (sh_.value() as u8, sm_.value() as u8);
                c.night_end = (eh_.value() as u8, em_.value() as u8);
                c.save();
            }
            hours.set_sensitive(night.is_active());
            sh.apply_night();
        })
    };
    // on attend 600 ms sans changement avant d'appliquer (évite de relancer wlsunset à chaque clic)
    let pending: std::rc::Rc<std::cell::RefCell<Option<glib::SourceId>>> = Default::default();
    let debounced: std::rc::Rc<dyn Fn()> = {
        let (f, pending) = (save_night.clone(), pending.clone());
        std::rc::Rc::new(move || {
            if let Some(id) = pending.borrow_mut().take() { id.remove(); }
            let (f, p2) = (f.clone(), pending.clone());
            *pending.borrow_mut() = Some(glib::timeout_add_local_once(std::time::Duration::from_millis(600), move || { p2.borrow_mut().take(); f(); }));
        })
    };
    { let f = debounced.clone(); night.connect_active_notify(move |_| f()); }
    for sp in [&start_w.1, &start_w.2, &end_w.1, &end_w.2] {
        let f = debounced.clone();
        sp.connect_value_changed(move |_| f());
    }

    let preview = gtk::Picture::new();
    preview.set_content_fit(gtk::ContentFit::Cover);
    preview.set_size_request(320, 180);
    preview.add_css_class("wall-preview");
    crate::wallpaper::set_picture(&preview, sh.config.borrow().wallpaper.as_deref());
    v.append(&preview);
    let btns = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    let choose = gtk::Button::with_label("Choisir une image…");
    choose.add_css_class("suggested-action");
    let reset = gtk::Button::with_label("Fond par défaut");
    btns.append(&choose);
    btns.append(&reset);
    v.append(&btns);
    {
        let (sh, w) = (sh.clone(), win.clone());
        choose.connect_clicked(move |_| crate::wallpaper::choose_wallpaper(&sh, Some(&w)));
    }
    {
        let (sh, p) = (sh.clone(), preview.clone());
        reset.connect_clicked(move |_| { sh.set_wallpaper(None); crate::wallpaper::set_picture(&p, None); });
    }
    // l'aperçu suit le fond d'écran choisi
    {
        let (sh, p) = (std::rc::Rc::downgrade(sh), preview.clone());
        let mut last = None::<String>;
        glib::timeout_add_local(std::time::Duration::from_millis(700), move || {
            let Some(sh) = sh.upgrade() else { return glib::ControlFlow::Break };
            let cur = sh.config.borrow().wallpaper.clone();
            if cur != last { crate::wallpaper::set_picture(&p, cur.as_deref()); last = cur; }
            if p.root().is_none() { return glib::ControlFlow::Break; }
            glib::ControlFlow::Continue
        });
    }
    sc
}

fn toggle_row(v: &gtk::Box, sh: &ShellRef, label: &str, sub: &str, get: fn(&crate::config::Config) -> bool, set: fn(&mut crate::config::Config, bool)) {
    let sw = gtk::Switch::new();
    sw.set_active(get(&sh.config.borrow()));
    let sh = sh.clone();
    sw.connect_active_notify(move |s| {
        { let mut c = sh.config.borrow_mut(); set(&mut c, s.is_active()); c.save(); }
        sh.refresh_widgets();
    });
    v.append(&row(label, Some(sub), &sw));
}

fn desktop_page(sh: &ShellRef) -> gtk::ScrolledWindow {
    let (sc, v) = page("Bureau et widgets");
    toggle_row(&v, sh, "Icônes sur le bureau", "Dossier perso et Corbeille (double-clic pour ouvrir).", |c| c.desktop_icons, |c, b| c.desktop_icons = b);
    toggle_row(&v, sh, "Sons des notifications", "Un petit son quand une notification arrive.", |c| c.sounds, |c, b| c.sounds = b);
    toggle_row(&v, sh, "Son au démarrage", "Un petit son à l'ouverture de la session.", |c| c.startup_sound, |c, b| c.startup_sound = b);
    let t = gtk::Label::new(Some("Widgets"));
    t.add_css_class("section-title");
    t.set_xalign(0.0);
    v.append(&t);
    for (id, name, desc) in crate::widgets::ALL {
        let sw = gtk::Switch::new();
        sw.set_active(sh.config.borrow().widgets.iter().any(|w| w == id));
        let sh2 = sh.clone();
        sw.connect_active_notify(move |s| {
            {
                let mut c = sh2.config.borrow_mut();
                c.widgets.retain(|w| w != id);
                if s.is_active() { c.widgets.push(id.to_string()); }
                c.save();
            }
            sh2.refresh_widgets();
        });
        v.append(&row(name, Some(desc), &sw));
    }
    let city = gtk::Entry::new();
    city.set_placeholder_text(Some("ex. Lyon"));
    city.set_text(&sh.config.borrow().city);
    let sh2 = sh.clone();
    city.connect_activate(move |e| {
        { let mut c = sh2.config.borrow_mut(); c.city = e.text().trim().to_string(); c.save(); }
        sh2.refresh_widgets();
    });
    v.append(&row("Ville pour la météo", Some("Tape ta ville puis Entrée."), &city));
    sc
}

fn devices_page() -> gtk::ScrolledWindow {
    let (sc, v) = page("Bluetooth et imprimantes");
    let bt = gtk::Button::with_label("Ouvrir");
    bt.connect_clicked(|_| util::spawn_str(&["blueman-manager"]));
    v.append(&row("Appareils Bluetooth", Some("Souris, casque, clavier sans fil (si ton PC a le Bluetooth)."), &bt));
    let pr = gtk::Button::with_label("Ouvrir");
    pr.connect_clicked(|_| util::spawn_str(&["system-config-printer"]));
    v.append(&row("Imprimantes", Some("Ajouter ou régler une imprimante."), &pr));
    sc
}

/// Sélecteur d'heure : (conteneur, heures, minutes).
fn time_picker(t: (u8, u8)) -> (gtk::Box, gtk::SpinButton, gtk::SpinButton) {
    let b = gtk::Box::new(gtk::Orientation::Horizontal, 4);
    let h = gtk::SpinButton::with_range(0.0, 23.0, 1.0);
    let m = gtk::SpinButton::with_range(0.0, 55.0, 5.0);
    for sp in [&h, &m] {
        sp.set_wrap(true);
        sp.set_numeric(true);
        sp.connect_output(|sp| { sp.set_text(&format!("{:02}", sp.value() as u32)); glib::Propagation::Stop });
    }
    h.set_value(t.0 as f64);
    m.set_value((t.1 - t.1 % 5) as f64);
    b.append(&h);
    b.append(&gtk::Label::new(Some(":")));
    b.append(&m);
    (b, h, m)
}

fn wifi_page() -> (gtk::ScrolledWindow, std::rc::Rc<dyn Fn(bool)>) {
    let (sc, v) = page("Wi-Fi");
    let (content, refresh) = tray::wifi_list(None, None);
    v.append(&content);
    refresh(false);
    (sc, refresh)
}

fn sound_page() -> gtk::ScrolledWindow {
    let (sc, v) = page("Son");
    let scale = gtk::Scale::with_range(gtk::Orientation::Horizontal, 0.0, 100.0, 1.0);
    scale.set_size_request(260, -1);
    let mute = gtk::Switch::new();
    match tray::read_volume_now() {
        Some((p, m)) => { scale.set_value(p as f64); mute.set_active(m); }
        None => {
            scale.set_sensitive(false);
            mute.set_sensitive(false);
            let l = gtk::Label::new(Some("Aucune sortie audio détectée."));
            l.add_css_class("dim");
            l.set_xalign(0.0);
            v.append(&l);
        }
    }
    scale.connect_value_changed(|s| tray::set_volume_coalesced(s.value().round() as u8));
    mute.connect_active_notify(|m| util::spawn_str(&["wpctl", "set-mute", "@DEFAULT_AUDIO_SINK@", if m.is_active() { "1" } else { "0" }]));
    v.append(&row("Volume", None, &scale));
    v.append(&row("Couper le son", None, &mute));
    sc
}

fn dock_page(sh: &ShellRef) -> gtk::ScrolledWindow {
    let (sc, v) = page("Barre des tâches");
    {
        let sizes = ["petit", "moyen", "grand"];
        let dd = gtk::DropDown::from_strings(&["Petite", "Moyenne", "Grande"]);
        dd.set_selected(sizes.iter().position(|x| *x == sh.config.borrow().dock_size).unwrap_or(1) as u32);
        let sh2 = sh.clone();
        dd.connect_selected_notify(move |d| {
            { let mut c = sh2.config.borrow_mut(); c.dock_size = sizes[(d.selected() as usize).min(2)].into(); c.save(); }
            sh2.refresh_dock();
        });
        v.append(&row("Taille de la barre", None, &dd));
        let sw = gtk::Switch::new();
        sw.set_active(sh.config.borrow().dock_autohide);
        let sh2 = sh.clone();
        sw.connect_active_notify(move |s| {
            { let mut c = sh2.config.borrow_mut(); c.dock_autohide = s.is_active(); c.save(); }
            sh2.refresh_dock();
        });
        v.append(&row("Cacher la barre automatiquement", Some("Elle revient quand la souris touche le bas de l'écran."), &sw));
    }
    let hint = gtk::Label::new(Some("Applis épinglées dans la barre du bas. Astuce : clic droit sur une appli du menu Démarrer → « Épingler à la barre »."));
    hint.set_wrap(true);
    hint.set_xalign(0.0);
    hint.add_css_class("dim");
    v.append(&hint);
    let list = gtk::Box::new(gtk::Orientation::Vertical, 6);
    v.append(&list);
    let add_title = gtk::Label::new(Some("Ajouter une appli"));
    add_title.set_xalign(0.0);
    add_title.add_css_class("section-title");
    v.append(&add_title);
    let addable = gtk::FlowBox::new();
    addable.set_selection_mode(gtk::SelectionMode::None);
    addable.set_max_children_per_line(4);
    v.append(&addable);

    let fill: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn()>>>> = Default::default();
    let f: std::rc::Rc<dyn Fn()> = {
        let (shw, list, addable, fill2) = (std::rc::Rc::downgrade(sh), list.downgrade(), addable.downgrade(), std::rc::Rc::downgrade(&fill));
        std::rc::Rc::new(move || {
            let (Some(sh), Some(list), Some(addable)) = (shw.upgrade(), list.upgrade(), addable.upgrade()) else { return };
            while let Some(c) = list.first_child() { list.remove(&c); }
            while let Some(c) = addable.first_child() { addable.remove(&c); }
            let apps = dock::all_apps();
            let pinned = sh.config.borrow().pinned.clone();
            for id in &pinned {
                let name = dock::find_app(&apps, id).map(|a| a.name).unwrap_or_else(|| if id == "google-chrome" { "Google Chrome (s'installe à la 1re connexion)".into() } else { id.clone() });
                let rm = gtk::Button::from_icon_name("list-remove-symbolic");
                rm.set_tooltip_text(Some("Retirer"));
                let (sh2, id2, fill3) = (sh.clone(), id.clone(), fill2.clone());
                rm.connect_clicked(move |_| {
                    sh2.set_pinned(&id2, false);
                    let f = fill3.upgrade().and_then(|c| c.borrow().clone());
                    if let Some(f) = f { glib::idle_add_local_once(move || f()); }
                });
                list.append(&row(&name, None, &rm));
            }
            for a in apps.iter().filter(|a| !pinned.contains(&a.id)) {
                let b = gtk::Button::with_label(&format!("+ {}", a.name));
                let (sh2, id2, fill3) = (sh.clone(), a.id.clone(), fill2.clone());
                b.connect_clicked(move |_| {
                    sh2.set_pinned(&id2, true);
                    let f = fill3.upgrade().and_then(|c| c.borrow().clone());
                    if let Some(f) = f { glib::idle_add_local_once(move || f()); }
                });
                addable.append(&b);
            }
        })
    };
    *fill.borrow_mut() = Some(f.clone());
    f();
    // la page garde `fill` en vie tant qu'elle existe
    unsafe { sc.set_data("fill", fill); }
    sc
}

fn about_page() -> gtk::ScrolledWindow {
    let (sc, v) = page("À propos");
    let logo = gtk::Image::from_file("/usr/share/claude-os/logo.svg");
    logo.set_pixel_size(96);
    logo.set_halign(gtk::Align::Start);
    v.append(&logo);
    let cpu = std::fs::read_to_string("/proc/cpuinfo").ok()
        .and_then(|c| c.lines().find(|l| l.starts_with("model name")).and_then(|l| l.split(':').nth(1)).map(|s| s.trim().to_string()))
        .unwrap_or_else(|| "inconnu".into());
    let mem = std::fs::read_to_string("/proc/meminfo").ok().map(|m| {
        let get = |k: &str| m.lines().find(|l| l.starts_with(k)).and_then(|l| l.split_whitespace().nth(1)).and_then(|n| n.parse::<u64>().ok()).unwrap_or(0);
        let (total, avail) = (get("MemTotal:"), get("MemAvailable:"));
        format!("{:.1} Go utilisés sur {:.1} Go", (total - avail) as f64 / 1048576.0, total as f64 / 1048576.0)
    }).unwrap_or_default();
    let disk = util::output(&["df", "-h", "--output=used,size", "/"]).and_then(|o| o.lines().nth(1).map(|l| {
        let p: Vec<_> = l.split_whitespace().collect();
        format!("{} utilisés sur {}", p.first().unwrap_or(&"?"), p.get(1).unwrap_or(&"?"))
    })).unwrap_or_default();
    for (k, val) in [("Système", "Claude OS 1.0 (base Ubuntu 26.04 LTS)".to_string()), ("Processeur", cpu), ("Mémoire", mem), ("Disque", disk)] {
        let l = gtk::Label::new(Some(&val));
        l.set_selectable(true);
        v.append(&row(k, None, &l));
    }
    sc
}

fn minutes_dropdown(choices: &'static [u32], current: u32, on_change: impl Fn(u32) + 'static) -> gtk::DropDown {
    let labels: Vec<String> = choices.iter().map(|m| if *m == 0 { "Jamais".to_string() } else if *m >= 60 { format!("{} h", m / 60) } else { format!("{m} min") }).collect();
    let refs: Vec<&str> = labels.iter().map(|s| s.as_str()).collect();
    let dd = gtk::DropDown::from_strings(&refs);
    dd.set_selected(choices.iter().position(|m| *m == current).unwrap_or(0) as u32);
    dd.connect_selected_notify(move |d| on_change(choices[(d.selected() as usize).min(choices.len() - 1)]));
    dd
}

fn note(v: &gtk::Box, text: &str) -> gtk::Label {
    let l = gtk::Label::new(Some(text));
    l.set_wrap(true);
    l.set_xalign(0.0);
    l.add_css_class("dim");
    v.append(&l);
    l
}

fn section(v: &gtk::Box, text: &str) {
    let t = gtk::Label::new(Some(text));
    t.add_css_class("section-title");
    t.set_xalign(0.0);
    v.append(&t);
}

fn display_page(sh: &ShellRef) -> gtk::ScrolledWindow {
    let (sc, v) = page("Écran et veille");
    // taille du texte
    let sizes = [100u32, 115, 130, 150];
    let dd = gtk::DropDown::from_strings(&["Normale", "Un peu plus grande", "Grande", "Très grande"]);
    dd.set_selected(sizes.iter().position(|x| *x == sh.config.borrow().text_scale).unwrap_or(0) as u32);
    let sh2 = sh.clone();
    dd.connect_selected_notify(move |d| {
        { let mut c = sh2.config.borrow_mut(); c.text_scale = sizes[(d.selected() as usize).min(3)]; c.save(); }
        sh2.apply_text_scale();
    });
    v.append(&row("Taille du texte", Some("Pour toutes les applis (certaines au prochain lancement)."), &dd));
    // luminosité (écrans avec rétroéclairage réglable)
    let bright = util::output(&["brightnessctl", "-m", "-c", "backlight"])
        .and_then(|o| o.split(',').nth(3).map(|p| p.trim().trim_end_matches('%').to_string()))
        .and_then(|p| p.parse::<f64>().ok());
    let scale = gtk::Scale::with_range(gtk::Orientation::Horizontal, 5.0, 100.0, 1.0);
    scale.set_size_request(260, -1);
    match bright {
        Some(b) => scale.set_value(b),
        None => { scale.set_sensitive(false); scale.set_value(100.0); }
    }
    let pending: std::rc::Rc<std::cell::Cell<Option<glib::SourceId>>> = Default::default();
    scale.connect_value_changed(move |s| {
        let val = s.value().round() as u32;
        if let Some(id) = pending.take() { id.remove(); }
        let p2 = pending.clone();
        pending.set(Some(glib::timeout_add_local_once(std::time::Duration::from_millis(80), move || {
            p2.set(None);
            util::spawn_str(&["brightnessctl", "-q", "-c", "backlight", "set", &format!("{val}%")]);
        })));
    });
    v.append(&row("Luminosité", Some(if bright.is_some() { "Clarté de l'écran." } else { "Cet écran ne se règle pas d'ici : utilise les boutons de l'écran." }), &scale));
    section(&v, "Veille");
    let sh2 = sh.clone();
    let scr = minutes_dropdown(&[0, 2, 5, 10, 15, 30, 60], sh.config.borrow().idle_screen, move |m| {
        { let mut c = sh2.config.borrow_mut(); c.idle_screen = m; c.save(); }
        sh2.apply_idle();
    });
    v.append(&row("Éteindre l'écran après", Some("Sans toucher la souris ni le clavier."), &scr));
    let sh2 = sh.clone();
    let slp = minutes_dropdown(&[0, 15, 30, 60, 120], sh.config.borrow().idle_sleep, move |m| {
        { let mut c = sh2.config.borrow_mut(); c.idle_sleep = m; c.save(); }
        sh2.apply_idle();
    });
    v.append(&row("Mettre le PC en veille après", Some("Appuie sur le bouton marche ou une touche pour le réveiller."), &slp));
    sc
}

fn startup_page(sh: &ShellRef) -> gtk::ScrolledWindow {
    let (sc, v) = page("Applis au démarrage");
    note(&v, "Les applis cochées s'ouvrent toutes seules quand Claude OS démarre.");
    let chosen = sh.config.borrow().startup_apps.clone();
    for a in dock::all_apps() {
        let sw = gtk::Switch::new();
        sw.set_active(chosen.contains(&a.id));
        let (sh2, id) = (sh.clone(), a.id.clone());
        sw.connect_active_notify(move |s| {
            let mut c = sh2.config.borrow_mut();
            c.startup_apps.retain(|x| *x != id);
            if s.is_active() { c.startup_apps.push(id.clone()); }
            c.save();
        });
        let r = row(&a.name, None, &sw);
        let img = gtk::Image::from_icon_name(a.icon.as_deref().unwrap_or("application-x-executable"));
        img.set_pixel_size(28);
        r.prepend(&img);
        v.append(&r);
    }
    sc
}

const LAYOUTS: &[(&str, &str)] = &[("fr", "Français (AZERTY)"), ("be", "Belge (AZERTY)"), ("ch", "Suisse (QWERTZ)"), ("ca", "Canadien français"), ("us", "Anglais (QWERTY)")];

fn input_page(sh: &ShellRef) -> gtk::ScrolledWindow {
    let (sc, v) = page("Clavier et souris");
    let names: Vec<&str> = LAYOUTS.iter().map(|(_, n)| *n).collect();
    let dd = gtk::DropDown::from_strings(&names);
    dd.set_selected(LAYOUTS.iter().position(|(k, _)| *k == sh.config.borrow().kb_layout).unwrap_or(0) as u32);
    let sh2 = sh.clone();
    dd.connect_selected_notify(move |d| {
        { let mut c = sh2.config.borrow_mut(); c.kb_layout = LAYOUTS[(d.selected() as usize).min(LAYOUTS.len() - 1)].0.into(); c.save(); }
        sh2.apply_input();
    });
    v.append(&row("Disposition du clavier", Some("Si ça ne change pas tout de suite : ferme la session et rouvre-la."), &dd));
    let scale = gtk::Scale::with_range(gtk::Orientation::Horizontal, -10.0, 10.0, 1.0);
    scale.set_size_request(260, -1);
    scale.set_value(sh.config.borrow().mouse_speed as f64);
    scale.add_mark(0.0, gtk::PositionType::Bottom, Some("normal"));
    let pending: std::rc::Rc<std::cell::Cell<Option<glib::SourceId>>> = Default::default();
    let sh2 = sh.clone();
    scale.connect_value_changed(move |s| {
        let val = s.value().round() as i32;
        if let Some(id) = pending.take() { id.remove(); }
        let (p2, sh3) = (pending.clone(), sh2.clone());
        pending.set(Some(glib::timeout_add_local_once(std::time::Duration::from_millis(500), move || {
            p2.set(None);
            { let mut c = sh3.config.borrow_mut(); c.mouse_speed = val; c.save(); }
            sh3.apply_input();
        })));
    });
    v.append(&row("Vitesse de la souris", Some("À gauche plus lent, à droite plus rapide."), &scale));
    sc
}

fn datetime_page() -> gtk::ScrolledWindow {
    let (sc, v) = page("Date et heure");
    let status = note(&v, "");
    let refresh_status = {
        let status = status.downgrade();
        move || {
            let Some(status) = status.upgrade() else { return };
            let now = glib::DateTime::now_local().ok().and_then(|d| d.format("%A %d %B %Y, %H:%M").ok()).map(|s| s.to_string()).unwrap_or_default();
            status.set_text(&format!("Maintenant : {now}"));
        }
    };
    refresh_status();
    // heure automatique
    let ntp = gtk::Switch::new();
    ntp.set_active(util::output(&["timedatectl", "show", "-p", "NTP", "--value"]).map(|o| o.trim() == "yes").unwrap_or(true));
    ntp.connect_active_notify(|s| util::spawn_str(&["timedatectl", "set-ntp", if s.is_active() { "true" } else { "false" }]));
    v.append(&row("Mettre l'heure à jour toute seule", Some("Avec internet. Coupe-le pour régler l'heure à la main."), &ntp));
    // fuseau horaire
    let zones: Vec<String> = util::output(&["timedatectl", "list-timezones"]).map(|o| o.lines().map(|l| l.to_string()).collect()).unwrap_or_default();
    let current = util::output(&["timedatectl", "show", "-p", "Timezone", "--value"]).map(|o| o.trim().to_string()).unwrap_or_default();
    let refs: Vec<&str> = zones.iter().map(|s| s.as_str()).collect();
    let dd = gtk::DropDown::from_strings(&refs);
    dd.set_enable_search(true);
    dd.set_expression(Some(gtk::PropertyExpression::new(gtk::StringObject::static_type(), None::<gtk::Expression>, "string")));
    if let Some(i) = zones.iter().position(|z| *z == current) { dd.set_selected(i as u32); }
    let zones2 = zones.clone();
    let rs = refresh_status.clone();
    dd.connect_selected_notify(move |d| {
        if let Some(z) = zones2.get(d.selected() as usize) {
            let _ = std::process::Command::new("timedatectl").args(["set-timezone", z]).status();
            rs();
        }
    });
    v.append(&row("Fuseau horaire", Some("France : Europe/Paris. Tape pour chercher."), &dd));
    // réglage manuel
    section(&v, "Régler à la main");
    let now = glib::DateTime::now_local().ok();
    let cal = gtk::Calendar::new();
    let (hb, h, m) = time_picker(now.as_ref().map(|d| (d.hour() as u8, d.minute() as u8)).unwrap_or((12, 0)));
    let apply = gtk::Button::with_label("Appliquer");
    apply.add_css_class("suggested-action");
    let (cal2, h2, m2, ntp2) = (cal.clone(), h.clone(), m.clone(), ntp.clone());
    apply.connect_clicked(move |_| {
        let d = cal2.date();
        let when = format!("{:04}-{:02}-{:02} {:02}:{:02}:00", d.year(), d.month(), d.day_of_month(), h2.value() as u32, m2.value() as u32);
        ntp2.set_active(false);
        let _ = std::process::Command::new("timedatectl").args(["set-ntp", "false"]).status();
        let _ = std::process::Command::new("timedatectl").args(["set-time", &when]).status();
        refresh_status();
    });
    v.append(&cal);
    v.append(&row("Heure", None, &hb));
    v.append(&apply);
    sc
}

fn account_page() -> gtk::ScrolledWindow {
    let (sc, v) = page("Compte");
    let user = glib::user_name().to_string_lossy().to_string();
    let live = std::path::Path::new("/run/casper").exists() || std::fs::read_to_string("/proc/cmdline").map(|c| c.contains("boot=casper")).unwrap_or(false);
    if live {
        note(&v, "Tu es dans l'essai (clé USB) : le mot de passe se règle après l'installation.");
        return sc;
    }
    let has_pw = std::path::Path::new("/etc/claude-os/lock-at-login").exists();
    note(&v, &format!("Utilisateur : {user}. {}", if has_pw { "Un mot de passe est demandé au démarrage." } else { "Pas de mot de passe pour l'instant." }));
    let old = gtk::PasswordEntry::new();
    old.set_show_peek_icon(true);
    let new1 = gtk::PasswordEntry::new();
    new1.set_show_peek_icon(true);
    let new2 = gtk::PasswordEntry::new();
    new2.set_show_peek_icon(true);
    if has_pw { v.append(&row("Mot de passe actuel", None, &old)); }
    v.append(&row("Nouveau mot de passe", Some("Laisse vide pour ne plus avoir de mot de passe."), &new1));
    v.append(&row("Retape-le", None, &new2));
    let msg = note(&v, "");
    let btn = gtk::Button::with_label("Enregistrer");
    btn.add_css_class("suggested-action");
    btn.set_halign(gtk::Align::Start);
    v.append(&btn);
    btn.connect_clicked(move |_| {
        let (o, a, b) = (old.text().to_string(), new1.text().to_string(), new2.text().to_string());
        if a != b { msg.set_text("Les deux mots de passe ne sont pas pareils."); return; }
        if a.contains(['\n', ':']) { msg.set_text("Le mot de passe ne peut pas contenir « : »."); return; }
        let script = if a.is_empty() {
            format!("passwd -d {user} && rm -f /etc/claude-os/lock-at-login && echo '{user} ALL=(ALL) NOPASSWD: ALL' > /etc/sudoers.d/90-claude-os && chmod 440 /etc/sudoers.d/90-claude-os")
        } else {
            format!("IFS= read -r p && printf '%s:%s\\n' {user} \"$p\" | chpasswd && mkdir -p /etc/claude-os && touch /etc/claude-os/lock-at-login && rm -f /etc/sudoers.d/90-claude-os")
        };
        let mut input = String::new();
        if has_pw { input.push_str(&o); input.push('\n'); }
        if !a.is_empty() { input.push_str(&a); input.push('\n'); }
        let ok = std::process::Command::new("sudo")
            .args(["-S", "-p", "", "sh", "-c", &script])
            .stdin(std::process::Stdio::piped()).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null())
            .spawn()
            .and_then(|mut c| { use std::io::Write; if let Some(mut si) = c.stdin.take() { let _ = si.write_all(input.as_bytes()); } c.wait() })
            .map(|s| s.success()).unwrap_or(false);
        msg.set_text(if !ok { "Ça n'a pas marché : vérifie le mot de passe actuel." } else if a.is_empty() { "C'est fait : plus de mot de passe." } else { "C'est fait : le nouveau mot de passe sera demandé au prochain démarrage." });
    });
    sc
}

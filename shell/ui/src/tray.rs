//! Zone système : Wi-Fi, volume, horloge.
use claude_core::{clock, volume, wifi};
use gtk::glib;
use gtk::prelude::*;

use crate::{util, ShellRef};

pub fn read_volume_now() -> Option<(u8, bool)> { read_volume() }

pub fn build(sh: &ShellRef) -> gtk::Box {
    let b = gtk::Box::new(gtk::Orientation::Horizontal, 2);
    b.add_css_class("tray");
    b.append(&clipboard_button(sh));
    b.append(&notif_button());
    if let Some(bat) = battery_widget(sh) { b.append(&bat); }
    b.append(&wifi_button());
    b.append(&volume_button());
    b.append(&clock_button());
    b
}

fn tray_button(icon: &str, tip: &str) -> (gtk::MenuButton, gtk::Image) {
    let mb = gtk::MenuButton::new();
    mb.add_css_class("tray-item");
    mb.set_direction(gtk::ArrowType::Up);
    let img = gtk::Image::from_icon_name(icon);
    img.set_pixel_size(20);
    mb.set_child(Some(&img));
    mb.set_tooltip_text(Some(tip));
    (mb, img)
}

fn panel(title: &str) -> (gtk::Popover, gtk::Box) {
    let pop = gtk::Popover::new();
    pop.add_css_class("panel");
    let v = gtk::Box::new(gtk::Orientation::Vertical, 8);
    v.set_margin_top(10);
    v.set_margin_bottom(10);
    v.set_margin_start(10);
    v.set_margin_end(10);
    let t = gtk::Label::new(Some(title));
    t.add_css_class("panel-title");
    t.set_halign(gtk::Align::Start);
    v.append(&t);
    pop.set_child(Some(&v));
    (pop, v)
}

fn signal_icon(s: u8) -> &'static str {
    match s {
        0..=24 => "network-wireless-signal-weak-symbolic",
        25..=49 => "network-wireless-signal-ok-symbolic",
        50..=74 => "network-wireless-signal-good-symbolic",
        _ => "network-wireless-signal-excellent-symbolic",
    }
}

fn wifi_scan(rescan: bool) -> Option<Vec<wifi::Network>> {
    let r = if rescan { "auto" } else { "no" };
    util::output(&["nmcli", "-t", "-f", "ACTIVE,SSID,SIGNAL,SECURITY", "dev", "wifi", "list", "--rescan", r]).map(|o| wifi::parse_nmcli(&o))
}

/// Liste des réseaux Wi-Fi (utilisée par la barre et par les Paramètres).
/// Renvoie le widget et sa fonction d'actualisation.
pub fn wifi_list(pop: Option<gtk::Popover>, icon: Option<gtk::Image>) -> (gtk::Box, std::rc::Rc<dyn Fn(bool)>) {
    let v = gtk::Box::new(gtk::Orientation::Vertical, 8);
    let list = gtk::ListBox::new();
    list.add_css_class("net-list");
    list.set_selection_mode(gtk::SelectionMode::None);
    let scroll = gtk::ScrolledWindow::builder().min_content_height(240).max_content_height(320).propagate_natural_height(true).min_content_width(300).child(&list).build();
    let status = gtk::Label::new(None);
    status.add_css_class("dim");
    status.set_wrap(true);
    status.set_xalign(0.0);
    v.append(&scroll);
    v.append(&status);
    let more = gtk::Button::with_label("Paramètres réseau avancés…");
    more.add_css_class("flat");
    more.connect_clicked(|_| util::spawn_str(&["nm-connection-editor"]));
    v.append(&more);

    let refresh_cell: std::rc::Rc<std::cell::RefCell<Option<std::rc::Weak<dyn Fn(bool)>>>> = Default::default();
    let refresh: std::rc::Rc<dyn Fn(bool)> = {
        let (list, status, cell) = (list.downgrade(), status.downgrade(), refresh_cell.clone());
        std::rc::Rc::new(move |rescan: bool| {
            let (Some(list), Some(status)) = (list.upgrade(), status.upgrade()) else { return };
            let (img, pop, cell) = (icon.clone(), pop.clone(), cell.clone());
            util::run_async(move || wifi_scan(rescan), move |res| {
                while let Some(c) = list.first_child() { list.remove(&c); }
                match res {
                    None => {
                        if let Some(img) = &img { img.set_icon_name(Some("network-wireless-offline-symbolic")); }
                        status.set_text("Wi-Fi indisponible (aucune carte détectée ou service arrêté).");
                    }
                    Some(nets) if nets.is_empty() => {
                        if let Some(img) = &img { img.set_icon_name(Some("network-wireless-offline-symbolic")); }
                        status.set_text("Aucun réseau trouvé.");
                    }
                    Some(nets) => {
                        status.set_text("");
                        if let Some(img) = &img { img.set_icon_name(Some(nets.iter().find(|n| n.active).map(|n| signal_icon(n.signal)).unwrap_or("network-wireless-offline-symbolic"))); }
                        let again: std::rc::Rc<dyn Fn()> = {
                            let cell = cell.clone();
                            std::rc::Rc::new(move || {
                                if let Some(f) = cell.borrow().as_ref().and_then(|w| w.upgrade()) { f(false); }
                            })
                        };
                        for n in nets {
                            list.append(&net_row(&n, &status, &pop, again.clone()));
                        }
                    }
                }
            });
        })
    };
    *refresh_cell.borrow_mut() = Some(std::rc::Rc::downgrade(&refresh));
    (v, refresh)
}

fn wifi_button() -> gtk::MenuButton {
    let (mb, img) = tray_button("network-wireless-offline-symbolic", "Wi-Fi");
    let (pop, v) = panel("Wi-Fi");
    let (content, refresh) = wifi_list(Some(pop.clone()), Some(img.clone()));
    v.append(&content);
    mb.set_popover(Some(&pop));
    refresh(false);
    {
        let refresh = refresh.clone();
        pop.connect_show(move |_| refresh(true));
    }
    {
        let (refresh, pop) = (refresh.clone(), pop.clone());
        let mut n = 0u32;
        glib::timeout_add_seconds_local(10, move || {
            n += 1;
            // panneau ouvert : toutes les 10 s ; fermé : toutes les 60 s (pour l'icône)
            if pop.is_visible() || n % 6 == 0 { refresh(false); }
            glib::ControlFlow::Continue
        });
    }
    mb
}

fn net_row(n: &wifi::Network, status: &gtk::Label, pop: &Option<gtk::Popover>, again: std::rc::Rc<dyn Fn()>) -> gtk::Box {
    let col = gtk::Box::new(gtk::Orientation::Vertical, 4);
    let row = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    row.add_css_class("net-row");
    let ic = gtk::Image::from_icon_name(signal_icon(n.signal));
    row.append(&ic);
    let name = gtk::Label::new(Some(&n.ssid));
    name.set_hexpand(true);
    name.set_xalign(0.0);
    name.set_ellipsize(gtk::pango::EllipsizeMode::End);
    row.append(&name);
    if n.secured {
        row.append(&gtk::Image::from_icon_name("system-lock-screen-symbolic"));
    }
    col.append(&row);
    if n.active {
        let l = gtk::Label::new(Some("Connecté"));
        l.add_css_class("accent-text");
        row.append(&l);
        return col;
    }
    let btn = gtk::Button::with_label("Se connecter");
    btn.add_css_class("small");
    row.append(&btn);
    let pw = gtk::PasswordEntry::new();
    pw.set_show_peek_icon(true);
    pw.set_placeholder_text(Some("Mot de passe"));
    pw.set_visible(false);
    col.append(&pw);
    let ssid = n.ssid.clone();
    let secured = n.secured;
    let connect = {
        let (status, pw, pop) = (status.downgrade(), pw.downgrade(), pop.clone());
        std::rc::Rc::new(move || {
            let (Some(status), Some(pw)) = (status.upgrade(), pw.upgrade()) else { return };
            let again = again.clone();
            let pass = pw.text().to_string();
            status.set_text(&format!("Connexion à « {ssid} »…"));
            let ssid2 = ssid.clone();
            let (status, pop) = (status.clone(), pop.clone());
            util::run_async(
                move || {
                    // on repart d'un profil propre (un ancien essai raté peut garder un mauvais mot de passe)
                    let _ = std::process::Command::new("nmcli").args(["connection", "delete", "id", ssid2.as_str()]).output();
                    let mut args = vec!["nmcli", "--wait", "45", "dev", "wifi", "connect", ssid2.as_str()];
                    if !pass.is_empty() { args.push("password"); args.push(pass.as_str()); }
                    match std::process::Command::new(args[0]).args(&args[1..]).output() {
                        Ok(o) if o.status.success() => Ok(()),
                        Ok(o) => {
                            let _ = std::process::Command::new("nmcli").args(["connection", "delete", "id", ssid2.as_str()]).output();
                            Err(wifi_error(&format!("{}{}", String::from_utf8_lossy(&o.stderr), String::from_utf8_lossy(&o.stdout))))
                        }
                        Err(_) => Err("NetworkManager ne répond pas.".to_string()),
                    }
                },
                move |r: Result<(), String>| match r {
                    Ok(()) => { status.set_text("Connecté."); if let Some(p) = &pop { p.popdown(); } again(); }
                    Err(e) => status.set_text(&e),
                },
            );
        })
    };
    {
        let (pw, connect) = (pw.clone(), connect.clone());
        btn.connect_clicked(move |_| {
            if secured && !pw.is_visible() {
                pw.set_visible(true);
                pw.grab_focus();
            } else {
                connect();
            }
        });
    }
    pw.connect_activate(move |_| connect());
    col
}

/// Message clair à partir de l'erreur de nmcli.
fn wifi_error(raw: &str) -> String {
    let r = raw.to_lowercase();
    let why = if r.contains("secrets were required") || r.contains("802-11-wireless-security.psk") || r.contains("invalid") && r.contains("password") {
        "la box a refusé le mot de passe (vérifie majuscules et chiffres)"
    } else if r.contains("not authorized") || r.contains("insufficient privileges") {
        "autorisation refusée"
    } else if r.contains("timeout") || r.contains("timed out") {
        "la box ne répond pas (rapproche le PC ou réessaie)"
    } else if r.contains("no network with ssid") {
        "réseau introuvable, réessaie dans quelques secondes"
    } else {
        ""
    };
    let detail = raw.lines().map(str::trim).filter(|l| !l.is_empty()).last().unwrap_or("").trim_start_matches("Error: ").to_string();
    if why.is_empty() { format!("Échec de la connexion : {detail}") } else { format!("Échec : {why}.\n({detail})") }
}

fn vol_icon(v: Option<(u8, bool)>) -> &'static str {
    match v {
        None => "audio-volume-muted-symbolic",
        Some((_, true)) | Some((0, _)) => "audio-volume-muted-symbolic",
        Some((p, _)) if p < 34 => "audio-volume-low-symbolic",
        Some((p, _)) if p < 67 => "audio-volume-medium-symbolic",
        _ => "audio-volume-high-symbolic",
    }
}

fn read_volume() -> Option<(u8, bool)> {
    util::output(&["wpctl", "get-volume", "@DEFAULT_AUDIO_SINK@"]).and_then(|o| volume::parse_wpctl(&o))
}

fn volume_button() -> gtk::MenuButton {
    let (mb, img) = tray_button("audio-volume-muted-symbolic", "Volume");
    let (pop, v) = panel("Son");
    let row = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    let mute = gtk::ToggleButton::new();
    mute.set_icon_name("audio-volume-muted-symbolic");
    mute.set_tooltip_text(Some("Couper le son"));
    let scale = gtk::Scale::with_range(gtk::Orientation::Horizontal, 0.0, 100.0, 1.0);
    scale.set_hexpand(true);
    scale.set_size_request(220, -1);
    row.append(&mute);
    row.append(&scale);
    v.append(&row);
    let none = gtk::Label::new(Some("Aucune sortie audio détectée."));
    none.add_css_class("dim");
    v.append(&none);
    mb.set_popover(Some(&pop));

    let updating = std::rc::Rc::new(std::cell::Cell::new(false));
    let refresh = {
        let (img, scale, mute, none, row, updating) = (img.clone(), scale.clone(), mute.clone(), none.clone(), row.clone(), updating.clone());
        std::rc::Rc::new(move || {
            let (img, scale, mute, none, row, updating) = (img.clone(), scale.clone(), mute.clone(), none.clone(), row.clone(), updating.clone());
            util::run_async(read_volume, move |v| {
                updating.set(true);
                img.set_icon_name(Some(vol_icon(v)));
                none.set_visible(v.is_none());
                row.set_sensitive(v.is_some());
                img.set_opacity(if v.is_some() { 1.0 } else { 0.45 });
                if let Some((p, m)) = v {
                    scale.set_value(p as f64);
                    mute.set_active(m);
                }
                updating.set(false);
            });
        })
    };
    refresh();
    { let r = refresh.clone(); pop.connect_show(move |_| r()); }
    {
        let (img, updating) = (img.clone(), updating.clone());
        scale.connect_value_changed(move |s| {
            if updating.get() { return; }
            let p = s.value().round() as u8;
            set_volume_coalesced(p);
            img.set_icon_name(Some(vol_icon(Some((p, false)))));
        });
    }
    {
        let (refresh, updating) = (refresh.clone(), updating.clone());
        mute.connect_toggled(move |m| {
            if updating.get() { return; }
            util::spawn_str(&["wpctl", "set-mute", "@DEFAULT_AUDIO_SINK@", if m.is_active() { "1" } else { "0" }]);
            let r = refresh.clone();
            glib::timeout_add_local_once(std::time::Duration::from_millis(300), move || r());
        });
    }
    // molette sur l'icône
    let scroll = gtk::EventControllerScroll::new(gtk::EventControllerScrollFlags::VERTICAL);
    {
        let refresh = refresh.clone();
        scroll.connect_scroll(move |_, _, dy| {
            let step = if dy < 0.0 { "5%+" } else { "5%-" };
            util::spawn_str(&["wpctl", "set-volume", "-l", "1.0", "@DEFAULT_AUDIO_SINK@", step]);
            let r = refresh.clone();
            glib::timeout_add_local_once(std::time::Duration::from_millis(150), move || r());
            glib::Propagation::Stop
        });
    }
    mb.add_controller(scroll);
    mb
}

thread_local! {
    static VOL_PENDING: std::cell::Cell<Option<u8>> = const { std::cell::Cell::new(None) };
}

/// Regroupe les mouvements du curseur : un seul wpctl toutes les 80 ms, avec la dernière valeur.
pub fn set_volume_coalesced(p: u8) {
    let was_pending = VOL_PENDING.with(|v| v.replace(Some(p))).is_some();
    if !was_pending {
        glib::timeout_add_local_once(std::time::Duration::from_millis(80), || {
            if let Some(p) = VOL_PENDING.with(|v| v.take()) {
                let _ = std::process::Command::new("wpctl").args(["set-volume", "@DEFAULT_AUDIO_SINK@", &format!("{p}%")]).status();
            }
        });
    }
}

fn clock_button() -> gtk::MenuButton {
    let mb = gtk::MenuButton::new();
    mb.add_css_class("tray-item");
    mb.add_css_class("clock");
    mb.set_direction(gtk::ArrowType::Up);
    let col = gtk::Box::new(gtk::Orientation::Vertical, 0);
    let time = gtk::Label::new(None);
    time.add_css_class("clock-time");
    let date = gtk::Label::new(None);
    date.add_css_class("clock-date");
    col.append(&time);
    col.append(&date);
    mb.set_child(Some(&col));

    let (pop, v) = panel("");
    let long = gtk::Label::new(None);
    long.add_css_class("panel-title");
    if let Some(first) = v.first_child() { v.remove(&first); }
    v.append(&long);
    v.append(&gtk::Calendar::new());
    mb.set_popover(Some(&pop));

    let tick = move || {
        let now = chrono::Local::now().naive_local();
        let (t, d) = clock::format_fr(now);
        time.set_text(&t);
        date.set_text(&d);
        let mut l = clock::long_date_fr(now);
        if let Some(c) = l.get_mut(0..1) { c.make_ascii_uppercase(); }
        long.set_text(&l);
    };
    tick();
    glib::timeout_add_seconds_local(5, move || { tick(); glib::ControlFlow::Continue });
    mb
}

/// Batterie (seulement s'il y en a une) : icône + pourcentage, mis à jour toutes les 30 s.
/// Cachée par défaut : beaucoup de mini PC annoncent une fausse batterie.
fn battery_widget(sh: &ShellRef) -> Option<gtk::Box> {
    let first = claude_core::battery::read()?;
    let shw = std::rc::Rc::downgrade(sh);
    let show = move || shw.upgrade().map(|s| s.config.borrow().show_battery).unwrap_or(false);
    let b = gtk::Box::new(gtk::Orientation::Horizontal, 4);
    b.add_css_class("tray-item");
    let img = gtk::Image::from_icon_name(&claude_core::battery::icon(&first));
    img.set_pixel_size(18);
    let l = gtk::Label::new(Some(&format!("{} %", first.percent)));
    l.add_css_class("clock-date");
    b.append(&img);
    b.append(&l);
    b.set_tooltip_text(Some("Batterie"));
    b.set_visible(show());
    let bw = b.clone();
    let mut ticks = 0u32;
    glib::timeout_add_seconds_local(1, move || {
        let vis = show();
        if bw.is_visible() != vis { bw.set_visible(vis); }
        ticks += 1;
        if ticks % 30 != 0 { return glib::ControlFlow::Continue; }
        if let Some(bt) = claude_core::battery::read() {
            img.set_icon_name(Some(&claude_core::battery::icon(&bt)));
            l.set_text(&format!("{} %{}", bt.percent, if bt.charging { " ⚡" } else { "" }));
        }
        glib::ControlFlow::Continue
    });
    Some(b)
}

fn dnd_on() -> bool {
    util::output(&["makoctl", "mode"]).map(|o| o.lines().any(|l| l.trim() == "do-not-disturb")).unwrap_or(false)
}

/// Centre de notifications : historique + « Ne pas déranger ».
fn notif_button() -> gtk::MenuButton {
    let (mb, img) = tray_button(if dnd_on() { "notifications-disabled-symbolic" } else { "preferences-system-notifications-symbolic" }, "Notifications");
    let (pop, v) = panel("Notifications");
    pop.set_size_request(320, -1);
    let dnd = gtk::Switch::new();
    dnd.set_active(dnd_on());
    let r = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    let l = gtk::Label::new(Some("Ne pas déranger"));
    l.set_hexpand(true);
    l.set_xalign(0.0);
    r.append(&l);
    r.append(&dnd);
    v.append(&r);
    {
        let img = img.clone();
        dnd.connect_active_notify(move |s| {
            util::spawn_str(&["makoctl", "mode", if s.is_active() { "-a" } else { "-r" }, "do-not-disturb"]);
            img.set_icon_name(Some(if s.is_active() { "notifications-disabled-symbolic" } else { "preferences-system-notifications-symbolic" }));
        });
    }
    let list = gtk::Box::new(gtk::Orientation::Vertical, 6);
    let sc = gtk::ScrolledWindow::builder().child(&list).hscrollbar_policy(gtk::PolicyType::Never).max_content_height(360).propagate_natural_height(true).build();
    v.append(&sc);
    pop.connect_show(move |_| {
        while let Some(c) = list.first_child() { list.remove(&c); }
        let hist = util::output(&["makoctl", "history"]).map(|o| claude_core::notifs::parse_history(&o)).unwrap_or_default();
        if hist.is_empty() {
            let e = gtk::Label::new(Some("Aucune notification pour l'instant."));
            e.add_css_class("dim");
            list.append(&e);
        }
        for n in hist.iter().take(20) {
            let card = gtk::Box::new(gtk::Orientation::Vertical, 2);
            card.add_css_class("notif-card");
            let t = gtk::Label::new(Some(&n.summary));
            t.set_xalign(0.0);
            t.set_wrap(true);
            t.add_css_class("accent-text");
            card.append(&t);
            if !n.body.is_empty() {
                let b = gtk::Label::new(Some(&n.body));
                b.set_xalign(0.0);
                b.set_wrap(true);
                card.append(&b);
            }
            if !n.app.is_empty() {
                let a = gtk::Label::new(Some(&n.app));
                a.set_xalign(0.0);
                a.add_css_class("dim");
                card.append(&a);
            }
            list.append(&card);
        }
    });
    mb.set_popover(Some(&pop));
    mb
}

/// Presse-papiers : les derniers textes copiés (Win + V).
fn clipboard_button(sh: &ShellRef) -> gtk::MenuButton {
    let (mb, _img) = tray_button("edit-paste-symbolic", "Presse-papiers (Win + V)");
    let (pop, v) = panel("Presse-papiers");
    pop.set_size_request(320, -1);
    let list = gtk::Box::new(gtk::Orientation::Vertical, 4);
    let sc = gtk::ScrolledWindow::builder().child(&list).hscrollbar_policy(gtk::PolicyType::Never).max_content_height(360).propagate_natural_height(true).build();
    v.append(&sc);
    let wipe = gtk::Button::with_label("Vider l'historique");
    wipe.add_css_class("small");
    wipe.set_halign(gtk::Align::End);
    v.append(&wipe);
    {
        let pop2 = pop.clone();
        wipe.connect_clicked(move |_| { util::spawn_str(&["cliphist", "wipe"]); pop2.popdown(); });
    }
    {
        let pop2 = pop.downgrade();
        pop.connect_show(move |_| {
            while let Some(c) = list.first_child() { list.remove(&c); }
            let out = util::output(&["cliphist", "list"]).unwrap_or_default();
            let lines: Vec<String> = out.lines().take(15).map(|l| l.to_string()).collect();
            if lines.is_empty() {
                let e = gtk::Label::new(Some("Rien de copié pour l'instant. Copie un texte (Ctrl + C) et il apparaîtra ici."));
                e.set_wrap(true);
                e.add_css_class("dim");
                list.append(&e);
            }
            for line in lines {
                let preview = line.split_once('\t').map(|(_, p)| p.to_string()).unwrap_or_else(|| line.clone());
                let short: String = preview.chars().take(60).collect();
                let b = gtk::Button::with_label(&if preview.chars().count() > 60 { format!("{short}…") } else { short });
                b.add_css_class("clip-item");
                if let Some(l) = b.child().and_downcast::<gtk::Label>() { l.set_xalign(0.0); l.set_ellipsize(gtk::pango::EllipsizeMode::End); }
                let p3 = pop2.clone();
                b.connect_clicked(move |_| {
                    // recopie l'élément choisi
                    if let Ok(mut c) = std::process::Command::new("sh").args(["-c", "cliphist decode | wl-copy"]).stdin(std::process::Stdio::piped()).spawn() {
                        use std::io::Write;
                        if let Some(mut i) = c.stdin.take() { let _ = writeln!(i, "{line}"); }
                        std::thread::spawn(move || { let _ = c.wait(); });
                    }
                    if let Some(p) = p3.upgrade() { p.popdown(); }
                });
                list.append(&b);
            }
        });
    }
    mb.set_popover(Some(&pop));
    let mbw = mb.downgrade();
    *sh.clipboard_open.borrow_mut() = Some(std::rc::Rc::new(move || { if let Some(m) = mbw.upgrade() { m.popup(); } }));
    mb
}

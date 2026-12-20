//! Widgets du bureau (choisis dans Paramètres, aucun au début) et icônes du bureau.
use std::rc::Rc;

use claude_core::{clock, sysmon, weather};
use gtk::glib;
use gtk::prelude::*;

use crate::{util, ShellRef};

pub const ALL: &[(&str, &str, &str)] = &[
    ("clock", "Grande horloge", "L'heure et la date en grand."),
    ("notes", "Notes", "Un pense-bête gardé entre les redémarrages."),
    ("monitor", "Moniteur du PC", "Mémoire et processeur utilisés, en direct."),
    ("weather", "Météo", "La météo de ta ville (internet nécessaire)."),
];

pub fn build(sh: &ShellRef, overlay: &gtk::Overlay) {
    // icônes du bureau, en haut à gauche
    let icons = gtk::Box::new(gtk::Orientation::Vertical, 6);
    icons.set_halign(gtk::Align::Start);
    icons.set_valign(gtk::Align::Start);
    icons.set_margin_top(16);
    icons.set_margin_start(16);
    overlay.add_overlay(&icons);

    // colonne de widgets, en haut à droite
    let col = gtk::Box::new(gtk::Orientation::Vertical, 12);
    col.set_halign(gtk::Align::End);
    col.set_valign(gtk::Align::Start);
    col.set_margin_top(24);
    col.set_margin_end(24);
    overlay.add_overlay(&col);
    // grande horloge, au centre en haut
    let big = gtk::Box::new(gtk::Orientation::Vertical, 0);
    big.set_halign(gtk::Align::Center);
    big.set_valign(gtk::Align::Start);
    big.set_margin_top(90);
    big.set_can_target(false);
    overlay.add_overlay(&big);

    let refresh: Rc<dyn Fn()> = {
        let (shw, icons, col, big) = (Rc::downgrade(sh), icons.downgrade(), col.downgrade(), big.downgrade());
        Rc::new(move || {
            let (Some(sh), Some(icons), Some(col), Some(big)) = (shw.upgrade(), icons.upgrade(), col.upgrade(), big.upgrade()) else { return };
            for b in [&icons, &col, &big] {
                while let Some(c) = b.first_child() { b.remove(&c); }
            }
            let c = sh.config.borrow().clone();
            if c.desktop_icons {
                icons.append(&desk_icon("user-home", "Dossier perso", vec!["rustyfiles-launch".into(), glib::home_dir().to_string_lossy().to_string()]));
                let trash = glib::user_data_dir().join("Trash/files");
                icons.append(&desk_icon("user-trash", "Corbeille", vec!["rustyfiles-launch".into(), trash.to_string_lossy().to_string()]));
                if std::fs::read_to_string("/proc/cmdline").is_ok_and(|l| l.contains("boot=casper")) {
                    icons.append(&desk_icon("/usr/share/claude-os/logo.svg", "Installer Claude OS", vec!["claude-install".into()]));
                }
            }
            for w in &c.widgets {
                match w.as_str() {
                    "clock" => big.append(&big_clock()),
                    "notes" => col.append(&notes()),
                    "monitor" => col.append(&monitor()),
                    "weather" => col.append(&weather_card(&c.city)),
                    _ => {}
                }
            }
        })
    };
    refresh();
    *sh.widgets_refresh.borrow_mut() = Some(refresh);
}

fn card(title: &str) -> (gtk::Box, gtk::Box) {
    let c = gtk::Box::new(gtk::Orientation::Vertical, 6);
    c.add_css_class("widget-card");
    c.set_size_request(240, -1);
    let t = gtk::Label::new(Some(title));
    t.add_css_class("widget-title");
    t.set_xalign(0.0);
    c.append(&t);
    let body = gtk::Box::new(gtk::Orientation::Vertical, 4);
    c.append(&body);
    (c, body)
}

/// Relance `f` toutes les `secs` secondes tant que le widget existe.
fn every(w: &impl IsA<gtk::Widget>, secs: u32, f: impl Fn() + 'static) {
    f();
    let w = w.upcast_ref::<gtk::Widget>().downgrade();
    glib::timeout_add_seconds_local(secs, move || {
        match w.upgrade() {
            Some(w) if w.parent().is_some() => { f(); glib::ControlFlow::Continue }
            _ => glib::ControlFlow::Break,
        }
    });
}

fn big_clock() -> gtk::Box {
    let b = gtk::Box::new(gtk::Orientation::Vertical, 0);
    b.add_css_class("big-clock");
    let t = gtk::Label::new(None);
    t.add_css_class("big-time");
    let d = gtk::Label::new(None);
    d.add_css_class("big-date");
    b.append(&t);
    b.append(&d);
    let (t2, d2) = (t.downgrade(), d.downgrade());
    every(&b, 5, move || {
        let (Some(t), Some(d)) = (t2.upgrade(), d2.upgrade()) else { return };
        let now = chrono::Local::now().naive_local();
        t.set_text(&clock::format_fr(now).0);
        let mut l = clock::long_date_fr(now);
        if let Some(c) = l.get_mut(0..1) { c.make_ascii_uppercase(); }
        d.set_text(&l);
    });
    b
}

fn notes_path() -> std::path::PathBuf {
    glib::user_config_dir().join("claude-shell").join("notes.txt")
}

fn notes() -> gtk::Box {
    let (c, body) = card("Notes");
    let tv = gtk::TextView::new();
    tv.add_css_class("notes-text");
    tv.set_wrap_mode(gtk::WrapMode::WordChar);
    tv.set_size_request(240, 140);
    tv.buffer().set_text(&std::fs::read_to_string(notes_path()).unwrap_or_default());
    let pending: Rc<std::cell::RefCell<Option<glib::SourceId>>> = Default::default();
    tv.buffer().connect_changed(move |buf| {
        // sauvegarde 1 s après la dernière frappe
        if let Some(id) = pending.borrow_mut().take() { id.remove(); }
        let text = buf.text(&buf.start_iter(), &buf.end_iter(), false).to_string();
        let p2 = pending.clone();
        *pending.borrow_mut() = Some(glib::timeout_add_local_once(std::time::Duration::from_secs(1), move || {
            p2.borrow_mut().take();
            let p = notes_path();
            if let Some(d) = p.parent() { let _ = std::fs::create_dir_all(d); }
            let _ = std::fs::write(p, text);
        }));
    });
    body.append(&tv);
    c
}

fn monitor() -> gtk::Box {
    let (c, body) = card("Moniteur du PC");
    let mem_l = gtk::Label::new(None);
    mem_l.set_xalign(0.0);
    let mem_b = gtk::LevelBar::new();
    let cpu_l = gtk::Label::new(None);
    cpu_l.set_xalign(0.0);
    let cpu_b = gtk::LevelBar::new();
    for w in [mem_l.upcast_ref::<gtk::Widget>(), mem_b.upcast_ref(), cpu_l.upcast_ref(), cpu_b.upcast_ref()] {
        body.append(w);
    }
    let prev = std::cell::Cell::new(None::<(u64, u64)>);
    let (ml, mb, cl, cb) = (mem_l.downgrade(), mem_b.downgrade(), cpu_l.downgrade(), cpu_b.downgrade());
    every(&c, 2, move || {
        let (Some(ml), Some(mb), Some(cl), Some(cb)) = (ml.upgrade(), mb.upgrade(), cl.upgrade(), cb.upgrade()) else { return };
        if let Some((used, total)) = std::fs::read_to_string("/proc/meminfo").ok().and_then(|m| sysmon::mem(&m)) {
            ml.set_text(&format!("Mémoire : {:.1} / {:.1} Go", used as f64 / 1048576.0, total as f64 / 1048576.0));
            mb.set_value(used as f64 / total.max(1) as f64);
        }
        if let Some(now) = std::fs::read_to_string("/proc/stat").ok().and_then(|s| sysmon::cpu_times(&s)) {
            let p = prev.get().map(|p| sysmon::cpu_percent(p, now)).unwrap_or(0);
            prev.set(Some(now));
            cl.set_text(&format!("Processeur : {p} %"));
            cb.set_value(p as f64 / 100.0);
        }
    });
    c
}

fn weather_card(city: &str) -> gtk::Box {
    let (c, body) = card("Météo");
    let row = gtk::Box::new(gtk::Orientation::Horizontal, 10);
    let icon = gtk::Image::from_icon_name("weather-few-clouds-symbolic");
    icon.set_pixel_size(40);
    let temp = gtk::Label::new(Some("…"));
    temp.add_css_class("weather-temp");
    row.append(&icon);
    row.append(&temp);
    body.append(&row);
    let desc = gtk::Label::new(None);
    desc.set_xalign(0.0);
    desc.add_css_class("dim");
    body.append(&desc);
    if city.trim().is_empty() {
        temp.set_text("—");
        desc.set_text("Choisis ta ville dans Paramètres → Widgets.");
        return c;
    }
    let city = city.trim().to_string();
    let (iw, tw, dw) = (icon.downgrade(), temp.downgrade(), desc.downgrade());
    let busy = Rc::new(std::cell::Cell::new(false));
    every(&c, 1800, move || {
        if busy.replace(true) { return; }
        let (iw, tw, dw, city, busy) = (iw.clone(), tw.clone(), dw.clone(), city.clone(), busy.clone());
        util::run_async(
            move || fetch_weather(&city),
            move |res| {
                busy.set(false);
                let (Some(i), Some(t), Some(d)) = (iw.upgrade(), tw.upgrade(), dw.upgrade()) else { return };
                match res {
                    Some((name, temp, code)) => {
                        let (txt, ic) = weather::describe(code);
                        i.set_icon_name(Some(ic));
                        t.set_text(&format!("{:.0} °C", temp));
                        d.set_text(&format!("{txt} — {name}"));
                    }
                    None => { t.set_text("—"); d.set_text("Météo indisponible (pas d'internet ?)"); }
                }
            },
        );
    });
    c
}

fn url_encode(s: &str) -> String {
    s.bytes().map(|b| if b.is_ascii_alphanumeric() || b == b'-' { (b as char).to_string() } else { format!("%{b:02X}") }).collect()
}

fn fetch_weather(city: &str) -> Option<(String, f64, u32)> {
    let geo = util::output(&["curl", "-fsS", "--max-time", "15", &format!("https://geocoding-api.open-meteo.com/v1/search?count=1&language=fr&name={}", url_encode(city))])?;
    let (lat, lon, name) = weather::parse_geocode(&geo)?;
    let cur = util::output(&["curl", "-fsS", "--max-time", "15", &format!("https://api.open-meteo.com/v1/forecast?latitude={lat}&longitude={lon}&current=temperature_2m,weather_code")])?;
    let (t, code) = weather::parse_current(&cur)?;
    Some((name, t, code))
}

fn desk_icon(icon: &str, label: &str, cmd: Vec<String>) -> gtk::Button {
    let b = gtk::Button::new();
    b.add_css_class("desk-icon");
    let v = gtk::Box::new(gtk::Orientation::Vertical, 4);
    let img = if icon.starts_with('/') { gtk::Image::from_file(icon) } else { gtk::Image::from_icon_name(icon) };
    img.set_pixel_size(48);
    v.append(&img);
    let l = gtk::Label::new(Some(label));
    l.set_max_width_chars(12);
    l.set_wrap(true);
    l.set_justify(gtk::Justification::Center);
    v.append(&l);
    b.set_child(Some(&v));
    // double-clic pour ouvrir, comme sous Windows
    let g = gtk::GestureClick::new();
    g.connect_pressed(move |_, n, _, _| if n == 2 { util::spawn(&cmd); });
    b.add_controller(g);
    b
}

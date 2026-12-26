//! Appli « Capture d'écran » : écran entier ou zone, avec un délai.
use gtk::prelude::*;

use crate::{util, ShellRef};

pub fn show(sh: &ShellRef) {
    let win = gtk::Window::builder().title("Capture d'écran").default_width(380).resizable(false).build();
    win.set_application(Some(&sh.app));
    win.add_css_class("settings");
    let v = gtk::Box::new(gtk::Orientation::Vertical, 12);
    v.set_margin_top(20);
    v.set_margin_bottom(20);
    v.set_margin_start(20);
    v.set_margin_end(20);
    let t = gtk::Label::new(Some("Que veux-tu capturer ?"));
    t.add_css_class("title-3");
    t.set_halign(gtk::Align::Start);
    v.append(&t);
    let delay = gtk::DropDown::from_strings(&["Tout de suite", "Dans 3 secondes", "Dans 5 secondes", "Dans 10 secondes"]);
    let delays = [0u32, 3, 5, 10];
    for (label, icon, mode) in [("Écran entier", "video-display-symbolic", "ecran"), ("Choisir une zone", "edit-select-all-symbolic", "zone")] {
        let b = gtk::Button::new();
        let row = gtk::Box::new(gtk::Orientation::Horizontal, 12);
        let img = gtk::Image::from_icon_name(icon);
        img.set_pixel_size(28);
        row.append(&img);
        let l = gtk::Label::new(Some(label));
        l.add_css_class("title-4");
        row.append(&l);
        b.set_child(Some(&row));
        b.add_css_class("capture-button");
        let (w, d) = (win.clone(), delay.clone());
        b.connect_clicked(move |_| {
            let s = delays[(d.selected() as usize).min(3)].to_string();
            w.close();
            // laisse la fenêtre disparaître avant la photo
            let mode = mode.to_string();
            gtk::glib::timeout_add_local_once(std::time::Duration::from_millis(400), move || {
                util::spawn(&["claude-capture".to_string(), mode, s]);
            });
        });
        v.append(&b);
    }
    let r = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    let dl = gtk::Label::new(Some("Délai"));
    dl.set_hexpand(true);
    dl.set_xalign(0.0);
    r.append(&dl);
    r.append(&delay);
    v.append(&r);
    let hint = gtk::Label::new(Some("Raccourcis : Impr. écran = écran entier · Win + Maj + S = zone.\nLes captures vont dans Images › Captures et sont copiées (Ctrl + V pour coller)."));
    hint.set_wrap(true);
    hint.set_xalign(0.0);
    hint.add_css_class("dim");
    v.append(&hint);
    win.set_child(Some(&v));
    win.present();
}

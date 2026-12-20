//! Guide de bienvenue : quelques pages au premier démarrage après l'installation.
use gtk::prelude::*;

use crate::ShellRef;

const PAGES: &[(&str, &str, &str)] = &[
    ("/usr/share/claude-os/logo.svg", "Bienvenue dans Claude OS !", "Ton PC est prêt. Ce petit guide te montre l'essentiel en 1 minute."),
    ("start-here-symbolic", "Le menu Démarrer", "Clique sur le logo en bas à gauche, ou appuie sur la touche Windows. Tape le nom d'une appli, d'un fichier… ou même un calcul comme 12*8."),
    ("view-pin-symbolic", "La barre des tâches", "Tes applis préférées sont en bas. Clic droit sur une appli du menu → « Épingler à la barre ». À droite : Wi-Fi, son, notifications, presse-papiers et l'heure."),
    ("preferences-system-symbolic", "Les Paramètres", "Thème, fond d'écran, mode nuit, taille du texte, comptes, pare-feu… Tout est dans Paramètres (la roue dentée du menu Démarrer)."),
    ("input-keyboard-symbolic", "Raccourcis utiles", "Win + ← ou → : fenêtre à moitié d'écran\nWin + D : bureau\nWin + V : presse-papiers\nImpr. écran : capture\nWin + = : loupe"),
    ("emblem-ok-symbolic", "C'est parti !", "Pour revoir ce guide : Paramètres → À propos. Bonne découverte !"),
];

pub fn show(sh: &ShellRef) {
    let win = gtk::Window::builder().title("Bienvenue").default_width(560).default_height(420).resizable(false).build();
    win.set_application(Some(&sh.app));
    win.add_css_class("settings");
    let stack = gtk::Stack::new();
    stack.set_transition_type(gtk::StackTransitionType::SlideLeftRight);
    stack.set_vexpand(true);
    for (i, (icon, title, text)) in PAGES.iter().enumerate() {
        let v = gtk::Box::new(gtk::Orientation::Vertical, 14);
        v.set_valign(gtk::Align::Center);
        v.set_margin_start(40);
        v.set_margin_end(40);
        let img = if icon.starts_with('/') { gtk::Image::from_file(icon) } else { gtk::Image::from_icon_name(icon) };
        img.set_pixel_size(96);
        v.append(&img);
        let t = gtk::Label::new(Some(title));
        t.add_css_class("title-1");
        v.append(&t);
        let d = gtk::Label::new(Some(text));
        d.set_wrap(true);
        d.set_justify(gtk::Justification::Center);
        v.append(&d);
        stack.add_named(&v, Some(&i.to_string()));
    }
    let prev = gtk::Button::with_label("Précédent");
    let next = gtk::Button::with_label("Suivant");
    next.add_css_class("suggested-action");
    let dots = gtk::Label::new(None);
    dots.set_hexpand(true);
    let bar = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    bar.set_margin_start(16);
    bar.set_margin_end(16);
    bar.set_margin_bottom(16);
    bar.append(&prev);
    bar.append(&dots);
    bar.append(&next);
    let root = gtk::Box::new(gtk::Orientation::Vertical, 0);
    root.append(&stack);
    root.append(&bar);
    win.set_child(Some(&root));

    let page = std::rc::Rc::new(std::cell::Cell::new(0usize));
    let update = {
        let (stack, prev, next, dots, page) = (stack.clone(), prev.clone(), next.clone(), dots.clone(), page.clone());
        move || {
            let p = page.get();
            stack.set_visible_child_name(&p.to_string());
            prev.set_sensitive(p > 0);
            next.set_label(if p + 1 == PAGES.len() { "C'est parti !" } else { "Suivant" });
            dots.set_text(&(0..PAGES.len()).map(|i| if i == p { "●" } else { "○" }).collect::<Vec<_>>().join(" "));
        }
    };
    update();
    {
        let (page, update) = (page.clone(), update.clone());
        prev.connect_clicked(move |_| { if page.get() > 0 { page.set(page.get() - 1); update(); } });
    }
    {
        let (page, w, sh) = (page.clone(), win.clone(), sh.clone());
        next.connect_clicked(move |_| {
            if page.get() + 1 < PAGES.len() { page.set(page.get() + 1); update(); } else { w.close(); }
        });
        win.connect_close_request(move |_| {
            { let mut c = sh.config.borrow_mut(); c.welcomed = true; c.save(); }
            gtk::glib::Propagation::Proceed
        });
    }
    win.present();
}

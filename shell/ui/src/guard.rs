//! Fenêtre de sécurité avant l'installateur : il faut taper EFFACER.
use gtk::glib;
use gtk::prelude::*;

pub fn run() -> glib::ExitCode {
    let app = gtk::Application::builder().application_id("os.claude.InstallGuard").build();
    app.connect_activate(|app| {
        let css = gtk::CssProvider::new();
        css.load_from_string(include_str!("../style/guard.css"));
        gtk::style_context_add_provider_for_display(&gtk::gdk::Display::default().unwrap(), &css, gtk::STYLE_PROVIDER_PRIORITY_APPLICATION);
        let win = gtk::ApplicationWindow::builder().application(app).title("Installer Claude OS").default_width(560).resizable(false).build();
        // fenêtre « au premier plan » qui prend forcément le clavier (sinon la barre ou le bureau peuvent le garder)
        {
            use gtk4_layer_shell::{KeyboardMode, Layer, LayerShell};
            win.init_layer_shell();
            win.set_layer(Layer::Overlay);
            win.set_namespace(Some("claude-install-guard"));
            win.set_keyboard_mode(KeyboardMode::Exclusive);
            win.add_css_class("guard-window");
        }
        let v = gtk::Box::new(gtk::Orientation::Vertical, 14);
        v.add_css_class("guard");
        let icon = gtk::Image::from_icon_name("dialog-warning-symbolic");
        icon.set_pixel_size(56);
        icon.add_css_class("danger-icon");
        v.append(&icon);
        let t = gtk::Label::new(Some("Attention : tout le disque va être effacé"));
        t.add_css_class("danger-title");
        v.append(&t);
        let msg = gtk::Label::new(Some("L'installation de Claude OS supprime Windows et TOUS les fichiers de ce PC (photos, documents, programmes). Cette opération est définitive.\n\nPour continuer, tape le mot EFFACER ci-dessous."));
        msg.set_wrap(true);
        msg.set_justify(gtk::Justification::Center);
        v.append(&msg);
        let entry = gtk::Entry::new();
        entry.set_placeholder_text(Some("EFFACER"));
        v.append(&entry);
        let row = gtk::Box::new(gtk::Orientation::Horizontal, 10);
        row.set_halign(gtk::Align::Center);
        let cancel = gtk::Button::with_label("Annuler");
        let go = gtk::Button::with_label("Effacer le disque et installer");
        go.add_css_class("destructive-action");
        go.set_sensitive(false);
        row.append(&cancel);
        row.append(&go);
        v.append(&row);
        win.set_child(Some(&v));
        {
            let go = go.clone();
            entry.connect_changed(move |e| go.set_sensitive(claude_core::guard::confirmed(&e.text())));
        }
        { let w = win.clone(); cancel.connect_clicked(move |_| w.close()); }
        {
            let w = win.clone();
            go.connect_clicked(move |_| {
                crate::util::spawn_str(&["sudo", "-E", "calamares"]);
                w.close();
            });
        }
        { let go = go.clone(); entry.connect_activate(move |_| { if go.is_sensitive() { go.emit_clicked(); } }); }
        win.present();
        entry.grab_focus();
    });
    app.run_with_args::<&str>(&[])
}

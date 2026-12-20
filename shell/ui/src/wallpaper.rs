use gtk::prelude::*;
use gtk::{gdk, gio};
use gtk4_layer_shell::{Edge, Layer, LayerShell};

use crate::ShellRef;

pub const DEFAULT_WALLPAPER: &str = "/usr/share/claude-os/wallpaper.png";

pub fn build(sh: &ShellRef) {
    let win = gtk::ApplicationWindow::new(&sh.app);
    win.init_layer_shell();
    win.set_layer(Layer::Background);
    win.set_namespace(Some("claude-wallpaper"));
    for e in [Edge::Top, Edge::Bottom, Edge::Left, Edge::Right] {
        win.set_anchor(e, true);
    }
    win.set_exclusive_zone(-1);
    win.add_css_class("wallpaper");

    let pic = gtk::Picture::new();
    pic.set_content_fit(gtk::ContentFit::Cover);
    pic.set_can_shrink(true);
    set_picture(&pic, sh.config.borrow().wallpaper.as_deref());
    let overlay = gtk::Overlay::new();
    overlay.set_child(Some(&pic));
    win.set_child(Some(&overlay));
    win.set_keyboard_mode(gtk4_layer_shell::KeyboardMode::OnDemand);
    *sh.wallpaper_pic.borrow_mut() = Some(pic.clone());
    crate::widgets::build(sh, &overlay);

    // clic droit : menu du bureau
    let menu = gio::Menu::new();
    menu.append(Some("Changer le fond d'écran…"), Some("desk.wallpaper"));
    menu.append(Some("Fond d'écran par défaut"), Some("desk.default-wallpaper"));
    menu.append(Some("Basculer thème clair / sombre"), Some("desk.theme"));
    menu.append(Some("Paramètres"), Some("desk.settings"));
    menu.append(Some("Ouvrir un terminal"), Some("desk.terminal"));
    let pop = gtk::PopoverMenu::from_model(Some(&menu));
    pop.set_parent(&pic);
    pop.set_has_arrow(false);

    let group = gio::SimpleActionGroup::new();
    {
        let sh = sh.clone();
        let a = gio::SimpleAction::new("wallpaper", None);
        a.connect_activate(move |_, _| choose_wallpaper(&sh, None));
        group.add_action(&a);
    }
    {
        let sh = sh.clone();
        let a = gio::SimpleAction::new("settings", None);
        a.connect_activate(move |_, _| crate::settings::show(&sh));
        group.add_action(&a);
    }
    {
        let sh = sh.clone();
        let a = gio::SimpleAction::new("default-wallpaper", None);
        a.connect_activate(move |_, _| sh.set_wallpaper(None));
        group.add_action(&a);
    }
    {
        let sh = sh.clone();
        let a = gio::SimpleAction::new("theme", None);
        a.connect_activate(move |_, _| {
            let next = if sh.config.borrow().theme == "light" { "dark" } else { "light" };
            sh.set_theme(next);
        });
        group.add_action(&a);
    }
    {
        let a = gio::SimpleAction::new("terminal", None);
        a.connect_activate(|_, _| crate::util::spawn_str(&["foot"]));
        group.add_action(&a);
    }
    win.insert_action_group("desk", Some(&group));

    let click = gtk::GestureClick::new();
    click.set_button(gdk::BUTTON_SECONDARY);
    {
        let pop = pop.clone();
        click.connect_pressed(move |_, _, x, y| {
            pop.set_pointing_to(Some(&gdk::Rectangle::new(x as i32, y as i32, 1, 1)));
            pop.popup();
        });
    }
    pic.add_controller(click);
    win.present();
}

/// Ouvre le sélecteur d'image et applique le fond choisi.
pub fn choose_wallpaper(sh: &ShellRef, parent: Option<&gtk::Window>) {
    let filter = gtk::FileFilter::new();
    filter.set_name(Some("Images"));
    filter.add_mime_type("image/*");
    let filters = gio::ListStore::new::<gtk::FileFilter>();
    filters.append(&filter);
    let dlg = gtk::FileDialog::builder().title("Choisir un fond d'écran").modal(true).filters(&filters).build();
    if let Some(pics) = gtk::glib::user_special_dir(gtk::glib::UserDirectory::Pictures) {
        dlg.set_initial_folder(Some(&gio::File::for_path(pics)));
    }
    let sh = sh.clone();
    dlg.open(parent, gio::Cancellable::NONE, move |res| {
        if let Ok(f) = res {
            if let Some(p) = f.path() {
                sh.set_wallpaper(Some(p.to_string_lossy().to_string()));
            }
        }
    });
}

/// Charge l'image réduite à la taille de l'écran, dans un fil à part (une grosse photo ne gèle pas le bureau).
pub fn set_picture(pic: &gtk::Picture, path: Option<&str>) {
    let path = path.filter(|p| std::path::Path::new(p).exists()).unwrap_or(DEFAULT_WALLPAPER).to_string();
    let (w, h) = gtk::gdk::Display::default()
        .and_then(|d| d.monitors().item(0).and_downcast::<gtk::gdk::Monitor>())
        .map(|m| { let g = m.geometry(); (g.width().max(640), g.height().max(480)) })
        .unwrap_or((1920, 1080));
    let pic = pic.downgrade();
    crate::util::run_async(
        move || {
            gtk::gdk_pixbuf::Pixbuf::from_file_at_scale(&path, w * 2, h * 2, true)
                .ok()
                .map(|pb| (pb.read_pixel_bytes(), pb.width(), pb.height(), pb.rowstride(), pb.has_alpha()))
        },
        move |res| {
            let (Some(pic), Some((bytes, w, h, stride, alpha))) = (pic.upgrade(), res) else { return };
            let fmt = if alpha { gtk::gdk::MemoryFormat::R8g8b8a8 } else { gtk::gdk::MemoryFormat::R8g8b8 };
            let tex = gtk::gdk::MemoryTexture::new(w, h, fmt, &bytes, stride as usize);
            pic.set_paintable(Some(&tex));
        },
    );
}

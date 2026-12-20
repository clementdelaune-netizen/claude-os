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
    win.set_child(Some(&pic));

    // clic droit : menu du bureau
    let menu = gio::Menu::new();
    menu.append(Some("Changer le fond d'écran…"), Some("desk.wallpaper"));
    menu.append(Some("Fond d'écran par défaut"), Some("desk.default-wallpaper"));
    menu.append(Some("Basculer thème clair / sombre"), Some("desk.theme"));
    menu.append(Some("Ouvrir un terminal"), Some("desk.terminal"));
    let pop = gtk::PopoverMenu::from_model(Some(&menu));
    pop.set_parent(&pic);
    pop.set_has_arrow(false);

    let group = gio::SimpleActionGroup::new();
    {
        let (sh, pic, win) = (sh.clone(), pic.clone(), win.clone());
        let a = gio::SimpleAction::new("wallpaper", None);
        a.connect_activate(move |_, _| {
            let filter = gtk::FileFilter::new();
            filter.set_name(Some("Images"));
            filter.add_mime_type("image/*");
            let filters = gio::ListStore::new::<gtk::FileFilter>();
            filters.append(&filter);
            let dlg = gtk::FileDialog::builder().title("Choisir un fond d'écran").modal(true).filters(&filters).build();
            if let Some(pics) = gtk::glib::user_special_dir(gtk::glib::UserDirectory::Pictures) {
                dlg.set_initial_folder(Some(&gio::File::for_path(pics)));
            }
            let (sh, pic) = (sh.clone(), pic.clone());
            dlg.open(None::<&gtk::Window>, gio::Cancellable::NONE, move |res| {
                if let Ok(f) = res {
                    if let Some(p) = f.path() {
                        let p = p.to_string_lossy().to_string();
                        set_picture(&pic, Some(&p));
                        let mut c = sh.config.borrow_mut();
                        c.wallpaper = Some(p);
                        c.save();
                    }
                }
            });
            let _ = &win;
        });
        group.add_action(&a);
    }
    {
        let (sh, pic) = (sh.clone(), pic.clone());
        let a = gio::SimpleAction::new("default-wallpaper", None);
        a.connect_activate(move |_, _| {
            set_picture(&pic, None);
            let mut c = sh.config.borrow_mut();
            c.wallpaper = None;
            c.save();
        });
        group.add_action(&a);
    }
    {
        let sh = sh.clone();
        let a = gio::SimpleAction::new("theme", None);
        a.connect_activate(move |_, _| {
            {
                let mut c = sh.config.borrow_mut();
                c.theme = if c.theme == "light" { "dark".into() } else { "light".into() };
                c.save();
            }
            sh.apply_theme();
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

fn set_picture(pic: &gtk::Picture, path: Option<&str>) {
    let path = path.filter(|p| std::path::Path::new(p).exists()).unwrap_or(DEFAULT_WALLPAPER);
    pic.set_filename(Some(path));
}

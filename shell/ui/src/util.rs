use std::process::{Command, Stdio};

/// Lance un programme détaché, sans bloquer l'interface.
pub fn spawn(args: &[String]) {
    if args.is_empty() {
        return;
    }
    let _ = Command::new(&args[0])
        .args(&args[1..])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map(|mut c| std::thread::spawn(move || { let _ = c.wait(); }));
}

pub fn spawn_str(cmd: &[&str]) {
    spawn(&cmd.iter().map(|s| s.to_string()).collect::<Vec<_>>());
}

/// Exécute et renvoie stdout (None si le programme manque ou échoue).
pub fn output(cmd: &[&str]) -> Option<String> {
    let o = Command::new(cmd[0]).args(&cmd[1..]).stderr(Stdio::null()).output().ok()?;
    if !o.status.success() {
        return None;
    }
    String::from_utf8(o.stdout).ok()
}

/// Exécute une commande dans un fil à part, puis rappelle `done` dans le fil GTK.
pub fn run_async<T: Send + 'static>(work: impl FnOnce() -> T + Send + 'static, done: impl FnOnce(T) + 'static) {
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || { let _ = tx.send(work()); });
    let mut done = Some(done);
    gtk::glib::timeout_add_local(std::time::Duration::from_millis(50), move || match rx.try_recv() {
        Ok(v) => { if let Some(d) = done.take() { d(v); } gtk::glib::ControlFlow::Break }
        Err(std::sync::mpsc::TryRecvError::Empty) => gtk::glib::ControlFlow::Continue,
        Err(_) => gtk::glib::ControlFlow::Break,
    });
}

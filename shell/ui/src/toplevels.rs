//! Liste des fenêtres ouvertes via le protocole wlr-foreign-toplevel (labwc le fournit).
use std::collections::HashMap;
use std::sync::mpsc::{Receiver, Sender};

use wayland_client::protocol::{wl_registry, wl_seat};
use wayland_client::{event_created_child, Connection, Dispatch, Proxy, QueueHandle};
use wayland_protocols_wlr::foreign_toplevel::v1::client::{
    zwlr_foreign_toplevel_handle_v1::{self as handle, ZwlrForeignToplevelHandleV1},
    zwlr_foreign_toplevel_manager_v1::{self as manager, ZwlrForeignToplevelManagerV1},
};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Window {
    pub id: u32,
    pub title: String,
    pub app_id: String,
    pub active: bool,
    pub minimized: bool,
    pub maximized: bool,
    pub fullscreen: bool,
}

pub enum Cmd {
    /// Donne le focus, ou réduit si la fenêtre est déjà active.
    Click(u32),
    /// Donne le focus (sans jamais réduire) : choix dans la liste des fenêtres.
    Focus(u32),
    Close(u32),
}

struct State {
    seat: Option<wl_seat::WlSeat>,
    handles: HashMap<u32, ZwlrForeignToplevelHandleV1>,
    pending: HashMap<u32, Window>,
    windows: HashMap<u32, Window>,
    changed: bool,
}

impl Dispatch<wl_registry::WlRegistry, ()> for State {
    fn event(st: &mut Self, reg: &wl_registry::WlRegistry, ev: wl_registry::Event, _: &(), _: &Connection, qh: &QueueHandle<Self>) {
        if let wl_registry::Event::Global { name, interface, version } = ev {
            match interface.as_str() {
                "wl_seat" if st.seat.is_none() => st.seat = Some(reg.bind(name, version.min(7), qh, ())),
                "zwlr_foreign_toplevel_manager_v1" => {
                    let _: ZwlrForeignToplevelManagerV1 = reg.bind(name, version.min(3), qh, ());
                }
                _ => {}
            }
        }
    }
}

impl Dispatch<wl_seat::WlSeat, ()> for State {
    fn event(_: &mut Self, _: &wl_seat::WlSeat, _: wl_seat::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {}
}

impl Dispatch<ZwlrForeignToplevelManagerV1, ()> for State {
    fn event(st: &mut Self, _: &ZwlrForeignToplevelManagerV1, ev: manager::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
        if let manager::Event::Toplevel { toplevel } = ev {
            let id = toplevel.id().protocol_id();
            st.pending.insert(id, Window { id, ..Default::default() });
            st.handles.insert(id, toplevel);
        }
    }
    event_created_child!(State, ZwlrForeignToplevelManagerV1, [
        manager::EVT_TOPLEVEL_OPCODE => (ZwlrForeignToplevelHandleV1, ()),
    ]);
}

impl Dispatch<ZwlrForeignToplevelHandleV1, ()> for State {
    fn event(st: &mut Self, h: &ZwlrForeignToplevelHandleV1, ev: handle::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
        let id = h.id().protocol_id();
        let w = st.pending.entry(id).or_insert_with(|| st.windows.get(&id).cloned().unwrap_or(Window { id, ..Default::default() }));
        match ev {
            handle::Event::Title { title } => w.title = title,
            handle::Event::AppId { app_id } => w.app_id = app_id,
            handle::Event::State { state } => {
                let vals: Vec<u32> = state.chunks_exact(4).map(|c| u32::from_ne_bytes([c[0], c[1], c[2], c[3]])).collect();
                w.active = vals.contains(&(handle::State::Activated as u32));
                w.minimized = vals.contains(&(handle::State::Minimized as u32));
                w.maximized = vals.contains(&(handle::State::Maximized as u32));
                w.fullscreen = vals.contains(&(handle::State::Fullscreen as u32));
            }
            handle::Event::Done => {
                if let Some(w) = st.pending.remove(&id) {
                    st.windows.insert(id, w);
                    st.changed = true;
                }
            }
            handle::Event::Closed => {
                st.pending.remove(&id);
                st.windows.remove(&id);
                if let Some(h) = st.handles.remove(&id) {
                    h.destroy();
                }
                st.changed = true;
            }
            _ => {}
        }
    }
}

/// Démarre le fil Wayland. Renvoie l'émetteur de commandes ; la liste arrive par `updates`.
pub fn start(updates: Sender<Vec<Window>>, cmds: Receiver<Cmd>) {
    std::thread::spawn(move || {
        let Ok(conn) = Connection::connect_to_env() else { return };
        let mut queue = conn.new_event_queue();
        let qh = queue.handle();
        conn.display().get_registry(&qh, ());
        let mut st = State { seat: None, handles: HashMap::new(), pending: HashMap::new(), windows: HashMap::new(), changed: false };
        if queue.roundtrip(&mut st).is_err() {
            return;
        }
        loop {
            while let Ok(c) = cmds.try_recv() {
                match c {
                    Cmd::Click(id) => {
                        if let (Some(h), Some(w)) = (st.handles.get(&id), st.windows.get(&id)) {
                            if w.active && !w.minimized {
                                h.set_minimized();
                            } else if let Some(seat) = &st.seat {
                                h.unset_minimized();
                                h.activate(seat);
                            }
                        }
                    }
                    Cmd::Focus(id) => {
                        if let (Some(h), Some(seat)) = (st.handles.get(&id), &st.seat) {
                            h.unset_minimized();
                            h.activate(seat);
                        }
                    }
                    Cmd::Close(id) => {
                        if let Some(h) = st.handles.get(&id) {
                            h.close();
                        }
                    }
                }
            }
            let _ = conn.flush();
            if let Some(guard) = conn.prepare_read() {
                let fd = guard.connection_fd();
                let mut pfd = [libc_pollfd(fd)];
                if poll(&mut pfd, 200) > 0 {
                    // POLLERR | POLLHUP | POLLNVAL : le compositeur est parti
                    if pfd[0].revents & (0x8 | 0x10 | 0x20) != 0 || guard.read().is_err() {
                        return;
                    }
                }
            }
            if queue.dispatch_pending(&mut st).is_err() {
                return;
            }
            if st.changed {
                st.changed = false;
                let mut list: Vec<Window> = st.windows.values().cloned().collect();
                list.sort_by_key(|w| w.id);
                if updates.send(list).is_err() {
                    return;
                }
            }
        }
    });
}

// poll(2) sans dépendre de la crate libc.
#[repr(C)]
struct PollFd { fd: i32, events: i16, revents: i16 }
fn libc_pollfd(fd: std::os::fd::BorrowedFd) -> PollFd {
    use std::os::fd::AsRawFd;
    PollFd { fd: fd.as_raw_fd(), events: 1, revents: 0 }
}
extern "C" { #[link_name = "poll"] fn c_poll(fds: *mut PollFd, n: u64, timeout: i32) -> i32; }
fn poll(fds: &mut [PollFd], ms: i32) -> i32 { unsafe { c_poll(fds.as_mut_ptr(), fds.len() as u64, ms) } }

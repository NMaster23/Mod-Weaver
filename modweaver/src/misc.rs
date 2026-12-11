use std::sync::{LazyLock, Mutex};

use gpui_kit::component::notification::Notification;
use tokio::sync::{mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel}};

pub enum Notif {
    Info(String),
    Error(String),
    Success(String),
}

impl From<Notif> for Notification {
    fn from(notif: Notif) -> Self {
        match notif { 
            Notif::Info(msg) => Notification::info(msg),
            Notif::Error(msg) => Notification::error(msg),
            Notif::Success(msg) => Notification::success(msg),
        }
    }
}

pub struct NotifBus {
    tx: UnboundedSender<Notif>,
    rx: Mutex<Option<UnboundedReceiver<Notif>>>,
}

pub static BUS: LazyLock<NotifBus> = LazyLock::new(|| {
    let (tx, rx) = unbounded_channel();
    NotifBus {
        tx,
        rx: Mutex::new(Some(rx)),
    }
});

pub fn notify(notif: Notif) {
    let _ = BUS.tx.send(notif);
}

pub fn take_rx() -> Option<UnboundedReceiver<Notif>> {
    BUS.rx.lock().unwrap().take()
}

pub struct Settings {
    scan_interval: f32,

}
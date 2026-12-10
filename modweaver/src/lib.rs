use std::sync::LazyLock;

use tokio::sync::{Mutex, mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel}};

pub enum Notif {
    Info(String),
    Error(String),
    Success(String),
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

pub async fn global_notif(notif: Notif) {
    let _ = BUS.tx.send(notif);
}
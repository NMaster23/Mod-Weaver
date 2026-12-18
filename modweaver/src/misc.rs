use std::{fs, sync::{LazyLock, Mutex}};

use app_dirs2::{AppDataType, get_app_root};
use gpui_kit::{App, SharedString, component::notification::Notification};
use tokio::sync::{mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel}};

use crate::APP_INFO;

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

pub async fn load_theme(cx: &mut App) -> Result<(), Box<dyn std::error::Error>> {
    let mut themes = Vec::new();
    let mut names = Vec::new();
    for item in fs::read_dir(get_app_root(AppDataType::UserConfig, &APP_INFO)?)? {
        let path = item?.path();
        if path.is_file() {
            if let Some(extension) = path.extension() {
                if extension == "json" {
                    themes.push(path.clone());
                    names.push(path.file_name().unwrap_or_default().to_owned());
                }
            }
        }
    };
    Ok(())
}
mod scanner;
mod misc;

use std::path::PathBuf;
use app_dirs2::AppInfo;
use gpui_kit::component::{
    Theme, ThemeMode, WindowExt, button::{Button, ButtonVariants}, label::Label,
};
use gpui_kit::*;
use misc::{Notif, notify};
use winreg::{RegKey, enums::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE}};
use winreg::enums::HKEY_CLASSES_ROOT;

pub const APP_INFO: AppInfo = AppInfo{name: "Mod-Weaver", author: "NMCreator"};

struct MainMenu;

struct Log {
    msg: String,
    time: String,
}

struct SaveData {
    game_data: Games,
    last_scan: String,
    logs: Vec<Log>,
}

struct GameData {
    id: String,
    path: String,
    name: String,
    launcher: String,
}

async fn find_epic_exe() -> Option<PathBuf> {
    use winreg::RegKey;
    let hkcr = RegKey::predef(HKEY_CLASSES_ROOT);
    if let Ok(key) = hkcr.open_subkey(r"com.epicgames.launcher\shell\open\command") {
        if let Ok(cmd) = key.get_value::<String, _>("") {
            let trimmed = cmd.trim_start();
            let exe = if let Some(rest) = trimmed.strip_prefix('"') {
                rest.split('"').next().unwrap_or("").to_string()
            } else {
                trimmed.split_whitespace().next().unwrap_or("").to_string()
            };
            let path = PathBuf::from(exe);
            if path.exists() {
                return Some(path);
            }
        }
    }
    [
        r"C:\Program Files (x86)\Epic Games\Launcher\Portal\Binaries\Win64\EpicGamesLauncher.exe",
        r"C:\Program Files\Epic Games\Launcher\Portal\Binaries\Win64\EpicGamesLauncher.exe",
    ]
    .into_iter()
    .map(PathBuf::from)
    .find(|p| p.exists())
}

async fn find_epic_manifests_dir() -> Option<PathBuf> {
    let candidates = [
        (HKEY_LOCAL_MACHINE, r"SOFTWARE\WOW6432Node\Epic Games\EpicGamesLauncher"),
        (HKEY_CURRENT_USER, r"Software\Epic Games\EpicGamesLauncher"),
    ];
    for (h, s) in candidates {
        if let Ok(k) = RegKey::predef(h).open_subkey(s) {
            if let Ok(d) = k.get_value::<String, _>("AppDataPath") {
                let manifests = PathBuf::from(d).join("Manifests");
                if manifests.exists() {
                    return Some(manifests);
                }
            }
        }
    }
    let program_data = std::env::var("PROGRAMDATA").unwrap_or_else(|_| r"C:\ProgramData".into());
    let fallback = PathBuf::from(program_data).join(r"Epic\EpicGamesLauncher\Data\Manifests");
    fallback.exists().then_some(fallback)
}

struct Games {
    games: Vec<GameData>,
    count: usize,
}

impl Games {
    async fn assemble_scan(&mut self) {
        let epic_games_launcher = find_epic_exe().await.map(|p| p.to_string_lossy().to_string()).unwrap_or_default();
//        let amazon_scan = scanner::scan_amazon_games(sqlite_path, launcher_path).await.ok().unwrap_or_default();
        let epic_scan = scanner::scan_epic_games(&epic_games_launcher).await;
        let mut final_scan = Vec::new();
/*        for a in amazon_scan {
            final_scan.push(a);
        } */
        for e in epic_scan {
            final_scan.push(e);
        }
        self.games.extend(final_scan);
        self.count = self.games.len();
    }
}

impl Render for MainMenu {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .size_full()
            .items_center()
            .justify_center()
            .gap_2()
            .child(Label::new("Hello, World!"))
            .child(
                Button::new("hello")
                    .primary()
                    .label("Click me")
                    .on_click(|_, _, _| notify(Notif::Success("Clicked".to_string()))),
            )
    }
}

fn main() {
    application()
        .with_assets(assets::Assets)
        .run(|cx| {
            init(cx);
            Theme::change(ThemeMode::Dark, None, cx);
            let (window_handle, _) = open_window(WindowOptions::default(), cx, |_, cx| {
                cx.new(|_| MainMenu)
            })
            .expect("Failed to open window");
            if let Some(mut rx) = misc::take_rx() {
                cx.spawn(async move |cx| {
                    while let Some(notif) = rx.recv().await {
                        let res = cx.update_window(window_handle, |_, window, cx| {
                            window.push_notification(notif, cx);
                        });
                        if res.is_err() {
                            break;
                        }
                    }
                }).detach();
            }
        });
}
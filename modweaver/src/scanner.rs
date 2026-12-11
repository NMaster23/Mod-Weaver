use std::{fs, path::PathBuf};
use gpui_kit::private::serde_json;

use crate::GameData;

const EPIC_ITEM_DIR: &str = r"C:\ProgramData\Epic\EpicGamesLauncher\Data\Manifests";
const EPIC_DAT_PATH: &str = r"C:\ProgramData\Epic\UnrealEngineLauncher\LauncherInstalled.dat";
const EPIC_EXE_TEMPLATE: &str = r"C:\Program Files\Epic Games\Launcher\Portal\Binaries\Win64\EpicGamesLauncher.exe";
const EPIC_START_DIR_TEMPLATE: &str = r"C:\Program Files\Epic Games\Launcher\Portal\Binaries\Win64";
const EPIC_START_ARGS_TEMPLATE: &str = "-'com.epicgames.launcher://apps/{app_name}?action=launch&silent=true'";

pub async fn scan_epic_games(epic_games_launcher: &str) -> Vec<GameData> {
    let mut games = Vec::new();
    let mut item_dir;
    let mut dat_file_path;
    let mut exe_template;
    let mut start_dir_template;
    let mut start_args_template;
    if cfg!(windows) {
        item_dir = PathBuf::from(EPIC_ITEM_DIR);
        dat_file_path = PathBuf::from(EPIC_DAT_PATH);
        exe_template = PathBuf::from(EPIC_EXE_TEMPLATE);
        start_dir_template = PathBuf::from(EPIC_START_DIR_TEMPLATE);
        start_args_template = PathBuf::from(EPIC_START_ARGS_TEMPLATE);
    } else {
        let base = dirs::home_dir().expect("Failed to get home dir");
        let home = base.to_str().expect("Error unwrapping home string");
        item_dir = PathBuf::from(format!("{}/.local/share/Steam/steamapps/compatdata/{}/pfx/drive_c/ProgramData/Epic/EpicGamesLauncher/Data/Manifests/", &home, epic_games_launcher));
        dat_file_path = PathBuf::from(format!("{}/.local/share/Steam/steamapps/compatdata/{}/pfx/drive_c/ProgramData/Epic/UnrealEngineLauncher/LauncherInstalled.dat", &home, epic_games_launcher));
        exe_template = PathBuf::from(format!("\"{}/.local/share/Steam/steamapps/compatdata/{}/pfx/drive_c/Program Files/Epic Games/Launcher/Portal/Binaries/Win64/EpicGamesLauncher.exe\"", &home, epic_games_launcher));
        start_dir_template = PathBuf::from(format!("\"{}/.local/share/Steam/steamapps/compatdata/{}/pfx/drive_c/Program Files/Epic Games/Launcher/Portal/Binaries/Win64/\"", &home, epic_games_launcher));
        start_args_template = PathBuf::from(format!("STEAM_COMPAT_DATA_PATH=\"{}/.local/share/Steam/steamapps/compatdata/{}/\" %command% -'com.epicgames.launcher://apps/{{app_name}}?action=launch&silent=true'", &home, epic_games_launcher));
    }
    if dat_file_path.exists() && item_dir.exists() {
        let dat_raw = std::fs::read_to_string(&dat_file_path).expect("Failed to read dat file.");
        let dat_data: serde_json::Value = serde_json::from_str(&dat_raw).expect("Failed to parse .dat");
        for file_read in fs::read_dir(item_dir).expect("Failed to read directory") {
            let file = file_read.expect("Failed to read file from directory");
            let path = file.path();
            if path.is_file() && let Some(name) = path.file_name().and_then(|n| n.to_str()) && name.ends_with(".item") {
                let item_raw = std::fs::read_to_string(&path).expect("Failed to read .item file");
                let item_data: serde_json::Value = serde_json::from_str(&item_raw).expect("Failed to serialize item file");
                let disp_name = item_data["DisplayName"].as_str().unwrap_or("Unknown");
                let app_name = item_data["AppName"].as_str().unwrap_or("Unknown");
                let install_loc = item_data["InstallLocation"].as_str().unwrap_or("");
                let launch_exe = item_data["LaunchExecutable"].as_str().unwrap_or("");
                let exe_path = exe_template.to_str().unwrap_or("").replace("{app_name}", app_name);
                let start_dir = EPIC_START_DIR_TEMPLATE;
                let launch_args = EPIC_START_ARGS_TEMPLATE.replace("{app_name}", app_name);
                if launch_exe.ends_with(".exe") && !disp_name.contains("Content") && !install_loc.contains("Content") {
                    if let Some(list) = dat_data["InstallationList"].as_array() {
                        if list.iter().any(|g| g["AppName"].as_str() == Some(app_name)) {
                            games.push(GameData {
                                id: app_name.to_string(),
                                path: install_loc.to_string(),
                                name: disp_name.to_string(),
                                launcher: "Epic".to_string(),
                            })
                        }
                    }
                }
            }
        }
    } else {
        println!("No games from Epic Games Launcher found.");
    }
    games
}

pub async fn scan_amazon_games(sqlite_path: &str, launcher_path: &str) -> Result<Vec<GameData>, Box<dyn std::error::Error>>{
    let mut games = Vec::new();
    let db = turso::Builder::new_local(sqlite_path).build().await?;
    let conn = db.connect()?;
    let mut rows = conn.query("SELECT Id, ProductTitle, InstallDirectory FROM DbSet WHERE Installed = 1", ()).await?;
    while let Some(row) = rows.next().await? {
        let id: String = row.get(0)?;
        let name: String = row.get(1)?;
        let install_dir: Option<String> = row.get(2).ok();
        games.push(GameData {
            id,
            path: install_dir.unwrap_or_else(|| launcher_path.to_string()),
            name,
            launcher: "Amazon".to_string(),
        });
    }
    Ok(games)
}
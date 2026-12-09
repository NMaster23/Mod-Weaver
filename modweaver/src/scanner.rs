use std::path::PathBuf;
use crate::GameData;

const EPIC_ITEM_DIR: &str = r"C:\ProgramData\Epic\EpicGamesLauncher\Data\Manifests";
const EPIC_DAT_PATH: &str = r"C:\ProgramData\Epic\UnrealEngineLauncher\LauncherInstalled.dat";
const EPIC_EXE_TEMPLATE: &str = r"C:\Program Files\Epic Games\Launcher\Portal\Binaries\Win64\EpicGamesLauncher.exe";
const EPIC_START_DIR_TEMPLATE: &str = r"C:\Program Files\Epic Games\Launcher\Portal\Binaries\Win64";
const EPIC_START_ARGS_TEMPLATE: &str = "-'com.epicgames.launcher://apps/{app_name}?action=launch&silent=true'";

pub async fn scan_epic_games(epic_games_launcher: &PathBuf) {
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
        let home = dirs::home_dir().expect("Failed to get home dir");
        item_dir = format!("{}/.local/share/Steam/steamapps/compatdata/{}/pfx/drive_c/ProgramData/Epic/EpicGamesLauncher/Data/Manifests/", home, epic_games_launcher);
        dat_file_path = format!("{}/.local/share/Steam/steamapps/compatdata/{}/pfx/drive_c/ProgramData/Epic/UnrealEngineLauncher/LauncherInstalled.dat", PathBuf::from(home), epic_games_launcher);
        exe_template = format!("\"{}/.local/share/Steam/steamapps/compatdata/{}/pfx/drive_c/Program Files/Epic Games/Launcher/Portal/Binaries/Win64/EpicGamesLauncher.exe\"", home, epic_games_launcher);
    }
}

pub async fn scan_amazon_games(sqlite_path: &str, launcher_path: &str) -> Result<Vec<GameData>, Box<dyn std::error::Error>>{
    let mut games = Vec::new();
    let db = turso::Builder::new_local(sqlite_path).build().await?;
    let conn = db.connect()?;
    let mut rows = conn.query("SELECT Id, ProductTitle, InstallDirectory FROM DbSet WHERE Installed = 1", ());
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
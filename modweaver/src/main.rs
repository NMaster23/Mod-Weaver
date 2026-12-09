mod scanner;

use gpui_kit::component::{
    WindowExt, button::{Button, ButtonVariants}, label::Label,
};
use gpui_kit::*;

struct MainMenu;

struct Notifications;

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

struct Games {
    games: Vec<GameData>,
    count: usize,
}

impl Games {
    async fn assemble_scan(&mut self) {
        let amazon_scan = scanner::scan_amazon_games(sqlite_path, launcher_path).await.ok().unwrap_or_else(|_| Vec::new());
        let epic_scan = scanner::scan_epic_games().await;
        let final_scan = Vec::new();
        final_scan.push(amazon_scan);
        final_scan.push(epic_scan);
        self.games.extend(final_scan);
        for g in &self.games {
            self.games.count += 1;
        }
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
                    .on_click(|_, _, _| println!("Clicked!")),
            )
    }
}

fn main() {
    application()
        .with_assets(assets::Assets)
        .run(|cx| {
            init(cx);

            open_window(WindowOptions::default(), cx, |_, cx| {
                cx.new(|_| MainMenu)
            })
            .expect("Failed to open window");
        });
}
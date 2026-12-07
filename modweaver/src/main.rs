use gpui_kit::component::{
    WindowExt, button::{Button, ButtonVariants}, label::Label,
};
use gpui_kit::*;
use game_scanner::{scan_games, GameScanner};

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
    fn scan(&mut self, window: &mut Window, _: &mut Context<Self>) {
        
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
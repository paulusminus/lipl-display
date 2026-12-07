use futures_util::TryStreamExt;
use lipl_display_common::{Command, LiplScreen, Message};
use std::str;
use std::time::Duration;
use xilem::core::{MessageProxy, fork};
use xilem::style::Style;
use xilem::view::{GridExt, GridTrackSize, grid, label, repeat_tracks, sized_box, task};
use xilem::{Color, EventLoop, WidgetView, WindowOptions, Xilem, tokio};

const APP_TITLE: &str = "Lipl Display";
const WAIT_MESSAGE: &str = "Even geduld a.u.b. ...";
const ROBOTO_FONT: &[u8] = include_bytes!("../../../font/Roboto-Regular.ttf");
const DEFAULT_DARK: bool = true;
const DEFAULT_FONT_SIZE: f32 = 22.0;

trait LiplScreenExt {
    fn bg_color(&self) -> Color;
    fn fg_color(&self) -> Color;
}

impl LiplScreenExt for LiplScreen {
    fn bg_color(&self) -> Color {
        if self.dark {
            Color::BLACK
        } else {
            Color::WHITE
        }
    }

    fn fg_color(&self) -> Color {
        if self.dark {
            Color::WHITE
        } else {
            Color::BLACK
        }
    }
}

fn display(screen: &mut LiplScreen) -> impl WidgetView<LiplScreen> + use<> {
    sized_box(
        grid((
            label(screen.text.as_str())
                .text_size(screen.font_size)
                .font("Roboto")
                .color(screen.fg_color())
                .grid_pos(0, 0),
            label(screen.status.as_str())
                .text_size(screen.font_size)
                .font("Roboto")
                .color(screen.fg_color())
                .grid_pos(0, 1),
        ))
        .columns(repeat_tracks(1, GridTrackSize::FRACTION))
        .rows(repeat_tracks(2, GridTrackSize::FRACTION)),
    )
    .background_color(screen.bg_color())
}

async fn background_task(proxy: MessageProxy<Message>) {
    use parse_lines::{IntoAsyncBufRead, ParseLines};
    use std::fs::File;
    let result = async {
        tracing::info!("Starting task");
        let reader = File::open("/home/paul/Code/dart/lipl_display/lipl-gatt-input.txt")?
            .into_async_bufreader();
        tracing::info!("input from file ok");
        let mut s = reader
            .parse_lines(|s| serde_json::from_str::<Message>(&s).map_err(std::io::Error::other));
        while let Some(message) = s.try_next().await? {
            tracing::info!("Received message: {}", message);
            proxy.message(message)?;
            tokio::time::sleep(Duration::from_secs(1)).await;
        }
        Ok::<(), Box<dyn std::error::Error>>(())
    }
    .await;
    match result {
        Ok(()) => {
            tracing::info!("Task completed successfully");
        }
        Err(error) => {
            tracing::error!("Task failed: {}", error);
        }
    }
}

// fn on_message_received(screen: &mut LiplScreen, message: Message) {
//     let handled = {
//         if let Message::Command(command) = &message {
//             if *command == Command::Wait {
//                 screen.text = String::default();
//                 screen.status = WAIT_MESSAGE.into();
//                 true
//             } else {
//                 false
//             }
//         } else {
//             false
//         }
//     };
//     if !handled {
//         screen.handle_message(message);
//     }
// }

fn app_logic(screen: &mut LiplScreen) -> impl WidgetView<LiplScreen> + use<> {
    fork(
        display(screen),
        task(
            |proxy: MessageProxy<Message>, _: &mut LiplScreen| background_task(proxy),
            |lipl_screen, message| match message {
                Message::Part(part) => {
                    lipl_screen.text = part;
                }
                Message::Status(status) => lipl_screen.status = status,
                Message::Command(command) => match command {
                    Command::Dark => {}
                    Command::Light => {}
                    Command::Increase => {}
                    Command::Decrease => {}
                    Command::Wait => {}
                    Command::Exit => {}
                    Command::Poweroff => {}
                },
            },
        ),
    )
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt::init();
    Xilem::new_simple(
        LiplScreen {
            text: String::default(),
            status: WAIT_MESSAGE.into(),
            font_size: DEFAULT_FONT_SIZE,
            dark: DEFAULT_DARK,
        },
        app_logic,
        WindowOptions::new(APP_TITLE),
    )
    .with_font(ROBOTO_FONT.to_vec())
    .run_in(EventLoop::with_user_event())
    .map_err(Into::into)
}

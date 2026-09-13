mod bot;
mod chess;
mod openings;
mod renderer;

use std::sync::{Arc};

use tokio::sync::{Mutex};
use teloxide::prelude::*;

use bot::{
    Commands,
    OpeningsInfoStorage,
    SessionStorage,
};
use openings::OpeningClient;
use renderer::BoardRenderer;

fn parse_command(text: &str) -> Option<Commands> {
    let parts: Vec<&str> = text.split_whitespace().collect();

    if parts.len() >= 3 && parts[0]=="/train" {
        let color = match parts.last() {
            Some(color) => color.to_string(),
            None => "White".to_string()
        };
        Some(Commands::Train(parts[1..parts.len() - 1].join(" "), color))
    } else {
        match text {
            "/help" => Some(Commands::Help),
            "/start" => Some(Commands::Start),
            "/openings" => Some(Commands::Openings),
            "/board" => Some(Commands::Board),
            _ => Some(Commands::Move(text.to_string())),        
        }
    }
}

#[tokio::main]
async fn main() {
    pretty_env_logger::init();

    log::info!("Starting chess opening trainer bot...");

    let session_storage = Arc::new(
        Mutex::new(SessionStorage::new()),
    );

    let opening_client = Arc::new(
    OpeningClient::new()
    );

    let openings = opening_client
        .get_opening_lines()
        .await
        .expect("failed to load openings");

    let openings_storage = Arc::new(
        OpeningsInfoStorage::new(openings)
    );

    let renderer = Arc::new(
        BoardRenderer::new(480)
    );

    let bot = Bot::from_env();

    teloxide::repl(
        bot,
        move |bot: Bot, msg: Message| {
            let openings_storage = Arc::clone(&openings_storage);
            let session_storage = Arc::clone(&session_storage);
            let renderer = Arc::clone(&renderer);

            async move {
                let Some(text) = msg.text() else {
                    return Ok(());
                };

                let Some(command) = parse_command(text) else {
                    return Ok(());
                };

                command
                    .process(
                        &bot,
                        &msg,
                        openings_storage,
                        session_storage,
                        renderer,
                    )
                    .await?;

                Ok(())
            }
        },
    )
    .await;
}

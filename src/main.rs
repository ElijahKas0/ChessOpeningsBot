mod bot;
mod chess;
mod openings;
mod renderer;

use std::sync::{Arc, Mutex};

use teloxide::prelude::*;

use bot::{
    Commands,
    OpeningsInfoStorage,
    SessionStorage,
};
use openings::OpeningClient;
use renderer::BoardRenderer;

fn parse_command(text: &str) -> Option<Commands> {
    if let Some((command, arg)) = text.split_once(' ') {
        match command {
            "/train" => Some(Commands::Train(arg.to_string())),
            _ => None,
        }
    } else {
        match text {
            "/help" => Some(Commands::Help),
            "/start" => Some(Commands::Start),
            "/openings" => Some(Commands::Openings),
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
            let opening_client = Arc::clone(&opening_client);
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
                        opening_client,
                        renderer,
                    )
                    .await?;

                Ok(())
            }
        },
    )
    .await;
}

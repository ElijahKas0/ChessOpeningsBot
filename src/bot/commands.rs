use std::sync::{Arc, Mutex};

use teloxide::{prelude::*, types::InputFile};

use crate::openings::client::OpeningClient;
use crate::renderer::BoardRenderer;
use crate::chess::errors::TrainingError;

use super::{
    errors::BotError,
    storage::{OpeningsInfoStorage, SessionStorage, UserSession},
};

pub enum Commands {
    Help,
    Start,
    Openings,
    Train(String),
    Move(String),
}

const WELCOME_MESSAGE: &str = "Welcome to chess openings trainer";
const COMMANDS: &str = "/help\n/start\nopenings\ntrain {opening_name}";

impl Commands { 
    pub async fn process( 
        &self, 
        bot: &Bot, 
        msg: &Message, 
        openings_storage: Arc<OpeningsInfoStorage>, 
        session_storage: Arc<Mutex<SessionStorage>>,
        opening_client: Arc<OpeningClient>,
        renderer: Arc<BoardRenderer>, 
    ) -> Result<(), BotError> { 
        match self { 
            Commands::Help => { 
                bot.send_message(
                    msg.chat.id,
                    COMMANDS
                ).await?; 
            } 
            Commands::Start => { 
                bot.send_message(
                    msg.chat.id, 
                    WELCOME_MESSAGE
                ).await?; 
            } 
            Commands::Openings => { 
                let text = openings_storage 
                    .get_available_openings() 
                    .join("\n"
                ); 
                bot.send_message(
                    msg.chat.id, 
                    text
                ).await?; 
            } 
            Commands::Train(opening_name) => { 
                if openings_storage
                    .get_opening(opening_name)
                    .is_none()
                {
                    bot.send_message(
                        msg.chat.id,
                        format!("Unknown opening: {opening_name}")
                    )
                    .await?;

                    return Ok(());
                }

                let lines = openings_storage
                                    .get_opening(opening_name)
                                    .cloned();

                                let Some(lines) = lines else {
                    bot.send_message(
                        msg.chat.id,
                        format!(
                            "Unknown opening: {opening_name}"
                        ),
                    )
                    .await?;

                    return Ok(());
                };

                let user_session = UserSession::new(
                    opening_name.to_string(),
                    lines,
                );

                {
                    let mut storage = session_storage.try_lock()?;

                    storage.new_session(
                        msg.chat.id.0,
                        user_session,
                    );
                }

                bot.send_message(
                    msg.chat.id,
                    format!(
                        "Training started: {opening_name}"
                    ),
                )
                .await?;
            }
            Commands::Move(chess_move) => {
                let (result, image) = {
                    let mut storage = session_storage.try_lock()?;

                    if !storage.has_session(msg.chat.id.0) {
                        return Ok(());
                    }

                    let result = storage.make_move(
                        msg.chat.id.0,
                        chess_move,
                    )?;

                    let position = storage
                        .get_position(msg.chat.id.0)
                        .ok_or(TrainingError::SessionNotFound)?;

                    let image = renderer.render(position)?;

                    (result, image)
                };

                bot.send_photo(
                    msg.chat.id,
                    InputFile::memory(image),
                )
                .caption(result)
                .await?;
            }
        } 
        Ok(()) 
    } 
}

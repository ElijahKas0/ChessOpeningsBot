use std::sync::{Arc, Mutex};

use teloxide::{prelude::*, types::InputFile};

use crate::renderer::BoardRenderer;
use crate::chess::{MoveEvent, errors::TrainingError};

use super::{
    errors::BotError,
    storage::{
        OpeningsInfoStorage, 
        SessionStorage, 
        UserSession, 
        SessionEvent,
    },
};

pub enum Commands {
    Help,
    Start,
    Openings,
    Train(String, String),
    Move(String),
    Board
}

const WELCOME_MESSAGE: &str = "Welcome to chess openings trainer \ntype /help to display commands";
const COMMANDS: &str = "/help\n/start\n/openings\n/train {type opening name} {type color you want to practice}\n/board";

impl Commands { 
    pub async fn process( 
        &self, 
        bot: &Bot, 
        msg: &Message, 
        openings_storage: Arc<OpeningsInfoStorage>, 
        session_storage: Arc<Mutex<SessionStorage>>,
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
                    .get_available_openings(10) 
                    .join("\n"
                ); 
                bot.send_message(
                    msg.chat.id, 
                    text
                ).await?; 
            }
            Commands::Train(opening_name, color) => {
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

                let image = {
                    let mut storage = session_storage.try_lock()?;

                    storage.new_session(
                        msg.chat.id.0,
                        user_session,
                    );

                    let position = storage
                        .get_position(msg.chat.id.0)
                        .ok_or(TrainingError::SessionNotFound)?;

                    renderer.render(position)?
                };

                bot.send_message(
                    msg.chat.id,
                    format!(
                        "Training started: {opening_name} {color}"
                    ),
                )
                .await?;

                bot.send_photo(
                    msg.chat.id,
                    InputFile::memory(image),
                )
                .caption("Starting position")
                .await?;

            }
            Commands::Move(chess_move) => {
                let (user_response, computer_response, image) = {
                    let user_response: &str;
                    let mut computer_response: Option<&str> = None;

                    let mut storage = session_storage.try_lock()?;

                    if !storage.has_session(msg.chat.id.0) {
                        return Ok(());
                    }

                    match storage.apply_user_move(
                        msg.chat.id.0,
                        chess_move,
                    )? {
                        SessionEvent::Success(move_event) => match move_event {
                            MoveEvent::CompletedLine => {
                                user_response = "You've already finished the line";
                            }
                            MoveEvent::CorrectMove => {
                                user_response = "Nice move";
                                match storage.apply_computer_move(
                                    msg.chat.id.0,
                                )? {
                                    SessionEvent::Success(move_event) => {
                                        match move_event {
                                            MoveEvent::LineFinished => {
                                                computer_response = Some("The line is finished")
                                            }
                                            MoveEvent::UserMove => {
                                                computer_response = Some("Your turn to move pieces")
                                            }
                                            _ => {
                                                return Err(BotError::MoveEvent(move_event));
                                            }
                                        }
                                    }
                                    SessionEvent::Fail(chat_id) => {
                                        return Err(BotError::SessionEvent(SessionEvent::Fail(chat_id)));
                                    }
                                }
                            }
                            MoveEvent::WrongMove => {
                                user_response = "Wrong move";
                            }
                            _ => {
                                return Err(BotError::MoveEvent(move_event));
                            }
                        }
                        SessionEvent::Fail(chat_id) =>  {
                            return Err(BotError::SessionEvent(SessionEvent::Fail(chat_id)));
                        }
                    }

                    let image = match computer_response {
                        Some(_) => {
                            let position = storage
                                .get_position(msg.chat.id.0)
                                .ok_or(TrainingError::SessionNotFound)?;
                            Some(renderer.render(position)?)

                        }
                        None => {
                            None
                        }
                    };
                    (user_response, computer_response, image)
                };

                match computer_response {
                    Some(computer_response) => {
                        bot.send_message(
                            msg.chat.id,
                            user_response
                        )
                        .await?;
                        if let Some(image) = image {
                            bot.send_photo(
                                msg.chat.id,
                                InputFile::memory(image),
                            )
                            .caption(computer_response)
                            .await?;
                        }
                    }
                    None => {
                        bot.send_message(
                            msg.chat.id,
                            user_response
                        )
                        .await?;
                    }
                }
            }
            Commands::Board => {
                let image = {
                    let storage = session_storage.try_lock()?;

                    let position = storage
                        .get_position(msg.chat.id.0)
                        .ok_or(TrainingError::SessionNotFound)?;

                    renderer.render(position)?
                };

                bot.send_photo(
                    msg.chat.id,
                    InputFile::memory(image),
                )
                .caption("Current position")
                .await?;
            }
        } 
        Ok(()) 
    } 
}

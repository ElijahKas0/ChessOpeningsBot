use std::sync::{Arc};

use tokio::sync::Mutex;
use teloxide::{prelude::*, types::InputFile};

use crate::renderer::BoardRenderer;
use crate::chess::{training_session::ColorTraining, MoveEvent, errors::TrainingError};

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

                let training_color = match color.as_str() {
                    "White" => ColorTraining::White,
                    "Black" => ColorTraining::Black,
                    color_string => {
                        bot.send_message(
                            msg.chat.id,
                            format!("Unknown color: {color_string}")
                        )
                        .await?;
                        return Ok(());
                    }
                };

                let user_session = UserSession::new(
                    opening_name.to_string(),
                    lines,
                    training_color
                );

                let position = {
                    let mut storage = session_storage.lock().await;

                    storage.new_session(
                        msg.chat.id.0,
                        user_session,
                    );
                    
                    let training_color = match storage.get_color(msg.chat.id.0).copied() {
                        Some(color ) => color,
                        None => {
                            return Err(BotError::SessionEvent(SessionEvent::Fail(msg.chat.id.0)));
                        }
                    };

                    if training_color == ColorTraining::Black {
                        storage.apply_computer_move(
                            msg.chat.id.0,
                        )?;
                    }

                    let position = storage
                        .get_position(msg.chat.id.0)
                        .cloned()
                        .ok_or(TrainingError::SessionNotFound)?;

                    position
                    
                };

                let image = renderer.render(&position, training_color)?;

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
                let (user_response, computer_response, position, color) = {
                    let user_response: &str;
                    let mut computer_response: Option<&str> = None;

                    let mut storage = session_storage.lock().await;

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

                    let (color, position) = (
                        storage.get_color(msg.chat.id.0).unwrap().to_owned(),
                        storage
                        .get_position(msg.chat.id.0)
                        .cloned()
                        .ok_or(TrainingError::SessionNotFound)?
                        
                    );

                    (user_response, computer_response, position, color)
                };

                let image = match computer_response {
                        Some(_) => {
                                Some(renderer.render(&position, color)?)
                        }
                        None => {
                            None
                        }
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
                let (color, position) = {
                    let storage = session_storage.lock().await;
                    (
                        match storage.get_color(msg.chat.id.0) {
                            Some(color) => color.to_owned(),
                            None => {
                                return Err(BotError::SessionEvent(SessionEvent::Fail(msg.chat.id.0)));
                            }
                        },
                    storage
                        .get_position(msg.chat.id.0)
                        .cloned()
                        .ok_or(TrainingError::SessionNotFound)?
                    )

                };

                let image = renderer.render(&position, color)?;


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

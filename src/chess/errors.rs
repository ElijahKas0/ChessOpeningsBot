use std::fmt;

use shakmaty::{Chess,PlayError};

#[derive(Debug)]
pub enum TrainingError {
    WrongMove,
    LineCompleted,
    SessionNotFound,
    InvalidSan,
    IllegalMove,
    PositionUpdate(PlayError<Chess>),
}

impl fmt::Display for TrainingError {
    fn fmt(
        &self,
        f: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        match self {
            Self::WrongMove => write!(f, "Wrong move"),
            Self::LineCompleted => write!(f, "The line is completed"),
            Self::SessionNotFound => write!(f, "Session not found"),
            Self::InvalidSan => write!(f, "Invalid SAN notation"),
            Self::IllegalMove => write!(f, "Illegal move"),
            Self::PositionUpdate(_) => {
                write!(f, "Failed to update chess position")
            }
        }
    }
}

impl std::error::Error for TrainingError {}

impl From<PlayError<Chess>> for TrainingError { 
    fn from(error: PlayError<Chess>) -> Self { 
        Self::PositionUpdate(error)
    } 
}

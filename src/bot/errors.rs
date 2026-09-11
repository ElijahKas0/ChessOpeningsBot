use std::{
    fmt,
    io,
    sync::{Arc, PoisonError, TryLockError},
};

use teloxide::RequestError;

use crate::{bot::SessionEvent, chess::{MoveEvent, TrainingError}};

#[derive(Debug)]
pub enum BotError {
    Training(TrainingError),
    SessionStorageLocked,
    SessionStorageBusy,
    Telegram(RequestError),
    Http(reqwest::Error),
    Rendering(image::ImageError),
    MoveEvent(MoveEvent),
    SessionEvent(SessionEvent)
}

impl fmt::Display for BotError {
    fn fmt(
        &self,
        f: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        match self {
            Self::Training(error) => {
                write!(f, "Training error: {error}")
            }
            Self::SessionStorageLocked => {
                write!(f, "Session storage is poisoned")
            }
            Self::SessionStorageBusy => {
                write!(f, "Session storage is currently busy")
            }
            Self::Telegram(error) => {
                write!(f, "Telegram error: {error}")
            }
            Self::Http(err) => write!(f, "HTTP error: {err}"),
            Self::Rendering(error) => {
                write!(f, "Rendering error: {error}")
            }
            Self::MoveEvent(move_event) => {
                write!(f, "Unknown move event: {:.?}", move_event)
            }
            Self::SessionEvent(session_event) => {
                write!(f, "Unknown move event: {:.?}", session_event)
            }
        }
    }
}

impl std::error::Error for BotError {}

impl From<reqwest::Error> for BotError {
    fn from(error: reqwest::Error) -> Self {
        Self::Http(error)
    }
}

impl From<TrainingError> for BotError {
    fn from(error: TrainingError) -> Self {
        Self::Training(error)
    }
}

impl From<RequestError> for BotError {
    fn from(error: RequestError) -> Self {
        Self::Telegram(error)
    }
}

impl<T> From<PoisonError<T>> for BotError {
    fn from(_: PoisonError<T>) -> Self {
        Self::SessionStorageLocked
    }
}

impl<T> From<TryLockError<T>> for BotError {
    fn from(error: TryLockError<T>) -> Self {
        match error {
            TryLockError::Poisoned(_) => Self::SessionStorageLocked,
            TryLockError::WouldBlock => Self::SessionStorageBusy,
        }
    }
}

impl From<BotError> for RequestError {
    fn from(error: BotError) -> Self {
        RequestError::Io(Arc::new(io::Error::other(error)))
    }
}

impl From<image::ImageError> for BotError {
    fn from(error: image::ImageError) -> Self {
        Self::Rendering(error)
    }
}

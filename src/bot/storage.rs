use std::collections::HashMap;
use rand::seq::SliceRandom;

use crate::chess::{
    Line,
    OpeningTree,
    PositionState,
    TrainingError,
    TrainingSession,
};

pub struct OpeningsInfoStorage {
    openings: HashMap<String, Vec<Line>>,
}

impl OpeningsInfoStorage {
    pub fn new(
        openings: HashMap<String, Vec<Line>>
    ) -> Self {
        Self { openings }
    }

    pub fn get_available_openings(
        &self,
        count: usize,
    ) -> Vec<&str> {
        let mut rng = rand::rng();

        let mut openings: Vec<&str> = self
            .openings
            .keys()
            .map(String::as_str)
            .collect();

        openings.shuffle(&mut rng);

        openings
            .into_iter()
            .take(count)
            .collect()
    }

    pub fn get_opening(
        &self,
        name: &str,
    ) -> Option<&Vec<Line>> {
        self.openings.get(name)
    }
}

#[derive(PartialEq)]
pub struct OpeningInfo {
    name: String,
    opening_tree: OpeningTree,
}

impl OpeningInfo {
    pub fn new(name: &str) -> Self {
        Self {
            name: name.to_string(),
            opening_tree: OpeningTree::new(),
        }
    }
}

pub struct UserSession {
    opening_name: String,
    training_session: TrainingSession,
}

impl UserSession {
    pub fn new(
        opening_name: String,
        lines: Vec<Line>,
    ) -> Self {
        Self {
            opening_name,
            training_session: TrainingSession::new(lines),
        }
    }

    pub fn make_move(
        &mut self,
        chess_move: &str,
    ) -> Result<String, TrainingError> {
        self.training_session.make_move(chess_move)
    }

    pub fn position(&self) -> &PositionState {
        self.training_session.position()
    }
}

pub struct SessionStorage {
    sessions: HashMap<i64, UserSession>,
}

impl SessionStorage {
    pub fn new() -> Self {
        Self {
            sessions: HashMap::new(),
        }
    }

    pub fn new_session(
        &mut self,
        session_idx: i64,
        session: UserSession,
    ) {
        self.sessions.insert(session_idx, session);
    }

    pub fn get_session(
        &self,
        session_idx: i64,
    ) -> Option<&UserSession> {
        self.sessions.get(&session_idx)
    }

    pub fn get_session_mut(
        &mut self,
        session_idx: i64,
    ) -> Option<&mut UserSession> {
        self.sessions.get_mut(&session_idx)
    }

    pub fn has_session(
        &self,
        session_idx: i64,
    ) -> bool {
        self.sessions.contains_key(&session_idx)
    }

    pub fn remove_session(
        &mut self,
        session_idx: i64,
    ) -> Option<UserSession> {
        self.sessions.remove(&session_idx)
    }

    pub fn make_move(
        &mut self,
        chat_id: i64,
        chess_move: &str,
    ) -> Result<String, TrainingError> {
        match self.get_session_mut(chat_id) {
            Some(session) => session.make_move(chess_move),
            None => Ok("No such session".to_string()),
        }
    }

    pub fn get_position(
        &self,
        chat_id: i64,
    ) -> Option<&PositionState> {
        self.sessions
            .get(&chat_id)
            .map(UserSession::position)
    }
}
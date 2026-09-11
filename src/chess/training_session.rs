use rand::Rng;
use shakmaty::{
    Color, Move, san::San,
};

use super::{
    CurrentLineState,
    Line,
    OpeningTree,
    PositionState,
    TrainingError,
};

#[derive(Debug)]
pub enum MoveEvent {
    WrongMove,
    CorrectMove,
    LineFinished,
    CompletedLine,
    UserMove
}

pub enum ColorTraining {
    White,
    Black
}

impl ColorTraining {
    pub fn training_color(&self) -> Result<Color, TrainingError> {
        match self {
            ColorTraining::White => Ok(Color::White),
            ColorTraining::Black => Ok(Color::Black),
        }
    }

    
}

#[derive(PartialEq, Debug)]
pub struct TrainingSession {
    opening_tree: OpeningTree,
    pub current_state: CurrentLineState,
    position_state: PositionState,
    line_finished: bool,
}

impl TrainingSession {
    pub fn new(lines: Vec<Line>) -> Self {
        let mut training_session = Self {
            opening_tree: OpeningTree::new(),
            current_state: CurrentLineState::new(),
            position_state: PositionState::new(),
            line_finished: false,
        };

        for line in &lines {
            training_session.opening_tree.add_line(line);
        }

        training_session
    }

    pub fn get_move_idx_across_current_state(
        &self,
        current_available_moves: &[&str],
        chess_move: &str,
    ) -> Result<usize, TrainingError> {
        current_available_moves
            .iter()
            .position(|move_| *move_ == chess_move)
            .ok_or(TrainingError::WrongMove)
    }

    pub fn apply_user_move(
        &mut self,
        chess_move: &str,
    ) -> Result<MoveEvent, TrainingError> {
        let current_available_moves = match self
            .opening_tree
            .available_moves(&self.current_state.current_path)
        {
            Some(moves) => moves,
            None => {
                return Ok(MoveEvent::CompletedLine);
            }
        };

        if !current_available_moves.contains(&chess_move) {
            return Ok(MoveEvent::WrongMove);
        }

        let parsed_move: San = chess_move
            .parse()
            .map_err(|_| TrainingError::InvalidSan)?;

        let position_move: Move = parsed_move
            .to_move(&self.position_state.position)
            .map_err(|_| TrainingError::IllegalMove)?;

        self.position_state.apply_move(position_move)?;

        let move_idx = self.get_move_idx_across_current_state(
            &current_available_moves,
            chess_move,
        )?;

        self.current_state.move_to(move_idx);

        Ok(MoveEvent::CorrectMove)
    }

    pub fn apply_computer_move(
        &mut self,
    ) -> Result<MoveEvent, TrainingError> {
        let mut rng = rand::rng();

        let current_available_moves = match self
            .opening_tree
            .available_moves(&self.current_state.current_path)
        {
            Some(moves) => moves,
            None => {
                self.line_finished = true;
                return Ok(MoveEvent::LineFinished);
            }
        };

        let random_idx =
            rng.random_range(0..current_available_moves.len());

        let opponent_move = current_available_moves[random_idx];

        let parsed_move: San = opponent_move
            .parse()
            .map_err(|_| TrainingError::InvalidSan)?;

        let position_move: Move = parsed_move
            .to_move(&self.position_state.position)
            .map_err(|_| TrainingError::IllegalMove)?;

        self.position_state.apply_move(position_move)?;

        self.current_state.move_to(random_idx);

        if self
            .opening_tree
            .available_moves(&self.current_state.current_path)
            .is_none()
        {
            self.line_finished = true;
            return Ok(MoveEvent::LineFinished);
        }

        Ok(MoveEvent::UserMove)
    }

    pub fn position(&self) -> &PositionState {
        &self.position_state
    }
}
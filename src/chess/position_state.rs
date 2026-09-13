use shakmaty::{
    Chess,
    Color,
    Move,
    Piece,
    PlayError,
    Position,
    Square,
};

#[derive(PartialEq, Debug, Clone)]
pub struct PositionState {
    pub(crate) position: Chess,
}

impl PositionState {
    pub fn new() -> Self {
        Self {
            position: Chess::default(),
        }
    }

    pub fn get_legal_moves_from_square(
        &self,
        square: Square,
    ) -> Vec<Move> {
        self.position
            .legal_moves()
            .into_iter()
            .filter(|m| m.from() == Some(square))
            .collect()
    }

    pub fn apply_move(
        &mut self,
        chess_move: Move,
    ) -> Result<(), PlayError<Chess>> {
        self.position = self.position.clone().play(chess_move)?;
        Ok(())
    }

    pub fn get_color_to_move(&self) -> Color {
        self.position.turn()
    }

    pub fn get_piece(
        &self,
        square: Square,
    ) -> Option<Piece> {
        self.position.board().piece_at(square)
    }
}

#[derive(PartialEq, Debug, Clone)]
pub struct Line {
    pub(crate) moves: Vec<String>,
}

impl Line {
    pub fn new(moves_: Vec<String>) -> Self {
        Self {
            moves: moves_,
        }
    }

    pub fn move_at(&self, move_number: usize) -> Option<&str> {
        self.moves.get(move_number).map(String::as_str)
    }

    pub fn len(&self) -> usize {
        self.moves.len()
    }

    pub fn contains_move_at(
        &self,
        idx: usize,
        chess_move: &str,
    ) -> bool {
        self.move_at(idx) == Some(chess_move)
    }
}
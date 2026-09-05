use crate::chess::Line;

pub struct OpeningParser;

impl OpeningParser {
    pub fn parse_line(moves: &str) -> Line {
        let parsed_moves = moves
            .split_whitespace()
            .filter(|token| !token.ends_with('.'))
            .map(str::to_string)
            .collect();

        Line::new(parsed_moves)
    }
}
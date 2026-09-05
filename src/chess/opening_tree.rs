use super::Line;

#[derive(PartialEq, Debug, Clone)]
struct Node {
    chess_move: Option<String>,
    children: Vec<Node>,
}

impl Node {
    pub fn new(chess_move: &str) -> Self {
        Self {
            chess_move: (!chess_move.is_empty())
                .then(|| chess_move.to_string()),
            children: Vec::new(),
        }
    }

    pub fn add_child(&mut self, chess_move: &str) -> Option<&mut Node> {
        self.children.push(Node::new(chess_move));
        self.children.last_mut()
    }

    pub fn child_by_idx(
        &self,
        path: &[usize],
        counter: usize,
    ) -> Option<&Node> {
        if counter == path.len() {
            return Some(self);
        }

        self.children
            .get(path[counter])?
            .child_by_idx(path, counter + 1)
    }

    pub fn child_by_move_mut(
        &mut self,
        chess_move: &str,
    ) -> Option<&mut Node> {
        self.children
            .iter_mut()
            .find(|node| node.move_name() == Some(chess_move))
    }

    pub fn child_by_move_rec(
        &self,
        line: &Line,
        result: &mut Vec<String>,
        counter: &mut usize,
    ) {
        if *counter == line.moves.len() {
            if !self.children.is_empty() {
                *counter += 1;
            }

            return;
        }

        let Some(child) = self.children.iter().find(|node| {
            node.move_name() == Some(line.moves[*counter].as_str())
        }) else {
            return;
        };

        if let Some(chess_move) = child.chess_move.as_deref() {
            result.push(chess_move.to_string());
            *counter += 1;

            child.child_by_move_rec(line, result, counter);
        }
    }

    pub fn get_children(&self) -> Vec<&Node> {
        self.children.iter().collect()
    }

    pub fn child_by_move_next(
        &self,
        line: &Line,
        counter: &mut usize,
    ) -> Option<&Node> {
        if *counter == line.moves.len() {
            return None;
        }

        let child = self.children.iter().find(|node| {
            node.move_name() == Some(line.moves[*counter].as_str())
        })?;

        if child.chess_move.is_none() {
            return None;
        }

        if *counter == line.moves.len() - 1 {
            return Some(child);
        }

        *counter += 1;
        child.child_by_move_next(line, counter)
    }

    pub fn move_name(&self) -> Option<&str> {
        self.chess_move.as_deref()
    }

    pub fn build_up(&mut self, line: &Line, counter: usize) {
        if counter == line.moves.len() {
            return;
        }

        if let Some(child) = self.child_by_move_mut(&line.moves[counter]) {
            child.build_up(line, counter + 1);
            return;
        }

        if let Some(new_branch_node) = self.add_child(&line.moves[counter]) {
            new_branch_node.build_up(line, counter + 1);
        }
    }
}

#[derive(PartialEq, Debug, Clone)]
pub struct CurrentLineState {
    pub current_path: Vec<usize>,
}

impl CurrentLineState {
    pub fn new() -> Self {
        Self {
            current_path: Vec::new(),
        }
    }

    pub fn move_to(&mut self, idx: usize) {
        self.current_path.push(idx);
    }
}

#[derive(PartialEq, Debug, Clone)]
pub struct OpeningTree {
    root: Node,
}

impl OpeningTree {
    pub fn new() -> Self {
        Self {
            root: Node::new(""),
        }
    }

    pub fn add_line(&mut self, line: &Line) {
        self.root.build_up(line, 0);
    }

    pub fn find_sequence_of_moves(
        &mut self,
        line: &Line,
    ) -> Option<Vec<String>> {
        let mut counter = 0;
        let mut result = Vec::new();

        self.root
            .child_by_move_rec(line, &mut result, &mut counter);

        if counter != line.moves.len() {
            None
        } else {
            Some(result)
        }
    }

    pub fn available_moves_rec(
        &self,
        prefix: &Line,
    ) -> Option<Vec<&str>> {
        let mut counter = 0;

        let node = self
            .root
            .child_by_move_next(prefix, &mut counter)?;

        if node.get_children().is_empty() {
            return None;
        }

        Some(
            node.get_children()
                .iter()
                .filter_map(|node| node.chess_move.as_deref())
                .collect(),
        )
    }

    pub fn is_move_available(
        &self,
        prefix: &Line,
        chess_move: &str,
    ) -> bool {
        self.available_moves_rec(prefix)
            .is_some_and(|available_moves| {
                available_moves.contains(&chess_move)
            })
    }

    pub fn navigating_by_current_state(
        &self,
        path: &[usize],
    ) -> Option<&Node> {
        self.root.child_by_idx(path, 0)
    }

    pub fn available_moves(
        &self,
        path: &[usize],
    ) -> Option<Vec<&str>> {
        let node = self.navigating_by_current_state(path)?;

        if node.get_children().is_empty() {
            return None;
        }

        Some(
            node.get_children()
                .iter()
                .filter_map(|node| node.chess_move.as_deref())
                .collect(),
        )
    }
}
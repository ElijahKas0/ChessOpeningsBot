use std::io::Cursor;

use image::{
    DynamicImage,
    ImageFormat,
    RgbaImage,
};
use shakmaty::{
    Color,
    Role,
    Square,
};

use crate::chess::PositionState;

pub struct BoardRenderer {
    board_size: u32,
    square_size: u32,

    white_pieces: PieceSet,
    black_pieces: PieceSet,
}

struct PieceSet {
    king: RgbaImage,
    queen: RgbaImage,
    rook: RgbaImage,
    bishop: RgbaImage,
    knight: RgbaImage,
    pawn: RgbaImage,
}

impl BoardRenderer {
    pub fn new(board_size: u32) -> Self {
        let square_size = board_size / 8;

        Self {
            board_size,
            square_size,
            white_pieces: PieceSet::white(),
            black_pieces: PieceSet::black(),
        }
    }

    pub fn render(
        &self,
        position: &PositionState,
    ) -> Result<Vec<u8>, image::ImageError> {
        let mut board = RgbaImage::new(
            self.board_size,
            self.board_size,
        );

        self.draw_board(&mut board);

        for square in Square::ALL {
            let Some(piece) = position.get_piece(square) else {
                continue;
            };

            let piece_image = match piece.color {
                Color::White => {
                    self.white_pieces.get(piece.role)
                }
                Color::Black => {
                    self.black_pieces.get(piece.role)
                }
            };

            let (x, y) = self.square_position(square);

            image::imageops::overlay(
                &mut board,
                piece_image,
                x.into(),
                y.into(),
            );
        }

        let mut bytes = Cursor::new(Vec::new());

        DynamicImage::ImageRgba8(board)
            .write_to(
                &mut bytes,
                ImageFormat::Png,
            )?;

        Ok(bytes.into_inner())
    }

    fn draw_board(
        &self,
        board: &mut RgbaImage,
    ) {
        let light_square = image::Rgba([
            240, 217, 181, 255
        ]);

        let dark_square = image::Rgba([
            181, 136, 99, 255
        ]);

        for rank in 0..8 {
            for file in 0..8 {
                let color =
                    if (rank + file) % 2 == 0 {
                        light_square
                    } else {
                        dark_square
                    };

                for y in 0..self.square_size {
                    for x in 0..self.square_size {
                        board.put_pixel(
                            file * self.square_size + x,
                            rank * self.square_size + y,
                            color,
                        );
                    }
                }
            }
        }
    }

    fn square_position(
        &self,
        square: Square,
    ) -> (u32, u32) {
        let file = square.file() as u32;
        let rank = square.rank() as u32;

        let x = file * self.square_size;

        // В PNG верхняя строка имеет y = 0,
        // а в шахматах восьмой ранг находится сверху.
        let y =
            (7 - rank) * self.square_size;

        (x, y)
    }
}

impl PieceSet {
    fn white() -> Self {
        Self {
            king: load_piece(
                include_bytes!(
                    "chess_asset/Chess_klt60.png"
                ),
            ),
            queen: load_piece(
                include_bytes!(
                    "chess_asset/Chess_qlt60.png"
                ),
            ),
            rook: load_piece(
                include_bytes!(
                    "chess_asset/Chess_rlt60.png"
                ),
            ),
            bishop: load_piece(
                include_bytes!(
                    "chess_asset/Chess_blt60.png"
                ),
            ),
            knight: load_piece(
                include_bytes!(
                    "chess_asset/Chess_nlt60.png"
                ),
            ),
            pawn: load_piece(
                include_bytes!(
                    "chess_asset/Chess_plt60.png"
                ),
            ),
        }
    }

    fn black() -> Self {
        Self {
            king: load_piece(
                include_bytes!(
                    "chess_asset/Chess_kdt60.png"
                ),
            ),
            queen: load_piece(
                include_bytes!(
                    "chess_asset/Chess_qdt60.png"
                ),
            ),
            rook: load_piece(
                include_bytes!(
                    "chess_asset/Chess_rdt60.png"
                ),
            ),
            bishop: load_piece(
                include_bytes!(
                    "chess_asset/Chess_bdt60.png"
                ),
            ),
            knight: load_piece(
                include_bytes!(
                    "chess_asset/Chess_ndt60.png"
                ),
            ),
            pawn: load_piece(
                include_bytes!(
                    "chess_asset/Chess_pdt60.png"
                ),
            ),
        }
    }

    fn get(
        &self,
        role: Role,
    ) -> &RgbaImage {
        match role {
            Role::King => &self.king,
            Role::Queen => &self.queen,
            Role::Rook => &self.rook,
            Role::Bishop => &self.bishop,
            Role::Knight => &self.knight,
            Role::Pawn => &self.pawn,
        }
    }
}

fn load_piece(
    bytes: &[u8],
) -> RgbaImage {
    image::load_from_memory(bytes)
        .expect("Failed to load chess piece")
        .to_rgba8()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn render_initial_position() {
        let position = PositionState::new();

        let renderer = BoardRenderer::new(480);

        let image = renderer
            .render(&position)
            .unwrap();

        std::fs::write(
            "test_board.png",
            image,
        )
        .unwrap();
    }
}
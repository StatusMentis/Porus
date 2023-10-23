use crate::piece::PieceType;


#[derive(Clone, Copy)]
pub struct Move {
    pub moving_piece_index: u8,
    pub promote_to: PieceType,
    pub to_loc_index: u8,
    pub is_passante: bool,
    pub is_left_castle: bool,
    pub is_right_castle: bool
}
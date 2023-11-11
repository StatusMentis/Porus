

use crate::engine::{piece::PieceType, board::Board};


#[derive(Clone, Copy)]
pub struct Move {
    pub moving_piece_index: u8,
    pub promote_to: PieceType,
    pub to_loc_index: u8,
    pub is_passante: bool,
    pub is_left_castle: bool,
    pub is_right_castle: bool
}

impl Move {
    #[allow(dead_code)]
    pub fn to_uci(&self, board: &Board) -> String {
        let from_loc = board.get_piece_loc_by_index(self.moving_piece_index);
        let mut mv_str = Board::loc_to_rank_file(from_loc) + Board::loc_to_rank_file(self.to_loc_index).as_str();
        if self.promote_to != PieceType::None {
            match self.promote_to {
                PieceType::Queen => {
                    mv_str += "q";
                },
                PieceType::Bishop => {
                    mv_str += "b";
                },
                PieceType::Rook => {
                    mv_str += "r";
                },
                PieceType::Knight => {
                    mv_str += "n";
                },
                _ => {

                }
            }
        }
        mv_str
    }

    #[allow(dead_code)]
    pub fn from_uci(move_str: String, board: &Board) -> Self {
        let (from_str, mut to_str) = move_str.split_at(2);
        let mut promo_str = "";
        if to_str.len() > 2 {
            (to_str, promo_str) = to_str.split_at(2);
        }
        let (from_loc, to_loc) = (Board::rank_file_to_loc(from_str.to_string()),
            Board::rank_file_to_loc(to_str.to_string()));

        let mv_piece_ind = board.get_piece_index_by_loc(from_loc);
        
        let promo_type = match promo_str {
            "q" => {
                PieceType::Queen
            },
            "b" => {
                PieceType::Bishop
            },
            "r" => {
                PieceType::Rook
            },
            "n" => {
                PieceType::Knight
            },
            _ => {
                PieceType::None
            }
        };

        let moved_piece = board.get_piece_at_index(from_loc);

        let mut is_passante = false;
        if  moved_piece.get_piece_type() == PieceType::Pawn {
            if (from_loc + to_loc) % 2 == 1 && board.get_piece_at_index(to_loc).is_none() {
                is_passante = true;
            }
        }

        let mut is_left_castle = false;
        let mut is_right_castle = false;
        if moved_piece.get_piece_type() == PieceType::King {
            let x_dist = ((to_loc % 8) as i8) - ((from_loc % 8) as i8);
            if x_dist.abs() == 2 && to_loc < from_loc {
                is_left_castle = true;
            } else if x_dist.abs() == 2 && to_loc > from_loc {
                is_right_castle = true;
            }
        }

        Move {
            moving_piece_index: mv_piece_ind,
            promote_to: promo_type,
            to_loc_index: to_loc,
            is_passante,
            is_left_castle,
            is_right_castle,
        }
    }
}

impl PartialEq for Move {
    fn eq(&self, other: &Self) -> bool {
        self.moving_piece_index == other.moving_piece_index &&
        self.promote_to == other.promote_to &&
        self.to_loc_index == other.to_loc_index &&
        self.is_passante == other.is_passante &&
        self.is_left_castle == other.is_left_castle &&
        self.is_right_castle == other.is_right_castle
    }
}
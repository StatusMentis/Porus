
use std::collections::HashSet;

use crate::engine::{bitboard::BitBoard, piece::{Piece, PieceColor, PieceType}, rules::Rules, chess_move::Move};

pub struct Board {
    // 64 Bytes
    // Covers piece at location lookup
    // Consider testing with compact repr using one u32 per rank
    board : [Piece; 64],
    // 256 Bytes
    // Covers square attacked lookup for king moves, just & together for all attacked squares. Remove king when generating
    // Loop to find current checking pieces
    // Ordered by piece type. Promoted pawns stay in place
    attacking_bitboards : [BitBoard; 32],

    material_difference: f32,

    // 32 Bytes
    // Covers piece type or attacking bitboard index -> board location
    piece_loc : [u8; 32],

    // 1 Byte
    // Whether each ordered pawn has just moved two squares
    passantable : u8,

    // 1 Byte
    // Could be combined with halfmove clock. But only saves a byte and much less ergonomic...
    castle_rights : u8,

    // 1 Byte
    halfmove_clock : u8,

    // 2 Byte
    fullmove_clock : u16,

    // 1 Byte
    player_turn : PieceColor,
}

impl Board {

    pub fn new(board: [Piece; 64], piece_loc: [u8; 32], passantable: u8, castle_rights: u8,
            halfmove_clock: u8, fullmove_clock: u16, player_turn: PieceColor) -> Self {
        let mut b = Board {
            board, piece_loc, passantable, castle_rights, halfmove_clock, fullmove_clock, player_turn,
            attacking_bitboards : [BitBoard::new(0); 32], material_difference : 0.0
        };
        for i in 0..32 {
            let loc = piece_loc[i];
            if loc == 64 {
                continue;
            }
            let piece = b.get_piece_at_index(loc);
            b.attacking_bitboards[i] = Rules::generate_attack_bitboard(&b, piece, loc);

            b.material_difference += if piece.get_color() == PieceColor::White {piece.get_piece_val()} else {-1.0 * piece.get_piece_val()};
        }
        Rules::get_all_moves(&b);
        b
    }

    pub fn get_piece_at(&self, x: usize, y: usize) -> Piece {
        self.board[y * 8 + x]
    }

    pub fn get_piece_at_index(&self, index: u8) -> Piece {
        self.board[index as usize]
    }

    pub fn get_player_turn(&self) -> PieceColor {
        self.player_turn
    }

    pub fn get_piece_loc_by_index(&self, index: u8) -> u8 {
        self.piece_loc[index as usize]
    }

    pub fn get_piece_index_by_loc(&self, loc: u8) -> u8 {
        for i in 0..32 {
            if self.get_piece_loc_by_index(i) == loc {
                return i;
            }
        }
        33
    }

    pub fn get_attack_map_by_index(&self, index: u8) -> BitBoard {
        self.attacking_bitboards[index as usize]
    }

    pub fn get_player_attack_map(&self, player: PieceColor) -> BitBoard {
        let mut am = BitBoard::new(0);
        let piece_range = if player == PieceColor::White {0..16} else {16..32};
        for i in piece_range {
            am = am | self.attacking_bitboards[i];
        }
        am
    }

    pub fn get_player_occupancy_map(&self, player: PieceColor) -> BitBoard {
        let mut om = BitBoard::new(0);
        let piece_range = if player == PieceColor::White {0..16} else {16..32};
        for i in piece_range {
            let piece_loc = self.piece_loc[i];
            if piece_loc == 64 {
                continue;
            }
            om = om | BitBoard{ board : 0b1 << piece_loc };
        }
        om
    }

    pub fn get_left_castle_rights(&self) -> bool {
        if self.player_turn == PieceColor::White {
            return self.castle_rights & 0b00000010 > 0;
        }
        self.castle_rights & 0b00001000 > 0
    }

    pub fn get_right_castle_rights(&self) -> bool {
        if self.player_turn == PieceColor::White {
            return self.castle_rights & 0b00000001 > 0;
        }
        self.castle_rights & 0b00000100 > 0
    }

    pub fn get_op_left_castle_rights(&self) -> bool {
        if self.player_turn == PieceColor::White {
            return self.castle_rights & 0b00001000 > 0;
        }
        self.castle_rights & 0b00000010 > 0
    }

    pub fn get_op_right_castle_rights(&self) -> bool {
        if self.player_turn == PieceColor::White {
            return self.castle_rights & 0b00000100 > 0;
        }
        self.castle_rights & 0b00000001 > 0
    }

    pub fn get_passantable(&self) -> u8 {
        self.passantable
    }

    pub fn get_material_difference(&self) -> f32 {
        self.material_difference
    }

    pub fn get_halfmove_clock(&self) -> u8 {
        self.halfmove_clock
    }

    pub fn get_fullmove_clock(&self) -> u16 {
        self.fullmove_clock
    }

    pub fn loc_to_rank_file(loc: u8) -> String {
        let (x, y) = (loc % 8, loc / 8);
        let rank = (('a' as u8) + x) as char;
        rank.to_string() + (y + 1).to_string().as_str()
    }

    pub fn rank_file_to_loc(rank_file: String) -> u8 {
        let rf_string: Vec<char> = rank_file.chars().collect();
        ((rf_string[0] as u8) - ('a' as u8)) + ((rf_string[1].to_digit(10).unwrap() as u8) - 1) * 8
    }

    pub fn apply_move(&self, mv: &Move) -> Self {
        let mut next_board = self.clone();
        let mut moved_attack_blocker_board: BitBoard = BitBoard::new(0);
        let mut bitboards_to_update: HashSet<u8> = HashSet::new();

        // Taking piece index is 33 if none
        let taking_piece_index = if !mv.is_passante {next_board.get_piece_index_by_loc(mv.to_loc_index)} else
            {next_board.get_piece_index_by_loc(if self.player_turn == PieceColor::White {mv.to_loc_index - 8}
                else {mv.to_loc_index + 8})};
        if taking_piece_index != 33 {
            let taking_loc = next_board.piece_loc[taking_piece_index as usize];
            let taking_piece = next_board.get_piece_at_index(taking_loc);
            if mv.is_passante {
                moved_attack_blocker_board = moved_attack_blocker_board | BitBoard::new(0b1 << taking_loc);
                next_board.board[taking_loc as usize] = Piece::get_none();
            }
            next_board.material_difference -= if taking_piece.get_color() == PieceColor::White
                {taking_piece.get_piece_val()} else {-1.0 * taking_piece.get_piece_val()};
            next_board.piece_loc[taking_piece_index as usize] = 64;
            // Okay to null out attacker board early. Won't be re-generated by moving blockers
            next_board.attacking_bitboards[taking_piece_index as usize] = BitBoard::new(0);
        }

        let from_loc = next_board.piece_loc[mv.moving_piece_index as usize];
        next_board.board[mv.to_loc_index as usize] = next_board.board[from_loc as usize];
        next_board.board[from_loc as usize] = Piece::get_none();
        bitboards_to_update.insert(mv.moving_piece_index);
        moved_attack_blocker_board = moved_attack_blocker_board | BitBoard::new(0b1 << from_loc);
        if taking_piece_index == 33 || mv.is_passante {
            moved_attack_blocker_board = moved_attack_blocker_board | BitBoard::new(0b1 << mv.to_loc_index);
        }

        next_board.piece_loc[mv.moving_piece_index as usize] = mv.to_loc_index;

        if mv.promote_to != PieceType::None {
            let prev_piece = next_board.board[mv.to_loc_index as usize];
            next_board.board[mv.to_loc_index as usize] = prev_piece.set_piece_type(mv.promote_to);
            let value_change = next_board.board[mv.to_loc_index as usize].get_piece_val() - prev_piece.get_piece_val();
            next_board.material_difference += if prev_piece.get_color() == PieceColor::White {value_change} else {-1.0 * value_change};
        }

        if mv.is_left_castle {
            let castle_from_loc = mv.to_loc_index - 2;
            let castle_to_loc = mv.to_loc_index + 1;
            let castle_ind = next_board.get_piece_index_by_loc(castle_from_loc);

            next_board.board[castle_to_loc as usize] = next_board.board[castle_from_loc as usize];
            next_board.board[castle_from_loc as usize] = Piece::get_none();
            next_board.piece_loc[castle_ind as usize] = castle_to_loc;

            // Only horizontal rays are changed. Taken care of by primary move blocker update. No need to add castle blocker update
            bitboards_to_update.insert(castle_ind);
        } else if mv.is_right_castle {
            let castle_from_loc = mv.to_loc_index + 1;
            let castle_to_loc = mv.to_loc_index - 1;
            let castle_ind = next_board.get_piece_index_by_loc(castle_from_loc);

            next_board.board[castle_to_loc as usize] = next_board.board[castle_from_loc as usize];
            next_board.board[castle_from_loc as usize] = Piece::get_none();
            next_board.piece_loc[castle_ind as usize] = castle_to_loc;

            bitboards_to_update.insert(castle_ind);
        }

        for i in 0..32 {
            if (next_board.attacking_bitboards[i] & moved_attack_blocker_board).board != 0 {
                bitboards_to_update.insert(i as u8);
            }
        }
        for i in bitboards_to_update {
            let p_loc = next_board.piece_loc[i as usize];
            let p = next_board.board[p_loc as usize];
            next_board.attacking_bitboards[i as usize] = Rules::generate_attack_bitboard(&next_board, p, p_loc);
        }

        if next_board.board[mv.to_loc_index as usize].get_piece_type() == PieceType::King {
            next_board.castle_rights = if next_board.player_turn == PieceColor::White
                {next_board.castle_rights & 0b11111100} else {next_board.castle_rights & 0b11110011};
        }
        if next_board.board[0].get_piece_type() != PieceType::Rook || next_board.board[0].get_color() != PieceColor::White {
            next_board.castle_rights = next_board.castle_rights & 0b11111101;
        }
        if next_board.board[7].get_piece_type() != PieceType::Rook || next_board.board[7].get_color() != PieceColor::White {
            next_board.castle_rights = next_board.castle_rights & 0b11111110;
        }
        if next_board.board[56].get_piece_type() != PieceType::Rook || next_board.board[56].get_color() != PieceColor::Black {
            next_board.castle_rights = next_board.castle_rights & 0b11110111;
        }
        if next_board.board[63].get_piece_type() != PieceType::Rook || next_board.board[63].get_color() != PieceColor::Black {
            next_board.castle_rights = next_board.castle_rights & 0b11111011;
        }

        next_board.passantable = 64;
        if next_board.board[mv.to_loc_index as usize].get_piece_type() == PieceType::Pawn {
            if (from_loc as i8 - mv.to_loc_index as i8).abs() == 16 {
                next_board.passantable = (from_loc + mv.to_loc_index) / 2;
            }
        }

        if !(next_board.board[mv.to_loc_index as usize].get_piece_type() == PieceType::Pawn || taking_piece_index != 33) {
            next_board.halfmove_clock += 1;
        } else {
            next_board.halfmove_clock = 0;
        }
        if next_board.player_turn == PieceColor::Black {
            next_board.fullmove_clock += 1;
        }
        next_board.player_turn = !self.player_turn;
        next_board
    }
}

impl Clone for Board {
    fn clone(&self) -> Self {
        Self { 
            board: self.board.clone(),
            attacking_bitboards: self.attacking_bitboards.clone(),
            material_difference: self.material_difference,
            piece_loc: self.piece_loc.clone(),
            passantable: self.passantable,
            castle_rights: self.castle_rights,
            halfmove_clock: self.halfmove_clock,
            fullmove_clock: self.fullmove_clock,
            player_turn: self.player_turn }
    }
}
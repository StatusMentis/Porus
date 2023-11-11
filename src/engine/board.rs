

use crate::engine::{bitboard::BitBoard, piece::{Piece, PieceColor, PieceType}, rules::Rules, chess_move::Move};

use super::transposition::ZobristHasher;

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

    white_material: f32,
    black_material: f32,
    fruit_phase: f32,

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

    // 8 Bytes
    zobrist_key: u64,
}

impl Board {

    pub fn new(board: [Piece; 64], piece_loc: [u8; 32], passantable: u8, castle_rights: u8,
            halfmove_clock: u8, fullmove_clock: u16, player_turn: PieceColor) -> Self {
        let mut b = Board {
            board, piece_loc, passantable, castle_rights, halfmove_clock, fullmove_clock, player_turn,
            attacking_bitboards : [BitBoard::new(0); 32], white_material : 0.0, black_material: 0.0, fruit_phase: 24.0, 
            zobrist_key: 0,
        };
        b.zobrist_key = ZobristHasher::get_board_key(&b);
        for i in 0..32 {
            let loc = piece_loc[i];
            if loc == 64 {
                continue;
            }
            let piece = b.get_piece_at_index(loc);
            b.attacking_bitboards[i] = Rules::generate_attack_bitboard(&b, piece, loc);

            b.fruit_phase -= Piece::get_piece_phase_val(piece.get_piece_type());

            if piece.get_color() == PieceColor::White {
                b.white_material += piece.get_piece_val()
            } else {
                b.black_material += piece.get_piece_val()
            };
        }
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

    pub fn get_raw_castle_rights(&self) -> u8 {
        self.castle_rights
    }

    pub fn get_passantable(&self) -> u8 {
        self.passantable
    }

    #[allow(dead_code)]
    pub fn get_white_material(&self) -> f32 {
        self.white_material
    }

    #[allow(dead_code)]
    pub fn get_black_material(&self) -> f32 {
        self.black_material
    }

    #[allow(dead_code)]
    pub fn get_fruit_phase(&self) -> f32 {
        self.fruit_phase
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

    #[allow(dead_code)]
    pub fn get_zobrist(&self) -> u64 {
        self.zobrist_key
    }

    pub fn apply_move(&self, mv: &Move) -> Self {
        let mut next_board = self.clone();
        let mut moved_attack_blocker_board: BitBoard = BitBoard::new(0);
        let mut bitboards_to_update = [false; 32];
        let zobrist_hasher = ZobristHasher::get_hasher();

        // Handle deletion of taken piece
        let taking_piece_index = if !mv.is_passante {next_board.get_piece_index_by_loc(mv.to_loc_index)} else
            {next_board.get_piece_index_by_loc(if self.player_turn == PieceColor::White {mv.to_loc_index - 8}
                else {mv.to_loc_index + 8})};
        if taking_piece_index != 33 {
            let taking_loc = next_board.piece_loc[taking_piece_index as usize];
            let taking_piece = next_board.get_piece_at_index(taking_loc);

            // Assert not self-capture
            assert_ne!(taking_piece.get_color(), next_board.get_player_turn());

            if mv.is_passante {
                moved_attack_blocker_board = moved_attack_blocker_board | BitBoard::new(0b1 << taking_loc);
                next_board.board[taking_loc as usize] = Piece::get_none();
            }
            next_board.zobrist_key ^= ZobristHasher::get_piece_key(zobrist_hasher, taking_loc, taking_piece);
            if taking_piece.get_color() == PieceColor::White {
                next_board.white_material -= taking_piece.get_piece_val()
            } else {
                next_board.black_material -= taking_piece.get_piece_val()
            }
            next_board.fruit_phase += Piece::get_piece_phase_val(taking_piece.get_piece_type());
            next_board.piece_loc[taking_piece_index as usize] = 64;
            // Okay to null out attacker board early. Won't be re-generated by moving blockers
            next_board.attacking_bitboards[taking_piece_index as usize] = BitBoard::new(0);
        }

        // Handle moving of moving piece
        let from_loc = next_board.piece_loc[mv.moving_piece_index as usize];
        let moved_piece = next_board.board[from_loc as usize];

        assert_ne!(moved_piece.get_piece_type(), PieceType::None);
        assert_eq!(moved_piece.get_color(), next_board.get_player_turn());

        next_board.board[mv.to_loc_index as usize] = moved_piece;
        next_board.board[from_loc as usize] = Piece::get_none();
        next_board.zobrist_key ^= ZobristHasher::get_piece_key(zobrist_hasher, from_loc, moved_piece);
        next_board.zobrist_key ^= ZobristHasher::get_piece_key(zobrist_hasher, mv.to_loc_index, moved_piece);
        bitboards_to_update[mv.moving_piece_index as usize] = true;
        moved_attack_blocker_board = moved_attack_blocker_board | BitBoard::new(0b1 << from_loc);
        if taking_piece_index == 33 || mv.is_passante {
            moved_attack_blocker_board = moved_attack_blocker_board | BitBoard::new(0b1 << mv.to_loc_index);
        }
        next_board.piece_loc[mv.moving_piece_index as usize] = mv.to_loc_index;

        // Handle promotion of moving piece
        if mv.promote_to != PieceType::None {
            let new_piece = moved_piece.set_piece_type(mv.promote_to);
            next_board.board[mv.to_loc_index as usize] = new_piece;
            next_board.zobrist_key ^= ZobristHasher::get_piece_key(zobrist_hasher, mv.to_loc_index, moved_piece);
            next_board.zobrist_key ^= ZobristHasher::get_piece_key(zobrist_hasher, mv.to_loc_index, new_piece);
            let value_change = new_piece.get_piece_val() - moved_piece.get_piece_val();
            if moved_piece.get_color() == PieceColor::White {
                next_board.white_material += value_change;
            } else {
                next_board.black_material += value_change
            }
            next_board.fruit_phase += Piece::get_piece_phase_val(moved_piece.get_piece_type());
            next_board.fruit_phase -= Piece::get_piece_phase_val(mv.promote_to);
        }

        // Handle movement of rook if castling
        if mv.is_left_castle {
            let castle_from_loc = mv.to_loc_index - 2;
            let castle_to_loc = mv.to_loc_index + 1;
            let castle_ind = next_board.get_piece_index_by_loc(castle_from_loc);
            let rook = next_board.board[castle_from_loc as usize];

            next_board.zobrist_key ^= ZobristHasher::get_piece_key(zobrist_hasher, castle_from_loc, rook);
            next_board.zobrist_key ^= ZobristHasher::get_piece_key(zobrist_hasher, castle_to_loc, rook);
            next_board.board[castle_to_loc as usize] = rook;
            next_board.board[castle_from_loc as usize] = Piece::get_none();
            next_board.piece_loc[castle_ind as usize] = castle_to_loc;

            // Only horizontal rays are changed. Taken care of by primary move blocker update. No need to add castle blocker update
            bitboards_to_update[castle_ind as usize] = true;
        } else if mv.is_right_castle {
            let castle_from_loc = mv.to_loc_index + 1;
            let castle_to_loc = mv.to_loc_index - 1;
            let castle_ind = next_board.get_piece_index_by_loc(castle_from_loc);
            let rook = next_board.board[castle_from_loc as usize];

            next_board.zobrist_key ^= ZobristHasher::get_piece_key(zobrist_hasher, castle_from_loc, rook);
            next_board.zobrist_key ^= ZobristHasher::get_piece_key(zobrist_hasher, castle_to_loc, rook);
            next_board.board[castle_to_loc as usize] = rook;
            next_board.board[castle_from_loc as usize] = Piece::get_none();
            next_board.piece_loc[castle_ind as usize] = castle_to_loc;

            bitboards_to_update[castle_ind as usize] = true;
        }

        // Collect attack bitboards that need updating
        for i in 0..32 {
            if (next_board.attacking_bitboards[i] & moved_attack_blocker_board).board != 0 {
                bitboards_to_update[i as usize] = true;
            }
        }
        // Update attack bitboards
        for i in 0..32 {
            if !bitboards_to_update[i] {
                continue;
            }
            let p_loc = next_board.piece_loc[i as usize];
            let p = next_board.board[p_loc as usize];
            next_board.attacking_bitboards[i as usize] = Rules::generate_attack_bitboard(&next_board, p, p_loc);
        }

        // Handle castling rights update. Could be more efficient...
        next_board.zobrist_key ^= ZobristHasher::get_castle_rights_key(zobrist_hasher, next_board.castle_rights);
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
        next_board.zobrist_key ^= ZobristHasher::get_castle_rights_key(zobrist_hasher, next_board.castle_rights);

        // Handle passante rights
        next_board.zobrist_key ^= ZobristHasher::get_passantable_key(zobrist_hasher, next_board.passantable);
        next_board.passantable = 64;
        if next_board.board[mv.to_loc_index as usize].get_piece_type() == PieceType::Pawn {
            if (from_loc as i8 - mv.to_loc_index as i8).abs() == 16 {
                next_board.passantable = (from_loc + mv.to_loc_index) / 2;
            }
        }
        next_board.zobrist_key ^= ZobristHasher::get_passantable_key(zobrist_hasher, next_board.passantable);

        // Update move clocks
        if !(next_board.board[mv.to_loc_index as usize].get_piece_type() == PieceType::Pawn || taking_piece_index != 33) {
            next_board.halfmove_clock += 1;
        } else {
            next_board.halfmove_clock = 0;
        }
        if next_board.player_turn == PieceColor::Black {
            next_board.fullmove_clock += 1;
        }

        // Update turn
        next_board.player_turn = !self.player_turn;
        next_board.zobrist_key ^= ZobristHasher::get_black_turn_key(zobrist_hasher);

        next_board
    }
}

impl Clone for Board {
    fn clone(&self) -> Self {
        Self { 
            board: self.board.clone(),
            attacking_bitboards: self.attacking_bitboards.clone(),
            white_material: self.white_material,
            black_material: self.black_material,
            fruit_phase: self.fruit_phase,
            piece_loc: self.piece_loc.clone(),
            passantable: self.passantable,
            castle_rights: self.castle_rights,
            halfmove_clock: self.halfmove_clock,
            fullmove_clock: self.fullmove_clock,
            player_turn: self.player_turn,
            zobrist_key: self.zobrist_key,
        }
    }
}

#[cfg(test)]
mod board_test {
    use crate::{engine::{board_serdes::BoardSerDes, board::Board, chess_move::Move, transposition::ZobristHasher}, ai::eval::eval_board};

    #[test]
    fn zobrist_turn_test() {
        let b = Board::starting_pos();

        let black_turn = Board::from_fen("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR b KQkq - 0 1".to_string());

        assert_ne!(black_turn.zobrist_key, b.zobrist_key);
        assert_eq!(black_turn.zobrist_key ^ ZobristHasher::get_black_turn_key(ZobristHasher::get_hasher()), b.zobrist_key);
    }

    #[test]
    fn basic_zobrist_update_test() {
        let b = Board::starting_pos();
        
        let mv1 = Move::from_uci("a2a4".to_string(), &b);
        let mut path_1 = b.apply_move(&mv1);
        let mv2 = Move::from_uci("e7e5".to_string(), &path_1);
        path_1 = path_1.apply_move(&mv2);
        let mv3 = Move::from_uci("f2f4".to_string(), &path_1);
        path_1 = path_1.apply_move(&mv3);
        let mv4 = Move::from_uci("e5f4".to_string(), &path_1);
        path_1 = path_1.apply_move(&mv4);

        // Check that zobrist key is updated
        assert_ne!(path_1.zobrist_key, b.zobrist_key);

        let mv1 = Move::from_uci("f2f4".to_string(), &b);
        let mut path_2 = b.apply_move(&mv1);
        let mv2 = Move::from_uci("e7e5".to_string(), &path_2);
        path_2 = path_2.apply_move(&mv2);
        let mv3 = Move::from_uci("a2a4".to_string(), &path_2);
        path_2 = path_2.apply_move(&mv3);
        let mv4 = Move::from_uci("e5f4".to_string(), &path_2);
        path_2 = path_2.apply_move(&mv4);

        // Test that different move orders produce the same key
        assert_eq!(path_1.zobrist_key, path_2.zobrist_key);

        // Calculate key from scratch and compare
        let path_fen = path_2.to_fen();
        let fen_board = Board::from_fen(path_fen);
        assert_eq!(path_2.zobrist_key, fen_board.zobrist_key);
    }

    #[test]
    fn castling_passante_zobrist_test() {
        // Do en passante, then make one available
        let fen = "r4rk1/1pp1qppp/p1np1n2/2b3B1/2B1Ppb1/P1N2N2/1PP1QPPP/R4RK1 b - e3 0 10".to_string();
        let mut b = Board::from_fen(fen.clone());
        b = b.apply_move(&Move::from_uci("f4e3".to_string(), &b));
        b = b.apply_move(&Move::from_uci("h2h4".to_string(), &b));
        // Move counts should not matter
        let moved_fen = "r4rk1/1pp1qppp/p1np1n2/2b12B1/2B12bP/P1N1pN2/1PP1QPP1/R4RK1 b - h3 0 10".to_string();
        let moved = Board::from_fen(moved_fen);
        assert_eq!(b.zobrist_key, moved.zobrist_key);

        let fen = "r3k2r/8/8/8/8/8/8/R3K2R w KQkq -".to_string();
        let mut b = Board::from_fen(fen.clone());
        b = b.apply_move(&Move::from_uci("e1g1".to_string(), &b));
        b = b.apply_move(&Move::from_uci("a8a7".to_string(), &b));
        let moved_fen = "4k2r/r7/8/8/8/8/8/R4RK1 w k -".to_string();
        let moved = Board::from_fen(moved_fen);
        assert_eq!(b.zobrist_key, moved.zobrist_key);
    }

    #[test]
    fn material_test() {
        let mut b = Board::starting_pos();
        let moves = vec!["g2g3","e7e5","g1f3","b8c6","f1h3","e5e4","f3g5","d8g5"];
        for mv in &moves {
            b = b.apply_move(&Move::from_uci(mv.to_string(), &b));
            println!("Board eval: {}", eval_board(&b));
        }
        println!("White mat: {}", b.get_white_material());
        println!("Black mat: {}", b.get_black_material());
    }
}
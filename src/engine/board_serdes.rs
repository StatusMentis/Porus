
use crate::engine::{board::Board, piece::{Piece, PieceType, PieceColor}};



pub trait BoardSerDes {
    fn starting_pos() -> Board;

    fn from_fen(fen_state: String) -> Board;
    fn to_fen(&self) -> String;
}

impl BoardSerDes for Board {
    fn starting_pos() -> Board {
        Board::from_fen("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1".to_string())
    }

    fn from_fen(fen_state: String) -> Board {
        let mut cur_pos: u8 = 56;
        let mut board: [Piece; 64] = [Piece::get_none(); 64];
        let mut piece_loc: [u8; 32] = [64; 32];

        let mut white_pawn_counter = 0;
        let mut black_pawn_counter = 0;

        let split_fen: Vec<&str> = fen_state.split_whitespace().collect();

        for chr in split_fen[0].chars() {
            if chr.is_ascii_digit() {
                let skip: u8 = chr.to_digit(10).unwrap() as u8;
                cur_pos += skip;
                continue;
            }

            if chr.eq_ignore_ascii_case(&'/') {
                cur_pos -= 16;
                continue;
            }

            match chr {
                'K' => {
                    board[cur_pos as usize] = Piece::get_none().set_piece_type(PieceType::King).set_color(PieceColor::White);
                    piece_loc[0] = cur_pos;
                },
                'k' => {
                    board[cur_pos as usize] = Piece::get_none().set_piece_type(PieceType::King).set_color(PieceColor::Black);
                    piece_loc[16] = cur_pos;
                },
                'Q' => {
                    board[cur_pos as usize] = Piece::get_none().set_piece_type(PieceType::Queen).set_color(PieceColor::White);
                    if piece_loc[1] == 64 {
                        piece_loc[1] = cur_pos;
                    } else {
                        piece_loc[1 + 1 + 2 + 2 + 2 + white_pawn_counter] = cur_pos;
                        white_pawn_counter += 1;
                    }
                },
                'q' => {
                    board[cur_pos as usize] = Piece::get_none().set_piece_type(PieceType::Queen).set_color(PieceColor::Black);
                    if piece_loc[16 + 1] == 64 {
                        piece_loc[16 + 1] = cur_pos;
                    } else {
                        piece_loc[16 + 1 + 1 + 2 + 2 + 2 + black_pawn_counter] = cur_pos;
                        black_pawn_counter += 1;
                    }
                },
                'B' => {
                    board[cur_pos as usize] = Piece::get_none().set_piece_type(PieceType::Bishop).set_color(PieceColor::White);
                    if piece_loc[1 + 1] == 64 {
                        piece_loc[1 + 1] = cur_pos;
                    } else if piece_loc[1 + 1 + 1] == 64 {
                        piece_loc[1 + 1 + 1] = cur_pos;
                    } else {
                        piece_loc[1 + 1 + 2 + 2 + 2 + white_pawn_counter] = cur_pos;
                        white_pawn_counter += 1;
                    }
                },
                'b' => {
                    board[cur_pos as usize] = Piece::get_none().set_piece_type(PieceType::Bishop).set_color(PieceColor::Black);
                    if piece_loc[16 + 1 + 1] == 64 {
                        piece_loc[16 + 1 + 1] = cur_pos;
                    } else if piece_loc[16 + 1 + 1 + 1] == 64 {
                        piece_loc[16 + 1 + 1 + 1] = cur_pos;
                    } else {
                        piece_loc[16 + 1 + 1 + 2 + 2 + 2 + black_pawn_counter] = cur_pos;
                        black_pawn_counter += 1;
                    }
                },
                'R' => {
                    board[cur_pos as usize] = Piece::get_none().set_piece_type(PieceType::Rook).set_color(PieceColor::White);
                    if piece_loc[1 + 1 + 2] == 64 {
                        piece_loc[1 + 1 + 2] = cur_pos;
                    } else if piece_loc[1 + 1 + 2 + 1] == 64 {
                        piece_loc[1 + 1 + 2 + 1] = cur_pos;
                    } else {
                        piece_loc[1 + 1 + 2 + 2 + 2 + white_pawn_counter] = cur_pos;
                        white_pawn_counter += 1;
                    }
                },
                'r' => {
                    board[cur_pos as usize] = Piece::get_none().set_piece_type(PieceType::Rook).set_color(PieceColor::Black);
                    if piece_loc[16 + 1 + 1 + 2] == 64 {
                        piece_loc[16 + 1 + 1 + 2] = cur_pos;
                    } else if piece_loc[16 + 1 + 1 + 2 + 1] == 64 {
                        piece_loc[16 + 1 + 1 + 2 + 1] = cur_pos;
                    } else {
                        piece_loc[16 + 1 + 1 + 2 + 2 + 2 + black_pawn_counter] = cur_pos;
                        black_pawn_counter += 1;
                    }
                },
                'N' => {
                    board[cur_pos as usize] = Piece::get_none().set_piece_type(PieceType::Knight).set_color(PieceColor::White);
                    if piece_loc[1 + 1 + 2 + 2] == 64 {
                        piece_loc[1 + 1 + 2 + 2] = cur_pos;
                    } else if piece_loc[1 + 1 + 2 + 2 + 1] == 64 {
                        piece_loc[1 + 1 + 2 + 2 + 1] = cur_pos;
                    } else {
                        piece_loc[1 + 1 + 2 + 2 + 2 + white_pawn_counter] = cur_pos;
                        white_pawn_counter += 1;
                    }
                },
                'n' => {
                    board[cur_pos as usize] = Piece::get_none().set_piece_type(PieceType::Knight).set_color(PieceColor::Black);
                    if piece_loc[16 + 1 + 1 + 2 + 2] == 64 {
                        piece_loc[16 + 1 + 1 + 2 + 2] = cur_pos;
                    } else if piece_loc[16 + 1 + 1 + 2 + 2 + 1] == 64 {
                        piece_loc[16 + 1 + 1 + 2 + 2 + 1] = cur_pos;
                    } else {
                        piece_loc[16 + 1 + 1 + 2 + 2 + 2 + black_pawn_counter] = cur_pos;
                        black_pawn_counter += 1;
                    }
                },
                'P' => {
                    board[cur_pos as usize] = Piece::get_none().set_piece_type(PieceType::Pawn).set_color(PieceColor::White);
                    piece_loc[1 + 1 + 2 + 2 + 2 + white_pawn_counter] = cur_pos;
                    white_pawn_counter += 1;
                },
                'p' => {
                    board[cur_pos as usize] = Piece::get_none().set_piece_type(PieceType::Pawn).set_color(PieceColor::Black);
                    piece_loc[16 + 1 + 1 + 2 + 2 + 2 + black_pawn_counter] = cur_pos;
                    black_pawn_counter += 1;
                }
                _ => {
                    panic!("{}", format!("Encountered unexpected character in FEN board string: {}", chr));
                }
            }
            cur_pos += 1;
        }

        let white_turn: PieceColor = if split_fen[1].eq_ignore_ascii_case("w")
            {PieceColor::White} else {PieceColor::Black};

        let mut castle_rights: u8 = 0;
        if split_fen[2].contains("K") {
            castle_rights |= 0b00000001;
        }
        if split_fen[2].contains("Q") {
            castle_rights |= 0b00000010;
        }
        if split_fen[2].contains("k") {
            castle_rights |= 0b00000100;
        }
        if split_fen[2].contains("q") {
            castle_rights |= 0b00001000;
        }


        let passantable = if split_fen[3].len() == 1 {64} else {
            Board::rank_file_to_loc(split_fen[3].to_string())};

        let halfmove_clock;
        if split_fen.len() < 5 {
            halfmove_clock = 0;
        } else {
            halfmove_clock = split_fen[4].parse::<u8>().unwrap();
        }

        let fullmove_clock;
        if split_fen.len() < 6 {
            fullmove_clock = 0;
        } else {
            fullmove_clock = split_fen[5].parse::<u16>().unwrap();
        }

        Board::new(board, piece_loc, passantable, castle_rights, halfmove_clock, fullmove_clock, white_turn)
    }

    fn to_fen(&self) -> String {
        let mut fen = "".to_string();
        for y in (0..8).rev() {
            let mut none_count: u32 = 0;
            for x in 0..8 {
                if self.get_piece_at(x, y).is_none() {
                    none_count += 1;
                    continue;
                }
                if none_count > 0 {
                    fen += &none_count.to_string();
                    none_count = 0;
                }
                match self.get_piece_at(x, y).get_piece_type() {
                    PieceType::King => {
                        if self.get_piece_at(x, y).get_color() == PieceColor::White {
                            fen.push('K')
                        } else {
                            fen.push('k')
                        }
                    },
                    PieceType::Queen => {
                        if self.get_piece_at(x, y).get_color() == PieceColor::White {
                            fen.push('Q')
                        } else {
                            fen.push('q')
                        }
                    },
                    PieceType::Bishop => {
                        if self.get_piece_at(x, y).get_color() == PieceColor::White {
                            fen.push('B')
                        } else {
                            fen.push('b')
                        }
                    },
                    PieceType::Rook => {
                        if self.get_piece_at(x, y).get_color() == PieceColor::White {
                            fen.push('R')
                        } else {
                            fen.push('r')
                        }
                    },
                    PieceType::Knight => {
                        if self.get_piece_at(x, y).get_color() == PieceColor::White {
                            fen.push('N')
                        } else {
                            fen.push('n')
                        }
                    },
                    PieceType::Pawn => {
                        if self.get_piece_at(x, y).get_color() == PieceColor::White {
                            fen.push('P')
                        } else {
                            fen.push('p')
                        }
                    },
                    _ => {

                    }
                }
            }
            if none_count > 0 {
                fen += &none_count.to_string();
            }
            if y != 0 {
                fen.push('/');
            }
        }
        fen.push(' ');

        if self.get_player_turn() == PieceColor::White {
            fen += "w ";
        } else {
            fen += "b ";
        }

        let mut some_castle_right = false;
        if self.get_player_turn() == PieceColor::White {
            if self.get_right_castle_rights() {
                fen.push('K');
                some_castle_right = true;
            }
            if self.get_left_castle_rights() {
                fen.push('Q');
                some_castle_right = true;
            }  
            if self.get_op_right_castle_rights() {
                fen.push('k');
                some_castle_right = true;
            }
            if self.get_op_left_castle_rights() {
                fen.push('q');
                some_castle_right = true;
            }  
        } else {
            if self.get_op_right_castle_rights() {
                fen.push('K');
                some_castle_right = true;
            }
            if self.get_op_left_castle_rights() {
                fen.push('Q');
                some_castle_right = true;
            }  
            if self.get_right_castle_rights() {
                fen.push('k');
                some_castle_right = true;
            }
            if self.get_left_castle_rights() {
                fen.push('q');
                some_castle_right = true;
            }
        }
        if !some_castle_right {
            fen.push('-');
        }

        fen.push(' ');

        if self.get_passantable() == 64 {
            fen.push('-');
        } else {
            fen += Board::loc_to_rank_file(self.get_passantable()).as_str();
        }

        fen.push(' ');

        fen += &self.get_halfmove_clock().to_string();

        fen.push(' ');

        fen += &self.get_fullmove_clock().to_string();

        fen
    }
}

#[cfg(test)]
mod board_serdes_test {
    use crate::engine::{board::Board, board_serdes::BoardSerDes, piece::{PieceColor, PieceType}};

    #[test]
    fn from_fen_test() {
        let perft_6_fen = "r4rk1/1pp1qppp/p1np1n2/2b1p1B1/2B1P1b1/P1NP1N2/1PP1QPPP/R4RK1 w - e3 0 10".to_string();
        let b = Board::from_fen(perft_6_fen);

        assert_eq!(b.get_piece_at_index(11).get_piece_type(), PieceType::None);
        assert_eq!(b.get_piece_at_index(62).get_piece_type(), PieceType::King);
        assert_eq!(b.get_piece_at_index(18).get_piece_type(), PieceType::Knight);
        assert_eq!(b.get_piece_at_index(34).get_piece_type(), PieceType::Bishop);
        assert_eq!(b.get_piece_at_index(34).get_color(), PieceColor::Black);
        assert_eq!(b.get_piece_at_index(0).get_color(), PieceColor::White);

        assert_eq!(b.get_player_turn(), PieceColor::White);

        assert!(!b.get_left_castle_rights());
        assert!(!b.get_right_castle_rights());

        assert_eq!(b.get_halfmove_clock(), 0);
        assert_eq!(b.get_fullmove_clock(), 10);

        assert_eq!(b.get_passantable(), 20);

        let queen_me_fen = "r2qk2r/qqq1qqqq/3r4/8/8/3R4/QQQ1QQQQ/R2QK2R b KQkq - 20 30".to_string();
        let b = Board::from_fen(queen_me_fen);

        assert_eq!(b.get_piece_at_index(11).get_piece_type(), PieceType::None);
        assert_eq!(b.get_piece_at_index(19).get_piece_type(), PieceType::Rook);
        assert_eq!(b.get_piece_at_index(14).get_piece_type(), PieceType::Queen);
        assert_eq!(b.get_piece_at_index(0).get_piece_type(), PieceType::Rook);
        assert_eq!(b.get_piece_at_index(3).get_piece_type(), PieceType::Queen);
        assert_eq!(b.get_piece_at_index(3).get_color(), PieceColor::White);
        assert_eq!(b.get_piece_at_index(49).get_piece_type(), PieceType::Queen);
        assert_eq!(b.get_piece_at_index(49).get_color(), PieceColor::Black);

        assert_eq!(b.get_piece_loc_by_index(8), 9);
        assert_eq!(b.get_piece_loc_by_index(15), 7);
        assert_eq!(b.get_piece_loc_by_index(14), 3);
        assert_eq!(b.get_piece_loc_by_index(12), 14);
        assert_eq!(b.get_piece_loc_by_index(25), 49);

        assert_eq!(b.get_player_turn(), PieceColor::Black);

        assert!(b.get_left_castle_rights());
        assert!(b.get_right_castle_rights());

        assert_eq!(b.get_halfmove_clock(), 20);
        assert_eq!(b.get_fullmove_clock(), 30);

        assert_eq!(b.get_passantable(), 64);
    }

    #[test]
    fn to_fen_test() {
        let perft_6_fen = "r4rk1/1pp1qppp/p1np1n2/2b1p1B1/2B1P1b1/P1NP1N2/1PP1QPPP/R4RK1 w - e3 0 10".to_string();
        let b = Board::from_fen(perft_6_fen.clone());
        assert_eq!(b.to_fen(), perft_6_fen);

        let queen_me_fen = "r2qk2r/qqq1qqqq/3r4/8/8/3R4/QQQ1QQQQ/R2QK2R b KQkq - 20 30".to_string();
        let b = Board::from_fen(queen_me_fen.clone());
        assert_eq!(b.to_fen(), queen_me_fen)
    }
}
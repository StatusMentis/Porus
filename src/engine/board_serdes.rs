
use crate::engine::{board::Board, piece::{Piece, PieceType, PieceColor}};



pub trait BoardSerDes {
    fn starting_pos() -> Board;

    fn from_fen(fen_state: String) -> Board;
    fn to_fen(&self) -> String;

    fn to_zobrist(&self) -> u64;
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
            fen.push('/');
        }
        fen.push(' ');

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
            fen += &self.get_passantable().to_string();
        }

        fen.push(' ');

        fen += &self.get_halfmove_clock().to_string();

        fen.push(' ');

        fen += &self.get_fullmove_clock().to_string();

        fen
    }

    fn to_zobrist(&self) -> u64 {
        todo!()
    }
}
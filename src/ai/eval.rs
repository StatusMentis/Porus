use crate::engine::{board::Board, piece::PieceColor};





static WHITE_KING_EARLY: &'static [i32] = &[ 20, 30, 10,  0,  0, 10, 30, 20,
                                             20, 20,  0,  0,  0,  0, 20, 20,
                                            -10,-20,-20,-20,-20,-20,-20,-10,
                                            -20,-30,-30,-40,-40,-30,-30,-20,
                                            -30,-40,-40,-50,-50,-40,-40,-30,
                                            -30,-40,-40,-50,-50,-40,-40,-30,
                                            -30,-40,-40,-50,-50,-40,-40,-30,
                                            -30,-40,-40,-50,-50,-40,-40,-30, ];
static WHITE_KING_LATE: &'static [i32] = &[ -50,-30,-30,-30,-30,-30,-30,-50,
                                            -30,-30,  0,  0,  0,  0,-30,-30,
                                            -30,-10, 20, 30, 30, 20,-10,-30,
                                            -30,-10, 30, 40, 40, 30,-10,-30,
                                            -30,-10, 30, 40, 40, 30,-10,-30,
                                            -30,-10, 20, 30, 30, 20,-10,-30,
                                            -30,-20,-10,  0,  0,-10,-20,-30,
                                            -50,-40,-30,-20,-20,-30,-40,-50, ];
static BLACK_KING_EARLY: &'static [i32] = &[-30,-40,-40,-50,-50,-40,-40,-30,
                                            -30,-40,-40,-50,-50,-40,-40,-30,
                                            -30,-40,-40,-50,-50,-40,-40,-30,
                                            -30,-40,-40,-50,-50,-40,-40,-30,
                                            -20,-30,-30,-40,-40,-30,-30,-20,
                                            -10,-20,-20,-20,-20,-20,-20,-10,
                                             20, 20,  0,  0,  0,  0, 20, 20,
                                             20, 30, 10,  0,  0, 10, 30, 20, ];
static BLACK_KING_LATE: &'static [i32] = &[ -50,-40,-30,-20,-20,-30,-40,-50,
                                            -30,-20,-10,  0,  0,-10,-20,-30,
                                            -30,-10, 20, 30, 30, 20,-10,-30,
                                            -30,-10, 30, 40, 40, 30,-10,-30,
                                            -30,-10, 30, 40, 40, 30,-10,-30,
                                            -30,-10, 20, 30, 30, 20,-10,-30,
                                            -30,-30,  0,  0,  0,  0,-30,-30,
                                            -50,-30,-30,-30,-30,-30,-30,-50, ];

#[allow(dead_code)]
pub fn simple_mat_eval(board: &Board) -> f32 {
    // Material eval
    let white_mat_eval = (board.get_white_material() - board.get_black_material()) / 103.0;

    if board.get_player_turn() != PieceColor::White {-1.0 * white_mat_eval} else {white_mat_eval}
}

#[allow(dead_code)]
pub fn eval_board(board: &Board) -> f32 {
    // Material eval
    let white_mat_eval = (board.get_white_material() - board.get_black_material()) / 103.0;

    // Control and development eval
    let white_control = board.get_player_attack_map(PieceColor::White).count_ones() as f32 / 64.0;
    let black_control = -1.0 * board.get_player_attack_map(PieceColor::Black).count_ones() as f32 / 64.0;

    // King position eval
    let white_king_loc = board.get_piece_loc_by_index(0);
    let black_king_loc = board.get_piece_loc_by_index(16);

    let white_king_eval;
    let black_king_eval;
    
    let endgame = board.get_white_material() < 19.0 && board.get_black_material() < 19.0;
    if endgame {
        white_king_eval = WHITE_KING_LATE[white_king_loc as usize] as f32 / 50.0;
        black_king_eval = -1.0 * BLACK_KING_LATE[black_king_loc as usize] as f32 / 50.0;
    } else {
        white_king_eval = WHITE_KING_EARLY[white_king_loc as usize] as f32 / 50.0;
        black_king_eval = -1.0 * BLACK_KING_EARLY[black_king_loc as usize] as f32 / 50.0;
    }

    // Assemble linear combination for player
    let white_eval =    0.93  * white_mat_eval +
                        0.015 * black_king_eval +   0.015 * white_king_eval +
                        0.02  * black_control +     0.02  * white_control;

    if board.get_player_turn() != PieceColor::White {-1.0 * white_eval} else {white_eval}
}

#[cfg(test)]
mod eval_test {
    use crate::{engine::{board::Board, board_serdes::BoardSerDes}, ai::eval::eval_board};

    #[test]
    fn eval_sign_test() {
        let b = Board::from_fen("rnb3k1/1ppp2p1/4p2p/3n4/6P1/P1Prq1NQ/2P4P/RNK4R w - - 38 41".to_string());
        println!("{}", eval_board(&b));

        let b_reset_halfmove = Board::from_fen("rnb3k1/1ppp2p1/1q2p2p/3n4/6P1/P1r3NQ/2P4P/RNK4R w - - 0 41".to_string());
        println!("{}", eval_board(&b_reset_halfmove));
    }
}
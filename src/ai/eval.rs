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
pub fn eval_board(board: &Board) -> f32 {
    let white_mat_eval = (board.get_white_material() - board.get_black_material()) / 103.0;

    let white_king_loc = board.get_piece_loc_by_index(0);
    let black_king_loc = board.get_piece_loc_by_index(16);

    let white_king_eval;
    let black_king_eval;
    
    let endgame = board.get_white_material() < 18.0 && board.get_black_material() < 18.0;
    if endgame {
        white_king_eval = WHITE_KING_LATE[white_king_loc as usize] as f32 / 50.0;
        black_king_eval = -1.0 * BLACK_KING_LATE[black_king_loc as usize] as f32 / 50.0;
    } else {
        white_king_eval = WHITE_KING_EARLY[white_king_loc as usize] as f32 / 50.0;
        black_king_eval = -1.0 * BLACK_KING_EARLY[black_king_loc as usize] as f32 / 50.0;
    }

    let white_eval = 0.96 * white_mat_eval + 0.02 * black_king_eval + 0.02 * white_king_eval;

    if board.get_player_turn() != PieceColor::White {-1.0 * white_eval} else {white_eval}
}
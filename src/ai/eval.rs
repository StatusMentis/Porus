use crate::engine::{board::Board, piece::PieceColor, bitboard::BitBoard};


const NONE_EARLY: [i32; 64] = [0; 64];

const NONE_LATE: [i32; 64] = [0; 64];

const PAWN_EARLY: [i32; 64] = [
    0,   0,   0,   0,   0,   0,  0,   0,
    98, 134,  61,  95,  68, 126, 34, -11,
    -6,   7,  26,  31,  65,  56, 25, -20,
    -14,  13,   6,  21,  23,  12, 17, -23,
    -27,  -2,  -5,  12,  17,   6, 10, -25,
    -26,  -4,  -4, -10,   3,   3, 33, -12,
    -35,  -1, -20, -23, -15,  24, 38, -22,
    0,   0,   0,   0,   0,   0,  0,   0,];

const PAWN_LATE: [i32; 64] = [
    0,   0,   0,   0,   0,   0,   0,   0,
    178, 173, 158, 134, 147, 132, 165, 187,
    94, 100,  85,  67,  56,  53,  82,  84,
    32,  24,  13,   5,  -2,   4,  17,  17,
    13,   9,  -3,  -7,  -7,  -8,   3,  -1,
    4,   7,  -6,   1,   0,  -5,  -1,  -8,
    13,   8,   8,  10,  13,   0,   2,  -7,
    0,   0,   0,   0,   0,   0,   0,   0,];

const KNIGHT_EARLY: [i32; 64] = [
    -167, -89, -34, -49,  61, -97, -15, -107,
    -73, -41,  72,  36,  23,  62,   7,  -17,
    -47,  60,  37,  65,  84, 129,  73,   44,
    -9,  17,  19,  53,  37,  69,  18,   22,
    -13,   4,  16,  13,  28,  19,  21,   -8,
    -23,  -9,  12,  10,  19,  17,  25,  -16,
    -29, -53, -12,  -3,  -1,  18, -14,  -19,
    -105, -21, -58, -33, -17, -28, -19,  -23,];

const KNIGHT_LATE: [i32; 64] = [
    -58, -38, -13, -28, -31, -27, -63, -99,
    -25,  -8, -25,  -2,  -9, -25, -24, -52,
    -24, -20,  10,   9,  -1,  -9, -19, -41,
    -17,   3,  22,  22,  22,  11,   8, -18,
    -18,  -6,  16,  25,  16,  17,   4, -18,
    -23,  -3,  -1,  15,  10,  -3, -20, -22,
    -42, -20, -10,  -5,  -2, -20, -23, -44,
    -29, -51, -23, -15, -22, -18, -50, -64,];

const BISHOP_EARLY: [i32; 64] = [
    -29,   4, -82, -37, -25, -42,   7,  -8,
    -26,  16, -18, -13,  30,  59,  18, -47,
    -16,  37,  43,  40,  35,  50,  37,  -2,
    -4,   5,  19,  50,  37,  37,   7,  -2,
    -6,  13,  13,  26,  34,  12,  10,   4,
    0,  15,  15,  15,  14,  27,  18,  10,
    4,  15,  16,   0,   7,  21,  33,   1,
    -33,  -3, -14, -21, -13, -12, -39, -21,];

const BISHOP_LATE: [i32; 64] = [
    -14, -21, -11,  -8, -7,  -9, -17, -24,
    -8,  -4,   7, -12, -3, -13,  -4, -14,
    2,  -8,   0,  -1, -2,   6,   0,   4,
    -3,   9,  12,   9, 14,  10,   3,   2,
    -6,   3,  13,  19,  7,  10,  -3,  -9,
    -12,  -3,   8,  10, 13,   3,  -7, -15,
    -14, -18,  -7,  -1,  4,  -9, -15, -27,
    -23,  -9, -23,  -5, -9, -16,  -5, -17,];

const ROOK_EARLY: [i32; 64] = [
    32,  42,  32,  51, 63,  9,  31,  43,
    27,  32,  58,  62, 80, 67,  26,  44,
    -5,  19,  26,  36, 17, 45,  61,  16,
    -24, -11,   7,  26, 24, 35,  -8, -20,
    -36, -26, -12,  -1,  9, -7,   6, -23,
    -45, -25, -16, -17,  3,  0,  -5, -33,
    -44, -16, -20,  -9, -1, 11,  -6, -71,
    -19, -13,   1,  17, 16,  7, -37, -26,];

const ROOK_LATE: [i32; 64] = [
    13, 10, 18, 15, 12,  12,   8,   5,
    11, 13, 13, 11, -3,   3,   8,   3,
    7,  7,  7,  5,  4,  -3,  -5,  -3,
    4,  3, 13,  1,  2,   1,  -1,   2,
    3,  5,  8,  4, -5,  -6,  -8, -11,
    -4,  0, -5, -1, -7, -12,  -8, -16,
    -6, -6,  0,  2, -9,  -9, -11,  -3,
    -9,  2,  3, -1, -5, -13,   4, -20,];

const QUEEN_EARLY: [i32; 64] = [
    -28,   0,  29,  12,  59,  44,  43,  45,
    -24, -39,  -5,   1, -16,  57,  28,  54,
    -13, -17,   7,   8,  29,  56,  47,  57,
    -27, -27, -16, -16,  -1,  17,  -2,   1,
    -9, -26,  -9, -10,  -2,  -4,   3,  -3,
    -14,   2, -11,  -2,  -5,   2,  14,   5,
    -35,  -8,  11,   2,   8,  15,  -3,   1,
    -1, -18,  -9,  10, -15, -25, -31, -50,];

const QUEEN_LATE: [i32; 64] = [
    -9,  22,  22,  27,  27,  19,  10,  20,
    -17,  20,  32,  41,  58,  25,  30,   0,
    -20,   6,   9,  49,  47,  35,  19,   9,
    3,  22,  24,  45,  57,  40,  57,  36,
    -18,  28,  19,  47,  31,  34,  39,  23,
    -16, -27,  15,   6,   9,  17,  10,   5,
    -22, -23, -30, -16, -16, -23, -36, -32,
    -33, -28, -22, -43,  -5, -32, -20, -41,];

const KING_EARLY: [i32; 64] = [
    -65,  23,  16, -15, -56, -34,   2,  13,
    29,  -1, -20,  -7,  -8,  -4, -38, -29,
    -9,  24,   2, -16, -20,   6,  22, -22,
    -17, -20, -12, -27, -30, -25, -14, -36,
    -49,  -1, -27, -39, -46, -44, -33, -51,
    -14, -14, -22, -46, -44, -30, -15, -27,
    1,   7,  -8, -64, -43, -16,   9,   8,
    -15,  36,  12, -54,   8, -28,  24,  14,];

const KING_LATE: [i32; 64] = [
    -74, -35, -18, -18, -11,  15,   4, -17,
    -12,  17,  14,  17,  17,  38,  23,  11,
    10,  17,  23,  15,  20,  45,  44,  13,
    -8,  22,  24,  27,  26,  33,  26,   3,
    -18,  -4,  21,  24,  27,  23,   9, -11,
    -19,  -3,  11,  21,  23,  16,   7,  -9,
    -27, -11,   4,  13,  14,   4,  -5, -17,
    -53, -34, -21, -11, -28, -14, -24, -43,];

const PST_EARLY: [[i32; 64]; 7] = [NONE_EARLY, KING_EARLY, QUEEN_EARLY, BISHOP_EARLY, ROOK_EARLY, KNIGHT_EARLY, PAWN_EARLY];
const PST_LATE: [[i32; 64]; 7] = [NONE_LATE, KING_LATE, QUEEN_LATE, BISHOP_LATE, ROOK_LATE, KNIGHT_LATE, PAWN_LATE];

const KING_ATTACK_WEIGHTS: [i32; 8] = [0, 10, 50, 75, 88, 94, 97, 99];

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
    let white_control = (board.get_player_attack_map(PieceColor::White).count_ones() as f32 -
                        board.get_player_attack_map(PieceColor::Black).count_ones() as f32) / 64.0;

    // Piece square table eval
    let mut white_black_pos_eval_early = [0.0, 0.0];
    let mut white_black_pos_eval_late = [0.0, 0.0];
    for i in 0..64 {
        let piece = board.get_piece_at_index(i);
        let piece_color = piece.get_color();
        let piece_type = piece.get_piece_type();
        let pos_ind = if piece_color == PieceColor::White {i ^ 56} else {i};
        white_black_pos_eval_early[piece_color as usize >> 3] += PST_EARLY[piece_type as usize][pos_ind as usize] as f32;
        white_black_pos_eval_late[piece_color as usize >> 3] += PST_LATE[piece_type as usize][pos_ind as usize] as f32;
    }
    let white_pos_eval_early = (white_black_pos_eval_early[0] - white_black_pos_eval_early[1]) / (100.0 * 103.0);
    let white_pos_eval_late = (white_black_pos_eval_late[0] - white_black_pos_eval_late[1]) / (100.0 * 103.0);

    let white_pos_eval = (white_pos_eval_late * board.get_fruit_phase().max(0.0) +
                    white_pos_eval_early * (24.0 - board.get_fruit_phase().max(0.0))) / 24.0;
    
    // King attack zone eval
    let white_zone = board.get_attack_map_by_index(0) | BitBoard::new(0b1 << board.get_piece_loc_by_index(0));
    let black_zone = board.get_attack_map_by_index(16) | BitBoard::new(0b1 << board.get_piece_loc_by_index(16));
    let white_zone_size = white_zone.board.count_ones();
    let black_zone_size = black_zone.board.count_ones();
    let mut white_weakness = 0.0;
    let mut white_num_attackers = 0;
    let mut black_weakness = 0.0;
    let mut black_num_attackers = 0;
    for i in 1..16 {
        let black_overlap_sqaures = board.get_attack_map_by_index(i) & black_zone;
        let white_overlap_squares = board.get_attack_map_by_index(i + 16) & white_zone;

        let black_attacker_loc = board.get_piece_loc_by_index(i);
        let white_attacker_loc = board.get_piece_loc_by_index(i + 16);

        let black_attacker_value = if black_attacker_loc == 64 {0.0} else {(board.get_piece_at_index(black_attacker_loc).get_piece_val() - 1.0).floor()};
        let white_attacker_value = if white_attacker_loc == 64 {0.0} else {(board.get_piece_at_index(white_attacker_loc).get_piece_val() - 1.0).floor()};
        let black_attacker_weakness = black_overlap_sqaures.board.count_ones() as f32 * black_attacker_value * 9.0 / black_zone_size as f32;
        let white_attacker_weakness = white_overlap_squares.board.count_ones() as f32 * white_attacker_value * 9.0 / white_zone_size as f32;
        if black_attacker_weakness > 0.0 {
            black_num_attackers += 1;
            black_weakness += black_attacker_weakness;
        }
        if white_attacker_weakness > 0.0 {
            white_num_attackers += 1;
            white_weakness += white_attacker_weakness;
        }
    }
    let white_king_attack_eval = black_weakness * KING_ATTACK_WEIGHTS[(black_num_attackers).min(7)] as f32 / 20000.0 -
                                white_weakness * KING_ATTACK_WEIGHTS[(white_num_attackers).min(7)] as f32 / 20000.0;
    //println!("{}", white_num_attackers);
    //println!("{}", white_king_attack_eval);

    // Assemble linear combination for player
    let white_eval =    0.55 * white_mat_eval +
                        0.41 * white_pos_eval +
                        0.02 * white_control +
                        0.02 * white_king_attack_eval;

    if board.get_player_turn() != PieceColor::White {-1.0 * white_eval} else {white_eval}
}

#[cfg(test)]
mod eval_test {
    use crate::{engine::{board::Board, board_serdes::BoardSerDes}, ai::eval::eval_board};

    #[test]
    fn eval_sign_test() {
        let b = Board::from_fen("r1b2rk1/1p1pnppp/n3p3/6N1/4P3/2BB4/P1P2PPP/R3K2R w KQ - 0 15".to_string());
        println!("{}", eval_board(&b));

        let b_response = Board::from_fen("r1b2r2/1p1pnpkp/n3p3/6N1/4P3/3B4/P1P2PPP/R3K2R w KQ - 0 16".to_string());
        println!("{}", eval_board(&b_response));
    }

    #[test]
    fn tapered_eval_test() {
        let b = Board::from_fen("rrqknnbb/8/8/3K4/8/8/8/RRBBNN1Q w - -".to_string());
        println!("{}", eval_board(&b));
    }

    #[test]
    fn king_safety_eval_test() {
        let b = Board::from_fen("3k4/8/8/7r/3K4/8/8/R7 w - -".to_string());
        println!("{}", eval_board(&b));

        let b = Board::from_fen("3k4/8/8/5Q2/8/8/7q/3K4 w - -".to_string());
        println!("{}", eval_board(&b));
    }

    #[test]
    fn weird_queen_move() {
        let b_queen_sac = Board::from_fen("3R4/1b3ppk/p3q2p/8/8/P1N3P1/1PP2PP1/3R2K1 b - - 1 25".to_string());
        println!("{}", eval_board(&b_queen_sac));
        let b_rook_take = Board::from_fen("5Nk1/1b2bpp1/p6p/8/8/P1N1P3/1PP3PP/3R2K1 b - - 0 25".to_string());
        println!("{}", eval_board(&b_rook_take));
        let b_rook_take_quiescent = Board::from_fen("5bk1/1b3pp1/p6p/8/8/P1N1P3/1PP3PP/3R2K1 w - - 0 26".to_string());
        println!("{}", eval_board(&b_rook_take_quiescent));
    }
}
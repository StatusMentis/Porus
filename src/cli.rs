use std::time::Instant;

use crate::{player::{MiniMaxGuiPlayer, GuiPlayer, ABGuiPlayer}, rules::Rules, board::Board, piece::PieceColor, board_serdes::BoardSerDes};


pub fn compare_ai() {
    let mut white_wins = 0;
    let mut black_wins = 0;
    let mut draws: i32 = 0;

    let timer = Instant::now();
    let mut tot_moves = 0;

    for _ in 0..100 {
        let (outcome, tot_turns) = run_game();
        tot_moves += tot_turns * 2;
        if outcome == -2 {
            draws += 1;
            println!("Draw");
        } else if outcome == -1 {
            white_wins += 1;
            println!("White wins");
        } else if outcome == 1 {
            black_wins += 1;
            println!("Black wins");
        }
    }
    println!("White won {} times", white_wins);
    println!("Black won {} times", black_wins);
    println!("Drew {} times", draws);
    println!("Avg time per move: {:.2}", timer.elapsed().as_secs_f64() / tot_moves as f64)
}

pub fn run_game() -> (i8, u16) {
    let mut black_player = ABGuiPlayer::new(3);
    let mut white_player = ABGuiPlayer::new(2);
    let mut board = Board::starting_pos();

    while Rules::get_has_won(&board) == 0 {
        if board.get_player_turn() == PieceColor::White {
            (board, _) = white_player.get_moved_board(board);
        } else {
            (board, _) = black_player.get_moved_board(board);
        }
    }
    (Rules::get_has_won(&board), board.get_fullmove_clock())
}
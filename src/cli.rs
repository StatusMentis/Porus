use crate::{player::{MiniMaxGuiPlayer, GuiPlayer, ABGuiPlayer}, rules::Rules, board::Board, piece::PieceColor, board_serdes::BoardSerDes};


pub fn compare_ai() {
    let mut white_wins = 0;
    let mut black_wins = 0;
    let mut draws: i32 = 0;
    for i in 0..100 {
        let outcome = run_game();
        if outcome == -2 {
            draws += 1;
        } else if outcome == -1 {
            white_wins += 1;
        } else if outcome == 1 {
            black_wins += 1;
        }
    }
    println!("White won {} times", white_wins);
    println!("Black won {} times", black_wins);
    println!("Drew {} times", draws);
}

pub fn run_game() -> i8 {
    let mut black_player = MiniMaxGuiPlayer::new(2);
    let mut white_player = ABGuiPlayer::new(3);
    let mut board = Board::starting_pos();

    while Rules::get_has_won(&board) == 0 {
        if board.get_player_turn() == PieceColor::White {
            (board, _) = white_player.get_moved_board(board);
        } else {
            (board, _) = black_player.get_moved_board(board);
        }
    }
    Rules::get_has_won(&board)
}
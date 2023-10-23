use crate::{player::{MiniMaxGuiPlayer, GuiPlayer}, rules::Rules, board::Board, piece::PieceColor, board_serdes::BoardSerDes};



pub fn run_game() {
    let mut white_player = MiniMaxGuiPlayer::new(0);
    let mut black_player = MiniMaxGuiPlayer::new(3);
    let mut board = Board::starting_pos();

    while Rules::get_has_won(&board) == 0 {
        if board.get_player_turn() == PieceColor::White {
            (board, _) = white_player.get_moved_board(board);
        } else {
            (board, _) = black_player.get_moved_board(board);
        }
    }
}
use crate::engine::{board::Board, chess_move::Move};

pub trait GuiPlayer {
    fn get_move(&mut self, board: &Board) -> (Option<Move>, [bool; 64]);

    fn poll_get_move_async(&mut self, board: &Board) -> (Option<Move>, [bool; 64]);

    fn try_stop_search(&mut self) -> bool;

    fn handle_click(&mut self, board: &Board, click_loc: u8);

    fn handle_opponent_board_update(&mut self, board: &Board, mv: Option<&Move>);

    fn set_player_time(&mut self, remaining_time: u32);

    fn is_ready(&self) -> bool;

    fn get_id(&self) -> &str;

    fn close(&mut self);

    fn reset(&mut self);

    fn update_game_history(&mut self, zobrist: u64);

    fn reset_game_history(&mut self);
}
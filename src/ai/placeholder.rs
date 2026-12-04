use crate::engine::{board::Board, chess_move::Move};

use super::guiplayer::GuiPlayer;

/// A no-op player used to fill the model before the real players have been chosen.
/// It never produces a move and holds no resources.
#[allow(dead_code)]
pub struct PlaceholderPlayer;

#[allow(dead_code)]
impl PlaceholderPlayer {
    pub fn new() -> Self {
        PlaceholderPlayer
    }
}

impl GuiPlayer for PlaceholderPlayer {
    fn get_move(&mut self, _board: &Board) -> (Option<Move>, [bool; 64]) {
        (None, [false; 64])
    }

    fn poll_get_move_async(&mut self, _board: &Board) -> (Option<Move>, [bool; 64]) {
        (None, [false; 64])
    }

    fn try_stop_search(&mut self) -> bool {
        true
    }

    fn handle_click(&mut self, _board: &Board, _click_loc: u8) {

    }

    fn handle_opponent_board_update(&mut self, _board: &Board, _mv: Option<&Move>) {

    }

    fn set_player_time(&mut self, _remaining_time: u32) {

    }

    fn is_ready(&self) -> bool {
        false
    }

    fn get_id(&self) -> &str {
        "Placeholder"
    }

    fn close(&mut self) {

    }

    fn reset(&mut self) {

    }

    fn update_game_history(&mut self, _zobrist: u64) {

    }

    fn reset_game_history(&mut self) {

    }
}

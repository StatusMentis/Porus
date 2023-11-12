
use crate::engine::{chess_move::Move, board::Board, rules::Rules};

use super::guiplayer::GuiPlayer;




pub struct HumanGuiPlayer {
    piece_ind_selected: Option<u8>,
    queued_move: Option<Move>,
    moves_list: Vec<Move>
}

impl HumanGuiPlayer {
    #[allow(dead_code)]
    pub fn new() -> Self {
        HumanGuiPlayer { piece_ind_selected: None, queued_move: None, moves_list: vec![] }
    }

    fn get_avail_move_locs(&self) -> [bool; 64] {
        if self.piece_ind_selected.is_none() {
            return [false; 64];
        }
        let mut move_locs = [false; 64];
        for mv in &self.moves_list {
            if mv.moving_piece_index != self.piece_ind_selected.unwrap() {
                continue;
            }
            let move_loc = mv.to_loc_index;
            move_locs[move_loc as usize] = true;
        }
        move_locs
    }
}

impl GuiPlayer for HumanGuiPlayer {
    fn get_move(&mut self, _board: &Board) -> (Option<Move>, [bool; 64]) {
        (None, [false; 64])
    }

    fn poll_get_move_async(&mut self, _board: &Board)
            -> (Option<Move>, [bool; 64]) {
        if self.queued_move.is_none() {
            return (None, self.get_avail_move_locs());
        }
        let mv = self.queued_move.as_ref().unwrap().clone();
        self.queued_move = None;
        self.piece_ind_selected = None;
        self.moves_list = vec![];
        (Some(mv), [false; 64])
    }

    fn handle_click(&mut self, board: &Board, click_loc: u8) {
        let clicked_piece_ind = board.get_piece_index_by_loc(click_loc);
        let clicked_piece = board.get_piece_at_index(click_loc);

        if clicked_piece.get_color() == board.get_player_turn() && !clicked_piece.is_none() {
            self.piece_ind_selected = Some(clicked_piece_ind);
            return;
        }

        if self.piece_ind_selected.is_none() {
            return;
        }

        for mv in &self.moves_list {
            if mv.moving_piece_index == self.piece_ind_selected.unwrap() && mv.to_loc_index == click_loc {
                self.queued_move = Some(*mv);
            }
        }
    }

    fn handle_opponent_board_update(&mut self, board: &Board, _mv: Option<&Move>) {
        let mut mv_a = [None; 218];
        self.moves_list = Rules::get_all_moves(board, &mut mv_a).iter().map(|mv| -> Move {mv.as_ref().unwrap().clone()}).collect();
    }

    fn get_id(&self) -> &str {
        "Human Player"
    }

    fn is_ready(&self) -> bool {
        true
    }

    fn close(&mut self) {
        
    }

    fn set_player_time(&mut self, _remaining_time: u32) {

    }

    fn try_stop_search(&mut self) -> bool {
        true
    }

    fn reset(&mut self) {
        self.moves_list.clear();
        self.queued_move = None;
    }

    fn update_game_history(&mut self, _zobrist: u64) {
        
    }

    fn reset_game_history(&mut self) {
        
    }
}
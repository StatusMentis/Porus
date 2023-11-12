use std::thread::{JoinHandle, self};

use nannou::rand::{self, Rng};

use crate::engine::{chess_move::Move, board::Board, rules::Rules, piece::PieceColor};

use super::guiplayer::GuiPlayer;




pub struct MiniMaxGuiPlayer {
    remaining_time: u32,
    compute_thread_handle: Option<JoinHandle<Move>>
}

impl MiniMaxGuiPlayer {
    #[allow(dead_code)]
    pub fn new() -> Self {
        MiniMaxGuiPlayer { remaining_time: 12500, compute_thread_handle: None }
    }

    fn get_depth_from_time(time: u32) -> u8 {
        let move_time = time / 25;
        if move_time < 100 {
            return 2;
        } else if move_time < 3000 {
            return 3;
        }
        return 4;
    }

    fn rollout_move(board: &Board, mv: &Move, depth: u8) -> f32 {
        let next = board.apply_move(mv);
        if depth == 0 {
            return -1.0 * Self::evaluate_board(&next);
        }

        let mut mv_a = [None; 218];
        let next_moves = Rules::get_all_moves(&next, &mut mv_a);

        if next_moves.is_empty() {
            if Rules::is_in_check(&next) {
                return 1.0;
            }
            return 0.0;
        }
        if board.get_halfmove_clock() > 100 {
            return 0.0;
        }

        let mut downstream_qualities: Vec<f32> = vec![];
        for nmv in next_moves.iter() {
            downstream_qualities.push(Self::rollout_move(&next, nmv.as_ref().unwrap(), depth - 1));
        }
        
        -1.0 * downstream_qualities.iter().copied().fold(f32::NAN, f32::max)
    }

    fn evaluate_board(board: &Board) -> f32 {
        let white_eval = (board.get_white_material() - board.get_black_material()) / 103.0;
        if board.get_player_turn() != PieceColor::White {-1.0 * white_eval} else {white_eval}
    }

    fn pick_move(board: &Board, depth: u8) -> Move {
        let mut move_qualities: Vec<f32> = vec![];
        let mut mv_a = [None; 218];
        let moves = Rules::get_all_moves(&board, &mut mv_a);
        for mv in moves.iter() {
            move_qualities.push(Self::rollout_move(&board, mv.as_ref().unwrap(), depth));
        }

        let mut max_move: (Vec<usize>, f32) = (vec![], f32::NEG_INFINITY);
        for i in 0..move_qualities.len() {
            let qual = move_qualities[i];
            if qual > max_move.1 + 1.0e-5 {
                max_move = (vec![i], qual);
            } else if qual > max_move.1 - 1.0e-5 {
                max_move.0.push(i);
            }
        }
        let mut rng = rand::thread_rng();
        let move_sel: usize = max_move.0[rng.gen_range(0..max_move.0.len())];

        //println!("AI spent {:.2?} thinking", turn_start.elapsed());
        moves[move_sel].as_ref().unwrap().clone()
    }
}

impl GuiPlayer for MiniMaxGuiPlayer {
    fn get_move(&mut self, board: &Board) -> (Option<Move>, [bool; 64]) {
        (Some(Self::pick_move(board, Self::get_depth_from_time(self.remaining_time))), [false; 64])
    }

    fn poll_get_move_async(&mut self, board: &Board)
            -> (Option<Move>, [bool; 64]) {
        if self.compute_thread_handle.is_none() {
            let d = Self::get_depth_from_time(self.remaining_time);
            let b = board.clone();
            self.compute_thread_handle = Some(thread::spawn(move || Self::pick_move(&b, d)));
            return (None, [false; 64]);
        }
        if self.compute_thread_handle.as_ref().unwrap().is_finished() {
            let mut res_thread = None;
            std::mem::swap(&mut self.compute_thread_handle, &mut res_thread);
            return (Some(res_thread.unwrap().join().unwrap()), [false; 64])
        }
        (None, [false; 64])
    }

    fn handle_click(&mut self, _board: &Board, _click_loc: u8) {
        
    }

    fn handle_opponent_board_update(&mut self, _board: &Board, _mv: Option<&Move>) {

    }

    fn get_id(&self) -> &str {
        "Minimax v1.0"
    }

    fn is_ready(&self) -> bool {
        self.compute_thread_handle.is_none()
    }

    fn close(&mut self) {
        
    }

    fn set_player_time(&mut self, remaining_time: u32) {
        self.remaining_time = remaining_time;
    }

    fn try_stop_search(&mut self) -> bool {
        return self.compute_thread_handle.is_some();
    }

    fn reset(&mut self) {
        
    }

    fn update_game_history(&mut self, _zobrist: u64) {
        
    }

    fn reset_game_history(&mut self) {

    }
}
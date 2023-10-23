use std::{time::Instant, thread::{JoinHandle, self}};

use nannou::rand::{Rng, rand};

use crate::{board::Board, r#move::Move, rules::Rules, piece::PieceColor};

pub trait GuiPlayer {
    fn get_moved_board(&mut self, board: Board) -> (Board, [bool; 64]);

    fn handle_click(&mut self, board: &Board, click_loc: u8);

    fn handle_opponent_board_update(&mut self, board: &Board);
}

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

    fn get_avail_move_locs(&self, board: &Board) -> [bool; 64] {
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
    fn get_moved_board(&mut self, board: Board) -> (Board, [bool; 64]) {
        if self.queued_move.is_none() {
            return (board.clone(), self.get_avail_move_locs(&board));
        }
        println!("Making move");
        let next_board = board.apply_move(self.queued_move.as_ref().unwrap());
        self.queued_move = None;
        self.piece_ind_selected = None;
        self.moves_list = vec![];
        (next_board, [false; 64])
    }

    fn handle_click(&mut self, board: &Board, click_loc: u8) {
        let clicked_piece_ind = board.get_piece_index_by_loc(click_loc);
        let clicked_piece = board.get_piece_at_index(click_loc);

        if clicked_piece.get_color() == board.get_player_turn() && !clicked_piece.is_none() {
            println!("Selecting piece");
            self.piece_ind_selected = Some(clicked_piece_ind);
            return;
        }

        if self.piece_ind_selected.is_none() {
            println!("No piece selected");
            return;
        }

        for mv in &self.moves_list {
            if mv.moving_piece_index == self.piece_ind_selected.unwrap() && mv.to_loc_index == click_loc {
                println!("Queueing move");
                self.queued_move = Some(*mv);
            }
        }
    }

    fn handle_opponent_board_update(&mut self, board: &Board) {
        self.moves_list = Rules::get_all_moves(board);
    }
}

/*
    ========== MiniMax ==========
*/

pub struct MiniMaxGuiPlayer {
    depth: u8,
    compute_thread_handle: Option<JoinHandle<Board>>
}

impl MiniMaxGuiPlayer {
    #[allow(dead_code)]
    pub fn new(depth: u8) -> Self {
        MiniMaxGuiPlayer { depth, compute_thread_handle: None }
    }

    fn rollout_move(board: &Board, mv: &Move, depth: u8) -> f32 {
        if depth == 0 {
            return Self::evaluate_board(board);
        }

        let next = board.apply_move(mv);
        let next_moves = Rules::get_all_moves(&next);

        if next_moves.is_empty() {
            if Rules::is_in_check(&next) {
                return 1.0;
            }
            return 0.0;
        }

        let mut downstream_qualities: Vec<f32> = vec![];
        for nmv in next_moves {
            downstream_qualities.push(Self::rollout_move(&next, &nmv, depth - 1));
        }
        
        -1.0 * downstream_qualities.iter().copied().fold(f32::NAN, f32::max)
    }

    fn evaluate_board(board: &Board) -> f32 {
        let white_eval = board.get_material_difference() / 103.0;
        if board.get_player_turn() != PieceColor::White {-1.0 * white_eval} else {white_eval}
    }

    fn pick_move(board: &Board, depth: u8) -> Board {
        let turn_start = Instant::now();

        let mut move_qualities: Vec<f32> = vec![];
        let moves: Vec<Move> = Rules::get_all_moves(&board);
        for mv in &moves {
            move_qualities.push(Self::rollout_move(&board, mv, depth));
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

        
        let next = board.apply_move(&moves[move_sel]);
        println!("AI spent {:.2?} thinking", turn_start.elapsed());
        next
    }
}

impl GuiPlayer for MiniMaxGuiPlayer {
    fn get_moved_board(&mut self, board: Board) -> (Board, [bool; 64]) {
        if self.compute_thread_handle.is_none() {
            let d = self.depth.clone();
            let b = board.clone();
            // Must spawn inner thread and let GUI update complete. Otherwise the window hangs and crashes when complete
            self.compute_thread_handle = Some(thread::spawn(move || MiniMaxGuiPlayer::pick_move(&b, d)));
            return (board, [false; 64]);
        }
        if self.compute_thread_handle.as_ref().unwrap().is_finished() {
            let mut res_thread = None;
            std::mem::swap(&mut self.compute_thread_handle, &mut res_thread);
            return (res_thread.unwrap().join().unwrap(), [false; 64])
        }
        (board, [false; 64])
    }

    fn handle_click(&mut self, _board: &Board, _click_loc: u8) {
        
    }

    fn handle_opponent_board_update(&mut self, _board: &Board) {

    }
}

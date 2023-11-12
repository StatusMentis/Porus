use std::{thread::{JoinHandle, self}, sync::{Arc, RwLock}};

use nannou::rand::{self, Rng};

use crate::engine::{chess_move::Move, board::Board, rules::Rules, piece::PieceColor, transposition::{TranspositionTable, TranspositionEntry}};

use super::guiplayer::GuiPlayer;




pub struct ABGuiPlayer {
    remaining_time: u32,
    compute_thread_handle: Option<JoinHandle<Move>>,
    forced_depth: Option<u8>,
}

impl ABGuiPlayer {
    #[allow(dead_code)]
    pub fn new() -> Self {
        return ABGuiPlayer { remaining_time: 12500, compute_thread_handle: None, forced_depth: None }
    }

    #[allow(dead_code)]
    pub fn force_depth(&mut self, depth: Option<u8>) {
        self.forced_depth = depth;
    }

    fn get_depth(&self) -> u8 {
        if self.forced_depth.is_some() {
            return self.forced_depth.unwrap();
        }
        let move_time = self.remaining_time / 25;
        if move_time < 150 {
            return 3;
        } else if move_time < 10000 {
            return 4;
        }
        return 5;
    }

    fn alpha_beta(board: &Board, depth: u8, mut alpha: f32, beta: f32) -> f32 {
        if depth == 0 {
            return Self::evaluate_board(board);
        }

        let mut mv_a = [None; 218];
        let mut moves: Box<[&Move]> = Rules::get_all_moves(board, &mut mv_a).iter().map(|mv| -> &Move {mv.as_ref().unwrap()}).collect();

        if moves.is_empty() {
            if Rules::is_in_check(&board) {
                return -1.0;
            }
            return 0.0;
        }
        if board.get_halfmove_clock() > 100 {
            return 0.0;
        }

        moves.sort_unstable_by(|mv1, mv2| Self::evaluate_move(board, mv1)
            .cmp(&Self::evaluate_move(board, mv2)).reverse());

        let mut value = f32::NEG_INFINITY;
        for mv in moves.iter() {
            value = value.max(-1.0 * Self::alpha_beta(
                &board.apply_move(&mv), depth - 1, -1.0 * beta, -1.0 * alpha));
            alpha = alpha.max(value);
            if alpha > beta {
                break;
            }
        }
        value
    }

    fn evaluate_move(board: &Board, mv: &Move) -> i8 {
        let mut value = 0;
        let taking_piece = board.get_piece_at_index(mv.to_loc_index);
        let moving_piece = board.get_piece_at_index(board.get_piece_loc_by_index(mv.moving_piece_index));
        if !taking_piece.is_none() {
            value += (10.0 * (taking_piece.get_piece_val() - (0.5 * moving_piece.get_piece_val()))).floor() as i8;
        }
        if mv.is_passante {
            value += 5;
        }
        value
    }

    fn evaluate_board(board: &Board) -> f32 {
        let white_eval = (board.get_white_material() - board.get_black_material()) / 103.0;
        if board.get_player_turn() != PieceColor::White {-1.0 * white_eval} else {white_eval}
    }

    fn pick_move(board: &Board, depth: u8) -> Move {
        let mut move_qualities: Vec<f32> = vec![];
        let mut mv_a = [None; 218];
        let mut moves: Box<[&Move]> = Rules::get_all_moves(board, &mut mv_a).iter().map(|mv| -> &Move {mv.as_ref().unwrap()}).collect();
        moves.sort_unstable_by(|mv1, mv2| Self::evaluate_move(board, mv1)
            .cmp(&Self::evaluate_move(board, mv2)).reverse());
        let mut alpha = f32::NEG_INFINITY;
        for mv in moves.iter() {
            move_qualities.push(-1.0 * Self::alpha_beta(&board.apply_move(mv), depth, alpha, f32::INFINITY));
            alpha = alpha.max(move_qualities[move_qualities.len() - 1]);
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
        moves[move_sel].clone()
    }
}

impl GuiPlayer for ABGuiPlayer {
    fn get_move(&mut self, board: &Board) -> (Option<Move>, [bool; 64]) {
        (Some(Self::pick_move(board, self.get_depth())), [false; 64])
    }

    fn poll_get_move_async(&mut self, board: &Board)
            -> (Option<Move>, [bool; 64]) {
        if self.compute_thread_handle.is_none() {
            let d = self.get_depth();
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
        "Alpha-Beta Pruning v1.0"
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






pub struct ABTransGuiPlayer {
    remaining_time: u32,
    compute_thread_handle: Option<JoinHandle<Move>>,
    trans_table: Arc<RwLock<TranspositionTable>>,
    forced_depth: Option<u8>,
}

impl ABTransGuiPlayer {
    #[allow(dead_code)]
    pub fn new() -> Self {
        return ABTransGuiPlayer {
            remaining_time: 12500,
            compute_thread_handle: None,
            trans_table: Arc::new(RwLock::new(TranspositionTable::new(1280000000))),
            forced_depth: None,
        }
    }

    #[allow(dead_code)]
    pub fn force_depth(&mut self, depth: Option<u8>) {
        self.forced_depth = depth;
    }

    fn get_depth(&self) -> u8 {
        if self.forced_depth.is_some() {
            return self.forced_depth.unwrap();
        }
        let move_time = self.remaining_time / 25;
        if move_time < 150 {
            return 3;
        } else if move_time < 6000 {
            return 4;
        }
        return 5;
    }

    fn alpha_beta(board: &Board, depth: u8, mut alpha: f32, beta: f32, trans_table: Arc<RwLock<TranspositionTable>>) -> f32 {
        if depth == 0 {
            return Self::evaluate_board(board);
        }

        {
            let mut t_tab = trans_table.write().unwrap();
            let cur_board_opt = t_tab.get(board.get_zobrist());
            if cur_board_opt.is_some() {
                let entry = cur_board_opt.unwrap();
                if entry.depth >= depth {
                    return entry.eval;
                }
            }
        }

        let mut mv_a = [None; 218];
        let moves = Rules::get_all_moves(board, &mut mv_a);

        if moves.is_empty() {
            if Rules::is_in_check(&board) {
                return -1.0;
            }
            return 0.0;
        }
        if board.get_halfmove_clock() > 100 {
            return 0.0;
        }

        let mut future_boards: Vec<(Board, &Move, f32)> = vec![];
        for mv_opt in moves.iter() {
            let mv = mv_opt.as_ref().unwrap();
            let fut_board = board.apply_move(mv);
            let eval;
            if depth > 1 {
                let mut t_tab = trans_table.write().unwrap();
                let trans_entry = t_tab.get(fut_board.get_zobrist());
                if trans_entry.is_none() {
                    eval = Self::evaluate_board(&fut_board);
                } else {
                    eval = trans_entry.unwrap().eval;
                }
            } else {
                eval = -1.0 * Self::evaluate_move(&board, mv) as f32;
            }
            future_boards.push((fut_board, mv, eval));
        }

        future_boards.sort_unstable_by(|b1, b2| b1.2.partial_cmp(&b2.2).unwrap());

        let mut value = f32::NEG_INFINITY;
        let mut best_ind = 0;
        for i in 0..future_boards.len() {
            let down_val = -1.0 * Self::alpha_beta(
                &future_boards[i].0, depth - 1, -1.0 * beta, -1.0 * alpha, trans_table.clone());
            if down_val > value {
                value = down_val;
                best_ind = i;
            }
            alpha = alpha.max(value);
            if alpha > beta {
                break;
            }
        }
        let mut t_tab = trans_table.write().unwrap();
        t_tab.insert(TranspositionEntry {
            full_zobrist_key: board.get_zobrist(),
            depth,
            eval: value,
            flag: crate::engine::transposition::ValueFlag::Exact,
            best_mv: Some(future_boards[best_ind].1.clone()),
            fullmove_clock: board.get_fullmove_clock(),
        });
        value
    }

    fn evaluate_move(board: &Board, mv: &Move) -> i8 {
        let mut value = 0;
        let taking_piece = board.get_piece_at_index(mv.to_loc_index);
        let moving_piece = board.get_piece_at_index(board.get_piece_loc_by_index(mv.moving_piece_index));
        if !taking_piece.is_none() {
            value += (10.0 * (taking_piece.get_piece_val() - (0.5 * moving_piece.get_piece_val()))).floor() as i8;
        }
        if mv.is_passante {
            value += 5;
        }
        value
    }

    fn evaluate_board(board: &Board) -> f32 {
        let white_eval = (board.get_white_material() - board.get_black_material()) / 103.0;
        if board.get_player_turn() != PieceColor::White {-1.0 * white_eval} else {white_eval}
    }

    fn pick_move(board: &Board, depth: u8, trans_table: Arc<RwLock<TranspositionTable>>) -> Move {
        let mut move_qualities: Vec<f32> = vec![];
        let mut mv_a = [None; 218];
        let moves: Box<[&Move]> = Rules::get_all_moves(board, &mut mv_a).iter().map(|mv| -> &Move {mv.as_ref().unwrap()}).collect();
        
        let mut future_boards: Vec<(Board, &Move, f32)> = vec![];
        for mv in moves.iter() {
            let fut_board = board.apply_move(mv);
            let mut t_tab = trans_table.write().unwrap();
            let trans_entry = t_tab.get(fut_board.get_zobrist());
            if trans_entry.is_none() {
                let eval = Self::evaluate_board(&fut_board);
                future_boards.push((fut_board, mv, eval));
            } else {
                future_boards.push((fut_board, mv, trans_entry.unwrap().eval));
            }
        }

        future_boards.sort_unstable_by(|b1, b2| b1.2.total_cmp(&b2.2));

        let mut alpha = f32::NEG_INFINITY;
        for fut_board in &future_boards {
            move_qualities.push(-1.0 * Self::alpha_beta(&fut_board.0, depth, alpha, f32::INFINITY, trans_table.clone()));
            alpha = alpha.max(move_qualities[move_qualities.len() - 1]);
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
        future_boards[move_sel].1.clone()
    }
}

impl GuiPlayer for ABTransGuiPlayer {
    fn get_move(&mut self, board: &Board) -> (Option<Move>, [bool; 64]) {
        (Some(Self::pick_move(board, self.get_depth(), self.trans_table.clone())), [false; 64])
    }

    fn poll_get_move_async(&mut self, board: &Board)
            -> (Option<Move>, [bool; 64]) {
        if self.compute_thread_handle.is_none() {
            let d = self.get_depth();
            let b = board.clone();
            let tab = self.trans_table.clone();
            self.compute_thread_handle = Some(thread::spawn(move || Self::pick_move(&b, d, tab)));
            return (None, [false; 64]);
        }
        if self.compute_thread_handle.as_ref().unwrap().is_finished() {
            let mut res_thread = None;
            std::mem::swap(&mut self.compute_thread_handle, &mut res_thread);

            let mut t_tab = self.trans_table.write().unwrap();
            println!("Transposition table size: {} bytes", t_tab.get_size());
            println!("Transposition table hit/replace rates: {:.4}, {:.4}", t_tab.get_hitrate(), t_tab.get_replacerate());
            t_tab.clear_stats();

            return (Some(res_thread.unwrap().join().unwrap()), [false; 64])
        }
        (None, [false; 64])
    }

    fn handle_click(&mut self, _board: &Board, _click_loc: u8) {
        
    }

    fn handle_opponent_board_update(&mut self, _board: &Board, _mv: Option<&Move>) {
        
    }

    fn get_id(&self) -> &str {
        "Alpha-Beta Pruning v1.0"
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
        let mut tt_lock = self.trans_table.write().unwrap();
        tt_lock.clear_stats();
        tt_lock.clear_table();
    }

    fn update_game_history(&mut self, zobrist: u64) {
        let mut tt_lock = self.trans_table.write().unwrap();
        tt_lock.record_seen_position(zobrist);
    }

    fn reset_game_history(&mut self) {
        let mut tt_lock = self.trans_table.write().unwrap();
        tt_lock.clear_seen();
    }
}
use std::{thread::{JoinHandle, self}, sync::mpsc, process::{Stdio, Child}, io::{Write, BufReader, BufRead}};

use nannou::rand::{Rng, rand};

use crate::engine::{board::Board, chess_move::Move, rules::Rules, piece::PieceColor, board_serdes::BoardSerDes};

pub trait GuiPlayer {
    fn get_move(&mut self, board: &Board) -> (Option<Move>, [bool; 64]);

    fn poll_get_move_async(&mut self, board: &Board) -> (Option<Move>, [bool; 64]) {
        self.poll_stoppable_get_move_async(board, None)
    }

    fn poll_stoppable_get_move_async(&mut self, board: &Board, stop_rx: Option<mpsc::Receiver<bool>>)
        -> (Option<Move>, [bool; 64]);

    fn handle_click(&mut self, board: &Board, click_loc: u8);

    fn handle_opponent_board_update(&mut self, board: &Board, mv: Option<&Move>);

    fn set_player_time(&mut self, remaining_time: u32);

    fn is_ready(&self) -> bool;

    fn get_id(&self) -> &str;

    fn close(&mut self);
}







/*
    ========== Local UCI Player ==========
*/

pub struct LocalUciPlayer {
    child_player_process: Option<Child>,
    moves_from_start: Vec<Move>,
    move_response_listener: Option<JoinHandle<(Child, Move)>>,
    player_time: u32,
}

impl LocalUciPlayer {
    #[allow(dead_code)]
    pub fn new(player_bin_loc: &str) -> Self {
        let child_player = std::process::Command::new(player_bin_loc)
            .stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
        LocalUciPlayer {
            child_player_process: Some(child_player),
            moves_from_start: vec![],
            move_response_listener: None,
            player_time: 12500,
        }
    }

    fn listen_for_move(mut child_player_process: Child, board: &Board) -> (Child, Move) {
        loop {
            let child_out = child_player_process.stdout.as_mut().unwrap();

            for line in BufReader::new(child_out).lines().enumerate() {
                let line_buffer = line.1.unwrap();
                let sep_reply: Vec<&str> = line_buffer.trim().split(' ').collect();
                if sep_reply[0].eq("bestmove") {
                    return (child_player_process, Move::from_uci(sep_reply[1].to_string(), board));
                }
            }

            let child_err = child_player_process.stderr.as_mut().unwrap();
            for line in BufReader::new(child_err).lines().take(200) {
                let err = line.unwrap();
                if err.len() == 0 {
                    continue;
                }
                println!("Child player error: {}", err);
            }
            println!("Child crashed");
            panic!()
        }
    }

    fn send_pos_to_child(&mut self) {
        let mut pos_string = "position startpos".to_string();
        if self.moves_from_start.is_empty() {
            let _ = self.child_player_process.as_mut().unwrap().stdin.as_mut().unwrap()
                .write_all((pos_string + "\n").as_bytes());
            return;
        }
        pos_string += " moves";
        let mut reconstructed_board = Board::starting_pos();
        for mv in &self.moves_from_start {
            pos_string += " ";
            pos_string += mv.to_uci(&reconstructed_board).as_str();
            reconstructed_board = reconstructed_board.apply_move(mv);
        }

        let _ = self.child_player_process.as_mut().unwrap().stdin.as_mut().unwrap()
                .write_all((pos_string + "\n").as_bytes());
    }

    fn start_child_search(&mut self) {
        let mut go_command = "go wtime ".to_string();
        go_command += self.player_time.to_string().as_str();
        go_command += " btime ";
        go_command += self.player_time.to_string().as_str();
        let _ = self.child_player_process.as_mut().unwrap().stdin.as_mut().unwrap()
                .write_all((go_command + "\n").as_bytes());
    }
}

impl GuiPlayer for LocalUciPlayer {
    fn get_move(&mut self, board: &Board) -> (Option<Move>, [bool; 64]) {
        self.send_pos_to_child();
        self.start_child_search();

        let mut child_proc = None;
        std::mem::swap(&mut self.child_player_process, &mut child_proc);
        let (child_proc, mv) = Self::listen_for_move(child_proc.unwrap(), board);
        self.child_player_process = Some(child_proc);
        self.moves_from_start.push(mv.clone());
        (Some(mv), [false; 64])
    }

    fn poll_stoppable_get_move_async(&mut self, _board: &Board, _stop_rx: Option<mpsc::Receiver<bool>>)
            -> (Option<Move>, [bool; 64]) {
        // Move out to UCI remote trait?
        // Maybe directly stoppable implementation to tell this to send stop and also to directly
        // stop other player types without a channel
        todo!()
    }

    fn poll_get_move_async(&mut self, board: &Board) -> (Option<Move>, [bool; 64]) {
        if self.move_response_listener.is_none() {

            self.send_pos_to_child();
            self.start_child_search();

            let mut child_proc = None;
            std::mem::swap(&mut self.child_player_process, &mut child_proc);
            let b = board.clone();
            self.move_response_listener = Some(thread::spawn(move
                || Self::listen_for_move(child_proc.unwrap(), &b)));
            return (None, [false; 64]);
        }
        if self.move_response_listener.as_ref().unwrap().is_finished() {
            let mut res_thread = None;
            std::mem::swap(&mut self.move_response_listener, &mut res_thread);
            let (child_proc, mv) = res_thread.unwrap().join().unwrap();
            self.child_player_process = Some(child_proc);
            self.moves_from_start.push(mv.clone());
            return (Some(mv), [false; 64]);
        }
        (None, [false; 64])
    }

    fn handle_click(&mut self, _board: &Board, _click_loc: u8) {
        
    }

    fn handle_opponent_board_update(&mut self, _board: &Board, mv: Option<&Move>) {
        if mv.is_some() {
            self.moves_from_start.push(mv.unwrap().clone());
        }
    }

    fn is_ready(&self) -> bool {
        // Move out to UCI remote trait?
        todo!()
    }

    fn get_id(&self) -> &str {
        // Move out to UCI remote trait?
        todo!()
    }

    fn close(&mut self) {
        let _ = self.child_player_process.as_mut().unwrap().stdin.as_mut().unwrap()
                .write_all("quit\n".as_bytes());
    }

    fn set_player_time(&mut self, remaining_time: u32) {
        self.player_time = remaining_time;
    }
}







/*
    ========== Human Player ==========
*/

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

    fn poll_stoppable_get_move_async(&mut self, _board: &Board, _stop_rx: Option<mpsc::Receiver<bool>>)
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
        self.moves_list = Rules::get_all_moves(board);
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
}







/*
    ========== MiniMax ==========
*/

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

        let next_moves = Rules::get_all_moves(&next);

        if next_moves.is_empty() {
            if Rules::is_in_check(&next) {
                return 1.0;
            }
            return 0.0;
        }
        if board.get_halfmove_clock() > 50 {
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

    fn pick_move(board: &Board, depth: u8) -> Move {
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

        //println!("AI spent {:.2?} thinking", turn_start.elapsed());
        moves[move_sel]
    }
}

impl GuiPlayer for MiniMaxGuiPlayer {
    fn get_move(&mut self, board: &Board) -> (Option<Move>, [bool; 64]) {
        (Some(Self::pick_move(board, Self::get_depth_from_time(self.remaining_time))), [false; 64])
    }

    fn poll_stoppable_get_move_async(&mut self, board: &Board, _stop_rx: Option<mpsc::Receiver<bool>>)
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
}







/*
    ========== Alpha/Beta Pruning ==========
*/

pub struct ABGuiPlayer {
    remaining_time: u32,
    compute_thread_handle: Option<JoinHandle<Move>>
}

impl ABGuiPlayer {
    #[allow(dead_code)]
    pub fn new() -> Self {
        return ABGuiPlayer { remaining_time: 12500, compute_thread_handle: None }
    }

    fn get_depth_from_time(time: u32) -> u8 {
        let move_time = time / 25;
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

        let mut moves = Rules::get_all_moves(board);

        if moves.is_empty() {
            if Rules::is_in_check(&board) {
                return -1.0;
            }
            return 0.0;
        }
        if board.get_halfmove_clock() > 50 {
            return 0.0;
        }

        moves.sort_unstable_by(|mv1, mv2| Self::evaluate_move(board, mv1)
            .cmp(&Self::evaluate_move(board, mv2)).reverse());

        let mut value = f32::NEG_INFINITY;
        for mv in moves {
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
        let white_eval = board.get_material_difference() / 103.0;
        if board.get_player_turn() != PieceColor::White {-1.0 * white_eval} else {white_eval}
    }

    fn pick_move(board: &Board, depth: u8) -> Move {
        let mut move_qualities: Vec<f32> = vec![];
        let mut moves: Vec<Move> = Rules::get_all_moves(&board);
        moves.sort_unstable_by(|mv1, mv2| Self::evaluate_move(board, mv1)
            .cmp(&Self::evaluate_move(board, mv2)).reverse());
        let mut alpha = f32::NEG_INFINITY;
        for mv in &moves {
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
        moves[move_sel]
    }
}

impl GuiPlayer for ABGuiPlayer {
    fn get_move(&mut self, board: &Board) -> (Option<Move>, [bool; 64]) {
        (Some(Self::pick_move(board, Self::get_depth_from_time(self.remaining_time))), [false; 64])
    }

    fn poll_stoppable_get_move_async(&mut self, board: &Board, _stop_rx: Option<mpsc::Receiver<bool>>)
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
}
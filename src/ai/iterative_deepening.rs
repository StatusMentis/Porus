use std::{thread::{JoinHandle, self}, sync::{Arc, RwLock, mpsc::{Sender, Receiver, self}}, time::Instant};

use crate::engine::{chess_move::Move, transposition::{TranspositionTable, ValueFlag, TranspositionEntry}, board::Board, piece::PieceColor, rules::Rules, board_serdes::BoardSerDes};

use super::{guiplayer::GuiPlayer, eval::eval_board};

pub struct IterDeepNegamaxPlayer {
    remaining_time: u32,
    compute_thread_handle: Option<JoinHandle<Move>>,
    trans_table: Arc<RwLock<TranspositionTable>>,
    search_stop_tx: Option<Sender<bool>>,
    move_timer: Instant,
    force_depth: Option<u8>,

    i_90: bool
}

impl IterDeepNegamaxPlayer {
    #[allow(dead_code)]
    pub fn new(force_depth: Option<u8>) -> Self {
        return IterDeepNegamaxPlayer {
            remaining_time: 12500,
            compute_thread_handle: None,
            trans_table: Arc::new(RwLock::new(TranspositionTable::new(4_000_000_000))),
            search_stop_tx: None,
            move_timer: Instant::now(),
            force_depth,
            i_90: false
        }
    }

    pub fn set_i_90(&mut self, i_90: bool) {
        self.i_90 = i_90;
    }

    fn get_move_time(&self) -> u128 {
        if self.force_depth.is_none() {
            return (self.remaining_time / 28).max(1) as u128;
        } else {
            return u128::MAX;
        }
    }

    fn negamax(board: &Board, depth: u8, mut alpha: f32, mut beta: f32,
            trans_table: Arc<RwLock<TranspositionTable>>, stop_rx: &mut Receiver<bool>, i_90: bool) -> (Option<Move>, f32, bool) {
        let original_alpha = alpha.clone();

        let mut right_pos = false;
        let mut wrong_pos = false;
        let mut root_pos = false;
        let right_b = Board::from_fen("R1b1Q1k1/5ppp/pB6/P2r4/8/N7/1P6/6K1 b - - 4 46".to_string());
        let wrong_b = Board::from_fen("2R3k1/5ppp/pB6/P2r4/8/N7/1P6/4Q1K1 b - - 0 46".to_string());
        let root_b = Board::from_fen("R1b3k1/5ppp/pB6/P2r4/8/N7/1P6/4Q1K1 w - - 3 46".to_string());
        if board.get_zobrist() == right_b.get_zobrist() {
            right_pos = true;
            println!("Searching same zobrist key");
        } else if board.get_zobrist() == wrong_b.get_zobrist() {
            wrong_pos = true;
            //println!("Searching wrong move zobrist key");
        } else if board.get_zobrist() == root_b.get_zobrist() {
            root_pos = true;
            println!("Searching root node");
            println!("Inherited beta: {}", beta);
        }

        // Search for eval of greater depth, then either assign value if exact,
        // or adjust pruning cutoffs if hashed entry was a cutoff
        let mut prev_best_mv: Option<Move> = None;
        {
            let mut t_tab = trans_table.write().unwrap();
            let cur_board_opt = t_tab.get(board.get_zobrist());
            if cur_board_opt.is_some() && cur_board_opt.as_ref().unwrap().depth >= depth {
                let entry = cur_board_opt.unwrap();
                match entry.flag {
                    ValueFlag::Exact => {
                        if right_pos || root_pos || wrong_pos {
                            println!("Return val, move from TT exact: {}, {}", entry.eval, entry.best_mv.as_ref().unwrap().to_uci(board));
                        }
                        return (entry.best_mv, entry.eval, false);
                    },
                    ValueFlag::LowerBnd => {
                        alpha = alpha.max(entry.eval);
                    },
                    ValueFlag::UpperBnd => {
                        beta = beta.min(entry.eval);
                    },
                }

                if alpha >= beta {
                    if right_pos || root_pos || wrong_pos {
                        println!("Return val, move from TT cutoff: {}, {}", entry.eval, entry.best_mv.as_ref().unwrap().to_uci(board));
                    }
                    return (entry.best_mv, entry.eval, false);
                }
            } else if cur_board_opt.is_some() {
                prev_best_mv = cur_board_opt.unwrap().best_mv;
            }
        }


        // If depth is reached or game is over, return board value directly
        if depth == 0 {
            return (None, eval_board(board), stop_rx.try_recv().is_ok());
        }
        let moves = Rules::get_all_moves(board);
        if moves.is_empty() {
            if Rules::is_in_check(&board) {
                if right_pos {
                    println!("Found mate at right pos");
                }
                return (None, f32::NEG_INFINITY, false);
            }
            if right_pos {
                println!("Found stalemate at right pos?");
            }
            return (None, 0.0, false);
        }
        if board.get_halfmove_clock() > 50 {
            if right_pos {
                println!("Found draw at right pos?");
            }
            return (None, 0.0, false);
        }


        // Generate next boards and order
        let mut future_boards: Vec<(Board, &Move, f32)> = vec![];
        for mv in &moves {
            let fut_board = board.apply_move(mv);
            let eval;
            if prev_best_mv.is_some() && prev_best_mv.as_ref().unwrap().to_uci(board).eq(&mv.to_uci(board)) {
                // Always take previous best move as first. Sometimes not recognized as best if results in checkmate or stalemate.
                // Anything that doesn't write new entry
                eval = f32::NEG_INFINITY;
            } else if depth > 1 {
                let mut t_tab = trans_table.write().unwrap();
                let trans_entry = t_tab.get(fut_board.get_zobrist());
                if trans_entry.is_none() {
                    eval = eval_board(&fut_board) + 10.0;
                } else {
                    eval = trans_entry.unwrap().eval;
                }
            } else {
                eval = -1.0 * Self::evaluate_move(&board, mv) as f32;
            }
            future_boards.push((fut_board, mv, eval));
        }
        future_boards.sort_unstable_by(|b1, b2| b1.2.partial_cmp(&b2.2).unwrap());

        if wrong_pos {
            println!("Exploring downstream of wrong position");
        }


        // Explore down tree and make cutoffs
        let mut value = f32::NEG_INFINITY;
        let mut best_mv_ind = 0;
        for i in 0..future_boards.len() {
            let future_board = &future_boards[i];
            let (_, mut new_val, stopped) = Self::negamax(&future_board.0, depth - 1, -1.0 * beta, -1.0 * alpha, trans_table.clone(), stop_rx, i_90);
            new_val *= -1.0;

            if root_pos {
                if future_boards[i].1.to_uci(board).eq("a8c8") {
                    println!("Evaluated wrong position from root node at {}, with beta of {}", new_val, beta);
                } else if future_boards[i].1.to_uci(board).eq("e1e8") {
                    println!("Evaluated right position from root node at {}", new_val);
                }
            }

            // Downstream results are incomplete. Cannot finish move update if stopped
            if stopped {
                // Check out at least a couple candidates, otherwise search hasn't given new info anyway
                if i > 3 {
                    if i_90 && depth == 11 {
                        println!("Returning stopped results with i > 3");
                    }
                    return (Some(future_boards[best_mv_ind].1.clone()), value, true)
                }
                if i_90 && depth == 11 {
                    println!("Returning stopped results with i < 3");
                }
                return (None, 0.0, true)
            }

            if new_val > value {
                value = new_val;
                best_mv_ind = i;
            }

            alpha = alpha.max(value);
            if alpha >= beta {
                if root_pos {
                    println!("Root position exploration cutoff with alpha of {}, best move of {}", alpha, future_boards[best_mv_ind].1.to_uci(board));
                }
                break;
            }
        }

        // Make new transposition table entry for searched node
        let best_mv = future_boards[best_mv_ind].1;
        let new_entry = TranspositionEntry {
            full_zobrist_key: board.get_zobrist(),
            depth,
            eval: value,
            flag: if value <= original_alpha {ValueFlag::UpperBnd} else {if value >= beta {ValueFlag::LowerBnd} else {ValueFlag::Exact}},
            best_mv: Some(best_mv.clone()),
            fullmove_clock: board.get_fullmove_clock(),
        };
        let mut t_tab = trans_table.write().unwrap();
        let insert_success = t_tab.insert(new_entry);
        if root_pos {
            println!("Attempted to insert root pos in TT with val {}, best move {}, depth {}. Success: {}", value, future_boards[best_mv_ind].1.to_uci(board), depth, insert_success);
        }

        (Some(best_mv.clone()), value, false)
    }

    fn evaluate_board(board: &Board) -> f32 {
        let white_eval = (board.get_white_material() - board.get_black_material()) / 103.0;
        if board.get_player_turn() != PieceColor::White {-1.0 * white_eval} else {white_eval}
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


    fn iteratively_deepen(board: &Board, trans_table: Arc<RwLock<TranspositionTable>>, mut stop_rx: Receiver<bool>, force_depth: Option<u8>, i_90: bool) -> Move {
        let mut best_mv_val: (Option<Move>, f32) = (None, f32::NEG_INFINITY);
        for search_depth in 2..100 {
            let (mv, val, stopped) = Self::negamax(board, search_depth, f32::NEG_INFINITY, f32::INFINITY, trans_table.clone(), &mut stop_rx, i_90);
            if i_90 {
                println!("Nega value {} with mv {}", val, mv.as_ref().unwrap().to_uci(board));
            }
            if stopped {
                println!("Stopped during search depth of {}", search_depth);
                if mv.is_some() && val > best_mv_val.1 {
                    if i_90 {
                        println!("Returning partial search result");
                    }
                    return mv.unwrap();
                } else {
                    if i_90 {
                        println!("Throwing away partial search result");
                    }
                    return best_mv_val.0.unwrap();
                }
            }
            best_mv_val = (mv, val);

            if val == f32::INFINITY {
                break;
            }

            if force_depth.is_some() {
                if search_depth == force_depth.unwrap() {
                    break;
                }
            }
        }
        best_mv_val.0.unwrap()
    }
}



impl GuiPlayer for IterDeepNegamaxPlayer {
    fn get_move(&mut self, board: &Board) -> (Option<Move>, [bool; 64]) {
        loop {
            let res = self.poll_get_move_async(board);
            if res.0.is_some() {
                return res;
            }
        }
    }

    fn poll_get_move_async(&mut self, board: &Board)
            -> (Option<Move>, [bool; 64]) {
        if self.compute_thread_handle.is_none() {
            self.move_timer = Instant::now();
            let fd = self.force_depth.clone();
            let b = board.clone();
            let tab = self.trans_table.clone();
            let i_90 = self.i_90.clone();
            let (s_tx, s_rx) = mpsc::channel();
            self.search_stop_tx = Some(s_tx);
            self.compute_thread_handle = Some(thread::spawn(move || Self::iteratively_deepen(&b, tab, s_rx, fd, i_90)));
            return (None, [false; 64]);
        }
        if self.compute_thread_handle.as_ref().unwrap().is_finished() {
            let mut res_thread = None;
            std::mem::swap(&mut self.compute_thread_handle, &mut res_thread);
            self.search_stop_tx = None;

            let mut t_tab = self.trans_table.write().unwrap();
            //println!("Transposition table size: {} bytes", t_tab.get_size());
            //println!("Transposition table hit/replace/fail rates: {:.4}, {:.4}, {:.4}", t_tab.get_hitrate(), t_tab.get_replacerate(), t_tab.get_insert_failrate());
            t_tab.clear_stats();

            return (Some(res_thread.unwrap().join().unwrap()), [false; 64])
        }
        if self.move_timer.elapsed().as_millis() > self.get_move_time() {
            let _ = self.search_stop_tx.as_mut().unwrap().send(true);
        }
        (None, [false; 64])
    }

    fn handle_click(&mut self, _board: &Board, _click_loc: u8) {
        
    }

    fn handle_opponent_board_update(&mut self, _board: &Board, _mv: Option<&Move>) {
        
    }

    fn get_id(&self) -> &str {
        "IterativeDeepening Negamax v1.0"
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

#[cfg(test)]
mod iter_deep_test {
    use std::time::Instant;

    use crate::{engine::{board::Board, board_serdes::BoardSerDes, chess_move::Move, rules::Rules}, ai::guiplayer::GuiPlayer};

    use super::IterDeepNegamaxPlayer;

    #[test]
    fn mate_in_1_test() {
        let b = Board::from_fen("8/1b1q1kp1/5pNp/p1Qp1P2/5PP1/4r3/PP5P/6K1 w - -".to_string());
        let mut p = IterDeepNegamaxPlayer::new(Some(2));
        let mv = p.get_move(&b).0.unwrap();
        assert_eq!(mv.to_uci(&b), "c5f8");

        let b = Board::from_fen("2r1qrk1/6b1/b2p1pQ1/p4Np1/1p2P3/P2P1R2/3N2PP/1R4K1 w - -".to_string());
        let mut p = IterDeepNegamaxPlayer::new(None);
        let mv = p.get_move(&b).0.unwrap();
        assert_eq!(mv.to_uci(&b), "g6g7");

        let b = Board::from_fen("r4rk1/pp3ppp/2p5/2b3P1/2P1P1n1/PP1p2P1/1B4B1/2RQRK2 b - -".to_string());
        let mut p = IterDeepNegamaxPlayer::new(None);
        let mv = p.get_move(&b).0.unwrap();
        assert_eq!(mv.to_uci(&b), "g4h2");
    }

    #[test]
    fn mate_in_2_test() {
        let mut b = Board::from_fen("5rk1/p1Nr1ppp/1pn3q1/8/5B2/Q1P3P1/P1b2P1P/R3R1K1 w - -".to_string());
        let mut p = IterDeepNegamaxPlayer::new(Some(5));
        let mv = p.get_move(&b).0.unwrap();
        assert_eq!(mv.to_uci(&b), "a3f8");
        b = b.apply_move(&mv);
        b = b.apply_move(&Move::from_uci("g8f8".to_string(), &b));
        let mv = p.get_move(&b).0.unwrap();
        assert_eq!(mv.to_uci(&b), "e1e8");

        let mut b = Board::from_fen("r4rk1/pp2pp1p/3pb1NQ/8/8/1B3P2/P1P2KPP/7q w - -".to_string());
        let mut p = IterDeepNegamaxPlayer::new(Some(5));
        let mv = p.get_move(&b).0.unwrap();
        assert_eq!(mv.to_uci(&b), "g6e7");
        b = b.apply_move(&mv);
        b = b.apply_move(&Move::from_uci("g8h8".to_string(), &b));
        let mv = p.get_move(&b).0.unwrap();
        assert_eq!(mv.to_uci(&b), "h6f6");
    }

    #[test]
    fn mate_in_3_test() {
        let mut b = Board::from_fen("r1bq1rk1/pppp3p/5p1B/4bP1Q/8/8/PP4PP/R5K1 w - -".to_string());
        let mut p = IterDeepNegamaxPlayer::new(Some(5));
        let mv = p.get_move(&b).0.unwrap();
        assert_eq!(mv.to_uci(&b), "h5g4");
        b = b.apply_move(&mv);
        b = b.apply_move(&Move::from_uci("g8f7".to_string(), &b));
        let mv = p.get_move(&b).0.unwrap();
        assert_eq!(mv.to_uci(&b), "g4g7");
        b = b.apply_move(&mv);
        b = b.apply_move(&Move::from_uci("f7e8".to_string(), &b));
        let mv = p.get_move(&b).0.unwrap();
        assert_eq!(mv.to_uci(&b), "g7f8");
    }

    #[test]
    fn under_promotion_test() {
        let mut b = Board::from_fen("8/8/4p2p/6p1/1Pk5/8/r1pQ1K2/8 b - -".to_string());
        let mut p = IterDeepNegamaxPlayer::new(Some(5));
        let mv = p.get_move(&b).0.unwrap();
        assert_eq!(mv.to_uci(&b), "c2c1n");
        b = b.apply_move(&mv);
        b = b.apply_move(&Move::from_uci("f2e3".to_string(), &b));
        let mv = p.get_move(&b).0.unwrap();
        assert_eq!(mv.to_uci(&b), "a2d2");
    }

    #[ignore]
    #[test]
    fn trade_test() {
        // Should be passing, but takes too long. Occasionally test with opt-level 3 maybe
        let mut b = Board::from_fen("2r2rk1/1p5p/p1p3p1/3Pq3/8/1PNQ3R/P1B3P1/6K1 b - -".to_string());
        let mut p = IterDeepNegamaxPlayer::new(Some(7));
        let mv = p.get_move(&b).0.unwrap();
        assert_eq!(mv.to_uci(&b), "e5e1");
        b = b.apply_move(&mv);
        b = b.apply_move(&Move::from_uci("g1h2".to_string(), &b));
        let mv = p.get_move(&b).0.unwrap();
        assert_eq!(mv.to_uci(&b), "f8f1");
        b = b.apply_move(&mv);
        b = b.apply_move(&Move::from_uci("d3f1".to_string(), &b));
        let mv = p.get_move(&b).0.unwrap();
        assert_eq!(mv.to_uci(&b), "e1f1");
    }

    #[test]
    fn refusal_to_mate_test() {
        let b = Board::from_fen("Q7/8/p7/P1Q5/1p6/3k3p/5K1P/1N6 w - - 0 59".to_string());
        let mut p = IterDeepNegamaxPlayer::new(Some(2));
        //p.set_player_time(14127);
        let mv = p.get_move(&b).0.unwrap();
        assert_eq!(mv.to_uci(&b), "a8d5");
    }

    #[test]
    fn hopefully_replicate_blunder() {
        let move_list = vec!["e2e3", "b8c6", "f1e2", "d7d5", "e1f1", "e7e5", "a2a4", "g8f6", "g2g4", "c8e6", "d2d3", "f8c5", "g4g5",
            "f6d7", "h2h3", "d8g5", "h3h4", "g5f5", "d3d4", "e5d4", "e2d3", "f5e5", "g1f3", "d4e3", "f3e5", "d7e5", "f2e3", "e5d3",
            "c2d3", "e8g8", "f1g1", "c6e5", "d1c2", "e5f3", "g1g2", "c5b6", "g2f3", "a8e8", "h1h2", "e6f5", "c2b3", "f5e6", "f3g2",
            "d5d4", "b3b5", "d4e3", "b1c3", "a7a6", "b5h5", "b6d4", "c3b1", "d4b6", "a4a5", "b6d4", "g2h1", "e8d8", "h2c2", "d4f6",
            "c2c7", "d8d3", "h1g1", "d3d4", "c7b7", "d4e4", "b7a7", "e4c4", "b1a3", "c4c6", "h5e2", "f6h4", "c1e3", "h4f6", "e2g2",
            "f8c8", "a1f1", "f6e5", "f1e1", "c6d6", "g2f2", "c8d8", "e3b6", "d6d3", "e1e5", "d3d1", "e5e1", "d1e1", "f2e1", "d8d5",
            "a7a8", "e6c8", "a8c8", "d5d8", "b6d8", "h7h5", "e1e2", "f7f5", "d8h4", "g8f7", "e2e5", "f7g6", "c8h8", "g6f7", "h8c8",
            "f7g6", "c8h8", "g6f7", "h8c8", "f7g6", "c8h8", "g6f7", "h8c8", "f7g6", "c8h8", "g6f7", "h8c8", "f7g6", "c8h8", "g6f7",
            "h8c8", "f7g6", "c8h8", "g6f7", "h8c8", "f7g6", "c8h8", "g6f7", "h8c8", "f7g6", "c8h8", "g6f7", "h8c8", "f7g6", "c8h8",
            "g6f7", "h8c8", "f7g6", "c8h8", "g6f7", "h8c8", "f7g6", "c8h8", "g6f7", "h8c8", "f7g6", "c8h8", "g6f7", "h8c8"];

        let mut b = Board::starting_pos();
        let mut p = IterDeepNegamaxPlayer::new(None);
        let mut p_time = 125000;
        p.set_player_time(p_time);

        for i in 0..move_list.len() {
            let mv = Move::from_uci(move_list[i].to_string(), &b);
            if i % 2 == 1 {
                b = b.apply_move(&mv);
                continue;
            }

            let timer = Instant::now();
            p.set_i_90(i == 90);
            let chosen_mv = p.get_move(&b).0.unwrap();
            p_time -= timer.elapsed().as_millis() as u32;
            p.set_player_time(p_time);
            if chosen_mv.to_uci(&b).ne(move_list[i]) {
                println!("Chosen moves diverged at i={}, expected {} got {}. Forcing game move", i, move_list[i], chosen_mv.to_uci(&b));
            }
            if i == 90 {
                println!("Should have chosen e1e8 for mate here");
            }
            b = b.apply_move(&mv);
        }
    }
}
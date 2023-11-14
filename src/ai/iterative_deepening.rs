use std::{thread::{JoinHandle, self}, sync::{Arc, RwLock, mpsc::{Sender, Receiver, self}}, time::Instant};

use crate::engine::{chess_move::Move, transposition::{TranspositionTable, ValueFlag, TranspositionEntry}, board::Board, rules::Rules, piece::{PieceType, Piece}, board_serdes::BoardSerDes};

use super::guiplayer::GuiPlayer;

pub struct IterDeepNegamaxPlayer {
    remaining_time: u32,
    compute_thread_handle: Option<JoinHandle<Move>>,
    trans_table: Arc<RwLock<TranspositionTable>>,
    search_stop_tx: Option<Sender<bool>>,
    move_timer: Instant,
    force_depth: Option<u8>,
    eval_fn: fn(&Board) -> f32,
}

impl IterDeepNegamaxPlayer {
    #[allow(dead_code)]
    pub fn new(force_depth: Option<u8>, eval_fn: fn(&Board) -> f32) -> Self {
        return IterDeepNegamaxPlayer {
            remaining_time: 12500,
            compute_thread_handle: None,
            trans_table: Arc::new(RwLock::new(TranspositionTable::new(4_000_000_000))),
            search_stop_tx: None,
            move_timer: Instant::now(),
            force_depth,
            eval_fn,
        }
    }

    fn get_thread_clone(&self) -> Self {
        IterDeepNegamaxPlayer {
            remaining_time: self.remaining_time,
            compute_thread_handle: None,
            trans_table: self.trans_table.clone(),
            search_stop_tx: None,
            move_timer: self.move_timer.clone(),
            force_depth: self.force_depth,
            eval_fn: self.eval_fn.clone(),
        }
    }

    fn get_move_time(&self) -> u128 {
        if self.force_depth.is_none() {
            return (self.remaining_time / 28).max(1) as u128;
        } else {
            return u128::MAX;
        }
    }

    fn negamax(&mut self, board: &Board, depth: u8, mut alpha: f32, mut beta: f32,
            stop_rx: &mut Receiver<bool>, root: bool) -> (Option<Move>, f32, bool) {
        let original_alpha = alpha.clone();

        // Search for eval of greater depth, then either assign value if exact,
        // or adjust pruning cutoffs if hashed entry was a cutoff
        // If not of greater depth, store previous best move for sorting
        let mut prev_best_mv: Option<Move> = None;
        {
            let mut t_tab = self.trans_table.write().unwrap();

            // Must detect repitition first. Deep entries from lower repitition/halfmove counts
            // can poison us out of re-evaluating when closer to draw. Generally detect all repetition
            // as draw unless we've been forced into it at the root
            let seen_count = t_tab.get_seen_count(board.get_zobrist());
            if seen_count > 1 || (seen_count == 1 && !root) {
                return (None, 0.0, false);
            }

            let cur_board_opt = t_tab.get(board.get_zobrist());
            if cur_board_opt.is_some() && cur_board_opt.as_ref().unwrap().depth >= depth {
                let entry = cur_board_opt.unwrap();
                match entry.flag {
                    ValueFlag::Exact => {
                        return (entry.best_mv, entry.eval, false);
                    },
                    ValueFlag::LowerBnd => {
                        alpha = alpha.max(entry.eval);
                    },
                    ValueFlag::UpperBnd => {
                        beta = beta.min(entry.eval);
                    },
                }

                if alpha >= beta && (!root || entry.best_mv.is_some()) {
                    return (entry.best_mv, entry.eval, false);
                }
            } else if cur_board_opt.is_some() {
                prev_best_mv = cur_board_opt.unwrap().best_mv;
            }
        }


        let mut mv_a = [None; 218];
        let moves = Rules::get_all_moves(board, &mut mv_a);
        if moves.is_empty() {
            if Rules::is_in_check(&board) {
                return (None, f32::NEG_INFINITY, false);
            }
            return (None, 0.0, false);
        }
        if board.get_halfmove_clock() > 100 {
            return (None, 0.0, false);
        }
        // If depth is reached or game is over, return board value directly
        if depth == 0 {
            let (eval, stopped) = self.quiesce(board, alpha, beta, u8::MAX, stop_rx);
            return (None, eval, stopped);
            //return (None, (self.eval_fn)(board), stop_rx.try_recv().is_ok());
        }


        // Generate next boards and order
        let mut future_boards: Box<[(Board, &Move, f32)]> = moves.iter().map(|mv| -> (Board, &Move, f32) {
            let fut_board = board.apply_move(mv.as_ref().unwrap());
            let eval;
            if prev_best_mv.is_some() && prev_best_mv.as_ref().unwrap().eq(mv.as_ref().unwrap()) {
                // Always take previous best move as first. Sometimes not recognized as best if results in checkmate or stalemate.
                // Anything that doesn't write new entry
                eval = f32::NEG_INFINITY;
            } else if depth > 1 {
                let mut t_tab = self.trans_table.write().unwrap();
                let trans_entry = t_tab.get(fut_board.get_zobrist());
                if trans_entry.is_none() {
                    eval = (self.eval_fn)(&fut_board) + 10.0;
                } else {
                    eval = trans_entry.unwrap().eval;
                }
            } else {
                eval = -1.0 * Self::evaluate_move(&board, mv.as_ref().unwrap());
            }
            (fut_board, mv.as_ref().unwrap(), eval)
        }).collect();

        // Explore down tree and make cutoffs. First add root pos to repetition table
        let mut value = f32::NEG_INFINITY;
        let mut best_mv_ind = 0;
        {
            let mut t_tab = self.trans_table.write().unwrap();
            t_tab.record_seen_position(board.get_zobrist());
        }
        for i in 0..future_boards.len() {
            // Selection sort the next best value
            let mut best_ind = i;
            let mut best_val = future_boards[i].2;
            for swap_i in (i+1)..future_boards.len() {
                if future_boards[swap_i].2 < best_val {
                    best_ind = swap_i;
                    best_val = future_boards[swap_i].2;
                }
            }
            future_boards.swap(i, best_ind);

            let future_board = &future_boards[i];
            let (_, mut new_val, stopped) = self.negamax(&future_board.0, depth - 1, -1.0 * beta, -1.0 * alpha, stop_rx, false);
            new_val *= -1.0;

            // Downstream results are incomplete. Cannot finish move update if stopped
            if stopped {
                {
                    let mut t_tab = self.trans_table.write().unwrap();
                    t_tab.unsee_position(board.get_zobrist());
                }

                // Check out at least a couple candidates, otherwise search hasn't given new info anyway
                if i > 3 {
                    return (Some(future_boards[best_mv_ind].1.clone()), value, true)
                }
                return (None, 0.0, true)
            }

            if new_val > value {
                value = new_val;
                best_mv_ind = i;
            }

            alpha = alpha.max(value);
            if alpha >= beta {
                break;
            }
        }

        {
            let mut t_tab = self.trans_table.write().unwrap();
            t_tab.unsee_position(board.get_zobrist());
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
        let mut t_tab = self.trans_table.write().unwrap();
        let _insert_success = t_tab.insert(new_entry);

        (Some(best_mv.clone()), value, false)
    }

    fn quiesce(&self, board: &Board, mut alpha: f32, beta: f32, depth: u8, stop_rx: &mut Receiver<bool>) -> (f32, bool) {

        //let mut mate_pos = false;
        //if board.to_fen().eq("1r4k1/p4p2/6p1/1p3p1p/3P4/1P1K2P1/P2qrPBP/R6R w - - 3 31") {
        //    println!("Quiescing mate pos");
        //    mate_pos = true;
        //}

        let stand_pat = (self.eval_fn)(board);
        if stand_pat >= beta {
            //if mate_pos {
            //    println!("Returning stand pat cutoff with beta {} and stand pat {}", beta, stand_pat);
            //}
            return (beta, false);
        }
        alpha = alpha.max(stand_pat);

        // TODO: Special move gen for capture/promotion moves
        let mut mv_a = [None; 218];
        let mvs = Rules::get_all_moves(board, &mut mv_a);
        if mvs.is_empty() {
            if Rules::is_in_check(&board) {
                return (f32::NEG_INFINITY, false);
            }
            return (0.0, false);
        }

        let mut captures: Box<[(&Move, f32)]> = mvs.iter().filter(|mv_opt| -> bool {
            let mv = mv_opt.as_ref().unwrap();
            let is_promoting = mv.promote_to != PieceType::None;
            let taking_piece = board.get_piece_at_index(mv.to_loc_index);
            if taking_piece.is_none() && !is_promoting {
                return false;
            }

            let move_eval = Self::evaluate_move(board, &mv);
            if move_eval < -0.4 {
                return false;
            }

            let delta = stand_pat + 2.1 / 103.0 + 
                if is_promoting {(Piece::get_piece_type_val(mv.promote_to) + 9.0) / 103.0} else
                {Piece::get_piece_type_val(taking_piece.get_piece_type()) / 103.0};
            if delta < alpha {
                return false;
            }
            return true
        }).map(|mv_opt| -> (&Move, f32) {
            let mv = mv_opt.as_ref().unwrap();
            let move_eval = Self::evaluate_move(board, &mv);
            (&mv, move_eval)
        }).collect();

        for i in 0..captures.len() {
            // Selection sort the next best value
            let mut best_ind = i;
            let mut best_val = captures[i].1;
            for swap_i in (i+1)..captures.len() {
                if captures[swap_i].1 > best_val {
                    best_ind = swap_i;
                    best_val = captures[swap_i].1;
                }
            }
            captures.swap(i, best_ind);

            let b_next = board.apply_move(captures[i].0);
            let (val, stopped) = self.quiesce(&b_next, -1.0 * beta, -1.0 * alpha, depth - 1, stop_rx);

            if stopped {
                return (stand_pat, true);
            }

            if -1.0 * val >= beta {
                return (beta, false);
            }
            alpha = alpha.max(-1.0 * val);
        }
        (alpha, stop_rx.try_recv().is_ok())
    }

    fn evaluate_move(board: &Board, mv: &Move) -> f32 {
        let taking_piece = board.get_piece_at_index(mv.to_loc_index);
        let moving_piece = board.get_piece_at_index(board.get_piece_loc_by_index(mv.moving_piece_index));
        if !taking_piece.is_none() {
            return (taking_piece.get_piece_val() - (0.5 * moving_piece.get_piece_val())).floor();
        } else if mv.promote_to != PieceType::None {
            return 0.7 * Piece::get_piece_type_val(mv.promote_to);
        }
        -1.0
    }


    fn iteratively_deepen(&mut self, board: &Board, mut stop_rx: Receiver<bool>, force_depth: Option<u8>) -> Move {
        let mut best_mv_val: (Option<Move>, f32) = (None, f32::NEG_INFINITY);
        for search_depth in 1..100 {
            let (mv, val, stopped) = self.negamax(board, search_depth, f32::NEG_INFINITY, f32::INFINITY, &mut stop_rx, true);
            if stopped {
                //println!("Stopped during search depth of {}", search_depth);
                if mv.is_some() && val > best_mv_val.1 {
                    return mv.unwrap();
                } else {
                    return best_mv_val.0.unwrap();
                }
            }
            best_mv_val = (mv, val);
            if val == f32::INFINITY {
                // A deeper forced checkmate cannot beat current checkmate. In fact, its worse.
                // But stored deeper TT values can poison us out of finding mate in later searches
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
            let mut thread_player = self.get_thread_clone();
            let (s_tx, s_rx) = mpsc::channel();
            self.search_stop_tx = Some(s_tx);
            self.compute_thread_handle = Some(thread::spawn(move || thread_player.iteratively_deepen(&b, s_rx, fd)));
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

            let mv = res_thread.unwrap().join().unwrap();

            return (Some(mv), [false; 64])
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

    fn try_stop_search(&mut self) -> bool {
        if self.search_stop_tx.is_none() {
            return false;
        }
        let _ = self.search_stop_tx.as_mut().unwrap().send(true);
        true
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

#[cfg(test)]
mod iter_deep_test {
    use crate::{engine::{board::Board, board_serdes::BoardSerDes, chess_move::Move}, ai::{guiplayer::GuiPlayer, eval::eval_board}};

    use super::IterDeepNegamaxPlayer;

    #[test]
    fn mate_in_1_test() {
        let b = Board::from_fen("8/1b1q1kp1/5pNp/p1Qp1P2/5PP1/4r3/PP5P/6K1 w - -".to_string());
        let mut p = IterDeepNegamaxPlayer::new(Some(2), eval_board);
        let mv = p.get_move(&b).0.unwrap();
        assert_eq!(mv.to_uci(&b), "c5f8");

        let b = Board::from_fen("2r1qrk1/6b1/b2p1pQ1/p4Np1/1p2P3/P2P1R2/3N2PP/1R4K1 w - -".to_string());
        let mut p = IterDeepNegamaxPlayer::new(None, eval_board);
        let mv = p.get_move(&b).0.unwrap();
        assert_eq!(mv.to_uci(&b), "g6g7");

        let b = Board::from_fen("r4rk1/pp3ppp/2p5/2b3P1/2P1P1n1/PP1p2P1/1B4B1/2RQRK2 b - -".to_string());
        let mut p = IterDeepNegamaxPlayer::new(None, eval_board);
        let mv = p.get_move(&b).0.unwrap();
        assert_eq!(mv.to_uci(&b), "g4h2");
    }

    #[test]
    fn mate_in_2_test() {
        let mut b = Board::from_fen("5rk1/p1Nr1ppp/1pn3q1/8/5B2/Q1P3P1/P1b2P1P/R3R1K1 w - -".to_string());
        let mut p = IterDeepNegamaxPlayer::new(Some(5), eval_board);
        let mv = p.get_move(&b).0.unwrap();
        assert_eq!(mv.to_uci(&b), "a3f8");
        b = b.apply_move(&mv);
        b = b.apply_move(&Move::from_uci("g8f8".to_string(), &b));
        let mv = p.get_move(&b).0.unwrap();
        assert_eq!(mv.to_uci(&b), "e1e8");

        let mut b = Board::from_fen("r4rk1/pp2pp1p/3pb1NQ/8/8/1B3P2/P1P2KPP/7q w - -".to_string());
        let mut p = IterDeepNegamaxPlayer::new(Some(5), eval_board);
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
        let mut p = IterDeepNegamaxPlayer::new(Some(5), eval_board);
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
        let mut p = IterDeepNegamaxPlayer::new(Some(5), eval_board);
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
        let mut p = IterDeepNegamaxPlayer::new(Some(7), eval_board);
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
        let mut p = IterDeepNegamaxPlayer::new(Some(2), eval_board);
        //p.set_player_time(14127);
        let mv = p.get_move(&b).0.unwrap();
        assert_eq!(mv.to_uci(&b), "a8d5");
    }

    #[test]
    fn quiescence_test() {
        let b = Board::from_fen("4r1k1/4nppp/2b5/1r2N3/5P2/3Q4/6PP/5RK1 w - - 0 1".to_string());
        let mut p = IterDeepNegamaxPlayer::new(Some(1), eval_board);

        let mv = p.get_move(&b).0.unwrap();
        assert_eq!(mv.to_uci(&b), "e5c6");
    }

    #[test]
    fn apparent_blunder_test() {
        let b = Board::from_fen("1r2r1k1/p4p2/6p1/1p3p1p/3b4/qPn1P1P1/P1K2PBP/R6R w - - 0 28".to_string());
        let mut p = IterDeepNegamaxPlayer::new(Some(6), eval_board);

        let mv = p.get_move(&b).0.unwrap();
        println!("{}", mv.to_uci(&b));
    }

    #[ignore]
    #[test]
    fn willingness_to_draw_test() {
        let mv_list = vec!["a5a8", "b6c7", "a8a6", "c7d7", "a6a7", "d7c6", "a7a6", "c6d7", "a6a7", "d7c6", "a7a6", "c6d7"];

        let mut b = Board::from_fen("8/8/1k2p3/R4n1r/1Bp2P2/P1P2K2/5P2/8 w - - 5 45".to_string());
        let mut p = IterDeepNegamaxPlayer::new(None, eval_board);
        p.set_player_time(32000);

        for i in 0..mv_list.len() {
            let actual_mv = mv_list[i];
            if i % 2 == 1 {
                p.update_game_history(b.get_zobrist());
                b = b.apply_move(&Move::from_uci(actual_mv.to_string(), &b));
                continue;
            }
            println!("Searching move {}", i);
            let mv = p.get_move(&b).0.unwrap();
            if i == mv_list.len() - 2 {
                //assert_ne!(mv.to_uci(&b), mv_list[i]);
                let tt = p.trans_table.write().unwrap();
                println!("Seen pos: {}", tt.get_seen_count(Board::from_fen("8/3k4/R3p3/5n1r/1Bp2P2/P1P2K2/5P2/8 w - - 17 51".to_string()).get_zobrist()));
                println!("Game: {}, now: {}", mv_list[i], mv.to_uci(&b));
            }
            p.update_game_history(b.get_zobrist());
            b = b.apply_move(&Move::from_uci(actual_mv.to_string(), &b));
        }
        let tt = p.trans_table.write().unwrap();
        println!("Seen pos: {}", tt.get_seen_count(Board::from_fen("8/3k4/R3p3/5n1r/1Bp2P2/P1P2K2/5P2/8 w - - 17 51".to_string()).get_zobrist()));
    }
}
use std::time::Instant;

mod ai;
mod engine;

use ai::eval::eval_board;
#[allow(unused_imports)]
use ai::{negamax::ABTransGuiPlayer, iterative_deepening::IterDeepNegamaxPlayer};
use engine::{transposition::TranspositionTable, magic_bitboards::MagicBoards};
use nannou::rand::{self, Rng};

#[allow(unused_imports)]
use crate::ai::{minimax::MiniMaxGuiPlayer, guiplayer::GuiPlayer, negamax::ABGuiPlayer, localuci::LocalUciPlayer};

use crate::engine::{rules::Rules, board::Board, piece::PieceColor, board_serdes::BoardSerDes};

fn main() {
    let _ = MagicBoards::get_magic_boards();
    compare_ai_vs();
}

#[allow(dead_code)]
pub fn compare_ai_vs() {
    let mut p1_wins = 0;
    let mut p2_wins = 0;
    let mut draws: i32 = 0;

    let timer = Instant::now();
    let mut tot_moves = 0;

    let n_games = 100;
    for _ in 0..n_games {
        let (mut outcome, tot_turns, flip_color) = run_game_vs();
        if flip_color {
            outcome *= -1;
        }
        tot_moves += tot_turns * 2;
        if outcome.abs() == 2 {
            draws += 1;
            println!("Draw");
        } else if outcome == -1 {
            p1_wins += 1;
            println!("Player 1 wins");
        } else if outcome == 1 {
            p2_wins += 1;
            println!("Player 2 wins");
        }
    }
    println!("===== Series Finished ======");
    println!("Player 1 won {} times", p1_wins);
    println!("Player 2 won {} times", p2_wins);
    println!("Drew {} times", draws);
    println!("Avg time per move: {:.2}", timer.elapsed().as_secs_f64() / tot_moves as f64);
    println!("Avg time per game: {:.2}", timer.elapsed().as_secs_f64() / n_games as f64);
    println!("Avg plies per game: {:.2}", tot_moves as f64 / n_games as f64);
}

pub fn run_game_vs() -> (i8, u16, bool) {
    // Player 1
    let mut white_player: Box<dyn GuiPlayer> = Box::new(IterDeepNegamaxPlayer::new(None, eval_board));

    // Player 2
    //let mut black_player = LocalUciPlayer::new("/home/zack/Desktop/megalodon/build/Megalodon");
    let mut black_player: Box<dyn GuiPlayer> = Box::new(LocalUciPlayer::new("stockfish"));
    //let mut black_player: Box<dyn GuiPlayer> = Box::new(MiniMaxGuiPlayer::new());
    

    let mut rng = rand::thread_rng();
    let color_sel: usize = rng.gen_range(0..100);
    if color_sel % 2 == 0 {
        (black_player, white_player) = (white_player, black_player);
    }

    let mut w_time = 125000;
    let mut b_time = 125000;
    let mut move_timer = Instant::now();
    white_player.set_player_time(w_time as u32);
    black_player.set_player_time(b_time as u32);
    
    let mut board = Board::starting_pos();
    white_player.handle_opponent_board_update(&board, None);

    let mut repetition_table = TranspositionTable::new(0);

    while Rules::get_has_won(&board) == 0 {
        if board.get_player_turn() == PieceColor::White {
            let (mv, _) = white_player.poll_get_move_async(&board);
            if mv.is_some() {
                white_player.update_game_history(board.get_zobrist());
                black_player.update_game_history(board.get_zobrist());
                board = board.apply_move(mv.as_ref().unwrap());
                repetition_table.record_seen_position(board.get_zobrist());
                if repetition_table.get_seen_count(board.get_zobrist()) > 2 {
                    return (-2, board.get_fullmove_clock(), color_sel % 2 == 0);
                }

                black_player.handle_opponent_board_update(&board, mv.as_ref());
                let m_time = move_timer.elapsed().as_millis();
                if m_time > w_time {
                    println!("Timed out");
                    return (1, board.get_fullmove_clock(), color_sel % 2 == 0);
                }
                w_time -= m_time;
                if color_sel % 2 == 0 {
                    println!("Player 2 moved in {} millis", m_time);
                } else {
                    println!("Player 1 moved in {} millis", m_time);
                }
                white_player.set_player_time(w_time as u32);
                move_timer = Instant::now();
            }
        } else {
            let (mv, _) = black_player.poll_get_move_async(&board);
            if mv.is_some() {
                white_player.update_game_history(board.get_zobrist());
                black_player.update_game_history(board.get_zobrist());
                board = board.apply_move(mv.as_ref().unwrap());
                repetition_table.record_seen_position(board.get_zobrist());
                if repetition_table.get_seen_count(board.get_zobrist()) > 2 {
                    return (-2, board.get_fullmove_clock(), color_sel % 2 == 0);
                }

                white_player.handle_opponent_board_update(&board, mv.as_ref());
                let m_time = move_timer.elapsed().as_millis();
                if m_time > b_time {
                    println!("Timed out");
                    return (-1, board.get_fullmove_clock(), color_sel % 2 == 0);
                }
                b_time -= m_time;
                if color_sel % 2 == 0 {
                    println!("Player 1 moved in {} millis", m_time);
                } else {
                    println!("Player 2 moved in {} millis", m_time);
                }
                black_player.set_player_time(b_time as u32);
                move_timer = Instant::now();
            }
        }
    }
    white_player.close();
    black_player.close();
    (Rules::get_has_won(&board), board.get_fullmove_clock(), color_sel % 2 == 0)
}
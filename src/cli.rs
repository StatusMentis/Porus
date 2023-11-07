use std::time::Instant;

mod ai;
mod engine;

#[allow(unused_imports)]
use ai::{negamax::ABTransGuiPlayer, iterative_deepening::IterDeepNegamaxPlayer};
use engine::chess_move::Move;
use nannou::rand::{self, Rng};

#[allow(unused_imports)]
use crate::ai::{minimax::MiniMaxGuiPlayer, guiplayer::GuiPlayer, negamax::ABGuiPlayer, localuci::LocalUciPlayer};

use crate::engine::{rules::Rules, board::Board, piece::PieceColor, board_serdes::BoardSerDes};

fn main() {
    compare_ai_vs();
}

#[allow(dead_code)]
pub fn compare_ai_parallel() {
    let (p1_time, p2_time, fullmove_clock) = run_game_parallel();
    println!("Player 1 avg nanos per turn: {}", p1_time as f64 / (fullmove_clock * 2) as f64);
    println!("Player 2 avg nanos per turn: {}", p2_time as f64 / (fullmove_clock * 2) as f64);
}

#[allow(dead_code)]
pub fn run_game_parallel() -> (u128, u128, u16) {
    // Player 1
    let mut player_1: Box<dyn GuiPlayer> = Box::new(ABGuiPlayer::new());
    // Player 1
    let mut player_2: Box<dyn GuiPlayer> = Box::new(IterDeepNegamaxPlayer::new(Some(6)));

    let mut p1mv_timer = Instant::now();
    let mut p2mv_timer = Instant::now();
    player_1.set_player_time(2000000);
    player_2.set_player_time(2000000);
    
    let mut board = Board::starting_pos();
    player_1.handle_opponent_board_update(&board, None);
    player_2.handle_opponent_board_update(&board, None);

    let mut p1mv: Option<Move> = None;
    let mut p2mv: Option<Move> = None;

    let mut p1_time = 0;
    let mut p2_time = 0;

    let mut turn_count = 0;

    while Rules::get_has_won(&board) == 0 {
        if turn_count > 15 {
            break;
        }
        if p1mv.is_none() {
            (p1mv, _) = player_1.poll_get_move_async(&board);
            p1_time += p1mv_timer.elapsed().as_nanos();
            p1mv_timer = Instant::now();

        }
        if p2mv.is_none() {
            (p2mv, _) = player_2.poll_get_move_async(&board);
            p2_time += p2mv_timer.elapsed().as_nanos();
            p2mv_timer = Instant::now();
        }
        if p1mv.is_some() && p2mv.is_some() {
            board = board.apply_move(p1mv.as_ref().unwrap());
            player_1.handle_opponent_board_update(&board, p1mv.as_ref());
            player_1.handle_opponent_board_update(&board, p1mv.as_ref());

            p1mv_timer = Instant::now();
            p1mv = None;
            p2mv_timer = Instant::now();
            p2mv = None;
            turn_count += 1;
        }
    }
    player_1.close();
    player_2.close();
    (p1_time, p2_time, board.get_fullmove_clock())
}

#[allow(dead_code)]
pub fn compare_ai_vs() {
    let mut p1_wins = 0;
    let mut p2_wins = 0;
    let mut draws: i32 = 0;

    let timer = Instant::now();
    let mut tot_moves = 0;

    let n_games = 10;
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
    let mut white_player: Box<dyn GuiPlayer> = Box::new(IterDeepNegamaxPlayer::new(None));

    // Player 2
    //let mut black_player = LocalUciPlayer::new("/home/zack/Desktop/megalodon/build/Megalodon");
    let mut black_player: Box<dyn GuiPlayer> = Box::new(LocalUciPlayer::new("/home/zack/Desktop/megalodon/build/Megalodon"));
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

    while Rules::get_has_won(&board) == 0 {
        if board.get_player_turn() == PieceColor::White {
            let (mv, _) = white_player.poll_get_move_async(&board);
            if mv.is_some() {
                board = board.apply_move(mv.as_ref().unwrap());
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
                board = board.apply_move(mv.as_ref().unwrap());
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
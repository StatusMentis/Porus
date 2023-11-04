use std::time::Instant;

mod ai;
mod engine;

use nannou::rand::{self, Rng};

#[allow(unused_imports)]
use crate::ai::player::{MiniMaxGuiPlayer, GuiPlayer, ABGuiPlayer, LocalUciPlayer};

use crate::engine::{rules::Rules, board::Board, piece::PieceColor, board_serdes::BoardSerDes};

fn main() {
    compare_ai();
}

// Games

#[allow(dead_code)]
pub fn compare_ai() {
    let mut p1_wins = 0;
    let mut p2_wins = 0;
    let mut draws: i32 = 0;

    let timer = Instant::now();
    let mut tot_moves = 0;

    let n_games = 500;
    for _ in 0..n_games {
        let (mut outcome, tot_turns, flip_color) = run_game();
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

pub fn run_game() -> (i8, u16, bool) {
    // Player 1
    let mut white_player: Box<dyn GuiPlayer> = Box::new(ABGuiPlayer::new());

    // Player 2
    //let mut black_player = LocalUciPlayer::new("/home/zack/Desktop/megalodon/build/Megalodon");
    let mut black_player: Box<dyn GuiPlayer> = Box::new(LocalUciPlayer::new("/home/zack/Desktop/PurplePanda/PurplePanda.exe"));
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
                    return (1, board.get_fullmove_clock(), color_sel % 2 == 0);
                }
                w_time -= m_time;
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
                    return (-1, board.get_fullmove_clock(), color_sel % 2 == 0);
                }
                b_time -= m_time;
                black_player.set_player_time(b_time as u32);
                move_timer = Instant::now();
            }
        }
    }
    white_player.close();
    black_player.close();
    (Rules::get_has_won(&board), board.get_fullmove_clock(), color_sel % 2 == 0)
}

// PERFT

#[allow(dead_code)]
fn benchmark() {
    let now = Instant::now();
    let b = Board::from_fen("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1".to_string());

    let node_total = perft_bulk(b, 6);
    println!("Found {} nodes in {:.2?}", node_total, now.elapsed());
}

#[allow(dead_code)]
fn perft(board: Board, depth: u8) -> u64 {
    if depth == 0 {
        return 1;
    }

    let mut downstream_nodes = 0;
    for mv in Rules::get_all_moves(&board) {
        //if depth == 1 {
        //print!("Move piece {} at {} to {}: ", board.get_piece_at_index(board.get_piece_loc_by_index(mv.moving_piece_index)).get_string(),
        //    board.get_piece_loc_by_index(mv.moving_piece_index), mv.to_loc_index);
        //}
        let next_board = board.apply_move(&mv);
        let descendents = perft(next_board, depth - 1);
        downstream_nodes += descendents;
        //if depth == 1 {
        //    println!("{}", descendents);
        //}
    }
    downstream_nodes
}

#[allow(dead_code)]
fn perft_bulk(board: Board, depth: u8) -> u64 {
    let moves = Rules::get_all_moves(&board);

    if depth == 1 {
        return moves.len() as u64;
    }

    let mut downstream_nodes = 0;
    for mv in moves {
        let next_board = board.apply_move(&mv);
        downstream_nodes += perft_bulk(next_board, depth - 1);
    }
    downstream_nodes
}
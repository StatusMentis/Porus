
use std::time::Instant;

use board::Board;
use board_serdes::BoardSerDes;
use cli::run_game;
use gui::GuiBuilder;
use rules::Rules;

mod board;
mod board_serdes;
mod bitboard;
mod piece;
mod gui;
mod cli;
mod rules;
mod r#move;
mod player;

fn main() {
    //loop {
    //    run_game();
    //}
    GuiBuilder::make_gui();
    //benchmark();
}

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



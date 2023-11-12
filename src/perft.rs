
mod ai;
mod engine;

use std::time::Instant;

use crate::{engine::{board::Board, board_serdes::BoardSerDes, rules::Rules, magic_bitboards::MagicBoards}, ai::{iterative_deepening::IterDeepNegamaxPlayer, guiplayer::GuiPlayer, eval::eval_board}};

fn main() {
    // Pre-load magic bitboards
    _ = MagicBoards::get_magic_boards();

    search_bench();

    println!();

    bulk_bench();

    println!();
    
    non_bulk_bench();
}

fn search_bench() {
    let mut player = IterDeepNegamaxPlayer::new(None, eval_board);
    println!("Running search perft sequence on player {}", player.get_id());
    let search_timer = Instant::now();
    
    // Startpos
    println!("Running forced-depth search (8) for rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1");
    player = IterDeepNegamaxPlayer::new(Some(8), eval_board);
    //player.force_depth(Some(7));
    let b = Board::starting_pos();
    let instance_timer = Instant::now();
    let _ = player.get_move(&b);
    println!("Search depth of 8 in {:.2?}", instance_timer.elapsed());

    println!("Running forced-depth search (8) for r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq -");
    let b = Board::from_fen("r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq -".to_string());
    player = IterDeepNegamaxPlayer::new(Some(8), eval_board);
    //player.force_depth(Some(7));
    let instance_timer = Instant::now();
    let _ = player.get_move(&b);
    println!("Search depth of 8 in {:.2?}", instance_timer.elapsed());

    println!("Running forced-depth search (12) for 8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8 w - -");
    let b = Board::from_fen("8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8 w - -".to_string());
    player = IterDeepNegamaxPlayer::new(Some(12), eval_board);
    //player.force_depth(Some(7));
    let instance_timer = Instant::now();
    let _ = player.get_move(&b);
    println!("Search depth of 12 in {:.2?}", instance_timer.elapsed());

    println!("Running forced-depth search (9) for r3k2r/Pppp1ppp/1b3nbN/nP6/BBP1P3/q4N2/Pp1P2PP/R2Q1RK1 w kq - 0 1");
    let b = Board::from_fen("r3k2r/Pppp1ppp/1b3nbN/nP6/BBP1P3/q4N2/Pp1P2PP/R2Q1RK1 w kq - 0 1".to_string());
    player = IterDeepNegamaxPlayer::new(Some(9), eval_board);
    //player.force_depth(Some(7));
    let instance_timer = Instant::now();
    let _ = player.get_move(&b);
    println!("Search depth of 9 in {:.2?}", instance_timer.elapsed());

    println!("Running forced-depth search (8) for rnbq1k1r/pp1Pbppp/2p5/8/2B5/8/PPP1NnPP/RNBQK2R w KQ - 1 8");
    let b = Board::from_fen("rnbq1k1r/pp1Pbppp/2p5/8/2B5/8/PPP1NnPP/RNBQK2R w KQ - 1 8".to_string());
    player = IterDeepNegamaxPlayer::new(Some(8), eval_board);
    //player.force_depth(Some(7));
    let instance_timer = Instant::now();
    let _ = player.get_move(&b);
    println!("Search depth of 8 in {:.2?}", instance_timer.elapsed());

    println!();
    println!("Search perft finished in {:.2?}", search_timer.elapsed());
}

fn bulk_bench() {
    println!("Running bulk perft sequence...");
    let bulk_timer = Instant::now();
    let mut total_nodes = 0;

    // Startpos
    println!("Running bulk_perft(6) for rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1");
    let b = Board::starting_pos();
    let instance_timer = Instant::now();
    let instance_res = bulk_perft(b, 6);
    assert_eq!(instance_res, 119060324);
    total_nodes += instance_res;
    println!("Found {} nodes in {:.2?}, at {:.2} nodes per second", instance_res, instance_timer.elapsed(),
        instance_res as f64 / instance_timer.elapsed().as_secs_f64());


    println!("Running bulk_perft(5) for r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq -");
    let b = Board::from_fen("r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq -".to_string());
    let instance_timer = Instant::now();
    let instance_res = bulk_perft(b, 5);
    assert_eq!(instance_res, 193690690);
    total_nodes += instance_res;
    println!("Found {} nodes in {:.2?}, at {:.2} nodes per second", instance_res, instance_timer.elapsed(),
        instance_res as f64 / instance_timer.elapsed().as_secs_f64());

    println!("Running bulk_perft(7) for 8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8 w - -");
    let b = Board::from_fen("8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8 w - -".to_string());
    let instance_timer = Instant::now();
    let instance_res = bulk_perft(b, 7);
    assert_eq!(instance_res, 178633661);
    total_nodes += instance_res;
    println!("Found {} nodes in {:.2?}, at {:.2} nodes per second", instance_res, instance_timer.elapsed(),
        instance_res as f64 / instance_timer.elapsed().as_secs_f64());

    println!("Running bulk_perft(6) for r3k2r/Pppp1ppp/1b3nbN/nP6/BBP1P3/q4N2/Pp1P2PP/R2Q1RK1 w kq - 0 1");
    let b = Board::from_fen("r3k2r/Pppp1ppp/1b3nbN/nP6/BBP1P3/q4N2/Pp1P2PP/R2Q1RK1 w kq - 0 1".to_string());
    let instance_timer = Instant::now();
    let instance_res = bulk_perft(b, 6);
    assert_eq!(instance_res, 706045033);
    total_nodes += instance_res;
    println!("Found {} nodes in {:.2?}, at {:.2} nodes per second", instance_res, instance_timer.elapsed(),
        instance_res as f64 / instance_timer.elapsed().as_secs_f64());

    println!("Running bulk_perft(5) for rnbq1k1r/pp1Pbppp/2p5/8/2B5/8/PPP1NnPP/RNBQK2R w KQ - 1 8");
    let b = Board::from_fen("rnbq1k1r/pp1Pbppp/2p5/8/2B5/8/PPP1NnPP/RNBQK2R w KQ - 1 8".to_string());
    let instance_timer = Instant::now();
    let instance_res = bulk_perft(b, 5);
    assert_eq!(instance_res, 89941194);
    total_nodes += instance_res;
    println!("Found {} nodes in {:.2?}, at {:.2} nodes per second", instance_res, instance_timer.elapsed(),
        instance_res as f64 / instance_timer.elapsed().as_secs_f64());

    println!();
    println!("Bulk perft finished in {:.2?}", bulk_timer.elapsed());
    println!("Average bulk nodes-per-second of {:.2}", total_nodes as f64 / bulk_timer.elapsed().as_secs_f64());
}

fn non_bulk_bench() {
    println!("Running non-bulk perft sequence...");
    let non_bulk_timer = Instant::now();
    let mut total_nodes = 0;

    // Startpos
    println!("Running perft(5) for rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1");
    let b = Board::starting_pos();
    let instance_timer = Instant::now();
    let instance_res = perft(b, 5);
    total_nodes += instance_res;
    println!("Found {} nodes in {:.2?}, at {:.2} nodes per second", instance_res, instance_timer.elapsed(),
        instance_res as f64 / instance_timer.elapsed().as_secs_f64());


    println!("Running perft(4) for r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq -");
    let b = Board::from_fen("r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq -".to_string());
    let instance_timer = Instant::now();
    let instance_res = perft(b, 4);
    total_nodes += instance_res;
    println!("Found {} nodes in {:.2?}, at {:.2} nodes per second", instance_res, instance_timer.elapsed(),
        instance_res as f64 / instance_timer.elapsed().as_secs_f64());

    println!("Running perft(6) for 8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8 w - -");
    let b = Board::from_fen("8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8 w - -".to_string());
    let instance_timer = Instant::now();
    let instance_res = perft(b, 6);
    total_nodes += instance_res;
    println!("Found {} nodes in {:.2?}, at {:.2} nodes per second", instance_res, instance_timer.elapsed(),
        instance_res as f64 / instance_timer.elapsed().as_secs_f64());

    println!("Running perft(5) for r3k2r/Pppp1ppp/1b3nbN/nP6/BBP1P3/q4N2/Pp1P2PP/R2Q1RK1 w kq - 0 1");
    let b = Board::from_fen("r3k2r/Pppp1ppp/1b3nbN/nP6/BBP1P3/q4N2/Pp1P2PP/R2Q1RK1 w kq - 0 1".to_string());
    let instance_timer = Instant::now();
    let instance_res = perft(b, 5);
    total_nodes += instance_res;
    println!("Found {} nodes in {:.2?}, at {:.2} nodes per second", instance_res, instance_timer.elapsed(),
        instance_res as f64 / instance_timer.elapsed().as_secs_f64());

    println!("Running perft(5) for rnbq1k1r/pp1Pbppp/2p5/8/2B5/8/PPP1NnPP/RNBQK2R w KQ - 1 8");
    let b = Board::from_fen("rnbq1k1r/pp1Pbppp/2p5/8/2B5/8/PPP1NnPP/RNBQK2R w KQ - 1 8".to_string());
    let instance_timer = Instant::now();
    let instance_res = perft(b, 5);
    total_nodes += instance_res;
    println!("Found {} nodes in {:.2?}, at {:.2} nodes per second", instance_res, instance_timer.elapsed(),
        instance_res as f64 / instance_timer.elapsed().as_secs_f64());

    println!();
    println!("Non-bulk perft finished in {:.2?}", non_bulk_timer.elapsed());
    println!("Average non-bulk nodes-per-second of {:.2}", total_nodes as f64 / non_bulk_timer.elapsed().as_secs_f64());
}

#[allow(dead_code)]
fn perft(board: Board, depth: u8) -> u64 {
    if depth == 0 {
        return 1;
    }

    let mut downstream_nodes = 0;
    let mut mv_a = [None; 218];
    for mv in Rules::get_all_moves(&board, &mut mv_a).iter() {
        //if depth == 1 {
        //print!("Move piece {} at {} to {}: ", board.get_piece_at_index(board.get_piece_loc_by_index(mv.moving_piece_index)).get_string(),
        //    board.get_piece_loc_by_index(mv.moving_piece_index), mv.to_loc_index);
        //}
        let next_board = board.apply_move(mv.as_ref().unwrap());
        let descendents = perft(next_board, depth - 1);
        downstream_nodes += descendents;
        //if depth == 1 {
        //    println!("{}", descendents);
        //}
    }
    downstream_nodes
}

#[allow(dead_code)]
fn bulk_perft(board: Board, depth: u8) -> u64 {
    let mut mv_a = [None; 218];
    let moves = Rules::get_all_moves(&board, &mut mv_a);

    if depth == 1 {
        return moves.len() as u64;
    }

    let mut downstream_nodes = 0;
    for mv in moves.iter() {
        let next_board = board.apply_move(mv.as_ref().unwrap());
        downstream_nodes += bulk_perft(next_board, depth - 1);
    }
    downstream_nodes
}
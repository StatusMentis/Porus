use std::{sync::mpsc, collections::VecDeque, thread, io::stdin};

mod ai;
mod engine;

use ai::iterative_deepening::IterDeepNegamaxPlayer;
use engine::piece::PieceColor;

#[allow(unused_imports)]
use crate::ai::{guiplayer::GuiPlayer, negamax::ABGuiPlayer};
use crate::engine::{board::Board, board_serdes::BoardSerDes, chess_move::Move};


fn main() {
    let (command_tx, command_rx): (mpsc::Sender<String>, mpsc::Receiver<String>) = mpsc::channel();
    let repl_thread = UCIReplThread::new(
        Box::new(IterDeepNegamaxPlayer::new(None)),
        command_rx,
    );
    let _ = thread::spawn(|| poll_std_in(command_tx));

    repl_thread.listen();
}

fn poll_std_in(in_reflect: mpsc::Sender<String>) {
    loop {
        let mut buffer = String::new();
        let _ = stdin().read_line(&mut buffer);
        let _ = in_reflect.send(buffer);
    }
}

struct UCIReplThread {
    board: Board,
    player: Box<dyn GuiPlayer + Send>,
    rx: mpsc::Receiver<String>,
    stop_tx: Option<mpsc::Sender<bool>>,
    command_queue: VecDeque<String>,
}

impl UCIReplThread {
    pub fn new(player: Box<dyn GuiPlayer + Send>, rx: mpsc::Receiver<String>) -> Self {
        UCIReplThread { board: Board::starting_pos(), player, rx, stop_tx: None, command_queue: VecDeque::new() }
    }

    pub fn listen(mut self) {
        self.setup();

        loop {
            let recv = self.rx.try_recv();
            if recv.is_ok() {
                let msg = recv.unwrap();
                if msg.as_str().eq("stop") {
                    if self.stop_tx.is_some() {
                        let _ = self.stop_tx.as_ref().unwrap().send(true);
                    }
                } else {
                    self.command_queue.push_back(msg);
                }
            }

            if !self.player.is_ready() {
                let (mv, _) = self.player.poll_get_move_async(&self.board);
                if mv.is_some() {
                    println!("bestmove {}", mv.unwrap().to_uci(&self.board));
                    self.stop_tx = None;
                }
                continue;
            }


            if self.command_queue.is_empty() {
                continue;
            }

            let command = self.command_queue.pop_front().unwrap();
            let sep_command: Vec<&str> = if !command.contains(' ') {vec![command.trim()]}
                else {command.trim().split(' ').collect()};
            match sep_command[0] {
                "isready" => {
                    println!("readyok")
                },
                "position" => {
                    let mut moves_list_start;
                    if sep_command[1].eq("fen") {
                        let mut fen_string = sep_command[2].to_string();
                        moves_list_start = sep_command.len();
                        for i in 3..sep_command.len() {
                            if sep_command[i].eq("moves") {
                                moves_list_start = i + 1;
                                break;
                            }
                            fen_string += " ";
                            fen_string += sep_command[i];
                        }
                        println!("Loading from fen string: \"{}\"", fen_string);
                        self.board = Board::from_fen(fen_string);
                    } else {
                        self.board = Board::starting_pos();
                        moves_list_start = 3;
                    }
                    for i in moves_list_start..sep_command.len() {
                        let mv = Move::from_uci(sep_command[i].to_string(), &self.board);
                        self.board = self.board.apply_move(&mv);
                    }
                },
                "go" => {
                    // TODO: Implement stopping better
                    let (stop_tx, _stop_rx): (mpsc::Sender<bool>, mpsc::Receiver<bool>) = mpsc::channel();
                    self.stop_tx = Some(stop_tx);
                    if self.board.get_player_turn() == PieceColor::White {
                        for i in 1..sep_command.len() {
                            if sep_command[i].eq("wtime") {
                                let time_ms = sep_command[i+1].parse::<u32>().unwrap();
                                self.player.set_player_time(time_ms);
                            } else if sep_command[i].eq("movetime") {
                                let time_ms = 8 * sep_command[i+1].parse::<u32>().unwrap();
                                self.player.set_player_time(time_ms);
                            }
                        }
                    } else {
                        for i in 1..sep_command.len() {
                            if sep_command[i].eq("btime") {
                                let time_ms = sep_command[i+1].parse::<u32>().unwrap();
                                self.player.set_player_time(time_ms);
                            } else if sep_command[i].eq("movetime") {
                                let time_ms = 8 * sep_command[i+1].parse::<u32>().unwrap();
                                self.player.set_player_time(time_ms);
                            }
                        }
                    }
                    let _ = self.player.poll_get_move_async(&self.board);
                },
                "ucinewgame" => {
                    // Don't have to do anything for now. Can't reset to startpos because
                    // this message isn't gauranteed by the standard. 
                },
                "stop" => {
                    // Taken care of separately above
                },
                "quit" => {
                    break;
                }
                _ => {
                    eprintln!("Unexpected command: \"{}\"", command);
                }
            }
        }
    }

    fn setup(&self) {
        println!("id name {}", self.player.get_id());
        println!("uciok")
    }
}
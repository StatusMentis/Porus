use std::{process::{Child, Stdio}, thread::{JoinHandle, self, sleep}, io::{BufReader, Write, BufRead}, time::Duration};

use crate::engine::{chess_move::Move, board::Board, board_serdes::BoardSerDes};

use super::guiplayer::GuiPlayer;



pub struct LocalUciPlayer {
    child_player_process: Option<Child>,
    moves_from_start: Vec<Move>,
    move_response_listener: Option<JoinHandle<(Child, Move)>>,
    player_time: u32,
}

impl LocalUciPlayer {
    #[allow(dead_code)]
    pub fn new(player_bin_loc: &str) -> Self {
        let mut child_player = std::process::Command::new(player_bin_loc)
            .stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
        let _ = child_player.stdin.as_mut().unwrap().write_all(("uci\n").as_bytes());
        sleep(Duration::from_millis(50));
        let _ = child_player.stdin.as_mut().unwrap().write_all(("setoption name Skill Level value 2\n").as_bytes());
        LocalUciPlayer {
            child_player_process: Some(child_player),
            moves_from_start: vec![],
            move_response_listener: None,
            player_time: 125000,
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

    fn send_child_stop(&mut self) {
        let _ = self.child_player_process.as_mut().unwrap().stdin.as_mut().unwrap()
                .write_all(("stop\n").as_bytes());
    }

    fn send_newgame(&mut self) {
        let _ = self.child_player_process.as_mut().unwrap().stdin.as_mut().unwrap()
                .write_all(("ucinewgame\n").as_bytes());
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
        // While a search is running the process is owned by the listener thread. In that case,
        // the process is dropped along with the thread's result once it replies
        if let Some(child) = self.child_player_process.as_mut() {
            if let Some(stdin) = child.stdin.as_mut() {
                let _ = stdin.write_all("quit\n".as_bytes());
            }
        }
    }

    fn set_player_time(&mut self, remaining_time: u32) {
        self.player_time = remaining_time;
    }

    fn try_stop_search(&mut self) -> bool {
        if self.move_response_listener.is_none() {
            return false;
        }
        self.send_child_stop();
        true
    }

    fn reset(&mut self) {
        self.send_newgame();
    }

    fn update_game_history(&mut self, _zobrist: u64) {
        
    }

    fn reset_game_history(&mut self) {
        
    }
}
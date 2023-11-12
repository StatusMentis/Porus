
use std::env;
use std::time::Instant;

#[allow(unused_imports)]
use ai::eval::{eval_board, simple_mat_eval};
use engine::magic_bitboards::MagicBoards;
use engine::transposition::TranspositionTable;
use nannou::{prelude::*, image};
use nannou::color::rgb_u32;

mod ai;
mod engine;

#[allow(unused_imports)]
use crate::ai::{guiplayer::GuiPlayer, human::HumanGuiPlayer, minimax::MiniMaxGuiPlayer,
    negamax::{ABTransGuiPlayer, ABGuiPlayer}, localuci::LocalUciPlayer, iterative_deepening::IterDeepNegamaxPlayer};

use crate::engine::{rules::Rules, board::Board, piece::{Piece, PieceColor}, board_serdes::BoardSerDes};


fn main() {
    GuiBuilder::make_gui();
}


const WIDTH: usize = 720;
const HEIGHT: usize = 720;

pub struct GuiBuilder;

struct Model {
    piece_textures: [Option<wgpu::Texture>; 12],
    board: Board,
    repetition_table: TranspositionTable,
    highlight_info: [bool; 64],
    white_player: Box<dyn GuiPlayer>,
    black_player: Box<dyn GuiPlayer>,

    w_time: u32,
    b_time: u32,
    move_timer: Instant,
    uci_move_list: Vec<String>,

    game_done: bool,
}

impl GuiBuilder {

    pub fn make_gui() {
        env::set_var("RUST_BACKTRACE", "1");
        nannou::app(Self::model)
            .update(Self::update)
            .run();
    }

    fn model(app: &App) -> Model {
        let _window = app
            .new_window()
            .size(WIDTH as u32, HEIGHT as u32)
            .view(Self::view)
            .event(Self::window_event)
            .build()
            .unwrap();

        let assets = app.assets_path().unwrap();

        let mut piece_textures: [Option<wgpu::Texture>; 12] = Default::default();

        let filenames: [&str; 12] = [
            "w_king.png", "w_queen.png", "w_bishop.png", "w_rook.png", "w_knight.png", "w_pawn.png",
            "b_king.png", "b_queen.png", "b_bishop.png", "b_rook.png", "b_knight.png", "b_pawn.png"];
        for i in 0..12 {
            let img_path = assets.join(filenames[i]);
            let im = image::open(img_path).unwrap();
            piece_textures[i] = Some(wgpu::Texture::from_image(app, &im));
        }

        let _ = MagicBoards::get_magic_boards();
        let mut m = Model {
            piece_textures,
            board : Board::starting_pos(),
            repetition_table: TranspositionTable::new(0),
            black_player : Box::new(LocalUciPlayer::new("stockfish")),
            white_player : Box::new(IterDeepNegamaxPlayer::new(None, eval_board)),
            highlight_info: [false; 64],
            game_done : false,

            w_time: 125000,
            b_time: 125000,
            move_timer: Instant::now(),
            uci_move_list: vec![],
        };
        m.white_player.handle_opponent_board_update(&m.board, None);
                m.white_player.set_player_time(m.w_time);
        m.black_player.set_player_time(m.b_time);
        m
    }

    fn update(_app: &App, model: &mut Model, _update: Update) {
        if model.game_done {
            return;
        }

        if model.board.get_player_turn() == PieceColor::White {
            let (mv, new_highlight) = model.white_player.poll_get_move_async(&model.board);
            if mv.is_some() {
                let uci_move = mv.as_ref().unwrap().to_uci(&model.board);
                println!("White moves {}", uci_move);
                model.uci_move_list.push(uci_move);
                model.white_player.update_game_history(model.board.get_zobrist());
                model.black_player.update_game_history(model.board.get_zobrist());
                model.board = model.board.apply_move(mv.as_ref().unwrap());
                model.black_player.handle_opponent_board_update(&model.board, mv.as_ref());
                model.repetition_table.record_seen_position(model.board.get_zobrist());
                if model.repetition_table.get_seen_count(model.board.get_zobrist()) > 2 {
                    Self::handle_game_end(model, -2)
                }

                let m_time = model.move_timer.elapsed().as_millis() as u32;
                println!("White moved in {} millis", m_time);
                if m_time > model.w_time {
                    println!("White timed out!");
                    Self::handle_game_end(model, 1);
                    return;
                }
                model.w_time -= m_time;
                println!("Setting white time to {}", model.w_time);
                model.white_player.set_player_time(model.w_time as u32);
                model.move_timer = Instant::now();
            }
            model.highlight_info = new_highlight;
        } else {
            let (mv, new_highlight) = model.black_player.poll_get_move_async(&model.board);
            if mv.is_some() {
                let uci_move = mv.as_ref().unwrap().to_uci(&model.board);
                println!("Black moves {}", uci_move);
                model.uci_move_list.push(uci_move);
                model.white_player.update_game_history(model.board.get_zobrist());
                model.black_player.update_game_history(model.board.get_zobrist());
                model.board = model.board.apply_move(mv.as_ref().unwrap());
                model.white_player.handle_opponent_board_update(&model.board, mv.as_ref());
                model.repetition_table.record_seen_position(model.board.get_zobrist());
                if model.repetition_table.get_seen_count(model.board.get_zobrist()) > 2 {
                    Self::handle_game_end(model, -2)
                }

                let m_time = model.move_timer.elapsed().as_millis() as u32;
                println!("Black moved in {} millis", m_time);
                if m_time > model.b_time {
                    println!("Black timed out!");
                    Self::handle_game_end(model, -1);
                    return;
                }
                model.b_time -= m_time;
                model.black_player.set_player_time(model.b_time as u32);
                model.move_timer = Instant::now();
            }
            model.highlight_info = new_highlight;
        }

        let game_res = Rules::get_has_won(&model.board);
        if game_res != 0 {
            Self::handle_game_end(model, game_res);
        }
    }

    fn handle_game_end(model: &mut Model, end_val: i8) {
        model.white_player.close();
        model.black_player.close();
        model.game_done = true;
        match end_val {
            1 => {
                println!("Black wins!");
            },
            -1 => {
                println!("White wins!");
            },
            -2 => {
                println!("Stalemate!");
            },
            _ => {

            }
        }
        println!("Move sequence:");
        println!("{}", model.uci_move_list.join(", "))
    }

    fn window_event(app: &App, model: &mut Model, event: WindowEvent) {
        if model.game_done {
            return;
        }

        match event {
            MousePressed(_button) => {
                let click_pos = ((app.mouse.position()[0].floor() as i32 + WIDTH as i32 / 2) * 8 / WIDTH as i32,
                                    (app.mouse.position()[1].floor() as i32 + HEIGHT as i32 / 2) * 8 / HEIGHT as i32);
                let click_loc = (click_pos.1 * 8 + click_pos.0) as u8;

                if model.board.get_player_turn() == PieceColor::White {
                    model.white_player.handle_click(&model.board, click_loc)
                } else {
                    model.black_player.handle_click(&model.board, click_loc)
                }
            },
            _ => {

            }
        }
    }

    fn view(app: &App, model: &Model, frame: Frame){
        frame.clear(BLACK);

        let draw = app.draw();

        let sq_width = WIDTH / 8;
        let sq_height = HEIGHT / 8;
        for x in 0..8 {
            for y in 0..8 {
                // dark else light
                let color = if x % 2 == y % 2 {Self::hsv_from_hex_rgb(0x4a4a4a)} else {Self::hsv_from_hex_rgb(0xa3ffe1)};
                // let color = if x % 2 == y % 2 {Self::hsv_from_hex_rgb(0x4ec200)} else {Self::hsv_from_hex_rgb(0x76fc1c)};
                
                draw.rect().color(color)
                    .x_y((sq_width * x) as f32 - (WIDTH / 2 - sq_width / 2) as f32,
                        (sq_height * y) as f32 - (HEIGHT / 2 - sq_height / 2) as f32)
                    .w_h(sq_width as f32, sq_height as f32);

                if model.highlight_info[y * 8 + x] {
                    let color = if x % 2 == y % 2 {Self::hsv_from_hex_rgb(0xfcba03)} else {Self::hsv_from_hex_rgb(0xffd254)};
                    // let color = if x % 2 == y % 2 {Self::hsv_from_hex_rgb(0xd4cd02)} else {Self::hsv_from_hex_rgb(0xfcf51e)};
                    draw.rect().color(color)
                        .x_y((sq_width * x) as f32 - (WIDTH / 2 - sq_width / 2) as f32,
                            (sq_height * y) as f32 - (HEIGHT / 2 - sq_height / 2) as f32)
                        .w_h(sq_width as f32, sq_height as f32);
                }

                let p: Piece = model.board.get_piece_at(x, y);
                if p.is_none() {
                    continue;
                }
                draw.texture(model.piece_textures[p.get_gui_piece_index()].as_ref().unwrap())
                    .x_y((sq_width * x) as f32 - (WIDTH / 2 - sq_width / 2) as f32,
                        (sq_height * y) as f32 - (HEIGHT / 2 - sq_height / 2) as f32)
                    .w_h(0.8 * sq_width as f32, 0.8 * sq_height as f32);
            }
        }

        let draw_res = draw.to_frame(app, &frame);
        if draw_res.is_err() {
            println!("Draw error");
        }
    }

    fn hsv_from_hex_rgb(color: u32) -> Hsv {
        let color = rgb_u32(color);
        rgba(
            color.red as f32 / 255.0,
            color.green as f32 / 255.0,
            color.blue as f32 / 255.0,
            1.0,
        )
        .into()
    }
}

use std::env;
use std::io::Write;
use std::process::Stdio;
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
    negamax::{ABTransGuiPlayer, ABGuiPlayer}, localuci::LocalUciPlayer, iterative_deepening::IterDeepNegamaxPlayer,
    placeholder::PlaceholderPlayer};

use crate::engine::{rules::Rules, board::Board, piece::{Piece, PieceColor}, board_serdes::BoardSerDes};


fn main() {
    GuiBuilder::make_gui();
}


const WIDTH: usize = 720;
const HEIGHT: usize = 720;

// Side panel to the right of the board; the board keeps its WIDTH x HEIGHT size
const PANEL_WIDTH: usize = 260;
const WINDOW_WIDTH: usize = WIDTH + PANEL_WIDTH;
const BOARD_LEFT_X: f32 = -(WINDOW_WIDTH as f32) / 2.0;
const PANEL_CENTER_X: f32 = BOARD_LEFT_X + WIDTH as f32 + PANEL_WIDTH as f32 / 2.0;

const STOCKFISH_CMD: &str = "stockfish";

// Selection screen layout (nannou coordinates: origin at center, y up)
const SEL_COLUMN_X: f32 = 180.0;
const SEL_BUTTON_W: f32 = 300.0;
const SEL_BUTTON_H: f32 = 48.0;
const SEL_BUTTON_TOP_Y: f32 = 150.0;
const SEL_BUTTON_SPACING: f32 = 60.0;
const SEL_START_Y: f32 = -280.0;
const SEL_START_W: f32 = 240.0;
const SEL_START_H: f32 = 60.0;
const SEL_CHECKBOX_Y: f32 = -212.0;
const SEL_CHECKBOX_SIZE: f32 = 22.0;
const SEL_CHECKBOX_HIT_W: f32 = 220.0;

const STARTING_TIME_MS: u32 = 125000;

const PLAY_AGAIN_Y: f32 = -50.0;
const PLAY_AGAIN_W: f32 = 200.0;
const PLAY_AGAIN_H: f32 = 50.0;

pub struct GuiBuilder;

#[derive(Clone, Copy, PartialEq, Eq)]
enum PlayerType {
    Human,
    IterativeDeepening,
    AlphaBetaTrans,
    AlphaBeta,
    Minimax,
    Stockfish,
}

impl PlayerType {
    const ALL: [PlayerType; 6] = [
        PlayerType::Human,
        PlayerType::IterativeDeepening,
        PlayerType::AlphaBetaTrans,
        PlayerType::AlphaBeta,
        PlayerType::Minimax,
        PlayerType::Stockfish,
    ];

    fn label(self) -> &'static str {
        match self {
            PlayerType::Human => "Human",
            PlayerType::IterativeDeepening => "Iterative Deepening",
            PlayerType::AlphaBetaTrans => "Alpha-Beta + Trans. Table",
            PlayerType::AlphaBeta => "Alpha-Beta",
            PlayerType::Minimax => "Minimax",
            PlayerType::Stockfish => "Stockfish",
        }
    }

    fn create(self) -> Box<dyn GuiPlayer> {
        match self {
            PlayerType::Human => Box::new(HumanGuiPlayer::new()),
            PlayerType::IterativeDeepening => Box::new(IterDeepNegamaxPlayer::new(None, eval_board)),
            PlayerType::AlphaBetaTrans => Box::new(ABTransGuiPlayer::new()),
            PlayerType::AlphaBeta => Box::new(ABGuiPlayer::new()),
            PlayerType::Minimax => Box::new(MiniMaxGuiPlayer::new()),
            PlayerType::Stockfish => Box::new(LocalUciPlayer::new(STOCKFISH_CMD)),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum GameState {
    Selecting,
    Playing,
    Done,
}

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

    game_state: GameState,
    result_text: Option<&'static str>,
    stockfish_available: bool,
    white_choice: PlayerType,
    black_choice: PlayerType,
    white_unlimited_time: bool,
    black_unlimited_time: bool,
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
            .size(WINDOW_WIDTH as u32, HEIGHT as u32)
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
        Model {
            piece_textures,
            board : Board::starting_pos(),
            repetition_table: TranspositionTable::new(0),
            // Real players are created once the selection screen is confirmed
            black_player : Box::new(PlaceholderPlayer::new()),
            white_player : Box::new(PlaceholderPlayer::new()),
            highlight_info: [false; 64],

            w_time: STARTING_TIME_MS,
            b_time: STARTING_TIME_MS,
            move_timer: Instant::now(),
            uci_move_list: vec![],

            game_state: GameState::Selecting,
            result_text: None,
            stockfish_available: Self::is_command_available(STOCKFISH_CMD),
            white_choice: PlayerType::Human,
            black_choice: PlayerType::IterativeDeepening,
            white_unlimited_time: false,
            black_unlimited_time: false,
        }
    }

    fn reset_to_selection(model: &mut Model) {
        model.board = Board::starting_pos();
        model.repetition_table = TranspositionTable::new(0);
        model.white_player = Box::new(PlaceholderPlayer::new());
        model.black_player = Box::new(PlaceholderPlayer::new());
        model.highlight_info = [false; 64];
        model.w_time = STARTING_TIME_MS;
        model.b_time = STARTING_TIME_MS;
        model.uci_move_list.clear();
        model.result_text = None;
        model.game_state = GameState::Selecting;
    }

    fn has_unlimited_time(model: &Model, color: PieceColor) -> bool {
        if color == PieceColor::White {
            model.white_choice == PlayerType::Human && model.white_unlimited_time
        } else {
            model.black_choice == PlayerType::Human && model.black_unlimited_time
        }
    }

    fn checkbox_center_x(column_x: f32) -> f32 {
        column_x - SEL_CHECKBOX_HIT_W / 2.0 + SEL_CHECKBOX_SIZE / 2.0
    }

    /// Checks whether a command can be launched by spawning it and immediately telling it to quit.
    fn is_command_available(cmd: &str) -> bool {
        let child = std::process::Command::new(cmd)
            .stdin(Stdio::piped()).stdout(Stdio::null()).stderr(Stdio::null())
            .spawn();
        match child {
            Ok(mut child) => {
                if let Some(stdin) = child.stdin.as_mut() {
                    let _ = stdin.write_all(b"quit\n");
                }
                // Dropping stdin closes the pipe, so the process exits even if it ignored "quit"
                drop(child.stdin.take());
                let _ = child.wait();
                true
            },
            Err(_) => false,
        }
    }

    fn is_choice_enabled(model: &Model, player_type: PlayerType) -> bool {
        player_type != PlayerType::Stockfish || model.stockfish_available
    }

    fn start_game(model: &mut Model) {
        model.white_player = model.white_choice.create();
        model.black_player = model.black_choice.create();

        model.white_player.handle_opponent_board_update(&model.board, None);
        model.white_player.set_player_time(model.w_time);
        model.black_player.set_player_time(model.b_time);
        model.move_timer = Instant::now();
        model.game_state = GameState::Playing;
    }

    fn selection_button_pos(column_x: f32, index: usize) -> (f32, f32) {
        (column_x, SEL_BUTTON_TOP_Y - index as f32 * SEL_BUTTON_SPACING)
    }

    fn point_in_rect(p: Point2, x: f32, y: f32, w: f32, h: f32) -> bool {
        (p.x - x).abs() <= w / 2.0 && (p.y - y).abs() <= h / 2.0
    }

    fn handle_selection_click(model: &mut Model, p: Point2) {
        for (i, &pt) in PlayerType::ALL.iter().enumerate() {
            if !Self::is_choice_enabled(model, pt) {
                continue;
            }
            let (wx, wy) = Self::selection_button_pos(-SEL_COLUMN_X, i);
            if Self::point_in_rect(p, wx, wy, SEL_BUTTON_W, SEL_BUTTON_H) {
                model.white_choice = pt;
                return;
            }
            let (bx, by) = Self::selection_button_pos(SEL_COLUMN_X, i);
            if Self::point_in_rect(p, bx, by, SEL_BUTTON_W, SEL_BUTTON_H) {
                model.black_choice = pt;
                return;
            }
        }

        if model.white_choice == PlayerType::Human
            && Self::point_in_rect(p, -SEL_COLUMN_X, SEL_CHECKBOX_Y, SEL_CHECKBOX_HIT_W, SEL_CHECKBOX_SIZE + 10.0) {
            model.white_unlimited_time = !model.white_unlimited_time;
            return;
        }
        if model.black_choice == PlayerType::Human
            && Self::point_in_rect(p, SEL_COLUMN_X, SEL_CHECKBOX_Y, SEL_CHECKBOX_HIT_W, SEL_CHECKBOX_SIZE + 10.0) {
            model.black_unlimited_time = !model.black_unlimited_time;
            return;
        }

        if Self::point_in_rect(p, 0.0, SEL_START_Y, SEL_START_W, SEL_START_H) {
            Self::start_game(model);
        }
    }

    fn update(_app: &App, model: &mut Model, _update: Update) {
        if model.game_state != GameState::Playing {
            return;
        }

        let to_move = model.board.get_player_turn();
        if !Self::has_unlimited_time(model, to_move) && Self::displayed_time(model, to_move) == 0 {
            model.highlight_info = [false; 64];
            if to_move == PieceColor::White {
                println!("White timed out!");
                model.w_time = 0;
                Self::handle_game_end(model, 1);
            } else {
                println!("Black timed out!");
                model.b_time = 0;
                Self::handle_game_end(model, -1);
            }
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
                if !Self::has_unlimited_time(model, PieceColor::White) {
                    if m_time > model.w_time {
                        println!("White timed out!");
                        model.w_time = 0;
                        Self::handle_game_end(model, 1);
                        return;
                    }
                    model.w_time -= m_time;
                    println!("Setting white time to {}", model.w_time);
                    model.white_player.set_player_time(model.w_time as u32);
                }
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
                if !Self::has_unlimited_time(model, PieceColor::Black) {
                    if m_time > model.b_time {
                        println!("Black timed out!");
                        model.b_time = 0;
                        Self::handle_game_end(model, -1);
                        return;
                    }
                    model.b_time -= m_time;
                    model.black_player.set_player_time(model.b_time as u32);
                }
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
        model.game_state = GameState::Done;
        match end_val {
            1 => {
                println!("Black wins!");
                model.result_text = Some("Black wins!");
            },
            -1 => {
                println!("White wins!");
                model.result_text = Some("White wins!");
            },
            -2 => {
                println!("Stalemate!");
                model.result_text = Some("Draw");
            },
            _ => {
                model.result_text = Some("Game over");
            }
        }
        println!("Move sequence:");
        println!("{}", model.uci_move_list.join(", "))
    }

    fn window_event(app: &App, model: &mut Model, event: WindowEvent) {
        match model.game_state {
            GameState::Done => {
                if let MousePressed(MouseButton::Left) = event {
                    if Self::point_in_rect(app.mouse.position(), PANEL_CENTER_X, PLAY_AGAIN_Y, PLAY_AGAIN_W, PLAY_AGAIN_H) {
                        Self::reset_to_selection(model);
                    }
                }
                return;
            },
            GameState::Selecting => {
                if let MousePressed(MouseButton::Left) = event {
                    Self::handle_selection_click(model, app.mouse.position());
                }
                return;
            },
            GameState::Playing => {},
        }

        match event {
            MousePressed(_button) => {
                let mouse = app.mouse.position();
                let rel_x = mouse.x - BOARD_LEFT_X;
                let rel_y = mouse.y + HEIGHT as f32 / 2.0;
                // Ignore clicks outside the board (e.g. on the side panel)
                if rel_x < 0.0 || rel_x >= WIDTH as f32 || rel_y < 0.0 || rel_y >= HEIGHT as f32 {
                    return;
                }
                let click_pos = ((rel_x as i32) * 8 / WIDTH as i32, (rel_y as i32) * 8 / HEIGHT as i32);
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

        if model.game_state == GameState::Selecting {
            Self::draw_selection(app, model, &draw);
        } else {
            Self::draw_board(model, &draw);
            Self::draw_side_panel(app, model, &draw);
        }

        let draw_res = draw.to_frame(app, &frame);
        if draw_res.is_err() {
            println!("Draw error");
        }
    }

    fn draw_selection(app: &App, model: &Model, draw: &Draw) {
        let mouse = app.mouse.position();

        draw.text("Select Players")
            .x_y(0.0, 290.0)
            .w_h(WIDTH as f32, 50.0)
            .font_size(36)
            .color(WHITE);

        for (column_x, title, chosen, unlimited) in [
            (-SEL_COLUMN_X, "White", model.white_choice, model.white_unlimited_time),
            (SEL_COLUMN_X, "Black", model.black_choice, model.black_unlimited_time),
        ] {
            draw.text(title)
                .x_y(column_x, 215.0)
                .w_h(SEL_BUTTON_W, 40.0)
                .font_size(26)
                .color(WHITE);

            if chosen == PlayerType::Human {
                Self::draw_checkbox(draw, mouse, column_x, unlimited);
            }

            for (i, &pt) in PlayerType::ALL.iter().enumerate() {
                let (x, y) = Self::selection_button_pos(column_x, i);
                let enabled = Self::is_choice_enabled(model, pt);
                let hovered = Self::point_in_rect(mouse, x, y, SEL_BUTTON_W, SEL_BUTTON_H);

                let (fill, text_color) = if !enabled {
                    (Self::hsv_from_hex_rgb(0x2a2a2a), Self::hsv_from_hex_rgb(0x6a6a6a))
                } else if pt == chosen {
                    (Self::hsv_from_hex_rgb(0xfcba03), Self::hsv_from_hex_rgb(0x1a1a1a))
                } else if hovered {
                    (Self::hsv_from_hex_rgb(0x5f5f5f), Self::hsv_from_hex_rgb(0xffffff))
                } else {
                    (Self::hsv_from_hex_rgb(0x4a4a4a), Self::hsv_from_hex_rgb(0xffffff))
                };

                draw.rect().color(fill)
                    .x_y(x, y)
                    .w_h(SEL_BUTTON_W, SEL_BUTTON_H);

                let label = if enabled {
                    pt.label().to_string()
                } else {
                    format!("{} (not found)", pt.label())
                };
                draw.text(&label)
                    .x_y(x, y)
                    .w_h(SEL_BUTTON_W, SEL_BUTTON_H)
                    .font_size(18)
                    .color(text_color);
            }
        }

        let start_hovered = Self::point_in_rect(mouse, 0.0, SEL_START_Y, SEL_START_W, SEL_START_H);
        let start_fill = if start_hovered {Self::hsv_from_hex_rgb(0xc8fff0)} else {Self::hsv_from_hex_rgb(0xa3ffe1)};
        draw.rect().color(start_fill)
            .x_y(0.0, SEL_START_Y)
            .w_h(SEL_START_W, SEL_START_H);
        draw.text("Start Game")
            .x_y(0.0, SEL_START_Y)
            .w_h(SEL_START_W, SEL_START_H)
            .font_size(24)
            .color(Self::hsv_from_hex_rgb(0x1a1a1a));
    }

    fn draw_checkbox(draw: &Draw, mouse: Point2, column_x: f32, checked: bool) {
        let box_x = Self::checkbox_center_x(column_x);
        let hovered = Self::point_in_rect(mouse, column_x, SEL_CHECKBOX_Y, SEL_CHECKBOX_HIT_W, SEL_CHECKBOX_SIZE + 10.0);

        let border = if hovered {Self::hsv_from_hex_rgb(0xffffff)} else {Self::hsv_from_hex_rgb(0xa0a0a0)};
        draw.rect().color(border)
            .x_y(box_x, SEL_CHECKBOX_Y)
            .w_h(SEL_CHECKBOX_SIZE, SEL_CHECKBOX_SIZE);
        let inner = if checked {Self::hsv_from_hex_rgb(0xfcba03)} else {Self::hsv_from_hex_rgb(0x1a1a1a)};
        draw.rect().color(inner)
            .x_y(box_x, SEL_CHECKBOX_Y)
            .w_h(SEL_CHECKBOX_SIZE - 6.0, SEL_CHECKBOX_SIZE - 6.0);

        let label_w = SEL_CHECKBOX_HIT_W - SEL_CHECKBOX_SIZE - 10.0;
        draw.text("Unlimited time")
            .x_y(box_x + SEL_CHECKBOX_SIZE / 2.0 + 10.0 + label_w / 2.0, SEL_CHECKBOX_Y)
            .w_h(label_w, SEL_CHECKBOX_SIZE + 10.0)
            .left_justify()
            .font_size(18)
            .color(WHITE);
    }

    fn draw_board(model: &Model, draw: &Draw) {
        let sq_width = (WIDTH / 8) as f32;
        let sq_height = (HEIGHT / 8) as f32;
        for x in 0..8 {
            for y in 0..8 {
                let sq_x = BOARD_LEFT_X + sq_width * (x as f32 + 0.5);
                let sq_y = -(HEIGHT as f32) / 2.0 + sq_height * (y as f32 + 0.5);

                // dark else light
                let color = if x % 2 == y % 2 {Self::hsv_from_hex_rgb(0x4a4a4a)} else {Self::hsv_from_hex_rgb(0xa3ffe1)};
                // let color = if x % 2 == y % 2 {Self::hsv_from_hex_rgb(0x4ec200)} else {Self::hsv_from_hex_rgb(0x76fc1c)};

                draw.rect().color(color)
                    .x_y(sq_x, sq_y)
                    .w_h(sq_width, sq_height);

                if model.highlight_info[y * 8 + x] {
                    let color = if x % 2 == y % 2 {Self::hsv_from_hex_rgb(0xfcba03)} else {Self::hsv_from_hex_rgb(0xffd254)};
                    // let color = if x % 2 == y % 2 {Self::hsv_from_hex_rgb(0xd4cd02)} else {Self::hsv_from_hex_rgb(0xfcf51e)};
                    draw.rect().color(color)
                        .x_y(sq_x, sq_y)
                        .w_h(sq_width, sq_height);
                }

                let p: Piece = model.board.get_piece_at(x, y);
                if p.is_none() {
                    continue;
                }
                draw.texture(model.piece_textures[p.get_gui_piece_index()].as_ref().unwrap())
                    .x_y(sq_x, sq_y)
                    .w_h(0.8 * sq_width, 0.8 * sq_height);
            }
        }
    }

    /// Remaining time for a player, counting down live while it is their move.
    fn displayed_time(model: &Model, color: PieceColor) -> u32 {
        let base = if color == PieceColor::White {model.w_time} else {model.b_time};
        if model.game_state == GameState::Playing && model.board.get_player_turn() == color {
            base.saturating_sub(model.move_timer.elapsed().as_millis() as u32)
        } else {
            base
        }
    }

    fn format_time(millis: u32) -> String {
        let total_secs = millis / 1000;
        let tenths = (millis % 1000) / 100;
        format!("{}:{:02}.{}", total_secs / 60, total_secs % 60, tenths)
    }

    fn draw_side_panel(app: &App, model: &Model, draw: &Draw) {
        let mouse = app.mouse.position();
        let panel_w = PANEL_WIDTH as f32;
        let card_w = panel_w - 30.0;
        let card_h = 170.0;

        draw.rect().color(Self::hsv_from_hex_rgb(0x1e1e1e))
            .x_y(PANEL_CENTER_X, 0.0)
            .w_h(panel_w, HEIGHT as f32);

        let to_move = model.board.get_player_turn();
        let playing = model.game_state == GameState::Playing;

        // Black on top, White on bottom, matching the board orientation
        for (color, title, choice, card_y) in [
            (PieceColor::Black, "Black", model.black_choice, 200.0),
            (PieceColor::White, "White", model.white_choice, -200.0),
        ] {
            let active = playing && to_move == color;
            let (fill, text_color) = if active {
                (Self::hsv_from_hex_rgb(0xfcba03), Self::hsv_from_hex_rgb(0x1a1a1a))
            } else {
                (Self::hsv_from_hex_rgb(0x3a3a3a), Self::hsv_from_hex_rgb(0xffffff))
            };

            draw.rect().color(fill)
                .x_y(PANEL_CENTER_X, card_y)
                .w_h(card_w, card_h);

            draw.text(title)
                .x_y(PANEL_CENTER_X, card_y + 55.0)
                .w_h(card_w, 34.0)
                .font_size(24)
                .color(text_color);

            draw.text(choice.label())
                .x_y(PANEL_CENTER_X, card_y + 18.0)
                .w_h(card_w - 10.0, 30.0)
                .font_size(16)
                .color(text_color);

            let (clock_text, clock_size) = if Self::has_unlimited_time(model, color) {
                ("Unlimited".to_string(), 28)
            } else {
                (Self::format_time(Self::displayed_time(model, color)), 36)
            };
            draw.text(&clock_text)
                .x_y(PANEL_CENTER_X, card_y - 40.0)
                .w_h(card_w, 50.0)
                .font_size(clock_size)
                .color(text_color);
        }

        let status = match model.result_text {
            Some(res) => res,
            None if to_move == PieceColor::White => "White to move",
            None => "Black to move",
        };

        if model.game_state == GameState::Done {
            draw.text(status)
                .x_y(PANEL_CENTER_X, 30.0)
                .w_h(card_w, 40.0)
                .font_size(22)
                .color(WHITE);

            let hovered = Self::point_in_rect(mouse, PANEL_CENTER_X, PLAY_AGAIN_Y, PLAY_AGAIN_W, PLAY_AGAIN_H);
            let fill = if hovered {Self::hsv_from_hex_rgb(0xc8fff0)} else {Self::hsv_from_hex_rgb(0xa3ffe1)};
            draw.rect().color(fill)
                .x_y(PANEL_CENTER_X, PLAY_AGAIN_Y)
                .w_h(PLAY_AGAIN_W, PLAY_AGAIN_H);
            draw.text("Play Again")
                .x_y(PANEL_CENTER_X, PLAY_AGAIN_Y)
                .w_h(PLAY_AGAIN_W, PLAY_AGAIN_H)
                .font_size(22)
                .color(Self::hsv_from_hex_rgb(0x1a1a1a));
        } else {
            draw.text(status)
                .x_y(PANEL_CENTER_X, 0.0)
                .w_h(card_w, 40.0)
                .font_size(22)
                .color(WHITE);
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
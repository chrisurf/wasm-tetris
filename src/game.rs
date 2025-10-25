use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::{HtmlCanvasElement, CanvasRenderingContext2d, window};
use std::rc::Rc;
use std::cell::RefCell;

use crate::tetromino::{Tetromino, TetrominoType, BOARD_WIDTH, BOARD_HEIGHT};
use crate::input::InputHandler;
use crate::renderer::Renderer;
use crate::audio::AudioEngine;

const INITIAL_DROP_INTERVAL: f64 = 1000.0; // milliseconds
const DAS_DELAY: f64 = 200.0; // Initial delay before auto-repeat (milliseconds)
const DAS_REPEAT: f64 = 50.0; // Auto-repeat interval (milliseconds)

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum GameState {
    Playing,
    Paused,
    GameOver,
}

pub struct Game {
    board: [[Option<TetrominoType>; BOARD_WIDTH]; BOARD_HEIGHT],
    current_piece: Option<Tetromino>,
    next_piece: Tetromino,
    held_piece: Option<TetrominoType>,
    can_hold: bool,
    score: u32,
    level: u32,
    lines_cleared: u32,
    best_score: u32,
    state: GameState,
    drop_timer: f64,
    drop_interval: f64,
    // DAS (Delayed Auto Shift) timing
    left_das_timer: f64,
    right_das_timer: f64,
    down_das_timer: f64,
    left_das_active: bool,
    right_das_active: bool,
    down_das_active: bool,
    renderer: Renderer,
    input_handler: InputHandler,
    audio_engine: AudioEngine,
}

impl Game {
    pub fn new(canvas: HtmlCanvasElement, context: CanvasRenderingContext2d) -> Result<Self, JsValue> {
        let renderer = Renderer::new(context, canvas.clone())?;
        let input_handler = InputHandler::new()?;
        let audio_engine = AudioEngine::new()?;
        
        let next_piece = Tetromino::random();
        
        let mut game = Game {
            board: [[None; BOARD_WIDTH]; BOARD_HEIGHT],
            current_piece: None,
            next_piece,
            held_piece: None,
            can_hold: true,
            score: 0,
            level: 1,
            lines_cleared: 0,
            best_score: Self::load_best_score(),
            state: GameState::Playing,
            drop_timer: 0.0,
            drop_interval: INITIAL_DROP_INTERVAL,
            // Initialize DAS timers
            left_das_timer: 0.0,
            right_das_timer: 0.0,
            down_das_timer: 0.0,
            left_das_active: false,
            right_das_active: false,
            down_das_active: false,
            renderer,
            input_handler,
            audio_engine,
        };
        
        game.spawn_piece();
        Ok(game)
    }

    fn spawn_piece(&mut self) {
        self.current_piece = Some(self.next_piece.clone());
        self.next_piece = Tetromino::random();
        self.can_hold = true;

        // Check for game over (piece can't spawn)
        if let Some(ref piece) = self.current_piece {
            if self.check_collision(piece, piece.x, piece.y) {
                self.state = GameState::GameOver;
                self.save_best_score();
            }
        }
    }

    fn check_collision(&self, piece: &Tetromino, x: i32, y: i32) -> bool {
        for (dy, row) in piece.shape().iter().enumerate() {
            for (dx, &cell) in row.iter().enumerate() {
                if cell {
                    let board_x = x + dx as i32;
                    let board_y = y + dy as i32;

                    // Check boundaries
                    if board_x < 0 || board_x >= BOARD_WIDTH as i32 || board_y >= BOARD_HEIGHT as i32 {
                        return true;
                    }

                    // Check if occupied (only if y is valid)
                    if board_y >= 0 && self.board[board_y as usize][board_x as usize].is_some() {
                        return true;
                    }
                }
            }
        }
        false
    }

    fn move_piece(&mut self, dx: i32, dy: i32) -> bool {
        if let Some(ref piece) = self.current_piece {
            let new_x = piece.x + dx;
            let new_y = piece.y + dy;

            if !self.check_collision(piece, new_x, new_y) {
                if let Some(ref mut piece) = self.current_piece {
                    piece.x = new_x;
                    piece.y = new_y;
                }
                return true;
            }
        }
        false
    }

    fn rotate_piece(&mut self, clockwise: bool) {
        if let Some(ref piece) = self.current_piece {
            let mut test_piece = piece.clone();
            test_piece.rotate(clockwise);

            // Wall kick attempts
            let kicks = [(0, 0), (-1, 0), (1, 0), (0, -1), (-1, -1), (1, -1)];
            
            for (dx, dy) in kicks.iter() {
                if !self.check_collision(&test_piece, test_piece.x + dx, test_piece.y + dy) {
                    if let Some(ref mut actual_piece) = self.current_piece {
                        actual_piece.rotation = test_piece.rotation;
                        actual_piece.x = test_piece.x + dx;
                        actual_piece.y = test_piece.y + dy;
                    }
                    self.audio_engine.play_rotate();
                    return;
                }
            }
        }
    }

    fn hard_drop(&mut self) {
        let mut drop_distance = 0;
        while self.move_piece(0, 1) {
            drop_distance += 1;
        }
        self.score += drop_distance * 2;
        self.lock_piece();
        self.audio_engine.play_hard_drop();
    }

    fn lock_piece(&mut self) {
        if let Some(piece) = self.current_piece.take() {
            for (dy, row) in piece.shape().iter().enumerate() {
                for (dx, &cell) in row.iter().enumerate() {
                    if cell {
                        let board_x = piece.x + dx as i32;
                        let board_y = piece.y + dy as i32;

                        if board_y >= 0 && board_y < BOARD_HEIGHT as i32 {
                            self.board[board_y as usize][board_x as usize] = Some(piece.piece_type);
                        }
                    }
                }
            }

            self.clear_lines();
            self.spawn_piece();
        }
    }

    fn clear_lines(&mut self) {
        let mut lines_to_clear = Vec::new();

        for y in 0..BOARD_HEIGHT {
            if self.board[y].iter().all(|cell| cell.is_some()) {
                lines_to_clear.push(y);
            }
        }

        if lines_to_clear.is_empty() {
            return;
        }

        // Remove cleared lines
        for &y in lines_to_clear.iter().rev() {
            self.board[y] = [None; BOARD_WIDTH];
            
            // Move all lines above down
            for move_y in (1..=y).rev() {
                self.board[move_y] = self.board[move_y - 1];
            }
            self.board[0] = [None; BOARD_WIDTH];
        }

        // Calculate score
        let lines_count = lines_to_clear.len() as u32;
        self.lines_cleared += lines_count;
        
        let base_score = match lines_count {
            1 => 100,
            2 => 300,
            3 => 500,
            4 => 800,
            _ => 0,
        };
        
        self.score += base_score * self.level;
        
        // Level up every 10 lines
        self.level = (self.lines_cleared / 10) + 1;
        self.drop_interval = INITIAL_DROP_INTERVAL / (1.0 + (self.level - 1) as f64 * 0.1);

        self.audio_engine.play_line_clear();
    }

    fn hold_piece(&mut self) {
        if !self.can_hold {
            return;
        }

        if let Some(current) = self.current_piece.take() {
            if let Some(held_type) = self.held_piece {
                // Swap with held piece
                self.current_piece = Some(Tetromino::new(held_type));
                self.held_piece = Some(current.piece_type);
            } else {
                // First time holding
                self.held_piece = Some(current.piece_type);
                self.spawn_piece();
            }
            self.can_hold = false;
        }
    }

    fn update(&mut self, delta_time: f64) {
        if self.state != GameState::Playing {
            return;
        }

        // Handle input with DAS (Delayed Auto Shift)
        
        // Left movement
        if self.input_handler.is_key_pressed("ArrowLeft") {
            if !self.left_das_active {
                // First press - immediate movement
                if self.move_piece(-1, 0) {
                    self.audio_engine.play_move();
                }
                self.left_das_active = true;
                self.left_das_timer = 0.0;
            } else {
                // Key is held - check DAS timing
                self.left_das_timer += delta_time;
                if self.left_das_timer >= DAS_DELAY {
                    // Initial delay passed, now auto-repeat
                    while self.left_das_timer >= DAS_REPEAT {
                        if self.move_piece(-1, 0) {
                            self.audio_engine.play_move();
                        }
                        self.left_das_timer -= DAS_REPEAT;
                    }
                }
            }
        } else {
            self.left_das_active = false;
            self.left_das_timer = 0.0;
        }

        // Right movement
        if self.input_handler.is_key_pressed("ArrowRight") {
            if !self.right_das_active {
                // First press - immediate movement
                if self.move_piece(1, 0) {
                    self.audio_engine.play_move();
                }
                self.right_das_active = true;
                self.right_das_timer = 0.0;
            } else {
                // Key is held - check DAS timing
                self.right_das_timer += delta_time;
                if self.right_das_timer >= DAS_DELAY {
                    // Initial delay passed, now auto-repeat
                    while self.right_das_timer >= DAS_REPEAT {
                        if self.move_piece(1, 0) {
                            self.audio_engine.play_move();
                        }
                        self.right_das_timer -= DAS_REPEAT;
                    }
                }
            }
        } else {
            self.right_das_active = false;
            self.right_das_timer = 0.0;
        }

        // Down movement (soft drop)
        if self.input_handler.is_key_pressed("ArrowDown") {
            if !self.down_das_active {
                // First press - immediate movement
                if self.move_piece(0, 1) {
                    self.score += 1;
                    self.drop_timer = 0.0;
                }
                self.down_das_active = true;
                self.down_das_timer = 0.0;
            } else {
                // Key is held - check DAS timing
                self.down_das_timer += delta_time;
                if self.down_das_timer >= DAS_DELAY / 2.0 {
                    // Faster repeat for down movement
                    while self.down_das_timer >= DAS_REPEAT / 2.0 {
                        if self.move_piece(0, 1) {
                            self.score += 1;
                            self.drop_timer = 0.0;
                        }
                        self.down_das_timer -= DAS_REPEAT / 2.0;
                    }
                }
            }
        } else {
            self.down_das_active = false;
            self.down_das_timer = 0.0;
        }
        if self.input_handler.is_key_just_pressed("ArrowUp") || self.input_handler.is_key_just_pressed("KeyX") {
            self.rotate_piece(true);
        }
        if self.input_handler.is_key_just_pressed("KeyZ") {
            self.rotate_piece(false);
        }
        if self.input_handler.is_key_just_pressed("Space") {
            self.hard_drop();
        }
        if self.input_handler.is_key_just_pressed("ShiftLeft") || self.input_handler.is_key_just_pressed("ShiftRight") {
            self.hold_piece();
        }
        if self.input_handler.is_key_just_pressed("KeyP") {
            self.state = GameState::Paused;
        }
        if self.input_handler.is_key_just_pressed("KeyR") {
            self.restart();
        }

        self.input_handler.update();

        // Gravity
        self.drop_timer += delta_time;
        if self.drop_timer >= self.drop_interval {
            if !self.move_piece(0, 1) {
                self.lock_piece();
            }
            self.drop_timer = 0.0;
        }
    }

    fn restart(&mut self) {
        self.board = [[None; BOARD_WIDTH]; BOARD_HEIGHT];
        self.score = 0;
        self.level = 1;
        self.lines_cleared = 0;
        self.drop_interval = INITIAL_DROP_INTERVAL;
        self.drop_timer = 0.0;
        // Reset DAS timers
        self.left_das_timer = 0.0;
        self.right_das_timer = 0.0;
        self.down_das_timer = 0.0;
        self.left_das_active = false;
        self.right_das_active = false;
        self.down_das_active = false;
        self.held_piece = None;
        self.can_hold = true;
        self.next_piece = Tetromino::random();
        self.spawn_piece();
        self.state = GameState::Playing;
    }

    fn render(&self) {
        let ghost_y = self.calculate_ghost_position();
        self.renderer.render(
            &self.board,
            self.current_piece.as_ref(),
            ghost_y,
            &self.next_piece,
            self.held_piece,
            self.score,
            self.level,
            self.lines_cleared,
            self.best_score,
            self.state,
        );
    }

    fn calculate_ghost_position(&self) -> Option<i32> {
        if let Some(ref piece) = self.current_piece {
            let mut ghost_y = piece.y;
            while !self.check_collision(piece, piece.x, ghost_y + 1) {
                ghost_y += 1;
            }
            Some(ghost_y)
        } else {
            None
        }
    }

    fn load_best_score() -> u32 {
        if let Some(window) = window() {
            if let Ok(Some(storage)) = window.local_storage() {
                if let Ok(Some(score_str)) = storage.get_item("tetris_best_score") {
                    return score_str.parse().unwrap_or(0);
                }
            }
        }
        0
    }

    fn save_best_score(&mut self) {
        if self.score > self.best_score {
            self.best_score = self.score;
            if let Some(window) = window() {
                if let Ok(Some(storage)) = window.local_storage() {
                    let _ = storage.set_item("tetris_best_score", &self.best_score.to_string());
                }
            }
        }
    }

    pub fn start_game_loop(self) -> Result<(), JsValue> {
        let game = Rc::new(RefCell::new(self));
        let game_clone = game.clone();

        let mut last_time = js_sys::Date::now();

        let closure = Rc::new(RefCell::new(None::<Closure<dyn FnMut()>>));
        let closure_clone = closure.clone();

        *closure.borrow_mut() = Some(Closure::wrap(Box::new(move || {
            let now = js_sys::Date::now();
            let delta_time = now - last_time;
            last_time = now;

            let mut game_mut = game_clone.borrow_mut();
            
            // Handle pause toggle
            if game_mut.state == GameState::Paused {
                if game_mut.input_handler.is_key_just_pressed("KeyP") {
                    game_mut.state = GameState::Playing;
                }
                game_mut.input_handler.update();
            }

            game_mut.update(delta_time);
            game_mut.render();

            if let Some(window) = window() {
                window
                    .request_animation_frame(closure_clone.borrow().as_ref().unwrap().as_ref().unchecked_ref())
                    .unwrap();
            }
        }) as Box<dyn FnMut()>));

        if let Some(window) = window() {
            window.request_animation_frame(closure.borrow().as_ref().unwrap().as_ref().unchecked_ref())?;
        }

        Ok(())
    }
}

use wasm_bindgen::prelude::*;
use wasm_bindgen::JsValue;
use web_sys::{CanvasRenderingContext2d, HtmlCanvasElement};
use crate::tetromino::{Tetromino, TetrominoType, BOARD_WIDTH, BOARD_HEIGHT};
use crate::game::GameState;

const CELL_SIZE: f64 = 25.0;
const BOARD_OFFSET_X: f64 = 50.0;
const BOARD_OFFSET_Y: f64 = 50.0;

pub struct Renderer {
    context: CanvasRenderingContext2d,
    canvas: HtmlCanvasElement,
}

impl Renderer {
    pub fn new(context: CanvasRenderingContext2d, canvas: HtmlCanvasElement) -> Result<Self, JsValue> {
        Ok(Renderer { context, canvas })
    }

    pub fn render(
        &self,
        board: &[[Option<TetrominoType>; BOARD_WIDTH]; BOARD_HEIGHT],
        current_piece: Option<&Tetromino>,
        ghost_y: Option<i32>,
        next_piece: &Tetromino,
        held_piece: Option<TetrominoType>,
        score: u32,
        level: u32,
        lines: u32,
        best_score: u32,
        state: GameState,
    ) {
        // Clear canvas
        self.context.set_fill_style(&wasm_bindgen::JsValue::from_str("#000000"));
        self.context.fill_rect(
            0.0,
            0.0,
            self.canvas.width() as f64,
            self.canvas.height() as f64,
        );

        // Draw board background
        self.context.set_fill_style(&wasm_bindgen::JsValue::from_str("#1a1a1a"));
        self.context.fill_rect(
            BOARD_OFFSET_X,
            BOARD_OFFSET_Y,
            BOARD_WIDTH as f64 * CELL_SIZE,
            BOARD_HEIGHT as f64 * CELL_SIZE,
        );

        // Draw grid
        self.context.set_stroke_style(&wasm_bindgen::JsValue::from_str("#333333"));
        self.context.set_line_width(1.0);
        for x in 0..=BOARD_WIDTH {
            self.context.begin_path();
            self.context.move_to(
                BOARD_OFFSET_X + x as f64 * CELL_SIZE,
                BOARD_OFFSET_Y,
            );
            self.context.line_to(
                BOARD_OFFSET_X + x as f64 * CELL_SIZE,
                BOARD_OFFSET_Y + BOARD_HEIGHT as f64 * CELL_SIZE,
            );
            self.context.stroke();
        }
        for y in 0..=BOARD_HEIGHT {
            self.context.begin_path();
            self.context.move_to(
                BOARD_OFFSET_X,
                BOARD_OFFSET_Y + y as f64 * CELL_SIZE,
            );
            self.context.line_to(
                BOARD_OFFSET_X + BOARD_WIDTH as f64 * CELL_SIZE,
                BOARD_OFFSET_Y + y as f64 * CELL_SIZE,
            );
            self.context.stroke();
        }

        // Draw locked pieces
        for (y, row) in board.iter().enumerate() {
            for (x, cell) in row.iter().enumerate() {
                if let Some(piece_type) = cell {
                    self.draw_cell(x as i32, y as i32, piece_type.color(), 1.0);
                }
            }
        }

        // Draw ghost piece
        if let (Some(piece), Some(y)) = (current_piece, ghost_y) {
            for (dy, row) in piece.shape().iter().enumerate() {
                for (dx, &cell) in row.iter().enumerate() {
                    if cell {
                        let x = piece.x + dx as i32;
                        let board_y = y + dy as i32;
                        if board_y >= 0 {
                            self.draw_cell(x, board_y, piece.piece_type.color(), 0.2);
                        }
                    }
                }
            }
        }

        // Draw current piece
        if let Some(piece) = current_piece {
            for (dy, row) in piece.shape().iter().enumerate() {
                for (dx, &cell) in row.iter().enumerate() {
                    if cell {
                        let x = piece.x + dx as i32;
                        let y = piece.y + dy as i32;
                        if y >= 0 {
                            self.draw_cell(x, y, piece.piece_type.color(), 1.0);
                        }
                    }
                }
            }
        }

        // Draw UI
        self.draw_ui(next_piece, held_piece, score, level, lines, best_score, state);
    }

    fn draw_cell(&self, x: i32, y: i32, color: &str, alpha: f64) {
        self.context.set_global_alpha(alpha);
        self.context.set_fill_style(&wasm_bindgen::JsValue::from_str(color));
        self.context.fill_rect(
            BOARD_OFFSET_X + x as f64 * CELL_SIZE + 1.0,
            BOARD_OFFSET_Y + y as f64 * CELL_SIZE + 1.0,
            CELL_SIZE - 2.0,
            CELL_SIZE - 2.0,
        );
        self.context.set_global_alpha(1.0);
    }

    fn draw_ui(
        &self,
        next_piece: &Tetromino,
        held_piece: Option<TetrominoType>,
        score: u32,
        level: u32,
        lines: u32,
        best_score: u32,
        state: GameState,
    ) {
        let ui_x = BOARD_OFFSET_X + BOARD_WIDTH as f64 * CELL_SIZE + 20.0;
        let mut ui_y = BOARD_OFFSET_Y;

        self.context.set_fill_style(&wasm_bindgen::JsValue::from_str("#ffffff"));
        self.context.set_font("16px 'Courier New', monospace");

        // Score
        self.context.fill_text("SCORE", ui_x, ui_y).unwrap();
        ui_y += 20.0;
        self.context.fill_text(&score.to_string(), ui_x, ui_y).unwrap();
        ui_y += 40.0;

        // Best Score
        self.context.fill_text("BEST", ui_x, ui_y).unwrap();
        ui_y += 20.0;
        self.context.fill_text(&best_score.to_string(), ui_x, ui_y).unwrap();
        ui_y += 40.0;

        // Level
        self.context.fill_text("LEVEL", ui_x, ui_y).unwrap();
        ui_y += 20.0;
        self.context.fill_text(&level.to_string(), ui_x, ui_y).unwrap();
        ui_y += 40.0;

        // Lines
        self.context.fill_text("LINES", ui_x, ui_y).unwrap();
        ui_y += 20.0;
        self.context.fill_text(&lines.to_string(), ui_x, ui_y).unwrap();
        ui_y += 40.0;

        // Next piece
        self.context.fill_text("NEXT", ui_x, ui_y).unwrap();
        ui_y += 25.0;
        self.draw_preview_piece(next_piece, ui_x, ui_y);
        ui_y += 80.0;

        // Hold piece
        self.context.fill_text("HOLD", ui_x, ui_y).unwrap();
        ui_y += 25.0;
        if let Some(piece_type) = held_piece {
            let held = Tetromino::new(piece_type);
            self.draw_preview_piece(&held, ui_x, ui_y);
        }

        // Game state overlays
        match state {
            GameState::Paused => {
                self.draw_overlay("PAUSED", "Press P to resume");
            }
            GameState::GameOver => {
                self.draw_overlay("GAME OVER", "Press R to restart");
            }
            _ => {}
        }
    }

    fn draw_preview_piece(&self, piece: &Tetromino, x: f64, y: f64) {
        let preview_size = 15.0;
        for (dy, row) in piece.shape().iter().enumerate() {
            for (dx, &cell) in row.iter().enumerate() {
                if cell {
                    self.context.set_fill_style(&wasm_bindgen::JsValue::from_str(piece.piece_type.color()));
                    self.context.fill_rect(
                        x + dx as f64 * preview_size,
                        y + dy as f64 * preview_size,
                        preview_size - 1.0,
                        preview_size - 1.0,
                    );
                }
            }
        }
    }

    fn draw_overlay(&self, title: &str, message: &str) {
        let center_x = self.canvas.width() as f64 / 2.0;
        let center_y = self.canvas.height() as f64 / 2.0;

        // Semi-transparent background
        self.context.set_fill_style(&wasm_bindgen::JsValue::from_str("rgba(0, 0, 0, 0.8)"));
        self.context.fill_rect(
            BOARD_OFFSET_X,
            center_y - 60.0,
            BOARD_WIDTH as f64 * CELL_SIZE,
            120.0,
        );

        // Title
        self.context.set_fill_style(&wasm_bindgen::JsValue::from_str("#ffffff"));
        self.context.set_font("bold 32px 'Courier New', monospace");
        self.context.set_text_align("center");
        self.context.fill_text(title, center_x, center_y - 10.0).unwrap();

        // Message
        self.context.set_font("16px 'Courier New', monospace");
        self.context.fill_text(message, center_x, center_y + 20.0).unwrap();
        
        self.context.set_text_align("left");
    }
}

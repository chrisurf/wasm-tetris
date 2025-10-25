use wasm_bindgen::prelude::*;
use web_sys::{window, Document, HtmlCanvasElement, CanvasRenderingContext2d};

mod game;
mod tetromino;
mod input;
mod renderer;
mod audio;

use game::Game;

// Called when the wasm module is instantiated
#[wasm_bindgen(start)]
pub fn main() -> Result<(), JsValue> {
    // Set panic hook for better error messages in the browser console
    #[cfg(feature = "console_error_panic_hook")]
    console_error_panic_hook::set_once();

    web_sys::console::log_1(&"WASM module loaded successfully".into());
    Ok(())
}

#[wasm_bindgen]
pub fn start_game() -> Result<(), JsValue> {
    let window = window().expect("no global `window` exists");
    let document = window.document().expect("should have a document on window");
    
    let canvas = document
        .get_element_by_id("game-canvas")
        .expect("canvas element not found")
        .dyn_into::<HtmlCanvasElement>()?;
    
    let context = canvas
        .get_context("2d")?
        .expect("failed to get 2d context")
        .dyn_into::<CanvasRenderingContext2d>()?;

    web_sys::console::log_1(&"Starting Tetris game...".into());
    
    let game = Game::new(canvas, context)?;
    game.start_game_loop()?;
    
    Ok(())
}

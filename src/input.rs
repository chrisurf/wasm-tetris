use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::{window, KeyboardEvent};
use std::collections::HashSet;

pub struct InputHandler {
    pressed_keys: HashSet<String>,
    just_pressed_keys: HashSet<String>,
    previous_keys: HashSet<String>,
}

impl InputHandler {
    pub fn new() -> Result<Self, JsValue> {
        let handler = InputHandler {
            pressed_keys: HashSet::new(),
            just_pressed_keys: HashSet::new(),
            previous_keys: HashSet::new(),
        };

        // Set up event listeners
        if let Some(window) = window() {
            let pressed_keys_clone = std::rc::Rc::new(std::cell::RefCell::new(handler.pressed_keys.clone()));
            let pressed_keys_clone2 = pressed_keys_clone.clone();

            // Keydown event
            let keydown_closure = Closure::wrap(Box::new({
                let pressed_keys = pressed_keys_clone.clone();
                move |event: KeyboardEvent| {
                    event.prevent_default();
                    let code = event.code();
                    pressed_keys.borrow_mut().insert(code);
                }
            }) as Box<dyn FnMut(_)>);

            window.add_event_listener_with_callback(
                "keydown",
                keydown_closure.as_ref().unchecked_ref(),
            )?;
            keydown_closure.forget();

            // Keyup event
            let keyup_closure = Closure::wrap(Box::new(move |event: KeyboardEvent| {
                let code = event.code();
                pressed_keys_clone2.borrow_mut().remove(&code);
            }) as Box<dyn FnMut(_)>);

            window.add_event_listener_with_callback(
                "keyup",
                keyup_closure.as_ref().unchecked_ref(),
            )?;
            keyup_closure.forget();

            // Store the pressed_keys reference
            GLOBAL_PRESSED_KEYS.with(|keys| {
                *keys.borrow_mut() = Some(pressed_keys_clone);
            });
        }

        Ok(handler)
    }

    pub fn is_key_pressed(&self, key: &str) -> bool {
        GLOBAL_PRESSED_KEYS.with(|keys| {
            if let Some(ref keys_rc) = *keys.borrow() {
                keys_rc.borrow().contains(key)
            } else {
                false
            }
        })
    }

    pub fn is_key_just_pressed(&self, key: &str) -> bool {
        self.just_pressed_keys.contains(key)
    }

    pub fn update(&mut self) {
        // Update just_pressed based on current and previous frame
        let current_keys: HashSet<String> = GLOBAL_PRESSED_KEYS.with(|keys| {
            if let Some(ref keys_rc) = *keys.borrow() {
                keys_rc.borrow().clone()
            } else {
                HashSet::new()
            }
        });

        self.just_pressed_keys = current_keys
            .difference(&self.previous_keys)
            .cloned()
            .collect();

        self.previous_keys = current_keys;
        self.pressed_keys = self.previous_keys.clone();
    }
}

// Global state for keyboard input (simplified for WASM)
thread_local! {
    static GLOBAL_PRESSED_KEYS: std::cell::RefCell<Option<std::rc::Rc<std::cell::RefCell<HashSet<String>>>>> = 
        std::cell::RefCell::new(None);
}

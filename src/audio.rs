use wasm_bindgen::prelude::*;
use web_sys::{window, AudioContext, OscillatorType, OscillatorNode, GainNode};
use std::rc::Rc;
use std::cell::RefCell;

pub struct AudioEngine {
    context: Option<Rc<AudioContext>>,
    muted: bool,
}

impl AudioEngine {
    pub fn new() -> Result<Self, JsValue> {
        let context = if let Some(window) = window() {
            AudioContext::new().ok().map(Rc::new)
        } else {
            None
        };

        Ok(AudioEngine {
            context,
            muted: false,
        })
    }

    fn play_tone(&self, frequency: f32, duration: f64) {
        if self.muted {
            return;
        }

        if let Some(ref context) = self.context {
            let _ = (|| -> Result<(), JsValue> {
                let oscillator = context.create_oscillator()?;
                let gain = context.create_gain()?;

                oscillator.set_type(OscillatorType::Square);
                oscillator.frequency().set_value(frequency);

                gain.gain().set_value(0.1);

                oscillator.connect_with_audio_node(&gain)?;
                gain.connect_with_audio_node(&context.destination())?;

                oscillator.start()?;
                oscillator.stop_with_when(context.current_time() + duration)?;

                Ok(())
            })();
        }
    }

    pub fn play_move(&self) {
        self.play_tone(200.0, 0.05);
    }

    pub fn play_rotate(&self) {
        self.play_tone(300.0, 0.05);
    }

    pub fn play_hard_drop(&self) {
        self.play_tone(150.0, 0.1);
    }

    pub fn play_line_clear(&self) {
        // Play a sequence of tones
        self.play_tone(400.0, 0.1);
        self.play_tone(500.0, 0.1);
        self.play_tone(600.0, 0.15);
    }

    pub fn play_game_over(&self) {
        self.play_tone(200.0, 0.3);
        self.play_tone(150.0, 0.5);
    }

    pub fn toggle_mute(&mut self) {
        self.muted = !self.muted;
    }
}

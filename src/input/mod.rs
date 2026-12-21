/*!
 * An interface for managing input from any source (e.g. keyboard).
 *
 * The **Input** module is solely responsible for abstracting the input into a simple struct/object
 * so that callers don't concern themselves with the input source, and only handle the events.
 */

use crate::input::keyboard::Keyboard;
use crossterm::event::KeyEvent;
use std::time::Instant;

mod keyboard;

#[derive(Debug, Default)]
pub struct Input {
    /// Holding / Pressed A
    pub reset: bool,
    /// Pressed B
    pub light: bool,
    /// Pressed C
    pub mode: bool,
    /// Holding / Pressed D
    pub start: bool,
    /// Pressed Esc or Q
    pub quit: bool,
    /// Key held state
    pub key_held: KeyHeldState,
    /// Links keyboard input method
    keyboard: Keyboard,
}

impl Input {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn update(&mut self, key_events: &[KeyEvent]) {
        // update the keyboard
        let keyboard = self.keyboard.update(key_events);

        // held down keys should remain active while the input source is held down
        self.reset = keyboard.reset;
        self.start = keyboard.start;

        // one-time keys are always reset
        self.light = keyboard.light;
        self.mode = keyboard.mode;
        self.quit = keyboard.quit;

        // held down duration
        self.key_held = keyboard.key_held;
    }
}

#[derive(Debug, Default, Clone, Copy)]
pub struct InputState {
    pub reset: bool,
    pub light: bool,
    pub mode: bool,
    pub start: bool,
    pub quit: bool,
    pub key_held: KeyHeldState,
}

impl InputState {
    /// clear one-shot key presses (those not required for held down behaviour)
    fn clear_pressed(&mut self) {
        self.light = false;
        self.mode = false;
    }
}

#[derive(Debug, Clone, Copy)]
pub struct KeyHeldState {
    pub held_instant: Instant,
}

impl KeyHeldState {
    pub fn reset_held(&mut self) {
        self.held_instant = Instant::now();
    }
}

impl Default for KeyHeldState {
    fn default() -> Self {
        KeyHeldState {
            held_instant: Instant::now(),
        }
    }
}

/*!
 * Handles the application state.
 */

#[derive(Debug, Default)]
pub struct App {
    /// Is `true` when users enters the setting screen.
    pub input_active: bool,
}

#[allow(dead_code)]
impl App {
    pub fn enter_setting_screen(&mut self) {
        self.input_active = true;
    }

    pub fn leave_setting_screen(&mut self) {
        self.input_active = false;
    }
}

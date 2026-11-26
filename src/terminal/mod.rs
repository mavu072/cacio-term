/*!
 * An abstraction over the terminal.
 *
 * The **Terminal** module reads, handles and returns key events to the caller.
 * It will probably communicate with the TUI at some point.
 */

use std::time::Duration;

use color_eyre::eyre::{Context, Result};
use crossterm::{
    event::{self, Event, KeyEvent},
    execute,
    style::Print,
};

pub struct Terminal;

impl Terminal {
    /// Initialises the terminal.
    ///
    /// Note: All this does now, is print a line at initialisation, but in future it will be the correct
    /// place to perform work and declare values that are needed when initialising the terminal.
    pub fn init() -> Result<Self> {
        let mut stdout = std::io::stdout();
        execute!(stdout, Print("Initialising terminal...\n"))
            .wrap_err("Failed to initialise terminal")?;

        Ok(Self)
    }

    /// Reads and returns all terminal events.
    ///
    /// Note: In the `match` block this abstraction leaves room for this module to react to specific events
    /// and omit them from the caller. The Resize event is handled by a stub demonstrating how to handle
    /// such events in the future.
    pub fn read_events(&self) -> Result<Vec<KeyEvent>> {
        let mut events = vec![];

        loop {
            // Checks if an event is available
            let poll = event::poll(Duration::ZERO).wrap_err("Failed to poll terminal input")?;
            if !poll {
                break;
            }

            // Reads an event if available
            let input_event = event::read().wrap_err("Failed to read terminal input")?;
            match input_event {
                Event::Key(key) => {
                    // dbg!(&key);
                    events.push(key)
                }
                Event::Resize(col, rows) => {
                    println!("Terminal window resized -> Col: {} Row: {}", col, rows)
                }
                _ => {}
            }
        }

        Ok(events)
    }
}

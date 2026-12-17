/*!
 * A simple digital watch emulator for the terminal.
 *
 * ## Created
 * - Author: Avuyile Mgxotshwa
 * - Date: 10 October 2026
 *
 * ## Contributors
 * - Avuyile Mgxotshwa <mavu072@noreply.codeberg.org>
 *
 * ## Licence
 * Refer to LICENSE file.
 */

use crate::datetime::clock;
use color_eyre::eyre::Result;
use std::env;

mod datetime;
mod init;
mod input;
mod terminal;

fn main() -> Result<()> {
    let flags: Vec<String> = env::args().collect();

    // cargo run -- help
    if flags.contains(&String::from("help")) {
        init::print_help();
    }

    let date_time_input = datetime::DateTimeInput::new(0, 0, 0, 7, 12, 2026);
    let mut clock = clock::CustomClock::new(&date_time_input);

    let term = terminal::Terminal::init()?;
    let mut input = input::Input::new();
    println!("Listening for input...");

    // let mut input = input_wrapper.lock().unwrap();
    while !input.quit {
        // read terminal input
        let events = term.read_events()?;
        input.update(&events);

        if input.reset {
            println!("A pressed");
        }
        if input.light {
            println!("B pressed");
            let curr_clock = clock.clock_as_str();
            println!("B Checked Time: {:?}", curr_clock);
        }
        if input.mode {
            println!("C pressed");
        }
        if input.start {
            println!("D pressed");
        }
        if input.quit {
            println!("Esc/Q pressed");
        }
    }

    println!(">>>>> Gracefully shutting down! >>>>>");

    Ok(())
}

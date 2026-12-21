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

mod app;
mod datetime;
mod init;
mod input;
mod terminal;

fn main() -> Result<()> {
    init::cli_args();

    let app = app::App::default();

    let date_time_input = datetime::DateTimeInput::new(0, 0, 0, 7, 12, 2026);
    let mut clock = clock::Clock::new(&date_time_input, clock::HourFormat::TwelveHour);

    let term = terminal::Terminal::init()?;
    let mut input = input::Input::new();
    println!("Listening for input...");

    while !input.quit {
        // read terminal input
        let events = term.read_events()?;
        input.update(&events);

        if input.reset {
            println!("A pressed");
            dbg!(&input.key_held.held_instant.elapsed());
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

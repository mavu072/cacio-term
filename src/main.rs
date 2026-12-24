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

use color_eyre::eyre::Result;

mod datetime;
mod init;
mod input;
mod terminal;

fn main() -> Result<()> {
    init::cli_args();

    let term = terminal::Terminal::init()?;
    let mut input = input::Input::new();
    println!("Listening for input...");

    while !input.quit {
        // read terminal input
        let events = term.read_events()?;
        input.update(&events);

        if input.reset {
            println!("A pressed");
        }
        if input.light {
            println!("B pressed");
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

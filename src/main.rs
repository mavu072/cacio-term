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
    let flags: Vec<String> = env::args().collect();

    // cargo run -- help
    if flags.contains(&String::from("help")) {
        init::print_help();
    }

    let term = terminal::Terminal::init()?;
    let mut input = input::Input::new();
    println!("Listening for input...");

    let date_time_input = datetime::DateTimeInput::new(0, 0, 0, 7, 12, 2026);
    let mut clock = datetime::clock::CustomClock::new(&date_time_input);

    // program loop
    while !input.quit {
        // read terminal input
        let events = term.read_events()?;
        input.update(&events);

        clock.tick();
        println!("{:?}", &clock.clock_as_str());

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

    println!(">>>>> Gracefully shutting down...");

    Ok(())
}

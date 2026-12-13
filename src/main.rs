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

use std::{
    env,
    sync::{Arc, Mutex},
    thread,
    time::{self, Duration},
};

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

    // Thread Safety:
    // `Arc` wraps an object so multiple threads can access it without ownership conflicts.
    // `Mutex` wraps the data so we can safely mutate it.

    let term = terminal::Terminal::init()?;
    let mut input = input::Input::new();

    let date_time_input = datetime::DateTimeInput::new(0, 0, 0, 7, 12, 2026);

    let clock = Arc::new(Mutex::new(datetime::clock::CustomClock::new(
        &date_time_input,
    )));

    // let mut killed = false;
    let mut handles = vec![];
    {
        let clock = Arc::clone(&clock);
        let handle = thread::spawn(move || {
            let mut mutable_clock = clock.lock().unwrap();
            loop {
                mutable_clock.tick();
                // println!("Thread {:?}", &mutable_clock.clock_as_str());
                //
                //                 if killed {
                //                     break;
                //                 }
            }
        });
        handles.push(handle);
    }

    println!("Listening for input...");
    // program loop
    while !input.quit {
        // read terminal input
        let events = term.read_events()?;
        input.update(&events);

        // clock.tick();
        // println!("{:?}", &clock.clock_as_str());

        if input.reset {
            println!("A pressed");
            // println!("A called {:?}", &clock.lock().unwrap().clock_as_str());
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
            // killed = true;
        }
    }

    for handle in handles {
        handle.join().unwrap();
    }

    println!("Main thread {:?}", &clock.lock().unwrap().clock_as_str());

    println!(">>>>> Gracefully shutting down...");

    Ok(())
}

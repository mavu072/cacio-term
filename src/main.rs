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
use std::{
    env,
    sync::{Arc, Mutex},
    thread,
};

mod datetime;
mod init;
mod input;
mod terminal;

#[derive(Debug, Default)]
struct App {
    quit: bool,
}

impl App {
    pub fn quit(&self) -> bool {
        self.quit
    }

    pub fn set_quit(&mut self, quit: bool) -> &Self {
        self.quit = quit;
        self
    }
}

fn main() -> Result<()> {
    let flags: Vec<String> = env::args().collect();

    // cargo run -- help
    if flags.contains(&String::from("help")) {
        init::print_help();
    }

    // Thread Safety:
    // `Arc` wraps an object so multiple threads can access it without ownership conflicts.
    // `Mutex` wraps the data so we can safely mutate it using locks to prevent races.

    let app = Arc::new(Mutex::new(App::default()));
    let term = Arc::new(terminal::Terminal::init()?);
    let input = Arc::new(Mutex::new(input::Input::new()));

    let date_time_input = datetime::DateTimeInput::new(0, 0, 0, 7, 12, 2026);
    let clock = Arc::new(Mutex::new(clock::CustomClock::new(&date_time_input)));

    let mut thread_handles = vec![];
    // Thread 1 -- Constantly updates the clock state and reads app state to know when to stop loops.
    {
        // thread-safe wrappers
        let app_wrapper = Arc::clone(&app);
        let clock_wrapper = Arc::clone(&clock);
        // thread spawn
        let clock_thread = thread::spawn(move || -> Result<()> {
            loop {
                let mut clock = clock_wrapper.lock().unwrap();
                let app = app_wrapper.lock().unwrap();

                clock.tick();
                if app.quit() {
                    break;
                }
            }
            Ok(())
        });
        thread_handles.push(clock_thread);
    }
    // Thread 2 -- Updates app & input state and reads the clock state.
    {
        println!("Listening for input...");

        // thread-safe wrappers
        let app_wrapper = Arc::clone(&app);
        let term_wrapper = Arc::clone(&term);
        let input_wrapper = Arc::clone(&input);
        let clock_wrapper = Arc::clone(&clock);
        // thread spawn
        let input_thread = thread::spawn(move || -> Result<()> {
            let mut input = input_wrapper.lock().unwrap();
            while !input.quit {
                // read terminal input
                let events = term_wrapper.read_events()?;
                input.update(&events);

                if input.reset {
                    println!("A pressed");
                }
                if input.light {
                    println!("B pressed");
                    let curr_clock = clock_wrapper.lock().unwrap();
                    println!("B Checked Time: {:?}", curr_clock.clock_as_str());
                }
                if input.mode {
                    println!("C pressed");
                }
                if input.start {
                    println!("D pressed");
                }
                if input.quit {
                    println!("Esc/Q pressed");

                    let mut app = app_wrapper.lock().unwrap();
                    app.set_quit(true);
                }
            }

            Ok(())
        });
        thread_handles.push(input_thread);
    }

    // Joining threads into main to end program
    for handle in thread_handles {
        handle.join().unwrap()?;
    }

    println!(">>>>> Gracefully shutting down...");

    Ok(())
}

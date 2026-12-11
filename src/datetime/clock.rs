/*!
 * Manage the clock time.
 */

use chrono::{Duration, NaiveDateTime};

use crate::datetime::DateTimeInput;
use crate::datetime::util;

#[derive(Debug)]
pub struct CustomClock {
    /// A live clock derived from the custom date time set by the user.
    clock: NaiveDateTime,
    // A custom date time from user input.
    //
    // The user sets the time as they would on a real digital watch.
    // This value is user controlled and can be based on any timezone.
    // This value is the starting point of the clock. Naturally, it is
    // never written to once initialized, it is only used to derive the clock.
    // datetime: DateTimeInput,
}

// constructors
impl CustomClock {
    /// Constructs a new Custom Date Time.
    pub fn new(date_time_input: &DateTimeInput) -> Self {
        CustomClock {
            clock: date_time_input.to_naive_date_time(),
            // datetime: date_time_input.to_owned(),
        }
    }
}

// functionality
impl CustomClock {
    /// Start clock ticking.
    pub fn init(&mut self) {
        loop {
            self.tick();
            println!("{:?}", &self.clock_as_str());
        }
    }

    /// Advances the time by 0.1 millisecond / 100 microsecond.
    /// This simulates a 1-second tick on a clock.
    ///
    /// Why 0.1ms?
    /// I tried this with 1ms and time moved way faster in the realword, and 5 minutes passed by in mere seconds.
    pub fn tick(&mut self) {
        self.clock = self.clock + Duration::microseconds(100);
    }

    /// Returns current clock time as a formatted string.
    pub fn clock_as_str(&self) -> String {
        self.clock.format(util::DATE_FORMAT_24H).to_string()
    }
}

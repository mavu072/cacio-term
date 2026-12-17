/*!
 * Manage the clock time.
 */

use chrono::NaiveDateTime;
use std::time::Instant;

use crate::datetime::DateTimeInput;
use crate::datetime::util;

#[derive(Debug)]
pub struct CustomClock {
    /// A live clock derived from the custom date time set by the user.
    clock: NaiveDateTime,
    /// A monotonic clock moves one direction - forward.
    ///
    /// Read from the system time using the hardware's quarzt crystal like a real watch.
    /// This value is captured when an instance of this object is initially created, it
    /// is never updated but only read from to calculate the elapsed time for incrementing
    /// the live clock.
    monotonic_clock: Instant,
}

// constructors
impl CustomClock {
    /// Constructs a new Custom Date Time.
    pub fn new(date_time_input: &DateTimeInput) -> Self {
        CustomClock {
            clock: date_time_input.to_naive_date_time(),
            monotonic_clock: Instant::now(),
        }
    }
}

// functionality
impl CustomClock {
    /// Increments the live clock by the elapsed time.
    pub fn update(&mut self) {
        let elapsed = Instant::now() - self.monotonic_clock;
        self.clock = self.clock + elapsed;
        // dbg!(&self, &elapsed);
    }

    /// Returns current clock time as a formatted string.
    pub fn clock_as_str(&mut self) -> String {
        self.update();
        self.clock.format(util::DATE_FORMAT_24H).to_string()
    }
}

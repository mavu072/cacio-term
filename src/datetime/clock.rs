/*!
 * Manage the clock time.
 */

use chrono::NaiveDateTime;
use std::time::Instant;

use crate::datetime::DateTimeInput;
use crate::datetime::util;

#[derive(Debug)]
pub struct Clock {
    /// A `NaiveDateTime` object derived from the custom date time set by the user.
    user_datetime: NaiveDateTime,
    /// A monotonic instant captured at object creation.
    ///
    /// A monotonic clock moves one direction - forward.
    /// Its read from the system time using the hardware's quarzt crystal like a real watch.
    /// This value is captured when an instance of this object is initially created, it is never updated.
    /// It is only read to calculate the elapsed duration for calculating the current time.
    start_monotonic_instant: Instant,
}

// constructors
impl Clock {
    /// Constructs a new Custom Date Time.
    pub fn new(date_time_input: &DateTimeInput) -> Self {
        Clock {
            user_datetime: date_time_input.to_naive_date_time(),
            start_monotonic_instant: Instant::now(),
        }
    }
}

// functionality
impl Clock {
    /// Calculates the current time.
    ///
    /// Uses the start monotonic instant to calculate the elapsed duration since the clock initialized.
    /// The elapsed duration is added to the user_datetime input captured at initialization.
    ///
    /// Example: User sets time to 19:30, the `start_monotonic_instant` and `user_datetime` is also 19:30,
    /// after 30min, the `current_monotonic_instant` is also 30min. This function adds the 30min to the
    /// `user_datetime` to get the current time.
    pub fn current(&mut self) -> NaiveDateTime {
        let current_monotonic_instant = Instant::now();
        let elapsed_duration = current_monotonic_instant - self.start_monotonic_instant;
        self.user_datetime + elapsed_duration
    }

    /// Returns current clock time as a formatted string.
    pub fn clock_as_str(&mut self) -> String {
        self.current().format(util::DATE_FORMAT_24H).to_string()
    }
}

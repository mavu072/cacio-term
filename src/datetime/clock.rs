/*!
 * Manage the clock time.
 */

use crate::datetime::DateTimeInput;
use crate::datetime::clock::HourFormat::{TwelveHour, TwentyFourHour};
use crate::datetime::util;
use chrono::NaiveDateTime;
use std::time::Instant;

#[allow(dead_code)]
#[derive(Debug)]
pub enum HourFormat {
    TwelveHour,
    TwentyFourHour,
}

#[derive(Debug)]
pub struct Clock {
    /// User defined date time.
    ///
    /// A `NaiveDateTime` object derived from the custom date time set by the user.
    user_datetime: NaiveDateTime,
    /// User defined hour format.
    user_hour_format: HourFormat,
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
    pub fn new(date_time_input: &DateTimeInput, hour_fmt: HourFormat) -> Self {
        Clock {
            user_datetime: date_time_input.to_naive_date_time(),
            user_hour_format: hour_fmt,
            start_monotonic_instant: Instant::now(),
        }
    }
}

// functionality
impl Clock {
    /// Calculates the current date & time.
    ///
    /// How:
    /// Uses the start monotonic instant to calculate the elapsed duration since the clock initialized.
    /// The elapsed duration is added to the user_datetime input captured at initialization.
    ///
    /// Example: User defines their local time as 19:30, the `start_monotonic_instant` and `user_datetime` captures 19:30.
    /// After 30min, the time is 20:00. This function adds the 30min elapsed to the `user_datetime` which is the current time.
    pub fn current_datetime(&mut self) -> NaiveDateTime {
        self.user_datetime + self.start_monotonic_instant.elapsed()
    }

    /// Returns current clock time as a formatted string.
    pub fn clock_as_str(&mut self) -> String {
        let user_format = match self.user_hour_format {
            TwelveHour => util::TIME_12H_FORMAT,
            TwentyFourHour => util::TIME_24H_FORMAT,
        };

        self.current_datetime().format(user_format).to_string()
    }
}

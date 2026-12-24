/*!
 * Manage the clock time.
 */

use crate::datetime::util;
use chrono::{Datelike, NaiveDateTime};
use std::time::Instant;

#[allow(dead_code)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TimeFormat {
    TwelveHour,
    TwentyFourHour,
}

impl TimeFormat {
    pub fn format_pattern(&self) -> &'static str {
        match self {
            TimeFormat::TwelveHour => util::TIME_12H_FORMAT,
            TimeFormat::TwentyFourHour => util::TIME_24H_FORMAT,
        }
    }
}

#[allow(dead_code)]
#[derive(Debug)]
pub struct Clock {
    /// A `NaiveDateTime` object derived from the date time input entered by the user.
    start_datetime: NaiveDateTime,
    /// A monotonic instant captured at object creation.
    ///
    /// A monotonic clock moves one direction - forward.
    /// Its read from the system time using the hardware's quarzt crystal like a real watch.
    /// This value is captured when an instance of this object is initially created, it is never updated.
    /// It is only read to calculate the elapsed duration for calculating the current time.
    start_monotonic_instant: Instant,
    /// Time format that can be changed by the user.
    pub time_format: TimeFormat,
}

#[allow(dead_code)]
impl Clock {
    /// Constructs a new Clock.
    pub fn new(date_time: NaiveDateTime) -> Self {
        Clock {
            start_datetime: date_time,
            start_monotonic_instant: Instant::now(),
            time_format: TimeFormat::TwelveHour,
        }
    }

    /// Calculates the current date & time.
    ///
    /// How:
    /// Uses the start monotonic instant to calculate the elapsed duration since the clock initialized.
    /// The elapsed duration is added to the user_datetime input captured at initialization.
    ///
    /// Example: User defines their local time as 19:30, the `start_monotonic_instant` and `start_datetime` captures 19:30.
    /// After 30min, the time is 20:00. This function adds the 30min elapsed to the `start_datetime` which is the current time.
    pub fn current_datetime(&mut self) -> NaiveDateTime {
        self.start_datetime + self.start_monotonic_instant.elapsed()
    }

    /// Changes the clock time format. The default is 12 hour.
    pub fn change_time_format(&mut self, fmt: TimeFormat) -> &Self {
        self.time_format = fmt;
        self
    }

    /// Get current clock time as a formatted string.
    pub fn time_as_str(&mut self) -> String {
        self.current_datetime()
            .format(self.time_format.format_pattern())
            .to_string()
    }

    /// Returns current clock date as `(day, month, year)`.
    pub fn date_as_tuple(&mut self) -> (u32, u32, i32) {
        let curr = self.current_datetime();
        (curr.day(), curr.month(), curr.year())
    }
}

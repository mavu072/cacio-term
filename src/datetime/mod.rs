/*!
 * An interface for storing the captured state for the date and time.
 */

use chrono::{NaiveDate, NaiveDateTime};

pub mod clock;
pub mod tests;
pub mod util;

#[derive(Debug, Clone, Copy)]
pub struct DateTimeInput {
    year: i32,
    month: u32,
    day: u32,
    hour: u32,
    min: u32,
    sec: u32,
}

// functionality
impl DateTimeInput {
    /// Constructs a `DateTimeInput` from given arguments.
    pub fn new(sec: u32, min: u32, hour: u32, day: u32, month: u32, year: i32) -> Self {
        DateTimeInput {
            sec,
            min,
            hour,
            day,
            month,
            year,
        }
    }

    /// Makes a `NaiveDateTime` from current `DateTimeInput`.
    pub fn to_naive_date_time(&self) -> NaiveDateTime {
        NaiveDate::from_ymd_opt(self.year, self.month, self.day)
            .unwrap()
            .and_hms_opt(self.hour, self.min, self.sec)
            .unwrap()
    }
}

// Getters
#[allow(dead_code)]
impl DateTimeInput {
    pub fn sec(&self) -> u32 {
        self.sec
    }

    pub fn min(&self) -> u32 {
        self.min
    }

    pub fn hour(&self) -> u32 {
        self.hour
    }

    pub fn day(&self) -> u32 {
        self.day
    }

    pub fn month(&self) -> u32 {
        self.month
    }

    pub fn year(&self) -> i32 {
        self.year
    }
}

// Setters
#[allow(dead_code)]
impl DateTimeInput {
    pub fn set_second(&mut self, second: u32) -> &Self {
        self.sec = second;
        self
    }

    pub fn set_minute(&mut self, minute: u32) -> &Self {
        self.min = minute;
        self
    }

    pub fn set_hour(&mut self, hour: u32) -> &Self {
        self.hour = hour;
        self
    }

    pub fn set_date(&mut self, day: u32) -> &Self {
        self.day = day;
        self
    }

    pub fn set_month(&mut self, month: u32) -> &Self {
        self.month = month;
        self
    }

    pub fn set_year(&mut self, year: i32) -> &Self {
        self.year = year;
        self
    }
}

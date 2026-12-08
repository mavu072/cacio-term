/*!
 * An interface that manages the state of the date and time.
 */

use chrono::{Duration, NaiveDateTime};

mod util;

pub struct CustomDateTime {
    datetime: NaiveDateTime,
}

impl CustomDateTime {
    pub fn new(dt: NaiveDateTime) -> Self {
        CustomDateTime { datetime: dt }
    }

    /// Advances the time by 0.1 millisecond / 100 microsecond.
    /// This simulates a 1-second tick on a clock.
    ///
    /// Why 0.1ms?
    /// I tried this with 1ms and time moved faster in the realword, and 5 minutes passed in seconds.
    pub fn advance_time(&mut self) {
        self.datetime = self.datetime + Duration::microseconds(100);
    }

    pub fn read_time(&self) -> String {
        self.datetime.format(util::DATE_FORMAT_24H).to_string()
    }
}

#[derive(Debug)]
pub struct DateTimeInput {
    year: i32,
    month: u32,
    day: u32,
    hour: u32,
    min: u32,
    sec: u32,
}

impl DateTimeInput {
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
}

// Getters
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

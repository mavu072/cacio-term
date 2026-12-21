/*!
 * An interface for storing the captured state for the date and time.
 */

use chrono::{NaiveDate, NaiveDateTime};

pub mod clock;
pub mod tests;
pub mod util;

#[derive(Debug, Clone, Copy)]
pub enum FocusedUnitInput {
    Year,
    Month,
    Day,
    Hour,
    Minute,
    Second,
}

#[derive(Debug, Clone, Copy)]
pub struct DateTimeInput {
    pub year: i32,
    pub month: u32,
    pub day: u32,
    pub hour: u32,
    pub min: u32,
    pub sec: u32,
    // Link focused input
    pub focused_unit: Option<FocusedUnitInput>,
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
            focused_unit: None,
        }
    }

    /// Makes a `NaiveDateTime` from current `DateTimeInput`.
    pub fn as_naive_date_time(&self) -> NaiveDateTime {
        NaiveDate::from_ymd_opt(self.year, self.month, self.day)
            .unwrap()
            .and_hms_opt(self.hour, self.min, self.sec)
            .unwrap()
    }
}

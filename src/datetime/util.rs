/*!
 * A module for date & time related functions.
 */

use chrono::{DateTime, Local};

// Default Hour Format
pub const DEFAULT_HOUR_FORMAT: i8 = 24;

// %H:%M:%S = Hours, minutes, and seconds
const DATE_FORMAT_24H: &'static str = "%H:%M:%S";
const DATE_FORMAT_12H: &'static str = "%I:%M:%S %p";

/// Collection of string for the date & time values for display
pub struct FullDateTime(String, String, String, String, String);

pub fn get_current_full_date_time(hour_format: i8) -> FullDateTime {
    let now = Local::now();

    FullDateTime(
        fmt_time(now, hour_format),
        fmt_day(now),
        fmt_date(now),
        fmt_month(now),
        fmt_year(now),
    )
}

/// Return only the hours, minutes and seconds from a DateTime object.
pub fn fmt_time(dt: DateTime<Local>, hour_format: i8) -> String {
    let user_format = if hour_format == 12 {
        DATE_FORMAT_12H
    } else {
        DATE_FORMAT_24H
    };

    dt.format(user_format).to_string()
}

/// Return only the day from a DateTime object.
pub fn fmt_day(dt: DateTime<Local>) -> String {
    // %A = Full weekday name (e.g., Monday)
    dt.format("%A").to_string()
}

/// Return only the date from a DateTime object .
pub fn fmt_date(dt: DateTime<Local>) -> String {
    // %d = Day of the month (zero-padded)
    dt.format("%d").to_string()
}

/// Return only the month from a DateTime object .
pub fn fmt_month(dt: DateTime<Local>) -> String {
    // %-m = Month number (not zero-padded)
    dt.format("%-m").to_string()
}

/// Return only the year from a DateTime object.
pub fn fmt_year(dt: DateTime<Local>) -> String {
    dt.format("%Y").to_string()
}

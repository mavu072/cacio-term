/*!
 * Date and time utility.
 */

// use chrono::{DateTime, Local};

// %H:%M:%S = Hours, minutes, and seconds
pub const TIME_12H_FORMAT: &'static str = "%I:%M:%S %p";
pub const TIME_24H_FORMAT: &'static str = "%H:%M:%S";

// /// Return only the hours, minutes and seconds from a DateTime object.
// pub fn fmt_time(dt: DateTime<Local>, hour_format: i8) -> String {
//     let user_format = if hour_format == 12 {
//         DATE_FORMAT_12H
//     } else {
//         DATE_FORMAT_24H
//     };
//
//     dt.format(user_format).to_string()
// }
//
// /// Return only the day from a DateTime object.
// pub fn fmt_day(dt: DateTime<Local>) -> String {
//     // %A = Full weekday name (e.g., Monday)
//     dt.format("%A").to_string()
// }
//
// /// Return only the date from a DateTime object .
// pub fn fmt_date(dt: DateTime<Local>) -> String {
//     // %d = Day of the month (zero-padded)
//     dt.format("%d").to_string()
// }
//
// /// Return only the month from a DateTime object .
// pub fn fmt_month(dt: DateTime<Local>) -> String {
//     // %-m = Month number (not zero-padded)
//     dt.format("%-m").to_string()
// }
//
// /// Return only the year from a DateTime object.
// pub fn fmt_year(dt: DateTime<Local>) -> String {
//     dt.format("%Y").to_string()
// }

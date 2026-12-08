/*!
 * The timekeeping module.
 */

use crate::datetime::{CustomDateTime, DateTimeInput};
use chrono::NaiveDate;

pub fn init(dt_input: DateTimeInput) {
    // will need to persist at some point, so it does not reset
    let starting_clock = NaiveDate::from_ymd_opt(dt_input.year(), dt_input.month(), dt_input.day())
        .unwrap()
        .and_hms_opt(dt_input.hour(), dt_input.min(), dt_input.sec())
        .unwrap();

    let mut dt = CustomDateTime::new(starting_clock);

    loop {
        dt.advance_time();
        println!("{:?}", dt.read_time());
    }
}

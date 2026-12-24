#[cfg(test)]
mod clock_tests {
    use crate::datetime::clock::{Clock, TimeFormat};
    use chrono::{NaiveDate, NaiveDateTime};
    use std::{thread, time};

    /// Tests the default time format is set to correct default.
    fn test_default_time_format(clock: &Clock) {
        let expected = TimeFormat::TwelveHour;
        let actual = clock.time_format;
        assert_eq!(expected, actual);
        dbg!(expected, actual);
    }

    /// Tests updating the default time format.
    fn test_update_time_format(clock: &mut Clock, time_fmt: TimeFormat) {
        if clock.time_format != time_fmt {
            clock.change_time_format(time_fmt.to_owned());
            let expected = time_fmt;
            let actual = clock.time_format;
            assert_eq!(expected, actual);
            dbg!(expected, actual);
        }
    }

    /// Tests reading the initially captured time as a string.
    fn test_read_initial_time(clock: &mut Clock, naive_dt: &NaiveDateTime, time_fmt: TimeFormat) {
        let expected = naive_dt.format(time_fmt.format_pattern()).to_string();
        let actual = clock.time_as_str();
        assert_eq!(expected, actual);
        dbg!(expected, actual);
    }

    /// Tests the clock moves foward like a real digital watch.
    fn test_clock_moves_forward(
        clock: &mut Clock,
        naive_dt: &NaiveDateTime,
        time_fmt: TimeFormat,
        seconds_to_pass: u64,
    ) {
        if seconds_to_pass > 0 {
            let time_to_pass = time::Duration::from_secs(seconds_to_pass);
            let future_naive_dt = naive_dt.to_owned() + time_to_pass;

            let now = time::Instant::now();
            thread::sleep(time_to_pass);
            assert!(now.elapsed() >= time_to_pass); // Check time has passed in real world

            let expected = future_naive_dt
                .format(time_fmt.format_pattern())
                .to_string();
            let actual = clock.time_as_str();
            assert_eq!(expected, actual);
            dbg!(expected, actual);
        }
    }

    struct Time(u32, u32, u32); // H,M,S
    struct Date(i32, u32, u32); // Y,M,D

    /// Test `Clock` routine.
    ///
    /// Run with `cargo test -- --show-output` to show output from debug prints.
    fn test_clock(date: Date, time: Time, time_fmt: TimeFormat, seconds_to_pass: u64) {
        let Time(hour, min, sec) = time;
        let Date(year, month, day) = date;
        let naive_dt = NaiveDate::from_ymd_opt(year, month, day)
            .unwrap()
            .and_hms_opt(hour, min, sec)
            .unwrap();
        let mut clock = Clock::new(naive_dt);

        test_default_time_format(&clock);
        test_update_time_format(&mut clock, time_fmt);
        test_read_initial_time(&mut clock, &naive_dt, time_fmt);
        test_clock_moves_forward(&mut clock, &naive_dt, time_fmt, seconds_to_pass);
    }

    /// Run a single test with `cargo test test_clock_moves_forward_midnight`.
    /// Add `-- --show-output` to show output.
    #[test]
    fn test_clock_moves_forward_midnight() {
        let seconds_to_pass: u64 = 3;
        let time_to_pass = time::Duration::from_secs(seconds_to_pass);
        let start = time::Instant::now();
        test_clock(
            Date(2026, 12, 5),
            Time(0, 0, 0),
            TimeFormat::TwelveHour,
            seconds_to_pass,
        );
        assert!(start.elapsed() >= time_to_pass);
    }

    #[test]
    fn test_clock_moves_forward_evening() {
        let seconds_to_pass: u64 = 3;
        let time_to_pass = time::Duration::from_secs(seconds_to_pass);
        let start = time::Instant::now();
        test_clock(
            Date(2026, 12, 7),
            Time(22, 15, 30),
            TimeFormat::TwelveHour,
            seconds_to_pass,
        );
        assert!(start.elapsed() >= time_to_pass);
    }

    #[test]
    fn test_clock_moves_forward_morning() {
        let seconds_to_pass: u64 = 3;
        let time_to_pass = time::Duration::from_secs(seconds_to_pass);
        let start = time::Instant::now();
        test_clock(
            Date(2026, 12, 9),
            Time(11, 45, 59),
            TimeFormat::TwelveHour,
            seconds_to_pass,
        );
        assert!(start.elapsed() >= time_to_pass);
    }

    #[test]
    fn test_use_twelve_hour_format_midnight() {
        test_clock(Date(2026, 12, 7), Time(0, 0, 0), TimeFormat::TwelveHour, 0);
    }

    #[test]
    fn test_use_twelve_hour_format_evening() {
        test_clock(
            Date(2026, 12, 8),
            Time(23, 30, 0),
            TimeFormat::TwelveHour,
            0,
        );
    }

    #[test]
    fn test_use_twelve_hour_format_morning() {
        test_clock(Date(2026, 12, 9), Time(9, 30, 0), TimeFormat::TwelveHour, 0);
    }

    #[test]
    fn test_use_twenty_four_hour_format_midnight() {
        test_clock(
            Date(2026, 12, 6),
            Time(0, 0, 0),
            TimeFormat::TwentyFourHour,
            0,
        );
    }

    #[test]
    fn test_use_twenty_four_hour_format_evening() {
        test_clock(
            Date(2026, 12, 7),
            Time(22, 15, 30),
            TimeFormat::TwentyFourHour,
            0,
        );
    }

    #[test]
    fn test_use_twenty_four_hour_format_morning() {
        test_clock(
            Date(2026, 12, 9),
            Time(11, 45, 59),
            TimeFormat::TwentyFourHour,
            0,
        );
    }

    #[test]
    #[should_panic]
    fn test_invalid_hour() {
        test_clock(Date(2026, 12, 6), Time(24, 0, 0), TimeFormat::TwelveHour, 0);
    }

    #[test]
    #[should_panic]
    fn test_invalid_minute() {
        test_clock(
            Date(2026, 12, 6),
            Time(22, 61, 0),
            TimeFormat::TwelveHour,
            0,
        );
    }

    #[test]
    #[should_panic]
    fn test_invalid_second() {
        test_clock(
            Date(2026, 12, 6),
            Time(20, 0, 67),
            TimeFormat::TwelveHour,
            0,
        );
    }
}

#[cfg(test)]
mod date_time_input_tests {
    use crate::datetime::DateTimeInput;
    use chrono::{Datelike, NaiveDate, NaiveTime, Timelike};

    struct Time(u32, u32, u32); // H,M,S
    struct Date(i32, u32, u32); // Y,M,D

    /// Test `DateTimeInput` routine.
    fn test_datetime_input(date: Date, time: Time) {
        let Time(hour, min, sec) = time;
        let Date(year, month, day) = date;
        let datetime = DateTimeInput::new(sec, min, hour, day, month, year);
        let naive_datetime = datetime.as_naive_date_time();

        assert!(naive_datetime.time() >= NaiveTime::MIN);
        assert!(naive_datetime.date() <= NaiveDate::MAX);
        assert!(naive_datetime.date() >= NaiveDate::MIN);

        assert_eq!(hour, naive_datetime.hour());
        assert_eq!(min, naive_datetime.minute());
        assert_eq!(sec, naive_datetime.second());

        assert_eq!(year, naive_datetime.year());
        assert_eq!(month, naive_datetime.month());
        assert_eq!(day, naive_datetime.day());
        dbg!(naive_datetime);
    }

    #[test]
    fn test_valid_date_and_time() {
        test_datetime_input(Date(2026, 12, 6), Time(09, 30, 00));
    }

    #[test]
    #[should_panic]
    fn test_invalid_year() {
        test_datetime_input(Date(262143, 12, 6), Time(22, 0, 0));
    }

    #[test]
    #[should_panic]
    fn test_invalid_month() {
        test_datetime_input(Date(1999, 13, 6), Time(22, 0, 0));
    }

    #[test]
    #[should_panic]
    fn test_invalid_day() {
        test_datetime_input(Date(2000, 06, 32), Time(22, 0, 0));
    }

    #[test]
    #[should_panic]
    fn test_invalid_hour() {
        test_datetime_input(Date(2026, 12, 6), Time(24, 0, 0));
    }

    #[test]
    #[should_panic]
    fn test_invalid_minute() {
        test_datetime_input(Date(2026, 12, 6), Time(22, 61, 0));
    }

    #[test]
    #[should_panic]
    fn test_invalid_second() {
        test_datetime_input(Date(2026, 12, 6), Time(20, 0, 67));
    }
}

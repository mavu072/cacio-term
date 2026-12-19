#[cfg(test)]
mod clock_tests {
    use crate::datetime::{
        DateTimeInput,
        clock::{Clock, HourFormat},
    };
    use std::{thread, time};

    #[test]
    fn keep_current_time() {
        let mut clock = Clock::new(
            &DateTimeInput::new(0, 0, 0, 7, 12, 2026),
            HourFormat::TwelveHour,
        );
        assert_eq!("12:00:00 AM", clock.clock_as_str());

        let three_seconds = time::Duration::from_secs(3);
        let now = time::Instant::now();

        thread::sleep(three_seconds);
        assert!(now.elapsed() >= three_seconds); // Check three secs have passed
        assert_eq!("12:00:03 AM", clock.clock_as_str());
    }

    #[test]
    fn uses_twelve_hour_format() {
        let mut clock = Clock::new(
            &DateTimeInput::new(0, 0, 0, 7, 12, 2026),
            HourFormat::TwelveHour,
        );
        assert_eq!("12:00:00 AM", clock.clock_as_str());

        let mut clock2 = Clock::new(
            &DateTimeInput::new(0, 0, 23, 7, 12, 2026),
            HourFormat::TwelveHour,
        );
        assert_eq!("11:00:00 PM", clock2.clock_as_str());
    }

    #[test]
    fn uses_twenty_four_hour_format() {
        let mut clock = Clock::new(
            &DateTimeInput::new(0, 0, 0, 7, 12, 2026),
            HourFormat::TwentyFourHour,
        );
        assert_eq!("00:00:00", clock.clock_as_str());

        let mut clock2 = Clock::new(
            &DateTimeInput::new(0, 0, 23, 7, 12, 2026),
            HourFormat::TwentyFourHour,
        );
        assert_eq!("23:00:00", clock2.clock_as_str());
    }
}

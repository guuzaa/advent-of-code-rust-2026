//! Helpers for the advent of code day number.
//!
//! # Year and day range support
//!
//! [`Day`] represents one puzzle day of an Advent Of Code event. The year is
//! part of the value, which allows solutions for multiple years to coexist in
//! the same repository. Since 2025 [the number of days changed from 25 to
//! 12](https://adventofcode.com/2025/about#faq_num_days), so the valid range of
//! a [`Day`] depends on its [`Year`].

use std::fmt::Display;

#[cfg(feature = "today")]
use chrono::{Datelike, FixedOffset, Utc};

#[cfg(feature = "today")]
const SERVER_UTC_OFFSET: i32 = -5;

/// A year of an Advent Of Code event.
///
/// The first event took place in 2015.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Year(u16);

impl Year {
    /// The year of the first Advent Of Code event.
    pub const FIRST: u16 = 2015;

    /// Creates a [`Year`] from the provided value if it's not before the first
    /// event, returns [`None`] otherwise.
    pub const fn new(year: u16) -> Option<Self> {
        if year < Self::FIRST {
            return None;
        }
        Some(Self(year))
    }

    /// The default year, read from the `AOC_YEAR` environment variable.
    ///
    /// See [this module docs][self] for more information.
    pub fn from_env() -> Option<Self> {
        std::env::var("AOC_YEAR")
            .ok()
            .and_then(|year| year.parse().ok())
            .and_then(Self::new)
    }

    /// Converts the [`Year`] into an [`u16`].
    pub fn as_u16(self) -> u16 {
        self.0
    }

    /// The last day of the event in this year.
    ///
    /// Since 2025, puzzles end on the 12th instead of the 25th.
    pub const fn last_day(self) -> u8 {
        if self.0 < 2025 { 25 } else { 12 }
    }
}

#[cfg(feature = "today")]
impl Year {
    /// Returns the current year in the Advent Of Code server timezone.
    pub fn today() -> Option<Self> {
        let offset = FixedOffset::east_opt(SERVER_UTC_OFFSET * 3600)?;
        let year = Utc::now().with_timezone(&offset).year();
        u16::try_from(year).ok().and_then(Self::new)
    }
}

impl Display for Year {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// A valid day number of advent.
///
/// See [this module docs][self] for more information.
///
/// # Display
/// This value displays as a two digit number.
///
/// ```
/// # use advent_of_code::template::{Day, Year};
/// let day = Day::new(Year::new(2026).unwrap(), 8).unwrap();
/// assert_eq!(day.to_string(), "08");
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Day {
    year: Year,
    day: u8,
}

impl Day {
    /// Creates a [`Day`] from the provided year and day if it's in the valid
    /// range, returns [`None`] otherwise.
    pub const fn new(year: Year, day: u8) -> Option<Self> {
        if day == 0 || day > year.last_day() {
            return None;
        }
        Some(Self { year, day })
    }

    /// The year of this day.
    pub fn year(self) -> Year {
        self.year
    }

    /// Converts the [`Day`] into an [`u8`].
    pub fn as_u8(self) -> u8 {
        self.day
    }

    /// A compact identifier for this day, e.g. `2026-01`.
    ///
    /// Used for binary names and paths.
    pub fn slug(self) -> String {
        format!("{}-{}", self.year, self)
    }

    /// Returns whether the current day has a part two.
    ///
    /// The last day of each Advent Of Code event doesn't have a part two.
    pub fn has_part_two(self) -> bool {
        self.day != self.year.last_day()
    }
}

#[cfg(feature = "today")]
impl Day {
    /// Returns the current day if it's a Advent Of Code day of [`None`] otherwise.
    ///
    /// See [this module docs][self] for more information.
    pub fn today() -> Option<Self> {
        let offset = FixedOffset::east_opt(SERVER_UTC_OFFSET * 3600)?;
        let today = Utc::now().with_timezone(&offset);
        if today.month() == 12 {
            let year = u16::try_from(today.year()).ok().and_then(Year::new)?;
            let day = u8::try_from(today.day()).ok()?;
            Self::new(year, day)
        } else {
            None
        }
    }
}

impl Display for Day {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:02}", self.day)
    }
}

impl PartialEq<u8> for Day {
    #[inline]
    fn eq(&self, other: &u8) -> bool {
        self.day.eq(other)
    }
}

impl PartialOrd<u8> for Day {
    #[inline]
    fn partial_cmp(&self, other: &u8) -> Option<std::cmp::Ordering> {
        self.day.partial_cmp(other)
    }
}

impl PartialEq<Day> for u8 {
    #[inline]
    fn eq(&self, other: &Day) -> bool {
        self.eq(&other.day)
    }
}

impl PartialOrd<Day> for u8 {
    #[inline]
    fn partial_cmp(&self, other: &Day) -> Option<std::cmp::Ordering> {
        self.partial_cmp(&other.day)
    }
}

/* -------------------------------------------------------------------------- */

/// An iterator that yields every day of advent in a given year.
pub fn all_days(year: Year) -> AllDays {
    AllDays::new(year)
}

/// An iterator that yields every day of advent in a given year.
pub struct AllDays {
    year: Year,
    current: u8,
}

impl AllDays {
    #[allow(clippy::new_without_default)]
    pub fn new(year: Year) -> Self {
        Self { year, current: 1 }
    }
}

impl Iterator for AllDays {
    type Item = Day;

    fn next(&mut self) -> Option<Self::Item> {
        if self.current > self.year.last_day() {
            return None;
        }
        // NOTE: the iterator starts at 1 and we have verified that the value is not above the last day.
        let day = Day {
            year: self.year,
            day: self.current,
        };
        self.current += 1;

        Some(day)
    }
}

/* -------------------------------------------------------------------------- */

/// Creates a [`Day`] value in a const context.
#[macro_export]
macro_rules! day {
    ($year:expr, $day:expr) => {
        const {
            $crate::template::Day::new(
                $crate::template::Year::new($year).expect("invalid year"),
                $day,
            )
            .expect("invalid day number for the given year")
        }
    };
}

/* -------------------------------------------------------------------------- */

#[cfg(all(test, feature = "test_lib"))]
mod tests {
    use super::{Day, Year, all_days};

    #[test]
    fn all_days_iterator() {
        let days: Vec<Day> = all_days(Year::new(2026).unwrap()).collect();
        assert_eq!(days.len(), 12);
        assert_eq!(
            days.first().copied(),
            Some(Day::new(Year::new(2026).unwrap(), 1).unwrap())
        );
        assert_eq!(
            days.last().copied(),
            Some(Day::new(Year::new(2026).unwrap(), 12).unwrap())
        );

        let days: Vec<Day> = all_days(Year::new(2024).unwrap()).collect();
        assert_eq!(days.len(), 25);
        assert_eq!(
            days.last().copied(),
            Some(Day::new(Year::new(2024).unwrap(), 25).unwrap())
        );
    }

    #[test]
    fn has_part_two() {
        let y2026 = Year::new(2026).unwrap();
        assert!(Day::new(y2026, 1).unwrap().has_part_two());
        assert!(Day::new(y2026, 11).unwrap().has_part_two());
        assert!(!Day::new(y2026, 12).unwrap().has_part_two());

        let y2024 = Year::new(2024).unwrap();
        assert!(Day::new(y2024, 24).unwrap().has_part_two());
        assert!(!Day::new(y2024, 25).unwrap().has_part_two());
    }

    #[test]
    fn validates_year_and_day_ranges() {
        assert!(Year::new(2014).is_none());
        assert!(Year::new(2015).is_some());

        let y2024 = Year::new(2024).unwrap();
        let y2026 = Year::new(2026).unwrap();
        assert!(Day::new(y2024, 25).is_some());
        assert!(Day::new(y2024, 26).is_none());
        assert!(Day::new(y2026, 12).is_some());
        assert!(Day::new(y2026, 13).is_none());
    }

    #[test]
    fn slug_contains_year_and_day() {
        let day = Day::new(Year::new(2026).unwrap(), 1).unwrap();
        assert_eq!(day.slug(), "2026-01");
    }
}

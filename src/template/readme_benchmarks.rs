/// Module that updates the readme me with timing information.
/// The approach taken is similar to how `aoc-readme-stars` handles this.
use std::{collections::BTreeMap, fs, io};

use crate::template::timings::{Timing, Timings};
use crate::template::{Year, get_path_for_bin};

static MARKER: &str = "<!--- benchmarking table --->";

#[allow(dead_code)]
#[derive(Debug)]
pub enum Error {
    Parser(String),
    IO(io::Error),
}

impl From<std::io::Error> for Error {
    fn from(e: std::io::Error) -> Self {
        Error::IO(e)
    }
}

pub struct TablePosition {
    pos_start: usize,
    pos_end: usize,
}

fn locate_table(readme: &str) -> Result<TablePosition, Error> {
    let matches: Vec<_> = readme.match_indices(MARKER).collect();

    if matches.len() > 2 {
        return Err(Error::Parser(
            "{}: too many occurences of marker in README.".into(),
        ));
    }

    let pos_start = matches
        .first()
        .map(|m| m.0)
        .ok_or_else(|| Error::Parser("Could not find table start position.".into()))?;

    let pos_end = matches
        .last()
        .map(|m| m.0 + m.1.len())
        .ok_or_else(|| Error::Parser("Could not find table end position.".into()))?;

    Ok(TablePosition { pos_start, pos_end })
}

fn construct_table(prefix: &str, timings: Timings) -> String {
    let header = format!("{prefix} Benchmarks");

    let mut by_year: BTreeMap<Year, Vec<Timing>> = BTreeMap::new();
    for timing in timings.data {
        by_year.entry(timing.day.year()).or_default().push(timing);
    }

    let mut lines: Vec<String> = vec![MARKER.into(), header, String::new()];

    for (year, year_timings) in &mut by_year {
        year_timings.sort_unstable_by_key(|timing| timing.day);

        let total_millis = year_timings
            .iter()
            .map(|timing| timing.total_nanos)
            .sum::<f64>()
            / 1_000_000_f64;

        lines.push("<details>".into());
        lines.push(format!(
            "<summary>{year} (Total: {total_millis:.2}ms)</summary>"
        ));
        lines.push(String::new());
        lines.push("| Day | Part 1 | Part 2 |".into());
        lines.push("| :---: | :---: | :---: |".into());

        for timing in year_timings.iter() {
            let path = get_path_for_bin(timing.day);
            lines.push(format!(
                "| [Day {}]({}) | `{}` | `{}` |",
                timing.day.as_u8(),
                path,
                timing.part_1.as_deref().unwrap_or("-"),
                timing.part_2.as_deref().unwrap_or("-")
            ));
        }

        lines.push(String::new());
        lines.push("</details>".into());
        lines.push(String::new());
    }

    lines.push(MARKER.into());

    lines.join("\n")
}

fn update_content(s: &mut String, timings: Timings) -> Result<(), Error> {
    let positions = locate_table(s)?;
    let table = construct_table("##", timings);
    s.replace_range(positions.pos_start..positions.pos_end, &table);
    Ok(())
}

pub fn update(timings: Timings) -> Result<(), Error> {
    let path = "README.md";
    let mut readme = String::from_utf8_lossy(&fs::read(path)?).to_string();
    update_content(&mut readme, timings)?;
    fs::write(path, &readme)?;
    Ok(())
}

#[cfg(all(test, feature = "test_lib"))]
mod tests {
    use super::{MARKER, update_content};
    use crate::{day, template::timings::Timing, template::timings::Timings};

    fn get_mock_timings() -> Timings {
        Timings {
            data: vec![
                Timing {
                    day: day!(2026, 1),
                    part_1: Some("10ms".into()),
                    part_2: Some("20ms".into()),
                    total_nanos: 3e+7,
                },
                Timing {
                    day: day!(2026, 2),
                    part_1: Some("30ms".into()),
                    part_2: Some("40ms".into()),
                    total_nanos: 7e+7,
                },
                Timing {
                    day: day!(2026, 4),
                    part_1: Some("40ms".into()),
                    part_2: Some("50ms".into()),
                    total_nanos: 9e+7,
                },
                Timing {
                    day: day!(2015, 25),
                    part_1: Some("1ms".into()),
                    part_2: None,
                    total_nanos: 1e+6,
                },
            ],
        }
    }

    #[test]
    #[should_panic]
    fn errors_if_marker_not_present() {
        let mut s = "# readme".to_string();
        update_content(&mut s, get_mock_timings()).unwrap();
    }

    #[test]
    #[should_panic]
    fn errors_if_too_many_markers_present() {
        let mut s = format!("{} {} {}", MARKER, MARKER, MARKER);
        update_content(&mut s, get_mock_timings()).unwrap();
    }

    #[test]
    fn updates_empty_benchmarks() {
        let mut s = format!("foo\nbar\n{}{}\nbaz", MARKER, MARKER);
        update_content(&mut s, get_mock_timings()).unwrap();
        assert!(s.contains("## Benchmarks"));
    }

    #[test]
    fn updates_existing_benchmarks() {
        let mut s = format!("foo\nbar\n{}{}\nbaz", MARKER, MARKER);
        update_content(&mut s, get_mock_timings()).unwrap();
        update_content(&mut s, get_mock_timings()).unwrap();
        assert_eq!(s.matches(MARKER).collect::<Vec<&str>>().len(), 2);
        assert_eq!(s.matches("## Benchmarks").collect::<Vec<&str>>().len(), 1);
    }

    #[test]
    fn format_benchmarks() {
        let mut s = format!("foo\nbar\n{}\n{}\nbaz", MARKER, MARKER);
        update_content(&mut s, get_mock_timings()).unwrap();
        let expected = [
            "foo",
            "bar",
            "<!--- benchmarking table --->",
            "## Benchmarks",
            "",
            "<details>",
            "<summary>2015 (Total: 1.00ms)</summary>",
            "",
            "| Day | Part 1 | Part 2 |",
            "| :---: | :---: | :---: |",
            "| [Day 25](./src/bin/2015-25.rs) | `1ms` | `-` |",
            "",
            "</details>",
            "",
            "<details>",
            "<summary>2026 (Total: 190.00ms)</summary>",
            "",
            "| Day | Part 1 | Part 2 |",
            "| :---: | :---: | :---: |",
            "| [Day 1](./src/bin/2026-01.rs) | `10ms` | `20ms` |",
            "| [Day 2](./src/bin/2026-02.rs) | `30ms` | `40ms` |",
            "| [Day 4](./src/bin/2026-04.rs) | `40ms` | `50ms` |",
            "",
            "</details>",
            "",
            "<!--- benchmarking table --->",
            "baz",
        ]
        .join("\n");
        assert_eq!(s, expected);
    }
}

use std::ffi::OsString;
use std::process::{self, Command};

use crate::template::Day;

pub fn handle(day: Option<Day>, release: bool, args: &[OsString]) {
    let status = Command::new("cargo")
        .args(build_args(day, release, args))
        .status()
        .unwrap();

    if !status.success() {
        process::exit(status.code().unwrap_or(1));
    }
}

fn build_args(day: Option<Day>, release: bool, args: &[OsString]) -> Vec<OsString> {
    let mut built: Vec<OsString> = vec!["test".into()];

    if let Some(day) = day {
        built.push("--bin".into());
        built.push(day.slug().into());
    }

    if release {
        built.push("--release".into());
    }

    if !args.is_empty() {
        built.push("--".into());
        built.extend(args.iter().cloned());
    }

    built
}

#[cfg(all(test, feature = "test_lib"))]
mod tests {
    use super::build_args;
    use crate::day;
    use std::ffi::OsString;

    fn strings(args: &[OsString]) -> Vec<&str> {
        args.iter().map(|arg| arg.to_str().unwrap()).collect()
    }

    #[test]
    fn builds_day_scoped_args() {
        let args = build_args(Some(day!(2026, 5)), false, &[]);
        assert_eq!(strings(&args), vec!["test", "--bin", "2026-05"]);
    }

    #[test]
    fn builds_release_args_with_filters() {
        let filters = [OsString::from("part_one"), OsString::from("--nocapture")];
        let args = build_args(Some(day!(2015, 1)), true, &filters);
        assert_eq!(
            strings(&args),
            vec![
                "test",
                "--bin",
                "2015-01",
                "--release",
                "--",
                "part_one",
                "--nocapture"
            ]
        );
    }

    #[test]
    fn builds_unscoped_args_without_day() {
        let args = build_args(None, false, &[]);
        assert_eq!(strings(&args), vec!["test"]);
    }
}

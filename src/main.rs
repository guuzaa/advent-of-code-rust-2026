use advent_of_code::template::commands::{all, download, read, scaffold, solve, time};
use args::{AppArguments, parse};

#[cfg(feature = "today")]
use advent_of_code::template::{Day, Year};
#[cfg(feature = "today")]
use std::process;

mod args {
    use advent_of_code::template::{Day, Year};
    use std::process;

    pub enum AppArguments {
        Download {
            day: Day,
        },
        Read {
            day: Day,
        },
        Scaffold {
            day: Day,
            download: bool,
            overwrite: bool,
        },
        Solve {
            day: Day,
            release: bool,
            dhat: bool,
            submit: Option<u8>,
        },
        All {
            year: Year,
            release: bool,
        },
        Time {
            day: Option<Day>,
            year: Year,
            all: bool,
            store: bool,
        },
        #[cfg(feature = "today")]
        Today,
    }

    pub fn parse() -> Result<AppArguments, Box<dyn std::error::Error>> {
        let mut args = pico_args::Arguments::from_env();

        let app_args = match args.subcommand()?.as_deref() {
            Some("all") => AppArguments::All {
                year: parse_year(&mut args)?,
                release: args.contains("--release"),
            },
            Some("time") => {
                let all = args.contains("--all");
                let store = args.contains("--store");
                let year = parse_year(&mut args)?;
                let day = args
                    .opt_free_from_str::<u8>()?
                    .map(|day| parse_day(year, day))
                    .transpose()?;

                AppArguments::Time {
                    day,
                    year,
                    all,
                    store,
                }
            }
            Some("download") => AppArguments::Download {
                day: parse_day_arg(&mut args)?,
            },
            Some("read") => AppArguments::Read {
                day: parse_day_arg(&mut args)?,
            },
            Some("scaffold") => AppArguments::Scaffold {
                day: parse_day_arg(&mut args)?,
                download: args.contains("--download"),
                overwrite: args.contains("--overwrite"),
            },
            Some("solve") => AppArguments::Solve {
                day: parse_day_arg(&mut args)?,
                release: args.contains("--release"),
                submit: args.opt_value_from_str("--submit")?,
                dhat: args.contains("--dhat"),
            },
            #[cfg(feature = "today")]
            Some("today") => AppArguments::Today,
            Some(x) => {
                eprintln!("Unknown command: {x}");
                process::exit(1);
            }
            None => {
                eprintln!("No command specified.");
                process::exit(1);
            }
        };

        let remaining = args.finish();
        if !remaining.is_empty() {
            eprintln!("Warning: unknown argument(s): {remaining:?}.");
        }

        Ok(app_args)
    }

    fn parse_year(args: &mut pico_args::Arguments) -> Result<Year, Box<dyn std::error::Error>> {
        match args.opt_value_from_str::<_, u16>("--year")? {
            Some(year) => Year::new(year).ok_or_else(|| {
                format!(
                    "invalid year {year}: the first Advent of Code was in {}",
                    Year::FIRST
                )
                .into()
            }),
            None => Year::from_env().ok_or_else(|| {
                "no year specified: pass `--year <year>` or set `AOC_YEAR` in `.cargo/config.toml`"
                    .into()
            }),
        }
    }

    fn parse_day_arg(args: &mut pico_args::Arguments) -> Result<Day, Box<dyn std::error::Error>> {
        let year = parse_year(args)?;
        let day = args.free_from_str::<u8>()?;
        parse_day(year, day)
    }

    fn parse_day(year: Year, day: u8) -> Result<Day, Box<dyn std::error::Error>> {
        Day::new(year, day).ok_or_else(|| {
            format!(
                "invalid day {day} for {year}: expecting a day between 1 and {}",
                year.last_day()
            )
            .into()
        })
    }
}

fn main() {
    match parse() {
        Err(err) => {
            eprintln!("Error: {err}");
            std::process::exit(1);
        }
        Ok(args) => match args {
            AppArguments::All { release, year } => all::handle(year, release),
            AppArguments::Time {
                day,
                year,
                all,
                store,
            } => time::handle(day, year, all, store),
            AppArguments::Download { day } => download::handle(day),
            AppArguments::Read { day } => read::handle(day),
            AppArguments::Scaffold {
                day,
                download,
                overwrite,
            } => {
                scaffold::handle(day, overwrite);
                if download {
                    download::handle(day);
                }
            }
            AppArguments::Solve {
                day,
                release,
                dhat,
                submit,
            } => solve::handle(day, release, dhat, submit),
            #[cfg(feature = "today")]
            AppArguments::Today => {
                match Day::today() {
                    Some(day) => {
                        scaffold::handle(day, false);
                        download::handle(day);
                        read::handle(day)
                    }
                    None => {
                        let last_day = Year::today().map_or(12, Year::last_day);
                        eprintln!(
                            "`today` command can only be run between the 1st and \
                            the {last_day}th of december. Please use `scaffold` with a specific day."
                        );
                        process::exit(1)
                    }
                };
            }
        },
    };
}

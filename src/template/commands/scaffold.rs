use std::{
    fs::{self, File, OpenOptions},
    io::Write,
    path::Path,
    process,
};

use crate::template::{Day, Year};

const MODULE_TEMPLATE: &str =
    include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/src/template.txt"));

const LAST_DAY_MODULE_TEMPLATE: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/src/template_last_day.txt"
));

fn ensure_parent(path: &str) -> Result<(), std::io::Error> {
    if let Some(parent) = Path::new(path)
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
    {
        fs::create_dir_all(parent)?;
    }
    Ok(())
}

fn safe_create_file(path: &str, overwrite: bool) -> Result<File, std::io::Error> {
    ensure_parent(path)?;

    let mut file = OpenOptions::new();
    if overwrite {
        file.create(true);
    } else {
        file.create_new(true);
    }
    file.truncate(true).write(true).open(path)
}

fn create_file(path: &str) -> Result<File, std::io::Error> {
    ensure_parent(path)?;

    OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .open(path)
}

pub fn handle(day: Day, overwrite: bool) {
    let input_path = format!("data/{}/inputs/{day}.txt", day.year());
    let example_path = format!("data/{}/examples/{day}.txt", day.year());
    let module_path = format!("src/bin/{}.rs", day.slug());

    let mut file = match safe_create_file(&module_path, overwrite) {
        Ok(file) => file,
        Err(e) => {
            eprintln!("Failed to create module file: {e}");
            process::exit(1);
        }
    };

    let template = if day.has_part_two() {
        MODULE_TEMPLATE
    } else {
        LAST_DAY_MODULE_TEMPLATE
    };

    match file.write_all(
        template
            .replace("%YEAR%", &day.year().to_string())
            .replace("%DAY_NUMBER%", &day.as_u8().to_string())
            .as_bytes(),
    ) {
        Ok(()) => {
            println!("Created module file \"{}\"", module_path);
        }
        Err(e) => {
            eprintln!("Failed to write module contents: {e}");
            process::exit(1);
        }
    }

    match create_file(&input_path) {
        Ok(_) => {
            println!("Created empty input file \"{}\"", input_path);
        }
        Err(e) => {
            eprintln!("Failed to create input file: {e}");
            process::exit(1);
        }
    }

    match create_file(&example_path) {
        Ok(_) => {
            println!("Created empty example file \"{}\"", example_path);
        }
        Err(e) => {
            eprintln!("Failed to create example file: {e}");
            process::exit(1);
        }
    }

    let solve_hint = if Year::from_env() == Some(day.year()) {
        format!("cargo solve {day}")
    } else {
        format!("cargo solve {day} --year {}", day.year())
    };

    println!("---");
    println!("🎄 Type `{solve_hint}` to run your solution.");
}

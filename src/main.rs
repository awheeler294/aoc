use std::{fs, process::exit};

use clap::Parser;

mod algorithms;
mod util;
mod y2015;
mod y2022;
mod y2023;
mod y2024;
mod y2025;
mod y2026;

#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Args {
    year: String,
    day: String,
}

fn main() {
    let args = Args::parse();

    println!("year {}", args.year);
    println!("day {}", args.day);

    let path = format!("input/{}/day{}", args.year, args.day);

    let Ok(data) = fs::read_to_string(&path) else {
        eprintln!("Cant read {}", &path);
        exit(2);
    };

    let lines = data.trim_end().split('\n').collect::<Vec<&str>>();

    match args.year.as_str() {
        "2015" => {
            println!("{}", y2015::run_day(&args.day, &lines))
        }
        "2022" => {
            println!("{}", y2022::run_day(&args.day, &lines))
        }
        "2023" => {
            println!("{}", y2023::run_day(&args.day, &lines))
        }
        "2024" => {
            println!("{}", y2024::run_day(&args.day, &lines))
        }
        "2025" => {
            println!("{}", y2025::run_day(&args.day, &lines))
        }
        "2026" => {
            println!("{}", y2026::run_day(&args.day, &lines))
        }
        _ => {
            println!("Unknown year {}", args.year);
        }
    }
}

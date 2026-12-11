use std::env;
use std::path::PathBuf;
use std::process::ExitCode;

use spec_units::apply::{apply, RealDisk};
use spec_units::check::{check, Problem};
use spec_units::day::{is_a_day, today};
use spec_units::json::Json;
use spec_units::output;
use spec_units::start::start;

const USAGE: &str = "usage:
  spec-units start <name> [--json]
  spec-units check [--json]
  spec-units apply [<name>] [--date <YYYY-MM-DD>] [--json]
  spec-units --version";

struct Arguments {
    json: bool,
    date: Option<String>,
    names: Vec<String>,
}

fn arguments_of(rest: &[String]) -> Result<Arguments, String> {
    let mut arguments = Arguments {
        json: false,
        date: None,
        names: Vec::new(),
    };
    let mut index = 0;
    while index < rest.len() {
        match rest[index].as_str() {
            "--json" => arguments.json = true,
            "--date" => {
                index += 1;
                match rest.get(index) {
                    Some(day) if is_a_day(day) => arguments.date = Some(day.clone()),
                    _ => return Err("--date takes a day written as YYYY-MM-DD".to_string()),
                }
            }
            option if option.starts_with("--") => {
                return Err(format!("the option {option} is not known"));
            }
            name => arguments.names.push(name.to_string()),
        }
        index += 1;
    }
    Ok(arguments)
}

fn finish(json: bool, object: Json, lines: Vec<String>, problems: &[Problem]) -> ExitCode {
    if json {
        println!("{}", object.printed());
    } else {
        for problem in problems {
            eprintln!("{}", problem.printed());
        }
        for line in lines {
            println!("{line}");
        }
    }
    if problems.is_empty() {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(1)
    }
}

fn misuse(message: &str) -> ExitCode {
    eprintln!("{message}");
    eprintln!("{USAGE}");
    ExitCode::from(2)
}

fn main() -> ExitCode {
    let all: Vec<String> = env::args().skip(1).collect();
    let Some(command) = all.first() else {
        return misuse("no command was given");
    };
    if command == "--version" {
        println!("spec-units {}", env!("SPEC_UNITS_COMMIT"));
        return ExitCode::SUCCESS;
    }
    if command == "--help" {
        println!("{USAGE}");
        return ExitCode::SUCCESS;
    }
    let arguments = match arguments_of(&all[1..]) {
        Ok(arguments) => arguments,
        Err(message) => return misuse(&message),
    };
    let root = match env::current_dir() {
        Ok(root) => root,
        Err(error) => return misuse(&format!("the folder of the work cannot be read: {error}")),
    };
    run(command, arguments, root)
}

fn run(command: &str, arguments: Arguments, root: PathBuf) -> ExitCode {
    match (command, arguments.names.as_slice(), &arguments.date) {
        ("start", [name], None) => {
            let outcome = start(&root, name);
            let object = output::of_start(&outcome);
            match &outcome {
                Ok(started) => finish(
                    arguments.json,
                    object,
                    output::lines_of_start(started),
                    &[],
                ),
                Err(problems) => finish(arguments.json, object, Vec::new(), problems),
            }
        }
        ("check", [], None) => {
            let outcome = check(&root).map_err(|error| {
                vec![Problem::at(
                    "unreadable",
                    ".",
                    format!("the specs and the units cannot be read: {error}"),
                )]
            });
            let object = output::of_check(&outcome);
            match &outcome {
                Ok(report) => finish(
                    arguments.json,
                    object,
                    output::lines_of_check(report),
                    &report.problems,
                ),
                Err(problems) => finish(arguments.json, object, Vec::new(), problems),
            }
        }
        ("apply", names, date) if names.len() <= 1 => {
            let day = date.clone().unwrap_or_else(today);
            let name = names.first().map(String::as_str);
            let outcome = apply(&root, name, &day, &mut RealDisk);
            let object = output::of_apply(&outcome);
            match &outcome {
                Ok(applied) => finish(
                    arguments.json,
                    object,
                    output::lines_of_apply(applied),
                    &[],
                ),
                Err(problems) => finish(arguments.json, object, Vec::new(), problems),
            }
        }
        ("start", _, _) => misuse("start takes the name of one unit"),
        ("check", _, _) => misuse("check takes no name and no day"),
        ("apply", _, _) => misuse("apply takes the name of one unit at most"),
        (other, _, _) => misuse(&format!("the command {other} is not known")),
    }
}

use std::env;
use std::path::Path;
use std::process::ExitCode;

use spec_units::apply::apply;
use spec_units::check::{check, Problem};
use spec_units::day::{is_a_day, today};
use spec_units::find::{find, holds_a_line_break, Subject};
use spec_units::finding::{Kind, Sighting};
use spec_units::json::Json;
use spec_units::output;
use spec_units::rebase::rebase;
use spec_units::start::start;

const USAGE: &str = "usage:
  spec-units start <name> [--json]
  spec-units check [--json]
  spec-units apply [<name>] [--date <YYYY-MM-DD>] [--json]
  spec-units rebase [<name>] --onto <commit> [--json]
  spec-units find <spec> <requirement> --kind <broken|waiting> --seen <text> [--json]
  spec-units --version";

struct Arguments {
    json: bool,
    date: Option<String>,
    onto: Option<String>,
    kind: Option<Kind>,
    seen: Option<String>,
    names: Vec<String>,
}

fn is_a_text_of_a_sighting(text: &str) -> bool {
    !text.trim().is_empty() && !holds_a_line_break(text) && !text.starts_with("--")
}

fn arguments_of(rest: &[String]) -> Result<Arguments, String> {
    let mut arguments = Arguments {
        json: false,
        date: None,
        onto: None,
        kind: None,
        seen: None,
        names: Vec::new(),
    };
    let mut rest = rest.iter();
    while let Some(word) = rest.next() {
        match word.as_str() {
            "--json" => arguments.json = true,
            "--date" => match rest.next() {
                Some(day) if is_a_day(day) => arguments.date = Some(day.clone()),
                _ => return Err("--date takes a day written as YYYY-MM-DD".to_string()),
            },
            "--onto" if arguments.onto.is_some() => {
                return Err("--onto is given twice".to_string());
            }
            "--onto" => match rest.next() {
                Some(commit) if !commit.starts_with('-') => arguments.onto = Some(commit.clone()),
                _ => return Err("--onto takes a commit".to_string()),
            },
            "--kind" if arguments.kind.is_some() => {
                return Err("--kind is given twice".to_string());
            }
            "--kind" => match rest.next().and_then(|word| Kind::of(word)) {
                Some(kind) => arguments.kind = Some(kind),
                None => return Err("--kind takes broken or waiting".to_string()),
            },
            "--seen" if arguments.seen.is_some() => {
                return Err("--seen is given twice".to_string());
            }
            "--seen" => match rest.next() {
                Some(text) if is_a_text_of_a_sighting(text) => {
                    arguments.seen = Some(text.trim().to_string());
                }
                _ => {
                    return Err(
                        "--seen takes a text on one line that does not begin with two hyphens"
                            .to_string(),
                    )
                }
            },
            option if option.starts_with("--") => {
                return Err(format!("the option {option} is not known"));
            }
            name => arguments.names.push(name.to_string()),
        }
    }
    Ok(arguments)
}

struct Said {
    object: Json,
    lines: Vec<String>,
    problems: Vec<Problem>,
}

fn finish(json: bool, said: &Said) -> ExitCode {
    if json {
        println!("{}", said.object.printed());
    } else {
        for problem in &said.problems {
            eprintln!("{}", problem.printed());
        }
        for line in &said.lines {
            println!("{line}");
        }
    }
    if said.problems.is_empty() {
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
    let Some((command, rest)) = all.split_first() else {
        return misuse("no command was given");
    };
    if command == "--version" {
        println!(
            "spec-units {} ({})",
            env!("CARGO_PKG_VERSION"),
            env!("SPEC_UNITS_COMMIT")
        );
        return ExitCode::SUCCESS;
    }
    if command == "--help" {
        println!("{USAGE}");
        return ExitCode::SUCCESS;
    }
    let arguments = match arguments_of(rest) {
        Ok(arguments) => arguments,
        Err(message) => return misuse(&message),
    };
    let root = match env::current_dir() {
        Ok(root) => root,
        Err(error) => return misuse(&format!("the folder of the work cannot be read: {error}")),
    };
    run(command, &arguments, &root)
}

fn said_by_start(root: &Path, name: &str) -> Said {
    let outcome = start(root, name);
    let object = output::of_start(&outcome);
    match outcome {
        Ok(started) => Said {
            object,
            lines: output::lines_of_start(&started),
            problems: Vec::new(),
        },
        Err(problems) => Said {
            object,
            lines: Vec::new(),
            problems,
        },
    }
}

fn said_by_check(root: &Path) -> Said {
    let outcome = check(root).map_err(|error| {
        vec![Problem::at(
            "unreadable",
            ".",
            format!("the specs and the units cannot be read: {error}"),
        )]
    });
    let object = output::of_check(&outcome);
    match outcome {
        Ok(report) => Said {
            object,
            lines: output::lines_of_check(&report),
            problems: report.problems,
        },
        Err(problems) => Said {
            object,
            lines: Vec::new(),
            problems,
        },
    }
}

fn said_by_apply(root: &Path, name: Option<&str>, day: &str) -> Said {
    let outcome = apply(root, name, day);
    let object = output::of_apply(&outcome);
    match outcome {
        Ok(applied) => Said {
            object,
            lines: output::lines_of_apply(&applied),
            problems: Vec::new(),
        },
        Err(problems) => Said {
            object,
            lines: Vec::new(),
            problems,
        },
    }
}

fn said_by_rebase(root: &Path, name: Option<&str>, revision: &str) -> Said {
    let outcome = rebase(root, name, revision);
    let object = output::of_rebase(&outcome);
    match outcome {
        Ok(rebased) => Said {
            object,
            lines: output::lines_of_rebase(&rebased),
            problems: Vec::new(),
        },
        Err(problems) => Said {
            object,
            lines: Vec::new(),
            problems,
        },
    }
}

fn said_by_find(root: &Path, subject: Subject, sighting: &Sighting) -> Said {
    let outcome = find(root, subject, sighting);
    let object = output::of_find(&outcome);
    match outcome {
        Ok(found) => Said {
            object,
            lines: output::lines_of_find(&found),
            problems: Vec::new(),
        },
        Err(problems) => Said {
            object,
            lines: Vec::new(),
            problems,
        },
    }
}

fn run_find(arguments: &Arguments, root: &Path) -> ExitCode {
    let ([spec, requirement], Some(kind), Some(text), None, None) = (
        arguments.names.as_slice(),
        arguments.kind,
        &arguments.seen,
        &arguments.date,
        &arguments.onto,
    ) else {
        return misuse(
            "find takes the name of a spec, the name of a requirement, a kind after --kind and a text after --seen, no day and no commit",
        );
    };
    let sighting = Sighting {
        kind,
        day: today(),
        text: text.clone(),
    };
    let subject = Subject::of(spec, requirement);
    finish(arguments.json, &said_by_find(root, subject, &sighting))
}

fn run(command: &str, arguments: &Arguments, root: &Path) -> ExitCode {
    if command == "find" {
        return run_find(arguments, root);
    }
    if arguments.kind.is_some() || arguments.seen.is_some() {
        return misuse("--kind and --seen are options of find");
    }
    let names = arguments.names.as_slice();
    match (command, names, &arguments.date, &arguments.onto) {
        ("start", [name], None, None) => finish(arguments.json, &said_by_start(root, name)),
        ("check", [], None, None) => finish(arguments.json, &said_by_check(root)),
        ("apply", [] | [_], date, None) => {
            let day = date.clone().unwrap_or_else(today);
            let name = names.first().map(String::as_str);
            finish(arguments.json, &said_by_apply(root, name, &day))
        }
        ("rebase", [] | [_], None, Some(revision)) => {
            let name = names.first().map(String::as_str);
            finish(arguments.json, &said_by_rebase(root, name, revision))
        }
        ("start", _, _, _) => misuse("start takes the name of one unit"),
        ("check", _, _, _) => misuse("check takes no name, no day and no commit"),
        ("apply", _, _, _) => misuse("apply takes the name of one unit at most and no commit"),
        ("rebase", _, _, _) => {
            misuse("rebase takes a commit after --onto, the name of one unit at most and no day")
        }
        (other, _, _, _) => misuse(&format!("the command {other} is not known")),
    }
}

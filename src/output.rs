use crate::apply::Applied;
use crate::check::{Problem, Report, UnitRead};
use crate::find::Found;
use crate::finding::Kind;
use crate::json::Json;
use crate::rebase::Rebased;
use crate::start::Started;
use crate::text::{purpose_in, Requirement};

pub const VERSION: usize = 4;

fn problem(problem: &Problem) -> Json {
    Json::Object(vec![
        ("kind", Json::text(problem.kind)),
        ("path", Json::text(&problem.path)),
        ("line", Json::number_or_null(problem.line)),
        ("unit", Json::text_or_null(problem.unit.as_deref())),
        ("spec", Json::text_or_null(problem.spec.as_deref())),
        (
            "requirement",
            Json::text_or_null(problem.requirement.as_deref()),
        ),
        ("message", Json::text(&problem.message)),
    ])
}

fn problems(list: &[Problem]) -> Json {
    Json::List(list.iter().map(problem).collect())
}

fn lacks(list: &[&'static str]) -> Json {
    Json::List(list.iter().map(|what| Json::text(what)).collect())
}

fn requirement(requirement: &Requirement) -> Json {
    let scenarios = requirement
        .scenarios()
        .iter()
        .map(|scenario| {
            Json::Object(vec![
                ("name", Json::text(&scenario.name)),
                ("line", Json::Number(scenario.line)),
                ("text", Json::text(&scenario.text)),
            ])
        })
        .collect();
    Json::Object(vec![
        ("name", Json::text(&requirement.name)),
        ("line", Json::Number(requirement.line)),
        ("text", Json::text(&requirement.text())),
        ("scenarios", Json::List(scenarios)),
    ])
}

fn requirements(list: &[Requirement]) -> Json {
    Json::List(list.iter().map(requirement).collect())
}

fn unit(unit: &UnitRead) -> Json {
    let deltas = unit
        .deltas
        .iter()
        .map(|read| {
            let renamed = read
                .delta
                .renamed
                .iter()
                .map(|rename| {
                    Json::Object(vec![
                        ("from", Json::text(&rename.from)),
                        ("to", Json::text(&rename.to)),
                        ("line", Json::Number(rename.line)),
                    ])
                })
                .collect();
            Json::Object(vec![
                ("spec", Json::text(&read.spec)),
                ("path", Json::text(&read.path)),
                ("purpose", Json::text_or_null(read.delta.purpose.as_deref())),
                ("added", requirements(&read.delta.added)),
                ("modified", requirements(&read.delta.modified)),
                ("removed", requirements(&read.delta.removed)),
                ("renamed", Json::List(renamed)),
            ])
        })
        .collect();
    Json::Object(vec![
        ("name", Json::text(&unit.name)),
        ("path", Json::text(&unit.path)),
        ("base", Json::text_or_null(unit.base.as_deref())),
        ("lacks", lacks(&unit.lacks)),
        ("proposal", Json::text_or_null(unit.proposal.as_deref())),
        ("design", Json::text_or_null(unit.design.as_deref())),
        ("deltas", Json::List(deltas)),
    ])
}

fn head(command: &'static str, ok: bool) -> Vec<(&'static str, Json)> {
    vec![
        ("version", Json::Number(VERSION)),
        ("command", Json::text(command)),
        ("ok", Json::Bool(ok)),
    ]
}

#[must_use]
pub fn of_start(outcome: &Result<Started, Vec<Problem>>) -> Json {
    let mut fields = head("start", outcome.is_ok());
    match outcome {
        Ok(started) => {
            fields.push((
                "unit",
                Json::Object(vec![
                    ("name", Json::text(&started.name)),
                    ("path", Json::text(&started.path)),
                    ("base", Json::text(&started.base)),
                    ("lacks", lacks(&started.lacks)),
                ]),
            ));
            fields.push(("problems", problems(&[])));
        }
        Err(list) => {
            fields.push(("unit", Json::Null));
            fields.push(("problems", problems(list)));
        }
    }
    Json::Object(fields)
}

pub fn of_check(outcome: &Result<Report, Vec<Problem>>) -> Json {
    match outcome {
        Ok(report) => {
            let mut fields = head("check", report.problems.is_empty());
            let specs = report
                .specs
                .iter()
                .map(|read| {
                    Json::Object(vec![
                        ("name", Json::text(&read.name)),
                        ("path", Json::text(&read.path)),
                        (
                            "purpose",
                            Json::text_or_null(purpose_in(&read.spec.head).as_deref()),
                        ),
                        ("requirements", requirements(&read.spec.requirements)),
                    ])
                })
                .collect();
            fields.push(("specs", Json::List(specs)));
            fields.push(("units", Json::List(report.units.iter().map(unit).collect())));
            let counts = [Kind::Broken, Kind::Waiting].map(|kind| {
                let count = report.count_of_requirements_seen(kind);
                (kind.word(), Json::Number(count))
            });
            fields.push(("findings", Json::Object(counts.into())));
            fields.push(("problems", problems(&report.problems)));
            Json::Object(fields)
        }
        Err(list) => {
            let mut fields = head("check", false);
            fields.push(("specs", Json::List(Vec::new())));
            fields.push(("units", Json::List(Vec::new())));
            fields.push(("findings", Json::Null));
            fields.push(("problems", problems(list)));
            Json::Object(fields)
        }
    }
}

#[must_use]
pub fn of_apply(outcome: &Result<Applied, Vec<Problem>>) -> Json {
    let mut fields = head("apply", outcome.is_ok());
    match outcome {
        Ok(applied) => {
            let specs = applied
                .specs
                .iter()
                .map(|change| {
                    Json::Object(vec![
                        ("name", Json::text(&change.name)),
                        ("path", Json::text(&change.path)),
                        ("created", Json::Bool(change.created)),
                        ("added", Json::Number(change.added)),
                        ("modified", Json::Number(change.modified)),
                        ("removed", Json::Number(change.removed)),
                        ("renamed", Json::Number(change.renamed)),
                    ])
                })
                .collect();
            fields.push(("unit", Json::text(&applied.unit)));
            fields.push(("filed", Json::text(&applied.filed)));
            fields.push(("specs", Json::List(specs)));
            fields.push(("problems", problems(&[])));
        }
        Err(list) => {
            fields.push(("unit", Json::Null));
            fields.push(("filed", Json::Null));
            fields.push(("specs", Json::List(Vec::new())));
            fields.push(("problems", problems(list)));
        }
    }
    Json::Object(fields)
}

#[must_use]
pub fn of_rebase(outcome: &Result<Rebased, Vec<Problem>>) -> Json {
    let mut fields = head("rebase", outcome.is_ok());
    match outcome {
        Ok(rebased) => {
            fields.push((
                "unit",
                Json::Object(vec![
                    ("name", Json::text(&rebased.name)),
                    ("path", Json::text(&rebased.path)),
                    ("before", Json::text_or_null(rebased.before.as_deref())),
                    ("base", Json::text(&rebased.base)),
                ]),
            ));
            fields.push(("problems", problems(&[])));
        }
        Err(list) => {
            fields.push(("unit", Json::Null));
            fields.push(("problems", problems(list)));
        }
    }
    Json::Object(fields)
}

#[must_use]
pub fn of_find(outcome: &Result<Found, Vec<Problem>>) -> Json {
    let mut fields = head("find", outcome.is_ok());
    match outcome {
        Ok(found) => {
            fields.push((
                "finding",
                Json::Object(vec![
                    ("spec", Json::text(&found.subject.spec)),
                    ("requirement", Json::text(&found.subject.requirement)),
                    ("path", Json::text(&found.path)),
                    ("created", Json::Bool(found.created)),
                    ("sightings", Json::Number(found.sightings)),
                ]),
            ));
            fields.push(("problems", problems(&[])));
        }
        Err(list) => {
            fields.push(("finding", Json::Null));
            fields.push(("problems", problems(list)));
        }
    }
    Json::Object(fields)
}

fn listed(items: &[&str]) -> String {
    match items {
        [] => String::new(),
        [one] => one.to_string(),
        [first @ .., last] => format!("{} and {last}", first.join(", ")),
    }
}

#[must_use]
pub fn lines_of_start(started: &Started) -> Vec<String> {
    vec![
        format!(
            "started the unit {} in {}, at the commit {}",
            started.name, started.path, started.base
        ),
        format!("the unit lacks {}", listed(&started.lacks)),
    ]
}

#[must_use]
pub fn lines_of_check(report: &Report) -> Vec<String> {
    let mut lines = Vec::new();
    for unit in &report.units {
        if unit.lacks.is_empty() {
            lines.push(format!("the unit {} holds its files", unit.name));
        } else {
            lines.push(format!(
                "the unit {} lacks {}",
                unit.name,
                listed(&unit.lacks)
            ));
        }
    }
    lines.push(format!(
        "read {} and {}, with {} broken and {} waiting: {}",
        counted(report.specs.len(), "spec"),
        counted(report.units.len(), "open unit"),
        counted(
            report.count_of_requirements_seen(Kind::Broken),
            "requirement"
        ),
        report.count_of_requirements_seen(Kind::Waiting),
        match report.problems.len() {
            0 => "no problem".to_string(),
            count => counted(count, "problem"),
        }
    ));
    lines
}

fn counted(count: usize, thing: &str) -> String {
    if count == 1 {
        format!("1 {thing}")
    } else {
        format!("{count} {thing}s")
    }
}

#[must_use]
pub fn lines_of_apply(applied: &Applied) -> Vec<String> {
    let mut lines = Vec::new();
    for change in &applied.specs {
        lines.push(format!(
            "{} {}: {} added, {} modified, {} removed, {} renamed",
            if change.created { "made" } else { "wrote" },
            change.path,
            change.added,
            change.modified,
            change.removed,
            change.renamed
        ));
    }
    lines.push(format!(
        "filed the unit {} in {}",
        applied.unit, applied.filed
    ));
    lines
}

#[must_use]
pub fn lines_of_find(found: &Found) -> Vec<String> {
    vec![format!(
        "{} {}: {}",
        if found.created { "made" } else { "wrote" },
        found.path,
        counted(found.sightings, "sighting")
    )]
}

#[must_use]
pub fn lines_of_rebase(rebased: &Rebased) -> Vec<String> {
    let before = match &rebased.before {
        Some(before) => format!("began at the commit {before}"),
        None => "held no commit before".to_string(),
    };
    vec![format!(
        "the unit {} {before} and now begins at the commit {}",
        rebased.name, rebased.base
    )]
}

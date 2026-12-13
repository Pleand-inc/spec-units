mod common;

use std::collections::{BTreeMap, BTreeSet};
use std::process::{Command, Stdio};

use common::Repo;
use serde_json::Value;
use spec_units::output::VERSION;

const FIELDS: [(usize, &str); 2] = [
    (1, include_str!("fields/version-1.txt")),
    (2, include_str!("fields/version-2.txt")),
];

fn kind_of(value: &Value) -> &'static str {
    match value {
        Value::Null => "null",
        Value::Bool(_) => "boolean",
        Value::Number(_) => "number",
        Value::String(_) => "text",
        Value::Array(_) => "list",
        Value::Object(_) => "object",
    }
}

fn gather(path: &str, value: &Value, found: &mut BTreeMap<String, BTreeSet<&'static str>>) {
    found
        .entry(path.to_string())
        .or_default()
        .insert(kind_of(value));
    match value {
        Value::Array(items) => {
            for item in items {
                gather(&format!("{path}[]"), item, found);
            }
        }
        Value::Object(fields) => {
            for (name, field) in fields {
                gather(&format!("{path}.{name}"), field, found);
            }
        }
        _ => {}
    }
}

fn outputs() -> Vec<(&'static str, Value)> {
    let mut outputs = Vec::new();

    let repo = Repo::on_branch("json-start", "feat/polite");
    outputs.push(("start", repo.json(&["start", "polite"]).1));
    outputs.push(("start", repo.json(&["start", "polite"]).1));
    outputs.push(("check", repo.json(&["check"]).1));
    outputs.push(("apply", repo.json(&["apply"]).1));

    let repo = Repo::with_a_unit("json-whole");
    outputs.push(("check", repo.json(&["check"]).1));
    outputs.push(("apply", repo.json(&["apply", "--date", "2026-12-11"]).1));

    let repo = Repo::with_a_unit("json-problems");
    repo.write(
        "units/open/polite/specs/greeting/spec.md",
        "## REMOVED Requirements\n\n### Requirement: The tool greets nobody\n",
    );
    repo.write("units/open/polite/design.md", "- [ ] a step\n");
    outputs.push(("check", repo.json(&["check"]).1));
    outputs.push(("apply", repo.json(&["apply"]).1));

    let repo = Repo::with_a_unit("json-bare");
    repo.remove("units/open/polite/base");
    repo.write("specs/greeting/spec.md", "# greeting\n");
    outputs.push(("check", repo.json(&["check"]).1));
    outputs.push(("apply", repo.json(&["apply"]).1));
    outputs
}

fn fields_now() -> String {
    let mut found = BTreeMap::new();
    for (command, value) in outputs() {
        assert_eq!(value["command"], command);
        gather(command, &value, &mut found);
    }
    found
        .iter()
        .map(|(path, kinds)| {
            let kinds: Vec<&str> = kinds.iter().copied().collect();
            format!("{path}: {}\n", kinds.join(" or "))
        })
        .collect()
}

#[test]
fn the_fields_of_this_version_are_the_fields_held_for_it() {
    let held = FIELDS
        .iter()
        .find(|(version, _)| *version == VERSION)
        .map(|(_, fields)| *fields);
    let Some(held) = held else {
        panic!("no fields are held for the version {VERSION}");
    };
    let now = fields_now();
    assert!(
        now == held,
        "the fields changed and the version {VERSION} did not; the fields now:\n{now}"
    );
}

#[test]
fn the_versions_held_end_at_this_version() {
    let versions: Vec<usize> = FIELDS.iter().map(|(version, _)| *version).collect();
    let expected: Vec<usize> = (1..=VERSION).collect();
    assert_eq!(versions, expected);
    for (index, (_, fields)) in FIELDS.iter().enumerate() {
        for (_, later) in &FIELDS[index + 1..] {
            assert_ne!(fields, later);
        }
    }
}

#[test]
fn each_command_prints_one_object_with_the_version() {
    for (command, value) in outputs() {
        assert_eq!(value["version"], VERSION, "{command}");
        assert!(value["ok"].is_boolean(), "{command}");
        assert!(value["problems"].is_array(), "{command}");
    }
}

#[test]
fn check_prints_the_documents_of_an_open_unit() {
    let repo = Repo::with_a_unit("json-documents");
    let (code, value) = repo.json(&["check"]);
    assert_eq!(code, 0);
    let unit = &value["units"][0];
    assert_eq!(unit["name"], "polite");
    assert_eq!(unit["proposal"], "# Polite\n\nGreet with a title.\n");
    assert_eq!(unit["design"], "# Design\n\nOne more scenario.\n");
}

#[test]
fn check_prints_null_for_a_document_that_the_unit_lacks() {
    let repo = Repo::with_a_unit("json-no-design");
    repo.remove("units/open/polite/design.md");
    let (code, value) = repo.json(&["check"]);
    assert_eq!(code, 1);
    let unit = &value["units"][0];
    assert!(unit["design"].is_null());
    assert_eq!(unit["proposal"], "# Polite\n\nGreet with a title.\n");
    assert_eq!(unit["lacks"], serde_json::json!(["a design"]));
}

#[test]
fn check_prints_null_for_a_document_that_is_not_text() {
    let repo = Repo::with_a_unit("json-bytes");
    repo.write_bytes(
        "units/open/polite/design.md",
        &[0x23, 0x20, 0xff, 0xfe, 0x0a],
    );
    let (code, value) = repo.json(&["check"]);
    assert_eq!(code, 1);
    let unit = &value["units"][0];
    assert!(unit["design"].is_null());
    assert_eq!(unit["lacks"], serde_json::json!([]));
    let problems = value["problems"].as_array().unwrap();
    assert_eq!(problems.len(), 1);
    assert_eq!(problems[0]["kind"], "document-unreadable");
    assert_eq!(problems[0]["path"], "units/open/polite/design.md");
    assert_eq!(problems[0]["unit"], "polite");
}

#[test]
fn a_refusal_ends_with_one_and_a_pass_with_zero() {
    let repo = Repo::with_a_unit("json-codes");
    let (code, value) = repo.json(&["check"]);
    assert_eq!((code, value["ok"].as_bool()), (0, Some(true)));
    repo.remove("units/open/polite/design.md");
    let (code, value) = repo.json(&["check"]);
    assert_eq!((code, value["ok"].as_bool()), (1, Some(false)));
    let (code, value) = repo.json(&["apply"]);
    assert_eq!((code, value["ok"].as_bool()), (1, Some(false)));
}

#[test]
fn the_binary_reports_the_commit_it_was_built_from() {
    let folder = env!("CARGO_MANIFEST_DIR");
    let output = Command::new("git")
        .arg("-C")
        .arg(folder)
        .args(["rev-parse", "--verify", "--quiet", "HEAD^{commit}"])
        .stdin(Stdio::null())
        .output()
        .unwrap();
    let commit = String::from_utf8(output.stdout).unwrap().trim().to_string();
    let expected = match std::env::var("SPEC_UNITS_COMMIT") {
        Ok(named) if !named.trim().is_empty() => named.trim().to_string(),
        _ if output.status.success() && !commit.is_empty() => commit,
        _ => "of no named commit".to_string(),
    };
    let repo = Repo::bare("json-version");
    let ran = repo.run(&["--version"]);
    assert_eq!(ran.code, 0);
    assert_eq!(ran.out, format!("spec-units {expected}\n"));
}

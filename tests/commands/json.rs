#![cfg(test)]

use std::collections::{BTreeMap, BTreeSet};
use std::process::{Command, Stdio};

use serde::Deserialize;
use spec_units::output::VERSION;

use crate::common::{Printed, Repo};

const FIELDS: [(usize, &str); 2] = [
    (1, include_str!("../fields/version-1.txt")),
    (2, include_str!("../fields/version-2.txt")),
];

#[derive(Deserialize)]
#[serde(from = "bool")]
struct ABoolean;

impl From<bool> for ABoolean {
    fn from(_: bool) -> Self {
        Self
    }
}

#[derive(Deserialize)]
#[serde(from = "f64")]
struct ANumber;

impl From<f64> for ANumber {
    fn from(_: f64) -> Self {
        Self
    }
}

#[derive(Deserialize)]
#[serde(from = "String")]
struct AText;

impl From<String> for AText {
    fn from(_: String) -> Self {
        Self
    }
}

#[derive(Deserialize)]
#[serde(untagged)]
enum AnyJson {
    Null,
    Boolean(ABoolean),
    Number(ANumber),
    Text(AText),
    List(Vec<AnyJson>),
    Object(BTreeMap<String, AnyJson>),
}

fn kind_of(value: &AnyJson) -> &'static str {
    match value {
        AnyJson::Null => "null",
        AnyJson::Boolean(ABoolean) => "boolean",
        AnyJson::Number(ANumber) => "number",
        AnyJson::Text(AText) => "text",
        AnyJson::List(_) => "list",
        AnyJson::Object(_) => "object",
    }
}

fn gather(path: &str, value: &AnyJson, found: &mut BTreeMap<String, BTreeSet<&'static str>>) {
    found
        .entry(path.to_string())
        .or_default()
        .insert(kind_of(value));
    match value {
        AnyJson::List(items) => {
            for item in items {
                gather(&format!("{path}[]"), item, found);
            }
        }
        AnyJson::Object(fields) => {
            for (name, field) in fields {
                gather(&format!("{path}.{name}"), field, found);
            }
        }
        AnyJson::Null
        | AnyJson::Boolean(ABoolean)
        | AnyJson::Number(ANumber)
        | AnyJson::Text(AText) => {}
    }
}

fn outputs() -> Vec<(&'static str, String)> {
    let mut outputs = Vec::new();

    let repo = Repo::on_branch("json-start", "feat/polite");
    outputs.push(("start", repo.line_of_json(&["start", "polite"]).1));
    outputs.push(("start", repo.line_of_json(&["start", "polite"]).1));
    outputs.push(("check", repo.line_of_json(&["check"]).1));
    outputs.push(("apply", repo.line_of_json(&["apply"]).1));

    let repo = Repo::with_a_unit("json-whole");
    outputs.push(("check", repo.line_of_json(&["check"]).1));
    outputs.push((
        "apply",
        repo.line_of_json(&["apply", "--date", "2026-12-11"]).1,
    ));

    let repo = Repo::with_a_unit("json-problems");
    repo.write(
        "units/open/polite/specs/greeting/spec.md",
        "## REMOVED Requirements\n\n### Requirement: The tool greets nobody\n",
    );
    repo.write("units/open/polite/design.md", "- [ ] a step\n");
    outputs.push(("check", repo.line_of_json(&["check"]).1));
    outputs.push(("apply", repo.line_of_json(&["apply"]).1));

    let repo = Repo::with_a_unit("json-bare");
    repo.remove("units/open/polite/base");
    repo.write("specs/greeting/spec.md", "# greeting\n");
    outputs.push(("check", repo.line_of_json(&["check"]).1));
    outputs.push(("apply", repo.line_of_json(&["apply"]).1));
    outputs
}

fn fields_now() -> String {
    let mut found = BTreeMap::new();
    for (command, line) in outputs() {
        let printed: Printed = serde_json::from_str(&line).unwrap();
        assert_eq!(printed.command, command);
        let value: AnyJson = serde_json::from_str(&line).unwrap();
        gather(command, &value, &mut found);
    }
    let mut fields = String::new();
    for (path, kinds) in found {
        let kinds: Vec<&str> = kinds.into_iter().collect();
        fields.push_str(&path);
        fields.push_str(": ");
        fields.push_str(&kinds.join(" or "));
        fields.push('\n');
    }
    fields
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
    for (command, line) in outputs() {
        let printed: Printed = serde_json::from_str(&line).unwrap();
        assert_eq!(printed.version, VERSION, "{command}");
    }
}

#[test]
fn check_prints_the_documents_of_an_open_unit() {
    let repo = Repo::with_a_unit("json-documents");
    let (code, printed) = repo.json(&["check"]);
    assert_eq!(code, 0);
    let unit = &printed.units[0];
    assert_eq!(unit.name, "polite");
    assert_eq!(
        unit.proposal.as_deref(),
        Some("# Polite\n\nGreet with a title.\n")
    );
    assert_eq!(
        unit.design.as_deref(),
        Some("# Design\n\nOne more scenario.\n")
    );
}

#[test]
fn check_prints_null_for_a_document_that_the_unit_lacks() {
    let repo = Repo::with_a_unit("json-no-design");
    repo.remove("units/open/polite/design.md");
    let (code, printed) = repo.json(&["check"]);
    assert_eq!(code, 1);
    let unit = &printed.units[0];
    assert_eq!(unit.design, None);
    assert_eq!(
        unit.proposal.as_deref(),
        Some("# Polite\n\nGreet with a title.\n")
    );
    assert_eq!(unit.lacks, ["a design"]);
}

#[test]
fn check_prints_null_for_a_document_that_is_not_text() {
    let repo = Repo::with_a_unit("json-bytes");
    repo.write_bytes(
        "units/open/polite/design.md",
        &[0x23, 0x20, 0xff, 0xfe, 0x0a],
    );
    let (code, printed) = repo.json(&["check"]);
    assert_eq!(code, 1);
    let unit = &printed.units[0];
    assert_eq!(unit.design, None);
    assert_eq!(unit.lacks, Vec::<String>::new());
    let problems = printed.problems;
    assert_eq!(problems.len(), 1);
    assert_eq!(problems[0].kind, "document-unreadable");
    assert_eq!(problems[0].path, "units/open/polite/design.md");
    assert_eq!(problems[0].unit.as_deref(), Some("polite"));
}

#[test]
fn a_refusal_ends_with_one_and_a_pass_with_zero() {
    let repo = Repo::with_a_unit("json-codes");
    let (code, printed) = repo.json(&["check"]);
    assert_eq!((code, printed.ok), (0, true));
    repo.remove("units/open/polite/design.md");
    let (code, printed) = repo.json(&["check"]);
    assert_eq!((code, printed.ok), (1, false));
    let (code, printed) = repo.json(&["apply"]);
    assert_eq!((code, printed.ok), (1, false));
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

#![cfg(test)]

use std::collections::{BTreeMap, BTreeSet};
use std::process::{Command, Stdio};

use serde::de::IgnoredAny;
use serde::Deserialize;
use spec_units::output::VERSION;

use crate::common::{Printed, Repo, DESIGN};

const FIELDS_OF_VERSION_2: &str = include_str!("../fields/version-2.txt");
const FIELDS_OF_VERSION_3: &str = include_str!("../fields/version-3.txt");
const FIELDS: [(usize, &str); 4] = [
    (1, include_str!("../fields/version-1.txt")),
    (2, FIELDS_OF_VERSION_2),
    (3, FIELDS_OF_VERSION_3),
    (4, include_str!("../fields/version-4.txt")),
];
const NOT_TEXT: [u8; 5] = [0x23, 0x20, 0xff, 0xfe, 0x0a];

#[derive(Deserialize)]
struct RequirementPrinted {
    name: String,
    line: usize,
    text: String,
    scenarios: Vec<IgnoredAny>,
}

#[derive(Deserialize)]
struct SpecPrinted {
    name: String,
    path: String,
    purpose: Option<String>,
    requirements: Vec<RequirementPrinted>,
}

#[derive(Debug, Deserialize, PartialEq)]
struct Counts {
    broken: usize,
    waiting: usize,
}

#[derive(Deserialize)]
struct CheckPrinted {
    specs: Vec<SpecPrinted>,
    findings: Option<Counts>,
}

#[derive(Debug, Deserialize, PartialEq)]
struct FindingPrinted {
    spec: String,
    requirement: String,
    path: String,
    created: bool,
    sightings: usize,
}

#[derive(Deserialize)]
struct FindPrinted {
    finding: Option<FindingPrinted>,
}

#[derive(Debug, Deserialize, PartialEq)]
struct UnitStarted {
    name: String,
    path: String,
    base: String,
    lacks: Vec<String>,
}

#[derive(Deserialize)]
struct StartPrinted {
    unit: UnitStarted,
}

#[derive(Debug, Deserialize, PartialEq)]
struct SpecApplied {
    name: String,
    path: String,
    created: bool,
    added: usize,
    modified: usize,
    removed: usize,
    renamed: usize,
}

#[derive(Deserialize)]
struct ApplyPrinted {
    filed: String,
    specs: Vec<SpecApplied>,
}

#[derive(Debug, Deserialize, PartialEq)]
struct UnitRebased {
    name: String,
    path: String,
    before: Option<String>,
    base: String,
}

#[derive(Deserialize)]
struct RebasePrinted {
    unit: UnitRebased,
}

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

    let rebase = ["rebase", "--onto", "HEAD"];
    outputs.push(("rebase", repo.line_of_json(&rebase).1));
    outputs.push(("rebase", repo.line_of_json(&rebase).1));
    repo.commit("the unit");
    outputs.push(("rebase", repo.line_of_json(&rebase).1));

    let repo = Repo::on_branch("json-no-unit", "feat/polite");
    outputs.push(("rebase", repo.line_of_json(&rebase).1));

    outputs.extend(outputs_of_find(&repo));
    repo.write_bytes("specs/greeting/spec.md", &NOT_TEXT);
    outputs.push(("check", repo.line_of_json(&["check"]).1));
    outputs
}

fn outputs_of_find(repo: &Repo) -> Vec<(&'static str, String)> {
    let mut outputs = Vec::new();
    for requirement in [
        "The tool greets by name",
        "The tool greets by name",
        "The tool greets nobody",
    ] {
        outputs.push(find_in(repo, requirement));
    }
    repo.write("findings/greeting/the-tool-greets-by-name.md", "x\n");
    outputs.push(find_in(repo, "The tool greets by name"));
    outputs
}

fn find_in(repo: &Repo, requirement: &str) -> (&'static str, String) {
    let call = [
        "find",
        "greeting",
        requirement,
        "--kind",
        "broken",
        "--seen",
        "x",
    ];
    ("find", repo.line_of_json(&call).1)
}

fn fields_of(command: &str, fields: &str) -> Vec<String> {
    fields
        .lines()
        .filter(|field| {
            field
                .strip_prefix(command)
                .is_some_and(|rest| rest.starts_with([':', '.']))
        })
        .map(str::to_string)
        .collect()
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
fn start_check_apply_and_rebase_print_the_fields_that_they_printed_before() {
    let now = fields_now();
    for (command, held) in [
        ("start", FIELDS_OF_VERSION_2),
        ("apply", FIELDS_OF_VERSION_2),
        ("rebase", FIELDS_OF_VERSION_3),
    ] {
        assert_eq!(fields_of(command, &now), fields_of(command, held));
    }
    let (counts, others): (Vec<String>, Vec<String>) = fields_of("check", &now)
        .into_iter()
        .partition(|field| field.starts_with("check.findings"));
    assert_eq!(others, fields_of("check", FIELDS_OF_VERSION_2));
    assert_eq!(
        counts,
        [
            "check.findings: null or object",
            "check.findings.broken: number",
            "check.findings.waiting: number"
        ]
    );
}

fn counts_of_check(repo: &Repo) -> (i32, Option<Counts>) {
    let (code, line) = repo.line_of_json(&["check"]);
    let printed: CheckPrinted = serde_json::from_str(&line).unwrap();
    (code, printed.findings)
}

#[test]
fn check_prints_the_counts_of_its_last_line() {
    let repo = Repo::on_branch("json-counts", "feat/polite");
    repo.write(
        "findings/greeting/the-tool-greets-by-name.md",
        "# The tool greets by name\n\n- broken 2026-12-29: x\n- broken 2026-12-30: y\n- waiting 2026-12-31: z\n",
    );
    let second = "# The tool greets a crowd\n\n- waiting 2026-12-30: x\n";
    let place = "findings/greeting/the-tool-greets-a-crowd.md";
    repo.write(place, second);
    let counts = |broken, waiting| Some(Counts { broken, waiting });
    assert_eq!(counts_of_check(&repo), (0, counts(1, 2)));
    let (_, printed) = repo.json(&["check"]);
    assert!(printed.ok);
    assert_eq!(printed.problems, []);
    repo.write(place, &format!("{second}<<<<<<< HEAD\n"));
    assert_eq!(counts_of_check(&repo), (1, counts(1, 1)));
}

#[test]
fn check_prints_the_counts_beside_a_main_spec_without_its_sections() {
    let repo = Repo::on_branch("json-counts-spec", "feat/polite");
    repo.write(
        "specs/greeting/spec.md",
        "# greeting\n\n## Purpose\n\nThe tool greets.\n",
    );
    repo.write("findings/later/a.md", "# A\n\n- waiting 2026-12-30: x\n");
    assert_eq!(repo.kinds(&["check"]), ["spec-unreadable"]);
    assert_eq!(
        counts_of_check(&repo).1,
        Some(Counts {
            broken: 0,
            waiting: 1
        })
    );
}

#[test]
fn check_prints_null_for_the_counts_beside_a_file_of_a_spec_that_is_not_text() {
    for path in [
        "specs/greeting/spec.md",
        "units/open/polite/specs/greeting/spec.md",
    ] {
        let repo = Repo::with_a_unit("json-counts-null");
        repo.write_bytes(path, &NOT_TEXT);
        assert_eq!(repo.kinds(&["check"]), ["unreadable"], "{path}");
        assert_eq!(counts_of_check(&repo), (1, None), "{path}");
    }
}

#[test]
fn find_prints_the_finding_with_whether_it_made_the_file_and_the_count_of_sightings() {
    let repo = Repo::on_branch("json-found", "feat/polite");
    for (created, sightings) in [(true, 1), (false, 2)] {
        let (_, line) = find_in(&repo, "The tool greets by name");
        let printed: FindPrinted = serde_json::from_str(&line).unwrap();
        assert_eq!(
            printed.finding,
            Some(FindingPrinted {
                spec: "greeting".to_string(),
                requirement: "The tool greets by name".to_string(),
                path: "findings/greeting/the-tool-greets-by-name.md".to_string(),
                created,
                sightings,
            })
        );
    }
}

#[test]
fn find_prints_null_and_the_requirement_that_the_main_spec_does_not_hold() {
    let repo = Repo::on_branch("json-not-found", "feat/polite");
    let (_, line) = find_in(&repo, "The tool greets nobody");
    let printed: FindPrinted = serde_json::from_str(&line).unwrap();
    assert_eq!(printed.finding, None);
    let printed: Printed = serde_json::from_str(&line).unwrap();
    assert!(!printed.ok);
    assert_eq!(printed.problems.len(), 1);
    let problem = &printed.problems[0];
    assert_eq!(problem.kind, "requirement-missing");
    assert_eq!(problem.unit, None);
    assert_eq!(problem.spec.as_deref(), Some("greeting"));
    assert_eq!(
        problem.requirement.as_deref(),
        Some("The tool greets nobody")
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
    assert_eq!(unit.design.as_deref(), Some(DESIGN));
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
fn check_prints_null_for_a_proposal_that_the_unit_lacks() {
    let repo = Repo::with_a_unit("json-no-proposal");
    repo.remove("units/open/polite/proposal.md");
    let (code, line) = repo.line_of_json(&["check"]);
    assert_eq!(code, 1);
    assert!(line.contains("\"proposal\":null"), "{line}");
}

#[test]
fn check_prints_where_a_problem_is_and_what_it_is_about() {
    let repo = Repo::with_a_unit("json-problem");
    repo.write(
        "units/open/polite/specs/greeting/spec.md",
        "## MODIFIED Requirements\n\n### Requirement: The tool greets nobody\n\nIt does.\n\n#### Scenario: Nobody is there\n\n- **WHEN** nobody is there\n- **THEN** the tool prints nothing\n",
    );
    let (_, printed) = repo.json(&["check"]);
    assert_eq!(printed.problems.len(), 1);
    let problem = &printed.problems[0];
    assert_eq!(problem.kind, "requirement-missing");
    assert_eq!(problem.path, "units/open/polite/specs/greeting/spec.md");
    assert_eq!(problem.line, Some(3));
    assert_eq!(problem.unit.as_deref(), Some("polite"));
    assert_eq!(problem.spec.as_deref(), Some("greeting"));
    assert_eq!(
        problem.requirement.as_deref(),
        Some("The tool greets nobody")
    );
    assert_ne!(problem.message, "");
}

#[test]
fn check_prints_a_main_spec_with_its_requirements() {
    let repo = Repo::on_branch("json-spec", "feat/polite");
    let (_, line) = repo.line_of_json(&["check"]);
    let printed: CheckPrinted = serde_json::from_str(&line).unwrap();
    assert_eq!(printed.specs.len(), 1);
    let spec = &printed.specs[0];
    assert_eq!(spec.name, "greeting");
    assert_eq!(spec.path, "specs/greeting/spec.md");
    assert_eq!(spec.purpose.as_deref(), Some("The tool greets a person."));
    assert_eq!(spec.requirements.len(), 3);
    let first = &spec.requirements[0];
    assert_eq!(first.name, "The tool greets by name");
    assert_eq!(first.line, 9);
    assert_eq!(first.text, "The tool prints the name of the person.");
    assert_eq!(first.scenarios.len(), 1);
}

#[test]
fn start_prints_the_unit_that_it_made() {
    let repo = Repo::on_branch("json-started", "feat/polite");
    let (_, line) = repo.line_of_json(&["start", "polite"]);
    let printed: StartPrinted = serde_json::from_str(&line).unwrap();
    assert_eq!(
        printed.unit,
        UnitStarted {
            name: "polite".to_string(),
            path: "units/open/polite".to_string(),
            base: repo.git(&["rev-parse", "HEAD"]),
            lacks: ["a proposal", "a design", "a spec delta"]
                .map(str::to_string)
                .to_vec(),
        }
    );
}

#[test]
fn apply_prints_the_folder_of_the_unit_and_what_it_changed_in_each_spec() {
    let repo = Repo::with_a_unit("json-applied");
    let (_, line) = repo.line_of_json(&["apply", "--date", "2026-12-11"]);
    let printed: ApplyPrinted = serde_json::from_str(&line).unwrap();
    assert_eq!(printed.filed, "units/filed/2026-12-11-polite");
    assert!(repo.holds(&printed.filed));
    assert_eq!(
        printed.specs,
        [
            SpecApplied {
                name: "farewell".to_string(),
                path: "specs/farewell/spec.md".to_string(),
                created: true,
                added: 1,
                modified: 0,
                removed: 0,
                renamed: 0,
            },
            SpecApplied {
                name: "greeting".to_string(),
                path: "specs/greeting/spec.md".to_string(),
                created: false,
                added: 1,
                modified: 1,
                removed: 1,
                renamed: 1,
            },
        ]
    );
}

#[test]
fn rebase_prints_the_commit_before_and_null_for_a_unit_that_held_none() {
    let repo = Repo::with_a_unit("json-rebased");
    let first = repo.git(&["rev-parse", "HEAD"]);
    repo.git(&["commit", "--quiet", "--allow-empty", "--message", "more"]);
    let second = repo.git(&["rev-parse", "HEAD"]);
    let rebased = || {
        let (_, line) = repo.line_of_json(&["rebase", "--onto", "HEAD"]);
        let printed: RebasePrinted = serde_json::from_str(&line).unwrap();
        printed.unit
    };
    let from = |before: Option<String>| UnitRebased {
        name: "polite".to_string(),
        path: "units/open/polite".to_string(),
        before,
        base: second.clone(),
    };
    assert_eq!(rebased(), from(Some(first)));
    repo.remove("units/open/polite/base");
    assert_eq!(rebased(), from(None));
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

fn version_of_the_package() -> &'static str {
    include_str!("../../Cargo.toml")
        .lines()
        .find_map(|line| line.strip_prefix("version = \"")?.strip_suffix('"'))
        .unwrap()
}

#[test]
fn a_binary_built_outside_a_clone_reports_its_version_and_no_named_commit() {
    let repo = Repo::bare("json-no-commit");
    let copied = Command::new("cp")
        .arg("-R")
        .args(["Cargo.toml", "Cargo.lock", "build.rs", "src", "apply-core"])
        .arg(&repo.root)
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .status()
        .unwrap();
    assert!(copied.success());
    let output = Command::new(env!("CARGO"))
        .args(["run", "--quiet", "--locked", "--offline", "--target-dir"])
        .arg(repo.root.join("target"))
        .args(["--", "--version"])
        .current_dir(&repo.root)
        .env_remove("SPEC_UNITS_COMMIT")
        .stdin(Stdio::null())
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        String::from_utf8(output.stdout).unwrap(),
        format!(
            "spec-units {} (of no named commit)\n",
            version_of_the_package()
        )
    );
}

#[test]
fn the_binary_reports_its_version_and_the_commit_it_was_built_from() {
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
    assert_eq!(
        ran.out,
        format!("spec-units {} ({expected})\n", version_of_the_package())
    );
}

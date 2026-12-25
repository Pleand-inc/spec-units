#![cfg(test)]

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use serde::de::IgnoredAny;
use serde::Deserialize;

use crate::common::{make_empty, Repo, DESIGN};

const MODEL: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/models/unit-life.qnt");
const DAY: &str = "2026-01-01";
const SEED: &str = "0x5eed";
const STEPS_OF_A_TRACE: usize = 50;

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "lowercase")]
enum Part {
    Proposal,
    Design,
    Delta,
    Tasks,
}

const PARTS: [Part; 4] = [Part::Proposal, Part::Design, Part::Delta, Part::Tasks];

#[derive(Debug, Deserialize)]
#[serde(tag = "command", rename_all = "lowercase")]
enum Act {
    Begin,
    Start { name: String, accepted: bool },
    Check { accepted: bool },
    Apply { name: String, accepted: bool },
    Write { name: String, part: Part },
    Erase { name: String, part: Part },
    Drift,
    Rebase { name: String, accepted: bool },
    Switch { name: String },
}

impl Act {
    fn code_that_the_model_expects(&self) -> Option<i32> {
        match self {
            Act::Start { accepted, .. }
            | Act::Check { accepted }
            | Act::Apply { accepted, .. }
            | Act::Rebase { accepted, .. } => Some(i32::from(!accepted)),
            Act::Begin
            | Act::Write { .. }
            | Act::Erase { .. }
            | Act::Drift
            | Act::Switch { .. } => None,
        }
    }
}

#[derive(Deserialize)]
struct Names {
    #[serde(rename = "#set")]
    items: BTreeSet<String>,
}

#[derive(Deserialize)]
struct Parts {
    #[serde(rename = "#set")]
    items: BTreeSet<Part>,
}

#[derive(Deserialize)]
struct Open {
    #[serde(rename = "#map")]
    pairs: Vec<(String, Parts)>,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum Field {
    Branch(String),
    Names(Names),
    Open(Open),
    Last(Act),
    NotRead(IgnoredAny),
}

#[derive(Deserialize)]
struct Trace {
    states: Vec<BTreeMap<String, Field>>,
}

struct State {
    branch: String,
    open: BTreeMap<String, BTreeSet<Part>>,
    changed: BTreeSet<String>,
    filed: BTreeSet<String>,
    last: Act,
}

fn state_of(fields: BTreeMap<String, Field>) -> State {
    let mut branch = None;
    let mut open = None;
    let mut changed = None;
    let mut filed = None;
    let mut last = None;
    for (name, field) in fields {
        match (name.rsplit("::").next(), field) {
            (Some("branch"), Field::Branch(text)) => branch = Some(text),
            (Some("open"), Field::Open(map)) => {
                open = Some(
                    map.pairs
                        .into_iter()
                        .map(|(unit, parts)| (unit, parts.items))
                        .collect(),
                );
            }
            (Some("changed"), Field::Names(names)) => changed = Some(names.items),
            (Some("filed"), Field::Names(names)) => filed = Some(names.items),
            (Some("last"), Field::Last(act)) => last = Some(act),
            _ => {}
        }
    }
    State {
        branch: branch.unwrap(),
        open: open.unwrap(),
        changed: changed.unwrap(),
        filed: filed.unwrap(),
        last: last.unwrap(),
    }
}

fn thing(body: &str) -> String {
    format!(
        "# thing\n\n## Purpose\n\nA thing holds.\n\n## Requirements\n\n### Requirement: The thing holds\n\n{body}\n\n#### Scenario: The thing is read\n\n- **WHEN** the thing is read\n- **THEN** it holds\n"
    )
}

fn delta(unit: &str) -> String {
    format!(
        "## MODIFIED Requirements\n\n### Requirement: The thing holds\n\nThe thing holds, as the unit {unit} says.\n\n#### Scenario: The thing is read\n\n- **WHEN** the thing is read\n- **THEN** it holds\n"
    )
}

fn file_of(unit: &str, part: Part) -> String {
    let file = match part {
        Part::Proposal => "proposal.md",
        Part::Design => "design.md",
        Part::Delta => "specs/thing/spec.md",
        Part::Tasks => "tasks.md",
    };
    format!("units/open/{unit}/{file}")
}

fn text_of(unit: &str, part: Part) -> String {
    match part {
        Part::Proposal => format!("# The proposal of {unit}\n"),
        Part::Design => DESIGN.replace("# Design", &format!("# The design of {unit}")),
        Part::Delta => delta(unit),
        Part::Tasks => "- [ ] a step\n".to_string(),
    }
}

fn traces_of(module: &str, count: usize, checks_the_invariant: bool) -> Vec<Vec<State>> {
    let quint = std::env::var("QUINT").unwrap_or_else(|_| "quint".to_string());
    let folder =
        std::env::temp_dir().join(format!("spec-units-traces-{}-{module}", std::process::id()));
    make_empty(&folder);
    let pattern = folder.join("trace_{seq}.itf.json");
    let count_text = count.to_string();
    let steps_text = STEPS_OF_A_TRACE.to_string();
    let mut command = Command::new(&quint);
    command
        .arg("run")
        .arg(MODEL)
        .args(["--main", module, "--backend", "typescript"])
        .args(["--max-steps", &steps_text, "--max-samples", &count_text])
        .args(["--n-traces", &count_text, "--seed", SEED])
        .arg("--out-itf")
        .arg(&pattern)
        .stdin(Stdio::null());
    if checks_the_invariant {
        command.args(["--invariant", "safe"]);
    } else {
        command.arg("--no-invariant");
    }
    let output = command.output().unwrap_or_else(|error| {
        panic!("quint could not be run as {quint}; name it in QUINT or put it on the PATH: {error}")
    });
    assert!(
        output.status.success(),
        "quint run of {module} failed:\n{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    let mut files: Vec<PathBuf> = fs::read_dir(&folder)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .collect();
    files.sort();
    let traces: Vec<Vec<State>> = files
        .iter()
        .map(|file| {
            let trace: Trace = serde_json::from_str(&fs::read_to_string(file).unwrap()).unwrap();
            trace.states.into_iter().map(state_of).collect()
        })
        .collect();
    fs::remove_dir_all(&folder).unwrap();
    assert_eq!(traces.len(), count, "quint wrote another count of traces");
    traces
}

fn folders_in(folder: &Path) -> BTreeSet<String> {
    match fs::read_dir(folder) {
        Ok(entries) => entries
            .map(|entry| entry.unwrap())
            .filter(|entry| entry.path().is_dir())
            .map(|entry| entry.file_name().to_string_lossy().into_owned())
            .collect(),
        Err(_) => BTreeSet::new(),
    }
}

fn seen_in(repo: &Repo) -> (String, BTreeMap<String, BTreeSet<Part>>, BTreeSet<String>) {
    let branch = repo.git(&["symbolic-ref", "--short", "HEAD"]);
    let open = folders_in(&repo.root.join("units/open"))
        .into_iter()
        .map(|unit| {
            let parts = PARTS
                .into_iter()
                .filter(|part| repo.root.join(file_of(&unit, *part)).is_file())
                .collect();
            (unit, parts)
        })
        .collect();
    let filed = folders_in(&repo.root.join("units/filed"))
        .into_iter()
        .map(|folder| {
            folder
                .strip_prefix(&format!("{DAY}-"))
                .unwrap_or(&folder)
                .to_string()
        })
        .collect();
    (branch, open, filed)
}

fn passes(parts: &BTreeSet<Part>) -> bool {
    [Part::Proposal, Part::Design, Part::Delta]
        .iter()
        .all(|part| parts.contains(part))
        && !parts.contains(&Part::Tasks)
}

#[derive(Default)]
struct Seen {
    steps: usize,
    starts_taken: usize,
    starts_refused_for_an_open_unit: usize,
    starts_refused_for_a_shared_branch: usize,
    checks_passed: usize,
    checks_failed: usize,
    applies_taken: usize,
    applies_refused_unchecked: usize,
    applies_refused_changed: usize,
    rebases_refused: usize,
    applies_taken_after_the_rebase_of_a_changed_unit: usize,
    applies_refused_for_a_change_after_a_rebase: usize,
    rebased: BTreeSet<String>,
    rebased_when_changed: BTreeSet<String>,
}

impl Seen {
    fn count(&mut self, before: &State, act: &Act) {
        self.count_what_a_rebase_changes(before, act);
        self.steps += 1;
        let checked = before.open.values().all(passes);
        match act {
            Act::Start { accepted: true, .. } => self.starts_taken += 1,
            Act::Start {
                accepted: false, ..
            } if !before.open.is_empty() => self.starts_refused_for_an_open_unit += 1,
            Act::Start {
                accepted: false, ..
            } => self.starts_refused_for_a_shared_branch += 1,
            Act::Check { accepted: true } => self.checks_passed += 1,
            Act::Check { accepted: false } => self.checks_failed += 1,
            Act::Apply { accepted: true, .. } => self.applies_taken += 1,
            Act::Apply {
                accepted: false,
                name,
            } if before.open.contains_key(name) && !checked => {
                self.applies_refused_unchecked += 1;
            }
            Act::Apply {
                accepted: false,
                name,
            } if before.open.contains_key(name) && before.changed.contains(name) => {
                self.applies_refused_changed += 1;
            }
            Act::Apply {
                accepted: false, ..
            }
            | Act::Begin
            | Act::Write { .. }
            | Act::Erase { .. }
            | Act::Drift
            | Act::Rebase { .. }
            | Act::Switch { .. } => {}
        }
    }

    fn count_what_a_rebase_changes(&mut self, before: &State, act: &Act) {
        match act {
            Act::Start {
                accepted: true,
                name,
            } => {
                self.rebased.remove(name);
                self.rebased_when_changed.remove(name);
            }
            Act::Rebase {
                accepted: true,
                name,
            } => {
                self.rebased.insert(name.clone());
                if before.changed.contains(name) {
                    self.rebased_when_changed.insert(name.clone());
                }
            }
            Act::Rebase {
                accepted: false, ..
            } => self.rebases_refused += 1,
            Act::Apply {
                accepted: true,
                name,
            } if self.rebased_when_changed.contains(name) => {
                self.applies_taken_after_the_rebase_of_a_changed_unit += 1;
            }
            Act::Apply {
                accepted: false,
                name,
            } if self.rebased.contains(name)
                && before.changed.contains(name)
                && before.open.values().all(passes) =>
            {
                self.applies_refused_for_a_change_after_a_rebase += 1;
            }
            Act::Start {
                accepted: false, ..
            }
            | Act::Apply { .. }
            | Act::Begin
            | Act::Check { .. }
            | Act::Write { .. }
            | Act::Erase { .. }
            | Act::Drift
            | Act::Switch { .. } => {}
        }
    }
}

fn code_of(repo: &Repo, act: &Act, drifts: &mut usize) -> Option<i32> {
    match act {
        Act::Begin => panic!("the model begins after its first state"),
        Act::Start { name, .. } => Some(repo.run(&["start", name]).code),
        Act::Check { .. } => Some(repo.run(&["check"]).code),
        Act::Apply { name, .. } => {
            let code = repo.run(&["apply", name, "--date", DAY]).code;
            if code == 0 {
                repo.commit("the unit is applied");
            }
            Some(code)
        }
        Act::Write { name, part } => {
            repo.write(&file_of(name, *part), &text_of(name, *part));
            None
        }
        Act::Erase { name, part } => {
            repo.remove(&file_of(name, *part));
            None
        }
        Act::Drift => {
            *drifts += 1;
            repo.write(
                "specs/thing/spec.md",
                &thing(&format!("The thing holds, as of change {drifts}.")),
            );
            repo.git(&["add", "specs"]);
            repo.git(&["commit", "--quiet", "--message", "another branch came in"]);
            None
        }
        Act::Rebase { name, .. } => Some(repo.run(&["rebase", name, "--onto", "HEAD"]).code),
        Act::Switch { name } => {
            repo.git(&["checkout", "--quiet", "-B", name]);
            None
        }
    }
}

fn replay(states: &[State], label: &str, seen: &mut Seen) -> Result<(), String> {
    let repo = Repo::bare(label);
    repo.git(&["init", "--quiet", "--initial-branch", &states[0].branch]);
    repo.write(
        "specs/thing/spec.md",
        &thing("The thing holds, as of change 0."),
    );
    repo.commit("the beginning");
    let mut drifts = 0;

    for (index, pair) in states.windows(2).enumerate() {
        let (before, state) = (&pair[0], &pair[1]);
        let step = format!("step {} ({:?})", index + 1, state.last);
        let code = code_of(&repo, &state.last, &mut drifts);
        let expected = state.last.code_that_the_model_expects();
        if code != expected {
            return Err(format!(
                "{step}: the model expects the tool to end with {expected:?} and it ended with {code:?}"
            ));
        }
        let (branch, open, filed) = seen_in(&repo);
        if branch != state.branch || open != state.open || filed != state.filed {
            return Err(format!(
                "{step}: the model holds the branch {}, the open units {:?} and the filed units {:?}; the tree holds {branch}, {open:?} and {filed:?}",
                state.branch, state.open, state.filed
            ));
        }
        seen.count(before, &state.last);
    }
    Ok(())
}

#[test]
fn the_tool_does_what_the_model_of_the_life_of_a_unit_does() {
    let traces = traces_of("asBuilt", 40, true);
    let mut seen = Seen::default();
    for (index, states) in traces.iter().enumerate() {
        if let Err(difference) = replay(states, "life", &mut seen) {
            panic!("trace {index}: {difference}");
        }
    }
    assert_eq!(seen.steps, 40 * STEPS_OF_A_TRACE);
    assert!(seen.starts_taken > 0);
    assert!(seen.starts_refused_for_an_open_unit > 0);
    assert!(seen.starts_refused_for_a_shared_branch > 0);
    assert!(seen.checks_passed > 0);
    assert!(seen.checks_failed > 0);
    assert!(seen.applies_taken > 0);
    assert!(seen.applies_refused_unchecked > 0);
    assert!(seen.applies_refused_changed > 0);
    assert!(seen.rebases_refused > 0);
    assert!(seen.applies_taken_after_the_rebase_of_a_changed_unit > 0);
    assert!(seen.applies_refused_for_a_change_after_a_rebase > 0);
}

#[test]
fn a_model_that_does_otherwise_fails_the_replay() {
    for module in [
        "secondStartTaken",
        "sharedBranchTaken",
        "uncheckedApplied",
        "changedApplied",
    ] {
        let traces = traces_of(module, 20, false);
        let mut seen = Seen::default();
        let differences: Vec<String> = traces
            .iter()
            .filter_map(|states| replay(states, "life-mutant", &mut seen).err())
            .collect();
        assert!(
            !differences.is_empty(),
            "the tool does what the model {module} does"
        );
    }
}

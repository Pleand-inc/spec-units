#![cfg(test)]

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use serde::de::IgnoredAny;
use serde::Deserialize;

use crate::common::{Repo, DESIGN};

const MODEL: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/models/unit-life.qnt");
const DAY: &str = "2026-01-01";
const SEED: &str = "0x382e7239";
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

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
enum Kind {
    Broken,
    Waiting,
}

impl Kind {
    fn word(self) -> &'static str {
        match self {
            Kind::Broken => "broken",
            Kind::Waiting => "waiting",
        }
    }

    fn is_of(self, line: &str) -> bool {
        line.starts_with(&format!("- {} ", self.word()))
    }
}

#[derive(Debug, Deserialize)]
#[serde(tag = "command", rename_all = "lowercase")]
enum Act {
    Begin,
    Start {
        name: String,
        accepted: bool,
    },
    Check {
        accepted: bool,
    },
    Apply {
        name: String,
        accepted: bool,
    },
    Write {
        name: String,
        part: Part,
    },
    Erase {
        name: String,
        part: Part,
    },
    Drift,
    Rebase {
        name: String,
        accepted: bool,
    },
    Switch {
        name: String,
    },
    Find {
        #[serde(rename = "name")]
        requirement: String,
        #[serde(rename = "part")]
        kind: Kind,
        accepted: bool,
    },
    Settle {
        name: String,
        #[serde(rename = "part")]
        requirement: String,
    },
    Close {
        #[serde(rename = "name")]
        requirement: String,
    },
}

impl Act {
    fn code_that_the_model_expects(&self) -> Option<i32> {
        match self {
            Act::Start { accepted, .. }
            | Act::Check { accepted }
            | Act::Apply { accepted, .. }
            | Act::Rebase { accepted, .. }
            | Act::Find { accepted, .. } => Some(i32::from(!accepted)),
            Act::Begin
            | Act::Write { .. }
            | Act::Erase { .. }
            | Act::Drift
            | Act::Switch { .. }
            | Act::Settle { .. }
            | Act::Close { .. } => None,
        }
    }

    fn changes_the_findings(&self) -> bool {
        match self {
            Act::Find { .. } | Act::Settle { .. } | Act::Close { .. } => true,
            Act::Begin
            | Act::Start { .. }
            | Act::Check { .. }
            | Act::Apply { .. }
            | Act::Write { .. }
            | Act::Erase { .. }
            | Act::Drift
            | Act::Rebase { .. }
            | Act::Switch { .. } => false,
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
    Flag(bool),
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
    findings: Findings,
    last: Act,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct Findings {
    broken: BTreeSet<String>,
    waiting: BTreeSet<String>,
    second: bool,
}

fn state_of(fields: BTreeMap<String, Field>) -> State {
    let mut branch = None;
    let mut open = None;
    let mut changed = None;
    let mut filed = None;
    let mut last = None;
    let mut broken = None;
    let mut waiting = None;
    let mut second = None;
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
            (Some("broken"), Field::Names(names)) => broken = Some(names.items),
            (Some("waiting"), Field::Names(names)) => waiting = Some(names.items),
            (Some("secondFinding"), Field::Flag(flag)) => second = Some(flag),
            _ => {}
        }
    }
    State {
        branch: branch.unwrap(),
        open: open.unwrap(),
        changed: changed.unwrap(),
        filed: filed.unwrap(),
        findings: Findings {
            broken: broken.unwrap(),
            waiting: waiting.unwrap(),
            second: second.unwrap(),
        },
        last: last.unwrap(),
    }
}

const REQUIREMENTS: [&str; 2] = ["greets", "leaves"];

fn name_of(requirement: &str) -> String {
    format!("The thing {requirement}")
}

fn requirement_touched_by(unit: &str) -> &'static str {
    match unit {
        "first" => "greets",
        "second" => "leaves",
        other => panic!("the model has no unit {other}"),
    }
}

fn requirement(name: &str, source: &str) -> String {
    format!(
        "\n### Requirement: {}\n\nThe thing {name}, {source}.\n\n#### Scenario: The thing is read\n\n- **WHEN** the thing is read\n- **THEN** it {name}\n",
        name_of(name)
    )
}

fn thing(source: &str) -> String {
    let requirements: String = REQUIREMENTS
        .iter()
        .map(|name| requirement(name, source))
        .collect();
    format!("# thing\n\n## Purpose\n\nA thing holds.\n\n## Requirements\n{requirements}")
}

fn delta(unit: &str) -> String {
    let source = format!("as the unit {unit} says");
    format!(
        "## MODIFIED Requirements\n{}",
        requirement(requirement_touched_by(unit), &source)
    )
}

fn file_of_the_finding(requirement: &str) -> String {
    format!("findings/thing/the-thing-{requirement}.md")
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
    let folder = Repo::bare(&format!("traces-{module}"));
    let pattern = folder.root.join("trace_{seq}.itf.json");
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
    let mut files: Vec<PathBuf> = fs::read_dir(&folder.root)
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

fn findings_in(repo: &Repo) -> Findings {
    let mut findings = Findings::default();
    let mut named = BTreeSet::new();
    for (path, bytes) in repo.tree() {
        if !path.starts_with("findings/") || path.ends_with('/') {
            continue;
        }
        let text = String::from_utf8(bytes).unwrap();
        let requirement = text
            .lines()
            .next()
            .and_then(|title| title.strip_prefix("# The thing "))
            .unwrap()
            .to_string();
        for (kind, seen) in [
            (Kind::Broken, &mut findings.broken),
            (Kind::Waiting, &mut findings.waiting),
        ] {
            if text.lines().any(|line| kind.is_of(line)) {
                seen.insert(requirement.clone());
            }
        }
        findings.second |= !named.insert(requirement);
    }
    findings
}

fn take_out(repo: &Repo, requirement: &str, kind: Kind) {
    let path = file_of_the_finding(requirement);
    let text = repo.read(&path);
    let kept: Vec<&str> = text.lines().filter(|line| !kind.is_of(line)).collect();
    if kept.iter().any(|line| line.starts_with("- ")) {
        repo.write(&path, &format!("{}\n", kept.join("\n")));
    } else {
        repo.remove(&path);
    }
}

fn commit_of_the_findings(repo: &Repo, message: &str) {
    let before = repo.git(&["rev-parse", "HEAD"]);
    repo.git(&["add", "--all", "--", "findings"]);
    repo.git(&["commit", "--quiet", "--message", message]);
    let range = format!("{before}..HEAD");
    assert_eq!(repo.git(&["rev-list", "--count", &range]), "1");
    let changed = repo.git(&["diff", "--name-only", &range]);
    assert!(
        !changed.is_empty() && changed.lines().all(|path| path.starts_with("findings/")),
        "{changed}"
    );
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
    finds_for_a_requirement_with_a_finding: usize,
    requirements_settled: usize,
    requirements_closed: usize,
    applies_refused_for_a_broken_requirement_alone: usize,
    applies_taken_after_a_settling: usize,
    applies_taken_beside_a_broken_requirement: usize,
    applies_taken_over_a_waiting_requirement: usize,
    settled: BTreeSet<String>,
}

impl Seen {
    fn count_what_the_findings_change(&mut self, before: &State, act: &Act) {
        let findings = &before.findings;
        match act {
            Act::Start {
                accepted: true,
                name,
            } => {
                self.settled.remove(name);
            }
            Act::Find { requirement, .. }
                if findings.broken.contains(requirement)
                    || findings.waiting.contains(requirement) =>
            {
                self.finds_for_a_requirement_with_a_finding += 1;
            }
            Act::Settle { name, .. } => {
                self.requirements_settled += 1;
                self.settled.insert(name.clone());
            }
            Act::Close { .. } => self.requirements_closed += 1,
            Act::Apply {
                accepted: false,
                name,
            } => {
                let is_refused_for_nothing_else = before.open.contains_key(name)
                    && before.open.values().all(passes)
                    && !before.filed.contains(name)
                    && !before.changed.contains(name);
                self.applies_refused_for_a_broken_requirement_alone += usize::from(
                    is_refused_for_nothing_else
                        && findings.broken.contains(requirement_touched_by(name)),
                );
            }
            Act::Apply {
                accepted: true,
                name,
            } => {
                let own = requirement_touched_by(name);
                self.applies_taken_after_a_settling += usize::from(self.settled.contains(name));
                self.applies_taken_beside_a_broken_requirement +=
                    usize::from(findings.broken.iter().any(|other| other != own));
                self.applies_taken_over_a_waiting_requirement +=
                    usize::from(findings.waiting.contains(own));
            }
            Act::Start {
                accepted: false, ..
            }
            | Act::Find { .. }
            | Act::Begin
            | Act::Check { .. }
            | Act::Write { .. }
            | Act::Erase { .. }
            | Act::Drift
            | Act::Rebase { .. }
            | Act::Switch { .. } => {}
        }
    }

    fn count(&mut self, before: &State, act: &Act) {
        self.count_what_a_rebase_changes(before, act);
        self.count_what_the_findings_change(before, act);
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
            | Act::Switch { .. }
            | Act::Find { .. }
            | Act::Settle { .. }
            | Act::Close { .. } => {}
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
            | Act::Switch { .. }
            | Act::Find { .. }
            | Act::Settle { .. }
            | Act::Close { .. } => {}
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
                &thing(&format!("as of change {drifts}")),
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
        Act::Find {
            requirement, kind, ..
        } => {
            let name = name_of(requirement);
            let call = [
                "find",
                "thing",
                &name,
                "--kind",
                kind.word(),
                "--seen",
                "seen",
            ];
            Some(repo.run(&call).code)
        }
        Act::Settle { requirement, .. } => {
            take_out(repo, requirement, Kind::Broken);
            None
        }
        Act::Close { requirement } => {
            take_out(repo, requirement, Kind::Waiting);
            None
        }
    }
}

struct Difference {
    step: usize,
    what: String,
}

fn replay(states: &[State], label: &str, seen: &mut Seen) -> Result<(), Difference> {
    let repo = Repo::bare(label);
    repo.git(&["init", "--quiet", "--initial-branch", &states[0].branch]);
    repo.write("specs/thing/spec.md", &thing("as of change 0"));
    repo.commit("the beginning");
    let mut drifts = 0;

    for (index, pair) in states.windows(2).enumerate() {
        let (before, state) = (&pair[0], &pair[1]);
        let differs = |what: String| {
            Err(Difference {
                step: index + 1,
                what: format!("{:?}: {what}", state.last),
            })
        };
        let code = code_of(&repo, &state.last, &mut drifts);
        let expected = state.last.code_that_the_model_expects();
        if code != expected {
            return differs(format!(
                "the model expects the tool to end with {expected:?} and it ended with {code:?}"
            ));
        }
        if state.last.changes_the_findings() {
            commit_of_the_findings(&repo, "the findings changed");
        }
        let (branch, open, filed) = seen_in(&repo);
        if branch != state.branch || open != state.open || filed != state.filed {
            return differs(format!(
                "the model holds the branch {}, the open units {:?} and the filed units {:?}; the tree holds {branch}, {open:?} and {filed:?}",
                state.branch, state.open, state.filed
            ));
        }
        let findings = findings_in(&repo);
        if findings != state.findings {
            return differs(format!(
                "the model holds {:?}; the tree holds {findings:?}",
                state.findings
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
        if let Err(Difference { step, what }) = replay(states, "life", &mut seen) {
            panic!("trace {index}, step {step}: {what}");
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
    assert!(seen.finds_for_a_requirement_with_a_finding > 0);
    assert!(seen.requirements_settled > 0);
    assert!(seen.requirements_closed > 0);
    assert!(seen.applies_refused_for_a_broken_requirement_alone > 0);
    assert!(seen.applies_taken_after_a_settling > 0);
    assert!(seen.applies_taken_beside_a_broken_requirement > 0);
    assert!(seen.applies_taken_over_a_waiting_requirement > 0);
}

#[test]
fn the_traces_find_on_each_branch_and_settle_and_close_one_kind_alone() {
    let mut branches_of_a_find_without_a_unit = BTreeSet::new();
    let mut settled_while_waiting = 0;
    let mut closed_while_broken = 0;
    for states in traces_of("asBuilt", 40, true) {
        for pair in states.windows(2) {
            let (before, state) = (&pair[0], &pair[1]);
            match &state.last {
                Act::Find { .. } if before.open.is_empty() => {
                    let kind = before.branch.split('/').next().unwrap();
                    branches_of_a_find_without_a_unit.insert(kind.to_string());
                }
                Act::Settle { name, requirement } => {
                    assert!(before.open.contains_key(name), "{name}");
                    assert_eq!(requirement, requirement_touched_by(name));
                    assert_eq!(state.findings.waiting, before.findings.waiting);
                    settled_while_waiting +=
                        usize::from(before.findings.waiting.contains(requirement));
                }
                Act::Close { requirement } => {
                    assert_eq!(state.findings.broken, before.findings.broken);
                    closed_while_broken +=
                        usize::from(before.findings.broken.contains(requirement));
                }
                Act::Begin
                | Act::Start { .. }
                | Act::Check { .. }
                | Act::Apply { .. }
                | Act::Write { .. }
                | Act::Erase { .. }
                | Act::Drift
                | Act::Rebase { .. }
                | Act::Switch { .. }
                | Act::Find { .. } => {}
            }
        }
    }
    assert_eq!(
        branches_of_a_find_without_a_unit,
        BTreeSet::from(["develop", "feat", "main"].map(str::to_string))
    );
    assert!(settled_while_waiting > 0);
    assert!(closed_while_broken > 0);
}

fn after(last: Act, findings: Findings) -> State {
    State {
        branch: "feat/first".to_string(),
        open: BTreeMap::new(),
        changed: BTreeSet::new(),
        filed: BTreeSet::new(),
        findings,
        last,
    }
}

fn step_that_differs_for(findings: Findings) -> Option<usize> {
    let find = Act::Find {
        requirement: "greets".to_string(),
        kind: Kind::Broken,
        accepted: true,
    };
    let states = [
        after(Act::Begin, Findings::default()),
        after(
            Act::Switch {
                name: "feat/first".to_string(),
            },
            Findings::default(),
        ),
        after(find, findings),
    ];
    replay(&states, "life-findings", &mut Seen::default())
        .err()
        .map(|difference| difference.step)
}

#[test]
fn a_kind_of_a_finding_that_the_disk_or_the_model_alone_holds_fails_the_replay_at_its_step() {
    let greets = BTreeSet::from(["greets".to_string()]);
    let as_on_the_disk = Findings {
        broken: greets.clone(),
        ..Findings::default()
    };
    assert_eq!(step_that_differs_for(as_on_the_disk.clone()), None);
    assert_eq!(step_that_differs_for(Findings::default()), Some(2));
    let with_one_more = Findings {
        waiting: greets,
        ..as_on_the_disk
    };
    assert_eq!(step_that_differs_for(with_one_more), Some(2));
}

#[test]
fn a_second_finding_in_the_model_alone_fails_the_replay_at_the_step_that_gives_it() {
    let traces = traces_of("secondFindingKept", 20, false);
    let mut seen = Seen::default();
    let mut differences = 0;
    for states in &traces {
        let step = replay(states, "life-second", &mut seen)
            .err()
            .map(|difference| difference.step);
        assert_eq!(step, states.iter().position(|state| state.findings.second));
        differences += usize::from(step.is_some());
    }
    assert!(differences > 0);
}

#[test]
fn a_model_that_does_otherwise_fails_the_replay() {
    for module in [
        "secondStartTaken",
        "sharedBranchTaken",
        "uncheckedApplied",
        "changedApplied",
        "brokenApplied",
        "secondFindingKept",
    ] {
        let traces = traces_of(module, 20, false);
        let mut seen = Seen::default();
        assert!(
            traces
                .iter()
                .any(|states| replay(states, "life-mutant", &mut seen).is_err()),
            "the tool does what the model {module} does"
        );
    }
}

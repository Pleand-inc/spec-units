mod common;

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use common::Repo;
use serde_json::Value;

const MODEL: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/models/unit-life.qnt");
const DAY: &str = "2026-01-01";
const SEED: &str = "0x5eed";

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

fn file_of(unit: &str, part: &str) -> String {
    let file = match part {
        "proposal" => "proposal.md",
        "design" => "design.md",
        "delta" => "specs/thing/spec.md",
        "tasks" => "tasks.md",
        other => panic!("the model names a part that the replay does not know: {other}"),
    };
    format!("units/open/{unit}/{file}")
}

fn traces_of(module: &str, count: usize, steps: usize, invariant: bool) -> Vec<Value> {
    let quint = std::env::var("QUINT").unwrap_or_else(|_| "quint".to_string());
    let folder =
        std::env::temp_dir().join(format!("spec-units-traces-{}-{module}", std::process::id()));
    let _ = fs::remove_dir_all(&folder);
    fs::create_dir_all(&folder).unwrap();
    let pattern = folder.join("trace_{seq}.itf.json");
    let count_text = count.to_string();
    let steps_text = steps.to_string();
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
    if invariant {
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
    let traces: Vec<Value> = files
        .iter()
        .map(|file| serde_json::from_str(&fs::read_to_string(file).unwrap()).unwrap())
        .collect();
    let _ = fs::remove_dir_all(&folder);
    assert_eq!(traces.len(), count, "quint wrote another count of traces");
    traces
}

struct State {
    branch: String,
    open: BTreeMap<String, BTreeSet<String>>,
    changed: BTreeSet<String>,
    filed: BTreeSet<String>,
    command: String,
    name: String,
    part: String,
    accepted: bool,
}

fn set_of(value: &Value) -> BTreeSet<String> {
    value["#set"]
        .as_array()
        .unwrap()
        .iter()
        .map(|item| item.as_str().unwrap().to_string())
        .collect()
}

fn state_of(value: &Value) -> State {
    let fields: BTreeMap<&str, &Value> = value
        .as_object()
        .unwrap()
        .iter()
        .map(|(name, field)| (name.rsplit("::").next().unwrap(), field))
        .collect();
    let open = fields["open"]["#map"]
        .as_array()
        .unwrap()
        .iter()
        .map(|pair| (pair[0].as_str().unwrap().to_string(), set_of(&pair[1])))
        .collect();
    let last = fields["last"];
    State {
        branch: fields["branch"].as_str().unwrap().to_string(),
        open,
        changed: set_of(fields["changed"]),
        filed: set_of(fields["filed"]),
        command: last["command"].as_str().unwrap().to_string(),
        name: last["name"].as_str().unwrap().to_string(),
        part: last["part"].as_str().unwrap().to_string(),
        accepted: last["accepted"].as_bool().unwrap(),
    }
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

fn seen_in(repo: &Repo) -> (String, BTreeMap<String, BTreeSet<String>>, BTreeSet<String>) {
    let branch = repo.git(&["symbolic-ref", "--short", "HEAD"]);
    let open = folders_in(&repo.root.join("units/open"))
        .into_iter()
        .map(|unit| {
            let parts = ["proposal", "design", "delta", "tasks"]
                .into_iter()
                .filter(|part| repo.root.join(file_of(&unit, part)).is_file())
                .map(str::to_string)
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
}

fn passes(parts: &BTreeSet<String>) -> bool {
    ["proposal", "design", "delta"]
        .iter()
        .all(|part| parts.contains(*part))
        && !parts.contains("tasks")
}

fn replay(trace: &Value, label: &str, seen: &mut Seen) -> Result<(), String> {
    let states: Vec<State> = trace["states"]
        .as_array()
        .unwrap()
        .iter()
        .map(state_of)
        .collect();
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
        let code = match state.command.as_str() {
            "start" => Some(repo.run(&["start", &state.name]).code),
            "check" => Some(repo.run(&["check"]).code),
            "apply" => {
                let code = repo.run(&["apply", &state.name, "--date", DAY]).code;
                if code == 0 {
                    repo.commit("the unit is applied");
                }
                Some(code)
            }
            "write" => {
                let text = match state.part.as_str() {
                    "delta" => delta(&state.name),
                    "tasks" => "- [ ] a step\n".to_string(),
                    _ => format!("# The {} of {}\n", state.part, state.name),
                };
                repo.write(&file_of(&state.name, &state.part), &text);
                None
            }
            "erase" => {
                repo.remove(&file_of(&state.name, &state.part));
                None
            }
            "drift" => {
                drifts += 1;
                repo.write(
                    "specs/thing/spec.md",
                    &thing(&format!("The thing holds, as of change {drifts}.")),
                );
                repo.git(&["add", "specs"]);
                repo.git(&["commit", "--quiet", "--message", "another branch came in"]);
                None
            }
            "switch" => {
                repo.git(&["checkout", "--quiet", "-B", &state.name]);
                None
            }
            other => panic!("the model names an act that the replay does not know: {other}"),
        };

        let act = format!(
            "step {} ({} {} {})",
            index + 1,
            state.command,
            state.name,
            state.part
        );
        if let Some(code) = code {
            let expected = if state.accepted { 0 } else { 1 };
            if code != expected {
                return Err(format!(
                    "{act}: the model {} it and the tool ended with {code}",
                    if state.accepted { "takes" } else { "refuses" }
                ));
            }
        }
        let (branch, open, filed) = seen_in(&repo);
        if branch != state.branch || open != state.open || filed != state.filed {
            return Err(format!(
                "{act}: the model holds the branch {}, the open units {:?} and the filed units {:?}; the tree holds {branch}, {open:?} and {filed:?}",
                state.branch, state.open, state.filed
            ));
        }

        seen.steps += 1;
        let checked = before.open.values().all(passes);
        match (state.command.as_str(), state.accepted) {
            ("start", true) => seen.starts_taken += 1,
            ("start", false) if !before.open.is_empty() => {
                seen.starts_refused_for_an_open_unit += 1
            }
            ("start", false) => seen.starts_refused_for_a_shared_branch += 1,
            ("check", true) => seen.checks_passed += 1,
            ("check", false) => seen.checks_failed += 1,
            ("apply", true) => seen.applies_taken += 1,
            ("apply", false) if before.open.contains_key(&state.name) && !checked => {
                seen.applies_refused_unchecked += 1
            }
            ("apply", false)
                if before.open.contains_key(&state.name)
                    && before.changed.contains(&state.name) =>
            {
                seen.applies_refused_changed += 1
            }
            _ => {}
        }
    }
    Ok(())
}

#[test]
fn the_tool_does_what_the_model_of_the_life_of_a_unit_does() {
    let traces = traces_of("asBuilt", 40, 50, true);
    let mut seen = Seen::default();
    for (index, trace) in traces.iter().enumerate() {
        if let Err(difference) = replay(trace, "life", &mut seen) {
            panic!("trace {index}: {difference}");
        }
    }
    assert_eq!(seen.steps, 40 * 50);
    assert!(seen.starts_taken > 0);
    assert!(seen.starts_refused_for_an_open_unit > 0);
    assert!(seen.starts_refused_for_a_shared_branch > 0);
    assert!(seen.checks_passed > 0);
    assert!(seen.checks_failed > 0);
    assert!(seen.applies_taken > 0);
    assert!(seen.applies_refused_unchecked > 0);
    assert!(seen.applies_refused_changed > 0);
}

#[test]
fn a_model_that_does_otherwise_fails_the_replay() {
    for module in [
        "secondStartTaken",
        "sharedBranchTaken",
        "uncheckedApplied",
        "changedApplied",
    ] {
        let traces = traces_of(module, 20, 50, false);
        let mut seen = Seen::default();
        let differences: Vec<String> = traces
            .iter()
            .filter_map(|trace| replay(trace, "life-mutant", &mut seen).err())
            .collect();
        assert!(
            !differences.is_empty(),
            "the tool does what the model {module} does"
        );
    }
}

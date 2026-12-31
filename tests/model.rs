#![cfg(test)]

use std::fs;
use std::path::PathBuf;
use std::process::{Command, Output, Stdio};

const MODEL: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/models/unit-life.qnt");
const WITH_ONE_RULE_LEFT_OUT: [(&str, &str); 6] = [
    ("secondStartTaken", "secondStartLeavesTwoOpenUnitsTest"),
    ("sharedBranchTaken", "startOnASharedBranchIsTakenTest"),
    ("uncheckedApplied", "unitThatFailsTheCheckIsAppliedTest"),
    ("changedApplied", "unitWhoseRequirementChangedIsAppliedTest"),
    (
        "brokenApplied",
        "unitWithABrokenFindingOnItsRequirementIsAppliedTest",
    ),
    ("secondFindingKept", "secondSightingAddsAFindingTest"),
];
const RUNS_OF_THE_FINDINGS: [&str; 7] = [
    "unitWithABrokenFindingOnItsRequirementIsNotAppliedTest",
    "unitIsAppliedAfterItSettledItsFindingTest",
    "unitIsAppliedOverABrokenFindingOfAnotherRequirementTest",
    "unitIsAppliedOverAWaitingFindingOfItsRequirementTest",
    "unitSettlesNoFindingOfARequirementItDoesNotTouchTest",
    "secondSightingAddsNoFindingTest",
    "waitingFindingLeavesWhenItIsClosedTest",
];
const RUNS_OF_A_REBASE: [&str; 3] = [
    "changedUnitIsAppliedAfterItsRebaseTest",
    "unitChangedAfterItsRebaseIsNotAppliedTest",
    "rebaseWithNoOpenUnitIsRefusedTest",
];
const RUNS_OF_THE_MODEL_AS_BUILT: [&str; 7] = [
    "wholeUnitIsAppliedTest",
    "secondStartIsRefusedTest",
    "startOnASharedBranchIsRefusedTest",
    "unitThatFailsTheCheckIsNotAppliedTest",
    "unitWithTasksIsNotAppliedTest",
    "unitWhoseRequirementChangedIsNotAppliedTest",
    "unitWithABrokenFindingOnItsRequirementIsNotAppliedTest",
];

fn scratch(label: &str) -> PathBuf {
    let folder =
        std::env::temp_dir().join(format!("spec-units-model-{label}-{}", std::process::id()));
    if folder.exists() {
        fs::remove_dir_all(&folder).unwrap();
    }
    fs::create_dir_all(&folder).unwrap();
    folder
}

fn quint(label: &str, arguments: &[&str]) -> Output {
    let quint = std::env::var("QUINT").unwrap_or_else(|_| "quint".to_string());
    let folder = scratch(label);
    let output = Command::new(&quint)
        .args(arguments)
        .current_dir(&folder)
        .stdin(Stdio::null())
        .output()
        .unwrap_or_else(|error| {
            panic!("quint could not be run as {quint}; name it in QUINT or put it on the PATH: {error}")
        });
    fs::remove_dir_all(&folder).unwrap();
    output
}

fn printed_by(output: &Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    )
}

fn runs_of(label: &str, module: &str) -> Output {
    quint(
        &format!("runs-{label}"),
        &["test", MODEL, "--main", module, "--backend", "typescript"],
    )
}

fn every_state_of(module: &str) -> Output {
    quint(
        &format!("states-{module}"),
        &[
            "verify",
            MODEL,
            "--main",
            module,
            "--invariant",
            "safe",
            "--backend",
            "tlc",
        ],
    )
}

fn assert_the_model_as_built_passes(label: &str, runs: &[&str]) {
    let output = runs_of(label, "asBuilt");
    let printed = printed_by(&output);
    assert!(output.status.success(), "{printed}");
    for run in runs {
        assert!(printed.contains(&format!("ok {run}")), "{run}:\n{printed}");
    }
}

#[test]
fn the_model_as_built_refuses_what_breaks_a_rule_in_its_runs() {
    assert_the_model_as_built_passes("rules", &RUNS_OF_THE_MODEL_AS_BUILT);
}

#[test]
fn the_model_as_built_moves_the_beginning_of_a_unit_in_its_runs_of_a_rebase() {
    assert_the_model_as_built_passes("rebases", &RUNS_OF_A_REBASE);
}

#[test]
fn the_model_as_built_writes_settles_and_closes_findings_in_its_runs() {
    assert_the_model_as_built_passes("findings", &RUNS_OF_THE_FINDINGS);
}

#[test]
fn a_model_with_one_rule_left_out_reaches_a_state_that_breaks_it_in_its_run() {
    for (module, run) in WITH_ONE_RULE_LEFT_OUT {
        let output = runs_of(module, module);
        let printed = printed_by(&output);
        assert!(output.status.success(), "{module}:\n{printed}");
        assert!(
            printed.contains(&format!("ok {run}")),
            "{module}:\n{printed}"
        );
    }
}

#[test]
fn the_search_of_every_state_passes_the_model_as_built_and_fails_each_with_one_rule_left_out() {
    let output = every_state_of("asBuilt");
    let printed = printed_by(&output);
    assert_eq!(output.status.code(), Some(0), "{printed}");
    assert!(printed.contains("No violation found"), "{printed}");
    assert!(printed.contains("0 states left on queue"), "{printed}");
    for (module, _) in WITH_ONE_RULE_LEFT_OUT {
        let output = every_state_of(module);
        let printed = printed_by(&output);
        assert_eq!(output.status.code(), Some(1), "{module}:\n{printed}");
        assert!(
            printed.contains("Invariant q_inv is violated"),
            "{module}:\n{printed}"
        );
    }
}

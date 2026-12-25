#![cfg(test)]

use std::collections::BTreeMap;
use std::fs;

use crate::common::{Ran, Repo, GREETING_AFTER, GREETING_DELTA};

const BASE: &str = "units/open/polite/base";
const SPEC: &str = "specs/greeting/spec.md";
const DELTA: &str = "units/open/polite/specs/greeting/spec.md";
const BY_NAME: &str = "prints the name of the person";
const IN_CAPITALS: &str = "prints the name of the person in capitals";
const NOT_IN_THE_REPOSITORY: &str = "0123456789abcdef0123456789abcdef01234567";
const BYTES_THAT_ARE_NOT_TEXT: [u8; 5] = [0x23, 0x20, 0xff, 0xfe, 0x0a];

fn beside_develop(label: &str) -> Repo {
    let repo = Repo::with_a_unit(label);
    repo.git(&["branch", "develop"]);
    repo.commit("the unit");
    repo
}

fn change_on_develop(repo: &Repo, before: &str, after: &str) -> String {
    repo.git(&["checkout", "--quiet", "develop"]);
    repo.write(SPEC, &repo.read(SPEC).replace(before, after));
    let commit = repo.commit("another branch came in");
    repo.git(&["checkout", "--quiet", "feat/polite"]);
    commit
}

fn merge_develop(repo: &Repo) {
    repo.git(&["merge", "--quiet", "--no-edit", "develop"]);
}

fn after_a_merge_of_develop(label: &str) -> (Repo, String) {
    let repo = beside_develop(label);
    let commit = change_on_develop(&repo, BY_NAME, IN_CAPITALS);
    merge_develop(&repo);
    (repo, commit)
}

fn with_a_second_unit(label: &str) -> Repo {
    let repo = Repo::with_a_unit(label);
    repo.write("units/open/ruder/base", "of the unit ruder\n");
    repo
}

fn files_beside_the_base(repo: &Repo) -> BTreeMap<String, Vec<u8>> {
    let mut files = repo.tree();
    files.remove(BASE);
    files
}

fn assert_taken(ran: &Ran) {
    assert_eq!((ran.code, ran.err.as_str()), (0, ""), "{}", ran.out);
}

fn assert_refused(repo: &Repo, arguments: &[&str], parts: &[&str]) {
    let before = repo.tree();
    let ran = repo.run(arguments);
    assert_eq!(ran.code, 1, "{arguments:?}: {}", ran.out);
    assert_eq!(ran.err.lines().count(), 1, "{}", ran.err);
    for part in parts {
        assert!(ran.err.contains(part), "{part}: {}", ran.err);
    }
    assert_eq!(repo.tree(), before, "{arguments:?}");
}

fn assert_called_wrongly(repo: &Repo, arguments: &[&str]) {
    let before = repo.tree();
    let ran = repo.run(arguments);
    assert_eq!(ran.code, 2, "{arguments:?}: {}", ran.err);
    assert!(
        ran.err
            .contains("spec-units rebase [<name>] --onto <commit> [--json]"),
        "{arguments:?}: {}",
        ran.err
    );
    assert_eq!(repo.tree(), before, "{arguments:?}");
}

#[test]
fn rebase_writes_the_commit_of_the_merged_develop_into_the_base_alone() {
    let (repo, develop) = after_a_merge_of_develop("rebase-merged");
    let began = repo.read(BASE).trim().to_string();
    assert_ne!(began, develop);
    let before = files_beside_the_base(&repo);
    let ran = repo.run(&["rebase", "--onto", "develop"]);
    assert_taken(&ran);
    assert_eq!(repo.read(BASE), format!("{develop}\n"));
    assert_eq!(files_beside_the_base(&repo), before);
    for named in ["polite", &began, &develop] {
        assert!(ran.out.contains(named), "{named}: {}", ran.out);
    }
}

#[test]
fn rebase_writes_the_full_hash_of_a_commit_named_in_another_way() {
    let repo = Repo::with_a_unit("rebase-named");
    let first = repo.git(&["rev-parse", "HEAD"]);
    repo.git(&["commit", "--quiet", "--allow-empty", "--message", "more"]);
    let second = repo.git(&["rev-parse", "HEAD"]);
    let short = repo.git(&["rev-parse", "--short", "HEAD"]);
    repo.git(&["tag", "--annotate", "--message", "a tag", "v1"]);
    assert_ne!(repo.git(&["rev-parse", "v1"]), second);
    for (revision, commit) in [
        (short.as_str(), &second),
        ("v1", &second),
        ("HEAD~1", &first),
        (":/more", &second),
    ] {
        repo.write(BASE, "");
        assert_taken(&repo.run(&["rebase", "--onto", revision]));
        assert_eq!(repo.read(BASE), format!("{commit}\n"), "{revision}");
    }
}

#[test]
fn apply_takes_a_unit_whose_delta_was_written_again_before_its_rebase() {
    let (repo, _) = after_a_merge_of_develop("rebase-applied");
    repo.write(DELTA, &GREETING_DELTA.replace(BY_NAME, IN_CAPITALS));
    assert_eq!(repo.kinds(&["apply"]), ["requirement-changed"]);
    assert_taken(&repo.run(&["rebase", "--onto", "develop"]));
    assert_taken(&repo.run(&["apply"]));
    assert_eq!(
        repo.read(SPEC),
        GREETING_AFTER.replace(BY_NAME, IN_CAPITALS)
    );
}

#[test]
fn apply_refuses_a_requirement_that_changed_again_after_the_rebase() {
    let (repo, develop) = after_a_merge_of_develop("rebase-again");
    assert_taken(&repo.run(&["rebase", "--onto", "develop"]));
    repo.commit("the new base");
    change_on_develop(&repo, IN_CAPITALS, "prints the name of the person twice");
    merge_develop(&repo);
    let before = repo.tree();
    let (code, printed) = repo.json(&["apply"]);
    assert_eq!(code, 1);
    assert_eq!(printed.problems.len(), 1);
    let problem = &printed.problems[0];
    assert_eq!(problem.kind, "requirement-changed");
    assert_eq!(
        problem.requirement.as_deref(),
        Some("The tool greets by name")
    );
    assert_eq!(problem.spec.as_deref(), Some("greeting"));
    assert!(problem.message.contains(&develop), "{}", problem.message);
    assert_eq!(repo.tree(), before);
}

#[test]
fn rebase_names_a_commit_before_that_the_repository_does_not_hold() {
    let repo = Repo::with_a_unit("rebase-lost");
    let head = repo.git(&["rev-parse", "HEAD"]);
    repo.write(BASE, &format!("{NOT_IN_THE_REPOSITORY}\n"));
    let ran = repo.run(&["rebase", "--onto", "HEAD"]);
    assert_taken(&ran);
    assert_eq!(repo.read(BASE), format!("{head}\n"));
    assert!(ran.out.contains(NOT_IN_THE_REPOSITORY), "{}", ran.out);
}

#[test]
fn rebase_says_that_a_unit_held_no_commit_before() {
    let repo = Repo::with_a_unit("rebase-none");
    let head = repo.git(&["rev-parse", "HEAD"]);
    repo.remove(BASE);
    let without_the_file = repo.run(&["rebase", "--onto", "HEAD"]);
    assert_taken(&without_the_file);
    assert_eq!(repo.read(BASE), format!("{head}\n"));
    repo.write(
        BASE,
        &format!("<<<<<<< HEAD\n{head}\n=======\n>>>>>>> develop\n"),
    );
    let with_a_conflict = repo.run(&["rebase", "--onto", "HEAD"]);
    assert_taken(&with_a_conflict);
    assert_eq!(repo.read(BASE), format!("{head}\n"));
    for ran in [without_the_file, with_a_conflict] {
        assert!(ran.out.contains("held no commit before"), "{}", ran.out);
    }
}

#[test]
fn rebase_refuses_a_revision_that_names_no_commit() {
    let repo = Repo::with_a_unit("rebase-unknown");
    for revision in [
        "nowhere",
        "HEAD:specs/greeting/spec.md",
        "^HEAD",
        NOT_IN_THE_REPOSITORY,
    ] {
        assert_refused(
            &repo,
            &["rebase", "--onto", revision],
            &[
                "units/open/polite/base: ",
                &format!("the revision {revision} names no commit"),
            ],
        );
    }
}

#[test]
fn rebase_refuses_a_commit_that_the_branch_did_not_take_in() {
    let repo = beside_develop("rebase-not-merged");
    let develop = change_on_develop(&repo, BY_NAME, IN_CAPITALS);
    assert_refused(
        &repo,
        &["rebase", "--onto", "develop"],
        &[&format!("the commit {develop} is not reachable from HEAD")],
    );
}

#[test]
fn rebase_refuses_a_commit_that_holds_the_unit() {
    let repo = Repo::with_a_unit("rebase-holds");
    repo.commit("the unit");
    repo.git(&["commit", "--quiet", "--allow-empty", "--message", "more"]);
    for revision in ["HEAD", "HEAD~1"] {
        assert_refused(
            &repo,
            &["rebase", "--onto", revision],
            &["holds the folder units/open/polite"],
        );
    }
}

#[test]
fn rebase_looks_for_the_unit_below_the_folder_that_it_runs_in() {
    let whole = Repo::bare("rebase-below");
    whole.git(&["init", "--quiet", "--initial-branch", "feat/polite"]);
    let part = Repo {
        root: whole.root.join("part"),
    };
    part.write("units/open/polite/proposal.md", "# Polite\n");
    let commit = part.commit("the unit");
    assert_refused(
        &part,
        &["rebase", "--onto", "HEAD"],
        &[&format!(
            "the commit {commit} holds the folder units/open/polite"
        )],
    );
}

#[test]
fn rebase_reports_both_faults_of_a_commit_that_was_written_again() {
    let repo = Repo::with_a_unit("rebase-both");
    let commit = repo.commit("the unit");
    repo.git(&["commit", "--quiet", "--amend", "--message", "written again"]);
    assert_eq!(
        repo.kinds(&["rebase", "--onto", &commit]),
        ["commit-not-on-the-branch", "commit-holds-the-unit"]
    );
}

#[test]
fn each_refusal_of_a_commit_has_its_kind_in_json_and_no_unit() {
    let repo = beside_develop("rebase-kinds");
    change_on_develop(&repo, BY_NAME, IN_CAPITALS);
    for (revision, kind) in [
        ("nowhere", "commit-unknown"),
        ("develop", "commit-not-on-the-branch"),
        ("HEAD", "commit-holds-the-unit"),
    ] {
        let arguments = ["rebase", "--onto", revision];
        let (code, printed) = repo.json(&arguments);
        assert_eq!((code, printed.ok), (1, false), "{revision}");
        assert_eq!(repo.kinds(&arguments), [kind]);
        let (_, line) = repo.line_of_json(&arguments);
        assert!(line.contains("\"unit\":null,\"problems\":["), "{line}");
    }
}

#[test]
fn rebase_takes_a_commit_of_the_work_branch_from_before_the_unit_was_committed() {
    let repo = Repo::with_a_unit("rebase-early");
    repo.git(&["commit", "--quiet", "--allow-empty", "--message", "own"]);
    let own = repo.git(&["rev-parse", "HEAD"]);
    repo.commit("the unit");
    assert_taken(&repo.run(&["rebase", "--onto", &own]));
    assert_eq!(repo.read(BASE), format!("{own}\n"));
}

#[test]
fn rebase_takes_the_unit_that_is_named_among_several() {
    let repo = with_a_second_unit("rebase-second");
    repo.git(&["commit", "--quiet", "--allow-empty", "--message", "more"]);
    let head = repo.git(&["rev-parse", "HEAD"]);
    assert_taken(&repo.run(&["rebase", "polite", "--onto", "HEAD"]));
    assert_eq!(repo.read(BASE), format!("{head}\n"));
    assert_eq!(repo.read("units/open/ruder/base"), "of the unit ruder\n");
}

#[test]
fn rebase_names_the_units_when_several_are_open_and_none_is_named() {
    let repo = with_a_second_unit("rebase-several");
    assert_refused(
        &repo,
        &["rebase", "--onto", "HEAD"],
        &["polite, ruder", "name one of them after the command"],
    );
    assert_eq!(
        repo.kinds(&["rebase", "--onto", "HEAD"]),
        ["several-open-units"]
    );
}

#[test]
fn rebase_refuses_when_no_unit_is_open() {
    let repo = Repo::on_branch("rebase-empty", "feat/polite");
    assert_refused(
        &repo,
        &["rebase", "--onto", "HEAD"],
        &["no unit is open here"],
    );
    assert_eq!(repo.kinds(&["rebase", "--onto", "HEAD"]), ["no-open-unit"]);
}

#[test]
fn rebase_refuses_the_name_of_no_open_unit() {
    let repo = Repo::with_a_unit("rebase-other");
    assert_refused(
        &repo,
        &["rebase", "ruder", "--onto", "HEAD"],
        &["no open unit has the name ruder"],
    );
    assert_eq!(
        repo.kinds(&["rebase", "ruder", "--onto", "HEAD"]),
        ["no-such-unit"]
    );
}

#[test]
fn rebase_says_nothing_of_a_delta_that_was_left_on_the_old_text() {
    let (repo, develop) = after_a_merge_of_develop("rebase-old-delta");
    let began = repo.read(BASE).trim().to_string();
    let ran = repo.run(&["rebase", "--onto", "develop"]);
    assert_taken(&ran);
    assert_eq!(repo.read(BASE), format!("{develop}\n"));
    assert_eq!(
        ran.out,
        format!(
            "the unit polite began at the commit {began} and now begins at the commit {develop}\n"
        )
    );
}

#[test]
fn rebase_takes_a_unit_that_check_fails() {
    let repo = Repo::with_a_unit("rebase-unchecked");
    let head = repo.git(&["rev-parse", "HEAD"]);
    repo.write(BASE, "");
    repo.remove("units/open/polite/design.md");
    repo.write_bytes(DELTA, &BYTES_THAT_ARE_NOT_TEXT);
    repo.write_bytes(SPEC, &BYTES_THAT_ARE_NOT_TEXT);
    assert_eq!(repo.run(&["check"]).code, 1);
    assert_taken(&repo.run(&["rebase", "--onto", "HEAD"]));
    assert_eq!(repo.read(BASE), format!("{head}\n"));
}

#[test]
fn rebase_leaves_what_stands_in_the_place_of_a_base_that_cannot_be_written() {
    let repo = Repo::with_a_unit("rebase-unwritable");
    repo.remove(BASE);
    fs::create_dir(repo.root.join(BASE)).unwrap();
    assert_refused(
        &repo,
        &["rebase", "--onto", "HEAD"],
        &["units/open/polite/base: ", "no file was changed"],
    );
    assert_eq!(repo.kinds(&["rebase", "--onto", "HEAD"]), ["unwritable"]);
}

#[test]
fn rebase_takes_one_commit_and_one_name_at_most() {
    let repo = Repo::with_a_unit("rebase-usage");
    repo.git(&["commit", "--quiet", "--allow-empty", "--message", "more"]);
    for arguments in [
        vec!["rebase"],
        vec!["rebase", "--onto"],
        vec!["rebase", "--onto", "--json"],
        vec!["rebase", "--onto", "-x"],
        vec!["rebase", "--onto", "HEAD", "--onto", "HEAD~1"],
        vec!["rebase", "one", "two", "--onto", "HEAD"],
        vec!["rebase", "--onto", "HEAD", "--date", "2026-12-25"],
    ] {
        assert_called_wrongly(&repo, &arguments);
    }
}

#[test]
fn no_other_command_takes_the_commit_of_a_rebase() {
    let repo = Repo::with_a_unit("rebase-option");
    for arguments in [
        vec!["start", "add-a-thing", "--onto", "HEAD"],
        vec!["check", "--onto", "HEAD"],
        vec!["apply", "--onto", "HEAD"],
    ] {
        assert_called_wrongly(&repo, &arguments);
    }
}

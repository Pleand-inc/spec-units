#![cfg(test)]

use std::io;
use std::path::Path;

use spec_units::apply::{change_of, Applied, Disk, RealDisk};
use spec_units::check::Problem;

use crate::common::{Repo, DESIGN, FAREWELL_AFTER, FAREWELL_DELTA, GREETING, GREETING_AFTER};

#[test]
fn apply_writes_the_deltas_and_files_the_unit_under_the_day() {
    let repo = Repo::with_a_unit("apply-good");
    let proposal = repo.read("units/open/polite/proposal.md");
    let ran = repo.run(&["apply", "--date", "2026-12-11"]);
    assert_eq!(ran.code, 0, "{}", ran.err);
    assert_eq!(repo.read("specs/greeting/spec.md"), GREETING_AFTER);
    assert_eq!(repo.read("specs/farewell/spec.md"), FAREWELL_AFTER);
    assert!(!repo.holds("units/open/polite"));
    assert_eq!(
        repo.read("units/filed/2026-12-11-polite/proposal.md"),
        proposal
    );
    assert!(repo.holds("units/filed/2026-12-11-polite/design.md"));
    assert!(repo.holds("units/filed/2026-12-11-polite/specs/greeting/spec.md"));
    assert!(!repo.holds("units/filed/2026-12-11-polite/base"));
    assert!(
        ran.out
            .contains("filed the unit polite in units/filed/2026-12-11-polite"),
        "{}",
        ran.out
    );
    assert!(
        ran.out
            .contains("wrote specs/greeting/spec.md: 1 added, 1 modified, 1 removed, 1 renamed"),
        "{}",
        ran.out
    );
    assert!(
        ran.out
            .contains("made specs/farewell/spec.md: 1 added, 0 modified, 0 removed, 0 renamed"),
        "{}",
        ran.out
    );
    assert_eq!(repo.run(&["check"]).code, 0);
}

#[test]
fn apply_files_the_unit_under_the_day_of_the_day() {
    let repo = Repo::with_a_unit("apply-today");
    let (code, printed) = repo.json(&["apply", "polite"]);
    assert_eq!(code, 0);
    let filed = printed.filed.as_deref().unwrap();
    let day = filed
        .strip_prefix("units/filed/")
        .and_then(|rest| rest.strip_suffix("-polite"))
        .unwrap();
    assert!(spec_units::day::is_a_day(day), "{day}");
    assert!(repo.holds(filed));
}

#[test]
fn apply_refuses_a_unit_that_check_fails_and_prints_what_check_printed() {
    let repo = Repo::with_a_unit("apply-unchecked");
    repo.remove("units/open/polite/design.md");
    repo.write("units/open/polite/tasks.md", "- [ ] a step\n");
    let before = repo.tree();
    let checked = repo.run(&["check"]);
    let applied = repo.run(&["apply"]);
    assert_eq!(checked.code, 1);
    assert_eq!(applied.code, 1);
    assert_ne!(checked.err, "");
    assert_eq!(applied.err, checked.err);
    assert_eq!(repo.tree(), before);
    let (_, of_check) = repo.json(&["check"]);
    let (_, of_apply) = repo.json(&["apply"]);
    assert_eq!(of_apply.problems, of_check.problems);
}

#[test]
fn apply_refuses_when_a_requirement_it_touches_changed_after_the_unit_began() {
    for (touched, kept) in [
        ("The tool greets by name", "prints the name of the person."),
        ("The tool greets a crowd", "prints one line for a crowd."),
        (
            "The tool greets in the morning",
            "prints a word for the morning before noon.",
        ),
    ] {
        let repo = Repo::with_a_unit("apply-changed");
        repo.commit("the unit");
        repo.write(
            "specs/greeting/spec.md",
            &GREETING.replace(kept, "does something else since."),
        );
        repo.commit("another branch came in");
        let before = repo.tree();
        let (code, printed) = repo.json(&["apply", "--date", "2026-12-11"]);
        assert_eq!(code, 1, "{touched}");
        let problems = printed.problems;
        assert_eq!(problems.len(), 1, "{touched}");
        assert_eq!(problems[0].kind, "requirement-changed");
        assert_eq!(problems[0].requirement.as_deref(), Some(touched));
        assert_eq!(problems[0].spec.as_deref(), Some("greeting"));
        assert_eq!(repo.tree(), before);
    }
}

const THE_WAY_ON: &str = "write the delta again on the text of the main spec, then run `spec-units rebase polite --onto <commit>` with a commit of the base branch that holds that text";
const TWO_MODIFIED: &str = "## MODIFIED Requirements

### Requirement: The tool greets by name

The tool prints the name in capitals.

#### Scenario: A name is given

- **WHEN** a person gives the name Ada
- **THEN** the tool prints HELLO, ADA

### Requirement: The tool greets a crowd

The tool prints two lines for a crowd.

#### Scenario: Three names are given

- **WHEN** three names are given
- **THEN** the tool prints two lines
";
const ONE_REMOVED_AND_ONE_RENAMED: &str = "## REMOVED Requirements

### Requirement: The tool greets a crowd

## RENAMED Requirements

- FROM: `### Requirement: The tool greets in the morning`
- TO: `### Requirement: The tool greets before noon`
";

fn with_every_requirement_changed_after_the_start(label: &str, delta: &str) -> Repo {
    let repo = Repo::with_a_unit(label);
    repo.write("units/open/polite/specs/greeting/spec.md", delta);
    repo.write(
        "specs/greeting/spec.md",
        &GREETING.replace("The tool prints", "The tool now prints"),
    );
    repo.commit("another branch came in");
    repo
}

fn assert_a_line_with_the_way_on_for_each(repo: &Repo, requirements: [&str; 2]) {
    let ran = repo.run(&["apply"]);
    assert_eq!(ran.code, 1);
    let lines: Vec<&str> = ran.err.lines().collect();
    assert_eq!(lines.len(), requirements.len(), "{}", ran.err);
    for (line, requirement) in lines.iter().zip(requirements) {
        assert!(line.contains(&format!("\"{requirement}\"")), "{line}");
        assert!(line.ends_with(THE_WAY_ON), "{line}");
    }
}

#[test]
fn apply_names_the_way_on_for_each_modified_requirement_that_changed() {
    let repo = with_every_requirement_changed_after_the_start("apply-way-two", TWO_MODIFIED);
    assert_a_line_with_the_way_on_for_each(
        &repo,
        ["The tool greets by name", "The tool greets a crowd"],
    );
}

#[test]
fn apply_names_the_way_on_for_a_removed_and_a_renamed_requirement_that_changed() {
    let repo = with_every_requirement_changed_after_the_start(
        "apply-way-gone",
        ONE_REMOVED_AND_ONE_RENAMED,
    );
    assert_a_line_with_the_way_on_for_each(
        &repo,
        ["The tool greets in the morning", "The tool greets a crowd"],
    );
}

#[test]
fn apply_names_the_way_on_in_the_message_of_each_problem_in_json() {
    let repo = with_every_requirement_changed_after_the_start("apply-way-json", TWO_MODIFIED);
    let (code, printed) = repo.json(&["apply"]);
    assert_eq!(code, 1);
    assert_eq!(printed.problems.len(), 2);
    for problem in &printed.problems {
        assert_eq!(problem.kind, "requirement-changed");
        assert!(problem.message.ends_with(THE_WAY_ON), "{}", problem.message);
    }
}

#[test]
fn apply_names_no_way_on_for_a_beginning_that_the_repository_does_not_hold() {
    let repo = Repo::with_a_unit("apply-way-none");
    repo.write(
        "units/open/polite/base",
        "0123456789abcdef0123456789abcdef01234567\n",
    );
    let (_, printed) = repo.json(&["apply"]);
    assert_eq!(printed.problems.len(), 1);
    assert_eq!(
        printed.problems[0].message,
        "the commit 0123456789abcdef0123456789abcdef01234567 that the unit began at is not in this repository"
    );
}

#[test]
fn apply_goes_on_when_a_requirement_it_does_not_touch_changed() {
    let repo = Repo::on_branch("apply-untouched", "feat/polite");
    assert_eq!(repo.run(&["start", "polite"]).code, 0);
    repo.write("units/open/polite/proposal.md", "# Polite\n");
    repo.write("units/open/polite/design.md", DESIGN);
    repo.write(
        "units/open/polite/specs/greeting/spec.md",
        "## REMOVED Requirements\n\n### Requirement: The tool greets a crowd\n",
    );
    repo.commit("the unit");
    repo.write(
        "specs/greeting/spec.md",
        &GREETING.replace(
            "prints the name of the person.",
            "prints the name of the person twice.",
        ),
    );
    repo.commit("another branch came in");
    let ran = repo.run(&["apply", "--date", "2026-12-11"]);
    assert_eq!(ran.code, 0, "{}", ran.err);
    let spec = repo.read("specs/greeting/spec.md");
    assert!(spec.contains("prints the name of the person twice."));
    assert!(!spec.contains("The tool greets a crowd"));
}

const TOUCHED: [(&str, &str); 3] = [
    (
        "The tool greets in the morning",
        "the-tool-greets-in-the-morning",
    ),
    ("The tool greets a crowd", "the-tool-greets-a-crowd"),
    ("The tool greets by name", "the-tool-greets-by-name"),
];

fn finding(requirement: &str, kinds: &[&str]) -> String {
    let sightings: Vec<String> = kinds
        .iter()
        .map(|kind| format!("- {kind} 2026-12-30: x\n"))
        .collect();
    format!("# {requirement}\n\n{}", sightings.concat())
}

#[test]
fn apply_refuses_a_unit_for_each_requirement_that_it_leaves_broken() {
    let repo = Repo::with_a_unit("apply-broken");
    for (requirement, place) in TOUCHED {
        repo.write(
            &format!("findings/greeting/{place}.md"),
            &finding(requirement, &["waiting", "broken"]),
        );
    }
    let before = repo.tree();
    let (code, printed) = repo.json(&["apply", "--date", "2026-12-11"]);
    assert_eq!(code, 1);
    assert_eq!(printed.problems.len(), 3);
    for (problem, (requirement, place)) in printed.problems.iter().zip(TOUCHED) {
        assert_eq!(problem.kind, "requirement-broken");
        assert_eq!(problem.path, format!("findings/greeting/{place}.md"));
        assert_eq!(problem.line, Some(4));
        assert_eq!(problem.unit.as_deref(), Some("polite"));
        assert_eq!(problem.spec.as_deref(), Some("greeting"));
        assert_eq!(problem.requirement.as_deref(), Some(requirement));
        for part in [
            "mend the fault",
            "take each sighting of the kind `broken` out of the finding",
            "remove the file when no other sighting is in it",
        ] {
            assert!(
                problem.message.contains(part),
                "{part}: {}",
                problem.message
            );
        }
    }
    assert_eq!(repo.tree(), before);
}

#[test]
fn apply_files_a_unit_that_settled_the_finding_of_its_requirement() {
    let (requirement, place) = TOUCHED[2];
    let repo = Repo::with_a_unit_after_the_findings(
        "apply-settled",
        &[(
            &format!("greeting/{place}"),
            &finding(requirement, &["broken"]),
        )],
    );
    assert_eq!(repo.kinds(&["apply"]), ["requirement-broken"]);
    repo.remove(&format!("findings/greeting/{place}.md"));
    assert_eq!(repo.run(&["apply", "--date", "2026-12-11"]).code, 0);
    assert!(repo.holds("units/filed/2026-12-11-polite"));
}

#[test]
fn apply_refuses_a_unit_until_the_last_broken_sighting_is_out() {
    let (requirement, place) = TOUCHED[2];
    let repo = Repo::with_a_unit("apply-one-of-two");
    let path = format!("findings/greeting/{place}.md");
    repo.write(&path, &finding(requirement, &["broken", "broken"]));
    assert_eq!(repo.kinds(&["apply"]), ["requirement-broken"]);
    repo.write(&path, &finding(requirement, &["broken"]));
    let (code, printed) = repo.json(&["apply"]);
    assert_eq!(code, 1);
    assert_eq!(printed.problems[0].kind, "requirement-broken");
}

#[test]
fn apply_leaves_a_broken_finding_of_a_requirement_that_no_delta_names() {
    let repo = Repo::with_a_unit("apply-broken-other");
    repo.write(
        "specs/greeting/spec.md",
        &format!(
            "{GREETING}\n### Requirement: The tool rests\n\nIt rests.\n\n#### Scenario: It is late\n\n- **THEN** it rests\n"
        ),
    );
    repo.write(
        "specs/manners/spec.md",
        &GREETING.replace("# greeting", "# manners"),
    );
    let findings = [
        (
            "findings/greeting/the-tool-rests.md",
            finding("The tool rests", &["broken"]),
        ),
        (
            "findings/manners/the-tool-greets-by-name.md",
            finding("The tool greets by name", &["broken"]),
        ),
    ];
    for (path, text) in &findings {
        repo.write(path, text);
    }
    let ran = repo.run(&["apply", "--date", "2026-12-11"]);
    assert_eq!(ran.code, 0, "{}", ran.err);
    for (path, text) in &findings {
        assert_eq!(&repo.read(path), text);
    }
}

#[test]
fn apply_leaves_the_waiting_findings_of_the_requirements_of_the_unit_as_they_were() {
    let repo = Repo::with_a_unit("apply-waiting");
    let added = ("The tool greets at night", "the-tool-greets-at-night");
    for (requirement, place) in TOUCHED.into_iter().chain([added]) {
        repo.write(
            &format!("findings/greeting/{place}.md"),
            &finding(requirement, &["waiting"]),
        );
    }
    let findings = |repo: &Repo| {
        let mut tree = repo.tree();
        tree.retain(|path, _| path.starts_with("findings/"));
        tree
    };
    let before = findings(&repo);
    let ran = repo.run(&["apply", "--date", "2026-12-11"]);
    assert_eq!(ran.code, 0, "{}", ran.err);
    assert_eq!(findings(&repo), before);
}

#[test]
fn apply_prints_what_check_prints_of_a_finding_that_no_delta_names() {
    let repo = Repo::with_a_unit("apply-finding-unread");
    repo.write(
        "findings/other/a.md",
        "# A\n\n- waiting 2026-12-30: x\n<<<<<<< HEAD\n",
    );
    let before = repo.tree();
    let checked = repo.run(&["check"]);
    let applied = repo.run(&["apply"]);
    assert_eq!((checked.code, applied.code), (1, 1));
    assert!(
        checked.err.starts_with("findings/other/a.md:4: "),
        "{}",
        checked.err
    );
    assert_eq!(applied.err, checked.err);
    assert_eq!(repo.tree(), before);
}

#[test]
fn apply_names_a_requirement_that_changed_and_is_broken_for_both() {
    let (requirement, place) = TOUCHED[2];
    let repo = Repo::with_a_unit("apply-broken-changed");
    repo.write(
        "specs/greeting/spec.md",
        &GREETING.replace("the name of the person.", "something else since."),
    );
    repo.write(
        &format!("findings/greeting/{place}.md"),
        &finding(requirement, &["broken"]),
    );
    assert_eq!(
        repo.kinds(&["apply"]),
        ["requirement-changed", "requirement-broken"]
    );
}

#[test]
fn apply_refuses_a_unit_whose_beginning_it_cannot_find() {
    let repo = Repo::with_a_unit("apply-base");
    repo.write(
        "units/open/polite/base",
        "0123456789abcdef0123456789abcdef01234567\n",
    );
    let before = repo.tree();
    assert_eq!(repo.kinds(&["apply"]), ["base-unknown"]);
    assert_eq!(repo.tree(), before);
}

#[test]
fn apply_refuses_when_the_filed_folder_exists() {
    let repo = Repo::with_a_unit("apply-filed");
    repo.write("units/filed/2026-12-11-polite/proposal.md", "# Older\n");
    let before = repo.tree();
    assert_eq!(
        repo.kinds(&["apply", "--date", "2026-12-11"]),
        ["filed-exists"]
    );
    assert_eq!(repo.tree(), before);
}

#[test]
fn apply_refuses_when_no_unit_is_open_or_the_name_is_of_none() {
    let repo = Repo::on_branch("apply-none", "feat/polite");
    assert_eq!(repo.kinds(&["apply"]), ["no-open-unit"]);
    let repo = Repo::with_a_unit("apply-other");
    let before = repo.tree();
    assert_eq!(repo.kinds(&["apply", "ruder"]), ["no-such-unit"]);
    assert_eq!(repo.tree(), before);
    assert_eq!(repo.run(&["apply", "--date", "tomorrow"]).code, 2);
    assert_eq!(repo.run(&["apply", "one", "two"]).code, 2);
    assert_eq!(repo.tree(), before);
}

struct FailingDisk {
    left: usize,
    after_the_act: bool,
    acts: usize,
}

impl FailingDisk {
    fn step(&mut self, act: impl FnOnce() -> io::Result<()>) -> io::Result<()> {
        self.acts += 1;
        if self.left == 0 {
            if self.after_the_act {
                act()?;
            }
            self.left = usize::MAX;
            return Err(io::Error::other("the disk failed"));
        }
        self.left -= 1;
        act()
    }
}

impl Disk for FailingDisk {
    fn write(&mut self, path: &Path, text: &str) -> io::Result<()> {
        self.step(|| RealDisk.write(path, text))
    }

    fn remove(&mut self, path: &Path) -> io::Result<()> {
        self.step(|| RealDisk.remove(path))
    }

    fn rename(&mut self, from: &Path, to: &Path) -> io::Result<()> {
        self.step(|| RealDisk.rename(from, to))
    }
}

fn apply(repo: &Repo, disk: &mut FailingDisk) -> Result<Applied, Vec<Problem>> {
    change_of(&repo.root, None, "2026-12-11")?.written(disk)
}

#[test]
fn apply_changes_no_file_when_it_fails_in_the_middle() {
    let mut whole = FailingDisk {
        left: usize::MAX,
        after_the_act: false,
        acts: 0,
    };
    let repo = Repo::with_a_unit("apply-whole");
    assert!(apply(&repo, &mut whole).is_ok());
    let acts = whole.acts;
    assert_eq!(acts, 4);

    for after_the_act in [false, true] {
        for failing in 0..acts {
            let repo = Repo::with_a_unit("apply-half");
            let before = repo.tree();
            let mut disk = FailingDisk {
                left: failing,
                after_the_act,
                acts: 0,
            };
            let outcome = apply(&repo, &mut disk);
            let problems = outcome.err().unwrap();
            assert_eq!(problems.len(), 1);
            assert_eq!(problems[0].kind, "unwritable", "{}", problems[0].message);
            assert_eq!(
                repo.tree(),
                before,
                "act {failing}, after the act: {after_the_act}"
            );
            assert_eq!(repo.run(&["apply", "--date", "2026-12-11"]).code, 0);
            assert_eq!(repo.read("specs/greeting/spec.md"), GREETING_AFTER);
        }
    }
}

fn with_no_spec(label: &str) -> Repo {
    let repo = Repo::bare(label);
    repo.git(&["init", "--quiet", "--initial-branch", "feat/leave"]);
    repo.write("README.md", "# A tool\n");
    repo.commit("the beginning");
    assert_eq!(repo.run(&["start", "leave"]).code, 0);
    repo.write("units/open/leave/proposal.md", "# Leave\n");
    repo.write("units/open/leave/design.md", DESIGN);
    repo.write("units/open/leave/specs/farewell/spec.md", FAREWELL_DELTA);
    repo
}

#[test]
fn apply_removes_the_folders_it_made_when_it_fails() {
    let repo = with_no_spec("apply-first");
    assert_eq!(repo.run(&["apply", "--date", "2026-12-11"]).code, 0);
    assert_eq!(repo.read("specs/farewell/spec.md"), FAREWELL_AFTER);

    for after_the_act in [false, true] {
        for failing in 0..3 {
            let repo = with_no_spec("apply-first-half");
            let before = repo.tree();
            let mut disk = FailingDisk {
                left: failing,
                after_the_act,
                acts: 0,
            };
            let problems = apply(&repo, &mut disk).err().unwrap();
            assert_eq!(problems[0].kind, "unwritable", "{}", problems[0].message);
            assert_eq!(
                repo.tree(),
                before,
                "act {failing}, after the act: {after_the_act}"
            );
        }
    }
}

#[test]
fn a_write_that_cannot_take_the_place_of_a_folder_leaves_no_new_file() {
    let repo = Repo::bare("apply-write-on-a-folder");
    repo.write("taken/kept.md", "kept\n");
    let before = repo.tree();
    let written = RealDisk.write(&repo.root.join("taken"), "new\n");
    assert!(written.is_err(), "{written:?}");
    assert_eq!(repo.tree(), before);
}

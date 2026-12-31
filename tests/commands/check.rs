#![cfg(test)]

use crate::common::{ProblemPrinted, Repo, DESIGN, GREETING};

const NOT_TEXT: [u8; 5] = [0x23, 0x20, 0xff, 0xfe, 0x0a];
const CROWD_REMOVED: &str = "## REMOVED Requirements

### Requirement: The tool greets a crowd
";
const BY_NAME_REMOVED: &str = "## REMOVED Requirements

### Requirement: The tool greets by name
";
const BY_NAME: &str = "greeting/the-tool-greets-by-name";
const PLACE_OF_BY_NAME: &str = "findings/greeting/the-tool-greets-by-name.md";
const BY_NAME_BROKEN: &str = "# The tool greets by name\n\n- broken 2026-12-30: x\n";
const BY_NAME_WAITING: &str = "# The tool greets by name\n\n- waiting 2026-12-30: x\n";

fn last_line_of_check(repo: &Repo) -> (i32, String) {
    let ran = repo.run(&["check"]);
    let last = ran.out.lines().last().unwrap_or_default().to_string();
    (ran.code, last)
}

fn problems_of_check(repo: &Repo) -> Vec<ProblemPrinted> {
    let (code, printed) = repo.json(&["check"]);
    assert_eq!(code, i32::from(!printed.problems.is_empty()));
    printed.problems
}

#[test]
fn check_passes_a_unit_that_holds_its_files() {
    let repo = Repo::with_a_unit("check-good");
    let ran = repo.run(&["check"]);
    assert_eq!(ran.code, 0, "{}", ran.err);
    assert_eq!(ran.err, "");
    assert!(
        ran.out.contains("the unit polite holds its files"),
        "{}",
        ran.out
    );
    assert!(
        ran.out.ends_with(
            "read 1 spec and 1 open unit, with 0 requirements broken and 0 waiting: no problem\n"
        ),
        "{}",
        ran.out
    );
}

#[test]
fn check_passes_a_repository_with_no_unit() {
    let repo = Repo::on_branch("check-none", "feat/polite");
    assert_eq!(repo.run(&["check"]).code, 0);
    let empty = Repo::bare("check-empty");
    assert_eq!(empty.run(&["check"]).code, 0);
}

#[test]
fn check_fails_a_unit_that_lacks_a_file() {
    let repo = Repo::on_branch("check-lacks", "feat/polite");
    assert_eq!(repo.run(&["start", "polite"]).code, 0);
    let ran = repo.run(&["check"]);
    assert_eq!(ran.code, 1);
    assert!(
        ran.out
            .contains("the unit polite lacks a proposal, a design and a spec delta"),
        "{}",
        ran.out
    );
    assert_eq!(
        repo.kinds(&["check"]),
        ["lacks-proposal", "lacks-design", "lacks-delta"]
    );

    let repo = Repo::with_a_unit("check-lacks-one");
    repo.remove("units/open/polite/design.md");
    assert_eq!(repo.kinds(&["check"]), ["lacks-design"]);
    repo.write("units/open/polite/design.md", DESIGN);
    repo.remove("units/open/polite/proposal.md");
    assert_eq!(repo.kinds(&["check"]), ["lacks-proposal"]);
    repo.write("units/open/polite/proposal.md", "# Polite\n");
    repo.remove("units/open/polite/base");
    assert_eq!(repo.kinds(&["check"]), ["lacks-base"]);
}

#[test]
fn check_fails_a_unit_that_holds_steps_to_tick() {
    let repo = Repo::with_a_unit("check-tasks");
    repo.write("units/open/polite/tasks.md", "# Tasks\n");
    let ran = repo.run(&["check"]);
    assert_eq!(ran.code, 1);
    assert!(
        ran.err.contains("units/open/polite/tasks.md"),
        "{}",
        ran.err
    );
    repo.remove("units/open/polite/tasks.md");

    repo.write(
        "units/open/polite/design.md",
        &DESIGN.replace(
            "One more scenario.",
            "- [ ] write the scenario\n- [x] read the spec",
        ),
    );
    let (code, printed) = repo.json(&["check"]);
    assert_eq!(code, 1);
    let problem = &printed.problems[0];
    assert_eq!(problem.kind, "holds-tasks");
    assert_eq!(problem.path, "units/open/polite/design.md");
    assert_eq!(problem.line, Some(3));
    assert_eq!(printed.problems.len(), 1);

    repo.write("units/open/polite/design.md", DESIGN);
    repo.write("units/open/polite/notes/later.md", "1. [X] done\n");
    assert_eq!(repo.kinds(&["check"]), ["holds-tasks"]);
}

#[test]
fn check_fails_a_design_that_holds_no_section_of_a_review() {
    let repo = Repo::with_a_unit("check-no-review");
    repo.write(
        "units/open/polite/design.md",
        "# Design\n\nOne more scenario.\n",
    );
    let (code, printed) = repo.json(&["check"]);
    assert_eq!(code, 1);
    assert_eq!(printed.problems.len(), 1);
    let problem = &printed.problems[0];
    assert_eq!(problem.kind, "lacks-review");
    assert_eq!(problem.path, "units/open/polite/design.md");
    assert_eq!(problem.unit.as_deref(), Some("polite"));
    let ran = repo.run(&["check"]);
    assert_eq!(ran.code, 1);
    assert_eq!(ran.err.lines().count(), 1, "{}", ran.err);
    for part in [
        "units/open/polite/design.md",
        "`## Scenario review`",
        "`Ended: <YYYY-MM-DDTHH:MM:SSZ>`",
    ] {
        assert!(ran.err.contains(part), "{part}: {}", ran.err);
    }
}

#[test]
fn check_fails_a_review_that_does_not_say_when_it_ended() {
    let repo = Repo::with_a_unit("check-no-end");
    repo.write("units/open/polite/design.md", "# Design\n");
    let without_the_section = repo.json(&["check"]).1.problems;
    for line in [
        "",
        "Ended:",
        "Ended: not read",
        "Ended: 2026-12-17",
        "Ended: <time>",
        "Ended: 2026-12-17T09:09:41+09:00",
        "Ended: 2026-12-17T09:09:41Z, or so",
    ] {
        repo.write(
            "units/open/polite/design.md",
            &DESIGN.replace("Ended: 2026-12-17T09:09:41Z", line),
        );
        let (code, printed) = repo.json(&["check"]);
        assert_eq!(code, 1, "{line}");
        assert_eq!(printed.problems, without_the_section, "{line}");
    }
}

#[test]
fn check_reads_the_time_of_a_review_in_its_section_alone() {
    let repo = Repo::with_a_unit("check-section");
    let with_the_line_after = |before: &str| DESIGN.replace("Ended:", &format!("{before}Ended:"));
    for (before, kinds) in [
        ("## Risks\n\n", vec!["lacks-review"]),
        ("# Notes\n\n", vec!["lacks-review"]),
        ("### The second search\n\n", vec![]),
        ("```\n## Risks\n```\n\n", vec![]),
    ] {
        repo.write("units/open/polite/design.md", &with_the_line_after(before));
        assert_eq!(repo.kinds(&["check"]), kinds, "{before}");
    }
}

#[test]
fn check_takes_no_review_from_a_fenced_block() {
    let repo = Repo::with_a_unit("check-fence");
    for (shown, fenced) in [
        ("## Scenario review", "```\n## Scenario review\n```"),
        (
            "Ended: 2026-12-17T09:09:41Z",
            "```\nEnded: 2026-12-17T09:09:41Z\n```",
        ),
    ] {
        repo.write(
            "units/open/polite/design.md",
            &DESIGN.replace(shown, fenced),
        );
        assert_eq!(repo.run(&["check"]).code, 1, "{shown}");
        assert_eq!(repo.kinds(&["check"]), ["lacks-review"], "{shown}");
    }
}

#[test]
fn check_reads_a_fenced_block_to_the_line_that_closes_it() {
    let repo = Repo::with_a_unit("check-nested");
    let review = "## Scenario review\n\nEnded: 2026-12-17T09:09:41Z\n";
    for (design, kinds) in [
        (
            format!("# Design\n\n````\n```markdown\n{review}```\n````\n"),
            vec!["lacks-review"],
        ),
        (format!("# Design\n\n````\n```\n````\n\n{review}"), vec![]),
    ] {
        repo.write("units/open/polite/design.md", &design);
        assert_eq!(repo.kinds(&["check"]), kinds, "{design}");
    }
}

#[test]
fn check_passes_a_review_with_each_form_of_the_time() {
    let repo = Repo::with_a_unit("check-ended");
    for time in [
        "2026-12-17T09:09:41Z",
        "2026-12-17T09:09Z",
        "2026-02-30T25:61:00Z",
        "not read\n\nEnded: 2026-12-17T09:09:41Z",
    ] {
        repo.write(
            "units/open/polite/design.md",
            &DESIGN.replace("2026-12-17T09:09:41Z", time),
        );
        assert_eq!(repo.run(&["check"]).code, 0, "{time}");
    }
}

#[test]
fn check_prints_a_line_for_each_problem_and_counts_them() {
    let repo = Repo::with_a_unit("check-counts");
    repo.write("units/open/rude/proposal.md", "# Rude\n");
    repo.write("units/open/rude/base", &repo.read("units/open/polite/base"));
    repo.write(
        "units/open/rude/specs/manners/spec.md",
        &repo.read("units/open/polite/specs/farewell/spec.md"),
    );
    repo.remove("units/open/polite/proposal.md");
    repo.write(
        "specs/silence/spec.md",
        "# silence\n\n## Purpose\n\nNothing is said.\n\n## Requirements\n\n### Requirement: The tool is silent\n\nIt says nothing.\n",
    );
    let ran = repo.run(&["check"]);
    assert_eq!(ran.code, 1);
    let paths: Vec<&str> = ran
        .err
        .lines()
        .filter_map(|line| line.split_once(':'))
        .map(|(path, _)| path)
        .collect();
    assert_eq!(
        paths,
        [
            "specs/silence/spec.md",
            "units/open/polite",
            "units/open/rude"
        ],
        "{}",
        ran.err
    );
    assert_eq!(
        ran.out.lines().last(),
        Some("read 2 specs and 2 open units, with 0 requirements broken and 0 waiting: 3 problems"),
        "{}",
        ran.out
    );
}

#[test]
fn check_fails_a_delta_that_names_a_requirement_the_main_spec_lacks() {
    for section in ["MODIFIED", "REMOVED"] {
        let repo = Repo::with_a_unit("check-missing");
        repo.write(
            "units/open/polite/specs/greeting/spec.md",
            &format!(
                "## {section} Requirements\n\n### Requirement: The tool greets nobody\n\nIt does.\n\n#### Scenario: Nobody is there\n\n- **WHEN** nobody is there\n- **THEN** the tool prints nothing\n"
            ),
        );
        let (code, printed) = repo.json(&["check"]);
        assert_eq!(code, 1);
        let problem = &printed.problems[0];
        assert_eq!(problem.kind, "requirement-missing", "{section}");
        assert_eq!(
            problem.requirement.as_deref(),
            Some("The tool greets nobody")
        );
        assert_eq!(problem.spec.as_deref(), Some("greeting"));
        assert_eq!(problem.unit.as_deref(), Some("polite"));
        assert_eq!(problem.line, Some(3));
    }
    let repo = Repo::with_a_unit("check-missing-rename");
    repo.write(
        "units/open/polite/specs/greeting/spec.md",
        "## RENAMED Requirements\n\n- FROM: `### Requirement: The tool greets nobody`\n- TO: `### Requirement: The tool greets somebody`\n",
    );
    assert_eq!(repo.kinds(&["check"]), ["requirement-missing"]);
}

#[test]
fn check_fails_a_delta_that_adds_a_requirement_the_main_spec_holds() {
    let repo = Repo::with_a_unit("check-exists");
    repo.write(
        "units/open/polite/specs/greeting/spec.md",
        "## ADDED Requirements\n\n### Requirement: The tool greets by name\n\nIt does.\n\n#### Scenario: A name is given\n\n- **WHEN** a name is given\n- **THEN** the tool prints it\n",
    );
    let ran = repo.run(&["check"]);
    assert_eq!(ran.code, 1);
    assert!(
        ran.err.contains(
            "units/open/polite/specs/greeting/spec.md:3: the delta adds the requirement \"The tool greets by name\", which the main spec already holds"
        ),
        "{}",
        ran.err
    );
    assert_eq!(repo.kinds(&["check"]), ["requirement-exists"]);
}

#[test]
fn check_fails_a_delta_requirement_with_no_scenario() {
    let repo = Repo::with_a_unit("check-scenario");
    repo.write(
        "units/open/polite/specs/greeting/spec.md",
        "## ADDED Requirements\n\n### Requirement: The tool greets at night\n\nIt does.\n",
    );
    assert_eq!(repo.kinds(&["check"]), ["requirement-without-scenario"]);
    repo.write(
        "units/open/polite/specs/greeting/spec.md",
        "## MODIFIED Requirements\n\n### Requirement: The tool greets by name\n\nIt does.\n",
    );
    assert_eq!(repo.kinds(&["check"]), ["requirement-without-scenario"]);
}

#[test]
fn check_fails_a_delta_it_cannot_read() {
    let repo = Repo::with_a_unit("check-unreadable");
    repo.write(
        "units/open/polite/specs/greeting/spec.md",
        "## CHANGED Requirements\n\n### Requirement: The tool greets by name\n",
    );
    assert_eq!(repo.kinds(&["check"]), ["delta-unreadable"]);
    repo.write("units/open/polite/specs/greeting/spec.md", "\n");
    assert_eq!(repo.kinds(&["check"]), ["delta-unreadable"]);
}

#[test]
fn check_fails_a_new_spec_that_has_no_purpose() {
    let repo = Repo::with_a_unit("check-purpose");
    repo.write(
        "units/open/polite/specs/farewell/spec.md",
        "## ADDED Requirements\n\n### Requirement: The tool takes leave\n\nIt does.\n\n#### Scenario: A person leaves\n\n- **WHEN** a person leaves\n- **THEN** the tool prints Goodbye\n",
    );
    assert_eq!(repo.kinds(&["check"]), ["purpose-missing"]);
}

#[test]
fn check_fails_a_main_spec_it_cannot_read() {
    let repo = Repo::on_branch("check-main", "feat/polite");
    repo.write("specs/greeting/spec.md", "# greeting\n\nNo sections.\n");
    assert_eq!(
        repo.kinds(&["check"]),
        ["spec-unreadable", "spec-unreadable"]
    );
    repo.write(
        "specs/greeting/spec.md",
        &GREETING.replace("## Purpose\n\nThe tool greets a person.\n\n", ""),
    );
    assert_eq!(repo.kinds(&["check"]), ["spec-unreadable"]);
    repo.write(
        "specs/greeting/spec.md",
        &GREETING.replace("The tool greets in the morning", "The tool greets by name"),
    );
    assert_eq!(repo.kinds(&["check"]), ["requirement-twice"]);
    repo.write(
        "specs/greeting/spec.md",
        &GREETING.replace(
            "#### Scenario: The hour is nine\n\n- **WHEN** the hour is nine\n- **THEN** the tool prints Good morning\n",
            "",
        ),
    );
    assert_eq!(repo.kinds(&["check"]), ["requirement-without-scenario"]);
}

#[test]
fn check_reads_no_filed_unit() {
    let repo = Repo::with_a_unit("check-filed");
    repo.write("units/filed/2026-01-02-older/tasks.md", "- [ ] a step\n");
    repo.write("units/filed/2026-01-02-older/design.md", "# Design\n");
    repo.write(
        "units/filed/2026-01-02-older/specs/greeting/spec.md",
        "## CHANGED Requirements\n",
    );
    let (code, printed) = repo.json(&["check"]);
    assert_eq!(code, 0);
    assert!(printed.ok);
    assert_eq!(printed.units.len(), 1);
}

#[test]
fn check_changes_no_file() {
    let repo = Repo::with_a_unit("check-reads");
    let before = repo.tree();
    repo.run(&["check"]);
    repo.run(&["check", "--json"]);
    assert_eq!(repo.tree(), before);
}

#[test]
fn check_takes_no_name() {
    let repo = Repo::with_a_unit("check-usage");
    assert_eq!(repo.run(&["check", "polite"]).code, 2);
    assert_eq!(repo.run(&["verify"]).code, 2);
    assert_eq!(repo.run(&[]).code, 2);
}

#[test]
fn check_names_an_option_that_it_does_not_know() {
    let repo = Repo::with_a_unit("check-option");
    let ran = repo.run(&["check", "--loud"]);
    assert_eq!(ran.code, 2);
    assert!(
        ran.err.contains("the option --loud is not known"),
        "{}",
        ran.err
    );
}

#[test]
fn check_begins_the_line_of_a_problem_with_the_path_and_the_number_of_the_line() {
    let repo = Repo::on_branch("check-line-12", "feat/polite");
    repo.write(
        "specs/greeting/spec.md",
        "# greeting\n\n## Purpose\n\nThe\ntool\ngreets\nyou.\n\n## Requirements\n\n### Requirement: It greets\n\nIt does.\n",
    );
    let ran = repo.run(&["check"]);
    assert!(
        ran.err.starts_with("specs/greeting/spec.md:12: "),
        "{}",
        ran.err
    );
}

#[test]
fn check_counts_a_broken_requirement_beside_a_whole_unit_and_passes() {
    let repo = Repo::with_a_unit("check-count-unit");
    repo.write(PLACE_OF_BY_NAME, BY_NAME_BROKEN);
    assert_eq!(
        last_line_of_check(&repo),
        (
            0,
            "read 1 spec and 1 open unit, with 1 requirement broken and 0 waiting: no problem"
                .to_string()
        )
    );
}

#[test]
fn check_prints_no_last_line_beside_a_file_of_a_spec_that_is_not_text() {
    for path in [
        "specs/greeting/spec.md",
        "units/open/polite/specs/greeting/spec.md",
    ] {
        let repo = Repo::with_a_unit("check-not-text");
        repo.write_bytes(path, &NOT_TEXT);
        let ran = repo.run(&["check"]);
        assert_eq!((ran.code, ran.out.as_str()), (1, ""), "{path}");
        assert_eq!(ran.err.lines().count(), 1, "{path}: {}", ran.err);
    }
}

#[test]
fn check_counts_a_requirement_once_for_each_kind_that_its_finding_holds() {
    let repo = Repo::on_branch("check-count-kinds", "feat/polite");
    repo.write(
        PLACE_OF_BY_NAME,
        &format!("{BY_NAME_BROKEN}- broken 2026-12-31: y\n"),
    );
    repo.write(
        "findings/greeting/the-tool-greets-a-crowd.md",
        "# The tool greets a crowd\n\n- broken 2026-12-30: x\n- waiting 2026-12-30: y\n- waiting 2026-12-31: z\n",
    );
    repo.write("findings/later/a.md", "# A\n\n- waiting 2026-12-30: x\n");
    assert_eq!(
        last_line_of_check(&repo),
        (
            0,
            "read 1 spec and 0 open units, with 2 requirements broken and 2 waiting: no problem"
                .to_string()
        )
    );
}

#[test]
fn check_counts_one_broken_requirement_and_none_that_waits() {
    let repo = Repo::on_branch("check-count-one", "feat/polite");
    repo.write(PLACE_OF_BY_NAME, BY_NAME_BROKEN);
    assert_eq!(
        last_line_of_check(&repo).1,
        "read 1 spec and 0 open units, with 1 requirement broken and 0 waiting: no problem"
    );
}

#[test]
fn check_counts_no_requirement_of_a_finding_that_it_cannot_read() {
    let repo = Repo::on_branch("check-count-unread", "feat/polite");
    repo.write(
        PLACE_OF_BY_NAME,
        &format!("{BY_NAME_BROKEN}- waiting 2026-12-31: y\n<<<<<<< HEAD\n"),
    );
    assert_eq!(
        last_line_of_check(&repo),
        (
            1,
            "read 1 spec and 0 open units, with 0 requirements broken and 0 waiting: 1 problem"
                .to_string()
        )
    );
}

#[test]
fn check_fails_each_finding_that_is_not_in_its_form() {
    let repo = Repo::with_a_unit("check-finding-form");
    let sighting = "- waiting 2026-12-31: x\n";
    for (place, text, line, requirement) in [
        ("a", sighting.to_string(), 1, None),
        ("b", format!("# Other\n\n{sighting}"), 1, Some("Other")),
        (
            "c",
            format!("# C\n\n{sighting}- fault 2026-12-31: x\n"),
            4,
            Some("C"),
        ),
        ("d", "# D\n\n- broken: x\n".to_string(), 3, Some("D")),
        (
            "e",
            "# E\n\n- broken 2026-12-31:\n".to_string(),
            3,
            Some("E"),
        ),
        (
            "f",
            "# F\n\nSeen on a slow computer\n".to_string(),
            3,
            Some("F"),
        ),
    ] {
        let path = format!("findings/greeting/{place}.md");
        repo.write(&path, &text);
        let problems = problems_of_check(&repo);
        assert_eq!(problems.len(), 1, "{text}");
        let problem = &problems[0];
        assert_eq!(problem.kind, "finding-unreadable", "{text}");
        assert_eq!(problem.path, path);
        assert_eq!(problem.spec.as_deref(), Some("greeting"));
        assert_eq!(problem.line, Some(line), "{text}");
        assert_eq!(problem.requirement.as_deref(), requirement, "{text}");
        repo.remove(&path);
    }
}

#[test]
fn check_fails_a_finding_that_is_not_text_and_names_no_line_and_no_requirement() {
    let repo = Repo::with_a_unit("check-finding-bytes");
    repo.write_bytes("findings/greeting/g.md", &NOT_TEXT);
    let problems = problems_of_check(&repo);
    assert_eq!(problems.len(), 1);
    let problem = &problems[0];
    assert_eq!(problem.kind, "finding-unreadable");
    assert_eq!(problem.path, "findings/greeting/g.md");
    assert_eq!(problem.spec.as_deref(), Some("greeting"));
    assert_eq!((problem.line, problem.requirement.as_deref()), (None, None));
}

#[test]
fn check_reports_each_line_of_a_finding_that_it_cannot_read() {
    let repo = Repo::on_branch("check-finding-conflict", "feat/polite");
    repo.write(
        PLACE_OF_BY_NAME,
        &format!("{BY_NAME_BROKEN}<<<<<<< HEAD\n>>>>>>> develop\n"),
    );
    let found: Vec<(String, Option<usize>)> = problems_of_check(&repo)
        .into_iter()
        .map(|problem| (problem.kind, problem.line))
        .collect();
    let unreadable = "finding-unreadable".to_string();
    assert_eq!(
        found,
        [(unreadable.clone(), Some(4)), (unreadable, Some(5))]
    );
}

#[test]
fn check_fails_a_finding_without_a_sighting_and_counts_it_with_the_other_problems() {
    let repo = Repo::on_branch("check-finding-empty", "feat/polite");
    repo.write(PLACE_OF_BY_NAME, "# The tool greets by name\n\n\n");
    repo.write(
        "specs/silence/spec.md",
        "# silence\n\n## Purpose\n\nNothing is said.\n\n## Requirements\n\n### Requirement: The tool is silent\n\nIt says nothing.\n",
    );
    let problems: Vec<ProblemPrinted> = problems_of_check(&repo)
        .into_iter()
        .filter(|problem| problem.kind == "finding-without-sighting")
        .collect();
    assert_eq!(problems.len(), 1);
    assert_eq!(problems[0].path, PLACE_OF_BY_NAME);
    assert_eq!(problems[0].spec.as_deref(), Some("greeting"));
    assert_eq!(
        problems[0].requirement.as_deref(),
        Some("The tool greets by name")
    );
    let (code, last) = last_line_of_check(&repo);
    assert_eq!(code, 1);
    assert!(last.ends_with(": 2 problems"), "{last}");
}

#[test]
fn check_fails_a_broken_finding_whose_requirement_no_main_spec_holds() {
    for (spec, requirement, place) in [
        (
            "greeting",
            "The tool greets nobody",
            "the-tool-greets-nobody",
        ),
        (
            "greeting",
            "the tool greets by name",
            "the-tool-greets-by-name",
        ),
        ("farewell", "The tool leaves", "the-tool-leaves"),
    ] {
        let repo = Repo::on_branch("check-finding-missing", "feat/polite");
        let path = format!("findings/{spec}/{place}.md");
        repo.write(
            &path,
            &format!(
                "# {requirement}\n\n- waiting 2026-12-29: x\n- broken 2026-12-30: y\n- broken 2026-12-31: z\n"
            ),
        );
        let problems = problems_of_check(&repo);
        assert_eq!(problems.len(), 1, "{requirement}");
        let problem = &problems[0];
        assert_eq!(problem.kind, "requirement-missing");
        assert_eq!(problem.path, path);
        assert_eq!(problem.line, Some(4));
        assert_eq!(problem.spec.as_deref(), Some(spec));
        assert_eq!(problem.requirement.as_deref(), Some(requirement));
        let (code, last) = last_line_of_check(&repo);
        assert_eq!(code, 1);
        assert!(last.ends_with(": 1 problem"), "{last}");
    }
}

#[test]
fn check_passes_a_waiting_finding_whose_requirement_no_main_spec_holds() {
    let repo = Repo::on_branch("check-finding-waiting", "feat/polite");
    let text = "# The tool greets nobody\n\n- waiting 2026-12-29: x\n- waiting 2026-12-30: y\n";
    for spec in ["greeting", "farewell"] {
        repo.write(&format!("findings/{spec}/the-tool-greets-nobody.md"), text);
    }
    assert_eq!(problems_of_check(&repo), []);
}

#[test]
fn check_reads_each_file_in_the_folder_of_a_spec_and_none_in_another_place() {
    let repo = Repo::on_branch("check-finding-places", "feat/polite");
    for path in [
        "findings/notes.md",
        "findings/greeting/notes.txt",
        "findings/greeting/old/notes.md",
    ] {
        repo.write(path, "Notes.\n");
    }
    assert_eq!(repo.run(&["check"]).code, 0);
    repo.write("findings/greeting/a.md", "# A\n");
    repo.write("findings/farewell/b.md", "# B\n");
    let found: Vec<(String, String)> = problems_of_check(&repo)
        .into_iter()
        .map(|problem| (problem.kind, problem.path))
        .collect();
    let without = "finding-without-sighting".to_string();
    assert_eq!(
        found,
        [
            (without.clone(), "findings/farewell/b.md".to_string()),
            (without, "findings/greeting/a.md".to_string()),
        ]
    );
}

#[test]
fn check_passes_a_finding_of_both_kinds_and_one_with_empty_lines() {
    let repo = Repo::on_branch("check-finding-good", "feat/polite");
    for text in [
        "# The tool greets by name\n\n- broken 2026-12-30: Ada is greeted as ADA\n- waiting 2026-12-31: the log of the release: not there yet\n",
        "# The tool greets by name\n\n\n- broken 2026-12-30: x\n\n- waiting 2026-12-31: y\n",
    ] {
        repo.write(PLACE_OF_BY_NAME, text);
        assert_eq!(problems_of_check(&repo), [], "{text}");
    }
}

fn with_the_crowd_removed_after(label: &str, finding: &str) -> Repo {
    let repo = Repo::with_a_unit_after_the_findings(label, &[(BY_NAME, finding)]);
    repo.write("units/open/polite/specs/greeting/spec.md", CROWD_REMOVED);
    assert_eq!(problems_of_check(&repo), []);
    repo
}

#[test]
fn check_fails_a_broken_finding_of_an_untouched_requirement_that_was_removed_or_made_waiting() {
    let repo = with_the_crowd_removed_after("check-removed", BY_NAME_BROKEN);
    let is_removed = || {
        let problems = problems_of_check(&repo);
        assert_eq!(problems.len(), 1);
        let problem = &problems[0];
        assert_eq!(problem.kind, "finding-removed");
        assert_eq!(problem.path, PLACE_OF_BY_NAME);
        assert_eq!(problem.unit.as_deref(), Some("polite"));
        assert_eq!(problem.spec.as_deref(), Some("greeting"));
        assert_eq!(
            problem.requirement.as_deref(),
            Some("The tool greets by name")
        );
        for way in [
            "put the sighting back",
            "change the requirement in a delta",
            "`spec-units rebase polite --onto <commit>` with a commit of the base branch",
        ] {
            assert!(problem.message.contains(way), "{way}: {}", problem.message);
        }
    };
    repo.write(PLACE_OF_BY_NAME, BY_NAME_WAITING);
    is_removed();
    repo.remove(PLACE_OF_BY_NAME);
    is_removed();
}

#[test]
fn check_passes_the_removal_of_the_findings_of_touched_requirements() {
    let repo = Repo::with_a_unit_after_the_findings(
        "check-settled",
        &[
            (BY_NAME, BY_NAME_BROKEN),
            (
                "greeting/the-tool-greets-a-crowd",
                "# The tool greets a crowd\n\n- broken 2026-12-30: x\n",
            ),
            (
                "greeting/the-tool-greets-in-the-morning",
                "# The tool greets in the morning\n\n- broken 2026-12-30: x\n",
            ),
        ],
    );
    for place in [
        "the-tool-greets-by-name",
        "the-tool-greets-a-crowd",
        "the-tool-greets-in-the-morning",
    ] {
        repo.remove(&format!("findings/greeting/{place}.md"));
    }
    assert_eq!(problems_of_check(&repo), []);
}

#[test]
fn check_takes_the_delta_of_any_open_unit_for_a_removal_and_else_names_each_unit() {
    let repo = with_the_crowd_removed_after("check-removed-two", BY_NAME_BROKEN);
    for file in ["base", "proposal.md", "design.md"] {
        let text = repo.read(&format!("units/open/polite/{file}"));
        repo.write(&format!("units/open/ruder/{file}"), &text);
    }
    repo.remove(PLACE_OF_BY_NAME);
    let units_of_a_removal = |delta: &str| -> Vec<Option<String>> {
        repo.write("units/open/ruder/specs/greeting/spec.md", delta);
        problems_of_check(&repo)
            .into_iter()
            .filter(|problem| problem.kind == "finding-removed")
            .map(|problem| problem.unit)
            .collect()
    };
    let modified = BY_NAME_REMOVED.replace("REMOVED", "MODIFIED")
        + "\nIt does.\n\n#### Scenario: A name is given\n\n- **THEN** it does\n";
    assert_eq!(units_of_a_removal(&modified), []);
    assert_eq!(
        units_of_a_removal(CROWD_REMOVED),
        [Some("polite".to_string()), Some("ruder".to_string())]
    );
}

#[test]
fn check_passes_the_removal_of_a_waiting_finding() {
    let repo = with_the_crowd_removed_after("check-removed-waiting", BY_NAME_WAITING);
    repo.remove(PLACE_OF_BY_NAME);
    assert_eq!(problems_of_check(&repo), []);
}

#[test]
fn check_reports_a_finding_that_the_base_branch_settled_until_the_rebase_of_the_unit() {
    let repo = with_the_crowd_removed_after("check-removed-there", BY_NAME_BROKEN);
    repo.git(&["branch", "develop"]);
    repo.commit("the unit");
    repo.git(&["checkout", "--quiet", "develop"]);
    repo.remove(PLACE_OF_BY_NAME);
    repo.commit("the finding is settled");
    repo.git(&["checkout", "--quiet", "feat/polite"]);
    repo.git(&["merge", "--quiet", "--no-edit", "develop"]);
    assert_eq!(repo.kinds(&["check"]), ["finding-removed"]);
    assert_eq!(repo.run(&["rebase", "--onto", "develop"]).code, 0);
    assert_eq!(repo.kinds(&["check"]), Vec::<String>::new());
}

#[test]
fn check_reports_no_removal_since_a_commit_that_the_repository_does_not_hold() {
    let repo = with_the_crowd_removed_after("check-removed-unknown", BY_NAME_BROKEN);
    repo.remove(PLACE_OF_BY_NAME);
    repo.write(
        "units/open/polite/base",
        "0123456789abcdef0123456789abcdef01234567\n",
    );
    assert_eq!(problems_of_check(&repo), []);
}

#[test]
fn check_reports_no_removal_with_no_open_unit_or_of_a_finding_from_after_the_base() {
    let repo = Repo::on_branch("check-removed-no-unit", "feat/polite");
    repo.write(PLACE_OF_BY_NAME, BY_NAME_BROKEN);
    repo.commit("a finding");
    repo.remove(PLACE_OF_BY_NAME);
    assert_eq!(problems_of_check(&repo), []);

    let repo = Repo::with_a_unit("check-removed-later");
    repo.write("units/open/polite/specs/greeting/spec.md", CROWD_REMOVED);
    repo.write(PLACE_OF_BY_NAME, BY_NAME_BROKEN);
    repo.commit("a finding");
    repo.remove(PLACE_OF_BY_NAME);
    assert_eq!(problems_of_check(&repo), []);
}

#[test]
fn check_finds_a_removal_in_a_folder_below_the_root_of_git_and_of_a_name_in_another_script() {
    let whole = Repo::bare("check-removed-below");
    whole.git(&["init", "--quiet", "--initial-branch", "feat/polite"]);
    let below = Repo {
        root: whole.root.join("below"),
    };
    let requirement = "주문 목록이 열린다";
    below.write(
        "specs/page/spec.md",
        &format!(
            "# page\n\n## Purpose\n\nA page.\n\n## Requirements\n\n### Requirement: {requirement}\n\nIt does.\n\n#### Scenario: It is opened\n\n- **THEN** it does\n"
        ),
    );
    let place = "findings/page/주문-목록이-열린다.md";
    below.write(
        place,
        &format!("# {requirement}\n\n- broken 2026-12-30: x\n"),
    );
    below.commit("the page");
    assert_eq!(below.run(&["start", "polite"]).code, 0);
    below.remove(place);
    let removed: Vec<String> = problems_of_check(&below)
        .into_iter()
        .filter(|problem| problem.kind == "finding-removed")
        .map(|problem| problem.path)
        .collect();
    assert_eq!(removed, [place]);
}

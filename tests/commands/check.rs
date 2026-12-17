use crate::common::{Repo, DESIGN, GREETING};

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
        ran.out.contains("read 1 spec and 1 open unit: no problem"),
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
        Some("read 2 specs and 2 open units: 3 problems"),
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

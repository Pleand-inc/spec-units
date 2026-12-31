#![cfg(test)]

use std::fs::{self, Permissions};
use std::os::unix::fs::PermissionsExt;

use spec_units::day::today;

use crate::common::{Ran, Repo, GREETING};

const BY_NAME: &str = "The tool greets by name";
const PLACE_OF_BY_NAME: &str = "findings/greeting/the-tool-greets-by-name.md";
const NOT_TEXT: [u8; 5] = [0x23, 0x20, 0xff, 0xfe, 0x0a];

fn call(named: [&str; 2], kind: &str) -> [String; 7] {
    let [spec, requirement] = named;
    ["find", spec, requirement, "--kind", kind, "--seen", "x"].map(str::to_string)
}

fn found(repo: &Repo, named: [&str; 2], kind: &str) -> Ran {
    let call = call(named, kind);
    repo.run(&call.each_ref().map(String::as_str))
}

fn assert_refused_with(repo: &Repo, named: [&str; 2], (kind, problem): (&str, &str)) {
    let before = repo.tree();
    let call = call(named, kind);
    let (code, printed) = repo.json(&call.each_ref().map(String::as_str));
    assert_eq!(code, 1, "{named:?} {kind}");
    assert!(!printed.problems.is_empty(), "{named:?} {kind}");
    for found in &printed.problems {
        assert_eq!(found.kind, problem, "{named:?} {kind}: {}", found.message);
        assert_eq!(found.spec.as_deref(), Some(named[0]));
    }
    assert_eq!(repo.tree(), before, "{named:?} {kind}");
}

#[test]
fn find_makes_the_finding_of_a_requirement_with_its_first_sighting() {
    let repo = Repo::on_branch("find-first", "feat/polite");
    let mut expected = repo.tree();
    let days = [today(), {
        let ran = repo.run(&[
            "find",
            "greeting",
            BY_NAME,
            "--kind",
            "broken",
            "--seen",
            "Ada is greeted as ADA",
        ]);
        assert_eq!(ran.code, 0, "{}", ran.err);
        assert_eq!(ran.out, format!("made {PLACE_OF_BY_NAME}: 1 sighting\n"));
        today()
    }];
    let texts = days
        .map(|day| format!("# The tool greets by name\n\n- broken {day}: Ada is greeted as ADA\n"));
    let text = repo.read(PLACE_OF_BY_NAME);
    assert!(texts.contains(&text), "{text}");
    expected.insert("findings/".to_string(), Vec::new());
    expected.insert("findings/greeting/".to_string(), Vec::new());
    expected.insert(PLACE_OF_BY_NAME.to_string(), text.into_bytes());
    assert_eq!(repo.tree(), expected);
}

#[test]
fn find_adds_a_later_sighting_of_either_kind_after_the_lines_that_are_there() {
    let repo = Repo::on_branch("find-again", "feat/polite");
    let before = "# The tool greets by name\n\n- waiting 2026-12-30: the log\n";
    repo.write(PLACE_OF_BY_NAME, before);
    assert_eq!(
        found(&repo, ["greeting", BY_NAME], "broken").out,
        format!("wrote {PLACE_OF_BY_NAME}: 2 sightings\n")
    );
    assert_eq!(
        found(&repo, ["greeting", BY_NAME], "waiting").out,
        format!("wrote {PLACE_OF_BY_NAME}: 3 sightings\n")
    );
    let text = repo.read(PLACE_OF_BY_NAME);
    let added: Vec<&str> = text.strip_prefix(before).unwrap().lines().collect();
    assert_eq!(added.len(), 2, "{text}");
    assert!(added[0].starts_with("- broken "), "{text}");
    assert!(added[1].starts_with("- waiting "), "{text}");
    let files = repo
        .tree()
        .into_keys()
        .filter(|path| path.starts_with("findings/") && !path.ends_with('/'));
    assert_eq!(files.count(), 1);
}

#[test]
fn find_adds_a_sighting_with_the_words_of_one_that_is_there() {
    let repo = Repo::on_branch("find-same", "feat/polite");
    for _ in 0..2 {
        assert_eq!(found(&repo, ["greeting", BY_NAME], "broken").code, 0);
    }
    let text = repo.read(PLACE_OF_BY_NAME);
    assert_eq!(
        text.lines().filter(|line| line.ends_with(": x")).count(),
        2,
        "{text}"
    );
}

#[test]
fn find_refuses_the_kind_broken_for_a_requirement_that_no_main_spec_holds() {
    let repo = Repo::on_branch("find-missing", "feat/polite");
    for named in [
        ["greeting", "The tool greets nobody"],
        ["farewell", "The tool takes leave by name"],
    ] {
        assert_refused_with(&repo, named, ("broken", "requirement-missing"));
        let call = call(named, "broken");
        let (_, printed) = repo.json(&call.each_ref().map(String::as_str));
        assert_eq!(printed.problems[0].requirement.as_deref(), Some(named[1]));
    }
}

#[test]
fn find_takes_the_kind_waiting_for_a_requirement_that_no_main_spec_holds() {
    let repo = Repo::on_branch("find-waiting", "feat/polite");
    for (named, place) in [
        (
            ["greeting", "The tool greets nobody"],
            "findings/greeting/the-tool-greets-nobody.md",
        ),
        (
            ["farewell", "The tool takes leave by name"],
            "findings/farewell/the-tool-takes-leave-by-name.md",
        ),
    ] {
        assert_eq!(found(&repo, named, "waiting").code, 0);
        assert!(repo.holds(place), "{place}");
    }
    let checked = repo.run(&["check"]);
    assert_eq!(checked.code, 0, "{}", checked.err);
}

#[test]
fn find_refuses_both_kinds_beside_a_main_spec_that_it_cannot_read() {
    let repo = Repo::on_branch("find-unreadable-spec", "feat/polite");
    for (bytes, problem) in [
        (
            b"# greeting\n\n## Purpose\n\nNo requirement.\n".as_slice(),
            "spec-unreadable",
        ),
        (NOT_TEXT.as_slice(), "unreadable"),
    ] {
        repo.write_bytes("specs/greeting/spec.md", bytes);
        for kind in ["broken", "waiting"] {
            assert_refused_with(&repo, ["greeting", BY_NAME], (kind, problem));
        }
    }
}

#[test]
fn find_makes_a_finding_with_no_open_unit_whatever_is_checked_out() {
    let repo = Repo::on_branch("find-anywhere", "develop");
    let before = repo.tree();
    for checkout in [
        ["--quiet", "develop"].as_slice(),
        &["--quiet", "-b", "main"],
        &["--quiet", "-b", "feat/polite"],
        &["--quiet", "--detach"],
    ] {
        repo.git(&[["checkout"].as_slice(), checkout].concat());
        assert_eq!(repo.tree(), before);
        let ran = found(&repo, ["greeting", BY_NAME], "broken");
        assert_eq!(ran.code, 0, "{checkout:?}: {}", ran.err);
        repo.remove(PLACE_OF_BY_NAME);
        fs::remove_dir_all(repo.root.join("findings")).unwrap();
    }
}

#[test]
fn find_reads_no_open_unit() {
    let repo = Repo::with_a_unit("find-beside-a-unit");
    repo.remove("units/open/polite/design.md");
    repo.write_bytes("units/open/polite/specs/greeting/spec.md", &NOT_TEXT);
    assert_eq!(repo.run(&["check"]).code, 1);
    let ran = found(&repo, ["greeting", BY_NAME], "broken");
    assert_eq!((ran.code, ran.err.as_str()), (0, ""));
    assert!(repo.holds(PLACE_OF_BY_NAME));
}

#[test]
fn find_refuses_a_name_that_gives_no_place() {
    let repo = Repo::on_branch("find-unfit", "feat/polite");
    for named in [
        ["../greeting", BY_NAME],
        ["greeting", "..."],
        ["greeting", "The tool\ngreets"],
        ["greeting", "The tool\rgreets"],
    ] {
        assert_refused_with(&repo, named, ("waiting", "name-unfit"));
    }
}

fn assert_in_use(repo: &Repo, requirement: &str, (other, line): (&str, Option<usize>)) {
    assert_refused_with(repo, ["greeting", requirement], ("waiting", "name-in-use"));
    let call = call(["greeting", requirement], "waiting");
    let (_, printed) = repo.json(&call.each_ref().map(String::as_str));
    let problem = &printed.problems[0];
    assert_eq!(problem.line, line);
    for name in [requirement, other] {
        assert!(
            problem.message.contains(&format!("\"{name}\"")),
            "{}",
            problem.message
        );
    }
}

#[test]
fn find_refuses_a_place_that_is_the_finding_of_another_requirement() {
    let repo = Repo::on_branch("find-in-use", "feat/polite");
    repo.write(
        "findings/greeting/the-tool-greets.md",
        "# The tool greets\n\n- waiting 2026-12-30: x\n",
    );
    assert_in_use(&repo, "The tool greets!", ("The tool greets", Some(1)));
}

#[test]
fn find_refuses_a_waiting_requirement_at_the_place_of_one_of_the_main_spec() {
    let repo = Repo::on_branch("find-taken", "feat/polite");
    assert_in_use(&repo, "The tool greets by name!", (BY_NAME, None));
}

#[test]
fn find_reports_each_line_of_the_finding_that_it_cannot_read() {
    let repo = Repo::on_branch("find-conflict", "feat/polite");
    repo.write(
        PLACE_OF_BY_NAME,
        "# The tool greets by name\n\n<<<<<<< HEAD\n- broken 2026-12-30: x\n>>>>>>> develop\n",
    );
    let named = ["greeting", BY_NAME];
    assert_refused_with(&repo, named, ("broken", "finding-unreadable"));
    let call = call(named, "broken");
    let (_, printed) = repo.json(&call.each_ref().map(String::as_str));
    let places: Vec<(&str, Option<usize>)> = printed
        .problems
        .iter()
        .map(|problem| (problem.path.as_str(), problem.line))
        .collect();
    assert_eq!(
        places,
        [(PLACE_OF_BY_NAME, Some(3)), (PLACE_OF_BY_NAME, Some(5))]
    );
}

#[test]
fn find_adds_to_no_finding_without_a_title_and_to_none_that_is_not_text() {
    let repo = Repo::on_branch("find-no-title", "feat/polite");
    for bytes in [b"- broken 2026-12-30: x\n".as_slice(), &NOT_TEXT] {
        repo.write_bytes(PLACE_OF_BY_NAME, bytes);
        assert_refused_with(
            &repo,
            ["greeting", BY_NAME],
            ("broken", "finding-unreadable"),
        );
        let ran = found(&repo, ["greeting", BY_NAME], "broken");
        assert!(ran.err.starts_with(PLACE_OF_BY_NAME), "{}", ran.err);
    }
}

#[test]
fn find_says_that_the_folder_of_the_finding_cannot_be_made() {
    let repo = Repo::on_branch("find-no-folder", "feat/polite");
    repo.write("findings", "a file\n");
    assert_refused_with(&repo, ["greeting", BY_NAME], ("broken", "unwritable"));
}

#[test]
fn find_removes_the_folders_that_it_made_for_a_file_that_the_disk_does_not_take() {
    let repo = Repo::on_branch("find-long", "feat/polite");
    let long = "a".repeat(300);
    assert_refused_with(&repo, ["greeting", &long], ("waiting", "unwritable"));
    assert!(!repo.holds("findings"));
}

#[test]
fn find_leaves_a_finding_that_it_cannot_write_as_it_was() {
    let repo = Repo::on_branch("find-closed", "feat/polite");
    repo.write(
        PLACE_OF_BY_NAME,
        "# The tool greets by name\n\n- broken 2026-12-30: x\n",
    );
    let folder = repo.root.join("findings/greeting");
    fs::set_permissions(&folder, Permissions::from_mode(0o555)).unwrap();
    let ran = found(&repo, ["greeting", BY_NAME], "broken");
    assert_refused_with(&repo, ["greeting", BY_NAME], ("broken", "unwritable"));
    fs::set_permissions(&folder, Permissions::from_mode(0o755)).unwrap();
    assert_eq!(ran.code, 1);
}

#[test]
fn a_wrong_call_of_find_ends_with_two_and_changes_no_file() {
    let repo = Repo::on_branch("find-usage", "feat/polite");
    let before = repo.tree();
    let kind = ["--kind", "broken"];
    let seen = ["--seen", "x"];
    let both = ["greeting", BY_NAME];
    for parts in [
        vec![["greeting"].as_slice(), &kind, &seen],
        vec![&both, &["third"], &kind, &seen],
        vec![&both, &seen],
        vec![&both, &kind],
        vec![&both, &kind, &kind, &seen],
        vec![&both, &kind, &seen, &seen],
        vec![&both, &["--kind", "fault"], &seen],
        vec![&both, &kind, &["--seen", ""]],
        vec![&both, &kind, &["--seen", "  "]],
        vec![&both, &kind, &["--seen", "one\ntwo"]],
        vec![&both, &kind, &["--seen", "--json"]],
        vec![&both, &kind, &seen, &["--date", "2026-12-31"]],
        vec![&both, &kind, &seen, &["--onto", "HEAD"]],
    ] {
        let call = [vec!["find"], parts.concat()].concat();
        let ran = repo.run(&call);
        assert_eq!(ran.code, 2, "{call:?}");
        assert!(ran.err.contains("usage:"), "{call:?}: {}", ran.err);
    }
    assert_eq!(repo.tree(), before);
}

#[test]
fn another_command_with_an_option_of_find_ends_with_two_and_changes_no_file() {
    let repo = Repo::on_branch("find-options", "feat/polite");
    let before = repo.tree();
    for call in [
        ["start", "add-a-thing", "--kind", "broken"].as_slice(),
        &["check", "--seen", "x"],
        &["apply", "--kind", "waiting"],
        &["rebase", "--onto", "HEAD", "--seen", "x"],
    ] {
        let ran = repo.run(call);
        assert_eq!(ran.code, 2, "{call:?}");
        assert!(ran.err.contains("usage:"), "{call:?}: {}", ran.err);
    }
    assert_eq!(repo.tree(), before);
}

#[test]
fn a_finding_has_the_place_that_the_letters_and_digits_of_its_requirement_give() {
    let repo = Repo::on_branch("find-places", "feat/polite");
    for (requirement, place) in [
        (
            "The page `a/b` opens: at once",
            "findings/page/the-page-a-b-opens-at-once.md",
        ),
        ("주문 목록이 열린다", "findings/page/주문-목록이-열린다.md"),
        (
            "`--json` prints version 4.",
            "findings/page/json-prints-version-4.md",
        ),
    ] {
        let ran = found(&repo, ["page", requirement], "waiting");
        assert_eq!(ran.out, format!("made {place}: 1 sighting\n"));
        assert!(repo.holds(place), "{place}");
    }
    assert_eq!(repo.read("specs/greeting/spec.md"), GREETING);
}

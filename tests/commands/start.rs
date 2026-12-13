use crate::common::Repo;

#[test]
fn start_makes_the_folder_and_says_what_the_unit_lacks() {
    let repo = Repo::on_branch("start", "feat/polite");
    let head = repo.git(&["rev-parse", "HEAD"]);
    let ran = repo.run(&["start", "polite"]);
    assert_eq!(ran.code, 0, "{}", ran.err);
    assert!(repo.root.join("units/open/polite").is_dir());
    assert_eq!(repo.read("units/open/polite/base"), format!("{head}\n"));
    assert!(ran.out.contains("units/open/polite"), "{}", ran.out);
    assert!(
        ran.out
            .contains("the unit lacks a proposal, a design and a spec delta"),
        "{}",
        ran.out
    );
}

#[test]
fn start_refuses_a_name_whose_folder_exists() {
    let repo = Repo::on_branch("start-twice", "feat/polite");
    assert_eq!(repo.run(&["start", "polite"]).code, 0);
    let before = repo.tree();
    let ran = repo.run(&["start", "polite"]);
    assert_eq!(ran.code, 1);
    assert!(ran.err.contains("units/open/polite"), "{}", ran.err);
    assert!(ran.err.contains("the name polite is in use"), "{}", ran.err);
    assert_eq!(repo.tree(), before);
}

#[test]
fn start_says_why_the_folder_cannot_be_made_and_leaves_nothing_of_it() {
    let repo = Repo::on_branch("start-unwritable", "feat/polite");
    repo.write("units/open", "");
    let before = repo.tree();
    let (code, printed) = repo.json(&["start", "polite"]);
    assert_eq!(code, 1);
    let told: Vec<(&str, bool)> = printed
        .problems
        .iter()
        .map(|problem| {
            (
                problem.kind.as_str(),
                problem
                    .message
                    .starts_with("the folder of the unit cannot be made: "),
            )
        })
        .collect();
    assert_eq!(told, [("unwritable", true)]);
    assert_eq!(repo.tree(), before);
}

#[test]
fn start_refuses_a_branch_that_holds_an_open_unit() {
    let repo = Repo::on_branch("start-second", "feat/polite");
    assert_eq!(repo.run(&["start", "polite"]).code, 0);
    let before = repo.tree();
    let ran = repo.run(&["start", "ruder"]);
    assert_eq!(ran.code, 1);
    assert!(
        ran.err
            .contains("the branch feat/polite already holds the open unit polite"),
        "{}",
        ran.err
    );
    assert!(ran.err.contains("units/open/polite"), "{}", ran.err);
    assert_eq!(repo.tree(), before);
}

#[test]
fn start_refuses_the_shared_branches() {
    for branch in ["develop", "main"] {
        let repo = Repo::on_branch("start-shared", branch);
        let before = repo.tree();
        let ran = repo.run(&["start", "polite"]);
        assert_eq!(ran.code, 1);
        assert!(
            ran.err.contains(&format!("the branch {branch} is shared")),
            "{}",
            ran.err
        );
        assert_eq!(repo.tree(), before);
        assert_eq!(repo.kinds(&["start", "polite"]), ["shared-branch"]);
    }
}

#[test]
fn start_refuses_a_name_that_no_folder_can_carry() {
    let repo = Repo::on_branch("start-name", "feat/polite");
    let before = repo.tree();
    for name in ["../polite", "a/b", ".hidden", "a b"] {
        assert_eq!(repo.kinds(&["start", name]), ["name-unfit"], "{name}");
    }
    assert_eq!(repo.tree(), before);
}

#[test]
fn start_refuses_where_no_branch_and_no_commit_stand() {
    let repo = Repo::bare("start-nowhere");
    assert_eq!(repo.kinds(&["start", "polite"]), ["no-branch"]);
    repo.git(&["init", "--quiet", "--initial-branch", "feat/polite"]);
    assert_eq!(repo.kinds(&["start", "polite"]), ["no-commit"]);
    assert!(repo.tree().is_empty());
}

#[test]
fn start_takes_the_name_of_one_unit() {
    let repo = Repo::on_branch("start-usage", "feat/polite");
    assert_eq!(repo.run(&["start"]).code, 2);
    assert_eq!(repo.run(&["start", "one", "two"]).code, 2);
    assert_eq!(repo.run(&["start", "one", "--loud"]).code, 2);
    assert!(!repo.holds("units"));
}

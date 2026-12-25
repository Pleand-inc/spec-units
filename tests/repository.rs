use std::fs;
use std::path::Path;
use std::process::{Command, Stdio};

const ROOT: &str = env!("CARGO_MANIFEST_DIR");
const SHOUTED: [&str; 5] = ["critical", "important", "never", "shall", "must"];
const PROVEN: [&str; 4] = [
    "is_modified",
    "body_after_modify",
    "stays_after_remove",
    "name_after_rename",
];
const LINT: &str = "node code-checks/scripts/lint-rust.ts --manifest-path Cargo.toml";
const INSTALL_OF_THE_LINT: &str = "pnpm install --frozen-lockfile --ignore-scripts";

fn words_of(text: &str) -> Vec<String> {
    text.split(|character: char| !character.is_ascii_alphabetic())
        .filter(|word| !word.is_empty())
        .map(str::to_ascii_lowercase)
        .collect()
}

fn skill() -> String {
    fs::read_to_string(Path::new(ROOT).join("skills/spec-units/SKILL.md")).unwrap()
}

fn steps_of(text: &str) -> Vec<(String, Vec<usize>)> {
    let mut stages: Vec<(String, Vec<usize>)> = Vec::new();
    for line in text.lines() {
        if let Some(title) = line.strip_prefix("## ") {
            stages.push((title.trim().to_string(), Vec::new()));
        } else if let Some((number, _)) = line.split_once(". ") {
            if let (Ok(number), Some(stage)) = (number.parse::<usize>(), stages.last_mut()) {
                stage.1.push(number);
            }
        }
    }
    stages
        .into_iter()
        .filter(|(_, steps)| !steps.is_empty())
        .collect()
}

#[test]
fn the_skill_gives_twelve_steps_in_four_stages() {
    let stages = steps_of(&skill());
    let expected = [
        ("Propose", vec![1, 2]),
        ("Apply", vec![3, 4]),
        ("Verify", vec![5, 6, 7, 8]),
        ("Update", vec![9, 10, 11, 12]),
    ];
    assert_eq!(stages.len(), expected.len());
    for ((stage, steps), (expected_stage, expected_steps)) in stages.iter().zip(expected) {
        assert_eq!(stage, expected_stage);
        assert_eq!(steps, &expected_steps);
    }
}

#[test]
fn the_skill_shouts_no_word() {
    let words = words_of(&skill());
    for shouted in SHOUTED {
        assert!(!words.iter().any(|word| word == shouted), "{shouted}");
    }
}

#[test]
fn the_skill_names_start_as_the_only_way_to_make_the_folder() {
    let text = skill();
    assert!(text.contains(
        "The folder of a unit is made by `spec-units start <name>`, and in no other way."
    ));
    assert!(!text.contains("mkdir"));
}

#[test]
fn the_skill_places_the_apply_at_the_end_of_the_branch() {
    assert!(skill().contains("Its commit is the last one of the branch before the merge."));
}

fn step_of_the_skill(number: usize) -> String {
    let start = format!("{number}. ");
    skill()
        .lines()
        .find_map(|line| line.strip_prefix(&start).map(str::to_string))
        .unwrap()
}

#[test]
fn the_skill_names_the_review_after_the_delta_and_before_the_building() {
    let propose = step_of_the_skill(2);
    let (before, after) = propose.split_once("the spec delta").unwrap();
    assert!(!before.contains("review the scenarios"), "{before}");
    assert!(after.contains("review the scenarios"), "{after}");
    assert!(step_of_the_skill(4).starts_with("Build to its specs."));
}

#[test]
fn the_skill_says_what_the_review_looks_for_and_what_the_design_holds_of_it() {
    let text = skill();
    let (_, files) = text.split_once("\n## Files\n").unwrap();
    for sentence in [
        "The design holds what the review of the scenarios found, in a section `## Scenario review`.",
        "a clause that no scenario shows",
        "a behavior that every scenario of the requirement lets through",
        "When the review was made, and not before, the section gets the line `Ended: 2026-12-17T09:09:41Z`, with the time in UTC at which it ended.",
        "A requirement that is added or changed after that, for a reason outside the review, is reviewed again, and the section gets one more line `Ended:`.",
    ] {
        assert!(files.contains(sentence), "{sentence}");
    }
}

fn paragraph_that_holds(text: &str, part: &str) -> String {
    text.split("\n\n")
        .find(|paragraph| paragraph.contains(part))
        .unwrap()
        .to_string()
}

#[test]
fn the_skill_says_when_a_unit_gets_a_new_base() {
    let command = "`spec-units rebase --onto <commit>`";
    let paragraph = paragraph_that_holds(&skill(), command);
    let (before, after) = paragraph.split_once(command).unwrap();
    for part in [
        "the work branch took in its base branch, by a rebase or by a merge",
        "a requirement that a delta modifies, removes or renames changed there",
        "write the delta again on the new text of the main spec",
    ] {
        assert!(before.contains(part), "{part}: {before}");
    }
    assert!(
        after.contains(
            "The commit is one of the base branch that holds the new text, and not one of the work branch."
        ),
        "{after}"
    );
}

#[test]
fn the_readme_lists_the_command_that_gives_a_new_base_and_says_when_it_is_run() {
    let section = section_of_the_readme("## Commands");
    assert!(section
        .lines()
        .any(|line| line == "spec-units rebase [<name>] --onto <commit>"));
    let paragraph = paragraph_that_holds(&section, "`rebase` ");
    for part in [
        "`rebase` writes a new commit into `base`",
        "a delta was written again on a requirement that the base branch changed",
        "a commit of the base branch",
        "refuses a revision that names no commit, a commit that is not reachable from `HEAD` and a commit that holds the folder of the unit",
    ] {
        assert!(paragraph.contains(part), "{part}: {paragraph}");
    }
}

fn files_in(folder: &Path, found: &mut Vec<std::path::PathBuf>) {
    let Ok(entries) = fs::read_dir(folder) else {
        return;
    };
    for entry in entries {
        let path = entry.unwrap().path();
        if path.is_dir() {
            files_in(&path, found);
        } else {
            found.push(path);
        }
    }
}

#[test]
fn the_source_holds_no_comment() {
    let root = Path::new(ROOT);
    let mut files = vec![root.join("build.rs")];
    for folder in [
        "src",
        "tests",
        "models",
        "apply-core/src",
        "apply-core/proof",
    ] {
        files_in(&root.join(folder), &mut files);
    }
    let mut read = 0;
    for file in files {
        let kind = file
            .extension()
            .and_then(|kind| kind.to_str())
            .unwrap_or("");
        let openers: &[&str] = match kind {
            "rs" | "qnt" => &["//", "/*"],
            "lean" => &["--", "/-"],
            _ => continue,
        };
        read += 1;
        let text = fs::read_to_string(&file).unwrap();
        for (index, line) in text.lines().enumerate() {
            let line = line.trim_start();
            assert!(
                !openers.iter().any(|opener| line.starts_with(opener)),
                "{}:{}",
                file.display(),
                index + 1
            );
        }
    }
    assert!(read > 20, "{read}");
}

fn section_of_the_readme(heading: &str) -> String {
    let readme = readme();
    let (_, rest) = readme.split_once(heading).unwrap();
    rest.split("\n## ").next().unwrap().to_string()
}

#[test]
fn the_readme_says_what_is_proven() {
    let section = section_of_the_readme("## What is proven");
    for named in [
        "cargo anneal verify --request request.json",
        "0.2.0-alpha.18",
        "are not proven",
        "The tests of `apply-core` cover them.",
    ] {
        assert!(section.contains(named), "{named}");
    }
}

#[test]
fn the_readme_states_what_is_proven_of_each_of_the_four_functions() {
    let section = section_of_the_readme("## What is proven");
    for function in PROVEN {
        let start = format!("| `{function}` | ");
        let row = section.lines().find_map(|line| line.strip_prefix(&start));
        let statement = row.and_then(|row| row.strip_suffix(" |"));
        assert!(
            statement.is_some_and(|statement| statement.split(' ').count() > 5),
            "{function}"
        );
    }
}

#[test]
fn the_binary_depends_on_the_core_alone() {
    let manifest = fs::read_to_string(Path::new(ROOT).join("Cargo.toml")).unwrap();
    let (_, rest) = manifest.split_once("[dependencies]").unwrap();
    let section = rest.split("\n[").next().unwrap();
    let named: Vec<&str> = section
        .lines()
        .filter(|line| !line.trim().is_empty())
        .collect();
    assert_eq!(named, ["apply-core = { path = \"apply-core\" }"]);
}

#[test]
fn the_repository_passes_its_own_check() {
    let output = Command::new(env!("CARGO_BIN_EXE_spec-units"))
        .current_dir(ROOT)
        .arg("check")
        .stdin(Stdio::null())
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn the_specs_of_the_repository_are_in_plain_wording() {
    let specs = Path::new(ROOT).join("specs");
    let mut read = 0;
    if let Ok(entries) = fs::read_dir(&specs) {
        for entry in entries {
            let file = entry.unwrap().path().join("spec.md");
            let Ok(text) = fs::read_to_string(&file) else {
                continue;
            };
            read += 1;
            let words = words_of(&text);
            for shouted in ["shall", "must"] {
                assert!(
                    !words.iter().any(|word| word == shouted),
                    "{}: {shouted}",
                    file.display()
                );
            }
        }
    }
    let filed = Path::new(ROOT).join("units/filed");
    assert!(read > 0 || !filed.is_dir(), "the repository holds no spec");
}

#[test]
fn the_repository_is_offered_under_two_licences() {
    let root = Path::new(ROOT);
    let manifest = fs::read_to_string(root.join("Cargo.toml")).unwrap();
    assert!(manifest.contains("license = \"MIT OR Apache-2.0\""));
    let mit = fs::read_to_string(root.join("LICENSE-MIT")).unwrap();
    assert!(mit.starts_with("MIT License"));
    let apache = fs::read_to_string(root.join("LICENSE-APACHE")).unwrap();
    assert!(apache.contains("Apache License") && apache.contains("Version 2.0, January 2004"));
}

fn workflow() -> String {
    fs::read_to_string(Path::new(ROOT).join(".github/workflows/check.yml")).unwrap()
}

fn block_of(text: &str, key: &str) -> Vec<String> {
    text.lines()
        .skip_while(|line| *line != key)
        .skip(1)
        .take_while(|line| line.starts_with(' '))
        .map(|line| line.trim().to_string())
        .collect()
}

fn releases_of(text: &str) -> Vec<(String, String)> {
    block_of(text, "env:")
        .iter()
        .filter_map(|line| line.split_once("_RELEASE: "))
        .map(|(tool, release)| (tool.to_string(), release.to_string()))
        .collect()
}

fn line_of(text: &str, part: &str) -> Option<usize> {
    text.lines().position(|line| line.contains(part))
}

#[test]
fn the_workflow_starts_on_a_pull_request_alone() {
    assert_eq!(block_of(&workflow(), "on:"), ["pull_request:"]);
}

#[test]
fn the_workflow_runs_on_linux_on_x86_64() {
    let text = workflow();
    let runners: Vec<&str> = text
        .lines()
        .filter_map(|line| line.trim().strip_prefix("runs-on: "))
        .collect();
    assert_eq!(runners.len(), 1);
    for runner in runners {
        assert!(runner.starts_with("ubuntu-"), "{runner}");
        assert!(!runner.ends_with("-arm"), "{runner}");
    }
}

#[test]
fn the_workflow_runs_the_build_the_check_and_the_tests_in_that_order() {
    let text = workflow();
    let commands: Vec<&str> = text
        .lines()
        .filter_map(|line| line.trim().strip_prefix("- run: "))
        .collect();
    assert_eq!(
        commands,
        [
            "cargo build --release --locked",
            "target/release/spec-units check",
            "cargo test --workspace",
        ]
    );
}

#[test]
fn the_workflow_puts_the_tools_on_the_runner_before_the_tests() {
    let text = workflow();
    let tests = line_of(&text, "cargo test --workspace").unwrap();
    for tool in [
        "@informalsystems/quint@",
        "actions/setup-java@",
        "cargo install cargo-anneal",
        "cargo anneal setup",
    ] {
        let step = line_of(&text, tool);
        assert!(step.is_some_and(|step| step < tests), "{tool}");
    }
}

#[test]
fn the_workflow_names_one_whole_release_of_each_tool() {
    let text = workflow();
    let releases = releases_of(&text);
    let tools: Vec<&str> = releases.iter().map(|(tool, _)| tool.as_str()).collect();
    assert_eq!(tools, ["RUST", "NODE", "PNPM", "QUINT", "JAVA", "ANNEAL"]);
    for (tool, release) in &releases {
        let parts: Vec<&str> = release.split('.').collect();
        assert!(parts.len() >= 3, "{tool}: {release}");
        assert!(
            parts.iter().take(2).all(|part| part.parse::<u32>().is_ok()),
            "{tool}: {release}"
        );
    }
    for moving in ["stable", "latest", "nightly", "lts"] {
        assert!(
            !words_of(&text).iter().any(|word| word == moving),
            "{moving}"
        );
    }
}

#[test]
fn the_workflow_installs_the_release_of_anneal_that_the_readme_names() {
    let releases = releases_of(&workflow());
    let anneal = releases.iter().find(|(tool, _)| tool == "ANNEAL").unwrap();
    assert!(readme().contains(&format!("`cargo-anneal` {}", anneal.1)));
}

fn readme() -> String {
    fs::read_to_string(Path::new(ROOT).join("README.md")).unwrap()
}

fn code_of(text: &str) -> Vec<&str> {
    text.split('`').skip(1).step_by(2).collect()
}

fn paragraph_on_the_test_of_the_proof() -> String {
    let text = readme();
    let (_, rest) = text.split_once("## Testing").unwrap();
    let section = rest.split("\n## ").next().unwrap();
    let paragraph = section
        .split("\n\n")
        .find(|paragraph| code_of(paragraph).contains(&"cargo anneal verify"))
        .unwrap();
    paragraph.to_string()
}

fn sentence_on_the_setup_of_anneal() -> String {
    let paragraph = paragraph_on_the_test_of_the_proof();
    let sentence = paragraph
        .split(". ")
        .find(|sentence| code_of(sentence).contains(&"cargo anneal setup"))
        .unwrap();
    sentence.to_string()
}

#[test]
fn the_readme_names_the_command_that_fetches_the_toolchain_of_anneal() {
    assert!(sentence_on_the_setup_of_anneal().contains("fetches the toolchain of anneal"));
}

#[test]
fn the_readme_says_that_the_tests_of_the_proof_fail_without_the_toolchain() {
    assert!(sentence_on_the_setup_of_anneal().contains("the tests of the proof fail without it"));
}

#[test]
fn the_workflow_runs_the_setup_that_the_readme_names_before_the_tests() {
    let text = workflow();
    let tests = line_of(&text, "cargo test --workspace").unwrap();
    let sentence = sentence_on_the_setup_of_anneal();
    let named: Vec<&str> = code_of(&sentence)
        .into_iter()
        .filter(|code| code.starts_with("cargo anneal"))
        .collect();
    assert_eq!(named.len(), 1);
    for command in named {
        let step = text.lines().position(|line| line.trim() == command);
        assert!(step.is_some_and(|step| step < tests), "{command}");
    }
}

fn sentence_on_another_computer() -> String {
    let paragraph = paragraph_on_the_test_of_the_proof();
    let sentence = paragraph
        .split(". ")
        .find(|sentence| sentence.starts_with("On another computer "))
        .unwrap();
    sentence.to_string()
}

#[test]
fn the_readme_says_which_computer_the_toolchain_of_anneal_is_built_for() {
    let paragraph = paragraph_on_the_test_of_the_proof();
    assert!(paragraph
        .split(". ")
        .any(|sentence| sentence == "The toolchain is built for x86-64 Linux with glibc alone"));
}

#[test]
fn the_readme_says_that_the_setup_fetches_nothing_on_another_computer() {
    assert!(sentence_on_another_computer().contains("`cargo anneal setup` fetches nothing"));
}

#[test]
fn the_readme_says_that_the_tests_that_verify_fail_on_another_computer() {
    assert!(
        sentence_on_another_computer().contains("the tests that run `cargo anneal verify` fail")
    );
}

#[test]
fn the_readme_says_that_the_check_of_a_pull_request_runs_the_tests_that_verify() {
    assert!(sentence_on_another_computer().contains("the check of a pull request runs them"));
}

#[test]
fn the_readme_names_no_other_computer_to_run_the_proof_on() {
    let text = readme().to_lowercase();
    for way in [
        "container",
        "docker",
        "podman",
        "emulat",
        "qemu",
        "virtual machine",
    ] {
        assert!(!text.contains(way), "{way}");
    }
}

#[test]
fn the_readme_holds_no_command_that_installs_beyond_the_packages_of_the_lint() {
    let text = readme();
    let installs: Vec<&str> = code_of(&text)
        .into_iter()
        .filter(|code| words_of(code).iter().any(|word| word == "install"))
        .collect();
    assert_eq!(installs, [INSTALL_OF_THE_LINT]);
}

#[test]
fn the_workflow_gives_the_permission_to_read_contents_alone() {
    let text = workflow();
    assert_eq!(block_of(&text, "permissions:"), ["contents: read"]);
    let given = text
        .lines()
        .filter(|line| line.trim().starts_with("permissions:"))
        .count();
    assert_eq!(given, 1);
}

#[test]
fn the_workflow_uses_no_secret() {
    assert!(!workflow().contains("secrets."));
}

#[test]
fn the_workflow_names_each_action_by_the_hash_of_a_commit() {
    let text = workflow();
    let actions: Vec<&str> = text
        .lines()
        .filter_map(|line| line.trim().strip_prefix("- uses: "))
        .collect();
    assert_ne!(actions, Vec::<&str>::new());
    for action in actions {
        let (_, hash) = action.split_once('@').unwrap();
        assert_eq!(hash.len(), 40, "{action}");
        assert!(
            hash.chars().all(|character| character.is_ascii_hexdigit()),
            "{action}"
        );
    }
}

#[test]
fn the_workflow_saves_no_cache_and_uploads_no_file() {
    let text = workflow();
    let words = words_of(&text);
    for kept in ["upload", "artifact"] {
        assert!(!words.iter().any(|word| word == kept), "{kept}");
    }
    for saving in ["actions/cache@", "actions/cache/save@"] {
        assert!(!text.contains(saving), "{saving}");
    }
}

fn tools_workflow() -> String {
    fs::read_to_string(Path::new(ROOT).join(".github/workflows/keep-the-tools.yml")).unwrap()
}

fn step_of_the_action(text: &str, action: &str) -> Vec<String> {
    text.split("\n      - ")
        .find(|step| step.starts_with(&format!("uses: {action}@")))
        .unwrap()
        .lines()
        .map(|line| line.trim().to_string())
        .collect()
}

fn value_of(step: &[String], key: &str) -> String {
    step.iter()
        .find_map(|line| line.strip_prefix(&format!("{key}: ")))
        .unwrap()
        .to_string()
}

#[test]
fn the_run_restores_the_binary_that_the_workflow_of_the_tools_saves_and_reads_nothing_else() {
    let text = workflow();
    let restores: Vec<&str> = text
        .lines()
        .filter(|line| line.contains("actions/cache"))
        .collect();
    assert_eq!(restores.len(), 1, "{restores:?}");
    assert!(!text.contains("download-artifact"));
    let restore = step_of_the_action(&text, "actions/cache/restore");
    let save = step_of_the_action(&tools_workflow(), "actions/cache/save");
    assert_eq!(value_of(&restore, "path"), "~/.cargo/bin/cargo-anneal");
    assert_eq!(value_of(&restore, "path"), value_of(&save, "path"));
    assert_eq!(
        value_of(&restore, "key"),
        "cargo-anneal-${{ env.ANNEAL_RELEASE }}"
    );
    assert!(
        line_of(&text, "actions/cache/restore@").unwrap()
            < line_of(&text, "cargo install cargo-anneal").unwrap()
    );
}

fn command_that_puts_anneal_on_the_runner() -> String {
    let text = workflow();
    let lines: Vec<&str> = text.lines().collect();
    let start = lines
        .iter()
        .position(|line| line.contains("Put cargo-anneal and its toolchain on the runner"))
        .unwrap();
    lines[start + 2..]
        .iter()
        .take_while(|line| line.starts_with("          "))
        .map(|line| line.trim_start())
        .collect::<Vec<_>>()
        .join("\n")
}

fn calls_of_cargo_with_a_binary_that_prints(release: &str) -> (bool, String) {
    let folder = folder_of_a_cargo_that_prints(release);
    let calls = folder.join("calls");
    let cargo = folder.join("cargo");
    fs::write(
        &cargo,
        format!(
            "#!/bin/sh\necho \"$*\" >> {}\nif [ \"$1 $2\" = \"anneal --version\" ]; then echo \"cargo-anneal {release}\"; fi\n",
            calls.display()
        ),
    )
    .unwrap();
    Command::new("chmod")
        .arg("+x")
        .arg(&cargo)
        .status()
        .unwrap();
    let status = Command::new("bash")
        .arg("-e")
        .arg("-c")
        .arg(command_that_puts_anneal_on_the_runner())
        .env(
            "PATH",
            format!("{}:{}", folder.display(), std::env::var("PATH").unwrap()),
        )
        .env("ANNEAL_RELEASE", "0.2.0-alpha.18")
        .status()
        .unwrap();
    let text = fs::read_to_string(&calls).unwrap();
    fs::remove_dir_all(&folder).unwrap();
    (status.success(), text)
}

fn folder_of_a_cargo_that_prints(release: &str) -> std::path::PathBuf {
    let folder = std::env::temp_dir().join(format!(
        "spec-units-anneal-{}-{release}",
        std::process::id()
    ));
    fs::create_dir_all(&folder).unwrap();
    folder
}

#[test]
fn a_binary_of_the_release_is_not_built_again() {
    assert_eq!(
        calls_of_cargo_with_a_binary_that_prints("0.2.0-alpha.18"),
        (true, "anneal --version\nanneal setup\n".to_string())
    );
}

#[test]
fn a_binary_of_another_release_is_built_with_the_release_of_the_workflow() {
    assert_eq!(
        calls_of_cargo_with_a_binary_that_prints("0.2.0-alpha.17"),
        (
            true,
            "anneal --version\ninstall cargo-anneal --version 0.2.0-alpha.18 --locked\nanneal setup\n"
                .to_string()
        )
    );
}

#[test]
fn the_workflow_of_the_tools_starts_on_a_push_to_develop_that_changes_a_workflow() {
    let text = tools_workflow();
    assert_eq!(
        block_of(&text, "on:"),
        [
            "push:",
            "branches:",
            "- develop",
            "paths:",
            "- .github/workflows/check.yml",
            "- .github/workflows/keep-the-tools.yml",
        ]
    );
}

#[test]
fn the_workflow_of_the_tools_reads_the_release_from_the_workflow_of_pull_requests() {
    let text = tools_workflow();
    assert!(!text.contains("0.2.0"), "{text}");
    assert!(text.contains("sed -n 's/^  ANNEAL_RELEASE: //p' .github/workflows/check.yml"));
    assert!(text.contains(
        "cargo install cargo-anneal --version \"${{ steps.release.outputs.anneal }}\" --locked"
    ));
    let save = step_of_the_action(&text, "actions/cache/save");
    assert_eq!(
        value_of(&save, "key"),
        "cargo-anneal-${{ steps.release.outputs.anneal }}"
    );
}

#[test]
fn the_workflow_of_the_tools_runs_on_linux_on_x86_64_and_saves_in_its_last_step() {
    let text = tools_workflow();
    assert!(text.contains("\n    runs-on: ubuntu-24.04\n"));
    let last = text.split("\n      - ").last().unwrap();
    assert!(last.starts_with("uses: actions/cache/save@"), "{last}");
}

#[test]
fn the_workflow_of_the_tools_reads_contents_alone_names_no_secret_and_names_actions_by_hash() {
    let text = tools_workflow();
    assert_eq!(block_of(&text, "permissions:"), ["contents: read"]);
    assert!(!text.contains("secrets."));
    let actions: Vec<&str> = text
        .lines()
        .filter_map(|line| line.trim().strip_prefix("- uses: "))
        .collect();
    assert_eq!(actions.len(), 2);
    for action in actions {
        let (_, hash) = action.split_once('@').unwrap();
        assert_eq!(hash.len(), 40, "{action}");
        assert!(hash.chars().all(|character| character.is_ascii_hexdigit()));
    }
}

const CHECK_OF_WORKFLOWS: &str =
    "node code-checks/scripts/check-workflows.ts --runner ubuntu-24.04";

#[test]
fn one_step_runs_the_check_of_workflows_after_the_install_of_the_lint() {
    let steps = steps_of_the_workflow();
    let commands: Vec<&String> = steps
        .iter()
        .flatten()
        .filter(|line| line.contains("check-workflows"))
        .collect();
    assert_eq!(commands, [CHECK_OF_WORKFLOWS]);
    let (at, step) = step_that_runs(CHECK_OF_WORKFLOWS);
    assert!(
        !step
            .iter()
            .any(|line| line.contains("working-directory") || line.starts_with("if:")),
        "{step:?}"
    );
    assert!(!step.iter().any(|line| line.contains("continue-on-error")));
    assert!(at > step_that_runs(INSTALL_OF_THE_LINT).0);
}

fn steps_of_the_workflow() -> Vec<Vec<String>> {
    workflow()
        .split("\n      - ")
        .skip(1)
        .map(|step| {
            step.lines()
                .map(|line| line.trim().trim_start_matches("run: ").to_string())
                .collect()
        })
        .collect()
}

fn runs(step: &[String], start: &str) -> bool {
    step.iter().any(|line| line.starts_with(start))
}

#[test]
fn the_workflow_checks_the_format_with_one_command_that_ends_at_check() {
    let steps = steps_of_the_workflow();
    let commands: Vec<&String> = steps
        .iter()
        .flatten()
        .filter(|line| line.starts_with("cargo fmt"))
        .collect();
    assert_eq!(commands, ["cargo fmt --all --check"]);
}

#[test]
fn the_workflow_holds_no_condition() {
    let text = workflow();
    let conditions: Vec<&str> = text
        .lines()
        .map(|line| line.trim().trim_start_matches("- "))
        .filter(|line| line.starts_with("if:"))
        .collect();
    assert!(conditions.is_empty(), "{conditions:?}");
}

#[test]
fn the_workflow_lets_no_step_fail_without_failing_the_run() {
    assert!(!workflow().contains("continue-on-error"));
}

#[test]
fn the_workflow_installs_rustfmt_with_the_release_of_rust_that_it_names() {
    let steps = steps_of_the_workflow();
    let installs: Vec<&String> = steps
        .iter()
        .flatten()
        .filter(|line| line.starts_with("rustup toolchain install"))
        .collect();
    assert_eq!(installs.len(), 1);
    for install in installs {
        let words: Vec<&str> = install.split(' ').collect();
        assert!(words.contains(&"\"$RUST_RELEASE\""), "{install}");
        assert!(
            words
                .windows(2)
                .any(|pair| pair == ["--component", "rustfmt"]),
            "{install}"
        );
    }
}

#[test]
fn the_step_after_the_one_that_puts_rust_on_the_runner_checks_the_format() {
    let steps = steps_of_the_workflow();
    let next = steps
        .iter()
        .skip_while(|step| !runs(step, "rustup toolchain install"))
        .nth(1)
        .unwrap();
    assert!(runs(next, "cargo fmt --all --check"), "{next:?}");
}

fn step_that_runs(start: &str) -> (usize, Vec<String>) {
    steps_of_the_workflow()
        .into_iter()
        .enumerate()
        .find(|(_, step)| runs(step, start))
        .unwrap()
}

fn holds(step: &[String], whole: &str) -> bool {
    step.iter().any(|line| line == whole)
}

#[test]
fn one_step_of_the_workflow_runs_the_lint_with_no_word_after_it() {
    let steps = steps_of_the_workflow();
    let commands: Vec<&String> = steps
        .iter()
        .flatten()
        .filter(|line| line.contains("lint-rust"))
        .collect();
    assert_eq!(commands, [LINT]);
}

#[test]
fn the_step_of_the_lint_names_no_folder_to_run_in() {
    let step = step_that_runs(LINT).1;
    assert!(
        !step.iter().any(|line| line.contains("working-directory")),
        "{step:?}"
    );
}

#[test]
fn the_step_of_the_lint_comes_after_node_and_before_the_tools_of_the_tests() {
    let lint = step_that_runs(LINT).0;
    assert!(step_that_runs("uses: actions/setup-node@").0 < lint);
    for tool in [
        "npm install --global \"@informalsystems/quint@",
        "uses: actions/setup-java@",
        "cargo install cargo-anneal",
    ] {
        assert!(lint < step_that_runs(tool).0, "{tool}");
    }
}

#[test]
fn the_checkout_takes_the_submodule_in_before_the_lint() {
    let (place, step) = step_that_runs("uses: actions/checkout@");
    assert!(holds(&step, "submodules: true"), "{step:?}");
    assert!(place < step_that_runs(LINT).0);
}

#[test]
fn the_step_that_puts_rust_on_the_runner_installs_clippy_before_the_lint() {
    let (place, step) = step_that_runs("rustup toolchain install");
    let components = step
        .iter()
        .filter(|line| line.starts_with("rustup toolchain install \"$RUST_RELEASE\" "))
        .filter(|line| line.contains(" --component clippy"))
        .count();
    assert_eq!(components, 1, "{step:?}");
    assert!(place < step_that_runs(LINT).0);
}

#[test]
fn the_packages_of_the_lint_are_installed_in_code_checks_after_pnpm_and_before_the_lint() {
    let pnpm = step_that_runs("npm install --global \"pnpm@$PNPM_RELEASE\"").0;
    let (place, step) = step_that_runs(INSTALL_OF_THE_LINT);
    assert!(holds(&step, INSTALL_OF_THE_LINT), "{step:?}");
    assert!(holds(&step, "working-directory: code-checks"), "{step:?}");
    assert!(pnpm < place);
    assert!(place < step_that_runs(LINT).0);
}

#[test]
fn a_step_fetches_the_crates_with_the_lock_file_as_it_is_before_the_lint() {
    let (place, step) = step_that_runs("cargo fetch");
    assert!(holds(&step, "cargo fetch --locked"), "{step:?}");
    assert!(place < step_that_runs(LINT).0);
}

#[test]
fn one_step_compares_each_release_that_the_workflow_names_with_the_tool_on_the_runner() {
    let step = step_that_runs("rustc --version").1;
    for (tool, _) in releases_of(&workflow()) {
        let release = format!("${tool}_RELEASE");
        let compared = step.iter().filter(|line| line.contains(&release)).count();
        assert_eq!(compared, 1, "{tool}");
    }
}

#[test]
fn the_repository_names_one_submodule_code_checks_on_the_branch_main() {
    let text = fs::read_to_string(Path::new(ROOT).join(".gitmodules")).unwrap();
    let lines: Vec<&str> = text.lines().map(str::trim).collect();
    assert_eq!(
        lines,
        [
            "[submodule \"code-checks\"]",
            "path = code-checks",
            "url = https://github.com/Pleand-inc/code-checks.git",
            "branch = main",
        ]
    );
}

#[test]
fn the_folder_code_checks_is_the_commit_of_a_submodule_and_nothing_more() {
    let output = Command::new("git")
        .current_dir(ROOT)
        .args(["ls-files", "--stage", "--", "code-checks"])
        .stdin(Stdio::null())
        .output()
        .unwrap();
    let listed = String::from_utf8(output.stdout).unwrap();
    let entries: Vec<&str> = listed.lines().collect();
    assert_eq!(entries.len(), 1, "{listed}");
    for entry in entries {
        assert!(
            entry.starts_with("160000 ") && entry.ends_with("\tcode-checks"),
            "{entry}"
        );
    }
}

#[test]
fn the_readme_names_the_two_commands_that_give_what_the_lint_needs() {
    let part = section_of_the_readme("## Linting");
    let code = code_of(&part);
    for named in [
        "git submodule update --init",
        INSTALL_OF_THE_LINT,
        "code-checks",
    ] {
        assert!(code.contains(&named), "{named}");
    }
}

#[test]
fn the_readme_gives_the_command_of_the_lint_that_the_workflow_runs() {
    let step = step_that_runs("node code-checks/").1;
    let run: Vec<&String> = step
        .iter()
        .filter(|line| line.starts_with("node "))
        .collect();
    let part = section_of_the_readme("## Linting");
    let given: Vec<&str> = part
        .lines()
        .filter(|line| line.starts_with("node "))
        .collect();
    assert_eq!(given.len(), 1, "{given:?}");
    assert_eq!(run, given);
}

#[test]
fn the_readme_names_the_releases_of_node_and_of_pnpm_that_the_workflow_names() {
    let part = section_of_the_readme("## Linting");
    let releases = releases_of(&workflow());
    for (tool, name) in [("NODE", "Node"), ("PNPM", "pnpm")] {
        let release = releases.iter().find(|(named, _)| named == tool).unwrap();
        assert!(part.contains(&format!("{name} {}", release.1)), "{name}");
    }
}

fn rust_files_of_the_tests() -> Vec<String> {
    let tests = Path::new(ROOT).join("tests");
    let mut files = Vec::new();
    files_in(&tests, &mut files);
    let mut names: Vec<String> = files
        .iter()
        .filter(|file| file.extension().is_some_and(|kind| kind == "rs"))
        .map(|file| {
            file.strip_prefix(&tests)
                .unwrap()
                .to_string_lossy()
                .into_owned()
        })
        .collect();
    names.sort();
    names
}

fn rust_files_outside_the_commands() -> Vec<String> {
    rust_files_of_the_tests()
        .into_iter()
        .filter(|file| !file.starts_with("commands/"))
        .collect()
}

#[test]
fn the_rust_files_outside_the_commands_are_the_model_the_proof_and_the_repository() {
    assert_eq!(
        rust_files_outside_the_commands(),
        ["model.rs", "proof.rs", "repository.rs"]
    );
}

#[test]
fn the_binary_of_the_commands_names_the_modules_of_its_tests_and_of_the_helpers() {
    let text = fs::read_to_string(Path::new(ROOT).join("tests/commands/main.rs")).unwrap();
    let modules: Vec<&str> = text
        .lines()
        .filter_map(|line| line.strip_prefix("mod "))
        .collect();
    assert_eq!(
        modules,
        ["apply;", "check;", "common;", "json;", "life;", "rebase;", "start;"]
    );
}

#[test]
fn no_file_of_tests_outside_the_commands_takes_a_module_in() {
    for file in rust_files_outside_the_commands() {
        let text = fs::read_to_string(Path::new(ROOT).join("tests").join(&file)).unwrap();
        for (index, line) in text.lines().enumerate() {
            let line = line.trim_start();
            let takes_a_module_in = ["mod ", "pub mod ", "#[path"]
                .iter()
                .any(|start| line.starts_with(start));
            assert!(!takes_a_module_in, "{file}:{}", index + 1);
        }
    }
}

fn files_of_the_repository() -> Vec<String> {
    let output = Command::new("git")
        .current_dir(ROOT)
        .args(["ls-files", "--cached", "--others", "--exclude-standard"])
        .stdin(Stdio::null())
        .output()
        .unwrap();
    String::from_utf8(output.stdout)
        .unwrap()
        .lines()
        .map(str::to_string)
        .collect()
}

fn files_named(names: &[&str]) -> Vec<String> {
    files_of_the_repository()
        .into_iter()
        .filter(|file| names.contains(&file.rsplit('/').next().unwrap_or(file)))
        .collect()
}

#[test]
fn the_search_of_the_repository_finds_a_file_by_its_name() {
    assert_eq!(files_named(&["Cargo.lock"]), ["Cargo.lock"]);
}

#[test]
fn no_file_of_the_repository_names_another_toolchain() {
    let found = files_named(&["rust-toolchain.toml", "rust-toolchain"]);
    assert!(found.is_empty(), "{found:?}");
}

#[test]
fn the_repository_holds_no_file_of_settings_for_rustfmt() {
    let found = files_named(&["rustfmt.toml", ".rustfmt.toml"]);
    assert!(found.is_empty(), "{found:?}");
}

#[test]
fn no_rust_file_holds_an_attribute_of_rustfmt() {
    let files: Vec<String> = files_of_the_repository()
        .into_iter()
        .filter(|file| Path::new(file).extension().is_some_and(|kind| kind == "rs"))
        .collect();
    assert!(files.iter().any(|file| file == "tests/repository.rs"));
    for file in files {
        let text = fs::read_to_string(Path::new(ROOT).join(&file)).unwrap();
        for (index, line) in text.lines().enumerate() {
            let line = line.trim_start();
            let attribute = line.starts_with("#[") || line.starts_with("#![");
            assert!(
                !(attribute && line.contains("rustfmt")),
                "{file}:{}",
                index + 1
            );
        }
    }
}

const FORM: [(&str, &[&str], bool); 7] = [
    ("Summary", &["What changes and why"], false),
    (
        "Merge danger",
        &["cannot be undone", "how far a fault of the change reaches"],
        false,
    ),
    ("Before merging", &["What is done before the merge"], true),
    ("Accepted", &["The limits that the change accepts"], true),
    (
        "Verification",
        &[
            "each command that was run with its result",
            "what was not verified",
        ],
        false,
    ),
    ("After merge", &["What to check after the merge"], false),
    ("Rollback", &["How the change is taken back"], true),
];

fn sections_of_the_form() -> Vec<(String, String)> {
    let form =
        fs::read_to_string(Path::new(ROOT).join(".github/pull_request_template.md")).unwrap();
    form.split("\n## ")
        .map(|section| section.trim_start_matches("## "))
        .filter_map(|section| section.split_once('\n'))
        .map(|(heading, body)| (heading.to_string(), body.to_string()))
        .collect()
}

#[test]
fn the_form_of_a_pull_request_holds_seven_sections_with_a_line_in_angle_brackets() {
    let sections = sections_of_the_form();
    let headings: Vec<&str> = sections
        .iter()
        .map(|(heading, _)| heading.as_str())
        .collect();
    let expected: Vec<&str> = FORM.iter().map(|(heading, _, _)| *heading).collect();
    assert_eq!(headings, expected);
    for (heading, body) in &sections {
        let first = body.lines().find(|line| !line.trim().is_empty()).unwrap();
        assert!(first.contains('<') && first.ends_with('>'), "{heading}");
    }
}

#[test]
fn each_line_of_the_form_asks_for_what_its_section_holds() {
    let sections = sections_of_the_form();
    for ((_, body), (heading, asked, _)) in sections.iter().zip(FORM) {
        for part in asked {
            assert!(body.contains(part), "{heading}: {part}");
        }
    }
}

#[test]
fn the_form_says_when_a_section_is_removed_for_three_sections_alone() {
    let sections = sections_of_the_form();
    for ((_, body), (heading, _, removed)) in sections.iter().zip(FORM) {
        assert_eq!(
            body.contains("Remove this section when"),
            removed,
            "{heading}"
        );
    }
}

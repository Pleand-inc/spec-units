use std::fs;
use std::path::Path;
use std::process::{Command, Stdio};

const ROOT: &str = env!("CARGO_MANIFEST_DIR");
const SHOUTED: [&str; 5] = ["critical", "important", "never", "shall", "must"];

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

#[test]
fn the_readme_says_what_is_proven() {
    let readme = readme();
    let (_, rest) = readme.split_once("## What is proven").unwrap();
    let section = rest.split("\n## ").next().unwrap();
    for named in [
        "body_after_modify",
        "stays_after_remove",
        "name_after_rename",
        "cargo anneal verify --request request.json",
        "0.2.0-alpha.18",
        "are not proven",
        "The tests of `apply-core` cover them.",
    ] {
        assert!(section.contains(named), "{named}");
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
    assert_eq!(tools, ["RUST", "NODE", "QUINT", "JAVA", "ANNEAL"]);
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

#[test]
fn the_readme_holds_no_command_that_installs_a_tool() {
    let text = readme();
    for code in code_of(&text) {
        assert!(
            !words_of(code).iter().any(|word| word == "install"),
            "{code}"
        );
    }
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
    assert!(!actions.is_empty());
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
    let words = words_of(&workflow());
    for kept in ["cache", "upload", "artifact"] {
        assert!(!words.iter().any(|word| word == kept), "{kept}");
    }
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
        .filter(|file| file.ends_with(".rs"))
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

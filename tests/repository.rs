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
    for folder in ["src", "tests", "models", "apply-core/src", "apply-core/proof"] {
        files_in(&root.join(folder), &mut files);
    }
    let mut read = 0;
    for file in files {
        let kind = file.extension().and_then(|kind| kind.to_str()).unwrap_or("");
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
    let readme = fs::read_to_string(Path::new(ROOT).join("README.md")).unwrap();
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
    let named: Vec<&str> = section.lines().filter(|line| !line.trim().is_empty()).collect();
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

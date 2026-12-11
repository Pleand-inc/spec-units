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

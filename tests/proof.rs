#![cfg(test)]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use serde::Deserialize;

const CORE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/apply-core");
const FILES: [&str; 4] = [
    "request.json",
    "src/lib.rs",
    "proof/Spec.lean",
    "proof/Proof.lean",
];
const PROVEN: [&str; 4] = [
    "is_modified",
    "body_after_modify",
    "stays_after_remove",
    "name_after_rename",
];
const THE_SAME_NAME: &str = "    name == modified";
const THE_TEXT_FOR_THE_ANSWER: &str = "        new_body\n    } else {\n        body\n    }";
const ANOTHER_NAME: &str = "    name != removed";
const THE_NAME_FOR_THE_RENAME: &str = "        to\n    } else {\n        name\n    }";

#[derive(Deserialize)]
struct Scope {
    roots: Vec<String>,
}

#[derive(Deserialize)]
struct Request {
    scope: Scope,
}

fn file_of_the_core(file: &str) -> String {
    fs::read_to_string(Path::new(CORE).join(file)).unwrap()
}

fn copy_of_the_core(label: &str) -> PathBuf {
    let folder =
        std::env::temp_dir().join(format!("spec-units-proof-{label}-{}", std::process::id()));
    if folder.exists() {
        fs::remove_dir_all(&folder).unwrap();
    }
    for file in FILES {
        let target = folder.join(file);
        fs::create_dir_all(target.parent().unwrap()).unwrap();
        fs::copy(Path::new(CORE).join(file), &target).unwrap();
    }
    folder
}

fn verify(folder: &Path) -> i32 {
    let anneal = std::env::var("CARGO_ANNEAL").unwrap_or_else(|_| "cargo-anneal".to_string());
    let status = Command::new(&anneal)
        .args(["verify", "--request", "request.json"])
        .current_dir(folder)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .unwrap_or_else(|error| panic!("{anneal} did not run: {error}"));
    status.code().unwrap_or(-1)
}

fn verify_with(label: &str, from: &str, to: &str) -> i32 {
    let folder = copy_of_the_core(label);
    let path = folder.join("src/lib.rs");
    let source = fs::read_to_string(&path).unwrap();
    assert_eq!(
        source.matches(from).count(),
        1,
        "the core holds the changed lines once"
    );
    fs::write(&path, source.replace(from, to)).unwrap();
    let code = verify(&folder);
    fs::remove_dir_all(&folder).unwrap();
    code
}

fn function_of_the_core(name: &str) -> String {
    let source = file_of_the_core("src/lib.rs");
    let (_, rest) = source.split_once(&format!("pub fn {name}(")).unwrap();
    let (function, _) = rest.split_once("\n}\n").unwrap();
    function.to_string()
}

#[test]
fn the_rules_of_the_core_are_proven() {
    let folder = copy_of_the_core("as-written");
    let code = verify(&folder);
    fs::remove_dir_all(&folder).unwrap();
    assert_eq!(code, 0);
}

#[test]
fn a_core_whose_modify_changes_another_body_fails_the_proof() {
    let code = verify_with(
        "modify-every",
        THE_TEXT_FOR_THE_ANSWER,
        "        new_body\n    } else {\n        new_body\n    }",
    );
    assert_eq!(code, 1);
}

#[test]
fn a_core_whose_modify_leaves_the_body_of_the_named_fails_the_proof() {
    let code = verify_with(
        "modify-none",
        THE_TEXT_FOR_THE_ANSWER,
        "        body\n    } else {\n        body\n    }",
    );
    assert_eq!(code, 1);
}

#[test]
fn a_core_in_which_no_requirement_is_the_one_that_a_modify_names_fails_the_proof() {
    let code = verify_with("modified-none", THE_SAME_NAME, "    false");
    assert_eq!(code, 1);
}

#[test]
fn a_core_in_which_every_requirement_is_the_one_that_a_modify_names_fails_the_proof() {
    let code = verify_with("modified-every", THE_SAME_NAME, "    true");
    assert_eq!(code, 1);
}

#[test]
fn a_core_whose_remove_takes_out_another_fails_the_proof() {
    let code = verify_with("remove-another", ANOTHER_NAME, "    name == removed");
    assert_eq!(code, 1);
}

#[test]
fn a_core_whose_remove_keeps_the_named_fails_the_proof() {
    let code = verify_with("remove-none", ANOTHER_NAME, "    true");
    assert_eq!(code, 1);
}

#[test]
fn a_core_whose_remove_takes_out_every_requirement_fails_the_proof() {
    let code = verify_with("remove-every", ANOTHER_NAME, "    false");
    assert_eq!(code, 1);
}

#[test]
fn a_core_whose_rename_changes_another_name_fails_the_proof() {
    let code = verify_with(
        "rename-every",
        THE_NAME_FOR_THE_RENAME,
        "        to\n    } else {\n        to\n    }",
    );
    assert_eq!(code, 1);
}

#[test]
fn a_core_whose_rename_leaves_the_name_of_the_named_fails_the_proof() {
    let code = verify_with(
        "rename-none",
        THE_NAME_FOR_THE_RENAME,
        "        name\n    } else {\n        name\n    }",
    );
    assert_eq!(code, 1);
}

#[test]
fn the_proof_holds_no_sorry() {
    for file in ["proof/Spec.lean", "proof/Proof.lean"] {
        let text = file_of_the_core(file);
        assert!(text.lines().count() > 10, "{file}");
        assert!(!text.contains("sorry"), "{file}");
    }
}

#[test]
fn the_request_names_the_four_proven_functions_alone() {
    let request: Request = serde_json::from_str(&file_of_the_core("request.json")).unwrap();
    assert_eq!(request.scope.roots, PROVEN);
}

#[test]
fn each_proven_function_takes_three_arguments_or_fewer() {
    for name in PROVEN {
        let function = function_of_the_core(name);
        let (arguments, _) = function.split_once(')').unwrap();
        let count = arguments.split(',').count();
        assert!((1..=3).contains(&count), "{name}: {arguments}");
    }
}

#[test]
fn the_rule_of_modify_takes_the_answer_the_body_and_the_new_body() {
    let function = function_of_the_core("body_after_modify");
    assert!(
        function.starts_with("is_modified: bool, body: usize, new_body: usize)"),
        "{function}"
    );
}

#[test]
fn the_list_functions_call_the_proven_rules() {
    for (walks, calls) in [
        (
            "modified",
            "body_after_modify(is_modified(entry.name, name), entry.body, body)",
        ),
        ("removed", "stays_after_remove(entry.name, name)"),
        ("renamed", "name_after_rename(entry.name, from, to)"),
    ] {
        assert!(function_of_the_core(walks).contains(calls), "{walks}");
    }
}

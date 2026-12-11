use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

const CORE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/apply-core");
const FILES: [&str; 4] = [
    "request.json",
    "src/lib.rs",
    "proof/Spec.lean",
    "proof/Proof.lean",
];

fn copy_of_the_core(label: &str) -> PathBuf {
    let folder = std::env::temp_dir().join(format!(
        "spec-units-proof-{label}-{}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&folder);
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
    let _ = fs::remove_dir_all(&folder);
    code
}

#[test]
fn the_rules_of_the_core_are_proven() {
    let folder = copy_of_the_core("as-written");
    let code = verify(&folder);
    let _ = fs::remove_dir_all(&folder);
    assert_eq!(code, 0);
}

#[test]
fn a_core_whose_modify_changes_another_body_fails_the_proof() {
    let code = verify_with(
        "modify",
        "        new_body\n    } else {\n        body\n    }",
        "        new_body\n    } else {\n        new_body\n    }",
    );
    assert_eq!(code, 1);
}

#[test]
fn a_core_whose_remove_takes_out_another_fails_the_proof() {
    let code = verify_with("remove", "    name != removed", "    name == removed");
    assert_eq!(code, 1);
}

#[test]
fn a_core_whose_rename_changes_another_name_fails_the_proof() {
    let code = verify_with(
        "rename",
        "        to\n    } else {\n        name\n    }",
        "        to\n    } else {\n        to\n    }",
    );
    assert_eq!(code, 1);
}

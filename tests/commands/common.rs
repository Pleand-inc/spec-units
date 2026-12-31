#![cfg(test)]

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::thread;

use serde::Deserialize;

pub const GREETING: &str = "# greeting

## Purpose

The tool greets a person.

## Requirements

### Requirement: The tool greets by name

The tool prints the name of the person.

#### Scenario: A name is given

- **WHEN** a person gives the name Ada
- **THEN** the tool prints Hello, Ada

### Requirement: The tool greets in the morning

The tool prints a word for the morning before noon.

#### Scenario: The hour is nine

- **WHEN** the hour is nine
- **THEN** the tool prints Good morning

### Requirement: The tool greets a crowd

The tool prints one line for a crowd.

#### Scenario: Three names are given

- **WHEN** three names are given
- **THEN** the tool prints one line
";

pub const GREETING_DELTA: &str = "## MODIFIED Requirements

### Requirement: The tool greets by name

The tool prints the name of the person and a title when one is given.

#### Scenario: A name is given

- **WHEN** a person gives the name Ada
- **THEN** the tool prints Hello, Ada

#### Scenario: A title is given

- **WHEN** a person gives the title Dr and the name Ada
- **THEN** the tool prints Hello, Dr Ada

## ADDED Requirements

### Requirement: The tool greets at night

The tool prints a word for the night after nine in the evening.

#### Scenario: The hour is twenty-two

- **WHEN** the hour is twenty-two
- **THEN** the tool prints Good night

## REMOVED Requirements

### Requirement: The tool greets a crowd

A crowd is greeted one person at a time.

## RENAMED Requirements

- FROM: `### Requirement: The tool greets in the morning`
- TO: `### Requirement: The tool greets before noon`
";

pub const GREETING_AFTER: &str = "# greeting

## Purpose

The tool greets a person.

## Requirements

### Requirement: The tool greets by name

The tool prints the name of the person and a title when one is given.

#### Scenario: A name is given

- **WHEN** a person gives the name Ada
- **THEN** the tool prints Hello, Ada

#### Scenario: A title is given

- **WHEN** a person gives the title Dr and the name Ada
- **THEN** the tool prints Hello, Dr Ada

### Requirement: The tool greets before noon

The tool prints a word for the morning before noon.

#### Scenario: The hour is nine

- **WHEN** the hour is nine
- **THEN** the tool prints Good morning

### Requirement: The tool greets at night

The tool prints a word for the night after nine in the evening.

#### Scenario: The hour is twenty-two

- **WHEN** the hour is twenty-two
- **THEN** the tool prints Good night
";

pub const FAREWELL_DELTA: &str = "## Purpose

The tool takes leave of a person.

## ADDED Requirements

### Requirement: The tool takes leave by name

The tool prints the name of the person who leaves.

#### Scenario: A name is given

- **WHEN** a person with the name Ada leaves
- **THEN** the tool prints Goodbye, Ada
";

pub const FAREWELL_AFTER: &str = "# farewell

## Purpose

The tool takes leave of a person.

## Requirements

### Requirement: The tool takes leave by name

The tool prints the name of the person who leaves.

#### Scenario: A name is given

- **WHEN** a person with the name Ada leaves
- **THEN** the tool prints Goodbye, Ada
";

pub const DESIGN: &str = "# Design

One more scenario.

## Scenario review

Every clause is shown.

Ended: 2026-12-17T09:09:41Z
";

pub struct Ran {
    pub code: i32,
    pub out: String,
    pub err: String,
}

#[derive(Debug, Deserialize, PartialEq)]
pub struct ProblemPrinted {
    pub kind: String,
    pub path: String,
    pub line: Option<usize>,
    pub unit: Option<String>,
    pub spec: Option<String>,
    pub requirement: Option<String>,
    pub message: String,
}

#[derive(Deserialize)]
pub struct UnitPrinted {
    pub name: String,
    pub lacks: Vec<String>,
    pub proposal: Option<String>,
    pub design: Option<String>,
}

#[derive(Deserialize)]
pub struct Printed {
    pub version: usize,
    pub command: String,
    pub ok: bool,
    pub filed: Option<String>,
    #[serde(default)]
    pub units: Vec<UnitPrinted>,
    pub problems: Vec<ProblemPrinted>,
}

pub struct Repo {
    pub root: PathBuf,
}

impl Drop for Repo {
    fn drop(&mut self) {
        if let Err(error) = fs::remove_dir_all(&self.root) {
            eprintln!("{} was not removed: {error}", self.root.display());
        }
    }
}

fn make_empty(folder: &Path) {
    if folder.exists() {
        fs::remove_dir_all(folder).unwrap();
    }
    fs::create_dir_all(folder).unwrap();
}

fn files_under(folder: &Path, prefix: &str, found: &mut BTreeMap<String, Vec<u8>>) {
    let mut entries: Vec<_> = fs::read_dir(folder)
        .unwrap()
        .map(|entry| entry.unwrap())
        .collect();
    entries.sort_by_key(fs::DirEntry::file_name);
    for entry in entries {
        let name = entry.file_name().to_string_lossy().into_owned();
        if prefix.is_empty() && name == ".git" {
            continue;
        }
        let path = entry.path();
        if path.is_dir() {
            found.insert(format!("{prefix}{name}/"), Vec::new());
            files_under(&path, &format!("{prefix}{name}/"), found);
        } else {
            found.insert(format!("{prefix}{name}"), fs::read(&path).unwrap());
        }
    }
}

impl Repo {
    pub fn bare(label: &str) -> Repo {
        let thread: String = format!("{:?}", thread::current().id())
            .chars()
            .filter(char::is_ascii_digit)
            .collect();
        let root = std::env::temp_dir().join(format!(
            "spec-units-test-{}-{thread}-{label}",
            std::process::id()
        ));
        make_empty(&root);
        Repo { root }
    }

    pub fn on_branch(label: &str, branch: &str) -> Repo {
        let repo = Repo::bare(label);
        repo.git(&["init", "--quiet", "--initial-branch", branch]);
        repo.write("specs/greeting/spec.md", GREETING);
        repo.commit("the greeting");
        repo
    }

    pub fn with_a_unit(label: &str) -> Repo {
        let repo = Repo::on_branch(label, "feat/polite");
        repo.open_a_unit();
        repo
    }

    pub fn with_a_unit_after_the_findings(label: &str, findings: &[(&str, &str)]) -> Repo {
        let repo = Repo::on_branch(label, "feat/polite");
        for (place, text) in findings {
            repo.write(&format!("findings/{place}.md"), text);
        }
        repo.commit("the findings");
        repo.open_a_unit();
        repo
    }

    fn open_a_unit(&self) {
        let ran = self.run(&["start", "polite"]);
        assert_eq!(ran.code, 0, "{}{}", ran.out, ran.err);
        self.write(
            "units/open/polite/proposal.md",
            "# Polite\n\nGreet with a title.\n",
        );
        self.write("units/open/polite/design.md", DESIGN);
        self.write("units/open/polite/specs/greeting/spec.md", GREETING_DELTA);
        self.write("units/open/polite/specs/farewell/spec.md", FAREWELL_DELTA);
    }

    pub fn git(&self, arguments: &[&str]) -> String {
        let output = Command::new("git")
            .arg("-C")
            .arg(&self.root)
            .args(arguments)
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("GIT_AUTHOR_NAME", "A Test")
            .env("GIT_AUTHOR_EMAIL", "test@example.com")
            .env("GIT_COMMITTER_NAME", "A Test")
            .env("GIT_COMMITTER_EMAIL", "test@example.com")
            .stdin(Stdio::null())
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "git {arguments:?}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        String::from_utf8(output.stdout).unwrap().trim().to_string()
    }

    pub fn commit(&self, message: &str) -> String {
        self.git(&["add", "--all"]);
        self.git(&["commit", "--quiet", "--allow-empty", "--message", message]);
        self.git(&["rev-parse", "HEAD"])
    }

    pub fn write(&self, path: &str, text: &str) {
        let file = self.root.join(path);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(file, text).unwrap();
    }

    pub fn write_bytes(&self, path: &str, bytes: &[u8]) {
        let file = self.root.join(path);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(file, bytes).unwrap();
    }

    pub fn read(&self, path: &str) -> String {
        fs::read_to_string(self.root.join(path)).unwrap()
    }

    pub fn remove(&self, path: &str) {
        fs::remove_file(self.root.join(path)).unwrap();
    }

    pub fn holds(&self, path: &str) -> bool {
        self.root.join(path).exists()
    }

    pub fn tree(&self) -> BTreeMap<String, Vec<u8>> {
        let mut found = BTreeMap::new();
        files_under(&self.root, "", &mut found);
        found
    }

    pub fn run(&self, arguments: &[&str]) -> Ran {
        let output = Command::new(env!("CARGO_BIN_EXE_spec-units"))
            .current_dir(&self.root)
            .args(arguments)
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .stdin(Stdio::null())
            .output()
            .unwrap();
        Ran {
            code: output.status.code().unwrap(),
            out: String::from_utf8(output.stdout).unwrap(),
            err: String::from_utf8(output.stderr).unwrap(),
        }
    }

    pub fn line_of_json(&self, arguments: &[&str]) -> (i32, String) {
        let mut all = arguments.to_vec();
        all.push("--json");
        let ran = self.run(&all);
        assert_eq!(ran.out.lines().count(), 1, "{}", ran.out);
        assert_eq!(ran.err, "");
        (ran.code, ran.out)
    }

    pub fn json(&self, arguments: &[&str]) -> (i32, Printed) {
        let (code, line) = self.line_of_json(arguments);
        (code, serde_json::from_str(&line).unwrap())
    }

    pub fn kinds(&self, arguments: &[&str]) -> Vec<String> {
        let (_, printed) = self.json(arguments);
        printed
            .problems
            .into_iter()
            .map(|problem| problem.kind)
            .collect()
    }
}

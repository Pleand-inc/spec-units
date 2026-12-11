# repository

## Purpose

The repository of the tool is open to anyone and keeps its own specs with the tool, so that the tool is used on itself before it is used elsewhere.

## Requirements

### Requirement: The repository is offered under two licences

The repository holds the files `LICENSE-MIT` and `LICENSE-APACHE`, and its `Cargo.toml` gives the licence as `MIT OR Apache-2.0`.

#### Scenario: The licences are read

- **WHEN** the two licence files and `Cargo.toml` are read
- **THEN** one file is the MIT licence, the other is the Apache licence of version 2.0, and `Cargo.toml` holds `license = "MIT OR Apache-2.0"`

### Requirement: The repository keeps its own specs with the tool

The specs of the tool are in `specs/` of the repository, in the form the tool reads, and each change to them is a unit. `spec-units check` at the root of the repository ends with 0.

#### Scenario: The tool checks its own repository

- **WHEN** `spec-units check` runs at the root of the repository
- **THEN** it ends with 0

### Requirement: The specs of the repository are in plain wording

No spec of the repository holds either of the two words of obligation that standards use in capitals, in capitals or not. The test of the repository names the two words.

#### Scenario: The specs are read for the two words

- **WHEN** each word of each file `specs/<name>/spec.md` is compared with the two words that the test names
- **THEN** neither is found

### Requirement: The repository builds from its lock file

`cargo build --release --locked` builds the binary from a clone. The binary depends on no crate beyond `apply-core` of the repository; the tests alone use a crate from outside.

#### Scenario: A clone is built

- **WHEN** `cargo build --release --locked` runs in a clone
- **THEN** it ends with 0 and leaves the binary `target/release/spec-units`

#### Scenario: The dependencies are read

- **WHEN** the section of dependencies of `Cargo.toml` is read
- **THEN** it names `apply-core` and no other crate

### Requirement: The source holds no comment

The Rust, Lean and Quint files of the repository hold no comment. A name says what a thing is for.

#### Scenario: The source is searched for comments

- **WHEN** the Rust, Lean and Quint files are searched for lines that begin a comment
- **THEN** none is found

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

### Requirement: Each pull request is built, checked and tested

The workflow `.github/workflows/check.yml` runs for each pull request, when it is opened and when its branch gets a commit, on a runner of Linux on x86-64. It takes the commit that merges the pull request into its base branch, so that the run says what the base branch would hold after the merge. It runs `cargo build --release --locked`, then `check` of the binary it built at the root of the repository, then `cargo test --workspace`. The run fails when one of the three ends with a number other than 0.

#### Scenario: A pull request is opened or gets a commit

- **WHEN** a pull request is opened, or a commit is pushed to the branch of an open one
- **THEN** the workflow `.github/workflows/check.yml` runs on Linux on x86-64

#### Scenario: The commit that the run takes

- **WHEN** the base branch got a commit after the branch of the pull request left it
- **THEN** the run builds and tests the commit that merges the pull request into the base branch, and not the last commit of the branch of the pull request alone

#### Scenario: The commands of the run

- **WHEN** the steps of the workflow are read
- **THEN** they run `cargo build --release --locked`, then `target/release/spec-units check` at the root of the repository, then `cargo test --workspace`, in that order

#### Scenario: The three commands end with 0

- **WHEN** the build, the check and the tests each end with 0
- **THEN** the run succeeds

#### Scenario: A command ends with another number

- **WHEN** the build, the check or the tests end with a number other than 0
- **THEN** the run fails

### Requirement: The run leaves no test out

The command of the workflow that runs the tests names no test, no package and no filter. Before it runs, the workflow puts on the runner the tools that the tests call: `quint`, Java, and `cargo-anneal` with its toolchain.

#### Scenario: The command that runs the tests

- **WHEN** the command of the workflow that runs the tests is read
- **THEN** it is `cargo test --workspace`, with no word after it

#### Scenario: The tools before the tests

- **WHEN** the step that runs the tests starts
- **THEN** `quint`, `java` and `cargo anneal` each run on the runner, and the toolchain of anneal is installed

#### Scenario: The tests of the replay, of the model and of the proof

- **WHEN** the workflow runs the tests
- **THEN** the tests of `tests/life.rs`, `tests/model.rs` and `tests/proof.rs` run, and the run reports no test as ignored or filtered out

### Requirement: The workflow names the release of each tool

The workflow names one release of Rust, of `quint`, of Java and of `cargo-anneal`, each by its whole number and not by a line of releases such as `stable` or `21`, and puts that release on the runner. The release of `cargo-anneal` is the one that the readme names, and the toolchain of anneal is the one that this release fetches, so the workflow names no release for it.

#### Scenario: The releases of the tools

- **WHEN** the workflow is read
- **THEN** it names one release of Rust, of `quint`, of Java and of `cargo-anneal`, each by its whole number

#### Scenario: A line of releases

- **WHEN** the workflow is searched for a tool named by a line of releases, such as `stable`, `latest` or a number without its last part
- **THEN** none is found

#### Scenario: The releases on the runner

- **WHEN** Rust, `quint`, Java and `cargo-anneal` each print their release on the runner
- **THEN** each is the release that the workflow names

#### Scenario: The release of anneal in the readme and in the workflow

- **WHEN** the release of `cargo-anneal` that the workflow installs is compared with the one that the readme names
- **THEN** the two are the same

### Requirement: The run of a pull request reads the repository and nothing more

The workflow starts on the event `pull_request` and on no other. It gives the token of the run the permission to read the contents of the repository and no other permission, and it uses no secret. It names each action that it uses by the whole hash of a commit. It saves no cache and uploads no file, so a run leaves nothing behind but its log.

#### Scenario: A pull request from a fork

- **WHEN** a pull request from a fork starts the workflow
- **THEN** the token of the run reads the contents of the repository and writes nothing

#### Scenario: A pull request from a branch of the repository

- **WHEN** a pull request from a branch of the repository starts the workflow
- **THEN** the token of the run reads the contents of the repository and writes nothing

#### Scenario: The permissions of the workflow

- **WHEN** the permissions that the workflow gives are read
- **THEN** the permission to read contents is the only one

#### Scenario: The events of the workflow

- **WHEN** the events that start the workflow are read
- **THEN** `pull_request` is the only one

#### Scenario: The secrets of the workflow

- **WHEN** the workflow is searched for a secret
- **THEN** none is found

#### Scenario: The actions of the workflow

- **WHEN** each line of the workflow that uses an action is read
- **THEN** it names the action by a hash of 40 characters, and by no tag and no branch

#### Scenario: What a run leaves behind

- **WHEN** the workflow is searched for a step that saves a cache or uploads a file
- **THEN** none is found

### Requirement: The repository gives the form of the body of a pull request

The file `.github/pull_request_template.md` holds the form of the body of a pull request: the sections Summary, Merge danger, Before merging, Accepted, Verification, After merge and Rollback, in that order. Under each heading a line in angle brackets says what the section holds: Summary, what changes and why; Merge danger, whether the change can be undone and how far a fault of it reaches; Before merging, what is done before the merge; Accepted, the limits that the change accepts; Verification, each command that was run with its result, and what was not verified; After merge, what to check after the merge; Rollback, how the change is taken back. The lines of Before merging, Accepted and Rollback say when the section is removed.

#### Scenario: The form is read

- **WHEN** `.github/pull_request_template.md` is read
- **THEN** it holds the seven headings in that order, each with a line in angle brackets under it

#### Scenario: What each line asks for

- **WHEN** the lines in angle brackets are read
- **THEN** each asks for what the requirement gives for its section

#### Scenario: A section that a body may leave out

- **WHEN** the lines under Before merging, Accepted and Rollback are read
- **THEN** each says when the section is removed, and the lines under the other four headings do not

### Requirement: The readme names the command that fetches the toolchain of anneal

The paragraph of the section Testing of the readme that names `cargo anneal verify` names `cargo anneal setup` as the command that fetches the toolchain of anneal, and says that the tests of the proof fail without that toolchain. A step of the workflow runs that command before the tests.

#### Scenario: The paragraph on the test of the proof

- **WHEN** the paragraph of the section Testing of the readme that names `cargo anneal verify` is read
- **THEN** it names `cargo anneal setup` as the command that fetches the toolchain of anneal

#### Scenario: A computer without the toolchain

- **WHEN** the paragraph of the section Testing of the readme that names `cargo anneal verify` is read
- **THEN** it says that the tests of the proof fail without the toolchain of anneal

#### Scenario: The command in the readme and in the workflow

- **WHEN** the steps of the workflow that come before the tests are searched for the command that the readme names
- **THEN** one of them runs it

### Requirement: The readme names no command that installs a tool of the tests

The readme holds no command that installs `quint`, Java or `cargo-anneal`, the tools that the tests call.

#### Scenario: The readme is searched for a command that installs a tool

- **WHEN** the readme is searched for a command that installs `quint`, Java or `cargo-anneal`
- **THEN** none is found

### Requirement: The run checks the format of the code

The workflow runs `cargo fmt --all --check` for each pull request, with the rustfmt of the release of Rust that the workflow names. The step holds no condition, and it is the step right after the one that puts Rust on the runner, before any tool of the tests is put there. The run fails when the command ends with a number other than 0, which it does when a Rust file of the workspace is not in the format that `cargo fmt --all` gives.

#### Scenario: The command that checks the format

- **WHEN** the steps of the workflow are read
- **THEN** one of them runs `cargo fmt --all --check`, with no word after it

#### Scenario: The step runs for each pull request

- **WHEN** the workflow is searched for a condition on a step
- **THEN** none is found

#### Scenario: The rustfmt of the release

- **WHEN** the step of the workflow that puts Rust on the runner is read
- **THEN** it installs the component `rustfmt` with the release of Rust that the workflow names

#### Scenario: No file names another toolchain

- **WHEN** the repository is searched for a file named `rust-toolchain.toml` or `rust-toolchain`
- **THEN** none is found, so the step runs the rustfmt that the step before it installed

#### Scenario: The place of the step

- **WHEN** the steps of the workflow are read in their order
- **THEN** the step that checks the format is the next step after the one that puts Rust on the runner

#### Scenario: Every file is in the format

- **WHEN** every Rust file of the workspace is in the format that `cargo fmt --all` gives
- **THEN** the command ends with 0 and the run goes on to the next step

#### Scenario: A file is not in the format

- **WHEN** a Rust file of the workspace differs from what `cargo fmt --all` gives for it
- **THEN** the command ends with a number other than 0 and the run fails

### Requirement: The repository gives rustfmt no settings

The repository holds no file of settings for rustfmt, and no Rust file of the workspace holds an attribute of rustfmt, so the format of the code is the one that rustfmt gives without settings.

#### Scenario: The repository is searched for settings of rustfmt

- **WHEN** the repository is searched for a file named `rustfmt.toml` or `.rustfmt.toml`
- **THEN** none is found

#### Scenario: The code is searched for an attribute of rustfmt

- **WHEN** the Rust files of the workspace are searched for an attribute that names `rustfmt`, such as one that tells it to skip an item
- **THEN** none is found

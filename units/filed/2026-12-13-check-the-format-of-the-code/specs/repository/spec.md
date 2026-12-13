## ADDED Requirements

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

## MODIFIED Requirements

### Requirement: The run checks the format of the code

The workflow runs `cargo fmt --all --check` for each pull request, with the rustfmt of the release of Rust that the workflow names. The step holds no condition, and it is the step right after the one that puts Rust on the runner, before any tool of the tests is put there. The run fails when the command ends with a number other than 0, which it does when a Rust file of the workspace is not in the format that `cargo fmt --all` gives.

#### Scenario: The command that checks the format

- **WHEN** the steps of the workflow are read
- **THEN** one of them runs `cargo fmt --all --check`, with no word after it

#### Scenario: The step runs for each pull request

- **WHEN** the workflow is searched for a condition on a step
- **THEN** the one step that holds a condition is the step that fails when the version is not new, so the step that checks the format holds none

#### Scenario: The rustfmt of the release

- **WHEN** the step of the workflow that puts Rust on the runner is read
- **THEN** it installs the component `rustfmt` with the release of Rust that the workflow names

#### Scenario: No file names another toolchain

- **WHEN** the repository is searched for a file named `rust-toolchain.toml` or `rust-toolchain`
- **THEN** none is found, so the step runs the rustfmt that the step before it installed

#### Scenario: The place of the step

- **WHEN** the steps of the workflow are read in their order
- **THEN** the step that checks the format is the next step after the one that puts Rust on the runner

#### Scenario: The tools of the tests after the format

- **WHEN** the steps of the workflow are read in their order
- **THEN** each step that puts `quint`, Java or `cargo-anneal` on the runner comes after the step that checks the format

#### Scenario: Every file is in the format

- **WHEN** every Rust file of the workspace is in the format that `cargo fmt --all` gives
- **THEN** the command ends with 0 and the run goes on to the next step

#### Scenario: A file is not in the format

- **WHEN** a Rust file of the workspace differs from what `cargo fmt --all` gives for it
- **THEN** the command ends with a number other than 0 and the run fails

### Requirement: The run checks the runners and the caches of the workflows

The workflow of pull requests runs `node code-checks/scripts/check-workflows.ts --runner ubuntu-24.04 --runner ubuntu-24.04-arm --runner macos-latest` at the root of the repository, after the step that installs the packages of the lint. The step holds no condition and no `continue-on-error`, so a fault that the check names fails the run. The workflow of pull requests and the workflow `keep-the-tools` run each job on `ubuntu-24.04`. The workflow of the release runs each job on one of the three runners.

#### Scenario: The step of the check of workflows

- **WHEN** the steps of the workflow of pull requests are read
- **THEN** one step runs `node code-checks/scripts/check-workflows.ts --runner ubuntu-24.04 --runner ubuntu-24.04-arm --runner macos-latest` with no other word, names no folder of its own, holds no condition and no `continue-on-error`, and comes after the step that installs the packages of the lint

#### Scenario: The workflows as committed

- **WHEN** `node code-checks/scripts/check-workflows.ts --runner ubuntu-24.04 --runner ubuntu-24.04-arm --runner macos-latest` is run at the root of the repository after the packages of the lint are installed
- **THEN** it prints nothing and ends with 0

#### Scenario: The runners of the two workflows that release nothing

- **WHEN** each line `runs-on` of `.github/workflows/check.yml` and of `.github/workflows/keep-the-tools.yml` is read
- **THEN** each names `ubuntu-24.04`

#### Scenario: The runners of the release

- **WHEN** each line `runs-on` of `.github/workflows/release.yml` is read
- **THEN** the job that builds for macOS names `macos-latest`, the job that builds for Linux on arm64 names `ubuntu-24.04-arm`, and each other job names `ubuntu-24.04`

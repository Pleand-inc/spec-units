# releases

## Purpose

States when a version of the program is released, which files a release holds, and how a person or a repository takes one of them.

## Requirements

### Requirement: A commit that reaches main is released under its version

A push to `main` starts `.github/workflows/release.yml`, and nothing else starts it. The workflow publishes one release, as the latest one, whose tag is `v` and the version of the package `spec-units` in `Cargo.toml`, at the pushed commit. The tag is made with the release and not before it.

#### Scenario: A push to main with a new version

- **WHEN** a commit whose version is new is pushed to `main`
- **THEN** one release more than before is there, it is the latest one, its tag is `v` and that version, and the tag names that commit

#### Scenario: What starts the workflow

- **WHEN** `.github/workflows/release.yml` is read
- **THEN** its one event is a push, the one branch of that event is `main`, and the event names no path, so a push that changes any file starts it

#### Scenario: What makes the tag

- **WHEN** the steps of `.github/workflows/release.yml` are read
- **THEN** the one step that writes to the repository is the one that publishes the release with its files

### Requirement: Only a new version is released

A version is new when it is three numbers with dots between them and is higher than the version of each tag that begins with `v`. The workflow looks at that before it builds. For a version that is not new it fails, names the version, and changes no release and no tag. Two runs of the workflow do not go on at the same time. A run that waits while another one builds gives way to the run of a later push, and its version is then not released: the release of the later push holds its changes.

#### Scenario: A version that is new

- **WHEN** the step that looks at the version runs with the version `0.10.0`, once where no tag is there and once where the tags are `v0.2.0` and `v0.9.1`
- **THEN** it ends with 0 both times

#### Scenario: A version that is not new

- **WHEN** the step runs where the tags are `v0.2.0` and `v0.9.1`, with each of the versions `0.9.1`, `0.2.0`, `0.3.0` and `1.0.0-rc.1`
- **THEN** each run ends with a status other than 0 and names the version

#### Scenario: Tags that cannot be read

- **WHEN** the step runs where the remote of the repository does not answer
- **THEN** it ends with a status other than 0

#### Scenario: What waits for the look

- **WHEN** the jobs of `.github/workflows/release.yml` are read
- **THEN** each job that builds needs the job of the step, the job that publishes needs each job that builds, and no other job may write to the repository
- **AND** none of those jobs and no step of them holds a condition or `continue-on-error`, so a step that fails ends the run before a release is made

#### Scenario: A push while a release is built

- **WHEN** `.github/workflows/release.yml` is read
- **THEN** all its runs are of one group of concurrency, and a run that goes on is not cancelled

### Requirement: A pull request into main brings a new version

The job `check` of `.github/workflows/check.yml` runs the same step for a pull request into `main`, and fails when it fails. For a pull request into another branch it does not run the step. The step runs when the check runs: a pull request whose base is changed to `main` is looked at when it gets its next commit.

#### Scenario: The step of the check

- **WHEN** `.github/workflows/check.yml` and `.github/workflows/release.yml` are read
- **THEN** the job `check` holds the step with the same commands as the workflow of the release, under the one condition that the base of the pull request is `main`, and without `continue-on-error`

### Requirement: A release holds the program for macOS and for Linux on two processors

A release holds five files: `spec-units-darwin-arm64.tar.gz`, `spec-units-darwin-amd64.tar.gz`, `spec-units-linux-arm64.tar.gz`, `spec-units-linux-amd64.tar.gz` and `SHA256SUMS`. Each archive holds one file, the program `spec-units`, which can be executed. The release is not published when one of the four is missing. Each program is built with `cargo build --release --locked`, by the release of Rust that the workflow of pull requests names.

#### Scenario: The build of each program

- **WHEN** the jobs of `.github/workflows/release.yml` that build are read
- **THEN** each puts on its runner the release of Rust that `RUST_RELEASE` of `.github/workflows/check.yml` names, and builds each program with `cargo build --release --locked` and the target of its system

#### Scenario: The files of a release

- **WHEN** the files of a release are listed
- **THEN** they are those five and no other

#### Scenario: The program of each archive

- **WHEN** each archive of a release is unpacked on its system and `spec-units --version` is run
- **THEN** the archive gave that one file, and the command ends with 0 and prints the version of the release and the commit of its tag

#### Scenario: A build that fails for one system

- **WHEN** the build for one of the four systems fails
- **THEN** no release and no tag of that version is there

### Requirement: A release tells the checksum of each archive

`SHA256SUMS` holds one line for each of the four archives, in the form that `shasum --algorithm 256 --check` reads.

#### Scenario: The archives of a release

- **WHEN** the files of a release are downloaded into one folder and `shasum --algorithm 256 --check SHA256SUMS` is run there
- **THEN** it ends with 0 and names the four archives

#### Scenario: An archive with another byte

- **WHEN** one byte of a downloaded archive is changed and the same command is run
- **THEN** it ends with a status other than 0 and names that archive

### Requirement: The readme installs the program from a release

`README.md` holds a section "Installing" before its section "Building". The section gives the commands that download the archive of the latest release for a system, compare it with `SHA256SUMS` and unpack it. An archive that differs from its checksum is not unpacked. The section names the four systems, says that a release needs no Rust and that on Linux it needs the C library of Ubuntu 24.04 or a newer one, and says how the address of one version is written in place of the latest one.

#### Scenario: The commands of the readme

- **WHEN** the commands of the section are run for each of the four systems after a release was published
- **THEN** the folder holds the `spec-units` of the archive of that system

#### Scenario: A download that differs from its checksum

- **WHEN** the commands of the section are run and the archive that arrives has another byte than the released one
- **THEN** they end with a status other than 0, and the folder holds no `spec-units`

#### Scenario: What the section says

- **WHEN** the readme is read
- **THEN** the section "Installing" stands before the section "Building", and its commands download from `releases/latest/download` of the repository
- **AND** it names the four systems, says that a release needs no Rust, says in one sentence that the programs for Linux need the C library of Ubuntu 24.04 or a newer one, and gives `releases/download/v0.1.0` as the address of one version

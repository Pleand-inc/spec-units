## ADDED Requirements

### Requirement: The readme says where the toolchain of anneal runs

The paragraph of the section Testing of the readme that names `cargo anneal verify` says that the toolchain of anneal is built for x86-64 Linux with glibc alone, that on another computer `cargo anneal setup` fetches nothing and the tests that run `cargo anneal verify` fail, and that the check of a pull request runs those tests. The readme names no container, no emulator and no virtual machine to run the proof on.

#### Scenario: The computer that the toolchain is built for

- **WHEN** the paragraph of the section Testing of the readme that names `cargo anneal verify` is read
- **THEN** it says that the toolchain of anneal is built for x86-64 Linux with glibc alone

#### Scenario: The setup on another computer

- **WHEN** the paragraph of the section Testing of the readme that names `cargo anneal verify` is read
- **THEN** it says that `cargo anneal setup` fetches nothing on another computer

#### Scenario: The tests on another computer

- **WHEN** the paragraph of the section Testing of the readme that names `cargo anneal verify` is read
- **THEN** it says that the tests that run `cargo anneal verify` fail on another computer

#### Scenario: The check of a pull request

- **WHEN** the paragraph of the section Testing of the readme that names `cargo anneal verify` is read
- **THEN** it says that the check of a pull request runs the tests that run `cargo anneal verify`

#### Scenario: The readme is searched for a way to run the proof on another computer

- **WHEN** the readme is searched for a container, an emulator or a virtual machine
- **THEN** none is found

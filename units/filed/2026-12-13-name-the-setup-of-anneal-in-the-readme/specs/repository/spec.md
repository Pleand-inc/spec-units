## ADDED Requirements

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

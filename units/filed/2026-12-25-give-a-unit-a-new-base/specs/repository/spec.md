## MODIFIED Requirements

### Requirement: The tests of the commands are one test binary

The tests that run the commands of the binary, with the helpers that they share, are modules of one test binary, `tests/commands/main.rs`: the tests of `start`, of `check`, of `apply`, of `rebase`, of the output in JSON and of the replay of the model. No other file of `tests/` takes a module of those helpers in.

#### Scenario: The files of the tests

- **WHEN** the Rust files directly in `tests/` are listed
- **THEN** they are `model.rs`, `proof.rs` and `repository.rs`

#### Scenario: The modules of the test binary

- **WHEN** `tests/commands/main.rs` is read
- **THEN** it names the modules of the tests of `start`, of `check`, of `apply`, of `rebase`, of the output in JSON and of the replay of the model, and the module of the helpers

#### Scenario: The helpers have one binary

- **WHEN** the files of `tests/` outside `tests/commands` are searched for a module of the helpers
- **THEN** none is found

## ADDED Requirements

### Requirement: The readme says when a unit gets a new base

The section Commands of the readme lists `spec-units rebase [<name>] --onto <commit>` with the other commands. It says that the command writes a new commit into `base`, that it is run after a delta was written again on a requirement that the base branch changed, that the commit is one of the base branch, and which commits it refuses.

#### Scenario: The section on the commands is read

- **WHEN** the section Commands of the readme is read
- **THEN** its list of commands holds `spec-units rebase [<name>] --onto <commit>`
- **AND** its text says that the command writes a new commit into `base`, that the delta is written again on the changed requirement before it, that the commit is one of the base branch, and that it refuses a revision that names no commit, a commit that is not reachable from `HEAD` and a commit that holds the folder of the unit

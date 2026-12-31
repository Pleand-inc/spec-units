## MODIFIED Requirements

### Requirement: The tests of the commands are one test binary

The tests that run the commands of the binary, with the helpers that they share, are modules of one test binary, `tests/commands/main.rs`: the tests of `start`, of `check`, of `apply`, of `rebase`, of `find`, of the output in JSON and of the replay of the model. No other file of `tests/` takes a module of those helpers in.

#### Scenario: The files of the tests

- **WHEN** the Rust files directly in `tests/` are listed
- **THEN** they are `model.rs`, `proof.rs` and `repository.rs`

#### Scenario: The modules of the test binary

- **WHEN** `tests/commands/main.rs` is read
- **THEN** it names the modules of the tests of `start`, of `check`, of `apply`, of `rebase`, of `find`, of the output in JSON and of the replay of the model, and the module of the helpers

#### Scenario: The helpers have one binary

- **WHEN** the files of `tests/` outside `tests/commands` are searched for a module of the helpers
- **THEN** none is found

## ADDED Requirements

### Requirement: The readme says where a finding goes

The section Places of the readme names `findings/<spec>/<requirement>.md` as the place of a finding. The section Commands lists `spec-units find <spec> <requirement> --kind <broken|waiting> --seen <text>` with the other commands. It says what each kind is for, that a second sighting goes into the same file, that the command needs no open unit, that `apply` refuses a unit that modifies, removes or renames a requirement with a sighting of the kind `broken`, and that `check` fails a sighting of that kind that was removed since the commit in `base` while no delta names its requirement. It says that the last line of `check` counts the requirements that are broken and those that wait, and that a count is no problem. It says that a thing met during a unit is written as a finding and not into a list outside the repository. The readme shows a finding in its form.

#### Scenario: The places are read for the finding

- **WHEN** the table of the section Places of the readme is read
- **THEN** it holds `findings/<spec>/<requirement>.md` with what the file holds

#### Scenario: The commands are read for find

- **WHEN** the section Commands of the readme is read
- **THEN** its list of commands holds `spec-units find <spec> <requirement> --kind <broken|waiting> --seen <text>`
- **AND** its text says what each kind is for, that a second sighting goes into the same file, that no open unit is needed, which unit `apply` refuses, which removal `check` fails, what the last line of `check` counts and that a count is no problem, and that a thing met during a unit is written as a finding and not into a list outside the repository

#### Scenario: The form of a finding is shown

- **WHEN** the readme is searched for a block that shows a finding
- **THEN** the block holds a title, a sighting of the kind `broken` and one of the kind `waiting`, and the tool reads it as a finding

# start

## Purpose

The command `start` begins a unit of work on the branch that is checked out, so that every unit has one folder, one branch and a known beginning.

## Requirements

### Requirement: Start makes the folder of a unit

`spec-units start <name>` makes the folder `units/open/<name>/` and writes into its file `base` the commit that the branch stands at. It prints where the unit is, the commit, and what the unit still lacks.

#### Scenario: A unit is started on a work branch

- **WHEN** `spec-units start add-a-thing` runs on a work branch with no open unit
- **THEN** the folder `units/open/add-a-thing/` holds a file `base` with the commit of the branch
- **AND** the command says that the unit lacks a proposal, a design and a spec delta
- **AND** the command ends with 0

### Requirement: Start refuses a name in use and a name that fits no folder

`start` refuses a name whose folder exists under `units/open/`. It refuses a name that does not start with a letter or a digit, or that holds anything but letters, digits, hyphens, underscores and single dots. A refusal makes no folder.

#### Scenario: The name is in use

- **WHEN** `spec-units start add-a-thing` runs and `units/open/add-a-thing/` exists
- **THEN** the command reports that the name is in use and ends with 1

#### Scenario: The name holds a slash

- **WHEN** `spec-units start a/b` runs
- **THEN** the command reports that the name does not fit a unit and ends with 1
- **AND** no folder is made

### Requirement: A branch holds one open unit

`start` refuses when the branch already holds an open unit, whatever its name.

#### Scenario: A second unit is started

- **WHEN** a branch holds the open unit `first` and `spec-units start second` runs
- **THEN** the command names the unit `first`, ends with 1 and makes no folder

### Requirement: A unit starts on a work branch

`start` refuses on the branches `develop` and `main`, where no branch is checked out, and where the branch has no commit.

#### Scenario: The branch is shared

- **WHEN** `spec-units start add-a-thing` runs on `develop` or on `main`
- **THEN** the command reports that the branch is shared and ends with 1

#### Scenario: No branch is checked out

- **WHEN** `spec-units start add-a-thing` runs with a commit checked out and no branch
- **THEN** the command reports that no branch is checked out and ends with 1

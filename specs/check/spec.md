# check

## Purpose

The command `check` reads every main spec and every open unit and says what is wrong with them, so that a unit is known to be whole before it is applied.

## Requirements

### Requirement: Check reads the specs and the open units and changes no file

`spec-units check` reads each main spec and each open unit. It prints one line for each problem, with the path the problem is about, and a last line with the count of specs, open units and problems. It ends with 0 when it finds no problem and with 1 otherwise. It changes no file.

#### Scenario: A unit is whole

- **WHEN** an open unit holds a proposal, a design, a commit it began at and a delta that fits its main spec
- **THEN** `spec-units check` says that the unit holds its files and ends with 0

#### Scenario: No unit is open

- **WHEN** a repository holds main specs and no open unit
- **THEN** `spec-units check` ends with 0

#### Scenario: Check leaves the files alone

- **WHEN** `spec-units check` runs on a unit with problems
- **THEN** every file of the repository is as it was

### Requirement: Check says what a unit lacks

A unit lacks a file when it holds no `proposal.md`, no `design.md`, no delta, or no commit in `base`. `check` reports each one.

#### Scenario: A unit holds only its base

- **WHEN** an open unit holds `base` and nothing else
- **THEN** `spec-units check` reports that it lacks a proposal, a design and a spec delta, and ends with 1

### Requirement: A unit holds no list of steps to tick

`check` fails a unit that holds a file `tasks.md`, and a unit with a line that is a box to tick in any of its files.

#### Scenario: A unit holds tasks.md

- **WHEN** an open unit holds a file `tasks.md`
- **THEN** `spec-units check` reports a list of steps to tick and ends with 1

#### Scenario: A design holds a box to tick

- **WHEN** the design of an open unit holds a line that begins with `- [ ]`
- **THEN** `spec-units check` reports the file and the line, and ends with 1

### Requirement: Check fits each delta to its main spec

`check` fails a delta that modifies, removes or renames a requirement that the main spec does not hold, a delta that adds or renames to a name that the main spec holds, a delta that names one requirement twice, and a delta whose requirement has no scenario. It fails a delta that it cannot read as a delta.

#### Scenario: A delta modifies a requirement that is not there

- **WHEN** a delta modifies a requirement whose name the main spec does not hold
- **THEN** `spec-units check` names the requirement and ends with 1

#### Scenario: A delta adds a requirement that is there

- **WHEN** a delta adds a requirement whose name the main spec holds
- **THEN** `spec-units check` names the requirement and ends with 1

#### Scenario: A delta is not a delta

- **WHEN** the delta of a unit holds none of the four sections and no purpose
- **THEN** `spec-units check` reports that it cannot read the delta and ends with 1

### Requirement: Check takes no name

`spec-units check` with a name after it is a wrong call.

#### Scenario: A name is given

- **WHEN** `spec-units check add-a-thing` runs
- **THEN** the command prints how it is called and ends with 2

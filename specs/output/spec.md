# output

## Purpose

Each command says what it did in lines for a person and, when asked, in one object for a program, so that a script reads the result without reading prose.

## Requirements

### Requirement: A command ends with 0, 1 or 2

A command ends with 0 when it did what it was asked and found no problem, with 1 when it found a problem or refused, and with 2 when it was called wrongly.

#### Scenario: A command is not known

- **WHEN** `spec-units build` runs
- **THEN** the command prints how the tool is called and ends with 2

#### Scenario: A refusal ends with 1

- **WHEN** `spec-units start add-a-thing` runs on the branch `main`
- **THEN** the command ends with 1

### Requirement: Problems are lines with a path

Without `--json`, a command prints each problem as one line on the error stream. The line begins with the path the problem is about, then the number of the line when the problem is at a line, then what is wrong. What the command did goes to the standard output.

#### Scenario: A requirement has no scenario

- **WHEN** `spec-units check` finds a requirement with no scenario at line 12 of `specs/greeting/spec.md`
- **THEN** the error stream holds a line that begins with `specs/greeting/spec.md:12:`

#### Scenario: Check counts what it read

- **WHEN** `spec-units check` reads one spec, one open unit and no finding, and finds no problem
- **THEN** its last line is `read 1 spec and 1 open unit, with 0 requirements broken and 0 waiting: no problem`

### Requirement: With --json a command prints one object

With `--json`, a command prints one JSON object on the standard output and nothing else. The object holds `version`, `command`, `ok` and `problems`. Each problem holds its `kind`, `path`, `line`, `message`, and the `unit`, `spec` and `requirement` it is about. `check` adds every spec and every open unit as it read them, and each open unit holds the text of its proposal and of its design, or null for a document that the unit lacks or that is not text. `check` also adds `findings`, with the count of requirements that are `broken` and the count of those that are `waiting`, as its last line counts them, or null when it prints no last line because a main spec or a delta is not text. `start` adds the unit it made, and `apply` adds the folder it filed the unit in and what it changed in each spec. `rebase` adds the unit with its `name`, its `path`, the commit `before` that it began at, or null when it held none, and the commit `base` that it begins at now. `find` adds the `finding` with its `spec`, its `requirement`, its `path`, whether the command made the file as `created`, and the count of `sightings` that it holds now, or null when the command refused. The fields that `start` and `apply` print are those of version 2, those that `check` prints are those of version 2 and `findings`, and those that `rebase` prints are those of version 3.

#### Scenario: Each command prints the version

- **WHEN** `start`, `check`, `apply`, `rebase` or `find` runs with `--json`
- **THEN** the standard output is one object whose `version` is 4 and whose `command` is the name of the command

#### Scenario: A refusal in JSON

- **WHEN** `spec-units apply --json` runs and no unit is open
- **THEN** the object holds `ok` as false and one problem of the kind `no-open-unit`
- **AND** the command ends with 1

#### Scenario: The documents of an open unit

- **WHEN** `spec-units check --json` runs and the open unit `polite` holds a proposal and a design
- **THEN** the unit in the object holds `proposal` and `design`, each with the text of its file

#### Scenario: A unit without a design

- **WHEN** `spec-units check --json` runs and the open unit `polite` holds no `design.md`
- **THEN** the unit in the object holds `design` as null, and `lacks` names a design

#### Scenario: A document that is not text

- **WHEN** `spec-units check --json` runs and `design.md` of the open unit `polite` holds bytes that are not UTF-8
- **THEN** the unit in the object holds `design` as null, and the object holds one problem of the kind `document-unreadable` with the path of the file

#### Scenario: A rebase in JSON

- **WHEN** `spec-units rebase --json` runs with a commit that it takes, once on a unit that began at another commit and once on a unit without a file `base`
- **THEN** the unit in each object holds `name`, `path` and the new commit as `base`, and `before` is the other commit in the first object and null in the second

#### Scenario: A find in JSON

- **WHEN** `spec-units find --json` runs twice for one requirement with a kind that it takes
- **THEN** the `finding` in each object holds the spec, the name of the requirement and the path of the file, with `created` as true and `sightings` as 1 in the first object, and `created` as false and `sightings` as 2 in the second

#### Scenario: A refused find in JSON

- **WHEN** `spec-units find --json` runs with `--kind broken` for a requirement that the main spec does not hold
- **THEN** the object holds `ok` as false, `finding` as null and one problem of the kind `requirement-missing` with the spec, the requirement and `unit` as null

#### Scenario: The counts of the findings in the object of check

- **WHEN** `spec-units check --json` runs while one requirement has a finding with two sightings of the kind `broken` and one of the kind `waiting`, and another has one with a sighting of the kind `waiting`
- **THEN** `findings` in the object holds `broken` as 1 and `waiting` as 2, `ok` is true, `problems` is empty and the command ends with 0
- **AND** after a line `<<<<<<< HEAD` was written into the second finding, `findings` holds `broken` as 1 and `waiting` as 1

#### Scenario: Check counts beside a main spec without its sections

- **WHEN** `spec-units check --json` runs, a main spec is text without a section `## Requirements`, and a requirement has a finding with a sighting of the kind `waiting`
- **THEN** the object holds a problem of the kind `spec-unreadable`, and `findings` holds `broken` as 0 and `waiting` as 1

#### Scenario: Check meets a file that is not text

- **WHEN** `spec-units check --json` runs once while a main spec holds bytes that are not UTF-8, and once while a delta of the open unit does
- **THEN** each object holds `findings` as null and one problem of the kind `unreadable`

#### Scenario: The fields of the other commands

- **WHEN** the fields that `start`, `check` and `apply` print with `--json` are compared with those that `tests/fields/version-2.txt` holds for each of them, and the fields that `rebase` prints with those that `tests/fields/version-3.txt` holds for it
- **THEN** each command prints those fields, with those kinds of values, and no other field but `findings` of `check` with its `broken` and its `waiting`

#### Scenario: The fields of a problem

- **WHEN** `spec-units check --json` runs, and the delta of the unit `polite` for the spec `greeting` modifies, at its line 3, a requirement that the main spec lacks
- **THEN** the object holds a problem with the `kind` `requirement-missing`, the `line` 3, the `unit` `polite`, the `spec` `greeting`, the name in `requirement`, and a text in `path` and in `message`

#### Scenario: The specs in the object of check

- **WHEN** `spec-units check --json` runs in a repository with a main spec
- **THEN** `specs` holds an object with `name`, `path`, `purpose` and `requirements`, and each requirement in it holds `name`, `line`, `text` and `scenarios`

#### Scenario: A unit without a proposal

- **WHEN** `spec-units check --json` runs and the open unit holds no `proposal.md`
- **THEN** the unit in the object holds `proposal` as null

#### Scenario: A start in JSON

- **WHEN** `spec-units start polite --json` makes the unit
- **THEN** `unit` in the object holds `name`, `path`, `base` and `lacks`

#### Scenario: An apply in JSON

- **WHEN** `spec-units apply --json` files the unit `polite`
- **THEN** `filed` in the object is the folder of `units/filed/` that holds the unit now
- **AND** `specs` holds objects with `name`, `path`, `created`, `added`, `modified`, `removed` and `renamed`

### Requirement: The fields of each version are held

The repository holds, for each version of the JSON, a file with every field and the kind of its value. A change to a field of a version that is held fails the tests until the version is raised and a new file is added.

#### Scenario: A field is renamed

- **WHEN** a field of the JSON is renamed and the version stays 4
- **THEN** the test that compares the fields with `tests/fields/version-4.txt` fails

#### Scenario: A field is added, taken out or gets another kind

- **WHEN** a command prints a new field, leaves a field out or gives a field another kind of value, and the version stays 4
- **THEN** the test that compares the fields with `tests/fields/version-4.txt` fails

#### Scenario: The version is raised without a file

- **WHEN** the version is raised to 5 and the tests hold no file of fields for it
- **THEN** the tests of the fields fail

#### Scenario: The files of the versions

- **WHEN** the files of fields that the tests hold are read
- **THEN** there is one for each version from 1 to 4, and no two hold the same fields
- **AND** the file of version 4 holds each field that the commands print, with the kind of its value

### Requirement: The binary names its version and the commit it was built from

`spec-units --version` prints one line: `spec-units`, the version of the package `spec-units` in `Cargo.toml`, and between round brackets the commit of the repository that the binary was built from. It ends with 0. The readme says of `--version` what it prints.

#### Scenario: The readme on the line

- **WHEN** the readme is searched for `--version`
- **THEN** each sentence that says what it prints names the version and the commit, and none says that it prints the commit alone

#### Scenario: The version is asked

- **WHEN** `spec-units --version` runs on a binary built from a clone of the repository whose `Cargo.toml` gives the version `0.1.0`
- **THEN** it prints `spec-units 0.1.0 (<commit>)` with the commit that the clone stood at, and nothing else, and ends with 0

#### Scenario: A build that is told no commit

- **WHEN** `spec-units --version` runs on a binary that was built outside a clone of the repository and without a commit named in `SPEC_UNITS_COMMIT`
- **THEN** it prints the version, and `of no named commit` between the brackets

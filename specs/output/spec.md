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

- **WHEN** `spec-units check` reads one spec and one open unit and finds no problem
- **THEN** its last line is `read 1 spec and 1 open unit: no problem`

### Requirement: With --json a command prints one object

With `--json`, a command prints one JSON object on the standard output and nothing else. The object holds `version`, `command`, `ok` and `problems`. Each problem holds its `kind`, `path`, `line`, `message`, and the `unit`, `spec` and `requirement` it is about. `check` adds every spec and every open unit as it read them, and each open unit holds the text of its proposal and of its design, or null for a document that the unit lacks or that is not text. `start` adds the unit it made, and `apply` adds the folder it filed the unit in and what it changed in each spec.

#### Scenario: Each command prints the version

- **WHEN** `start`, `check` or `apply` runs with `--json`
- **THEN** the standard output is one object whose `version` is 2 and whose `command` is the name of the command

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

### Requirement: The fields of each version are held

The repository holds, for each version of the JSON, a file with every field and the kind of its value. A change to a field of a version that is held fails the tests until the version is raised and a new file is added.

#### Scenario: A field is renamed

- **WHEN** a field of the JSON is renamed and the version stays 2
- **THEN** the test that compares the fields with `tests/fields/version-2.txt` fails

### Requirement: The binary names the commit it was built from

`spec-units --version` prints the commit of the repository that the binary was built from.

#### Scenario: The version is asked

- **WHEN** `spec-units --version` runs on a binary built from a clone of the repository
- **THEN** it prints `spec-units` and the commit that the clone stood at

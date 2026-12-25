# apply

## Purpose

The command `apply` writes the deltas of a unit into the main specs and files the unit, so that the main specs say what the work of the branch made true.

## Requirements

### Requirement: Apply writes the deltas and files the unit

`spec-units apply` writes each delta of the open unit into its main spec, makes each spec that a delta begins, removes the file `base` of the unit, and moves the folder of the unit to `units/filed/<day>-<name>/`. The day is the day of the run, or the day given with `--date`. With several units open, the unit is named after the command.

#### Scenario: A unit is applied

- **WHEN** `spec-units apply --date 2026-12-11` runs on a branch whose open unit `polite` passes `check`
- **THEN** each main spec holds what its delta added, modified, removed and renamed
- **AND** the unit is the folder `units/filed/2026-12-11-polite/`, with no file `base`
- **AND** `units/open/polite/` is gone, and `spec-units check` ends with 0

#### Scenario: No day is given

- **WHEN** `spec-units apply` runs with no `--date`
- **THEN** the unit is filed under the day of the run

#### Scenario: No unit is open

- **WHEN** `spec-units apply` runs and no unit is open
- **THEN** the command reports that no unit is open and ends with 1

#### Scenario: The name is of no open unit

- **WHEN** `spec-units apply ruder` runs and no open unit has the name `ruder`
- **THEN** the command reports that no open unit has that name and ends with 1

### Requirement: Apply refuses what check fails

`apply` runs what `check` runs before it writes. When `check` finds a problem, `apply` prints the same problems, ends with 1 and changes no file.

#### Scenario: The unit lacks a design

- **WHEN** `spec-units apply` runs on a unit with no design
- **THEN** the command prints what `spec-units check` prints for the unit and ends with 1
- **AND** every file of the repository is as it was

### Requirement: Apply refuses a requirement that changed after the unit began

For each requirement that a delta modifies, removes or renames, `apply` compares the requirement in the main spec with the requirement at the commit in `base`. When they differ, `apply` names the requirement and changes no file. A requirement that the delta does not touch is free to change.

#### Scenario: A touched requirement changed

- **WHEN** a unit modifies a requirement, and the main spec got another text for that requirement after the unit began
- **THEN** `spec-units apply` reports that the requirement changed, with its name and its spec, and ends with 1
- **AND** every file of the repository is as it was

#### Scenario: An untouched requirement changed

- **WHEN** a unit modifies one requirement, and the main spec got another text for a second requirement after the unit began
- **THEN** `spec-units apply` ends with 0, and the spec holds the modified first requirement and the new text of the second

#### Scenario: The commit of the beginning is not there

- **WHEN** the file `base` of a unit names a commit that the repository does not hold
- **THEN** `spec-units apply` reports that it does not know the commit, ends with 1 and changes no file

### Requirement: Apply changes every file or none

`apply` computes every file before it writes one. When a write, the removal of `base` or the move of the folder fails, `apply` puts back each file it changed, removes each folder it made, and reports that no file was changed. It refuses, before any write, when the folder it would file the unit in exists.

#### Scenario: A write fails in the middle

- **WHEN** one of the acts of `apply` on the disk fails, whichever it is
- **THEN** every file and folder of the repository is as it was
- **AND** a later `spec-units apply` ends with 0 and gives the same specs

#### Scenario: The filed folder exists

- **WHEN** `spec-units apply --date 2026-12-11` runs on the unit `polite` and `units/filed/2026-12-11-polite/` exists
- **THEN** the command reports that the folder exists, ends with 1 and changes no file

### Requirement: Apply takes one name at most and a day it reads

`spec-units apply` with two names, or with a `--date` that is not written as `YYYY-MM-DD`, is a wrong call.

#### Scenario: The day is not a day

- **WHEN** `spec-units apply --date tomorrow` runs
- **THEN** the command prints how it is called, ends with 2 and changes no file

### Requirement: The refusal of a changed requirement names the way on

For each requirement that changed after the unit began, the problem that `apply` reports says what to do next: write the delta again on the text of the main spec, and then run `spec-units rebase <unit> --onto <commit>`, with the name of the unit in the place of `<unit>`, and with a commit of the base branch that holds that text. The way on is a part of the message of the problem. When the repository does not hold the commit in `base`, the message says that alone and names no way on.

#### Scenario: Two requirements changed

- **WHEN** the unit `polite` modifies two requirements, both got another text in the main spec after the unit began, and `spec-units apply` runs
- **THEN** the error stream holds two lines, one for each requirement, and each names first the writing of the delta on the text of the main spec, then `spec-units rebase polite --onto <commit>`, and that the commit is one of the base branch that holds that text

#### Scenario: A removed and a renamed requirement changed

- **WHEN** the unit `polite` removes one requirement and renames another, both got another text in the main spec after the unit began, and `spec-units apply` runs
- **THEN** the error stream holds two lines, one for each requirement, and each names first the writing of the delta on the text of the main spec, then `spec-units rebase polite --onto <commit>`, and that the commit is one of the base branch that holds that text

#### Scenario: The refusal in JSON

- **WHEN** `spec-units apply --json` runs on the unit `polite`, which modifies two requirements that both got another text in the main spec after the unit began
- **THEN** the object holds two problems of the kind `requirement-changed`, and the `message` of each names the writing of the delta on the text of the main spec, then `spec-units rebase polite --onto <commit>`, and that the commit is one of the base branch that holds that text

#### Scenario: The commit in the base is not in the repository

- **WHEN** the file `base` of a unit names a commit that the repository does not hold, and `spec-units apply` runs
- **THEN** the message says that the commit that the unit began at is not in this repository, and does not name `spec-units rebase`

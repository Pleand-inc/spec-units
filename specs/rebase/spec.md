# rebase

## Purpose

The command `rebase` gives an open unit a new commit to begin at, so that a unit whose delta was written again on a newer text of the main specs can be applied.

## Requirements

### Requirement: Rebase writes the commit that a unit begins at

`spec-units rebase --onto <commit>` writes the full hash of the commit into the file `base` of the open unit and changes no other file. `<commit>` is any revision that git resolves to a commit. The command prints the unit, the commit it began at before and the commit it begins at now. It writes `base` whatever the file held before. From then on `apply` compares the requirements of the unit with those at the new commit.

#### Scenario: The base branch was merged into the work branch

- **WHEN** the work branch of the open unit `polite` merged `develop` after the unit began, and `spec-units rebase --onto develop` runs
- **THEN** `units/open/polite/base` holds the full hash of the commit that `develop` stands at, and every other file of the repository is as it was
- **AND** the standard output names the unit `polite`, the full hash that `base` held before and the one that it holds now, and the command ends with 0

#### Scenario: The commit is named in another way

- **WHEN** `--onto` gets a short hash, an annotated tag or `HEAD~1`
- **THEN** `base` holds the full hash of the commit that it names, and for the tag not the hash of the tag

#### Scenario: The unit is applied after its rebase

- **WHEN** `develop` changed a requirement that the unit modifies, the work branch merged `develop`, the delta was written again on the new text, and `spec-units rebase --onto develop` and then `spec-units apply` run
- **THEN** `apply` ends with 0, and the main spec holds the change of `develop` and the change of the unit

#### Scenario: A requirement changed again after the rebase

- **WHEN** `spec-units rebase --onto develop` gave the unit a new commit, `develop` then changed a requirement that the unit modifies once more, the work branch merged `develop`, and `spec-units apply` runs
- **THEN** `apply` reports that the requirement changed, with its name and its spec, and ends with 1
- **AND** every file of the repository is as it was

#### Scenario: The commit of the beginning is not there

- **WHEN** `base` names a commit that the repository does not hold, and `spec-units rebase` runs with a commit that it takes
- **THEN** `base` holds the new commit, the output names the one that `base` held as the commit before, and the command ends with 0

#### Scenario: The base holds no commit

- **WHEN** the open unit holds no file `base`, or one with a text that is not a full hash, and `spec-units rebase` runs with a commit that it takes
- **THEN** `base` holds the new commit, the output says that the unit held no commit before, and the command ends with 0

### Requirement: Rebase refuses a commit that a unit cannot begin at

`rebase` refuses a revision that resolves to no commit, a commit that is not reachable from `HEAD`, and a commit that holds the folder `units/open/<name>/` of the unit. A refusal says which of the three it is, ends with 1 and changes no file. The kind of its problem is `commit-unknown` for the first, `commit-not-on-the-branch` for the second and `commit-holds-the-unit` for the third, and with `--json` the `unit` of the object is null.

`rebase` takes a commit of the work branch from before the folder of the unit was committed, because it does not know the base branch and cannot tell such a commit from one of the base branch.

#### Scenario: The revision names no commit

- **WHEN** `--onto` gets a name that git does not know, a file such as `HEAD:specs/greeting/spec.md`, or `^HEAD`
- **THEN** the command reports that the revision names no commit, with the revision as it was given, and ends with 1
- **AND** every file of the repository is as it was

#### Scenario: The base branch was not taken in

- **WHEN** `develop` got a commit after the work branch left it, the work branch did not take it in, and `spec-units rebase --onto develop` runs
- **THEN** the command reports that the commit is not reachable from `HEAD` and ends with 1
- **AND** every file of the repository is as it was

#### Scenario: The commit holds the unit

- **WHEN** the folder of the unit was committed, one more commit followed on the work branch, and `spec-units rebase` runs with `--onto HEAD` or with `--onto HEAD~1`
- **THEN** the command reports that the commit holds the folder of the unit and ends with 1
- **AND** every file of the repository is as it was

#### Scenario: The refusals in JSON

- **WHEN** `spec-units rebase --json` runs three times: with a name that git does not know, with `develop` at a commit that the work branch did not take in, and with a commit that holds the folder of the unit
- **THEN** each object holds `ok` as false, `unit` as null and one problem, of the kind `commit-unknown` in the first, `commit-not-on-the-branch` in the second and `commit-holds-the-unit` in the third

#### Scenario: A commit of the work branch from before the unit was committed

- **WHEN** the work branch got a commit of its own, the folder of the unit was committed after it, and `spec-units rebase` runs with `--onto` and that first commit
- **THEN** `base` holds the full hash of that commit, the command prints no problem and ends with 0

### Requirement: Rebase takes its unit as apply does

With one unit open, `rebase` takes that unit and needs no name. With several open, the unit is named after the command. When it finds no unit to take, it ends with 1 and changes no file.

#### Scenario: One unit is open and none is named

- **WHEN** `polite` is the one open unit, and `spec-units rebase` runs with a commit that it takes and no name
- **THEN** `base` of `polite` holds the commit, and the command ends with 0

#### Scenario: One of several units is named

- **WHEN** the units `polite` and `ruder` are open, and `spec-units rebase polite` runs with a commit that it takes
- **THEN** `base` of `polite` holds the commit, and `base` of `ruder` is as it was

#### Scenario: Several units are open and none is named

- **WHEN** the units `polite` and `ruder` are open, and `spec-units rebase` runs with a commit and no name
- **THEN** the command names both units, ends with 1 and changes no file

#### Scenario: No unit is open

- **WHEN** `spec-units rebase` runs with a commit and no unit is open
- **THEN** the command reports that no unit is open, ends with 1 and changes no file

#### Scenario: The name is of no open unit

- **WHEN** `spec-units rebase ruder` runs with a commit, and `polite` is the one open unit
- **THEN** the command reports that no open unit has the name `ruder`, ends with 1 and changes no file

### Requirement: Rebase does not judge the unit

`rebase` reports no problem of a delta, of a main spec or of a document of the unit. That each delta was written again on the text at the new commit is the claim of the one who runs the command. The command does not read the deltas, and does not tell whether they were written again: what it prints is the unit and the two commits, and nothing of a delta.

#### Scenario: The delta was left on the old text

- **WHEN** `develop` changed a requirement that the unit modifies, the work branch merged `develop`, the delta holds the text from before, and `spec-units rebase --onto develop` runs
- **THEN** `base` holds the new commit, the command prints no problem and ends with 0
- **AND** what it prints names the unit, the commit before and the commit now, and says nothing of a delta

#### Scenario: The check fails the unit

- **WHEN** the unit has no design, its delta and a main spec each hold bytes that are not UTF-8, and `spec-units rebase` runs with a commit that it takes
- **THEN** `base` holds the new commit, the command prints no problem and ends with 0

### Requirement: Rebase takes one commit and one name at most

`spec-units rebase` with no `--onto`, with no commit after `--onto`, with two `--onto`, with two names or with `--date` is a wrong call. A word that begins with a hyphen is no commit. `--onto` with another command is a wrong call too.

#### Scenario: Rebase is called wrongly

- **WHEN** one of `spec-units rebase`, `spec-units rebase --onto`, `spec-units rebase --onto --json`, `spec-units rebase --onto -x`, `spec-units rebase --onto HEAD --onto HEAD~1`, `spec-units rebase one two --onto HEAD` and `spec-units rebase --onto HEAD --date 2026-12-25` runs
- **THEN** the command prints how it is called, ends with 2 and changes no file

#### Scenario: Another command gets the option

- **WHEN** one of `spec-units start add-a-thing --onto HEAD`, `spec-units check --onto HEAD` and `spec-units apply --onto HEAD` runs
- **THEN** the command prints how it is called, ends with 2 and changes no file

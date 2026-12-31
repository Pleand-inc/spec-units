# findings

## Purpose

A thing that the work meets and that its unit was not started for is written at the requirement that it is about, so that a cause that is seen twice has one place and a unit leaves no known fault of its requirements behind.

## Requirements

### Requirement: Find writes a sighting at its requirement

`spec-units find <spec> <requirement> --kind <kind> --seen <text>` writes one sighting, with the kind, the day of the run and the text, into the finding of that requirement. When the requirement has no finding, the command makes its file. When it has one, of whichever kind, the command adds the sighting after the last line and leaves every line that is there as it is. It changes no other file. It prints the path of the finding and the count of sightings that the finding holds now, and ends with 0.

#### Scenario: A requirement gets its first sighting

- **WHEN** `spec-units find greeting "The tool greets by name" --kind broken --seen "Ada is greeted as ADA"` runs, and the requirement of the main spec `greeting` has no finding
- **THEN** `findings/greeting/the-tool-greets-by-name.md` holds the title `# The tool greets by name`, an empty line and the line `- broken <day>: Ada is greeted as ADA`, with the day of the run, and every other file of the repository is as it was
- **AND** the standard output names that path and 1 sighting, and the command ends with 0

#### Scenario: A requirement is seen again

- **WHEN** the finding of a requirement holds one sighting of the kind `waiting`, and `spec-units find` runs for that requirement twice, first with `--kind broken` and then with `--kind waiting`
- **THEN** the folder `findings/` holds one file, whose lines from before are as they were, and after them the two new sightings in the order of the runs, each with its kind
- **AND** the standard output of the second run names 3 sightings

#### Scenario: The same text is seen again

- **WHEN** `spec-units find` runs twice with the same words
- **THEN** the finding holds two sightings with that text

### Requirement: A sighting of the kind broken needs its requirement

The kind `broken` says that the code does not do what the requirement says. The kind `waiting` says that nothing can be settled now, because the check needs the merge, because the spec does not hold the requirement yet, or because a person owes an answer. `find` refuses `--kind broken` for a requirement that the main spec does not hold, with a problem of the kind `requirement-missing` that names the spec and the requirement, ends with 1 and changes no file. It takes `--kind waiting` for such a requirement, also when no main spec has the name of the spec.

#### Scenario: A broken requirement that is not there

- **WHEN** `spec-units find` runs with `--kind broken`, once for a requirement that the main spec `greeting` does not hold and once for the spec `farewell`, which has no main spec
- **THEN** each run reports a problem of the kind `requirement-missing` with the spec and the requirement, and ends with 1
- **AND** every file of the repository is as it was

#### Scenario: A requirement that waits to be written

- **WHEN** `spec-units find` runs with `--kind waiting`, once for a requirement that the main spec `greeting` does not hold and once for the spec `farewell`, which has no main spec
- **THEN** each run makes the finding and ends with 0, and `spec-units check` reports no problem

### Requirement: Find adds nothing beside a main spec that it cannot read

When the spec that the call names has a main spec that `check` cannot read, `find` cannot tell whether it holds the requirement. For either kind it reports the faults of that main spec, with the kind `spec-unreadable` as `check` does, or with the kind `unreadable` when the file is not text, ends with 1 and changes no file.

#### Scenario: The main spec cannot be read

- **WHEN** `spec-units find greeting "The tool greets by name"` runs with each of the two kinds, once while the main spec `greeting` has no section `## Requirements` and once while it holds bytes that are not UTF-8
- **THEN** the command reports a problem of the kind `spec-unreadable` for the first main spec and one of the kind `unreadable` for the second, none of the kind `requirement-missing`, and ends with 1
- **AND** every file of the repository is as it was

### Requirement: Find asks for no unit and no branch

`find` writes the same finding whether a unit is open or not and whatever is checked out, the branches `develop` and `main` included. It reads no unit, so a unit that `check` fails does not stop it.

#### Scenario: No unit is open on a shared branch

- **WHEN** `spec-units find` runs with no open unit on `develop`, on `main`, on a work branch, and where a commit and no branch is checked out
- **THEN** each run makes the finding and ends with 0

#### Scenario: The open unit fails the check

- **WHEN** the open unit holds no design and a delta with bytes that are not UTF-8, and `spec-units find` runs
- **THEN** the finding is made, the command prints no problem and ends with 0

### Requirement: Find refuses a name that gives no place

`find` refuses a name of a spec that does not fit as the name of a unit, and a name of a requirement that holds no letter and no digit or that holds a line break. It reports a problem of the kind `name-unfit`, ends with 1 and makes no file and no folder.

#### Scenario: A name does not fit

- **WHEN** `spec-units find` runs with `--kind waiting` for the spec `../greeting`, for the requirement `...`, and for a requirement whose name holds a line break
- **THEN** each run reports a problem of the kind `name-unfit` and ends with 1
- **AND** every file and folder of the repository is as it was

### Requirement: Find adds to no finding that it cannot read and to none of another requirement

Two names can give one place, such as `The tool greets` and `The tool greets!`. When the file at the place of the requirement names another requirement, or when a sighting of the kind `waiting` is for a requirement that the main spec does not hold while it holds another one that gives the same place, `find` reports a problem of the kind `name-in-use` that names both requirements. When the file cannot be read as a finding, `find` reports each fault with the kind `finding-unreadable`, as `check` does. In both cases it ends with 1 and changes no file.

#### Scenario: The place holds another requirement

- **WHEN** `findings/greeting/the-tool-greets.md` is the finding of `The tool greets`, and `spec-units find greeting "The tool greets!"` runs with `--kind waiting`
- **THEN** the command reports a problem of the kind `name-in-use` that names `The tool greets` and `The tool greets!`, and ends with 1
- **AND** every file of the repository is as it was

#### Scenario: The place belongs to a requirement of the main spec

- **WHEN** the main spec `greeting` holds `The tool greets by name`, that requirement has no finding, and `spec-units find greeting "The tool greets by name!"` runs with `--kind waiting`
- **THEN** the command reports a problem of the kind `name-in-use` that names both requirements, and ends with 1
- **AND** every file and folder of the repository is as it was

#### Scenario: The finding holds the marks of a conflict

- **WHEN** the finding of a requirement holds the lines `<<<<<<< HEAD` and `>>>>>>> develop`, and `spec-units find` runs for that requirement
- **THEN** the command reports two problems of the kind `finding-unreadable`, each with the path and one of the lines, and ends with 1
- **AND** every file of the repository is as it was

#### Scenario: The finding has no title or is not text

- **WHEN** the file at the place of a requirement begins with a sighting, or holds bytes that are not UTF-8, and `spec-units find` runs for that requirement
- **THEN** the command reports a problem of the kind `finding-unreadable` with the path, and ends with 1
- **AND** every file of the repository is as it was

### Requirement: Find writes the whole sighting or nothing

When the finding cannot be written, `find` reports a problem of the kind `unwritable`, ends with 1, and leaves every file and every folder as it was.

#### Scenario: The folder of the finding cannot be made

- **WHEN** `findings` is a file and not a folder, and `spec-units find` runs
- **THEN** the command reports a problem of the kind `unwritable` and ends with 1
- **AND** every file and folder of the repository is as it was

#### Scenario: The file cannot be made after its folder

- **WHEN** the repository has no folder `findings/`, and `spec-units find` runs with `--kind waiting` for a requirement whose name has 300 letters, which gives a name that the disk takes for no file
- **THEN** the command reports a problem of the kind `unwritable` and ends with 1
- **AND** the repository has no folder `findings/`

#### Scenario: A finding that is there cannot be written

- **WHEN** a requirement has a finding, the disk takes no new file in its folder, and `spec-units find` runs for that requirement
- **THEN** the command reports a problem of the kind `unwritable` and ends with 1
- **AND** the finding is as it was

### Requirement: Find takes one spec, one requirement, one kind and one text

`spec-units find` is called wrongly without one of its two names, with a third one, without `--kind` or without `--seen`, with one of the two options twice, with a kind other than `broken` and `waiting`, and with a text that is empty, that holds a line break or that begins with two hyphens. `--date` and `--onto` with `find`, and `--kind` and `--seen` with another command, are wrong calls too.

#### Scenario: Find is called wrongly

- **WHEN** `spec-units find` runs with a call that lacks the requirement, that has a third name, that lacks `--kind`, that lacks `--seen`, that gives `--kind` twice, that gives `--seen` twice, that gives the kind `fault`, that gives an empty text, a text of spaces, a text with a line break or `--json` as the text, or that adds `--date 2026-12-31` or `--onto HEAD`
- **THEN** the command prints how it is called, ends with 2 and changes no file

#### Scenario: Another command gets an option of find

- **WHEN** one of `spec-units start add-a-thing --kind broken`, `spec-units check --seen x`, `spec-units apply --kind waiting` and `spec-units rebase --onto HEAD --seen x` runs
- **THEN** the command prints how it is called, ends with 2 and changes no file

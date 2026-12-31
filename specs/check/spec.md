# check

## Purpose

The command `check` reads every main spec and every open unit and says what is wrong with them, so that a unit is known to be whole before it is applied.

## Requirements

### Requirement: Check reads the specs and the open units and changes no file

`spec-units check` reads each main spec, each open unit and each finding. It prints one line for each problem, with the path the problem is about, and a last line with the count of specs, of open units, of requirements that are broken, of requirements that wait and of problems. It ends with 0 when it finds no problem and with 1 otherwise. When a main spec or a delta is not text, it prints one problem of the kind `unreadable` and no last line, and ends with 1. It changes no file.

#### Scenario: A unit is whole

- **WHEN** an open unit holds a proposal, a design with a review of its scenarios that ended, a commit it began at and a delta that fits its main spec
- **THEN** `spec-units check` says that the unit holds its files and ends with 0

#### Scenario: No unit is open

- **WHEN** a repository holds main specs and no open unit
- **THEN** `spec-units check` ends with 0

#### Scenario: Check leaves the files alone

- **WHEN** `spec-units check` runs on a unit with problems
- **THEN** every file of the repository is as it was

#### Scenario: A spec and two units with a problem each

- **WHEN** one of two main specs holds a requirement without a scenario, one open unit lacks its proposal and another one lacks its design
- **THEN** `spec-units check` prints three lines of a problem, one with the path of that spec, one with the path of the first unit and one with the path of the second, then a last line that counts 2 specs, 2 open units and 3 problems, and ends with 1

#### Scenario: A finding beside a whole unit

- **WHEN** one main spec and one whole open unit are there, and a requirement of that spec has a finding with a sighting of the kind `broken`
- **THEN** the last line of `spec-units check` is `read 1 spec and 1 open unit, with 1 requirement broken and 0 waiting: no problem`, and the command ends with 0

#### Scenario: A main spec or a delta is not text

- **WHEN** `spec-units check` runs once while a main spec holds bytes that are not UTF-8, and once while a delta of the open unit does
- **THEN** each run prints one line of a problem and nothing on the standard output, and ends with 1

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

### Requirement: Check fails a design without a review that ended

The design of an open unit holds a section `## Scenario review`, and in that section a line `Ended: <time>`. `check` fails a design that holds no such section with such a line, with a problem of the kind `lacks-review` that names the file of the design, the heading and the form of the line.

The time has the form `2026-12-17T09:09:41Z` or `2026-12-17T09:09Z`, and nothing follows it on the line. `check` reads the form alone. One such line is enough. The section ends at the next heading of its level or of a higher one. A heading and a line inside a fenced block do not count. Of a unit that holds no design, `check` reports the lack of the design and not of the review.

#### Scenario: A design without the section

- **WHEN** the design of an open unit holds no heading `## Scenario review`
- **THEN** `spec-units check` reports one problem, which names `design.md` of the unit, `## Scenario review` and the form of the line `Ended:`, and ends with 1, and with `--json` the kind of the problem is `lacks-review`

#### Scenario: A review that did not end

- **WHEN** the section `## Scenario review` holds no line that starts with `Ended:`, or holds one of `Ended:`, `Ended: not read`, `Ended: 2026-12-17`, `Ended: <time>`, `Ended: 2026-12-17T09:09:41+09:00` and `Ended: 2026-12-17T09:09:41Z, or so`
- **THEN** `spec-units check` reports the same problem as for a design without the section, and ends with 1

#### Scenario: A time in another section

- **WHEN** a design holds the section `## Scenario review` without a line `Ended:`, and a line `Ended: 2026-12-17T09:09:41Z` under the heading `## Risks` or `# Notes` that follows it
- **THEN** `spec-units check` reports the problem and ends with 1

#### Scenario: A time under a lower heading

- **WHEN** the section `## Scenario review` holds a heading `### The second search`, and the line `Ended: 2026-12-17T09:09:41Z` stands under it
- **THEN** `spec-units check` reports no problem of the review

#### Scenario: The form shown in a fenced block

- **WHEN** the heading `## Scenario review` stands in a fenced block and the line `Ended: 2026-12-17T09:09:41Z` after it, or the heading stands outside of a fenced block and the line inside of one
- **THEN** `spec-units check` reports the problem and ends with 1

#### Scenario: A fenced block that holds the marks of a shorter one

- **WHEN** the section with its line stands in a fenced block of three marks that a fenced block of four marks holds, or stands after a fenced block of four marks that holds one line of three
- **THEN** `spec-units check` reports the problem of the first design and ends with 1, and reports no problem of the review of the second

#### Scenario: A heading in a fenced block of the review

- **WHEN** the section `## Scenario review` holds a fenced block with the line `## Risks`, and the line `Ended: 2026-12-17T09:09:41Z` after that block
- **THEN** `spec-units check` reports no problem of the review

#### Scenario: A review that ended

- **WHEN** the section holds `Ended: 2026-12-17T09:09:41Z`, or `Ended: 2026-12-17T09:09Z`, or `Ended: 2026-02-30T25:61:00Z`, or `Ended: not read` and after it a line with a time
- **THEN** `spec-units check` reports no problem of the review

#### Scenario: A unit without a design

- **WHEN** an open unit holds a proposal, a delta and a base, and no `design.md`
- **THEN** `spec-units check` reports that the unit lacks its design, and no problem of the review

#### Scenario: A filed unit without a review

- **WHEN** the design of a unit under `units/filed/` holds no heading `## Scenario review`
- **THEN** `spec-units check` ends with 0

### Requirement: Check counts the requirements that are broken and those that wait

The last line of `check` says how many requirements have a finding with a sighting of the kind `broken`, and how many have one with a sighting of the kind `waiting`, also when a count is 0. A requirement counts once for a kind, however many sightings of that kind its finding holds, and a requirement with sightings of both kinds counts for each. A finding with a problem of the kind `finding-unreadable` counts for neither. A count is no problem: it is not in the count of problems and changes no exit code.

#### Scenario: Requirements are broken and wait

- **WHEN** one main spec and no open unit is there, one finding holds two sightings of the kind `broken`, one holds one of the kind `broken` and two of the kind `waiting`, and one holds a sighting of the kind `waiting` for a requirement that no main spec holds
- **THEN** the last line of `spec-units check` is `read 1 spec and 0 open units, with 2 requirements broken and 2 waiting: no problem`, and the command ends with 0

#### Scenario: One requirement is broken and none waits

- **WHEN** one main spec and no open unit is there, and the one finding holds a sighting of the kind `broken`
- **THEN** the last line of `spec-units check` is `read 1 spec and 0 open units, with 1 requirement broken and 0 waiting: no problem`

#### Scenario: A finding that cannot be read is not counted

- **WHEN** one main spec and no open unit is there, and the one finding holds a sighting of each kind and a line `<<<<<<< HEAD`
- **THEN** the last line of `spec-units check` is `read 1 spec and 0 open units, with 0 requirements broken and 0 waiting: 1 problem`, and the command ends with 1

### Requirement: Check fails a finding that does not fit

`check` reads each finding, whether a unit is open or not, and reports with its path, its spec and its requirement, or no requirement when the title was not read:

- with the kind `finding-unreadable`, a finding that is not text, one whose first line is not its title, each line that is neither empty nor a sighting, and a title whose requirement gives another place than the one the file has. The problem names the line, but for a file that is not text;
- with the kind `finding-without-sighting`, a finding that holds its title and besides it empty lines alone;
- with the kind `requirement-missing`, a finding with a sighting of the kind `broken` whose requirement the main spec does not hold, once for the finding and with the line of its first such sighting.

A finding with sightings of the kind `waiting` alone passes when the main spec does not hold its requirement. The last line of `check` counts these problems with the others.

#### Scenario: A finding is not in its form

- **WHEN** a whole unit is open, and in `findings/greeting/` one finding begins with a sighting, one has the title of another requirement than its place, one holds the line `- fault 2026-12-31: x`, one the line `- broken: x`, one the line `- broken 2026-12-31:`, one the line `Seen on a slow computer`, and one holds bytes that are not UTF-8
- **THEN** `spec-units check` reports for each a problem of the kind `finding-unreadable` with its path, the spec `greeting` and, but for the last, the line, and ends with 1
- **AND** the problem names no requirement for the first and the last, and the requirement of the title for the others

#### Scenario: A finding with two lines that it cannot read

- **WHEN** a finding holds its title, a sighting and the lines `<<<<<<< HEAD` and `>>>>>>> develop`
- **THEN** `spec-units check` reports two problems of the kind `finding-unreadable`, one for each of the lines

#### Scenario: A finding without a sighting

- **WHEN** a finding holds its title and two empty lines, no unit is open, and a main spec holds a requirement without a scenario
- **THEN** `spec-units check` reports one problem of the kind `finding-without-sighting` with the path of the finding, its spec and its requirement, says `2 problems` in its last line and ends with 1

#### Scenario: A broken finding of no requirement

- **WHEN** a finding holds a sighting of the kind `waiting` and after it two of the kind `broken`, and the main spec does not hold its requirement, or holds it in other letters, such as `The tool greets by name` for the title `# the tool greets by name`, or no main spec has the name of its spec
- **THEN** `spec-units check` reports one problem of the kind `requirement-missing`, with the path of the finding, the line of the first sighting of the kind `broken`, the spec and the requirement, says `1 problem` in its last line and ends with 1

#### Scenario: A waiting finding of no requirement

- **WHEN** a finding holds sightings of the kind `waiting` alone, and the main spec does not hold its requirement or no main spec has the name of its spec
- **THEN** `spec-units check` reports no problem

### Requirement: Check fails a broken finding that was removed without a delta

For each open unit, `check` compares the findings at the commit in `base` with those on the disk. When a requirement was broken at that commit and is not broken now, and no delta of an open unit modifies, removes or renames that requirement, `check` reports a problem of the kind `finding-removed` with the path of the finding, the unit, the spec and the requirement. Its message gives the ways on: put the sighting back, change the requirement in a delta, or, when the base branch settled the finding and this branch took that in, run `spec-units rebase <unit> --onto <commit>` with a commit of the base branch. A sighting of the kind `waiting` that was removed is no problem.

`check` has the commit in `base` alone to compare with. It reports no removal when no unit is open, when the repository does not hold that commit, and for a sighting that was written after that commit.

#### Scenario: The finding of an untouched requirement is removed

- **WHEN** a finding of the kind `broken` stood at the commit in `base` of the unit `polite`, no delta names its requirement, and its file is removed, or its sighting is given the kind `waiting`
- **THEN** `spec-units check` reports one problem of the kind `finding-removed` with the path of the finding, the unit `polite`, the spec and the requirement, and ends with 1
- **AND** the message names the sighting to put back, the delta, and `spec-units rebase polite --onto <commit>` with a commit of the base branch

#### Scenario: The finding of a touched requirement is removed

- **WHEN** findings of the kind `broken` stood at the commit in `base`, for a requirement that a delta modifies, for one that it removes and for one that it renames, and the three files are removed
- **THEN** `spec-units check` reports no problem

#### Scenario: Two units are open

- **WHEN** the units `polite` and `ruder` are open, a finding of the kind `broken` stood at the commit in `base` of both, its file is removed, and `spec-units check` runs once while a delta of `ruder` modifies its requirement and once while no delta names it
- **THEN** the first run reports no problem of the kind `finding-removed`, and the second reports two, one with the unit `polite` and one with the unit `ruder`

#### Scenario: A waiting finding is removed

- **WHEN** a finding with sightings of the kind `waiting` alone stood at the commit in `base`, no delta names its requirement, and its file is removed
- **THEN** `spec-units check` reports no problem

#### Scenario: The base branch settled the finding

- **WHEN** a finding of the kind `broken` stood at the commit in `base`, `develop` removed it with a unit of its own, the work branch merged `develop`, and `spec-units check` runs before and after `spec-units rebase --onto develop`
- **THEN** the first run reports a problem of the kind `finding-removed`, and the second reports none

#### Scenario: The commit of the beginning is not in the repository

- **WHEN** `base` of a whole unit names a commit that the repository does not hold, and a finding was removed
- **THEN** `spec-units check` reports no problem

#### Scenario: A removal that check cannot see

- **WHEN** a finding of the kind `broken` is removed while no unit is open, or one that was committed after the commit in `base` of the open unit is removed again and no delta names its requirement
- **THEN** `spec-units check` reports no problem

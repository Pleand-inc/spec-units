# check

## Purpose

The command `check` reads every main spec and every open unit and says what is wrong with them, so that a unit is known to be whole before it is applied.

## Requirements

### Requirement: Check reads the specs and the open units and changes no file

`spec-units check` reads each main spec and each open unit. It prints one line for each problem, with the path the problem is about, and a last line with the count of specs, open units and problems. It ends with 0 when it finds no problem and with 1 otherwise. It changes no file.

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

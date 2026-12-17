## MODIFIED Requirements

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

## ADDED Requirements

### Requirement: Check fails a design without a review that ended

The design of a unit holds a section `## Scenario review`, and in that section a line `Ended: <time>`. `check` fails a design that holds no such section with such a line, and names the file of the design, the heading and the form of the line.

The time has the form `2026-12-17T09:09:41Z` or `2026-12-17T09:09Z`, and nothing follows it on the line. One such line is enough. The section ends at the next heading of its level or of a higher one. A heading and a line inside a fenced block do not count. Of a unit that holds no design, `check` reports the lack of the design and not of the review.

#### Scenario: A design without the section

- **WHEN** the design of an open unit holds no heading `## Scenario review`
- **THEN** `spec-units check` reports one problem, which names `design.md` of the unit, `## Scenario review` and the form of the line `Ended:`, and ends with 1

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

- **WHEN** the heading `## Scenario review` and the line `Ended: 2026-12-17T09:09:41Z` of a design stand in a fenced block alone, or the heading stands outside and the line inside of one
- **THEN** `spec-units check` reports the problem and ends with 1

#### Scenario: A review that ended

- **WHEN** the section holds `Ended: 2026-12-17T09:09:41Z`, or `Ended: 2026-12-17T09:09Z`, or `Ended: not read` and after it a line with a time
- **THEN** `spec-units check` reports no problem of the review

#### Scenario: A unit without a design

- **WHEN** an open unit holds a proposal, a delta and a base, and no `design.md`
- **THEN** `spec-units check` reports that the unit lacks its design, and no problem of the review

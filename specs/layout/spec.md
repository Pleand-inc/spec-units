# layout

## Purpose

A repository keeps its specs and its units of work in fixed places, and writes them in one form, so that the tool and a reader find the same things.

## Requirements

### Requirement: Specs and units have fixed places

A main spec is the file `specs/<name>/spec.md`. An open unit is the folder `units/open/<unit>/`, and a unit that was applied is a folder under `units/filed/`. The tool reads no spec and no unit from any other place.

#### Scenario: A filed unit is not read

- **WHEN** a folder under `units/filed/` holds a delta that fits no main spec
- **THEN** `spec-units check` ends with 0

### Requirement: A spec holds a purpose and requirements with scenarios

A main spec holds a section `## Purpose` and a section `## Requirements`. A requirement is a heading `### Requirement: <name>`, its text, and one scenario or more, each under a heading `#### Scenario: <name>`. A spec holds each requirement name once, and a requirement holds each scenario name once.

#### Scenario: A requirement has no scenario

- **WHEN** a main spec holds a requirement with no scenario
- **THEN** `spec-units check` names the requirement and ends with 1

#### Scenario: A spec has no purpose

- **WHEN** a main spec holds requirements and no section `## Purpose`
- **THEN** `spec-units check` reports the spec as one it cannot read and ends with 1

### Requirement: A delta names what it adds, modifies, removes and renames

A delta is the file `specs/<name>/spec.md` inside an open unit. It holds the sections it needs of `## ADDED Requirements`, `## MODIFIED Requirements`, `## REMOVED Requirements` and `## RENAMED Requirements`. A modified requirement is written whole. A rename is a line `- FROM:` and a line `- TO:`, each with the heading of the requirement between backticks. A delta for a spec that does not exist yet begins with `## Purpose`.

#### Scenario: A delta makes a new spec

- **WHEN** a delta for a name with no main spec holds `## Purpose` and added requirements
- **THEN** `spec-units check` passes it

#### Scenario: A delta makes a new spec without a purpose

- **WHEN** a delta for a name with no main spec holds no `## Purpose`
- **THEN** `spec-units check` reports that the purpose is missing and ends with 1

### Requirement: A spec that the tool reads is written back unchanged

When the tool writes a spec that a delta changes, every requirement that the delta does not touch keeps its lines exactly.

#### Scenario: One requirement is added to a spec

- **WHEN** a unit adds one requirement to a spec and is applied
- **THEN** the spec differs from the one before only by the lines of the new requirement

### Requirement: A finding has the place that its requirement gives

A finding is the file `findings/<spec>/<requirement>.md`. `<requirement>` is the name of the requirement in lower case, with one hyphen for each run of characters that are neither letters nor digits, and with no hyphen at its start or its end. A letter of any script is a letter. The tool reads each file whose name ends with `.md` directly in a folder of `findings/`, and no finding from any other place.

#### Scenario: A name with marks and a name in another script

- **WHEN** `spec-units find page` runs with `--kind waiting` for the requirement ``The page `a/b` opens: at once`` and for the requirement `주문 목록이 열린다`
- **THEN** the findings are `findings/page/the-page-a-b-opens-at-once.md` and `findings/page/주문-목록이-열린다.md`

#### Scenario: A name with a number and marks at its ends

- **WHEN** `spec-units find page` runs with `--kind waiting` for the requirement `` `--json` prints version 4. ``
- **THEN** the finding is `findings/page/json-prints-version-4.md`

#### Scenario: Two files in the folders of two specs

- **WHEN** `findings/greeting/a.md` holds the title `# A` alone and `findings/farewell/b.md` the title `# B` alone
- **THEN** `spec-units check` reports a problem of the kind `finding-without-sighting` for each of the two

#### Scenario: A file in another place

- **WHEN** a text that is no finding stands in `findings/notes.md`, in `findings/greeting/notes.txt` and in `findings/greeting/old/notes.md`
- **THEN** `spec-units check` ends with 0

### Requirement: A finding names its requirement and holds its sightings

The first line of a finding is `# <requirement>`, with the name as the spec writes it. Each sighting is one line `- <kind> <day>: <text>`, with the kind `broken` or `waiting`, a day written as `YYYY-MM-DD` and a text that is not empty. Besides these a finding holds empty lines alone. One finding holds the sightings of both kinds. A requirement is broken as long as its finding holds a sighting of the kind `broken`.

#### Scenario: A finding of both kinds

- **WHEN** the finding of a requirement of the main spec holds its title, a sighting `- broken 2026-12-30: Ada is greeted as ADA` and a sighting `- waiting 2026-12-31: the log of the release: not there yet`
- **THEN** `spec-units check` reports no problem

#### Scenario: A finding in another form

- **WHEN** a finding has no title, has a line of a kind other than the two, has a sighting without a day or without a text, or has a line of prose
- **THEN** `spec-units check` reports it as a finding that it cannot read and ends with 1

#### Scenario: A finding with empty lines

- **WHEN** a finding holds its title, two empty lines, a sighting, an empty line and another sighting
- **THEN** `spec-units check` reports no problem

#### Scenario: One of two sightings of the kind broken is taken out

- **WHEN** a finding holds two sightings of the kind `broken`, one is taken out, and `spec-units apply` runs on a unit that modifies the requirement
- **THEN** the command refuses the unit for its broken requirement and ends with 1

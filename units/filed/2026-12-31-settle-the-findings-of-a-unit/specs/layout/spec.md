## ADDED Requirements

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

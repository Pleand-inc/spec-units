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

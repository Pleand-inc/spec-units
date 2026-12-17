# Refuse a unit without a review of its scenarios

## Why

Before a unit is built, its scenarios are to be reviewed: for a clause of a requirement that no scenario shows, and for a behavior that every scenario lets through. The design holds what the review found, in a section `## Scenario review` with the time at which it ended.

Nothing in the tool asks for that section, so a unit is checked and filed without it. In a repository that checks each pull request with `spec-units check`, 16 of the 25 units that were filed in the two days up to 2026-12-17 hold no review. Two faults of its product that were found later came in with units among those 16.

## What changes

- `spec-units check` fails an open unit whose design holds no section `## Scenario review` with a line `Ended: <time>`. `spec-units apply` refuses what `check` fails, so such a unit is not filed.
- The skill says what the review looks for, when it is done, and what its section holds.
- The readme names the new fault beside the others.

## What stays out

- What the section says: `check` reads the heading and the time, and does not judge whether the review was made well. A heading and a time that were written without a review pass.
- A unit that was filed before: `check` reads no filed unit.
- A setting that turns the fault off.
- The versions that other repositories take. Each takes this one when it moves its submodule.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `check`: a unit whose design holds no review that ended is a problem.
- `skill`: the skill says what the review is and where it stands.

## Impact

- Files of this repository: `src/check.rs`, `src/text.rs`, `tests/commands/`, `tests/repository.rs`, `skills/spec-units/SKILL.md`, `README.md`, and the two specs through the unit.
- The kind `lacks-review` is a new value in the output with `--json`. No field is added or changed, so the version of the output stays.
- A repository that takes this version: an open unit without a review fails there until it is reviewed, on the work branches of others too.
- Delegated runs: one that searches the scenarios of the delta, and one that reviews the change.

## ADDED Requirements

### Requirement: The skill says what the review of the scenarios is

The skill says that the scenarios of a unit are reviewed in step 2, after the delta is written and before the unit is built, and that the review looks for a clause of a requirement that no scenario shows and for a behavior that every scenario of a requirement lets through. It says that the design holds what was found in the section `## Scenario review`, with the line `Ended:` and the time in UTC at which the review ended, and that the line is written when the review was made.

#### Scenario: The skill is read for the review

- **WHEN** step 2 and the section on the files of the skill are read
- **THEN** step 2 names the review of the scenarios, and the section on the files holds the two things that the review looks for, the heading `## Scenario review`, the form `Ended: 2026-12-17T09:09:41Z`, and the sentence that the line is written when the review was made

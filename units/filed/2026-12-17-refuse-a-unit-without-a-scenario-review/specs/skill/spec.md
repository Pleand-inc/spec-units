## ADDED Requirements

### Requirement: The skill says what the review of the scenarios is

The skill says that the scenarios of a unit are reviewed in step 2, after the delta is written and before the unit is built, and that the review looks for a clause of a requirement that no scenario shows and for a behavior that every scenario of a requirement lets through. It says that the design holds what was found in the section `## Scenario review`, with the line `Ended:` and the time in UTC at which the review ended, and that the line is written when the review was made. It says that a requirement that is added or changed after that, for a reason outside the review, is reviewed again and gets a line `Ended:` of its own.

#### Scenario: Step 2 is read for the review

- **WHEN** steps 2 and 4 of the skill are read
- **THEN** step 2 names the review of the scenarios after the writing of the delta, and the building stands in step 4

#### Scenario: The section on the files is read for the review

- **WHEN** the section on the files of the skill is read
- **THEN** it holds the two things that the review looks for, the sentence that the design holds what was found under `## Scenario review`, the form `Ended: 2026-12-17T09:09:41Z` as the time in UTC at which the review ended, the sentence that the line is written when the review was made, and the sentence on a requirement that changes after the review

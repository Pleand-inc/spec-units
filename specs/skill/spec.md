# skill

## Purpose

A skill tells a coding agent how to work on a repository that keeps its specs with the tool, so that every session takes the same steps and makes units in the same way.

## Requirements

### Requirement: The skill gives twelve steps in four stages

`skills/spec-units/SKILL.md` gives 12 numbered steps in the four stages Propose, Apply, Verify and Update, with 2, 2, 4 and 4 steps. The numbers run from 1 to 12 across the stages.

#### Scenario: The steps are counted

- **WHEN** the numbered steps under each stage of the skill are counted
- **THEN** Propose holds steps 1 and 2, Apply 3 and 4, Verify 5 to 8, and Update 9 to 12

### Requirement: The skill is written in plain wording

The skill holds none of the five words that a prompt shouts in capitals to press a rule, in capitals or not. The test of the skill names the five words.

#### Scenario: The words of the skill are read

- **WHEN** each word of the skill is compared with the five words that the test names
- **THEN** none of them is found

### Requirement: The skill names start as the only way to make a unit

The skill says that the folder of a unit is made by `spec-units start <name>` and in no other way, and it names no command that makes a folder by hand.

#### Scenario: The skill is searched for another way

- **WHEN** the skill is searched for `mkdir`
- **THEN** it is not found, and the sentence on `spec-units start` is there

### Requirement: The skill places the apply at the end of the branch

The skill says that the commit of `spec-units apply` is the last commit of the branch before the merge.

#### Scenario: The skill is read for the place of apply

- **WHEN** the skill is read
- **THEN** it holds the sentence that the commit of `apply` is the last one of the branch before the merge

### Requirement: The skill says what the review of the scenarios is

The skill says that the scenarios of a unit are reviewed in step 2, after the delta is written and before the unit is built, and that the review looks for a clause of a requirement that no scenario shows and for a behavior that every scenario of a requirement lets through. It says that the design holds what was found in the section `## Scenario review`, with the line `Ended:` and the time in UTC at which the review ended, and that the line is written when the review was made. It says that a requirement that is added or changed after that, for a reason outside the review, is reviewed again and gets a line `Ended:` of its own.

#### Scenario: Step 2 is read for the review

- **WHEN** steps 2 and 4 of the skill are read
- **THEN** step 2 names the review of the scenarios after the writing of the delta, and the building stands in step 4

#### Scenario: The section on the files is read for the review

- **WHEN** the section on the files of the skill is read
- **THEN** it holds the two things that the review looks for, the sentence that the design holds what was found under `## Scenario review`, the form `Ended: 2026-12-17T09:09:41Z` as the time in UTC at which the review ended, the sentence that the line is written when the review was made, and the sentence on a requirement that changes after the review

### Requirement: The skill says when a unit gets a new base

The skill says that `spec-units rebase --onto <commit>` is run when the work branch took in its base branch, by a rebase or by a merge, and a requirement that a delta modifies, removes or renames changed there. It says that the delta is written again on the new text of the main spec before the command is run, and that the commit is one of the base branch and not one of the work branch.

#### Scenario: The skill is read for the new base

- **WHEN** the part of the skill that names `spec-units rebase --onto <commit>` is read
- **THEN** it names the rebase and the merge that bring in the change of a requirement that a delta modifies, removes or renames, the writing of the delta before the command, and a commit of the base branch and not of the work branch

### Requirement: The skill says where a thing met during a unit goes

The skill says that a thing that the work meets and that the unit was not started for is written with `spec-units find <spec> <requirement> --kind <kind> --seen <text>`, and not into a list outside the repository. It gives the two kinds: `broken` for a requirement that the code does not keep, and `waiting` for what cannot be settled now, because the check needs the merge, because the spec does not hold the requirement yet, or because a person owes an answer. It says that the command takes a requirement by the name that the spec gives it, and that a thing seen before is written at the same requirement. For a requirement that the spec does not hold yet, it says to read the findings of that spec first and to take the name that one of them gives it. It says that a finding that is met while no unit is open is written in a branch of its own, and that both sides of a conflict in a finding are kept.

#### Scenario: The skill is read for the place of a finding

- **WHEN** the part of the skill that names `spec-units find` is read
- **THEN** it holds the call with `--kind` and `--seen`, both kinds with what each is for, the list outside the repository as the place where nothing is written, the name as the spec gives it, the same requirement for a thing seen before, the reading of the findings of the spec before a requirement that it does not hold is named, the branch of its own when no unit is open, and the keeping of both sides of a conflict

### Requirement: The skill says how a finding is settled

The skill says that a unit that modifies, removes or renames a requirement with a sighting of the kind `broken` mends the fault and takes those sightings out before `spec-units apply`, and that a unit that mends a fault modifies its requirement in a delta, with a scenario that shows the fault. It says that a sighting of the kind `broken` that turns out to be wrong is taken out in the same way, by a unit whose delta names the requirement. It says that a file with no sighting left is removed. It says that a sighting of the kind `waiting` is taken out in any branch, by the unit that adds its requirement or in a commit whose message says what was seen, and that a unit that renames or removes a requirement gives its waiting finding the new name or takes it out.

#### Scenario: The skill is read for the settling of a finding

- **WHEN** the part of the skill on the settling of a finding is read
- **THEN** it names the units that modify, remove or rename the requirement, the mending and the taking out of the sightings of the kind `broken` before `spec-units apply`, the delta with the scenario that shows the fault, the delta for a sighting that was wrong, and the removal of a file with no sighting left
- **AND** for a sighting of the kind `waiting` it names any branch, with the unit that adds its requirement or the commit whose message says what was seen, and the unit that renames or removes the requirement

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

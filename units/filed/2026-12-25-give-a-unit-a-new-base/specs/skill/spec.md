## ADDED Requirements

### Requirement: The skill says when a unit gets a new base

The skill says that `spec-units rebase --onto <commit>` is run when the work branch took in its base branch, by a rebase or by a merge, and a requirement that a delta modifies, removes or renames changed there. It says that the delta is written again on the new text of the main spec before the command is run, and that the commit is one of the base branch and not one of the work branch.

#### Scenario: The skill is read for the new base

- **WHEN** the part of the skill that names `spec-units rebase --onto <commit>` is read
- **THEN** it names the rebase and the merge that bring in the change of a requirement that a delta modifies, removes or renames, the writing of the delta before the command, and a commit of the base branch and not of the work branch

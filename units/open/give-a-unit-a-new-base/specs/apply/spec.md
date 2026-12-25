## ADDED Requirements

### Requirement: The refusal of a changed requirement names the way on

For each requirement that changed after the unit began, the problem that `apply` reports says what to do next: write the delta again on the text of the main spec, and then run `spec-units rebase <unit> --onto <commit>`, with the name of the unit in the place of `<unit>`, and with a commit of the base branch that holds that text. The way on is a part of the message of the problem. When the repository does not hold the commit in `base`, the message says that alone and names no way on.

#### Scenario: Two requirements changed

- **WHEN** the unit `polite` modifies two requirements, both got another text in the main spec after the unit began, and `spec-units apply` runs
- **THEN** the error stream holds two lines, one for each requirement, and each names first the writing of the delta on the text of the main spec, then `spec-units rebase polite --onto <commit>`, and that the commit is one of the base branch that holds that text

#### Scenario: A removed and a renamed requirement changed

- **WHEN** the unit `polite` removes one requirement and renames another, both got another text in the main spec after the unit began, and `spec-units apply` runs
- **THEN** the error stream holds two lines, one for each requirement, and each names first the writing of the delta on the text of the main spec, then `spec-units rebase polite --onto <commit>`, and that the commit is one of the base branch that holds that text

#### Scenario: The refusal in JSON

- **WHEN** `spec-units apply --json` runs on the unit `polite`, which modifies two requirements that both got another text in the main spec after the unit began
- **THEN** the object holds two problems of the kind `requirement-changed`, and the `message` of each names the writing of the delta on the text of the main spec, then `spec-units rebase polite --onto <commit>`, and that the commit is one of the base branch that holds that text

#### Scenario: The commit in the base is not in the repository

- **WHEN** the file `base` of a unit names a commit that the repository does not hold, and `spec-units apply` runs
- **THEN** the message says that the commit that the unit began at is not in this repository, and does not name `spec-units rebase`
